# Rename Show

## Meta

- **State:** Implemented

## User Story

As a technician, I want to give the show a name, so that I can tell shows
apart in the window and in the file.

## Description

The field `name` on the tab `Show` of the settings dialog (see
`specs/E2-DSP_Connection/ViewStructure.md`) sets the show name. The name is
stored in the show file and is independent of the file name.

## Acceptance Criteria

- The tab `Show` shows the field `name` with the current show name.
- The field `name` is required.
- The field `name` accepts 1 to 80 characters.
- An invalid name shows a message naming the problem next to the field.
- A valid name is shown in the header.
- A valid name is shown in the window title.
- Changing the name does not rename the show file.
