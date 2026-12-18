#!/bin/sh
# Plays the stealth recordings and compares the stealth event log with the expected one,
# then runs the Freedoom recordings under the variant and counts which rules they reach.
set -e
BIN=${BIN:-target/release/doom-rs}
IW=${IWADS:-$HOME/spec/iwads}
fail=0
for s in demos/*.script; do
  n=${s%.script}
  grep -v '^[0-9]* \(down\|up\|tap\|type\)' $s > /tmp/obs.$$
  $BIN -iwad $IW/freedoom2.wad -playdemo $n -headless -script /tmp/obs.$$ -nosound -config /tmp/check.cfg -stealthlog > /tmp/play.$$ 2>&1
  if diff -q /tmp/play.$$ $n.expected.log >/dev/null; then echo "ok   $n"; else echo "FAIL $n"; diff /tmp/play.$$ $n.expected.log | head; fail=1; fi
done
for w in freedoom1 freedoom2; do for d in DEMO1 DEMO2 DEMO3 DEMO4; do
  [ $w = freedoom2 ] && [ $d = DEMO4 ] && continue
  echo "$w $d: $($BIN -iwad $IW/$w.wad -timedemo $d -nodraw -config /tmp/check.cfg -stealthlog 2>&1 | awk '/\[stealth\]/{sub(":","",$4); c[$4]++} /timed/{t=$2} END{for(k in c) printf "%s=%d ", k, c[k]; print "tics=" t}')"
done; done
rm -f /tmp/obs.$$ /tmp/play.$$
exit $fail
