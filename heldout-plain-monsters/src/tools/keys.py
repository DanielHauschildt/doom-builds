# usage: k.py "tic:key[,key..][:hold]" ...   keys by name
import sys
N=dict(tab=9,enter=13,esc=27,ctrl=157,left=172,up=173,right=174,down=175,shift=182,alt=184,pause=255,space=32,bksp=127,minus=45,equals=61,**{f"f{i}":186+i for i in range(1,11)})
o=[]
for a in sys.argv[2:]:
    f=a.split(':'); t=int(f[0]); h=int(f[2]) if len(f)>2 else 2
    for k in f[1].split(','):
        c=N.get(k) or ord(k); o.append((t,c,1)); o.append((t+h,c,0)); t+=h+1 if ',' in f[1] else 0
open(sys.argv[1],'w').write(''.join("%d %d %d\n"%x for x in o))
