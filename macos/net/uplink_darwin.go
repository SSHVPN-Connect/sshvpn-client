package main

import (
	"errors"
	"net"
	"net/netip"
	"os/exec"
	"strings"
	"time"

	"github.com/amnezia-vpn/amneziawg-go/v3/conn"
	"golang.org/x/sys/unix"
)

func routeField(text, field string) string {
	for _, line := range strings.Split(text, "\n") {
		f := strings.Fields(line)
		if len(f) == 2 && f[0] == field+":" {
			return f[1]
		}
	}
	return ""
}

// Snapshot the path before creating utun. Do not assume Wi-Fi or en0.
func uplink(ip netip.Addr) (*net.Interface, error) {
	out, err := exec.Command("/sbin/route", "-n", "get", ip.String()).Output()
	if err == nil {
		if iface, e := net.InterfaceByName(routeField(string(out), "interface")); e == nil && iface.Flags&net.FlagUp != 0 {
			return iface, nil
		}
	}
	return nil, errors.New("macOS: нет маршрута до сервера VPN.")
}

// Pin only the outer transport. Apply again whenever the device reopens UDP.
type uplinkBind struct {
	conn.Bind
	index int
}

func (b *uplinkBind) Open(port uint16) ([]conn.ReceiveFunc, uint16, error) {
	fns, actual, err := b.Bind.Open(port)
	if err != nil {
		return nil, 0, err
	}
	fd, err := b.Bind.(conn.PeekLookAtSocketFd).PeekLookAtSocketFd4()
	if err == nil {
		err = unix.SetsockoptInt(fd, unix.IPPROTO_IP, unix.IP_BOUND_IF, b.index)
	}
	if err != nil {
		b.Bind.Close()
		return nil, 0, err
	}
	return fns, actual, nil
}

// Query the local routing table, without contacting any external service.
// Check a destination in each half of the IPv4 space after adding default routes.
func checkPaths(endpoint netip.Addr, outer, inner string, full bool, route func(netip.Addr) string) error {
	if route(endpoint) != outer {
		return errors.New("Маршрут до сервера VPN изменился.")
	}
	if !full {
		return nil
	}
	if inner == "" || inner == outer {
		return errors.New("Не найден интерфейс VPN.")
	}
	for _, ip := range []netip.Addr{netip.MustParseAddr("64.0.0.1"), netip.MustParseAddr("192.0.2.1")} {
		if ip != endpoint && route(ip) != inner {
			return errors.New("macOS не направила IPv4-трафик в VPN.")
		}
	}
	return nil
}

func verifyPaths(endpoint netip.Addr, outer, inner string, full bool) error {
	var err error
	for i := 0; i < 8; i++ {
		err = checkPaths(endpoint, outer, inner, full, func(ip netip.Addr) string {
			out, _ := exec.Command("/sbin/route", "-n", "get", ip.String()).Output()
			return routeField(string(out), "interface")
		})
		if err == nil {
			return nil
		}
		time.Sleep(120 * time.Millisecond)
	}
	return err
}
func tunnelFor(ip netip.Addr) string {
	interfaces, _ := net.Interfaces()
	for _, iface := range interfaces {
		if !strings.HasPrefix(iface.Name, "utun") {
			continue
		}
		addresses, _ := iface.Addrs()
		for _, a := range addresses {
			if p, e := netip.ParsePrefix(a.String()); e == nil && p.Addr() == ip {
				return iface.Name
			}
		}
	}
	return ""
}

// Add a temporary scoped service. Never edit the user's Wi-Fi/Ethernet DNS.
func configureDNS(name, address string, servers []string) (func(), error) {
	base := "State:/Network/Service/SSHTunnel-" + name
	apply := func(input string) bool {
		cmd := exec.Command("/usr/sbin/scutil")
		cmd.Stdin = strings.NewReader(input + "\n")
		out, err := cmd.CombinedOutput()
		return err == nil && strings.TrimSpace(string(out)) == ""
	}
	cleanup := func() { apply("remove " + base + "/DNS\nremove " + base + "/IPv4") }
	if !apply("d.init\nd.add InterfaceName "+name+"\nd.add Addresses * "+address+"\nset "+base+"/IPv4") ||
		!apply("d.init\nd.add ServerAddresses * "+strings.Join(servers, " ")+"\nd.add SupplementalMatchDomains * \"\"\nd.add SearchOrder # 1\nset "+base+"/DNS") {
		cleanup()
		return nil, errors.New("macOS: не удалось настроить DNS туннеля.")
	}
	return cleanup, nil
}
