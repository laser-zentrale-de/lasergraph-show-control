# DSP Connections

## Meta

- **State:** Adopted

## Problem

The technician needs the application to send commands to one or more
Lasergraph DSPs over the network. Today this is done with LG Control. Networks
at shows are unreliable: a DSP may be switched off, unreachable, or the laptop
may switch from Wi-Fi to LAN. The application must never crash or freeze in
these cases, and the operator must notice when a command did not reach a DSP.

## Proposed Solution

- The DSP settings (reached from the menu) contain the list of DSPs. The technician
  adds, edits, and removes DSPs (name, host, port). The port is prefilled with
  the default port `8210` and can be changed.
- The settings also contain DSP groups, like in LG Control: a named set of
  DSPs. Buttons target a group (see I2).
- Sending is one-way: for every send, the application opens a new TCP
  connection to each target DSP, writes the command lines, and closes the
  connection. There is no permanent connection.
- Sending runs in the background, one DSP independently of the others. A
  failing or slow DSP never blocks the UI or the other DSPs.
- If a DSP cannot be reached or a write fails or times out, the application
  shows a non-blocking error message naming the DSP and keeps running.
- A status dot in the main window shows the result of the latest check or send
  per DSP:
  - **Initial check:** When the technician leaves the settings, and on
    application start (after the last state is restored), the application
    briefly opens and closes a TCP connection to each DSP. Nothing is sent.
  - **On every send:** The result of the send updates the status of each
    target DSP.
  - The dot is green when the latest result of every DSP is OK, and red as soon
    as the latest result of any DSP failed. It turns green again once every DSP
    has succeeded again.
- Clicking the dot opens a popover listing every DSP with its latest result;
  for a failed DSP, it shows the error and when it occurred.

## Scope

- **In Scope:** Managing a list of DSPs and DSP groups; one-way sending over a
  new TCP connection per send; per-DSP error messages on failure; initial
  reachability check; status dot and per-DSP popover based on the latest
  results.
- **Out of Scope:** Permanent connections; periodic background checks; reading
  responses or state from the DSP; automatic discovery of DSPs on the network.

## Impact on the Existing Project

- **Specs:** New epic (e.g. `specs/E1-DSP_Connection/`).
- **Data Model:** New entities `Dsp` (`name`, `host`, `port`) and `DspGroup`
  (`name`, list of DSPs); stored in the show file (see I3).
- **Views and Actions:** DSP settings view with DSP list and groups, reached
  from the menu; status indicator with per-DSP popover and an area for
  non-blocking messages in the main window. The dot is green when everything
  is OK and red otherwise (`harness/ui-ux-guidelines.md`, "DSP status").
- **DSP Interface:** Text command lines over TCP, default port `8210` (see
  "Findings: Command Protocol" below).
- **Live-Show Safety:** Unreachable DSPs and network changes are handled per
  send with a 2 s timeout and error messages; nothing is held open that could
  hang. A green dot only means the latest check or send succeeded, not that the
  DSP is reachable right now or executed the command.
- **Source Code:** No `src/` yet; new modules `src/dsp/` and `src/model/`.
- **To verify on a real DSP:** The DSP tolerates a connection that is opened
  and closed without sending anything (initial check).

## Findings: Command Protocol

Reference: [lasergraph-timecode-importer](https://github.com/laser-zentrale-de/lasergraph-timecode-importer)
(`src/sender.rs`, `src/cli.rs`), an unofficial Rust tool that remote-controls
the DSP.

- **Transport:** Plain TCP to the DSP's remote port, default `8210`.
- **Format:** Each command is a line of text terminated by `\n`. It is the same
  as typing the command on the DSP's command line and pressing Enter. An empty
  line is a plain Enter (e.g. to confirm or leave an input).
- **Examples:** `root` (back to the main screen), `edit`, `film1`, `script1`,
  `insert entry 5`, `insert 0:01:10,04 entry 5`.
- **One-way:** The DSP sends nothing back that the tool uses. A successful send
  only means the bytes were written, not that the DSP executed the command.
- **Pacing:** The tool waits 100 ms between commands "to prevent the DSP from
  crashing".
- **Connection lifetime:** One connection per run, closed afterwards.

## Decisions

- 2026-12-19: Several DSPs can be configured; a send goes to several DSPs in
  parallel.
- 2026-12-19: Connection failures never crash or freeze the application.
- 2026-12-19: Each DSP uses the default port `8210` unless the technician
  changes it in the settings.
- 2026-12-19: Commands are sent as text lines over TCP, as in
  lasergraph-timecode-importer.
- 2026-12-19: A new TCP connection is opened for every send and closed
  afterwards; communication is one-way.
- 2026-12-19: If sending to one DSP fails or times out, an error message names
  that DSP; the command is still sent to the other DSPs.
- 2026-12-19: DSPs and groups are stored in the show file (see I3).
- 2026-12-19: DSP groups are defined in the settings, like in LG Control.
- 2026-12-19: A true connection status is not possible with the one-way
  protocol. Instead, the status dot shows the latest result per DSP: an initial
  check (open and close a TCP connection) when leaving the settings and on
  start, then the result of every send. Green when all latest results are OK,
  red otherwise; the popover shows which DSP failed last and why.
- 2026-12-19: No periodic background check.
- 2026-12-19: Connect and write each time out after at most 2 s per DSP.

## Open Points

- None.

## Resulting Specs

- `specs/E1-App_Shell/`
- `specs/E2-DSP_Connection/`
