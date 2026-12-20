# E4 Show Files — Data Structure

## Show File

One file per show, in [TOML](https://toml.io/), so it can be read and edited
in a text editor. Extension `.lgshow`, encoding UTF-8.

| Field     | Type                  | Required | Limits / Default                                               |
| --------- | --------------------- | -------- | -------------------------------------------------------------- |
| `version` | integer               | yes      | Format version; currently `1`                                  |
| `name`    | string                | yes      | 1–80 characters; default `Untitled Show`                       |
| `grid`    | table                 | yes      | `Grid` (see `specs/E3-Command_Buttons/DataStructure.md`)       |
| `dsps`    | array of tables       | no       | `Dsp` (see `specs/E2-DSP_Connection/DataStructure.md`); default empty |
| `groups`  | array of tables       | no       | `DspGroup` (see `specs/E2-DSP_Connection/DataStructure.md`); default empty |
| `buttons` | array of tables       | no       | `CommandButton` with its cell (see `specs/E3-Command_Buttons/DataStructure.md`); default empty |

### Example

```toml
version = 1
name = "Summer Show"

[grid]
columns = 6
rows = 4

[[dsps]]
name = "Stage Left"
ip_address = "192.168.1.100"
port = 8210

[[dsps]]
name = "Stage Right"
ip_address = "192.168.1.101"
port = 8210

[[groups]]
name = "Stage"
dsps = ["Stage Left", "Stage Right"]

[[buttons]]
label = "Intro"
commands = ["root", "film1"]
color = "#03a9f4"
group = "Stage"
row = 1
column = 1

[[buttons]]
label = "Blackout"
commands = ["root"]
color = "#e5484d"
group = "All"
row = 4
column = 6
```

### Validation on Open

A show file is valid only if every field matches its limits and every reference
resolves (a group's `dsps`, a button's `group`). Every button's cell lies
inside the grid, and no two buttons share a cell. An invalid file is not opened.

### Compatibility

- Files with a lower `version` are converted on open.
- Files with a higher `version` than the application supports are not opened.
- Unknown fields are ignored.

## Application Settings

Stored per user in the platform's configuration folder (e.g.
`~/.config/lasergraph-show-control/settings.toml` on Linux), not in the show
file.

| Field            | Type    | Required | Default                         |
| ---------------- | ------- | -------- | ------------------------------- |
| `last_show_path` | string  | no       | none                            |
| `auto_save`      | boolean | yes      | `true`                          |
| `theme`          | enum    | yes      | `"auto"`, `"dark"`, `"light"`; default `"dark"` (see E1 F4 S1) |
