#!/bin/bash
# usage: go.sh km|r1 FIXLIST out [tics]
IW=/home/daniel.hauschildt/work/doom-spec/iwads/freedoom2.wad; K=/home/daniel.hauschildt/.cache/audit/kart
D=$(dirname $(readlink -f $0)); N=${4:-4000}
if [ $1 = km ]; then KRND=$KRND KDBG=$KDBG KRAW=1 KFIX=$2 timeout 120 $D/../KM/target/release/doom-rs -iwad $IW -playdemo $K/k1.lmp -headless -trace -nosound -maxtics $N > $3 2> $3.err
else KRND=$KRND KDBG=$KDBG KRAW=1 RFIX=$2 timeout 120 $D/../R1/target/release/doom-rs -iwad $IW -playdemo $K/k1.lmp -headless -dumprace 1 -maxtics $N > $3 2> $3.err; fi
