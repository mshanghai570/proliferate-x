#!/bin/bash
# Rasterize dmg-background.svg's layout into the multi-resolution TIFF that
# tauri.conf.json points at. Finder picks the 2x page on Retina displays,
# which is what keeps the installer window crisp. The Swift renderer mirrors
# the SVG geometry and needs no browser; tiffutil combines the two pages.
set -euo pipefail
cd "$(dirname "$0")"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

swift render-dmg-background.swift brand/proliferate-x-icon.png "$TMP/bg-1x.tiff" "$TMP/bg-2x.tiff"
tiffutil -cathidpicheck "$TMP/bg-1x.tiff" "$TMP/bg-2x.tiff" -out dmg-background.tiff
echo "wrote $(pwd)/dmg-background.tiff"
