---
name: huvax-linuxscp
description: Use LinuxSCP (WinSCP-style dual-pane Rust SFTP client) with ~/.ssh/config, key-based authentication, resumable transfers, and safe sudo elevation on Huvax OS.
---

# Huvax LinuxSCP (SFTP / SSH File Manager)

## Installation on Huvax OS

Install in user space from **Huvax Store** or via:
```bash
ujust setup-linuxscp
```
- Flatpak App ID: `io.github.theflyingjay.LinuxSCP`
- Remove: `flatpak uninstall io.github.theflyingjay.LinuxSCP`
- Source: `https://github.com/theflyingjay/linuxscp`

## Key Capabilities

- **Dual-Pane Commander UI:** Keyboard-driven local vs. remote file panes (familiar for users migrating from WinSCP).
- **Native OpenSSH Config Integration:** Automatically reads `~/.ssh/config`, SSH agent keys, aliases, ports, and `ProxyJump` hosts.
- **Resumable Transfers:** Safely resumes dropped uploads/downloads on unstable networks.
- **Controlled Root Elevation:** Optional `sudo` / `su -` elevation for editing remote system configs when authorized.

## Safe Usage Checklist

1. **Prefer SSH Keys over Passwords:** Use `ssh-keygen -t ed25519` and `ssh-copy-id user@host`; avoid hardcoding passwords.
2. **Verify Host Fingerprints:** Confirm new SSH host keys before accepting.
3. **Limit Root Elevation:** Transfer files as a normal user first; use `sudo` elevation only for specific system directories (`/etc/nginx`, etc.) and back up config files before overwriting.
4. **Verify Checksums:** For large archives/ISOs/ROMs, verify `sha256sum` after resumable transfers.
5. **Keep Secrets Safe:** Never transfer `~/.ssh/id_*`, `cosign.private`, or production `.env` files to untrusted hosts.
