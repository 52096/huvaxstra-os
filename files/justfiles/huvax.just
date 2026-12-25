# Launch or initialize the isolated Kali Linux Distrobox container
[group('Huvax Lab')]
kali-lab:
    /usr/bin/huvax-kali

# Create/configure the student user and lab group permissions
[group('Huvax Lab')]
setup-student-lab:
    sudo /usr/bin/huvax-lab-setup

# Immediately reset the student home directory from /etc/skel
[group('Huvax Lab')]
reset-student:
    sudo /usr/bin/huvax-reset-guest

# Verify installed Huvax CS, Security & Research tools
[group('Huvax Lab')]
verify-lab:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "=== Huvax OS Tooling Check ==="
    for cmd in gcc g++ clang gdb python3 go rustc cargo node npm tsc tsx bun opencode huvax-hub huvax-link huvax-link-ui huvax-guide huvax-prodcheck huvax-doctor huvax-agent huvax-store huvax-arcade huvax-arcade-index huvax-tray huvax-shahnameh huvax-beyt javac nvim tmux zsh podman wireshark nmap tcpdump radare2 binwalk sqlmap john hashcat hydra aircrack-ng xelatex octave R pandoc distrobox; do
        if command -v "$cmd" &>/dev/null; then
            printf "  [OK]   %s (%s)\n" "$cmd" "$(command -v "$cmd")"
        else
            printf "  [MISS] %s\n" "$cmd"
        fi
    done
    echo "Plymouth theme: $(plymouth-set-default-theme 2>/dev/null || echo unknown)"
    echo "Huvax skills: $(ls -1 /usr/share/huvax/skills 2>/dev/null | wc -l)"

# Print a Ferdowsi Shahnameh couplet (pass --daily or --all)
[group('Huvax Heritage')]
beyt mode="":
    /usr/bin/huvax-beyt {{ "{{" }}mode{{ "}}" }}

# Launch the offline searchable Shahnameh reader
[group('Huvax Heritage')]
shahnameh:
    /usr/bin/huvax-shahnameh

# Open Huvax Link (serverless encrypted P2P chat, file drop, calls & mesh rooms)
[group('Huvax Network')]
link:
    /usr/bin/huvax-link-ui

# Print your Huvax Link cryptographic identity and Huvax Number (HX-XXXX-XXXX)
[group('Huvax Network')]
link-id:
    /usr/bin/huvax-link id

# Run Huvax Link diagnostics (audio backend, IP, ports & firewall rules)
[group('Huvax Network')]
link-doctor:
    /usr/bin/huvax-link doctor

# Launch the Huvax Hub Rust TUI command center
[group('Huvax Agentic')]
hub:
    /usr/bin/huvax-hub

# Open the sleek desktop Huvax OS Handbook (pass --cli for terminal output)
[group('Huvax Agentic')]
guide mode="":
    /usr/bin/huvax-guide {{ "{{" }}mode{{ "}}" }}

# Print Huvax OS system & error diagnostics
[group('Huvax Agentic')]
diagnose:
    /usr/bin/huvax-doctor

# Collect diagnostics and hand them to OpenCode for root-cause analysis
[group('Huvax Agentic')]
diagnose-ai:
    /usr/bin/huvax-doctor --agent

# List pre-installed and lazy-loadable AI coding agents
[group('Huvax Agentic')]
agents:
    /usr/bin/huvax-agent list

# Run offline ProdCheck pre-production checklist (4,337 checks, 373 release blockers)
[group('Huvax Security Labs')]
prodcheck args="--gate --limit 25 -f markdown":
    /usr/bin/huvax-prodcheck {{ "{{" }}args{{ "}}" }}

# Install LinuxSCP (WinSCP-style dual-pane Rust SFTP client) in user space
[group('Huvax Store Extras')]
setup-linuxscp:
    #!/usr/bin/env bash
    set -euo pipefail
    APP_ID="io.github.theflyingjay.LinuxSCP"
    if flatpak info "$APP_ID" &>/dev/null; then
        echo "LinuxSCP is already installed (${APP_ID}). Launch with: flatpak run ${APP_ID}"
        exit 0
    fi
    TMP_DIR="$(mktemp -d)"
    trap 'rm -rf "$TMP_DIR"' EXIT
    echo "Fetching latest LinuxSCP x86_64 Flatpak release..."
    URL="$(curl -fsSL https://api.github.com/repos/theflyingjay/linuxscp/releases/latest | python3 -c "
    import json, sys
    assets = json.load(sys.stdin).get('assets', [])
    hits = [a['browser_download_url'] for a in assets if a['name'].endswith('.flatpak') and ('x86_64' in a['name'] or 'amd64' in a['name'])]
    print(hits[0] if hits else '')
    ")"
    if [ -z "$URL" ]; then
        echo "Could not auto-detect .flatpak asset. Visit: https://github.com/theflyingjay/linuxscp/releases"
        exit 1
    fi
    curl -fsSL "$URL" -o "${TMP_DIR}/linuxscp.flatpak"
    flatpak install --user -y "${TMP_DIR}/linuxscp.flatpak"
    echo "Installed! Launch with: flatpak run ${APP_ID}"
    echo "Skill reference: /usr/share/huvax/skills/huvax-linuxscp/SKILL.md"

# Install Kelvin (fast Rust KiCad 10 PCB designer with built-in MCP server) in user space
[group('Huvax Store Extras')]
setup-kelvin:
    #!/usr/bin/env bash
    set -euo pipefail
    DEST="${HOME}/.local/share/kelvin"
    BIN_LINK="${HOME}/.local/bin/kelvin"
    mkdir -p "$DEST" "${HOME}/.local/bin"
    TMP_DIR="$(mktemp -d)"
    trap 'rm -rf "$TMP_DIR"' EXIT
    echo "Fetching latest Kelvin Linux x86_64 release..."
    URL="$(curl -fsSL https://api.github.com/repos/hridaya423/kelvin/releases/latest | python3 -c "
    import json, sys
    assets = json.load(sys.stdin).get('assets', [])
    hits = [a['browser_download_url'] for a in assets if ('linux' in a['name'].lower()) and (a['name'].endswith('.tar.gz') or a['name'].endswith('.tar.xz') or a['name'].endswith('.tgz')) and ('x86_64' in a['name'].lower() or 'amd64' in a['name'].lower())]
    print(hits[0] if hits else '')
    ")"
    if [ -z "$URL" ]; then
        echo "Could not auto-detect Linux tarball asset. Visit: https://trykelvin.app/ or https://github.com/hridaya423/kelvin/releases"
        exit 1
    fi
    ARCHIVE="${TMP_DIR}/kelvin.tar"
    curl -fsSL "$URL" -o "$ARCHIVE"
    rm -rf "${DEST:?}/"*
    tar -xf "$ARCHIVE" -C "$DEST"
    FOUND_BIN="$(find "$DEST" -type f -executable -name '*kelvin*' | head -n 1)"
    if [ -n "$FOUND_BIN" ]; then
        ln -sf "$FOUND_BIN" "$BIN_LINK"
        echo "Installed! Run: kelvin"
    else
        echo "Extracted to ${DEST} — check contents to locate the executable."
    fi
    echo "Skill reference: /usr/share/huvax/skills/huvax-kelvin/SKILL.md"

# Prepare isolated PentestGPT workspace in ~/huvax-labs/PentestGPT (authorized labs/CTFs only)
[group('Huvax Security Labs')]
setup-pentestgpt:
    #!/usr/bin/env bash
    set -euo pipefail
    LAB_DIR="${HOME}/huvax-labs/PentestGPT"
    mkdir -p "${HOME}/huvax-labs"
    if [ -d "$LAB_DIR/.git" ]; then
        echo "PentestGPT already cloned at: ${LAB_DIR}"
    else
        git clone --recurse-submodules https://github.com/GreyDGL/PentestGPT.git "$LAB_DIR"
    fi
    echo ""
    echo "=== PentestGPT Ready (Authorized & Isolated Labs Only) ==="
    echo "Path: ${LAB_DIR}"
    echo "Next steps (container mode recommended):"
    echo "  cd ${LAB_DIR}"
    echo "  make docker-build && make docker-login"
    echo "  make docker-run TARGET=http://127.0.0.1:8000 BACKEND=claude MODE=ctf"
    echo ""
    echo "Safety: Never mount ~/.ssh or private keys; run only against authorized lab/CTF targets."
    echo "Skill reference: /usr/share/huvax/skills/huvax-pentestgpt/SKILL.md"

# Prepare isolated Shannon white-box web audit workspace (staging/local apps only)
[group('Huvax Security Labs')]
setup-shannon:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p "${HOME}/huvax-labs/shannon"
    echo "=== Shannon White-Box Audit Setup Check ==="
    if command -v node &>/dev/null; then
        echo "  [OK]   node ($(node -v)) — Shannon requires Node.js 22+"
    else
        echo "  [MISS] node"
    fi
    if command -v docker &>/dev/null; then
        echo "  [OK]   docker ($(command -v docker))"
    elif command -v podman &>/dev/null; then
        echo "  [INFO] podman detected ($(command -v podman)) — enable socket if Docker API is required"
    else
        echo "  [MISS] docker / podman"
    fi
    echo ""
    echo "Next steps (authorized STAGING or local apps only):"
    echo "  1) Configure provider:  npx @keygraph/shannon@latest setup"
    echo "  2) Run white-box audit: npx @keygraph/shannon@latest start -u http://127.0.0.1:8080 -r ~/huvax-labs/my-staging-app"
    echo ""
    echo "Safety: Never target production or unapproved external hosts. Always back up staging DB first."
    echo "Skill reference: /usr/share/huvax/skills/huvax-shannon/SKILL.md"

# Start an isolated local Ollama container on 127.0.0.1:11434 via Podman
[group('Huvax Agentic')]
setup-local-ai:
    #!/usr/bin/env bash
    set -euo pipefail
    CONTAINER_NAME="huvax-ollama"
    if podman ps -a --format '{{ "{{" }}.Names{{ "}}" }}' | grep -qx "$CONTAINER_NAME"; then
        podman start "$CONTAINER_NAME"
    else
        podman volume exists huvax-ollama || podman volume create huvax-ollama
        podman run -d --name "$CONTAINER_NAME" --restart unless-stopped \
            -p 127.0.0.1:11434:11434 \
            -v huvax-ollama:/root/.ollama:Z \
            docker.io/ollama/ollama:latest
    fi
    echo "Ollama is running on http://127.0.0.1:11434 (pull a model with: podman exec -it ${CONTAINER_NAME} ollama pull qwen2.5-coder:7b)"

# Deploy Stalwart (Rust mail & collaboration server) in Podman for internal LAN/lab mail
[group('Huvax Lab Server')]
setup-lab-mail:
    #!/usr/bin/env bash
    set -euo pipefail
    CONTAINER_NAME="huvax-stalwart"
    if podman ps -a --format '{{ "{{" }}.Names{{ "}}" }}' | grep -qx "$CONTAINER_NAME"; then
        podman start "$CONTAINER_NAME"
    else
        podman volume exists huvax-stalwart-etc || podman volume create huvax-stalwart-etc
        podman volume exists huvax-stalwart-data || podman volume create huvax-stalwart-data
        podman run -d --name "$CONTAINER_NAME" --restart unless-stopped \
            -p 8080:8080 \
            -p 2143:143 \
            -p 2587:587 \
            -p 2465:465 \
            -p 2993:993 \
            -v huvax-stalwart-etc:/opt/stalwart/etc:Z \
            -v huvax-stalwart-data:/opt/stalwart/data:Z \
            docker.io/stalwartlabs/stalwart:latest
    fi
    echo "=== Stalwart Lab Mail Server Ready ==="
    echo "  WebUI / JMAP: http://127.0.0.1:8080"
    echo "  IMAP/STARTTLS: 2143 | SMTP: 2587 | SMTPS: 2465 | IMAPS: 2993"
    echo "  Initial admin logs: podman logs ${CONTAINER_NAME} | tail -n 30"
    echo "  Skill reference: /usr/share/huvax/skills/huvax-lab-mail/SKILL.md"

# Deploy LiveKit SFU container for large classroom video meetings (20+ students)
[group('Huvax Lab Server')]
setup-meet:
    #!/usr/bin/env bash
    set -euo pipefail
    CONTAINER_NAME="huvax-livekit"
    if podman ps -a --format '{{ "{{" }}.Names{{ "}}" }}' | grep -qx "$CONTAINER_NAME"; then
        podman start "$CONTAINER_NAME"
    else
        podman run -d --name "$CONTAINER_NAME" --restart unless-stopped \
            -p 7880:7880 \
            -p 7881:7881 \
            -p 7882:7882/udp \
            docker.io/livekit/livekit-server:latest \
            --dev --bind 0.0.0.0
    fi
    echo "=== LiveKit Classroom SFU Ready ==="
    echo "  Signaling API: ws://127.0.0.1:7880  (ICE TCP: 7881, WebRTC UDP: 7882)"
    echo "  WARNING: --dev uses default devkey/secret for local/LAN testing only."
    echo "  Skill reference: /usr/share/huvax/skills/huvax-meet/SKILL.md"

# On-demand heavy Research toolbox (XeLaTeX/XePersian, Octave, R) via Distrobox (ideal for Slim Edition)
[group('Huvax Slim Extras')]
setup-research:
    #!/usr/bin/env bash
    set -euo pipefail
    BOX="huvax-research"
    if ! distrobox list | grep -qw "$BOX"; then
        distrobox create --name "$BOX" --image registry.fedoraproject.org/fedora:41 --yes
    fi
    distrobox enter "$BOX" -- bash -c "sudo dnf -y install texlive-scheme-medium texlive-xepersian texlive-bidi octave R graphviz pandoc"
    echo "Research box ready! Enter anytime with: distrobox enter ${BOX}"

# On-demand heavy Dev compilers toolbox (GCC/G++, Clang, Go, Rust, Java) via Distrobox (ideal for Slim Edition)
[group('Huvax Slim Extras')]
setup-dev:
    #!/usr/bin/env bash
    set -euo pipefail
    BOX="huvax-dev"
    if ! distrobox list | grep -qw "$BOX"; then
        distrobox create --name "$BOX" --image registry.fedoraproject.org/fedora:41 --yes
    fi
    distrobox enter "$BOX" -- bash -c "sudo dnf -y install gcc gcc-c++ clang llvm gdb lldb valgrind cmake ninja-build golang rust cargo java-latest-openjdk-devel"
    echo "Dev box ready! Enter anytime with: distrobox enter ${BOX}"
