use super::*;

pub(crate) fn same_server(a: &str, b: &str) -> bool {
    fn clean(s: &str) -> &str {
        s.trim().trim_end_matches('.').trim_matches(['[', ']'])
    }
    let (a, b) = (clean(a), clean(b));
    !a.is_empty()
        && (a.eq_ignore_ascii_case(b)
            || matches!((a.parse::<std::net::IpAddr>(),b.parse::<std::net::IpAddr>()),(Ok(x),Ok(y)) if x==y))
}

impl SavedProfile {
    pub(crate) fn endpoint(&self) -> Option<&str> {
        if let Some(host) = self.managed_host.as_deref() {
            return Some(host);
        }
        if let Some(peer) = self.awg_peer.as_ref().filter(|_| self.mode == Mode::Awg) {
            return Some(&peer.host);
        }
        let addr = self.connection.server.trim();
        if addr.is_empty() || addr.contains(char::is_whitespace) {
            return None;
        }
        if addr.parse::<std::net::IpAddr>().is_ok() {
            return Some(addr);
        }
        if let Some((host, port)) = addr.rsplit_once(':') {
            return (port.parse::<u16>().ok()? > 0).then_some(host);
        }
        Some(addr)
    }
    pub(crate) fn matches_server(&self, host: &str) -> bool {
        self.endpoint().is_some_and(|s| same_server(s, host))
    }
    fn login(&self) -> bool {
        matches!(self.mode, Mode::SystemVpn | Mode::Socks5)
            && self.connection.user == "root"
            && !self.connection.is_invited()
    }
    fn device(&self) -> bool {
        matches!(self.mode, Mode::Awg | Mode::Vless) && self.subscription.is_none()
    }
}

impl Profiles {
    pub(crate) fn server_slot(&self, host: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|p| (p.login() || p.device()) && p.matches_server(host))
    }

    // Only device configurations are nested. SSH secrets stay in the existing vault.
    pub(crate) fn activate_method(&mut self, index: usize, slot: usize) {
        let current = &mut self.entries[index];
        let mut next = current.methods.remove(slot);
        current.preferred = None;
        next.preferred = Some(PreferredMethod::Native);
        next.methods = std::mem::take(&mut current.methods);
        let mut old = std::mem::replace(current, next);
        std::mem::swap(&mut current.name, &mut old.name);
        std::mem::swap(&mut current.adapter_id, &mut old.adapter_id);
        if matches!(old.mode, Mode::SystemVpn | Mode::Socks5) {
            old.name = current.name.clone();
            self.servers.push(old);
        } else {
            current.methods.push(old);
        }
    }

    pub(crate) fn activate_login(&mut self, index: usize, server: usize) {
        let mut login = self.servers.remove(server);
        let old = &mut self.entries[index];
        login.methods = std::mem::take(&mut old.methods);
        old.preferred = None;
        login.preferred = Some(PreferredMethod::Native);
        std::mem::swap(&mut login.name, &mut old.name);
        std::mem::swap(&mut login.adapter_id, &mut old.adapter_id);
        let device = std::mem::replace(old, login);
        old.methods.push(device);
    }

    pub(crate) fn attach_method(
        &mut self,
        mut owner: SavedProfile,
        mut device: SavedProfile,
        keep: Option<usize>,
    ) {
        let host = owner.connection.server.clone();
        device.managed_host = Some(host.clone());
        owner.methods.clear();
        let slot = self.server_slot(&host);
        self.remember_owner(owner);
        let index = if let Some(index) = slot {
            let entry = &mut self.entries[index];
            let slot = entry.methods.len();
            entry.methods.push(device);
            if keep.is_none() {
                self.activate_method(index, slot);
            }
            index
        } else {
            self.entries.push(device);
            self.entries.len() - 1
        };
        self.selected = keep.or(Some(index));
    }

    // Only fold devices with a known SSH administrator. Leave independent
    // imports, invitations, subscriptions and issued peer configs alone.
    pub(crate) fn group_servers(&mut self) -> bool {
        let hosts: Vec<_> = self
            .all()
            .filter(|p| p.login())
            .map(|p| p.connection.server.clone())
            .collect();
        let mut changed = false;
        for host in hosts {
            let Some(first) = self.server_slot(&host) else {
                continue;
            };
            let name = self.entries[first].name.clone();
            for i in ((first + 1)..self.entries.len()).rev() {
                let p = &self.entries[i];
                if !p.matches_server(&host) || !(p.login() || p.device()) {
                    continue;
                }
                let active = self.selected == Some(i);
                if p.login() && self.entries[first].login() {
                    continue;
                }
                if active {
                    self.entries.swap(first, i);
                    self.entries[first].name.clone_from(&name);
                }
                let mut other = self.entries.remove(i);
                let base = &mut self.entries[first];
                base.methods.append(&mut other.methods);
                if other.login() {
                    self.servers.push(other);
                } else {
                    base.methods.push(other);
                }
                if let Some(sel) = &mut self.selected {
                    if *sel == i {
                        *sel = first;
                    } else if *sel > i {
                        *sel -= 1;
                    }
                }
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn owner() -> SavedProfile {
        let mut p = SavedProfile {
            name: "Home".into(),
            ..Default::default()
        };
        p.connection.server = "home.test".into();
        p.connection.user = "root".into();
        p.authentication = Authentication::Key;
        p.connection.key = "test-private-key".into();
        p.openflux_host = Some("home.test".into());
        p.openflux_secret = Some(vec![11]);
        p
    }
    fn device(mode: Mode, secret: u8) -> SavedProfile {
        let mut p = SavedProfile {
            mode,
            name: "Work VPN".into(),
            encrypted_secret: Some(vec![secret]),
            ..Default::default()
        };
        p.connection.server = "home.test:443".into();
        p.ipv4_routing.cidrs = format!("10.{secret}.0.0/16");
        p
    }
    #[test]
    fn one_server_keeps_each_method_and_ssh_login_across_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = Profiles {
            entries: vec![owner()],
            selected: Some(0),
            ..Default::default()
        };
        p.entries[0].adapter_id = Some(91);
        p.attach_method(owner(), device(Mode::Awg, 1), None);
        p.attach_method(owner(), device(Mode::Vless, 2), None);
        for mode in [Mode::Vless, Mode::Awg, Mode::SystemVpn, Mode::Vless] {
            p.save(dir.path()).unwrap();
            let raw = std::fs::read_to_string(dir.path().join("profiles.json")).unwrap();
            assert!(!raw.contains("test-private-key"));
            p = Profiles::load(dir.path()).unwrap();
            assert_eq!(p.entries.len(), 1);
            assert_eq!(p.selected, Some(0));
            let current = &p.entries[0];
            assert!(current.mode == mode);
            assert_eq!(current.adapter_id, Some(91));
            assert_eq!(current.name, "Home");
            assert_eq!(p.all().filter(|q| q.login()).count(), 1);
            let login = p.all().find(|q| q.login()).unwrap();
            assert_eq!(login.openflux_secret, Some(vec![11]));
            assert_eq!(login.connection.key, "test-private-key");
            for (method, key) in [(Mode::Awg, 1), (Mode::Vless, 2)] {
                let d = std::iter::once(current)
                    .chain(&current.methods)
                    .find(|d| d.mode == method)
                    .unwrap();
                assert_eq!(d.encrypted_secret, Some(vec![key]));
                assert_eq!(d.ipv4_routing.cidrs, format!("10.{key}.0.0/16"));
            }
            if mode == Mode::Awg {
                p.activate_login(0, 0);
            } else {
                let target = if mode == Mode::SystemVpn {
                    Mode::Vless
                } else {
                    Mode::Awg
                };
                let slot = current
                    .methods
                    .iter()
                    .position(|m| m.mode == target)
                    .unwrap();
                p.activate_method(0, slot);
            }
        }
    }

    #[test]
    fn attaching_to_running_server_preserves_selected_method_and_issued_devices() {
        let mut p = Profiles {
            entries: vec![owner()],
            selected: Some(0),
            issued_awg: vec![device(Mode::Awg, 9)],
            ..Default::default()
        };
        p.attach_method(owner(), device(Mode::Awg, 2), Some(0));
        assert_eq!(p.entries.len(), 1);
        assert!(p.entries[0].login());
        assert_eq!(p.entries[0].methods.len(), 1);
        assert_eq!(p.issued_awg[0].encrypted_secret, Some(vec![9]));
    }
}
