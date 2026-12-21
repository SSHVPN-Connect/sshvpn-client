use super::*;
use crate::credentials;

#[derive(Default, Serialize, Deserialize)]
struct Vault {
    servers: Vec<SavedProfile>,
    ssh: Vec<Login>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    methods: Vec<ServerMethods>,
}

#[derive(Serialize, Deserialize)]
struct ServerMethods {
    index: usize,
    server: String,
    configs: Vec<SavedProfile>,
}
#[derive(Serialize, Deserialize)]
struct Login {
    index: usize,
    server: String,
    user: String,
    key: String,
    authentication: Authentication,
    secret: Option<Vec<u8>>,
    pin: Option<String>,
}

fn ssh(p: &SavedProfile) -> bool {
    matches!(p.mode, Mode::SystemVpn | Mode::Socks5)
}
fn invalid() -> io::Error {
    io::Error::other("Server vault and profile list do not match")
}

impl Vault {
    fn take(profiles: &mut Profiles) -> Self {
        let mut vault = Self {
            servers: std::mem::take(&mut profiles.servers),
            ..Default::default()
        };
        for (index, p) in profiles.entries.iter_mut().enumerate() {
            if !p.methods.is_empty() {
                vault.methods.push(ServerMethods {
                    index,
                    server: p.connection.server.clone(),
                    configs: std::mem::take(&mut p.methods),
                });
            }
        }
        for (index, p) in profiles
            .entries
            .iter_mut()
            .enumerate()
            .filter(|(_, p)| ssh(p))
        {
            vault.ssh.push(Login {
                index,
                server: p.connection.server.clone(),
                user: std::mem::take(&mut p.connection.user),
                key: std::mem::take(&mut p.connection.key),
                authentication: p.authentication,
                secret: p.encrypted_secret.take(),
                pin: p.connection.host_key.take(),
            });
        }
        vault
    }
    fn restore(self, profiles: &mut Profiles) -> io::Result<()> {
        let mut logins = self.ssh.into_iter();
        for (index, p) in profiles
            .entries
            .iter_mut()
            .enumerate()
            .filter(|(_, p)| ssh(p))
        {
            let login = logins.next().ok_or_else(invalid)?;
            if login.index != index
                || login.server != p.connection.server
                || login.authentication != p.authentication
            {
                return Err(invalid());
            }
            p.connection.user = login.user;
            p.connection.key = login.key;
            p.connection.host_key = login.pin;
            p.encrypted_secret = login.secret;
        }
        if logins.next().is_some() {
            return Err(invalid());
        }
        for saved in self.methods {
            let p = profiles.entries.get_mut(saved.index).ok_or_else(invalid)?;
            if p.connection.server != saved.server
                || !p.methods.is_empty()
                || saved
                    .configs
                    .iter()
                    .any(|m| ssh(m) || !m.methods.is_empty())
            {
                return Err(invalid());
            }
            p.methods = saved.configs;
        }
        profiles.servers = self.servers;
        Ok(())
    }
}

fn vault_file(dir: &Path, id: &str) -> io::Result<PathBuf> {
    if id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    Ok(dir.join(format!("servers-{id}.bin")))
}
fn write_atomic(dir: &Path, dest: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(dest)?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
pub(super) struct Stored {
    #[serde(default)]
    vault: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    issued_awg: Vec<SavedProfile>,
    entries: Vec<SavedProfile>,
    selected: Option<usize>,
}

impl Stored {
    pub(super) fn open(self, dir: &Path) -> io::Result<Profiles> {
        let mut profiles = Profiles {
            entries: self.entries,
            issued_awg: self.issued_awg,
            selected: self.selected,
            ..Default::default()
        };
        if let Some(id) = self.vault {
            let bytes = fs::read(vault_file(dir, &id)?)?;
            let payload = credentials::decrypt(&bytes)?;
            let vault: Vault = serde_json::from_str(&payload)?;
            vault.restore(&mut profiles)?;
        } else {
            profiles.migrate_pairs();
            profiles.save(dir)?;
        }
        if profiles.group_servers() {
            profiles.save(dir)?;
        }
        Ok(profiles)
    }
}

impl Profiles {
    // Publish the new vault first. Until the atomic profile replacement succeeds
    // the old manifest still points at its complete, readable generation.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let manifest = dir.join("profiles.json");
        let previous = match read_json::<Stored>(&manifest) {
            Ok(stored) => stored.vault,
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let mut profiles = self.clone();
        let data = serde_json::to_string(&Vault::take(&mut profiles))?;
        let old = previous
            .as_deref()
            .map(|id| vault_file(dir, id))
            .transpose()?;
        let unchanged = if let Some(path) = &old {
            credentials::decrypt(&fs::read(path)?)? == data
        } else {
            false
        };
        let id = if unchanged {
            previous.ok_or_else(invalid)?
        } else {
            let mut random = [0; 16];
            getrandom::fill(&mut random).map_err(|e| io::Error::other(e.to_string()))?;
            format!("{:032x}", u128::from_le_bytes(random))
        };
        let path = vault_file(dir, &id)?;
        let bytes = serde_json::to_vec_pretty(&Stored {
            vault: Some(id),
            entries: profiles.entries,
            issued_awg: profiles.issued_awg,
            selected: profiles.selected,
        })?;
        if !unchanged {
            write_atomic(dir, &path, &credentials::encrypt(&data)?)?;
        }
        if let Err(e) = write_atomic(dir, &manifest, &bytes) {
            if !unchanged {
                let _ = fs::remove_file(path);
            }
            return Err(e);
        }
        if !unchanged {
            if let Some(old) = old {
                let _ = fs::remove_file(old);
            }
        }
        Ok(())
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = &SavedProfile> {
        self.entries.iter().chain(&self.servers)
    }
    pub(crate) fn at(&self, index: usize) -> &SavedProfile {
        if index < self.entries.len() {
            &self.entries[index]
        } else {
            &self.servers[index - self.entries.len()]
        }
    }
    pub(crate) fn at_mut(&mut self, index: usize) -> &mut SavedProfile {
        if index < self.entries.len() {
            &mut self.entries[index]
        } else {
            &mut self.servers[index - self.entries.len()]
        }
    }
    pub(crate) fn remember_owner(&mut self, owner: SavedProfile) {
        let exists = self.all().any(|p| {
            if !ssh(p)
                || !p
                    .connection
                    .server
                    .eq_ignore_ascii_case(&owner.connection.server)
                || p.connection.user != owner.connection.user
                || p.connection.key != owner.connection.key
                || p.authentication != owner.authentication
                || p.connection.host_key != owner.connection.host_key
            {
                return false;
            }
            if p.encrypted_secret == owner.encrypted_secret {
                return true;
            }
            let (Some(a), Some(b)) = (&p.encrypted_secret, &owner.encrypted_secret) else {
                return false;
            };
            matches!((credentials::decrypt(a),credentials::decrypt(b)),(Ok(x),Ok(y)) if x==y)
        });
        if !exists {
            self.servers.push(owner);
        }
    }
    fn migrate_pairs(&mut self) {
        for i in (0..self.entries.len()).rev() {
            let p = &self.entries[i];
            if p.mode != Mode::SystemVpn
                || p.connection.user != "root"
                || p.connection.is_invited()
                || p.adapter_id.is_some()
                || p.ipv4_routing != Ipv4Routing::default()
                || self.selected == Some(i)
                || p.name.is_empty()
            {
                continue;
            }
            // The old setup wizard inserted its SSH owner immediately before the AWG device.
            if self.entries.get(i + 1).is_some_and(|q| {
                q.mode == Mode::Awg
                    && q.name == p.name
                    && q.awg_peer
                        .as_ref()
                        .is_some_and(|peer| peer.host.eq_ignore_ascii_case(&p.connection.server))
            }) {
                let owner = self.entries.remove(i);
                self.servers.push(owner);
                if let Some(selected) = self.selected.as_mut().filter(|s| **s > i) {
                    *selected -= 1;
                }
            }
        }
        self.servers.reverse();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> Profiles {
        let mut ssh = SavedProfile {
            name: "home".into(),
            ..Default::default()
        };
        ssh.connection.server = "home.test".into();
        ssh.connection.user = "root".into();
        ssh.connection.key = "private-key-file".into();
        ssh.authentication = Authentication::Key;
        ssh.encrypted_secret = Some(credentials::encrypt("test passphrase").unwrap());
        let awg = SavedProfile {
            name: "home".into(),
            mode: Mode::Awg,
            awg_peer: Some(AwgPeer {
                host: "home.test".into(),
                container: "amnezia-awg2".into(),
                public_key: "pk".into(),
            }),
            ..Default::default()
        };
        Profiles {
            entries: vec![ssh, awg],
            selected: Some(1),
            ..Default::default()
        }
    }

    #[test]
    fn migrates_pair_without_losing_access_or_rewriting_unchanged_vault() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("profiles.json");
        let original = pair();
        fs::write(&file, serde_json::to_vec(&original).unwrap()).unwrap();
        let migrated = Profiles::load(dir.path()).unwrap();
        assert_eq!(migrated.selected, Some(0));
        assert!(migrated.entries[0] == original.entries[1]);
        assert!(migrated.servers[0] == original.entries[0]);
        let raw = fs::read_to_string(&file).unwrap();
        assert!(!raw.contains("private-key-file") && !raw.contains("root"));
        migrated.save(dir.path()).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), raw);
        let reopened = Profiles::load(dir.path()).unwrap();
        assert_eq!(
            crate::Client::connection_secret(&reopened.servers[0]).unwrap(),
            "test passphrase"
        );
    }
    #[test]
    fn keeps_custom_profiles_and_fails_closed_on_corrupt_vault() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("profiles.json");
        let mut original = pair();
        original.entries[0].adapter_id = Some(u128::MAX);
        fs::write(&file, serde_json::to_vec(&original).unwrap()).unwrap();
        let loaded = Profiles::load(dir.path()).unwrap();
        assert_eq!(loaded.entries.len(), 1);
        assert_eq!(loaded.selected, Some(0));
        assert!(loaded.entries[0] == original.entries[1]);
        assert!(loaded.servers[0] == original.entries[0]);
        assert_eq!(loaded.servers[0].adapter_id, Some(u128::MAX));
        let raw = fs::read_to_string(&file).unwrap();
        assert!(!raw.contains("private-key-file") && !raw.contains("root"));
        let id = read_json::<Stored>(&file).unwrap().vault.unwrap();
        fs::write(vault_file(dir.path(), &id).unwrap(), b"corrupt").unwrap();
        assert!(Profiles::load(dir.path()).is_err());
        assert!(loaded.save(dir.path()).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), raw);
    }
    #[test]
    fn owner_reuse_compares_plaintext_not_randomized_ciphertext() {
        let mut profiles = Profiles::default();
        for _ in 0..2 {
            profiles.remember_owner(pair().entries.remove(0));
        }
        assert_eq!(profiles.servers.len(), 1);
        assert!(profiles.entries.is_empty());
    }
}

#[cfg(all(test, windows))]
#[test]
#[ignore = "explicit local migration check, reads current user's profiles and writes only to a temporary directory"]
fn verify_local_migration_copy() {
    let source = Profiles::directory().unwrap().join("profiles.json");
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("profiles.json");
    fs::copy(source, &file).unwrap();
    let original = read_json::<Profiles>(&file).unwrap();
    let migrated = Profiles::load(temp.path()).unwrap();
    let restored = Profiles::load(temp.path()).unwrap();
    assert!(migrated.entries == restored.entries && migrated.servers == restored.servers);
    assert_eq!(original.entries.len(), restored.all().count());
    assert!(original
        .entries
        .iter()
        .all(|p| restored.all().any(|q| q == p)));
    assert!(original.issued_awg == restored.issued_awg);
    assert!(
        original.selected.map(|i| &original.entries[i])
            == restored.selected.map(|i| &restored.entries[i])
    );
    let disk = read_json::<Stored>(&file).unwrap();
    assert!(disk
        .entries
        .iter()
        .filter(|p| ssh(p))
        .all(|p| p.connection.key.is_empty()
            && p.connection.user.is_empty()
            && p.encrypted_secret.is_none()));
    println!(
        "profiles: {}, separate logins: {}",
        restored.entries.len(),
        restored.servers.len()
    );
}
