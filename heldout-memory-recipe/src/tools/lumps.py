import struct,sys
f=open(sys.argv[1],'rb').read()
ident,n,off=struct.unpack('<4sii',f[:12])
print(ident,n)
L=[]
for i in range(n):
    p,s,name=struct.unpack('<ii8s',f[off+16*i:off+16*i+16])
    L.append((name.rstrip(b'\0').decode(),p,s))
mode=sys.argv[2]
if mode=='list':
    for nm,p,s in L:
        if not nm.startswith(('E','M','D','S','W','F')) or nm.startswith(('DEMO','DEH','MAP','E1M1')): print(nm,s)
elif mode=='dump':
    for nm,p,s in L:
        if nm==sys.argv[3]: sys.stdout.buffer.write(f[p:p+s])
elif mode=='names':
    print(' '.join(nm for nm,p,s in L))
