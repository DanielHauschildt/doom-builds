#!/usr/bin/env python3
"""Build: concatenate src/*.wat, substitute @named constants, emit data/*.json as data segments.

Constants come from src/const.txt:
  const NAME expr | enum [start:] A B C | struct NAME f1 f2:words ... | bss NAME bytes
Names in WAT are written @NAME ; @'ABCDEFGH' is an 8-char name packed little-endian in an i64.
"""
import json, re, struct, subprocess, sys, os, glob
D = os.environ.get('DOOM_SPEC_DATA') or ('data' if os.path.isdir('data') else '/home/doombuild/spec/data')
J = lambda n: json.load(open(f'{D}/{n}.json'))['data']
C = {}
def ev(s):
    return eval(re.sub(r"[A-Za-z_][\w.]*", lambda m: m.group(0) if re.fullmatch(r'0x[0-9a-fA-F]+', m.group(0)) else str(C[m.group(0)]), re.sub(r'0x[0-9a-fA-F]+', lambda m: str(int(m.group(0), 16)), s)))
E = J('enums')
for lst in E.values():
    if isinstance(lst, list):
        for i, n in enumerate(lst): C[n] = i
C.update(J('mobjflags'))
addr = 4096
def place(n, size, align=16):
    global addr
    addr = (addr + align - 1) & -align
    C[n] = addr; addr += size
    return C[n]
# UI strings (spec chapter 10, appendix A): STR_<NAME> = index into strtab {name ptr, text ptr}
STRS = [l.rstrip('\n').split(' = ', 1) for l in open('data/strings.txt')]
for i, (n, _) in enumerate(STRS): C['STR_' + n] = i
C['NUMSTRS'] = len(STRS)
lines = []
cur = ''
for l in open('src/const.txt'):
    l = l.split('#')[0].rstrip()
    if not l.strip(): continue
    if l[0] in ' \t': lines[-1] += ' ' + l.strip()
    else: lines.append(l)
bss = []; late = []
for l in lines:
    k, rest = l.split(None, 1)
    if k == 'const':
        
        n, e = rest.split(None, 1)
        try: C[n] = ev(e)
        except KeyError: late.append((n, e))        # refers to an address placed below
    elif k == 'enum':
        t = rest.split(); i = 0
        if t[0].endswith(':'): i = ev(t[0][:-1]); t = t[1:]
        for n in t: C[n] = i; i += 1
    elif k == 'struct':
        t = rest.split(); o = 0
        for f in t[1:]:
            f, _, w = f.partition(':'); C[f'{t[0]}.{f}'] = o; o += 4 * (ev(w) if w else 1)
        C[t[0] + '.SIZE'] = o
    elif k == 'bss': bss.append(rest.split(None, 1))
# ---- JSON tables -> data segments
segs = []
def seg(n, b): place(n, len(b)); segs.append((C[n], b))
W = lambda v: b''.join(struct.pack('<I', x & 0xffffffff) for x in v)
N8 = lambda s: s.upper().encode().ljust(8, b'\0')
for t in ('finetangent', 'finesine', 'tantoangle'): seg(t, W(J(t)))
C['finecosine'] = C['finesine'] + 8192
seg('rndtable', bytes(J('rndtable')))
seg('states', W(v for s in J('states') for v in (s['sprite_index'], s['frame_raw'], s['tics'], C[s['action']] if s['action'] else 0, s['nextstate_index'], s['misc1'], s['misc2'])))
MI = 'doomednum spawnstate spawnhealth seestate seesound reactiontime attacksound painstate painchance painsound meleestate missilestate deathstate xdeathstate deathsound speed radius height mass damage activesound flags raisestate'.split()
seg('mobjinfo', W(m[f] for m in J('mobjinfo') for f in MI))
for i, f in enumerate(MI): C['mi.' + f] = i * 4
C['mi.SIZE'] = 92
seg('sprnames', b''.join(s.encode() for s in J('sprnames')))
seg('weaponinfo', W(w[f] for w in J('weaponinfo') for f in ('ammo', 'upstate', 'downstate', 'readystate', 'atkstate', 'flashstate')))
seg('sfxinfo', b''.join(N8('DS' + s['name']) + W((s['singularity'], s['priority'], C[s['link']] if s['link'] else 0, s['link_pitch'], s['link_volume'], 0, 0, 0)) for s in J('sfx')))
seg('musicinfo', b''.join(N8('D_' + s['name']) for s in J('music')))
seg('switches', b''.join(N8(s['name1']) + N8(s['name2']) + W([s['episode']]) for s in J('switches') if s['name1']))
C['NUMSWITCHDEFS'] = len([s for s in J('switches') if s['name1']])
seg('animdefs', b''.join(W([a['istexture']]) + N8(a['endname']) + N8(a['startname']) + W([a['speed']]) for a in J('animdefs') if a['endname']))
C['NUMANIMDEFS'] = len([a for a in J('animdefs') if a['endname']])
seg('gammatable', bytes(v for g in J('gammatable') for v in g))
blob = b''; tab = []
base = (addr + 15) & -16
for n, v in STRS:
    for x in (n, json.loads(v)): tab.append(base + len(blob)); blob += x.encode('latin1') + b'\0'
seg('strblob', blob); assert C['strblob'] == base
seg('strtab', W(tab))
for n, e in bss: place(n, ev(e))
for n, e in late: C[n] = ev(e)
C['HEAPSTART'] = (addr + 65535) & -65536
C['MEMPAGES'] = C['HEAPSTART'] // 65536 + 16
def sub(m):
    if m.group(1): return str(int.from_bytes(m.group(1).encode().ljust(8, b'\0'), 'little'))
    try: return str(C[m.group(2)])
    except KeyError: sys.exit(f'unknown constant @{m.group(2)} in {fn}')
out = ['(module\n']
linemap = []
n = 1
for fn in sorted(glob.glob('src/*.wat')):
    t = open(fn).read()
    if not t.endswith('\n'): t += '\n'
    t = re.sub(r"@'([^']+)'|@([A-Za-z_][\w.]*)", sub, re.sub(r';;[^\n]*', '', t))
    linemap.append((n, fn)); n += t.count('\n'); out.append(t)
esc = lambda b: ''.join(chr(c) if 32 <= c < 127 and c not in (34, 92) else f'\\{c:02x}' for c in b)
for a, b in segs: out.append(f'(data (i32.const {a}) "{esc(b)}")\n')
out.append(')\n')
os.makedirs('build', exist_ok=True)
open('build/doom.wat', 'w').write(''.join(out))
open('build/consts.json', 'w').write(json.dumps(C))
r = subprocess.run(['wat2wasm', '--debug-names', 'build/doom.wat', '-o', 'doom.wasm'], capture_output=True, text=True)
if r.returncode:
    def mp(m):
        ln = int(m.group(1)) - 1
        f = [x for x in linemap if x[0] <= ln]
        return f'{f[-1][1]}:{ln - f[-1][0] + 1}:' if f else m.group(0)
    sys.exit('\n'.join(re.sub(r'build/doom.wat:(\d+):', mp, r.stderr).split('\n')[:int(os.environ.get('N', 60))]))
print('doom.wasm', os.path.getsize('doom.wasm'), 'bytes; heap at', C['HEAPSTART'])
