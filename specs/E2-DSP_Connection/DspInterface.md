# E2 DSP Connection — DSP Interface

Reference implementation: the unofficial tool
[lasergraph-timecode-importer](https://github.com/laser-zentrale-de/lasergraph-timecode-importer)
(`src/sender.rs`).

## Transport

- TCP to `ip_address`:`port` of the DSP (default port `8210`).
- One-way: the application writes and never reads from the connection.
- A new connection is opened for every send and every check, and closed
  afterwards. No connection is kept open.
- Connecting times out after 2 seconds.
- Writing a line times out after 2 seconds.
- Each DSP is handled independently and in parallel; a slow or unreachable DSP
  never delays the others.

## Messages

### `command_line`

One line of a button's command, as typed on the DSP's command line.

- Format: the line's text encoded as UTF-8, followed by `\n`.
- An empty line is sent as `\n` alone (a plain Enter on the DSP).
- The lines of one command are sent in order over one connection, with a pause
  of 100 ms between two lines.
- The connection is closed after the last line.
- Examples: `root`, `film1`, `insert entry 5`.

### `reachability_check`

Checks whether the DSP accepts a TCP connection.

- Open a connection and close it again without writing anything.
- OK if the connection was established within 2 seconds; failed otherwise.

## Result of a Send or Check

- **OK:** the connection was established and every line was written.
- **Failed:** connecting failed or timed out, or a write failed or timed out.
  The cause is kept as text (e.g. "connection refused", "timed out").

An OK result only means the bytes were written; the DSP sends no confirmation
that it executed the command.

## Assumptions to Verify on a Real DSP

- The DSP tolerates a `reachability_check` (a connection without data).
- The DSP accepts several connections from the same computer in quick
  succession.
- 100 ms between lines is enough for the DSP to process each line.
