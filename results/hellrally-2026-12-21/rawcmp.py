import sys
def load(p):
    d={}
    for l in open(p):
        if l.startswith('RAW '):
            v=list(map(int,l.split()[1:])); d[(v[0],v[1])]=v[2:]
    return d
a=load(sys.argv[1]); b=load(sys.argv[2])
N=int(sys.argv[3]) if len(sys.argv)>3 else 4000
names='x y z momx momy momz angle floorz prnd'.split()
print('tics', len({k[0] for k in a}), len({k[0] for k in b}))
firstraw={}; firstunit={}
for t in range(N):
    for r in range(8):
        if (t,r) not in a or (t,r) not in b:
            firstraw.setdefault(r,(t,'missing')); firstunit.setdefault(r,(t,'missing')); continue
        A,B=a[(t,r)],b[(t,r)]
        if A[:8]!=B[:8] and r not in firstraw: firstraw[r]=(t,[(n,x,y) for n,x,y in zip(names,A,B) if x!=y])
        if (abs(A[0]-B[0])>65536 or abs(A[1]-B[1])>65536) and r not in firstunit: firstunit[r]=(t,A[0]/65536,A[1]/65536,B[0]/65536,B[1]/65536)
for r in range(8): print(r,'raw',firstraw.get(r)); 
for r in range(8): print(r,'>1u',firstunit.get(r))
pr=[t for t in range(N) if (t,0) in a and (t,0) in b and a[(t,0)][8]!=b[(t,0)][8]]
print('first prnd diff', pr[:1])
