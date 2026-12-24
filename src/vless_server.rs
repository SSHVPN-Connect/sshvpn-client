use super::*;
use crate::SavedProfile;
use base64::{engine::general_purpose::STANDARD, Engine};

const MODES: [(&str, &str); 6] = [
    ("tcp-reality", "TCP + REALITY + Vision"),
    ("xhttp-reality", "XHTTP + REALITY"),
    ("xhttp-tls", "XHTTP + TLS"),
    ("ws-tls", "WebSocket + TLS"),
    ("grpc-reality", "gRPC + REALITY"),
    ("httpupgrade-tls", "HTTPUpgrade + TLS"),
];

pub(super) struct Form {
    mode: usize,
    domain: String,
    port: String,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            mode: 0,
            domain: String::new(),
            port: "443".into(),
        }
    }
}

impl Form {
    pub fn fields(&mut self, ui: &mut Ui) {
        let label = format!(
            "{} · {} · TCP {}",
            tr("Транспорт VLESS"),
            MODES[self.mode].1,
            self.port
        );
        egui::CollapsingHeader::new(RichText::new(label).strong())
            .id_salt("vless-parameters")
            .default_open(true)
            .show(ui, |ui| self.parameters(ui));
    }

    fn parameters(&mut self, ui: &mut Ui) {
        dropdown::list_picker(
            ui,
            "vless-transport",
            &MODES.map(|(_, label)| label.to_owned()),
            &mut self.mode,
        );
        ui.add_space(8.);
        let tls = MODES[self.mode].0.ends_with("-tls");
        ui.columns(2, |cols| {
            field(
                &mut cols[0],
                if tls {
                    "Домен сертификата"
                } else {
                    "Домен REALITY (SNI)"
                },
                &mut self.domain,
                "example.org",
                false,
            );
            field(&mut cols[1], "Порт TCP", &mut self.port, "443", false);
        });
        ui.add_space(4.);
        ui.label(
            RichText::new(tr(if tls {
                "Нужны fullchain.pem и privkey.pem в /etc/letsencrypt/live/<домен>/."
            } else {
                "Укажите адрес отдельного сайта с TLS 1.3 и HTTP/2 на порту 443."
            }))
            .color(muted())
            .size(12.),
        );
    }

    pub fn start(
        &self,
        owner: SavedProfile,
        secret: String,
        progress: crate::invites::SetupProgress,
        existing: Option<String>,
    ) -> Result<JoinHandle<Result<SavedProfile, String>>, String> {
        if owner.name.trim().is_empty() {
            return Err("Enter a profile name.".into());
        }
        if owner.authentication == Authentication::Password && secret.is_empty() {
            return Err(tr("Введите пароль SSH").into());
        }
        if secret.contains(['\r', '\n', '\0']) {
            return Err("Invalid characters in SSH password or passphrase.".into());
        }
        if !owner.manages_server() {
            return Err(tr("Для установки VLESS нужен root.").into());
        }
        let host = owner.connection.server.trim_end_matches('.');
        let data = if let Some(name) = existing {
            serde_json::json!({"host":host,"existing":name})
        } else {
            self.parameters_json(host)?
        };
        let command = format!("python3 -I -B - {}", STANDARD.encode(data.to_string()));
        Ok(thread::spawn(move || {
            #[derive(serde::Deserialize)]
            struct Reply {
                link: String,
            }
            let reply: Reply = crate::invites::exchange_tracked(
                &owner.connection,
                owner.authentication == Authentication::Password,
                secret,
                (&command, include_str!("../server/vless.py")),
                900,
                false,
                Some(progress),
            )?;
            if !reply.link.starts_with("vless://") {
                return Err("Invalid VLESS response".into());
            }
            crate::vless::prepare(
                SavedProfile {
                    name: owner.name,
                    mode: Mode::Vless,
                    ..Default::default()
                },
                &reply.link,
            )
        }))
    }

    fn parameters_json(&self, host: &str) -> Result<serde_json::Value, String> {
        let domain = self.domain.trim().to_ascii_lowercase();
        if domain.len() > 253
            || !domain.contains('.')
            || domain.split('.').any(|s| {
                s.is_empty()
                    || s.len() > 63
                    || s.starts_with('-')
                    || s.ends_with('-')
                    || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            })
            || domain
                .rsplit('.')
                .next()
                .unwrap()
                .bytes()
                .all(|c| c.is_ascii_digit())
        {
            return Err(tr("Укажите домен без протокола и порта.").into());
        }
        let port = self
            .port
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|p| *p > 0 && *p != 22)
            .ok_or(tr("Укажите свободный порт TCP от 1 до 65535, кроме 22."))?;
        let mode = MODES[self.mode].0;
        if mode.ends_with("-reality") && port == 443 && host.eq_ignore_ascii_case(&domain) {
            return Err(tr("Для REALITY укажите отдельный сайт.").into());
        }
        Ok(serde_json::json!({"host":host,"port":port,"mode":mode,"domain":domain}))
    }
}

#[test]
fn all_server_transports_have_client_support() {
    for (mode, _) in MODES {
        let (network, security) = mode.split_once('-').unwrap();
        let mut uri=format!("vless://11111111-2222-4333-8444-555555555555@node.test:443?type={network}&encryption=none&security={security}&sni=host.test");
        if security == "reality" {
            uri.push_str(
                "&pbk=AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA&sid=1234567890abcdef&fp=chrome",
            );
        } else {
            uri.push_str(if network == "xhttp" {
                "&alpn=h2"
            } else {
                "&alpn=http%2F1.1"
            });
        }
        match network {
            "tcp" => uri.push_str("&flow=xtls-rprx-vision"),
            "grpc" => uri.push_str("&serviceName=vless"),
            _ => uri.push_str("&path=%2Fvless&host=host.test"),
        }
        if network == "xhttp" {
            uri.push_str("&mode=auto");
            let (node, secret) = crate::vless::xray::xhttp(&uri).expect(mode);
            assert!(crate::vless::xray::node(&secret).unwrap() == node);
        } else {
            crate::vless::configuration(&uri, &[], false).expect(mode);
        }
    }
}
