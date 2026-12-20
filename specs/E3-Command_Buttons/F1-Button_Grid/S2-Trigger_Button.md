# Trigger Button

## Meta

- **State:** Implemented

## User Story

As an operator, I want to click or tap a button to send its command, so that I
can trigger DSP actions quickly during a show.

## Description

In play mode, clicking or tapping a command button sends its command to its
target group (see `specs/E2-DSP_Connection/F2-Sending/S1-Send_Commands.md`).
Buttons cannot be reached or triggered with the keyboard.

## Acceptance Criteria

- In play mode, clicking a button sends its command.
- In play mode, tapping a button on a touchscreen sends its command.
- A button shows a pressed state while it is pressed.
- A button shows a sending state while its command is being sent.
- While a button is sending, clicking it again sends nothing.
- A button can be triggered again after its send has finished for every DSP.
- Different buttons can send at the same time.
- In play mode, right-clicking a button sends nothing.
- A button cannot receive keyboard focus.
- No keyboard shortcut triggers a button.
- Pressing `tab` never moves focus to a button.
