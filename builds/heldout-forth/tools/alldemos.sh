#!/bin/sh
# Play all built-in demos headless and compare the line counts with the spec (ch. 16)
d=$(dirname "$(readlink -f "$0")")/..; o=${1:-$d/out}; iw=${IWADS:-/home/doombuild3/spec/iwads}
run() { "$d/doom-forth" -iwad "$iw/$1.wad" -playdemo DEMO$2 -nodraw -statehash "$o/$1-$2.txt" > "$o/$1-$2.log" 2>&1
  n=$(wc -l < "$o/$1-$2.txt"); [ "$n" = "$3" ] && s=ok || s=MISMATCH; echo "$1 DEMO$2 $n/$3 $s"; }
run freedoom1 1 7117 & run freedoom1 2 7089 & run freedoom1 3 6042 & run freedoom1 4 3136 &
run freedoom2 1 2664 & run freedoom2 2 5444 & run freedoom2 3 2743 & run freedoom2 4 4662 & wait
