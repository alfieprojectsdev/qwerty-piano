#!/usr/bin/env bash
# Regenerate app icon PNGs and the Windows .ico from the SVG sources.
# Needs: rsvg-convert (librsvg2-bin), ImageMagick (magick, or convert for IM6)
# and an x86_64 windres (x86_64-w64-mingw32-windres from binutils-mingw-w64).
# Small sizes use hand pixel-snapped variants so they stay crisp.
set -euo pipefail
cd "$(dirname "$0")/../assets/icon"

# Check tools up front so a missing one doesn't leave half-regenerated files.
if command -v x86_64-w64-mingw32-windres >/dev/null 2>&1; then wr=x86_64-w64-mingw32-windres; else wr=windres; fi
for t in rsvg-convert "$wr"; do
  command -v "$t" >/dev/null 2>&1 || { echo "missing tool: $t" >&2; exit 1; }
done
command -v magick >/dev/null 2>&1 || command -v convert >/dev/null 2>&1 || { echo "missing tool: ImageMagick" >&2; exit 1; }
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

# Precompile the Windows resources (icon + version info) so Windows builds
# don't need rc.exe / windres. app.res is linked by MSVC, app-gnu.o by MinGW.
"$wr" -O res app.rc -o app.res
"$wr" -O coff app.rc -o app-gnu.o
echo "wrote assets/icon/{icon-256.png,icon.ico,app.res,app-gnu.o}"
