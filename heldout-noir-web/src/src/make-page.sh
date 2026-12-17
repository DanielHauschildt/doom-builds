#!/bin/sh
# Puts the page together: dist/ (index.html, shaders.js with the WGSL and the tables, engine.js, page.js)
set -e
cd "$(dirname "$0")"
python3 tools/gen.py
rm -rf dist && mkdir dist
cp web/index.html web/engine.js web/page.js gen/shaders.js dist/
cp ../LICENSE* dist/ 2>/dev/null || true
echo "dist/ is ready. Put an IWAD next to index.html as freedoom2.wad and serve the folder."
