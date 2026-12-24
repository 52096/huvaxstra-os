---
name: huvax-kelvin
description: Use Kelvin (fast Rust KiCad 10-compatible PCB design suite with built-in MCP server) for schematic review, DRC checks, autorouting, and AI-assisted hardware workflows on Huvax OS.
---

# Huvax Kelvin (Rust PCB / EDA Design)

## Installation on Huvax OS

Install cleanly in user space from **Huvax Store** or via:
```bash
ujust setup-kelvin
```
- Installs official Linux `x86_64` release under `~/.local/share/kelvin/` and links `~/.local/bin/kelvin`.
- Source: `https://github.com/hridaya423/kelvin` (`https://trykelvin.app/`)
- **Note:** Official Linux releases ship as a tar archive (`glibc 2.35+`), not Flatpak/AppImage.

## Key Capabilities

- **KiCad 10 Compatible:** Opens and saves native KiCad 10 projects and imports designs from Altium, Eagle, EasyEDA, and LTspice.
- **Fast Rust Engine:** Low RAM footprint and rapid Design Rule Checks (DRC).
- **Built-In Autorouter:** Background routing for selected nets and 2-layer boards with one-click undo.
- **Built-In MCP Server:** Exposes board nets, batch edits, DRC inspection, and layout previews to compatible AI agents (e.g., OpenCode / Claude Code) with live visual diffs before accepting changes.

## Safe Engineering Workflow

1. **Version Control Everything:** Keep KiCad/Kelvin project directories in Git so every AI-assisted batch edit can be diffed and reverted cleanly.
2. **Always Review MCP Diffs & Re-Run DRC:** Never accept automated net/routing changes blindly — inspect the visual preview, trace clearances, trace widths for power nets, ground return paths, and verify **0 DRC errors** before ordering boards.
3. **Verify Footprints & Pinouts:** Cross-check critical IC footprints and pinouts against manufacturer datasheets before exporting Gerbers.
4. **Export Pre-Fab Checklist:** Confirm copper layers, silkscreen orientation, drill files, board outline (`Edge.Cuts`), and BOM before sending to fabrication.
