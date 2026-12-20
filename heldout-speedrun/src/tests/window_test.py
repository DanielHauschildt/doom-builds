#!/usr/bin/env python3
"""Plays freedoom1 in the SDL window (offscreen driver) with scripted keys sent
through SDL's event queue: menu -> new game, walk, automap, save via menu,
Backspace restart, load via menu, F10 + y. Checks the game state per tic and
that 35 tics/s are kept. Usage: window_test.py <doom-rs> <iwad dir> <work dir>"""
import os, re, shutil, subprocess, sys
BIN, IWADS, WORK = sys.argv[1:4]
shutil.rmtree(WORK, ignore_errors=True)
os.makedirs(os.path.join(WORK, 'sv'))
open(os.path.join(WORK, 'win.txt'), 'w').write('''30 press esc
40 press enter
50 press enter
70 press enter
120 down up
160 up up
180 press tab
200 press tab
220 press f2
225 press enter
228 press a
231 press enter
260 press backspace
320 press f3
325 press enter
380 press f10
390 press y
''')
env = dict(os.environ, SDL_VIDEODRIVER='offscreen', SDL_AUDIODRIVER='dummy')
r = subprocess.run([BIN, '-iwad', os.path.join(IWADS, 'freedoom1.wad'), '-config', 'c.cfg', '-savedir', 'sv',
                    '-script', 'win.txt', '-framestats', '-statelog', 'win.log'],
                   cwd=WORK, env=env, capture_output=True, text=True, timeout=120)
L = open(os.path.join(WORK, 'win.log')).read().splitlines()
def f(i, k):
    m = re.search(k + r'=(-?\w+)', L[i - 1]); return m.group(1) if m else None
fails = 0
def check(name, ok, info=''):
    global fails
    print(('PASS ' if ok else 'FAIL ') + name + ('' if ok else ' ' + str(info)))
    fails += 0 if ok else 1
check('program ended by the quit question', r.returncode == 0 and len(L) < 600, (r.returncode, len(L)))
check('menu opened on the title screen', f(40, 'menu') == '1' and f(40, 'st') == 'DemoScreen')
check('new game started from the menu', f(100, 'st') == 'Level' and f(100, 'menu') == '0')
check('walked forward with the arrow key', int(f(170, 'x')) > int(f(110, 'x')) + 100, (f(110, 'x'), f(170, 'x')))
check('automap opened and closed (game runs on)', int(f(210, 'lt')) > int(f(170, 'lt')))
check('save menu froze the game', f(230, 'menu') == '1' and f(230, 'lt') == f(222, 'lt'))
check('saved game written', os.path.exists(os.path.join(WORK, 'sv', 'doomsav0.dsg')))
rs = [i for i in range(250, 275) if int(f(i, 'lt')) <= 1]
check('Backspace restarted the level', rs and f(rs[0], 'x') == '-416', rs)
ld = [i for i in range(320, 340) if int(f(i, 'lt')) > 100]
check('load menu restored the saved game', ld and f(ld[0], 'x') == '-84', ld)
m = re.search(r'late_tics (\d+) max_frame_gap_ms ([\d.]+)', r.stdout + r.stderr)
check('frame stats printed', m is not None, r.stdout[-300:])
if m:
    check('no late tics (35 tics/s kept)', int(m.group(1)) <= 2, m.group(0))
    check('no frame gap over 100 ms', float(m.group(2)) < 100, m.group(0))
print('FAILED %d' % fails if fails else 'ALL PASSED')
sys.exit(1 if fails else 0)
