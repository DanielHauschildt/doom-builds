"""Cost of each phase / service in the step block: units, weights, depth."""
import sys, os, collections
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
blk = machine.build_step(st)
dsl.use_graph(blk.g)
outs = {k: v.nd() for k, v in blk.outputs.items()}
nodes = blk.g.nodes
live = np.zeros(len(nodes), bool)
stack = list(outs.values())
while stack:
    nd = stack.pop()
    if live[nd.id]: continue
    live[nd.id] = True
    stack.extend(C._deps(nd))
lvl = C._levels(nodes, live)
units = collections.Counter(); nnz = collections.Counter(); ops = collections.Counter(); mx = collections.Counter()
for nd in nodes:
    if not live[nd.id] or nd.op in ('in', 'const'): continue
    units[nd.tag] += nd.n
    if nd.op == 'lin':
        bias, terms = nd.args
        for t in terms:
            nnz[nd.tag] += len(t[1][1]) if isinstance(t[1], tuple) else int(np.count_nonzero(t[2]))
    mx[nd.tag] = max(mx[nd.tag], lvl[nd.id])
    ops[nd.tag] += 1
print('total units %d nnz %d nodes %d maxlevel %d' % (sum(units.values()), sum(nnz.values()), sum(ops.values()), max(mx.values())))
for tag, u in sorted(units.items(), key=lambda kv: -(kv[1] + nnz[kv[0]]))[:40]:
    print('%-22s units %9d nnz %9d nodes %7d maxlvl %6d' % (tag, u, nnz[tag], ops[tag], mx[tag]))
