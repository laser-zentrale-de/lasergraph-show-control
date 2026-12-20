# Grid Layout

## Meta

- **State:** Implemented

## User Story

As a technician, I want a fixed grid of cells in which I place each button
exactly where I want it, so that the operator finds every control at a fixed
place, with gaps where I want them.

## Description

The grid has `columns` × `rows` cells (see `DataStructure.md`). Each button
sits in its own cell; cells without a button stay empty. In edit mode, empty
cells are visible as muted placeholders, so the technician sees where buttons
can be added (see F2 S1). In play mode, empty cells are invisible and do
nothing.

The technician sets `columns` and `rows` in edit mode in the grid size dialog,
opened by `Edit` → `Grid Size…` (`secondary-g`) or from the grid context menu
(see S3 and `ViewStructure.md`). The size can be changed at any time, as long as
no button would lose its cell.

Cells divide the visible grid area evenly but never get smaller than 96 × 44
logical pixels. If the cells do not fit, the grid scrolls horizontally and
vertically; buttons are never moved to other cells.

## Acceptance Criteria

### Cells

- The grid has `columns` cells per row.
- The grid has `rows` rows of cells.
- Each button is shown in the cell given by its `row` and `column`.
- A cell without a button is empty.
- In edit mode, every empty cell is visible as a muted placeholder.
- In play mode, empty cells are invisible.
- In play mode, clicking an empty cell does nothing.
- An empty show in play mode shows a hint how to add buttons.

### Size

- Each cell's width is the visible grid width divided by `columns`.
- Each cell's height is the visible grid height divided by `rows`.
- No cell is narrower than 96 logical pixels.
- No cell is lower than 44 logical pixels.
- A button fills its cell.
- If the cells do not fit next to each other, the grid scrolls horizontally.
- If the rows do not fit below each other, the grid scrolls vertically.
- A smaller window never moves a button to another cell.
- No button is clipped or hidden when the window or the grid becomes smaller;
  it can be reached by scrolling.

### Grid Size Dialog

- In edit mode, `Edit` → `Grid Size…` opens the grid size dialog.
- In edit mode, pressing `secondary-g` opens the grid size dialog.
- In play mode, `Edit` → `Grid Size…` is disabled.
- In play mode, pressing `secondary-g` does nothing.
- The grid size dialog shows the current `columns` and `rows`.
- The field `columns` accepts values from 1 to 12.
- The field `rows` accepts values from 1 to 12.
- A new show has 4 `columns` and 4 `rows`.
- A valid change of `columns` or `rows` is applied to the grid right away.
- Increasing `columns` or `rows` keeps every button in its cell.
- Reducing `columns` below the `column` of a button shows a message naming the
  problem and does not change the grid.
- Reducing `rows` below the `row` of a button shows a message naming the
  problem and does not change the grid.
- An invalid value shows a message naming the problem next to the field.
- An invalid value does not change the grid.
- `Close` closes the grid size dialog.
- Pressing `escape` closes the grid size dialog.
- The settings dialog does not show `columns` or `rows`.

### Buttons

- Each button shows its `label`.
- Each button is filled with its `color`.
- The `label` text color is chosen automatically so that it has a contrast of at
  least 4.5 : 1 to the button's `color`.
- All buttons show their `label` in the same text size.
- The `label` text size grows and shrinks with the button size: it is 35 % of
  the button height, at most 48 and at least 14 logical pixels.
- If the longest `label` takes more than 80 % of its button's inner width, the
  text size of all buttons shrinks until it fits, but not below 14 logical
  pixels.
- A `label` that does not fit at 14 logical pixels is truncated with an
  ellipsis.
- In play mode, a button is slightly highlighted while the pointer is over it.
