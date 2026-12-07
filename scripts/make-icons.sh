#!/usr/bin/env bash
# Regenerate app icon PNGs and the Windows .ico from the SVG sources.
# Needs: rsvg-convert (librsvg2-bin) and ImageMagick (magick, or convert for IM6).
# Small sizes use hand pixel-snapped variants so they stay crisp.
set -euo pipefail
cd "$(dirname "$0")/../assets/icon"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# Prefer IM7 `magick`; bare `convert` is deprecated in IM7 and is a
# different system tool on Windows.
if command -v magick >/dev/null 2>&1; then im=(magick); else im=(convert); fi

rsvg-convert -w 16 -h 16 icon-16.svg -o "$tmp/16.png"
for s in 20 24 32; do rsvg-convert -w $s -h $s icon-$s.svg -o "$tmp/$s.png"; done
for s in 40 48 64 128 256; do rsvg-convert -w $s -h $s icon.svg -o "$tmp/$s.png"; done

cp "$tmp/256.png" icon-256.png
"${im[@]}" "$tmp"/{16,20,24,32,40,48,64,128,256}.png icon.ico
echo "wrote assets/icon/icon-256.png and assets/icon/icon.ico"
