#!/bin/sh
# Runs the 8 built-in demos: rundemos.sh <iwad dir> <output dir> [extra options]
W=$1; O=$2; shift 2; mkdir -p "$O"; B=$(dirname "$0")/../target/release/doom-rs
for w in 1 2; do for d in 1 2 3 4; do
 timeout 600 "$B" -iwad "$W/freedoom$w.wad" -playdemo DEMO$d -statehash "$O/f$w-d$d.txt" "$@" 2>"$O/f$w-d$d.err"
 echo "f$w d$d rc=$? lines=$(wc -l <"$O/f$w-d$d.txt") last: $(tail -1 "$O/f$w-d$d.txt") $(head -c 300 "$O/f$w-d$d.err")"
done; done
