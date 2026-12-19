# Open Show

## Meta

- **State:** Modified

## User Story

As a technician, I want to open a saved show file, so that I can continue with
the setup of an earlier show.

## Description

`File` → `Open…` (`secondary-o`) opens a file dialog. The selected show file
replaces the current show. If the current show has unsaved changes, the
application asks first (see S6). After opening, the DSPs are checked (see
`specs/E2-DSP_Connection/F3-DSP_Status/S1-Initial_Check.md`).

## Acceptance Criteria

- `File` → `Open…` opens a file dialog.
- Pressing `secondary-o` opens a file dialog.
- The file dialog shows `.lgshow` files.
- Opening a valid show file shows its `name`, DSPs, groups, grid, and buttons.
- Opening a show file stores its path as `last_show_path`.
- Cancelling the file dialog keeps the current show.
- A file that is not valid TOML is not opened.
- A file with an invalid field is not opened.
- A file with a reference to a missing DSP or group is not opened.
- A file with a higher `version` than supported is not opened.
- A file that is not opened shows an error message naming the file and the
  cause.
- A file that is not opened keeps the current show unchanged.
- A file with unknown fields is opened; the unknown fields are ignored.
- After opening, the application is in play mode.
- Reading the file does not block the UI.
