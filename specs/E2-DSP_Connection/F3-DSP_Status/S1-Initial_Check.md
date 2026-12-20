# Initial Check

## Meta

- **State:** Implemented

## User Story

As a technician, I want the application to check all DSPs after I set them up
and after a start, so that I know right away whether they can be reached.

## Description

The application sends a `reachability_check` (see `DspInterface.md`) to every
DSP of the show when the settings dialog is closed, when a show is opened, and
when the last show is restored on start. The results set the DSP status (see
S2). Nothing is sent to the DSP's command line. There is no periodic check.

## Acceptance Criteria

- Closing the settings dialog sends a `reachability_check` to every DSP.
- Opening a show sends a `reachability_check` to every DSP of that show.
- Restoring the last show on start sends a `reachability_check` to every DSP.
- The `reachability_check`s to all DSPs run in parallel.
- While its check is running, a DSP has the status `"checking"`.
- A DSP that accepts the connection within 2 seconds gets the status `"ok"`.
- A DSP that does not accept the connection within 2 seconds gets the status
  `"failed"` with the cause.
- A failed check shows an error message naming the DSP and the cause.
- No `reachability_check` is sent at any other time.
- The UI stays responsive while checking.
