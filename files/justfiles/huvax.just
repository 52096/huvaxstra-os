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
    for cmd in gcc g++ clang gdb python3 go rustc cargo node npm tsc tsx bun opencode huvax-hub huvax-guide huvax-doctor huvax-agent huvax-store huvax-arcade huvax-arcade-index huvax-tray huvax-shahnameh huvax-beyt javac nvim tmux zsh podman wireshark nmap tcpdump radare2 binwalk sqlmap john hashcat hydra aircrack-ng xelatex octave R pandoc distrobox; do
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
