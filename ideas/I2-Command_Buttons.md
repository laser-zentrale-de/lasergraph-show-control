# Command Buttons

## Meta

- **State:** Adopted

## Problem

During a show, the operator wants to trigger DSP actions with one click instead
of typing commands or operating the DSP directly. Which actions are needed
differs per show, so the buttons must be defined by the user, like in LG
Control.

## Proposed Solution

- The main window shows the buttons in a fixed grid. The number of columns and
  rows is set by the user. Buttons have an order and fill the grid row by row.
- The whole application is responsive, down to a minimum window size of
  640 × 480. When the window is too small for the configured columns, or the
  user reduces columns or rows, the buttons are re-arranged into fewer columns
  in their order, row by row; nothing is clipped or lost.
- If there are more buttons than fit, the grid scrolls vertically. `rows` sets
  the button height.
- Buttons are triggered by mouse click or touch only. They are not reachable
  with the keyboard and have no keyboard shortcuts.
- The application has an edit mode and a play mode. Buttons can only be
  created, edited, and deleted in edit mode; in play mode they only trigger
  their command.
- Each button has a label, a command, a target DSP group (see I1), and a color
  chosen by the user.
- Pressing a button sends its command lines in order, with a fixed pause of
  100 ms between lines, to every DSP in its target group (one new TCP
  connection per DSP, see I1).
- If sending to a DSP fails or times out, an error message names that DSP; the
  other DSPs of the group still receive the command.
- A built-in group `All` contains all configured DSPs, so a button sends to all
  DSPs without setting up groups.

## Scope

- **In Scope:** Edit mode and play mode; creating, editing, deleting, and
  triggering buttons; target group per button; user-selectable button color.
- **Out of Scope:** Feedback from the DSP on the button (e.g. "running" state);
  keyboard operation of buttons; cue lists, timecode, or MIDI/OSC triggers;
  access from a phone or browser (e.g. via a built-in web server) — possible as
  a later idea.

## Impact on the Existing Project

- **Specs:** New epic (e.g. `specs/E2-Command_Buttons/`).
- **Data Model:** New entity `CommandButton` (`label`, `command`, `color`,
  `group`, order); grid size (`columns`, `rows`); stored in the show file
  (see I3).
- **Views and Actions:** Button grid in the main window; button editor; grid
  size setting; switch between edit and play mode. Buttons are pointer/touch
  only; `harness/ui-ux-guidelines.md` ("Command buttons") and the cross-cutting
  keyboard requirement were adjusted for this. The label color on a
  user-chosen fill is picked automatically for contrast.
- **DSP Interface:** A button's command is one or more DSP command lines (text
  over TCP, see I1), sent in order with 100 ms between lines.
- **Live-Show Safety:** Accidental edits prevented by play mode. Free-text
  commands can do anything the DSP command line can (e.g. `root` may leave a
  running show); the user is responsible for the content. Multi-line commands
  may need a pause between lines (see I1, pacing). Sending to a group where some
  DSPs are unreachable must not block the others. Because sending is one-way,
  the application cannot confirm that a DSP executed a command.
- **Source Code:** New `src/ui/` views; uses the connections from I1.

## Decisions

- 2026-12-19: Buttons and their commands are defined by the user.
- 2026-12-19: The user can change the color of each button.
- 2026-12-19: A button targets a DSP group defined in the settings (like LG
  Control); the command is sent to all DSPs of that group.
- 2026-12-19: There is an edit mode and a play mode.
- 2026-12-19: A command is free text in DSP command-line syntax.
- 2026-12-19: A command can consist of several lines; they are sent in order
  with a fixed pause of 100 ms (configurable later, if needed).
- 2026-12-19: A failure on one DSP shows an error naming it; the other DSPs
  still receive the command.
- 2026-12-19: Pressing a button while it is still sending is ignored until the
  send has finished.
- 2026-12-19: Buttons are laid out in a fixed grid with user-set columns and
  rows.
- 2026-12-19: The application is responsive, so the window can be made
  smaller; minimum window size 640 × 480 (harness adjusted).
- 2026-12-19: Buttons are triggered by click or touch only; for now they are
  not reachable with the keyboard at all (harness adjusted).
- 2026-12-19: If the window or the configured grid becomes too small, the
  buttons are re-arranged instead of blocked or hidden.
- 2026-12-19: Re-arranging keeps the button order only (row by row);
  user-defined sections may follow as a later idea.
- 2026-12-19: If there are more buttons than fit, the grid scrolls vertically;
  `rows` sets the button height.

## Open Points

- None.

## Resulting Specs

- `specs/E1-App_Shell/F2-Operating_Mode/`
- `specs/E3-Command_Buttons/`
