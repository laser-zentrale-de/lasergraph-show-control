// Mock Lasergraph DSPs for manual testing. Receives commands but never replies.
package main

import (
	"bufio"
	"fmt"
	"io"
	"net"
	"os"
	"os/signal"
	"strconv"
	"strings"
	"syscall"
	"time"
)

func env(key, fallback string) string {
	if value, ok := os.LookupEnv(key); ok {
		return value
	}
	return fallback
}

func envInt(key, fallback string) (int, error) {
	value, err := strconv.Atoi(env(key, fallback))
	if err != nil {
		return 0, fmt.Errorf("%s: %w", key, err)
	}
	return value, nil
}

func logMessage(port int, format string, args ...any) {
	fmt.Printf("%s [dsp:%d] %s\n", time.Now().Format("15:04:05.000"), port, fmt.Sprintf(format, args...))
}

func handle(conn net.Conn, port int) {
	defer conn.Close()
	logMessage(port, "connected from %s", conn.RemoteAddr())
	reader := bufio.NewReader(conn)
	lines := 0
	for {
		line, err := reader.ReadString('\n')
		if len(line) > 0 {
			lines++
			text := strings.ToValidUTF8(strings.TrimRight(line, "\r\n"), "\uFFFD")
			logMessage(port, "line: %q", text)
		}
		if err != nil {
			if err != io.EOF {
				logMessage(port, "connection error: %s", err)
			}
			break
		}
	}
	logMessage(port, "closed (%d lines)", lines)
}

func serve(listener net.Listener, port int) {
	for {
		conn, err := listener.Accept()
		if err != nil {
			return
		}
		go handle(conn, port)
	}
}

func run() error {
	port, err := envInt("DSP_PORT", "8210")
	if err != nil {
		return err
	}
	count, err := envInt("DSP_COUNT", "3")
	if err != nil {
		return err
	}
	host := env("DSP_HOST", "0.0.0.0")
	listeners := []net.Listener{}
	defer func() {
		for _, listener := range listeners {
			listener.Close()
		}
	}()
	for i := 0; i < count; i++ {
		p := port + i
		address := net.JoinHostPort(host, strconv.Itoa(p))
		listener, err := net.Listen("tcp", address)
		if err != nil {
			return err
		}
		listeners = append(listeners, listener)
		logMessage(p, "listening on %s", address)
		go serve(listener, p)
	}
	if len(listeners) == 0 {
		return nil
	}
	stop := make(chan os.Signal, 1)
	signal.Notify(stop, os.Interrupt, syscall.SIGTERM)
	defer signal.Stop(stop)
	<-stop
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
