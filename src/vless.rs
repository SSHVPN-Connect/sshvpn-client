use crate::CommandExt;
use crate::{credentials, tunnel::system_program, Mode, SavedProfile};
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE},
    Engine as _,
};
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};
use url::Url;

pub(crate) mod xray;

const BAD: &str = "Некорректная ссылка VLESS.";
const UNSUP: &str = "VLESS: неподдерживаемый транспорт или параметры защиты.";
const FETCH: &str = "Не удалось загрузить подписку VLESS по HTTPS.";
const EMPTY: &str = "В подписке нет поддерживаемых узлов VLESS.";

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Node {
    pub name: String,
    pub endpoint: String,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Subscription {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub announcement: Option<Vec<u8>>,
    pub source: Vec<u8>,
    pub nodes: Vec<Node>,
    pub selected: usize,
}

fn parse(link: &str) -> Result<(Node, Value), String> {
    if link.len() > 16384 || !link.starts_with("vless://") || link.chars().any(char::is_control) {
        return Err(BAD.into());
    }
    let u = Url::parse(link).map_err(|_| BAD)?;
    let host = u.host_str().ok_or(BAD)?;
    let port = u.port().filter(|p| *p > 0).ok_or(BAD)?;
    let id = u.username();
    if u.password().is_some()
        || !matches!(u.path(), "" | "/")
        || id.len() != 36
        || !id.bytes().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
    {
        return Err(BAD.into());
    }
    let endpoint = format!("{host}:{port}");
    let name = percent_encoding::percent_decode_str(u.fragment().unwrap_or(""))
        .decode_utf8_lossy()
        .chars()
        .filter(|c| !c.is_control())
        .take(96)
        .collect::<String>();
    let node = Node {
        name: if name.trim().is_empty() {
            endpoint.clone()
        } else {
            name
        },
        endpoint,
    };
    let params = u.query_pairs().collect::<std::collections::HashMap<_, _>>();
    let get = |k: &str| params.get(k).map(|s| s.as_ref()).unwrap_or("");
    let server = host.trim_matches(['[', ']']);
    if server.is_empty()
        || !server
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-:".contains(&c))
        || params.values().any(|v| v.chars().any(char::is_control))
    {
        return Err(BAD.into());
    }
    let mut out =
        json!({"type":"vless","tag":"proxy","server":server,"server_port":port,"uuid":id});
    if !matches!(get("encryption"), "" | "none")
        || !matches!(get("headerType"), "" | "none")
        || !matches!(get("flow"), "" | "xtls-rprx-vision")
        || matches!(get("allowInsecure"), "1" | "true")
    {
        return Err(UNSUP.into());
    }
    let security = get("security");
    if !get("flow").is_empty() {
        if !matches!(security, "tls" | "reality") || !matches!(get("type"), "" | "tcp" | "raw") {
            return Err(UNSUP.into());
        }
        out["flow"] = json!(get("flow"));
    }
    match security {
        "tls" | "reality" => {
            let mut tls = json!({"enabled":true,"server_name":if get("sni").is_empty(){server}else{get("sni")}});
            if !get("alpn").is_empty() {
                tls["alpn"] = json!(get("alpn").split(',').collect::<Vec<_>>())
            }
            if security == "reality" || !matches!(get("fp"), "" | "none") {
                tls["utls"] = json!({"enabled":true,"fingerprint":if matches!(get("fp"),""|"none"){"chrome"}else{get("fp")}});
            }
            if security == "reality" {
                let key = get("pbk").trim_end_matches('=');
                let sid = get("sid");
                if !base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(key)
                    .is_ok_and(|k| k.len() == 32)
                    || sid.len() > 16
                    || sid.len() % 2 != 0
                    || !sid.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(BAD.into());
                }
                tls["reality"] = json!({"enabled":true,"public_key":key,"short_id":sid});
            }
            out["tls"] = tls;
        }
        "" | "none" if get("pbk").is_empty() => {}
        _ => return Err(UNSUP.into()),
    }
    match get("type") {
        "" | "tcp" | "raw" => {}
        "ws" | "httpupgrade" | "http" | "h2" => {
            let ty = if get("type") == "h2" {
                "http"
            } else {
                get("type")
            };
            let mut transport =
                json!({"type":ty,"path":if get("path").is_empty(){"/"}else{get("path")}});
            if !get("host").is_empty() {
                match ty {
                    "ws" => transport["headers"] = json!({"Host":get("host")}),
                    "http" => transport["host"] = json!([get("host")]),
                    _ => transport["host"] = json!(get("host")),
                }
            }
            out["transport"] = transport;
        }
        "grpc" if get("mode") != "multi" => {
            out["transport"] = json!({"type":"grpc","service_name":get("serviceName")})
        }
        _ => return Err(UNSUP.into()),
    }
    Ok((node, out))
}

pub fn configuration(link: &str, routes: &[String], split: bool) -> Result<Value, String> {
    let (_, out) = parse(link)?;
    tun_config(out, routes, split)
}

#[cfg(windows)]
pub fn service_configuration(link: &str, routes: &[String], split: bool) -> Result<Value, String> {
    if !link.starts_with('{') {
        return configuration(link, routes, split);
    }
    // The privileged service accepts only a local bridge description, never an Xray config.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct LocalBridge {
        port: u16,
        password: String,
        targets: Vec<std::net::Ipv4Addr>,
    }
    let b: LocalBridge = serde_json::from_str(link).map_err(|_| BAD)?;
    if b.port == 0
        || b.password.len() != 48
        || !b.password.bytes().all(|c| c.is_ascii_hexdigit())
        || !(1..=64).contains(&b.targets.len())
    {
        return Err(BAD.into());
    }
    let out = json!({"type":"socks","tag":"proxy","server":"127.0.0.1","server_port":b.port,
        "version":"5","username":"vpn","password":b.password});
    let mut cfg = tun_config(out, routes, split)?;
    // Xray runs outside sing-box. Its upstream connections must bypass the virtual adapter.
    cfg["inbounds"][0]["route_exclude_address"] = json!(b
        .targets
        .iter()
        .map(|ip| format!("{ip}/32"))
        .collect::<Vec<_>>());
    cfg["route"]["auto_detect_interface"] = json!(false);
    Ok(cfg)
}

fn tun_config(out: Value, routes: &[String], split: bool) -> Result<Value, String> {
    if routes.len() > 32768
        || (split && routes.is_empty())
        || routes.iter().any(|s| {
            let Some((ip, bits)) = s.split_once('/') else {
                return true;
            };
            ip.parse::<std::net::Ipv4Addr>().is_err() || !bits.parse::<u8>().is_ok_and(|b| b <= 32)
        })
    {
        return Err(BAD.into());
    }
    let mut tun = json!({"type":"tun","tag":"tun-in","interface_name":"SSH Tunnel VLESS",
        "address":["172.29.255.1/30"],"auto_route":true,"stack":"system","strict_route":false});
    if !routes.is_empty() {
        tun["route_address"] = json!(routes);
    }
    Ok(
        json!({"log":{"level":"info"},"inbounds":[tun],"outbounds":[out],
        "dns":{"servers":[{"type":"local","tag":"local"}]},
        "route":{"auto_detect_interface":true,"default_domain_resolver":"local","final":"proxy"}}),
    )
}

fn announcement(lines: &str, prefix: &str) -> Option<String> {
    metadata(lines, prefix, &["announce", "sub-info-text"])
}

fn metadata(lines: &str, prefix: &str, keys: &[&str]) -> Option<String> {
    for key in keys {
        let Some(value) = lines.lines().find_map(|line| {
            let (name, value) = line.trim().strip_prefix(prefix)?.split_once(':')?;
            name.trim()
                .eq_ignore_ascii_case(key)
                .then_some(value.trim())
        }) else {
            continue;
        };
        if value.len() > 16384 {
            continue;
        }
        let mut message = if let Some(encoded) = value.strip_prefix("base64:") {
            let mut s = encoded.trim().to_owned();
            while s.len() % 4 != 0 {
                s.push('=');
            }
            let Some(decoded) = STANDARD
                .decode(&s)
                .or_else(|_| URL_SAFE.decode(&s))
                .ok()
                .and_then(|b| String::from_utf8(b).ok())
            else {
                continue;
            };
            decoded
        } else {
            value.to_owned()
        };
        message = message.replace("\\n", "\n").replace("\r\n", "\n");
        message.retain(|c| {
            c == '\n'
                || (!c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        });
        let text = message.trim().trim_start_matches('\u{feff}').trim();
        if !text.is_empty() && text != "0" {
            return Some(text.chars().take(2048).collect());
        }
    }
    None
}

// curl --include may emit proxy and redirect headers before the final response.
struct Feed<'a> {
    body: &'a [u8],
    notice: Option<String>,
    title: Option<String>,
}

fn feed(data: &[u8]) -> Result<Feed<'_>, String> {
    let mut body = data;
    let mut headers = &[][..];
    while body.starts_with(b"HTTP/") {
        let end = body
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or(FETCH)?;
        headers = &body[..end];
        body = &body[end + 4..];
        if data.len() - body.len() > 256 * 1024 {
            return Err(FETCH.into());
        }
    }
    if body.len() > crate::http::MAX_BYTES {
        return Err(FETCH.into());
    }
    let headers = String::from_utf8_lossy(headers);
    let title = metadata(&headers, "", &["profile-title"])
        .filter(|s| !s.contains("://") && !s.contains('\n') && s.chars().count() <= 96);
    Ok(Feed { body, notice: announcement(&headers, ""), title })
}

#[cfg(test)]
fn unpack(data: &[u8]) -> Result<Vec<(Node, String)>, String> {
    unpack_feed(data, &mut None)
}

fn unpack_feed(data: &[u8], notice: &mut Option<String>) -> Result<Vec<(Node, String)>, String> {
    if data.len() > crate::http::MAX_BYTES {
        return Err(FETCH.into());
    }
    let text = std::str::from_utf8(data)
        .map_err(|_| EMPTY)?
        .trim_start_matches('\u{feff}')
        .trim();
    let decoded;
    let text = if text.starts_with(['{', '[']) || text.contains("://") {
        text
    } else {
        let mut b: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
        while !b.len().is_multiple_of(4) {
            b.push('=')
        }
        decoded = STANDARD
            .decode(&b)
            .or_else(|_| URL_SAFE.decode(&b))
            .map_err(|_| EMPTY)?;
        std::str::from_utf8(&decoded)
            .map_err(|_| EMPTY)?
            .trim_start_matches('\u{feff}')
    };
    if notice.is_none() {
        *notice = announcement(text, "#");
    }
    if text.trim_start().starts_with(['{', '[']) {
        let entries = xray::json_entries(text.as_bytes());
        return if entries.is_empty() {
            Err(EMPTY.into())
        } else {
            Ok(entries)
        };
    }
    let mut nodes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| s.starts_with("vless://"))
    {
        if !seen.insert(line) {
            continue;
        }
        if let Some(pair) = xray::xhttp(line) {
            nodes.push(pair);
            if nodes.len() > 1024 {
                return Err("В подписке больше 1024 узлов.".into());
            }
            continue;
        }
        if let Ok((node, _)) = parse(line) {
            nodes.push((node, line.to_owned()));
            if nodes.len() > 1024 {
                return Err("В подписке больше 1024 узлов.".into());
            }
        }
    }
    if nodes.is_empty() {
        return Err(EMPTY.into());
    }
    Ok(nodes)
}

fn download_as(source: &str, agent: &str) -> Result<Vec<u8>, String> {
    crate::http::subscription(source, agent).map_err(|_| FETCH.into())
}

pub fn prepare(p: SavedProfile, input: &str) -> Result<SavedProfile, String> {
    let agent = if cfg!(windows) {
        concat!("Happ/3.0 (Windows; SSH-Tunnel/", env!("CARGO_PKG_VERSION"), ")")
    } else {
        concat!("Happ/3.0 (macOS; SSH-Tunnel/", env!("CARGO_PKG_VERSION"), ")")
    };
    prepare_using(
        p,
        input,
        |url| download_as(url, concat!("SSH-Tunnel/", env!("CARGO_PKG_VERSION"))),
        |url| download_as(url, agent),
    )
}

fn prepare_using(
    mut p: SavedProfile,
    input: &str,
    fetch: impl FnOnce(&str) -> Result<Vec<u8>, String>,
    compatible: impl FnOnce(&str) -> Result<Vec<u8>, String>,
) -> Result<SavedProfile, String> {
    p.name = p.name.trim().to_owned();
    let text = input.trim();
    if text.is_empty() && p.encrypted_secret.is_some() {
        if p.name.trim().is_empty() {
            return Err("Enter a profile name.".into());
        }
        return Ok(p);
    }
    let (node, secret) = if text.starts_with("https://") {
        let response = fetch(text)?;
        let Feed { body, mut notice, mut title } = feed(&response)?;
        let mut entries = match unpack_feed(body, &mut notice) {
            Ok(entries) => entries,
            Err(error) if error == EMPTY => Vec::new(),
            Err(error) => return Err(error),
        };
        // Some providers serve HTML to unknown clients, or advertise their
        // automatic groups only in the Happ representation of a mixed feed.
        let mixed = entries.iter().any(|(_, link)| link.starts_with('{'))
            && entries.iter().any(|(_, link)| link.starts_with("vless://"));
        if entries.is_empty() || mixed {
            let extra = compatible(text).and_then(|data| {
                let mut other = feed(&data)?;
                let nodes = unpack_feed(other.body, &mut other.notice)?;
                notice = notice.take().or(other.notice);
                title = title.take().or(other.title);
                Ok(nodes)
            });
            if entries.is_empty() {
                entries = extra?;
            } else if let Ok(extra) = extra {
                // A plain list returned twice can rotate endpoints. Keep the
                // original list unless the alternate response supplies JSON.
                let json = extra.into_iter().filter(|(_, s)| s.starts_with('{')).collect();
                entries = xray::merge(entries, json);
            }
        }
        if entries.len() > 1024 {
            return Err("В подписке больше 1024 узлов.".into());
        }
        let (nodes, links): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
        let old = p
            .subscription
            .as_ref()
            .and_then(|s| s.nodes.get(s.selected));
        // Nodes can share a display name and endpoint but use different credentials.
        let exact = old.and_then(|_| {
            let secret = credentials::decrypt(p.encrypted_secret.as_ref()?).ok()?;
            let previous = selected_link(&p, secret).ok()?;
            links.iter().position(|link| link == &previous)
        });
        let index = exact
            .or_else(|| {
                old.and_then(|n| {
                    nodes
                        .iter()
                        .position(|v| v == n)
                        .or_else(|| {
                            nodes.iter().position(|v| {
                                !n.endpoint.starts_with("JSON · ") && v.endpoint == n.endpoint
                            })
                        })
                        .or_else(|| nodes.iter().position(|v| v.name == n.name))
                })
            })
            .unwrap_or(0);
        let source = credentials::encrypt(text).map_err(|_| FETCH)?;
        if p.name.trim().is_empty() {
            let url = Url::parse(text).map_err(|_| FETCH)?;
            p.name = title.unwrap_or_else(|| url.host_str().unwrap_or("VLESS").into());
        }
        let node = nodes[index].clone();
        p.subscription = Some(Subscription {
            announcement: notice.and_then(|s| credentials::encrypt(&s).ok()),
            source,
            nodes,
            selected: index,
        });
        (node, serde_json::to_string(&links).map_err(|_| BAD)?)
    } else if let Some(pair) = xray::xhttp(text) {
        p.subscription = None;
        pair
    } else {
        let (node, _) = parse(text)?;
        p.subscription = None;
        (node, text.to_owned())
    };
    if p.name.trim().is_empty() {
        p.name = node.name
    }
    p.connection = crate::tunnel::Profile {
        server: node.endpoint,
        user: "VLESS".into(),
        ..Default::default()
    };
    p.encrypted_secret = Some(credentials::encrypt(&secret).map_err(|e| e.to_string())?);
    Ok(p)
}

pub fn selected_link(profile: &SavedProfile, secret: String) -> Result<String, String> {
    if let Some(sub) = &profile.subscription {
        let list: Vec<String> = serde_json::from_str(&secret).map_err(|_| BAD)?;
        let link = list.get(sub.selected).ok_or(BAD)?;
        if link.starts_with('{') {
            if sub.nodes.get(sub.selected) != Some(&xray::node(link)?) {
                return Err(BAD.into());
            }
            return Ok(link.clone());
        }
        if sub.nodes.get(sub.selected) != Some(&parse(link)?.0) {
            return Err(BAD.into());
        }
        return Ok(link.clone());
    }
    Ok(secret)
}

// Route one fixed destination through the same VLESS outbound as the VPN.
// No TUN, system proxy, or default route changes during a probe.
fn probe(engine: &std::path::Path, link: &str, target: &str) -> Option<u128> {
    let url = Url::parse(target).ok()?;
    let host = url.host_str()?;
    let port = url.port_or_known_default()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").ok()?;
    let local = listener.local_addr().ok()?.port();
    let mut config = configuration(link, &[], false).ok()?;
    config["inbounds"] = json!([{
        "type":"direct", "listen":"127.0.0.1", "listen_port":local,
        "override_address":host, "override_port":port
    }]);
    let job = crate::tunnel_job::TunnelJob::new().ok()?;
    let mut command = Command::new(engine);
    command
        .creation_flags(0x08000000)
        .args(["run", "--disable-color", "-c", "stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = job.spawn(&mut command).ok()?;
    let err = child.stderr.take()?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        for line in BufReader::new(err).lines().map_while(Result::ok) {
            if line.contains("sing-box started") {
                let _ = tx.send(());
            }
        }
    });
    drop(listener);
    child
        .stdin
        .take()?
        .write_all(&serde_json::to_vec(&config).ok()?)
        .ok()?;
    rx.recv_timeout(Duration::from_secs(5)).ok()?;
    let mut curl = Command::new(system_program("curl.exe").ok()?);
    curl.creation_flags(0x08000000)
        .args([
            "-q",
            "--silent",
            "--noproxy",
            "*",
            "--connect-timeout",
            "6",
            "--max-time",
            "9",
            "--connect-to",
            &format!("{host}:{port}:127.0.0.1:{local}"),
            "--output",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
            "--write-out",
            "%{http_code} %{time_total}",
            target,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = job.spawn(&mut curl).ok()?.wait_with_output().ok()?;
    if !output.status.success() || child.try_wait().ok()?.is_some() {
        return None;
    }
    response_ms(&output.stdout)
}

fn response_ms(stdout: &[u8]) -> Option<u128> {
    let text = std::str::from_utf8(stdout).ok()?;
    let seconds = text.trim().strip_prefix("204 ")?.parse::<f64>().ok()?;
    (seconds.is_finite() && seconds >= 0.).then(|| (seconds * 1000.).round().max(1.) as u128)
}

type Key = (u64, usize);
pub fn probe_id(profile: &SavedProfile) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    profile.encrypted_secret.hash(&mut hash);
    hash.finish()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Measurement {
    pub https_ms: u128,
}

impl Measurement {
    // INCY Ping estimates latency from a proxied GET. Keep the raw duration for diagnostics.
    pub fn estimated_ms(self) -> u128 {
        ((self.https_ms * 10 + 16) / 33).max(1)
    }
}

#[derive(Default)]
pub struct Latency {
    profile_id: Option<u64>,
    pub values: std::collections::HashMap<Key, Option<Measurement>>,
    pub active: std::collections::HashSet<Key>,
    pub total: usize,
    rx: Option<mpsc::Receiver<ProbeEvent>>,
}
enum ProbeEvent {
    Started(Key),
    Done(Key, Option<Measurement>),
}
impl Latency {
    pub fn running(&self) -> bool {
        self.rx.is_some()
    }

    pub fn checking(&self, profile: &SavedProfile) -> bool {
        self.running() && self.profile_id == Some(probe_id(profile))
    }

    pub fn start(&mut self, profile: &SavedProfile) {
        let engine = std::env::current_exe().ok().map(|p| {
            p.with_file_name(if cfg!(windows) {
                "sing-box.exe"
            } else {
                "sing-box"
            })
        });
        self.start_with_engine(profile, engine);
    }

    fn start_with_engine(&mut self, p: &SavedProfile, engine: Option<std::path::PathBuf>) {
        if self.running() || p.mode != Mode::Vless {
            return;
        }
        let mut items = Vec::new();
        {
            let id = probe_id(p);
            self.profile_id = Some(id);
            let secret = p
                .encrypted_secret
                .as_ref()
                .and_then(|b| credentials::decrypt(b).ok());
            let links = if p.subscription.is_some() {
                secret
                    .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
                    .unwrap_or_default()
            } else {
                secret.into_iter().collect()
            };
            for i in 0..p.subscription.as_ref().map_or(1, |s| s.nodes.len()) {
                items.push(((id, i), links.get(i).cloned()));
            }
        }
        let (tx, rx) = mpsc::channel();
        self.values.clear();
        self.active.clear();
        self.total = items.len();
        self.rx = Some(rx);
        let items = Arc::new(items);
        for i in 0..items.len().min(4) {
            let tx = tx.clone();
            let items = items.clone();
            let engine = engine.clone();
            thread::spawn(move || {
                for (key, link) in items.iter().skip(i).step_by(4) {
                    if tx.send(ProbeEvent::Started(*key)).is_err() {
                        break;
                    }
                    let result = engine
                        .as_ref()
                        .zip(link.as_ref())
                        .and_then(|(exe, uri)| {
                            let target = "https://cp.cloudflare.com/generate_204";
                            if uri.starts_with('{') {
                                return xray::probe(uri, target);
                            }
                            probe(exe, uri, target)
                        })
                        .map(|https_ms| Measurement { https_ms });
                    if tx.send(ProbeEvent::Done(*key, result)).is_err() {
                        break;
                    }
                }
            });
        }
    }
    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(ProbeEvent::Started(key)) => {
                        self.active.insert(key);
                    }
                    Ok(ProbeEvent::Done(key, value)) => {
                        self.active.remove(&key);
                        self.values.insert(key, value);
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.active.clear();
                        self.rx = None;
                        break;
                    }
                    Err(_) => break,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
