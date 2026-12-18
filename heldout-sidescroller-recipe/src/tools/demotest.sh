#!/bin/sh
# Records a game played by the test bot, plays it back with -playdemo and -timedemo and compares the state.
# tools/demotest.sh iwad tics name args...
iwad=$1; tics=$2; name=$3; shift 3
dir=/tmp/demotest; mkdir -p $dir
B=./target/release/doom-rs
a=$($B -iwad $iwad -headless -autoplay -record $dir/$name -maxtics $tics -statehash -config /tmp/none.cfg "$@" 2>&1 | grep '^state')
b=$($B -iwad $iwad -headless -playdemo $dir/$name -statehash -config /tmp/none.cfg 2>&1 | grep '^state')
c=$($B -iwad $iwad -headless -timedemo $dir/$name -statehash -config /tmp/none.cfg 2>&1 | grep '^state')
if [ "$a" = "$b" ] && [ "$a" = "$c" ] && [ -n "$a" ]; then echo "OK   $name $a"; else echo "FAIL $name rec[$a] play[$b] time[$c]"; fi
