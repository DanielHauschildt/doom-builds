#!/bin/sh
# usage: run.sh iwad script [extra args]; converts /tmp/q/*.ppm to png
B=$(dirname $0)/../../target/release/doom-rs
I=$1; S=$2; shift 2
$B -iwad ~/spec/iwads/$I -headless -nosound -script $S "$@"
for f in /tmp/q/*.ppm; do [ -f "$f" ] && convert "$f" "${f%.ppm}.png" && rm "$f"; done
