---
name: huvax-security
description: Authorized security testing, network analysis, OWASP Top 10 auditing, and PHP/Nginx/Linux hardening workflows on Huvax OS.
---

# Huvax Security & Hardening

## Scope & Ethics

- Only test hosts, applications, and lab networks with **explicit authorization**.
- Prefer isolated labs (`huvax-kali` Distrobox, local Podman networks, or QEMU/KVM VMs) over running intrusive tools directly against the host network.
- Never install unvetted community agent skills or random binaries into the immutable OS image; audit every `SKILL.md` and script before use.

## Built-in Tooling

- **Network & Packet Analysis:** `nmap`, `wireshark`, `tcpdump`, `iperf3`, `mtr`, `socat`, `netcat`
- **Web & AppSec:** `sqlmap`, `OWASP ZAP` (via Huvax Store), `curl`, `openssl`
- **Binary & Forensics:** `radare2`, `binwalk`, `steghide`, `strace`, `ltrace`, `patchelf`
- **Password & Wireless Auditing:** `john`, `hashcat`, `hydra`, `aircrack-ng`
- **Host Auditing & Crypto:** `lynis`, `gpg`, `age`, `wireguard-tools`, `openvpn`
- **Isolated Offensive Lab:** `ujust kali-lab` (`huvax-kali` Distrobox)

## OWASP Top 10 Checklist (Web / PHP / Nginx)

1. **Access Control:** Verify authorization server-side on every endpoint; block hidden data dirs in Nginx (`location ^~ /.arcade_data/ { deny all; return 404; }`) since Nginx ignores `.htaccess`.
2. **Crypto & Auth:** Hash passwords with Argon2id/bcrypt (`password_hash`), prevent user enumeration with constant-time dummy verification, enforce CSRF tokens and `Origin`/`Referer` checks, rate-limit auth endpoints.
3. **Injection & XSS:** Use parameterized SQL queries exclusively; never concatenate untrusted input into SQL, shell commands, or HTML (`escapeHtml` / strict CSP).
4. **CSP & Headers:** Set `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `X-Frame-Options`, and strict `Content-Security-Policy` (allow `'wasm-unsafe-eval'` / `blob:` only when WebAssembly emulators require it).
5. **Supply Chain:** Pin dependencies, verify SHA256 checksums for downloaded ROMs/archives, and keep Cosign image signing intact.
6. **Agentic Pentest Safety:** Run autonomous pentest harnesses (e.g., PentAGI, PentestGPT, Shannon) **strictly inside isolated containers or VMs** — untrusted target responses can contain prompt injections or RCE payloads ("Reverse UNO" risk).

## Reporting Workflow

- Record exact target scope, command used, reproducible evidence, severity, and concrete remediation steps.
- After any host hardening change, re-verify services with `ujust diagnose`.
