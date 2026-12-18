#!/usr/bin/env python3
"""montage.py out.png cols in1.png in2.png ... (all 320x200)"""
import sys, zlib, struct
def load(p):
    d=open(p,'rb').read(); i=8; idat=b''
    while i<len(d):
        n=struct.unpack('>I',d[i:i+4])[0]; t=d[i+4:i+8]
        if t==b'IHDR': w,h=struct.unpack('>II',d[i+8:i+16])
        if t==b'IDAT': idat+=d[i+8:i+8+n]
        i+=12+n
    raw=zlib.decompress(idat)
    return w,h,[raw[y*(w*3+1)+1:(y+1)*(w*3+1)] for y in range(h)]
out=sys.argv[1]; cols=int(sys.argv[2]); imgs=[load(p) for p in sys.argv[3:]]
w,h=imgs[0][0],imgs[0][1]; rowsn=(len(imgs)+cols-1)//cols
blank=b'\0'*(w*3); rows=[]
for r in range(rowsn):
    for y in range(h):
        rows.append(b''.join(imgs[r*cols+c][2][y] if r*cols+c<len(imgs) else blank for c in range(cols)))
raw=b''.join(b'\0'+r for r in rows)
def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d)&0xffffffff)
open(out,'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w*cols,h*rowsn,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b''))
