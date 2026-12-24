---
name: huvax-ethical-methodology
description: Complete 5-phase authorized ethical hacking methodology from scoping and reconnaissance through reporting and remediation, with a mandatory confirmation gate.
---

# Ethical Hacking Methodology (Huvax OS)

> **AUTHORIZED USE ONLY**
> This skill is strictly for education, defensive hardening, CTFs, and explicitly authorized security assessments. Written permission from the system owner is required before testing any external target.

> **Mandatory Confirmation Gate**
> Before running any command that probes, scans, modifies, persists on, or validates access against a target:
> 1. Ask the user for the exact target URL, IP, account, or resource.
> 2. Confirm written authorization and permitted scope (ports, hours, excluded hosts).
> 3. Show the exact command(s) and explain their expected effect/noise level.
> 4. Wait for explicit confirmation in the current conversation.
>
> Without explicit confirmation, remain **read-only** and offer defensive guidance, architecture review, or isolated lab exercises only.

## Prerequisites on Huvax OS

- Prefer isolated workspaces: `ujust kali-lab` (`huvax-kali` Distrobox), local Podman networks, or QEMU/KVM lab VMs.
- Verify pre-installed tooling: `ujust verify-lab`.
- Record session notes in a dedicated project folder (e.g., `~/huvax-labs/<engagement>/`).

## Five Lifecycle Phases

### Phase 1 — Scoping & Reconnaissance
*Goal: Define rules of engagement and collect passive intelligence without disrupting services.*
- Document written scope, out-of-scope targets, emergency contacts, and stop conditions.
- Passive checks (public sources only): WHOIS, DNS records (`dig`, `nslookup`), TLS certificate transparency, public headers/documentation, and tech stack inventory.
- Active discovery (only after confirmation gate): confirm alive hosts and perimeter boundaries within approved CIDR/domain limits.

### Phase 2 — Scanning & Enumeration
*Goal: Map exposed services, ports, versions, and application surfaces.*
- Identify listening ports and versions on authorized hosts (e.g., `nmap -T4 -F <target>` or `nmap -sV -sC -p- <target>`).
- Enumerate web routes, API specs, auth flows, cookies/headers, and error behavior safely.
- Capture packet traces in controlled labs using `wireshark` or `tcpdump` (non-root capture enabled via `wireshark` group).

### Phase 3 — Vulnerability Analysis
*Goal: Separate real architectural/code flaws from false positives.*
- Cross-check discovered versions and configurations against known CVEs, **OWASP Top 10**, and **NIST / CIS** baselines.
- Inspect configuration risks: missing CSRF/CSP headers, permissive CORS, exposed dotfiles/data directories (e.g., Nginx serving `/.arcade_data/`), weak password hashing, missing rate limits, and improper TLS settings.
- Review source code where available (white-box) alongside observed runtime behavior.

### Phase 4 — Controlled Validation (Authorized Scope Only)
*Goal: Safely prove whether a finding is real with minimal impact.*
- Validate findings inside a **staging environment, disposable VM, or CTF lab** whenever possible.
- **Stop immediately** after obtaining minimal, non-destructive proof-of-concept evidence — never modify production data, escalate unnecessarily, or disrupt availability.
- Clean up any temporary test accounts or artifacts created during validation.

### Phase 5 — Reporting & Remediation
*Goal: Deliver actionable engineering fixes and verify closure.*
Structure every report with:
1. **Executive Summary:** Overall risk posture, affected assets, and top priorities.
2. **Scope & Methodology:** Authorized targets, dates, tools, and limitations.
3. **Technical Findings:** For each issue include: Title, Severity (CVSS / Critical-High-Medium-Low), Affected Component, Reproducible Evidence, Business/Security Impact, and Concrete Fix.
4. **Remediation & Retest Plan:** Prioritized checklist and verification command/test to confirm each fix resolved the root cause.
5. **Defensive Follow-Up:** Logging, alerting, backup/rollback verification, and supply-chain checks (checksums, Cosign, dependency pinning).
