# Window Layout

## Meta

- **State:** Implemented

## User Story

As an operator, I want a clear, stable main window that adapts to its size, so
that I can use the application on a laptop, a small touchscreen, or a large
monitor.

## Description

The main window consists of the menu bar, the header, the button grid, and the
message area (see `ViewStructure.md`). The layout adapts to the window size
without clipping or overlapping.

## Acceptance Criteria

- The main window shows the menu bar.
- The main window shows the header.
- The header shows the show name.
- The window title shows the show name.
- The button grid fills the space below the header.
- The window cannot be made smaller than 640 × 480 logical pixels.
- At 640 × 480, the menu bar, the header, and the button grid are fully
  visible.
- At 1920 × 1080, the button grid uses the full width of the window.
- Resizing the window does not clip or overlap the header content.
- The DSP status indicator stays in the same place in the header when the
  window is resized.
