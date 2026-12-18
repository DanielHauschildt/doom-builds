"""Runs tics of a recording from a saved state with the numpy executor and checks, after every application, that
every value of the network lies within the range the compiler assumed for it. A value outside its range means the
network may compute something else than the rules (e.g. a division with too few quotient bits).

usage: python3 tools/boundcheck.py STATEFILE TIC NTICS [MAP] [DEMO]
  STATEFILE: state after TIC tics (from --checkpoint); runs tics TIC+1 .. TIC+NTICS with the recording's commands.
"""
import sys, os, struct
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'src'))
sys.setrecursionlimit(100000)
import numpy as np
from net import wad as W, compile as C, machine, dsl
from game import defs, geom

path, tic0, ntics = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
mapname = sys.argv[4] if len(sys.argv) > 4 else 'MAP03'
demo = sys.argv[5] if len(sys.argv) > 5 else 'DEMO1'
w = W.Wad(os.path.expanduser('~/spec/iwads/freedoom2.wad'))
m = W.Map(w, mapname)
defs.load_state_tables(w)
geom.M = m
from game import specials
specials.init_tables(w)
from game import tic
st = C.State()
defs.declare_state(st, m)
step = machine.build_step(st, 'step', exclude=tic.SETUP_ONLY)
begin = tic.build_begin(st, 'begin', 'TIC_START')
prog = C.Program(st, reuse=False)
ib = prog.add_block(begin)
istep = prog.add_block(step)
prog.build()

d = w.get(demo)
cmds = [struct.unpack_from('<bbbB', d, 13 + 4 * i) for i in range((len(d) - 14) // 4)]
v = np.fromfile(path, '<i8')
off = lambda name: st.vars[name][0]

nodes = prog.blocks[istep].g.nodes
addr = prog.addrs[istep]
chk = [(nd, addr[nd.id]) for nd in nodes if nd.id in addr and nd.op not in ('const',)]
print('checking %d nodes' % len(chk))
INV = {v_: k for k, v_ in machine.PHASE_ID.items()}
bad_total = 0
for t in range(tic0, tic0 + ntics):
    f, s, tn, b = cmds[t]
    v[off('p0_cmd_fwd')], v[off('p0_cmd_side')], v[off('p0_cmd_turn')], v[off('p0_cmd_btn')] = f, s, tn << 8, b
    v = C.run_python(prog, v, ib, 1)
    apps = 0
    while True:
        sp = v[off('sp')]
        if v[off('fr_pc') + sp] == 0:
            break
        pc = v[off('fr_pc') + sp]
        active_phase = INV.get(int(pc))
        v = C.run_python(prog, v, istep, 1)
        apps += 1
        mem = C.LAST_MEM[0]
        reqs = {}
        for sv in ('trace', 'sight', 'spawn', 'cplines'):
            x = machine.DEBUG['merged'].get('req_' + sv)
            x = dsl.cv(x) if x is not None else None
            if x is None:
                reqs[sv] = 1
            elif x.isconst():
                reqs[sv] = int(np.max(x.cval))
            else:
                reqs[sv] = int(mem[addr[x.nd().id]])
        for nd, a in chk:
            x = mem[a:a + nd.n]
            lo, hi = x.min(), x.max()
            tag = nd.tag or ''
            if tag.startswith('svc_'):
                if not reqs.get(tag[4:].split(':')[0], 1):
                    continue
            elif tag in machine.PHASE_ID and tag != active_phase:
                continue
            if lo < nd.lo or hi > nd.hi:
                bad_total += 1
                print('tic %d app %d: node %d op %s tag %s name %s: values [%d, %d] outside [%d, %d] at %s' %
                      (t + 1, apps - 1, nd.id, nd.op, nd.tag, nd.name, lo, hi, nd.lo, nd.hi,
                       dsl.STACKS.get((id(prog.blocks[istep].g), nd.id), '?')), flush=True)
    print('tic %d: %d applications, err %d' % (t + 1, apps, v[off('err')]), flush=True)
print('values outside their range:', bad_total)
