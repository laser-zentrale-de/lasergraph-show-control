# E1 App Shell — View Structure

## Main Window

The single application window. Minimum size 640 × 480 logical pixels.

| Area        | Placement                   | Content                                                           |
| ----------- | --------------------------- | ----------------------------------------------------------------- |
| Menu bar    | Top                         | Menus `File`, `Edit`, `View`, `Show`, `Help` (see below)          |
| Header      | Below the menu bar          | Show name, mode switch (see F2), DSP status indicator (see E2 F3) |
| Button grid | Main area, fills the rest   | Command buttons (see E3)                                          |
| Messages    | Bottom right, over the grid | Non-blocking error and success messages (see F1 S2)               |

The window title shows the show name.

## Menus

`secondary` is GPUI's platform modifier: `cmd` on macOS, `ctrl` on Linux and
Windows.

| Menu   | Entry                           | Shortcut            | Defined in                 |
| ------ | ------------------------------- | ------------------- | -------------------------- |
| `File` | `New`                           | `secondary-n`       | E4 F1 S1                   |
| `File` | `Open…`                         | `secondary-o`       | E4 F1 S2                   |
| `File` | `Save`                          | `secondary-s`       | E4 F1 S3                   |
| `File` | `Save As…`                      | `secondary-shift-s` | E4 F1 S3                   |
| `File` | `Auto-Save`                     | —                   | E4 F1 S4 (checkable entry) |
| `File` | `Quit`                          | `secondary-q`       | E4 F1 S6                   |
| `Edit` | `Edit Mode`                     | `secondary-e`       | E1 F2 S1 (checkable entry) |
| `Edit` | `Add Button`                    | `secondary-b`       | E3 F2 S1                   |
| `Edit` | `Grid Size…`                    | `secondary-g`       | E3 F1 S1                   |
| `View` | `Theme` → `Auto`                | —                   | E1 F4 S1 (checkable entry) |
| `View` | `Theme` → `Dark`                | —                   | E1 F4 S1 (checkable entry) |
| `View` | `Theme` → `Light`               | —                   | E1 F4 S1 (checkable entry) |
| `Show` | `Settings…`                     | `secondary-,`       | E2 F1                      |
| `Help` | `About Lasergraph Show-Control` | —                   | E1 F3 S1                   |

On macOS, the menus are shown in the system menu bar. There, `About Lasergraph
Show-Control` is the first entry of the application menu instead of the `Help`
menu, and there is no `Help` menu.

## About Dialog

Opens over the main window (see F3 S1). Closes with `escape` or its close
button.

| Content          | Placement                             |
| ---------------- | ------------------------------------- |
| Logo             | Top, the full Laser-Zentrale logo     |
| Name and version | Below the logo                        |
| Copyright line   | Below name and version                |
| Links            | Bottom: website, source code, license |
