# Mock DSP

Simulates one or more Lasergraph DSPs for testing the application without
hardware. Listens on `DSP_COUNT` consecutive TCP ports starting at `DSP_PORT`
(default `8210`, `8211`, `8212`) and logs every connection and every received
command line. It never answers, like a real DSP.

## Run with Docker

```sh
cd tools/mock-dsp
docker compose up --build
```

For more DSPs, change `DSP_COUNT` and the port range in `compose.yaml`
(e.g. `5` and `8210-8214:8210-8214`).

## Run without Docker

Requires Go 1.24 or newer; no external dependencies.

```sh
cd tools/mock-dsp
DSP_COUNT=3 go run .
```

Configuration: `DSP_HOST` defaults to `0.0.0.0`, `DSP_PORT` to `8210`, and
`DSP_COUNT` to `3`. Stop with Ctrl+C.

Run tests with `go test ./...` from `tools/mock-dsp`.

## In the application

Add one DSP per port, e.g. IP address `127.0.0.1`, ports `8210`, `8211`, `8212`. Stop
the mock (or leave a port out of the range) to test an unreachable DSP.
