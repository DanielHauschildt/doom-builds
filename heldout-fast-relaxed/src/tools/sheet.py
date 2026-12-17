import zlib,struct,sys
# args: out.png cols raw...
out=sys.argv[1]; cols=int(sys.argv[2]); files=sys.argv[3:]
def load(p):
    d=open(p,'rb').read(); pal=d[64000:]
    return [pal[i*3:i*3+3] for i in d[:64000]]
imgs=[load(f) for f in files]
rows=(len(imgs)+cols-1)//cols
w=320*cols; h=200*rows
blank=[b'\0\0\0']*64000
raw=b''
for r in range(rows):
    for y in range(200):
        row=b'\0'
        for c in range(cols):
            k=r*cols+c
            im=imgs[k] if k<len(imgs) else blank
            row+=b''.join(im[y*320:(y+1)*320])
        raw+=row
def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d)&0xffffffff)
open(out,'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b''))
