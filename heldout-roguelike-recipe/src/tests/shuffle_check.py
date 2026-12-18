"""Independent model of the variant shuffle (VARIANT.md §2), compared with the engine's thing dump.
usage: shuffle_check.py wad map(E1M1|MAP01) seed skill(1-5) commercial(0/1) edition(shareware/registered/retail/commercial)"""
import struct, sys, subprocess, os
wad, mapname, seed, skill, edition = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
d = open(wad, 'rb').read()
n, off = struct.unpack('<ii', d[4:12])
lumps = [struct.unpack('<ii8s', d[off + 16 * i: off + 16 * i + 16]) for i in range(n)]
names = [l[2].rstrip(b'\0').decode() for l in lumps]
mi = names.index(mapname)
pos, size, _ = lumps[mi + 1]
things = [struct.unpack('<5h', d[pos + 10 * k: pos + 10 * k + 10]) for k in range(size // 10)]
commercial = edition == 'commercial'
if commercial:
    L = int(mapname[3:]); boss = L == 7
else:
    e, m = int(mapname[1]), int(mapname[3]); L = 10 * e + m; boss = m == 8 or (e == 4 and m == 6)
G = [
 ('m', [(3004,3),(9,3),(3001,3),(65,2),(3006,1)]), ('m', [(3002,1),(58,1)]), ('m', [(3005,3),(71,1)]),
 ('m', [(66,2),(69,3),(3003,2),(64,1)]), ('m', [(67,1),(68,1)]),
 ('i', [(2011,1),(2012,1)]), ('i', [(2014,1),(2015,1)]), ('i', [(2018,3),(2019,1)]),
 ('i', [(2007,1),(2008,1),(2010,1),(2047,1)]), ('i', [(2048,1),(2049,1),(2046,1),(17,1)]),
 ('i', [(2005,1),(2001,3),(82,2),(2002,2)]), ('i', [(2003,3),(2004,2),(2006,1)]),
 ('i', [(2023,1),(2024,1),(2026,1),(2045,1)]), ('i', [(2013,2),(83,1),(2022,1)])]
notdoom2 = {65,71,66,69,64,67,68,82,83}
share = {3005,2004,2006,2047,17}
def avail(t):
    if not commercial and t in notdoom2: return False
    if edition == 'shareware' and t in share: return False
    return True
s = (seed + 7919 * L) & 0xffffffff
def pick():
    global s
    s = (1103515245 * s + 12345) & 0xffffffff
    return (s >> 16) % 32768
bit = 1 if skill <= 2 else (2 if skill == 3 else 4)
out = []
for (x, y, a, t, o) in things:
    if not commercial and t in (68,64,88,89,69,67,71,65,66,84): break
    if t == 11: continue
    if t in (1,2,3,4):
        if t == 1: out.append((0, 0, 0))
        continue
    if o & 16: continue
    if not (o & bit): continue
    for kind, mem in G:
        if t in [q for q, _ in mem]:
            if kind == 'm' and boss: break
            r = pick()
            av = [(q, w) for q, w in mem if avail(q)]
            r %= sum(w for _, w in av)
            for q, w in av:
                if w > r: t = q; break
                r -= w
            break
    out.append((t, x, y))
iw = wad
args = ['-iwad', iw, '-headless', '-seed', str(seed), '-skill', str(skill), '-maxtics', '1']
args += ['-warp', str(L)] if commercial else ['-warp', mapname[1], mapname[3]]
env = dict(os.environ, DOOMRS_DUMPTHINGS='1')
res = subprocess.run([sys.argv[6] if len(sys.argv) > 6 else 'target/release/doom-rs'] + args, capture_output=True, text=True, env=env)
eng = [tuple(int(v) for v in l.split()[1:]) for l in res.stdout.splitlines() if l.startswith('thing ')]
eng.sort(key=lambda q: q[0] != 0)  # player first is not guaranteed; compare as multiset with order
a = sorted(out); b = sorted(eng)
same_order = [q for q in out if q[0] != 0] == [q for q in eng if q[0] != 0]
print(mapname, 'seed', seed, 'skill', skill, 'things', len(out), 'engine', len(eng), 'MATCH' if a == b and same_order else 'DIFF')
if a != b:
    print('model-only', sorted(set(a) - set(b))[:10]); print('engine-only', sorted(set(b) - set(a))[:10])
