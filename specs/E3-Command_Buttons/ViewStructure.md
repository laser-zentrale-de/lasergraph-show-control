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

## Grid Size

Fields `columns` and `rows` on the tab `Show` of the settings dialog (see
`specs/E2-DSP_Connection/ViewStructure.md`).
