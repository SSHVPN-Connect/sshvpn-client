package main

import (
	"encoding/base64"
	"net/netip"
	"strings"
	"testing"
)

func TestProfile(t *testing.T) {
	key := base64.StdEncoding.EncodeToString([]byte(strings.Repeat("x", 32)))
	cfg := "[Interface]\nPrivateKey=" + key + "\nAddress=10.10.1.3/32\nJc=4\n[Peer]\nPublicKey=" + key + "\nEndpoint=example.org:51820\nAllowedIPs=10.0.0.0/8, ::/0\n"
	p, e := parse(cfg)
	if e != nil || p.endpoint != "example.org:51820" || !strings.Contains(p.settings, "jc=4\n") {
		t.Fatal(e)
	}
	for _, tail := range []string{"PreUp=echo hi", "[Peer]", "AllowedIPs=garbage", "Endpoint=host:0", "PostDown=whoami"} {
		if _, e := parse(cfg + tail); e == nil {
			t.Fatal(tail)
		}
	}
	if _, e := networks(&request{Routes: []string{"192.0.2.0/24"}, Split: true}, p.allowed); e == nil {
		t.Fatal("route escaped AllowedIPs")
	}
	if routes, e := networks(&request{Routes: []string{"10.1.0.0/16"}, Split: true}, p.allowed); e != nil || len(routes) != 1 {
		t.Fatal("split")
	}
	if routes, e := networks(&request{Routes: []string{"0.0.0.0/1"}}, p.allowed); e != nil || len(routes) != 1 || routes[0] != netip.MustParsePrefix("10.0.0.0/8") {
		t.Fatal("exclusions")
	}
}

func TestAWG3(t *testing.T) {
	key := base64.StdEncoding.EncodeToString([]byte(strings.Repeat("x", 32)))
	cfg := "[Interface]\nPrivateKey=" + key + "\nAddress=10.0.0.1/32\nHeaderProtectionKey=" + key + `
ContentPaddingAddition=1-20
RekeyAfterTime=90-120
RekeyTimeout=3-5
RejectAfterTime=180
KeepaliveTimeout=10
MaxHandshakeAttempts=15-20
RandomTrailers=on
DisableCookies=off
[Peer]
PublicKey=` + key + `
AllowedIPs=0.0.0.0/0, ::/0
Endpoint=example.org:51820
PersistentKeepalive=20-30
`
	p, err := parse(cfg)
	if err != nil {
		t.Fatal(err)
	}
	iface, peer, ok := strings.Cut(p.settings, "public_key=")
	if !ok || !strings.Contains(peer, "persistent_keepalive_interval=20-30\n") {
		t.Fatal("missing peer options")
	}
	for _, setting := range []string{"header_protection_key=" + strings.Repeat("78", 32), "content_padding_addition=1-20", "rekey_after_time=90-120", "rekey_timeout=3-5", "reject_after_time=180", "keepalive_timeout=10", "max_handshake_attempts=15-20", "random_trailers=true", "disable_cookies=false"} {
		if !strings.Contains(iface, setting+"\n") {
			t.Error(setting)
		}
	}
	for _, bad := range []string{strings.Replace(cfg, "1-20", "20-1", 1), strings.Replace(cfg, "=on", "=maybe", 1), strings.Replace(cfg, "HeaderProtectionKey=", "HeaderProtectionKey=!", 1), strings.Replace(cfg, "RekeyTimeout=3-5", "", 1) + "RekeyTimeout=3-5\n", strings.Replace(cfg, "[Peer]", "UnknownOption=1\n[Peer]", 1)} {
		if _, err := parse(bad); err == nil {
			t.Error("accepted invalid option")
		}
	}
}

func TestHandshakeState(t *testing.T) {
	for state, want := range map[string]bool{
		"": false, "rx_bytes=777\nlast_handshake_time_sec=0\n": false,
		"last_handshake_time_sec=bad\n":                                   false,
		"public_key=example\nlast_handshake_time_sec=12345\nrx_bytes=0\n": true,
	} {
		if hasHandshake(state) != want {
			t.Error("wrong handshake state")
		}
	}
}

func TestRouteFields(t *testing.T) {
	sample := "    route to: 192.0.2.3\n    gateway: 192.0.2.1\n  interface: en7\n"
	if routeField(sample, "interface") != "en7" || routeField(sample, "gateway") != "192.0.2.1" || routeField(sample, "router") != "" {
		t.Fatal("route fields")
	}
}

func TestPaths(t *testing.T) {
	endpoint := netip.MustParseAddr("203.0.113.8")
	for _, test := range []struct {
		server, low, high string
		full, ok          bool
	}{
		{"en1", "utun9", "utun9", true, true},
		{"utun9", "utun9", "utun9", true, false},
		{"en1", "en1", "utun9", true, false},
		{"en1", "utun9", "en1", true, false},
		{"en1", "en1", "utun9", false, true},
	} {
		err := checkPaths(endpoint, "en1", "utun9", test.full, func(a netip.Addr) string {
			if a == endpoint {
				return test.server
			}
			if a.As4()[0] < 128 {
				return test.low
			}
			return test.high
		})
		if (err == nil) != test.ok {
			t.Fatal(test)
		}
	}
}
