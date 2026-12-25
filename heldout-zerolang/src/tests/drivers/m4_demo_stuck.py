# read-only analysis: runs of tics where player 0 pushes forward but hardly moves (from -tracetics output)
import struct,sys,math
wad,demo,trace=sys.argv[1],sys.argv[2],sys.argv[3]
PL=int(sys.argv[4]) if len(sys.argv)>4 else 0  # player index (trace from m4_alltrace.py)
d=open(wad,'rb').read(); n,off=struct.unpack('<ii',d[4:12])
for i in range(n):
  p,s,name=struct.unpack('<ii8s',d[off+16*i:off+16*i+16])
  if name.rstrip(b'\0').decode()==demo: b=d[p:p+s]
np_=sum(b[9:13]); cmds=[]; q=13
while b[q]!=0x80: cmds.append(b[q+4*PL:q+4*PL+4]); q+=4*np_
tr={}
for line in open(trace):
  f=line.split()
  if len(f)>=6 and f[0].isdigit():
    s32=lambda h:(int(h,16)-2**32 if int(h,16)>=2**31 else int(h,16))/65536
    tr[int(f[0])]=(s32(f[2]),s32(f[3]),int(f[5]))
run=0
for t in range(1,len(cmds)):
  fm=struct.unpack('b',cmds[t][0:1])[0]
  if t in tr and t-1 in tr and tr[t][2]>0:
    dx=tr[t][0]-tr[t-1][0]; dy=tr[t][1]-tr[t-1][1]
    if abs(fm)>=25 and math.hypot(dx,dy)<0.5: run+=1
    else:
      if run>=4: print('stuck', t-run, '..', t-1, 'pos %.0f %.0f'%tr[t-1][:2])
      run=0
