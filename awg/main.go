// Windows AWG engine for SSH Tunnel. Configuration travels only over anonymous pipes.
package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"github.com/amnezia-vpn/amneziawg-go/v3/conn"
	"github.com/amnezia-vpn/amneziawg-go/v3/device"
	"github.com/amnezia-vpn/amneziawg-go/v3/tun"
	"github.com/amnezia-vpn/amneziawg-windows/v3/conf"
	ip "github.com/amnezia-vpn/amneziawg-windows/v3/tunnel/winipcfg"
	"golang.org/x/sys/windows"
	"io"
	"log"
	"net"
	"net/netip"
	"os"
	"strings"
	"time"
)

type request struct {
	Config string
	Routes []string
	Split  bool
}

func parse(r request) (*conf.Config, []netip.Prefix, error) {
	invalid := fmt.Errorf("invalid")
	if len(r.Config) > 65536 || len(r.Routes) > 32768 || strings.ContainsRune(r.Config, 0) {
		return nil, nil, invalid
	}
	c, e := conf.FromWgQuick(strings.TrimPrefix(r.Config, "\ufeff"), "SSHTunnel-AWG")
	if e != nil || len(c.Peers) != 1 {
		return nil, nil, invalid
	}
	i := c.Interface
	if i.PrivateKey.IsZero() || len(i.Addresses) == 0 || len(i.Addresses) > 16 || i.TableOff || i.PreUp+i.PostUp+i.PreDown+i.PostDown != "" || len(i.DNSSearch) > 0 || len(i.DNS) > 8 || i.MTU < 576 || i.MTU > 9000 {
		return nil, nil, invalid
	}
	p := c.Peers[0]
	if p.Endpoint.IsEmpty() || p.Endpoint.Port == 0 || len(p.AllowedIPs) == 0 || len(p.AllowedIPs) > 2048 {
		return nil, nil, invalid
	}
	var allowed []netip.Prefix
	for _, a := range p.AllowedIPs {
		n, err := netip.ParsePrefix(a.String())
		if err != nil {
			return nil, nil, invalid
		}
		allowed = append(allowed, n.Masked())
	}
	if len(r.Routes) == 0 {
		if r.Split {
			return nil, nil, invalid
		}
		return c, allowed, nil
	}
	// Only narrow AllowedIPs. The user's route list may never broaden the peer's reach.
	var routes []netip.Prefix
	if !r.Split {
		for _, a := range allowed {
			if a.Addr().Is6() {
				routes = append(routes, a)
			}
		}
	}
	for _, s := range r.Routes {
		n, err := netip.ParsePrefix(s)
		if err != nil || !n.Addr().Is4() {
			return nil, nil, invalid
		}
		n = n.Masked()
		covered := false
		for _, a := range allowed {
			if !a.Overlaps(n) {
				continue
			}
			if a.Bits() <= n.Bits() {
				routes = append(routes, n)
				covered = true
				break
			}
			if !r.Split {
				routes = append(routes, a)
			}
			if len(routes) > 32768 {
				return nil, nil, invalid
			}
		}
		if r.Split && !covered {
			return nil, nil, invalid
		}
	}
	if len(routes) == 0 {
		return nil, nil, invalid
	}
	return c, routes, nil
}

func physical(endpoint string) (uint32, bool, error) {
	dst, e := net.ResolveUDPAddr("udp", endpoint)
	if e != nil {
		return 0, false, e
	}
	s, e := net.DialUDP("udp", nil, dst)
	if e != nil {
		return 0, false, e
	}
	defer s.Close()
	local := s.LocalAddr().(*net.UDPAddr).IP
	all, e := net.Interfaces()
	if e != nil {
		return 0, false, e
	}
	for _, v := range all {
		addrs, _ := v.Addrs()
		for _, addr := range addrs {
			if a, ok := addr.(*net.IPNet); ok && a.IP.Equal(local) {
				return uint32(v.Index), local.To4() != nil, nil
			}
		}
	}
	return 0, false, fmt.Errorf("no route")
}

func configure(l ip.LUID, c *conf.Config, routes []netip.Prefix, stop <-chan struct{}) error {
	families := map[ip.AddressFamily]bool{}
	for _, a := range c.Interface.Addresses {
		f := ip.AddressFamily(windows.AF_INET)
		if a.IP.To4() == nil {
			f = windows.AF_INET6
		}
		families[f] = true
		if e := l.AddIPAddress(a.IPNet()); e != nil {
			return e
		}
	}
	for f := range families {
		row, e := l.IPInterface(f)
		if e != nil {
			return e
		}
		row.NLMTU = uint32(c.Interface.MTU)
		row.UseAutomaticMetric = false
		row.Metric = 1
		if f == windows.AF_INET6 {
			row.DadTransmits = 0
			row.RouterDiscoveryBehavior = ip.RouterDiscoveryDisabled
		}
		if e = row.Set(); e != nil {
			return e
		}
	}
	seen := map[netip.Prefix]bool{}
	for _, n := range routes {
		select {
		case <-stop:
			return fmt.Errorf("cancel")
		default:
		}
		if seen[n] {
			continue
		}
		f := ip.AddressFamily(windows.AF_INET)
		hop := net.IPv4zero
		if n.Addr().Is6() {
			f = windows.AF_INET6
			hop = net.IPv6zero
		}
		if !families[f] {
			continue
		}
		network := net.IPNet{IP: net.IP(n.Addr().AsSlice()), Mask: net.CIDRMask(n.Bits(), n.Addr().BitLen())}
		if e := l.AddRoute(network, hop, 0); e != nil {
			return e
		}
		seen[n] = true
	}
	if len(seen) == 0 {
		return fmt.Errorf("no routes")
	}
	for f := range families {
		if len(c.Interface.DNS) > 0 {
			if e := l.SetDNS(f, c.Interface.DNS, nil); e != nil {
				return e
			}
		}
	}
	return nil
}

func run() int {
	reader := bufio.NewReaderSize(os.Stdin, 1024*1024)
	data, e := reader.ReadSlice('\n')
	var r request
	if e != nil || json.Unmarshal(data, &r) != nil {
		return 2
	}
	c, routes, e := parse(r)
	if e != nil {
		return 2
	}
	if len(os.Args) == 2 && os.Args[1] == "--check" {
		return 0
	}
	stop := make(chan struct{})
	go func() { reader.ReadByte(); close(stop) }()
	u, e := c.ToUAPI()
	if e != nil {
		return 3
	}
	var endpoint string
	for _, line := range strings.Split(u, "\n") {
		if strings.HasPrefix(line, "endpoint=") {
			endpoint = strings.TrimPrefix(line, "endpoint=")
		}
	}
	idx, v4, e := physical(endpoint)
	if e != nil {
		return 3
	}
	t, e := tun.CreateTUN("SSH Tunnel AWG", int(c.Interface.MTU))
	if e != nil {
		return 4
	}
	l := ip.LUID(t.(*tun.NativeTun).LUID())
	b := conn.NewDefaultBind()
	dev := device.NewDevice(t, b, device.NewLogger(device.LogLevelSilent, ""))
	defer dev.Close()
	if dev.IpcSet(u) != nil {
		return 2
	}
	if dev.Up() != nil {
		return 5
	}
	binder, ok := b.(conn.BindSocketToInterface)
	if !ok {
		return 5
	}
	if v4 {
		e = binder.BindSocketToInterface4(idx, false)
	} else {
		e = binder.BindSocketToInterface6(idx, false)
	}
	if e != nil {
		return 5
	}
	peer := dev.LookupPeer(device.NoisePublicKey(c.Peers[0].PublicKey))
	if peer == nil {
		return 2
	}
	if peer.SendHandshakeInitiation(false) != nil {
		return 5
	}
	deadline := time.After(22 * time.Second)
	tick := time.NewTicker(120 * time.Millisecond)
	defer tick.Stop()
	for {
		select {
		case <-stop:
			return 0
		case <-deadline:
			return 6
		case <-dev.Wait():
			return 5
		case <-tick.C:
			state, err := dev.IpcGet()
			if err != nil {
				return 5
			}
			_, after, found := strings.Cut(state, "last_handshake_time_sec=")
			if !found || strings.HasPrefix(after, "0\n") {
				continue
			}
		}
		break
	}
	defer func() {
		for _, f := range []ip.AddressFamily{windows.AF_INET, windows.AF_INET6} {
			l.FlushRoutes(f)
			l.FlushDNS(f)
			l.FlushIPAddresses(f)
		}
	}()
	if configure(l, c, routes, stop) != nil {
		return 7
	}
	fmt.Println("ready")
	select {
	case <-stop:
		return 0
	case <-dev.Wait():
		return 5
	}
}
func main() { log.SetOutput(io.Discard); os.Exit(run()) }
