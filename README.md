# Huvaxstra OS

**Huvaxstra OS** is an immutable, atomic, agent-ready Linux distribution engineered for **Computer Science education, cybersecurity labs, software engineering, cryptography, and academic research**.

Built around a read-only system core with atomic updates, rollback safety, and cryptographic image verification, Huvaxstra OS delivers a reproducible workstation that stays clean across semesters, student rotations, and AI-assisted workflows.

---

## Why Huvaxstra OS?

- **Immutable & Rollback-Safe:** System files stay read-only and verified by signature. Updates are atomic, and reverting a bad upgrade is a single rollback and reboot.
- **Built for AI Agents (Agentic Layer):** Ships with **OpenCode CLI v2**, system-aware **Skills**, crash-to-agent diagnostics, lazy-loaded launchers for optional coding agents, and an isolated local **Ollama** workflow—without bloating the base image.
- **Classroom & Lab Ready:** Automatically resets the `student` account from `/etc/skel` on every boot before login, configures non-root packet capture, and isolates offensive security tooling inside a dedicated Kali Linux container.
- **First-Class Persian & Bilingual UX:** Native `Vazirmatn` and `Noto Naskh Arabic` font configuration (with aliases for `B Nazanin`, `B Zar`, and `Tahoma`), `us,ir` (`Alt+Shift`) keyboard switching, `XePersian` / `bidi` LaTeX support, and a bilingual English/Persian application menu.
- **Branded Boot Experience:** Custom 36-frame animated boot splash with progress bar and LUKS disk-encryption prompt baked into `initramfs`.

---

## What's Inside

### Organized Application Menu (`Huvaxstra CS Lab`)

| Category | Focus | Highlights |
| :--- | :--- | :--- |
| **01. Programming & Dev** | Systems, web & backend | GCC/G++, Clang/LLVM, GDB/LLDB, Valgrind, CMake/Ninja, Python 3, Go, Rust/Cargo, Java, Node.js/npm, TypeScript (`tsc`/`tsx`), Bun, Neovim, tmux, zsh, VS Code, DBeaver, Bruno, draw.io |
| **02. Network & Virtualization** | Packet analysis & VMs | Wireshark, tcpdump, Nmap, Netcat, iperf3, mtr, traceroute, socat, OpenVPN, WireGuard, QEMU/KVM, libvirt, virt-manager, Podman, Distrobox |
| **03. Security & Pentesting** | Auditing & RE | Isolated Kali Linux Lab (`huvaxstra-kali`), Radare2, Binwalk, Steghide, strace, ltrace, patchelf, John, Hashcat, Hydra, Aircrack-ng, Lynis, sqlmap, OWASP ZAP, KeePassXC |
| **04. Cryptography** | Applied crypto | OpenSSL, GnuPG, age, GMP, MPFR, libsodium, Crypto Shell |
| **05. Research & Thesis** | Scientific & Persian publishing | LaTeX + XePersian + bidi, GNU Octave, R, Graphviz, Pandoc, Zotero, Obsidian, LibreOffice, Okular |

### Built-in Agentic Layer

Huvaxstra OS integrates AI coding and diagnostic workflows directly into user space while keeping the OS core protected:

- **Pre-installed:** `opencode` (v2) at `/usr/bin/opencode`
- **4 System Skills** (`/usr/share/huvaxstra/skills/`, automatically linked into `~/.config/opencode/skills/` and `~/.agents/skills/`):
  - `huvaxstra-os` — immutable OS rules, atomic updates, and runtime conventions
  - `huvaxstra-diagnose` — crash, journal, and failed-service investigation workflow
  - `huvaxstra-lab` — lab reset service, Kali container, and group permissions
  - `huvaxstra-theme` — safe plaintext customization for Persian fonts, keyboard, and desktop defaults
- **Crash-to-Agent Diagnostics:** `huvaxstra-doctor` collects OS health, disk/memory usage, failed units, boot errors, and core dumps—and hands the report straight to `opencode` with `--agent`.
- **Lazy-Loaded Agent Launcher:** `huvaxstra-agent` installs optional CLIs (`claude`, `codex`, `gemini`) into user space only on first demand.
- **Offline Local AI:** Spin up **Ollama** inside an isolated Podman container bound to `127.0.0.1:11434`.

---

## Command Reference (`ujust`)

### Huvaxstra Lab
| Command | Description |
| :--- | :--- |
| `ujust kali-lab` | Create (first run) or enter the isolated Kali Linux Distrobox container |
| `ujust setup-student-lab` | Create/configure the `student` account with `wireshark` and `libvirt` groups |
| `ujust reset-student` | Immediately wipe and restore the `student` home directory from `/etc/skel` |
| `ujust verify-lab` | Check installed CS, security, research, runtime, and agentic tools |

### Huvaxstra Agentic
| Command | Description |
| :--- | :--- |
| `ujust diagnose` | Print system, error, service, and tooling diagnostics |
| `ujust diagnose-ai` | Collect diagnostics and open root-cause analysis in `opencode` |
| `ujust agents` | List pre-installed and lazy-loadable AI coding agent CLIs |
| `ujust setup-local-ai` | Start an isolated local Ollama container (`http://127.0.0.1:11434`) |

---

## Getting the Bootable ISO

Official ISO builds are published as split release assets under [Releases](https://github.com/52096/huvaxstra-os/releases) (1900 MB chunks to fit GitHub's 2 GB per-asset limit).

Download all `huvaxstra-os.iso.part-*` files along with `parts.sha256` and `huvaxstra-os.iso.sha256`, then verify and reassemble:

```bash
sha256sum -c parts.sha256
cat huvaxstra-os.iso.part-* > huvaxstra-os.iso
sha256sum -c huvaxstra-os.iso.sha256
```

You can trigger a fresh ISO build anytime from **Actions → `generate-iso` → Run workflow**.

---

## Switching & Updating Existing Atomic Systems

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
3. Future updates & rollbacks:
   ```bash
   sudo rpm-ostree upgrade   # or: os-update
   sudo rpm-ostree rollback  # revert to previous deployment
   ```

---

## University Lab Auto-Reset

When a `student` user exists, `huvaxstra-reset-guest.service` runs automatically on every boot before the display manager starts, restoring `/home/student` from `/etc/skel` with proper permissions and SELinux labels.

```bash
sudo huvaxstra-lab-setup
# or
ujust setup-student-lab
```

---

## Building from Source

### GitHub Actions (Recommended)
1. Generate a passwordless Cosign key pair:
   ```bash
   cosign generate-key-pair
   # or, if skopeo is installed:
   skopeo generate-sigstore-key --output-prefix cosign
   ```
2. Add repository secrets under **Settings → Secrets and variables → Actions → Repository secrets**:
   - `SIGNING_SECRET` — contents of your private key (`cosign.key` or `cosign.private`)
   - `COSIGN_PUBLIC_KEY` — contents of `cosign.pub`
3. Commit `cosign.pub` to the repository root (**never commit private keys**; both are listed in `.gitignore`).
4. Push to `main` or run the build workflow manually to publish `ghcr.io/<owner>/huvaxstra:latest`.

### Local Lightweight Verification (Docker)
Verify overlays, branding, splash theme config, Persian fonts, desktop entries, `ujust`, agentic helpers, and lab reset without downloading the full OS image:

```bash
docker build -f Containerfile.lite -t huvaxstra-os:lite .
docker run -d --name huvaxstra-lite --hostname huvaxstra huvaxstra-os:lite
docker exec huvaxstra-lite ujust verify-lab
docker exec huvaxstra-lite ujust diagnose
```

### Local Full Image & ISO
```bash
bluebuild build ./recipes/recipe.yml
bluebuild generate-iso --iso-name huvaxstra-os.iso image ghcr.io/52096/huvaxstra:latest
```
