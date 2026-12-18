import sys, numpy as np
sys.path.insert(0,'src')
from net import dsl, compile as C, wad as W
from game import geom, defs
w=W.Wad('/home/doombuild58/spec/iwads/freedoom2.wad'); m=W.Map(w,'MAP03'); geom.M=m
ATAN=defs.ATAN
def wr(a): return ((a+2**31)%2**32)-2**31
def slopediv(num,den):
    if den<512: return 2048
    ans=((num<<3)&0xffffffff)//(den>>8)
    return ans if ans<=2048 else 2048
def p2a(dx,dy):
    if dx==0 and dy==0: return 0
    x,y=dx,dy
    if x>=0:
        if y>=0:
            return ATAN[slopediv(y,x)] if x>y else (0x40000000-1-ATAN[slopediv(x,y)])
        y=-y
        return (-ATAN[slopediv(y,x)])&0xffffffff if x>y else 0xC0000000+ATAN[slopediv(x,y)]
    x=-x
    if y>=0:
        return 0x80000000-1-ATAN[slopediv(y,x)] if x>y else 0x40000000+ATAN[slopediv(x,y)]
    y=-y
    return 0x80000000+ATAN[slopediv(y,x)] if x>y else 0xC0000000-1-ATAN[slopediv(x,y)]
def fixmul(a,b): return wr((a*b)>>16)
def pos(x,y,nx,ny,ndx,ndy):
    if ndx==0: return int(ndy>0) if x<=nx else int(ndy<0)
    if ndy==0: return int(ndx<0) if y<=ny else int(ndx>0)
    dx=wr(x-nx); dy=wr(y-ny)
    if (ndy^ndx^dx^dy)&0x80000000:
        return 1 if (ndy^dx)&0x80000000 else 0
    left=fixmul(ndy>>16,dx); right=fixmul(dy,ndx>>16)
    return 1 if right>=left else 0
def pis(x,y):
    n=m.nnodes-1
    while True:
        s=pos(x,y,int(m.nd_x[n]),int(m.nd_y[n]),int(m.nd_dx[n]),int(m.nd_dy[n]))
        ch=int(m.nd_child[n,s])
        if ch&0x8000: return ch&0x7fff
        n=ch
rng=np.random.default_rng(0)
K=12
st=C.State(); st.add('x',K); st.add('y',K); st.add('a',K,0,2**32); st.add('ss',K,0,10**6)
blk=C.Block(st,'g'); X=blk.get('x'); Y=blk.get('y')
blk.set('a', geom.point_to_angle_d(X,Y))
sss=[]
for i in range(K):
    oh=geom.point_subsector(X[[i]],Y[[i]])
    sss.append(dsl.matvec(np.zeros(oh.n),np.arange(oh.n),np.arange(oh.n),oh,1))
blk.set('ss', dsl.concat(sss))
P=C.Program(st); P.add_block(blk); P.build(); print(P.stats)
xs=np.concatenate([rng.integers(-3000,3000,K-4)*65536+rng.integers(0,65536,K-4),[0,5,0,-7]])
ys=np.concatenate([rng.integers(-3000,3000,K-4)*65536,[0,0,9,-7]])
sv=np.zeros(st.size,np.int64); sv[:K]=xs; sv[K:2*K]=ys
out=C.run_python(P,sv,0)
print('angle', all(out[2*K+i]==p2a(int(xs[i]),int(ys[i])) for i in range(K)))
print('ss', [ (int(out[3*K+i]), pis(int(xs[i]),int(ys[i]))) for i in range(K)])
for i in range(K):
    print(xs[i],ys[i],int(out[2*K+i]),p2a(int(xs[i]),int(ys[i])))
