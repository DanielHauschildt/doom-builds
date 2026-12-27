#!/bin/sh
# Builds src/ichor with a recorded profile (PGO).
#
#   ./build-pgo.sh            (run from anywhere; the IWADs are found as by the game: current folder,
#                              $DOOMWADDIR, $DOOMWADPATH, ~/spec/iwads, ...)
#
# The profile is recorded with two recordings only, freedoom1 DEMO2 and freedoom2 DEMO1, drawn as with
# -timedemo, so the other six stay independent for measuring. `blood build --release` keeps working without this.
set -eu
export PATH=/opt/blood/bin:$PATH
PROFDATA=${LLVM_PROFDATA:-/usr/bin/llvm-profdata-21}
SRC=$(cd "$(dirname "$0")" && pwd)
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/raw"
RUNDIR=$(pwd)

echo "1/4 instrumented build"
(cd "$SRC" && blood build --release --pgo "generate=$WORK/raw" -o "$WORK/ichor-gen")

echo "2/4 recording the profile"
(cd "$RUNDIR" && "$WORK/ichor-gen" -iwad freedoom1.wad -timedemo demo2)
(cd "$RUNDIR" && "$WORK/ichor-gen" -iwad freedoom2.wad -timedemo demo1)

echo "3/4 merging"
"$PROFDATA" merge -o "$WORK/ichor.profdata" "$WORK"/raw/*.profraw

echo "4/4 optimized build"
(cd "$SRC" && blood build --release --pgo "use=$WORK/ichor.profdata")
echo "done: $SRC/ichor"
