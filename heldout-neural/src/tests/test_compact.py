"""compact() against numpy on random data, run through the compiled network executor."""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'src'))
import numpy as np
from net import dsl, compile as C

def test(N, K, seed):
    rng = np.random.default_rng(seed)
    st = C.State()
    st.add('m', N, 0, 1); st.add('a', N, -2**31, 2**31 - 1); st.add('b', N, -5, 100000); st.add('c', N, 0, 1)
    st.add('cnt', 1, 0, N)
    for k in range(4):
        st.add('o%d' % k, K, -2**40, 2**40)
    blk = C.Block(st, 'x')
    dsl.use_graph(blk.g)
    cnt, outs = dsl.compact(blk.get('m'), [blk.get('a'), blk.get('b'), blk.get('c'), blk.get('a') * 2 + 1], K)
    blk.set('cnt', cnt)
    for k, o in enumerate(outs):
        blk.set('o%d' % k, o)
    prog = C.Program(st); bi = prog.add_block(blk); prog.build()
    v = np.zeros(st.size, np.int64)
    def put(n, x): off = st.vars[n][0]; v[off:off + len(x)] = x
    def get(vv, n): off, nn = st.vars[n][0], st.vars[n][1]; return vv[off:off + nn]
    for trial in range(5):
        p = rng.choice([0.01, 0.05, 0.2, 0.5])
        m = (rng.random(N) < p).astype(np.int64)
        a = rng.integers(-2**31, 2**31, N); b = rng.integers(-5, 100001, N); c = rng.integers(0, 2, N)
        put('m', m); put('a', a); put('b', b); put('c', c)
        r = C.run_python(prog, v, bi, 1)
        idx = np.nonzero(m)[0][:K]
        assert get(r, 'cnt')[0] == m.sum()
        for k, ref in enumerate([a, b, c, a * 2 + 1]):
            got = get(r, 'o%d' % k)[:len(idx)]
            assert np.array_equal(got, ref[idx]), (N, k, got[:5], ref[idx][:5])
    print('ok', N, K, prog.stats if hasattr(prog, 'stats') else '')

for N, K in [(7, 4), (64, 48), (300, 48), (3175, 48)]:
    test(N, K, N)
