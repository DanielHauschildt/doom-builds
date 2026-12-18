import struct,sys
def lumps(path):
    d=open(path,'rb').read()
    n,off=struct.unpack('<4xii',d[:12])
    out={}
    for i in range(n):
        o,s,name=struct.unpack('<ii8s',d[off+16*i:off+16*i+16])
        out[name.rstrip(b'\0').decode()]=d[o:o+s]
    return out
wad,demo=sys.argv[1],sys.argv[2]
L=lumps(wad)[demo]
hdr=L[:13]; players=[i for i in range(4) if L[9+i]]
print('header',list(hdr),'players',players)
p=13; tic=0; cmds=[]
while p<len(L) and L[p]!=0x80:
    row=[]
    for pl in players:
        f,s,t,b=struct.unpack('<bbBB',L[p:p+4]); p+=4; row.append((f,s,t,b))
    cmds.append(row); tic+=1
print('tics',tic)
if len(sys.argv)>3:
    a,b=map(int,sys.argv[3].split(':'))
    for t in range(a,b): print(t,cmds[t])
