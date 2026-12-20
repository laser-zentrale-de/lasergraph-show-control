# Messages

## Meta

- **State:** Implemented

## User Story

As an operator, I want errors and confirmations to appear without
interrupting me, so that I can keep running the show.

## Description

Errors (e.g. a DSP could not be reached) and success confirmations (e.g. the
show was saved automatically) appear in the message area at the bottom right of
the main window, on top of the button grid. They never block the main view.

## Acceptance Criteria

### Error Messages

- An error message names its cause.
- An error message is shown in the `danger` color.
- An error message disappears by itself after 2 seconds.
- Every error message has a close button that closes it earlier.
- Several error messages are shown at the same time, newest at the bottom.
- An error message does not take keyboard focus.
- An error message does not open a modal dialog.

### Success Messages

- A success message is shown in the `success` color.
- A success message disappears by itself after 2 seconds.
- A new success message replaces a visible success message of the same kind.
- A success message does not take keyboard focus.

### Pointer Input

- Clicking a message does not press a command button below it.
