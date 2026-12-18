#!/bin/sh
# Regression checks. Run from the repository root after `cargo build --release`.
B=./target/release/doom-rs
D1=$HOME/spec/iwads/freedoom1.wad
D2=$HOME/spec/iwads/freedoom2.wad
T=$(mktemp -d)
ok() { echo "PASS $1"; }
bad() { echo "FAIL $1"; FAILED=1; }
check() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (got '$2', want '$3')"; fi; }

# 1. the recordings inside the game files play to their end (version 109: no variant)
for d in 1 2 3 4; do
  r=$($B -iwad $D1 -timedemo demo$d -headless -nodraw | grep -o "timed [0-9]*")
  case $d in 1) w=7118;; 2) w=7090;; 3) w=6043;; 4) w=3137;; esac
  check "freedoom1 demo$d" "$r" "timed $w"
  r=$($B -iwad $D2 -timedemo demo$d -headless -nodraw | grep -o "timed [0-9]*")
  case $d in 1) w=2665;; 2) w=5445;; 3) w=2744;; 4) w=4663;; esac
  check "freedoom2 demo$d" "$r" "timed $w"
done

# 2. the shuffle against an independent model (VARIANT §2)
for s in 0 1 4711 999999999; do
  for m in "$D1 E1M1 3 retail" "$D1 E4M6 4 retail" "$D1 E3M3 1 retail" "$D2 MAP07 2 commercial" "$D2 MAP15 5 commercial" "$D2 MAP29 3 commercial"; do
    set -- $m
    r=$(python3 tests/shuffle_check.py $1 $2 $s $3 $4 $B | grep -o "MATCH\|DIFF")
    check "shuffle $2 seed $s" "$r" MATCH
  done
done

# 3. bad seeds are fatal
for s in 1234567890 12a -5 ""; do
  r=$($B -iwad $D1 -headless -seed "$s" -maxtics 1 2>&1 | head -1)
  check "seed '$s'" "$r" "Error: bad seed"
done

# 4. recording header: version 150 and the seed, 0 with -record and no -seed
$B -iwad $D1 -headless -record $T/h -seed 305419896 -maxtics 2 >/dev/null 2>&1
check "header with seed" "$(od -A n -t x1 -j 13 -N 4 $T/h.lmp | tr -d ' ')" "78563412"
check "version byte" "$(od -A n -t u1 -N 1 $T/h.lmp | tr -d ' ')" "150"
$B -iwad $D1 -headless -record $T/h0 -maxtics 2 >/dev/null 2>&1
check "seed 0 when recording" "$(od -A n -t x1 -j 13 -N 4 $T/h0.lmp | tr -d ' ')" "00000000"

# 5. one life: die, summary, next run with seed+1 on map 1; the recording plays back the same way
$B -iwad $D2 -headless -input tests/use.txt -record $T/die -seed 123 -skill 5 -warp 2 -maxtics 3000 -statdump > $T/rec.txt 2>&1
$B -iwad $D2 -headless -playdemo $T/die -statdump > $T/play.txt 2>&1
check "death recording plays back in step" "$(cmp -s $T/rec.txt $T/play.txt && echo same)" same
check "run sequence" "$(awk '{print $4,$6,$NF}' $T/rec.txt | uniq | tr '\n' ';')" "Level MAP02 123;Summary MAP02 123;Level MAP01 124;"

# 6. cooperative: a dead player stays dead, all dead ends the run; next level brings the dead back
python3 tests/make_coop.py $T/coop.lmp 123 4 1 2 3000
r=$($B -iwad $D2 -headless -playdemo $T/coop.lmp -statdump 2>&1 | grep "net" | awk '{print $3,$7}' | uniq | tr '\n' ';')
check "coop one life" "$r" "Live Live;Live Dead;Dead Dead;Live Live;"
r=$($B -iwad $D2 -headless -playdemo $T/coop.lmp -testexit 300 -statdump 2>&1 | grep -B1 net | grep -A1 "MAP03" | grep net | head -1 | awk '{print $7,$8}')
check "coop: the dead come back at the next level" "$r" "Live 100"

# 7. deathmatch runs without the variant: players are reborn
python3 tests/make_coop.py $T/dm.lmp 123 4 1 2 1500 1
r=$($B -iwad $D2 -headless -playdemo $T/dm.lmp -statdump 2>&1 | grep -c "Summary")
check "deathmatch has no summary" "$r" 0

# 8. map to map: Doom 1 episode end goes on to the next episode, the last one completes the run
r=$($B -iwad $D1 -headless -input tests/use20.txt -seed 9 -skill 3 -warp 1 8 -testexit 100 -maxtics 600 -statdump | awk '{print $4,$6}' | uniq | head -5 | tr '\n' ';')
check "E1M8 -> E2M1" "$r" "Level E1M8;Finale E1M8;Level E2M1;Intermission E2M1;Level E2M2;"
r=$($B -iwad $D1 -headless -input tests/use20.txt -seed 9 -skill 3 -warp 4 8 -testexit 100 -maxtics 600 -statdump | awk '{print $4,$6,$NF}' | uniq | head -5 | tr '\n' ';')
check "E4M8 completes, next run E4M1" "$r" "Level E4M8 9;Finale E4M8 9;Summary E4M8 9;Level E4M1 10;Intermission E4M1 10;"
r=$($B -iwad $D2 -headless -input tests/use20.txt -seed 9 -skill 3 -warp 30 -testexit 100 -maxtics 600 -statdump | awk '{print $4,$6,$NF}' | uniq | head -5 | tr '\n' ';')
check "MAP30 completes the run" "$r" "Level MAP30 9;Intermission MAP30 9;Finale MAP30 9;Summary MAP30 9;Level MAP01 10;"
r=$($B -iwad $D2 -headless -input tests/use20.txt -seed 9 -skill 3 -warp 15 -testexit 100 -testsecret -maxtics 300 -statdump | awk '{print $4,$6}' | uniq | tr '\n' ';')
check "secret exit MAP15 -> MAP31" "$r" "Level MAP15;Intermission MAP15;Finale MAP15;Level MAP31;"

# 9. idclev: new run on the chosen map with the same seed, cheat mark kept
r=$($B -iwad $D2 -headless -input tests/cheat.txt -seed 555 -skill 5 -warp 7 -maxtics 2000 -statdump | awk '{print $4,$6,$NF}' | uniq | tr '\n' ';')
check "idclev" "$r" "Level MAP07 555;Level MAP02 555;Summary MAP02 555;Level MAP01 556;"

rm -rf $T
[ -z "$FAILED" ] && echo "all passed"
