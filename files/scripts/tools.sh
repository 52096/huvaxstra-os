#!/usr/bin/env bash
set -euo pipefail

# Remove native Firefox RPM if present so only the Flathub Firefox Flatpak appears
if rpm -q firefox &>/dev/null; then
    echo "Removing base Firefox RPM in favor of Flathub Firefox..."
    dnf -y remove firefox firefox-langpacks || true
    dnf clean all || true
fi

mkdir -p /usr/libexec/huvax

# sqlmap is not packaged in Fedora RPM repositories; install it in an isolated venv under /usr/libexec
echo "Installing sqlmap into /usr/libexec/huvax/sqlmap-venv..."
python3 -m venv /usr/libexec/huvax/sqlmap-venv
/usr/libexec/huvax/sqlmap-venv/bin/pip install --no-cache-dir sqlmap
ln -sf /usr/libexec/huvax/sqlmap-venv/bin/sqlmap /usr/bin/sqlmap

# TypeScript toolchain (tsc, tsserver, tsx) installed under /usr/libexec (immutable-safe, unlike /usr/local)
if command -v npm &>/dev/null; then
    echo "Installing TypeScript (tsc) and tsx into /usr/libexec/huvax/npm..."
    mkdir -p /usr/libexec/huvax/npm
    npm install -g --prefix /usr/libexec/huvax/npm typescript tsx
    ln -sf /usr/libexec/huvax/npm/bin/tsc /usr/bin/tsc
    [ -e /usr/libexec/huvax/npm/bin/tsserver ] && ln -sf /usr/libexec/huvax/npm/bin/tsserver /usr/bin/tsserver || true
    ln -sf /usr/libexec/huvax/npm/bin/tsx /usr/bin/tsx
    npm cache clean --force || true
fi

# Bun runtime installed under /usr/libexec/huvax/bun
case "$(uname -m)" in
    x86_64)  BUN_ARCH="x64" ;;
    aarch64) BUN_ARCH="aarch64" ;;
    *)       BUN_ARCH="" ;;
esac
if [ -n "$BUN_ARCH" ]; then
    echo "Installing Bun (linux-${BUN_ARCH}) into /usr/libexec/huvax/bun..."
    TMP_BUN="$(mktemp -d)"
    curl -fsSL "https://github.com/oven-sh/bun/releases/latest/download/bun-linux-${BUN_ARCH}.zip" -o "${TMP_BUN}/bun.zip"
    python3 -c "import zipfile; zipfile.ZipFile('${TMP_BUN}/bun.zip').extractall('${TMP_BUN}')"
    mkdir -p /usr/libexec/huvax/bun
    install -m 0755 "${TMP_BUN}/bun-linux-${BUN_ARCH}/bun" /usr/libexec/huvax/bun/bun
    ln -sf /usr/libexec/huvax/bun/bun /usr/bin/bun
    ln -sf /usr/libexec/huvax/bun/bun /usr/bin/bunx
    rm -rf "$TMP_BUN"
fi

# OpenCode CLI v2 installed system-wide into /usr/bin/opencode
echo "Installing OpenCode CLI into /usr/bin/opencode..."
TMP_OPENCODE="$(mktemp -d)"
HOME="$TMP_OPENCODE" bash -c 'curl -fsSL https://opencode.ai/v2/install | bash -s -- --no-modify-path'
install -m 0755 "${TMP_OPENCODE}/.opencode/bin/opencode" /usr/bin/opencode
rm -rf "$TMP_OPENCODE"

# Compile Huvax Hub (Rust TUI command center) and Huvax Link (Rust P2P suite), then clean build artifacts.
# In Slim Edition where rust/cargo are not kept in the final image, install them temporarily and remove afterward.
if [ -f /usr/src/huvax-hub/Cargo.toml ] || [ -f /usr/src/huvax-link/Cargo.toml ]; then
    TEMP_RUST=0
    if ! command -v cargo &>/dev/null; then
        echo "Installing temporary rust/cargo toolchain for building Huvax Rust binaries..."
        dnf -y install rust cargo
        TEMP_RUST=1
    fi
    export CARGO_HOME=/tmp/huvax-cargo
    if [ -f /usr/src/huvax-hub/Cargo.toml ]; then
        echo "Building huvax-hub (Rust TUI) into /usr/bin/huvax-hub..."
        cargo build --release --manifest-path /usr/src/huvax-hub/Cargo.toml
        install -m 0755 /usr/src/huvax-hub/target/release/huvax-hub /usr/bin/huvax-hub
        rm -rf /usr/src/huvax-hub
    fi
    if [ -f /usr/src/huvax-link/Cargo.toml ]; then
        echo "Building huvax-link (Rust P2P suite) into /usr/bin/huvax-link..."
        cargo build --release --manifest-path /usr/src/huvax-link/Cargo.toml
        install -m 0755 /usr/src/huvax-link/target/release/huvax-link /usr/bin/huvax-link
        rm -rf /usr/src/huvax-link
    fi
    rm -rf /tmp/huvax-cargo
    if [ "$TEMP_RUST" -eq 1 ]; then
        echo "Removing temporary rust/cargo toolchain (Slim Edition hygiene)..."
        dnf -y remove rust cargo || true
        dnf clean all || true
    fi
fi

# Expose built-in Huvax system skills to OpenCode and compatible agents for all new users
if [ -d /usr/share/huvax/skills ]; then
    echo "Linking Huvax system skills into /etc/skel..."
    mkdir -p /etc/skel/.config/opencode/skills /etc/skel/.agents/skills
    for skill_dir in /usr/share/huvax/skills/*/; do
        [ -d "$skill_dir" ] || continue
        skill_name="$(basename "$skill_dir")"
        ln -sfn "/usr/share/huvax/skills/${skill_name}" "/etc/skel/.config/opencode/skills/${skill_name}"
        ln -sfn "/usr/share/huvax/skills/${skill_name}" "/etc/skel/.agents/skills/${skill_name}"
    done
fi
