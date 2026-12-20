#!/bin/sh
# compare per-tic hashes: tools/cmp_hash.sh <circuit output> <refmodel output>
grep -E "^[0-9]+ [0-9]+ [0-9]+ [0-9a-f]{8}$" "$1" > "$1.h"
n=$(wc -l < "$1.h"); echo "circuit tics: $n, last: $(tail -1 "$1.h")"
grep -E "^[0-9]+ [0-9]+ [0-9]+ [0-9a-f]{8}$" "$2" | head -"$n" | diff - "$1.h" | head -4
