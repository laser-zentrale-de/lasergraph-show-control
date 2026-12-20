#!/usr/bin/env python3
"""Mock Lasergraph DSPs for manual testing.

Listens on DSP_COUNT consecutive TCP ports starting at DSP_PORT (default
8210) and logs every connection and every received line, like a DSP's
command line would receive them (see specs/E2-DSP_Connection/DspInterface.md).
Never writes anything back.
"""

import asyncio
import os
from datetime import datetime

BASE_PORT = int(os.environ.get("DSP_PORT", "8210"))
COUNT = int(os.environ.get("DSP_COUNT", "3"))
HOST = os.environ.get("DSP_HOST", "0.0.0.0")


def log(port: int, message: str) -> None:
    time = datetime.now().strftime("%H:%M:%S.%f")[:-3]
    print(f"{time} [dsp:{port}] {message}", flush=True)


def handler(port: int):
    async def handle(reader: asyncio.StreamReader, writer: asyncio.StreamWriter):
        peer = "%s:%s" % writer.get_extra_info("peername")[:2]
        log(port, f"connected from {peer}")
        lines = 0
        try:
            while line := await reader.readline():
                lines += 1
                text = line.rstrip(b"\r\n").decode("utf-8", errors="replace")
                log(port, f"line: {text!r}")
        except ConnectionError as error:
            log(port, f"connection error: {error}")
        finally:
            writer.close()
        log(port, f"closed ({lines} lines)")

    return handle


async def main() -> None:
    servers = []
    for port in range(BASE_PORT, BASE_PORT + COUNT):
        servers.append(await asyncio.start_server(handler(port), HOST, port))
        log(port, f"listening on {HOST}:{port}")
    await asyncio.gather(*(server.serve_forever() for server in servers))


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        pass
