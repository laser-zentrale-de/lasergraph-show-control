# UI/UX Guidelines — Harness

> **Scope:** Visual design system and UI rules for Lasergraph Show-Control, a
> desktop application built with GPUI Kit (`gpui-kit`, which bundles GPUI and
> `gpui-component`). Read this before creating or changing any view, component,
> or theme value. **Source of truth for values:** the `lz-ui` crate
> (`crates/lz-ui/`). This file explains _why_ and _how_; `lz-ui` holds the
> actual values.
>
> Not a spec. It does not describe user-visible behavior of views — that lives
> in `specs/`. It describes how everything should look and feel.

Keywords: **MUST** = required, **SHOULD** = default unless there is a written
reason, **MAY** = allowed when it helps.

---

## 1. Relation to the GPUI Kit guides

GPUI Kit ships normative guides as agent skills in `.agents/skills/`:

- `gpui-kit` — Coding Guides: components, state, actions, focus, theming,
  testing.
- `gpui-kit-design-guides` — Design Guides: layout, color roles, interaction
  states, overlays, interface language, review checklist.

They are the baseline for all UI work and **MUST** be followed. This document
only adds what is specific to Laser-Zentrale and to live show control. **Where
this document deviates from the GPUI Kit guides, this document wins**; every
deviation is stated explicitly here (e.g. dark by default, larger live targets).

---

## 2. Context and design principles

The application is used to control laser shows, often live, in a dark venue,
under time pressure. The operator looks at it between other tasks and must
understand the state at a glance and trigger the right action without
hesitation.

1. **Dark by default.** A dark UI does not glare in a dark venue and does not
   spill light onto the stage, so the dark theme is the default. A light theme
   exists for bright surroundings (office, daylight); the user chooses `Auto`
   (follow the system), `Dark`, or `Light` (see `specs/E1-App_Shell/F4-Appearance`).
   Every surface **MUST** work in both themes.
2. **State at a glance.** DSP status and the currently running show are
   readable from arm's length. State uses conventional colors (green = OK, red
   = failed); the details are available as text (e.g. in a popover).
3. **Fast and safe triggering.** Live actions have large targets for mouse and
   touch. Nothing unexpected (modal dialogs, focus jumps, layout shifts)
   happens while the operator is about to trigger something.
4. **Calm by default.** Few colors, few elements, generous spacing. Color
   carries meaning (primary action, state); brand colors are decorative only.
5. **Accessible by default.** Contrast, keyboard operation, and visible focus
   are part of the theme, not extras. _Exception:_ command buttons (see
   “Command buttons”).

---

## 3. The `lz-ui` design crate

`lz-ui` is the shared Laser-Zentrale design layer for all GPUI applications. It
lives in this repository as a workspace member (`crates/lz-ui/`) and will be
moved to its own repository once a second application uses it.

It contains:

- the Laser-Zentrale theme: the GPUI Kit theme values (colors, radius, fonts)
  and any additional application tokens;
- the embedded fonts and icons (logo, Open Sans, Montserrat);
- components that GPUI Kit does not provide (e.g. a DSP status indicator,
  command buttons);
- a re-export of `gpui-kit`, so every application uses the same GPUI and GPUI
  Kit versions. Applications depend on `lz-ui` only, not on `gpui-kit` directly.

Rules:

- `lz-ui` **MUST NOT** contain anything specific to one application (no DSP, no
  show-control domain types). If a component needs domain data, the application
  passes it in as plain values.
- Prefer a GPUI Kit component over a new `lz-ui` component; build one only when
  the kit has no suitable component (see “Components and composition” in the
  Design Guides).
- Application-specific views and compositions live in the application
  (`src/ui/`), not in `lz-ui`.

---

## 4. Theme

Views read colors and radii from `cx.theme()` by semantic role, as defined in
the GPUI Kit Coding and Design Guides. `lz-ui` registers a dark and a light
theme at startup and applies the dark one; the application switches between
them with `Theme::change`.

- Views **MUST NOT** contain raw colors (hex, `rgb`, `hsla`) or ad-hoc radii. If
  a semantic role is missing, add it to the theme in `lz-ui` first.
- Spacing and sizes use GPUI's rem-based helpers (`p_2()`, `gap_3()`,
  `text_sm()`), not `px(...)` values.
- **To re-theme** (e.g. new primary color): change the values in `lz-ui` only.
  Do not touch views.

### Color

The palette follows the Laser-Zentrale brand (laser-zentrale.de), so the
applications and the website look related. Roles are the GPUI Kit theme roles.
Both themes share `primary` and its foreground, so command buttons and
selection look the same in either theme.

#### Dark theme

| Role                        | Use                              | Value          | Contrast |
| --------------------------- | -------------------------------- | -------------- | -------- |
| `background`                | Window background                | `#0b0b10`      | —        |
| `foreground`                | Primary text                     | `#f5f7fa`      | 18.3 : 1 |
| `muted_foreground`          | Secondary text, labels           | `#b4bcc8`      | 10.3 : 1 |
| `primary`                   | Principal action fill, selection | `#03a9f4`      | fill     |
| Foreground on `primary`     | Text on primary fills            | `#04121c`      | 7.2 : 1  |
| Focus ring                  | Keyboard focus                   | `#54c2f3`      | ≥ 3 : 1  |
| `link`                      | Links to websites (= `primary`)  | `#03a9f4`      | 7.5 : 1  |
| `success`                   | Positive state (DSP status OK)   | `#5fd38a`      | 10.4 : 1 |
| `danger`                    | Failed state, error messages     | `#ff6b6b`      | 7.1 : 1  |
| `border`                    | Hairlines, panel edges           | white 14 %     | deco     |
| Brand stripes (logo files)  | Logo accent only                 | red/green/blue | deco     |

#### Light theme

| Role                    | Use                              | Value          | Contrast |
| ----------------------- | -------------------------------- | -------------- | -------- |
| `background`            | Window background                | `#f7f8fa`      | —        |
| `foreground`            | Primary text                     | `#0b0b10`      | 18.5 : 1 |
| `muted_foreground`      | Secondary text, labels           | `#4a5361`      | 7.3 : 1  |
| `primary`               | Principal action fill, selection | `#03a9f4`      | fill     |
| Foreground on `primary` | Text on primary fills            | `#04121c`      | 7.2 : 1  |
| Focus ring              | Keyboard focus                   | `#0288d1`      | 3.6 : 1  |
| `link`                  | Links to websites                | `#0270a8`      | 5.1 : 1  |
| `success`               | Positive state (DSP status OK)   | `#1e7b3a`      | 5.0 : 1  |
| `danger`                | Failed state, error messages     | `#c62828`      | 5.3 : 1  |
| `border`                | Hairlines, panel edges           | `#0b0b10` 14 % | deco     |

Contrast is measured against `background` of the same theme. `warning` and
`info` are set in both themes when they are first needed, with their contrast checked.

Rules:

- Text **MUST** meet WCAG AA: 4.5 : 1 (normal), 3 : 1 (large ≥ 24 px or bold ≥
  18.7 px). Check new color pairs before using them.
- **MUST NOT** put white text on `primary` (2.6 : 1). Use its foreground role.
- Brand red `#c63132`, green `#8abb40`, and blue `#2c6cb8` (the stripes of the
  logo) are decorative only — never for text or state (red ≠ error, green ≠
  success; use `danger` / `success`). They live only in the logo files in
  `crates/lz-ui/assets/icons/`, not in the theme.
- Changes to approved values require an explicit request.

### Typography

- UI text uses Open Sans, view and panel titles use Montserrat, raw data (DSP
  messages, addresses, log output) uses a monospace font.
- Fonts are embedded in `lz-ui` (`crates/lz-ui/assets/fonts/`, SIL OFL), so the
  applications look the same on every machine without installed fonts.
- The theme's base font size is the application's zoom level (GPUI Kit sets the
  rem size from it). State that must be read from a distance (connection,
  running show) uses a large text step.
- All UI text is in English: short, plain words that an operator understands
  under time pressure (`Connect`, not `Establish connection`). Wording follows
  “Interface language” in the Design Guides.

---

## 5. Show-control patterns

These add to the components and interaction states of the GPUI Kit guides.

### Command buttons

- Command buttons are at least 44 × 44 px (_deviation:_ larger than the
  default control size of the kit).
- They are triggered by mouse click or touch only. They are not
  keyboard-focusable and have no keyboard shortcuts, so they cannot be
  triggered by accident from the keyboard (_deviation:_ from keyboard
  operation in the GPUI Kit guides).
- Their fill color is chosen by the user and stored in the show file; this is
  data, not a theme value. The label color is chosen automatically (light or
  dark) so the text meets the contrast rule on the fill.
- Each button keeps its cell in the grid; when the window becomes too small,
  the grid scrolls instead of clipping or moving buttons.

### DSP status

- The DSP status is shown in one fixed place in the main window as a dot:
  `success` (green) when the latest result of every DSP is OK, `danger` (red)
  when any failed. Clicking it opens a popover with the result per DSP.
- State changes do not move other elements (no layout shift).

### Messages during a show

- Errors during operation are shown non-modally (e.g. a notification or an
  inline message) and do not take keyboard focus away from the main view.
- Success messages (e.g. after an automatic save) use `success`, appear only
  briefly, and disappear by themselves.
- Modal dialogs are only used outside live operation (e.g. settings).

---

## 6. Layout and window size

- **MUST** be usable at 640 × 480 logical pixels and checked at 640 × 480 and
  1920 × 1080.
- Use flex layouts that adapt to the window size; no fixed pixel layouts that
  clip or overlap when the window is resized.
- Respect the system scale factor (HiDPI); sizes are logical pixels.

---

## 7. Motion

- No auto-playing, blinking, or looping animations, except where a spec requires
  it to signal a critical state.
- Everything else follows “Motion” in the Design Guides.

---

## 8. Keyboard and platforms

- Every action is a GPUI action bound in the keymap; shortcuts follow platform
  conventions (`cmd` on macOS, `ctrl` on Linux and Windows).
- Menus and tooltips show the shortcut of their action.
- The application runs on Linux, macOS, and Windows; follow
  “Internationalization and platform fit” in the Design Guides.

---

## 9. Checking UI changes

- Behavior that must stay correct is covered by UI integration tests
  (`#[gpui_kit::test]`, see the `gpui-kit` skill).
- Every visible change is looked at in the running application at 640 × 480 and
  1920 × 1080. In the dev container there is no screen, so run the app on a
  virtual display and take a screenshot:

  ```sh
  Xvfb :99 -screen 0 1920x1080x24 &
  DISPLAY=:99 cargo run &
  sleep 10  # wait until the window is shown
  DISPLAY=:99 import -window root /tmp/screenshot.png
  ```

  The GPUI Kit `driver` can operate the app (click, find, type), but its
  `screenshot` command is not implemented on Linux yet.

---

## 10. Checklist for a new or changed view or component

1. The “Design review checklist” of the Design Guides passes.
2. Colors and radii come from `cx.theme()`; spacing from rem helpers; new values
   added to `lz-ui` first.
3. Text contrast ≥ 4.5 : 1 on its real background.
4. State colors follow the conventions (green = OK, red = failed); details are
   available as text.
5. Keyboard operable (except command buttons), visible focus, shortcut
   documented in `ViewStructure.md`.
6. Command buttons ≥ 44 px.
7. Usable at 640 × 480 and 1920 × 1080 (screenshots checked).
8. No blocking I/O on the UI thread.
9. The definition of done in `harness/spec-driven-development.md` passes.
