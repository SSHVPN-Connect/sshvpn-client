use serde::Deserialize;
use std::{
    env,
    io::{self, Read, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

const ASSET: &str = "ssh-tunnel-setup-x64.exe";
const API: &str = "https://api.github.com/repos/SSHVPN-Connect/sshvpn-client/releases";
const WEB: &str = "https://github.com/SSHVPN-Connect/sshvpn-client/releases/download";
const MAX: u64 = 50 * 1024 * 1024;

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
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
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
    let asset = r
        .assets
        .into_iter()
        .find(|a| {
            a.name == ASSET
                && a.state == "uploaded"
                && a.id > 0
                && (1..=MAX).contains(&a.size)
                && a.browser_download_url == format!("{WEB}/{tag}/{ASSET}")
                && a.digest
                    .as_deref()
                    .and_then(|d| d.strip_prefix("sha256:"))
                    .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        })
        .ok_or("В релизе нет установщика Windows с проверяемой SHA-256.")?;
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
    let mut cmd = Command::new(crate::tunnel::system_program("curl.exe").map_err(Failure::Local)?);
    cmd.creation_flags(0x08000000)
        .env_remove("SSH_TUNNEL_GITHUB_TOKEN")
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

pub fn check() -> Result<Option<String>, String> {
    Ok(latest()?.map(|(tag, _, _)| tag))
}

fn verify(data: &[u8], asset: &Asset) -> Result<(), String> {
    if data.len() as u64 != asset.size || asset.size > MAX {
        return Err("Размер установщика не совпадает с данными GitHub.".into());
    }
    let mut hash = [0u8; 32];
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

    let (_tag, asset, token) = latest()?
        .filter(|(tag, _, _)| tag == version)
        .ok_or("Версия релиза изменилась. Повторите проверку обновлений.")?;
    let data = download(&asset, token.as_deref(), &status, |url, t, progress| {
        fetch(url, t, Some(asset.size), progress)
    })?;
    let update_dir = crate::Profiles::directory().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&update_dir).map_err(|e| e.to_string())?;
    let mut staging = tempfile::NamedTempFile::new_in(&update_dir).map_err(|e| e.to_string())?;
    staging.write_all(&data).map_err(|e| e.to_string())?;
    let pending = update_dir.join("pending-update.exe");
    staging.persist(&pending).map_err(|e| e.to_string())?;
    Ok(pending)
}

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
    fn example() -> Release {
        Release {
            tag_name: "v5.1.3".into(),
            draft: false,
            prerelease: false,
            assets: vec![Asset {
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
