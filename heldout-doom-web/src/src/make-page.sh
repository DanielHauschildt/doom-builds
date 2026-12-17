#!/bin/sh
# Puts the page together in dist/.  Copy an IWAD to dist/freedoom2.wad and serve the folder with any web server.
set -e
cd "$(dirname "$0")"
python3 tools/build.py
mkdir -p dist
python3 tools/page.py
cp page/index.html page/doom.js dist/
echo "dist/ is ready; put an IWAD there as freedoom2.wad"
