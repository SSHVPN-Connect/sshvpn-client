import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch, Mock
import sys
import types

if os.name == "nt":
    with patch.dict(sys.modules, {"fcntl": types.ModuleType("fcntl")}):
        import services as svc
else:
    import services as svc


class ServiceTests(unittest.TestCase):
    def test_server_discovery_one_listing(self):
        names = "amnezia-awg2\tawg\nssh-tunnel-vless-443\txray"
        def inspection(name):
            return json.dumps([{"Name": "/" + name, "State": {"Running": True}, "Config": {}}])
        with patch.object(svc.shutil, "which", return_value="docker"), \
                patch.object(svc.vless, "owned_state", return_value={"token": "test"}), \
                patch.object(svc, "docker", side_effect=[names, inspection("amnezia-awg2"), inspection("ssh-tunnel-vless-443")]) as docker:
            found = svc.manage("discover", "server")
            self.assertEqual(found["awg"][0]["name"], "amnezia-awg2")
            self.assertEqual(found["vless"][0]["name"], "ssh-tunnel-vless-443")
            self.assertEqual([c.args[0] for c in docker.call_args_list], ["ps", "inspect", "inspect"])
        with patch.object(svc.shutil, "which", return_value=None):
            self.assertEqual(svc.manage("discover", "server"), {"awg": [], "vless": []})

    def test_device_names_preserve_existing_peers(self):
        names = ["Admin 22ssh (Windows 11)", "Admin 22SSH (Windows 11) (2)"]
        rows = [{"userData": {"clientName": name}} for name in names]
        self.assertEqual(svc.awg.device_name("Admin 22SSH (Windows 11)", rows), "Admin 22SSH (Windows 11) (3)")
        self.assertEqual(svc.awg.device_name("Admin 22SSH (macOS 15)", rows), "Admin 22SSH (macOS 15)")

    def test_discover_awg_no_changes(self):
        names = ["amnezia-awg2", "amnezia-awg", "office", "other"]
        lines = "\n".join(name + "\t" + ("amneziavpn/amneziawg-go" if name == "office" else "image") for name in names)
        objects = [json.dumps([{"Name": "/" + name, "State": {"Running": i != 1}}])
                   for i, name in enumerate(names[:3])]
        with patch.object(svc.shutil, "which", return_value="docker"), \
                patch.object(svc, "docker", side_effect=[lines, *objects]) as docker:
            rows = svc.manage("discover", "awg")["rows"]
            self.assertEqual([(r["running"], r["supported"]) for r in rows],
                             [(True, True), (False, True), (True, False)])
            self.assertEqual([c.args[0] for c in docker.call_args_list], ["ps", "inspect", "inspect", "inspect"])

    def test_existing_vless_requires_owner_and_running(self):
        with tempfile.TemporaryDirectory() as work, patch.object(svc.vless, "ROOT", Path(work)):
            folder = Path(work) / "443"
            folder.mkdir()
            state = {"token": "test", "args": {"port": 443}, "query": "type=tcp",
                     "config": {"inbounds": [{"settings": {"clients": [{"id": "test"}]}}]}}
            (folder / "state.json").write_text(json.dumps(state))
            name = "ssh-tunnel-vless-443"
            for token, running in [("test", True), ("other", True), ("test", False)]:
                obj = {"Name": "/" + name, "Config": {"Labels": {"ssh-tunnel.owner": token}},
                       "State": {"Running": running}}
                with patch.object(svc.vless, "run", return_value=json.dumps([obj])) as run:
                    args = {"existing": name, "host": "vpn.example.org"}
                    if token == "test" and running:
                        self.assertTrue(svc.vless.install(args).startswith("vless://test@vpn.example.org:443"))
                    else:
                        with self.assertRaises(ValueError):
                            svc.vless.install(args)
                    run.assert_called_once_with("docker", "inspect", "--type", "container", name)

    def test_external_awg_lifecycle(self):
        for name in (svc.awg.AWG, svc.awg.LEGACY):
            for action in ("start", "stop", "restart", "remove"):
                with self.subTest(name=name, action=action):
                    obj = {"Name": "/" + name, "Id": "foreign", "Config": {},
                           "State": {"Running": action != "start"}}
                    with patch.object(svc, "docker", side_effect=[name, json.dumps([obj]), ""]) as docker, \
                            patch.object(svc.shutil, "which", return_value="docker"):
                        self.assertTrue(svc.change("foreign", action))
                        expected = ("rm", "-f", "foreign") if action == "remove" else (action, "foreign")
                        self.assertEqual(docker.call_args.args, expected)
                        self.assertEqual(docker.call_count, 3)

    def test_external_awg_rejects_upgrade_stale_id_and_stopped_restart(self):
        for name in (svc.awg.AWG, svc.awg.LEGACY):
            obj = {"Name": "/" + name, "Id": "current", "Config": {}, "State": {"Running": False}}
            for target, verb in [("current", "update"), ("old", "remove"), ("current", "restart")]:
                with patch.object(svc, "docker", side_effect=[name, json.dumps([obj])]) as docker, \
                        patch.object(svc.shutil, "which", return_value="docker"):
                    with self.assertRaises(ValueError):
                        svc.change(target, verb)
                    self.assertEqual(docker.call_count, 2)

    def test_vless_owner_must_match(self):
        with tempfile.TemporaryDirectory() as work, patch.object(svc.vless, "ROOT", Path(work)), \
                patch.object(svc.shutil, "which", return_value="docker"):
            folder = Path(work)/"443"
            folder.mkdir()
            (folder/"state.json").write_text('{"token":"owner"}')
            name = "ssh-tunnel-vless-443"
            obj = {"Name": "/"+name, "Id": "test", "State": {"Running": False},
                   "Config": {"Labels": {"ssh-tunnel.owner": "other"}}}
            with patch.object(svc,"docker",side_effect=[name,json.dumps([obj])]):
                self.assertEqual(list(svc.containers()), [])
            obj["Config"]["Labels"]["ssh-tunnel.owner"] = "owner"
            with patch.object(svc,"docker",side_effect=[name,json.dumps([obj]),""]) as docker:
                svc.change("test", "remove")
                docker.assert_called_with("rm", "-f", "test")
                self.assertFalse((folder/"state.json").exists())

    def test_reject_unknown_targets(self):
        with patch.object(svc,"containers",return_value=[]):
            for target, verb in [("abc","remove"),("flux","uninstall"),("abc","shell")]:
                with self.assertRaises(ValueError):
                    svc.change(target,verb)

    def test_failed_upgrade_restores_previous_service(self):
        obj = {"Name": "/amnezia-awg2","Id":"old","State":{"Running":True},
               "Config":{"Image":"previous"}}
        with patch.object(svc,"docker") as docker, patch.object(svc,"create_replacement",side_effect=ValueError):
            with self.assertRaises(ValueError):
                svc.update(obj)
            self.assertEqual(docker.call_args_list[-2].args, ("rename","old","amnezia-awg2"))
            self.assertEqual(docker.call_args_list[-1].args, ("start","old"))

    def test_openflux_scope(self):
        with tempfile.TemporaryDirectory() as folder, patch.object(svc.openflux,"ROOT",Path(folder)), \
                patch.object(svc.openflux,"installer",return_value=b"fixture"), \
                patch.object(svc.subprocess,"run",return_value=Mock(stdout=b'{"ok":true}')) as run:
            svc.change("flux","remove")
            self.assertEqual(run.call_args.args[0][-2:],["remove","ssh-tunnel"])
            svc.change("flux","update")
            self.assertEqual(run.call_args.args[0][-1],"update")

