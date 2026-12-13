package main

import (
	"context"
	"errors"
	"io"
	"net"
	"os"
	"os/exec"
	"strings"
	"syscall"
	"time"
)

// Manage only this installed LaunchDaemon. Do not edit PF, preferences or the
// persistent launchd enabled/disabled state. A normal reboot respects user settings.
const (
	zapJob    = "system/io.github.flowseal.zapretmac"
	zapPlist  = "/Library/LaunchDaemons/io.github.flowseal.zapretmac.plist"
	zapScript = "/Library/Application Support/ZapretMac/run.sh"
)

var errPause = errors.New("Не удалось приостановить ZapretMac. Остановите его вручную.")
var errResume = errors.New("Не удалось вернуть ZapretMac. Запустите его вручную.")

func launchctl(args ...string) (string, error) {
	ctx, cancel := context.WithTimeout(context.Background(), 6*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, "/bin/launchctl", args...)
	out, e := cmd.Output()
	return string(out), e
}
func isZapJob(s string) bool {
	var running, plist, program bool
	for _, l := range strings.Split(s, "\n") {
		switch strings.TrimSpace(l) {
		case "state = running":
			running = true
		case "path = " + zapPlist:
			plist = true
		case "program = " + zapScript:
			program = true
		}
	}
	return running && plist && program
}
func zapInstalled() bool {
	for _, file := range []string{zapPlist, zapScript} {
		f, e := os.Lstat(file)
		if e != nil || !f.Mode().IsRegular() || f.Mode().Perm()&0022 != 0 || f.Sys().(*syscall.Stat_t).Uid != 0 {
			return false
		}
	}
	return true
}
func zapActive() bool {
	if !zapInstalled() {
		return false
	}
	out, e := launchctl("print", zapJob)
	return e == nil && isZapJob(out)
}
func zapInterface() bool {
	_, e := net.InterfaceByName("utun50")
	return e == nil
}

type serviceControl struct {
	active, installed, iface func() bool
	ctl                      func(...string) (string, error)
	delay                    func()
}

func systemControl() serviceControl {
	return serviceControl{zapActive, zapInstalled, zapInterface, launchctl, func() { time.Sleep(150 * time.Millisecond) }}
}

// The guardian owns the pause. It receives no profile data. Its pipe also
// reaches EOF if the network helper is killed, so it can still resume the job.
func guardZapret(s serviceControl, lifetime io.Reader, ready io.Writer) (result error) {
	if !s.active() {
		_, e := io.WriteString(ready, "0")
		return e
	}
	if _, e := s.ctl("bootout", zapJob); e != nil {
		return errPause
	}
	defer func() {
		for i := 0; i < 35; i++ {
			if s.active() && s.iface() {
				return
			}
			if !s.installed() {
				return
			}
			if i == 0 || i == 10 || i == 22 {
				if _, e := s.ctl("print", zapJob); e != nil {
					_, _ = s.ctl("bootstrap", "system", zapPlist)
				}
			}
			s.delay()
		}
		result = errResume
	}()
	for i := 0; i < 35; i++ {
		if !s.iface() {
			if _, e := io.WriteString(ready, "1"); e != nil {
				return e
			}
			_, e := io.Copy(io.Discard, lifetime)
			return e
		}
		s.delay()
	}
	return errPause
}

func pauseZapret() (func() error, error) {
	noop := func() error { return nil }
	if !zapActive() {
		return noop, nil
	}
	exe, e := os.Executable()
	if e != nil {
		return nil, errPause
	}
	cmd := exec.Command(exe, "--zapret-session")
	cmd.SysProcAttr = &syscall.SysProcAttr{Setsid: true}
	life, e := cmd.StdinPipe()
	if e != nil {
		return nil, errPause
	}
	ack, e := cmd.StdoutPipe()
	if e != nil {
		life.Close()
		return nil, errPause
	}
	if cmd.Start() != nil {
		life.Close()
		return nil, errPause
	}
	release := func() error {
		_ = life.Close()
		if e := cmd.Wait(); e != nil {
			return errResume
		}
		return nil
	}
	var status [1]byte
	if _, e = io.ReadFull(ack, status[:]); e != nil || (status[0] != '1' && status[0] != '0') {
		_ = life.Close()
		_ = cmd.Wait()
		if cmd.ProcessState.ExitCode() == 3 {
			return nil, errResume
		}
		return nil, errPause
	}
	return release, nil
}
