"""Run ONLY in a disposable container with sshd, sudo and AWG-Router in DRY_RUN."""
import os
import subprocess
import tempfile
import threading
import time
import json
from pathlib import Path

assert Path("/.dockerenv").exists() and os.environ.get("POOL_TEST") == "1"
os.environ.update(DATA_DIR=tempfile.mkdtemp(), DRY_RUN="1", PANEL_PASSWORD="local-demo",
                  AWG_MODE="container", PANEL_HOST="127.0.0.1", PANEL_BASE_PATH="/test", TLS_MODE="off")
from app.panel import app, engine
from test_api import UPSTREAM

source = "\n".join(Path(__file__).with_name(k).read_text() for k in ("cascade.py","pools.py"))
ns = {}
exec(source, ns)
engine.start()
srv = app.serve("127.0.0.1", 0)
threading.Thread(target=srv.serve_forever, daemon=True).start()
try:
    login = dict(url=f"http://127.0.0.1:{srv.server_address[1]}/test", password="local-demo")
    call = ns["connect"]({},login)
    for _ in range(60):
        state = call("GET","state")
        if state.get("clients"):
            break
        time.sleep(.1)
    peer = state["clients"][0]["public_key"]
    for i in range(10):
        call("POST","upstreams",{"name":f"Exit {i}","config":UPSTREAM,"fallback":"block"})
    ids = [e["id"] for e in call("GET","state")["upstreams"]][-10:]
    assert len(set(ids)) == 10
    args = dict(op="pool",container="amnezia-awg2 (demo)",peer=peer,login=login,name="Test",allowed=ids[:5])
    read = dict(args, op="read")
    initial = ns["main"](read)
    assert len(initial["pools"]) == len(state["clients"]) >= 2
    assert all(p["device"] and p["ip"] for p in initial["pools"])
    assert initial["pools"][0]["current"] and sum(p["current"] for p in initial["pools"]) == 1
    other = ns["main"](dict(read,peer=state["clients"][1]["public_key"]))
    assert other["pools"][0]["device"] == initial["pools"][1]["device"]
    assert other["pools"][0]["current"] and sum(p["current"] for p in other["pools"]) == 1
    assert all("inherits_rules" in c for c in other["clients"])
    second = initial["pools"][1]
    attach = dict(args, id=second["id"], revision=initial["revision"])
    assigned = ns["main"](attach)
    saved_device = next(p for p in assigned["pools"] if p["device"] == second["device"])
    assert saved_device["managed_only"] and saved_device["allowed"] == ids[:5]
    assert len(assigned["pools"]) == len(initial["pools"])
    assert assigned["clients"][0]["path"] == initial["clients"][0]["path"]
    try:
        ns["main"](dict(attach, revision=assigned["revision"]))
    except ValueError as exc:
        assert str(exc) == "stale"
    else:
        raise AssertionError("duplicate binding")
    reset = ns["main"](dict(args, id=saved_device["id"], version=saved_device["version"],
                            allowed=[], revision=assigned["revision"]))
    reset_client = next(c for c in reset["clients"] if c["id"] == second["device"])
    assert reset_client["path"] == reset_client["effective"] == "direct", reset_client
    print("PASS existing devices, no duplicate peer, independent routes")
    def save(**params):
        answer=ns["main"](dict(args,**params))
        record=next(p for p in answer["pools"] if p["id"] == answer["selected_pool"])
        args.update(id=record["id"],version=record["version"])
        return record
    assert save()["device"] is None
    subprocess.run(["ssh-keygen","-A"],check=True)
    subprocess.run(["ssh-keygen","-q","-t","ed25519","-N","","-f","/tmp/testkey"],check=True)
    subprocess.run(["/usr/sbin/sshd","-o","ListenAddress=127.0.0.1","-E","/tmp/sshd.log"],check=True)
    key=" ".join(Path("/tmp/testkey.pub").read_text().split()[:2])
    assert save(pub=key,awg_key=peer,source=source)["device"]
    Path("/tmp/hosts").write_text("127.0.0.1 "+Path("/etc/ssh/ssh_host_ed25519_key.pub").read_text())
    def change(path):
        result=subprocess.run(["ssh","-i","/tmp/testkey","-o","UserKnownHostsFile=/tmp/hosts",
                               "-o","StrictHostKeyChecking=yes","stpool@127.0.0.1","route"],
                              input=json.dumps(path if isinstance(path,dict) else {"path":path})+"\n",text=True,capture_output=True,timeout=10)
        if result.returncode:
            raise RuntimeError(result.stderr+Path("/tmp/sshd.log").read_text())
        return json.loads(result.stdout)
    view=change(None)
    assert len(view["exits"]) == 5 and view["current"]==ids[0],view
    assert change(ids[5])=={"error":"denied"}
    assert change(ids[1])["current"]==ids[1]
    def rule(op="rule", **fields):
        return change(dict(op=op, revision=change(None)["revision"], **fields))
    for forbidden in ("direct", "block", "up:"+ids[5]):
        assert rule(path=forbidden,kind="domains",source="example.org")=={"error":"denied"}
    assert rule(path="up:"+ids[2],kind="domains",source="https://example.org")=={"error":"address"}
    def policies():
        return {c["public_key"]:c["policy"] for c in call("GET","state")["clients"]}
    before=policies()
    result=rule(path="up:"+ids[2],kind="domains",source="example.org",client=second["device"])
    assert result["personal"][0]["name"]=="example.org",result
    after=policies()
    assert after[peer]["rules_mode"]=="custom"
    assert all(after[k]==v for k,v in before.items() if k!=peer)
    rid=result["personal"][0]["id"]
    assert not rule("toggle",id=rid)["personal"][0]["enabled"]
    assert not rule("delete",id=rid)["personal"]
    assert rule(path="up:"+ids[2],kind="manual",source="192.0.2.0/24")["personal"]
    assert change(ids[3])["personal"]
    save(allowed=ids[5:])
    assert change(None)["personal"]==[]
    assert policies()[peer]["rules_mode"]=="custom" and not policies()[peer]["rules"]
    assert change(dict(op="rule",kind="domains",source="example.org",path="up:"+ids[1],
                       revision=change(None)["revision"]))=={"error":"denied"}
    print("PASS personal rules, denied exits, CIDR, removal and pool reduction")
    assert change(ids[1])=={"error":"denied"}
    assert change(ids[6])["current"]==ids[6]
    assert rule(path="up:"+ids[6],kind="domains",source="empty.example")["personal"]
    before = policies()
    save(allowed=[])
    empty = change(None)
    assert "shared" not in empty and "catalog" not in empty
    assert change(dict(op="shared_default",path="direct",revision=empty["revision"])) == {"error":"denied"}
    assert empty["direct"] and empty["current"] is None and not empty["personal"] and not empty["exits"], empty
    assert change(ids[6]) == {"error":"denied"}
    after = policies()
    assert after[peer]["outbound"] == "direct" and not after[peer]["rules"]
    assert all(after[k] == v for k,v in before.items() if k != peer)
    save(allowed=[ids[1]])
    assert change(None)["current"] == ids[1]
    print("PASS empty pool, direct route, isolated rules and reassign")
    print("PASS draft, restricted SSH, 5/10, reject, switch, revoke, extend")
finally:
    srv.shutdown()
    engine.shutdown()
