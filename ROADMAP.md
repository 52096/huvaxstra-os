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
