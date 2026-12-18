#!/bin/sh
# Usage: prof.sh <args...>  — samples the program (DOOM_SAMPLE) and prints the hottest functions.
B=$(dirname "$0")/../target/release/doom-rs
rm -f /tmp/doom_samples.txt
for i in 1 2 3; do DOOM_SAMPLE=/tmp/s$i.txt $B "$@" > /dev/null; cat /tmp/s$i.txt >> /tmp/doom_samples.txt; done
awk 'length($1) < 9' /tmp/doom_samples.txt | sed 's/^/0x/' | addr2line -f -C -e $B | awk 'NR%2==1' | sort | uniq -c | sort -rn | head -${TOP:-25}
