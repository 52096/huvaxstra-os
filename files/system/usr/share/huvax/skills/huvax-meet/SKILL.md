---
name: huvax-meet
description: Deploy LiveKit SFU inside Podman on a Huvax OS lab host for large classroom video meetings (20+ students) where pure P2P mesh bandwidth saturates.
---

# Huvax Meet (LiveKit Classroom SFU)

## When to Use LiveKit vs. Huvax Link

- **2–4 peers / direct LAN or VPN:** Use **`huvax-link-ui`** (zero server, Ed25519 + ChaCha20-Poly1305 P2P).
- **20+ student classroom / lecture:** Run **LiveKit SFU** (`docker.io/livekit/livekit-server:latest`) on one lab machine via:
  ```bash
  ujust setup-meet
  ```

## Default Ports

- `7880/tcp` — HTTP / WebSocket signaling API
- `7881/tcp` — ICE/TCP fallback
- `7882/udp` — WebRTC media stream (UDP)

Firewall command on the lab host:
```bash
sudo firewall-cmd --add-port=7880/tcp --add-port=7881/tcp --add-port=7882/udp --permanent && sudo firewall-cmd --reload
```

## Production & Classroom Security Hardening

- `--dev` mode starts with default key/secret (`devkey` / `secret`) strictly for quick **local/LAN testing**.
- Before exposing to a shared campus network or the Internet, generate strong random keys and mount a real `livekit.yaml` config file behind a TLS reverse proxy (Caddy/Traefik/Nginx).
- Stop or remove cleanly with: `podman stop huvax-livekit && podman rm huvax-livekit`.
