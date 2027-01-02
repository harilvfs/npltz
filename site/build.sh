#!/bin/sh
set -eu

ROOT=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
SITE="$ROOT/site"
OUT="$SITE/dist"

rm -rf "$OUT"
mkdir -p "$OUT/fonts"
cp "$SITE/index.html" "$SITE/styles.css" "$SITE/app.js" "$SITE/terminal.svg" "$SITE/terminal.png" "$SITE/favicon.svg" "$SITE/preview.png" "$OUT/"
cp "$ROOT/.github/preview.gif" "$OUT/preview.gif"
cp "$SITE/fonts/inter-regular.ttf" "$SITE/fonts/inter-medium.ttf" "$SITE/fonts/inter-bold.ttf" "$SITE/fonts/OFL.txt" "$OUT/fonts/"
printf 'Static site ready in %s\n' "$OUT"
