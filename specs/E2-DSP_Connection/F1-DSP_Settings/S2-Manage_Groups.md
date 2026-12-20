# Manage Groups

## Meta

- **State:** Implemented

## User Story

As a technician, I want to combine DSPs into named groups, like in LG Control,
so that each button can send to exactly the DSPs it is meant for.

## Description

The tab `Groups` in the settings dialog lists the groups of the show. The
technician adds, renames, and deletes groups and chooses which DSPs belong to
each group. The built-in group `All` always contains every DSP (see
`DataStructure.md`).

## Acceptance Criteria

- The tab `Groups` lists the built-in group `All` first.
- The group `All` cannot be renamed.
- The group `All` cannot be deleted.
- The group `All` shows every DSP of the show as a member.
- The tab `Groups` lists every other group with its `name` and its DSPs.
- The button `Add` adds a new group.
- The field `name` is required.
- The field `name` accepts 1 to 40 characters.
- The field `name` rejects a name that another group already has
  (case-insensitive).
- The field `name` rejects the name `All`.
- Each DSP of the show can be added to or removed from a group.
- A group may have no DSPs.
- Renaming a group updates the target group of every button that uses it.
- The button `Delete` is disabled for a group that a button uses.
- A disabled `Delete` button shows which buttons use the group.
- The button `Delete` removes an unused group after a confirmation.
- Changes to groups are part of the show and saved with it (see E4).
