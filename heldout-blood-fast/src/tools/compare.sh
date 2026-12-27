#!/bin/sh
# Records per-tic game state hashes and per-picture hashes for all 8 demos.
# Usage: tools/compare.sh <outdir> [extra args]   then: diff -r ref/ <outdir>/
out=$1; shift
mkdir -p "$out"
for w in freedoom1 freedoom2; do for d in 1 2 3 4; do
  ./ichor-fast -iwad ~/spec/iwads/$w.wad -timedemo DEMO$d -statelog -framelog "$@" 2>&1 | grep -v "^timed" > "$out/$w-$d.txt"
  ./ichor-fast -iwad ~/spec/iwads/$w.wad -timedemo DEMO$d -nodraw -statelog "$@" 2>&1 | grep -v "^timed" > "$out/$w-$d-nodraw.txt"
done; done
