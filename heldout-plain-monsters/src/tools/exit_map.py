import struct,sys,math
# mk.py iwad srcmap dstmap out
iw,src,dst,out=sys.argv[1:]
d=open(iw,'rb').read(); n,o=struct.unpack('<ii',d[4:12])
L=[(lambda t:(t[2].rstrip(b'\0').decode(),d[t[0]:t[0]+t[1]]))(struct.unpack('<ii8s',d[o+16*i:o+16*i+16])) for i in range(n)]
i=[k for k,(a,b) in enumerate(L) if a==src][0]; M=[list(x) for x in L[i:i+11]]
m={a:b for a,b in M}; v=[struct.unpack('<hh',m['VERTEXES'][4*k:4*k+4]) for k in range(len(m['VERTEXES'])//4)]
done=0
for k in range(len(m['LINEDEFS'])//14):
    a,b,f,s,t,r,l=struct.unpack('<7h',m['LINEDEFS'][14*k:14*k+14])
    if s==11:
        (x1,y1),(x2,y2)=v[a],v[b]; dx,dy=x2-x1,y2-y1; h=math.hypot(dx,dy)
        nx,ny=dy/h,-dx/h; px,py=(x1+x2)/2+nx*36,(y1+y2)/2+ny*36
        ang=round(math.degrees(math.atan2(-ny,-nx)))%360; print('exit line',k,px,py,ang); done=1; break
assert done
T=bytearray(m['THINGS'])
for k in range(len(T)//10):
    if struct.unpack('<h',T[10*k+6:10*k+8])[0]==1: T[10*k:10*k+6]=struct.pack('<hhh',int(px),int(py),ang)
M[0][0]=dst
for e in M:
    if e[0]=='THINGS': e[1]=bytes(T)
body=b'';dirs=b''
for a,b in M: dirs+=struct.pack('<ii8s',12+len(body),len(b),a.encode()); body+=b
open(out,'wb').write(b'PWAD'+struct.pack('<ii',len(M),12+len(body))+body+dirs)
