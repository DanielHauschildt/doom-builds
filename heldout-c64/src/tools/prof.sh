#!/bin/sh
# tools/prof.sh : profile from the first draw_frame to the next dbg_hook (one picture)
cd "$(dirname "$0")/.."
D=$(grep ' .draw_frame$' build/doom.lbl | cut -c6-9)
H=$(grep ' .dbg_hook$' build/doom.lbl | cut -c6-9)
printf "break $D\n" > build/prof.mon
(sleep ${1:-20}; printf "del\nbreak $H\nprof on\nx\n"; sleep ${2:-25}; printf "prof off\nprof flat 30\nquit\n") | timeout 120 tools/dbg.sh build/prof.mon 2>&1 | tr -d '\r' | grep -a -A40 'Total' > build/prof.txt
pkill x64sc
python3 - <<'P'
import re
lab=[]
for l in open('build/doom.lbl'):
    p=l.split(); lab.append((int(p[1],16),p[2]))
lab.sort()
def name(a):
    best=None
    for v,n in lab:
        if v<=a and not n.startswith('.__') and not n.startswith('.@'): best=(v,n)
    return '%s+%d'%(best[1],a-best[0]) if best else hex(a)
for l in open('build/prof.txt'):
    m=re.match(r'\s*(\d+)\s+([\d.]+%)\s+(\d+)\s+([\d.]+%)\s+([0-9a-f]{4})',l)
    if m: print('%10s %7s %10s %7s %s'%(m.group(1),m.group(2),m.group(3),m.group(4),name(int(m.group(5),16))))
P
