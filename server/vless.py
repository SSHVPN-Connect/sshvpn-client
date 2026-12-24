"""Install one isolated Xray inbound per TCP port over the existing SSH channel."""
import base64
import ipaddress
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import sys
import time
from urllib.parse import urlencode
import uuid

IMAGE = "ghcr.io/xtls/xray-core@sha256:9812e382e229e9ed63fd179bf1a4e3fe244c12ff3ae4fd8128745d79c87575ab"
MODES = {"tcp-reality", "xhttp-reality", "grpc-reality", "xhttp-tls", "ws-tls", "httpupgrade-tls"}
ROOT = Path("/var/lib/ssh-tunnel-vless")


def validate(args):
    if args["mode"] not in MODES or not 1 <= args["port"] <= 65535:
        raise ValueError("Invalid VLESS transport or port")
    domain = args["domain"]
    if len(domain) > 253 or "." not in domain or not all(
            re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", v) for v in domain.split(".")):
        raise ValueError("Invalid domain")
    if domain.split(".")[-1].isdigit():
        raise ValueError("A domain name is required")


def run(*cmd):
    result = subprocess.run(cmd, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        # Never echo Xray diagnostics containing credentials to the client.
        if "port is already allocated" in result.stderr or "address already in use" in result.stderr:
            raise ValueError("TCP port already in use")
        raise ValueError("Command failed: " + " ".join(cmd[:2]))
    return result.stdout.strip()


def generate(args):
    validate(args)
    net, security = args["mode"].split("-")
    domain = args["domain"]
    client = {"id": str(uuid.uuid4())}
    stream = {"network": net, "security": security}
    params = dict(type=net, encryption="none", security=security, sni=domain)
    if security == "reality":
        keys = run("docker", "run", "--rm", "--network", "none", IMAGE, "x25519")
        pair = dict(line.split(": ", 1) for line in keys.splitlines() if ": " in line)
        sid = secrets.token_hex(8)
        stream["realitySettings"] = dict(target=domain + ":443", serverNames=[domain],
                                         privateKey=pair["PrivateKey"], shortIds=[sid])
        params.update(pbk=pair["Password (PublicKey)"], sid=sid, fp="chrome")
    else:
        folder = "/etc/letsencrypt/live/" + domain
        cert = dict(certificateFile=folder + "/fullchain.pem", keyFile=folder + "/privkey.pem")
        params["alpn"] = "h2" if net == "xhttp" else "http/1.1"
        stream["tlsSettings"] = dict(certificates=[cert], alpn=[params["alpn"]])
    if net == "tcp":
        params["flow"] = client["flow"] = "xtls-rprx-vision"
    elif net == "grpc":
        params["serviceName"] = "vless"
        stream["grpcSettings"] = dict(serviceName=params["serviceName"])
    else:
        params.update(path="/vless", host=domain)
        options = dict(path=params["path"])
        if net == "xhttp":
            params["mode"] = options["mode"] = "auto"
        stream[{"ws":"wsSettings", "httpupgrade":"httpupgradeSettings", "xhttp":"xhttpSettings"}[net]] = options
    inbound = dict(port=8443, protocol="vless", settings=dict(clients=[client], decryption="none"),
                   streamSettings=stream)
    config = dict(log=dict(loglevel="warning"), inbounds=[inbound],
                  outbounds=[dict(protocol="freedom"), dict(protocol="blackhole", tag="deny")],
                  routing=dict(domainStrategy="IPOnDemand", rules=[
                      dict(type="field", ip=["geoip:private"], outboundTag="deny")]))
    return dict(args=args, config=config, query=urlencode(params), token=secrets.token_hex(16))


def link(state, host):
    if ":" in host:
        host = "[" + str(ipaddress.IPv6Address(host)) + "]"
    elif not re.fullmatch(r"[A-Za-z0-9.-]+", host):
        raise ValueError("Invalid endpoint")
    uid = state["config"]["inbounds"][0]["settings"]["clients"][0]["id"]
    return f"vless://{uid}@{host}:{state['args']['port']}?{state['query']}#VLESS"


def owned_state(port, obj):
    path = ROOT / port / "state.json"
    if not path.is_file() or path.is_symlink() or path.parent.is_symlink():
        return None
    state = json.loads(path.read_text())
    token = (obj["Config"].get("Labels") or {}).get("ssh-tunnel.owner")
    if token and token == state.get("token") and str(state["args"]["port"]) == port:
        return state
    return None


def existing_link(name, host):
    match = re.fullmatch(r"ssh-tunnel-vless-([1-9][0-9]{0,4})", name)
    if not match:
        raise ValueError("Invalid VLESS container")
    obj = json.loads(run("docker", "inspect", "--type", "container", name))[0]
    state = owned_state(match[1], obj)
    if not state or obj["Name"] != "/" + name or not obj["State"]["Running"]:
        raise ValueError("VLESS service changed. Check the server again.")
    return link(state, host)


def install(args):
    if "existing" in args:
        return existing_link(args["existing"], args["host"])
    import fcntl
    host = args.pop("host")
    print("@step:2", flush=True)
    validate(args)
    os.umask(0o077)
    ROOT.mkdir(mode=0o700, exist_ok=True)
    lock = (ROOT / "lock").open("a")
    fcntl.flock(lock, fcntl.LOCK_EX)
    port = str(args["port"])
    folder = ROOT / port
    folder.mkdir(mode=0o700, exist_ok=True)
    path = folder / "state.json"
    name = "ssh-tunnel-vless-" + port
    state = json.loads(path.read_text()) if path.exists() else None
    if state and args != state["args"]:
        raise ValueError("VLESS already configured on this TCP port. Choose another port.")
    mounts = ["--mount", f"type=bind,src={folder}/config.json,dst=/config.json,readonly"]
    if args["mode"].endswith("-tls"):
        domain = args["domain"]
        live = Path("/etc/letsencrypt/live") / domain
        if not all((live / f).is_file() for f in ("fullchain.pem", "privkey.pem")):
            raise ValueError("TLS: fullchain.pem and privkey.pem required in " + str(live))
        run("openssl", "x509", "-in", str(live / "fullchain.pem"), "-checkend", "0", "-noout")
        run("openssl", "verify", "-verify_hostname", domain, "-untrusted", str(live / "fullchain.pem"),
            str(live / "fullchain.pem"))
        for directory in (live, Path("/etc/letsencrypt/archive") / domain):
            if directory.is_dir():
                mounts += ["--mount", f"type=bind,src={directory},dst={directory},readonly"]
    print("@step:3", flush=True)
    if not shutil.which("docker"):
        if not shutil.which("apt-get"):
            raise ValueError("Install Docker first (automatic setup needs apt)")
        os.environ["DEBIAN_FRONTEND"] = "noninteractive"
        run("apt-get", "update")
        run("apt-get", "install", "-y", "docker.io")
        run("systemctl", "enable", "--now", "docker")
    print("@step:4", flush=True)
    existing = run("docker", "ps", "-a", "--filter", f"name=^/{name}$", "--format", "{{.ID}}")
    if existing:
        label = run("docker", "inspect", "-f", '{{index .Config.Labels "ssh-tunnel.owner"}}', existing)
        if not state or label != state["token"]:
            raise ValueError("Container name already in use")
        run("docker", "start", existing)
    else:
        if not run("docker", "images", "-q", IMAGE):
            run("docker", "pull", IMAGE)
        state = state or generate(args)
        cfg = folder / "config.json"
        cfg.write_text(json.dumps(state["config"]))
        flags = ["--user", "0:0", "--cap-drop=ALL", "--security-opt=no-new-privileges",
                 "--read-only", *mounts, IMAGE, "run", "-config", "/config.json"]
        run("docker", "run", "--rm", "--network", "none", *flags, "-test")
        tmp = folder / "state.tmp"
        tmp.write_text(json.dumps(state))
        tmp.replace(path)
        # Keep the state even if the SSH response is lost. A retry reuses the UUID.
        run("docker", "run", "-d", "--name", name, "--restart", "unless-stopped",
            "--label", "ssh-tunnel.owner=" + state["token"], "-p", port + ":8443/tcp", *flags)
    print("@step:5", flush=True)
    time.sleep(1)
    if run("docker", "inspect", "-f", "{{.State.Status}}", name) != "running":
        raise ValueError("Xray failed to start. Check docker logs " + name)
    return link(state, host)


if __name__ == "__main__":
    try:
        print(json.dumps({"link": install(json.loads(base64.b64decode(sys.argv[1])))}))
    except Exception as error:
        print("VLESS:", error, file=sys.stderr)
        sys.exit(1)
