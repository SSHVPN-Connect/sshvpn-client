"""OpenFlux node management over the existing SSH session. No persistent helper."""
import base64
import configparser
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import subprocess
import tempfile
import urllib.request
import zlib

CHANNEL = "ssh-tunnel"
UNIT = "openflux-node@" + CHANNEL + ".service"
ROOT = Path("/etc/openflux-node") / CHANNEL
INSTALLER = "https://raw.githubusercontent.com/p1neappleXpress/OpenFlux/v0.17.1/deploy/node-install.sh"
DIGEST = "f13d05c9876e823a187ce7976d78278f117b725f259dd4f3e250389b538ad0e6"


def installer():
    with urllib.request.urlopen(INSTALLER, timeout=30) as source:
        script = source.read(512000)
    if hashlib.sha256(script).hexdigest() != DIGEST:
        raise ValueError("OpenFlux installer checksum mismatch")
    return script


def install(document):
    if document and not re.fullmatch(r"https://docs\.yandex\.ru/edit/d/[A-Za-z0-9_-]+/?", document):
        raise ValueError("Invalid document URL")
    print("@step:2", flush=True)
    script = installer()
    with tempfile.TemporaryDirectory() as work:
        path = Path(work) / "node-install.sh"
        path.write_bytes(script)
        options = f"channel={CHANNEL}\nmode=l4\nyandex={document}\n"
        print("@step:3", flush=True)
        plan = json.loads(subprocess.check_output(
            ["sh", str(path), "plan"], input=options.encode(), timeout=45))
        port = int(plan["port"])
        if not plan["ok"] or not 1024 <= port <= 65535:
            raise ValueError("Invalid installation plan")
        cfg = Path(work) / "channel"
        cfg.write_text(options + f"key={secrets.token_hex(32)}\nport={port}\n")
        print("@step:4", flush=True)
        subprocess.run(["sh", str(path), "apply", str(cfg)], check=True,
                       stdout=subprocess.DEVNULL, timeout=240)


def service(*args):
    return subprocess.run(["systemctl", *args, UNIT], stdout=subprocess.PIPE,
                          text=True, timeout=45)


def info(host, export):
    port = int((ROOT / "port").read_text().strip())
    cfg = configparser.ConfigParser(interpolation=None)
    cfg.read_string("[node]\n" + (ROOT / "node.conf").read_text())
    state = service("is-active").stdout.strip()
    transports = [s[10:] for s in cfg.sections() if s.startswith("Transport ")]
    result = dict(state=state or "unknown", port=port, transports=transports)
    if export:
        if set(transports) not in ({"direct"}, {"direct","yandex"}):
            raise ValueError("Unsupported channel configuration")
        secret = (ROOT / "encryption-key").read_text().strip()
        if not re.fullmatch("[0-9a-f]{64}", secret):
            raise ValueError("Invalid channel key")
        items = []
        for name in transports:
            section = cfg["Transport " + name]
            item = dict(type=name, name=name, priority=int(section["Priority"]))
            if name == "direct":
                item["dial"] = f"[{host}]:{port}" if ":" in host else f"{host}:{port}"
            else:
                item["url"] = section["URL"]
            items.append(item)
        data = dict(name=host, negotiate=True, secret=secret, transports=items,
                    context=cfg["node"].get("URL", ""))
        raw = zlib.compress(json.dumps(data).encode(), 9)[2:-4]
        result["link"] = "openflux://v1/" + base64.urlsafe_b64encode(raw).decode().rstrip("=")
    return result


def manage(action, host, document=""):
    if not ROOT.exists():
        if action == "status":
            return dict(state="missing")
        if action != "install":
            raise ValueError("Refresh the node status")
        install(document)
    if action == "install":
        print("@step:5", flush=True)
    if action in ("enable", "disable", "install"):
        verb = "disable" if action == "disable" else "enable"
        service(verb, "--now").check_returncode()
    return info(host, action != "disable")


if __name__ == "__main__":
    os.umask(0o077)
    try:
        if os.geteuid() or not Path("/run/systemd/system").is_dir():
            raise ValueError("Linux, systemd and root required")
        result = manage(**json.loads(base64.b64decode("REQUEST_B64")))
    except subprocess.CalledProcessError:
        result = dict(error="OpenFlux: installation or systemd operation failed")
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as exc:
        result = dict(error=str(exc) if type(exc) is ValueError else "OpenFlux: " + type(exc).__name__)
    print(json.dumps(result))
