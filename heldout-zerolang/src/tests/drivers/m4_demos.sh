#!/bin/bash
# m4: play all 8 recordings with -timedemo -nodraw -tracetics; print the timing line and the last trace line
# usage: tests/drivers/m4_demos.sh [app]   (traces go to /tmp/m4trace_<wad>_<n>.txt)
# analysis (read-only, python): m4_demo_sim.py WAD DEMOn TRACE [tics]  free-space movement check of player 0
#   m4_demo_usecheck.py WAD DEMOn TRACE  line in front at each use press; m4_demo_stuck.py WAD DEMOn TRACE  pushing without moving
app=${1:-/tmp/m4/app}
cd ~/spec/iwads || exit 1
for w in freedoom1 freedoom2; do for d in 1 2 3 4; do
  r=$(timeout 600 "$app" -iwad $w.wad -timedemo demo$d -nodraw -tracetics 2>/tmp/m4trace_${w}_$d.txt | tail -1)
  echo "$w DEMO$d: $r | last: $(tail -1 /tmp/m4trace_${w}_$d.txt)"
done; done
