# About Window

## Meta

- **State:** Implemented

## User Story

As a technician, I want to see the version of the running application and who
makes it, so that I can report problems precisely and find the source code and
license.

## Description

The menu entry `About Lasergraph Show-Control` opens the About dialog over the
main window: in the `Help` menu on Linux and Windows, in the application menu on
macOS (see `ViewStructure.md`). The dialog shows the full Laser-Zentrale logo,
the application name, the version, a copyright line, and links to the website,
the source code, and the license. Links open in the system's default browser.
The dialog closes with `escape` or its close button.

## Acceptance Criteria

### Menu

- The menu bar shows the menu `Help` on Linux and Windows.
- The menu `Help` shows the entry `About Lasergraph Show-Control`.
- On macOS, the application menu shows the entry `About Lasergraph Show-Control`.
- The entry `About Lasergraph Show-Control` is enabled in play mode.
- The entry `About Lasergraph Show-Control` is enabled in edit mode.
- The entry `About Lasergraph Show-Control` opens the About dialog.

### Content

- The About dialog shows the full Laser-Zentrale logo.
- The About dialog shows the text `Lasergraph Show-Control`.
- The About dialog shows the version of the running application in the format
  `Version {major}.{minor}.{patch}`.
- The About dialog shows a copyright line.
- The About dialog shows the license `GPL-3.0-or-later`.
- Activating the license opens the license text of the source repository in the
  default browser.
- Activating the link `laser-zentrale.de` opens `https://laser-zentrale.de` in
  the default browser.
- Activating the link `Source code` opens
  `https://github.com/laser-zentrale-de/lasergraph-show-control` in the default
  browser.

### Keyboard and Closing

- Every link in the About dialog can be focused with `tab`.
- Pressing `enter` on a focused link opens it.
- Pressing `escape` closes the About dialog.
- The close button closes the About dialog.
- After the About dialog closes, the main window has keyboard focus.
