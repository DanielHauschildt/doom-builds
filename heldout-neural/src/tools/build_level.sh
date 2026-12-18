#!/bin/sh
# Compile the network of one level, including level restarts after death:
#   1. compile without restart table,
#   2. run the level start 256 times (random index 0..255 at the start) with the host program and keep the states,
#   3. compile again with these states as the restart table (the level start itself doesn't change).
# usage: tools/build_level.sh IWAD MAPxx OUTPREFIX [build.py options]
set -e
IWAD=$1; MAP=$2; OUT=$3; shift 3
python3 src/build.py "$IWAD" "$MAP" "$OUT" "$@" | grep -v "^    "
DIR=$OUT.restart
mkdir -p "$DIR"
for k in 0 1 2 3 4 5 6 7; do
  ( for r in $(seq $k 8 255); do
      OMP_NUM_THREADS=${RESTART_THREADS:-4} build/neural_freedoom --net "$OUT" --wad "$IWAD" --headless --rnd0 $r --dump-setup "$DIR/r$r.state" > /dev/null
    done ) &
done
wait
python3 src/build.py "$IWAD" "$MAP" "$OUT" --restart "$DIR" "$@" | grep -v "^    "
