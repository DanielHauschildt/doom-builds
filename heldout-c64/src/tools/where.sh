#!/bin/sh
# tools/where.sh N : after about N*256 ticks of 1/35 s, show where the program is
cd "$(dirname "$0")/.."
A=$(grep ' .irq_probe$' build/doom.lbl | cut -c4-9)
P=$(grep ' .probe_at$' build/doom.lbl | cut -c6-9)
B=$(grep ' .timer_init$' build/doom.lbl | cut -c4-9)
S=$(grep ' .ssp$' build/doom.lbl | cut -c6-9)
printf "break $B\n" > build/where.mon
(sleep 15; printf "del\n> $P $1\nbreak $A\nx\n"; sleep ${2:-60}; printf "r\nm $S %x\nm 0100 01ff\nquit\n" $((0x$S+1))) | timeout 200 tools/dbg.sh build/where.mon 2>&1 | tr -d '\r' | grep -a -A80 'ADDR' > build/where.txt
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
        if v<=a and not n.startswith('.__'): best=(v,n)
    return '%04x %s+%d'%(a,best[1],a-best[0]) if best else hex(a)
t=open('build/where.txt').read()
L=t.splitlines()
print(L[1])
sp=int(L[1].split()[4],16)
mem={}
for m in re.finditer(r'>C:([0-9a-f]{4})((?:\s+[0-9a-f]{2}){1,16})',t):
    a=int(m.group(1),16)
    for i,b in enumerate(m.group(2).split()): mem[a+i]=int(b,16)
print('ssp %02x%02x'%(mem.get(0x1f,0),mem.get(0x1e,0)) if False else '')
pc=mem[0x100+sp+2]|mem[0x100+sp+3]<<8
print('irq at',name(pc))
s=0x100+sp+4
while s<0x1ff:
    r=mem.get(s,0)|mem.get(s+1,0)<<8
    print('  ', name(r-2) if r>0x200 else hex(r))
    s+=2
P
