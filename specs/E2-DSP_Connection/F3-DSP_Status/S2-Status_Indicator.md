# Status Indicator

## Meta

- **State:** Implemented

## User Story

As an operator, I want a green or red light that shows whether the latest
check or send reached every DSP, and to see which DSP failed, so that I notice
problems at a glance.

## Description

The header shows a dot with the overall DSP status. It reflects the latest
result per DSP from the initial check (S1) and from every send (F2 S1).
Clicking it opens a popover with the status of every DSP (see
`ViewStructure.md`).

## Acceptance Criteria

### Dot

- The dot is green when the status of every DSP is `"ok"`.
- The dot is red when the status of at least one DSP is `"failed"`.
- The dot is muted when no DSP has the status `"failed"` and at least one DSP
  has the status `"unknown"` or `"checking"`.
- The dot is muted when the show has no DSPs.
- A successful send to a DSP sets its status to `"ok"`.
- A failed send to a DSP sets its status to `"failed"` with the cause and the
  time.
- The dot turns green again once every DSP has the status `"ok"`.
- A DSP that a send did not target keeps its status.
- A change of the dot does not move other elements of the header.

### Popover

- Clicking the dot opens the status popover.
- The popover lists every DSP with its `name`, `ip_address`, and `port`.
- The popover shows the status of every DSP.
- For a DSP with the status `"failed"`, the popover shows the cause.
- For a DSP with the status `"failed"`, the popover shows the time of the
  failure.
- Clicking outside the popover closes it.
- Pressing `escape` closes the popover.
