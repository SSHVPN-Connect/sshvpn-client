use std::io::Read;

struct Child(std::process::Child);
impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

use super::*;

fn prepare_with(
    p: SavedProfile,
    input: &str,
    fetch: impl FnOnce(&str) -> Result<Vec<u8>, String>,
) -> Result<SavedProfile, String> {
    prepare_using(p, input, fetch, |_| Err(EMPTY.into()))
}

#[test]
fn subscription_title_and_compatible_fallback() {
    let url = "https://example.org/sub/test";
    let p = SavedProfile { mode: Mode::Vless, ..Default::default() };
    let title = STANDARD.encode("Моя подписка");
    let alt = format!("HTTP/2 200\r\nProfile-Title: base64:{title}\r\n\r\n{URI}#Node");
    let mut p = prepare_using(p, url, |_| Ok(b"<html></html>".to_vec()), |_| Ok(alt.into_bytes())).unwrap();
    assert_eq!(p.name, "Моя подписка");
    assert_eq!(p.subscription.as_ref().unwrap().nodes.len(), 1);
    p.name = "My name".into();
    let raw = format!("HTTP/2 200\r\nProfile-Title: New\r\n\r\n{URI}#Node");
    let p = prepare_using(p, url, |_| Ok(raw.into_bytes()), |_| panic!("unexpected retry")).unwrap();
    assert_eq!(p.name, "My name");
    let unsafe_title = format!("HTTP/2 200\r\nProfile-Title: {url}\r\n\r\n{URI}");
    let p = prepare_with(SavedProfile::default(), url, |_| Ok(unsafe_title.into_bytes())).unwrap();
    assert_eq!(p.name, "example.org");
}

use std::{net::TcpStream, time::Instant};
#[test]
fn proxied_get_estimates_ping_only_for_successful_checks() {
    for (response, expected) in [("204 0.330", 100), ("204 0.230", 70), ("204 0.001", 1)] {
        let https_ms = response_ms(response.as_bytes()).unwrap();
        assert_eq!(Measurement { https_ms }.estimated_ms(), expected);
    }
    for bad in ["000 0.023", "200 0.1", "204 NaN", "204 -1", ""] {
        assert_eq!(response_ms(bad.as_bytes()), None);
    }
}

#[test]
fn progress_tracks_each_probe_separately() {
    let mut latency = Latency::default();
    let (tx, rx) = mpsc::channel();
    latency.rx = Some(rx);
    latency.total = 2;
    tx.send(ProbeEvent::Started((1, 0))).unwrap();
    tx.send(ProbeEvent::Started((1, 1))).unwrap();
    latency.poll();
    assert_eq!(latency.active.len(), 2);
    tx.send(ProbeEvent::Done(
        (1, 1),
        Some(Measurement { https_ms: 230 }),
    ))
    .unwrap();
    latency.poll();
    assert_eq!(latency.active.len(), 1);
    assert!(latency.active.contains(&(1, 0)));
    assert_eq!(latency.values.len(), 1);
    tx.send(ProbeEvent::Done((1, 0), None)).unwrap();
    drop(tx);
    latency.poll();
    assert!(!latency.running() && latency.active.is_empty());
    assert_eq!(latency.total, latency.values.len());
}
const URI: &str = "vless://11111111-2222-4333-8444-555555555555@node.example.org:443";
#[test]
fn imports_links_and_lists() {
    let a = format!("{URI}?type=ws&security=tls&path=%2Fa&host=foo.example.org#Paris%201");
    let b = format!("{URI}?type=grpc&security=tls&serviceName=foo#Test");
    let body = format!("{a}\r\n{b}\n{a}\nss://ignored");
    let encoded = URL_SAFE.encode(&body);
    for data in [body, encoded] {
        let nodes = unpack(data.as_bytes()).unwrap();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].0.name, "Paris 1");
        assert_eq!(parse(&a).unwrap().1["transport"]["path"], "/a");
    }
    assert!(unpack(b"invalid").is_err());
    assert!(parse(&format!("{URI}?type=xhttp")).is_err());
    assert!(parse(&format!("{URI}?security=reality")).is_err());
    assert!(parse(&format!("{URI}?security=tls&allowInsecure=1")).is_err());
    assert!(configuration(URI, &["0/999".into()], true).is_err());
    assert!(configuration(URI, &[], true).is_err());
}
#[test]
fn validates_bundled_engine() {
    let Some(engine) = std::env::var_os("SSH_TUNNEL_TEST_SING_BOX") else {
        return;
    };
    for query in ["type=tcp&security=none","type=ws&security=tls&path=%2Fstream&host=foo.example.org",
          "type=grpc&security=tls&serviceName=foo","type=httpupgrade&security=tls&path=%2F","type=http&security=tls&host=foo.example.org",
          "type=tcp&security=reality&flow=xtls-rprx-vision&pbk=AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA&sid=00ab&sni=foo.example.org&fp=chrome"] {
            let config=configuration(&format!("{URI}?{query}"),&["192.0.2.0/24".into()],true).unwrap();
            let mut child=Command::new(&engine).args(["check","-c","stdin"]).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(config.to_string().as_bytes()).unwrap();
            let result=child.wait_with_output().unwrap();
            assert!(result.status.success(),"{} {}",query,String::from_utf8_lossy(&result.stderr));
        }
}
#[test]
fn refresh_keeps_exact_link_with_identical_display_names() {
    let p = SavedProfile {
        mode: Mode::Vless,
        ..Default::default()
    };
    let url = "https://example.org/sub/test";
    let a = format!("{URI}#One");
    let b = a.replace("11111111-", "33333333-");
    assert_ne!(a, b);
    let p = prepare_with(p, url, |_| Ok(format!("{a}\n{b}").into_bytes())).unwrap();
    let p = prepare_with(p, url, |_| Ok(format!("{b}\n{a}").into_bytes())).unwrap();
    let secret = credentials::decrypt(p.encrypted_secret.as_ref().unwrap()).unwrap();
    assert_eq!(selected_link(&p, secret).unwrap(), a);
}

#[test]
fn subscription_notices_follow_the_final_response_and_refresh() {
    let body = format!("{URI}#One");
    let url = "https://example.org/feed";
    let p = SavedProfile {
        mode: Mode::Vless,
        ..Default::default()
    };
    let message = "⚠️ Лимит\nОсталось 2 ГБ";
    let raw=format!("HTTP/1.1 302 Found\r\nAnnounce: stale\r\n\r\nHTTP/2 200\r\nAnNoUnCe: base64:{}\r\n\r\n{body}",STANDARD.encode(message));
    let p = prepare_with(p, url, |_| Ok(raw.into_bytes())).unwrap();
    let notice = |p: &SavedProfile| {
        credentials::decrypt(
            p.subscription
                .as_ref()
                .unwrap()
                .announcement
                .as_ref()
                .unwrap(),
        )
        .unwrap()
    };
    assert_eq!(notice(&p), message);
    assert!(!serde_json::to_string(&p).unwrap().contains("Лимит"));
    let encoded = URL_SAFE.encode(format!("#announce: Hello\\nWorld\n{body}"));
    let p = prepare_with(p, url, |_| Ok(encoded.into_bytes())).unwrap();
    assert_eq!(notice(&p), "Hello\nWorld");
    let p = prepare_with(p, url, |_| Ok(body.into_bytes())).unwrap();
    assert!(p.subscription.unwrap().announcement.is_none());
    assert_eq!(announcement("sub-info-text: Hi", "").as_deref(), Some("Hi"));
    assert_eq!(announcement("announce: base64:??", ""), None);
}

#[test]
fn refresh_retains_server_and_protects_secrets() {
    let p = SavedProfile {
        mode: Mode::Vless,
        ..Default::default()
    };
    let url = "https://example.org/sub/secret-token";
    let a = format!("{URI}#One");
    let b = a
        .replace("node.example.org", "second.example.org")
        .replace("One", "Two");
    let original = prepare_with(p, url, |_| Ok(format!("{a}\n{b}").into_bytes())).unwrap();
    let updated = prepare_with(original.clone(), url, |_| {
        Ok(format!("{b}\n{a}").into_bytes())
    })
    .unwrap();
    let sub = updated.subscription.as_ref().unwrap();
    assert_eq!(sub.selected, 1);
    assert_eq!(credentials::decrypt(&sub.source).unwrap(), url);
    let saved = serde_json::to_string(&updated).unwrap();
    assert!(!saved.contains("secret-token") && !saved.contains("11111111-2222"));
    let secret = credentials::decrypt(updated.encrypted_secret.as_ref().unwrap()).unwrap();
    assert_eq!(selected_link(&updated, secret).unwrap(), a);
    assert!(prepare_with(updated.clone(), url, |_| Ok(b"invalid".to_vec())).is_err());
    assert_eq!(updated.connection.server, original.connection.server);
}
#[test]
fn loopback_vless_data_transfer() {
    let Some(engine) = std::env::var_os("SSH_TUNNEL_TEST_SING_BOX") else {
        return;
    };
    use std::net::TcpListener;
    let bind = || TcpListener::bind("127.0.0.1:0").unwrap();
    let receiver = bind();
    let port = receiver.local_addr().unwrap().port();
    let srv = bind();
    let cli = bind();
    let server_port = srv.local_addr().unwrap().port();
    let client = cli.local_addr().unwrap();
    let link = URI.replace("node.example.org:443", &format!("127.0.0.1:{server_port}"));
    let mut cfg = configuration(&link, &[], false).unwrap();
    let uuid = cfg["outbounds"][0]["uuid"].clone();
    cfg["inbounds"] = json!([
        {"type":"direct","tag":"client","listen":"127.0.0.1","listen_port":client.port(),
         "override_address":"127.0.0.1","override_port":port},
        {"type":"vless","tag":"server","listen":"127.0.0.1","listen_port":server_port,"users":[{"uuid":uuid}]}
    ]);
    cfg["outbounds"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"direct","tag":"local-out"}));
    cfg["route"] = json!({"rules":[
            {"inbound":"server","ip_cidr":"127.0.0.1/32","port":port,"action":"route","outbound":"local-out"},
            {"inbound":"server","action":"reject"}],"final":"proxy"});
    drop((srv, cli));
    let mut proc = Child(
        Command::new(engine)
            .args(["run", "-c", "stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    proc.0
        .stdin
        .take()
        .unwrap()
        .write_all(cfg.to_string().as_bytes())
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut stream = loop {
        if let Ok(stream) = TcpStream::connect_timeout(&client, Duration::from_millis(100)) {
            break stream;
        }
        assert!(Instant::now() < deadline && proc.0.try_wait().unwrap().is_none());
        thread::sleep(Duration::from_millis(30));
    };
    stream.write_all(b"vless-ok").unwrap();
    receiver.set_nonblocking(true).unwrap();
    loop {
        if let Ok((mut socket, _)) = receiver.accept() {
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut data = [0u8; 8];
            socket.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"vless-ok");
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(30));
    }
}
#[test]
fn probe_requires_authenticated_vless_and_http_204() {
    let Some(engine) = std::env::var_os("SSH_TUNNEL_TEST_SING_BOX") else {
        return;
    };
    let engine = std::path::Path::new(&engine);
    let web = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = web.local_addr().unwrap().port();
    let srv = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = srv.local_addr().unwrap();
    let link = URI.replace("node.example.org:443", &address.to_string());
    let target = format!("http://127.0.0.1:{port}/probe");
    let uuid = parse(&link).unwrap().1["uuid"].clone();
    let cfg = json!({
        "inbounds":[{"type":"vless","listen":"127.0.0.1","listen_port":address.port(),"users":[{"uuid":uuid}]}],
        "outbounds":[{"type":"direct","tag":"local"}],
        "route":{"rules":[{"ip_cidr":"127.0.0.1/32","port":port,"action":"route","outbound":"local"},{"action":"reject"}]}
    });
    let job = crate::tunnel_job::TunnelJob::new().unwrap();
    drop(srv);
    let server = job
        .spawn(
            Command::new(engine)
                .args(["run", "-c", "stdin"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null()),
        )
        .unwrap();
    #[cfg(windows)]
    let mut guard = Child(server);
    #[cfg(windows)]
    let server = &mut guard.0;
    #[cfg(target_os = "macos")]
    let mut server = server;
    server
        .stdin
        .take()
        .unwrap()
        .write_all(cfg.to_string().as_bytes())
        .unwrap();
    web.set_nonblocking(true).unwrap();
    let worker = thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(20);
        for status in ["204 No Content", "200 OK"] {
            loop {
                if let Ok((mut conn, _)) = web.accept() {
                    conn.set_nonblocking(false).unwrap();
                    conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                    let mut data = [0; 512];
                    assert!(conn.read(&mut data).unwrap() > 0);
                    write!(
                        conn,
                        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
                    )
                    .unwrap();
                    break;
                }
                assert!(Instant::now() < end);
                thread::sleep(Duration::from_millis(10));
            }
        }
    });
    let end = Instant::now() + Duration::from_secs(4);
    while TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err() {
        assert!(Instant::now() < end);
    }
    assert!(probe(engine, &link.replace("11111111", "99999999"), &target).is_none());
    assert!(probe(engine, &link, &target).is_some());
    assert!(probe(engine, &link, &target).is_none());
    worker.join().unwrap();
}
#[test]
fn encrypted_json_subscription_selects_a_group() {
    let p = SavedProfile {
        mode: Mode::Vless,
        ..Default::default()
    };
    let x = |tag: &str| {
        json!({"tag":tag,"protocol":"vless","settings":{"vnext":[{"address":"example.org","port":443,
            "users":[{"id":"11111111-2222-4333-8444-555555555555"}]}]},"streamSettings":{"network":"xhttp","security":"tls","xhttpSettings":{"path":"/test"}}})
    };
    let body = json!([{"remarks":"Auto","outbounds":[x("a1"),x("a2")],"routing":{"balancers":[{"selector":["a"],"strategy":{"type":"leastPing"}}]}}]);
    let encoded = STANDARD.encode(body.to_string());
    let profile =
        prepare_with(p, "https://example.org/feed", |_| Ok(encoded.into_bytes())).unwrap();
    assert_eq!(profile.connection.server, "JSON · 2 VLESS");
    let secret = credentials::decrypt(profile.encrypted_secret.as_ref().unwrap()).unwrap();
    let selected = selected_link(&profile, secret).unwrap();
    assert_eq!(xray::node(&selected).unwrap().name, "Auto");
    assert!(!serde_json::to_string(&profile)
        .unwrap()
        .contains("11111111-2222"));
}
#[cfg(windows)]
#[test]
fn windows_xhttp_bridge_roundtrip() {
    let (Some(engine), Some(xray)) = (
        std::env::var_os("SSH_TUNNEL_TEST_SING_BOX"),
        std::env::var_os("TEST_XRAY"),
    ) else {
        return;
    };
    use std::net::TcpListener;
    let bind = || TcpListener::bind("127.0.0.1:0").unwrap();
    let receiver = bind();
    let target = receiver.local_addr().unwrap().port();
    let listen = bind();
    let address = listen.local_addr().unwrap();
    let uri = format!(
        "{}?security=none&type=xhttp&mode=packet-up&path=%2Ftest#Demo",
        URI.replace("node.example.org:443", &address.to_string())
    );
    let profile = SavedProfile {
        mode: Mode::Vless,
        ..Default::default()
    };
    let profile = prepare(profile, &uri).unwrap();
    assert_eq!(profile.name, "Demo");
    let secret = credentials::decrypt(profile.encrypted_secret.as_ref().unwrap()).unwrap();
    let link = selected_link(&profile, secret).unwrap();
    let server = json!({"log":{"loglevel":"warning"},"inbounds":[{"listen":"127.0.0.1","port":address.port(),"protocol":"vless",
            "settings":{"clients":[{"id":"11111111-2222-4333-8444-555555555555"}],"decryption":"none"},
            "streamSettings":{"network":"xhttp","xhttpSettings":{"path":"/test"}}}],
            "outbounds":[{"protocol":"socks","settings":{"servers":[{"address":"127.0.0.1","port":target}]}}]});
    let job = crate::tunnel_job::TunnelJob::new().unwrap();
    drop(listen);
    let mut srv = Child(
        job.spawn(
            Command::new(xray)
                .args(["run", "-c", "stdin:"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null()),
        )
        .unwrap(),
    );
    srv.0
        .stdin
        .take()
        .unwrap()
        .write_all(server.to_string().as_bytes())
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(12);
    while TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err() {
        assert!(Instant::now() < deadline && srv.0.try_wait().unwrap().is_none());
        thread::sleep(Duration::from_millis(40));
    }
    let bridge = xray::Bridge::start(&link).unwrap();
    let req = bridge.request.to_string();
    let mut cfg = service_configuration(&req, &["192.0.2.0/24".into()], true).unwrap();
    assert_eq!(
        cfg["inbounds"][0]["route_exclude_address"],
        json!(["127.0.0.1/32"])
    );
    assert_eq!(cfg["inbounds"][0]["route_address"], json!(["192.0.2.0/24"]));
    assert!(service_configuration(&link, &[], false).is_err());
    let mut check = Command::new(&engine)
        .args(["check", "-c", "stdin"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    check
        .stdin
        .take()
        .unwrap()
        .write_all(cfg.to_string().as_bytes())
        .unwrap();
    assert!(check.wait().unwrap().success());
    // Exercise the real outbound without installing routes on the test machine.
    let local = bind();
    let client = local.local_addr().unwrap();
    cfg["inbounds"] = json!([{"type":"direct","listen":"127.0.0.1","listen_port":client.port(),
            "override_address":"192.0.2.1","override_port":target}]);
    drop(local);
    let mut sb = Child(
        job.spawn(
            Command::new(engine)
                .args(["run", "-c", "stdin"])
                .stdin(Stdio::piped()),
        )
        .unwrap(),
    );
    sb.0.stdin
        .take()
        .unwrap()
        .write_all(cfg.to_string().as_bytes())
        .unwrap();
    let mut stream = loop {
        if let Ok(stream) = TcpStream::connect_timeout(&client, Duration::from_millis(100)) {
            break stream;
        }
        assert!(Instant::now() < deadline && sb.0.try_wait().unwrap().is_none());
        thread::sleep(Duration::from_millis(30));
    };
    stream.write_all(b"xhttp-ok").unwrap();
    receiver.set_nonblocking(true).unwrap();
    loop {
        if let Ok((mut socket, _)) = receiver.accept() {
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            // Terminate SOCKS locally: acknowledge the requested address without dialing it.
            let mut hello = [0; 2];
            socket.read_exact(&mut hello).unwrap();
            assert_eq!(hello[0], 5);
            let mut methods = vec![0; hello[1] as usize];
            socket.read_exact(&mut methods).unwrap();
            assert!(methods.contains(&0));
            socket.write_all(&[5, 0]).unwrap();
            let mut connect = [0; 10];
            socket.read_exact(&mut connect).unwrap();
            assert_eq!(&connect[..8], &[5, 1, 0, 1, 192, 0, 2, 1]);
            socket.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0]).unwrap();
            let mut data = [0u8; 8];
            socket.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"xhttp-ok");
            socket.write_all(b"response").unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            stream.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"response");
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(30));
    }
}

// Run explicitly with a subscription URL on stdin. Never log links or node names.
#[test]
#[ignore = "requires a live HTTPS subscription on stdin"]
fn live_subscription_import() {
    let mut source = String::new();
    std::io::stdin().read_line(&mut source).unwrap();
    let mut profile = prepare(SavedProfile { mode: Mode::Vless, ..Default::default() }, &source)
        .expect("subscription import");
    let sub = profile.subscription.as_ref().unwrap();
    let count = sub.nodes.len();
    let groups = sub.nodes.iter().filter(|n| n.endpoint.starts_with("JSON · ")).count();
    let secret = credentials::decrypt(profile.encrypted_secret.as_ref().unwrap()).unwrap();
    let mut xray_count = 0;
    let mut sample = None;
    for i in 0..count {
        profile.subscription.as_mut().unwrap().selected = i;
        let link = selected_link(&profile, secret.clone()).unwrap();
        if link.starts_with('{') {
            xray_count += 1;
        } else {
            assert!(parse(&link).is_ok());
            sample.get_or_insert(link);
        }
    }
    eprintln!("entries={count} groups={groups} xray={xray_count}");
    assert!(count > 0);
    if let Some(engine) = std::env::var_os("SSH_TUNNEL_LIVE_SING_BOX") {
        let link = sample.expect("no sing-box node");
        let ms = probe(std::path::Path::new(&engine), &link, "https://cp.cloudflare.com/generate_204");
        eprintln!("HTTPS 204: {ms:?}");
        assert!(ms.is_some());
    }
}
