"""The C++ runtime against the numpy reference executor: one application of the step block on saved game states
(build/ckpt/*.state from a demo run, or build/dump.state). Every state number must agree."""
import sys, os, glob, subprocess
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'src'))
sys.setrecursionlimit(100000)
import numpy as np
from net import wad as W, compile as C, machine
from game import defs, geom
root = os.path.join(os.path.dirname(__file__), '..')
w = W.Wad(os.path.expanduser('~/spec/iwads/freedoom2.wad')); m = W.Map(w, 'MAP03')
defs.load_state_tables(w); geom.M = m
from game import specials; specials.init_tables(w)
from game import tic
st = C.State(); defs.declare_state(st, m)
step = machine.build_step(st, 'step', exclude=tic.SETUP_ONLY)
prog = C.Program(st); bi = prog.add_block(step); prog.build()
layout = open(os.path.join(root, 'build/map03.layout')).readline().split()
istep = int(layout[3])
exe = os.path.join(root, 'build/step1')
subprocess.check_call(['g++', '-O2', '-fopenmp', '-fwrapv', '-o', exe, os.path.join(root, 'tests/step1.cpp'),
                       os.path.join(root, 'src/runtime/nnet.cpp')])
files = sorted(glob.glob(os.path.join(root, 'build/ckpt/*.state')))[:6] or [os.path.join(root, 'build/dump.state')]
names = {off: n for n, (off, n_, lo, hi) in st.vars.items()}
bad = 0
for fn in files:
    v = np.fromfile(fn, '<i8')
    if len(v) != st.size:
        print('skip %s (other layout)' % fn); continue
    # a few applications in a row, so that different phases run
    for app in range(4):
        ref = C.run_python(prog, v, bi, 1)
        subprocess.check_call([exe, os.path.join(root, 'build/map03.nnet'), str(istep), fn if app == 0 else '/tmp/_in.state', '/tmp/_out.state'],
                              env=dict(os.environ, OMP_NUM_THREADS='8'))
        got = np.fromfile('/tmp/_out.state', '<i8')
        d = np.nonzero(ref != got)[0]
        if len(d):
            bad += 1
            print('MISMATCH', fn, 'app', app, [(n, int(ref[i]), int(got[i])) for i in d[:5] for n in [max((o for o in names if o <= i))] ])
        v = ref
        v.astype('<i8').tofile('/tmp/_in.state')
    print('ok' if not bad else 'FAILED', os.path.basename(fn))
print('runtime matches the reference executor' if not bad else '%d mismatches' % bad)
