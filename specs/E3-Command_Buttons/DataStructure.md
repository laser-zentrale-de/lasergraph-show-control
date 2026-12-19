# E3 Command Buttons — Data Structure

Buttons and the grid size are part of the show and stored in the show file (see
`specs/E4-Show_Files/DataStructure.md`).

## CommandButton

A button that sends a command to a group of DSPs.

| Field      | Type            | Required | Limits / Default                                                      |
| ---------- | --------------- | -------- | --------------------------------------------------------------------- |
| `label`    | string          | yes      | 1–40 characters                                                       |
| `commands` | list of strings | yes      | 1–100 lines; each line 0–255 characters, no line breaks               |
| `color`    | string          | yes      | Format `#rrggbb` (hex); default: the theme's `primary` color          |
| `group`    | string          | yes      | `All` or the `name` of an existing `DspGroup`; default `All`          |

The order of the buttons is the order in the show file; it defines the order in
the grid.

## Grid

| Field     | Type    | Required | Limits / Default |
| --------- | ------- | -------- | ---------------- |
| `columns` | integer | yes      | 1–12; default 4  |
| `rows`    | integer | yes      | 1–12; default 4  |

`columns` is the maximum number of columns. `rows` sets the button height: the
visible grid area is divided into `rows` rows.
