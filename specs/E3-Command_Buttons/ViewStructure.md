# E3 Command Buttons — View Structure

## Button Grid

The main area of the main window (see `specs/E1-App_Shell/ViewStructure.md`).

- Buttons in their order, row by row, at most `columns` per row.
- Each button shows its `label` on its `color`.
- Scrolls vertically when the buttons do not fit.
- Buttons are operated by mouse or touch only: not keyboard-focusable, no
  keyboard shortcuts (see `harness/ui-ux-guidelines.md`, "Command buttons").
- Empty show: a hint in the grid area how to add buttons (edit mode,
  `Add Button`).

## Button Editor

Modal dialog, edit mode only. Opened by `Edit` → `Add Button`
(`secondary-b`) or by clicking a button in edit mode.

| Field / Control | Type                                  |
| --------------- | ------------------------------------- |
| `label`         | Text input                            |
| `commands`      | Multi-line text input, one line each  |
| `color`         | Color picker                          |
| `group`         | Dropdown: `All` and the show's groups |
| `Save`          | Button                                |
| `Cancel`        | Button; `escape`                      |
| `Delete`        | Button, existing buttons only         |

## Grid Context Menu

Edit mode only. Opens at the mouse pointer on a right-click in the grid (see
F1 S3). Closes on choosing an entry, clicking outside, or `escape`.

| Right-click on        | Entries                                     |
| --------------------- | ------------------------------------------- |
| A button               | `Edit…`, `Delete…`, `Add Button…`, `Grid Size…` |
| The grid, not a button | `Add Button…`, `Grid Size…`                |

| Entry          | Action                                      | Defined in |
| -------------- | ------------------------------------------- | ---------- |
| `Edit…`        | Opens the button editor for that button     | F2 S2      |
| `Delete…`      | Asks to delete that button                  | F2 S3      |
| `Add Button…`  | Opens the button editor for a new button    | F2 S1      |
| `Grid Size…`   | Opens the grid size dialog                  | F1 S1      |

## Grid Size Dialog

Modal dialog, edit mode only. Opened by `Edit` → `Grid Size…`
(`secondary-g`) or by `Grid Size…` in the grid context menu.

| Field / Control | Type                     |
| --------------- | ------------------------ |
| `columns`       | Number input, 1–12       |
| `rows`          | Number input, 1–12       |
| `Close`         | Button; `escape`         |

Valid changes apply to the grid right away.
