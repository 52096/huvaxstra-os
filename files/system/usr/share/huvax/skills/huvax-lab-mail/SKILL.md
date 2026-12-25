---
name: huvax-lab-mail
description: Deploy and administer Stalwart (Rust all-in-one SMTP/IMAP/JMAP/CalDAV/CardDAV mail server) inside an isolated rootless Podman container for Huvax OS LAN and university labs.
---

# Huvax Lab Mail Server (Stalwart in Podman)

## Deployment

Launch the isolated **Stalwart** (`docker.io/stalwartlabs/stalwart:latest`) container cleanly without modifying the immutable OS core:
```bash
ujust setup-lab-mail
```

## Ports (Rootless Podman Safe)

| Port | Protocol | Purpose |
| :--- | :--- | :--- |
| `8080/tcp` | HTTP | Management WebUI, Setup Wizard & JMAP |
| `2143/tcp` | IMAP | Plain/STARTTLS IMAP (mapped to container `143`) |
| `2587/tcp` | SMTP | Submission STARTTLS (mapped to container `587`) |
| `2465/tcp` | SMTPS | Implicit TLS SMTP (mapped to container `465`) |
| `2993/tcp` | IMAPS | Implicit TLS IMAP (mapped to container `993`) |

## First-Time Credentials & Administration

1. Fetch the generated initial admin password from logs:
   ```bash
   podman logs huvax-stalwart | grep -i -E 'admin|password|secret' || podman logs huvax-stalwart | tail -n 30
   ```
2. Open `http://127.0.0.1:8080` (or `http://<LAN-IP>:8080`) in Firefox.
3. Configure internal domain (e.g., `lab.local` or university intranet domain) and create student/team mailboxes.

## Security Notes

- Keep Stalwart scoped to **internal LAN/VPN** unless you own a domain with valid TLS certificates, DNS MX/SPF/DKIM/DMARC records, and outbound port 25 unblocked.
- Data persists in Podman volumes `huvax-stalwart-etc` and `huvax-stalwart-data`.
- Back up volumes regularly before upgrading the container image.
