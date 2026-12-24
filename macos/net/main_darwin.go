package main

import (
	"bufio"
	"bytes"
	"context"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"github.com/amnezia-vpn/amneziawg-go/v3/conn"
	"github.com/amnezia-vpn/amneziawg-go/v3/device"
	"github.com/amnezia-vpn/amneziawg-go/v3/tun"
	"io"
	"net"
	"net/netip"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
	"time"
)

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	if os.Args[1] == "--zapret-session" && os.Geteuid() == 0 {
		if e := guardZapret(systemControl(), os.Stdin, os.Stdout); e != nil {
			if errors.Is(e, errResume) {
				os.Exit(3)
			}
			os.Exit(1)
		}
		return
	}
	if os.Args[1] == "--check" {
		b, e := io.ReadAll(io.LimitReader(os.Stdin, 65537))
		p, pe := parse(string(b))
		if e != nil || pe != nil {
			os.Exit(2)
		}
		fmt.Println(p.endpoint)
		return
	}
	if os.Geteuid() != 0 || os.Args[1] != "--session" {
		os.Exit(2)
	}
	c, e := net.FileConn(os.Stdin)
	os.Stdin.Close()
	if e != nil {
		os.Exit(1)
	}
	defer c.Close()
	if _, e = c.Write([]byte{1}); e != nil {
		return
	}
	c.SetReadDeadline(time.Now().Add(10 * time.Second))
	reader := bufio.NewReaderSize(c, 2<<20)
	line, e := reader.ReadSlice('\n')
	var r request
	if e != nil || json.Unmarshal(line, &r) != nil {
		fmt.Fprintln(c, "Invalid request")
		return
	}
	c.SetReadDeadline(time.Time{})
	if e = session(c, reader, &r); e != nil {
		fmt.Fprintln(c, e.Error())
	} else if r.Mode == "awg" || r.Mode == "vless" {
		fmt.Fprintln(c, "stopped")
	}
}

// Restore the outside service only after run has released DNS, utun and routes.
func session(c net.Conn, input io.Reader, r *request) (result error) {
	if r.Mode == "awg" || r.Mode == "vless" || r.Mode == "ssh" {
		restore, err := pauseZapret()
		if err != nil {
			return err
		}
		defer func() {
			if e := restore(); e != nil {
				result = e
			}
		}()
	}
	return run(c, input, r)
}

// AWG and VLESS receive no data after setup except one stop byte.
// EOF also tears down the tunnel if the app exits unexpectedly.
func waitForStop(input io.Reader) <-chan struct{} {
	done := make(chan struct{})
	go func() {
		var signal [1]byte
		_, _ = io.ReadFull(input, signal[:])
		close(done)
	}()
	return done
}

// Read only the handshake timestamp. Never log the full UAPI response (it includes keys).
func hasHandshake(state string) bool {
	for _, line := range strings.Split(state, "\n") {
		if v, ok := strings.CutPrefix(line, "last_handshake_time_sec="); ok {
			n, e := strconv.ParseInt(v, 10, 64)
			return e == nil && n > 0
		}
	}
	return false
}

func waitAWG(dev *device.Device, p *profile, done <-chan struct{}) error {
	peer := dev.LookupPeer(p.peerKey)
	if peer == nil {
		return invalid
	}
	// Trigger authentication even for profiles without PersistentKeepalive.
	peer.SendKeepalive()
	timeout := time.NewTimer(15 * time.Second)
	defer timeout.Stop()
	tick := time.NewTicker(200 * time.Millisecond)
	defer tick.Stop()
	for {
		select {
		case <-tick.C:
			state, e := dev.IpcGet()
			if e != nil {
				return errors.New("AWG: cannot read handshake state")
			}
			if hasHandshake(state) {
				return nil
			}
		case <-timeout.C:
			return errors.New("AWG: сервер не ответил за 15 с. Проверьте UDP, ключи и параметры AWG.")
		case <-done:
			return io.EOF
		}
	}
}

func run(c net.Conn, input io.Reader, r *request) error {
	p := &profile{mtu: 1420, allowed: []netip.Prefix{netip.MustParsePrefix("0.0.0.0/0")}}
	var e error
	switch r.Mode {
	case "awg":
		p, e = parse(r.Config)
		if e != nil {
			return e
		}
		target, err := net.ResolveUDPAddr("udp4", p.endpoint)
		if err != nil {
			return errors.New("AWG endpoint resolution failed")
		}
		r.Endpoint = target.IP.String()
		p.settings += "endpoint=" + target.String() + "\n"
	case "ssh":
		p.address, e = netip.ParseAddr(r.Address)
		if e != nil || !p.address.Is4() {
			return errors.New("Invalid tunnel address")
		}
	case "vless":
		if _, e = networks(r, p.allowed); e != nil {
			return e
		}
		return vless(c, input, r)
	default:
		return errors.New("Unknown protocol")
	}
	endpoint, e := netip.ParseAddr(r.Endpoint)
	if e != nil || !endpoint.Is4() {
		return errors.New("Invalid target")
	}
	routes, e := networks(r, p.allowed)
	if e != nil {
		return e
	}
	outer, e := uplink(endpoint)
	if e != nil {
		return e
	}
	t, e := tun.CreateTUN("utun", p.mtu)
	if e != nil {
		return errors.New("Cannot create utun")
	}
	defer t.Close()
	name, e := t.Name()
	if e != nil {
		return e
	}
	ip := p.address.String()
	if exec.Command("/sbin/ifconfig", name, "inet", ip, ip, "netmask", "255.255.255.255", "mtu", fmt.Sprint(p.mtu), "up").Run() != nil {
		return errors.New("Cannot configure utun")
	}
	var dev *device.Device
	var awgDone <-chan struct{}
	if r.Mode == "awg" {
		dev = device.NewDevice(t, &uplinkBind{Bind: conn.NewDefaultBind(), index: outer.Index}, device.NewLogger(device.LogLevelSilent, ""))
		defer dev.Close()
		if dev.IpcSet(p.settings) != nil || dev.Up() != nil {
			return invalid
		}
		awgDone = waitForStop(input)
		if e = waitAWG(dev, p, awgDone); e != nil {
			return e
		}
	}
	// Preserve the existing route to the transport endpoint. All other routes
	// refer to the transient utun and disappear when its descriptor closes.
	info, e := exec.Command("/sbin/route", "-n", "get", endpoint.String()).Output()
	if e != nil {
		return errors.New("Cannot find gateway")
	}
	gateway := ""
	for _, line := range strings.Split(string(info), "\n") {
		f := strings.Fields(line)
		if len(f) == 2 && f[0] == "gateway:" && net.ParseIP(f[1]) != nil {
			gateway = f[1]
		}
	}
	if gateway != "" {
		if exec.Command("/sbin/route", "-n", "add", "-host", endpoint.String(), gateway).Run() == nil {
			defer exec.Command("/sbin/route", "-n", "delete", "-host", endpoint.String(), gateway).Run()
		}
	}
	for _, prefix := range routes {
		if prefix.Bits() == 32 && prefix.Addr() == endpoint {
			continue
		}
		blocks := []string{prefix.String()}
		if prefix.Bits() == 0 {
			blocks = []string{"0.0.0.0/1", "128.0.0.0/1"}
		}
		for _, block := range blocks {
			if exec.Command("/sbin/route", "-n", "add", "-net", block, "-interface", name).Run() != nil {
				return errors.New("macOS route conflict: " + block)
			}
		}
	}
	full := false
	for _, prefix := range routes {
		if prefix.Bits() == 0 {
			full = true
		}
	}
	if err := verifyPaths(endpoint, outer.Name, name, full); err != nil {
		return err
	}
	if len(p.dns) > 0 && !r.Split {
		cleanup, err := configureDNS(name, ip, p.dns)
		if err != nil {
			return err
		}
		defer cleanup()
	}
	if _, e = fmt.Fprintln(c, "ready", name); e != nil {
		return e
	}
	if dev != nil {
		<-awgDone
		return nil
	}
	go func() {
		defer c.Close()
		buf := make([]byte, 65540)
		sizes := []int{0}
		for {
			n, err := t.Read([][]byte{buf}, sizes, 4)
			if err != nil {
				return
			}
			if n == 0 || sizes[0] < 20 || sizes[0] > 1420 || buf[4]>>4 != 4 {
				continue
			}
			binary.BigEndian.PutUint16(buf[2:4], uint16(sizes[0]))
			if _, err = c.Write(buf[2 : 4+sizes[0]]); err != nil {
				return
			}
		}
	}()
	buf := make([]byte, 1424)
	for {
		if _, e = io.ReadFull(input, buf[2:4]); e != nil {
			return nil
		}
		size := int(binary.BigEndian.Uint16(buf[2:4]))
		if size < 20 || size > 1420 {
			return nil
		}
		if _, e = io.ReadFull(input, buf[4:4+size]); e != nil || buf[4]>>4 != 4 {
			return nil
		}
		if _, e = t.Write([][]byte{buf[:4+size]}, 4); e != nil {
			return nil
		}
	}
}
func vless(c net.Conn, input io.Reader, r *request) error {
	// Receive only the VLESS outbound from the UI, never raw engine settings.
	allowed := map[string]bool{}
	for _, k := range strings.Fields("type tag server server_port uuid flow tls transport enabled server_name alpn utls fingerprint reality public_key short_id path headers Host host service_name") {
		allowed[k] = true
	}
	var safe func(any) bool
	safe = func(value any) bool {
		switch x := value.(type) {
		case map[string]any:
			for k, item := range x {
				if !allowed[k] || !safe(item) {
					return false
				}
			}
		case []any:
			for _, item := range x {
				if !safe(item) {
					return false
				}
			}
		}
		return true
	}
	var target netip.Addr
	if r.Bridge != nil {
		if r.Outbound != nil || !r.Bridge.valid() {
			return errors.New("Invalid local Xray bridge")
		}
		target = r.Bridge.Targets[0]
	} else {
		if !safe(r.Outbound) || r.Outbound["type"] != "vless" || r.Outbound["tag"] != "proxy" {
			return errors.New("Invalid VLESS request")
		}
		// Resolve before auto_route changes DNS. Keep TLS server_name and HTTP Host intact.
		server, _ := r.Outbound["server"].(string)
		ctx, cancel := context.WithTimeout(context.Background(), 6*time.Second)
		defer cancel()
		ips, err := net.DefaultResolver.LookupNetIP(ctx, "ip4", server)
		if err != nil || len(ips) == 0 {
			return errors.New("VLESS: не найден IPv4 сервера")
		}
		target = ips[0].Unmap()
	}
	outer, err := uplink(target)
	if err != nil {
		return err
	}
	cfg := vlessConfig(r, target, outer.Name)
	data, e := json.Marshal(cfg)
	if e != nil {
		return e
	}
	path, e := os.Executable()
	if e != nil {
		return e
	}
	cmd := exec.Command(filepath.Join(filepath.Dir(path), "sing-box"), "run", "--disable-color", "-c", "stdin")
	cmd.Dir = "/"
	cmd.Stdin = bytes.NewReader(data)
	log, e := cmd.StderrPipe()
	if e != nil || cmd.Start() != nil {
		return errors.New("Cannot start sing-box")
	}
	defer func() {
		// Allow sing-box to restore macOS routes and DNS before falling back to SIGKILL.
		_ = cmd.Process.Signal(syscall.SIGTERM)
		timer := time.AfterFunc(4*time.Second, func() { _ = cmd.Process.Kill() })
		defer timer.Stop()
		_ = cmd.Wait()
	}()
	ready := make(chan bool, 1)
	end := make(chan struct{})
	go func() {
		s := bufio.NewScanner(log)
		for s.Scan() {
			if strings.Contains(s.Text(), "sing-box started") {
				select {
				case ready <- true:
				default:
				}
			}
		}
		close(end)
	}()
	done := waitForStop(input)
	select {
	case <-ready:
		name := tunnelFor(netip.MustParseAddr("172.29.255.1"))
		if err := verifyPaths(target, outer.Name, name, len(r.Routes) == 0); err != nil {
			return err
		}
		if len(r.Routes) == 0 {
			// The next address in the TUN subnet is sing-box's virtual DNS listener.
			cleanup, err := configureDNS(name, "172.29.255.1", []string{"172.29.255.2"})
			if err != nil {
				return err
			}
			defer cleanup()
		}
		if _, err := fmt.Fprintln(c, "ready", name); err != nil {
			return err
		}
	case <-done:
		return nil
	case <-end:
		return errors.New("VLESS startup failed")
	case <-time.After(25 * time.Second):
		return errors.New("VLESS timeout")
	}
	select {
	case <-done:
	case <-end:
	}
	return nil
}

func vlessConfig(r *request, target netip.Addr, iface string) map[string]any {
	exclude := []string{target.String() + "/32"}
	if b := r.Bridge; b != nil {
		// Only a loopback SOCKS endpoint, never arbitrary settings from a JSON feed.
		r.Outbound = map[string]any{"type": "socks", "tag": "proxy", "server": "127.0.0.1", "server_port": b.Port, "version": "5", "username": "vpn", "password": b.Password}
		for _, ip := range b.Targets[1:] {
			exclude = append(exclude, ip.String()+"/32")
		}
	} else {
		r.Outbound["server"] = target.String()
		r.Outbound["bind_interface"] = iface
	}
	inbound := map[string]any{"mtu": 1400, "route_exclude_address": exclude, "type": "tun", "tag": "tun-in", "address": []string{"172.29.255.1/30"}, "auto_route": true, "stack": "gvisor"}
	if len(r.Routes) > 0 {
		inbound["route_address"] = r.Routes
	}
	cfg := map[string]any{"inbounds": []any{inbound}, "outbounds": []any{r.Outbound},
		"dns":   map[string]any{"servers": []any{map[string]any{"type": "local", "tag": "local"}}},
		"route": map[string]any{"default_domain_resolver": "local", "final": "proxy"}}
	// Full tunnel: send destination names through VLESS, as the standalone
	// latency probe does. Keep actual DNS records for split-routing decisions.
	if len(r.Routes) == 0 {
		inbound["dns_mode"] = "hijack"
		cfg["dns"] = map[string]any{
			"servers": []any{
				map[string]any{"type": "fakeip", "tag": "names", "inet4_range": "198.18.0.0/15"},
				map[string]any{"type": "https", "server": "1.1.1.1", "tag": "records", "detour": "proxy"},
			},
			"rules": []any{map[string]any{"query_type": "A", "server": "names"}},
			"final": "records", "strategy": "ipv4_only"}
		cfg["route"] = map[string]any{"rules": []any{map[string]any{"port": 53, "action": "hijack-dns"}}, "final": "proxy"}
	}
	return cfg
}
