# zoom.py in.png out.png factor [x0 y0 x1 y1] : nearest-neighbour zoom of a region (RGB PNG, stored or zlib)
import sys, struct, zlib
import numpy as np
d=open(sys.argv[1],'rb').read()
p=8; idat=b''; W=H=0
while p<len(d):
    n=struct.unpack('>I',d[p:p+4])[0]; t=d[p+4:p+8]; c=d[p+8:p+8+n]; p+=12+n
    if t==b'IHDR': W,H=struct.unpack('>II',c[:8])
    if t==b'IDAT': idat+=c
raw=zlib.decompress(idat)
img=np.zeros((H,W,3),np.uint8)
for y in range(H):
    row=raw[y*(1+3*W)+1:(y+1)*(1+3*W)]
    img[y]=np.frombuffer(row,np.uint8).reshape(W,3)
f=int(sys.argv[3])
if len(sys.argv)>4:
    x0,y0,x1,y1=map(int,sys.argv[4:8]); img=img[y0:y1,x0:x1]
img=img.repeat(f,0).repeat(f,1)
H,W=img.shape[:2]
out=b''.join(b'\0'+img[y].tobytes() for y in range(H))
def chunk(t,b): return struct.pack('>I',len(b))+t+b+struct.pack('>I',zlib.crc32(t+b)&0xffffffff)
open(sys.argv[2],'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(out))+chunk(b'IEND',b''))
