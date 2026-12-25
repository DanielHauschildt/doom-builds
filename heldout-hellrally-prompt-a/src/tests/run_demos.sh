#!/bin/sh
# Play every test demo with the rule monitor; print each report and the
# combined rule coverage.  usage: tests/run_demos.sh [iwad dir]
W=${1:-$HOME/spec/iwads}
B=./target/release/doom-rs
out=$(mktemp -d)
for d in demos/*.lmp; do
  n=$(basename $d .lmp)
  case $n in *map*) iw=$W/freedoom2.wad;; *) iw=$W/freedoom1.wad;; esac
  $B -iwad $iw -playdemo $d -nowindow -rulecheck > $out/$n.txt 2>&1
  echo "== $n: $(grep -c ' ok ' $out/$n.txt) ok, $(grep -c ' FAIL ' $out/$n.txt) failed"
  grep -A6 ' FAIL ' $out/$n.txt
done
echo "== combined coverage"
cat $out/*.txt | awk '/^[a-z_]+ +(ok|FAIL|NOT REACHED)/ { r=$1; if ($2=="ok") ok[r]=1; else if ($2=="FAIL") bad[r]=1; else seen[r]=1 }
  END { for (r in seen) if (!(r in ok) && !(r in bad)) print "NOT REACHED:", r; for (r in bad) print "FAILED:", r; n=0; for (r in ok) n++; print n, "rules checked ok somewhere" }'
rm -rf $out
