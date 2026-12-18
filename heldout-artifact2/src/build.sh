#!/bin/sh
# Builds dist/ from src/. Needs python3 (data generation only) and wat2wasm (WABT).
set -e
cd "$(dirname "$0")"
DATA=${DATA:-$HOME/spec/data}
mkdir -p build dist
python3 tools/gendata.py "$DATA" build/data.wat docs/lists
python3 tools/parencheck.py src/wat/0[1-9]*.wat src/wat/[1-8][0-9]_*.wat src/wat/9[0-8]_*.wat || exit 1
# assemble: head, all module files in name order, generated data sections, tail
{ cat src/wat/00_head.wat; for f in src/wat/[0-9]*.wat; do case "$f" in */00_head.wat|*/99_tail.wat) ;; *) cat "$f";; esac; done
  cat build/data.wat; cat src/wat/99_tail.wat; } > build/engine.wat
wat2wasm --enable-all build/engine.wat -o dist/engine.wasm
[ -d src/web ] && cp src/web/* dist/ 2>/dev/null || true
ls -la dist/engine.wasm
