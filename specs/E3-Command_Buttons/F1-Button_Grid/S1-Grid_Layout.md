# Grid Layout

## Meta

- **State:** Implemented

## User Story

As an operator, I want the buttons in a fixed grid that I can size, and that
re-arranges itself on a smaller window, so that I can use the same show on
different screens.

## Description

The buttons are shown in their order, row by row. The technician sets the
number of `columns` and `rows` on the tab `Show` of the settings dialog (see
`DataStructure.md`). If the window is too narrow for the configured columns,
the grid uses fewer columns and keeps the button order. If the buttons do not
fit, the grid scrolls vertically.

## Acceptance Criteria

- The buttons are shown in their order, row by row.
- A row has at most `columns` buttons.
- The field `columns` accepts values from 1 to 12.
- The field `rows` accepts values from 1 to 12.
- A new show has 4 `columns` and 4 `rows`.
- Each button's height is the visible grid height divided by `rows`.
- No button is lower than 44 logical pixels.
- No button is narrower than 96 logical pixels.
- If `columns` buttons do not fit next to each other at 96 logical pixels,
  the grid shows as many columns as fit.
- The grid always shows at least one column.
- Reducing the number of columns keeps the button order.
- No button is clipped or hidden when the window or the grid becomes smaller.
- If the buttons do not fit in the visible grid, the grid scrolls vertically.
- Each button shows its `label`.
- Each button is filled with its `color`.
- The `label` text color is chosen automatically so that it has a contrast of at
  least 4.5 : 1 to the button's `color`.
- A `label` that does not fit is truncated with an ellipsis.
- An empty show shows a hint how to add buttons.
