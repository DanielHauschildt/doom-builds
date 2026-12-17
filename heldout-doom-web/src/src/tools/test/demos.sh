#!/bin/bash
# The 8 demos natively, state hashes into ${1:-/tmp/f}<wad><demo>; extra arguments go to doom-rs
cd "$(dirname "$0")/../.."; o=${1:-$HOME/t/f}; shift; for n in 1 2; do for d in 1 2 3 4; do ( LP_NUM_THREADS=8 target/release/doom-rs -iwad ~/spec/iwads/freedoom$n.wad -playdemo demo$d -statehash $o$n$d "$@" > $o$n$d.log 2>&1; echo $n$d $(wc -l < $o$n$d) $(tail -1 $o$n$d | cut -c1-30) ) & done; done; wait
