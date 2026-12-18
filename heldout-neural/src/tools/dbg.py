"""Builds the network in-process and runs it with the numpy reference executor, printing control values."""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'src'))
sys.setrecursionlimit(100000)
import numpy as np
from net import wad as W, compile as C, machine, dsl
from game import defs, geom
w = W.Wad(os.path.expanduser('~/spec/iwads/freedoom2.wad')); m = W.Map(w, 'MAP03')
defs.load_state_tables(w); geom.M = m
from game import specials; specials.init_tables(w)
from game import tic
import build
st = C.State(); defs.declare_state(st, m)
step = machine.build_step(st)
setup = tic.build_begin(st, 'setup', 'SETUP')
prog = C.Program(st, reuse=False)
istep = prog.add_block(step); iset = prog.add_block(setup)
prog.build()
v = build.initial_state(st, m, w, 2, 3)
addr = prog.addrs[istep]
names = {k: n for n, k in machine.PHASE_ID.items()}
def val(x):
    x = dsl.cv(x)
    if x.isconst(): return x.cval
    nd = x.nd()
    a = addr.get(nd.id)
    if a is None: return None
    return C.LAST_MEM[0][a:a + nd.n]
def g(name, i=None):
    off, n, lo, hi = st.vars[name]
    return v[off:off + n] if i is None else v[off + i]
v = C.run_python(prog, v, iset, 1)
for app in range(int(sys.argv[1]) if len(sys.argv) > 1 else 4):
    sp = g('sp', 0); pc = g('fr_pc', sp)
    v = C.run_python(prog, v, istep, 1)
    D = machine.DEBUG
    print('app', app, 'sp', sp, 'pc', pc, names.get(int(pc)), '-> callop', val(D['callop']), 'retop', val(D['retop']),
          'nextpc', val(D['nextpc']), 'callee', val(D['callee']))
    rp = [(i, val(x)) for i, x in enumerate(D['retop_parts'])]
    print('   retop parts nonzero:', [(machine.PHASES[i][0], r) for i, r in rp if r is not None and np.any(r != 0)][:10])
