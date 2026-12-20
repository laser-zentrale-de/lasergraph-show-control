# Lasergraph Show-Control

[![CI](https://github.com/laser-zentrale-de/lasergraph-show-control/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/laser-zentrale-de/lasergraph-show-control/actions/workflows/ci.yml?query=branch%3Amain)
[![Release](https://img.shields.io/github/v/release/laser-zentrale-de/lasergraph-show-control)](https://github.com/laser-zentrale-de/lasergraph-show-control/releases/latest)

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

## Quick start

1. Download the build for your platform from the
   [latest release](https://github.com/laser-zentrale-de/lasergraph-show-control/releases/latest)
   (Linux `.tar.gz`, macOS `.zip`, Windows `.msi` or `.zip`) and start it.
2. Add your DSP(s) by IP address, put them in a group, and create buttons with
   the commands to send.
3. Press a button to send its commands; the show is saved automatically.

To build from source: `cargo run --release` (Rust toolchain from
`rust-toolchain.toml`).

Development follows the idea- and spec-driven workflow in `harness/`.
