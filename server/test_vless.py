import json
import os
from pathlib import Path
import time
import subprocess
import tempfile
import unittest
from urllib.parse import urlparse, parse_qs

import vless


class XrayTests(unittest.TestCase):
    def test_bad_input(self):
        for mode, port, domain in [("tcp-reality", 443, "../x"), ("ws-tls", 0, "test.invalid"),
                                   ("tcp", 443, "test.invalid"), ("ws-tls", 443, "127.0.0.1")]:
            with self.assertRaises(ValueError):
                vless.validate(dict(mode=mode, domain=domain, port=port))

    @unittest.skipUnless(os.getenv("TEST_XRAY"), "requires local Docker and OpenSSL")
    def test_six_transports(self):
        with tempfile.TemporaryDirectory(dir=Path.cwd() / "target") as tmp:
            d = Path(tmp)
            domain = "test.invalid"
            subprocess.run([os.environ.get("OPENSSL", "openssl"), "req", "-x509", "-nodes", "-newkey",
                            "rsa:2048", "-keyout", str(d/"privkey.pem"), "-out", str(d/"fullchain.pem"),
                            "-days", "1", "-subj", "/CN=" + domain], check=True, stderr=subprocess.PIPE)
            for mode in sorted(vless.MODES):
                with self.subTest(mode=mode):
                    state = vless.generate(dict(mode=mode, port=443, domain=domain))
                    config = state["config"]
                    link = vless.link(state, "127.0.0.1")
                    url = urlparse(link)
                    inbound = config["inbounds"][0]
                    self.assertEqual(url.username, inbound["settings"]["clients"][0]["id"])
                    q = parse_qs(url.query)
                    self.assertEqual(q["type"][0] + "-" + q["security"][0], mode)
                    if mode.endswith("reality"):
                        self.assertNotIn(inbound["streamSettings"]["realitySettings"]["privateKey"], link)
                        self.assertEqual(len(q["pbk"][0]), 43)
                    (d/"config.json").write_text(json.dumps(config))
                    cmd = ["docker", "run", "--rm", "--network", "none", "--read-only",
                                    "--user", "0:0", "--cap-drop=ALL", "--security-opt=no-new-privileges",
                                    "-v", f"{d}:/etc/letsencrypt/live/{domain}:ro",
                                    "-v", f"{d}/config.json:/config.json:ro", vless.IMAGE,
                                    "run", "-config", "/config.json"]
                    subprocess.run(cmd + ["-test"], check=True)
                    cid = vless.run(*cmd[:2], "-d", *cmd[2:])
                    try:
                        time.sleep(1)
                        self.assertEqual(vless.run("docker", "inspect", "-f", "{{.State.Status}}", cid), "running")
                    finally:
                        subprocess.run(["docker", "stop", "-t", "2", cid], check=True)


if __name__ == "__main__":
    unittest.main()
