#!/bin/bash
# sum of game-tic time (DOOMPROF) over the 8 demos with -nodraw, best of R
B=${B:-./target/release/doom-rs}; R=${R:-3}
s=0; for w in 1 2; do for d in 1 2 3 4; do best=99; for r in $(seq $R); do
t=$(DOOMPROF=1 $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -nodraw 2>&1 | grep -o "tic [0-9.]*" | cut -d' ' -f2)
best=$(echo "if ($t < $best) $t else $best" | bc); done; s=$(echo "$s + $best" | bc); done; done; echo "tictime $s"
