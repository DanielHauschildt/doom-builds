import struct, sys, math
def lumps(path):
    d=open(path,'rb').read()
    n,off=struct.unpack('<ii',d[4:12])
    out=[]
    for i in range(n):
        o,s,name=struct.unpack('<ii8s',d[off+16*i:off+16*i+16])
        out.append((name.rstrip(b'\0').decode(),d[o:o+s]))
    return out
L=lumps(sys.argv[1])
for i,(n,_) in enumerate(L):
    if (n.startswith('MAP') or (len(n)==4 and n[0]=='E' and n[2]=='M')):
        things=L[i+1][1]; lines=L[i+2][1]; verts=L[i+4][1]
        V=[struct.unpack('<hh',verts[j:j+4]) for j in range(0,len(verts),4)]
        start=None
        for j in range(0,len(things),10):
            x,y,a,t,f=struct.unpack('<hhhhh',things[j:j+10])
            if t==1: start=(x,y,a)
        best=None
        for j in range(0,len(lines),14):
            v1,v2,fl,sp,tag,s1,s2=struct.unpack('<hhhhhhh',lines[j:j+14])
            if sp in (11,51,52,124,197,198):
                mx=(V[v1][0]+V[v2][0])/2; my=(V[v1][1]+V[v2][1])/2
                dd=math.hypot(mx-start[0],my-start[1])
                if best is None or dd<best[0]: best=(dd,sp,j//14,mx,my)
        print(n,'start',start,'exit',best)
