"""The lattice-path cell walk (walk_ranges) against the step-by-step walk (walk_cells + cell_order)."""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'src'))
sys.setrecursionlimit(100000)
import numpy as np
from net import wad as W, compile as C, dsl
from game import defs, geom
w = W.Wad(os.path.expanduser('~/spec/iwads/freedoom2.wad')); m = W.Map(w, 'MAP03')
defs.load_state_tables(w); geom.M = m
from game import trace
st = C.State()
for n in ('x1', 'y1', 'x2', 'y2'):
    st.add(n, 1, -2**31, 2**31 - 1)
Wd = m.bm_w
for n in ('lo_a', 'hi_a', 'lo_b', 'hi_b'):
    st.add(n, Wd, -2**21, 2**21)
blk = C.Block(st, 'x'); dsl.use_graph(blk.g)
x1, y1, x2, y2 = [blk.get(n) for n in ('x1', 'y1', 'x2', 'y2')]
cols, rows, valid, xt1, yt1, *_ = trace.walk_cells(x1, y1, x2, y2)
_, lo_a, hi_a = trace.cell_order(cols, rows, valid, xt1, yt1)
lo_b, hi_b, *_ = trace.walk_ranges(x1, y1, x2, y2)
for n, v in (('lo_a', lo_a), ('hi_a', hi_a), ('lo_b', lo_b), ('hi_b', hi_b)):
    blk.set(n, v)
prog = C.Program(st); bi = prog.add_block(blk); prog.build()
print(prog.stats)
rng = np.random.default_rng(1)
v = np.zeros(st.size, np.int64)
def put(n, x): v[st.vars[n][0]] = x
def get(r, n): off, nn = st.vars[n][0], st.vars[n][1]; return r[off:off + nn]
ox, oy = m.bm_ox, m.bm_oy
bad = 0
for t in range(3000):
    kind = t % 6
    X1 = int(rng.integers(ox - 2**22, ox + (Wd * 128 + 64) * 2**16)); Y1 = int(rng.integers(oy - 2**22, oy + (m.bm_h * 128 + 64) * 2**16))
    if kind == 0:   # short
        X2, Y2 = X1 + int(rng.integers(-2**23, 2**23)), Y1 + int(rng.integers(-2**23, 2**23))
    elif kind == 1:  # long
        X2, Y2 = X1 + int(rng.integers(-2**28, 2**28)), Y1 + int(rng.integers(-2**28, 2**28))
    elif kind == 2:  # axis aligned
        X2, Y2 = (X1, Y1 + int(rng.integers(-2**26, 2**26))) if rng.random() < .5 else (X1 + int(rng.integers(-2**26, 2**26)), Y1)
    elif kind == 3:  # on cell borders
        X1 = ox + int(rng.integers(0, Wd)) * 2**23; Y1 = oy + int(rng.integers(0, m.bm_h)) * 2**23
        X2, Y2 = X1 + int(rng.integers(-4, 5)) * 2**23, Y1 + int(rng.integers(-4, 5)) * 2**23
    elif kind == 4:  # diagonal exactly
        d = int(rng.integers(-2**26, 2**26)); X2, Y2 = X1 + d, Y1 + d * (1 if rng.random() < .5 else -1)
    else:            # whole units
        X1 &= ~0xffff; Y1 &= ~0xffff; X2 = X1 + int(rng.integers(-3000, 3000)) * 2**16; Y2 = Y1 + int(rng.integers(-3000, 3000)) * 2**16
    wrap = lambda q: (q + 2**31) % 2**32 - 2**31
    for n, q in zip(('x1', 'y1', 'x2', 'y2'), (X1, Y1, X2, Y2)):
        put(n, wrap(q))
    r = C.run_python(prog, v, bi, 1)
    la, ha, lb, hb = get(r, 'lo_a'), get(r, 'hi_a'), get(r, 'lo_b'), get(r, 'hi_b')
    va, vb = la <= ha, lb <= hb
    if not (np.array_equal(va, vb) and np.array_equal(la[va], lb[vb]) and np.array_equal(ha[va], hb[vb])):
        bad += 1
        if bad < 5:
            print('MISMATCH kind', kind, (X1, Y1, X2, Y2), np.nonzero(va != vb)[0], la[va][:6], lb[vb][:6])
print('mismatches', bad, 'of 3000')
