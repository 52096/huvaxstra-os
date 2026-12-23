# Launch or initialize the isolated Kali Linux Distrobox container
[group('Huvaxstra Lab')]
kali-lab:
    /usr/bin/huvaxstra-kali

# Create/configure the student user and lab group permissions
[group('Huvaxstra Lab')]
setup-student-lab:
    sudo /usr/bin/huvaxstra-lab-setup

# Immediately reset the student home directory from /etc/skel
[group('Huvaxstra Lab')]
reset-student:
    sudo /usr/bin/huvaxstra-reset-guest

# Verify installed Huvaxstra CS, Security & Research tools
[group('Huvaxstra Lab')]
verify-lab:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "=== Huvaxstra OS Tooling Check ==="
    for cmd in gcc g++ clang gdb python3 go rustc cargo node npm tsc tsx bun opencode huvaxstra-doctor huvaxstra-agent huvaxstra-store huvaxstra-arcade huvaxstra-tray javac nvim tmux zsh podman wireshark nmap tcpdump radare2 binwalk sqlmap john hashcat hydra aircrack-ng xelatex octave R pandoc distrobox; do
        if command -v "$cmd" &>/dev/null; then
            printf "  [OK]   %s (%s)\n" "$cmd" "$(command -v "$cmd")"
        else
            printf "  [MISS] %s\n" "$cmd"
        fi
    done
    echo "Plymouth theme: $(plymouth-set-default-theme 2>/dev/null || echo unknown)"
    echo "Huvaxstra skills: $(ls -1 /usr/share/huvaxstra/skills 2>/dev/null | wc -l)"

# Print Huvaxstra OS system & error diagnostics
[group('Huvaxstra Agentic')]
diagnose:
    /usr/bin/huvaxstra-doctor

# Collect diagnostics and hand them to OpenCode for root-cause analysis
[group('Huvaxstra Agentic')]
diagnose-ai:
    /usr/bin/huvaxstra-doctor --agent

# List pre-installed and lazy-loadable AI coding agents
[group('Huvaxstra Agentic')]
agents:
    /usr/bin/huvaxstra-agent list

# Start an isolated local Ollama container on 127.0.0.1:11434 via Podman
[group('Huvaxstra Agentic')]
setup-local-ai:
    #!/usr/bin/env bash
    set -euo pipefail
    CONTAINER_NAME="huvaxstra-ollama"
    if podman ps -a --format '{{ "{{" }}.Names{{ "}}" }}' | grep -qx "$CONTAINER_NAME"; then
        podman start "$CONTAINER_NAME"
    else
        podman volume exists huvaxstra-ollama || podman volume create huvaxstra-ollama
        podman run -d --name "$CONTAINER_NAME" --restart unless-stopped \
            -p 127.0.0.1:11434:11434 \
            -v huvaxstra-ollama:/root/.ollama:Z \
            docker.io/ollama/ollama:latest
    fi
    echo "Ollama is running on http://127.0.0.1:11434 (pull a model with: podman exec -it ${CONTAINER_NAME} ollama pull qwen2.5-coder:7b)"
