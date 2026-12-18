"""Compiles the game rules for one map into a network file (.nnet + .json layout) and writes the
network's input for the start of the level (.state). Usage:
    python3 src/build.py <iwad> <MAPxx> <out prefix> [--skill N] [--napps N]
"""
import os
import sys
import time
import json
import argparse
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.setrecursionlimit(100000)

from net import wad as W                 # noqa: E402
from net import compile as C             # noqa: E402
from net import machine                  # noqa: E402
from game import defs, geom              # noqa: E402


def initial_state(st, m, w, skill, gamemap, respawn=0, fast=0, nomonsters=0):
    from game import specials
    v = np.zeros(st.size, np.int64)

    def put(name, val):
        off, n, lo, hi = st.vars[name]
        val = np.broadcast_to(np.asarray(val, np.int64), (n,))
        v[off:off + n] = val

    FU = defs.FU
    put('sec_floor', m.sec_floor)
    put('sec_ceil', m.sec_ceil)
    put('sec_light', m.sec_light)
    put('sec_special', m.sec_special)
    put('sec_floorpic', m.sec_floorpic)
    put('sec_ceilpic', m.sec_ceilpic)
    put('sec_mover', -1)
    put('sec_sndtarget', -1)
    put('ln_special', m.lspecial)
    put('sd_top', m.side_top)
    put('sd_mid', m.side_mid)
    put('sd_bot', m.side_bot)
    put('sd_bh', specials.TEXH[m.side_bot])
    put('sd_xoff', np.array([s[0] for s in m.sides], np.int64) * FU)
    for f in ('target', 'tracer', 'player', 'cell'):
        put('mo_' + f, -1)
    put('mo_movedir', 8)
    put('p0_ingame', 1)
    put('p0_mo', -1)
    put('p0_attacker', -1)
    put('p0_pending', 10)
    put('skill', skill)
    put('gamemap', gamemap)
    put('nonetgame', 1)
    put('respawnmon', int(skill == 4 or respawn))
    put('fastmon', int(skill == 4 or fast))
    put('nomonsters', nomonsters)
    for name in ('cursor', 'linetarget', 'spawned', 'tm_thing', 'tm_ceilline', 'tr_id'):
        put(name, -1)
    put('spechit', -1)
    put('btn_line', -1)
    return v


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('iwad')
    ap.add_argument('map')
    ap.add_argument('out')
    ap.add_argument('--skill', type=int, default=2)
    ap.add_argument('--napps', type=int, default=defs.Cfg.NAPPS)
    ap.add_argument('--restart', help='folder with the states after the level start for random index 0..255 '
                    '(r<N>.state, made by the host with --rnd0 N --dump-setup); enables level restarts')
    a = ap.parse_args()
    t0 = time.time()
    w = W.Wad(a.iwad)
    m = W.Map(w, a.map)
    defs.load_state_tables(w)
    geom.M = m
    from game import specials
    specials.init_tables(w)
    from game import tic  # registers every phase
    st = C.State()
    defs.declare_state(st, m)
    print('state: %d numbers' % st.size)
    print('phases: %d, services: %d' % (len(machine.PHASES), len(machine.SERVICES)))
    # the phases of the level start only run in the level start's own step block
    step = machine.build_step(st, 'step', exclude=tic.SETUP_ONLY)
    setstep = machine.build_step(st, 'setstep')
    t1 = time.time()
    print('traced in %.1fs' % (t1 - t0))
    after = None
    if a.restart:
        after = np.stack([np.fromfile('%s/r%d.state' % (a.restart, r), dtype='<i8') for r in range(256)])
        assert after.shape[1] == st.size, 'restart states have the wrong size'
    begin = tic.build_begin(st, 'begin', 'TIC_START', restart=after)
    setup = tic.build_begin(st, 'setup', 'SETUP')
    prog = C.Program(st)
    ib = prog.add_block(begin)
    iset = prog.add_block(setup)
    istep = prog.add_block(step)
    isetstep = prog.add_block(setstep)
    prog.build()
    t2 = time.time()
    print('compiled in %.1fs' % (t2 - t1))
    for name, s in prog.stats:
        print(name, s)
    prog.write(a.out + '.nnet', [(ib, 1), (istep, a.napps)])
    gamemap = int(a.map[3:]) if a.map.startswith('MAP') else int(a.map[3])
    v = initial_state(st, m, w, a.skill, gamemap)
    v.astype('<i8').tofile(a.out + '.state')
    meta = json.load(open(a.out + '.nnet.json'))
    meta['blocks'] = {'begin': ib, 'setup': iset, 'step': istep, 'setstep': isetstep}
    meta['phases'] = {n: machine.PHASE_ID[n] for n, _ in machine.PHASES}
    meta['map'] = a.map
    json.dump(meta, open(a.out + '.nnet.json', 'w'), indent=0)
    # plain-text helpers for the host program: state layout, block numbers, and the picture of each state
    with open(a.out + '.layout', 'w') as f:
        f.write('blocks %d %d %d napps %d setstep %d\n' % (ib, iset, istep, a.napps, isetstep))
        for name in st.order:
            off, n, lo, hi = st.vars[name]
            f.write('%s %d %d\n' % (name, off, n))
    with open(a.out + '.frames', 'w') as f:
        f.write('%d\n' % len(defs.ST_SPRITE))
        for sp, fr in zip(defs.ST_SPRITE, defs.ST_FRAME):
            f.write('%d %d\n' % (sp, fr))
    print('written %s.nnet (%.1fs total)' % (a.out, time.time() - t0))


if __name__ == '__main__':
    main()
