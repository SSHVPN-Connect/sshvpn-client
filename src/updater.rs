use serde::Deserialize;
use std::{
    env,
    io::{self, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const ASSET: &str = "ssh-tunnel-windows-x64.exe";
#[cfg(target_os = "macos")]
const ASSET: &str = "ssh-tunnel-macos-arm64.pkg";
const API: &str = "https://api.github.com/repos/SSHVPN-Connect/sshvpn-client/releases";
const WEB: &str = "https://github.com/SSHVPN-Connect/sshvpn-client/releases/download";
#[cfg(windows)]
const MAX: u64 = 50 * 1024 * 1024;
#[cfg(target_os = "macos")]
const MAX: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, Default)]
pub struct Progress {
    pub attempt: usize,
    pub api: bool,
    pub percent: u64,
    pub verifying: bool,
}
pub type Status = Arc<Mutex<Progress>>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    body: Option<String>,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    #[serde(skip)]
    notes: String,
    name: String,
    id: u64,
    state: String,
    browser_download_url: String,
    digest: Option<String>,
    size: u64,
}

fn version(v: &str) -> Option<[u32; 3]> {
    let mut parts = v.split('.');
    let result = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    (parts.next().is_none() && v.bytes().all(|c| c.is_ascii_digit() || c == b'.')).then_some(result)
}
fn select(r: Release, current: &str) -> Result<Option<(String, Asset)>, String> {
    let tag = r.tag_name;
    let v = tag
        .strip_prefix('v')
        .and_then(version)
        .filter(|_| !r.draft && !r.prerelease)
        .ok_or("Некорректная версия релиза GitHub.")?;
    if v <= version(current).ok_or("Некорректная версия клиента.")? {
        return Ok(None);
    }
    let mut assets = r.assets;
    assets.sort_by_key(|a| a.name != ASSET);
    let mut asset = assets
        .into_iter()
        .find(|a| {
            (a.name == ASSET || (cfg!(windows) && a.name == "ssh-tunnel-setup-x64.exe"))
                && a.state == "uploaded"
                && a.id > 0
                && (1..=MAX).contains(&a.size)
                && a.browser_download_url == format!("{WEB}/{tag}/{}", a.name)
                && a.digest
                    .as_deref()
                    .and_then(|d| d.strip_prefix("sha256:"))
                    .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        })
        .ok_or("В релизе нет подходящего установщика с SHA-256.")?;
    asset.notes = r.body.unwrap_or_default();
    Ok(Some((tag, asset)))
}

#[derive(Debug)]
enum Failure {
    Http(u16),
    Network(i32),
    Local(String),
}
impl Failure {
    fn message(self) -> String {
        match self {
            Self::Http(code) => format!("GitHub HTTP {code}"),
            Self::Network(code) => format!("Ошибка загрузки с GitHub (curl {code})."),
            Self::Local(e) => e,
        }
    }
}
fn local(e: io::Error) -> Failure {
    Failure::Local(e.to_string())
}

fn fetch(
    url: &str,
    token: Option<&str>,
    size: Option<u64>,
    mut report: impl FnMut(u64),
) -> Result<Vec<u8>, Failure> {
    let limit = size.unwrap_or(2 * 1024 * 1024);
    #[cfg(windows)]
    let mut cmd = Command::new(crate::tunnel::system_program("curl.exe").map_err(Failure::Local)?);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.env_remove("SSH_TUNNEL_GITHUB_TOKEN")
        .args([
            "-q",
            "--silent",
            "--fail",
            "--globoff",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--location",
            "--max-redirs",
            "5",
            "--connect-timeout",
            "10",
            "--max-time",
            if size.is_some() { "180" } else { "20" },
            "--speed-limit",
            "1024",
            "--speed-time",
            "20",
            "--max-filesize",
            &limit.to_string(),
            "--user-agent",
            concat!("SSH-Tunnel/", env!("CARGO_PKG_VERSION")),
            "--header",
            if size.is_some() {
                "Accept: application/octet-stream"
            } else {
                "Accept: application/vnd.github+json"
            },
            "--write-out",
            "%{stderr}%{http_code}",
            url,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(t) = token {
        if !url.starts_with(&format!("{API}/")) || !t.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Failure::Local("Invalid GitHub token".into()));
        }
        cmd.args(["--header", "@-"]).stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().map_err(local)?;
    let result = (|| {
        if let Some(t) = token {
            writeln!(child.stdin.take().unwrap(), "Authorization: Bearer {t}").map_err(local)?;
        }
        let mut out = child.stdout.take().unwrap();
        let mut data = Vec::with_capacity(size.unwrap_or(16384) as usize);
        let mut buf = [0; 65536];
        loop {
            let n = out.read(&mut buf).map_err(local)?;
            if n == 0 {
                break;
            }
            if data.len() + n > limit as usize {
                return Err(Failure::Local("Превышен размер файла GitHub.".into()));
            }
            data.extend_from_slice(&buf[..n]);
            report(data.len() as u64);
        }
        Ok(data)
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let output = child.wait_with_output().map_err(local)?;
    let data = result?;
    let code = String::from_utf8_lossy(&output.stderr)
        .trim()
        .parse::<u16>()
        .unwrap_or(0);
    if code >= 300 {
        return Err(Failure::Http(code));
    }
    if !output.status.success() || code != 200 {
        return Err(Failure::Network(output.status.code().unwrap_or(-1)));
    }
    Ok(data)
}

fn latest() -> Result<Option<(String, Asset, Option<String>)>, String> {
    let mut token = None;
    for i in 0..3 {
        match fetch(&format!("{API}/latest"), token.as_deref(), None, |_| {}) {
            Ok(bytes) => {
                let r = serde_json::from_slice(&bytes).map_err(|_| "Некорректный ответ GitHub.")?;
                return Ok(select(r, env!("CARGO_PKG_VERSION"))?.map(|(tag, a)| (tag, a, token)));
            }
            Err(e @ Failure::Http(403 | 404 | 429)) if token.is_none() && i < 2 => {
                token = env::var("SSH_TUNNEL_GITHUB_TOKEN")
                    .ok()
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty());
                if token.is_none() {
                    return Err(e.message());
                }
            }
            Err(Failure::Network(_) | Failure::Http(500..=599)) if i < 2 => {
                thread::sleep(Duration::from_secs(1))
            }
            Err(e) => return Err(e.message()),
        }
    }
    unreachable!()
}

pub fn check() -> Result<Option<(String, String)>, String> {
    Ok(latest()?.map(|(tag, asset, _)| {
        let notes = asset
            .notes
            .lines()
            .filter(|l| !l.contains("ssh-tunnel-macos-signature:"))
            .collect::<Vec<_>>()
            .join("\n");
        (tag, notes.chars().take(4000).collect())
    }))
}

fn verify(data: &[u8], asset: &Asset) -> Result<(), String> {
    if data.len() as u64 != asset.size || asset.size > MAX {
        return Err("Размер установщика не совпадает с данными GitHub.".into());
    }
    let mut hash = [0u8; 32];
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn CC_SHA256(data: *const u8, len: u32, digest: *mut u8) -> *mut u8;
        }
        // CommonCrypto writes exactly 32 bytes. MAX bounds the length below u32::MAX.
        unsafe {
            CC_SHA256(data.as_ptr(), data.len() as u32, hash.as_mut_ptr());
        }
    }
    #[cfg(windows)]
    {
        let mut len = 32;
        // Both buffers remain live for this synchronous Windows CryptoAPI call.
        let ok = unsafe {
            windows_sys::Win32::Security::Cryptography::CryptHashCertificate2(
                windows_sys::w!("SHA256"),
                0,
                std::ptr::null(),
                data.as_ptr(),
                data.len() as u32,
                hash.as_mut_ptr(),
                &mut len,
            )
        };
        if ok == 0 || len != 32 {
            return Err("Не удалось вычислить SHA-256.".into());
        }
    }
    let digest = hash.iter().map(|b| format!("{b:02x}")).collect::<String>();
    if !asset
        .digest
        .as_deref()
        .unwrap_or_default()
        .eq_ignore_ascii_case(&format!("sha256:{digest}"))
    {
        return Err("SHA-256 установщика не совпадает с данными GitHub.".into());
    }
    Ok(())
}

fn download(
    asset: &Asset,
    token: Option<&str>,
    status: &Status,
    mut get: impl FnMut(&str, Option<&str>, &mut dyn FnMut(u64)) -> Result<Vec<u8>, Failure>,
) -> Result<Vec<u8>, String> {
    let api = format!("{API}/assets/{}", asset.id);
    for attempt in 1..=3 {
        let via_api = token.is_some() || attempt >= 2;
        let url = if via_api {
            &api
        } else {
            &asset.browser_download_url
        };
        *status.lock().unwrap() = Progress {
            attempt,
            api: via_api,
            ..Default::default()
        };
        if attempt > 1 {
            thread::sleep(Duration::from_millis(750))
        }
        let result = get(url, token, &mut |n| {
            status.lock().unwrap().percent = (100 * n / asset.size).min(99)
        });
        match result {
            Ok(data) if data.len() as u64 == asset.size => {
                status.lock().unwrap().verifying = true;
                verify(&data, asset)?;
                status.lock().unwrap().percent = 100;
                return Ok(data);
            }
            Ok(_) if attempt == 3 => return Err("Установщик загружен не полностью.".into()),
            Err(e) if attempt == 3 => return Err(e.message()),
            _ => {}
        }
    }
    unreachable!()
}

pub fn prepare(version: &str, status: Status) -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        let program_files = env::var_os("ProgramW6432")
            .or_else(|| env::var_os("ProgramFiles"))
            .ok_or("Не найдена папка Program Files.")?;
        let installed = PathBuf::from(program_files).join("SSH Tunnel");
        let canonical = installed
            .canonicalize()
            .map_err(|_| "Установи SSH Tunnel через установщик из GitHub Releases.")?;
        let program = env::current_exe()
            .and_then(|path| path.canonicalize())
            .map_err(|error| error.to_string())?;
        if program.parent() != Some(canonical.as_path()) {
            return Err(
                "Обновление доступно для версии, установленной через установщик в Program Files."
                    .into(),
            );
        }
    }
    #[cfg(target_os = "macos")]
    if env::current_exe().map_err(|e| e.to_string())?
        != std::path::Path::new("/Applications/SSH Tunnel.app/Contents/MacOS/ssh-tunnel")
    {
        return Err("Для обновления установите SSH Tunnel в папку «Программы».".into());
    }
    let (_tag, asset, token) = latest()?
        .filter(|(tag, _, _)| tag == version)
        .ok_or("Версия релиза изменилась. Повторите проверку обновлений.")?;
    let data = download(&asset, token.as_deref(), &status, |url, t, progress| {
        fetch(url, t, Some(asset.size), progress)
    })?;
    #[cfg(target_os = "macos")]
    return stage_mac(version, &asset, &data).map_err(|e| e.to_string());
    #[cfg(windows)]
    {
        let update_dir = crate::Profiles::directory().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&update_dir).map_err(|e| e.to_string())?;
        let mut staging =
            tempfile::NamedTempFile::new_in(&update_dir).map_err(|e| e.to_string())?;
        staging.write_all(&data).map_err(|e| e.to_string())?;
        let pending = update_dir.join("pending-update.exe");
        staging.persist(&pending).map_err(|e| e.to_string())?;
        Ok(pending)
    }
}

#[cfg(windows)]
pub fn launch(installer: PathBuf) -> io::Result<()> {
    let result = Command::new(&installer)
        .args(["/SILENT", "/NORESTART", "/RESTARTAPP=1"])
        .spawn();
    match result {
        Ok(_) => Ok(()),
        Err(error) if error.raw_os_error() == Some(740) => {
            crate::elevation::run_as_admin(&installer, "/SILENT /NORESTART /RESTARTAPP=1")
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn rejects_other_platform_and_unsigned_packages() {
        let mut r = example();
        r.assets[0].name = "ssh-tunnel-windows-x64.exe".into();
        assert!(select(r, "5.1.2").is_err());
        let mut a = example().assets.remove(0);
        assert!(stage_mac("v5.1.3", &a, b"hello").is_err());
        a.notes = "<!-- ssh-tunnel-macos-signature:AAAA -->".into();
        assert!(stage_mac("v5.1.3", &a, b"hello").is_err());
    }
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires local package and release notes"]
    fn signed_package() {
        let bytes = std::fs::read(format!("билды/macOS/{ASSET}")).unwrap();
        let mut a = example().assets.remove(0);
        a.size = bytes.len() as u64;
        a.digest = Some(format!("sha256:{}", env::var("TEST_DIGEST").unwrap()));
        a.notes = env::var("TEST_NOTES").unwrap();
        verify(&bytes, &a).unwrap();
        assert!(stage_mac("v99.0.0", &a, &bytes).is_err());
        let path = stage_mac(&format!("v{}", env!("CARGO_PKG_VERSION")), &a, &bytes).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
    fn example() -> Release {
        Release {
            tag_name: "v5.1.3".into(),
            draft: false,
            prerelease: false,
            body: None,
            assets: vec![Asset {
                notes: String::new(),
                name: ASSET.into(),
                id: 1234,
                state: "uploaded".into(),
                size: 5,
                browser_download_url: format!("{WEB}/v5.1.3/{ASSET}"),
                digest: Some(
                    "sha256:2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
                        .into(),
                ),
            }],
        }
    }
    #[test]
    fn only_newer_official_releases() {
        for current in ["5.1.3", "5.1.10"] {
            assert!(select(example(), current).unwrap().is_none())
        }
        assert!(select(example(), "5.1.2").unwrap().is_some());
        let mut r = example();
        r.assets[0].browser_download_url.push_str("?other");
        assert!(select(r, "5.1.2").is_err());
        let mut r = example();
        r.assets[0].digest = None;
        assert!(select(r, "5.1.2").is_err());
        let mut r = example();
        r.prerelease = true;
        assert!(select(r, "5.1.2").is_err());
    }
    #[test]
    fn interrupted_public_download_falls_back_and_restarts_progress() {
        let status = Status::default();
        let a = example().assets.remove(0);
        let mut count = 0;
        let bytes = download(&a, None, &status, |url, token, report| {
            count += 1;
            assert!(token.is_none());
            assert_eq!(status.lock().unwrap().percent, 0);
            if count == 1 {
                assert_eq!(url, a.browser_download_url);
                report(2);
                assert_eq!(status.lock().unwrap().percent, 40);
                return Err(Failure::Network(28));
            }
            assert_eq!(url, format!("{API}/assets/1234"));
            if count == 2 {
                return Ok(b"he".to_vec());
            }
            report(5);
            Ok(b"hello".to_vec())
        })
        .unwrap();
        assert_eq!(bytes, b"hello");
        assert_eq!(count, 3);
        assert_eq!(status.lock().unwrap().percent, 100);
    }
    #[test]
    fn corrupted_data_never_completes() {
        let status = Status::default();
        let a = example().assets.remove(0);
        assert!(download(&a, Some("dummy"), &status, |url, _, report| {
            assert!(url.starts_with(API));
            report(5);
            Ok(b"jello".to_vec())
        })
        .unwrap_err()
        .contains("SHA-256"));
        assert!(status.lock().unwrap().percent < 100);
        assert!(verify(b"hel", &a).is_err());
    }
    #[test]
    #[ignore = "online GitHub integration check, downloads but never executes the public installer"]
    fn live_github() {
        let bytes = fetch(&format!("{API}/latest"), None, None, |_| {}).unwrap();
        let (_, a) = select(serde_json::from_slice(&bytes).unwrap(), "0.0.0")
            .unwrap()
            .unwrap();
        for url in [&a.browser_download_url, &format!("{API}/assets/{}", a.id)] {
            let data = fetch(url, None, Some(a.size), |_| {}).unwrap();
            verify(&data, &a).unwrap();
            println!("verified {} bytes via {}", data.len(), url);
        }
    }
}

#[cfg(target_os = "macos")]
fn stage_mac(tag: &str, asset: &Asset, data: &[u8]) -> io::Result<PathBuf> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let invalid = || io::Error::other("Не удалось подтвердить подпись обновления SSH Tunnel.");
    let signature = asset
        .notes
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("<!-- ssh-tunnel-macos-signature:")?
                .strip_suffix(" -->")
        })
        .filter(|s| s.len() <= 104)
        .and_then(|s| STANDARD.decode(s).ok())
        .ok_or_else(invalid)?;
    let dir = tempfile::Builder::new()
        .prefix("ssh-tunnel-update-")
        .tempdir()?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700))?;
    let key = dir.path().join("public.pem");
    let sig = dir.path().join("signature");
    let message = dir.path().join("manifest");
    std::fs::write(&key, include_bytes!("../macos/update-public.pem"))?;
    std::fs::write(&sig, signature)?;
    let digest = asset.digest.as_deref().ok_or_else(invalid)?;
    std::fs::write(&message, format!("{tag} {ASSET} {digest}\n"))?;
    if !Command::new("/usr/bin/openssl")
        .env_clear()
        .args(["dgst", "-sha256", "-verify"])
        .arg(key)
        .arg("-signature")
        .arg(sig)
        .arg(message)
        .output()?
        .status
        .success()
    {
        return Err(invalid());
    }
    let pending = dir.path().join(ASSET);
    std::fs::write(&pending, data)?;
    std::fs::write(dir.path().join("version"), tag.trim_start_matches('v'))?;
    let _ = dir.keep();
    Ok(pending)
}

#[cfg(target_os = "macos")]
pub fn launch(installer: PathBuf) -> io::Result<()> {
    let dir = installer
        .parent()
        .ok_or_else(|| io::Error::other("Missing package directory"))?;
    let expected = std::fs::read_to_string(dir.join("version"))?;
    if !Command::new("/usr/bin/open")
        .args(["-b", "com.apple.installer"])
        .arg(&installer)
        .status()?
        .success()
    {
        return Err(io::Error::other("Не удалось открыть установщик macOS."));
    }
    // The installer launches the client in the console user session. Only clean up here.
    Command::new("/bin/sh").env_clear().arg("-c").arg(r#"
        app='/Applications/SSH Tunnel.app'
        i=0
        while [ "$i" -lt 300 ]; do
            i=$((i+1))
            /bin/sleep 2
            installed=$(/usr/sbin/pkgutil --pkg-info-plist com.sshvpn-connect.ssh-tunnel.pkg 2>/dev/null | /usr/bin/plutil -extract pkg-version raw -o - - 2>/dev/null)
            if [ "$installed" = "$1" ] && [ "$(/usr/bin/plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist")" = "$1" ]; then
                break
            fi
        done
        /bin/rm -f "$2/ssh-tunnel-macos-arm64.pkg" "$2/manifest" "$2/version" "$2/public.pem" "$2/signature"
        /bin/rmdir "$2"
    "#).arg("ssh-tunnel-restart").arg(expected).arg(dir)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    Ok(())
}
