// Import only VLESS transport settings. Never execute a subscription's inbound,
// API, filesystem, DNS, policy or routing configuration.
use super::{Measurement, Node, BAD, UNSUP};
use serde_json::{json, Value};
use std::io::Write;
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use url::Url;

fn fields(v: &Value, keys: &str) -> Value {
    let mut dst = json!({});
    for k in keys.split_whitespace() {
        if !v[k].is_null() {
            dst[k] = v[k].clone();
        }
    }
    dst
}
fn member(v: &Value) -> Option<Value> {
    if v["protocol"] != "vless" {
        return None;
    }
    let server = &v["settings"]["vnext"][0];
    let host = server["address"].as_str()?;
    let port = u16::try_from(server["port"].as_u64()?).ok()?;
    let user = &server["users"][0];
    let id = user["id"].as_str()?;
    if port == 0
        || host.is_empty()
        || host.len() > 253
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
        || id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
        || !matches!(user["encryption"].as_str(), None | Some("none"))
        || !matches!(user["flow"].as_str(), None | Some("" | "xtls-rprx-vision"))
    {
        return None;
    }
    let st = &v["streamSettings"];
    let mut stream = fields(st, "security network");
    match st["network"].as_str()? {
        "xhttp" | "splithttp" => {
            let x = if st["xhttpSettings"].is_object() {
                &st["xhttpSettings"]
            } else {
                &st["splithttpSettings"]
            };
            let mut cfg = fields(x, "path host mode");
            let e = &x["extra"];
            if !e["downloadSettings"].is_null() {
                return None;
            }
            if e.is_object() {
                cfg["extra"]=fields(e,"headers xPaddingBytes noGRPCHeader noSSEHeader scMaxEachPostBytes scMinPostsIntervalMs scMaxBufferedPosts xmux xPaddingObfsMode xPaddingKey xPaddingHeader xPaddingPlacement xPaddingMethod sessionPlacement seqPlacement uplinkDataPlacement uplinkChunkSize sessionKey seqKey uplinkDataKey scStreamUpServerSecs");
            }
            stream["network"] = json!("xhttp");
            stream["xhttpSettings"] = cfg;
        }
        "raw" | "tcp" => {}
        _ => return None,
    }
    match st["security"].as_str().unwrap_or("none") {
        "tls" => {
            let tls = &st["tlsSettings"];
            if tls["allowInsecure"] == true {
                return None;
            }
            stream["tlsSettings"] = fields(tls, "serverName fingerprint alpn");
        }
        "reality" => {
            stream["realitySettings"] = fields(
                &st["realitySettings"],
                "serverName fingerprint publicKey password shortId spiderX",
            )
        }
        "none" | "" => {}
        _ => return None,
    }
    Some(
        json!({"protocol":"vless","settings":{"vnext":[{"address":host,"port":port,"users":[{"id":id,"encryption":"none","flow":user["flow"].as_str().unwrap_or("")}]}]},"streamSettings":stream}),
    )
}

fn entry(name: &str, members: Vec<Value>) -> Option<(Node, String)> {
    if members.is_empty() || members.len() > 64 {
        return None;
    }
    let addr = &members[0]["settings"]["vnext"][0];
    let endpoint = if members.len() > 1 {
        format!("JSON · {} VLESS", members.len())
    } else {
        format!("{}:{}", addr["address"].as_str()?, addr["port"].as_u64()?)
    };
    let name: String = name
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(96)
        .collect();
    let node = Node {
        name: if name.is_empty() {
            endpoint.clone()
        } else {
            name
        },
        endpoint,
    };
    let secret = json!({"name":node.name,"members":members}).to_string();
    (secret.len() <= 512 * 1024).then_some((node, secret))
}

pub fn json_entries(data: &[u8]) -> Vec<(Node, String)> {
    if data.len() > crate::http::MAX_BYTES {
        return vec![];
    }
    let Ok(v) = serde_json::from_slice::<Value>(data) else {
        return vec![];
    };
    let items = match v {
        Value::Array(a) => a,
        _ => vec![v],
    };
    let mut entries = vec![];
    let mut bytes = 0;
    for x in items {
        let Some(outs) = x["outbounds"].as_array() else {
            continue;
        };
        if outs.len() > 128 {
            continue;
        }
        let mut members = vec![];
        if let Some(bals) = x["routing"]["balancers"].as_array() {
            for bal in bals {
                if !matches!(
                    bal["strategy"]["type"].as_str(),
                    Some("leastLoad" | "leastPing")
                ) {
                    continue;
                }
                let Some(selectors) = bal["selector"].as_array() else {
                    continue;
                };
                if selectors.len() > 128 {
                    continue;
                }
                members = outs
                    .iter()
                    .filter(|o| {
                        o["tag"].as_str().is_some_and(|tag| {
                            selectors
                                .iter()
                                .filter_map(Value::as_str)
                                .any(|s| !s.is_empty() && tag.starts_with(s))
                        })
                    })
                    .filter_map(member)
                    .collect();
                if !members.is_empty() {
                    break;
                }
            }
        } else {
            members = outs.iter().filter_map(member).collect();
            if members.len() != 1 {
                continue;
            }
        }
        if let Some(pair) = entry(x["remarks"].as_str().unwrap_or(""), members) {
            bytes += pair.1.len();
            if bytes > crate::http::MAX_BYTES || entries.len() >= 1024 {
                return vec![];
            }
            entries.push(pair);
        }
    }
    entries
}

pub fn xhttp(link: &str) -> Option<(Node, String)> {
    if link.len() > 65536 || !link.starts_with("vless://") {
        return None;
    }
    let url = Url::parse(link).ok()?;
    let params = url
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    let get = |k: &str| params.get(k).map(|s| s.as_ref()).unwrap_or("");
    if url.password().is_some()
        || !matches!(url.path(), "" | "/")
        || link.chars().any(char::is_control)
        || !matches!(get("type"), "xhttp" | "splithttp")
        || !matches!(get("encryption"), "" | "none")
        || !matches!(get("allowInsecure"), "" | "0" | "false")
        || !get("flow").is_empty()
    {
        return None;
    }
    let extra = if get("extra").is_empty() {
        Value::Null
    } else {
        serde_json::from_str(get("extra")).ok()?
    };
    let mut st = json!({"network":"xhttp","security":get("security"),"xhttpSettings":{"path":get("path"),"host":get("host"),"mode":get("mode"),"extra":extra},
        "tlsSettings":{"serverName":get("sni"),"fingerprint":get("fp")},"realitySettings":{"serverName":get("sni"),"fingerprint":get("fp"),"publicKey":get("pbk"),"shortId":get("sid")}});
    if !get("alpn").is_empty() {
        st["tlsSettings"]["alpn"] = json!(get("alpn").split(',').collect::<Vec<_>>())
    }
    let o = json!({"protocol":"vless","settings":{"vnext":[{"address":url.host_str()?,"port":url.port()?,"users":[{"id":url.username()}]}]},"streamSettings":st});
    entry(
        &percent_encoding::percent_decode_str(url.fragment().unwrap_or("")).decode_utf8_lossy(),
        vec![member(&o)?],
    )
}

fn unpack(secret: &str) -> Result<(Node, Vec<Value>), String> {
    let v: Value = serde_json::from_str(secret).map_err(|_| BAD)?;
    let members = v["members"]
        .as_array()
        .ok_or(BAD)?
        .iter()
        .map(member)
        .collect::<Option<Vec<_>>>()
        .ok_or(UNSUP)?;
    let (node, _) = entry(v["name"].as_str().ok_or(BAD)?, members.clone()).ok_or(BAD)?;
    Ok((node, members))
}
pub fn node(secret: &str) -> Result<Node, String> {
    Ok(unpack(secret)?.0)
}

fn configuration(mut members: Vec<Value>, port: u16, pass: &str) -> Value {
    for (i, m) in members.iter_mut().enumerate() {
        m["tag"] = json!(format!("vpn-{i}"))
    }
    let group = members.len() > 1;
    let mut cfg = json!({"log":{"loglevel":"none"},"inbounds":[{"listen":"127.0.0.1","port":port,"protocol":"socks","settings":{"auth":"password","accounts":[{"user":"vpn","pass":pass}],"udp":true,"ip":"127.0.0.1"}}],"outbounds":members});
    if group {
        cfg["burstObservatory"] = json!({"subjectSelector":["vpn-"],"pingConfig":{"destination":"https://cp.cloudflare.com/generate_204","interval":"60s","sampling":2,"timeout":"5s"}});
        cfg["routing"] = json!({"balancers":[{"tag":"auto","selector":["vpn-"],"strategy":{"type":"leastLoad"},"fallbackTag":"vpn-0"}],"rules":[{"type":"field","network":"tcp,udp","balancerTag":"auto"}]});
    }
    cfg
}
pub struct Bridge {
    child: Child,
    #[cfg(windows)]
    _job: crate::tunnel_job::TunnelJob,
    #[cfg(windows)]
    pub request: Value,
    port: u16,
    password: String,
}
impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Bridge {
    pub fn stopped(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }
    pub fn start(secret: &str) -> Result<Self, String> {
        Prepared::new(secret)?.launch()
    }
}

// Pin the upstream addresses before macOS installs the tunnel DNS and routes.
// Reserve the local port until the helper has paused conflicting network services.
pub struct Prepared {
    listener: TcpListener,
    members: Vec<Value>,
    password: String,
    port: u16,
    pub request: Value,
}

impl Prepared {
    pub fn new(secret: &str) -> Result<Self, String> {
        let (_, mut members) = unpack(secret)?;
        let mut ips = vec![];
        let resolved = std::thread::scope(|scope| {
            let workers = members
                .iter()
                .map(|m| {
                    let host = m["settings"]["vnext"][0]["address"].as_str().unwrap();
                    scope.spawn(move || {
                        (host, 443)
                            .to_socket_addrs()
                            .ok()?
                            .find(|a| a.is_ipv4())
                            .map(|a| a.ip().to_string())
                    })
                })
                .collect::<Vec<_>>();
            workers
                .into_iter()
                .map(|t| t.join().ok().flatten())
                .collect::<Vec<_>>()
        });
        let mut targets = resolved.into_iter();
        members.retain_mut(|m| {
            let Some(ip) = targets.next().flatten() else {
                return false;
            };
            let addr = &mut m["settings"]["vnext"][0]["address"];
            let host = addr.clone();
            *addr = json!(ip);
            let st = &mut m["streamSettings"];
            if st["security"] == "tls"
                && st["tlsSettings"]["serverName"]
                    .as_str()
                    .unwrap_or("")
                    .is_empty()
            {
                st["tlsSettings"]["serverName"] = host.clone()
            }
            if st["network"] == "xhttp"
                && st["xhttpSettings"]["host"]
                    .as_str()
                    .unwrap_or("")
                    .is_empty()
            {
                st["xhttpSettings"]["host"] = host
            }
            if !ips.contains(&ip) {
                ips.push(ip)
            }
            true
        });
        if members.is_empty() {
            return Err("VLESS: серверы группы не найдены в DNS.".into());
        }
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|_| BAD)?;
        let port = listener.local_addr().map_err(|_| BAD)?.port();
        let mut bytes = [0u8; 24];
        getrandom::fill(&mut bytes).map_err(|_| BAD)?;
        let password = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let request = json!({"port":port,"password":password,"targets":ips});
        Ok(Self {
            listener,
            members,
            password,
            port,
            request,
        })
    }

    #[cfg(target_os = "macos")]
    pub fn connect(mut self, stop: &std::sync::atomic::AtomicBool) -> Result<Bridge, String> {
        if self.members.len() > 1 {
            // leastLoad has no observations at startup and uses vpn-0. Keep all
            // members for subsequent failover, but seed that slot with a live one.
            let chosen = initial_member(&self.members, stop, |m| {
                let (_, single) = entry("probe", vec![m.clone()])?;
                https(&single, "https://cp.cloudflare.com/generate_204", "3")
            });
            if let Some(i) = chosen {
                self.members.swap(0, i);
            }
        }
        if stop.load(std::sync::atomic::Ordering::Acquire) {
            return Err("Подключение отменено.".into());
        }
        self.launch()
    }

    fn launch(self) -> Result<Bridge, String> {
        let Self {
            listener,
            members,
            password,
            port,
            ..
        } = self;
        let cfg = configuration(members, port, &password);
        let exe = std::env::current_exe()
            .map_err(|_| BAD)?
            .with_file_name(if cfg!(windows) { "xray.exe" } else { "xray" });
        #[cfg(all(windows, test))]
        let exe = std::env::var_os("TEST_XRAY")
            .map(std::path::PathBuf::from)
            .unwrap_or(exe);
        drop(listener);
        let mut command = Command::new(exe);
        command
            .args(["run", "-c", "stdin:"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        let job = crate::tunnel_job::TunnelJob::new().map_err(|e| e.to_string())?;
        #[cfg(windows)]
        let child = {
            use std::os::windows::process::CommandExt;
            job.spawn(command.creation_flags(0x08000000))
        };
        #[cfg(target_os = "macos")]
        let child = command.spawn();
        let child = child.map_err(|_| "Не удалось запустить Xray.")?;
        let mut b = Bridge {
            child,
            #[cfg(windows)]
            _job: job,
            #[cfg(windows)]
            request: self.request,
            port,
            password,
        };
        b.child
            .stdin
            .take()
            .ok_or(BAD)?
            .write_all(cfg.to_string().as_bytes())
            .map_err(|_| BAD)?;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) && !b.stopped() {
            if TcpStream::connect_timeout(
                &([127, 0, 0, 1], port).into(),
                Duration::from_millis(100),
            )
            .is_ok()
            {
                return Ok(b);
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        Err("Xray не смог запустить профиль VLESS.".into())
    }
}
#[cfg(target_os = "macos")]
fn initial_member(
    members: &[Value],
    stop: &std::sync::atomic::AtomicBool,
    check: impl Fn(&Value) -> Option<u128> + Sync,
) -> Option<usize> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let winner = AtomicUsize::new(usize::MAX);
    let start = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..members.len().min(4) {
            scope.spawn(|| {
                while !stop.load(Ordering::Acquire)
                    && winner.load(Ordering::Acquire) == usize::MAX
                    && start.elapsed() < Duration::from_secs(10)
                {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(member) = members.get(i) else { break };
                    if check(member).is_some() {
                        let _ = winner.compare_exchange(
                            usize::MAX,
                            i,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        );
                        break;
                    }
                }
            });
        }
    });
    let index = winner.load(Ordering::Acquire);
    (index < members.len()).then_some(index)
}

fn https(link: &str, target: &str, timeout: &str) -> Option<u128> {
    let mut b = Bridge::start(link).ok()?;
    #[cfg(windows)]
    let mut curl = Command::new(crate::tunnel::system_program("curl.exe").ok()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        curl.creation_flags(0x08000000);
    }
    #[cfg(target_os = "macos")]
    let mut curl = Command::new("/usr/bin/curl");
    let mut child = curl
        .args([
            "-q",
            "--silent",
            "--noproxy",
            "",
            "--max-time",
            timeout,
            "--config",
            "-",
            "--output",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
            "--write-out",
            "%{http_code} %{time_starttransfer}",
            target,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    writeln!(
        child.stdin.take()?,
        "proxy = \"socks5h://vpn:{}@127.0.0.1:{}\"",
        b.password,
        b.port
    )
    .ok()?;
    let out = child.wait_with_output().ok()?;
    if !out.status.success() || b.stopped() {
        return None;
    }
    let secs = std::str::from_utf8(&out.stdout)
        .ok()?
        .trim()
        .strip_prefix("204 ")?
        .parse::<f64>()
        .ok()?;
    Some((secs * 1000.).round().max(1.) as u128)
}

fn tcp_time(member: &Value) -> Option<u128> {
    let dest = &member["settings"]["vnext"][0];
    let port = u16::try_from(dest["port"].as_u64()?).ok()?;
    let addr = (dest["address"].as_str()?, port)
        .to_socket_addrs()
        .ok()?
        .find(|a| {
            let std::net::IpAddr::V4(ip) = a.ip() else {
                return false;
            };
            !ip.is_private()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_multicast()
                && !ip.is_unspecified()
                && !ip.is_broadcast()
                && !matches!(ip.octets(), [198, 18 | 19, _, _])
        })?;
    let start = Instant::now();
    let _socket = TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).ok()?;
    Some(start.elapsed().as_millis().max(1))
}

// A fresh balancer has no observations yet. Probe group members directly,
// with bounded parallelism and no change to the user's selected server.
pub fn probe(link: &str, target: &str) -> Option<Measurement> {
    let (_, members) = unpack(link).ok()?;
    if members.len() == 1 {
        return https(link, target, "9")
            .map(Measurement::Https)
            .or_else(|| tcp_time(&members[0]).map(Measurement::Tcp));
    }
    let started = Instant::now();
    let mut best = None;
    for batch in members.chunks(4) {
        let round = std::thread::scope(|scope| {
            let workers = batch
                .iter()
                .map(|m| {
                    scope.spawn(move || {
                        let (_, single) = entry("probe", vec![m.clone()])?;
                        https(&single, target, "4")
                            .map(Measurement::Https)
                            .or_else(|| tcp_time(m).map(Measurement::Tcp))
                    })
                })
                .collect::<Vec<_>>();
            workers
                .into_iter()
                .filter_map(|w| w.join().ok().flatten())
                .min()
        });
        best = best.into_iter().chain(round).min();
        if matches!(best, Some(Measurement::Https(_)))
            || started.elapsed() >= Duration::from_secs(12)
        {
            break;
        }
    }
    best
}

pub fn merge(mut links: Vec<(Node, String)>, extra: Vec<(Node, String)>) -> Vec<(Node, String)> {
    if extra.is_empty() {
        return links;
    }
    // Match one-to-one. The provider can rotate addresses between requests.
    let mut result = Vec::new();
    for pair in extra {
        let pos = links
            .iter()
            .position(|old| old.0 == pair.0)
            .or_else(|| links.iter().position(|old| old.0.name == pair.0.name));
        let group = pair.0.endpoint.starts_with("JSON · ");
        if let Some(i) = pos {
            let original = links.remove(i);
            if !group && original.1.starts_with("vless://") {
                result.push(original);
                continue;
            }
        }
        result.push(pair);
    }
    result.extend(links);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefer_verified_https_over_tcp() {
        use Measurement::*;
        assert_eq!(
            [Tcp(5), Https(700), Https(240)].into_iter().min(),
            Some(Https(240))
        );
        assert_eq!([Tcp(40), Tcp(10)].into_iter().min(), Some(Tcp(10)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn auto_group_skips_dead_members_and_respects_stop() {
        use std::sync::atomic::AtomicBool;
        let members: Vec<_> = (0..8).map(|i| sample(&format!("node-{i}"))).collect();
        let stop = AtomicBool::new(false);
        let chosen = initial_member(&members, &stop, |m| (m["tag"] == "node-6").then_some(819));
        assert_eq!(chosen, Some(6));
        assert_eq!(initial_member(&members, &stop, |_| None), None);
        let cancelled = AtomicBool::new(true);
        assert_eq!(initial_member(&members, &cancelled, |_| panic!()), None);
    }

    fn sample(tag: &str) -> Value {
        json!({"tag":tag,"protocol":"vless","settings":{"vnext":[{"address":"example.org","port":443,"users":[{"id":"11111111-2222-3333-4444-555555555555","encryption":"none"}]}]},
        "streamSettings":{"network":"xhttp","security":"tls","tlsSettings":{"serverName":"example.org"},"xhttpSettings":{"mode":"packet-up","path":"/test"},"sockopt":{"interface":"bad"}}})
    }
    #[test]
    fn imports_group_without_provider_side_effects() {
        let data = json!([{"remarks":"WiFi Автовыбор","inbounds":[{"port":5555}],"api":{"tag":"bad"},
        "outbounds":[sample("a1"),sample("a2"),sample("unrelated"),{"protocol":"freedom","tag":"a3"}],
        "routing":{"balancers":[{"selector":["ignored"],"strategy":{"type":"leastLoad"}},{"selector":["a"],"strategy":{"type":"leastLoad"}}]}}]);
        let mut entries = json_entries(data.to_string().as_bytes());
        assert_eq!(entries.len(), 1);
        let (node, secret) = entries.pop().unwrap();
        assert_eq!(node.endpoint, "JSON · 2 VLESS");
        let cfg = configuration(unpack(&secret).unwrap().1, 32123, "test");
        assert_eq!(cfg["outbounds"].as_array().unwrap().len(), 2);
        assert!(cfg["api"].is_null() && !cfg.to_string().contains("bad"));
        assert_eq!(cfg["inbounds"][0]["listen"], "127.0.0.1");
        assert_eq!(
            cfg["routing"]["balancers"][0]["strategy"]["type"],
            "leastLoad"
        );
        if let Ok(path) = std::env::var("TEST_XRAY") {
            let mut child = Command::new(path)
                .args(["run", "-test", "-c", "stdin:"])
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(cfg.to_string().as_bytes())
                .unwrap();
            assert!(child.wait().unwrap().success());
        }
    }
    #[test]
    fn rotated_hosts_merge_once() {
        let mut raw = sample("a");
        raw["settings"]["vnext"][0]["address"] = json!("rotated.example.org");
        let extra = entry("Node", vec![member(&raw).unwrap()]).unwrap();
        let base = entry("Node", vec![member(&sample("b")).unwrap()]).unwrap();
        let merged = merge(vec![base], vec![extra]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].0.endpoint, "rotated.example.org:443");
        raw["streamSettings"]["tlsSettings"]["allowInsecure"] = json!(true);
        assert!(member(&raw).is_none());
    }
    #[test]
    fn xhttp_subscription_round_trip() {
        let link="vless://11111111-2222-3333-4444-555555555555@example.org:443?security=tls&type=xhttp&mode=packet-up&path=%2Ftest#Test";
        let entries = super::super::unpack(link.as_bytes()).unwrap();
        assert!(node(&entries[0].1).unwrap() == entries[0].0);
        assert!(xhttp(&format!(
            "{}&allowInsecure=1",
            link.split('#').next().unwrap()
        ))
        .is_none());
    }
}
