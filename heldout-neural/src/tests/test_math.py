import sys, numpy as np
sys.path.insert(0, 'src')
from net import dsl, compile as C
rng = np.random.default_rng(1)
N = 2000
def ref_fixmul(a,b):
    r = (a*b) >> 16
    return ((r + 2**31) % 2**32) - 2**31
def ref_fixdiv(a,b):
    if (abs(a)>>14) >= abs(b):
        return -2**31 if (a<0)^(b<0) else 2**31-1
    q = abs(a)*65536 // abs(b)
    if (a<0)^(b<0): q = -q
    return ((q + 2**31) % 2**32) - 2**31
st = C.State()
st.add('a', N); st.add('b', N); st.add('m', N); st.add('d', N); st.add('t', N)
blk = C.Block(st, 'test')
a = blk.get('a'); b = blk.get('b')
blk.set('m', dsl.fixmul(a, b))
blk.set('d', dsl.fixdiv(a, b))
blk.set('t', dsl.tdiv(a, dsl.sel(dsl.eq(b,0),1,b), 32))
P = C.Program(st); P.add_block(blk); P.build()
A = np.concatenate([rng.integers(-2**31, 2**31, N//2), rng.integers(-2**20, 2**20, N//2)])
B = np.concatenate([rng.integers(-2**31, 2**31, N//4), rng.integers(-2**18, 2**18, N//4), rng.integers(-300, 300, N//2)])
B[:10] = 0
sv = np.zeros(st.size, np.int64); sv[0:N] = A; sv[N:2*N] = B
out = C.run_python(P, sv, 0)
m = out[2*N:3*N]; d = out[3*N:4*N]; t = out[4*N:5*N]
em = np.array([ref_fixmul(int(x),int(y)) for x,y in zip(A,B)])
ed = np.array([ref_fixdiv(int(x),int(y)) for x,y in zip(A,B)])
et = np.array([int(abs(int(x))//abs(int(y if y!=0 else 1)))*(1 if (x<0)==((y if y!=0 else 1)<0) else -1) for x,y in zip(A,B)])
print('fixmul ok', np.all(m==em), 'fixdiv ok', np.all(d==ed), 'tdiv ok', np.all(t==et))
bad = np.nonzero(d!=ed)[0][:5]
for i in bad: print(A[i],B[i],d[i],ed[i])
print(P.stats)
P.write('/tmp/t.nnet', [(0,1)])
sv.tofile('/tmp/t.state')
np.concatenate([m,d,t]).tofile('/tmp/t.expect')
