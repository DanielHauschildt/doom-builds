import struct,sys
wad=open(sys.argv[1],'rb').read()
n,off=struct.unpack('<ii',wad[4:12]); L=[struct.unpack('<ii8s',wad[off+16*i:off+16*i+16]) for i in range(n)]
i=[k for k,l in enumerate(L) if l[2].rstrip(b'\0')==sys.argv[2].encode()][0]
def lump(k): p,s,_=L[i+k]; return wad[p:p+s]
secs=[struct.unpack('<hh8s8shhh',lump(8)[j:j+26]) for j in range(0,len(lump(8)),26)]
lines=[struct.unpack('<7h',lump(2)[j:j+14]) for j in range(0,len(lump(2)),14)]
sides=[struct.unpack('<hh8s8s8sh',lump(3)[j:j+30]) for j in range(0,len(lump(3)),30)]
verts=[struct.unpack('<2h',lump(4)[j:j+4]) for j in range(0,len(lump(4)),4)]
things=[struct.unpack('<5h',lump(1)[j:j+10]) for j in range(0,len(lump(1)),10)]
bb={}
for l in lines:
  for s in (l[5],l[6]):
    if s<0: continue
    sec=sides[s][5]
    for v in (l[0],l[1]):
      x,y=verts[v]; b=bb.setdefault(sec,[x,y,x,y]); b[0]=min(b[0],x);b[1]=min(b[1],y);b[2]=max(b[2],x);b[3]=max(b[3],y)
st=[t for t in things if t[3]==1][0]
print('start',st)
for k,s in enumerate(secs):
  if k in bb and s[4]<=int(sys.argv[3]) and (bb[k][2]-bb[k][0])*(bb[k][3]-bb[k][1])>64*64: print(k,'light',s[4],'floor',s[0],'ceil',s[1],'bbox',bb[k])
