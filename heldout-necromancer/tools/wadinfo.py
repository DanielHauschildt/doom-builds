import sys,struct
d=open(sys.argv[1],'rb').read()
_,n,o=struct.unpack('<4sii',d[:12])
L=[]
for i in range(n):
    p,s,nm=struct.unpack('<ii8s',d[o+16*i:o+16*i+16]); L.append((nm.split(b'\0')[0].decode('latin1'),p,s))
D={a:(p,s) for a,p,s in L}
if len(sys.argv)>2:
    p,s=D[sys.argv[2]]; sys.stdout.buffer.write(d[p:p+s]); sys.exit()
for i in range(1,5):
    p,s=D['DEMO%d'%i]; b=d[p:p+s]; print(i,s,list(b[:13]),(s-14)/4,b[-1], b.index(0x80,13) if 0x80 in b[13:] else None)
print(n,D.get('DEHACKED'),[x[0] for x in L if x[0].startswith('E1M1') or 'GENMIDI' in x[0]])
