---
name: huvax-link
description: Operate Huvax Link v2.0 (Rust serverless E2EE P2P chat, SHA-256 file drop, PipeWire voice calls, and 2-4 peer mesh rooms) safely on Huvax OS.
---

# Huvax Link v2.0 — Serverless Encrypted P2P Suite

## Architecture & Security

- **Identity:** Persistent Ed25519 keypair stored at `~/.local/share/huvax-link/identity.json` (`0600`). Generates a human-friendly Huvax Number (`HX-XXXX-XXXX`) and invite URI (`huvax://peer/<pubkey>@<ip>:47801`).
- **Transport Encryption:** Mutual Ed25519-authenticated ephemeral X25519 handshake with transcript-bound SHA-256 KDF and directional `ChaCha20-Poly1305` AEAD frames with monotonic counters.
- **Voice Calls:** Ephemeral per-call `ChaCha20-Poly1305` encrypted UDP PCM audio (`16 kHz` mono s16le) via PipeWire (`pw-record`/`pw-play`) with ALSA fallback.
- **Local Control API:** Loopback-only (`127.0.0.1:47810`) JSON RPC protected by a random per-user token (`~/.local/share/huvax-link/control.token`, `0600`).
- **Downloads:** Received files are sanitized against path traversal, saved to `~/Downloads/HuvaxLink/`, and SHA-256 verified before marking complete.

## Quick Commands

```bash
huvax-link-ui                                  # Launch modern desktop app (auto-starts daemon)
huvax-link id                                  # Show Huvax Number, fingerprint & invite URI
huvax-link peers                               # List discovered LAN & connected peers
huvax-link send <HX-XXXX-XXXX|ip> "Hello"      # Send encrypted DM
huvax-link send-file <HX-XXXX-XXXX|ip> <file>  # Send SHA-256 verified file
huvax-link room-create "Lab Team"              # Create serverless mesh room
huvax-link room-send <HX-ROOM-XXXXXX> "Hi"     # Send message to room mesh
huvax-link call <HX-XXXX-XXXX|ip> voice        # Start encrypted voice call
huvax-link doctor                              # Inspect IP, audio engine & firewall rules
```

## Firewall Ports (LAN / VPN)

- `UDP 47800` — Automatic LAN peer discovery beacons
- `TCP 47801` — Authenticated E2EE P2P control, chat, rooms & file transfer
- `UDP 47820–47821` — Encrypted voice media stream

```bash
sudo firewall-cmd --add-port=47800/udp --add-port=47801/tcp --add-port=47820-47821/udp --permanent && sudo firewall-cmd --reload
```
