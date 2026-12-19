# Delete Button

## Meta

- **State:** Modified

## User Story

As a technician, I want to delete buttons I no longer need, so that the grid
only contains the controls for the show.

## Description

The button editor of an existing button has a `Delete` button. After a
confirmation, the button is removed and the following buttons move up.

## Acceptance Criteria

- The button editor of an existing button shows the button `Delete`.
- The button editor of a new button does not show the button `Delete`.
- `Delete` asks for confirmation, naming the button's `label`.
- Confirming removes the button and closes the editor.
- Declining keeps the button and the editor open.
- After deleting, the following buttons keep their order.
