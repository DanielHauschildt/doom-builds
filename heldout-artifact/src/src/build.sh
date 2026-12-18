#!/bin/sh
# Build: concatenate the hand-written .wat parts into one module and assemble it with wat2wasm.
set -e
cd "$(dirname "$0")"
mkdir -p build ../dist
{ echo "(module"; for f in wat/[0-9]*.wat; do cat "$f"; echo; done; echo ")"; } > build/game.wat
wat2wasm --enable-all build/game.wat -o ../dist/game.wasm
cp web/index.html web/main.js ../dist/ 2>/dev/null || true
echo "built ../dist/game.wasm $(wc -c < ../dist/game.wasm) bytes"
