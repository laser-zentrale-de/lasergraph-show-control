# Create Button

## Meta

- **State:** Modified

## User Story

As a technician, I want to add buttons with a label, commands, a color, and a
target group, so that I can build the controls for a show.

## Description

In edit mode, `Edit` → `Add Button` (`secondary-b`) opens the button editor
for a new button (see `ViewStructure.md`). `Save` adds the button at the end of
the grid.

## Acceptance Criteria

- In edit mode, `Edit` → `Add Button` opens the button editor.
- In edit mode, pressing `secondary-b` opens the button editor.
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
- `Save` adds the button at the end of the grid and closes the editor.
- `Cancel` closes the editor without adding a button.
- Pressing `escape` closes the editor without adding a button.
