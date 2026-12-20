# Send Commands

## Meta

- **State:** Implemented

## User Story

As an operator, I want a button's command to reach all DSPs of its group, even
if one of them is unreachable, so that one failing DSP does not stop the show
on the others.

## Description

When a command button is pressed in play mode (see E3 F1 S2), its command lines
are sent to every DSP of its target group as `command_line` messages (see
`DspInterface.md`). Each DSP gets its own new connection. Failures are reported
per DSP and update the DSP status (see F3).

## Acceptance Criteria

- Pressing a button sends its command to every DSP of its target group.
- Pressing a button with the target group `All` sends its command to every DSP
  of the show.
- Each DSP receives the lines of the command in their order as `command_line`
  messages.
- Each DSP receives the lines over a new TCP connection.
- The connection to each DSP is closed after the last line.
- Two consecutive lines are sent at least 100 ms apart.
- The DSPs of a group are sent to in parallel.
- If connecting to a DSP does not succeed within 2 seconds, the send to that
  DSP fails.
- If writing a line to a DSP does not succeed within 2 seconds, the send to
  that DSP fails.
- If the send to a DSP fails, the remaining lines are not sent to that DSP.
- If the send to one DSP fails, the other DSPs of the group still receive the
  full command.
- A failed send shows an error message naming the DSP and the cause (see E1 F1
  S2).
- A successful send shows no message.
- The UI stays responsive while sending.
- A send to a group without DSPs sends nothing and shows an error message
  naming the empty group.
