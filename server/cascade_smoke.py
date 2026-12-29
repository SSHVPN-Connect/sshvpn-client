"""Run in an isolated Linux container with upstream AWG-Router on PYTHONPATH."""
import os
from urllib.parse import quote
import threading
import time
import tempfile
import json
import ssl
import subprocess
import sys
from pathlib import Path
from unittest.mock import patch

os.environ.update(DATA_DIR=tempfile.mkdtemp(), DRY_RUN="1", PANEL_PASSWORD="local-demo",
                  AWG_MODE="container", PANEL_HOST="127.0.0.1", PANEL_BASE_PATH="/test", TLS_MODE="off")
from app import api
from app.panel import app, engine
from cascade import connect, manage, discover
from app import totp
from test_api import UPSTREAM

engine.start()
srv = app.serve("127.0.0.1", 0)
tls = os.getenv("SSL_CERT_FILE")
if tls:
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(tls, "/panel.key")
    srv.socket = ctx.wrap_socket(srv.socket, server_side=True)
    os.environ.update(TLS_MODE="letsencrypt", TLS_DOMAIN="panel.test", PANEL_HOST="0.0.0.0")
threading.Thread(target=srv.serve_forever, daemon=True).start()
try:
    os.environ["PANEL_PORT"] = str(srv.server_address[1])
    def reject(expected, **login):
        try:
            connect(os.environ, login)
        except ValueError as error:
            assert str(error) == expected, error
        else:
            raise AssertionError(expected)

    port = os.environ["PANEL_PORT"]
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, ".env")
        path.write_text(f"AWG_MODE=host\nPANEL_PORT={port}\n")
        with patch("cascade.ENV", path):
            assert discover()["PANEL_PORT"] == port
    with patch("cascade.command", side_effect=["abc123 renamed awg-router:latest", json.dumps([
        {"State":{"Running":True},"Config":{"Env":["PANEL_PORT=8080"]},
         "NetworkSettings":{"Ports":{"8080/tcp":[{"HostIp":"127.0.0.1","HostPort":port}]}}}
    ]), ""]):
        assert discover()["PANEL_PORT"] == port
    with tempfile.TemporaryDirectory() as d:
        pkg = Path(d, "app")
        pkg.mkdir()
        (pkg / "__init__.py").touch()
        (pkg / "main.py").write_text("import time; print('ready', flush=True); time.sleep(20)")
        with subprocess.Popen([sys.executable, "-m", "app.main"], cwd=d,
                              stdout=subprocess.PIPE) as proc:
            try:
                assert proc.stdout.readline().strip() == b"ready"
                assert discover()["PANEL_PORT"] == port
                with patch("cascade.command", side_effect=["awg-router.service loaded", str(proc.pid)]):
                    assert discover()["PANEL_PORT"] == port
            finally:
                proc.terminate()
    print("discovery OK")
    call = connect(os.environ)
    if tls:
        api.auth.set_password("custom-password")
        secret = totp.new_secret()
        totp.save({"secret":secret, "since":int(time.time()), "last_step":-1})
        url = f"https://panel.test:{port}/test/"
        reject("url", url="http://panel.test")
        reject("auth", url=url, password="invalid")
        login = dict(url=url, password="custom-password")
        reject("need_code", **login)
        reject("wrong_code", **login, code="invalid")
        login["code"] = totp.code_at(secret, int(time.time()) // totp.STEP)
        connect({}, login)("GET", "state")
        reject("wrong_code", **{k:login[k] for k in ("url","password","code")})
        call = connect({}, {k:login[k] for k in ("url","cookie","identity")})
        print("TLS, password, TOTP, replay rejection, session OK")
    for _ in range(50):
        if call("GET", "state").get("target"):
            break
        time.sleep(.1)
    data = {}
    def execute(op, **params):
        req = dict(op=op, container="amnezia-awg2 (demo)",revision=data.get("revision"),**params)
        data.update(manage(req, call))
        assert "PrivateKey" not in json.dumps(data)
        print(op, "OK")
    execute("read")
    execute("add",name="Test 1",config=UPSTREAM)
    uid=next(u["id"] for u in data["exits"] if u["name"]=="Test 1")
    peer=call("GET","state")["clients"][0]["public_key"]
    key=data["clients"][0]["id"]
    execute("client",client=key,path="up:"+uid)
    assert data["clients"][0]["path"]=="up:"+uid
    execute("edit_exit",id=uid,name="Changed",path="direct",config=UPSTREAM.replace("198.51.100.1:", "198.51.100.2:"))
    edited=next(u for u in data["exits"] if u["id"]==uid)
    assert edited["name"]=="Changed" and "198.51.100.2:" in edited["endpoint"]
    assert edited["fallback"]=="direct" and data["clients"][0]["path"]=="up:"+uid
    execute("edit_exit",id=uid,name="Test 1",path="block")
    assert "198.51.100.2:" in next(u for u in data["exits"] if u["id"]==uid)["endpoint"]
    execute("trace",client=key,address="192.0.2.1")
    execute("client",client=key,path="inherit")
    execute("probe_all")
    assert uid in data["probes"]
    group = [c["id"] for c in data["clients"][:2]]
    assert len(group) == 2
    writes = 0
    def fail_second_client(method, route, body=None):
        global writes
        if method == "PUT" and route.startswith("clients/"):
            writes += 1
            if writes == 2:
                raise OSError("test interrupted batch")
        return call(method, route, body)
    saved = data["revision"]
    try:
        manage(dict(op="assign", container="amnezia-awg2 (demo)",revision=saved,
                    devices=group,path="up:"+uid,fallback="direct"), fail_second_client)
        raise AssertionError("simulated failure not reported")
    except ValueError as error:
        assert str(error) == "partial", error
    execute("read")
    assert data["revision"] == saved and writes == 3
    print("rollback OK")
    execute("assign",devices=group,path="up:"+uid,fallback="direct")
    assert all(c["path"] == "up:"+uid for c in data["clients"][:2])
    assert next(u for u in data["exits"] if u["id"]==uid)["fallback"] == "direct"
    execute("assign",devices=group,path="inherit")
    execute("probe",id=uid)
    execute("fallback",id=uid,path="direct")
    execute("trace",address="192.0.2.1")
    legacy = call("GET","state")["routing"]
    lid=call("POST","lists",dict(kind="domains",source="old.example.org",name="Old"))["id"]
    legacy["rules"].append(dict(lists=[lid],outbound="block"))
    call("PUT","routing",legacy)
    execute("read",peer=peer)
    assert data["legacy_rules"] and not data["personal"]
    assert data["shared"][-1]["name"] == "Old" and data["shared"][-1]["enabled"]
    other = {c["public_key"]:c["policy"] for c in call("GET","state")["clients"] if c["public_key"]!=peer}
    execute("rule",peer=peer,kind="manual",source="192.0.2.0/24",path="direct")
    rid=data["personal"][-1]["id"]
    execute("toggle",peer=peer,id=rid)
    assert not data["personal"][-1]["enabled"]
    execute("disable_shared",peer=peer)
    assert not data["shared"][-1]["enabled"]
    assert not data["legacy_rules"] and data["personal"][-1]["id"]==rid
    execute("delete",peer=peer,id=rid)
    assert data["personal"]==[] and not data["clients"][0]["inherits_rules"]
    assert other=={c["public_key"]:c["policy"] for c in call("GET","state")["clients"] if c["public_key"]!=peer}
    execute("rule",peer=peer,kind="domains",source="example.org",path="block")
    assert data["personal"][0]["path"]=="block"
    def own_policy():
        return next(c["policy"] for c in call("GET","state")["clients"] if c["public_key"] == peer)
    policy = own_policy()
    local = policy["rules"][0]
    policy["rules"].insert(0, dict(lists=[lid, local["lists"][0]], outbound="direct",
                                   comment="Panel", enabled=False, rate_down=7))
    endpoint = "clients/" + quote(peer, safe="")
    call("PUT", endpoint, policy)
    try:
        execute("delete", peer=peer, id=local["id"])
    except ValueError as exc:
        assert str(exc) == "stale"
    else:
        raise AssertionError("stale rule edit accepted")
    execute("read", peer=peer)
    external, existing = data["personal"]
    assert external["external"] and not existing["external"] and not external["enabled"]
    assert external["name"] == "Old, example.org", external
    original = own_policy()["rules"][0]
    execute("toggle",peer=peer,id=external["id"])
    assert own_policy()["rules"][0] == dict(original,enabled=True)
    execute("rule",peer=peer,kind="domains",source="new.example.org",path="direct")
    assert own_policy()["rules"][0] == dict(original,enabled=True)
    execute("delete",peer=peer,id=external["id"])
    assert own_policy()["rules"][0] == local
    assert any(v["id"] == lid for v in call("GET","state")["lists"])
    print("PASS panel sync, mixed sources, stale revision, limits, shared lists")
    before_clients = call("GET","state")["clients"]
    before = [c["policy"] for c in before_clients]
    execute("shared_add", kind="domains",source="test.example.net",path="up:"+uid)
    added = data["shared"][-1]
    execute("shared_move",id=added["id"],step=-1)
    assert data["shared"][-2]["id"] == added["id"]
    execute("shared_toggle",id=added["id"])
    assert not data["shared"][-2]["enabled"]
    execute("shared_edit",id=added["id"],lists=[lid],path="block")
    assert data["shared"][-2]["name"]=="Old" and not data["shared"][-2]["enabled"]
    execute("shared_edit",id=added["id"],kind="manual",source="192.0.2.1/24",path="direct")
    assert data["shared"][-2]["name"]=="192.0.2.0/24"
    execute("shared_edit",id=added["id"],kind="country",source="RU",path="direct")
    assert data["shared"][-2]["name"]=="RU"
    execute("shared_default",path="up:"+uid)
    assert data["default"]=="up:"+uid
    execute("shared_default",path="direct")
    execute("shared_delete",id=added["id"])
    assert not any(rule["id"]==added["id"] for rule in data["shared"])
    assert before == [c["policy"] for c in call("GET","state")["clients"]]
    print("PASS shared rules CRUD, priority, default, client isolation")
    execute("remove",id=uid)
    assert not any(u["id"]==uid for u in data["exits"])
finally:
    srv.shutdown()
    engine.shutdown()
