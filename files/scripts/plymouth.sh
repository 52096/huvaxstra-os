#!/usr/bin/env bash
set -euo pipefail

echo "Configuring Huvaxstra OS Plymouth boot animation..."
plymouth-set-default-theme huvaxstra

if [ "$(plymouth-set-default-theme)" != "huvaxstra" ]; then
    echo "ERROR: Failed to activate huvaxstra Plymouth theme." >&2
    exit 1
fi
