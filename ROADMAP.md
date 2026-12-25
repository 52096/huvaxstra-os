# Huvax OS — Roadmap

Planned features and polish items to implement after validating the first booted ISO.

## v1.1 — Branding, Desktop & Tray

- [x] **Huvax Store (Catalog App, No Upload Server)**
  - Lightweight graphical catalog powered by a single `catalog.json` file.
  - One-click installs wired straight to official sources (`flatpak install flathub ...`, `distrobox`, and `ujust` recipes) — zero server hosting, zero manual uploads, automatic updates.
  - Organized by track (Dev, Network, Security, Crypto, Research, AI).

- [x] **Huvax Tray (`huvax-tray`)**
  - Real graphical system tray companion (KDE StatusNotifierItem / PyQt6), branded with **HUVI-BOT**.
  - Quick actions: system status & `huvax-doctor` (`opencode` analysis), launch **Kali Lab**, start/stop local **Ollama**, `verify-lab`, **Huvax Store**, and **Huvax Arcade**.

- [x] **GRUB Theme & ISO Boot Menu Rebranding (v1.1 pass)**
  - Added custom installed-system GRUB theme matching the `#050b18` / `#00e5ff` / `#bfa35e` palette and hexagon **H** emblem.
  - Added best-effort ISO GRUB boot menu remastering (`Install Huvax OS`, volume label `HUVAX-OS`) in `iso.yml`.
  - Follow-up: optional Anaconda WebUI `.buildstamp` / `product.img` header override.

- [x] **Default Nostalgic Desktop Wallpaper**
  - Installed `docs/assets/wallpaper.jpg` (nostalgic pixel twilight observatory theme) to `/usr/share/wallpapers/Huvax/` and configured it as the default desktop & lockscreen wallpaper.

- [x] **Huvax Arcade (Nostalgic Retro Game Center)**
  - RetroArch-backed launcher matching the nostalgic theme.
  - **Download once, play locally:** syncs a game library from a configurable external server URL (e.g., a self-hosted Iranian mirror) with checksum verification into local user storage so games run 100% offline after the first download.
  - Keeps game ROMs out of the Git repository and ISO image (clean repo, smaller ISO, legal separation).

- [x] **Desktop & First-Boot Fixes**
  - Removed automatic 12-app Flathub first-boot download storm (moved to `Huvax Store`) so boot logs stay clean.
  - Fixed menu icons (`Kali Linux Lab`, `Nmap`, `GNU Octave`) and added standard fallback XDG categories to all launchers.

## v1.2 — Slim Edition, Delta Updates & Smarter Agentic UX

- [x] **Huvax Alive (`org.huvax.alive` Interactive Wallpaper)**
  - Native KDE Plasma 6 QML wallpaper plugin inspired by DeskAlive: nostalgic observatory scene with twinkling stars, warm observatory lamp flicker, pointer-reactive lake shimmer ripples, roaming **HUVI-BOT** companion, and an Eco mode toggle in Wallpaper Settings.

- [x] **Top-Level Categorized Menu (`Huvax: ...`)**
  - Promoted all tracks (`AI & Arcade`, `Dev`, `Network`, `Security`, `Crypto`, `Research`) directly under `Applications` so KDE Plasma 6 Kickoff displays each group as its own sidebar category instead of flattening them into one list.

- [x] **Smart Delta Updates (`--chunkah` / Rechunking)**
  - Enabled `chunkah: true` in `build.yml` so small changes (wallpaper, tray, store, catalog) download tens of MB instead of multi-GB combined layers during `rpm-ostree upgrade`.

- [x] **Native Dark Theme (`HuvaxDark.colors`) & Shiny Classic-Modern UI**
  - Added `HuvaxDark.colors` (deep navy `#0b1020`, cyan `#6fd6e8`, antique gold `#ecc77e`) as the native KDE color scheme so the Tray menu, Kickoff, and desktop apps match seamlessly.
  - Upgraded `Huvax Store` and `Huvax Arcade` into shiny dark-navy/gold/cyan Qt6 launchers with per-game download, search, favorites, and `huvax-arcade-index`.

## v1.3 — Cultural Heritage, Shahnameh & Slim Edition

- [x] **Shahnameh Integration (شاهنامهٔ فردوسی)**
  - Added full offline **Shahnameh** corpus (`49,608` normalized couplets + `18` curated wisdom/resilience couplets).
  - Built **`huvax-shahnameh`** (searchable RTL PyQt6 reader in `HuvaxDark` with favorites & copy), **`huvax-beyt`** / `ujust beyt` (daily terminal greeting), `HUVI-BOT` tray notification & launcher, and subtle daily couplet overlay on the **`org.huvax.alive`** live wallpaper.

- [ ] **Slim Edition (`recipes/recipe-slim.yml`)**
  - Optional ~4.5–5.5 GB ISO for fast downloads and quick VM installs (<10 min).
  - Move heavy packages (`texlive-scheme-medium`, `R`, `octave`, selected compilers) into on-demand `ujust` / Distrobox setup commands (`ujust setup-research`, `ujust setup-dev`).

- [ ] **Direct Single-File ISO Hosting & Offline Lab Mirror**
  - Host the full single-file ISO on Object Storage (e.g., Cloudflare R2 or a self-hosted mirror) for fast, unsplit downloads.
  - Document an optional LAN offline bundle/mirror workflow for air-gapped university classrooms.

- [ ] **Automatic Crash-to-Agent Hook**
  - Optional notification trigger that offers to open `huvax-doctor --agent` whenever a desktop app crash dump is detected.

- [ ] **Optional Tiling Edition (Hyprland Variant)**
  - Keep the primary desktop easy and bilingual; consider a separate plaintext keyboard-driven tiling edition later.

## v2.0 — `huvax-link` (Rust Serverless P2P Comms Suite)

- [x] **Flagship Rust P2P Companion (`huvax-link` + modern PyQt6 `huvax-link-ui`)**
  - Auto-generates a unique cryptographic identity (Ed25519 keypair + `HX-XXXX-XXXX` Huvax Number + `huvax://peer/...` invite URI) with no central signup server.
  - **Phase 1:** Mutual Ed25519-authenticated X25519 + `ChaCha20-Poly1305` encrypted P2P file sharing (SHA-256 verified, path-traversal safe), P2P text chat, and automatic UDP LAN peer discovery.
  - **Phase 2:** 1-to-1 encrypted voice/video signaling and live `ChaCha20-Poly1305` UDP PCM audio streaming via native PipeWire (`pw-record`/`pw-play`) with ALSA fallback, incoming call banner, mute & live timer.
  - **Phase 3:** Serverless encrypted mesh group rooms (2–4+ peers) with room invite codes, member lists, and fan-out encrypted messaging.

## v2.1 — Optional Lab Server Suite (`ujust` + Podman)

- [ ] **`ujust setup-lab-mail` (Stalwart Mail Server)**
  - One-command **Stalwart** (Rust) deployment inside Podman for internal LAN/university mailboxes (SMTP / IMAP / JMAP / CalDAV / CardDAV) without relying on public port 25.

- [ ] **`ujust setup-meet` (Classroom SFU)**
  - Optional **LiveKit** container deployed on a single lab host for large multi-party video classes (20+ students) where pure P2P mesh bandwidth saturates.
