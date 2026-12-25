<div align="center">

<img src="docs/assets/banner.svg" alt="Huvax OS Banner" width="100%" />

<br />

[![Build OS Image](https://github.com/52096/huvaxstra-os/actions/workflows/build.yml/badge.svg)](https://github.com/52096/huvaxstra-os/actions/workflows/build.yml)
[![Build Slim](https://github.com/52096/huvaxstra-os/actions/workflows/build-slim.yml/badge.svg)](https://github.com/52096/huvaxstra-os/actions/workflows/build-slim.yml)
[![Generate ISO](https://github.com/52096/huvaxstra-os/actions/workflows/iso.yml/badge.svg)](https://github.com/52096/huvaxstra-os/actions/workflows/iso.yml)
[![Website](https://img.shields.io/badge/website-huvax.ir-6fd6e8?labelColor=050b18)](https://huvax.ir/)
[![Version](https://img.shields.io/badge/release-v2.1-ecc77e?labelColor=050b18)](#highlights)
[![Skills](https://img.shields.io/badge/agent%20skills-16%20audited-78e8b8?labelColor=050b18)](#agentic-layer)
[![Arcade](https://img.shields.io/badge/arcade-1699%20games-e598b5?labelColor=050b18)](https://huvax.ir/arcade-pro.html)
[![Signed](https://img.shields.io/badge/signature-Cosign%20Verified-bfa35e?labelColor=050b18)](cosign.pub)
[![Persian](https://img.shields.io/badge/UX-EN%20%7C%20FA-bfa35e?labelColor=050b18)](#highlights)

<p>
  <a href="#boot-experience"><b>Boot Splash</b></a> ·
  <a href="#highlights"><b>Highlights</b></a> ·
  <a href="#huvax-link-v20"><b>Huvax Link</b></a> ·
  <a href="#agentic-layer"><b>Agentic Layer</b></a> ·
  <a href="#cs-lab-toolchain"><b>Toolchain</b></a> ·
  <a href="#editions"><b>Full vs Slim</b></a> ·
  <a href="#ujust-commands"><b>Commands</b></a>
</p>

</div>

---

## Boot Experience

<div align="center">

<img src="docs/assets/boot-preview.gif" alt="Huvax OS Animated Boot Splash Preview" width="760" />

<sub><i>Real preview rendered from the 36-frame animated boot splash with live progress bar and LUKS disk-encryption prompt.</i></sub>

</div>

---

## Why the Name "Huvax" (هووخشتره)?

**Huvax** comes from **Huvaxštra (هووخشتره — Cyaxares)**, the visionary king of the ancient Iranian **Medes** (c. 625–585 BCE). In Old Persian, his name means **"good ruler" / "possessor of noble sovereignty"** (*hu-* "good" + *xšaθra* "rule/sovereignty"). He built the first truly organized army in Iranian history and united diverse peoples into a resilient, independent empire.

We carry that proud name into modern computing: a disciplined, independent, rollback-safe operating system built to empower Iranian students, engineers, and security researchers.

---

## Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>&#x1F6E1;&#xFE0F; Immutable &amp; Rollback-Safe</h3>
      <p>The system core stays read-only and cryptographically signed. Every update is atomic—if anything goes wrong, one rollback command and reboot restores the previous working state.</p>
    </td>
    <td width="50%" valign="top">
      <h3>&#x1F916; Built-in Agentic Layer (16 Skills)</h3>
      <p>Pre-wired with <b>OpenCode CLI v2</b>, <b>16 audited system skills</b>, offline <b>ProdCheck</b> (4,337 checks), crash-to-agent diagnostics (<code>huvax-doctor</code>), and local offline <b>Ollama</b> in Podman.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>&#x1F517; Huvax Link v2.0 (Rust P2P)</h3>
      <p>Zero-server encrypted peer-to-peer suite built in Rust (<code>Ed25519 + X25519 + ChaCha20-Poly1305</code>): LAN auto-discovery, encrypted chat, SHA-256 file drop, PipeWire voice calls, and mesh group rooms.</p>
    </td>
    <td width="50%" valign="top">
      <h3>&#x1F3DB;&#xFE0F; Persian Heritage &amp; Live Sky</h3>
      <p>Interactive astronomical day/night wallpaper with real sun arc and lunar phase, Iranian pixel-art scenes, offline <b>Shahnameh</b> SQLite library (<b>61 books, 777 stories, 49,610 verses</b>), and nostalgic Sega Arcade.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>&#x1F980; Matrix-Style Rust Hub &amp; Guide</h3>
      <p><b><code>huvax-hub</code></b> is a 6-tab hacker/Matrix-styled Rust TUI with live Matrix digital rain, CPU/RAM/disk gauges, tool scanner, and launchpad. Paired with the bilingual desktop &amp; CLI <b><code>Huvax Guide</code></b>.</p>
    </td>
    <td width="50%" valign="top">
      <h3>&#x1F393; University Lab Ready</h3>
      <p>Auto-resets the <code>student</code> home directory from <code>/etc/skel</code> on every boot. Includes isolated Kali Linux container, optional <b>Stalwart</b> mail server, and <b>LiveKit</b> classroom SFU.</p>
    </td>
  </tr>
</table>

---

## Signature Applications

| App | Command | Description |
| :--- | :--- | :--- |
| **Huvax Link** | `huvax-link-ui` (`link`) | Serverless E2EE P2P messenger, file drop, voice calls & mesh rooms (`HX-XXXX-XXXX`) |
| **Huvax Hub** | `huvax-hub` (`hub`) | 6-tab Matrix-phosphor Rust TUI (`SYS`, `EXEC`, `ARSENAL`, `CODEX`, `DIAG`, `MANUAL`) |
| **Huvax Guide** | `huvax-guide` (`guide`) | Sleek bilingual desktop & CLI handbook (`--cli`) with live search, Copy & Run |
| **Huvax Shahnameh** | `huvax-shahnameh` | 3-pane structured offline library: 61 books, 777 stories, 49,610 verses, Midnight/Parchment themes |
| **Huvax Store** | `huvax-store` | Bilingual 30-item catalog synced live from `huvax.ir` with offline fallback |
| **Huvax Arcade** | `huvax-arcade` | Nostalgic Sega Genesis launcher with SHA-256 verified downloads & local offline play |
| **HUVI-BOT Tray** | `huvax-tray` | Native system tray companion for one-click access to all Huvax tools |

---

## Architecture

```mermaid
flowchart TB
  CORE["Read-Only Signed OS Core<br/>(Atomic Updates & Instant Rollback)"]
  STACK["CS · Network · Security · Crypto · Research Stack<br/>(Full or Slim On-Demand Editions)"]
  COMMS["Huvax Link v2.0 & Lab Servers<br/>(Rust E2EE P2P · Stalwart Mail · LiveKit SFU)"]
  AGENT["Huvax Agentic Layer<br/>(OpenCode v2 · 16 Skills · ProdCheck · Ollama)"]
  UX["Persian Heritage & Branded UX<br/>(Live Sky · Iranian Scenes · Shahnameh · Huvax Hub · Guide)"]

  CORE --> STACK
  STACK --> COMMS
  STACK --> AGENT
  COMMS --> UX
  AGENT --> UX
```

---

## `huvax-link` v2.0

Every Huvax OS install automatically generates a unique **Ed25519 identity** and memorable **Huvax Number (`HX-XXXX-XXXX`)** — no central account server required:

- **Phase 1:** Automatic UDP LAN discovery (`47800/udp`), E2EE chat, and SHA-256 verified chunked file drop (`~/Downloads/HuvaxLink/`).
- **Phase 2:** 1-to-1 encrypted voice calls via native PipeWire (`pw-record`/`pw-play`) with per-call `ChaCha20-Poly1305` keys + incoming call banner & video signaling UI.
- **Phase 3:** Serverless mesh group rooms (`HX-ROOM-XXXXXX`) with fan-out E2EE encryption across 2–4+ peers.

---

## Agentic Layer

All **16 audited text-only skills** live in `/usr/share/huvax/skills/` and auto-link into user config (`~/.config/opencode/skills/` and `~/.agents/skills/`):

`huvax-os` · `huvax-diagnose` · `huvax-lab` · `huvax-theme` · `huvax-security` · `huvax-rust` · `huvax-ethical-methodology` · `huvax-pentestgpt` · `huvax-shannon` · `huvax-sysadmin` · `huvax-prodcheck` · `huvax-linuxscp` · `huvax-kelvin` · `huvax-link` · `huvax-lab-mail` · `huvax-meet`

Plus:
- **`huvax-prodcheck`** — zero-dependency offline pre-production gate engine (**4,337 checks, 373 critical blockers**)
- **`huvax-doctor --agent`** — collects system/boot errors and hands them to `opencode`
- **`ujust setup-local-ai`** — isolated local Ollama container on `127.0.0.1:11434`

---

## CS Lab Toolchain

| Track | Focus | Key Tools |
| :--- | :--- | :--- |
| **01. Dev & Code** | Systems, web & backend | GCC/G++, Clang/LLVM, GDB/LLDB, Valgrind, CMake/Ninja, Python 3, Go, Rust/Cargo, Java, Node.js, **TypeScript**, **Bun**, Neovim, tmux, zsh, VS Code, DBeaver, Bruno |
| **02. Network & P2P** | Analysis, VMs & comms | **Huvax Link**, Wireshark, tcpdump, Nmap, iperf3, mtr, WireGuard, OpenVPN, QEMU/KVM, Podman, Distrobox, **LinuxSCP** (Store) |
| **03. Security** | Auditing & isolated labs | **Kali Lab** (Distrobox), **PentestGPT** & **Shannon** (`ujust`), Radare2, Binwalk, sqlmap, John, Hashcat, Hydra, Aircrack-ng, Lynis, OWASP ZAP |
| **04. Cryptography** | Applied crypto | OpenSSL, GnuPG, age, GMP, MPFR, libsodium, Cosign verified OS |
| **05. Research & EDA** | Science & hardware | XeLaTeX + XePersian + bidi, GNU Octave, R, Graphviz, Pandoc, **Kelvin PCB** (Store), Zotero, Obsidian |

---

## Editions

| Edition | Recipe | Approximate Size | Best For |
| :--- | :--- | :--- | :--- |
| **Full Edition** | `recipes/recipe.yml` | ~7–9 GB | Offline university labs, complete all-in-one install |
| **Slim Edition** | `recipes/recipe-slim.yml` | ~4.5–5.5 GB | Fast downloads & quick VMs (add heavy stacks via `ujust setup-research` / `ujust setup-dev`) |

---

## `ujust` Commands

| Group | Command | Description |
| :--- | :--- | :--- |
| **Network** | `ujust link` / `link-id` / `link-doctor` | Open Huvax Link P2P suite, view `HX-XXXX-XXXX`, diagnose audio/ports |
| **Agentic** | `ujust hub` / `guide` / `diagnose-ai` | Launch Matrix Rust TUI, bilingual Handbook, or AI root-cause diagnosis |
| **Agentic** | `ujust agents` / `setup-local-ai` | List AI coding agents or start isolated local Ollama |
| **Heritage** | `ujust beyt` / `shahnameh` | Print a Ferdowsi couplet or open the 61-book offline Shahnameh library |
| **Lab Server** | `ujust setup-lab-mail` | Deploy **Stalwart** (Rust) mail server in rootless Podman |
| **Lab Server** | `ujust setup-meet` | Deploy **LiveKit** SFU classroom video server in Podman |
| **Security** | `ujust kali-lab` / `prodcheck` | Enter isolated Kali container or run offline 4,337-check ProdCheck |
| **Security** | `ujust setup-pentestgpt` / `setup-shannon` | Prepare authorized isolated PentestGPT / Shannon workspaces |
| **Store Extras** | `ujust setup-linuxscp` / `setup-kelvin` | Install LinuxSCP (Rust SFTP) or Kelvin (Rust PCB + MCP) in user space |
| **Slim Extras** | `ujust setup-research` / `setup-dev` | Add heavy XePersian/R/Octave or compiler toolchains via Distrobox |
| **Lab Ops** | `ujust setup-student-lab` / `reset-student` / `verify-lab` | Manage auto-resetting student accounts & verify installed tooling |

---

<details>
<summary><b>&#x1F504; Switching, Updates &amp; Signature Verification</b></summary>
<br />

```bash
# Switch to Full Edition
sudo bootc switch ghcr.io/52096/huvax:latest && sudo systemctl reboot

# Or Slim Edition
sudo bootc switch ghcr.io/52096/huvax-slim:latest && sudo systemctl reboot

# Routine atomic updates & rollback
sudo rpm-ostree upgrade   # or: os-update
sudo rpm-ostree rollback  # revert to previous deployment
```

</details>

<details>
<summary><b>&#x1F6E0;&#xFE0F; Building Locally</b></summary>
<br />

```bash
bluebuild validate ./recipes/recipe.yml
bluebuild validate ./recipes/recipe-slim.yml
bluebuild build ./recipes/recipe.yml
bluebuild generate-iso --iso-name huvax-os.iso image ghcr.io/52096/huvax:latest
```

</details>

---

<div align="center">
  <img src="docs/assets/logo.png" alt="Huvax OS Logo" width="44" />
  <br />
  <sub><b>Huvax OS</b> — Built for curiosity, security, and resilient engineering.</sub>
</div>
