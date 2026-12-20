# E2 DSP Connection — Data Structure

DSPs and groups are part of the show and stored in the show file (see
`specs/E4-Show_Files/DataStructure.md`).

## Dsp

A Lasergraph DSP that receives commands.

| Field        | Type    | Required | Limits / Default                                                      |
| ------------ | ------- | -------- | --------------------------------------------------------------------- |
| `name`       | string  | yes      | 1–40 characters; unique within the show (case-insensitive); not `All` |
| `ip_address` | string  | yes      | IPv4 address in dotted-decimal notation (e.g. `192.168.1.100`)        |
| `port`       | integer | yes      | 1–65535; default `8210`                                               |

## DspGroup

A named set of DSPs that a command button sends to.

| Field  | Type            | Required | Limits / Default                                                   |
| ------ | --------------- | -------- | ------------------------------------------------------------------ |
| `name` | string          | yes      | 1–40 characters; unique within the show (case-insensitive); not `All` |
| `dsps` | list of strings | yes      | `name`s of existing DSPs; each at most once; may be empty          |

### Built-in group `All`

`All` is a built-in group that always contains every DSP of the show. It is not
stored in the show file and cannot be edited, renamed, or deleted.

## DspStatus (not persisted)

The latest result per DSP, kept while the application runs.

| Field      | Type      | Values                                                   |
| ---------- | --------- | -------------------------------------------------------- |
| `result`   | enum      | `"unknown"`, `"checking"`, `"ok"`, `"failed"`            |
| `error`    | string    | Cause of the latest failure; only for `"failed"`         |
| `failed_at`| time      | Local time of the latest failure; only for `"failed"`    |
