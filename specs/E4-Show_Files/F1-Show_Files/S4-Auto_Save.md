# Auto-Save

## Meta

- **State:** Implemented

## User Story

As a technician, I want every change to be saved automatically, so that I do
not lose my setup if I forget to save or the application closes unexpectedly.

## Description

When `auto_save` is on and the show has a file, every change to the show is
written to its file automatically, and a short success message confirms it.
`File` → `Auto-Save` turns auto-save on or off for the whole application.

## Acceptance Criteria

- `File` → `Auto-Save` is checked when `auto_save` is `true`.
- `File` → `Auto-Save` toggles `auto_save`.
- `auto_save` is restored after restart.
- With `auto_save` on, a change to the show is written to its file.
- With `auto_save` on, changes made within 1 second are written together.
- With `auto_save` on, a show without a file is not written.
- With `auto_save` off, changes are not written until the user saves.
- An automatic save shows a success message (see E1 F1 S2).
- Several automatic saves within 2 seconds show a single success message.
- A failed automatic save shows an error message naming the file and the cause.
- A failed automatic save keeps the unsaved changes.
- Manual saving (see S3) works with `auto_save` on and off.
