# Draw a map's lines into a PNG to plan test routes.
# usage: mapimg.py wad MAPNAME out.png [x0 y0 x1 y1]
import struct, sys, zlib
import numpy as np
def lumps(path):
    d=open(path,'rb').read()
    n,off=struct.unpack('<ii',d[4:12])
    return [(struct.unpack('<ii8s',d[off+16*i:off+16*i+16])) for i in range(n)], d
dirs,d=lumps(sys.argv[1])
names=[n.rstrip(b'\0').decode() for _,_,n in dirs]
i=names.index(sys.argv[2])
def L(k): o,s,_=dirs[i+k]; return d[o:o+s]
things,lines,sides,verts,sectors=L(1),L(2),L(3),L(4),L(8)
V=[struct.unpack('<hh',verts[j:j+4]) for j in range(0,len(verts),4)]
S=[struct.unpack('<hh8s8shhh',sectors[j:j+26]) for j in range(0,len(sectors),26)]
SD=[struct.unpack('<hh8s8s8sh',sides[j:j+30]) for j in range(0,len(sides),30)]
xs=[v[0] for v in V]; ys=[v[1] for v in V]
if len(sys.argv)>4: x0,y0,x1,y1=map(int,sys.argv[4:8])
else: x0,y0,x1,y1=min(xs)-32,min(ys)-32,max(xs)+32,max(ys)+32
scale=min(1400/(x1-x0),1400/(y1-y0))
W=int((x1-x0)*scale)+1; H=int((y1-y0)*scale)+1
img=np.zeros((H,W,3),np.uint8)
def P(x,y): return int((x-x0)*scale), int((y1-y)*scale)
def line(a,b,c):
    (ax,ay),(bx,by)=P(*a),P(*b)
    n=max(abs(bx-ax),abs(by-ay),1)
    for t in range(n+1):
        x=ax+(bx-ax)*t//n; y=ay+(by-ay)*t//n
        if 0<=x<W and 0<=y<H: img[y,x]=c
for j in range(0,len(lines),14):
    v1,v2,fl,sp,tag,s1,s2=struct.unpack('<hhhhhhh',lines[j:j+14])
    c=(255,255,255) if s2==-1 else (110,110,110)
    if sp in (11,51,52,124): c=(255,0,0)
    elif sp in (1,26,27,28,31,32,33,34,117,118): c=(255,255,0)
    elif sp: c=(0,160,255)
    line(V[v1],V[v2],c)
# grid every 256
for gx in range((x0//256)*256,x1,256):
    for y in range(0,H,4):
        x,_=P(gx,0)
        if 0<=x<W: img[y,x]=(0,70,0)
for gy in range((y0//256)*256,y1,256):
    _,y=P(0,gy)
    if 0<=y<H: img[y,::4]=(0,70,0)
for j in range(0,len(things),10):
    x,y,a,t,f=struct.unpack('<hhhhh',things[j:j+10])
    px,py=P(x,y)
    c=(0,255,0) if t==1 else (255,0,255)
    r=4 if t==1 else 1
    if r<=px<W-r and r<=py<H-r: img[py-r:py+r+1,px-r:px+r+1]=c
raw=b''.join(b'\0'+img[y].tobytes() for y in range(H))
def chunk(t,b): return struct.pack('>I',len(b))+t+b+struct.pack('>I',zlib.crc32(t+b)&0xffffffff)
png=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b'')
open(sys.argv[3],'wb').write(png)
print('scale',scale,'origin',x0,y1,'size',W,H)
