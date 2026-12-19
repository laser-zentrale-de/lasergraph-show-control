# Reorder Buttons

## Meta

- **State:** Modified

## User Story

As a technician, I want to change the order of the buttons, so that related
buttons are next to each other.

## Description

In edit mode, the technician drags a button to a new position in the grid. The
other buttons shift to make room; the order is kept row by row.

## Acceptance Criteria

- In edit mode, a button can be dragged to another position in the grid.
- While dragging, the target position is visible.
- Dropping a button moves it to the target position.
- Dropping a button shifts the buttons between its old and new position by one.
- Dropping a button outside the grid keeps the order unchanged.
- In play mode, buttons cannot be dragged.
