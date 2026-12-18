#!/bin/bash
# Checks that game and pictures are unchanged.
# For each recording (the 8 in the IWADs and tools/demos/*.lmp):
#  - hash of every tic's game state (-statehash) without pictures,
#  - the same with pictures: must be equal (drawing never changes the game; the display draws
#    of melt/intermission/face are separate sequences),
#  - hash of every picture (-framehash), also when made by several game instances (split mode).
# All compared with tools/reference.txt.   usage: tools/verify.sh [--update] [extra args...]
BIN=${BIN:-./target/release/doom-rs}
W=${W:-$HOME/spec/iwads}
REF=tools/reference.txt
upd=0; if [ "$1" = "--update" ]; then upd=1; shift; fi
tmp=$(mktemp); bad=0
one() { # name iwad demo extra...
  local name=$1 iw=$2 demo=$3; shift 3
  local a=$($BIN -iwad $W/$iw.wad -timedemo $demo -nodraw -statehash "$@" 2>&1 | grep -v "^timed")
  local b=$($BIN -iwad $W/$iw.wad -timedemo $demo -statehash -framehash "$@" 2>&1 | grep -v "^timed")
  local sa=$(echo "$a" | sha256sum | cut -c1-16)
  local sb=$(echo "$b" | grep -v "^frame" | sha256sum | cut -c1-16)
  local fh=$(echo "$b" | grep "^frame" | sha256sum | cut -c1-16)
  # pictures again, made by several game instances in parallel (split mode)
  local c=$($BIN -iwad $W/$iw.wad -timedemo $demo -framehash "$@" 2>&1 | grep "^frame" | sha256sum | cut -c1-16)
  if [ "$c" != "$fh" ]; then echo "$name: pictures differ in split mode!" >&2; bad=1; fi
  local nf=$(echo "$b" | grep -c "^frame ")
  if [ "$sa" != "$sb" ]; then echo "$name: game differs with pictures!" >&2; bad=1; fi
  echo "$name state=$sa frames=$fh n=$nf" >> $tmp
}
for w in freedoom1 freedoom2; do for d in 1 2 3 4; do one "$w DEMO$d" $w DEMO$d "$@"; done; done
for f in tools/demos/*.lmp; do
  [ -e "$f" ] || continue
  b=$(basename $f .lmp); extra=""; [ -e "${f%.lmp}.args" ] && extra=$(cat "${f%.lmp}.args")
  one "$b" ${b%%_*} ${f%.lmp} $extra "$@"
done
if [ $upd = 1 ]; then cp $tmp $REF; cat $REF; echo "reference updated"; exit $bad; fi
if diff $REF $tmp; then echo "IDENTICAL"; else echo "DIFFERENT"; exit 1; fi
exit $bad
