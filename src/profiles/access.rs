//! SSH ownership and credential lookup shared by all connection methods.
use super::{same_server, Authentication, Mode, Profiles, SavedProfile};

impl SavedProfile {
    pub(crate) fn manages_server(&self) -> bool {
        matches!(self.mode, Mode::SystemVpn | Mode::Socks5)
            && self.connection.user == "root"
            && !self.connection.is_invited()
    }

    pub(crate) fn has_server_access(&self) -> bool {
        self.manages_server()
            && (self.encrypted_secret.is_some() || self.authentication == Authentication::Key)
    }
}

impl Profiles {
    // A peer key never grants SSH access. Prefer a vault login over a visible
    // profile for the same host, matching the ordering used by Profiles::all.
    pub(crate) fn server_owner(&self, index: usize) -> Option<usize> {
        let p = self.entries.get(index)?;
        if p.has_server_access() {
            return Some(index);
        }
        if p.subscription.is_some() || !matches!(p.mode, Mode::Awg | Mode::Vless) {
            return None;
        }
        let host = p.endpoint()?;
        let matches =
            |q: &SavedProfile| q.has_server_access() && same_server(&q.connection.server, host);
        self.servers
            .iter()
            .rposition(matches)
            .map(|slot| self.entries.len() + slot)
            .or_else(|| self.entries.iter().rposition(matches))
    }

    // Editing a login also permits non-admin accounts and missing passwords.
    pub(crate) fn login_index(&self, index: usize) -> Option<usize> {
        let p = self.entries.get(index)?;
        if p.connection.is_invited() || p.subscription.is_some() {
            return None;
        }
        if matches!(p.mode, Mode::SystemVpn | Mode::Socks5) {
            return Some(index);
        }
        self.server_owner(index).or_else(|| {
            let host = p.endpoint()?;
            self.all().position(|login| {
                matches!(login.mode, Mode::SystemVpn | Mode::Socks5)
                    && !login.connection.is_invited()
                    && login.matches_server(host)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_admin_with_credentials_can_be_added() {
        let mut p = SavedProfile::default();
        p.connection.user = "root".into();
        assert!(!p.has_server_access());
        p.authentication = Authentication::Key;
        assert!(p.has_server_access());
        p.mode = Mode::Awg;
        assert!(!p.has_server_access());
        p.mode = Mode::Vless;
        assert!(!p.has_server_access());
        p.mode = Mode::Socks5;
        p.connection.user = "guest".into();
        assert!(!p.has_server_access());
    }

    #[test]
    fn credentials_and_editable_logins_are_distinct() {
        let mut ssh = SavedProfile::default();
        ssh.connection.server = "example.org".into();
        ssh.connection.user = "user".into();
        let mut device = ssh.clone();
        device.mode = Mode::Awg;
        device.encrypted_secret = Some(vec![12]);
        let mut p = Profiles {
            entries: vec![device, ssh.clone()],
            ..Default::default()
        };
        assert_eq!(p.server_owner(0), None);
        assert_eq!(p.login_index(0), Some(1));
        ssh.connection.user = "root".into();
        ssh.authentication = Authentication::Key;
        p.servers.push(ssh);
        assert_eq!(p.server_owner(0), Some(2));
        assert_eq!(p.login_index(0), Some(2));
        assert_eq!(p.server_owner(1), None);
        assert_eq!(p.server_owner(2), None);
    }
}
