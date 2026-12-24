---
name: huvax-rust
description: Safe, lightweight Rust and Ratatui TUI engineering conventions for Huvax OS tools such as huvax-hub and future P2P utilities.
---

# Huvax Rust & TUI Engineering

## Core Principles

- Prefer `#![forbid(unsafe_code)]` unless interfacing with a verified low-level C API.
- Keep dependencies minimal so builds stay fast, auditable, and lean inside immutable container builds.
- Use `edition = "2021"` (or newer when supported by the system toolchain) and clean release profiles:
  ```toml
  [profile.release]
  opt-level = "s"
  lto = true
  codegen-units = 1
  strip = true
  ```

## Ratatui / Crossterm TUI Rules (`huvax-hub`)

- Target `ratatui = "0.29"` + `crossterm = "0.28"` using `ratatui::init()` / `ratatui::restore()` and `frame.area()`.
- Always filter key events with `key.kind == KeyEventKind::Press` to avoid duplicate actions on key release/repeat.
- Slice UTF-8 strings (especially Persian/RTL text) with `.chars().take(n).collect::<String>()`, **never** raw byte indices `&s[..n]`.
- Clamp `Gauge::ratio(...)` strictly to `0.0..=1.0` to prevent panics.
- Suspend the TUI cleanly (`ratatui::restore()`) before spawning interactive CLI tools, wait for user confirmation, then re-initialize with `*terminal = ratatui::init()`. Spawn GUI apps detached with `Stdio::null()`.

## HuvaxDark TrueColor Palette

- Background: `Rgb(8, 13, 26)` (`#080d1a`)
- Panel / Card: `Rgb(15, 23, 42)` (`#0f172a`)
- Gold Accent: `Rgb(236, 199, 126)` (`#ecc77e`)
- Cyan Accent (`HUVI-BOT`): `Rgb(111, 214, 232)` (`#6fd6e8`)
- Mint OK: `Rgb(120, 232, 184)` (`#78e8b8`)
- Rose Alert: `Rgb(229, 152, 181)` (`#e598b5`)
- Ivory Text: `Rgb(243, 239, 230)` (`#f3efe6`)

## Container Build Hygiene

- When compiling a Rust binary during OS image builds (`files/scripts/tools.sh`), use a temporary `CARGO_HOME=/tmp/huvax-cargo`, install only the stripped binary to `/usr/bin/`, and remove source/`target/`/cargo cache in the **same script layer** to avoid bloating the final image.

## RTL / Persian Note

- Run Persian-heavy TUIs inside **Konsole** with the `Huvax` profile (`BidiRenderingEnabled=true`) for proper HarfBuzz/BiDi shaping.
