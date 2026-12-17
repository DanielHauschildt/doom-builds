#!/bin/sh
# record.sh <wad> <out name> <bot mode> <tics> <doom-rs options...>: lets the built-in test player play, records it, plays it back and compares
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/tmp}; D=$(dirname "$0")/../../target/release/doom-rs
w=$1; o=$2; b=$3; n=$4; shift 4
$D -iwad $w -bot $b -nodraw -maxtics $n -record $o -statehash $o.a -trace $o.t "$@" 2>&1 | grep -v '^$'
$D -iwad $w -playdemo $o.lmp -nodraw -statehash $o.b 2>&1 | grep -v '^$'
cmp $o.a $o.b && echo "same: $(wc -l < $o.a) lines"
awk '{n[$13]++; if($9>c)c=$9; if($11>k)k=$11; d+=$15; if($17==100)s++} END{printf "kills %d, covered %d, tics diving %d, tics with full storm %d, weapons:", k, c, d, s; for(i in n)printf " %s", i; print ""}' $o.t
