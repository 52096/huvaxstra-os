---
name: huvax-sysadmin
description: Immutable-safe Linux system administration, performance diagnostics, journald monitoring, networking/DNS recovery, and atomic maintenance for Huvax OS.
---

# Huvax Immutable Linux Sysadmin

## Core Rule (Read-Only `/usr`)

- Huvax OS is an **atomic, immutable Linux system**. `/usr` is read-only.
- **Never** suggest `apt`, `apt-get`, `pacman`, or live `dnf install` on the host OS.
- Install apps with **Flatpak** (`Huvax Store`), isolated CLI/dev tools inside **Distrobox / Podman**, and OS-level updates exclusively through **`rpm-ostree` / `bootc`**.

## 1. System Health & Service Monitoring

- Check failed units: `systemctl --failed`
- Inspect boot errors: `journalctl -p err -b --no-pager`
- Follow a specific unit log: `journalctl -u <unit> -f`
- Measure boot timing: `systemd-analyze` and `systemd-analyze blame | head -n 20`
- One-shot Huvax diagnostic bundle: `ujust diagnose` (or `ujust diagnose-ai` with OpenCode)

## 2. Performance & Resource Diagnostics

- Interactive live monitor: `btop` (or launch inside `huvax-hub` Tab `[2] Launch`)
- Memory & swap: `free -h`
- Storage on writable partitions: `df -h /var /home`
- Open sockets & listening ports: `ss -tulpn`
- Top CPU/memory processes: `ps aux --sort=-%mem | head -n 15`
- Check `/var` growth (containers, Flatpaks, logs) before pruning.

## 3. Networking & DNS Troubleshooting (incl. VMs)

- Inspect links and IPv4 addresses: `ip -4 -brief addr`
- Check NetworkManager status & connectivity: `nmcli general status` and `nmcli device show`
- Verify DNS resolution: `dig +short ghcr.io` or `resolvectl status`
- Trace route & throughput: `mtr <host>` / `iperf3`
- **Fix VM DNS (`lookup ghcr.io: no such host`):**
  ```bash
  nmcli connection show --active
  nmcli connection modify "<conn>" ipv4.ignore-auto-dns yes ipv4.dns "1.1.1.1 8.8.8.8"
  nmcli connection up "<conn>"
  ```

## 4. Atomic Maintenance & Storage Cleanup

- Check current deployment & updates: `rpm-ostree status` (alias: `os-status`)
- Upgrade atomically: `sudo rpm-ostree upgrade` (alias: `os-update`)
- Roll back after a bad update: `sudo rpm-ostree rollback` (or choose `ostree:1` in GRUB)
- Free unused ostree/pending layers: `sudo rpm-ostree cleanup -b -p -r`
- Vacuum old logs: `sudo journalctl --vacuum-size=100M`
- Prune unused Podman cache/images: `podman system prune` (add `--volumes` only after explicit user confirmation)

## 5. Safety Confirmation Gate

- Always prefer **read-only inspection commands first**.
- Ask for explicit confirmation before modifying network configs, pruning container volumes, resetting student homes (`ujust reset-student`), deleting user data, or triggering rollbacks/reboots.
