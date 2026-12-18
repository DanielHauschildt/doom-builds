# earliest tics where a player pushes forward/sideways but doesn't move (possible desync points)
import sys,re,struct,subprocess
wad,demo=sys.argv[1],sys.argv[2]
d=open(wad,'rb').read(); n,off=struct.unpack('<ii',d[4:12])
for i in range(n):
    p,s,nm=struct.unpack('<ii8s',d[off+16*i:off+16*i+16])
    if nm.rstrip(b'\0').decode()==demo.upper(): dm=d[p:p+s]
pl=[i for i in range(4) if dm[9+i]]
body=dm[13:]; np_=len(pl)
cmds=[]; i=0
while i+4*np_<=len(body) and body[i]!=0x80:
    cmds.append([struct.unpack('<bbBB',body[i+4*k:i+4*k+4]) for k in range(np_)]); i+=4*np_
out=subprocess.run(['./src/doom-forth','-iwad',wad,'-timedemo',demo,'-nodraw','-tichash'],capture_output=True,text=True).stderr+subprocess.run(['true'],capture_output=True,text=True).stdout
log=out.split('\n')
pos={k:[] for k in pl}
for l in log:
    m=re.match(r'\s+player (\d) health (-?\d+) .*pos (-?\d+),(-?\d+) state (\d)',l)
    if m: pos[int(m.group(1))].append((int(m.group(3)),int(m.group(4)),int(m.group(2)),int(m.group(5))))
for k,p in enumerate(pl):
    ps=pos[p]; run=0; found=0
    for t in range(1,min(len(ps),len(cmds))):
        fw,sd,_,_=cmds[t][k]
        if (abs(fw)>10 or abs(sd)>10) and ps[t][:2]==ps[t-1][:2] and ps[t][3]==0: run+=1
        else:
            if run>=12: print(demo,'player',p,'stuck',t-run,'..',t,'at',ps[t][:2],'hp',ps[t][2]); found+=1
            run=0
        if found>=3: break
