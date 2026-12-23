---
name: huvax-lab
description: Operate Huvax OS university lab features including student home auto-reset, Kali Linux Distrobox, and Wireshark/libvirt permissions.
---

# Huvax University Lab

## Student Account Auto-Reset

- Service: `/usr/lib/systemd/system/huvax-reset-guest.service` (runs before `sddm.service` / `display-manager.service`).
- Setup command: `sudo huvax-lab-setup` (or `ujust setup-student-lab`). Creates the `student` account, adds it to `wireshark` and `libvirt`, resets home, and enables auto-reset.
- Manual reset: `sudo huvax-reset-guest` (or `ujust reset-student`). Replaces the `student` home directory with `/etc/skel/.` and restores SELinux labels.
- **Safety:** Never run `huvax-reset-guest` expecting student files to persist across reboots.

## Isolated Kali Linux Lab

- Launcher: `huvax-kali` (or `ujust kali-lab`).
- Creates (on first launch) and enters a Distrobox container named `huvax-kali` based on `docker.io/kalilinux/kali-rolling`.

## Networking & Virtualization Groups

- Non-root packet capture (`wireshark` group on `/usr/bin/dumpcap` with `cap_net_raw,cap_net_admin=eip`).
- KVM/QEMU virtualization via `libvirtd.service` and `libvirt` group.
