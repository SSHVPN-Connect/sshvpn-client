# Appended to cascade.py by the client. No panel credentials leave the entry server.
import fcntl
import secrets
import sys
import tempfile
from contextlib import contextmanager

ROOT = Path("/var/lib/ssh-tunnel-pools")
HOME = ROOT / "home"
USER = "stpool"


def atomic(path, data, mode=0o600):
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as out:
        os.fchmod(out.fileno(), mode)
        out.write(data.encode())
    os.replace(out.name, path)


@contextmanager
def locked():
    ROOT.mkdir(mode=0o755, exist_ok=True)
    require(ROOT.stat().st_uid == 0 and not ROOT.stat().st_mode & 0o022, "root")
    with (ROOT / "lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield


def provision(source, ident, pub):
    import pwd
    require(re.fullmatch(r"ssh-ed25519 [A-Za-z0-9+/]{68}", pub), "target")
    require(re.fullmatch("[0-9a-f]{32}", ident), "target")
    require(Path("/usr/bin/sudo").exists() and Path("/etc/sudoers.d").is_dir(), "sudo")
    host = " ".join(Path("/etc/ssh/ssh_host_ed25519_key.pub").read_text().split()[:2])
    HOME.mkdir(exist_ok=True)
    keys = HOME / ".ssh"
    keys.mkdir(exist_ok=True)
    try:
        account = pwd.getpwnam(USER)
    except KeyError:
        subprocess.run(["useradd", "-r", "-M", "-d", str(HOME), "-s", "/bin/sh",
                        "-p", "*", USER], check=True)
        account = pwd.getpwnam(USER)
    require(account.pw_dir == str(HOME) and account.pw_uid != 0, "target")
    for path in (HOME, keys):
        require(path.stat().st_uid == 0 and not path.stat().st_mode & 0o022, "root")
    script = ROOT / "guest.py"
    atomic(script, source + "\nguest_main()\n")
    cmd = f"{sys.executable} -I -B {script} {ident}"
    rule = ROOT / "sudo-check"
    atomic(rule, f"{USER} ALL=(root) NOPASSWD: {cmd}\n", 0o440)
    subprocess.run(["visudo", "-cf", str(rule)], stdout=subprocess.DEVNULL, check=True)
    atomic(Path("/etc/sudoers.d/stpool-" + ident), rule.read_text(), 0o440)
    auth = keys / "authorized_keys"
    lines = auth.read_text().splitlines() if auth.exists() else []
    lines = [line for line in lines if f' {ident}"' not in line]
    lines.append(f'restrict,command="/usr/bin/sudo -n {cmd}" {pub}')
    atomic(auth, "\n".join(lines) + "\n", 0o644)
    return host


def personal(data, call, state, allowed, action=None, outbound=None):
    raw = call("GET", "state")
    require(revision(raw) == state["revision"], "stale")
    return device_rules(raw, data["device"], call, {"up:" + k for k in allowed}, action, outbound)


def guest_device(state, device):
    current = next((c for c in state["clients"] if c["id"] == device), None)
    require(current, "stale")
    return current


def guest(data, call, payload):
    target, device = data["target"], data["device"]
    state = manage(dict(target, op="read"), call)
    current = guest_device(state, device)
    allowed = [dict(id=e["id"], name=e["name"], status=e["status"])
               for e in state["exits"] if e["id"] in data["allowed"]]
    ids = {e["id"] for e in allowed}
    editing = "op" in payload
    path = payload.get("path")
    if editing:
        personal(data, call, state, ids, payload)
        state = manage(dict(target, op="read"), call)
    elif path is not None:
        require(isinstance(path, str) and path in ids, "denied")
        state = manage(dict(target, op="client", revision=state["revision"],
                            client=device, path="up:" + path), call)
    if editing or path is not None:
        current = guest_device(state, device)

    selected = next((key for key in ids if "up:" + key == current["path"]), None)
    return dict(guest=True, direct=current["effective"] == "direct", exits=allowed, revision=state["revision"],
                legacy_rules=state["legacy_rules"] and current["inherits_rules"],
                personal=personal(data, call, state, ids),
                changed=editing, current=selected)


def guest_main():
    try:
        ident = sys.argv[1]
        require(re.fullmatch("[0-9a-f]{32}", ident), "target")
        payload = json.loads(sys.stdin.buffer.readline(4096))
        with locked():
            data = json.loads((ROOT / (ident + ".json")).read_text())
            login = json.loads((ROOT / data["scope"]).read_text())
            env = {} if login.get("url") else discover()
            try:
                result = guest(data, connect(env, login), payload)
            except ValueError as exc:
                if str(exc) != "auth" or not env:
                    raise
                result = guest(data, connect(env), payload)
    except Exception as exc:
        result = {"error": str(exc) if str(exc) in ("denied", "stale", "address", "duplicate_rule") else "pool_unavailable"}
    print(json.dumps(result))


def pools(req, call, answer, login):
    scope = hashlib.sha256((login["identity"] + ":" + req["container"]).encode()).hexdigest() + ".session"
    records = {p.stem: json.loads(p.read_text()) for p in ROOT.glob("*.json")}
    records = {k: v for k, v in records.items() if v["scope"] == scope}
    if records and req.get("guest_source") and (ROOT / "guest.py").exists():
        script = req["guest_source"] + "\nguest_main()\n"
        if (ROOT / "guest.py").read_text() != script:
            atomic(ROOT / "guest.py", script)
    if records or req["op"] == "pool":
        atomic(ROOT / scope, json.dumps({k: login.get(k, "") for k in ("url", "identity", "cookie")}))
    if req["op"] == "pool":
        requested = req.get("id") or ""
        existing = requested.startswith("device:")
        device = requested[7:] if existing else None
        if existing:
            require(req.get("revision") == answer["revision"] and "pub" not in req, "stale")
            require(any(c["id"] == device for c in answer["clients"]), "stale")
            require(not any(v.get("device") == device for v in records.values()), "stale")
        ident = secrets.token_hex(16) if existing or not requested else requested
        old = records.get(ident, {})
        require(existing or not requested or old, "stale")
        require(req.get("version") == old.get("version"), "stale")
        allowed = list(dict.fromkeys(req["allowed"]))
        require(set(allowed) <= {e["id"] for e in answer["exits"]}, "stale")
        device = device or old.get("device")
        if device:
            name = next((c["name"] for c in answer["clients"] if c["id"] == device), None)
            require(name, "stale")
        else:
            name = req["name"].strip()
            require(name and len(name) <= 64 and name.isprintable(), "target")
            if "pub" not in req:
                require(not any(c["name"].casefold() == name.casefold() for c in answer["clients"])
                        and not any(k != ident and not v.get("device") and v["name"].casefold() == name.casefold()
                                    for k, v in records.items()), "duplicate")
        data = dict(old, scope=scope, name=name, allowed=allowed, version=secrets.token_hex(12),
                    target={k: req[k] for k in ("container", "peer")})
        if existing:
            data.update(device=device, managed_only=True)
        if "pub" in req:
            require(old and not old.get("device"), "stale")
            require(any(c["id"] == hashlib.sha256(req["awg_key"].encode()).hexdigest() for c in answer["clients"]), "sync")
            require(not any(v.get("device") == hashlib.sha256(req["awg_key"].encode()).hexdigest() for v in records.values()), "stale")
            answer["host_key"] = provision(req["source"], ident, req["pub"])
            data["device"] = hashlib.sha256(req["awg_key"].encode()).hexdigest()
        if data.get("device"):
            current = next((c for c in answer["clients"] if c["id"] == data["device"]), None)
            require(current, "sync")
            paths = ["up:" + key for key in allowed]
            outbound = "direct"
            if paths:
                outbound = current["path"] if current["path"] in paths else paths[0]
            if personal(data, call, answer, allowed, outbound=outbound):
                answer.update(manage(dict(data["target"], op="read"), call))
            elif current["path"] != outbound:
                answer.update(manage(dict(data["target"], op="client", revision=answer["revision"],
                                          client=data["device"], path=outbound), call))
        atomic(ROOT / (ident + ".json"), json.dumps(data))
        records[ident] = data
        answer["selected_pool"] = ident
    answer["pools"] = [dict(id=k, name=v["name"], allowed=v["allowed"], version=v["version"],
                            device=v.get("device"), managed_only=v.get("managed_only", False)) for k, v in sorted(records.items(), key=lambda pair: pair[1]["name"])]
