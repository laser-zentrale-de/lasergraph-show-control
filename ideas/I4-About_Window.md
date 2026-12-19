# About Window

## Meta

- **State:** Adopted

## Problem

The technician and the operator cannot see which version of the application
is running. When reporting a problem or comparing two laptops before a show,
they need the exact version. The application also does not show who makes it,
where to find more information, or under which license it is published: the
Laser-Zentrale brand appears only as the small stripe mark in the header.

## Proposed Solution

- A menu entry `About Lasergraph Show-Control` opens the About dialog:
  - on Linux and Windows in a new menu `Help`, after `Show`;
  - on macOS in the application menu, as is conventional there (no `Help`
    menu on macOS).
- The About dialog opens over the main window and shows:
  - the full Laser-Zentrale logo (stripes and lettering);
  - the application name `Lasergraph Show-Control`;
  - the version of the running application (e.g. `Version 0.1.0`);
  - a copyright line (e.g. `© 2026 Laser-Zentrale`);
  - the license `GPL-3.0-or-later`, linked to the license text in the source
    repository;
  - a link `laser-zentrale.de` to <https://laser-zentrale.de>;
  - a link `Source code` to
    <https://github.com/laser-zentrale-de/lasergraph-show-control>.
- Links open in the system's default browser.
- The dialog closes with `escape` or its close button; keyboard focus then
  returns to the main window.
- The dialog is available in play mode and in edit mode. It only opens on an
  explicit user request, so it never appears unexpectedly during a show.

## Scope

- **In Scope:** Menu entry, About dialog with full logo, application name,
  version, copyright line, license, website link, and source code link.
- **Out of Scope:** Update check, changelog, license texts of dependencies,
  partner logos, photos.

## Impact on the Existing Project

- **Specs:** New feature with one story,
  `specs/E1-App_Shell/F3-About/S1-About_Window.md`. `specs/E1-App_Shell/ViewStructure.md`
  gets the menu `Help` (Linux, Windows), the macOS application menu entry, and
  the About dialog.
- **Data Model:** None; the version comes from the build (Cargo package
  version), nothing is persisted.
- **Views and Actions:** New action and menu entry in `src/ui/`; the About
  dialog as a GPUI Kit dialog in `src/ui/`. No keyboard shortcut; the entry is
  reachable through the menu bar, the links and the close button by `tab`.
  `Help` adds a fourth menu to the in-window menu bar; it still fits at
  640 × 480.
- **DSP Interface:** None.
- **Live-Show Safety:** Modal, but only opened by an explicit user request; it
  does not take part in live operation. Error and success messages keep
  appearing while it is open.
- **Source Code:** `crates/lz-ui/assets/icons/logo-full.svg` is already in the
  repository. Its lettering uses `currentColor`, which renders black on the
  dark background when drawn as a colored image, and drawing it as a
  single-color icon would lose the stripe colors. `lz-ui` therefore gets a
  small logo component that draws the lettering in the theme's `foreground`
  and keeps the stripe colors. The links use the GPUI Kit `Link` component
  (external URLs). GPUI Kit's styled `Link` is not keyboard-focusable, so
  `lz-ui` gets a small external link component on top of the focusable Base
  `Link`. No new crate dependency.

## Decisions

- 2026-12-19: Use the full logo from the Laser-Zentrale website
  (`logo-full.svg`); photos and partner logos are not used in the application.
- 2026-12-19: Menu placement follows platform conventions: `Help` menu on
  Linux and Windows, application menu on macOS.
- 2026-12-19: Content besides logo, name, and version: copyright line, link to
  the website, license, and link to the source code on GitHub.
- 2026-12-19: The About window is a dialog over the main window that closes
  with `escape`, not a separate window — simpler, and it only opens on request.

## Open Points

- None. The stakeholder confirmed this version on 2026-12-19.

## Resulting Specs

- `specs/E1-App_Shell/F3-About/S1-About_Window.md`
- `specs/E1-App_Shell/ViewStructure.md` (menu `Help`, About dialog)
