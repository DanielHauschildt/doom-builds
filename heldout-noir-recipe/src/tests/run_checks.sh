#!/bin/sh
# Plays every built-in recording and the own Noir test recordings without a picture, then writes test pictures.
# usage: tests/run_checks.sh /path/to/iwads
set -e
IW=${1:-$HOME/spec/iwads}
B=./target/release/doom-rs
for w in freedoom1 freedoom2; do
  for d in demo1 demo2 demo3 demo4; do echo "$w $d: $($B -iwad $IW/$w.wad -timedemo $d -nodraw | tail -1)"; done
done
python3 tools/make_testmap.py tests/noirtest.wad
S="20:0:0:0:0,60:25:0:0:0,30:0:0:0:0,60:25:0:0:0,30:0:0:0:0,60:25:0:0:0,30:0:0:0:0,60:25:0:0:1,30:0:0:0:1,80:25:0:0:1,60:0:0:0:1,200:25:0:0:1,100:25:0:0:0,100:0:0:0:0"
python3 tools/make_demo.py tests/noir1.lmp 1 1 "$S"
python3 tools/make_demo.py tests/noir2.lmp 1 1 "$S"
mkdir -p /tmp/noirshots
UMBRA_HEADLESS=1 $B -iwad $IW/freedoom2.wad -file tests/noirtest.wad -timedemo tests/noir2.lmp \
  -shotat 15,70,100,150,230,250,545,600,650 -shotdir /tmp/noirshots
python3 tools/bmp2png.py /tmp/noirshots/sheet.png /tmp/noirshots/shot*.bmp
cargo test --release 2>&1 | grep "test result"
