# Project Guidelines

- When the user explicitly asks to work on an idea (e.g. "I have an idea",
  "let's work on an idea"), read and follow
  `harness/idea-driven-development.md`. Ideas are refined in dialog and stored
  in `ideas/` until they are `Ready`; only then are they converted into specs
  and implemented. Concrete work orders skip the idea dialog.

- Before implementing any new feature or changing specified behavior, read and
  follow `harness/spec-driven-development.md`. Create or update the
  corresponding requirements in `specs/` before implementation, and keep specs
  and code synchronized, including story states. Code-only bug fixes,
  refactoring, and performance improvements that do not change specified
  behavior follow the existing specs without requiring spec or state changes.

- Before creating or changing any view, component, or theme value, read and
  follow `harness/ui-ux-guidelines.md`.

- Before writing GPUI code, load the `gpui-kit` skill (Coding Guides); before UI
  design work, also load the `gpui-kit-design-guides` skill. Both live in
  `.agents/skills/` and are managed with the `skills` CLI (`skills-lock.json`,
  update with `skills update`); do not edit them by hand. Where they conflict
  with `harness/`, the harness wins.

- When committing, split the work into small, logically separate commits (one
  concern per commit) instead of one large commit:
  - Use Conventional Commits in English: `type(scope): summary`, lowercase,
    imperative, no trailing period (e.g.
    `feat(connection): add connect button`). Types: `feat`, `fix`, `refactor`,
    `perf`, `docs`, `chore`, `test`, `ci`. The scope is the area touched
    (`theme`, `ui`, `dsp`, `model`, `settings`, `deps`, `ideas`, `harness`, …).
  - The changelog is generated from commits (release-please) and shows only
    `feat`, `fix`, `perf`, and `revert`. Use these types only for changes a
    user of the app notices; tooling, harness, specs, CI, and internal
    changes use `docs`, `chore`, `ci`, `refactor`, or `test`. Write the
    summary of user-facing commits for users. Mark breaking changes with `!`.
    CI checks commit messages with cocogitto (`cog check`).
  - Order commits by dependency: ideas first, then shared building blocks
    (theme, UI components, model), then the DSP interface, then the feature
    itself, then documentation/harness.
  - Keep a feature's specs in the same commit as its implementation, so specs
    and code stay in sync per commit.
  - Stage files explicitly per commit (no `git add -A`); leave the working tree
    clean at the end. Do not push unless asked.
