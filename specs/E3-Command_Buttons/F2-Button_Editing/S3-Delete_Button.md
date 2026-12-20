# Delete Button

## Meta

- **State:** Implemented

## User Story

As a technician, I want to delete buttons I no longer need, so that the grid
only contains the controls for the show.

## Description

The button editor of an existing button has a `Delete` button. After a
confirmation, the button is removed and its cell becomes empty. Other buttons
stay in their cells.

## Acceptance Criteria

- The button editor of an existing button shows the button `Delete`.
- The button editor of a new button does not show the button `Delete`.
- `Delete` asks for confirmation, naming the button's `label`.
- Confirming removes the button and closes the editor.
- Declining keeps the button and the editor open.
- After deleting, the button's cell is empty.
- After deleting, every other button stays in its cell.
