# Grid Context Menu

## Meta

- **State:** Modified

## User Story

As a technician, I want to right-click in the grid to add, edit, or delete
buttons and to change the grid size, so that I can build the controls where I
see them.

## Description

In edit mode, a right-click in the grid opens a context menu at the mouse
pointer (see `ViewStructure.md`). On a button, it offers `Edit…`, `Delete…`,
`Add Button…`, and `Grid Size…`; elsewhere in the grid, `Add Button…` and
`Grid Size…`. Every entry is also reachable from the keyboard: `Edit` →
`Add Button` (F2 S1), `Edit` → `Grid Size…` (S1), and editing or deleting via
the button editor (F2 S2, F2 S3). In play mode, a right-click does nothing.

## Acceptance Criteria

- In edit mode, right-clicking a button opens the context menu at the mouse
  pointer.
- In edit mode, right-clicking the grid outside a button opens the context menu
  at the mouse pointer.
- The context menu of a button shows the entries `Edit…`, `Delete…`,
  `Add Button…`, and `Grid Size…`.
- The context menu outside a button shows the entries `Add Button…` and
  `Grid Size…`.
- `Edit…` opens the button editor for the right-clicked button (see F2 S2).
- `Delete…` asks for confirmation to delete the right-clicked button (see
  F2 S3).
- `Add Button…` opens the button editor for a new button (see F2 S1).
- `Grid Size…` opens the grid size dialog (see S1).
- Clicking outside the context menu closes it.
- Pressing `escape` closes the context menu.
- In play mode, right-clicking a button sends nothing.
- In play mode, right-clicking the grid opens no context menu.
