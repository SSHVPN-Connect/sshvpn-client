import base64
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zlib

import openflux as node


class Channel(unittest.TestCase):
    def test_lifecycle(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(node, "ROOT", Path(tmp)/"node"), patch.object(node,"service") as service, patch.object(node,"install") as install:
            self.assertEqual(node.manage("status","example.org"), {"state":"missing"})
            install.assert_not_called()
            service.assert_not_called()

            def create(document):
                node.ROOT.mkdir()
                (node.ROOT/"port").write_text("12345")
                (node.ROOT/"node.conf").write_text("Role = exit\n[Transport direct]\nType = direct\nPriority = 110\n")
                (node.ROOT/"encryption-key").write_text("a"*64)
            install.side_effect=create
            service.return_value.stdout="active"
            for _ in range(2):
                info=node.manage("install","example.org")
                self.assertEqual(info["state"],"active")
                self.assertIn("link",info)
            install.assert_called_once()
            link=node.manage("copy","example.org")["link"]
            self.assertTrue(link.startswith("openflux://v1/"))
            data=json.loads(zlib.decompress(base64.urlsafe_b64decode(link.split("/")[-1]+"==="),-15))
            self.assertEqual(data["transports"][0]["dial"],"example.org:12345")
            self.assertTrue(data["negotiate"])
            node.manage("disable","example.org")
            service.assert_any_call("disable","--now")
            node.manage("enable","example.org")
            service.assert_any_call("enable","--now")

    def test_reject_injection_and_wrong_digest(self):
        with patch.object(node.urllib.request,"urlopen") as download, patch.object(node.subprocess,"run") as run:
            with self.assertRaises(ValueError):
                node.install("https://docs.yandex.ru/edit/d/test\nport=10000")
            download.assert_not_called()
            download.return_value.__enter__.return_value.read.return_value=b"unexpected"
            with self.assertRaises(ValueError):
                node.install("")
            run.assert_not_called()
