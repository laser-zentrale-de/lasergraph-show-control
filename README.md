# Lasergraph Show-Control

> [!NOTE]
> This project is not related to LaserAnimation Sollinger GmbH. When using this
> application, please report any bugs or suggestions directly via GitHub Issues.

A simple GUI for sending show commands to the Laseranimation Sollinger
Lasergraph DSP, written in Rust with [GPUI](https://www.gpui.rs/).

## Purpose

A lightweight, cross-platform alternative to [LGControl](https://laseranimation.com/downloads/):

- Connect to one or more Lasergraph DSPs over TCP (one-way text commands).
- Build a panel of user-defined buttons; each button sends one or more stored
  commands to a group of DSPs. Button colors are chosen by the user.
- Save each show (DSPs, groups, and buttons) as its own plain-text TOML file,
  with auto-save.
- Stay running when a DSP is unreachable or the network changes (e.g. switching
  from Wi-Fi to LAN); a status dot shows whether the latest check or send per
  DSP succeeded.

Development follows the idea- and spec-driven workflow in `harness/`.
