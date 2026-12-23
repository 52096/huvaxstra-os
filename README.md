<div align="center">

<img src="docs/assets/banner.svg" alt="Huvaxstra OS Banner" width="100%" />

<br />

[![Build OS Image](https://github.com/52096/huvaxstra-os/actions/workflows/build.yml/badge.svg)](https://github.com/52096/huvaxstra-os/actions/workflows/build.yml)
[![Generate ISO](https://github.com/52096/huvaxstra-os/actions/workflows/iso.yml/badge.svg)](https://github.com/52096/huvaxstra-os/actions/workflows/iso.yml)
[![Latest ISO](https://img.shields.io/github/v/release/52096/huvaxstra-os?label=ISO%20Release&color=00b8d4&labelColor=050b18)](https://github.com/52096/huvaxstra-os/releases)
[![Website](https://img.shields.io/badge/landing-Huvaxstra%20OS-ff79c6?labelColor=050b18)](https://52096.github.io/huvaxstra-os/)
[![Signed](https://img.shields.io/badge/signature-Cosign%20Verified-bfa35e?labelColor=050b18)](cosign.pub)
[![Arch](https://img.shields.io/badge/arch-x86__64-00b8d4?labelColor=050b18)](https://github.com/52096/huvaxstra-os/releases)
[![Persian](https://img.shields.io/badge/UX-EN%20%7C%20FA-bfa35e?labelColor=050b18)](#highlights)

<p>
  <a href="#boot-experience"><b>Boot Splash</b></a> ·
  <a href="#highlights"><b>Highlights</b></a> ·
  <a href="#architecture"><b>Architecture</b></a> ·
  <a href="#agentic-layer"><b>Agentic Layer</b></a> ·
  <a href="#cs-lab-toolchain"><b>Toolchain</b></a> ·
  <a href="#download-iso"><b>Download ISO</b></a> ·
  <a href="#ujust-commands"><b>Commands</b></a>
</p>

</div>

---

## Boot Experience

<div align="center">

<img src="docs/assets/boot-preview.gif" alt="Huvaxstra OS Animated Boot Splash Preview" width="760" />

<sub><i>Real preview rendered from the 36-frame animated Plymouth boot theme with live progress bar and LUKS disk-encryption prompt baked into <code>initramfs</code>.</i></sub>

</div>

---

## Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>&#x1F6E1;&#xFE0F; Immutable &amp; Rollback-Safe</h3>
      <p>The system core stays read-only and cryptographically signed. Every update is atomic—if anything goes wrong, one rollback command and reboot restores the previous working state.</p>
    </td>
    <td width="50%" valign="top">
      <h3>&#x1F916; Built-in Agentic Layer</h3>
      <p>Pre-wired with <b>OpenCode CLI v2</b>, 4 system-aware <b>Skills</b>, crash-to-agent diagnostics (<code>huvaxstra-doctor</code>), lazy-loaded launchers for optional agents, and optional offline <b>Ollama</b> in Podman.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>&#x1F393; University Lab Ready</h3>
      <p>Resets the <code>student</code> home directory automatically from <code>/etc/skel</code> on every boot before login. Includes non-root packet capture, KVM/libvirt virtualization, and an isolated Kali Linux container.</p>
    </td>
    <td width="50%" valign="top">
      <h3>&#x1F310; First-Class Persian &amp; Bilingual UX</h3>
      <p>Configured with <code>Vazirmatn</code> and <code>Noto Naskh Arabic</code> fonts (plus aliases for <code>B Nazanin</code>, <code>B Zar</code>, and <code>Tahoma</code>), <code>us,ir</code> (<code>Alt+Shift</code>) layout, <code>XePersian</code>/<code>bidi</code> LaTeX, and a bilingual menu.</p>
    </td>
  </tr>
</table>

---

## Architecture

```mermaid
flowchart TB
  CORE["Read-Only Signed OS Core<br/>(Atomic Updates & Instant Rollback)"]
  STACK["CS · Network · Security · Crypto · Research Stack<br/>(80+ Packages & Modern Runtimes)"]
  LAB["University Lab Layer<br/>(student Auto-Reset · Kali Distrobox · Wireshark · KVM)"]
  AGENT["Huvaxstra Agentic Layer<br/>(OpenCode v2 · 4 System Skills · doctor · Local Ollama)"]
  UX["Branded Bilingual UX<br/>(36-Frame Boot Splash · Vazirmatn · Huvaxstra CS Lab Menu)"]

  CORE --> STACK
  STACK --> LAB
  STACK --> AGENT
  LAB --> UX
  AGENT --> UX
```

---

## Agentic Layer

Huvaxstra OS treats AI coding and diagnostic agents as first-class citizens—without giving them permission to break the OS core.

```mermaid
flowchart LR
  ERR["System Error or Crash"] --> DOC["huvaxstra-doctor<br/>(ujust diagnose-ai)"]
  DOC --> SKILLS["4 Built-in System Skills<br/>(os · diagnose · lab · theme)"]
  SKILLS --> AI["OpenCode v2<br/>(or Local Ollama)"]
  AI --> FIX["Safe User-Space Fix<br/>or Atomic Rollback"]
```

| Component | Path / Command | Purpose |
| :--- | :--- | :--- |
| **OpenCode CLI v2** | `/usr/bin/opencode` | Pre-installed system-wide coding & diagnostic agent |
| **System Skills** | `/usr/share/huvaxstra/skills/` | `huvaxstra-os`, `huvaxstra-diagnose`, `huvaxstra-lab`, `huvaxstra-theme` (auto-linked into `~/.config/opencode/skills/` and `~/.agents/skills/`) |
| **Crash-to-Agent Doctor** | `huvaxstra-doctor` (`--agent`) | Collects OS health, failed units, boot errors, core dumps, and sends them to `opencode` |
| **Lazy Agent Launcher** | `huvaxstra-agent` | Installs `claude`, `codex`, or `gemini` into user space only on first demand |
| **Local Offline AI** | `ujust setup-local-ai` | Runs **Ollama** in an isolated Podman container at `http://127.0.0.1:11434` |

---

## CS Lab Toolchain

All tools are organized into five bilingual tracks inside the **`Huvaxstra CS Lab`** application menu:

| Track | Focus | Key Tools |
| :--- | :--- | :--- |
| **01. Programming & Dev** | Systems, web & backend | GCC/G++, Clang/LLVM, GDB/LLDB, Valgrind, CMake/Ninja, Python 3, Go, Rust/Cargo, Java, Node.js/npm, **TypeScript (`tsc`/`tsx`)**, **Bun**, Neovim, tmux, zsh, VS Code, DBeaver, Bruno, draw.io |
| **02. Network & Virtualization** | Packet analysis & VMs | Wireshark, tcpdump, Nmap, Netcat, iperf3, mtr, traceroute, socat, OpenVPN, WireGuard, QEMU/KVM, libvirt, virt-manager, Podman, Distrobox |
| **03. Security & Pentesting** | Auditing & reverse engineering | Isolated **Kali Linux Lab** (`huvaxstra-kali`), Radare2, Binwalk, Steghide, strace, ltrace, patchelf, John, Hashcat, Hydra, Aircrack-ng, Lynis, sqlmap, OWASP ZAP, KeePassXC |
| **04. Cryptography** | Applied crypto | OpenSSL, GnuPG, age, GMP, MPFR, libsodium, Crypto Shell |
| **05. Research & Thesis** | Scientific & Persian publishing | LaTeX + XePersian + bidi, GNU Octave, R, Graphviz, Pandoc, Zotero, Obsidian, LibreOffice, Okular |

---

## `ujust` Commands

| Group | Command | Description |
| :--- | :--- | :--- |
| **Huvaxstra Lab** | `ujust kali-lab` | Create (first run) or enter the isolated Kali Linux Distrobox container |
| **Huvaxstra Lab** | `ujust setup-student-lab` | Create/configure the `student` account with `wireshark` and `libvirt` groups |
| **Huvaxstra Lab** | `ujust reset-student` | Immediately wipe and restore `/home/student` from `/etc/skel` |
| **Huvaxstra Lab** | `ujust verify-lab` | Verify installed CS, security, research, runtime, and agentic tools |
| **Huvaxstra Agentic** | `ujust diagnose` | Print system, disk, memory, service, error, and tooling diagnostics |
| **Huvaxstra Agentic** | `ujust diagnose-ai` | Collect diagnostics and open root-cause analysis in `opencode` |
| **Huvaxstra Agentic** | `ujust agents` | List pre-installed and lazy-loadable AI coding agent CLIs |
| **Huvaxstra Agentic** | `ujust setup-local-ai` | Start an isolated local Ollama container (`127.0.0.1:11434`) |

---

## Download ISO

Bootable installer ISOs are published on the [**Releases**](https://github.com/52096/huvaxstra-os/releases) page in `1900 MB` chunks (to fit GitHub's 2 GB per-asset limit).

Download all `huvaxstra-os.iso.part-*` files plus `parts.sha256` and `huvaxstra-os.iso.sha256`, then verify and reassemble:

```bash
sha256sum -c parts.sha256
cat huvaxstra-os.iso.part-* > huvaxstra-os.iso
sha256sum -c huvaxstra-os.iso.sha256
```

To build a fresh ISO anytime, open **Actions → `generate-iso` → Run workflow**.

---

<details>
<summary><b>&#x1F504; Switching, Updates &amp; Signature Verification</b></summary>
<br />

1. Switch to the image to install the signing policy and public key:
   ```bash
   sudo bootc switch ghcr.io/52096/huvaxstra:latest
   sudo systemctl reboot
   ```
2. Enforce container signature verification:
   ```bash
   sudo bootc switch --enforce-container-sigpolicy ghcr.io/52096/huvaxstra:latest
   sudo systemctl reboot
   ```
3. Updates and rollbacks:
   ```bash
   sudo rpm-ostree upgrade   # or: os-update
   sudo rpm-ostree rollback  # revert to previous deployment
   ```

</details>

<details>
<summary><b>&#x1F9EA; University Lab Auto-Reset Setup</b></summary>
<br />

When a `student` user exists, `huvaxstra-reset-guest.service` runs automatically on every boot before the display manager starts, restoring `/home/student` from `/etc/skel` with proper permissions and SELinux labels.

```bash
sudo huvaxstra-lab-setup
# or
ujust setup-student-lab
```

</details>

<details>
<summary><b>&#x1F6E0;&#xFE0F; Building from Source &amp; Lightweight Docker Verification</b></summary>
<br />

**GitHub Actions**
1. Generate a passwordless Cosign key pair:
   ```bash
   cosign generate-key-pair
   # or:
   skopeo generate-sigstore-key --output-prefix cosign
   ```
2. Add repository secrets under **Settings → Secrets and variables → Actions → Repository secrets**:
   - `SIGNING_SECRET` — contents of your private key (`cosign.key` or `cosign.private`)
   - `COSIGN_PUBLIC_KEY` — contents of `cosign.pub`
3. Commit `cosign.pub` to the repository root (**never commit private keys**; both are listed in `.gitignore`).
4. Push to `main` or run the build workflow manually to publish `ghcr.io/<owner>/huvaxstra:latest`.

**Lightweight Local Verification (Docker)**
```bash
docker build -f Containerfile.lite -t huvaxstra-os:lite .
docker run -d --name huvaxstra-lite --hostname huvaxstra huvaxstra-os:lite
docker exec huvaxstra-lite ujust verify-lab
docker exec huvaxstra-lite ujust diagnose
```

**Local Full Image &amp; ISO**
```bash
bluebuild build ./recipes/recipe.yml
bluebuild generate-iso --iso-name huvaxstra-os.iso image ghcr.io/52096/huvaxstra:latest
```

</details>

---

<div align="center">
  <img src="docs/assets/logo.png" alt="Huvaxstra OS Logo" width="44" />
  <br />
  <sub><b>Huvaxstra OS</b> — Built for curiosity, security, and resilient engineering.</sub>
</div>
