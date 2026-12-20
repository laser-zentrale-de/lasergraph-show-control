# New Show

## Meta

- **State:** Implemented

## User Story

As a technician, I want to start an empty show, so that I can set up a new
show from scratch.

## Description

`File` → `New` (`secondary-n`) replaces the current show with an empty show
that has no file yet. If the current show has unsaved changes, the application
asks first (see S6).

## Acceptance Criteria

- `File` → `New` creates a new show.
- Pressing `secondary-n` creates a new show.
- A new show has the `name` `Untitled Show`.
- A new show has no DSPs.
- A new show has no groups besides `All`.
- A new show has no buttons.
- A new show has 4 `columns` and 4 `rows`.
- A new show has no file until it is saved with `Save As…`.
- A new show is not saved automatically until it has a file (see S4).
- After `New`, the application is in play mode.
