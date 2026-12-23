# Huvaxstra OS — Roadmap

Planned features and polish items to implement after validating the first booted ISO.

## v1.1 — Branding, Desktop & Tray

- [ ] **Huvaxstra Store (Catalog App, No Upload Server)**
  - Lightweight graphical catalog powered by a single `catalog.json` file.
  - One-click installs wired straight to official sources (`flatpak install flathub ...`, `distrobox`, and `ujust` recipes) — zero server hosting, zero manual uploads, automatic updates.
  - Organized by track (Dev, Network, Security, Crypto, Research, AI).

- [ ] **Huvaxstra Tray (`huvaxstra-tray`)**
  - Real graphical system tray companion (KDE StatusNotifierItem / PySide6 or Rust `ksni`), branded with **HUVI-BOT**.
  - Quick actions: system status & `huvaxstra-doctor` (`opencode` analysis), launch **Kali Lab**, start/stop local **Ollama**, `student` auto-reset status, `verify-lab`, and open **Huvaxstra Store**.

- [ ] **Full Installer & GRUB Rebranding**
  - Patch ISO installer branding (`product.img` / `.buildstamp` + `#050b18` / `#00e5ff` header theme) so the installer displays **Huvaxstra OS** instead of upstream defaults.
  - Update ISO boot menu (`grub.cfg` / `isolinux.cfg`) to `Install Huvaxstra OS` and set ISO volume label to `HUVAXSTRA-OS`.
  - Add a custom installed-system GRUB theme matching the `#050b18` / `#00e5ff` / `#bfa35e` palette and hexagon **H** emblem.

- [ ] **Default Nostalgic Desktop Wallpaper**
  - Install `docs/assets/wallpaper.jpg` (nostalgic pixel twilight observatory theme) to `/usr/share/wallpapers/Huvaxstra/` and configure it as the default desktop & lockscreen wallpaper.

- [ ] **Huvaxstra Arcade (Nostalgic Retro Game Center)**
  - RetroArch-backed pixel launcher (e.g., `Genesis Plus GX` core) matching the nostalgic theme.
  - **Download once, play locally:** syncs a game library from a configurable external server URL (e.g., a self-hosted Iranian mirror) with checksum verification into local user storage so games run 100% offline after the first download.
  - Keeps game ROMs out of the Git repository and ISO image (clean repo, smaller ISO, legal separation).

- [ ] **Desktop Polish from First Boot Review**
  - Review and refine `Huvaxstra CS Lab` menu icons/categories, Persian font rendering (`Vazirmatn`), `us,ir` (`Alt+Shift`) switching, and Plymouth animation timing based on live VM screenshots.

## v1.2 — Slim Edition, Hosting & Smarter Agentic UX

- [ ] **Slim Edition (`recipes/recipe-slim.yml`)**
  - Optional ~4.5–5.5 GB ISO for fast downloads and quick VM installs (<10 min).
  - Move heavy packages (`texlive-scheme-medium`, `R`, `octave`, selected compilers) into on-demand `ujust` / Distrobox setup commands (`ujust setup-research`, `ujust setup-dev`).

- [ ] **Direct Single-File ISO Hosting & Offline Lab Mirror**
  - Host the full single-file ISO on Object Storage (e.g., Cloudflare R2 or a self-hosted mirror) for fast, unsplit downloads.
  - Document an optional LAN offline bundle/mirror workflow for air-gapped university classrooms.

- [ ] **Automatic Crash-to-Agent Hook**
  - Optional notification trigger that offers to open `huvaxstra-doctor --agent` whenever a desktop app crash dump is detected.

- [ ] **Optional Tiling Edition (Hyprland Variant)**
  - Keep the primary desktop easy and bilingual; consider a separate plaintext keyboard-driven tiling edition later.

## v2.0 — `huvaxstra-link` (Rust Serverless P2P Comms Suite)

- [ ] **Flagship Rust P2P Companion built on `iroh`**
  - Auto-generates a unique cryptographic identity (Ed25519 Node ID) on every OS install with no central signup server.
  - **Phase 1:** Encrypted P2P file sharing (`iroh-blobs`, AirDrop-style between Huvaxstra machines) and P2P text chat (`iroh-gossip`).
  - **Phase 2:** 1-to-1 encrypted voice & video calls (Opus / WebRTC over secure signaling) + optional LAN/mDNS peer discovery.
  - **Phase 3:** Small serverless group rooms (2–4 peers).

## v2.1 — Optional Lab Server Suite (`ujust` + Podman)

- [ ] **`ujust setup-lab-mail` (Stalwart Mail Server)**
  - One-command **Stalwart** (Rust) deployment inside Podman for internal LAN/university mailboxes (SMTP / IMAP / JMAP / CalDAV / CardDAV) without relying on public port 25.

- [ ] **`ujust setup-meet` (Classroom SFU)**
  - Optional **LiveKit** container deployed on a single lab host for large multi-party video classes (20+ students) where pure P2P mesh bandwidth saturates.
