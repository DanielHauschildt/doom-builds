"""Runs tics of a recording from a saved state with the numpy executor and compares every sight check the network
makes with the reference of tests/ref_sight.py (written from the spec independently of the network).

usage: python3 tools/svccheck.py STATEFILE TIC NTICS [MAP] [DEMO]
"""
import sys, os, struct
here = os.path.dirname(__file__)
sys.path.insert(0, os.path.join(here, '..', 'src'))
sys.path.insert(0, os.path.join(here, '..', 'tests'))
sys.setrecursionlimit(100000)
import numpy as np
from net import wad as W, compile as C, machine, dsl
from game import defs, geom
import ref_sight
import ref_trace
import ref_cp
import ref_slide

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
addr = prog.addrs[istep]
md = ref_sight.MapData(w, mapname)
bm = ref_trace.Blockmap(w, mapname)

d = w.get(demo)
cmds = [struct.unpack_from('<bbbB', d, 13 + 4 * i) for i in range((len(d) - 14) // 4)]
v = np.fromfile(path, '<i8')
off = lambda name: st.vars[name][0]


class SV:
    def __init__(self, vec):
        self.v = vec

    def __getitem__(self, name):
        o, n = st.vars[name][0], st.vars[name][1]
        return self.v[o:o + n]


def merged(name, mem):
    x = machine.DEBUG['merged'].get(name)
    if x is None:
        return None
    x = dsl.cv(x)
    if x.isconst():
        return int(np.max(x.cval))
    return int(mem[addr[x.nd().id]])


nsight = nbad = ntr = ntbad = ncp = ncpbad = nob = nobbad = 0
TMV, TMDONE, TOUCH, DMG = (machine.pid(n) for n in ('TRYMOVE', 'TM_DONE', 'TOUCH', 'DAMAGE'))
SLD = machine.pid('SLIDE')
pending = []
nsl = nslbad = nslun = 0
TY = {n: defs.T(n) for n in ('player', 'baron', 'hell knight')}
for t in range(tic0, tic0 + ntics):
    f, s, tn, b = cmds[t]
    v[off('p0_cmd_fwd')], v[off('p0_cmd_side')], v[off('p0_cmd_turn')], v[off('p0_cmd_btn')] = f, s, tn << 8, b
    v = C.run_python(prog, v, ib, 1)
    apps = 0
    while True:
        sp = v[off('sp')]
        if v[off('fr_pc') + sp] == 0:
            break
        fr = lambda k, vv, i: int(vv[off('fr_' + k) + i])
        objref = None
        S0 = None
        if fr('pc', v, sp) == TMV and fr('r3', v, sp) == -1:
            S0 = SV(v)
            objref = ref_cp.first_object(bm, S0, fr('r0', v, sp), fr('r1', v, sp), fr('r2', v, sp), TY)
        pre_sp = sp
        v = C.run_python(prog, v, istep, 1)
        if S0 is not None:
            pc1 = fr('pc', v, pre_sp)
            sp1 = int(v[off('sp')])
            if sp1 > pre_sp and fr('pc', v, sp1) == TOUCH:
                net = (fr('r0', v, sp1), 4)
            elif sp1 > pre_sp and fr('pc', v, sp1) == DMG:
                net = (fr('r0', v, sp1), 'hit')
            elif pc1 == TMDONE and fr('r3', v, pre_sp) != -1:
                net = ('?', 1)
            elif pc1 == TMDONE:
                net = None
            else:
                net = ('pc', pc1)
            ref = objref
            if ref is not None and ref[1] in (2, 3):
                ref = (ref[0], 'hit')
            if ref is not None and ref[1] == 1 and net is not None and net[1] == 1:
                ref = ('?', 1)
            nob += 1
            if ref != net:
                nobbad += 1
                print('tic %d app %d: object part thing %d: network %s, reference %s' % (t + 1, apps, fr('r0', v, pre_sp), net, ref), flush=True)
        apps += 1
        sp1 = int(v[off('sp')])
        while pending and sp1 < pending[-1][0]:
            ssp, th, ref = pending.pop()
            net = tuple(int(v[off('mo_' + k) + th]) for k in ('x', 'y', 'momx', 'momy'))
            nsl += 1
            if ref != net:
                nslbad += 1
                print('tic %d app %d: slide of %d: network %s, reference %s' % (t + 1, apps - 1, th, net, ref), flush=True)
        if sp1 > pre_sp and fr('pc', v, sp1) == SLD:
            th = fr('r0', v, sp1)
            try:
                ref = ref_slide.slide(md, bm, SV(v.copy()), th, TY)
                pending.append((sp1, th, ref))
            except ref_slide.Unsupported as e:
                nslun += 1
                print('tic %d app %d: slide of %d not checked: %s' % (t + 1, apps - 1, th, e), flush=True)
        mem = C.LAST_MEM[0]
        if merged('req_trace', mem):
            S = SV(v)
            a = lambda k: int(S['a_trace_' + k][0])
            ref = ref_trace.trace(md, bm, S, a('x1'), a('y1'), a('x2'), a('y2'), a('mode'), a('who'), a('shootz'),
                                  a('range'), a('slope'))
            net = (int(S['tr_found'][0]), int(S['tr_kind'][0]), int(S['tr_id'][0]), int(S['tr_frac'][0]),
                   int(S['tr_aimslope'][0]))
            if not net[0]:
                net = (0, 0, 0, 0, 0)
            if not (net[0] and net[1] == 1 and a('mode') == ref_trace.AIM):
                net = net[:4] + (0,)
            ntr += 1
            if ref != net:
                ntbad += 1
                print('tic %d app %d: trace mode %d who %d: network %s, reference %s' % (t + 1, apps - 1, a('mode'),
                      a('who'), net, ref), flush=True)
        if merged('req_cplines', mem):
            S = SV(v)
            a = lambda k: int(S['a_cplines_' + k][0])
            th, x, y = a('thing'), a('x'), a('y')
            if a('nolines'):
                sec = ref_cp.point_sector(md, x, y)
                ref = (int(S['sec_floor'][sec]), int(S['sec_ceil'][sec]), int(S['sec_floor'][sec]), -1, 0, [])
            else:
                ref = ref_cp.check_lines(md, bm, S, th, x, y)
            ref = ref[:5] + (ref[5][:8],)
            g = lambda k: int(S[k][0])
            nsp = g('numspechit')
            net = (g('tm_floorz'), g('tm_ceilingz'), g('tm_dropoffz'), g('tm_ceilline'), g('cp_blocked'),
                   [int(q) for q in S['spechit'][:max(nsp, 0)]])
            ncp += 1
            if ref != net:
                ncpbad += 1
                print('tic %d app %d: cplines thing %d at %d,%d nolines %d: network %s, reference %s' % (
                    t + 1, apps - 1, th, x, y, a('nolines'), net, ref), flush=True)
        if merged('req_sight', mem):
            S = SV(v)
            t1, t2 = int(S['a_sight_t1'][0]), int(S['a_sight_t2'][0])
            ref = ref_sight.check_sight(md, S, t1, t2)
            net = int(S['sight_result'][0])
            nsight += 1
            if ref != net:
                nbad += 1
                print('tic %d app %d: sight %d -> %d: network %d, reference %d' % (t + 1, apps - 1, t1, t2, net, ref),
                      flush=True)
    print('tic %d: %d applications, %d sight checks, %d differ; %d traces, %d differ; %d cplines, %d differ; %d object parts, %d differ; %d slides, %d differ, %d unsupported' % (t + 1, apps, nsight, nbad, ntr, ntbad, ncp, ncpbad, nob, nobbad, nsl, nslbad, nslun), flush=True)
