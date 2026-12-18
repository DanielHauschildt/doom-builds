#!/usr/bin/env bash
# Own recordings that exercise the Stealth rules (VARIANT §2-§5).
# Records with scripted input while logging every Stealth rule that fires (STEALTH_LOG=1, diagnostic only),
# then plays the recording back and checks that the log and the state hash are identical.
set -u
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="$(mktemp -d)"; cd "$T"
B="$ROOT/doom-fortran -config $T/t.cfg -savedir $T -nowindow -nosound"
fail=0
for w in 1 2; do for sc in walk1 walk2; do for sk in 3 4; do
  STEALTH_LOG=1 $B -iwad ~/spec/iwads/freedoom$w.wad -warp 1 1 -skill $sk -record $T/r -script $ROOT/tests/game/$sc.txt \
     -gametics 3000 -statehash > a.out 2> a.log
  STEALTH_LOG=1 $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo $T/r -statehash > b.out 2> b.log
  ha=$(grep statehash a.out); hb=$(grep statehash b.out)
  rules=$(grep STEALTH a.log | awk '{print $4}' | sort | uniq -c | awk '{printf "%s=%s ", $2, $1}')
  if [ -n "$ha" ] && [ "$ha" == "$hb" ] && cmp -s <(grep STEALTH a.log) <(grep STEALTH b.log); then
    echo "freedoom$w $sc skill $sk: in sync. $rules"
  else echo "freedoom$w $sc skill $sk: OUT OF SYNC ($ha / $hb)"; fail=1; fi
done; done; done
# a sweeping, shooting player on E1M2 hits an unaware monster from behind (VARIANT §5)
STEALTH_LOG=1 $B -iwad ~/spec/iwads/freedoom1.wad -warp 1 2 -skill 3 -record $T/s -script $ROOT/tests/stealth/sweep.txt \
   -gametics 4000 -statehash > a.out 2> a.log
STEALTH_LOG=1 $B -iwad ~/spec/iwads/freedoom1.wad -playdemo $T/s -statehash > b.out 2> b.log
rules=$(grep STEALTH a.log | awk '{print $4}' | sort | uniq -c | awk '{printf "%s=%s ", $2, $1}')
if [ "$(grep statehash a.out)" == "$(grep statehash b.out)" ] && cmp -s <(grep STEALTH a.log) <(grep STEALTH b.log) \
   && grep -q backstab a.log; then echo "freedoom1 E1M2 sweep: in sync. $rules"; grep backstab a.log
else echo "freedoom1 E1M2 sweep: FAILED"; fail=1; fi
cp $T/s.lmp $ROOT/tests/stealth/backstab_e1m2.lmp 2>/dev/null
[ $fail == 0 ] && echo "ALL OK" || echo "FAILURES"
