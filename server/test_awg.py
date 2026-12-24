import json
import os
import sys
import types
import unittest
from unittest.mock import patch

if os.name == "nt":
    with patch.dict(sys.modules, {"fcntl": types.ModuleType("fcntl")}):
        import awg
else:
    import awg


class ExistingDeviceTests(unittest.TestCase):
    def setUp(self):
        self.old = "A" * 43 + "="
        self.new = "B" * 43 + "="
        self.path = awg.ROOT + "awg0.conf"
        self.files = {
            self.path: ("[Interface]\nAddress = 10.0.0.1/24\nListenPort = 1234\n"
                        f"[Peer]\nPublicKey = {self.old}\nAllowedIPs = 10.0.0.2/32\n"),
            awg.TABLE: json.dumps({self.old: {"clientName": "Home"}}),
        }
        self.writes = []
        self.generated = 0
        self.enterContext(patch.object(awg.shutil, "which", return_value="docker"))
        self.enterContext(patch.object(awg, "run", side_effect=self.docker))

    def docker(self, *args, data=None):
        if args[1] == "ps":
            return awg.AWG
        if args[1] == "port":
            return ""
        self.assertEqual(args[:4], ("docker", "exec", "-i", awg.AWG))
        cmd = args[4:]
        if cmd[0] == "cat":
            return self.files.get(cmd[1], "test-key")
        if cmd[0] == "sh":
            if data is None:
                return self.files[cmd[-1]]
            self.writes.append(cmd[-1])
            self.files[cmd[-1]] = data
            return ""
        if cmd == ("awg", "genkey"):
            self.generated += 1
            return "test-private"
        if cmd == ("awg", "pubkey"):
            return self.new
        if cmd[:2] in (("awg-quick", "strip"), ("awg", "syncconf")):
            return ""
        self.fail(cmd)

    def test_discover_then_confirm(self):
        result = awg.manage(dict(action="setup", name="home", device="Mac"))
        self.assertEqual(result["peers"], [dict(id=self.old, name="Home", ip="10.0.0.2/32")])
        self.assertEqual(self.writes, [])
        self.assertEqual(self.generated, 0)
        self.assertNotIn("config", result)
        name = result["suggested_name"]
        self.assertEqual(name, "home · Mac")
        prepared = awg.manage(dict(action="create", name=name, container=result["container"]))
        self.assertEqual(self.writes, [])
        registered = awg.manage(dict(action="register", name=name, id=prepared["key"],
                                     revision=prepared["revision"], container=result["container"]))
        self.assertEqual(registered["peers"], result["peers"] + [
            dict(id=self.new, name=name, ip="10.0.0.3/32")])
        again = awg.manage(dict(action="setup", name="Home", device="Mac"))
        self.assertEqual(again["suggested_name"], "Home · Mac 2")
        self.assertEqual(self.generated, 1)

    def test_ordinary_create_keeps_duplicate_guard(self):
        with self.assertRaisesRegex(ValueError, "Duplicate profile name"):
            awg.manage(dict(action="create", name="HOME"))
        self.assertEqual(self.writes, [])

    def test_long_name(self):
        self.files[awg.TABLE] = json.dumps({self.old: {"clientName": "Я" * 64}})
        result = awg.manage(dict(action="setup", name="Я" * 64, device="Mac"))
        self.assertEqual(len(result["suggested_name"]), 64)
        self.assertTrue(result["suggested_name"].endswith(" · Mac"))

    def test_unoccupied_setup_still_prepares_config(self):
        result = awg.manage(dict(action="setup", name="Other", device="Mac"))
        self.assertIn("10.0.0.3/32", result["config"])
        self.assertNotIn("suggested_name", result)
        self.assertEqual(self.writes, [])
