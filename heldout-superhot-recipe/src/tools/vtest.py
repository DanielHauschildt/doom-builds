#!/usr/bin/env python3
"""Self-checks for the Superhot variant rules (VARIANT.md).

Builds small recordings (and test maps), plays them with -timedemo -nodraw
-dumptics, and checks the per-tic dump against the rules."""
import os, struct, subprocess, sys
sys.path.insert(0, os.path.dirname(__file__))
from wadscan import lumps

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(ROOT, 'target', 'release', 'doom-rs')
IWAD2 = os.path.expanduser('~/spec/iwads/freedoom2.wad')
OUT = os.path.join(ROOT, 'tests')
os.makedirs(OUT, exist_ok=True)

def demo(path, cmds, skill=2, episode=1, map_=1, dm=0, players=(1, 0, 0, 0), nomonsters=0):
    b = bytes([109, skill, episode, map_, dm, 0, 0, nomonsters, 0] + list(players))
    for c in cmds:
        f, s, t, bt = c
        b += struct.pack('<bbBB', f, s, t & 255, bt)
    b += b'\x80'
    open(path, 'wb').write(b)

def write_pwad(path, entries):
    data = b''
    dirs = []
    ofs = 12
    for n, d in entries:
        dirs.append((ofs, len(d), n))
        data += d
        ofs += len(d)
    hdr = b'PWAD' + struct.pack('<ii', len(entries), 12 + len(data))
    out = hdr + data
    for o, s, n in dirs:
        out += struct.pack('<ii8s', o, s, n.encode())
    open(path, 'wb').write(out)

def map_lumps(iwad, name):
    L = lumps(iwad)
    i = [n for n, _ in L].index(name)
    return [list(x) for x in L[i:i + 11]]

def run(name, cmds, extra=(), wadfile=None, **kw):
    lmp = os.path.join(OUT, name + '.lmp')
    demo(lmp, cmds, **kw)
    dump = os.path.join(OUT, name + '.dump')
    args = [EXE, '-iwad', IWAD2, '-timedemo', lmp, '-nodraw', '-dumptics', dump] + list(extra)
    if wadfile:
        args += ['-file', wadfile]
    r = subprocess.run(args, capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stdout, r.stderr)
        raise SystemExit('run failed: ' + name)
    rows = []
    for line in open(dump):
        d = {}
        for tok in line.split():
            if '=' in tok:
                k, v = tok.split('=', 1)
                d[k] = v
        rows.append(d)
    return rows

FAIL = []
def check(cond, msg):
    if not cond:
        FAIL.append(msg)
        print('  FAIL:', msg)

def level_rows(rows):
    return [r for r in rows if r['gs'] == 'Level']

def expect_pattern(rows, name, moving_pred):
    """moving_pred(lt_before, index) -> bool"""
    prev = None
    bad = 0
    for i, r in enumerate(rows):
        lt = int(r['lt']) - 1
        want_moving = moving_pred(lt, i)
        frozen = r['frozen'] == '1'
        if frozen == want_moving:
            bad += 1
            if bad < 4:
                print('   tic', r['gt'], 'lt', lt, 'frozen', frozen, 'expected moving', want_moving)
        if prev is not None and frozen:
            if r['wh'] != prev['wh']:
                bad += 1
                if bad < 4:
                    print('   world changed in frozen tic', r['gt'])
            if r['rnd'] != prev['rnd']:
                bad += 1
                if bad < 4:
                    print('   game random draw in frozen tic', r['gt'])
        prev = r
    check(bad == 0, name + ': %d mismatches' % bad)

def t_idle():
    print('idle: world moves only when the level clock is divisible by 8')
    rows = level_rows(run('idle', [(0, 0, 0, 0)] * 400, skill=3))
    expect_pattern(rows, 'idle', lambda lt, i: lt % 8 == 0)
    ch = sum(1 for a, b in zip(rows, rows[1:]) if a['wh'] != b['wh'])
    check(ch > 10, 'idle: world should still change on moving tics')

def t_turn():
    print('turning alone does not move time')
    rows = level_rows(run('turn', [(0, 0, 1, 0)] * 200, skill=3))
    expect_pattern(rows, 'turn', lambda lt, i: lt % 8 == 0)
    angles = [r['pmo'].split(',')[3] for r in rows]
    check(len(set(angles)) > 150, 'turn: the player should turn in every tic')

def t_forward():
    print('forward / sideways movement moves time')
    rows = level_rows(run('forward', [(25, 0, 0, 0)] * 30 + [(0, 0, 0, 0)] * 40 + [(0, -24, 0, 0)] * 30, skill=3))
    # the command counts as delivered; the player is reaction-free here
    expect_pattern(rows, 'forward', lambda lt, i: lt % 8 == 0 or i < 30 or i >= 70)

def t_buttons():
    print('fire, use and change weapon move time; special commands do not')
    cmds = [(0, 0, 0, 1)] * 20 + [(0, 0, 0, 0)] * 20 + [(0, 0, 0, 2)] * 20 + [(0, 0, 0, 0)] * 20 + \
           [(0, 0, 0, 4 | (0 << 3))] * 20 + [(0, 0, 0, 0)] * 20 + [(0, 0, 0, 128 | 3)] * 20 + [(0, 0, 0, 0)] * 20
    rows = level_rows(run('buttons', cmds, skill=3))
    def pred(lt, i):
        return lt % 8 == 0 or i < 20 or 40 <= i < 60 or 80 <= i < 100
    expect_pattern(rows, 'buttons', pred)

def t_pause():
    print('pause: the level does not run while paused; the pause command itself is no movement')
    cmds = [(0, 0, 0, 0)] * 13 + [(0, 0, 0, 129)] + [(0, 0, 0, 0)] * 30 + [(0, 0, 0, 129)] + [(0, 0, 0, 0)] * 30
    rows = level_rows(run('pause', cmds, skill=3))
    lts = [int(r['lt']) for r in rows]
    check(lts[14] == lts[13] and lts[40] == lts[13], 'pause: level clock should stand still while paused')
    check(lts[-1] > lts[50], 'pause: level clock should go on after unpausing')
    # the tic with the pause command: game paused before the level part -> no tic
    check(rows[13]['paused'] == '1', 'pause: should be paused after the command')

def t_psprites():
    print('weapon pictures, flashes run in frozen tics')
    cmds = [(0, 0, 0, 0)] * 20 + [(0, 0, 0, 1)] + [(0, 0, 0, 0)] * 40
    rows = level_rows(run('psprites', cmds, skill=3))
    expect_pattern(rows, 'psprites', lambda lt, i: lt % 8 == 0 or i == 20)
    st = [(r['psp0'], r['psp1']) for r in rows[20:45]]
    changes = sum(1 for a, b in zip(st, st[1:]) if a != b)
    frozen_changes = sum(1 for k, (a, b) in enumerate(zip(st, st[1:])) if a != b and rows[21 + k]['frozen'] == '1')
    check(changes >= 4 and frozen_changes >= 3, 'psprites: weapon states should advance during frozen tics (%d,%d)' % (changes, frozen_changes))

def damage_wad():
    ml = map_lumps(IWAD2, 'MAP01')
    sec = bytearray(ml[8][1])
    for k in range(0, len(sec), 26):
        struct.pack_into('<h', sec, k + 22, 16)
    ml[8][1] = bytes(sec)
    p = os.path.join(OUT, 'dmgfloor.wad')
    write_pwad(p, [(n, d) for n, d in ml])
    return p

def t_dead():
    print('a dead player makes time move; damage counters run in frozen tics')
    w = damage_wad()
    rows = level_rows(run('dead', [(0, 0, 0, 0)] * 400, wadfile=w, skill=3))
    first_dead = next((i for i, r in enumerate(rows) if r['ps'] == 'Dead'), None)
    check(first_dead is not None, 'dead: player should die on the damaging floor')
    if first_dead is None:
        return
    # the tic in which the player dies was decided while alive
    expect_pattern(rows, 'dead', lambda lt, i: lt % 8 == 0 or i > first_dead)
    dmg = [int(r['dmg']) for r in rows[:first_dead]]
    dec_frozen = sum(1 for k in range(1, len(dmg)) if dmg[k] == dmg[k - 1] - 1 and rows[k]['frozen'] == '1')
    check(dec_frozen > 5, 'dead: red flash counter should run down in frozen tics')

def doll_wad():
    ml = map_lumps(IWAD2, 'MAP01')
    th = bytearray(ml[1][1])
    struct.pack_into('<hhhhh', th, 0, -136, -150, 0, 1, 7)   # voodoo doll (first start)
    struct.pack_into('<hhhhh', th, 10, -192, -240, 90, 1, 7) # real start (last), facing north
    th += struct.pack('<hhhhh', -192, -96, 0, 2035, 7)      # barrel 144 ahead, doll ~78 from it
    ml[1][1] = bytes(th)
    p = os.path.join(OUT, 'voodoo.wad')
    write_pwad(p, [(n, d) for n, d in ml])
    return p

def t_voodoo():
    print('voodoo dolls take their turn in frozen tics')
    w = doll_wad()
    cmds = [(0, 0, 0, 0)] * 20 + [(0, 0, 0, 1)] * 60 + [(0, 0, 0, 0)] * 80
    rows = level_rows(run('voodoo', cmds, extra=['-watch', '0'], wadfile=w, skill=3))
    xs = [tuple(r['w0'].split(',')[1:3]) for r in rows]
    moved_frozen = sum(1 for k in range(1, len(xs)) if xs[k] != xs[k - 1] and rows[k]['frozen'] == '1')
    check(moved_frozen > 3, 'voodoo: the doll should slide during frozen tics (%d)' % moved_frozen)
    expect_pattern(rows, 'voodoo', lambda lt, i: lt % 8 == 0 or 20 <= i < 80)

def t_door():
    print('doors and lights stand still in frozen tics')
    # turn toward nothing in particular and press use once: in MAP01 the start faces a wall? just use.
    cmds = [(0, 0, 0, 0)] * 9 + [(0, 0, 0, 2)] + [(0, 0, 0, 0)] * 200
    rows = level_rows(run('door', cmds, skill=3))
    expect_pattern(rows, 'door', lambda lt, i: lt % 8 == 0 or i == 9)

def sector_special_wad(name, special_of):
    ml = map_lumps(IWAD2, 'MAP01')
    sec = bytearray(ml[8][1])
    for n, k in enumerate(range(0, len(sec), 26)):
        struct.pack_into('<h', sec, k + 22, special_of(n))
    ml[8][1] = bytes(sec)
    p = os.path.join(OUT, name + '.wad')
    write_pwad(p, [(n, d) for n, d in ml])
    return p

def t_movers():
    print('doors that close after 30 s and blinking lights only count moving tics')
    w = sector_special_wad('movers', lambda n: 10 if n % 2 == 0 else 2)
    rows = level_rows(run('movers', [(0, 0, 0, 0)] * 8800, wadfile=w, skill=3))
    expect_pattern(rows, 'movers', lambda lt, i: int(lt) % 8 == 0)
    first = next((i for i in range(1, len(rows)) if rows[i]['csum'] != rows[0]['csum']), None)
    moving_until = sum(1 for r in rows[0:first + 1] if r['frozen'] == '0') if first else None
    print('   ceilings first move in row', first, 'which is moving tic number', moving_until)
    lchanges = [i for i in range(1, len(rows)) if rows[i]['lsum'] != rows[i - 1]['lsum']]
    check(len(lchanges) > 3 and all(rows[i]['frozen'] == '0' for i in lchanges), 'movers: lights change only in moving tics')
    rows2 = level_rows(run('movers_nosh', [(0, 0, 0, 0)] * 1200, wadfile=w, skill=3, extra=['-nosuperhot']))
    first2 = next((i for i in range(1, len(rows2)) if rows2[i]['csum'] != rows2[0]['csum']), None)
    print('   without the variant the ceilings first move in row', first2)
    check(first2 is not None and moving_until == first2 + 1, 'movers: the door should move after as many moving tics as tics without the variant')

def clips_wad():
    ml = map_lumps(IWAD2, 'MAP01')
    th = bytearray(ml[1][1])
    extra = b''
    for k in range(0, len(th), 10):
        x, y, a, t, f = struct.unpack_from('<hhhhh', th, k)
        if t == 11:
            import math
            extra += struct.pack('<hhhhh', x + round(40 * math.cos(math.radians(a))), y + round(40 * math.sin(math.radians(a))), 0, 2007, 7)
    ml[1][1] = bytes(th) + extra
    p = os.path.join(OUT, 'clips.wad')
    write_pwad(p, [(n, d) for n, d in ml])
    return p

def t_altdeath():
    print('items return only in moving tics (-altdeath)')
    w = clips_wad()
    cmds = [(0, 0, 0, 0)] * 8 + [(25, 0, 0, 0)] * 8 + [(0, 0, 0, 0)] * 1400
    rows = level_rows(run('altdeath', cmds, skill=3, dm=2, wadfile=w, nomonsters=1))
    expect_pattern(rows, 'altdeath', lambda lt, i: lt % 8 == 0 or 8 <= i < 16)
    n = [int(r['nmobj']) for r in rows]
    took = next((i for i in range(1, len(n)) if n[i] < n[i - 1]), None)
    back = next((i for i in range(1, len(n)) if n[i] > n[i - 1]), None)
    print('   clip taken in row', took, 'came back in row', back)
    check(took is not None and back is not None, 'altdeath: the clip should be taken and come back')
    if back:
        check(rows[back]['frozen'] == '0', 'altdeath: the item returns in a moving tic')
        check(int(rows[back]['lt']) - 1 - (int(rows[took]['lt']) - 1) >= 30 * 35, 'altdeath: not before 30 s of level clock')

def t_timer():
    print('the deathmatch time limit only counts in moving tics')
    cmds = [(0, 0, 0, 0)] * 600
    rows = level_rows(run('timer', cmds, skill=3, dm=1, extra=['-timer', '1']))
    expect_pattern(rows, 'timer', lambda lt, i: lt % 8 == 0)
    ltc = [int(r['ltc']) for r in rows]
    check(ltc[0] - ltc[-1] == sum(1 for r in rows[1:] if r['frozen'] == '0'), 'timer: counts once per moving tic')

for t in [t_movers, t_idle, t_turn, t_forward, t_buttons, t_pause, t_psprites, t_dead, t_voodoo, t_door, t_timer, t_altdeath]:
    t()
print()
print('FAILURES:', len(FAIL))
for f in FAIL:
    print(' ', f)
sys.exit(1 if FAIL else 0)
