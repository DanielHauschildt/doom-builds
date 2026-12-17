#!/bin/bash
# usage: symb.sh samples.txt -> top functions
sort $1 | uniq -c | sort -rn | awk '{print $2" "$1}' > /tmp/addrs.txt
cut -d' ' -f1 /tmp/addrs.txt | sed 's/^/0x/' | addr2line -f -C -e ./target/release/doom-rs | paste - - | cut -f1 > /tmp/fn.txt
paste -d' ' /tmp/fn.txt <(cut -d' ' -f2 /tmp/addrs.txt) | awk '{c[$1]+=$NF; t+=$NF} END {for (f in c) printf "%6.2f%% %s\n", 100*c[f]/t, f}' | sort -rn | head -${2:-30}
