"""AmneziaWG Docker management over SSH. No public management endpoint."""
import base64
import fcntl
import hashlib
import ipaddress
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import socket
import subprocess
import sys
import time

AWG = "amnezia-awg2"
LEGACY = "amnezia-awg"
ROOT = "/opt/amnezia/awg/"
TABLE = ROOT + "clientsTable"
IMAGE = "amneziavpn/amneziawg-go@sha256:e6ac67745f024e3e41a4897b8e72f090cd15c375e42c7e3e6f9c981e057edafd"

# Only the container network namespace needs forwarding and NAT.
START = """set -eu
umask 077
mkdir -p /opt/amnezia/awg
cd /opt/amnezia/awg
if [ ! -f awg0.conf ]; then
    awg genkey > wireguard_server_private_key.key
    awg pubkey < wireguard_server_private_key.key > wireguard_server_public_key.key
    awg genpsk > wireguard_psk.key
    cat > awg0.new <<EOF
[Interface]
PrivateKey = $(cat wireguard_server_private_key.key)
Address = 10.203.22.1/24
ListenPort = $PORT
Jc = 3
Jmin = 12
Jmax = 30
S1 = 30
S2 = 40
H1 = $H1
H2 = $H2
H3 = $H3
H4 = $H4
EOF
    echo '[]' > clientsTable
    mv awg0.new awg0.conf
fi
awg-quick up /opt/amnezia/awg/awg0.conf
iptables -A FORWARD -i awg0 -o eth0 -j ACCEPT
iptables -A FORWARD -i eth0 -o awg0 -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
iptables -t nat -A POSTROUTING -s 10.203.22.0/24 -o eth0 -j MASQUERADE
exec tail -f /dev/null
"""


def run(*args, data=None, capture=True):
    result = subprocess.run(args, input=data, text=True, check=True,
                            stdout=subprocess.PIPE if capture else sys.stderr)
    return result.stdout


def install():
    if not shutil.which("docker"):
        if not shutil.which("apt-get"):
            raise ValueError("Install Docker first (automatic setup needs apt)")
        os.environ["DEBIAN_FRONTEND"] = "noninteractive"
        run("apt-get", "update", capture=False)
        run("apt-get", "install", "-y", "docker.io", capture=False)
        run("systemctl", "enable", "--now", "docker", capture=False)
    if not Path("/dev/net/tun").exists():
        raise ValueError("/dev/net/tun is unavailable")
    print("@step:3", flush=True)
    run("docker", "pull", IMAGE, capture=False)
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
        probe.bind(("", 0))
        port = probe.getsockname()[1]
    args = ["docker", "run", "-d", "--name", AWG, "--restart", "unless-stopped",
            "--cap-add", "NET_ADMIN", "--device", "/dev/net/tun",
            "--sysctl", "net.ipv4.ip_forward=1", "-p", f"{port}:{port}/udp", "-e", f"PORT={port}"]
    for i in range(1, 5):
        args.extend(["-e", f"H{i}={i * 100000000 + secrets.randbelow(99999999)}"])
    print("@step:4", flush=True)
    container_id = run(*args, "--entrypoint", "/bin/sh", IMAGE, "-c", START).strip()
    try:
        for _ in range(40):
            if subprocess.call(["docker", "exec", container_id, "awg", "show", "awg0"],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) == 0:
                return
            time.sleep(0.5)
        raise ValueError("AWG container failed to start")
    except Exception:
        run("docker", "rm", "-f", container_id)
        raise


def fields(block):
    result = {}
    for line in block.splitlines():
        if re.match(r"^\s*#\s*I[1-5]\s*=", line):
            line = line.lstrip(" \t#")
        key, sep, value = line.partition("=")
        if sep and value.strip():
            result[key.strip()] = value.strip()
    return result


def parse(conf, raw_table):
    blocks = re.split(r"(?m)(?=^[ \t]*\[Peer\][ \t]*$)", conf.replace("\r\n", "\n"))
    header = blocks.pop(0)
    peers = {}
    for block in blocks:
        values = fields(block)
        key = values["PublicKey"]
        if key in peers:
            raise ValueError("Duplicate peer")
        peers[key] = (values["AllowedIPs"], block)
    table = json.loads(raw_table or "[]")
    if isinstance(table, dict):
        table = [{"clientId": key, "userData": value} for key, value in table.items()]
    if not isinstance(table, list):
        raise ValueError("Unsupported clientsTable")
    return header, peers, table


def client_config(header, address, private, public, psk, port):
    params = "".join(f"{key} = {value}\n" for key, value in fields(header).items()
                     if re.fullmatch(r"Jc|Jmin|Jmax|S[1-4]|H[1-4]|I[1-5]|HeaderProtectionKey|"
                                     r"ContentPaddingAddition|RekeyAfterTime|RekeyTimeout|RejectAfterTime|"
                                     r"KeepaliveTimeout|MaxHandshakeAttempts|RandomTrailers|DisableCookies", key))
    return (f"[Interface]\nAddress = {address}/32\nPrivateKey = {private}\nDNS = 1.1.1.1, 1.0.0.1\n"
            f"MTU = 1280\n{params}\n[Peer]\nPublicKey = {public}\n"
            + (f"PresharedKey = {psk}\n" if psk else "") +
            f"AllowedIPs = 0.0.0.0/0\nPersistentKeepalive = 25\nEndpoint = {{host}}:{port}\n")


def device_name(base, table):
    used = {c.get("userData", {}).get("clientName", "").casefold() for c in table}
    name = base
    number = 2
    while name.casefold() in used:
        name = f"{base} ({number})"
        number += 1
    return name


def manage(req):
    action = req["action"]
    if action == "setup":
        print("@step:2", flush=True)
    names = run("docker", "ps", "-a", "--format", "{{.Names}}").splitlines() if shutil.which("docker") else []
    containers = [n for n in (AWG, LEGACY) if n in names]
    if not containers:
        if action == "list":
            return {"containers": [], "peers": []}
        if action != "setup":
            raise ValueError("No AmneziaWG container")
        install()
        containers = [AWG]
    if action == "setup":
        print("@step:5", flush=True)
        action = "create"
    container = req.get("container") or containers[0]
    if container not in containers:
        raise ValueError("Container changed, refresh the list")
    tool = "awg" if container == AWG else "wg"
    iface = tool + "0"
    path = ROOT + iface + ".conf"

    def execute(*args, data=None):
        return run("docker", "exec", "-i", container, *args, data=data)

    def put(filename, text):
        execute("sh", "-ec", 'umask 077; cat > "$1.tmp" && mv "$1.tmp" "$1"', "sh", filename, data=text)

    def sync():
        stripped = execute(tool + "-quick", "strip", path)
        execute(tool, "syncconf", iface, "/dev/stdin", data=stripped)

    conf = execute("cat", path)
    raw = execute("sh", "-ec", 'if [ -f "$1" ]; then cat "$1"; fi', "sh", TABLE)
    header, peers, table = parse(conf, raw)
    settings = fields(header)
    internal = int(settings["ListenPort"])
    mappings = run("docker", "port", container, f"{internal}/udp").splitlines()
    port = int(mappings[0].rsplit(":", 1)[1]) if mappings else internal
    reply = {"containers": containers, "container": container, "port": port}
    key = req.get("id")
    name = req.get("name", "").strip()
    if action == "create" and req.get("auto_name"):
        name = device_name(name, table)
        reply["device_name"] = name
    labels = {c["clientId"]: c.get("userData", {}).get("clientName") for c in table}
    if not req.get("auto_name") and req["action"] == "setup" and req.get("device") in ("Mac", "Windows"):
        taken = {(label or "").casefold() for label in labels.values()}
        if name.casefold() in taken:
            if not any(k in peers and (v or "").casefold() == name.casefold()
                       for k, v in labels.items()):
                raise ValueError("Profile exists in clientsTable but has no active peer")
            # Discovery only. A separate create/register requires user confirmation.
            for number in range(1, len(taken) + 2):
                suffix = " · " + req["device"] + (f" {number}" if number > 1 else "")
                candidate = name[:64 - len(suffix)].rstrip() + suffix
                if candidate.casefold() not in taken:
                    reply["suggested_name"] = candidate
                    break
            action = "list"
    if action in ("create", "register", "rename"):
        if not name or len(name) > 64 or not name.isprintable():
            raise ValueError("Invalid name")
        if any(c.get("userData", {}).get("clientName", "").casefold() == name.casefold()
               and c["clientId"] != key for c in table):
            raise ValueError("Duplicate profile name")
    if action in ("rotate", "replace"):
        previous = req["previous"]
        if previous not in peers:
            raise ValueError("Peer changed, refresh and retry")
        allowed, block = peers[previous]
        device = ipaddress.IPv4Interface(allowed)
        if device.network.prefixlen != 32:
            raise ValueError("Expected one IPv4 device address")
        address = device.ip
    elif action in ("create", "register"):
        interface = ipaddress.IPv4Interface(settings["Address"].split(",")[0].strip())
        used = [ipaddress.ip_network(net.strip(), strict=False)
                for ranges, _ in peers.values() for net in ranges.split(",")]
        address = next((ip for ip in interface.network.hosts()
                        if ip != interface.ip and not any(ip in net for net in used)), None)
        if address is None:
            raise ValueError("No free AWG address")
    if action in ("create", "register", "rotate", "replace"):
        public = execute("cat", ROOT + "wireguard_server_public_key.key").strip()
        if action in ("rotate", "replace"):
            psk = fields(block).get("PresharedKey", "")
        else:
            psk = execute("cat", ROOT + "wireguard_psk.key").strip()
        revision = hashlib.sha256(json.dumps([conf, raw, port, public, psk, req.get("previous")]).encode()).hexdigest()
        if action in ("create", "rotate"):
            private = execute(tool, "genkey").strip()
            reply["key"] = execute(tool, "pubkey", data=private + "\n").strip()
            reply["revision"] = revision
            reply["config"] = client_config(header, address, private, public, psk, port)
            return reply
        if revision != req["revision"] or key in peers or not re.fullmatch(r"[A-Za-z0-9+/]{43}=", key):
            raise ValueError("Server changed, refresh and retry")
        if action == "replace":
            changed, count = re.subn(r"(?m)^[ \t]*PublicKey[ \t]*=.*$", "PublicKey = " + key, block)
            if count != 1:
                raise ValueError("Invalid peer section")
            peers = {(key if k == previous else k): ((allowed, changed) if k == previous else v)
                     for k, v in peers.items()}
            for entry in table:
                if entry["clientId"] == previous:
                    entry["clientId"] = key
        else:
            peers[key] = (f"{address}/32", f"[Peer]\nPublicKey = {key}\nPresharedKey = {psk}\nAllowedIPs = {address}/32\n")
    if action in ("rename", "revoke", "register", "replace"):
        if key not in peers:
            raise ValueError("Peer no longer exists")
        if action == "revoke":
            del peers[key]
            table = [c for c in table if c["clientId"] != key]
        elif action != "replace":
            entry = next((c for c in table if c["clientId"] == key), None)
            if entry is None:
                entry = {"clientId": key, "userData": {}}
                table.append(entry)
            entry["userData"]["clientName"] = name
        if execute("cat", path) != conf or execute("sh", "-ec", 'if [ -f "$1" ]; then cat "$1"; fi', "sh", TABLE) != raw:
            raise ValueError("Server changed, refresh and retry")
        try:
            put(TABLE, json.dumps(table))
            if action != "rename":
                put(path, "\n\n".join([header.rstrip()] + [block.strip() for _, block in peers.values()]) + "\n")
                sync()
        except Exception:
            put(TABLE, raw or "[]")
            if action != "rename":
                put(path, conf)
                sync()
            raise
    labels = {c["clientId"]: c.get("userData", {}).get("clientName") for c in table}
    reply["peers"] = [{"id": k, "name": labels.get(k) or k[:12], "ip": ip}
                      for k, (ip, _) in peers.items()]
    return reply


if __name__ == "__main__":
    try:
        with open("/run/ssh-tunnel-awg.lock", "a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            print(json.dumps(manage(json.loads(base64.b64decode(sys.argv[1])))))
    except subprocess.CalledProcessError as error:
        sys.exit(f"AWG: {error.cmd[0]} failed ({error.returncode})")
    except (ValueError, KeyError, OSError) as error:
        sys.exit(f"AWG: {error}")
