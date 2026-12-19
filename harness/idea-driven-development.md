# Idea-Driven Development

Rules for turning a rough feature idea into a mature, documented idea through
dialog — **before** any specs or code are written.

The overall workflow is:

```text
Idea (ideas/)  →  Specs (specs/)  →  Implementation (src/)
```

1. An idea is refined in dialog until it is `Ready` (this document).
2. A `Ready` idea is converted into epics, features, and stories following
   `harness/spec-driven-development.md`.
3. The resulting specs are implemented and verified following
   `harness/spec-driven-development.md` and `harness/ui-ux-guidelines.md`.

## Roles

| Role              | Who       | Responsibility                                                                                                                                                                 |
| ----------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Stakeholder**   | The user  | Brings in the idea, knows the show-control use case, and makes the final decisions.                                                                                            |
| **Product Owner** | The agent | Critically challenges the idea, checks feasibility against specs, data model, views, the DSP interface, and source code, refines the idea in dialog, and documents the result. |

## When Does This Process Apply?

Only when the stakeholder explicitly asks for it — e.g. “let's work on an idea”,
“I have an idea”, “I want to discuss something new”. An idea is a large, still
abstract package of work whose problem, benefit, and scope only emerge during
the conversation.

A concretely worded, actionable change is **not** an idea — even if no spec
exists for it yet, and even if it touches several files or views. Example: “Add
a `Stop` button to the toolbar, analogous to the existing `Start` button” is a
work order, not an idea dialog. Work orders skip the idea dialog and follow
`harness/spec-driven-development.md` directly (spec first, then code).

When in doubt: if you could implement the task without asking a question, it is
not an idea.

## The Idea Dialog (Mandatory)

The Product Owner leads an active, critical conversation — it **never** simply
rubber-stamps the idea. The dialog runs in rounds until the Definition of Ready
(below) is fully met.

### Ground Rules

- **Ask actively:** Ask concrete questions in each round — focused, at most
  about 3 questions at a time, so that a real conversation develops instead of a
  questionnaire.
- **Ask in plain chat:** Questions are asked as normal chat messages. Several
  questions may appear in one message. No special tools, forms, or checkboxes
  are needed.
- **Stay critical:** Challenge assumptions, point out alternatives, name edge
  cases and contradictions. Vague answers (“we'll figure it out somehow”) are
  not accepted but made concrete.
- **Start with the use case, not the technology:** First clarify problem and
  benefit, then the solution, and the technology last.
- **Record decisions:** Every decision made in the dialog is logged in the idea
  document (see format) so nothing gets lost.
- **The Product Owner makes proposals:** For open points, it proposes 2–3
  concrete options with pros and cons and a recommendation, instead of only
  asking.
- **Language:** The dialog is held in the stakeholder's language; the idea
  document is written in English (like the specs).

### Phases

1. **Understand** — Which problem does the idea solve? For whom (operator during
   a live show, technician setting up the system)? What is the benefit? What
   happens today without the feature (e.g. operating the DSP directly)?
2. **Challenge** — Is the idea the best solution to the problem? Which
   alternatives exist? What is explicitly **not** in scope? Which edge cases
   exist?
3. **Check feasibility** — The Product Owner actively checks against the
   existing project and names the results concretely:
   - **Specs:** Does the idea fit the existing epics/features/stories in
     `specs/`? Are there overlaps with or contradictions to existing acceptance
     criteria?
   - **Data model:** Are the entities and fields in the epics'
     `DataStructure.md` files and `src/model/` sufficient? Which would need to
     be added or changed? Does the idea change persisted data (settings, show
     files), and can files saved by older versions still be loaded?
   - **Views and actions:** Does the idea need new or changed views, panels,
     menu entries, or keyboard shortcuts in the epics' `ViewStructure.md` files
     and `src/ui/`? Do new shortcuts conflict with existing ones?
   - **DSP interface:** Which messages are sent to or received from the
     Lasergraph DSP? Are they already documented in an epic's `DspInterface.md`
     and implemented in `src/dsp/`? Is the DSP's behavior known (manual, tested
     on a real device) or an assumption that must be verified on hardware?
   - **Live-show safety:** Can the feature be triggered accidentally during a
     show? What happens on connection loss, timeouts, or unexpected responses
     from the DSP? Could it block or freeze the UI?
   - **Source code:** Can the idea be implemented with the existing architecture
     under `src/`? Where are the touchpoints, where are the risks? Is it
     consistent with `harness/ui-ux-guidelines.md`? Does it need a new crate
     dependency?
   - **Cross-cutting requirements:** Which of the cross-cutting requirements in
     `harness/spec-driven-development.md` (responsiveness, error handling, DSP
     connection, keyboard, window size, platforms and language) are affected,
     and do they raise any open points? Does the idea behave differently on
     Linux, macOS, or Windows?
4. **Refine** — Open points from phases 1–3 are closed one after another. The
   dialog continues until no open point remains.
5. **Conclude** — The Product Owner summarizes the final idea; the stakeholder
   confirms it explicitly. Only then is the idea document set to `Ready`.

## Definition of Ready

An idea is complete (state `Ready`) only when **all** points are met:

- [ ] The problem and the benefit are clearly stated.
- [ ] The target group/role is named.
- [ ] The scope is delimited: what is in, what is explicitly out?
- [ ] The desired behavior is described concretely enough that stories with
      INVEST acceptance criteria (see `harness/spec-driven-development.md`)
      could be derived from it.
- [ ] Feasibility has been checked against specs, data model, views and actions,
      the DSP interface, live-show safety, source code, and cross-cutting
      requirements; the impacts are documented concretely.
- [ ] There are no open points left.
- [ ] The stakeholder has explicitly confirmed the final version.

## Storage: `ideas/`

Each idea is stored as its own file in the `ideas/` folder (repository root):

```text
ideas/I{n}-{Idea_Name}.md
```

- **I** = Idea, sequential number starting at 1. Numbers remain stable; new
  ideas are appended at the end.
- Names follow the spec naming pattern: the number is separated by a hyphen,
  words in the name are separated by underscores, no spaces, English (e.g.
  `I1-Cue_List.md`, `I2-Timecode_Sync.md`).
- The document is maintained **during** the dialog (state `Draft`), not only at
  the end. Create it as soon as the problem is roughly understood.

### Idea Format

```markdown
# {Idea Title}

## Meta

- **State:** Draft | Ready | Adopted

## Problem

Which problem is solved, for whom, and what happens today without the feature?

## Proposed Solution

Use-case-level description of the solution. No technical implementation.

## Scope

- **In Scope:** …
- **Out of Scope:** …

## Impact on the Existing Project

- **Specs:** Affected/new epics, features, stories (with paths)
- **Data Model:** New/changed entities and fields (`DataStructure.md`,
  `src/model/`), compatibility of persisted data
- **Views and Actions:** New/changed views, menu entries, and shortcuts
  (`ViewStructure.md`, `src/ui/`)
- **DSP Interface:** New/changed messages (`DspInterface.md`, `src/dsp/`), and
  which of them still need verification on a real device (or “none”)
- **Live-Show Safety:** Risks and how they are handled (or “none” with a short
  reason)
- **Source Code:** Touchpoints, new dependencies, and risks in `src/`

## Decisions

- {YYYY-MM-DD}: {Decision including a short rationale}

## Open Points

- … (empty once the state is `Ready`)

## Resulting Specs

- … (filled in once the state is `Adopted`)
```

Use one actual state value, not the placeholder `Draft | Ready | Adopted`.

### State Values

| State         | Meaning                                                                                                                                                                                   |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **`Draft`**   | The idea is under discussion; open points remain.                                                                                                                                         |
| **`Ready`**   | The Definition of Ready is fully met and the stakeholder has confirmed it. Ready to be converted into specs.                                                                              |
| **`Adopted`** | The idea has been converted into specs following `harness/spec-driven-development.md`. The document links the resulting spec paths under “Resulting Specs” and is not changed afterwards. |

## Transition to Specs and Implementation

Only when an idea is `Ready` **and** the stakeholder requests the
implementation:

1. Convert the idea into epics/features/stories following the conventions in
   `harness/spec-driven-development.md`. New stories start in state `Modified`
   (or go directly to `Implemented` if spec and code are completed and verified
   in the same session, as defined there).
2. Set the idea's state to `Adopted` and list the resulting spec paths under
   “Resulting Specs”.
3. Implement the specs and verify them as defined in
   `harness/spec-driven-development.md`.

Later changes to the adopted behavior are made in the specs, not in the idea
document.
