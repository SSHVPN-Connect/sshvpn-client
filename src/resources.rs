//! Bundled helpers. Only Windows debug builds may reuse an installed client.
use std::path::{Path, PathBuf};
#[cfg(all(windows, debug_assertions))]
pub(crate) fn installed_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("ProgramW6432")
        .or_else(|| std::env::var_os("ProgramFiles"))
        .map(|root| std::path::PathBuf::from(root).join("SSH Tunnel"))
}

pub(crate) enum Component {
    #[cfg(windows)]
    Awg,
    NetworkChecker,
    RemoteArchive,
}
impl Component {
    fn relative_path(&self) -> &'static str {
        match self {
            #[cfg(windows)]
            Self::Awg => "ssh-tunnel-awg.exe",
            Self::NetworkChecker if cfg!(windows) => "diagnostics/rkn-check.exe",
            Self::NetworkChecker => "rkn-check",
            Self::RemoteArchive if cfg!(windows) => "diagnostics/remote.zip",
            Self::RemoteArchive => "../Resources/diagnostics/remote.zip",
        }
    }

    pub(crate) fn path(&self) -> Result<PathBuf, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let root = exe
            .parent()
            .ok_or("Не удалось определить каталог приложения.")?;
        #[cfg(all(windows, debug_assertions))]
        let fallback = installed_dir();
        #[cfg(not(all(windows, debug_assertions)))]
        let fallback: Option<PathBuf> = None;
        self.resolve(root, fallback.as_deref())
    }

    fn resolve(&self, root: &Path, fallback: Option<&Path>) -> Result<PathBuf, String> {
        let relative = self.relative_path();
        std::iter::once(root)
            .chain(fallback)
            .map(|dir| dir.join(relative))
            .find(|path| path.is_file())
            .ok_or_else(|| format!("Компонент {relative} не найден. Переустановите SSH Tunnel."))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefer_bundled_helper_over_installed_copy() {
        let root = tempfile::tempdir().unwrap();
        let installed = tempfile::tempdir().unwrap();
        let component = Component::NetworkChecker;
        let local = root.path().join(component.relative_path());
        let other = installed.path().join(component.relative_path());
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        std::fs::write(&other, []).unwrap();
        assert_eq!(
            component
                .resolve(root.path(), Some(installed.path()))
                .unwrap(),
            other
        );
        assert!(component
            .resolve(root.path(), None)
            .unwrap_err()
            .contains(component.relative_path()));
        std::fs::create_dir_all(local.parent().unwrap()).unwrap();
        std::fs::write(&local, []).unwrap();
        assert_eq!(
            component
                .resolve(root.path(), Some(installed.path()))
                .unwrap(),
            local
        );
    }
    #[test]
    fn directory_is_not_an_archive() {
        let root = tempfile::tempdir().unwrap();
        let component = Component::RemoteArchive;
        let local = root.path().join("bin");
        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(local.join(component.relative_path())).unwrap();
        assert!(component.resolve(&local, None).is_err());
    }
}
