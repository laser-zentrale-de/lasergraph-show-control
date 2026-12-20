# Unsaved Changes

## Meta

- **State:** Implemented

## User Story

As a technician, I want to be warned before unsaved changes are lost, so that
I do not lose work when auto-save is off or the show has no file yet.

## Description

Before `New`, `Open…`, or quitting (`File` → `Quit`, `secondary-q`, or closing
the window), the application asks what to do if the show has unsaved changes
(see `ViewStructure.md`).

## Acceptance Criteria

- The window title shows `•` after the show name while there are unsaved
  changes.
- The header shows `•` after the show name while there are unsaved changes.
- `File` → `Quit` quits the application.
- Pressing `secondary-q` quits the application.
- With unsaved changes, `New` first opens the unsaved changes dialog.
- With unsaved changes, `Open…` first opens the unsaved changes dialog.
- With unsaved changes, quitting first opens the unsaved changes dialog.
- With unsaved changes, closing the window first opens the unsaved changes
  dialog.
- The dialog names the show.
- `Save` saves the show (see S3) and then continues.
- If saving fails or is cancelled, the action does not continue.
- `Don't Save` continues without saving.
- `Cancel` closes the dialog and does not continue.
- Without unsaved changes, `New`, `Open…`, and quitting do not ask.
