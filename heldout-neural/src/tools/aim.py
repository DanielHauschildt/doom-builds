"""Plausibility of a playback: for every tic in which the recording fires, list the monsters that the player could see
(only one-sided walls block here) and their angle from the player's view and distance.
usage: aim.py RUNDIR [tic0 tic1 [MAP DEMO]]"""
import os, sys, struct, math
here = os.path.dirname(__file__)
sys.path.insert(0, os.path.join(here, '..', 'src'))
from net import wad as W

run = sys.argv[1]
t0, t1 = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 3 else (0, 99999)
mapname, demo = (sys.argv[4], sys.argv[5]) if len(sys.argv) > 5 else ('MAP03', 'DEMO1')
w = W.Wad(os.path.expanduser('~/spec/iwads/freedoom2.wad'))
mi = w.num(mapname)
L = w.lump(mi + 2)
V = w.lump(mi + 4)
verts = [struct.unpack_from('<hh', V, 4 * i) for i in range(len(V) // 4)]
walls = []
for i in range(len(L) // 14):
    a, b, fl, sp, tg, s1, s2 = struct.unpack_from('<7h', L, 14 * i)
    if s2 == -1:
        walls.append((verts[a], verts[b]))
d = w.get(demo)
cmds = [struct.unpack_from('<bbbB', d, 13 + 4 * i) for i in range((len(d) - 14) // 4)]


def cross(p, q, a, b):
    def o(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    return o(p, q, a) * o(p, q, b) < 0 and o(a, b, p) * o(a, b, q) < 0


def los(p, q):
    return not any(cross(p, q, a, b) for a, b in walls)


pl = {}
for ln in open(os.path.join(run, 'log.txt')):
    f = ln.split('|')[1].split()
    kv = dict(zip(f[1::2], f[2::2]))
    pl[int(f[0])] = (int(kv['x']) / 65536, int(kv['y']) / 65536, int(kv['ang']) / 2 ** 32 * 360, int(kv['hp']))
mons = {}
for ln in open(os.path.join(run, 'mlog.txt')):
    f = list(map(int, ln.split()))
    mons[f[0]] = [tuple(f[i:i + 4]) for i in range(1, len(f), 4)]
for t in range(max(t0, 1), min(t1, len(cmds))):
    if not (cmds[t][3] & 1) or t not in pl or t not in mons:
        continue
    x, y, a, hp = pl[t]
    vis = []
    for s, mx, my, mhp in mons[t]:
        if mhp <= 0:
            continue
        da = (math.degrees(math.atan2(my - y, mx - x)) - a + 180) % 360 - 180
        dist = math.hypot(mx - x, my - y)
        if abs(da) < 60 and los((x, y), (mx, my)):
            vis.append('#%d %+.0f° %.0f' % (s, da, dist))
    print('%d hp %d at %.0f,%.0f ang %.0f: %s' % (t, hp, x, y, a, ', '.join(vis) or '-'))
