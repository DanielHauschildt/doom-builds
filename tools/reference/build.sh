#!/usr/bin/env bash
# Build the reference port: Chocolate Doom (GPLv2) + the spec/14 state hash.
# Usage: tools/reference/build.sh <work-dir>
# Result: <work-dir>/chocolate-doom/build/src/chocolate-doom
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
WORK="${1:?work dir}"
mkdir -p "$WORK"
cd "$WORK"
[ -d chocolate-doom ] || git clone -q https://github.com/chocolate-doom/chocolate-doom.git
cd chocolate-doom
git checkout -q -- src/doom/g_game.c src/doom/d_main.c src/doom/CMakeLists.txt
cp "$HERE/statehash.c" src/doom/statehash.c

python3 - <<'EOF'
import re
p = "src/doom/CMakeLists.txt"; s = open(p).read()
s = s.replace("p_tick.c        p_tick.h", "p_tick.c        p_tick.h\n            statehash.c", 1)
open(p, "w").write(s)

p = "src/doom/g_game.c"; s = open(p).read()
start = s.index("void G_Ticker (void)")
# find the closing brace of G_Ticker: first "\n}" at column 0 after start
end = s.index("\n}", start)
s = s[:end] + "\n    { extern void SH_Tic(void); SH_Tic(); }" + s[end:]
open(p, "w").write(s)

p = "src/doom/d_main.c"; s = open(p).read()
s = s.replace("D_DoomLoop ();  // never returns",
              "{ extern void SH_Init(void); SH_Init(); }\n    D_DoomLoop ();  // never returns")
open(p, "w").write(s)
EOF

mkdir -p build && cd build
cmake -DCMAKE_BUILD_TYPE=Release .. > /dev/null
make -j"$(nproc)" chocolate-doom 2>&1 | grep -E "error|warning: implicit" || true
ls -la src/chocolate-doom
