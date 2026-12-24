mod access;
mod methods;
mod selection;
pub(crate) use selection::ConnectionMethod;
mod vault;
use crate::tunnel::Profile;
pub(crate) use methods::same_server;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AwgPeer {
    pub host: String,
    pub container: String,
    pub public_key: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred: Option<PreferredMethod>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<SavedProfile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openflux_host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openflux_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openflux_secret: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub awg_peer: Option<AwgPeer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter_id: Option<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<crate::vless::Subscription>,
    pub name: String,
    pub connection: Profile,
    pub mode: Mode,
    pub authentication: Authentication,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encrypted_secret: Option<Vec<u8>>,
    #[serde(default)]
    pub ipv4_routing: Ipv4Routing,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteSite {
    pub name: String,
    pub networks: Vec<String>,
    #[serde(default)]
    pub iplist: bool,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ipv4Routing {
    pub split: bool,
    pub cidrs: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sites: Vec<RouteSite>,
    #[serde(default)]
    pub by_application: bool,
    #[serde(default)]
    pub exclude_ru: bool,
    #[serde(default)]
    pub applications: Vec<PathBuf>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Ipv4Prefix {
    network: Ipv4Addr,
    length: u8,
}

impl Ipv4Prefix {
    pub fn parse(entry: &str) -> Option<Self> {
        let (address, length) = entry.split_once('/').unwrap_or((entry, "32"));
        let address = address.parse::<Ipv4Addr>().ok()?;
        let length = length.parse::<u8>().ok().filter(|n| (1..=32).contains(n))?;
        let network = Ipv4Addr::from(u32::from(address) & (u32::MAX << (32 - length)));
        Some(Self { network, length })
    }

    pub fn parts(self) -> (Ipv4Addr, u8) {
        (self.network, self.length)
    }

    #[cfg(any(windows, test))]
    pub fn contains(self, address: Ipv4Addr) -> bool {
        let mask = u32::MAX << (32 - self.length);
        u32::from(address) & mask == u32::from(self.network)
    }

    #[cfg(any(windows, test))]
    pub fn is_host(self) -> bool {
        self.length == 32
    }
}

impl std::fmt::Display for Ipv4Prefix {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(output, "{}/{}", self.network, self.length)
    }
}

pub const MAX_APPS: usize = 256;
pub const MAX_ROUTES: usize = 1024;

impl Ipv4Routing {
    pub fn application_paths(&self) -> Result<Vec<String>, String> {
        if self.applications.len() > MAX_APPS {
            return Err(format!("Можно выбрать не более {MAX_APPS} приложений."));
        }
        if self.applications.is_empty() {
            return Err("Добавьте хотя бы один исполняемый файл (.exe).".into());
        }
        self.applications
            .iter()
            .map(|path| {
                let valid = path.is_absolute()
                    && path
                        .extension()
                        .and_then(|part| part.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
                if !valid || !path.is_file() {
                    return Err(format!("Приложение недоступно: {}", path.display()));
                }
                let canonical = path
                    .canonicalize()
                    .map_err(|error| format!("{}: {error}", path.display()))?;
                let canonical = canonical
                    .to_str()
                    .ok_or("Путь к приложению содержит неподдерживаемые символы.")?;
                let path = if let Some(unc) = canonical.strip_prefix(r"\\?\UNC\") {
                    format!(r"\\{unc}")
                } else {
                    canonical
                        .strip_prefix(r"\\?\")
                        .unwrap_or(canonical)
                        .to_owned()
                };
                if path.len() > 1024 || path.chars().any(char::is_control) {
                    return Err("Недопустимый путь к приложению (максимум 1024 байта).".into());
                }
                Ok(path)
            })
            .collect()
    }

    pub fn empty_split(&self) -> bool {
        self.split && !self.by_application && self.sites.is_empty() && self.cidrs.trim().is_empty()
    }

    pub fn routes(&self) -> Result<Option<Vec<Ipv4Prefix>>, String> {
        if !self.split {
            return Ok(None);
        }
        let mut routes = Vec::new();
        for entry in self
            .cidrs
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .chain(
                self.sites
                    .iter()
                    .flat_map(|site| site.networks.iter().map(String::as_str)),
            )
        {
            if entry.is_empty() {
                continue;
            }
            let prefix = Ipv4Prefix::parse(entry).ok_or_else(|| {
                format!("Неверный IPv4 CIDR: {entry}. Используйте префикс от /1 до /32.")
            })?;
            if !routes.contains(&prefix) {
                if routes.len() >= MAX_ROUTES {
                    return Err(format!(
                        "Можно добавить не более {MAX_ROUTES} уникальных маршрутов."
                    ));
                }
                routes.push(prefix);
            }
        }
        if routes.is_empty() {
            return Err("Добавьте хотя бы один IPv4 CIDR.".into());
        }
        Ok(Some(routes))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreferredMethod {
    // The active configuration already contains the native protocol and SSH mode.
    Native,
    LinkedSsh { socks: bool },
    OpenFlux { socks: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Vless,
    Awg,
    SystemVpn,
    Socks5,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::SystemVpn => "SSH (VPN)",
            Self::Socks5 => "SOCKS5",
            Self::Awg => "AWG",
            Self::Vless => "VLESS",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Authentication {
    Password,
    Key,
}

impl Default for SavedProfile {
    fn default() -> Self {
        Self {
            methods: Vec::new(),
            managed_host: None,
            openflux_host: None,
            openflux_label: None,
            openflux_secret: None,
            preferred: None,
            adapter_id: None,
            subscription: None,
            awg_peer: None,
            name: String::new(),
            connection: Profile::default(),
            mode: Mode::SystemVpn,
            authentication: Authentication::Password,
            encrypted_secret: None,
            ipv4_routing: Ipv4Routing::default(),
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Profiles {
    #[serde(skip)]
    pub servers: Vec<SavedProfile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issued_awg: Vec<SavedProfile>,
    pub entries: Vec<SavedProfile>,
    pub selected: Option<usize>,
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<T> {
    let json = fs::read_to_string(path)?;
    serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(io::Error::other)
}

impl Profiles {
    #[cfg(target_os = "macos")]
    pub fn directory() -> io::Result<PathBuf> {
        use std::os::unix::fs::DirBuilderExt;
        let home = std::env::var_os("HOME").ok_or_else(|| io::Error::other("Missing HOME"))?;
        let path = PathBuf::from(home).join("Library/Application Support/SSH Tunnel");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&path)?;
        Ok(path)
    }
    #[cfg(windows)]
    pub fn directory() -> io::Result<PathBuf> {
        let local = std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable."))?;
        Ok(PathBuf::from(local).join(if cfg!(feature = "isolated-preview") {
            "SshTunnelClient-Preview-524"
        } else {
            "SshTunnelClient"
        }))
    }

    pub fn load(directory: &Path) -> io::Result<Self> {
        match read_json::<vault::Stored>(&directory.join("profiles.json")) {
            Ok(stored) => {
                let mut profiles = stored.open(directory)?;
                profiles.selected = profiles
                    .selected
                    .filter(|index| *index < profiles.entries.len());
                Ok(profiles)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let connection: Profile = match read_json(&directory.join("profile.json")) {
                    Ok(profile) => profile,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        return Ok(Self::default())
                    }
                    Err(error) => return Err(error),
                };
                let migrated = Self {
                    servers: Vec::new(),
                    issued_awg: Vec::new(),
                    selected: Some(0),
                    entries: vec![SavedProfile {
                        methods: Vec::new(),
                        managed_host: None,
                        openflux_host: None,
                        openflux_label: None,
                        openflux_secret: None,
                        preferred: None,
                        adapter_id: None,
                        subscription: None,
                        awg_peer: None,
                        name: if connection.server.trim().is_empty() {
                            "Imported profile".into()
                        } else {
                            connection.server.clone()
                        },
                        authentication: if connection.key.is_empty() {
                            Authentication::Password
                        } else {
                            Authentication::Key
                        },
                        connection,
                        mode: Mode::SystemVpn,
                        encrypted_secret: None,
                        ipv4_routing: Ipv4Routing::default(),
                    }],
                };
                migrated.save(directory)?;
                Ok(migrated)
            }
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_limits_match_service_before_saving() {
        let mut routing = Ipv4Routing {
            split: true,
            ..Default::default()
        };
        routing.cidrs = (0..1024)
            .map(|i| format!("10.0.{}.{}", i / 256, i % 256))
            .collect::<Vec<_>>()
            .join(",");
        routing.cidrs.push_str(",10.0.0.0");
        assert_eq!(routing.routes().unwrap().unwrap().len(), MAX_ROUTES);
        routing.cidrs.push_str(",10.0.4.0");
        assert!(routing.routes().is_err());
        routing.applications = vec![PathBuf::new(); MAX_APPS + 1];
        assert!(routing.application_paths().unwrap_err().contains("256"));
    }

    #[test]
    fn split_routes_normalize_prefixes_and_reject_invalid_cidrs() {
        let mut routing = Ipv4Routing {
            split: true,
            cidrs: "192.0.2.8/24, 192.0.2.0/24\n198.51.100.7/32".into(),
            ..Ipv4Routing::default()
        };
        let prefixes = routing.routes().unwrap().unwrap();
        assert_eq!(prefixes.len(), 2);
        assert_eq!(prefixes[0].to_string(), "192.0.2.0/24");
        assert!(prefixes[0].contains(Ipv4Addr::new(192, 0, 2, 255)));
        assert!(!prefixes[0].contains(Ipv4Addr::new(192, 0, 3, 0)));
        assert!(prefixes[1].is_host());
        for invalid in ["", "0.0.0.0/0", "2001:db8::/32", "192.0.2.9/33"] {
            routing.cidrs = invalid.into();
            assert!(routing.routes().is_err());
        }
        routing.split = false;
        assert!(routing.routes().unwrap().is_none());
    }

    #[test]
    fn migrates_bom_profile_and_reopens_multiple_profiles() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("profile.json"), "\u{feff}{\"Server\":\"first.example\",\"User\":\"alice\",\"SocksPort\":2080,\"Key\":\"keyfile\"}").unwrap();
        let mut profiles = Profiles::load(temp.path()).unwrap();
        assert_eq!(profiles.selected, Some(0));
        assert!(profiles.entries[0].authentication == Authentication::Key);
        assert_eq!(profiles.entries[0].connection.socks_port, 2080);

        profiles.entries.push(SavedProfile {
            name: "Office".into(),
            adapter_id: Some(0xa7c5dd7f_ab75_47d7_82ee_271b33b10382),
            mode: Mode::Socks5,
            ..SavedProfile::default()
        });
        profiles.selected = Some(1);
        profiles.save(temp.path()).unwrap();
        let reloaded = Profiles::load(temp.path()).unwrap();
        assert!(reloaded.entries == profiles.entries);
        assert_eq!(reloaded.selected, Some(1));

        profiles.entries.clear();
        profiles.selected = None;
        profiles.save(temp.path()).unwrap();
        assert!(Profiles::load(temp.path()).unwrap().entries.is_empty());
    }
}
