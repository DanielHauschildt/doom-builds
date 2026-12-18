"""Size of the per-tic network: layers, weights, and which parts take them (grouped by game module / service)."""
import sys, os, collections, json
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
blk = machine.build_step(st, 'step', exclude=tic.SETUP_ONLY)
dsl.use_graph(blk.g)
outs = [v.nd() for v in blk.outputs.values()]
nodes = blk.g.nodes
live = np.zeros(len(nodes), bool)
stack = list(outs)
while stack:
    nd = stack.pop()
    if live[nd.id]: continue
    live[nd.id] = True
    stack.extend(C._deps(nd))
module = {name: fn.__module__.split('.')[-1] for name, fn in machine.PHASES}
def group(tag):
    if tag is None: return 'machine'
    if tag.startswith('svc_'): return 'service ' + tag[4:].split(':')[0]
    if tag == 'machine': return 'machine (frames, merge)'
    return 'phases in ' + module.get(tag, '?') + '.py'
W_ = collections.Counter(); U = collections.Counter(); B = collections.Counter(); M = collections.Counter()
for nd in nodes:
    if not live[nd.id] or nd.op in ('in', 'const'): continue
    g = group(getattr(nd, 'tag', None))
    U[g] += nd.n
    if nd.op == 'lin':
        bias, terms = nd.args
        for t in terms:
            if isinstance(t[1], tuple): W_[g] += int(np.count_nonzero(t[1][3]))
            else: W_[g] += int(np.count_nonzero(t[2]))
        B[g] += int(np.count_nonzero(bias))
    elif nd.op == 'mul':
        M[g] += nd.n
tw = sum(W_.values()); tb = sum(B.values()); tu = sum(U.values())
print('| part | matrix weights | biases | units | share of weights |')
print('|---|---:|---:|---:|---:|')
for g, _ in sorted(W_.items(), key=lambda kv: -kv[1]):
    print('| %s | %d | %d | %d | %.1f%% |' % (g, W_[g], B[g], U[g], 100.0 * W_[g] / tw))
print('| **total** | %d | %d | %d | |' % (tw, tb, tu))
meta = json.load(open(os.path.join(os.path.dirname(__file__), '..', 'build/map03.nnet.json')))
print()
print('blocks:', json.dumps(meta['stats']))
