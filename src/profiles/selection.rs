//! Resolve profile transitions before modifying the active configuration.
use super::{Mode, PreferredMethod, Profiles};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConnectionMethod {
    Profile(Mode),
    #[cfg(windows)]
    Flux(bool),
}

enum Transition {
    Native,
    Device(usize),
    Ssh {
        mode: Mode,
        vault_slot: Option<usize>,
    },
    Overlay(PreferredMethod),
}

impl Profiles {
    fn transition(
        &self,
        index: usize,
        method: ConnectionMethod,
        owner: Option<usize>,
        flux_available: bool,
    ) -> Option<Transition> {
        let p = self.entries.get(index)?;
        let mode = match method {
            ConnectionMethod::Profile(mode) => mode,
            #[cfg(windows)]
            ConnectionMethod::Flux(socks) => {
                return (flux_available && owner.is_some())
                    .then_some(Transition::Overlay(PreferredMethod::OpenFlux { socks }));
            }
        };
        #[cfg(not(windows))]
        let _ = flux_available;
        if mode == p.mode {
            return Some(Transition::Native);
        }
        match mode {
            Mode::Awg | Mode::Vless => p
                .methods
                .iter()
                .position(|m| m.mode == mode)
                .map(Transition::Device),
            Mode::Socks5 | Mode::SystemVpn => {
                if matches!(p.mode, Mode::SystemVpn | Mode::Socks5) {
                    return Some(Transition::Ssh {
                        mode,
                        vault_slot: None,
                    });
                }
                match owner?.checked_sub(self.entries.len()) {
                    Some(slot) => Some(Transition::Ssh {
                        mode,
                        vault_slot: Some(slot),
                    }),
                    None => Some(Transition::Overlay(PreferredMethod::LinkedSsh {
                        socks: mode == Mode::Socks5,
                    })),
                }
            }
        }
    }

    pub(crate) fn available_methods(
        &self,
        index: usize,
        flux_available: bool,
    ) -> Vec<ConnectionMethod> {
        use ConnectionMethod::*;
        let owner = self.server_owner(index);
        [
            Profile(Mode::SystemVpn),
            Profile(Mode::Socks5),
            Profile(Mode::Awg),
            Profile(Mode::Vless),
            #[cfg(windows)]
            Flux(false),
            #[cfg(windows)]
            Flux(true),
        ]
        .into_iter()
        .filter(|&m| self.transition(index, m, owner, flux_available).is_some())
        .collect()
    }

    pub(crate) fn preferred_method(&self, index: usize, flux_available: bool) -> ConnectionMethod {
        let p = &self.entries[index];
        let fallback = ConnectionMethod::Profile(p.mode);
        let method = match p.preferred {
            Some(PreferredMethod::LinkedSsh { socks }) => {
                ConnectionMethod::Profile(if socks { Mode::Socks5 } else { Mode::SystemVpn })
            }
            #[cfg(windows)]
            Some(PreferredMethod::OpenFlux { socks }) => ConnectionMethod::Flux(socks),
            _ => return fallback,
        };
        if self
            .transition(index, method, self.server_owner(index), flux_available)
            .is_some()
        {
            method
        } else {
            fallback
        }
    }

    pub(crate) fn select_method(
        &mut self,
        index: usize,
        method: ConnectionMethod,
        flux_available: bool,
    ) -> Option<()> {
        let transition =
            self.transition(index, method, self.server_owner(index), flux_available)?;
        let mut preferred = PreferredMethod::Native;
        match transition {
            Transition::Native => {}
            Transition::Device(slot) => self.activate_method(index, slot),
            Transition::Ssh { mode, vault_slot } => {
                if let Some(slot) = vault_slot {
                    self.activate_login(index, slot);
                }
                self.entries[index].mode = mode;
            }
            Transition::Overlay(value) => preferred = value,
        }
        self.entries[index].preferred = Some(preferred);
        self.selected = Some(index);
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SavedProfile;

    #[test]
    fn unavailable_selection_keeps_profile_and_selection_unchanged() {
        let mut p = Profiles {
            entries: vec![SavedProfile::default()],
            ..Default::default()
        };
        let before = p.entries.clone();
        for (index, mode) in [(0, Mode::Awg), (0, Mode::Vless), (1, Mode::SystemVpn)] {
            let method = ConnectionMethod::Profile(mode);
            assert!(!p.available_methods(index, false).contains(&method));
            assert!(p.select_method(index, method, false).is_none());
            assert!(p.entries == before);
            assert_eq!(p.selected, None);
        }
    }

    #[test]
    fn linked_login_does_not_replace_device_or_copy_credentials() {
        let mut ssh = SavedProfile::default();
        ssh.connection.server = "home.test".into();
        ssh.connection.user = "root".into();
        ssh.encrypted_secret = Some(vec![11]);
        let mut device = SavedProfile {
            mode: Mode::Awg,
            encrypted_secret: Some(vec![22]),
            ..Default::default()
        };
        device.connection.server = "home.test:1234".into();
        let mut p = Profiles {
            entries: vec![device, ssh],
            ..Default::default()
        };
        let method = ConnectionMethod::Profile(Mode::Socks5);
        p.select_method(0, method, false).unwrap();
        assert!(p.preferred_method(0, false) == method);
        assert!(p.entries[0].mode == Mode::Awg);
        assert_eq!(p.entries[0].encrypted_secret, Some(vec![22]));
        p.entries.pop();
        assert!(p.preferred_method(0, false) == ConnectionMethod::Profile(Mode::Awg));
    }
}
