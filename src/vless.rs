use crate::CommandExt;
use crate::{Mode, SavedProfile, credentials, tunnel::system_program};
use base64::{Engine as _, engine::general_purpose::{STANDARD,URL_SAFE}};
use serde_json::{json,Value};
use std::{io::{Read,Write},
    process::{Command,Stdio},time::Duration,sync::{Arc,mpsc},thread};
use url::Url;

pub(crate) mod xray;

const BAD:&str="Некорректная ссылка VLESS.";
const UNSUP:&str="VLESS: неподдерживаемый транспорт или параметры защиты.";
const FETCH:&str="Не удалось загрузить подписку VLESS по HTTPS.";
const EMPTY:&str="В подписке нет поддерживаемых узлов VLESS.";
const MAX:usize=4*1024*1024;

#[derive(Clone,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Node {
    pub name:String,
    pub endpoint:String,
}

#[derive(Clone,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct Subscription {
    pub source:Vec<u8>,
    pub nodes:Vec<Node>,
    pub selected:usize,
}

fn parse(link:&str)->Result<(Node, Value),String>{
    if link.len()>16384 || !link.starts_with("vless://") || link.chars().any(char::is_control){return Err(BAD.into())}
    let u=Url::parse(link).map_err(|_|BAD)?;
    let host=u.host_str().ok_or(BAD)?;
    let port=u.port().filter(|p|*p>0).ok_or(BAD)?;
    let id=u.username();
    if u.password().is_some() || !matches!(u.path(),""|"/") || id.len()!=36 ||
        !id.bytes().enumerate().all(|(i,c)|if matches!(i,8|13|18|23){c==b'-'}else{c.is_ascii_hexdigit()}){return Err(BAD.into())}
    let endpoint=format!("{host}:{port}");
    let name=percent_encoding::percent_decode_str(u.fragment().unwrap_or("")).decode_utf8_lossy()
        .chars().filter(|c|!c.is_control()).take(96).collect::<String>();
    let node=Node{name:if name.trim().is_empty(){endpoint.clone()}else{name},endpoint};
    let params=u.query_pairs().collect::<std::collections::HashMap<_,_>>();
    let get=|k:&str|params.get(k).map(|s|s.as_ref()).unwrap_or("");
    let server=host.trim_matches(['[',']']);
    if server.is_empty() || !server.bytes().all(|c|c.is_ascii_alphanumeric()||b".-:".contains(&c)) ||
        params.values().any(|v|v.chars().any(char::is_control)){return Err(BAD.into())}
    let mut out=json!({"type":"vless","tag":"proxy","server":server,"server_port":port,"uuid":id});
    if !matches!(get("encryption"),""|"none") || !matches!(get("headerType"),""|"none") ||
        !matches!(get("flow"),""|"xtls-rprx-vision") || matches!(get("allowInsecure"),"1"|"true"){return Err(UNSUP.into())}
    let security=get("security");
    if !get("flow").is_empty(){
        if !matches!(security,"tls"|"reality") || !matches!(get("type"),""|"tcp"|"raw"){return Err(UNSUP.into())}
        out["flow"]=json!(get("flow"));
    }
    match security {
        "tls"|"reality"=>{
            let mut tls=json!({"enabled":true,"server_name":if get("sni").is_empty(){server}else{get("sni")}});
            if !get("alpn").is_empty(){tls["alpn"]=json!(get("alpn").split(',').collect::<Vec<_>>())}
            if security=="reality" || !matches!(get("fp"),""|"none"){
                tls["utls"]=json!({"enabled":true,"fingerprint":if matches!(get("fp"),""|"none"){"chrome"}else{get("fp")}});
            }
            if security=="reality" {
                let key=get("pbk").trim_end_matches('=');
                let sid=get("sid");
                if !base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(key).is_ok_and(|k|k.len()==32)
                    || sid.len()>16 || sid.len()%2!=0 || !sid.bytes().all(|b|b.is_ascii_hexdigit()){return Err(BAD.into())}
                tls["reality"]=json!({"enabled":true,"public_key":key,"short_id":sid});
            }
            out["tls"]=tls;
        }
        ""|"none" if get("pbk").is_empty()=>{},
        _=>return Err(UNSUP.into()),
    }
    match get("type") {
        ""|"tcp"|"raw"=>{},
        "ws"|"httpupgrade"|"http"|"h2"=>{
            let ty=if get("type")=="h2"{"http"}else{get("type")};
            let mut transport=json!({"type":ty,"path":if get("path").is_empty(){"/"}else{get("path")}});
            if !get("host").is_empty(){
                match ty{
                    "ws"=>transport["headers"]=json!({"Host":get("host")}),
                    "http"=>transport["host"]=json!([get("host")]),
                    _=>transport["host"]=json!(get("host")),
                }
            }
            out["transport"]=transport;
        }
        "grpc" if get("mode")!="multi"=>out["transport"]=json!({"type":"grpc","service_name":get("serviceName")}),
        _=>return Err(UNSUP.into()),
    }
    Ok((node,out))
}

pub fn configuration(link:&str,routes:&[String],split:bool)->Result<Value,String>{
    let (_,out)=parse(link)?;
    tun_config(out,routes,split)
}

#[cfg(windows)]
pub fn service_configuration(link:&str,routes:&[String],split:bool)->Result<Value,String>{
    if !link.starts_with('{'){return configuration(link,routes,split)}
    // The privileged service accepts only a local bridge description, never an Xray config.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct LocalBridge{port:u16,password:String,targets:Vec<std::net::Ipv4Addr>}
    let b:LocalBridge=serde_json::from_str(link).map_err(|_|BAD)?;
    if b.port==0 || b.password.len()!=48 || !b.password.bytes().all(|c|c.is_ascii_hexdigit())
        || !(1..=64).contains(&b.targets.len()){return Err(BAD.into())}
    let out=json!({"type":"socks","tag":"proxy","server":"127.0.0.1","server_port":b.port,
        "version":"5","username":"vpn","password":b.password});
    let mut cfg=tun_config(out,routes,split)?;
    // Xray runs outside sing-box. Its upstream connections must bypass the virtual adapter.
    cfg["inbounds"][0]["route_exclude_address"]=json!(b.targets.iter().map(|ip|format!("{ip}/32")).collect::<Vec<_>>());
    cfg["route"]["auto_detect_interface"]=json!(false);
    Ok(cfg)
}

fn tun_config(out:Value,routes:&[String],split:bool)->Result<Value,String>{
    if routes.len()>32768 || (split&&routes.is_empty()) || routes.iter().any(|s| {
        let Some((ip,bits))=s.split_once('/') else{return true};
        ip.parse::<std::net::Ipv4Addr>().is_err() || !bits.parse::<u8>().is_ok_and(|b|b<=32)
    }) {return Err(BAD.into())}
    let mut tun=json!({"type":"tun","tag":"tun-in","interface_name":"SSH Tunnel VLESS",
        "address":["172.29.255.1/30"],"auto_route":true,"stack":"system","strict_route":false});
    if !routes.is_empty(){tun["route_address"]=json!(routes);}
    Ok(json!({"log":{"level":"info"},"inbounds":[tun],"outbounds":[out],
        "dns":{"servers":[{"type":"local","tag":"local"}]},
        "route":{"auto_detect_interface":true,"default_domain_resolver":"local","final":"proxy"}}))
}

fn unpack(data:&[u8])->Result<Vec<(Node,String)>,String>{
    if data.len()>MAX {return Err(FETCH.into())}
    let text=std::str::from_utf8(data).map_err(|_|EMPTY)?.trim_start_matches('\u{feff}').trim();
    let decoded;
    let text=if text.starts_with(['{','[']) || text.contains("://"){text}else{
        let mut b:String=text.chars().filter(|c|!c.is_ascii_whitespace()).collect();
        while b.len()%4!=0 {b.push('=')}
        decoded=STANDARD.decode(&b).or_else(|_|URL_SAFE.decode(&b)).map_err(|_|EMPTY)?;
        std::str::from_utf8(&decoded).map_err(|_|EMPTY)?.trim_start_matches('\u{feff}')
    };
    if text.trim_start().starts_with(['{','[']){
        let entries=xray::json_entries(text.as_bytes());
        return if entries.is_empty(){Err(EMPTY.into())}else{Ok(entries)}
    }
    let mut nodes=Vec::new();
    let mut seen=std::collections::HashSet::new();
    for line in text.lines().map(str::trim).filter(|s|s.starts_with("vless://")){
        if !seen.insert(line){continue}
        if let Some(pair)=xray::xhttp(line){
            nodes.push(pair);
            if nodes.len()>1024{return Err("В подписке больше 1024 узлов.".into())}
            continue
        }
        if let Ok((node,_))=parse(line){
            nodes.push((node,line.to_owned()));
            if nodes.len()>1024{return Err("В подписке больше 1024 узлов.".into())}
        }
    }
    if nodes.is_empty(){return Err(EMPTY.into())}
    Ok(nodes)
}

fn download_as(source:&str,agent:&str)->Result<Vec<u8>,String>{
    let url=Url::parse(source).map_err(|_|FETCH)?;
    if source.len()>8192 || url.scheme()!="https" || !url.username().is_empty() || url.password().is_some()
        || source.chars().any(|c|c.is_control()||matches!(c,'"'|'\\')) {return Err(FETCH.into())}
    // Avoid exposing the subscription token in the process command line.
    let mut child=Command::new(system_program("curl.exe")?).creation_flags(0x08000000)
        .args(["-q","--globoff","--silent","--fail","--location","--max-redirs","4","--proto","=https",
            "--proto-redir","=https","--connect-timeout","8","--max-time","25","--max-filesize","4194304",
            "--user-agent",agent,"--config","-"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_|FETCH)?;
    let mut data=Vec::new();
    let written=writeln!(child.stdin.take().unwrap(),"url = \"{}\"",url.as_str());
    let read=child.stdout.take().unwrap().take(MAX as u64+1).read_to_end(&mut data);
    if !child.wait().is_ok_and(|s|s.success())||written.is_err()||read.is_err()||data.len()>MAX{return Err(FETCH.into())}
    Ok(data)
}

pub fn prepare(p:SavedProfile,input:&str)->Result<SavedProfile,String>{
    prepare_with(p,input,|url|download_as(url,concat!("SSH-Tunnel/",env!("CARGO_PKG_VERSION"))))
}

fn prepare_with(mut p:SavedProfile,input:&str,fetch:impl FnOnce(&str)->Result<Vec<u8>,String>)->Result<SavedProfile,String>{
    p.name=p.name.trim().to_owned();
    let text=input.trim();
    if text.is_empty() && p.encrypted_secret.is_some(){
        if p.name.trim().is_empty(){return Err("Enter a profile name.".into())}
        return Ok(p)
    }
    let (node,secret)=if text.starts_with("https://"){
        let entries=unpack(&fetch(text)?)?;
        let entries=if entries.iter().any(|(_,link)|link.starts_with('{')) && entries.iter().any(|(_,link)|link.starts_with("vless://")){
            // Mixed feeds may put their balancers only in the Happ-compatible representation.
            let extra=download_as(text,if cfg!(windows){concat!("Happ/3.0 (Windows; SSH-Tunnel/",env!("CARGO_PKG_VERSION"),")")}else{concat!("Happ/3.0 (macOS; SSH-Tunnel/",env!("CARGO_PKG_VERSION"),")")}).ok().map(|data|xray::json_entries(&data)).unwrap_or_default();
            xray::merge(entries,extra)
        }else{entries};
        if entries.len()>1024{return Err("В подписке больше 1024 узлов.".into())}
        let (nodes,links):(Vec<_>,Vec<_>)=entries.into_iter().unzip();
        let old=p.subscription.as_ref().and_then(|s|s.nodes.get(s.selected));
        let index=old.and_then(|n|nodes.iter().position(|v|v==n)
            .or_else(||nodes.iter().position(|v|!n.endpoint.starts_with("JSON · ") && v.endpoint==n.endpoint))
            .or_else(||nodes.iter().position(|v|v.name==n.name))).unwrap_or(0);
        let source=credentials::encrypt(text).map_err(|_|FETCH)?;
        if p.name.trim().is_empty(){p.name=Url::parse(text).map_err(|_|FETCH)?.host_str().unwrap_or("VLESS").into()}
        let node=nodes[index].clone();
        p.subscription=Some(Subscription{source,nodes,selected:index});
        (node,serde_json::to_string(&links).map_err(|_|BAD)?)
    }else if let Some(pair)=xray::xhttp(text){
        p.subscription=None;
        pair
    }else{
        let (node,_)=parse(text)?;
        p.subscription=None;
        (node,text.to_owned())
    };
    if p.name.trim().is_empty(){p.name=node.name}
    p.connection=crate::tunnel::Profile{server:node.endpoint,user:"VLESS".into(),..Default::default()};
    p.encrypted_secret=Some(credentials::encrypt(&secret).map_err(|e|e.to_string())?);
    Ok(p)
}

pub fn selected_link(profile:&SavedProfile,secret:String)->Result<String,String>{
    if let Some(sub)=&profile.subscription{
        let list:Vec<String>=serde_json::from_str(&secret).map_err(|_|BAD)?;
        let link=list.get(sub.selected).ok_or(BAD)?;
        if link.starts_with('{'){
            if sub.nodes.get(sub.selected)!=Some(&xray::node(link)?){return Err(BAD.into())}
            return Ok(link.clone())
        }
        if sub.nodes.get(sub.selected)!=Some(&parse(link)?.0){return Err(BAD.into())}
        return Ok(link.clone())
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
    command.creation_flags(0x08000000).args(["run","--disable-color","-c","stdin"])
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = job.spawn(&mut command).ok()?;
    let err = child.stderr.take()?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        for line in BufReader::new(err).lines().map_while(Result::ok) {
            if line.contains("sing-box started") { let _ = tx.send(()); }
        }
    });
    drop(listener);
    child.stdin.take()?.write_all(&serde_json::to_vec(&config).ok()?).ok()?;
    rx.recv_timeout(Duration::from_secs(5)).ok()?;
    let mut curl = Command::new(system_program("curl.exe").ok()?);
    curl.creation_flags(0x08000000)
        .args(["-q","--silent","--noproxy","*","--connect-timeout","6","--max-time","9",
            "--connect-to",&format!("{host}:{port}:127.0.0.1:{local}"),
            "--output",if cfg!(windows){"NUL"}else{"/dev/null"},"--write-out","%{http_code} %{time_starttransfer}",target])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let output = job.spawn(&mut curl).ok()?.wait_with_output().ok()?;
    if !output.status.success() || child.try_wait().ok()?.is_some() { return None; }
    let text = std::str::from_utf8(&output.stdout).ok()?;
    let seconds = text.trim().strip_prefix("204 ")?.parse::<f64>().ok()?;
    Some((seconds * 1000.).round().max(1.) as u128)
}

type Key = (u64, usize);
pub fn probe_id(profile: &SavedProfile) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    profile.encrypted_secret.hash(&mut hash);
    hash.finish()
}

// An HTTPS result always takes priority over a port-only measurement.
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub enum Measurement {
    Https(u128),
    Tcp(u128),
}

#[derive(Default)]
pub struct Latency {
    pub values: std::collections::HashMap<Key,Option<Measurement>>,
    pub active: std::collections::HashSet<Key>,
    pub total: usize,
    rx: Option<mpsc::Receiver<ProbeEvent>>,
}
enum ProbeEvent {
    Started(Key),
    Done(Key, Option<Measurement>),
}
impl Latency {
    pub fn running(&self)->bool { self.rx.is_some() }

    pub fn start(&mut self, profiles:&[SavedProfile]) {
        let engine=std::env::current_exe().ok().map(|p|p.with_file_name(if cfg!(windows){"sing-box.exe"}else{"sing-box"}));
        self.start_with_engine(profiles,engine);
    }

    fn start_with_engine(&mut self,profiles:&[SavedProfile],engine:Option<std::path::PathBuf>) {
        if self.running() { return; }
        let mut items = Vec::new();
        for p in profiles.iter().filter(|p| p.mode==Mode::Vless) {
            let id = probe_id(p);
            let secret = p.encrypted_secret.as_ref().and_then(|b| credentials::decrypt(b).ok());
            let links = if p.subscription.is_some() {
                secret.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok()).unwrap_or_default()
            } else { secret.into_iter().collect() };
            for i in 0..p.subscription.as_ref().map_or(1, |s| s.nodes.len()) {
                items.push(((id,i),links.get(i).cloned()));
            }
        }
        let (tx,rx)=mpsc::channel();
        self.values.clear();
        self.active.clear();
        self.total=items.len();
        self.rx=Some(rx);
        let items=Arc::new(items);
        for i in 0..items.len().min(4) {
            let tx=tx.clone();
            let items=items.clone();
            let engine=engine.clone();
            thread::spawn(move||{
                for (key,link) in items.iter().skip(i).step_by(4) {
                    if tx.send(ProbeEvent::Started(*key)).is_err(){break}
                    let result=engine.as_ref().zip(link.as_ref()).and_then(|(exe,uri)|{
                        let target="https://cp.cloudflare.com/generate_204";
                        if uri.starts_with('{'){return xray::probe(uri,target)}
                        probe(exe,uri,target).map(Measurement::Https)
                    });
                    if tx.send(ProbeEvent::Done(*key,result)).is_err(){break}
                }
            });
        }
    }
    pub fn poll(&mut self){
        if let Some(rx)=&self.rx {
            loop{match rx.try_recv(){
                Ok(ProbeEvent::Started(key))=>{self.active.insert(key);},
                Ok(ProbeEvent::Done(key,value))=>{self.active.remove(&key); self.values.insert(key,value);},
                Err(mpsc::TryRecvError::Disconnected)=>{self.active.clear(); self.rx=None;break},
                Err(_)=>break,
            }}
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::{net::TcpStream,time::Instant};
    #[test]
    fn progress_tracks_each_probe_separately() {
        let mut latency=Latency::default();
        let (tx,rx)=mpsc::channel();
        latency.rx=Some(rx);
        latency.total=2;
        tx.send(ProbeEvent::Started((1,0))).unwrap();
        tx.send(ProbeEvent::Started((1,1))).unwrap();
        latency.poll();
        assert_eq!(latency.active.len(),2);
        tx.send(ProbeEvent::Done((1,1),Some(Measurement::Https(230)))).unwrap();
        latency.poll();
        assert_eq!(latency.active.len(),1);
        assert!(latency.active.contains(&(1,0)));
        assert_eq!(latency.values.len(),1);
        tx.send(ProbeEvent::Done((1,0),None)).unwrap();
        drop(tx);
        latency.poll();
        assert!(!latency.running() && latency.active.is_empty());
        assert_eq!(latency.total,latency.values.len());
    }
    const URI:&str="vless://11111111-2222-4333-8444-555555555555@node.example.org:443";
    #[test]
    fn imports_links_and_lists(){
        let a=format!("{URI}?type=ws&security=tls&path=%2Fa&host=foo.example.org#Paris%201");
        let b=format!("{URI}?type=grpc&security=tls&serviceName=foo#Test");
        let body=format!("{a}\r\n{b}\n{a}\nss://ignored");
        let encoded=URL_SAFE.encode(&body);
        for data in [body,encoded]{
            let nodes=unpack(data.as_bytes()).unwrap();
            assert_eq!(nodes.len(),2);
            assert_eq!(nodes[0].0.name,"Paris 1");
            assert_eq!(parse(&a).unwrap().1["transport"]["path"],"/a");
        }
        assert!(unpack(b"invalid").is_err());
        assert!(parse(&format!("{URI}?type=xhttp")).is_err());
        assert!(parse(&format!("{URI}?security=reality")).is_err());
        assert!(parse(&format!("{URI}?security=tls&allowInsecure=1")).is_err());
        assert!(configuration(URI,&["0/999".into()],true).is_err());
        assert!(configuration(URI,&[],true).is_err());
    }
    #[test]
    fn validates_bundled_engine(){
        let Some(engine)=std::env::var_os("SSH_TUNNEL_TEST_SING_BOX") else{return};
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
    fn refresh_retains_server_and_protects_secrets(){
        let mut p=SavedProfile::default();
        p.mode=Mode::Vless;
        let url="https://example.org/sub/secret-token";
        let a=format!("{URI}#One");
        let b=a.replace("node.example.org","second.example.org").replace("One","Two");
        let original=prepare_with(p,url,|_|Ok(format!("{a}\n{b}").into_bytes())).unwrap();
        let updated=prepare_with(original.clone(),url,|_|Ok(format!("{b}\n{a}").into_bytes())).unwrap();
        let sub=updated.subscription.as_ref().unwrap();
        assert_eq!(sub.selected,1);
        assert_eq!(credentials::decrypt(&sub.source).unwrap(),url);
        let saved=serde_json::to_string(&updated).unwrap();
        assert!(!saved.contains("secret-token")&&!saved.contains("11111111-2222"));
        let secret=credentials::decrypt(updated.encrypted_secret.as_ref().unwrap()).unwrap();
        assert_eq!(selected_link(&updated,secret).unwrap(),a);
        assert!(prepare_with(updated.clone(),url,|_|Ok(b"invalid".to_vec())).is_err());
        assert_eq!(updated.connection.server,original.connection.server);
    }
    #[test]
    fn loopback_vless_data_transfer() {
        let Some(engine)=std::env::var_os("SSH_TUNNEL_TEST_SING_BOX") else{return};
        use std::net::TcpListener;
        struct Child(std::process::Child);
        impl Drop for Child {
            fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}
        }
        let bind=||TcpListener::bind("127.0.0.1:0").unwrap();
        let receiver=bind();
        let port=receiver.local_addr().unwrap().port();
        let srv=bind();
        let cli=bind();
        let server_port=srv.local_addr().unwrap().port();
        let client=cli.local_addr().unwrap();
        let link=URI.replace("node.example.org:443",&format!("127.0.0.1:{server_port}"));
        let mut cfg=configuration(&link,&[],false).unwrap();
        let uuid=cfg["outbounds"][0]["uuid"].clone();
        cfg["inbounds"]=json!([
            {"type":"direct","tag":"client","listen":"127.0.0.1","listen_port":client.port(),
             "override_address":"127.0.0.1","override_port":port},
            {"type":"vless","tag":"server","listen":"127.0.0.1","listen_port":server_port,"users":[{"uuid":uuid}]}
        ]);
        cfg["outbounds"].as_array_mut().unwrap().push(json!({"type":"direct","tag":"local-out"}));
        cfg["route"]=json!({"rules":[
            {"inbound":"server","ip_cidr":"127.0.0.1/32","port":port,"action":"route","outbound":"local-out"},
            {"inbound":"server","action":"reject"}],"final":"proxy"});
        drop((srv,cli));
        let mut proc=Child(Command::new(engine).args(["run","-c","stdin"]).stdin(Stdio::piped())
            .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
        proc.0.stdin.take().unwrap().write_all(cfg.to_string().as_bytes()).unwrap();
        let deadline=Instant::now()+Duration::from_secs(8);
        let mut stream=loop {
            if let Ok(stream)=TcpStream::connect_timeout(&client,Duration::from_millis(100)){break stream}
            assert!(Instant::now()<deadline && proc.0.try_wait().unwrap().is_none());
            thread::sleep(Duration::from_millis(30));
        };
        stream.write_all(b"vless-ok").unwrap();
        receiver.set_nonblocking(true).unwrap();
        loop {
            if let Ok((mut socket,_))=receiver.accept(){
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut data=[0u8;8];
                socket.read_exact(&mut data).unwrap();
                assert_eq!(&data,b"vless-ok");
                break;
            }
            assert!(Instant::now()<deadline);
            thread::sleep(Duration::from_millis(30));
        }
    }
    #[test]
    fn probe_requires_authenticated_vless_and_http_204() {
        let Some(engine)=std::env::var_os("SSH_TUNNEL_TEST_SING_BOX") else{return};
        let engine=std::path::Path::new(&engine);
        let web=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port=web.local_addr().unwrap().port();
        let srv=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address=srv.local_addr().unwrap();
        let link=URI.replace("node.example.org:443",&address.to_string());
        let target=format!("http://127.0.0.1:{port}/probe");
        let uuid=parse(&link).unwrap().1["uuid"].clone();
        let cfg=json!({
            "inbounds":[{"type":"vless","listen":"127.0.0.1","listen_port":address.port(),"users":[{"uuid":uuid}]}],
            "outbounds":[{"type":"direct","tag":"local"}],
            "route":{"rules":[{"ip_cidr":"127.0.0.1/32","port":port,"action":"route","outbound":"local"},{"action":"reject"}]}
        });
        let job=crate::tunnel_job::TunnelJob::new().unwrap();
        drop(srv);
        let mut server=job.spawn(Command::new(engine).args(["run","-c","stdin"])
            .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null())).unwrap();
        server.stdin.take().unwrap().write_all(cfg.to_string().as_bytes()).unwrap();
        web.set_nonblocking(true).unwrap();
        let worker=thread::spawn(move||{
            let end=Instant::now()+Duration::from_secs(20);
            for status in ["204 No Content","200 OK"] {
                loop {
                    if let Ok((mut conn,_))=web.accept(){
                        conn.set_nonblocking(false).unwrap();
                        conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                        let mut data=[0;512];
                        assert!(conn.read(&mut data).unwrap()>0);
                        write!(conn,"HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").unwrap();
                        break
                    }
                    assert!(Instant::now()<end);
                    thread::sleep(Duration::from_millis(10));
                }
            }
        });
        let end=Instant::now()+Duration::from_secs(4);
        while TcpStream::connect_timeout(&address,Duration::from_millis(100)).is_err(){
            assert!(Instant::now()<end);
        }
        assert!(probe(engine,&link.replace("11111111","99999999"),&target).is_none());
        assert!(probe(engine,&link,&target).is_some());
        assert!(probe(engine,&link,&target).is_none());
        worker.join().unwrap();
    }
    #[test]
    fn encrypted_json_subscription_selects_a_group(){
        let mut p=SavedProfile::default();
        p.mode=Mode::Vless;
        let x=|tag:&str|json!({"tag":tag,"protocol":"vless","settings":{"vnext":[{"address":"example.org","port":443,
            "users":[{"id":"11111111-2222-4333-8444-555555555555"}]}]},"streamSettings":{"network":"xhttp","security":"tls","xhttpSettings":{"path":"/test"}}});
        let body=json!([{"remarks":"Auto","outbounds":[x("a1"),x("a2")],"routing":{"balancers":[{"selector":["a"],"strategy":{"type":"leastPing"}}]}}]);
        let encoded=STANDARD.encode(body.to_string());
        let profile=prepare_with(p,"https://example.org/feed",|_|Ok(encoded.into_bytes())).unwrap();
        assert_eq!(profile.connection.server,"JSON · 2 VLESS");
        let secret=credentials::decrypt(profile.encrypted_secret.as_ref().unwrap()).unwrap();
        let selected=selected_link(&profile,secret).unwrap();
        assert_eq!(xray::node(&selected).unwrap().name,"Auto");
        assert!(!serde_json::to_string(&profile).unwrap().contains("11111111-2222"));
    }
    #[cfg(windows)]
    #[test]
    fn windows_xhttp_bridge_roundtrip() {
        let (Some(engine),Some(xray))=(std::env::var_os("SSH_TUNNEL_TEST_SING_BOX"),std::env::var_os("TEST_XRAY")) else{return};
        use std::net::TcpListener;
        let bind=||TcpListener::bind("127.0.0.1:0").unwrap();
        let receiver=bind();
        let target=receiver.local_addr().unwrap().port();
        let listen=bind();
        let address=listen.local_addr().unwrap();
        let uri=format!("{}?security=none&type=xhttp&mode=packet-up&path=%2Ftest#Demo",URI.replace("node.example.org:443",&address.to_string()));
        let mut profile=SavedProfile::default();
        profile.mode=Mode::Vless;
        let profile=prepare(profile,&uri).unwrap();
        assert_eq!(profile.name,"Demo");
        let secret=credentials::decrypt(profile.encrypted_secret.as_ref().unwrap()).unwrap();
        let link=selected_link(&profile,secret).unwrap();
        let server=json!({"log":{"loglevel":"warning"},"inbounds":[{"listen":"127.0.0.1","port":address.port(),"protocol":"vless",
            "settings":{"clients":[{"id":"11111111-2222-4333-8444-555555555555"}],"decryption":"none"},
            "streamSettings":{"network":"xhttp","xhttpSettings":{"path":"/test"}}}],
            "outbounds":[{"protocol":"socks","settings":{"servers":[{"address":"127.0.0.1","port":target}]}}]});
        let job=crate::tunnel_job::TunnelJob::new().unwrap();
        drop(listen);
        let mut srv=job.spawn(Command::new(xray).args(["run","-c","stdin:"]).stdin(Stdio::piped()).stdout(Stdio::null())).unwrap();
        srv.stdin.take().unwrap().write_all(server.to_string().as_bytes()).unwrap();
        let deadline=Instant::now()+Duration::from_secs(12);
        while TcpStream::connect_timeout(&address,Duration::from_millis(100)).is_err(){
            assert!(Instant::now()<deadline && srv.try_wait().unwrap().is_none());
            thread::sleep(Duration::from_millis(40));
        }
        let bridge=xray::Bridge::start(&link).unwrap();
        let req=bridge.request.to_string();
        let mut cfg=service_configuration(&req,&["192.0.2.0/24".into()],true).unwrap();
        assert_eq!(cfg["inbounds"][0]["route_exclude_address"],json!(["127.0.0.1/32"]));
        assert_eq!(cfg["inbounds"][0]["route_address"],json!(["192.0.2.0/24"]));
        assert!(service_configuration(&link,&[],false).is_err());
        let mut check=Command::new(&engine).args(["check","-c","stdin"]).stdin(Stdio::piped()).spawn().unwrap();
        check.stdin.take().unwrap().write_all(cfg.to_string().as_bytes()).unwrap();
        assert!(check.wait().unwrap().success());
        // Exercise the real outbound without installing routes on the test machine.
        let local=bind();
        let client=local.local_addr().unwrap();
        cfg["inbounds"]=json!([{"type":"direct","listen":"127.0.0.1","listen_port":client.port(),
            "override_address":"192.0.2.1","override_port":target}]);
        drop(local);
        let mut sb=job.spawn(Command::new(engine).args(["run","-c","stdin"]).stdin(Stdio::piped())).unwrap();
        sb.stdin.take().unwrap().write_all(cfg.to_string().as_bytes()).unwrap();
        let mut stream=loop {
            if let Ok(stream)=TcpStream::connect_timeout(&client,Duration::from_millis(100)){break stream}
            assert!(Instant::now()<deadline && sb.try_wait().unwrap().is_none());
            thread::sleep(Duration::from_millis(30));
        };
        stream.write_all(b"xhttp-ok").unwrap();
        receiver.set_nonblocking(true).unwrap();
        loop {
            if let Ok((mut socket,_))=receiver.accept(){
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                // Terminate SOCKS locally: acknowledge the requested address without dialing it.
                let mut hello=[0;2];
                socket.read_exact(&mut hello).unwrap();
                assert_eq!(hello[0],5);
                let mut methods=vec![0;hello[1] as usize];
                socket.read_exact(&mut methods).unwrap();
                assert!(methods.contains(&0));
                socket.write_all(&[5,0]).unwrap();
                let mut connect=[0;10];
                socket.read_exact(&mut connect).unwrap();
                assert_eq!(&connect[..8],&[5,1,0,1,192,0,2,1]);
                socket.write_all(&[5,0,0,1,127,0,0,1,0,0]).unwrap();
                let mut data=[0u8;8];
                socket.read_exact(&mut data).unwrap();
                assert_eq!(&data,b"xhttp-ok");
                socket.write_all(b"response").unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                stream.read_exact(&mut data).unwrap();
                assert_eq!(&data,b"response");
                break;
            }
            assert!(Instant::now()<deadline);
            thread::sleep(Duration::from_millis(30));
        }
    }
}
