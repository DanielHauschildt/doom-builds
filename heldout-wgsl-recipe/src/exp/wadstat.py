import struct,sys
for fn in sys.argv[1:]:
    d=open(fn,'rb').read()
    n,off=struct.unpack('<ii',d[4:12])
    lumps=[struct.unpack('<ii8s',d[off+16*i:off+16*i+16]) for i in range(n)]
    names=[l[2].rstrip(b'\0').decode() for l in lumps]
    mx={}
    sizes={'THINGS':10,'LINEDEFS':14,'SIDEDEFS':30,'VERTEXES':4,'SEGS':12,'SSECTORS':4,'NODES':28,'SECTORS':26,'REJECT':1,'BLOCKMAP':2}
    for i,nm in enumerate(names):
        if i+10<n and names[i+1]=='THINGS':
            for k in range(1,11):
                ln=names[i+k]; c=lumps[i+k][1]//sizes.get(ln,1)
                mx[ln]=max(mx.get(ln,0),c)
    print(fn,n,'lumps',mx)
    print([x for x in names if x.startswith('DEMO') or x in ('DEHACKED','FREEDOOM','TEXTURE1','TEXTURE2','PNAMES')])
