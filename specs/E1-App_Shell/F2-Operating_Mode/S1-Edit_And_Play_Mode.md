# Edit and Play Mode

## Meta

- **State:** Modified

## User Story

As an operator, I want the buttons to be locked during a show, so that I
cannot change or delete them by accident.

## Description

The application is either in play mode or in edit mode. In play mode, command
buttons only send their commands. In edit mode, buttons can be added, edited,
deleted, and reordered (see E3 F2), and pressing a button does not send
anything. The mode is switched with the mode switch in the header, the menu
entry `Edit` → `Edit Mode`, or `secondary-e`.

## Acceptance Criteria

- The application starts in play mode.
- The header shows a mode switch.
- The mode switch shows the text `Edit Mode`.
- The mode switch is off in play mode.
- The mode switch is on in edit mode.
- Turning the mode switch on switches to edit mode.
- Turning the mode switch off switches to play mode.
- The menu entry `Edit` → `Edit Mode` toggles between play mode and edit mode.
- The menu entry `Edit` → `Edit Mode` is checked in edit mode.
- Pressing `secondary-e` toggles between play mode and edit mode.
- In edit mode, the button grid shows that it is editable (e.g. a visible
  edit frame).
- In edit mode, pressing a command button does not send any message to a DSP.
- In play mode, the menu entry `Edit` → `Add Button` is disabled.
- Switching the mode does not move the button grid.
