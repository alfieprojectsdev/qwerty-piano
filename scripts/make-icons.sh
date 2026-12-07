#!/usr/bin/env bash
# Regenerate app icon PNGs and the Windows .ico from the SVG sources.
# Needs: rsvg-convert (librsvg2-bin) and ImageMagick (convert).
# Small sizes use hand pixel-snapped variants so they stay crisp.
set -euo pipefail
cd "$(dirname "$0")/../assets/icon"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

rsvg-convert -w 16 -h 16 icon-16.svg -o "$tmp/16.png"
for s in 20 24 32; do rsvg-convert -w $s -h $s icon-32.svg -o "$tmp/$s.png"; done
for s in 40 48 64 128 256; do rsvg-convert -w $s -h $s icon.svg -o "$tmp/$s.png"; done

cp "$tmp/256.png" icon-256.png
convert "$tmp"/{16,20,24,32,40,48,64,128,256}.png icon.ico
echo "wrote assets/icon/icon-256.png and assets/icon/icon.ico"
