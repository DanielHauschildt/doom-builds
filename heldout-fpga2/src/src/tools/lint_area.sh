#!/bin/sh
# lint_area.sh <area> -- Verilator lint of the engine with only <area>'s files (others blanked).
# areas: world sectors actors flow boot.   Usage from src/:  sh tools/lint_area.sh world
A=$1; D=/tmp/lint_$A; rm -rf $D; mkdir -p $D; cp rtl/*.v rtl/*.vh gen/defs.vh $D/
for x in world sectors actors flow boot2; do
  if [ "$x" != "$A" ]; then
    [ -f $D/e_$x.vh ] && echo "" > $D/e_$x.vh
    [ -f $D/e_${x}_states.vh ] && echo "" > $D/e_${x}_states.vh
  fi
done
cd $D && verilator --lint-only -Wall -Wno-WIDTH -Wno-CASEINCOMPLETE -Wno-UNUSEDSIGNAL -Wno-UNUSEDPARAM \
  -Wno-BLKSEQ -Wno-DECLFILENAME -Wno-UNDRIVEN -Wno-VARHIDDEN -Wno-PINCONNECTEMPTY -Wno-SYNCASYNCNET \
  -Wno-MULTIDRIVEN -Wno-UNUSEDGENVAR --top-module hellcore -I. *.v 2>&1 | grep -v "^ " | head -60
