# Huvaxstra Arcade — Game Server Setup Guide

Huvaxstra Arcade loads a single `index.json` catalog from any HTTP/HTTPS file server (for example, an Iranian server running Nginx, Caddy, or S3/Object Storage). Games are downloaded **once on demand** with SHA256 verification and played **100% offline** afterward.

## 1. Generate `index.json` from Your ROM Folder

Put all ROM files (`.md`, `.gen`, `.bin`, `.smd`, `.zip`, `.7z`, `.gg`, `.sms`) in one directory, then run:

```bash
huvaxstra-arcade-index /path/to/sega "Sega Genesis" > /path/to/sega/index.json
```

This creates:

```json
{
  "version": "1.0",
  "platform": "Sega Genesis",
  "count": 1500,
  "games": [
    {
      "file": "Sonic_the_Hedgehog.zip",
      "title": "Sonic the Hedgehog",
      "platform": "Sega Genesis",
      "genre": "Retro",
      "size": 524288,
      "sha256": "..."
    }
  ]
}
```

## 2. Serve the Directory

Any static web server works (example with **Caddy** — including CORS so the **web Arcade** at `arcade.html` can load `index.json` and boot ROMs in the browser):

```text
huvax.ir {
    root * /var/www/huvaxstra-games
    # Only needed if arcade.html is hosted on a different origin:
    handle /sega/* {
        header Access-Control-Allow-Origin "*"
    }
    file_server
}
```

## 3. Connect from Huvaxstra Arcade

1. Open **Huvaxstra Arcade** (from `HUVI-BOT` tray or **`Huvaxstra: AI & Arcade`** menu).
2. Paste `https://huvax.ir/sega` into the server URL bar (pre-configured as the default in v1.2+) and click **Fetch Catalog**.
3. Click any game to inspect it, favorite it (`★`), or click **Download & Play**.
4. Once downloaded, it stays in `~/.local/share/huvaxstra-arcade/roms/` and plays offline forever.
