#!/bin/bash
# Saves a game while a monster is possessed (VARIANT §9), loads it and compares the state.
B=$(pwd)/target/release/doom-rs
I=$HOME/spec/iwads
T=$(mktemp -d)
"$B" -iwad "$I/freedoom2.wad" -warp 1 -skill 2 -savedir "$T" -bot hunt,save@100,wait -maxtics 900 -nodraw -eventlog 2> "$T/run.log" >/dev/null
[ -f "$T/doomsav5.dsg" ] || { echo "FAIL: no saved game"; exit 1; }
"$B" -iwad "$I/freedoom2.wad" -savedir "$T" -loadgame 5 -bot wait -maxtics 1 -nodraw -eventlog 2> "$T/load.log" >/dev/null
a=$(grep "EV save" "$T/run.log" | sed 's/EV save //')
b=$(grep "EV load" "$T/load.log" | sed 's/EV load //')
echo "saved : $a"; echo "loaded: $b"
[ "$a" = "$b" ] && echo "ok: saved and loaded state agree" || { echo "FAIL"; exit 1; }
