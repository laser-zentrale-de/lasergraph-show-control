# E2 DSP Connection — View Structure

## Settings Dialog

Opened with `Show` → `Settings…` or `secondary-,`. Modal dialog with the tabs:

| Tab      | Content                                                      | Defined in |
| -------- | ------------------------------------------------------------ | ---------- |
| `Show`   | Show name, grid columns and rows                             | E4 F1 S7, E3 F1 S1 |
| `DSPs`   | List of DSPs with `Add`, edit, and `Delete`                  | F1 S1      |
| `Groups` | List of groups with `Add`, edit, and `Delete`                | F1 S2      |

The dialog has a `Close` button; `escape` closes it as well.

## DSP Status Indicator

In the header of the main window (see `specs/E1-App_Shell/ViewStructure.md`).

- A dot: `success` (green) or `danger` (red), muted while unknown or checking.
- Clicking the dot opens the status popover; clicking outside or `escape`
  closes it.

### Status Popover

One row per DSP: `name`, `ip_address`:`port`, result, and for a failed DSP the error
and the time of the failure.
