"""Tracing DSL: builds a graph of network layers.

Every node is a vector of int64 values. Node kinds are exactly the allowed layer kinds:
  lin   : out = bias + sum_t W_t @ src_t          (matrix products + addition; W sparse, constant)
  mul   : out = a[ia] * b[ib]                      (elementwise vector product)
  act   : out = f(src)  f in relu, step (x>=0 -> 1 else 0), shr k (floor(x / 2^k), i.e. rounding)
  cumsum: out = L @ src, L lower-triangular ones (a constant matrix product; executed as prefix sum)
  in    : state / input values
  const : constants (stored once)
Nodes carry an interval [lo, hi] used for constant folding and to drop unneeded wraparounds.
"""
import numpy as np

I32MIN, I32MAX = -(1 << 31), (1 << 31) - 1
LIM = 1 << 62


import os as _os
TRACE_STACKS = bool(_os.environ.get('NODE_STACKS'))
STACKS = {}


class Node:
    __slots__ = ('id', 'n', 'lo', 'hi', 'op', 'args', 'name', 'tight', 'tag')

    def __init__(self, op, n, lo, hi, args, name=None):
        self.op, self.n, self.lo, self.hi, self.args, self.name = op, n, int(lo), int(hi), args, name
        self.tight = False
        self.tag = TAG[0]
        if not (-LIM <= self.lo <= self.hi <= LIM):
            raise OverflowError('node bounds %r %r op %s' % (lo, hi, op))
        G.nodes.append(self)
        self.id = len(G.nodes) - 1
        if TRACE_STACKS:   # debugging: where each node was made (tools/boundcheck.py)
            import traceback
            fr = [f for f in traceback.extract_stack(limit=14)[:-1] if '/net/' not in f.filename]
            STACKS[(id(G), self.id)] = ' < '.join('%s:%d' % (f.filename.split('/')[-1], f.lineno) for f in fr[::-1][:4])


class Graph:
    def __init__(self):
        self.nodes = []
        self.consts = {}


G = Graph()
TAG = ['']   # label of the code that creates nodes (for statistics)


def reset_graph():
    global G
    G = Graph()
    return G


def use_graph(g):
    global G
    G = g


def _arr(x, n):
    a = np.asarray(x, dtype=np.int64)
    if a.ndim == 0:
        a = np.full(n, int(a), dtype=np.int64)
    return a


class V:
    """A value: wraps a node. Lin nodes are kept lazily as (bias, terms) so that chains of linear
    operations are composed into a single layer."""
    __slots__ = ('node', 'n', 'lo', 'hi', 'bias', 'terms', 'cval')

    # ---- construction -------------------------------------------------
    @staticmethod
    def const(val, n=None):
        a = np.asarray(val, dtype=np.int64)
        if a.ndim == 0:
            a = np.full(n or 1, int(a), dtype=np.int64)
        v = V.__new__(V)
        v.node = None
        v.n = len(a)
        v.lo, v.hi = int(a.min()), int(a.max())
        v.bias = a
        v.terms = []
        v.cval = a
        return v

    @staticmethod
    def of_node(node):
        v = V.__new__(V)
        v.node = node
        v.n, v.lo, v.hi = node.n, node.lo, node.hi
        v.bias = None
        v.terms = None
        v.cval = None
        return v

    @staticmethod
    def lin(n, bias, terms, bounds=None, hint=None):
        """terms: list of (node, idx int array len n, coef int array len n) -- elementwise gathers,
        or (node, ('coo', rows, cols, vals)) general sparse."""
        bias = _arr(bias, n)
        # merge elementwise terms with same node and idx
        merged = {}
        out = []
        for t in terms:
            if isinstance(t[1], tuple):
                out.append(t)
                continue
            node, idx, coef = t
            key = (node.id, idx.tobytes())
            if key in merged:
                merged[key][2] = merged[key][2] + coef
            else:
                merged[key] = [node, idx, coef.copy()]
        for node, idx, coef in merged.values():
            if np.any(coef != 0):
                out.append((node, idx, coef))
        v = V.__new__(V)
        v.node = None
        v.n = n
        v.bias = bias
        v.terms = out
        lo = bias.copy()
        hi = bias.copy()
        for t in (out if bounds is None else []):
            if isinstance(t[1], tuple):
                _, rows, cols, vals = t[1]
                node = t[0]
                c1 = vals * node.lo
                c2 = vals * node.hi
                np.add.at(lo, rows, np.minimum(c1, c2))
                np.add.at(hi, rows, np.maximum(c1, c2))
            else:
                node, idx, coef = t
                c1 = coef * node.lo
                c2 = coef * node.hi
                lo += np.minimum(c1, c2)
                hi += np.maximum(c1, c2)
        v.lo, v.hi = int(lo.min()), int(hi.max())
        if hint is not None and bounds is None:
            v.lo, v.hi = max(v.lo, hint[0]), min(v.hi, hint[1])
        if bounds is not None:
            v.lo, v.hi = bounds
        if not (-LIM <= v.lo <= v.hi <= LIM):
            raise OverflowError('lin bounds %d %d' % (v.lo, v.hi))
        v.cval = bias if not out else None
        if v.cval is None and v.lo == v.hi:
            v.cval = np.full(n, v.lo, dtype=np.int64)
            v.terms = []
            v.bias = v.cval
        return v

    # ---- materialization ----------------------------------------------
    def nd(self):
        """Return a Node holding this value (materializes lazy lin / consts)."""
        if self.node is not None:
            return self.node
        if self.cval is not None:
            key = self.cval.tobytes()
            nd = G.consts.get(key)
            if nd is None:
                nd = Node('const', self.n, self.lo, self.hi, (self.cval,))
                G.consts[key] = nd
            self.node = nd
            return nd
        # a single identity term with coef 1 and bias 0 is just the node
        if len(self.terms) == 1 and not np.any(self.bias):
            t = self.terms[0]
            if not isinstance(t[1], tuple) and t[0].n == self.n and np.array_equal(t[1], np.arange(self.n)) \
                    and np.all(t[2] == 1):
                self.node = t[0]
                return self.node
        self.node = Node('lin', self.n, self.lo, self.hi, (self.bias, self.terms))
        return self.node

    def as_terms(self):
        """Return (bias, terms) describing this value linearly."""
        if self.cval is not None:
            return self.cval, []
        if self.terms is not None and self.node is None and _small(self):
            return self.bias, self.terms
        nd = self.nd()
        if nd.op == 'lin' and not nd.tight and _small_node(nd):
            return nd.args
        return np.zeros(self.n, np.int64), [(nd, np.arange(self.n), np.ones(self.n, np.int64))]

    # ---- helpers --------------------------------------------------------
    def isconst(self):
        return self.cval is not None

    def __len__(self):
        return self.n

    def __repr__(self):
        return 'V(n=%d,[%d,%d]%s)' % (self.n, self.lo, self.hi, ' const' if self.isconst() else '')

    # arithmetic
    def __add__(self, o):
        return add(self, o)

    __radd__ = __add__

    def __sub__(self, o):
        return add(self, o, 1, -1)

    def __rsub__(self, o):
        return add(o, self, 1, -1)

    def __neg__(self):
        return scale(self, -1)

    def __mul__(self, o):
        if isinstance(o, (int, np.integer)):
            return scale(self, int(o))
        return mul(self, o)

    __rmul__ = __mul__

    def __getitem__(self, idx):
        if isinstance(idx, slice):
            idx = np.arange(self.n)[idx]
        return gather_static(self, np.asarray(idx, dtype=np.int64).reshape(-1))


MAXTERMS_INLINE = 6


def _small(v):
    return len(v.terms) <= MAXTERMS_INLINE and all(not isinstance(t[1], tuple) for t in v.terms)


def _small_node(nd):
    return len(nd.args[1]) <= MAXTERMS_INLINE and all(not isinstance(t[1], tuple) for t in nd.args[1])


def cv(x, n=1):
    """coerce to V"""
    if isinstance(x, V):
        return x
    if isinstance(x, (bool, np.bool_)):
        x = int(x)
    return V.const(x, n)


def _bc(a, b):
    a, b = cv(a), cv(b)
    if a.n == b.n:
        return a, b, a.n
    if a.n == 1:
        return a, b, b.n
    if b.n == 1:
        return a, b, a.n
    raise ValueError('length mismatch %d %d' % (a.n, b.n))


def _expand(v, n):
    """(bias, terms) of v broadcast to length n"""
    bias, terms = v.as_terms()
    if v.n == n:
        return bias, terms
    assert v.n == 1
    z = np.zeros(n, np.int64)
    out = []
    for t in terms:
        node, idx, coef = t
        out.append((node, idx[z], coef[z]))
    return bias[z], out


def lincomb(pairs, const=0, n=None, bounds=None):
    """sum c_i * v_i + const"""
    vs = [(cv(v), c) for v, c in pairs]
    if n is None:
        n = max([v.n for v, _ in vs] + [1])
    bias = _arr(const, n).copy()
    terms = []
    # bounds from the operands' own bounds (may be tighter than the expanded terms)
    hlo, hhi = int(np.min(bias)), int(np.max(bias))
    for v, c in vs:
        b, ts = _expand(v, n)
        c = _arr(c, n)
        bias = bias + c * b
        for node, idx, coef in ts:
            terms.append((node, idx, coef * c))
        cl, ch = int(np.min(c)), int(np.max(c))
        cands = [cl * v.lo, cl * v.hi, ch * v.lo, ch * v.hi]
        hlo += min(cands); hhi += max(cands)
    return V.lin(n, bias, terms, hint=(hlo, hhi), bounds=bounds)


def add(a, b, ca=1, cb=1):
    a, b, n = _bc(a, b)
    return lincomb([(a, ca), (b, cb)], 0, n)


def scale(a, c):
    return lincomb([(a, c)])


def mul(a, b):
    a, b, n = _bc(a, b)
    if a.isconst():
        return lincomb([(b, a.cval if a.n == n else a.cval[0])], 0, n)
    if b.isconst():
        return lincomb([(a, b.cval if b.n == n else b.cval[0])], 0, n)
    na, nb = a.nd(), b.nd()
    ia = np.arange(n) if a.n == n else np.zeros(n, np.int64)
    ib = np.arange(n) if b.n == n else np.zeros(n, np.int64)
    c = [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi]
    return V.of_node(Node('mul', n, min(c), max(c), (na, ia, nb, ib)))


def act(fn, a, k=0):
    a = cv(a)
    if a.isconst():
        x = a.cval
        if fn == 'relu':
            r = np.maximum(x, 0)
        elif fn == 'step':
            r = (x >= 0).astype(np.int64)
        else:
            r = x >> k
        return V.const(r)
    if fn == 'relu':
        if a.lo >= 0:
            return a
        if a.hi <= 0:
            return V.const(0, a.n)
        lo, hi = 0, a.hi
    elif fn == 'step':
        if a.lo >= 0:
            return V.const(1, a.n)
        if a.hi < 0:
            return V.const(0, a.n)
        lo, hi = 0, 1
    else:
        if k == 0:
            return a
        lo, hi = a.lo >> k, a.hi >> k
        if lo == hi:
            return V.const(lo, a.n)
    return V.of_node(Node('act', a.n, lo, hi, (fn, a.nd(), k)))


def relu(a):
    return act('relu', a)


def step(a):
    """1 if a >= 0 else 0"""
    return act('step', a)


def shr(a, k):
    """floor(a / 2^k)"""
    return act('shr', a, k)


def cumsum(a):
    a = cv(a)
    lo = min(0, a.lo) * a.n
    hi = max(0, a.hi) * a.n
    return V.of_node(Node('cumsum', a.n, min(lo, a.lo), max(hi, a.hi), (a.nd(),)))


def gather_static(a, idx):
    a = cv(a)
    idx = np.asarray(idx, dtype=np.int64)
    if a.isconst():
        return V.const(a.cval[idx])
    b, ts = a.as_terms()
    terms = [(node, i[idx], c[idx]) for node, i, c in ts]
    return V.lin(len(idx), b[idx], terms, bounds=(a.lo, a.hi))


def concat(vs):
    vs = [cv(v) for v in vs]
    n = sum(v.n for v in vs)
    bias = np.zeros(n, np.int64)
    terms = []
    o = 0
    for v in vs:
        b, ts = v.as_terms()
        for node, i, c in ts:
            ii = np.zeros(n, np.int64)
            cc = np.zeros(n, np.int64)
            ii[o:o + v.n] = i
            cc[o:o + v.n] = c
            terms.append((node, ii, cc))
        bias[o:o + v.n] = b
        o += v.n
    # zero-coef entries in padded idx are harmless (coef 0)
    return V.lin(n, bias, terms, bounds=(min(v.lo for v in vs), max(v.hi for v in vs)))


def matvec(rows, cols, vals, a, n_out, bounds=None):
    """out = M @ a with M sparse given in COO (rows, cols, vals), static."""
    a = cv(a)
    rows = np.asarray(rows, np.int64)
    cols = np.asarray(cols, np.int64)
    vals = np.asarray(vals, np.int64)
    if a.isconst():
        out = np.zeros(n_out, np.int64)
        np.add.at(out, rows, vals * a.cval[cols])
        return V.const(out)
    if len(rows) == 0:
        return V.const(0, n_out)
    return V.lin(n_out, np.zeros(n_out, np.int64), [(a.nd(), ('coo', rows, cols, vals))], bounds=bounds)


def vsum(a):
    a = cv(a)
    if a.n == 1:
        return a
    return matvec(np.zeros(a.n), np.arange(a.n), np.ones(a.n), a, 1)


def bcast(a, n):
    a = cv(a)
    if a.n == n:
        return a
    assert a.n == 1
    return gather_static(a, np.zeros(n, np.int64))


# ---------------------------------------------------------------- logic
def b_not(c):
    return 1 - cv(c)


def b_and(*cs):
    cs = [cv(c) for c in cs]
    if len(cs) == 1:
        return cs[0]
    for c in cs:
        if c.isconst() and not np.all(c.cval):
            n = max(x.n for x in cs)
            if c.n == n and np.any(c.cval):
                break
            return V.const(0, n)
    cs = [c for c in cs if not (c.isconst() and np.all(c.cval == 1))]
    if not cs:
        return V.const(1)
    if len(cs) == 1:
        return cs[0]
    n = max(c.n for c in cs)
    return step(lincomb([(c, 1) for c in cs], -len(cs), n))


def b_or(*cs):
    cs = [cv(c) for c in cs]
    if len(cs) == 1:
        return cs[0]
    n = max(c.n for c in cs)
    return step(lincomb([(c, 1) for c in cs], -1, n))


def ge(a, b):
    return step(cv(a) - b)


def gt(a, b):
    return step(cv(a) - b - 1)


def le(a, b):
    return step(cv(b) - a)


def lt(a, b):
    return step(cv(b) - a - 1)


def eq(a, b):
    d = cv(a) - b
    if d.isconst():
        return V.const((d.cval == 0).astype(np.int64))
    if d.lo == 0 and d.hi == 0:
        return V.const(1, d.n)
    if d.lo > 0 or d.hi < 0:
        return V.const(0, d.n)
    if d.lo == 0:
        return 1 - step(d - 1)
    if d.hi == 0:
        return step(d)
    return _bound(step(d) - step(d - 1), 0, 1)


def ne(a, b):
    return 1 - eq(a, b)


def sel(c, a, b):
    """c ? a : b  (c is 0/1)"""
    c = cv(c)
    a, b = cv(a), cv(b)
    if c.isconst() and c.n == 1:
        return a if c.cval[0] else b
    if a.isconst() and b.isconst() and a.n == 1 and b.n == 1:
        return lincomb([(c, int(a.cval[0]) - int(b.cval[0]))], int(b.cval[0]))
    d = a - b
    if d.isconst() and np.all(d.cval == 0):
        return b
    _, _, n = _bc(b, d)
    return lincomb([(b, 1), (mul(c, d), 1)], 0, n, bounds=(min(a.lo, b.lo), max(a.hi, b.hi)))


def vmax(a, b):
    a, b = cv(a), cv(b)
    if a.lo >= b.hi:
        return a
    if b.lo >= a.hi:
        return b
    r = b + relu(a - b)
    if r.isconst():
        return r
    return _bound(r, max(a.lo, b.lo), max(a.hi, b.hi))


def vmin(a, b):
    a, b = cv(a), cv(b)
    if a.hi <= b.lo:
        return a
    if b.hi <= a.lo:
        return b
    r = a - relu(a - b)
    if r.isconst():
        return r
    return _bound(r, min(a.lo, b.lo), min(a.hi, b.hi))


def clamp(a, lo, hi):
    return vmin(vmax(a, lo), hi)


def reduce_min(a):
    a = cv(a)
    while a.n > 1:
        if a.n % 2:
            a = concat([a, V.const(a.hi, 1)])
        h = a.n // 2
        x = a[np.arange(0, a.n, 2)]
        y = a[np.arange(1, a.n, 2)]
        a = vmin(x, y)
    return a


def reduce_max(a):
    return -reduce_min(-cv(a))


def any_(c):
    c = cv(c)
    return step(vsum(c) - 1)


def all_(c):
    c = cv(c)
    return step(vsum(c) - c.n)


# ---------------------------------------------------------------- integers
def wrap32(a):
    a = cv(a)
    if a.lo >= I32MIN and a.hi <= I32MAX:
        return a
    return _bound(a - (shr(a + (1 << 31), 32) * (1 << 32)), I32MIN, I32MAX)


def wrapu32(a):
    a = cv(a)
    if a.lo >= 0 and a.hi < (1 << 32):
        return a
    return _bound(a - (shr(a, 32) * (1 << 32)), 0, (1 << 32) - 1)


def lowbits(a, k):
    """a mod 2^k (non-negative)"""
    a = cv(a)
    if a.lo >= 0 and a.hi < (1 << k):
        return a
    return _bound(a - shr(a, k) * (1 << k), 0, (1 << k) - 1)


def to_signed32(u):
    """unsigned 32 -> signed"""
    return wrap32(u)


def to_unsigned32(s):
    return wrapu32(s)


def iabs(a):
    a = cv(a)
    if a.lo >= 0:
        return a
    if a.hi <= 0:
        return -a
    return a - 2 * relu(-a) * 1  # a + 2*max(-a,0)


def iabs_(a):
    a = cv(a)
    if a.lo >= 0:
        return a
    if a.hi <= 0:
        return -a
    return _bound(a + 2 * relu(-a), 0, max(-a.lo, a.hi))


iabs = iabs_


def sign_neg(a):
    """1 if a < 0"""
    return 1 - step(a)


def fixmul(a, b):
    """FixedMul: floor(a*b / 65536), lowest 32 bits signed"""
    return wrap32(shr(mul(a, b), 16))


def shl32(a, k):
    return wrap32(cv(a) * (1 << k))


def udiv_bits(num, den, qbits):
    """floor(num/den) for num>=0, den>0, given quotient < 2^qbits. Restoring division."""
    num, den = cv(num), cv(den)
    n = max(num.n, den.n)
    r = num
    q = V.const(0, n)
    for k in range(qbits - 1, -1, -1):
        if r.hi < (1 << k) * max(den.lo, 1):
            continue  # this quotient bit can't be set
        if den.hi * (1 << k) < (1 << 60):
            g = step(r - den * (1 << k))
        else:
            g = step(shr(r, k) - den)
        r = r - mul(g, den) * (1 << k)
        q = q + g * (1 << k)
        r = _bound(r, 0, min(r.hi, den.hi * (1 << k)))
    q = _bound(q, 0, min(q.hi, num.hi))
    return q


def _bound(v, lo, hi):
    """assert a tighter bound on a value (only where the math guarantees it)."""
    v = cv(v)
    if v.isconst():
        return v
    nd = v.nd()
    nd.tight = True
    if lo is not None:
        nd.lo = max(nd.lo, lo)
    if hi is not None:
        nd.hi = min(nd.hi, hi)
    if nd.lo > nd.hi:
        raise ValueError('empty bound %d %d' % (nd.lo, nd.hi))
    return V.of_node(nd)


def fresh(v, lo, hi, force=False):
    """a copy of v as its own node, with the bound [lo, hi] asserted (v itself keeps its bounds).
    force: take [lo, hi] as it is, also where it is wider than v's bound"""
    v = cv(v)
    if v.isconst():
        return v
    src = v.nd()
    # always a node of its own: V.lin(...).nd() would fold an identity back into src, and the bound written here
    # would then change src for every other reader
    nd = Node('lin', v.n, lo if force else max(src.lo, lo), hi if force else min(src.hi, hi),
              (np.zeros(v.n, np.int64), [(src, np.arange(v.n), np.ones(v.n, np.int64))]))
    nd.tight = True
    return V.of_node(nd)


def tdiv(a, b, qbits=32):
    """a / b truncated toward zero; b != 0 assumed (caller guards); |a/b| < 2^qbits"""
    a, b = cv(a), cv(b)
    na = sign_neg(a)
    nb = sign_neg(b)
    q = udiv_bits(iabs(a), _bound(iabs(b), 1, None), qbits)
    s = na + nb - 2 * mul(na, nb)  # xor
    return q - 2 * mul(s, q)


def fixdiv(a, b, qbits=31):
    """FixedDiv per chapter 02 §3 (ignoring the a == MININT / b == MININT corner cases)."""
    a, b = cv(a), cv(b)
    aa, ab = iabs(a), iabs(b)
    ovf = ge(shr(aa, 14), ab)
    neg = b_xor(sign_neg(a), sign_neg(b))
    big = sel(neg, I32MIN, I32MAX)
    bsafe = _bound(ab + ovf, 1, None)  # avoid /0 in the masked branch
    num = _bound(aa * 65536 - mul(ovf, aa * 65536), 0, None)
    q = udiv_bits(num, bsafe, qbits)
    q = q - 2 * mul(neg, q)
    return sel(ovf, big, wrap32(q))


def b_xor(a, b):
    a, b = cv(a), cv(b)
    return a + b - 2 * mul(a, b)


# ---------------------------------------------------------------- lookups
def onehot(k, n, base=0):
    """one-hot of k over n positions; for a vector k (length m) the result is m*n long, row major"""
    k = cv(k)
    if k.n == 1:
        return eq(bcast(k, n), np.arange(base, base + n, dtype=np.int64))
    m = k.n
    rep = gather_static(k, np.repeat(np.arange(m), n))
    return eq(rep, np.tile(np.arange(base, base + n, dtype=np.int64), m))


def lookup(table, k, split=None):
    """table[k], table a constant array, k scalar or vector. Two-level for large tables."""
    table = np.asarray(table, np.int64)
    n = len(table)
    tb = (min(int(table.min()), 0), max(int(table.max()), 0))   # an index out of range gives 0
    k = cv(k)
    m = k.n
    if k.isconst():
        return V.const(table[k.cval])
    if split is None:
        split = 64 if n > 512 else 0
    if not split:
        oh = onehot(k, n)
        return matvec(np.repeat(np.arange(m), n), np.arange(m * n), np.tile(table, m), oh, m, bounds=tb)
    sh = int(np.log2(split))
    hi = shr(k, sh)
    lo = k - hi * split
    nh = (n + split - 1) // split
    pad = np.zeros(nh * split, np.int64)
    pad[:n] = table
    M = pad.reshape(nh, split)
    oh_h = onehot(hi, nh)
    # row[e, j] = sum_h M[h, j] * oh_h[e, h]
    e = np.repeat(np.arange(m), nh * split)
    h = np.tile(np.repeat(np.arange(nh), split), m)
    j = np.tile(np.tile(np.arange(split), nh), m)
    vals = M[h, j]
    nz = vals != 0
    row = matvec((e * split + j)[nz], (e * nh + h)[nz], vals[nz], oh_h, m * split, bounds=tb)
    oh_l = onehot(lo, split)
    pr = mul(row, oh_l)
    return matvec(np.repeat(np.arange(m), split), np.arange(m * split), np.ones(m * split), pr, m, bounds=tb)


def dot(a, b):
    return vsum(mul(a, b))


def gather(arr, oh):
    """arr[k] where oh = onehot(k)"""
    arr = cv(arr)
    p = mul(oh, arr)
    if p.isconst():
        return vsum(p)
    return V.lin(1, np.zeros(1, np.int64), [(p.nd(), ('coo', np.zeros(p.n, np.int64), np.arange(p.n),
                                                     np.ones(p.n, np.int64)))],
                 bounds=(min(arr.lo, 0), max(arr.hi, 0)))


def scatter(arr, oh, val, pred=None):
    """arr with arr[k] = val (if pred)"""
    arr = cv(arr)
    old = gather(arr, oh)
    val = cv(val)
    d = val - old
    if pred is not None:
        d = mul(cv(pred), d)
    r = arr + mul(oh, bcast(d, arr.n))
    if r.isconst():
        return r
    return _bound(r, min(arr.lo, val.lo), max(arr.hi, val.hi))


# ---------------------------------------------------------------- packing and compaction
WORD_BITS = 62


def _shift_left_by(v, d, n):
    """out[i] = v[i + d] (0 past the end)"""
    v = cv(v)
    if d >= n:
        return V.const(0, n)
    return matvec(np.arange(n - d), np.arange(d, n), np.ones(n - d), v, n, bounds=(min(0, v.lo), max(0, v.hi)))


def compact(mask, fields, K):
    """Order-preserving compaction: the entries with mask 1 move to the front.
    fields: list of vectors (length N). Returns (count, [K-vectors]); entries at or past count are garbage.
    The fields are packed into 62-bit words (a field may be split over two words), then moved by a
    barrel shifter: stage b moves the entries whose shift has bit b set left by 2^b. Taking the bits from
    the lowest one keeps distinct entries apart (the shifts don't decrease along the vector and grow by
    less than the distance)."""
    mask = cv(mask)
    N = mask.n
    fields = [cv(f) if cv(f).n == N else bcast(f, N) for f in fields]
    posn = _bound(cumsum(mask) - mask, 0, N - 1)
    shift = _bound(V.const(np.arange(N)) - posn, 0, N - 1)
    sbits = max(1, (N - 1).bit_length())
    # bit layout: shift first (word 0, offset 0, never split), then the fields
    items = [(shift, 0, sbits)] + [(f, f.lo, (f.hi - f.lo).bit_length()) for f in fields]
    for f, lo, w in items:
        if w > WORD_BITS:
            raise OverflowError('field too wide to pack: %d bits' % w)
    parts = []   # per item: list of (word, offset, width, shift within value)
    word, off = 0, 0
    for f, lo, w in items:
        pl = []
        done = 0
        while done < w:
            if off == WORD_BITS:
                word, off = word + 1, 0
            take = min(WORD_BITS - off, w - done)
            pl.append((word, off, take, done))
            done += take
            off += take
        parts.append(pl)
    nw = word + 1
    terms = [[] for _ in range(nw)]
    for (f, lo, w), pl in zip(items, parts):
        u = f - lo if lo else f
        u = _bound(u, 0, (1 << w) - 1) if w else u
        for wd, o, take, s in pl:
            if take == 0:
                continue
            piece = u
            if s:
                piece = shr(piece, s)
            if s + take < w:
                piece = lowbits(piece, take)
            terms[wd].append((piece, 1 << o))
    words = []
    for wd in range(nw):
        tw = lincomb(terms[wd], 0, N)
        words.append(_bound(tw, 0, (1 << WORD_BITS) - 1))
    alive = mask
    b = 0
    while (1 << b) < N:
        d = 1 << b
        bit = lowbits(shr(words[0], b), 1)
        moving = mul(alive, bit)
        arrive = _shift_left_by(moving, d, N)
        words = [_bound(sel(arrive, _shift_left_by(wv, d, N), wv), 0, (1 << WORD_BITS) - 1) for wv in words]
        alive = _bound(arrive + alive - moving, 0, 1)
        b += 1
    K = min(K, N)
    kw = [gather_static(wv, np.arange(K)) for wv in words]
    out = []
    for (f, lo, w), pl in zip(items[1:], parts[1:]):
        v = None
        for wd, o, take, s in pl:
            if take == 0:
                continue
            piece = shr(kw[wd], o) if o else kw[wd]
            if o + take < WORD_BITS:
                piece = lowbits(piece, take)
            piece = piece * (1 << s) if s else piece
            v = piece if v is None else v + piece
        if v is None:
            v = V.const(0, K)
        v = v + lo if lo else v
        out.append(_bound(v, f.lo, f.hi))
    return vsum(mask), out
