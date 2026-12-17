#!/bin/bash
# usage: verify.sh [extra args] -> compares statehash and video md5 against ~/work/ref
B=./target/release/doom-rs; R=~/work/ref; ok=1
for w in 1 2; do for d in 1 2 3 4; do
  m=$($B -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -videoout /dev/stdout -statehash /tmp/vh.txt "$@" | md5sum)
  [ "$m" == "$(cat $R/v$w$d.md5)" ] || { echo "VIDEO DIFF fd$w demo$d"; ok=0; }
  cmp -s /tmp/vh.txt $R/h$w$d.txt || { echo "HASH DIFF fd$w demo$d"; ok=0; }
done; done
[ $ok == 1 ] && echo "ALL SAME"
