package main

import (
	"bytes"
	"crypto/ecdh"
	"crypto/rand"
	"encoding/base64"
	"fmt"
	"github.com/amnezia-vpn/amneziawg-go/v3/conn/bindtest"
	"github.com/amnezia-vpn/amneziawg-go/v3/device"
	"github.com/amnezia-vpn/amneziawg-go/v3/tun/tuntest"
	"net/netip"
	"strings"
	"testing"
	"time"
)

func TestLocalPair(t *testing.T) {
	b := bindtest.NewChannelBinds()
	var k [2]*ecdh.PrivateKey
	var tun [2]*tuntest.ChannelTUN
	var dev [2]*device.Device
	for i := range k {
		var err error
		k[i], err = ecdh.X25519().GenerateKey(rand.Reader)
		if err != nil {
			t.Fatal(err)
		}
	}
	enc := base64.StdEncoding.EncodeToString
	for i := range k {
		config := fmt.Sprintf("[Interface]\nPrivateKey = %s\nAddress = 10.77.0.%d/32\nJc = 3\nJmin = 15\nJmax = 80\nS1 = 18\nS2 = 23\nH1 = 121111\nH2 = 121112\nH3 = 121113\nH4 = 121114\n[Peer]\nPublicKey = %s\nEndpoint = 127.0.0.1:%d\nAllowedIPs = 0.0.0.0/0\n", enc(k[i].Bytes()), i+1, enc(k[1-i].PublicKey().Bytes()), i+1)
		c, r, err := parse(request{Config: config, Routes: []string{"10.77.0.0/24"}, Split: true})
		if err != nil || len(r) != 1 || r[0].Bits() != 24 {
			t.Fatal("parse", err)
		}
		if _, _, err = parse(request{Config: strings.Replace(config, "[Peer]", "PostUp = forbidden\n[Peer]", 1)}); err == nil {
			t.Fatal("script accepted")
		}
		raw, err := c.ToUAPI()
		if err != nil {
			t.Fatal(err)
		}
		tun[i] = tuntest.NewChannelTUN()
		dev[i] = device.NewDevice(tun[i].TUN(), b[i], device.NewLogger(device.LogLevelSilent, ""))
		defer dev[i].Close()
		if err = dev[i].IpcSet(raw); err != nil {
			t.Fatal(err)
		}
		if err = dev[i].Up(); err != nil {
			t.Fatal(err)
		}
	}
	msg := tuntest.Ping(netip.MustParseAddr("10.77.0.2"), netip.MustParseAddr("10.77.0.1"))
	select {
	case tun[0].Outbound <- msg:
	case <-time.After(2 * time.Second):
		t.Fatal("input")
	}
	select {
	case out := <-tun[1].Inbound:
		if !bytes.Equal(out, msg) {
			t.Fatal("data mismatch")
		}
	case <-time.After(6 * time.Second):
		t.Fatal("handshake")
	}
	state, _ := dev[0].IpcGet()
	_, stamp, ok := strings.Cut(state, "last_handshake_time_sec=")
	if !ok || strings.HasPrefix(stamp, "0\n") {
		t.Fatal("handshake time missing")
	}
}
