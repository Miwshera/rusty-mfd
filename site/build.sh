#!/bin/sh
# Builds the website into target/site: the demo (ui/, with generated data), this folder, the
# pictures of the README and the licences. Needs `npm ci` in ui/ first.
#   sh site/build.sh && python3 -m http.server -d target/site 8000
set -eu
cd "$(dirname "$0")/.."
out=target/site
(cd ui && npm run --silent build:demo)
cargo run --quiet -p mfd-core --example demo_data -- "$out/demo/demo.json"
rm -f "$out/demo/manifest.json"
# Search engines should show the website, not the bare demo.
sed -i 's|<title>|<meta name="robots" content="noindex" />\n    <title>|' "$out/demo/index.html"
grep -q noindex "$out/demo/index.html"
mkdir -p "$out/images" "$out/fonts" "$out/licenses"
cp site/*.html site/*.css site/*.js "$out/"
cp docs/images/*.webp "$out/images/"
# After those of the README: phone.webp is one phone here, three there.
cp site/images/* "$out/images/"
cp ui/node_modules/@fontsource/barlow/files/barlow-latin-400-normal.woff2 \
  ui/node_modules/@fontsource/barlow/files/barlow-latin-600-normal.woff2 \
  ui/node_modules/@fontsource/barlow-condensed/files/barlow-condensed-latin-700-normal.woff2 "$out/fonts/"
cp LICENSE "$out/licenses/LICENSE.txt"
cp NOTICE "$out/licenses/NOTICE.txt"
cp licenses/LICENSE-StarCitizen-SDK.txt licenses/FONTS-OFL.txt "$out/licenses/"
