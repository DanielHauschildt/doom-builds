#!/bin/sh
# Build: pack the REU image and assemble the game.  usage: ./build.sh [extra ca65 defines]
set -e
cd "$(dirname "$0")"
SPEC=${SPEC:-$HOME/spec}
WAD=${WAD:-$SPEC/iwads/freedoom2.wad}
mkdir -p build
python3 tools/pack.py "$SPEC" "$WAD" build > build/pack.log
ca65 -g -I src -I build $* -o build/main.o src/main.s -l build/main.lst
ld65 -C src/c64.cfg -o build/doom.prg -m build/doom.map -Ln build/doom.lbl build/main.o
python3 - <<'EOF'
f=open('build/doom.reu','r+b')
for n in (1,2,3,4,5,6):
    try: d=open({5:'build/hicode.bin',6:'build/ovl5.bin'}.get(n,'build/ovl%d.bin'%n),'rb').read()
    except FileNotFoundError: continue
    assert len(d)<=0x1000
    f.seek({6:0x6000}.get(n,n*0x1000)); f.write(d)
EOF
ls -l build/doom.prg | awk '{print "doom.prg", $5, "bytes"}'
