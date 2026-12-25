#!/bin/sh
# Puts the page together in dist/. With a file name, also copies that IWAD next to the page (as freedoom2.wad or freedoom1.wad).
set -e
cd "$(dirname "$0")"
python3 tools/build.py data gen
rm -rf dist; mkdir -p dist
python3 tools/page.py
cp web/index.html web/host.js web/page.js dist/
if [ -n "$1" ]; then cp "$1" dist/; fi
ls -l dist
