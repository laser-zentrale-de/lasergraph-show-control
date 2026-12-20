# Show Files

## Meta

- **State:** Adopted

## Problem

Setting up DSPs, groups, and buttons for a show takes time, and every show
needs its own setup. The user wants to keep one file per show, restore it after
a restart, and be able to read and edit it in a text editor.

## Proposed Solution

- Each show is stored in its own show file in a human-readable text format
  (TOML).
- A show file contains: the show name, the DSPs (name, host, port), the DSP
  groups, the button grid size (columns, rows), and the buttons with their
  position, label, command lines, color, and target group.
- The menu offers `New`, `Open`, `Save`, and `Save As` for show files.
- Auto-save: every change is saved to the current show file automatically.
  After each automatic save, a short success message is shown (like an error
  message, but green).
- A menu entry turns auto-save on or off. With auto-save off, the user saves
  manually.
- On start, the application opens the show file that was open last and runs the
  initial DSP check (see I1).
- Manual saving is always possible, also with auto-save on.

## Scope

- **In Scope:** One TOML file per show; new/open/save/save as; auto-save after
  every change with a success message; switching auto-save on/off; reopening
  the last show on start.
- **Out of Scope:** Syncing between computers; version history; merging show
  files.

## Impact on the Existing Project

- **Specs:** New epic (e.g. `specs/E3-Show_Files/`).
- **Data Model:** `Show` (`name`, DSPs, groups, grid size, buttons) containing
  `Dsp`, `DspGroup` (I1) and `CommandButton` (I2). Application settings (not in
  the show file): path of the last opened show, auto-save on/off. Show files
  written by older versions must stay loadable; the file contains a format
  version.
- **Views and Actions:** File menu entries `New`, `Open`, `Save`, `Save As`;
  menu entry to toggle auto-save; success message area shared with error
  messages.
- **DSP Interface:** None.
- **Live-Show Safety:** An unreadable, edited-by-hand, or invalid show file
  never crashes the application; it shows an error naming the file and the
  cause and keeps the current show. If the last show cannot be opened on start,
  the application starts with an empty show and shows an error.
- **Source Code:** New persistence code in `src/model/`; new dependencies
  `serde` and `toml`. Application settings in the platform's config folder.

## Decisions

- 2026-12-19: One show file per show, in TOML, so it can be edited as plain
  text.
- 2026-12-19: The show file contains the show name, DSPs (host, port, …),
  groups, and the buttons with their order. DSP addresses are part of the show,
  not of the application settings (replaces the earlier decision).
- 2026-12-19: Every change is saved automatically; manual saving is possible as
  well.
- 2026-12-19: Each automatic save shows a green success message.
- 2026-12-19: A menu entry turns auto-save off.
- 2026-12-19: On start, the last opened show is restored and the initial DSP
  check runs.
- 2026-12-19: Auto-save starts after the first `Save As` of a new show.
- 2026-12-19: The auto-save success message appears only briefly (about 2 s),
  disappears by itself, and rapid changes show only one message.
- 2026-12-19: Auto-save on/off is an application setting.
- 2026-12-19: With auto-save off, the application asks before `New`, `Open`,
  or quitting if there are unsaved changes.

## Open Points

- None.

## Resulting Specs

- `specs/E4-Show_Files/`
