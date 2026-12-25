#!/usr/bin/env python3
"""Puts the shaders together. It only
 - turns data/*.json into arrays (gen/tables.bin, i32 little endian) and names for their entries,
 - numbers named constants (G_ globals, P_ player fields, OP_ tasks, ...),
 - concatenates the WGSL files of each pipeline.
usage: build.py <data folder> <out folder>"""
import json, os, re, struct, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
data, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
load = lambda n: json.load(open(os.path.join(data, n + '.json')))['data']
ident = lambda s: re.sub(r'[^A-Z0-9]+', '_', s.upper()).strip('_')
TB = 16384                       # tables start here in the state buffer
consts, tab = {}, []
def sect(name, vals):
    consts[name] = TB + len(tab); tab.extend(vals)
sect('T_TAN', load('tangent')); sect('T_SINE', load('sine')); sect('T_ATAN', load('arctangent')); sect('T_RND', load('random'))
st, th, snd, spr = load('states'), load('things'), load('sounds'), load('sprites')
acts = []
for s in st:
    if s['action'] and s['action'] not in acts: acts.append(s['action'])
# actions and tasks are numbered in the order of the cases in the step functions, so that each function covers one range;
# OPE_x is the first number after function step_x
consts_n = 1
for f in ('sim_move', 'sim_play', 'sim_mon', 'sim_spec', 'sim_main'):
    for part in re.split(r'^fn step_', open(os.path.join(root, 'wgsl', f + '.wgsl')).read(), flags=re.M)[1:]:
        for c in re.findall(r'\bcase ((?:OP_|A_)[A-Z0-9_]+(?:, (?:OP_|A_)[A-Z0-9_]+)*):', part):
            for w in c.split(', '):
                if w not in consts: consts[w] = consts_n; consts_n += 1
        consts['OPE_' + re.match(r'\w+', part)[0].upper()] = consts_n
for a in acts:
    if 'A_' + ident(a) not in consts: consts['A_' + ident(a)] = consts_n; consts_n += 1     # nothing happens
v = []
for s in st: v += [s['sprite number'], s['frame'] + (32768 if s['full bright'] else 0), s['duration'],
                   consts['A_' + ident(s['action'])] if s['action'] else 0, s['next'], s['x offset'], s['y offset'], 0]
sect('T_STATES', v)
sn = {s['name']: s['sound'] for s in snd}; sn[None] = 0
g = lambda x: x['state'] if x else 0
v = []
for t in th:
    v += [-1 if t['thing number'] is None else t['thing number'], g(t['first state']), t['health'], g(t['see state']), sn[t['see sound']],
          t['reaction time'], sn[t['attack sound']], g(t['pain state']), t['pain chance'], sn[t['pain sound']], g(t['melee state']),
          g(t['missile state']), g(t['death state']), g(t['gib state']), sn[t['death sound']], t['speed'], t['radius'], t['height'],
          t['mass'], t['damage'], sn[t['active sound']], t['flags'], g(t['raise state']), 0]
    consts['MT_' + ident(t['label'])] = t['type']
sect('T_THINGS', v)
v = []
for w in load('weapons'): v += [w['ammo number'], g(w['raise state']), g(w['lower state']), g(w['ready state']), g(w['fire state']), g(w['flash state']), 0, 0]
sect('T_WEAPONS', v)
for s in snd: consts['sfx_' + s['name']] = s['sound']
for i, s in enumerate(spr): consts['SPR_' + s] = i
def nm(s): b = s.encode().ljust(8, b'\0')[:8]; return list(struct.unpack('<ii', b))
sect('T_SNDPRI', [s['priority'] for s in snd])
v = []
for s in snd: v += nm('DS' + (s['plays instead'] or s['name']).upper())
sect('T_SNDNAME', v)
sect('T_SPRNAME', [struct.unpack('<i', s.encode())[0] for s in spr])
v = []
for s in load('switches'): v += nm(s['off']) + nm(s['on']) + [s['game']]
consts['NSWITCH'] = len(load('switches')); sect('T_SWITCH', v)
v = []
for s in load('animations'): v += [1 if s['kind'] == 'flat' else 0] + nm(s['first']) + nm(s['last'])
consts['NANIM'] = len(load('animations')); sect('T_ANIM', v)
# texts: per text offset, length (both changed by a patch), patch name offset, length, and the number of the first text with the same words
tx = load('texts'); blob = b''; v = []; seen = {}
for i, (k, t) in enumerate(tx.items()):
    a = t['text'].encode('latin1'); n = (t['patch name'] or '').encode()
    seen.setdefault(a, i)
    v += [len(blob), len(a)]; blob += a; v += [len(blob), len(n), seen[a]]; blob += n
    consts['TX_' + ident(k)] = i
own = ['ALL CLEAR', 'HOLD USE TO LEAVE', 'STORM READY', 'PAINT', 'LEFT', 'STORM', 'PAINTED', 'SCREEN SHOT', 'PAINT IS NOT SAVED', 'CLICK TO PLAY']
for s in own:
    a = s.encode(); consts['TX_V_' + ident(s)] = len(v) // 5; v += [len(blob), len(a), 0, 0, len(v) // 5]; blob += a
consts['NTEXT'] = len(v) // 5
sect('T_TEXT', v)
consts['T_TEXTMAX'] = 24576      # bytes that a patch may add
blob = blob.ljust((len(blob) + 3) // 4 * 4, b'\0'); consts['TEXTBYTES'] = len(blob)
sect('T_TEXTB', list(struct.unpack('<%di' % (len(blob) // 4), blob)) + [0] * (consts['T_TEXTMAX'] // 4))
sect('T_GAMMA', [x for c in load('gamma') for x in c])
def rd(n): return open(os.path.join(root, 'wgsl', n)).read()
files = {f: rd(f) for f in sorted(os.listdir(os.path.join(root, 'wgsl'))) if f.endswith('.wgsl')}
allsrc = '\n'.join(files.values())
# explicit numbering:  //!enum PREFIX START name name ...   (name*n takes n places)
decl = set()
for m in re.finditer(r'^//!enum (\S+) (\S+) (.*)$', allsrc, re.M):
    n = int(m[2])
    for w in m[3].split():
        k, _, c = w.partition('*'); consts[m[1] + k] = n; decl.add(m[1] + k); n += int(c or 1)
    consts[m[1] + 'END'] = n
# automatic numbering of G_ and OP_
auto = {'G_': 240, 'U_': 740}
for w in set(re.findall(r'\bOP_[A-Z0-9_]+\b', allsrc)): assert w in consts, w
last = {}
for pre, start in auto.items():
    n = start
    for w in re.findall(r'\b' + pre + r'[A-Z0-9_]+\b', allsrc):
        if w not in consts: consts[w] = n; n += 1
    last[pre] = n
assert last['G_'] < 700 and last['U_'] < 1024, last
consts['TABLES_END'] = TB + len(tab)
assert TB + len(tab) < 65536
open(os.path.join(out, 'tables.bin'), 'wb').write(struct.pack('<%di' % len(tab), *[((x + 2**31) % 2**32) - 2**31 for x in tab]))
# plain constants of common.wgsl that the hosts need as well
for m in re.finditer(r'^const ([A-Z0-9]+) = ([A-Z0-9+* ]+);', files['common.wgsl'] + files['ren.wgsl'], re.M):
    if m[1] not in consts: consts[m[1]] = eval(m[2], {}, consts)
    hostonly = consts.setdefault('_', [])
    hostonly.append(m[1])
hostonly = consts.pop('_')
def assemble(names):
    s = '\n'.join(files[n + '.wgsl'] for n in names)
    s = re.sub(r'^//!enum.*$', '', s, flags=re.M)
    s = re.sub(r'N"([A-Z0-9_]+)"', lambda m: 'vec2<i32>(%d, %d)' % tuple(nm(m[1])), s)      # names of lumps
    used = set(re.findall(r'\b[A-Za-z_][A-Za-z0-9_]*\b', s))
    head = ''.join('const %s = %d;\n' % (k, consts[k]) for k in consts if k in used and k not in hostonly)
    return head + s
for line in rd('../tools/pipelines.txt').splitlines():
    if line.strip():
        name, parts = line.split(':'); open(os.path.join(out, name.strip() + '.wgsl'), 'w').write(assemble(parts.split()))
hostc = {k: v for k, v in consts.items() if k in ('RING', 'RINGN', 'UIB', 'UIBN', 'EVQ', 'SAVD', 'EDITB', 'KEYB', 'UIQ', 'IQ0', 'WMARK', 'PRING', 'PSLOT', 'PICWORDS', 'ATLASWORDS', 'OUTP', 'AUDR', 'KNOWN', 'HEAP', 'POOL', 'CS', 'LS', 'DS', 'STATEINTS', 'SCRATCH') or k.startswith(('G_', 'U_', 'HC_', 'PL', 'P_', 'T_GAMMA', 'TABLES', 'C_', 'L_', 'D_', 'M_')) or k in ('T_TEXTB',)}
json.dump(hostc, open(os.path.join(out, 'layout.json'), 'w'))
open(os.path.join(out, 'layout.rs'), 'w').write(''.join('pub const %s: usize = %d;\n' % (k, v) for k, v in hostc.items() if v >= 0))
