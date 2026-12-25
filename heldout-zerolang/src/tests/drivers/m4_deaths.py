# read-only: for each death of player P in a trace, how long the recorded inputs keep moving (in-sync deaths: the human stops within ~20 tics). usage: m4_deaths.py WAD DEMOn TRACE P
import struct,sys
wad,demo,tr,P=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4])
d=open(wad,'rb').read(); n,off=struct.unpack('<ii',d[4:12])
for i in range(n):
  p,s,nm=struct.unpack('<ii8s',d[off+16*i:off+16*i+16])
  if nm.rstrip(b'\0').decode()==demo: b=d[p:p+s]
np_=sum(b[9:13]); q=13; cm=[]
while b[q]!=0x80: cm.append(b[q+4*P:q+4*P+4]); q+=4*np_
H={}
for l in open(tr):
  f=l.split()
  if len(f)>=6 and f[0].isdigit(): H[int(f[0])]=int(f[5])
prev=1
for t in sorted(H):
  h=H[t]
  if h<=0 and prev>0:
    k=t+1; mv=0; last=t
    while k in H and H[k]<=0:
      c=cm[k] if k<len(cm) else b'\0'*4
      if c[0] or c[1]: mv+=1; last=k
      k+=1
    print(demo,'p%d'%P,'dies',t,'moving tics after',mv,'last move',last,'dead until',k)
  prev=h
