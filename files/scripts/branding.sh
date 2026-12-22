#!/usr/bin/env bash
set -euo pipefail

OS_RELEASE="/usr/lib/os-release"

set_os_release_var() {
    local key="$1"
    local value="$2"
    if grep -q "^${key}=" "$OS_RELEASE"; then
        sed -i "s|^${key}=.*|${key}=${value}|" "$OS_RELEASE"
    else
        echo "${key}=${value}" >> "$OS_RELEASE"
    fi
}

if [ -f "$OS_RELEASE" ]; then
    set_os_release_var "NAME" '"Huvaxstra OS"'
    set_os_release_var "PRETTY_NAME" '"Huvaxstra OS (University CS Edition)"'
    set_os_release_var "ID" "huvaxstra"
    set_os_release_var "ID_LIKE" '"fedora"'
    set_os_release_var "DEFAULT_HOSTNAME" "huvaxstra"
    set_os_release_var "LOGO" "huvaxstra-logo"
fi

cat << 'EOF' > /etc/issue
Huvaxstra OS (University CS & Security Edition) \r on \m (\l)

EOF
