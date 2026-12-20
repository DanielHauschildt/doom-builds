#!/bin/sh
# Re-runs the checks of the variant's game rules. Usage: tools/rules_check.sh [iwad-dir]
# Needs a release build (cargo build --release). Exit status 0 when every check passes.
set -u
IW=${1:-$HOME/spec/iwads}
B=${DOOM_BIN:-target/release/doom-rs}
T=$(mktemp -d)
S=tools/scripts
E=tools/expected
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
strip() { sed 's/ wf=.*//' "$1"; }

# 1. unit tests of the rules (movement, pull, aim, reborn, exit/intermission/finale recorded and replayed)
if DOOM_IWAD_DIR=$IW cargo test --release -q >$T/unit.log 2>&1; then ok "cargo test"; else bad "cargo test (see $T/unit.log)"; fi

# 2. command making by script, recorded, replayed, compared
rec() { # name iwad warp-args extra-args
    n=$1; w=$2; shift 2
    $B -iwad $IW/$w -headless -nosound "$@" -record $T/$n -script $S/$n.txt -trace $T/$n.trace >/dev/null 2>&1
    $B -iwad $IW/$w -headless -nosound -playdemo $T/$n.lmp -trace $T/$n.play >/dev/null 2>&1
    if [ "$(strip $T/$n.trace | md5sum)" = "$(strip $T/$n.play | md5sum)" ]; then ok "$n: playback equals recording"; else bad "$n: playback differs"; fi
    tics=$(grep -c ' lt=' $T/$n.trace)
    size=$(stat -c %s $T/$n.lmp)
    if [ "$size" -eq $((13 + 5 * tics + 1)) ]; then ok "$n: $size bytes = 13 + 5 x $tics + 1"; else bad "$n: size $size for $tics tics"; fi
    if [ "$(head -c1 $T/$n.lmp | od -An -tu1 | tr -d ' ')" = 110 ]; then ok "$n: version byte 110"; else bad "$n: version byte"; fi
    tools/cmdlog.sh $T/$n.trace > $T/$n.cmds
    if [ -f $E/$n.cmds ]; then
        if cmp -s $T/$n.cmds $E/$n.cmds; then ok "$n: commands as expected"; else bad "$n: commands differ (diff $T/$n.cmds $E/$n.cmds)"; fi
    fi
}
rec move freedoom2.wad -warp 1 -skill 3 -nomonsters
rec turbo freedoom2.wad -warp 2 -skill 3 -nomonsters -turbo 150
rec mouse freedoom2.wad -warp 1 -skill 3
rec mouseobj freedoom1.wad -warp 1 2 -skill 3
# long random play with monsters (nightmare on freedoom1), only playback = recording is checked
rec random1 freedoom2.wad -warp 1 -skill 4
rec random2 freedoom1.wad -warp 1 1 -skill 5
grep -q 'msg="g: is turbo!"' $T/turbo.trace && ok "turbo warning" || bad "turbo warning"

# 3. timedemo of a recording
out=$($B -iwad $IW/freedoom2.wad -headless -nosound -timedemo $T/move.lmp -nodraw 2>&1)
echo "$out" | grep -q "^timed 318 gametics" && ok "timedemo: $out" || bad "timedemo: $out"

# 4. recordings of another version are a fatal error naming 110
cp $T/move.lmp $T/v109.lmp; printf '\155' | dd of=$T/v109.lmp bs=1 seek=0 conv=notrunc 2>/dev/null
for o in -playdemo -timedemo; do
    out=$($B -iwad $IW/freedoom2.wad -headless -nosound $o $T/v109.lmp 2>&1); rc=$?
    [ $rc -ne 0 ] && echo "$out" | grep -q "expected 110" && ok "$o version 109: $out" || bad "$o version 109 ($rc: $out)"
done

# 5. the title loop skips DEMO1..DEMO4 (one tic each)
for w in freedoom1 freedoom2; do
    $B -iwad $IW/$w.wad -headless -nosound -maxtics 1500 -trace $T/title_$w.trace >/dev/null 2>&1
    awk '{print $3}' $T/title_$w.trace | uniq -c | awk '{printf "%s:%s ", $2, $1}' > $T/title_$w.seq
    if cmp -s $T/title_$w.seq $E/title_$w.seq; then ok "title loop $w: $(cut -c1-80 $T/title_$w.seq)..."; else bad "title loop $w: $(cat $T/title_$w.seq)"; fi
done

# 6. saved game: version 109 text, last command at offset 8 of the player, loading gives the same state
mkdir -p $T/sav
$B -iwad $IW/freedoom2.wad -headless -nosound -warp 1 -skill 3 -savedir $T/sav -script $S/save.txt -trace $T/saveA.trace >/dev/null 2>&1
if [ -f $T/sav/doomsav0.dsg ] && [ "$(dd if=$T/sav/doomsav0.dsg bs=1 skip=24 count=11 2>/dev/null)" = "version 109" ]; then ok "save: version 109"; else bad "save: header"; fi
printf '300 quit\n' > $T/q.txt
$B -iwad $IW/freedoom2.wad -headless -nosound -savedir $T/sav -loadgame 0 -script $T/q.txt -trace $T/saveB.trace >/dev/null 2>&1
lt=$(grep -m1 -o ' lt=[0-9]*' $T/saveB.trace)
a=$(grep -m1 "$lt " $T/saveA.trace | sed 's/rnd=[0-9]* //; s/ wf=.*//; s/ msg="[^"]*"//' | cut -d' ' -f2-)
b=$(grep -m1 "$lt " $T/saveB.trace | sed 's/rnd=[0-9]* //; s/ wf=.*//; s/ msg="[^"]*"//' | cut -d' ' -f2-)
[ -n "$a" ] && [ "$a" = "$b" ] && ok "load: same state at$lt" || bad "load: state differs at$lt"

[ $fail -eq 0 ] && echo "all checks passed" || echo "some checks FAILED (files in $T)"
exit $fail
