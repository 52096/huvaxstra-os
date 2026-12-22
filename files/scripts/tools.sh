#!/usr/bin/env bash
set -euo pipefail

# Remove native Firefox RPM if present so only the Flathub Firefox Flatpak appears
if rpm -q firefox &>/dev/null; then
    echo "Removing base Firefox RPM in favor of Flathub Firefox..."
    dnf -y remove firefox firefox-langpacks || true
    dnf clean all || true
fi

mkdir -p /usr/libexec/huvaxstra

# sqlmap is not packaged in Fedora RPM repositories; install it in an isolated venv under /usr/libexec
echo "Installing sqlmap into /usr/libexec/huvaxstra/sqlmap-venv..."
python3 -m venv /usr/libexec/huvaxstra/sqlmap-venv
/usr/libexec/huvaxstra/sqlmap-venv/bin/pip install --no-cache-dir sqlmap
ln -sf /usr/libexec/huvaxstra/sqlmap-venv/bin/sqlmap /usr/bin/sqlmap

# TypeScript toolchain (tsc, tsserver, tsx) installed under /usr/libexec (immutable-safe, unlike /usr/local)
if command -v npm &>/dev/null; then
    echo "Installing TypeScript (tsc) and tsx into /usr/libexec/huvaxstra/npm..."
    mkdir -p /usr/libexec/huvaxstra/npm
    npm install -g --prefix /usr/libexec/huvaxstra/npm typescript tsx
    ln -sf /usr/libexec/huvaxstra/npm/bin/tsc /usr/bin/tsc
    [ -e /usr/libexec/huvaxstra/npm/bin/tsserver ] && ln -sf /usr/libexec/huvaxstra/npm/bin/tsserver /usr/bin/tsserver || true
    ln -sf /usr/libexec/huvaxstra/npm/bin/tsx /usr/bin/tsx
    npm cache clean --force || true
fi

# Bun runtime installed under /usr/libexec/huvaxstra/bun
case "$(uname -m)" in
    x86_64)  BUN_ARCH="x64" ;;
    aarch64) BUN_ARCH="aarch64" ;;
    *)       BUN_ARCH="" ;;
esac
if [ -n "$BUN_ARCH" ]; then
    echo "Installing Bun (linux-${BUN_ARCH}) into /usr/libexec/huvaxstra/bun..."
    TMP_BUN="$(mktemp -d)"
    curl -fsSL "https://github.com/oven-sh/bun/releases/latest/download/bun-linux-${BUN_ARCH}.zip" -o "${TMP_BUN}/bun.zip"
    python3 -c "import zipfile; zipfile.ZipFile('${TMP_BUN}/bun.zip').extractall('${TMP_BUN}')"
    mkdir -p /usr/libexec/huvaxstra/bun
    install -m 0755 "${TMP_BUN}/bun-linux-${BUN_ARCH}/bun" /usr/libexec/huvaxstra/bun/bun
    ln -sf /usr/libexec/huvaxstra/bun/bun /usr/bin/bun
    ln -sf /usr/libexec/huvaxstra/bun/bun /usr/bin/bunx
    rm -rf "$TMP_BUN"
fi

# OpenCode CLI v2 installed system-wide into /usr/bin/opencode
echo "Installing OpenCode CLI into /usr/bin/opencode..."
TMP_OPENCODE="$(mktemp -d)"
HOME="$TMP_OPENCODE" bash -c 'curl -fsSL https://opencode.ai/v2/install | bash -s -- --no-modify-path'
install -m 0755 "${TMP_OPENCODE}/.opencode/bin/opencode" /usr/bin/opencode
rm -rf "$TMP_OPENCODE"

# Expose built-in Huvaxstra system skills to OpenCode and compatible agents for all new users
if [ -d /usr/share/huvaxstra/skills ]; then
    echo "Linking Huvaxstra system skills into /etc/skel..."
    mkdir -p /etc/skel/.config/opencode/skills /etc/skel/.agents/skills
    for skill_dir in /usr/share/huvaxstra/skills/*/; do
        [ -d "$skill_dir" ] || continue
        skill_name="$(basename "$skill_dir")"
        ln -sfn "/usr/share/huvaxstra/skills/${skill_name}" "/etc/skel/.config/opencode/skills/${skill_name}"
        ln -sfn "/usr/share/huvaxstra/skills/${skill_name}" "/etc/skel/.agents/skills/${skill_name}"
    done
fi
