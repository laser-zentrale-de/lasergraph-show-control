# Move Buttons

## Meta

- **State:** Implemented

## User Story

As a technician, I want to move a button to another cell, so that related
buttons are next to each other.

## Description

In edit mode, the technician drags a button to another cell. Dropped on an
empty cell, the button moves there. Dropped on another button, the two buttons
swap cells. No other button moves.

## Acceptance Criteria

- In edit mode, a button can be dragged to another cell.
- While dragging, the target cell is visible.
- Dropping a button on an empty cell moves it to that cell.
- Dropping a button on another button swaps the cells of the two buttons.
- Dropping a button does not move any other button.
- Dropping a button outside the grid keeps every button in its cell.
- In play mode, buttons cannot be dragged.
