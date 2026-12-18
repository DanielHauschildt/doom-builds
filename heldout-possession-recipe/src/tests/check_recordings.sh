#!/bin/bash
# Plays every test recording back and compares the variant events with those logged while recording.
B=$(pwd)/target/release/doom-rs
I=$HOME/spec/iwads
cd tests/demos
fail=0
for f in *.lmp; do
  n=${f%.lmp}
  read iwad popts < "$n.opts"
  "$B" -iwad "$I/$iwad" -playdemo "$n" -eventlog -nodraw $popts 2> /tmp/$n.play >/dev/null
  if diff -q <(grep EV "$n.events") <(grep EV /tmp/$n.play) >/dev/null; then echo "ok   $n ($(grep -c EV $n.events) events)"; else echo "FAIL $n"; fail=1; fi
done
exit $fail
