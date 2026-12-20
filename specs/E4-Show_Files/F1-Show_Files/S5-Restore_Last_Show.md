# Restore Last Show

## Meta

- **State:** Implemented

## User Story

As an operator, I want the application to open the last show on start, so
that I can continue right away after a restart.

## Description

On start, the application opens the show at `last_show_path` and then checks
the DSPs (see `specs/E2-DSP_Connection/F3-DSP_Status/S1-Initial_Check.md`). If
there is no last show or it cannot be opened, the application starts with a new
show.

## Acceptance Criteria

- On start, the show at `last_show_path` is opened.
- Without a `last_show_path`, the application starts with a new show (see S1).
- If the show at `last_show_path` cannot be opened, the application starts with
  a new show.
- If the show at `last_show_path` cannot be opened, an error message names the
  file and the cause.
- Unreadable application settings do not prevent the start; the defaults are
  used and an error message names the cause.
- The application starts in play mode.
