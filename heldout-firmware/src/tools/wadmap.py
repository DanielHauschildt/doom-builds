#!/usr/bin/env python3
# development: inspect map lines: tools/wadmap.py wad MAP line...
import struct, sys
d=open(sys.argv[1],'rb').read()
n,o=struct.unpack('<ii',d[4:12]); dirs=[struct.unpack('<ii8s',d[o+16*i:o+16*i+16]) for i in range(n)]
names=[x[2].rstrip(b'\0').decode(errors='replace') for x in dirs]
mi=names.index(sys.argv[2])
def lump(k): p,s,_=dirs[mi+k]; return d[p:p+s]
L=lump(2); V=lump(4); S=lump(3); SE=lump(8); T=lump(1)
verts=[struct.unpack('<hh',V[i:i+4]) for i in range(0,len(V),4)]
lines=[struct.unpack('<hhhhhhh',L[i:i+14]) for i in range(0,len(L),14)]
sides=[struct.unpack('<hh8s8s8sh',S[i:i+30]) for i in range(0,len(S),30)]
secs=[struct.unpack('<hh8s8shhh',SE[i:i+26]) for i in range(0,len(SE),26)]
things=[struct.unpack('<hhhhh',T[i:i+10]) for i in range(0,len(T),10)]
if __name__=='__main__':
  for li in map(int,sys.argv[3:]):
    v1,v2,fl,sp,tag,s1,s2=lines[li]
    fs=sides[s1][5]; bs=sides[s2][5] if s2>=0 else None
    print(li, verts[v1], verts[v2], 'flags',fl,'special',sp,'tag',tag,'front',fs,secs[fs][:2],secs[fs][4:],'back',bs, (secs[bs][:2],secs[bs][4:]) if bs is not None else '')
