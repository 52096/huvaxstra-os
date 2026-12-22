# Huvaxstra OS

BlueBuild repository for **Huvaxstra OS (University CS & Security Edition)** based on Fedora Kinoite Atomic (`ghcr.io/ublue-os/kinoite-main`), including:

- Full University CS, Security, Cryptography, Network & Research toolchain (`recipes/recipe.yml`)
- Modern developer runtimes pre-installed system-wide under `/usr/libexec/huvaxstra` (immutable-safe): **Python 3**, **GCC/G++/Clang**, **Go**, **Rust/Cargo**, **Java**, **Node.js/npm**, **TypeScript (`tsc`/`tsx`)**, **Bun (`bun`/`bunx`)**, and **OpenCode CLI v2 (`opencode`)**
- **Huvaxstra Agentic Layer**:
  - 4 built-in system skills in `/usr/share/huvaxstra/skills/` (`huvaxstra-os`, `huvaxstra-diagnose`, `huvaxstra-lab`, `huvaxstra-theme`), linked into `/etc/skel/.config/opencode/skills/` and `/etc/skel/.agents/skills/`
  - Crash & diagnostics collector with AI routing (`huvaxstra-doctor`, `ujust diagnose`, `ujust diagnose-ai`)
  - Lazy-loadable optional agent launcher (`huvaxstra-agent`, `ujust agents`) for `claude`, `codex`, and `gemini`
  - Optional isolated local **Ollama** container helper (`ujust setup-local-ai`)
- Custom categorized XDG Application Menu (`Huvaxstra CS Lab`)
- Custom animated Plymouth boot splash (`huvaxstra`) with 36 frames, progress bar, and LUKS passphrase prompt + `initramfs` rebuild (`plymouth-scripts`, `plymouth-plugin-script`)
- Isolated Kali Linux rolling environment via Distrobox (`huvaxstra-kali`)
- Persian font configuration (`Vazirmatn`, `Noto Naskh Arabic`), KDE defaults, and `us,ir` (`Alt+Shift`) keyboard layout
- University Lab auto-reset service (`huvaxstra-reset-guest.service`) for the `student` account
- Built-in `ujust` helper commands (`Huvaxstra Lab` & `Huvaxstra Agentic`)

## Built-in `ujust` Commands

**Huvaxstra Lab**
- `ujust kali-lab` — Launch or initialize the isolated Kali Linux Distrobox container
- `ujust setup-student-lab` — Create/configure the `student` user and lab group permissions
- `ujust reset-student` — Immediately reset the `student` home directory from `/etc/skel`
- `ujust verify-lab` — Verify installed CS, Security, Research, runtime, and agentic tools

**Huvaxstra Agentic**
- `ujust diagnose` — Print system diagnostics (OS, disk, memory, failed units, errors, core dumps, `rpm-ostree`)
- `ujust diagnose-ai` — Collect diagnostics and hand them to `opencode` for analysis
- `ujust agents` — List pre-installed and lazy-loadable AI coding agent CLIs
- `ujust setup-local-ai` — Start an isolated local Ollama container on `127.0.0.1:11434` via Podman

## Repository Setup (Cosign Signing)

Before triggering your first GitHub Actions build or running `bluebuild build` locally, generate a Sigstore Cosign key pair (leave the passphrase empty so GitHub Actions can sign non-interactively):

```bash
cosign generate-key-pair
```

1. Commit the generated `cosign.pub` to the root of this repository (or store it in a `COSIGN_PUBLIC_KEY` GitHub Actions secret).
2. Copy the contents of `cosign.key` into your GitHub repository under **Settings → Secrets and variables → Actions → New repository secret** named `SIGNING_SECRET`.
3. Never commit `cosign.key` (already listed in `.gitignore`).

## Building

- **GitHub Actions (recommended for full image)**: Push to `main` (or run the `bluebuild` workflow manually via `workflow_dispatch`) to build and publish `ghcr.io/<owner>/huvaxstra:latest`.
- **Local full build**:
  ```bash
  bluebuild build ./recipes/recipe.yml
  ```
- **Local lightweight Docker verification build** (verifies overlays, branding, Plymouth config, Persian fonts, desktop entries, `ujust`, scripts, and lab reset without pulling the full Kinoite base):
  ```bash
  docker build -f Containerfile.lite -t huvaxstra-os:lite .
  docker run -d --name huvaxstra-lite --hostname huvaxstra huvaxstra-os:lite
  docker exec huvaxstra-lite ujust verify-lab
  docker exec huvaxstra-lite ujust diagnose
  ```
- **Offline ISO generation**:
  ```bash
  bluebuild generate-iso --iso-name huvaxstra-os.iso image ghcr.io/<owner>/huvaxstra:latest
  ```

## Installation / Rebasing on Fedora Atomic

1. First switch to the unsigned image to install the Huvaxstra signing policy and public key:
   ```bash
   sudo bootc switch ghcr.io/<owner>/huvaxstra:latest
   sudo systemctl reboot
   ```
2. Then enforce container signature verification:
   ```bash
   sudo bootc switch --enforce-container-sigpolicy ghcr.io/<owner>/huvaxstra:latest
   sudo systemctl reboot
   ```

## University Lab Auto-Reset Setup

The `huvaxstra-reset-guest.service` unit automatically resets the `student` user's home directory from `/etc/skel` on every boot before the display manager starts (if the `student` account exists).

To create and configure the `student` account (including `wireshark` and `libvirt` group memberships):

```bash
sudo huvaxstra-lab-setup
# or
ujust setup-student-lab
```
