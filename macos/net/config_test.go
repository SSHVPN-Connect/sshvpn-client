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
