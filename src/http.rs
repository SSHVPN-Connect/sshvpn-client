//! Bounded HTTPS requests shared by subscriptions and the routing catalog.
use crate::{tunnel::system_program, CommandExt};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};
use url::Url;
pub(crate) const MAX_BYTES: usize = 4 * 1024 * 1024;
const FETCH: &str = "Не удалось загрузить данные по HTTPS.";
pub(crate) fn get(source: &str, agent: &str) -> Result<Vec<u8>, String> {
    request(source, agent, false)
}

pub(crate) fn subscription(source: &str, agent: &str) -> Result<Vec<u8>, String> {
    request(source, agent, true)
}

fn request(source: &str, agent: &str, headers: bool) -> Result<Vec<u8>, String> {
    let url = Url::parse(source).map_err(|_| FETCH)?;
    if source.len() > 8192
        || url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || source
            .chars()
            .any(|c| c.is_control() || matches!(c, '"' | '\\'))
    {
        return Err(FETCH.into());
    }
    // Avoid exposing the subscription token in the process command line.
    let limit = MAX_BYTES + if headers { 256 * 1024 } else { 0 };
    let mut child = Command::new(system_program("curl.exe")?)
        .creation_flags(0x08000000)
        .args([
            "-q",
            "--globoff",
            "--silent",
            "--fail",
            "--location",
            "--max-redirs",
            "4",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "8",
            "--max-time",
            "25",
            "--max-filesize",
            &MAX_BYTES.to_string(),
            "--user-agent",
            agent,
            "--config",
            "-",
        ])
        .args(headers.then_some("--include"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FETCH)?;
    let mut data = Vec::new();
    let written = writeln!(child.stdin.take().unwrap(), "url = \"{}\"", url.as_str());
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(limit as u64 + 1)
        .read_to_end(&mut data);
    if !child.wait().is_ok_and(|s| s.success())
        || written.is_err()
        || read.is_err()
        || data.len() > limit
    {
        return Err(FETCH.into());
    }
    Ok(data)
}
#[cfg(test)]
mod tests {
    #[test]
    fn reject_invalid_sources_before_spawning_curl() {
        for value in [
            "http://example.org",
            "https://user@example.org",
            "https://example.org/\nnext",
            "file:///local",
        ] {
            assert_eq!(super::get(value, "test").unwrap_err(), super::FETCH);
        }
    }
}
