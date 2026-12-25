#!/bin/sh
# native-demos.sh <out folder> [extra options]: the check lines of the 8 built-in demos, in parallel
o=$1; shift; mkdir -p $o; D=$(dirname "$0")/../../target/release/doom-rs; I=${IWADS:-$HOME/spec/iwads}
for w in 1 2; do for d in 1 2 3 4; do (XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/tmp} $D -iwad $I/freedoom$w.wad -playdemo DEMO$d -statehash $o/f$w-demo$d.txt "$@" -timing 2>&1 | sed "s/^/$w $d: /") & done; done; wait
