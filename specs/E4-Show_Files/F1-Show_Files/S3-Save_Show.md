# Save Show

## Meta

- **State:** Implemented

## User Story

As a technician, I want to save the show to a file of my choice, so that I can
keep one file per show and edit it as plain text if needed.

## Description

`File` → `Save` (`secondary-s`) writes the show to its file. `File` →
`Save As…` (`secondary-shift-s`) asks for a new file and writes the show there.
A show without a file is saved with `Save As…`. The format is defined in
`DataStructure.md`.

## Acceptance Criteria

- `File` → `Save` writes the show to its file.
- Pressing `secondary-s` writes the show to its file.
- `File` → `Save` on a show without a file opens the `Save As…` file dialog.
- `File` → `Save As…` opens a file dialog.
- Pressing `secondary-shift-s` opens the `Save As…` file dialog.
- `Save As…` appends `.lgshow` to a file name without that extension.
- `Save As…` writes the show to the selected file.
- After `Save As…`, the selected file is the show's file.
- After `Save As…`, the file path is stored as `last_show_path`.
- The saved file matches the format in `DataStructure.md`.
- The saved file contains every button with its `row` and `column`.
- A saved file opens again with identical content (see S2).
- After saving, the show has no unsaved changes.
- A file that cannot be written shows an error message naming the file and the
  cause.
- A file that cannot be written keeps the unsaved changes.
- Writing the file does not block the UI.
- An interrupted write never leaves a partially written show file.
