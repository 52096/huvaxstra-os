---
name: huvaxstra-os
description: Architecture, immutable filesystem rules, and core tooling conventions for Huvaxstra OS (University CS & Security Edition).
---

# Huvaxstra OS

Huvaxstra OS is an immutable, atomic Linux distribution built with BlueBuild on Fedora Kinoite (`ghcr.io/ublue-os/kinoite-main`).

## Key Rules

- **Immutable `/usr`:** Never tell the user to modify `/usr` directly at runtime or use `dnf install` on the host OS. Changes to the base OS belong in the BlueBuild recipe (`recipes/recipe.yml`) and rebuilds.
- **User & mutable data:** User files live under `/var/home/<user>` (symlinked from `/home/<user>`). `/etc` is mutable and tracked by `ostree`.
- **Installing extra software:**
  - Desktop apps: Flatpak (`flatpak install flathub ...`)
  - CLI/dev/pentest tools: Distrobox (`distrobox enter ...`, or `ujust kali-lab` for Kali rolling)
  - OS updates / rollbacks: `rpm-ostree upgrade`, `rpm-ostree rollback`, `bootc status`
- **Built-in `ujust` commands:** Run `ujust --list` to view Huvaxstra Lab and Agentic helpers.
- **Pre-installed developer environments:** Python 3, GCC/G++/Clang, Go, Rust/Cargo, Java, Node.js/npm, TypeScript (`tsc`/`tsx`), Bun (`bun`/`bunx`), OpenCode (`opencode`), Neovim, tmux, zsh, Podman, and Distrobox.
- **Signing:** Public key is installed at `/etc/pki/containers/huvaxstra.pub`.
- **Official site & Arcade mirror:** `https://huvax.ir/` and `https://huvax.ir/sega/`.
