#!/usr/bin/env python3
"""Records a demo that exercises the possession variant by closed-loop control:
each decision replays the demo so far with -statedump and reads the state."""
import json, math, struct, subprocess, sys, os
B = os.path.expanduser('~/work/possession/target/release/doom-rs')
IWAD, EP, MAP, SKILL, OUT, NTICS = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], int(sys.argv[6])
things = json.load(open(os.path.expanduser('~/work/possession/data/things.json')))['data']
POSS = {'zombieman','shotgun guy','arch-vile','revenant','mancubus','chaingunner','imp','demon','spectre','cacodemon','baron','hell knight','arachnotron','pain elemental','SS soldier'}
cmds = []
def demo():
    h = bytes([109, SKILL, EP, MAP, 0, 0, 0, 0, 0, 1, 0, 0, 0])
    return h + b''.join(struct.pack('bbBB', *c) for c in cmds) + b'\x80'
def state():
    open('/tmp/bot.lmp', 'wb').write(demo())
    n = len(cmds) - 1
    subprocess.run([B, '-iwad', IWAD] + os.environ.get('BOTARGS', '').split() + ['-playdemo', '/tmp/bot.lmp', '-nodraw', '-statehash', '/tmp/bot.txt', '-statedump', str(n)], check=True, capture_output=True)
    return json.load(open(f'/tmp/bot.txt.{n}.json'))
def objs(d):
    M = d['M']; n = M[0]; out = []
    for i in range(n):
        v = M[1 + i * 26: 1 + (i + 1) * 26]
        out.append(dict(i=i, tgt=v[23], typ=v[0], x=v[1] / 65536, y=v[2] / 65536, z=v[3]/65536, angle=v[4] & 0xffffffff, health=v[12], state=v[13], flags=v[17] & 0xffffffff, player=v[25]))
    return out
def ang(a): return a * 2 * math.pi / 2**32
log = []
phase = 'hunt'; target = None; host_tics = 0; ended = 0
cmds.append((0, 0, 0, 0))
while len(cmds) < NTICS:
    d = state(); O = objs(d); P = d['P']; V = d['V']
    me = [o for o in O if o['player'] == 0][0]
    host = V[1]
    hostobj = O[host] if host >= 0 else None
    eye = hostobj or me
    alive = [o for o in O if things[o['typ']]['label'] in POSS and o['health'] > 0 and o['i'] != host]
    def aimcmd(t, fire, fwd):
        want = math.atan2(t['y'] - eye['y'], t['x'] - eye['x'])
        diff = (want - ang(eye['angle']) + math.pi) % (2 * math.pi) - math.pi
        turn = max(-127, min(127, int(diff / (2 * math.pi) * 65536 / 256)))
        b = 1 if (fire and abs(diff) < 0.08) else 0
        return (fwd if abs(diff) < 0.5 else 0, 0, turn & 0xff, b)
    if host >= 0:
        host_tics += 1
        if phase != 'host':
            log.append((len(cmds), 'possessed', things[hostobj['typ']]['label'], 'time', V[0]))
            phase = 'host'
        others = sorted(alive, key=lambda o: (o['x'] - eye['x'])**2 + (o['y'] - eye['y'])**2)
        if os.environ.get('NORELEASE') is None and host_tics > 400 and host_tics < 405:
            c = (0, 0, 0, 64)  # release
        elif others and host_tics % 60 < 40:
            c = aimcmd(others[0], True, 25 if host_tics % 60 < 20 else 0)
        else:
            c = (50, 10, 4, 0)
        cmds.append(c); continue
    if phase == 'host':
        log.append((len(cmds), 'possession ended', 'health', P[14]))
        phase = 'hunt'; target = None; host_tics = 0; ended += 1
    if P[1] != 0:
        log.append((len(cmds), 'dead')); cmds.append((0, 0, 0, 2)); continue
    awake = [o for o in alive if o['tgt'] == me['i']]
    if not awake:
        cmds.append((25 if (len(cmds)//70)%2 else 0, 0, 3 if (len(cmds)//70)%2 else 0, 1 if len(cmds) % 40 == 20 else 0)); continue
    alive = sorted(awake, key=lambda o: (things[o['typ']]['label'] == 'zombieman', (o['x'] - me['x'])**2 + (o['y'] - me['y'])**2))
    t = target if target is not None and any(o['i'] == target['i'] for o in alive) else alive[0]
    t = [o for o in alive if o['i'] == t['i']][0]; target = t
    half = things[t['typ']]['health'] // 2
    dist = math.hypot(t['x'] - me['x'], t['y'] - me['y'])
    if t['health'] > half:
        c = aimcmd(t, True, 0)
        if c[3] and len(cmds) % 2: c = (c[0], c[1], c[2], 0)  # release to refire
    elif dist > 70:
        c = aimcmd(t, False, 50)
    else:
        c = aimcmd(t, False, 0)
        if c[0] == 0 and abs(c[2] if c[2] < 128 else c[2]-256) <= 1:
            c = (0, 0, 0, 64 if len(cmds) % 2 else 0)
    cmds.append(c)
open(OUT, 'wb').write(demo())
for l in log: print(*l)
print('tics', len(cmds), 'possessions ended', ended)
