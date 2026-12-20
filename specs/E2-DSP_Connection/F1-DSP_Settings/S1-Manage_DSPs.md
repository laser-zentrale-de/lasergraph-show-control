# Manage DSPs

## Meta

- **State:** Implemented

## User Story

As a technician, I want to enter the DSPs of a show with their IP address
and port, so that the buttons can send commands to them.

## Description

The tab `DSPs` in the settings dialog lists the DSPs of the show. The
technician adds, edits, and deletes DSPs. Each DSP has a `name`, an
`ip_address`, and a `port` (see `DataStructure.md`).

## Acceptance Criteria

- The tab `DSPs` lists every DSP with its `name`, `ip_address`, and `port`.
- The button `Add` adds a new DSP.
- The field `port` of a new DSP is prefilled with `8210`.
- The field `name` is required.
- The field `name` accepts 1 to 40 characters.
- The field `name` rejects a name that another DSP already has
  (case-insensitive).
- The field `name` rejects the name `All`.
- The field `ip_address` is required.
- The field `ip_address` accepts an IPv4 address in dotted-decimal notation
  (e.g. `192.168.1.100`).
- The field `ip_address` rejects a hostname.
- The field `ip_address` rejects a value that is not a valid IPv4 address
  (e.g. `256.1.1.1`, `1.2.3`).
- The field `port` is required.
- The field `port` accepts values from 1 to 65535.
- An invalid field shows a message naming the problem next to the field.
- A DSP with an invalid field is not saved.
- Renaming a DSP updates its name in every group that contains it.
- The button `Delete` removes the DSP after a confirmation.
- Deleting a DSP removes it from every group that contains it.
- Changes to DSPs are part of the show and saved with it (see E4).
