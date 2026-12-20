# Create Button

## Meta

- **State:** Implemented

## User Story

As a technician, I want to add buttons with a label, commands, a color, and a
target group, so that I can build the controls for a show.

## Description

In edit mode, clicking an empty cell opens the button editor for a new button
in that cell (see `ViewStructure.md`); so does `Add Button…` in the context menu
of an empty cell (see F1 S3). `Edit` → `Add Button` (`secondary-b`) opens it for
the first empty cell, counted row by row from the top left. `Save` creates the
button in its cell.

## Acceptance Criteria

- In edit mode, clicking an empty cell opens the button editor for a new button
  in that cell.
- In edit mode, `Edit` → `Add Button` opens the button editor for a new button
  in the first empty cell, counted row by row from the top left.
- In edit mode, pressing `secondary-b` opens the button editor for a new button
  in the first empty cell.
- If the grid has no empty cell, `Edit` → `Add Button` shows a message that the
  grid is full and opens no editor.
- In play mode, `Edit` → `Add Button` is disabled.
- In play mode, pressing `secondary-b` does nothing.
- The field `group` of a new button is preset to `All`.
- The field `color` of a new button is preset to the theme's `primary` color.
- The field `group` offers `All` and every group of the show.
- The field `label` is required.
- The field `label` accepts 1 to 40 characters.
- The field `commands` requires at least one line.
- The field `commands` accepts at most 100 lines.
- The field `commands` accepts lines of up to 255 characters.
- The field `commands` accepts empty lines.
- An invalid field shows a message naming the problem next to the field.
- `Save` is disabled while a field is invalid.
- `Save` creates the button in its cell and closes the editor.
- `Save` does not move any other button.
- `Cancel` closes the editor without adding a button.
- Pressing `escape` closes the editor without adding a button.
