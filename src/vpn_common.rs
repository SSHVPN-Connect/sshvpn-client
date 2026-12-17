pub(crate) struct VpnConfig {
    pub profile: crate::tunnel::Profile,
    pub profile_name: String,
    pub password_auth: bool,
    pub password: String,
    pub split: Option<Vec<crate::profiles::Ipv4Prefix>>,
    pub ru_cache: Option<std::path::PathBuf>,
    pub adapter_id: Option<u128>,
}

use std::{
    io::{self, Read},
    net::Ipv4Addr,
    process::Child,
    sync::atomic::{AtomicBool, Ordering},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
pub(crate) const HELLO: &[u8; 8] = b"SSHVPN1\n";
pub(crate) const MULTI_HELLO: &[u8; 8] = b"SSHVPN2\n";
pub(crate) fn read_greeting(reader: &mut impl Read) -> io::Result<Ipv4Addr> {
    let mut greeting = [0; HELLO.len()];
    reader.read_exact(&mut greeting)?;
    match &greeting {
        HELLO => Ok(Ipv4Addr::new(172, 31, 255, 2)),
        MULTI_HELLO => {
            let mut address = [0; 4];
            reader.read_exact(&mut address)?;
            if address[..3] != [172, 31, 252] || address[3] % 4 != 2 {
                return Err(io::Error::other(
                    "Invalid IPv4 address assigned by the VPN server.",
                ));
            }
            Ok(address.into())
        }
        _ => Err(io::Error::other("Unexpected VPN server handshake.")),
    }
}

pub(crate) fn bounded_output(
    mut process: Child,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<std::process::Output, String> {
    fn drain(mut stream: impl Read + Send + 'static) -> JoinHandle<io::Result<Vec<u8>>> {
        thread::spawn(move || {
            let mut data = Vec::new();
            stream.read_to_end(&mut data)?;
            Ok(data)
        })
    }
    let stdout = drain(process.stdout.take().expect("piped stdout"));
    let stderr = drain(process.stderr.take().expect("piped stderr"));
    let start = Instant::now();
    loop {
        let cancelled = cancel.load(Ordering::Acquire);
        if cancelled || start.elapsed() >= timeout {
            let _ = process.kill();
            let _ = process.wait();
            return Err(if cancelled {
                "Подключение отменено."
            } else {
                "Превышено время выполнения команды."
            }
            .into());
        }
        match process.try_wait() {
            Ok(Some(_)) if !stdout.is_finished() || !stderr.is_finished() => {
                thread::sleep(Duration::from_millis(5))
            }
            Ok(Some(status)) => {
                let read = |handle: JoinHandle<io::Result<Vec<u8>>>| {
                    handle
                        .join()
                        .map_err(|_| "Ошибка чтения ответа.".to_owned())?
                        .map_err(|error| error.to_string())
                };
                return Ok(std::process::Output {
                    status,
                    stdout: read(stdout)?,
                    stderr: read(stderr)?,
                });
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                let _ = process.kill();
                let _ = process.wait();
                return Err(error.to_string());
            }
        }
    }
}
