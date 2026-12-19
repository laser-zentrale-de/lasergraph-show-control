# UI/UX Guidelines — Harness

> **Scope:** Visual design system and UI rules for Lasergraph Show-Control, a
> desktop application built with GPUI. Read this before creating or changing any
> view, component, or theme value. **Source of truth for values:**
> `src/ui/theme.rs` (tokens). This file explains _why_ and _how_; the theme
> module holds the actual numbers.
>
> Not a spec. It does not describe user-visible behavior of views — that lives
> in `specs/`. It describes how everything should look and feel.

Keywords: **MUST** = required, **SHOULD** = default unless there is a written
reason, **MAY** = allowed when it helps.

---

## 1. Context and design principles

The application is used to control laser shows, often live, in a dark venue,
under time pressure. The operator looks at it between other tasks and must
understand the state at a glance and trigger the right action without
hesitation.

1. **Dark only.** A dark UI does not glare in a dark venue and does not spill
   light onto the stage. There is no light theme and no theme toggle.
2. **State at a glance.** Connection state and the currently running show are
   readable from arm's length. State is shown by text and shape, never by color
   alone.
3. **Fast and safe triggering.** Live actions have large targets and keyboard
   shortcuts. Nothing unexpected (modal dialogs, focus jumps, layout shifts)
   happens while the operator is about to trigger something.
4. **Calm by default.** Few colors, few elements, generous spacing. Color
   carries meaning (accent, state); brand colors are decorative only.
5. **Accessible by default.** Contrast, keyboard operation, and visible focus
   are part of the theme, not extras.

---

## 2. Theme architecture

All styling flows from tokens in `src/ui/theme.rs`. The theme is one struct
stored as a GPUI global; views read it from the app context. Changing a token
there re-themes every view.

```text
Tier 1  Primitives   palette (neutral_950, laser_cyan, …), spacing scale, radius scale
   ↓
Tier 2  Semantic     bg, surface, text, text_muted, accent, on_accent, border, focus, success, warning, danger
   ↓
Tier 3  Component    button_primary_bg, status_badge_radius, …  (only when a component needs its own value)
```

Rules:

- Views and components **MUST** use tier 2–3 tokens only. Never reference tier 1
  primitives or raw values (`rgb(0x…)`, `px(13.)`) in views.
- **MUST NOT** hard-code non-trivial values (colors, sizes, durations) in views.
  `0`, full size, and `auto` are fine. If a value is missing, add a token to the
  theme first.
- Token names are `snake_case` fields grouped by purpose (`color`, `space`,
  `radius`, `font`, `duration`).
- **To re-theme** (e.g. new accent color): change tier 1 or tier 2 values in
  `src/ui/theme.rs` only. Do not touch views.

---

## 3. Color

The palette follows the Laser-Zentrale brand (laser-zentrale.de), so the
application and the website look related.

| Token         | Use                            | Value          | Contrast |
| ------------- | ------------------------------ | -------------- | -------- |
| `bg`          | Window background              | `#0b0b10`      | —        |
| `text`        | Primary text                   | `#f5f7fa`      | 18.3 : 1 |
| `text_muted`  | Secondary text, labels         | `#b4bcc8`      | 10.3 : 1 |
| `text_subtle` | Fine print only                | `#7d8696`      | 5.4 : 1  |
| `accent_text` | Accent as text                 | `#03a9f4`      | 7.5 : 1  |
| `focus`       | Focus ring                     | `#54c2f3`      | ≥ 3 : 1  |
| `accent`      | Primary button fill, selection | `#03a9f4`      | fill     |
| `on_accent`   | Text on accent fills           | `#04121c`      | 7.2 : 1  |
| `success`     | Positive state (connected)     | `#5fd38a`      | 10.4 : 1 |
| `border`      | Hairlines, panel edges         | white 14 %     | deco     |
| Brand stripes | Logo accent only               | red/green/blue | deco     |

Contrast is measured against `bg`. `surface`, `warning`, and `danger` are added
to the theme when they are first needed, with their contrast checked.

Rules:

- Text **MUST** meet WCAG AA: 4.5 : 1 (normal), 3 : 1 (large ≥ 24 px or bold ≥
  18.7 px). Check new color pairs before using them.
- **MUST NOT** put white text on `accent` (2.6 : 1). Use `on_accent`.
- Brand red `#e51a22`, green `#65b32e`, and blue `#0069b4` are decorative only —
  never for text or state (red ≠ error, green ≠ success; use `danger` /
  `success`).
- State **MUST NOT** rely on color alone; add text, an icon, or a shape.
- Changes to approved values require an explicit request.

---

## 4. Typography

| Role     | Token          | Notes                                          |
| -------- | -------------- | ---------------------------------------------- |
| UI text  | `font_ui`      | Open Sans; base size from the font size scale  |
| Headings | `font_heading` | Montserrat; only for view and panel titles     |
| Raw data | `font_mono`    | Monospace; DSP messages, addresses, log output |

- Fonts are embedded in the binary (`assets/fonts/`, SIL OFL), so the
  application looks the same on every machine without installed fonts.
- Sizes **MUST** use the font size scale of the theme, never raw values.
- Base UI text is at least 14 px; state that must be read from a distance
  (connection, running show) is at least 18 px.
- Uppercase only for short labels (buttons, badges) — never for running text.
- All UI text is in English: short, plain words that an operator understands
  under time pressure (`Connect`, not `Establish connection`).

---

## 5. Space, shape, elevation

- **Spacing:** a 4 px based scale (`space_1` … `space_n`). No ad-hoc gaps.
- **Radii:** `radius_sm` (inputs, badges), `radius_md` (buttons, list items),
  `radius_lg` (panels, dialogs). Nested radius = outer radius − padding.
- **Elevation:** only for overlays (menus, popovers, dialogs), through one
  shared shadow token. Panels in the window are separated by `border` and
  `surface`, not by shadows.

---

## 6. Components and patterns

Reusable components live in `src/ui/components/`. Before building a new one,
check whether an existing component can be extended.

### Buttons

- Variants: `primary` (accent fill, at most one per area), `secondary` (surface
  fill with border), `danger` (for destructive actions).
- Every button has a visible label; icon-only buttons have a tooltip with the
  label and the keyboard shortcut.
- Hit target at least 32 × 32 px; live show triggers at least 44 × 44 px.
- Disabled buttons are visibly dimmed and do not react to hover.

### Status indicators

- The DSP connection state is shown in one fixed place in the main window, as
  text plus icon/shape plus color (e.g. `Connected` with a filled dot in
  `success`).
- State changes do not move other elements (no layout shift).

### Forms and settings

- Label above the control; hint between label and control.
- Validation errors appear only after interaction, as text plus icon in
  `danger`, never color alone.
- Settings are edited outside live operation; a settings view may be modal.

### Messages and errors

- Errors during operation are shown non-modally (e.g. an inline message or a
  notification) and do not take keyboard focus away from the main view.
- A message names the cause and, if possible, the next step.

### Lists

- Long lists (shows, cues, log entries) are virtualized and keep their scroll
  position when updated.
- The selected item is shown by fill **and** a non-color marker.

---

## 7. Layout and window size

- **MUST** be usable at 1024 × 640 logical pixels and checked at 1024 × 640 and
  1920 × 1080.
- Use flex layouts that adapt to the window size; no fixed pixel layouts that
  clip or overlap when the window is resized.
- Live controls stay in the same position across views and window sizes, so the
  operator can rely on muscle memory.
- Respect the system scale factor (HiDPI); sizes are logical pixels.

---

## 8. Motion

- Motion is minimal: short transitions (`duration_fast`, ≤ 150 ms) for hover and
  opening overlays only.
- No auto-playing, blinking, or looping animations, except where a spec requires
  it to signal a critical state.
- Animate only opacity and color; no animation that changes layout.

---

## 9. Keyboard and interaction

- Every action is a GPUI action bound in the keymap; shortcuts follow platform
  conventions (`cmd` on macOS, `ctrl` on Linux and Windows).
- Menus and tooltips show the shortcut of their action.
- Tab order follows the visual order; `escape` closes the topmost overlay.
- Every focusable element shows a visible focus ring in `focus`.
- Hover feedback is subtle (fill or border); every hover state has an equivalent
  focus state.

---

## 10. Checklist for a new or changed view or component

1. Uses only tier 2–3 tokens; new values added to `src/ui/theme.rs` first.
2. Text contrast ≥ 4.5 : 1 on its real background.
3. State is not shown by color alone.
4. Keyboard operable, visible focus, shortcut documented in `ViewStructure.md`.
5. Hit targets ≥ 32 px, live triggers ≥ 44 px.
6. Usable at 1024 × 640 and 1920 × 1080.
7. No blocking I/O on the UI thread.
8. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`, and `cargo build` pass.
