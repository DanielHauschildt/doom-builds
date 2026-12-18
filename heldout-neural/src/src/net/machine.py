"""Phase machine: the game logic is a set of phases. One application of the STEP block runs the phase that the
top frame's pc names (all phases are computed, each masked by pc == its number), then the shared services
(heavy dense computations) whose request flag is set. Frames form a call stack with registers.
Everything here is traced into network layers; nothing runs at game time except the layers."""
from contextlib import contextmanager
import numpy as np
from . import dsl
from .dsl import V, cv, sel, onehot, gather, scatter, bcast, b_and, b_not, eq, ge, mul
from .compile import Block

D = 24     # frames
R = 12     # registers per frame
NRV = 4    # return values
RB = 1 << 60  # register bound

PHASES = []          # (name, fn)
DEBUG = {}
PHASE_ID = {}
SERVICES = []        # (name, fn)


def phase(name):
    def deco(fn):
        assert name not in PHASE_ID, name
        PHASE_ID[name] = len(PHASES) + 1
        PHASES.append((name, fn))
        return fn
    return deco


def service(name):
    def deco(fn):
        SERVICES.append((name, fn))
        return fn
    return deco


def pid(name):
    return PHASE_ID[name]


class Ctx:
    def __init__(self, blk):
        self.blk = blk
        self.base = {}
        self.cur = {}
        self.p = V.const(1)
        self._oh = {}
        self._gcache = {}
        self._rcache = {}

    # ---------------- state
    def g(self, name):
        v = self.cur.get(name)
        if v is None:
            v = self.base.get(name)
            if v is None:
                v = self.blk.get(name)
                self.base[name] = v
        return v

    def s(self, name, v):
        old = self.g(name)
        v = cv(v)
        if v.n != old.n:
            v = bcast(v, old.n)
        if self.p.isconst() and self.p.cval[0] == 1:
            self.cur[name] = v
        elif self.p.isconst() and self.p.cval[0] == 0:
            pass
        else:
            self.cur[name] = sel(self.p, v, old)

    def oh(self, idx, n):
        idx = cv(idx)
        if idx.isconst():
            k = int(idx.cval[0])
            a = np.zeros(n, np.int64)
            if 0 <= k < n:
                a[k] = 1
            return V.const(a)
        key = (idx.nd().id, n)
        r = self._oh.get(key)
        if r is None:
            r = onehot(idx, n)
            self._oh[key] = r
        return r

    def ag(self, name, idx):
        """array element read (index out of range -> 0)"""
        arr = self.g(name)
        o = self.oh(idx, arr.n)
        key = (id(arr), id(o))
        r = self._gcache.get(key)
        if r is None:
            if o.isconst():
                k = int(np.argmax(o.cval)) if o.cval.any() else -1
                r = arr[[k]] if k >= 0 else V.const(0)
            else:
                r = gather(arr, o)
            self._gcache[key] = (r, arr)
            return r
        return r[0]

    def aset(self, name, idx, v):
        arr = self.g(name)
        o = self.oh(idx, arr.n)
        if self.p.isconst() and self.p.cval[0] == 0:
            return
        pred = None if (self.p.isconst() and self.p.cval[0] == 1) else self.p
        self.cur[name] = scatter(arr, o, v, pred)

    def vset(self, name, mask, v):
        """vectorized: arr[i] = v[i] where mask[i] (and predicate)"""
        arr = self.g(name)
        m = cv(mask)
        if not (self.p.isconst() and self.p.cval[0] == 1):
            m = dsl.mul(m, bcast(self.p, arr.n)) if not m.isconst() else bcast(self.p, arr.n) * m
        self.cur[name] = sel(m, v, arr)

    @contextmanager
    def when(self, c):
        saved = self.p
        c = cv(c)
        if c.lo < 0 or c.hi > 1:
            raise ValueError('condition with bounds [%d, %d] (must be a 0/1 value)' % (c.lo, c.hi))
        self.p = b_and(saved, c)
        try:
            yield
        finally:
            self.p = saved

    # ---------------- registers & control
    def r(self, i):
        """register i as a 32-bit game value"""
        v = self.regs[i]
        key = (i, id(v))
        hit = self._rcache.get(key)
        if hit is None or hit[0] is not v:
            hit = (v, dsl.fresh(v, dsl.I32MIN, dsl.I32MAX))
            self._rcache[key] = hit
        return hit[1]

    def ru(self, i):
        """register i as an unsigned 32-bit value (angles)"""
        v = self.regs[i]
        key = ('u', i, id(v))
        hit = self._rcache.get(key)
        if hit is None or hit[0] is not v:
            hit = (v, dsl.fresh(v, 0, (1 << 32) - 1, force=True))
            self._rcache[key] = hit
        return hit[1]

    def rb(self, i):
        """register i holding a flag (0 or 1)"""
        v = self.regs[i]
        key = ('b', i, id(v))
        hit = self._rcache.get(key)
        if hit is None or hit[0] is not v:
            # a real comparison: in an inactive phase the register holds another phase's value
            hit = (v, ge(v, 1))
            self._rcache[key] = hit
        return hit[1]

    def rk(self, i):
        """register i unbounded (order keys)"""
        return self.regs[i]

    def setr(self, i, v):
        v = cv(v)
        if self.p.isconst() and self.p.cval[0] == 1:
            self.regs[i] = v
        else:
            self.regs[i] = sel(self.p, v, self.regs[i])

    def _setctl(self, attr, v):
        old = getattr(self, attr)
        v = cv(v)
        if self.p.isconst() and self.p.cval[0] == 1:
            setattr(self, attr, v)
        else:
            setattr(self, attr, sel(self.p, v, old))

    def goto(self, name):
        self._setctl('nextpc', pid(name) if isinstance(name, str) else name)

    def _count(self):
        """count calls and returns of the running phase (more than one in an application is an error)"""
        self.nctl = self.nctl + self.p

    def call(self, entry, args, retphase):
        self._count()
        self._setctl('nextpc', pid(retphase) if isinstance(retphase, str) else retphase)
        self._setctl('callop', 1)
        self._setctl('callee', pid(entry))
        for i in range(R):
            self.cargs[i] = sel(self.p, args[i] if i < len(args) else 0, self.cargs[i]) \
                if not (self.p.isconst() and self.p.cval[0] == 1) else cv(args[i] if i < len(args) else 0)

    def tailcall(self, entry, args):
        """call entry and return its result to our caller: continue in entry in this frame, with the registers
        set as a call would set them (the arguments, then zeros). Saves the application of a phase that only returns."""
        for i in range(R):
            self.setr(i, args[i] if i < len(args) else 0)
        self.goto(entry)

    def ret(self, *vals):
        self._count()
        self._setctl('retop', 1)
        for i, v in enumerate(vals):
            self.s('rv%d' % i, v)

    def rv(self, i):
        """return value i as a 32-bit game value"""
        v = self.g('rv%d' % i)
        key = ('rv', i, id(v))
        hit = self._rcache.get(key)
        if hit is None or hit[0] is not v:
            hit = (v, dsl.fresh(v, dsl.I32MIN, dsl.I32MAX))
            self._rcache[key] = hit
        return hit[1]

    def rvb(self, i):
        """return value i holding a flag"""
        v = self.g('rv%d' % i)
        key = ('rvb', i, id(v))
        hit = self._rcache.get(key)
        if hit is None or hit[0] is not v:
            hit = (v, dsl.ge(v, 1))
            self._rcache[key] = hit
        return hit[1]

    def request(self, svc, **args):
        self.s('req_' + svc, 1)
        for k, v in args.items():
            self.s('a_%s_%s' % (svc, k), v)


def declare_machine_state(st):
    st.add('sp', 1, 0, D - 1)
    st.add('fr_pc', D, 0, 1 << 20)
    for i in range(R):
        st.add('fr_r%d' % i, D, -RB, RB)
    for i in range(NRV):
        st.add('rv%d' % i, 1, -RB, RB)
    st.add('apps', 1, 0, 1 << 30)       # applications used in this tic
    st.add('err', 1, 0, 1 << 30)        # error / overflow counter


def _merge(base, outs, lo=None, hi=None):
    """base + sum of the phase differences (the phases are exclusive, so at most one difference is nonzero)"""
    ds = [o for o in outs if o is not base]
    if not ds:
        return base
    n = base.n
    if len(ds) == 1 and lo is None:
        return ds[0]
    blo = min([base.lo] + [d.lo for d in ds])
    bhi = max([base.hi] + [d.hi for d in ds])
    if lo is not None:
        blo, bhi = max(blo, lo), min(bhi, hi)
    terms = []
    bias = np.zeros(n, np.int64)
    for d in ds:
        d = d if d.n == n else bcast(d, n)
        if d.isconst():
            bias = bias + d.cval
        else:
            terms.append((d.nd(), np.arange(n), np.ones(n, np.int64)))
    k = len(ds) - 1
    if k:
        if base.isconst():
            bias = bias - k * base.cval
        else:
            terms.append((base.nd(), np.arange(n), np.full(n, -k, np.int64)))
    r = V.lin(n, bias, terms, bounds=(blo, bhi))
    return V.of_node(r.nd())


def build_step(st, name='step', exclude=()):
    """One application: every phase (except `exclude`, which never run in this block) masked by pc, then the services."""
    blk = Block(st, name)
    c = Ctx(blk)
    sp = c.g('sp')
    ohsp = c.oh(sp, D)
    frpc = c.g('fr_pc')
    pc = gather(frpc, ohsp)
    regs0 = [gather(c.g('fr_r%d' % i), ohsp) for i in range(R)]
    zero = V.const(0)
    npc = len(PHASES) + 1
    pcoh = onehot(pc, npc)
    outs = {}
    ctl = {'regs': [[] for _ in range(R)], 'nextpc': [], 'callop': [], 'retop': [], 'callee': [], 'nctl': [],
           'cargs': [[] for _ in range(R)]}
    for name, fn in PHASES:
        if name in exclude:
            continue
        k = PHASE_ID[name]
        c.cur = {}
        c.regs = list(regs0)
        c.nextpc = pc
        c.callop = zero
        c.retop = zero
        c.callee = zero
        c.cargs = [zero for _ in range(R)]
        c.nctl = zero
        c.pc = pc
        c.p = pcoh[[k]]
        dsl.TAG[0] = name
        fn(c)
        dsl.TAG[0] = 'machine'
        c.p = V.const(1)
        for nm, v in c.cur.items():
            outs.setdefault(nm, []).append(v)
        for i in range(R):
            ctl['regs'][i].append(c.regs[i])
            ctl['cargs'][i].append(c.cargs[i])
        for f in ('nextpc', 'callop', 'retop', 'callee', 'nctl'):
            ctl[f].append(getattr(c, f))
    # merge
    c.cur = {}
    c.p = V.const(1)
    for nm, vs in outs.items():
        lo, hi = st.bounds(nm)
        c.cur[nm] = _merge(c.base[nm], vs, lo, hi)
    regs = [_merge(regs0[i], ctl['regs'][i], -RB, RB) for i in range(R)]
    cargs = [_merge(zero, ctl['cargs'][i], -RB, RB) for i in range(R)]
    nextpc = _merge(pc, ctl['nextpc'], 0, npc)
    callop = _merge(zero, ctl['callop'], 0, 1)
    retop = _merge(zero, ctl['retop'], 0, 1)
    callee = _merge(zero, ctl['callee'], 0, npc)
    DEBUG.update(pc=pc, nextpc=nextpc, callop=callop, retop=retop, callee=callee, pcoh=pcoh, sp=sp,
                 retop_parts=ctl['retop'], callop_parts=ctl['callop'], outs=outs, merged=dict(c.cur))
    c.s('apps', c.g('apps') + 1 - eq(pc, 0))
    # a phase must make at most one call or return per application (else the frames go wrong)
    nctl = _merge(zero, ctl['nctl'], 0, 64)
    c.s('err', c.g('err') + dsl.gt(nctl, 1))
    # frame write back
    old_pc = c.g('fr_pc')
    nxt = c.oh(sp + 1, D)
    isnext = dsl.mul(nxt, bcast(callop, D))
    cur_pc = sel(retop, gather(old_pc, ohsp), nextpc)
    newpc = sel(ohsp, bcast(cur_pc, D), sel(isnext, bcast(callee, D), old_pc))
    for i in range(R):
        old = c.g('fr_r%d' % i)
        newr = sel(ohsp, bcast(regs[i], D), sel(isnext, bcast(cargs[i], D), old))
        c.cur['fr_r%d' % i] = newr
    c.cur['fr_pc'] = newpc
    c.cur['sp'] = dsl._bound(sp + callop - retop, 0, D - 1)
    # services
    for name, fn in SERVICES:
        req = c.g('req_' + name)
        dsl.TAG[0] = 'svc_' + name
        with c.when(req):
            fn(c)
        dsl.TAG[0] = 'machine'
        c.s('req_' + name, 0)
    for name, v in c.cur.items():
        blk.set(name, v)
    return blk
