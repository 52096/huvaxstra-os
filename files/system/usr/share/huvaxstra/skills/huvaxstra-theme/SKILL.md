---
name: huvaxstra-theme
description: Customize Huvaxstra OS Persian typography, keyboard layout, KDE defaults, and desktop menu entries safely.
---

# Huvaxstra Theme & Persian Defaults

## User-Level Plaintext Configs (Safe to Edit)

- KDE fonts & theme defaults: `~/.config/kdeglobals` (template in `/etc/skel/.config/kdeglobals`) — uses `Vazirmatn` for UI and `JetBrains Mono` for monospace.
- Keyboard layout: `~/.config/kxkbrc` (template in `/etc/skel/.config/kxkbrc`) — `us,ir` toggled with `Alt+Shift` (`grp:alt_shift_toggle`).
- Shell defaults: `/etc/profile.d/huvaxstra.sh` (and user overrides in `~/.bashrc` or `~/.zshrc`).

## System-Level Assets (Requires Rebuild on Immutable OS)

- Fontconfig rules: `/etc/fonts/local.conf` (maps Persian `sans-serif` to `Vazirmatn` and aliases `B Nazanin`, `B Zar`, `Tahoma`).
- Custom XDG Menu: `/etc/xdg/menus/applications-merged/huvaxstra.menu`
- Desktop directories & launchers: `/usr/share/desktop-directories/huvaxstra-*.directory` and `/usr/share/applications/huvaxstra-*.desktop`.
- Plymouth boot splash: `/usr/share/plymouth/themes/huvaxstra/` (`huvaxstra.plymouth`, `huvaxstra.script`, 36 animation frames).
