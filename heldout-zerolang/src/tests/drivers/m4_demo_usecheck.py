# read-only analysis: at each new 'use' press of player 0, which line lies within 64 units ahead (from -tracetics output)
import struct,sys,math
wad,demo,trace=sys.argv[1],sys.argv[2],sys.argv[3]
PL=int(sys.argv[4]) if len(sys.argv)>4 else 0  # player index (trace from m4_alltrace.py)
d=open(wad,'rb').read(); n,off=struct.unpack('<ii',d[4:12])
L=[]
for i in range(n):
  p,s,name=struct.unpack('<ii8s',d[off+16*i:off+16*i+16]); L.append((name.rstrip(b'\0').decode(),p,s))
dm=[l for l in L if l[0]==demo][0]; b=d[dm[1]:dm[1]+dm[2]]
ep,mp=b[2],b[3]; np_=sum(b[9:13])
mapname = 'MAP%02d'%mp if L[[l[0] for l in L].index(demo)] and any(l[0]=='MAP01' for l in L) else 'E%dM%d'%(ep,mp)
idx=[l[0] for l in L].index(mapname)
ld=L[idx+2]; sd=L[idx+3]; vx=L[idx+4]
V=[struct.unpack('<hh',d[vx[1]+4*k:vx[1]+4*k+4]) for k in range(vx[2]//4)]
lines=[struct.unpack('<hhhhhhh',d[ld[1]+14*k:ld[1]+14*k+14]) for k in range(ld[2]//14)]
cmds=[]; q=13
while b[q]!=0x80: cmds.append(b[q+4*PL:q+4*PL+4]); q+=4*np_
tr={}
for line in open(trace):
  f=line.split()
  if len(f)>=6 and f[0].isdigit():
    def s32(h): v=int(h,16); return (v-2**32 if v>=2**31 else v)/65536
    tr[int(f[0])]=(s32(f[2]),s32(f[3]),int(f[4],16)/2**32*2*math.pi,int(f[5]))
prev=0
for t,c in enumerate(cmds):
  use=c[3]&2 and not c[3]&128
  if use and not prev and t-1 in tr:
    x,y,a,h=tr[t-1]
    x2,y2=x+64*math.cos(a),y+64*math.sin(a)
    best=None
    for k,(v1,v2,fl,sp,tag,r,l) in enumerate(lines):
      (ax,ay),(bx,by)=V[v1],V[v2]
      den=(x2-x)*(by-ay)-(y2-y)*(bx-ax)
      if den==0: continue
      ua=((ax-x)*(by-ay)-(ay-y)*(bx-ax))/den; ub=((ax-x)*(y2-y)-(ay-y)*(x2-x))/den
      if 0<=ua<=1 and 0<=ub<=1 and (sp or l==-1) and (best is None or ua<best[0]): best=(ua,k,sp,l!=-1)
    print(t, 'pos %.0f %.0f h%d'%(x,y,h), 'line' if best else 'nothing', best and ('#%d special %d %s dist %.0f'%(best[1],best[2],'2s' if best[3] else '1s',best[0]*64)))
  prev=use
