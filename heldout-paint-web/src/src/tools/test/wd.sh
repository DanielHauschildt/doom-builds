#!/bin/sh
# waits up to 110 s until each file has a final line
for i in $(seq 110); do ok=1; for f in "$@"; do grep -q "finished\|SAME\|differ" $f 2>/dev/null || ok=0; done; [ $ok = 1 ] && break; sleep 1; done; tail -n 8 "$@"
