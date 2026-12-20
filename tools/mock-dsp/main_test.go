package main

import (
	"io"
	"net"
	"os"
	"strings"
	"testing"
	"time"
)

func TestHandleLogsLinesWithoutReply(t *testing.T) {
	read, write, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	original := os.Stdout
	os.Stdout = write
	defer func() { os.Stdout = original }()
	server, client := net.Pipe()
	done := make(chan struct{})
	go func() {
		handle(server, 8210)
		close(done)
	}()
	if _, err := client.Write([]byte("hello\r\n\npartial")); err != nil {
		t.Fatal(err)
	}
	client.SetReadDeadline(time.Now().Add(20 * time.Millisecond))
	if n, err := client.Read(make([]byte, 1)); n != 0 || err == nil {
		t.Fatalf("mock replied: n=%d err=%v", n, err)
	}
	client.Close()
	select {
	case <-done:
	case <-time.After(time.Second):
		t.Fatal("handler did not close")
	}
	write.Close()
	output, err := io.ReadAll(read)
	read.Close()
	if err != nil {
		t.Fatal(err)
	}
	for _, expected := range []string{"[dsp:8210] connected from", `line: "hello"`, `line: ""`, `line: "partial"`, "closed (3 lines)"} {
		if !strings.Contains(string(output), expected) {
			t.Errorf("missing %q in %s", expected, output)
		}
	}
}

func TestEnvInt(t *testing.T) {
	t.Setenv("DSP_COUNT", "5")
	if value, err := envInt("DSP_COUNT", "3"); value != 5 || err != nil {
		t.Fatalf("got %d, %v", value, err)
	}
	t.Setenv("DSP_COUNT", "invalid")
	if _, err := envInt("DSP_COUNT", "3"); err == nil {
		t.Fatal("expected invalid configuration error")
	}
}
