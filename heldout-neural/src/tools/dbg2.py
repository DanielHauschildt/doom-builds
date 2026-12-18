"""Runs one step application on build/dump.state with the numpy executor; prints the per-phase outputs of a field that differ from base."""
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
st = C.State(); defs.declare_state(st, m)
step = machine.build_step(st)
setup = tic.build_begin(st, 'setup', 'SETUP')
prog = C.Program(st, reuse=False)
istep = prog.add_block(step); iset = prog.add_block(setup)
prog.build()
v = np.fromfile('build/dump.state', '<i8')
addr = prog.addrs[istep]
def val(x):
    x = dsl.cv(x)
    if x.isconst(): return x.cval
    a = addr.get(x.nd().id)
    return None if a is None else C.LAST_MEM[0][a:a + x.nd().n]
field = sys.argv[1]; idx = int(sys.argv[2])
off = st.vars[field][0]
print('before', v[off + idx])
v2 = C.run_python(prog, v, istep, 1)
print('after', v2[off + idx])
D = machine.DEBUG
print('merged', val(D['merged'][field])[idx] if field in D['merged'] else None)
for o in D['outs'].get(field, []):
    r = val(o)
    if r is None: print('  ? node', o.nd().id, getattr(o.nd(), 'tag', None)); continue
    r = np.broadcast_to(r, (st.vars[field][1],))
    if r[idx] != v[off + idx]:
        print('  differs:', getattr(o.nd(), 'tag', None), r[idx])
