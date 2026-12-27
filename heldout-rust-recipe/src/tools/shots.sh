#!/bin/sh
# usage: tools/shots.sh BIN OUTFILE
# Checksums of the picture of every 29th tic of all 8 IWAD recordings (-timedemo, every picture drawn) in three view
# settings (default, full screen, size 5 with low detail). Two runs give identical files iff all pictures are identical.
BIN=$1; OUT=$2; : > $OUT
CFG=$(dirname "$0")/shots-cfg
mkdir -p $CFG; printf 'screenblocks 9\n' > $CFG/def.cfg; printf 'screenblocks 11\n' > $CFG/full.cfg; printf 'screenblocks 5\ndetaillevel 1\n' > $CFG/low.cfg
SH=$(seq 1 29 7200 | tr '\n' ',')
for cfg in def full low; do
 for w in freedoom1 freedoom2; do for d in demo1 demo2 demo3 demo4; do
  dir=$(mktemp -d)
  DOOMRS_SHOTS=$SH DOOMRS_SHOTDIR=$dir $BIN -iwad ~/spec/iwads/$w.wad -config $CFG/$cfg.cfg -timedemo $d > $dir/log 2>&1
  tail -1 $dir/log | sed "s/in [0-9]* realtics//; s/^/$cfg $w $d: /" >> $OUT
  (cd $dir && md5sum shot*.png | sed "s/^/$cfg $w $d /") >> $OUT
  rm -rf $dir
 done; done
done
