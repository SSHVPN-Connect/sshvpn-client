#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
mod diagnostics;
mod http;
mod resources;
mod route_catalog;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac::{awg, credentials, tunnel_job, vpn, CommandExt};
#[cfg(windows)]
mod app_tunnel;
mod askpass;
#[cfg(windows)]
mod awg;
mod awg_import;
#[cfg(windows)]
mod credentials;
#[cfg(windows)]
mod elevation;
#[cfg(windows)]
mod instance;
mod invite_ui;
mod invites;
#[cfg(windows)]
mod openflux;
mod profiles;
mod ru_ranges;
mod socks_meter;
#[cfg(windows)]
mod running_apps;
#[cfg(windows)]
mod tray;
mod tunnel;
#[cfg(windows)]
mod tunnel_job;
mod ui;
mod updater;
mod vless;
#[cfg(windows)]
mod vpn;
mod vpn_common;
#[cfg(windows)]
mod vpn_log;
#[cfg(windows)]
mod vpn_service;
use profiles::{Authentication, Ipv4Routing, Mode, Profiles, SavedProfile};
mod client;
#[cfg(test)]
use client::ActiveProfile;
use client::{Client, Connection};
#[cfg(windows)]
fn set_taskbar_identity() {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(id: *const u16) -> i32;
    }
    let id = if cfg!(feature = "isolated-preview") {
        "SSHVPNConnect.SSHTunnel.Preview524"
    } else if cfg!(debug_assertions) {
        "SSHVPNConnect.SSHTunnel.Debug"
    } else {
        "SSHVPNConnect.SSHTunnel"
    };
    let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    unsafe { SetCurrentProcessExplicitAppUserModelID(wide.as_ptr()) };
}

#[cfg(windows)]
fn set_window_icons(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED,
        SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, WM_SETICON,
    };

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> windows_sys::Win32::Foundation::HMODULE;
    }
    // Resource 1 is the same ICO that the installer embeds.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        if module.is_null() {
            return;
        }
        for (slot, width, height) in [
            (ICON_SMALL, SM_CXSMICON, SM_CYSMICON),
            (ICON_BIG, SM_CXICON, SM_CYICON),
        ] {
            let icon = LoadImageW(
                module,
                std::ptr::without_provenance(1),
                IMAGE_ICON,
                GetSystemMetrics(width),
                GetSystemMetrics(height),
                LR_SHARED,
            );
            if !icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, slot as usize, icon as isize);
            }
        }
    }
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--vpn-service")
    {
        std::process::exit(if vpn_service::run().is_ok() { 0 } else { 1 });
    }
    if let Some(result) = askpass::run_helper() {
        std::process::exit(if result.is_ok() { 0 } else { 1 });
    }
    #[cfg(windows)]
    let (instance, elevated_scope, elevated_profile) = {
        let instance_name = instance::Instance::name();
        let mut args = std::env::args_os().skip(1);
        let elevated_scope = args
            .next()
            .filter(|arg| arg == "--connect-elevated")
            .and_then(|_| args.next())
            .and_then(|arg| arg.to_str()?.parse::<u64>().ok())
            .filter(|_| elevation::is_admin());
        let elevated_profile = args
            .next()
            .and_then(|arg| arg.to_str()?.parse::<usize>().ok());
        if elevated_scope.is_some() {
            if !instance::Instance::wait_until_closed(
                &instance_name,
                std::time::Duration::from_secs(15),
            ) {
                return Ok(());
            }
        } else if instance::Instance::activate_existing(&instance_name) {
            return Ok(());
        }

        let Some(instance) = instance::Instance::claim(&instance_name)
            .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?
        else {
            return Ok(());
        };
        (instance, elevated_scope, elevated_profile)
    };
    let debug_ui = cfg!(debug_assertions);
    #[cfg(target_os = "macos")]
    let _lock = match mac::claim() {
        Ok(Some(lock)) => lock,
        Ok(None) => return Ok(()),
        Err(e) => return Err(eframe::Error::AppCreation(Box::new(e))),
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 660.0])
        .with_min_inner_size([700.0, 520.0]);
    #[cfg(windows)]
    set_taskbar_identity();
    if let Ok(icon) = image::load_from_memory_with_format(
        include_bytes!("../assets/ssh-tunnel-logo.png"),
        image::ImageFormat::Png,
    ) {
        let icon = icon.into_rgba8();
        viewport = viewport.with_icon(egui::IconData {
            width: icon.width(),
            height: icon.height(),
            rgba: icon.into_raw(),
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        if cfg!(feature = "isolated-preview") {
            "SSH Tunnel 5.2.4 (Preview)"
        } else if debug_ui {
            "SSH Tunnel (Debug)"
        } else {
            "SSH Tunnel"
        },
        options,
        Box::new(move |cc| {
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut client = Client::new();
            #[cfg(windows)]
            if let Some(scope) = elevated_scope {
                let result = if elevation::profile_scope().ok() == Some(scope) {
                    match elevated_profile.or(client.profiles.selected) {
                        Some(index)
                            if client
                                .profiles
                                .entries
                                .get(index)
                                .is_some_and(|profile| profile.mode == Mode::SystemVpn) =>
                        {
                            client.connect_profile(index)
                        }
                        _ => Err("Выберите сохранённый профиль SSH (VPN).".into()),
                    }
                } else {
                    Err("Windows запустила клиент под другой учётной записью. Для SSH (VPN) используйте права администратора в своей учётной записи.".into())
                };
                client.report(result, None);
            }
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut desktop = ui::Desktop::new(&cc.egui_ctx, client)?;
            desktop.start_home();
            #[cfg(windows)]
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            #[cfg(windows)]
            if let RawWindowHandle::Win32(handle) = cc.window_handle()?.as_raw() {
                set_window_icons(handle.hwnd.get() as _);
                desktop.instance_listener =
                    Some(instance.listen(handle.hwnd.get(), cc.egui_ctx.clone())?);
            }
            Ok(Box::new(desktop))
        }),
    )
}
