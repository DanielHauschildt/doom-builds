#!/bin/sh
# glue: all tests. IWADs from IWAD1 / IWAD2, otherwise ~/spec/iwads. Needs node 22+, python3, wabt, google-chrome.
#   ./test.sh          everything
#   ./test.sh quick    without the long autopilot runs
set -e
cd "$(dirname "$0")"
./build.sh
python3 tools/lint.py >/dev/null && echo "== every function carries its spec, VARIANT or glue tag"
echo "== demos (play.mjs, contact sheets in test/out/)"; node test/demos.test.mjs
echo "== companion rules (engine with a simulated clock)"; node test/companion.test.mjs
echo "== Worker (Node, stand-ins for ASSETS and the Durable Object)"; node test/worker.test.mjs
echo "== page (headless Chrome over a CDP pipe, stand-in host, real Worker)"; node test/page.test.mjs dist
echo "== Claude's play-through of E1M1 with doom_look and doom_move only (replayed)"; node test/claude.test.mjs
if [ "$1" != quick ]; then
  echo "== autopilot: E1M1 and E1M2 on skill 3 with goal finish"; node test/autopilot.test.mjs
fi
echo "all tests passed"
