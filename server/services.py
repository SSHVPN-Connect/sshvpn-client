"""Inventory and manage only the selected server's SSH Tunnel services."""
import base64
import contextlib
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import time
from pathlib import Path

import awg
import openflux
import vless


def docker(*args):
    return subprocess.run(["docker", *args], check=True, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, timeout=180, text=True).stdout.strip()


def containers():
    if not shutil.which("docker"):
        return
    for name in docker("ps", "-a", "--format", "{{.Names}}").splitlines():
        match = re.fullmatch(r"ssh-tunnel-vless-([1-9][0-9]{0,4})", name)
        if name not in (awg.AWG, awg.LEGACY) and not match:
            continue
        obj = json.loads(docker("inspect", "--type", "container", name))[0]
        if obj["Name"] != "/" + name:
            raise ValueError("Container changed")
        config = obj["Config"]
        if match:
            port = match[1]
            path = vless.ROOT / port / "state.json"
            if not path.is_file() or path.is_symlink() or path.parent.is_symlink():
                continue
            token = json.loads(path.read_text())["token"]
            if not token or (config.get("Labels") or {}).get("ssh-tunnel.owner") != token:
                continue
            label = "VLESS · TCP " + port
            managed = True
        else:
            label = "AWG" if name == awg.AWG else "AWG · Legacy"
            managed = (name == awg.AWG and config.get("Cmd") == ["-c", awg.START]
                       and config.get("Entrypoint") == ["/bin/sh"] and not obj["Mounts"])
        yield dict(id=obj["Id"], label=label, running=obj["State"]["Running"],
                   managed=managed), obj


def inventory():
    rows = [r for r, _ in containers()]
    if openflux.ROOT.is_dir():
        state = openflux.service("is-active").stdout.strip()
        rows.append(dict(id="flux", label="OpenFlux", running=state == "active", managed=True))
    return rows


def flux_action(action):
    if not openflux.ROOT.is_dir():
        raise ValueError("OpenFlux missing")
    if action in ("start", "stop"):
        verb = "enable" if action == "start" else "disable"
        openflux.service(verb, "--now").check_returncode()
        return True
    args = ["remove", openflux.CHANNEL] if action == "remove" else ["update"]
    output = subprocess.run(["sh", "-s", "--", *args], input=openflux.installer(),
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=300, check=True)
    reply = json.loads(output.stdout)
    if not reply.get("ok") or reply.get("skipped"):
        raise ValueError("OpenFlux operation failed")
    return reply.get("updated", True)


def create_replacement(obj, name, image):
    if name == awg.AWG:
        env = dict(item.split("=", 1) for item in obj["Config"]["Env"])
        port = str(int(env["PORT"]))
        return docker("create", "--name", name, "--restart", "unless-stopped",
                      "--cap-add", "NET_ADMIN", "--device", "/dev/net/tun",
                      "--sysctl", "net.ipv4.ip_forward=1", "-p", port + ":" + port + "/udp",
                      "-e", "PORT=" + port, "--entrypoint", "/bin/sh", image, "-c", awg.START)
    port = name.rsplit("-", 1)[1]
    folder = vless.ROOT / port
    state = json.loads((folder / "state.json").read_text())
    args = state["args"]
    vless.validate(args)
    if str(args["port"]) != port or (folder / "config.json").is_symlink():
        raise ValueError("Inconsistent VLESS state")
    mounts = ["--mount", f"type=bind,src={folder}/config.json,dst=/config.json,readonly"]
    if args["mode"].endswith("-tls"):
        for sub in ("live", "archive"):
            path = Path("/etc/letsencrypt") / sub / args["domain"]
            if path.is_dir():
                mounts.extend(["--mount", f"type=bind,src={path},dst={path},readonly"])
    flags = ["--user", "0:0", "--cap-drop=ALL", "--security-opt=no-new-privileges",
             "--read-only", *mounts, image, "run", "-config", "/config.json"]
    docker("run", "--rm", "--network", "none", *flags, "-test")
    return docker("create", "--name", name, "--restart", "unless-stopped",
                  "--label", "ssh-tunnel.owner=" + state["token"], "-p", port + ":8443/tcp", *flags)


def update(obj):
    name = obj["Name"][1:]
    old = obj["Id"]
    image = awg.IMAGE if name == awg.AWG else vless.IMAGE
    if obj["Config"]["Image"] == image:
        return False
    try:
        docker("image", "inspect", "-f", "{{.Id}}", image)
    except subprocess.CalledProcessError:
        docker("pull", image)
    backup = name + "-previous-" + secrets.token_hex(6)
    running = obj["State"]["Running"]
    docker("rename", old, backup)
    new = None
    try:
        if running:
            docker("stop", old)
        new = create_replacement(obj, name, image)
        if name == awg.AWG:
            # Keep the archive inside Docker; never extract peer keys on the host.
            archive = subprocess.run(["docker", "cp", old + ":/opt/amnezia", "-"],
                                     check=True, stdout=subprocess.PIPE, timeout=60).stdout
            subprocess.run(["docker", "cp", "-", new + ":/opt/"],
                           input=archive, check=True, timeout=60)
        docker("start", new)
        time.sleep(2)
        if docker("inspect", "-f", "{{.State.Status}}", new) != "running":
            raise ValueError("New container failed to start")
        if name == awg.AWG:
            docker("exec", new, "awg", "show", "awg0", "public-key")
        if not running:
            docker("stop", new)
    except Exception:
        if new:
            docker("rm", "-f", new)
        docker("rename", old, name)
        if running:
            docker("start", old)
        raise
    docker("rm", old)
    return True


def change(target, action):
    if action not in ("start", "stop", "restart", "update", "remove"):
        raise ValueError("Unknown operation")
    if target == "flux" and action != "restart":
        return flux_action(action)
    for row, obj in containers():
        if target != row["id"]:
            continue
        # External Amnezia containers keep their original image, mounts and entrypoint.
        if not row["managed"]:
            if obj["Name"] not in ("/" + awg.AWG, "/" + awg.LEGACY) or action == "update":
                raise ValueError("Unsupported external service operation")
        if action == "restart" and (row["managed"] or not row["running"]):
            raise ValueError("Restart requires a running external AWG container")
        if action == "update":
            return update(obj)
        if action == "remove":
            docker("rm", "-f", target)
            if row["label"].startswith("VLESS"):
                folder = vless.ROOT / obj["Name"].rsplit("-", 1)[1]
                for filename in ("config.json", "state.json"):
                    (folder / filename).unlink(missing_ok=True)
        else:
            docker(action, target)
        return True
    raise ValueError("Unknown or unmanaged container")


def discover(target, listing=None):
    """Read-only preflight. Unknown containers are never offered for management."""
    if target not in ("awg", "vless"):
        raise ValueError("Invalid protocol")
    rows = []
    if listing is None:
        if not shutil.which("docker"):
            return []
        listing = docker("ps", "-a", "--format", "{{.Names}}\t{{.Image}}")
    for line in listing.splitlines():
        name, image = line.split("\t", 1)
        if target == "awg":
            supported = name in (awg.AWG, awg.LEGACY)
            if not supported and not re.search(r"amneziawg|(?:^|[-_/])awg\d*(?:$|[-_/:])",
                                               name + "/" + image, re.I):
                continue
        else:
            match = re.fullmatch(r"ssh-tunnel-vless-([1-9][0-9]{0,4})", name)
            if not match and not re.search("xray|vless", name + "/" + image, re.I):
                continue
            supported = False
        obj = json.loads(docker("inspect", "--type", "container", name))[0]
        if obj["Name"] != "/" + name:
            raise ValueError("Container changed")
        if target == "vless" and match:
            supported = vless.owned_state(match[1], obj) is not None
        rows.append(dict(name=name, running=obj["State"]["Running"], supported=supported))
    return rows


def manage(action, target):
    if action == "discover" and target == "server":
        listing = docker("ps", "-a", "--format", "{{.Names}}\t{{.Image}}") if shutil.which("docker") else ""
        return {kind: discover(kind, listing) for kind in ("awg", "vless")}
    if action == "discover":
        return dict(rows=discover(target))
    import fcntl
    with contextlib.ExitStack() as stack:
        if target and target != "flux":
            locks = [Path("/run/ssh-tunnel-awg.lock")]
            if vless.ROOT.is_dir():
                locks.append(vless.ROOT / "lock")
            for path in locks:
                fcntl.flock(stack.enter_context(path.open("a")), fcntl.LOCK_EX)
        changed = action != "list" and change(target, action)
        return dict(rows=inventory(), changed=changed)


if __name__ == "__main__":
    try:
        if os.geteuid():
            raise ValueError("root required")
        print(json.dumps(manage(**json.loads(base64.b64decode("REQUEST_B64")))))
    except Exception as error:
        # Never pass Docker inspection data or command arguments to the client.
        print(json.dumps({"error": type(error).__name__}))

