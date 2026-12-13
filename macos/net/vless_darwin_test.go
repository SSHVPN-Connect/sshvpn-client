package main

import (
	"bytes"
	"encoding/json"
	"net/netip"
	"os"
	"os/exec"
	"testing"
)

func TestVLESSConfig(t *testing.T) {
	for _, split := range []bool{false, true} {
		r := request{Mode: "vless", Split: split, Outbound: map[string]any{
			"type": "vless", "tag": "proxy", "server": "node.example.org", "server_port": 443,
			"uuid": "11111111-2222-3333-4444-555555555555", "tls": map[string]any{"enabled": true, "server_name": "node.example.org"},
		}}
		if split {
			r.Routes = []string{"10.0.0.0/8"}
		}
		cfg := vlessConfig(&r, netip.MustParseAddr("192.0.2.9"), "en0")
		data, err := json.Marshal(cfg)
		if err != nil {
			t.Fatal(err)
		}
		if r.Outbound["bind_interface"] != "en0" || r.Outbound["server"] != "192.0.2.9" || !bytes.Contains(data, []byte(`"server_name":"node.example.org"`)) {
			t.Fatal("transport changed")
		}
		if split == bytes.Contains(data, []byte("fakeip")) {
			t.Fatal("DNS mode")
		}
		if path := os.Getenv("SSH_TUNNEL_TEST_SING_BOX"); path != "" {
			cmd := exec.Command(path, "check", "-c", "stdin")
			cmd.Stdin = bytes.NewReader(data)
			if out, e := cmd.CombinedOutput(); e != nil {
				t.Fatalf("invalid sing-box config: %s", out)
			}
		}
	}
}

func TestXrayBridge(t *testing.T) {
	b := &localBridge{Port: 32123, Password: "0123456789abcdef0123456789abcdef0123456789abcdef", Targets: []netip.Addr{netip.MustParseAddr("192.0.2.9"), netip.MustParseAddr("192.0.2.10")}}
	if !b.valid() {
		t.Fatal("valid bridge rejected")
	}
	r := &request{Mode: "vless", Bridge: b}
	data, _ := json.Marshal(vlessConfig(r, b.Targets[0], "en0"))
	if !bytes.Contains(data, []byte("192.0.2.10/32")) || r.Outbound["server"] != "127.0.0.1" || r.Outbound["bind_interface"] != nil {
		t.Fatal("bridge routing")
	}
	if path := os.Getenv("SSH_TUNNEL_TEST_SING_BOX"); path != "" {
		cmd := exec.Command(path, "check", "-c", "stdin")
		cmd.Stdin = bytes.NewReader(data)
		if out, e := cmd.CombinedOutput(); e != nil {
			t.Fatalf("invalid bridge config: %s", out)
		}
	}
	b.Targets[0] = netip.MustParseAddr("127.0.0.1")
	if b.valid() {
		t.Fatal("unsafe target")
	}
}
