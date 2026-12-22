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

