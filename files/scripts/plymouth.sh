#!/usr/bin/env bash
set -euo pipefail

echo "Configuring Huvax OS Plymouth boot animation..."
plymouth-set-default-theme huvax

if [ "$(plymouth-set-default-theme)" != "huvax" ]; then
    echo "ERROR: Failed to activate huvax Plymouth theme." >&2
    exit 1
fi
