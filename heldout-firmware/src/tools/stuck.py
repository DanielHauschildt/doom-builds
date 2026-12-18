#!/usr/bin/env python3
# development: find runs where the recorded command pushes but the player doesn't move
import sys
rows=[l.split() for l in open(sys.argv[1], errors='replace') if l.startswith('T ') and len(l.split())>=15]
run=0; start=0; prev=None
for r in rows:
    t=int(r[1]); x=int(r[4]); y=int(r[5]); f=int(r[11]); s=int(r[12]); h=int(r[8])
    if h<=0: break
    moving = prev and abs(x-prev[0])+abs(y-prev[1]) > 65536//2
    if (abs(f)>=25 or abs(s)>=24) and prev and not moving:
        if run==0: start=t
        run+=1
    else:
        if run>=10: print(f'stuck {start}-{t} ({run} tics) at {prev[0]//65536},{prev[1]//65536}')
        run=0
    prev=(x,y)
