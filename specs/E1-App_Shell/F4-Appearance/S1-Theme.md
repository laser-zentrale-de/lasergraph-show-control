# Theme

## Meta

- **State:** Implemented

## User Story

As an operator, I want to choose between a dark and a light theme, or let the
application follow the system, so that the screen fits the light conditions of
the venue or office.

## Description

`View` → `Theme` offers the options `Auto`, `Dark`, and `Light`; exactly one is
checked. `Dark` and `Light` use the respective Laser-Zentrale theme. `Auto`
follows the appearance of the operating system and switches as soon as the
system appearance changes. The choice is stored in the application settings
(`theme`, see `specs/E4-Show_Files/DataStructure.md`) and applies to the whole
application, not to a show.

## Acceptance Criteria

- The menu `View` contains the submenu `Theme`.
- The submenu `Theme` contains the entries `Auto`, `Dark`, and `Light`.
- The entry matching `theme` is checked.
- The other two entries are not checked.
- Without stored settings, `theme` is `"dark"`.
- Choosing `Dark` sets `theme` to `"dark"` and shows the dark theme.
- Choosing `Light` sets `theme` to `"light"` and shows the light theme.
- Choosing `Auto` sets `theme` to `"auto"` and shows the theme matching the
  system appearance.
- With `theme` `"auto"`, a change of the system appearance switches the theme
  without restart.
- With `theme` `"dark"` or `"light"`, a change of the system appearance does not
  switch the theme.
- `theme` is restored after restart.
- If the settings cannot be saved, an error message names the cause (see
  F1 S2); the chosen theme stays active.
