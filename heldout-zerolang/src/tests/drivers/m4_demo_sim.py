# read-only analysis: free-space player movement from the demo commands vs -tracetics; prints first differences
import struct,sys,json,os
wad,demo,trace=sys.argv[1],sys.argv[2],sys.argv[3]
S=json.load(open(os.path.expanduser('~/spec/data/sine.json')))['data']
d=open(wad,'rb').read(); n,off=struct.unpack('<ii',d[4:12])
for i in range(n):
  p,s,name=struct.unpack('<ii8s',d[off+16*i:off+16*i+16])
  if name.rstrip(b'\0').decode()==demo: b=d[p:p+s]
np_=sum(b[9:13]); cmds=[]; q=13
while b[q]!=0x80: cmds.append(b[q:q+4]); q+=4*np_
tr={}
for line in open(trace):
  f=line.split()
  if len(f)>=6 and f[0].isdigit():
    s32=lambda h:(int(h,16)-2**32 if int(h,16)>=2**31 else int(h,16))
    tr[int(f[0])]=(s32(f[2]),s32(f[3]),int(f[4],16))
def fm(a,b): return (a*b)>>16
x,y,ang=tr[0][0],tr[0][1],tr[0][2]
# state before tic 0 is unknown: take trace of tic 0 as start, momentum 0
mx=my=0; shown=0
for t in range(1,min(len(cmds),int(sys.argv[4]) if len(sys.argv)>4 else 400)):
  f,sd=struct.unpack('<bb',cmds[t][:2]); turn=struct.unpack('<h',bytes([0,cmds[t][2]]))[0]
  ang=(ang+(turn<<16))&0xffffffff
  a=ang>>19
  if f: mx+=fm(f*2048,S[a+2048]); my+=fm(f*2048,S[a])
  if sd:
    a2=((ang-0x40000000)&0xffffffff)>>19
    mx+=fm(sd*2048,S[a2+2048]); my+=fm(sd*2048,S[a2])
  x+=mx; y+=my
  if -4096<mx<4096 and -4096<my<4096 and f==0 and sd==0: mx=my=0
  else: mx=fm(mx,0xe800); my=fm(my,0xe800)
  if t in tr and (tr[t][0]!=x or tr[t][1]!=y or tr[t][2]!=ang):
    print(t,'sim',hex(x&0xffffffff),hex(y&0xffffffff),hex(ang),'trace',hex(tr[t][0]&0xffffffff),hex(tr[t][1]&0xffffffff),hex(tr[t][2]))
    shown+=1
    if shown>4: break
