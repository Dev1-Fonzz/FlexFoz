#!/usr/bin/env bash
# Assemble the FlexFoz website: tools/site.sh BINARY WASM OUTDIR [BUILD_ID]
# SITE_URL (optional) is the public address, for robots.txt and sitemap.xml.
set -euo pipefail
BIN=${1:?path to the flexfoz binary}
WASM=${2:?path to flexfoz_core.wasm}
OUT=${3:?output folder}
BUILD=${4:-dev}
BUILD=${BUILD//[^A-Za-z0-9._-]/_}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
BASE=${SITE_URL:-https://example.invalid/}

rm -rf "$OUT"
mkdir -p "$OUT/studio"
cp "$ROOT"/web/* "$OUT/studio/"
cp "$WASM" "$OUT/studio/flexfoz.wasm"
sed -i.bak "s/__BUILD__/$BUILD/" "$OUT/studio/sw.js" && rm "$OUT/studio/sw.js.bak"
cp "$ROOT/branding/flexfoz-mark.svg" "$OUT/logo.svg"
cp "$ROOT/assets/social-preview.png" "$OUT/social.png"
cp "$ROOT/llms.txt" "$OUT/llms.txt"
cp "$ROOT/book/ALL.md" "$OUT/book.txt"
touch "$OUT/.nojekyll"

if "$BIN" build "$ROOT/site/index.flx" "$OUT/index.html"; then
  echo "Landing page built with FlexFoz"
else
  echo "::warning::The FlexFoz landing page failed to build. Using the fallback page."
  cp "$ROOT/site/fallback.html" "$OUT/index.html"
fi

printf 'User-agent: *\nAllow: /\nSitemap: %ssitemap.xml\n' "$BASE" > "$OUT/robots.txt"
printf '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n<url><loc>%s</loc></url>\n<url><loc>%sstudio/</loc></url>\n</urlset>\n' "$BASE" "$BASE" > "$OUT/sitemap.xml"
echo "Site ready in $OUT"
