package main

import (
	"errors"
	"io"
	"os"
	"strings"
	"testing"
	"time"
)

func TestZapDetection(t *testing.T) {
	state := "path = " + zapPlist + "\nstate = running\nprogram = " + zapScript
	if !isZapJob(state) || isZapJob(strings.Replace(state, "running", "waiting", 1)) || isZapJob(state+".other") {
		t.Fatal("service identity")
	}
	if os.Getenv("SSH_TEST_ZAPRET_DETECTION") == "1" && !zapActive() {
		t.Fatal("running service not recognized")
	}
}

func TestZapLifecycle(t *testing.T) {
	for _, test := range []string{"inactive", "connected", "cancel", "crash", "pause failed", "resume failed", "manual restart", "still busy"} {
		t.Run(test, func(t *testing.T) {
			running := test != "inactive"
			paused, resumed := 0, 0
			s := serviceControl{
				active: func() bool { return running }, installed: func() bool { return true },
				iface: func() bool { return running || test == "still busy" }, delay: func() {},
				ctl: func(args ...string) (string, error) {
					switch strings.Join(args, " ") {
					case "bootout " + zapJob:
						if test == "pause failed" {
							return "", errors.New("failure")
						}
						paused++
						running = false
					case "print " + zapJob:
						if !running {
							return "", errors.New("absent")
						}
					case "bootstrap system " + zapPlist:
						if test == "resume failed" {
							return "", errors.New("failure")
						}
						resumed++
						running = true
					default:
						panic("unexpected launchctl arguments")
					}
					return "", nil
				}}
			life, closeLife := io.Pipe()
			status, signal := io.Pipe()
			if test == "cancel" {
				status.Close()
			}
			finished := make(chan error, 1)
			go func() { finished <- guardZapret(s, life, signal); signal.Close() }()
			ack := make([]byte, 1)
			n, _ := status.Read(ack)
			if n == 1 && ack[0] == '1' {
				if running || paused != 1 {
					t.Fatal("not paused")
				}
				if test == "manual restart" {
					running = true
				}
			}
			if test == "crash" {
				closeLife.CloseWithError(io.ErrUnexpectedEOF)
			} else {
				closeLife.Close()
			}
			select {
			case e := <-finished:
				switch test {
				case "inactive":
					if running || paused != 0 || resumed != 0 || string(ack) != "0" {
						t.Fatal("changed inactive service")
					}
				case "pause failed":
					if !errors.Is(e, errPause) || resumed != 0 {
						t.Fatal("unexpected restore")
					}
				case "resume failed":
					if !errors.Is(e, errResume) {
						t.Fatal("lost restoration failure")
					}
				case "manual restart":
					if resumed != 0 || !running {
						t.Fatal("restarted twice")
					}
				default:
					if !running || resumed != 1 || paused != 1 {
						t.Fatalf("pause %d restore %d", paused, resumed)
					}
				}
			case <-time.After(2 * time.Second):
				t.Fatal("guardian blocked")
			}
		})
	}
}

func TestStopSignalAndAppExit(t *testing.T) {
	for _, explicit := range []bool{true, false} {
		r, w := io.Pipe()
		defer r.Close()
		defer w.Close()
		done := waitForStop(r)
		select {
		case <-done:
			t.Fatal("stopped before signal")
		default:
		}
		if explicit {
			if _, err := w.Write([]byte("S")); err != nil {
				t.Fatal(err)
			}
		} else {
			w.Close()
		}
		select {
		case <-done:
		case <-time.After(time.Second):
			t.Fatal("stop signal ignored")
		}
	}
}
