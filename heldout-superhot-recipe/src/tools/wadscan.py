import struct,sys
def lumps(path):
    d=open(path,'rb').read()
    n,ofs=struct.unpack('<ii',d[4:12])
    out=[]
    for i in range(n):
        o,s,name=struct.unpack('<ii8s',d[ofs+16*i:ofs+16*i+16])
        out.append((name.rstrip(b'\0').decode('latin1'),d[o:o+s]))
    return out
if __name__=='__main__':
    L=lumps(sys.argv[1])
    for i,(n,data) in enumerate(L):
        if n.startswith('MAP') or (len(n)==4 and n[0]=='E' and n[2]=='M'):
            th=L[i+1][1]
            cnt={}
            specials={}
            for k in range(0,len(th),10):
                x,y,a,t,o=struct.unpack('<hhhhh',th[k:k+10])
                cnt[t]=cnt.get(t,0)+1
            ld=L[i+2][1]
            for k in range(0,len(ld),14):
                v1,v2,fl,sp,tag,s1,s2=struct.unpack('<hhhhhhh',ld[k:k+14])
                specials[sp]=specials.get(sp,0)+1
            sec=L[i+8][1]
            ss={}
            for k in range(0,len(sec),26):
                spc=struct.unpack('<h',sec[k+22:k+24])[0]
                ss[spc]=ss.get(spc,0)+1
            print(n,'p1starts',cnt.get(1,0),'scroll48',specials.get(48,0),'secspecials',{k:v for k,v in ss.items() if k})
