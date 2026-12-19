# About Window

## Meta

- **State:** Draft

## Problem

The technician and the operator cannot see which version of the application
is running. When reporting a problem or comparing two laptops before a show,
they need the exact version. The application also does not show who makes it:
the Laser-Zentrale brand appears only as the small stripe mark in the header.

## Proposed Solution

- A menu entry `About Lasergraph Show-Control` opens an About window.
- The About window shows the full Laser-Zentrale logo (stripes and lettering),
  the application name, and the application version.
- It closes with `escape` or a close button and is only opened by the user, so
  it never appears unexpectedly during a show.

## Scope

- **In Scope:** Menu entry, About window with full logo, application name, and
  version.
- **Out of Scope:** Update check, changelog, license texts of dependencies,
  partner logos, photos.

## Impact on the Existing Project

- **Specs:** New story, probably `specs/E1-App_Shell/F1-Main_Window/S3-About.md`
  (or a new feature `F3-About` in E1).
- **Data Model:** None; the version comes from the build (Cargo package
  version), nothing is persisted.
- **Views and Actions:** New menu entry and action in
  `specs/E1-App_Shell/ViewStructure.md` and `src/ui/`. Placement differs per
  platform (see Open Points). No keyboard shortcut is planned; the entry is
  reachable through the menu bar.
- **DSP Interface:** None.
- **Live-Show Safety:** A modal window is allowed only outside live operation
  (`harness/ui-ux-guidelines.md`, “Messages during a show”). The About window
  only opens on an explicit user request, so it cannot interrupt a show by
  itself; whether it should be modal is an open point.
- **Source Code:** `crates/lz-ui/assets/icons/logo-full.svg` is already in the
  repository. Its lettering uses `currentColor`, which renders black on the
  dark background when drawn as a colored image, and drawing it as a
  single-color icon would lose the stripe colors. `lz-ui` therefore needs a
  small logo component that sets the lettering to the theme's `foreground`
  and keeps the stripe colors. No new crate dependency.

## Decisions

- 2026-12-19: Use the full logo from the Laser-Zentrale website
  (`logo-full.svg`); photos and partner logos are not used in the application.

## Open Points

- Menu placement: macOS conventionally puts `About …` in the application menu;
  Linux and Windows usually use a `Help` menu, which does not exist yet.
- Further content: website link (`laser-zentrale.de`), copyright line, license
  (GPL-3.0), link to the source code?
- Modal dialog or separate small window?

## Resulting Specs

- …
