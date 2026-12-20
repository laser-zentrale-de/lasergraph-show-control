# Requirements Conventions

Rules for structuring and writing requirements (epics, features, stories, and
acceptance criteria) in the `specs/` directory of this Rust desktop application
built with [GPUI Kit](https://gpui-kit.com/) (GPUI and `gpui-component`). The
application sends show-control commands to a Laseranimation Sollinger Lasergraph
DSP.

## Spec-Driven Development

Before implementing a new feature or changing specified behavior, create or
update the corresponding requirements in `specs/` using these conventions. The
implementation must be covered by the specs. Keep specs and code synchronized
according to the state rules below.

Code-only changes that do not change specified behavior (bug fixes, refactoring,
performance improvements) follow the existing specs and do not require a spec
change or a state change.

If the requested behavior or workflow is unclear, ask the user before
proceeding.

Large, still abstract feature ideas are first refined into a `Ready` idea in
`ideas/` following `harness/idea-driven-development.md`; the specs are then
derived from that idea. Concrete work orders start directly with the specs.

Specs describe **what** the application does. **How** it looks and feels is
defined in `harness/ui-ux-guidelines.md`. Specs must not contradict it.

## Folder and File Structure

```text
specs/
├── E{n}-{Epic_Name}/
│   ├── DataStructure.md     ← Entities and persisted data of the epic → src/model/
│   ├── ViewStructure.md     ← Views, menu entries, keyboard shortcuts → src/ui/
│   ├── DspInterface.md      ← Messages exchanged with the DSP         → src/dsp/
│   └── F{n}-{Feature_Name}/
│       └── S{n}-{Story_Name}.md
```

Example:

```text
specs/
├── E1-App_Shell/
│   ├── ViewStructure.md
│   └── F1-Main_Window/
│       ├── S1-Window_Layout.md
│       └── S2-Connection_Status.md
└── E2-Show_Control/
    ├── DataStructure.md
    ├── DspInterface.md
    └── F1-Show_Triggers/
        └── S1-Start_Show.md
```

- **E** = Epic, **F** = Feature, **S** = Story, each with a sequential number.
- Names follow the pattern `{Prefix}{n}-{Name}`: the number is separated by a
  hyphen, and words in the name are separated by underscores (`E1-App_Shell`,
  `F1-Main_Window`, `S2-Connection_Status.md`). No spaces.
- Use English names for spec folders, files, and headings.
- Numbering starts at 1 at each level (S1, S2, … per feature; F1, F2, … per
  epic).
- Numbers remain stable: append new stories at the end rather than inserting
  them between existing stories.
- `DataStructure.md`, `ViewStructure.md`, and `DspInterface.md` exist only when
  the epic has entities, views, or DSP messages. Do not create empty files.

### Mapping Specs to Code

| Spec file          | Describes                                                                    | Code source of truth            |
| ------------------ | ---------------------------------------------------------------------------- | ------------------------------- |
| `DataStructure.md` | Entities and persisted data: fields, types, required/optional, limits        | `src/model/`                    |
| `ViewStructure.md` | Windows, views, panels, menu entries, keyboard shortcuts: label, placement   | `src/ui/`                       |
| `DspInterface.md`  | Messages to and from the DSP: transport, format, expected response, timeouts | `src/dsp/`                      |
| Story files        | User-visible behavior of views and actions                                   | `src/ui/` and the modules above |

When a spec file changes, the mapped code must be updated to match (and vice
versa), following the state rules below. These paths are the initial crate
layout; if the layout changes, update this table in the same change.

## Story Format

Every story file follows this structure:

```markdown
# {Story Title}

## Meta

- **State:** Modified | Implemented

## User Story

As a {role}, I want {goal}, so that {benefit}.

## Description

A short use-case-level description: what the view/action does, how it is reached
(view, menu entry, keyboard shortcut), and its most important interactions. No
technical implementation details.

## Acceptance Criteria

- …
- …
```

Typical roles: `operator` (runs the show live), `technician` (sets up the
application and the connection to the DSP).

Epic/feature/story numbering comes from the file path
(`E{n}-{Epic}/F{n}-{Feature}/S{n}-{Story}.md`) — it is **not** duplicated in the
story heading.

For large stories, acceptance criteria may be grouped into thematic subsections
(`### ...`), such as “Keyboard” or “Connection Loss”.

## Meta Block and State (Mandatory)

**Motivation:** Make it immediately clear which stories currently match the code
(`Implemented`) and which differ from the implementation (`Modified` — the spec
has changed or has never been implemented).

Every story has a Meta block directly after its H1 title, with exactly one
required field:

```markdown
## Meta

- **State:** Modified | Implemented
```

Use one actual state value in a story, not the placeholder
`Modified | Implemented`.

### State Values

| State             | Meaning                                                                                                                |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------- |
| **`Modified`**    | The spec is new or has changed in substance since the last implementation; the code does **not** currently reflect it. |
| **`Implemented`** | Spec and code are synchronized — all acceptance criteria are implemented and verified (see below).                     |

### Verification Before `Implemented`

A story may be set to `Implemented` only when all of the following are true:

1. The definition of done passes (all commands without errors or warnings):
   - `cargo fmt --all --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `cargo build --workspace`
2. Every acceptance criterion of the story has been checked — by an automated
   test (preferred: model and DSP logic as unit tests, DSP communication against
   a test double, views as UI integration tests with `#[gpui_kit::test]`) or
   manually in the running application (`cargo run`, in the dev container on a
   virtual display, see `harness/ui-ux-guidelines.md`) — and passes.
3. The applicable cross-cutting requirements (see below) pass for every view the
   story touches.

If a criterion cannot be verified (e.g. it needs a real Lasergraph DSP), leave
the state at `Modified` and tell the user which criterion is still open.

### Maintenance Rules

- **Every substantive spec change** to an `Implemented` story resets its state
  to `Modified` — including stricter acceptance criteria or edits to the
  Description.
- **As soon as the implementation matches the spec and is verified**, set the
  state to `Implemented` — in the same session in which the code was checked
  against the spec.
- **Code-only changes without a spec change** (bug fixes, refactoring,
  performance improvements) do **not** change the state.
- **When spec and code are changed together in one session**, move directly to
  `Implemented` without writing `Modified` as an intermediate state.
- **State is the source of truth for synchronization status** — explicitly check
  it whenever editing a spec. Drift is the main enemy; when uncertain,
  conservatively use `Modified`.

### UI Text vs. Spec Changes

Specs describe structure and behavior, not wording.

- Editing labels, tooltips, or messages is **not** a spec change and does not
  change any state — unless a spec quotes that exact text.
- Adding, removing, or changing a field of an entity or of persisted data **is**
  a spec change to `DataStructure.md`.
- Changing a message sent to or expected from the DSP **is** a spec change to
  `DspInterface.md`.
- Quote exact visible text in a spec only when the exact wording matters (button
  labels, menu entries, keyboard shortcuts). Everything else is described by
  purpose (“an error message naming the unreachable address”).

## Cross-Cutting Requirements (Mandatory)

Some requirements apply to every view and action, regardless of which epic it
belongs to. They are **not optional extras**; every story that adds or changes a
view or action must satisfy them. They are defined once here and do not need to
be repeated in each story. A story only lists deviations or view-specific
values.

When creating a new epic, review this list.

### Responsiveness

- The UI never blocks on network or file I/O; such work runs in background
  tasks.
- Every operation that takes longer than 1 second shows that it is in progress.

### Error Handling

- Invalid input, unreadable files, and unexpected DSP responses never crash the
  application.
- Every error that affects the operator is shown in the UI as a message that
  names the cause.
- Errors are shown without blocking the main view (no modal dialog for errors
  that occur during a show).

### DSP Connection

- The DSP status (result of the latest check or send per DSP) is visible in the
  main window at all times.
- An unreachable DSP or a network change never freezes or closes the
  application.
- A failed or slow send to one DSP never blocks sends to other DSPs.

### Keyboard

- Every action can be triggered using the keyboard, except command buttons
  (see `harness/ui-ux-guidelines.md`, “Command buttons”).
- Every keyboard shortcut is documented in the epic's `ViewStructure.md`.
- No keyboard shortcut is bound to two actions in the same context.
- Every focusable element has a visible focus state.

### Window Size

- Every view is usable at the minimum window size of 640 × 480 logical pixels.
- Every view is usable at 1920 × 1080 logical pixels.

### Platforms and Language

- The application builds and runs on Linux, macOS, and Windows.
- Keyboard shortcuts, menus, and file locations follow the conventions of each
  platform (e.g. `cmd` on macOS, `ctrl` on Linux and Windows).
- All UI text is in English. Other languages may follow later; until a spec
  defines them, there is no language selection.

## Acceptance Criteria: INVEST

Acceptance criteria must meet the INVEST principles:

- **I**ndependent — Write them as independently as possible; reference other
  stories only when required by the subject matter (then use “see S{n}”).
- **N**egotiable — Criteria describe behavior, not implementation.
- **V**aluable — Each criterion provides value to the operator or technician.
- **E**stimable — Criteria are concrete enough to estimate the effort.
- **S**mall — **Atomic**: one criterion describes exactly one testable
  assertion. Split compound assertions.
- **T**estable — Every criterion has an unambiguous pass/fail outcome.

### Wording Patterns

- ✅ “The field `host` is required.”
- ✅ “The field `port` accepts values from 1 to 65535.”
- ✅ “The toolbar shows the button `Connect`.”
- ✅ “Pressing `f5` sends the message `start_show` (see `DspInterface.md`).”
- ✅ “If the DSP does not respond within 2 seconds, the connection state shows
  `Disconnected`.”
- ❌ “`host`: required, valid IP address or hostname.” _(not atomic)_
- ❌ “The application is fast.” _(not testable — what does that mean?)_
- ❌ “The layout looks good on small screens.” _(not testable)_

### Verb Conventions

- “is visible / is hidden” — for display states.
- “is enabled / is disabled” — for interactive elements.
- “opens / closes” — for windows, dialogs, panels, and menus.
- “shows the text `{…}`” — for exact UI text.
- “sends the message `{…}`” / “receives the message `{…}`” — for DSP
  communication, referencing `DspInterface.md`.
- “is saved / is restored after restart” — for persisted data.
- “matches the format `{…}`” — for input, file, or message formats.

### DSP Interface Boundary

The DSP is external hardware. Acceptance criteria must be verifiable without it
wherever possible.

- DSP behavior is expressed as messages sent and received (“sends the message
  `…`”), so it can be tested against a test double.
- Timing is stated with concrete values (timeouts, retry intervals).
- Behavior of the DSP itself that is assumed but not yet confirmed on a real
  device is marked as such in `DspInterface.md`; stories depending on it stay
  `Modified` until it is confirmed.

## Fields and Entities

- Always put field names in acceptance criteria in backticks and use their
  original spelling from `DataStructure.md` (e.g. `host`, `port`, `name`).
- Put DSP messages in backticks, using their name from `DspInterface.md`.
- Put exact UI text in backticks (e.g. `Connect`).
- Put keyboard shortcuts in backticks, in GPUI keystroke notation (e.g. `f5`,
  `ctrl-o`, `cmd-o`).
- Put enum values in backticks (e.g. `"connected"`, `"disconnected"`).
