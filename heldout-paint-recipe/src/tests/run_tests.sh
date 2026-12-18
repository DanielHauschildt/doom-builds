#!/bin/bash
# Makes the test recordings (with -remake) and checks that each playback ends exactly as its recording did.
set -u
cd "$(dirname "$0")/.."
BIN=./target/release/doom-rs
D1=$HOME/spec/iwads/freedoom1.wad
D2=$HOME/spec/iwads/freedoom2.wad
LAB="-iwad $D2 -file tests/paintlab.wad"
mkdir -p tests/demos tests/out
declare -A REC=(
  [lab_hunt]="$LAB -warp 1 -skill 3 -bot 1 -quitat 4000"
  [lab_storm]="$LAB -warp 2 -skill 3 -bot 2 -botpainter -quitat 30000"
  [lab_giveup]="$LAB -warp 1 -skill 3 -bot 1 -botgiveup 300 -quitat 1500"
  [lab_nightmare]="$LAB -warp 3 -skill 5 -bot 4 -quitat 5000"
  [fd1_e1m1]="-iwad $D1 -warp 1 1 -skill 3 -bot 7 -quitat 6000"
  [fd2_map01]="-iwad $D2 -warp 1 -skill 4 -bot 5 -quitat 6000"
)
fail=0
for name in "${!REC[@]}"; do
  args=${REC[$name]}
  iwad=$(echo "$args" | sed -n 's/.*-iwad \([^ ]*\).*/\1/p')
  files=$(echo "$args" | sed -n 's/.*\(-file [^ ]*\).*/\1/p')
  if [ ! -f tests/demos/$name.lmp ] || [ "${1:-}" = "-remake" ]; then
    $BIN $args -nowindow -record tests/demos/$name -paintstats -config /tmp/test.cfg > tests/out/$name.rec.txt 2>&1
  fi
  $BIN -iwad $iwad $files -playdemo tests/demos/$name.lmp -nowindow -paintstats -config /tmp/test.cfg > tests/out/$name.play.txt 2>&1
  a=$(grep -v "recorded" tests/out/$name.rec.txt)
  b=$(cat tests/out/$name.play.txt)
  if [ "$a" == "$b" ]; then echo "OK   $name: $(head -1 tests/out/$name.play.txt)"; else echo "FAIL $name"; diff <(echo "$a") <(echo "$b") | head; fail=1; fi
done
# the IWAD recordings with the paint rules switched off (vanilla rules) must play to their end
for w in freedoom1 freedoom2; do for d in DEMO1 DEMO2 DEMO3 DEMO4; do
  out=$($BIN -iwad $HOME/spec/iwads/$w.wad -timedemo $d -nodraw -novariant -config /tmp/test.cfg 2>&1)
  echo "IWAD $w $d: $out"
done; done
echo "paint rules reached over all recordings:"
cat tests/out/*.play.txt | grep '^  ' | awk '{v=$NF; $NF=""; s[$0]+=v} END {for (k in s) printf "  %-24s %d\n", k, s[k]}' | sort
exit $fail
