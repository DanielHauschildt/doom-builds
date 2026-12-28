#!/bin/sh
# glue: build the engine, the page and the Worker into dist/
set -e
cd "$(dirname "$0")"
python3 tools/genwasm.py
wasm-validate build/engine.wasm
rm -rf dist
mkdir -p dist/assets
python3 tools/mkpage.py dist
cp server/worker.mjs dist/worker.mjs
cp server/wrangler.toml dist/wrangler.toml
cp assets/FREEDOOM-COPYING.txt assets/LICENSE-GPLv2.txt assets/KESTREL-NOTICE.txt dist/assets/
echo "dist/ ready: add dist/assets/freedoom1.wad.gz, set the secret (wrangler secret put SECRET), deploy with wrangler"
