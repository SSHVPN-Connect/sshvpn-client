//! Profile editing and the lifecycle of the active tunnel.
#[cfg(windows)]
use crate::app_tunnel;
use crate::{
    awg, awg_import, credentials, tunnel, vless, vpn, Authentication, Ipv4Routing, Mode, Profiles,
    SavedProfile,
};
use std::thread::{self, JoinHandle};
use tunnel::Tunnel;
use vpn::Vpn;
pub(crate) enum Connection {
    #[cfg(windows)]
    OpenFlux(crate::openflux::Tunnel),
    Awg(awg::Tunnel),
    Socks(Tunnel),
    Vpn(Vpn),
    #[cfg(windows)]
    Apps(Box<app_tunnel::AppTunnel>),
}

impl Connection {
    pub(crate) fn poll(&mut self) -> Result<(), String> {
        match self {
            Self::Socks(tunnel) => tunnel.poll(),
            Self::Vpn(vpn) => vpn.poll(),
            #[cfg(windows)]
            Self::Apps(tunnel) => tunnel.poll(),
            #[cfg(windows)]
            Self::OpenFlux(tunnel) => tunnel.poll(),
            Self::Awg(tunnel) => tunnel.poll(),
        }
    }

    pub(crate) fn is_ready(&self) -> bool {
        match self {
            Self::Socks(tunnel) => tunnel.is_ready(),
            Self::Vpn(vpn) => vpn.is_ready(),
            #[cfg(windows)]
            Self::Apps(tunnel) => tunnel.is_ready(),
            #[cfg(windows)]
            Self::OpenFlux(tunnel) => tunnel.is_ready(),
            Self::Awg(tunnel) => tunnel.is_ready(),
        }
    }

    fn stop(&mut self) -> std::io::Result<()> {
        match self {
            Self::Socks(tunnel) => tunnel.stop(),
            Self::Vpn(vpn) => vpn.stop(),
            #[cfg(windows)]
            Self::Apps(tunnel) => tunnel.stop(),
            #[cfg(windows)]
            Self::OpenFlux(tunnel) => tunnel.stop(),
            Self::Awg(tunnel) => tunnel.stop(),
        }
    }
}

pub(crate) struct ActiveProfile {
    pub(crate) index: Option<usize>,
    pub(crate) name: String,
    pub(crate) server: String,
    pub(crate) mode: Mode,
    pub(crate) socks_port: u16,
    pub(crate) ipv4_routing: Ipv4Routing,
}

impl ActiveProfile {
    pub(crate) fn new(profile: &SavedProfile, index: Option<usize>) -> Self {
        Self {
            index,
            name: profile.name.clone(),
            server: profile.connection.server.clone(),
            mode: profile.mode,
            socks_port: profile.connection.socks_port,
            ipv4_routing: profile.ipv4_routing.clone(),
        }
    }
}

pub(crate) struct Client {
    pub(crate) adapters: vpn::AdapterCache,
    pub(crate) directory: Result<std::path::PathBuf, String>,
    pub(crate) profiles: Profiles,
    pub(crate) draft: SavedProfile,
    pub(crate) local_port: String,
    pub(crate) password: String,
    pub(crate) tunnel: Option<Connection>,
    pub(crate) active_profile: Option<ActiveProfile>,
    pub(crate) disconnecting: Option<JoinHandle<std::io::Result<()>>>,
    pub(crate) notices: Vec<(String, bool)>,
    pub(crate) confirming_delete: bool,
    pub(crate) editing: bool,
    pub(crate) keep_selection_on_insert: Option<usize>,
}

impl Client {
    pub(crate) fn new() -> Self {
        let mut directory = Profiles::directory().map_err(|e| e.to_string());
        let profiles = match directory.as_ref() {
            Ok(path) => match Profiles::load(path) {
                Ok(profiles) => profiles,
                Err(error) => {
                    directory = Err(format!("Could not load saved profiles: {error}"));
                    Profiles::default()
                }
            },
            Err(_) => Profiles::default(),
        };
        let notices = directory
            .as_ref()
            .err()
            .map(|error| (error.clone(), true))
            .into_iter()
            .collect();
        let mut client = Self {
            adapters: Default::default(),
            directory,
            profiles,
            draft: SavedProfile::default(),
            local_port: String::new(),
            password: String::new(),
            tunnel: None,
            active_profile: None,
            disconnecting: None,
            notices,
            confirming_delete: false,
            editing: false,
            keep_selection_on_insert: None,
        };
        client.load_selection();
        client.editing = false;
        client
    }

    pub(crate) fn load_selection(&mut self) {
        self.draft = self
            .profiles
            .selected
            .map(|index| self.profiles.entries[index].clone())
            .unwrap_or_default();
        self.local_port = self.draft.connection.socks_port.to_string();
        self.password.clear();
        self.confirming_delete = false;
        self.editing = self.profiles.selected.is_none();
    }

    pub(crate) fn new_profile_editor(&self) -> Self {
        let mut profiles = self.profiles.clone();
        let keep_selection_on_insert = profiles.selected.take();
        let mut editor = Self {
            adapters: self.adapters.clone(),
            directory: self.directory.clone(),
            profiles,
            draft: SavedProfile::default(),
            local_port: String::new(),
            password: String::new(),
            tunnel: None,
            active_profile: None,
            disconnecting: None,
            notices: Vec::new(),
            confirming_delete: false,
            editing: true,
            keep_selection_on_insert,
        };
        editor.load_selection();
        editor
    }

    pub(crate) fn append_profile(&mut self, profile: SavedProfile) -> Result<(), String> {
        let mut updated = self.profiles.clone();
        updated.selected = self
            .keep_selection_on_insert
            .or(Some(updated.entries.len()));
        updated.entries.push(profile);
        updated.group_servers();
        self.store(updated)?;
        self.load_selection();
        Ok(())
    }

    pub(crate) fn dirty(&self) -> bool {
        let saved = self
            .profiles
            .selected
            .map(|index| &self.profiles.entries[index]);
        let initial = SavedProfile::default();
        let baseline = saved.unwrap_or(&initial);
        self.draft != *baseline
            || self.local_port != baseline.connection.socks_port.to_string()
            || (self.editing && !self.password.is_empty())
    }

    pub(crate) fn settings(&self) -> Result<SavedProfile, String> {
        let mut profile = self.draft.clone();
        let connection = &mut profile.connection;
        if profile.mode == Mode::Socks5 {
            connection.socks_port = self
                .local_port
                .trim()
                .parse::<u16>()
                .ok()
                .filter(|port| *port > 0)
                .ok_or("Enter a local port between 1 and 65535.")?;
        }
        connection.server = connection.server.trim().to_owned();
        connection.user = connection.user.trim().to_owned();
        connection.key = connection.key.trim().trim_matches('"').to_owned();
        if profile.authentication == Authentication::Password {
            connection.key.clear();
        }
        connection.validate()?;
        if profile.mode == Mode::SystemVpn {
            if profile.ipv4_routing.by_application {
                profile.ipv4_routing.application_paths()?;
            } else if !profile.ipv4_routing.empty_split() {
                profile.ipv4_routing.routes()?;
            }
        }
        profile.name = profile.name.trim().to_owned();
        if let Some(saved) = self
            .profiles
            .selected
            .map(|index| &self.profiles.entries[index])
        {
            if profile.authentication != saved.authentication
                || connection.server != saved.connection.server
                || connection.user != saved.connection.user
                || connection.key != saved.connection.key
            {
                profile.encrypted_secret = None;
            }
        }
        Ok(profile)
    }

    pub(crate) fn store(&mut self, updated: Profiles) -> Result<(), String> {
        let directory = self.directory.as_ref().map_err(Clone::clone)?;
        updated
            .save(directory)
            .map_err(|error| format!("Could not save profiles: {error}"))?;
        self.profiles = updated;
        Ok(())
    }

    pub(crate) fn select(&mut self, index: Option<usize>) -> Result<(), String> {
        if self.profiles.selected != index {
            self.ensure_saved()?;
            let mut updated = self.profiles.clone();
            updated.selected = index;
            self.store_selection(updated)?;
        }
        Ok(())
    }

    pub(crate) fn remember_method(
        &mut self,
        index: usize,
        preferred: crate::profiles::PreferredMethod,
    ) -> Result<(), String> {
        if self.profiles.entries[index].preferred == Some(preferred) {
            return Ok(());
        }
        let mut updated = self.profiles.clone();
        updated.entries[index].preferred = Some(preferred);
        self.store(updated)?;
        if self.profiles.selected == Some(index) {
            self.draft.preferred = Some(preferred);
        }
        Ok(())
    }

    pub(crate) fn select_method(
        &mut self,
        index: usize,
        method: crate::profiles::ConnectionMethod,
        flux_available: bool,
        unavailable: &str,
    ) -> Result<(), String> {
        if !self.can_edit_profile(index) || self.tunnel.is_some() {
            return Err(unavailable.into());
        }
        self.ensure_saved()?;
        let mut updated = self.profiles.clone();
        updated
            .select_method(index, method, flux_available)
            .ok_or(unavailable)?;
        self.store_selection(updated)
    }

    pub(crate) fn store_selection(&mut self, updated: Profiles) -> Result<(), String> {
        self.store(updated)?;
        self.load_selection();
        Ok(())
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) -> Result<(), String> {
        if matches!(mode, Mode::Awg | Mode::Vless)
            || matches!(self.draft.mode, Mode::Awg | Mode::Vless)
        {
            return Err("AWG: выберите другой профиль.".into());
        }
        if self.draft.mode != mode {
            if let Some(index) = self.profiles.selected {
                let mut updated = self.profiles.clone();
                updated.entries[index].mode = mode;
                updated.entries[index].preferred = Some(crate::profiles::PreferredMethod::Native);
                self.store(updated)?;
            }
            if self.profiles.selected.is_some() {
                self.draft.preferred = Some(crate::profiles::PreferredMethod::Native);
            }
            self.draft.mode = mode;
        }
        Ok(())
    }

    fn ensure_saved(&self) -> Result<(), String> {
        if self.dirty() {
            return Err("Save or discard your changes before switching profiles.".into());
        }
        Ok(())
    }

    pub(crate) fn prepared_profile(&self) -> Result<SavedProfile, String> {
        if self.draft.mode == Mode::Awg {
            let mut profile = self.draft.clone();
            profile.name = profile.name.trim().to_owned();
            if profile.name.is_empty() {
                return Err("Enter a profile name.".into());
            }
            if !self.password.trim().is_empty() {
                let config = self.password.trim().trim_start_matches('\u{feff}');
                let decoded = awg_import::decode(config)?;
                let config = decoded.as_str();
                let endpoint = awg::validate(config)?;
                profile.awg_peer = None;
                profile.connection = tunnel::Profile {
                    server: endpoint,
                    user: if config.lines().any(|line| line.starts_with("# 22-pool=")) {
                        "AWG-Pool"
                    } else {
                        "AWG"
                    }
                    .into(),
                    ..Default::default()
                };
                profile.encrypted_secret =
                    Some(credentials::encrypt(config).map_err(|e| e.to_string())?);
            }
            if profile.encrypted_secret.is_none() {
                return Err(
                    "AWG: выберите .conf или вставьте конфигурацию либо ссылку vpn://.".into(),
                );
            }
            return Ok(profile);
        }
        let mut profile = self.settings()?;
        if profile.name.is_empty() {
            return Err("Enter a profile name.".into());
        }
        if !self.password.is_empty() {
            if self.password.contains(['\r', '\n', '\0']) {
                return Err("Invalid characters in SSH password or passphrase.".into());
            }
            profile.encrypted_secret =
                Some(credentials::encrypt(&self.password).map_err(|error| {
                    if cfg!(windows) {
                        format!("Windows could not protect the SSH credential: {error}")
                    } else {
                        format!("Keychain: {error}")
                    }
                })?);
        }
        Ok(profile)
    }

    #[cfg(test)]
    pub(crate) fn save_profile(&mut self) -> Result<(), String> {
        let profile = self.prepared_profile()?;
        self.save_prepared_profile(profile)
    }

    pub(crate) fn save_prepared_profile(&mut self, profile: SavedProfile) -> Result<(), String> {
        let mut updated = self.profiles.clone();
        if let Some(index) = updated.selected {
            if !self.can_edit_profile(index) {
                return Err("Отключите профиль перед редактированием.".into());
            }
            let old = &updated.entries[index];
            if !old.methods.is_empty()
                && (old.connection.server != profile.connection.server
                    || old.connection.user != profile.connection.user)
            {
                return Err("Для другого сервера создайте отдельный профиль.".into());
            }
            updated.entries[index] = profile;
        } else {
            return self.append_profile(profile);
        }
        self.store(updated)?;
        self.load_selection();
        Ok(())
    }

    pub(crate) fn can_edit_profile(&self, index: usize) -> bool {
        self.directory.is_ok()
            && self.disconnecting.is_none()
            && self
                .active_profile
                .as_ref()
                .and_then(|profile| profile.index)
                != Some(index)
    }

    pub(crate) fn delete_profile(&mut self) -> Result<(), String> {
        let Some(index) = self.profiles.selected else {
            return Ok(());
        };
        if !self.can_edit_profile(index) {
            return Err("Отключите профиль перед удалением.".into());
        }
        let mut updated = self.profiles.clone();
        let removed = updated.entries.remove(index);
        updated.selected =
            (!updated.entries.is_empty()).then(|| index.min(updated.entries.len() - 1));
        self.store(updated)?;
        if let Some(id) = removed.adapter_id {
            self.adapters.remove(id);
        }
        if let Some(active) = &mut self.active_profile {
            active.index = active
                .index
                .map(|position| position - usize::from(position > index));
        }
        self.load_selection();
        Ok(())
    }

    pub(crate) fn disconnect(&mut self) {
        if let Some(mut tunnel) = self.tunnel.take() {
            self.disconnecting = Some(thread::spawn(move || tunnel.stop()));
        }
    }

    pub(crate) fn poll_disconnect(&mut self, switching: bool) -> bool {
        if self
            .disconnecting
            .as_ref()
            .is_some_and(|worker| worker.is_finished())
        {
            let result = self
                .disconnecting
                .take()
                .expect("disconnect worker")
                .join()
                .map_err(|_| "VPN cleanup worker stopped unexpectedly.".to_owned())
                .and_then(|result| result.map_err(|error| error.to_string()));
            self.active_profile = None;
            let stopped = result.is_ok();
            #[cfg(windows)]
            self.report(result, (!switching).then_some("Туннель отключён."));
            #[cfg(target_os = "macos")]
            {
                let _ = switching;
                self.report(result, None);
            }
            return stopped;
        }
        false
    }

    // Use the selected device's adapter and routes, but only the owner's SSH credentials.
    pub(crate) fn connect_as_ssh(
        &mut self,
        index: usize,
        owner: usize,
        mode: Mode,
    ) -> Result<(), String> {
        self.ensure_saved()?;
        if self.tunnel.is_some() || self.disconnecting.is_some() {
            return Err("VPN busy".into());
        }
        let mut ssh = self.profiles.at(owner).clone();
        let device = &self.profiles.entries[index];
        ssh.connection.validate()?;
        let secret = Self::connection_secret(&ssh)?;
        ssh.name = format!("{} · SSH", device.name);
        ssh.mode = mode;
        ssh.adapter_id = device.adapter_id;
        ssh.ipv4_routing = device.ipv4_routing.clone();
        self.start_connection(ssh, secret, Some(index))
    }

    pub(crate) fn connect_profile(&mut self, index: usize) -> Result<(), String> {
        self.ensure_saved()?;
        let profile = self.profiles.entries[index].clone();
        if matches!(profile.mode, Mode::SystemVpn | Mode::Socks5) {
            profile.connection.validate()?;
        }
        let secret = match Self::connection_secret(&profile) {
            Ok(secret) => secret,
            Err(error) => {
                self.editing = true;
                return Err(error);
            }
        };
        self.start_connection(profile, secret, Some(index))
    }

    pub(crate) fn connection_secret(profile: &SavedProfile) -> Result<String, String> {
        match &profile.encrypted_secret {
            Some(encrypted) => credentials::decrypt(encrypted).map_err(|_| {
                if cfg!(windows) {
                    "Windows could not unlock this credential. Enter it again in Edit.".into()
                } else {
                    "Cannot unlock credential in macOS Keychain.".into()
                }
            }),
            None if profile.authentication == Authentication::Password => {
                Err("Enter the SSH password and save the profile before connecting.".into())
            }
            None => Ok(String::new()),
        }
    }

    pub(crate) fn toggle_connection(&mut self) -> Result<(), String> {
        if self.disconnecting.is_some() {
            return Err("Дождитесь завершения отключения.".into());
        }
        if self.tunnel.is_some() {
            self.disconnect();
            return Ok(());
        }
        if let Some(index) = self.profiles.selected.filter(|_| !self.editing) {
            return self.connect_profile(index);
        }
        let profile = self.settings()?;
        let secret = if self.password.is_empty() {
            Self::connection_secret(&profile)?
        } else {
            std::mem::take(&mut self.password)
        };
        self.start_connection(profile, secret, None)
    }

    fn start_connection(
        &mut self,
        profile: SavedProfile,
        secret: String,
        index: Option<usize>,
    ) -> Result<(), String> {
        #[cfg(windows)]
        let mut profile = profile;
        let password_auth = profile.authentication == Authentication::Password;
        #[cfg(windows)]
        if let Some(index) = index {
            if profile.adapter_id.is_none() {
                let id = vpn::new_adapter_id()?;
                let mut updated = self.profiles.clone();
                updated.entries[index].adapter_id = Some(id);
                let selected = updated.selected == Some(index);
                self.store(updated)?;
                if selected {
                    self.draft.adapter_id = Some(id);
                }
                profile.adapter_id = Some(id);
            }
        }
        #[cfg(target_os = "macos")]
        if profile.ipv4_routing.by_application && profile.mode != Mode::Socks5 {
            return Err("Per-app routing requires Windows.".into());
        }
        let active_profile = ActiveProfile::new(&profile, index);
        self.tunnel = Some(match profile.mode {
            Mode::Awg | Mode::Vless => {
                let vless = profile.mode == Mode::Vless;
                let config = if vless {
                    vless::selected_link(&profile, secret)?
                } else {
                    secret
                };
                Connection::Awg(awg::Tunnel::start(
                    config,
                    profile.ipv4_routing,
                    self.directory.clone()?,
                    vless,
                )?)
            }
            #[cfg(windows)]
            Mode::SystemVpn if profile.ipv4_routing.by_application => {
                Connection::Apps(Box::new(app_tunnel::AppTunnel::start(
                    &profile.connection,
                    password_auth,
                    secret,
                    profile.ipv4_routing.application_paths()?,
                )?))
            }
            Mode::SystemVpn => Connection::Vpn(Vpn::start(
                crate::vpn_common::VpnConfig {
                    profile: profile.connection,
                    profile_name: profile.name,
                    password_auth,
                    password: secret,
                    split: profile.ipv4_routing.routes()?,
                    ru_cache: if profile.ipv4_routing.exclude_ru {
                        Some(self.directory.as_ref().map_err(Clone::clone)?.clone())
                    } else {
                        None
                    },
                    adapter_id: index.and(profile.adapter_id),
                },
                self.adapters.clone(),
            )?),
            Mode::Socks5 => {
                Connection::Socks(Tunnel::start(&profile.connection, password_auth, secret)?)
            }
        });
        self.active_profile = Some(active_profile);
        Ok(())
    }

    pub(crate) fn report(&mut self, result: Result<(), String>, success: Option<&str>) {
        let notice = match result {
            Ok(()) => success.map(|message| (message.to_owned(), false)),
            Err(error) => Some((error, true)),
        };
        self.notices.extend(notice);
    }
}

#[cfg(test)]
mod tests;
