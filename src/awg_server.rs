use super::*;
use crate::SavedProfile;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::json;

fn amnezia_link(name: &str, config: &str) -> Result<String, String> {
    use std::io::Write;
    let mut last = json!({"config":config,"isObfuscationEnabled":true});
    let mut host = "";
    let mut port = 0u16;
    let mut dns = "".split(',');
    for line in config.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim();
        match k.trim() {
            "Endpoint" => {
                let (h, p) = v.rsplit_once(':').ok_or("AWG: Endpoint")?;
                host = h.trim_matches(['[', ']']);
                port = p.parse().map_err(|_| "AWG: port")?;
            }
            "DNS" => dns = v.split(','),
            "Address" => last["client_ip"] = json!(v.split('/').next()),
            "PrivateKey" => last["client_priv_key"] = json!(v),
            "PublicKey" => last["server_pub_key"] = json!(v),
            "PresharedKey" => last["psk_key"] = json!(v),
            "AllowedIPs" => {
                last["allowed_ips"] = json!(v.split(',').map(str::trim).collect::<Vec<_>>())
            }
            "MTU" => last["mtu"] = json!(v),
            "PersistentKeepalive" => last["persistent_keep_alive"] = json!(v),
            key => last[key] = json!(v),
        }
    }
    if host.is_empty() || port == 0 {
        return Err("AWG: Endpoint".into());
    }
    last["port"] = json!(port);
    last["hostName"] = json!(host);
    let obj = json!({"description":name,"hostName":host,"dns1":dns.next().unwrap_or_default().trim(),"dns2":dns.next().unwrap_or_default().trim(),"defaultContainer":"amnezia-awg","containers":[{"container":"amnezia-awg","awg":{"last_config":last.to_string(),"isThirdPartyConfig":true,"port":port.to_string(),"transport_proto":"udp"}}]});
    let raw = obj.to_string();
    let mut z = flate2::write::ZlibEncoder::new(
        (raw.len() as u32).to_be_bytes().to_vec(),
        flate2::Compression::best(),
    );
    z.write_all(raw.as_bytes()).map_err(|e| e.to_string())?;
    Ok(format!(
        "vpn://{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(z.finish().map_err(|e| e.to_string())?)
    ))
}

// AmneziaVPN reads QDataStream frames. AmneziaWG reads the INI directly.
fn qr_frames(data: &str) -> Option<Vec<String>> {
    let Some(link) = data.strip_prefix("vpn://") else {
        return Some(vec![data.to_owned()]);
    };
    let codec = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let bytes = codec.decode(link).ok()?;
    let count = u8::try_from(bytes.len().div_ceil(850)).ok()?;
    if count == 0 {
        return None;
    }
    Some(
        bytes
            .chunks(bytes.len().div_ceil(count as usize))
            .enumerate()
            .map(|(i, part)| {
                let mut frame = 1984u16.to_be_bytes().to_vec();
                frame.extend([count, i as u8]);
                frame.extend((part.len() as u32).to_be_bytes());
                frame.extend(part);
                codec.encode(frame)
            })
            .collect(),
    )
}

fn qr_version(frames: &[String]) -> Option<qrcode::Version> {
    let longest = frames.iter().map(String::len).max()?;
    // Reserve byte-mode capacity for every frame, regardless of its contents.
    Some(
        qrcode::QrCode::with_error_correction_level(vec![b'a'; longest], qrcode::EcLevel::L)
            .ok()?
            .version(),
    )
}
fn qr_bitmap(data: &str, version: qrcode::Version) -> Option<egui::ColorImage> {
    // Match qr_version's single byte segment. Automatic segmentation can add
    // mode headers that overflow a frame at the byte capacity boundary.
    let mut bits = qrcode::bits::Bits::new(version);
    bits.push_byte_data(data.as_bytes()).ok()?;
    bits.push_terminator(qrcode::EcLevel::L).ok()?;
    let code = qrcode::QrCode::with_bits(bits, qrcode::EcLevel::L).ok()?;
    let side = code.width() + 8;
    let mut gray = vec![255; side * side];
    for y in 0..code.width() {
        for x in 0..code.width() {
            if code[(x, y)] == qrcode::Color::Dark {
                gray[(y + 4) * side + x + 4] = 0;
            }
        }
    }
    Some(egui::ColorImage::from_gray([side, side], &gray))
}

pub(super) struct Share {
    name: String,
    config: String,
    link: Result<String, String>,
    native: bool,
    qr: Option<Vec<egui::TextureHandle>>,
    frame: usize,
    paused: bool,
    next_frame: f64,
}
impl Share {
    pub(super) fn new(name: &str, config: String) -> Self {
        Self {
            name: name.into(),
            link: amnezia_link(name, &config),
            config,
            native: false,
            qr: None,
            frame: 0,
            paused: false,
            next_frame: 0.,
        }
    }
    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        message: &mut Option<Result<&'static str, String>>,
    ) -> bool {
        let modal = crate::ui::animated_modal(ctx, egui::Id::new("awg-share"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                if let Some(frames) = &self.qr {
                    let many = frames.len() > 1;
                    let now = ctx.input(|i| i.time);
                    if many && !self.paused {
                        if now >= self.next_frame {
                            self.frame = (self.frame + 1) % frames.len();
                            self.next_frame = now + 2.5;
                        }
                        ctx.request_repaint_after(Duration::from_secs_f64(self.next_frame - now));
                    }
                    let tex = &frames[self.frame];
                    let px = ctx.pixels_per_point();
                    let screen = ctx.screen_rect();
                    let limit = (screen.height() - 178.)
                        .min(screen.width() - 72.)
                        .clamp(128., 600.);
                    let side = (limit * px).floor() / px;
                    ui.set_width(side.max(320.));
                    ui.spacing_mut().item_spacing.y = 12.;
                    let mut close = false;
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width() - 50.);
                            ui.heading(if self.native {
                                "AmneziaWG"
                            } else {
                                "AmneziaVPN"
                            });
                            ui.add(
                                egui::Label::new(RichText::new(&self.name).color(muted()))
                                    .truncate(),
                            );
                        });
                        close = icon(ui, "Закрыть", text_color()).clicked();
                    });
                    ui.vertical_centered(|ui| {
                        let (panel, _) =
                            ui.allocate_exact_size(vec2(side, side), egui::Sense::hover());
                        ui.painter().rect_filled(panel, 14, Color32::WHITE);
                        let modules = tex.size()[0] as f32;
                        let width = (((side - 12.) * px / modules).floor().max(1.)) * modules;
                        let origin =
                            (panel.center().to_vec2() * px - vec2(width, width) * 0.5).round() / px;
                        let rect =
                            egui::Rect::from_min_size(origin.to_pos2(), vec2(width, width) / px);
                        ui.painter().image(
                            tex.id(),
                            rect,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                            Color32::WHITE,
                        );
                    });
                    let mut back = false;
                    crate::ui::right_actions(ui, |ui| {
                        back = compact_pill(ui, lang("Назад", "Back"), 92., false).clicked();
                        if many {
                            let label = if self.paused {
                                lang("Продолжить", "Resume")
                            } else {
                                lang("Пауза", "Pause")
                            };
                            if compact_pill(ui, label, 114., false).clicked() {
                                self.paused = !self.paused;
                                self.next_frame = now + 2.5;
                            }
                            ui.monospace(format!("{} / {}", self.frame + 1, frames.len()));
                        } else {
                            ui.colored_label(
                                muted(),
                                lang("Сканируйте в приложении", "Scan in the app"),
                            );
                        }
                    });
                    if back {
                        self.qr = None;
                    }
                    return close;
                }
                ui.set_width(390.);
                ui.spacing_mut().item_spacing.y = 12.;
                let mut close = false;
                action_row(ui, |ui| {
                    dialog_title(ui, tr("Поделиться"), "Поделиться");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = icon(ui, "Закрыть", text_color()).clicked()
                    });
                });
                ui.add(egui::Label::new(&self.name).truncate());
                ui.horizontal(|ui| {
                    for (native, label) in [(false, "AmneziaVPN"), (true, "AmneziaWG")] {
                        if compact_pill(ui, label, 190., self.native == native).clicked()
                            && native != self.native
                        {
                            self.native = native;
                            self.qr = None;
                        }
                    }
                });
                let ext = if self.native { "conf" } else { "vpn" };
                let data = if self.native {
                    self.config.as_str()
                } else {
                    match &self.link {
                        Ok(s) => s.as_str(),
                        Err(e) => {
                            *message = Some(Err(e.clone()));
                            self.native = true;
                            ctx.request_repaint();
                            return close;
                        }
                    }
                };
                ui.colored_label(
                    muted(),
                    if self.native {
                        lang("Оригинальный формат · .conf", "Original format · .conf")
                    } else {
                        lang(
                            "Для приложения AmneziaVPN · vpn://",
                            "For AmneziaVPN · vpn://",
                        )
                    },
                );
                ui.colored_label(
                    muted(),
                    lang(
                        "Внутри приватный ключ. Передавайте только владельцу устройства.",
                        "Includes a private key. Share only with the device owner.",
                    ),
                );
                crate::ui::right_actions(ui, |ui| {
                    if compact_pill(ui, lang("QR-код", "QR code"), 94., self.qr.is_some()).clicked()
                    {
                        self.frame = 0;
                        self.paused = false;
                        self.next_frame = ctx.input(|i| i.time) + 2.5;
                        self.qr = qr_frames(data).and_then(|frames| {
                            let version = qr_version(&frames)?;
                            frames
                                .iter()
                                .map(|s| {
                                    Some(ctx.load_texture(
                                        "awg-qr",
                                        qr_bitmap(s, version)?,
                                        egui::TextureOptions::NEAREST,
                                    ))
                                })
                                .collect()
                        });
                        if self.qr.is_none() {
                            let error = if self.native && data.len() > 2953 {
                                lang("Конфигурация не помещается в один QR-код. Скачайте файл.",
                                     "Configuration exceeds one QR code. Save the file instead.")
                            } else {
                                lang("Не удалось создать QR-код. Скопируйте конфигурацию или скачайте файл.",
                                     "Could not create QR code. Copy the configuration or save the file.")
                            };
                            *message = Some(Err(error.into()));
                        }
                    }
                    if compact_pill(ui, lang("Копировать", "Copy"), 136., false).clicked()
                    {
                        ctx.copy_text(data.into());
                        *message = Some(Ok("Конфигурация AWG скопирована."));
                        close = true;
                    }
                    if compact_pill(
                        ui,
                        &format!("{} .{ext}", lang("Скачать", "Save")),
                        142.,
                        false,
                    )
                    .clicked()
                    {
                        match save_awg(ext, data) {
                            Ok(true) => {
                                *message = Some(Ok(lang(
                                    "Файл конфигурации сохранён.",
                                    "Configuration file saved.",
                                )));
                                close = true;
                            }
                            Ok(false) => {}
                            Err(e) => *message = Some(Err(e)),
                        }
                    }
                });
                close
            });
        modal.inner || modal.should_close()
    }
}
#[cfg(windows)]
pub(super) fn save_awg(ext: &str, data: &str) -> Result<bool, String> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let filter: Vec<_> = format!("AWG (*.{ext})\0*.{ext}\0\0")
        .encode_utf16()
        .collect();
    let suffix: Vec<_> = ext.encode_utf16().chain(Some(0)).collect();
    let mut path: Vec<_> = format!("AmneziaWG.{ext}").encode_utf16().collect();
    path.resize(32768, 0);
    let mut dlg = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrDefExt: suffix.as_ptr(),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        Flags: OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    if unsafe { GetSaveFileNameW(&mut dlg) } == 0 {
        let err = unsafe { CommDlgExtendedError() };
        return if err == 0 {
            Ok(false)
        } else {
            Err(format!("Windows: {err}"))
        };
    }
    let end = path.iter().position(|&x| x == 0).unwrap_or(path.len());
    std::fs::write(std::ffi::OsString::from_wide(&path[..end]), data).map_err(|e| e.to_string())?;
    Ok(true)
}
#[cfg(not(windows))]
pub(super) fn save_awg(ext: &str, data: &str) -> Result<bool, String> {
    use std::io::Write;

    let dir = std::path::PathBuf::from(std::env::var_os("HOME").ok_or("HOME")?).join("Downloads");
    tempfile::Builder::new()
        .prefix("AmneziaWG-")
        .suffix(&format!(".{ext}"))
        .tempfile_in(dir)
        .and_then(|mut f| {
            f.write_all(data.as_bytes())?;
            f.keep()?;
            Ok(true)
        })
        .map_err(|e: std::io::Error| e.to_string())
}
#[test]
fn amnezia_qr_at_byte_capacity() {
    let codec = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let mut seed = 6u32;
    let raw: Vec<u8> = (0..195)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        })
        .collect();
    let frames = qr_frames(&format!("vpn://{}", codec.encode(raw))).unwrap();
    assert_eq!(frames[0].len(), 271);
    assert!(qr_bitmap(&frames[0], qr_version(&frames).unwrap()).is_some());
}

#[test]
fn pool_attachment_survives_share_and_import() {
    let raw="[Interface]\nAddress = 10.1.1.1/32\n[Peer]\nEndpoint = example.org:1234\n# 22-pool=YWJjZA==";
    let link = amnezia_link("Pool", raw).unwrap();
    assert_eq!(crate::awg_import::decode(&link).unwrap(), raw);
}

#[test]
fn share_round_trip() {
    let config="[Interface]\nPrivateKey = test==\nAddress = 10.1.1.1/32\nDNS = 1.1.1.1, 1.0.0.1\n[Peer]\nPublicKey = abc=\nEndpoint = example.org:1234";
    let link = amnezia_link("Телефон", config).unwrap();
    assert_eq!(crate::awg_import::decode(&link).unwrap(), config);
    assert_eq!(qr_frames(config).unwrap(), [config]);
    let codec = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    for raw in [codec.decode(&link[6..]).unwrap(), vec![1; 851]] {
        let chunks = qr_frames(&format!("vpn://{}", codec.encode(&raw))).unwrap();
        let mut out = Vec::new();
        for (i, s) in chunks.iter().enumerate() {
            let frame = codec.decode(s).unwrap();
            assert_eq!(&frame[..4], &[7, 192, chunks.len() as u8, i as u8]);
            assert_eq!(&frame[4..8], &((frame.len() - 8) as u32).to_be_bytes());
            out.extend_from_slice(&frame[8..]);
            let version = qr_version(&chunks).unwrap();
            assert_eq!(
                qr_bitmap(s, version).unwrap().size,
                qr_bitmap(&chunks[0], version).unwrap().size
            );
        }
        assert_eq!(out, raw);
    }
}

pub(super) fn lang<'a>(ru: &'a str, en: &'a str) -> &'a str {
    if ENGLISH.get() {
        en
    } else {
        ru
    }
}

#[derive(Deserialize)]
struct Peer {
    id: String,
    name: String,
    ip: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Reply {
    containers: Vec<String>,
    container: String,
    port: u16,
    peers: Vec<Peer>,
    config: Option<String>,
    key: String,
    revision: String,
    device_name: Option<String>,
}

fn request(owner: &SavedProfile, args: serde_json::Value) -> Result<Reply, String> {
    tracked_request(owner, args, None)
}

fn tracked_request(
    owner: &SavedProfile,
    args: serde_json::Value,
    progress: Option<crate::invites::SetupProgress>,
) -> Result<Reply, String> {
    if !owner.manages_server() {
        return Err("AWG: требуется SSH-профиль root.".into());
    }
    let payload = STANDARD.encode(args.to_string());
    let command = format!("python3 -I -B - {payload}");
    crate::invites::exchange_tracked(
        &owner.connection,
        owner.authentication == Authentication::Password,
        Client::connection_secret(owner)?,
        (&command, include_str!("../server/awg.py")),
        if args["action"] == "setup" { 900 } else { 60 },
        false,
        progress,
    )
}

fn make_profile(
    owner: &SavedProfile,
    name: String,
    reply: &mut Reply,
) -> Result<SavedProfile, String> {
    let host = &owner.connection.server;
    let endpoint = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.clone()
    };
    let config = reply
        .config
        .take()
        .ok_or("AWG: missing configuration")?
        .replace("{host}", &endpoint);
    let server = crate::awg::validate(&config)?;
    let secret = crate::credentials::encrypt(&config).map_err(|e| e.to_string())?;
    Ok(SavedProfile {
        awg_peer: Some(crate::profiles::AwgPeer {
            host: host.clone(),
            container: reply.container.clone(),
            public_key: reply.key.clone(),
        }),
        mode: Mode::Awg,
        name,
        connection: crate::tunnel::Profile {
            server,
            user: "AWG".into(),
            ..Default::default()
        },
        encrypted_secret: Some(secret),
        ..Default::default()
    })
}

pub(super) fn undo_pool_peer(
    owner: &SavedProfile,
    container: &str,
    key: &str,
) -> Result<(), String> {
    request(
        owner,
        json!({"action":"revoke","container":container,"id":key}),
    )
    .map(|_| ())
}

pub(super) fn pool_peer(
    owner: &SavedProfile,
    container: &str,
    name: String,
) -> Result<(String, String), String> {
    let prepared = request(
        owner,
        json!({"action":"create","container":container,"name":name}),
    )?;
    let key = prepared.key.clone();
    let (_, profile) = register(owner, name, prepared)?;
    Ok((key, Client::connection_secret(&profile)?))
}

pub(super) fn cascade_peer(
    owner: &SavedProfile,
    container: &str,
    name: String,
) -> Result<String, String> {
    let prepared = request(
        owner,
        json!({"action":"create","container":container,"name":name}),
    )?;
    let (_, profile) = register(owner, name, prepared)?;
    Client::connection_secret(&profile)
}

fn register(
    owner: &SavedProfile,
    name: String,
    mut prepared: Reply,
) -> Result<(Reply, SavedProfile), String> {
    let profile = make_profile(owner, name, &mut prepared)?;
    let reply = request(
        owner,
        json!({
            "action": "register", "name": profile.name, "id": prepared.key,
            "revision": prepared.revision, "container": prepared.container
        }),
    )?;
    Ok((reply, profile))
}

pub(super) struct Setup {
    owner: SavedProfile,
    pub(super) profile: SavedProfile,
    reply: Reply,
}

#[cfg(windows)]
fn device_os() -> String {
    let query = |value: &str| {
        let out = crate::diagnostics::launch(crate::tunnel::system_program("reg.exe").ok()?)
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                "/v",
                value,
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        Some(
            String::from_utf8_lossy(&out.stdout)
                .split_once("REG_SZ")?
                .1
                .trim()
                .to_owned(),
        )
    };
    let product = query("ProductName").unwrap_or_default();
    if product.starts_with("Windows Server") {
        return product;
    }
    match query("CurrentBuildNumber").and_then(|b| b.parse::<u32>().ok()) {
        Some(22000..) => "Windows 11".into(),
        Some(10240..) => "Windows 10".into(),
        _ => "Windows".into(),
    }
}

#[cfg(target_os = "macos")]
fn device_os() -> String {
    std::process::Command::new("/usr/bin/sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|v| v.trim().split('.').next()?.parse::<u32>().ok())
        .map_or_else(|| "macOS".into(), |major| format!("macOS {major}"))
}

pub(super) fn setup(
    owner: SavedProfile,
    progress: crate::invites::SetupProgress,
    existing: Option<String>,
) -> Result<Setup, String> {
    let device = format!("Admin 22SSH ({})", device_os());
    let action = if existing.is_some() {
        "create"
    } else {
        "setup"
    };
    let reply = tracked_request(
        &owner,
        json!({"action":action,"name":device,"container":existing,"auto_name":true}),
        Some(progress),
    )?;
    let name = reply.device_name.clone().unwrap_or(device);
    let (reply, mut profile) = register(&owner, name, reply)?;
    profile.name = owner.name.clone();
    Ok(Setup {
        owner,
        profile,
        reply,
    })
}

pub(super) fn save_pair(client: &mut Client, setup: Setup) -> Result<Manager, String> {
    let Setup {
        owner,
        profile,
        reply,
    } = setup;
    let host = owner.connection.server.clone();
    let mut updated = client.profiles.clone();
    updated.attach_method(owner, profile, client.keep_selection_on_insert);
    client.store(updated)?;
    client.load_selection();
    Ok(Manager {
        host,
        reply: Some(reply),
        ..Default::default()
    })
}

type Job = JoinHandle<Result<(Reply, Option<SavedProfile>, Option<String>), String>>;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Create,
    Rename,
    Rotate,
    Revoke,
}

struct Dialog {
    action: Action,
    key: String,
    name: String,
    ip: String,
}

#[derive(Default)]
pub(super) struct Manager {
    share: Option<Share>,
    requested: bool,
    host: String,
    job: Option<Job>,
    reply: Option<Reply>,
    dialog: Option<Dialog>,
    message: Option<Result<&'static str, String>>,
    success: Option<&'static str>,
}

fn local_peer<'a>(
    profiles: &'a [SavedProfile],
    host: &str,
    container: &str,
    key: &str,
) -> Option<(usize, &'a SavedProfile)> {
    profiles
        .iter()
        .enumerate()
        .flat_map(|(i, p)| {
            std::iter::once(p)
                .chain(&p.methods)
                .map(move |method| (i, method))
        })
        .find(|(_, p)| {
            p.awg_peer.as_ref().is_some_and(|peer| {
                peer.host.eq_ignore_ascii_case(host)
                    && peer.container == container
                    && peer.public_key == key
            })
        })
}

fn rotation_path(directory: &std::path::Path, key: &str) -> std::path::PathBuf {
    let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(key);
    directory.join(format!("awg-rotation-{encoded}.json"))
}

#[derive(serde::Serialize, Deserialize)]
struct Rotation {
    previous: String,
    profile: SavedProfile,
}

#[cfg(test)]
#[test]
fn rotation_replay_preserves_profile_and_same_named_peer() {
    let make = |key: &str| SavedProfile {
        mode: Mode::Awg,
        name: "Office".into(),
        awg_peer: Some(crate::profiles::AwgPeer {
            host: "example.org".into(),
            container: "amnezia-awg2".into(),
            public_key: key.into(),
        }),
        encrypted_secret: Some(key.as_bytes().to_vec()),
        ..Default::default()
    };
    let mut original = make("old");
    original.adapter_id = Some(42);
    original.ipv4_routing.cidrs = "192.0.2.0/24".into();
    let mut profiles = crate::Profiles {
        servers: Vec::new(),
        issued_awg: Vec::new(),
        entries: vec![make("other"), original.clone()],
        selected: Some(1),
    };
    for _ in 0..2 {
        Rotation {
            previous: "old".into(),
            profile: make("new"),
        }
        .apply(&mut profiles)
        .unwrap();
    }
    assert_eq!(profiles.entries.len(), 2);
    assert!(profiles.entries[0] == make("other"));
    let saved = &profiles.entries[1];
    assert!(saved.awg_peer == make("new").awg_peer);
    assert_eq!(saved.encrypted_secret, make("new").encrypted_secret);
    assert_eq!(saved.adapter_id, original.adapter_id);
    assert!(saved.ipv4_routing == original.ipv4_routing);
    for (old, new) in [
        ("remote", "first"),
        ("first", "second"),
        ("first", "second"),
    ] {
        Rotation {
            previous: old.into(),
            profile: make(new),
        }
        .apply(&mut profiles)
        .unwrap();
    }
    assert_eq!(profiles.entries.len(), 2);
    assert_eq!(profiles.selected, Some(1));
    assert!(profiles.issued_awg == vec![make("second")]);
    let restored: crate::Profiles =
        serde_json::from_slice(&serde_json::to_vec(&profiles).unwrap()).unwrap();
    assert_eq!(restored.entries.len(), 2);
    assert!(restored.issued_awg == profiles.issued_awg);
}

impl Rotation {
    fn apply(self, profiles: &mut crate::Profiles) -> Result<(), String> {
        let peer = self
            .profile
            .awg_peer
            .as_ref()
            .ok_or("AWG: invalid rotation")?;
        let find = |items: &[SavedProfile], key: &str| {
            local_peer(items, &peer.host, &peer.container, key).map(|(i, _)| i)
        };
        if find(&profiles.entries, &peer.public_key).is_some()
            || find(&profiles.issued_awg, &peer.public_key).is_some()
        {
            return Ok(());
        }
        if let Some(index) = find(&profiles.entries, &self.previous) {
            let base = &mut profiles.entries[index];
            let existing = if base.awg_peer.as_ref().is_some_and(|p| {
                p.public_key == self.previous
                    && p.container == peer.container
                    && p.host.eq_ignore_ascii_case(&peer.host)
            }) {
                base
            } else {
                let slot = find(&base.methods, &self.previous).ok_or("AWG: peer missing")?;
                &mut base.methods[slot]
            };
            existing.awg_peer = self.profile.awg_peer;
            existing.encrypted_secret = self.profile.encrypted_secret;
            existing.connection = self.profile.connection;
        } else {
            if let Some(index) = find(&profiles.issued_awg, &self.previous) {
                profiles.issued_awg[index] = self.profile;
            } else {
                profiles.issued_awg.push(self.profile);
            }
        }
        Ok(())
    }
}

fn rotate(
    owner: &SavedProfile,
    name: String,
    previous: String,
    mut prepared: Reply,
    directory: &std::path::Path,
) -> Result<Reply, String> {
    let profile = make_profile(owner, name, &mut prepared)?;
    let rotation = Rotation { previous, profile };
    // Persist the encrypted config before the server replaces the old key.
    // A refresh can finish the local update if the SSH response is lost.
    let path = rotation_path(directory, &prepared.key);
    let mut temporary = tempfile::NamedTempFile::new_in(directory).map_err(|e| e.to_string())?;
    serde_json::to_writer(temporary.as_file_mut(), &rotation).map_err(|e| e.to_string())?;
    temporary.as_file().sync_all().map_err(|e| e.to_string())?;
    temporary
        .persist_noclobber(path)
        .map_err(|e| e.to_string())?;
    request(
        owner,
        json!({"action":"replace","container":prepared.container,
        "previous":rotation.previous,"id":prepared.key,"revision":prepared.revision}),
    )
}

fn save_results(
    client: &mut Client,
    host: &str,
    reply: &Reply,
    profile: Option<SavedProfile>,
    revoked: Option<String>,
) -> Result<bool, String> {
    let directory = client.directory.as_ref().map_err(Clone::clone)?;
    let mut updated = client.profiles.clone();
    let updated_count_removed = revoked.is_some();
    if let Some(key) = revoked {
        if let Some((i, _)) = local_peer(&updated.issued_awg, host, &reply.container, &key) {
            updated.issued_awg.remove(i);
        }
    }
    let mut completed = Vec::new();
    for peer in &reply.peers {
        let path = rotation_path(directory, &peer.id);
        if !path.is_file() {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        let rotation: Rotation = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if rotation.profile.awg_peer.as_ref().is_some_and(|p| {
            p.host.eq_ignore_ascii_case(host)
                && p.container == reply.container
                && p.public_key == peer.id
        }) {
            rotation.apply(&mut updated)?;
            completed.push(path);
        }
    }
    if let Some(profile) = profile {
        updated.issued_awg.push(profile);
    }
    if completed.is_empty() && updated.issued_awg.len() == client.profiles.issued_awg.len() {
        return Ok(false);
    }
    client.store(updated)?;
    if !client.editing && !completed.is_empty() {
        if let Some(i) = client.profiles.selected {
            let saved = &client.profiles.entries[i];
            client.draft.methods.clone_from(&saved.methods);
            if saved.awg_peer.is_some() {
                client.draft.awg_peer.clone_from(&saved.awg_peer);
                client
                    .draft
                    .encrypted_secret
                    .clone_from(&saved.encrypted_secret);
                client.draft.connection.clone_from(&saved.connection);
            }
        }
    }
    for path in &completed {
        let _ = std::fs::remove_file(path);
    }
    client.report(
        Ok(()),
        Some(if updated_count_removed {
            lang("Доступ отозван.", "Access revoked.")
        } else if completed.is_empty() {
            "Профиль сохранён."
        } else {
            "Конфигурация обновлена."
        }),
    );
    Ok(true)
}

fn icon(ui: &mut Ui, label: &str, color: Color32) -> Response {
    let (rect, response) = icon_button(ui, label, color == error_color());
    paint_action_icon(ui, rect.center(), label, color);
    response
}

pub(super) fn profile_share_button(ui: &mut Ui) -> Response {
    let button = if ui.available_width() >= 152. {
        compact_pill(ui, "Поделиться", 152., false)
    } else {
        icon(ui, "Поделиться", text_color())
    };
    button.on_hover_text(lang(
        "Включает приватный ключ устройства",
        "Includes the device private key",
    ))
}

impl Manager {
    pub(super) fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub(super) fn poll(&mut self, ctx: &egui::Context, client: &mut Client) -> bool {
        if let Some(result) = self.message.take() {
            match result {
                Ok(text) => client.report(Ok(()), Some(text)),
                Err(error) => client.report(Err(error), None),
            }
        }
        let Some(job) = &self.job else { return false };
        if !job.is_finished() || client.editing {
            ctx.request_repaint_after(Duration::from_millis(150));
            return false;
        }
        let result = self
            .job
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err("AWG: SSH interrupted".into()));
        let result = result.and_then(|(reply, profile, revoked)| {
            self.reply = Some(reply);
            save_results(
                client,
                &self.host,
                self.reply.as_ref().unwrap(),
                profile,
                revoked,
            )
        });
        let success = self.success.take();
        match result {
            Ok(saved) => {
                if !saved {
                    client.report(Ok(()), success);
                }
                saved
            }
            Err(error) => {
                client.report(Err(error), None);
                false
            }
        }
    }

    fn share_dialog(&mut self, ui: &mut Ui) {
        if self
            .share
            .as_mut()
            .is_some_and(|s| s.show(ui.ctx(), &mut self.message))
        {
            self.share = None;
        }
    }

    pub(super) fn share_profile(&mut self, ui: &mut Ui, profile: &SavedProfile) {
        if profile_share_button(ui).clicked() {
            match Client::connection_secret(profile) {
                Ok(config) => self.share = Some(Share::new(&profile.name, config)),
                Err(error) => self.message = Some(Err(error)),
            }
        }
        self.share_dialog(ui);
    }

    pub(super) fn preview_users(&self, ui: &mut Ui, host: &str) {
        ui.label(RichText::new("AmneziaWG").size(16.).strong());
        if let Some(reply) = self.reply.as_ref().filter(|_| self.host == host) {
            for peer in reply.peers.iter().take(12) {
                user_table_row(ui, false, |ui| {
                    ui.strong(&peer.name);
                    ui.colored_label(muted(), &peer.ip);
                });
            }
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, client: &Client, owner: &SavedProfile, users: bool) {
        let busy = self.job.is_some();
        if busy && (self.reply.is_none() || self.host != owner.connection.server) {
            ui.horizontal(|ui| {
                activity(ui);
                status_light(
                    ui,
                    Signal::Pending,
                    lang("Запрос к серверу…", "Contacting server…"),
                );
                ui.colored_label(muted(), &self.host);
            });
            return;
        }
        if self.host != owner.connection.server {
            *self = Self {
                host: owner.connection.server.clone(),
                ..Default::default()
            };
        }
        let current = client.draft.awg_peer.as_ref();
        let mut container = self
            .reply
            .as_ref()
            .map(|r| r.container.clone())
            .or_else(|| current.map(|p| p.container.clone()))
            .unwrap_or_default();
        let mut action = None;
        let mut id = String::new();
        let mut name = String::new();
        let empty = self.reply.as_ref().is_some_and(|r| r.containers.is_empty());
        action_row(ui, |ui| {
            ui.label(RichText::new("AmneziaWG").size(16.).strong());
            if let Some(reply) = &self.reply {
                if !empty {
                    badge(ui, &reply.peers.len().to_string(), false);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.reply.is_none() {
                    if (users && !self.requested)
                        || compact_pill(
                            ui,
                            if users {
                                lang("Повторить", "Retry")
                            } else {
                                lang("Управление", "Manage")
                            },
                            136.,
                            false,
                        )
                        .clicked()
                    {
                        action = Some("list");
                    }
                } else {
                    if ui
                        .add_enabled_ui(!busy, |ui| {
                            compact_pill(
                                ui,
                                if empty {
                                    "Настроить сервер"
                                } else {
                                    "Добавить"
                                },
                                if empty { 172. } else { 120. },
                                true,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        self.dialog = Some(Dialog {
                            action: Action::Create,
                            key: String::new(),
                            name: String::new(),
                            ip: String::new(),
                        });
                    }
                    if refresh_button(ui, busy).clicked() {
                        self.success = Some(lang(
                            "Список пользователей обновлён.",
                            "User list refreshed.",
                        ));
                        action = Some("list");
                    }
                }
            });
        });
        if let Some(reply) = &self.reply {
            if busy {
                ui.disable();
            }
            if empty {
                status_light(
                    ui,
                    Signal::Offline,
                    lang("AmneziaWG не установлен", "AmneziaWG not installed"),
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    status_light(ui, Signal::Online, lang("Настроен", "Configured")).on_hover_text(
                        lang("По данным последней проверки", "Based on the last check"),
                    );
                    if reply.containers.len() > 1 {
                        let choices: Vec<_> = reply
                            .containers
                            .iter()
                            .enumerate()
                            .map(|(i, c)| (i, c.as_str(), 128.))
                            .collect();
                        let selected = reply
                            .containers
                            .iter()
                            .position(|c| c == &container)
                            .unwrap_or(0);
                        if let Some(i) = selection_group(ui, "awg-containers", selected, &choices) {
                            container.clone_from(&reply.containers[i]);
                            action = Some("list");
                        }
                    } else {
                        ui.colored_label(muted(), &container);
                    }
                    ui.colored_label(muted(), format!("·  UDP {}", reply.port));
                });
                ui.add_space(4.);
                if reply.peers.is_empty() {
                    ui.colored_label(muted(), lang("Пока нет пользователей", "No users yet"));
                }
                let changes = RowChange::track(
                    ui,
                    ("awg", &self.host, &container),
                    reply.peers.iter().map(|p| egui::Id::new(&p.id)),
                );
                for (i, peer) in reply.peers.iter().enumerate() {
                    changes.gap(ui, i, 60.);
                    let local = local_peer(
                        &client.profiles.entries,
                        &self.host,
                        &reply.container,
                        &peer.id,
                    );
                    let shareable = local.or_else(|| {
                        local_peer(
                            &client.profiles.issued_awg,
                            &self.host,
                            &reply.container,
                            &peer.id,
                        )
                    });
                    let selected = current
                        .is_some_and(|p| p.public_key == peer.id && p.container == reply.container);
                    ui.push_id(&peer.id, |ui| {
                        user_table_row(ui,selected || changes.entering(i)>0.,|ui| {
                        ui.allocate_ui_with_layout(vec2(ui.available_width(),40.), Layout::left_to_right(Align::Center), |ui| {
                            let width=(ui.available_width()-184.).max(80.);
                            ui.allocate_ui_with_layout(vec2(width,40.),Layout::top_down(Align::Min),|ui|{
                                ui.spacing_mut().item_spacing.y=3.;
                                let label=compact_name(ui.painter(),&peer.name,width-4.,14.);
                                ui.add(egui::Label::new(RichText::new(label).size(14.).strong()
                                    .color(if selected {mint()} else {text_color()})).truncate())
                                    .on_hover_text(&peer.name);
                                let address=if selected {format!("{} · {}",peer.ip,lang("Этот профиль","This profile"))}else{peer.ip.clone()};
                                ui.add(egui::Label::new(RichText::new(address).monospace().size(12.).color(muted())).truncate());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let mut open = |action| {
                                    self.dialog = Some(Dialog {
                                        action,
                                        key: peer.id.clone(),
                                        name: peer.name.clone(),
                                        ip: peer.ip.clone(),
                                    })
                                };
                                if icon(ui, "Отозвать", error_color()).clicked() {
                                    open(Action::Revoke);
                                }
                                let unlocked =
                                    local.is_none_or(|(index, _)| client.can_edit_profile(index));
                                if ui
                                    .add_enabled_ui(unlocked, |ui| {
                                        icon(ui, "Пересоздать конфигурацию", text_color())
                                    })
                                    .inner
                                    .on_disabled_hover_text(lang(
                                        "Сначала отключите профиль",
                                        "Disconnect the profile first",
                                    ))
                                    .clicked()
                                {
                                    open(Action::Rotate);
                                }
                                if icon(ui, "Переименовать", text_color()).clicked() {
                                    open(Action::Rename);
                                }
                                if let Some((_, profile)) = shareable {
                                    if icon(ui, "Поделиться", text_color()).clicked()
                                    {
                                        match Client::connection_secret(profile) {
                                            Ok(config) => {
                                                self.share = Some(Share::new(&peer.name, config));
                                            }
                                            Err(error) => self.message = Some(Err(error)),
                                        }
                                    }
                                } else {
                                    ui.add_enabled_ui(false, |ui| icon(ui,"Поделиться",muted())).inner.on_disabled_hover_text(lang("Нет локального ключа. Сначала пересоздайте конфигурацию.","No local key. Regenerate the configuration first."));
                                }
                            });
                        });
                        });
                    });
                }
                changes.gap(ui, reply.peers.len(), 60.);
            }
        }
        self.share_dialog(ui);
        if let Some(dialog) = &mut self.dialog {
            let response = crate::ui::animated_modal(ui.ctx(), egui::Id::new("awg-peer-dialog")).frame(dialog_frame()).show(ui.ctx(), |ui| {
                ui.set_width(374.);
                ui.spacing_mut().item_spacing.y = 12.;
                let (title, confirm, operation) = match dialog.action {
                    Action::Create if empty => ("Настроить сервер", "Настроить AWG", "setup"),
                    Action::Create => ("Добавить пользователя","Добавить","create"),
                    Action::Rename => ("Переименовать","Сохранить","rename"),
                    Action::Rotate => ("Пересоздать конфигурацию","Пересоздать","rotate"),
                    Action::Revoke => ("Отозвать","Отозвать","revoke"),
                };
                let icon = match dialog.action {
                    Action::Create => "Добавить",
                    Action::Rename => "Редактировать",
                    Action::Rotate => "Пересоздать конфигурацию",
                    Action::Revoke => "Отозвать",
                };
                dialog_title(ui,tr(title),icon);
                if empty {
                    ui.label(lang("Установим Docker и AmneziaWG. UDP-порт выберется автоматически.", "Install Docker and AmneziaWG with an automatically assigned UDP port."));
                }
                let editing = matches!(dialog.action, Action::Create | Action::Rename);
                if editing {
                    field(ui,"Имя устройства",&mut dialog.name,"AmneziaWG",false);
                } else {
                    ui.strong(format!("{} · {}",dialog.name,dialog.ip));
                    ui.label(if dialog.action == Action::Rotate {
                        lang("Старый ключ перестанет работать. Имя и IP сохранятся. Новый конфиг будет доступен через «Поделиться».",
                            "The old key will stop working. The name and IP stay the same. Use Share to export the new configuration.")
                    } else { lang("Устройство потеряет доступ к серверу.","The device will lose access to the server.") });
                }
                crate::ui::right_actions(ui, |ui| {
                    let enabled = !editing || (!dialog.name.trim().is_empty() && dialog.name.trim().chars().count() <= 64);
                    let clicked = ui.add_enabled_ui(enabled, |ui| {
                        if dialog.action == Action::Revoke {danger_pill(ui,confirm)}
                        else {compact_pill(ui,confirm,160.,true)}
                    }).inner.clicked();
                    if clicked {
                        action = Some(operation);
                        id.clone_from(&dialog.key);
                        name = dialog.name.trim().to_owned();
                    }
                    compact_pill(ui,"Отмена",102.,false).clicked()
                }).inner
            });
            if response.inner || response.should_close() || action.is_some() {
                self.dialog = None;
            }
        }
        if let Some(action) = action {
            self.requested = true;
            if action == "rename" {
                self.success = Some(lang("Пользователь переименован.", "User renamed."));
            }
            let owner = owner.clone();
            let directory = client.directory.clone();
            self.job = Some(thread::spawn(move || {
                let args = if action == "rotate" {
                    json!({"action":action,"container":container,"previous":id})
                } else {
                    json!({"action":action,"container":container,"name":name,"id":id})
                };
                let reply = request(&owner, args)?;
                if action == "rotate" {
                    return Ok((rotate(&owner, name, id, reply, &directory?)?, None, None));
                }
                if matches!(action, "create" | "setup") {
                    let (reply, profile) = register(&owner, name, reply)?;
                    return Ok((reply, Some(profile), None));
                }
                Ok((reply, None, (action == "revoke").then_some(id)))
            }));
            ui.ctx().request_repaint();
        }
    }
}
