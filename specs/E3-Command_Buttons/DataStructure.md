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
| `row`      | integer         | yes      | 1 to the grid's `rows`; 1 is the top row                              |
| `column`   | integer         | yes      | 1 to the grid's `columns`; 1 is the left column                       |

`row` and `column` are the button's cell in the grid. No two buttons share a
cell; cells without a button stay empty. The order of the buttons in the show
file has no meaning.

## Grid

| Field     | Type    | Required | Limits / Default |
| --------- | ------- | -------- | ---------------- |
| `columns` | integer | yes      | 1–12; default 4  |
| `rows`    | integer | yes      | 1–12; default 4  |

The grid has `columns` × `rows` cells. Each cell is the visible grid width
divided by `columns` wide and the visible grid height divided by `rows` high,
but at least 96 × 44 logical pixels.
