# read-only: lines near (x,y) within r in a map. usage: geo.py WAD MAP x y r
import struct,sys
wad,mp,x,y,r=sys.argv[1],sys.argv[2],float(sys.argv[3]),float(sys.argv[4]),float(sys.argv[5])
d=open(wad,'rb').read(); n,off=struct.unpack('<ii',d[4:12])
dirs=[struct.unpack('<ii8s',d[off+16*i:off+16*i+16]) for i in range(n)]
idx=[i for i,e in enumerate(dirs) if e[2].rstrip(b'\0').decode()==mp][0]
L={}
for e in dirs[idx+1:idx+11]: L[e[2].rstrip(b'\0').decode()]=d[e[0]:e[0]+e[1]]
V=[struct.unpack('<hh',L['VERTEXES'][i:i+4]) for i in range(0,len(L['VERTEXES']),4)]
S=[struct.unpack('<hh8s8s8sh',L['SIDEDEFS'][i:i+30]) for i in range(0,len(L['SIDEDEFS']),30)]
SE=[struct.unpack('<hh8s8shhh',L['SECTORS'][i:i+26]) for i in range(0,len(L['SECTORS']),26)]
for i in range(0,len(L['LINEDEFS']),14):
  v1,v2,fl,sp,tag,s1,s2=struct.unpack('<hhhhhhh',L['LINEDEFS'][i:i+14])
  (x1,y1),(x2,y2)=V[v1],V[v2]
  if min(x1,x2)-r<=x<=max(x1,x2)+r and min(y1,y2)-r<=y<=max(y1,y2)+r:
    def sec(s): 
      if s<0: return None
      q=SE[S[s][5]]; return (S[s][5],q[0],q[1],q[4],q[5])
    print('line',i//14,(x1,y1),(x2,y2),'fl',fl,'sp',sp,'tag',tag,'front',sec(s1),'back',sec(s2) if s2!=-1 else None)
T=L['THINGS']
for i in range(0,len(T),10):
  tx,ty,a,ty_,fl=struct.unpack('<hhhhh',T[i:i+10])
  if abs(tx-x)<=r+64 and abs(ty-y)<=r+64: print('thing',i//10,tx,ty,'ang',a,'type',ty_,'fl',fl)
