use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::mpsc;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub enum Action {
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    pixels: Vec<u8>,
    last: Option<(bool, bool, bool)>,
    events: mpsc::Receiver<Action>,
}

impl Tray {
    pub fn new(ctx: &egui::Context, window: &eframe::Frame) -> Result<Self, String> {
        let RawWindowHandle::Win32(handle) = window
            .window_handle()
            .map_err(|err| err.to_string())?
            .as_raw()
        else {
            return Err("Не найдено окно Windows.".into());
        };
        let hwnd = handle.hwnd.get();
        let tree = resvg::usvg::Tree::from_data(
            include_bytes!("../assets/flow-22.svg"),
            &Default::default(),
        )
        .map_err(|e| e.to_string())?;
        let mut image = resvg::tiny_skia::Pixmap::new(32, 32).ok_or("Invalid tray icon")?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(
                32.0 / tree.size().width(),
                32.0 / tree.size().height(),
            ),
            &mut image.as_mut(),
        );
        let pixels = image.take();
        let icon = tray_icon::Icon::from_rgba(pixels.clone(), 32, 32).map_err(|e| e.to_string())?;
        let menu = Menu::new();
        let show = MenuItem::new("Открыть SSH Tunnel", true, None);
        let quit = MenuItem::new("Выйти", true, None);
        menu.append_items(&[&show, &quit])
            .map_err(|e| e.to_string())?;
        let icon = TrayIconBuilder::new()
            .with_tooltip("SSH Tunnel")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| e.to_string())?;
        let (events, rx) = mpsc::channel();
        let ctx_menu = ctx.clone();
        let menu_events = events.clone();
        let show_id = show.id().clone();
        let quit_id = quit.id().clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if event.id == quit_id {
                let _ = menu_events.send(Action::Quit);
            } else if event.id != show_id {
                return;
            }
            restore(hwnd);
            ctx_menu.request_repaint();
        }));
        let ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if matches!(
                event,
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                restore(hwnd);
                ctx.request_repaint();
            }
        }));
        Ok(Self {
            icon,
            pixels,
            last: None,
            events: rx,
        })
    }

    pub fn status(&mut self, ready: bool, busy: bool, english: bool) {
        if self.last == Some((ready, busy, english)) {
            return;
        }
        let (rgb, ru, en) = if busy {
            ([255, 197, 107], "Переключение", "Switching")
        } else if ready {
            ([134, 231, 173], "Подключено", "Connected")
        } else {
            ([163, 180, 196], "Не подключено", "Disconnected")
        };
        let mut pixels = self.pixels.clone();
        for y in 20..32_i32 {
            for x in 20..32_i32 {
                let r = (x - 26).pow(2) + (y - 26).pow(2);
                if r <= 30 {
                    let i = 4 * (32 * y + x) as usize;
                    pixels[i..i + 3].copy_from_slice(if r <= 16 { &rgb } else { &[13, 23, 32] });
                    pixels[i + 3] = 255;
                }
            }
        }
        if let Ok(icon) = tray_icon::Icon::from_rgba(pixels, 32, 32) {
            let _ = self.icon.set_icon(Some(icon));
        }
        let _ = self.icon.set_tooltip(Some(format!(
            "SSH Tunnel · {}",
            if english { en } else { ru }
        )));
        self.last = Some((ready, busy, english));
    }
    pub fn next(&self) -> Option<Action> {
        self.events.try_recv().ok()
    }
}

pub(crate) fn restore(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindowAsync, SW_RESTORE, SW_SHOW,
    };
    let hwnd = hwnd as _;
    unsafe {
        let command = if IsIconic(hwnd) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        ShowWindowAsync(hwnd, command);
        SetForegroundWindow(hwnd);
    }
}

pub(crate) fn visible(window: &eframe::Frame) -> bool {
    if let Ok(handle) = window.window_handle() {
        if let RawWindowHandle::Win32(handle) = handle.as_raw() {
            return unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(handle.hwnd.get() as _)
                    != 0
            };
        }
    }
    true
}

pub(crate) fn hide(window: &eframe::Frame) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    if let Ok(handle) = window.window_handle() {
        if let RawWindowHandle::Win32(handle) = handle.as_raw() {
            unsafe { ShowWindow(handle.hwnd.get() as _, SW_HIDE) };
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        TrayIconEvent::set_event_handler(None::<fn(TrayIconEvent)>);
        MenuEvent::set_event_handler(None::<fn(MenuEvent)>);
    }
}
