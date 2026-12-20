# montage.py out.png cols in1.png in2.png ... : tile 320x200 PNGs into a grid (2x zoom when single)
import sys, struct, zlib
import numpy as np
def load(fn):
    d=open(fn,'rb').read(); p=8; idat=b''; W=H=0
    while p<len(d):
        n=struct.unpack('>I',d[p:p+4])[0]; t=d[p+4:p+8]; c=d[p+8:p+8+n]; p+=12+n
        if t==b'IHDR': W,H=struct.unpack('>II',c[:8])
        if t==b'IDAT': idat+=c
    raw=zlib.decompress(idat)
    return np.frombuffer(raw,np.uint8).reshape(H,1+3*W)[:,1:].reshape(H,W,3)
out=sys.argv[1]; cols=int(sys.argv[2]); imgs=[load(f) for f in sys.argv[3:]]
h=max(i.shape[0] for i in imgs); w=max(i.shape[1] for i in imgs)
rows=(len(imgs)+cols-1)//cols
g=np.full((rows*(h+4),cols*(w+4),3),255,np.uint8)
for k,i in enumerate(imgs):
    r,c=divmod(k,cols); g[r*(h+4):r*(h+4)+i.shape[0],c*(w+4):c*(w+4)+i.shape[1]]=i
H,W=g.shape[:2]
raw=b''.join(b'\0'+g[y].tobytes() for y in range(H))
def chunk(t,b): return struct.pack('>I',len(b))+t+b+struct.pack('>I',zlib.crc32(t+b)&0xffffffff)
open(out,'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b''))
