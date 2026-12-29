"""SSH-only adapter for AWG-Router 1.26. Session cookie returned only over SSH."""
import base64
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import ssl
import socket
from urllib.parse import urlsplit
import subprocess
import urllib.request
from urllib.parse import quote

ENV = Path("/opt/awg-router/.env")
REV = "2d46a6dc04c9820cbcc8c31fcee2d1a99f7bf2b9"
SHA = "587db99a2d1ac8b8774f4e8a567c641c6bc4c6c2936767ca862016e7b9a458f4"


def require(ok, code):
    if not ok:
        raise ValueError(code)


def install(container):
    require(not ENV.parent.exists(), "existing")
    names = subprocess.check_output(["docker", "ps", "--format", "{{.Names}}"],
                                    timeout=10, text=True).splitlines()
    require([n for n in names if n in ("amnezia-awg2", "amnezia-awg")] == [container], "target")
    url = f"https://raw.githubusercontent.com/r-slashslash/AWG-Router/{REV}/install.sh"
    with urllib.request.urlopen(url, timeout=30) as response:
        script = response.read(500000)
    require(hashlib.sha256(script).hexdigest() == SHA, "checksum")
    env = dict(PATH="/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin", HOME="/root",
               AWGR_MODE="container", AWGR_ACCESS="ssh", AWGR_BRANCH=REV,
               AWGR_SRC_URL="https://github.com/r-slashslash/AWG-Router/releases/download/v1.26.0/awg-router.tar.gz")
    result = subprocess.run(["bash", "-s"], input=script, env=env, cwd="/root",
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=840)
    require(result.returncode == 0 and ENV.exists(), "install")


def settings(lines):
    env = {}
    for line in lines:
        key, sep, value = line.partition("=")
        if sep and (key.startswith("PANEL_") or key in ("AWG_MODE", "TLS_MODE", "TLS_DOMAIN", "PUBLIC_HOST")):
            env[key] = value.strip().strip("'\"")
    return env


def command(*args):
    try:
        return subprocess.check_output(args, timeout=5, stderr=subprocess.DEVNULL, text=True).strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def discover():
    # Inspect only AWG-Router processes and container metadata, not arbitrary services.
    candidates = []
    detected = ENV.exists()
    ids = []
    for row in command("docker", "ps", "-a", "--format", "{{.ID}} {{.Names}} {{.Image}} {{.Label \"com.docker.compose.service\"}}").splitlines():
        ident, _, info = row.partition(" ")
        if re.search(r"awg[-_]?router", info, re.I) and re.fullmatch("[a-f0-9]+", ident):
            ids.append(ident)
            detected = True
    if ids:
        info = command("docker", "inspect", *ids)
        for obj in json.loads(info or "[]"):
            if not obj["State"]["Running"]:
                continue
            env = settings(obj["Config"]["Env"] or [])
            port = env.get("PANEL_PORT", "8080")
            bindings = obj["NetworkSettings"].get("Ports") or {}
            for bind in bindings.get(port + "/tcp") or []:
                if bind["HostIp"] in ("0.0.0.0", "127.0.0.1"):
                    env["PANEL_PORT"] = bind["HostPort"]
                    break
            env.setdefault("PANEL_PORT", port)
            candidates.append(env)
    units = command("systemctl", "list-units", "--type=service", "--all", "--plain", "--no-legend")
    for line in units.splitlines():
        unit = line.split()[0] if line.split() else ""
        if re.fullmatch(r"[a-zA-Z0-9_.@-]*awg[-_]?router[\w@.-]*\.service", unit, re.I):
            detected = True
            pid = command("systemctl", "show", unit, "-p", "MainPID", "--value")
            if pid.isdigit() and pid != "0":
                try:
                    env = settings(Path("/proc", pid, "environ").read_text().split("\0"))
                except OSError:
                    continue
                if "PANEL_PORT" in env and "AWG_MODE" in env:
                    candidates.append(env)
    if not candidates:
        # Fallback for a manually started panel or a renamed service.
        for proc in Path("/proc").glob("[0-9]*"):
            try:
                args = (proc / "cmdline").read_bytes().split(b"\0")
                if proc.stat().st_uid or args[1:3] != [b"-m", b"app.main"]:
                    continue
                env = settings((proc / "environ").read_text(errors="replace").split("\0"))
            except OSError:
                continue
            if "AWG_MODE" in env and "PANEL_PORT" in env:
                candidates.append(env)
    if not candidates:
        files = [ENV, Path("/etc/awg-router/.env"), Path("/etc/awg-router/awg-router.env"),
                 Path("/usr/local/awg-router/.env"), Path("/srv/awg-router/.env")]
        for root in ("/opt", "/srv", "/root"):
            files.extend(Path(root).glob("*/.env"))
        for path in dict.fromkeys(files):
            if not path.is_file() or path.is_symlink():
                continue
            stat = path.stat()
            if stat.st_uid or stat.st_mode & 0o022 or stat.st_size > 65536:
                continue
            contents = path.read_text(errors="replace")
            env = settings(contents.splitlines())
            if "PANEL_PORT" in env and "AWG_MODE" in env and ("AWGR_VERSION=" in contents or path == ENV or "awg-router" in path.parts):
                candidates.append(env)
    unique = {(x["PANEL_PORT"], x.get("PANEL_BASE_PATH", "")): x for x in candidates}
    require(len(unique) <= 1, "multiple")
    require(unique or not detected, "unavailable")
    return next(iter(unique.values()), None)


def endpoint(env, address):
    if address:
        url = urlsplit(address)
        require(url.hostname and not url.username and not url.password and not url.query and not url.fragment
                and (url.scheme == "https" or (url.scheme == "http" and url.hostname in ("localhost", "127.0.0.1"))), "url")
        return url.scheme == "https", url.hostname, url.port or (443 if url.scheme == "https" else 80), url.path.rstrip("/")
    tls = env.get("TLS_MODE", "off") != "off"
    name = env.get("TLS_DOMAIN") or env.get("PUBLIC_HOST") or "127.0.0.1"
    return tls, name if tls else "127.0.0.1", int(env["PANEL_PORT"]), env.get("PANEL_BASE_PATH", "").rstrip("/")


def connect(env, login=None):
    login = login if login is not None else {}
    address = login.get("url", "")
    tls, host, port, path = endpoint(env, address)
    require(0 < port <= 65535 and re.fullmatch(r"[A-Za-z0-9.:_-]+", host)
            and re.fullmatch(r"(/[A-Za-z0-9_.~%-]+)*", path) and ".." not in path, "url")
    # Keep requests on the SSH server, even for public panels. TLS still verifies the public name.
    identity = hashlib.sha256(json.dumps([tls, host, port, path]).encode()).hexdigest()
    require(not login.get("cookie") or login.get("identity") == identity, "auth")
    cookie = login.get("cookie", "")
    require(not cookie or re.fullmatch(r"awgr_session=[a-zA-Z0-9._=-]+", cookie), "auth")
    login.update(identity=identity, public=tls or env.get("PANEL_HOST", "127.0.0.1") not in ("127.0.0.1", "localhost"))

    def call(method, route, body=None):
        nonlocal cookie
        if tls:
            conn = http.client.HTTPSConnection(host, port, timeout=25, context=ssl.create_default_context())
            conn._create_connection = lambda addr, *a, **kw: socket.create_connection(("127.0.0.1", port), *a, **kw)
        else:
            conn = http.client.HTTPConnection("127.0.0.1", port, timeout=25)
        try:
            headers = {"Content-Type": "application/json"}
            if cookie:
                headers["Cookie"] = cookie
            conn.request(method, path + "/api/" + route, json.dumps(body) if body is not None else None, headers)
            reply = conn.getresponse()
            require(reply.status != 429, "limited")
            require(reply.status not in (401, 403), "wrong_code" if route == "login" and login.get("code") else "auth")
            require(200 <= reply.status < 300, "api")
            data = json.loads(reply.read(8_000_000))
            if route == "login":
                require(not data.get("need_code"), "need_code")
                cookie = reply.getheader("Set-Cookie", "").split(";")[0]
                require(cookie.startswith("awgr_session="), "auth")
                login["cookie"] = cookie
            return data
        finally:
            conn.close()

    if not cookie:
        password = login.get("password") or (env.get("PANEL_PASSWORD") if not address else None)
        require(password, "auth")
        call("POST", "login", {"password": password, "code": login.get("code", "")})
    return call


def revision(state):
    data = [state["routing"], [[u["id"], u["name"], u["fallback"], u.get("endpoint")] for u in state["upstreams"]]]
    data.append([[v["id"], v.get("name"), v.get("kind")] for v in state.get("lists", [])])
    data.append([[c["public_key"], c["policy"]] for c in state["clients"]])
    return hashlib.sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()


def client_id(client):
    return hashlib.sha256(client["public_key"].encode()).hexdigest()


def assign(req, call, state, paths):
    ids, path = req["devices"], req["path"]
    clients = {client_id(c): c for c in state["clients"]}
    require(ids and len(ids) == len(set(ids)) and set(ids) <= clients.keys(), "stale")
    require(path in paths + ["inherit"], "target")
    changes = []
    if "fallback" in req:
        exits = {"up:" + u["id"]: u for u in state["upstreams"]}
        fallback = req["fallback"]
        require(path in exits and fallback in paths, "target")
        seen = {path}
        node = fallback
        while node in exits:
            require(node not in seen, "cycle")
            seen.add(node)
            node = exits[node]["fallback"]
        uid = exits[path]["id"]
        require(re.fullmatch(r"[a-zA-Z0-9_-]+", uid), "target")
        changes.append(("upstreams/" + uid, {"fallback": exits[path]["fallback"]}, {"fallback": fallback}))
    for key in ids:
        c = clients[key]
        old = c["policy"]
        new = dict(old, outbound=path, rules_mode="custom")
        if old != new:
            changes.append(("clients/" + quote(c["public_key"], safe=""), old, new))
    # The panel has no multi-client transaction. Restore completed writes in reverse.
    done = []
    try:
        for route, old, new in changes:
            call("PUT", route, new)
            done.append((route, old))
    except Exception:
        for route, old in reversed(done):
            try:
                call("PUT", route, old)
            except Exception:
                continue
        raise ValueError("partial") from None


def destination(kind, value):
    import ipaddress
    require(isinstance(value, str) and 0 < len(value) <= 253, "address")
    if kind == "manual":
        try:
            return str(ipaddress.IPv4Network(value, strict=False))
        except ValueError:
            raise ValueError("address") from None
    require(kind == "domains" and "." in value and all(
        re.fullmatch(r"[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?", part)
        for part in value.split(".")) and not value.split(".")[-1].isdigit(), "address")
    return value.lower()


def list_title(item):
    if item.get("name"):
        return item["name"]
    if item.get("kind") == "country":
        return (item.get("source") or "?").upper()
    return item.get("id") or "?"


def shared_change(req, state, call, paths):
    routing = state["routing"]
    rules = routing["rules"]
    op, path = req["op"], req.get("path")
    require(not req.get("client"), "target")
    if op == "shared_default":
        require(path in paths, "target")
        routing["default"] = path
        if routing.get("balance", {}).get("on"):
            routing["balance"]["on"] = False
    else:
        new = op == "shared_add"
        if new:
            rule = {"enabled": True}
            rules.append(rule)
        else:
            index = next((i for i, r in enumerate(rules) if r["id"] == req.get("id")), None)
            require(index is not None, "stale")
            rule = rules[index]
        if op == "shared_move":
            step = req.get("step")
            require(type(step) is int and step in (-1, 1) and 0 <= index + step < len(rules), "target")
            rules[index], rules[index + step] = rules[index + step], rule
        elif op == "shared_toggle":
            rule["enabled"] = not rule.get("enabled", True)
        elif op == "shared_delete":
            rules.pop(index)
        elif op in ("shared_add", "shared_edit"):
            require(path in paths or (path is None and rule.get("balance")), "target")
            if path is not None:
                rule["outbound"] = path
                rule.pop("balance", None)
                rule.pop("balance_fb", None)
            if "lists" in req:
                keys = req["lists"]
                catalog = {item["id"]: item["kind"] for item in state["lists"]}
                require(isinstance(keys, list) and keys and all(key in catalog for key in keys), "stale")
                require(len({catalog[key] == "domains" for key in keys}) == 1, "address")
                rule["lists"] = list(dict.fromkeys(keys))
            else:
                kind = req.get("kind")
                if kind == "country":
                    source = req.get("source")
                    require(isinstance(source, str) and re.fullmatch("[a-zA-Z]{2}", source), "address")
                    source = source.lower()
                    require(source in state.get("country_codes", []) or source.upper() in state.get("country_codes", []), "address")
                else:
                    source = destination(kind, req.get("source"))
                name = "" if kind == "country" else source[:40]
                rule["lists"] = [call("POST", "lists", {"kind":kind,"name":name,"source":source})["id"]]
        else:
            raise ValueError("target")
    call("PUT", "routing", routing)


def rule_view(rule, lists):
    items = [lists.get(key, {}) for key in rule["lists"]]
    return dict(id=rule["id"], name=", ".join(map(list_title, items)),
                countries=[list_title(item) for item in items if item.get("kind") == "country" and not item.get("name")],
                path=rule["outbound"], enabled=rule.get("enabled", True),
                balance=["up:" + key for key in rule.get("balance") or []])


def device_rules(raw, device, call, paths, action=None, outbound=None, *, owner=False):
    client = next(c for c in raw["clients"] if client_id(c) == device)
    policy = dict(client["policy"])
    rules = [dict(r) for r in policy.get("rules") or []]
    marker = "22-pool:" + device
    if not owner and any(r.get("comment") != marker for r in rules):
        require(not action, "denied")
        return None
    names = {x["id"]: x["name"] for x in raw.get("lists", [])}
    if outbound:
        rules = [r for r in rules if r["outbound"] in paths]
        policy["outbound"] = outbound
    elif action:
        require(action.get("revision") == revision(raw), "stale")
        op = action.get("op")
        if op == "rule":
            require(action.get("path") in paths and len(rules) < 32, "denied")
            source = destination(action.get("kind"), action.get("source"))
            require(all(names.get(key) != source for r in rules for key in r["lists"]), "duplicate_rule")
            lid = call("POST", "lists", {"kind": action["kind"], "name": source, "source": source})["id"]
            rules.append(dict(lists=[lid], outbound=action["path"], comment=marker))
        else:
            rule = next((r for r in rules if r["id"] == action.get("id")), None)
            require(rule and op in ("toggle", "delete"), "denied")
            if op == "delete":
                rules.remove(rule)
            else:
                require(rule["outbound"] in paths, "denied")
                rule["enabled"] = not rule.get("enabled", True)
    else:
        lists = {item["id"]: item for item in raw.get("lists", [])}
        return [dict(rule_view(r, lists), external=r.get("comment") != marker)
                for r in rules if r["outbound"] in paths]
    policy.update(rules=rules, rules_mode="custom")
    if policy != client["policy"]:
        call("PUT", "clients/" + quote(client["public_key"], safe=""), policy)
    return True


def manage(req, call):
    def read():
        value = call("GET", "state")
        target = value.get("target") or {}
        same_peer = req.get("peer") and any(c["public_key"] == req["peer"] for c in value["clients"])
        require(target.get("container") == req["container"] or (target.get("kind") == "host" and same_peer), "target")
        return value

    state = read()
    op = req["op"]
    if op != "read":
        require(req.get("revision") == revision(state), "stale")
    paths = ["direct", "block"] + ["up:" + u["id"] for u in state["upstreams"]]
    client = next((c for c in state["clients"] if client_id(c) == req.get("client")), None)
    if req.get("client"):
        require(client is not None, "stale")
    result = {}
    if op == "assign":
        assign(req, call, state, paths)
    elif op == "probe_all":
        result["probes"] = {}
        for u in state["upstreams"]:
            try:
                info = call("POST", "probe", {"outbound": "up:" + u["id"]})
                result["probes"][u["id"]] = {k: info.get(k) for k in ("ok", "ip", "cc", "latency_ms", "via")}
            except (OSError, http.client.HTTPException):
                result["probes"][u["id"]] = {"ok": False}
    elif op == "client":
        require(client and req["path"] in paths + ["inherit"], "target")
        policy = dict(client["policy"], outbound=req["path"], rules_mode="custom")
        call("PUT", "clients/" + quote(client["public_key"], safe=""), policy)
    elif op == "add":
        call("POST", "upstreams", {"name": req["name"], "config": req["config"], "fallback": "block"})
    elif op in ("rule", "toggle", "delete"):
        # The owner's editor can only address the AWG peer of the open profile.
        own = next((c for c in state["clients"] if c["public_key"] == req.get("peer")), None)
        require(own and not req.get("client"), "target")
        device_rules(state, client_id(own), call, paths, req, owner=True)
    elif op.startswith("shared_"):
        shared_change(req, state, call, paths)
    elif op == "disable_shared":
        # Explicit one-time migration. Preserve list definitions and individual policies.
        routing = state["routing"]
        require(any(r.get("enabled", True) for r in routing["rules"]), "stale")
        for rule in routing["rules"]:
            rule["enabled"] = False
        call("PUT", "routing", routing)
    elif op in ("fallback", "edit_exit", "remove", "probe"):
        uid = req["id"]
        require("up:" + uid in paths and re.fullmatch(r"[a-zA-Z0-9_-]+", uid), "target")
        if op == "probe":
            info = call("POST", "probe", {"outbound": "up:" + uid})
            result["probe"] = {k: info.get(k) for k in ("ok", "ip", "cc", "latency_ms", "via")}
            result["probe"]["id"] = uid
        elif op in ("fallback", "edit_exit"):
            require(req["path"] in paths and req["path"] != "up:" + uid, "target")
            patch = {"fallback": req["path"]}
            if op == "edit_exit":
                name = req.get("name")
                require(isinstance(name, str) and 0 < len(name.strip()) <= 64, "target")
                patch["name"] = name.strip()
                if "config" in req:
                    config = req["config"]
                    require(isinstance(config, str) and 0 < len(config.strip()) <= 65536, "target")
                    patch["config"] = config.strip()
            call("PUT", "upstreams/" + uid, patch)
        else:
            call("DELETE", "upstreams/" + uid)
    elif op == "trace":
        trace = call("POST", "trace", {"ip": req["address"], "client": client["public_key"] if client else None})
        result["trace"] = {"address": req["address"], "effective": trace["effective"], "client": req.get("client", "")}
    else:
        require(op == "read", "api")
    if op != "read":
        state = read()
    own = next((c for c in state["clients"] if c["public_key"] == req.get("peer")), None)
    routing = state["routing"]
    # AWG-Router resolves failover to a tunnel number, not a policy ID.
    targets = {str(u["num"]): "up:" + u["id"] for u in state["upstreams"] if "num" in u}

    def resolved(value):
        return targets.get(str(value), value)

    for probe in result.get("probes", {}).values():
        probe["via"] = resolved(probe.get("via"))
    if "probe" in result:
        result["probe"]["via"] = resolved(result["probe"].get("via"))
    if "trace" in result:
        result["trace"]["effective"] = resolved(result["trace"]["effective"])
    lists = {item["id"]: item for item in state.get("lists", [])}
    result.update(installed=True, countries=state.get("country_codes", []), catalog=[dict(id=k, name=list_title(v), kind=v["kind"]) for k,v in lists.items()],
                  shared=[dict(rule_view(r, lists), lists=r["lists"]) for r in routing["rules"]], revision=revision(state), default=routing["default"],
                  clients=[dict(id=client_id(c), current=c["public_key"] == req.get("peer"),
                                inherits_rules=c["policy"].get("rules_mode") != "custom", name=c.get("name") or c.get("ip"),
                                ip=c.get("ip"), path=c["policy"]["outbound"], effective=resolved(c["effective"]))
                           for c in state["clients"]],
                  effective=resolved(state.get("global_effective")), balance=routing.get("balance", {}).get("on", False),
                  exits=[dict(id=u["id"], name=u["name"], endpoint=u.get("endpoint"), fallback=u["fallback"],
                              status=u["health"]["state"], participating=u.get("balance", False),
                              effective=resolved(u.get("effective"))) for u in state["upstreams"]],
                  legacy_rules=any(r.get("enabled", True) for r in routing["rules"]),
                  personal=device_rules(state, client_id(own), call, ["direct","block"] +
                                        ["up:" + u["id"] for u in state["upstreams"]], owner=True) if own else None)
    return result


def recipients(answer):
    # Link by SHA256(public_key), never by a mutable display name or recycled IP.
    saved = answer.get("pools", [])
    bound = {p["device"]: p for p in saved if p.get("device")}
    devices = []
    for c in answer["clients"]:
        key = c["id"]
        record = bound.get(key, dict(id="device:" + key, device=key, allowed=[]))
        devices.append(dict(record, name=c["name"], ip=c["ip"], path=c["path"],
                            current=c.get("current", False)))
    devices.sort(key=lambda device: not device["current"])
    return devices + [p for p in saved if not p.get("device")]


def main(req):
    require(os.geteuid() == 0, "root")
    login = req.get("login", {})
    address = login.get("url", "")
    env = {} if address else discover()
    if req["op"] == "install":
        require(not address and env is None, "existing")
        require(req["container"] in ("amnezia-awg2", "amnezia-awg"), "target")
        install(req["container"])
        req["op"] = "read"
        env = discover()
    if env is None:
        require(req["op"] == "read", "missing")
        return {"installed": False}
    call = connect(env, login)
    if req["op"] == "pool" or ("ROOT" in globals() and ROOT.exists()):
        with locked():
            answer = manage(dict(req, op="read") if req["op"] == "pool" else req, call)
            pools(req, call, answer, login)
    else:
        answer = manage(req, call)
    answer["pools"] = recipients(answer)
    answer["session"] = {key: login[key] for key in ("identity", "cookie", "public")}
    return answer


def run(payload):
    try:
        answer = main(json.loads(base64.b64decode(payload)))
    except ssl.SSLCertVerificationError:
        answer = {"error": "tls"}
    except Exception as exc:
        code = str(exc)
        answer = {"error": code if code in ("denied", "address", "duplicate_rule", "sync", "sudo", "duplicate", "root", "auth", "mode", "target", "stale", "existing",
                                            "partial", "cycle", "checksum", "install", "missing", "api", "limited", "url", "tls", "need_code", "wrong_code", "multiple") else "unavailable"}
    print(json.dumps(answer))
