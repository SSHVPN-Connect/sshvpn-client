package main

import (
	"bufio"
	"bytes"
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
	"strings"
	"time"
)

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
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
	if os.Geteuid() != 0 || !strings.HasPrefix(os.Args[1], "/private/tmp/st-") || filepath.Base(os.Args[1]) != "control" {
		os.Exit(2)
	}
	c, e := net.DialTimeout("unix", os.Args[1], 5*time.Second)
	if e != nil {
		os.Exit(1)
	}
	defer c.Close()
	c.SetReadDeadline(time.Now().Add(10 * time.Second))
	reader := bufio.NewReaderSize(c, 2<<20)
	line, e := reader.ReadSlice('\n')
	var r request
	if e != nil || json.Unmarshal(line, &r) != nil {
		fmt.Fprintln(c, "Invalid request")
		return
	}
	c.SetReadDeadline(time.Time{})
	if e = run(c, reader, &r); e != nil {
		fmt.Fprintln(c, e.Error())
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
	if r.Mode == "awg" {
		dev = device.NewDevice(t, conn.NewDefaultBind(), device.NewLogger(device.LogLevelSilent, ""))
		defer dev.Close()
		if dev.IpcSet(p.settings) != nil || dev.Up() != nil {
			return invalid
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
	check, _ := exec.Command("/sbin/route", "-n", "get", endpoint.String()).Output()
	if len(check) == 0 || strings.Contains(string(check), "interface: "+name+"\n") {
		return errors.New("Endpoint route conflict")
	}
	if len(p.dns) > 0 && !r.Split {
		key := "State:/Network/Service/SSHTunnel-" + name + "/DNS"
		sc := func(s string) {
			cmd := exec.Command("/usr/sbin/scutil")
			cmd.Stdin = strings.NewReader(s + "\n")
			_ = cmd.Run()
		}
		sc("d.init\nd.add ServerAddresses * " + strings.Join(p.dns, " ") + "\nd.add SupplementalMatchDomains * \"\"\nset " + key)
		defer sc("remove " + key)
	}
	if _, e = fmt.Fprintln(c, "ready"); e != nil {
		return e
	}
	if dev != nil {
		_, _ = io.Copy(io.Discard, input)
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
	if !safe(r.Outbound) || r.Outbound["type"] != "vless" || r.Outbound["tag"] != "proxy" {
		return errors.New("Invalid VLESS request")
	}
	inbound := map[string]any{"type": "tun", "tag": "tun-in", "address": []string{"172.29.255.1/30"}, "auto_route": true, "stack": "system"}
	if len(r.Routes) > 0 {
		inbound["route_address"] = r.Routes
	}
	cfg := map[string]any{"inbounds": []any{inbound}, "outbounds": []any{r.Outbound},
		"dns":   map[string]any{"servers": []any{map[string]any{"type": "local", "tag": "local"}}},
		"route": map[string]any{"auto_detect_interface": true, "default_domain_resolver": "local", "final": "proxy"}}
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
	defer func() { cmd.Process.Kill(); cmd.Wait() }()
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
	done := make(chan struct{})
	go func() { io.Copy(io.Discard, input); close(done) }()
	select {
	case <-ready:
		fmt.Fprintln(c, "ready")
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
