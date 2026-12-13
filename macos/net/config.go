package main

import (
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"net"
	"net/netip"
	"strconv"
	"strings"

	"github.com/amnezia-vpn/amneziawg-go/v3/device"
)

type localBridge struct {
	Port     uint16
	Password string
	Targets  []netip.Addr
}

func (b *localBridge) valid() bool {
	if b.Port < 1024 || len(b.Password) != 48 || len(b.Targets) == 0 || len(b.Targets) > 64 {
		return false
	}
	if _, err := hex.DecodeString(b.Password); err != nil {
		return false
	}
	for _, ip := range b.Targets {
		if !ip.Is4() || !ip.IsGlobalUnicast() || ip.IsPrivate() || netip.MustParsePrefix("198.18.0.0/15").Contains(ip) {
			return false
		}
	}
	return true
}

type request struct {
	Bridge                          *localBridge
	Mode, Endpoint, Address, Config string
	Routes                          []string
	Split                           bool
	Outbound                        map[string]any
}

var invalid = errors.New("Invalid AmneziaWG configuration (one IPv4 peer required)")

type profile struct {
	peerKey  device.NoisePublicKey
	address  netip.Addr
	endpoint string
	allowed  []netip.Prefix
	mtu      int
	settings string
	dns      []string
}

// Only forward known AWG interface options, using the engine's UAPI names.
var awgRanges = map[string]string{
	"contentpaddingaddition": "content_padding_addition",
	"rekeyaftertime":         "rekey_after_time",
	"rekeytimeout":           "rekey_timeout",
	"rejectaftertime":        "reject_after_time",
	"keepalivetimeout":       "keepalive_timeout",
	"maxhandshakeattempts":   "max_handshake_attempts",
}

func parse(text string) (*profile, error) {
	if len(text) > 65536 || strings.ContainsRune(text, 0) {
		return nil, invalid
	}
	p := &profile{mtu: 1420}
	section := ""
	seen := map[string]bool{}
	var settings, peer strings.Builder
	for _, line := range strings.Split(strings.TrimPrefix(text, "\ufeff"), "\n") {
		raw := strings.TrimSpace(strings.SplitN(line, "#", 2)[0])
		if raw == "" {
			continue
		}
		if strings.EqualFold(raw, "[Interface]") && section == "" {
			section = "interface"
			continue
		}
		if strings.EqualFold(raw, "[Peer]") && section == "interface" {
			section = "peer"
			continue
		}
		k, v, ok := strings.Cut(raw, "=")
		k = strings.ToLower(strings.TrimSpace(k))
		v = strings.TrimSpace(v)
		if !ok || v == "" || section == "" || strings.ContainsAny(v, "\r\n") || (seen[k] && k != "allowedips" && k != "dns") {
			return nil, invalid
		}
		seen[k] = true
		switch section + "." + k {
		case "interface.address", "peer.allowedips":
			for _, token := range strings.Split(v, ",") {
				s := strings.TrimSpace(token)
				if !strings.Contains(s, "/") {
					s += "/32"
				}
				prefix, e := netip.ParsePrefix(s)
				if e != nil {
					return nil, invalid
				}
				if prefix.Addr().Is4() {
					if k == "address" {
						if p.address.IsValid() {
							return nil, invalid
						}
						p.address = prefix.Addr()
					} else {
						p.allowed = append(p.allowed, prefix.Masked())
					}
				}
			}
		case "interface.dns":
			for _, s := range strings.Split(v, ",") {
				ip, e := netip.ParseAddr(strings.TrimSpace(s))
				if e != nil {
					return nil, invalid
				}
				if ip.Is4() {
					p.dns = append(p.dns, ip.String())
				}
			}
		case "interface.mtu":
			n, e := strconv.Atoi(v)
			if e != nil || n < 576 || n > 9000 {
				return nil, invalid
			}
			p.mtu = n
		case "interface.headerprotectionkey", "interface.privatekey", "peer.publickey", "peer.presharedkey":
			b, e := base64.StdEncoding.DecodeString(v)
			if e != nil || len(b) != 32 {
				return nil, invalid
			}
			key := hex.EncodeToString(b)
			if key == strings.Repeat("0", 64) {
				return nil, invalid
			}
			switch k {
			case "headerprotectionkey":
				fmt.Fprintf(&settings, "header_protection_key=%s\n", key)
			case "privatekey":
				fmt.Fprintf(&settings, "private_key=%s\n", key)
			case "publickey":
				copy(p.peerKey[:], b)
				p.settings = "public_key=" + key + "\n"
			default:
				fmt.Fprintf(&peer, "preshared_key=%s\n", key)
			}
		case "interface.randomtrailers", "interface.disablecookies":
			name := "random_trailers"
			if k == "disablecookies" {
				name = "disable_cookies"
			}
			switch strings.ToLower(v) {
			case "on", "true", "yes", "1":
				fmt.Fprintf(&settings, "%s=true\n", name)
			case "off", "false", "no", "0":
				fmt.Fprintf(&settings, "%s=false\n", name)
			default:
				return nil, invalid
			}
		case "peer.endpoint":
			host, port, e := net.SplitHostPort(v)
			n, err := strconv.ParseUint(port, 10, 16)
			if e != nil || err != nil || host == "" || n == 0 {
				return nil, invalid
			}
			p.endpoint = v
		case "peer.persistentkeepalive":
			fmt.Fprintf(&peer, "persistent_keepalive_interval=%s\n", v)
		case "interface.listenport":
			fmt.Fprintf(&settings, "listen_port=%s\n", v)
		case "interface.jc", "interface.jmin", "interface.jmax", "interface.s1", "interface.s2", "interface.s3", "interface.s4", "interface.h1", "interface.h2", "interface.h3", "interface.h4", "interface.i1", "interface.i2", "interface.i3", "interface.i4", "interface.i5":
			fmt.Fprintf(&settings, "%s=%s\n", k, v)
		default:
			name, ok := awgRanges[k]
			var interval device.UintRange
			if section != "interface" || !ok || interval.FromString(v) != nil {
				return nil, invalid
			}
			fmt.Fprintf(&settings, "%s=%s\n", name, v)
		}
	}
	if !seen["privatekey"] || p.settings == "" || p.endpoint == "" || !p.address.IsValid() || len(p.allowed) == 0 || len(p.allowed) > 2048 {
		return nil, invalid
	}
	for _, prefix := range p.allowed {
		fmt.Fprintf(&peer, "allowed_ip=%s\n", prefix)
	}
	p.settings = settings.String() + p.settings + peer.String()
	return p, nil
}
func networks(r *request, allowed []netip.Prefix) ([]netip.Prefix, error) {
	if len(r.Routes) > 32768 || r.Split && len(r.Routes) == 0 {
		return nil, invalid
	}
	if len(r.Routes) == 0 {
		return allowed, nil
	}
	var result []netip.Prefix
	for _, s := range r.Routes {
		a, e := netip.ParsePrefix(s)
		if e != nil || !a.Addr().Is4() || a != a.Masked() {
			return nil, invalid
		}
		ok := false
		for _, b := range allowed {
			if !b.Overlaps(a) {
				continue
			}
			if b.Bits() <= a.Bits() {
				result = append(result, a)
				ok = true
				break
			}
			if !r.Split {
				result = append(result, b)
			}
		}
		if r.Split && !ok {
			return nil, errors.New("CIDR outside AllowedIPs")
		}
	}
	if len(result) == 0 {
		return nil, invalid
	}
	return result, nil
}
