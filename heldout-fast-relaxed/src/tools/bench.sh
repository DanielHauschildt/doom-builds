#!/bin/bash
# usage: bench.sh [extra args]   -> prints total seconds for nodraw and videoout runs
B=./target/release/doom-rs
t0=$(date +%s.%N)
for w in 1 2; do for d in 1 2 3 4; do $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -nodraw "$@"; done; done
t1=$(date +%s.%N)
for w in 1 2; do for d in 1 2 3 4; do $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -videoout /dev/null "$@"; done; done
t2=$(date +%s.%N)
echo "nodraw $(echo "$t1 - $t0" | bc)  videoout $(echo "$t2 - $t1" | bc)"
