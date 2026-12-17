#!/usr/bin/env python3
"""Turns data/*.json into one array of 32-bit numbers, gives names to their numbers, numbers the
labels of the state machine, and joins the WGSL files of each kernel. Nothing else."""
import json, os, re, struct, sys
here = os.path.dirname(os.path.abspath(__file__)); src = os.path.dirname(here)
J = lambda n: json.load(open(f'{src}/data/{n}.json'))['data']
san = lambda s: re.sub(r'\W', '_', s)
T = []; C = {}
def tab(name, vals):
    C['T_' + name] = len(T)
    for v in vals: T.append(v & 0xffffffff)
def name8(s):
    b = s.upper().encode()[:8].ljust(8, b'\0'); return list(struct.unpack('<II', b))
tab('TAN', J('tangent')); tab('SINE', J('sine')); tab('ATAN', J('arctangent'))
tab('RND', J('random')); tab('GAMMA', sum(J('gamma'), []))
st = J('states'); acts = []
for s in st:
    if s['action'] and s['action'] not in acts: acts.append(s['action'])
# labels of the play kernel, actions included, are numbered in the order of their cases, 1000..
play = re.sub(r'//[^\n]*', '', ''.join(open(f'{src}/wgsl/{f}').read() for f in ('play.wgsl', 'play2.wgsl')))
# the labels that run most often come first, in three groups with a loop of their own each: that keeps the
# loops short for graphics processors that walk through all the cases of a switch
HOT = ['thinkers thnext mobj mobjz mobjt setstate setstate1 mover players lookpl1 look1 look2 lookpl sight',
       'ACT_chase ACT_look_for_a_target chasemelee chaseshoot chasewalk chasewalk1 chasenoise chasenet chasenet1 melee newdir newdir1 newdir2 move move1 move2 move3',
       'checkpos trymove tm1 tm2 tm3 xy xy1 friction squeeze1 squeeze2 squeeze4']
HOT = [{l if l.startswith('ACT_') else 'PC_' + l for l in h.split()} for h in HOT]
def cases(t): # the cases of step(), sorted into the groups
    a = t.index('fn step() {'); b = t.index('default: { fail(40, pc)'); body = t[t.index('{', t.index('switch (pc)', a)) + 1:b]
    g = [[] for _ in range(len(HOT) + 1)]
    for p in re.split(r'\n    (?=case (?:PC|ACT)_)', body)[1:]:
        ls = [l.strip() for l in re.match(r'case (.*?):', p, re.S).group(1).split(',')]
        g[next((i for i, h in enumerate(HOT) if h & set(ls)), len(HOT))].append((ls, p))
    return g, a, t.index('@compute', b)
order = [l for grp in cases(play)[0] for ls, _ in grp for l in ls]
for i, l in enumerate(dict.fromkeys(order)): C[l] = 1000 + i
for s in st: C.setdefault('S_' + san(s['label']), s['state'])
tab('STATES', sum(([s['sprite number'], s['frame'] | (32768 if s['full bright'] else 0), s['duration'],
    C['ACT_' + san(s['action'])] if s['action'] else 0, s['next'], s['x offset'], s['y offset'], 0] for s in st), []))
C['NSTATES'] = len(st)
snd = J('sounds'); snum = {s['name']: s['sound'] for s in snd}
for s in snd: C['SFX_' + s['name']] = s['sound']
tab('SFX', sum(([s['priority']] + name8('DS' + s['name'])[:2] + [0] for s in snd), [])); C['NSFX'] = len(snd)
for m in J('music'): C['MUS_' + m['name']] = m['music']
th = J('things')
stn = lambda v: v['state'] if v else 0
sn = lambda v: snum[v] if v else 0
cols = ['num','health','speed','radius','height','mass','damage','react','pain','flags','spawn','see','hurt','melee','missile','death','xdeath','raise','seesnd','atksnd','painsnd','deathsnd','actsnd']
for i, c in enumerate(cols): C['I_' + c] = i
C['ISZ'] = 24
tab('INFO', sum(([t['thing number'] if t['thing number'] is not None else -1, t['health'], t['speed'], t['radius'], t['height'], t['mass'], t['damage'],
    t['reaction time'], t['pain chance'], t['flags'], stn(t['first state']), stn(t['see state']), stn(t['pain state']), stn(t['melee state']),
    stn(t['missile state']), stn(t['death state']), stn(t['gib state']), stn(t['raise state']), sn(t['see sound']), sn(t['attack sound']),
    sn(t['pain sound']), sn(t['death sound']), sn(t['active sound']), 0] for t in th), []))
for t in th: C['MT_' + san(t['label'])] = t['type']
C['NTYPES'] = len(th)
for k, v in J('flags').items(): C['MF_' + san(k)] = v
spr = J('sprites'); C['NSPR'] = len(spr)
for i, s in enumerate(spr): C['SPR_' + s] = i
tab('SPR', [struct.unpack('<I', s.encode())[0] for s in spr])
tab('WEAP', sum(([w['ammo number']] + [stn(w[k]) for k in ('raise state','lower state','ready state','fire state','flash state')] for w in J('weapons')), []))
an = J('animations'); C['NANIM'] = len(an)
tab('ANIM', sum(([1 if a['kind'] == 'flat' else 0] + name8(a['first']) + name8(a['last']) + [0] for a in an), []))
sw = J('switches'); C['NSW'] = len(sw)
tab('SWITCH', sum(([s['game']] + name8(s['off']) + name8(s['on']) for s in sw), []))
# texts: offset, length, patch name (offset, length); characters packed four to a word
tx = J('texts'); chars = bytearray(); ent = []
for i, (k, v) in enumerate(tx.items()):
    C['TX_' + san(k)] = i
    b = v['text'].encode('latin1'); pn = (v['patch name'] or '').encode()
    ent += [len(chars), len(b)]; chars += b
    ent += [len(chars), len(pn)]; chars += pn
C['NTX'] = len(tx); tab('TXT', ent)

common = open(f'{src}/wgsl/common.wgsl').read()
kern = {}
for line in open(f'{src}/wgsl/kernels.txt'):
    if line.strip() and not line.startswith('#'):
        n, fs = line.split(':'); kern[n.strip()] = fs.split()
texts = {n: common + ''.join(open(f'{src}/wgsl/{f}').read() for f in fs) for n, fs in kern.items()}
# $"text" stands for the place and length of that text among the characters
strs = {}
def strlit(m):
    v = m.group(1).encode('latin1').decode('unicode_escape').encode('latin1')
    if v not in strs: strs[v] = len(chars); chars.extend(v)
    return f'vec2<i32>({strs[v]}, {len(v)})'
texts = {n: re.sub(r'\$"([^"\n]*)"', strlit, re.sub(r'//[^\n]*', '', t)) for n, t in texts.items()}
while len(chars) % 4: chars.append(0)
tab('CHARS', struct.unpack(f'<{len(chars)//4}I', chars)); C['NTABLE'] = len(T)
# number the labels: GA_ game flow 1.., PC_ play 1000..
allt = '\n'.join(texts.values())
nocom = re.sub(r'//[^\n]*', '', allt)
def labels(p):
    r = []
    for m in re.finditer(r'\b' + p + r'\w+', nocom):
        if m.group(0) not in r: r.append(m.group(0))
    return r
for i, l in enumerate(labels('GA_')): C[l] = 1 + i
# one function with a hundred cases is hard on the shader compilers: cut 'fn step() { switch (pc) {' into several
def cut(t):
    g, a, e = cases(t); N = 24; out = ''; tests = []; last = []; k = 0
    rest = g.pop(); groups = g + [rest[i:i + N] for i in range(0, len(rest), N)]
    for i, grp in enumerate(groups):
        out += f'fn step{i}() {{\n  switch (pc) {{\n    ' + '\n    '.join(p for _, p in grp) + '\n    default: {}\n  }\n}\n'; last.append(grp[-1][0][-1])
    h = len(HOT); out += 'fn steps(n0: i32) {\n  var n = n0;\n  while (pc >= 1000 && n > 0 && G.error == 0) {\n    loop {\n'
    for i in range(h): out += f'      while (pc {">= 1000" if i == 0 else "> " + last[i - 1]} && pc <= {last[i]} && sqn == 0 && n > 0) {{ step{i}(); n -= 1; }}\n'
    out += f'      if (pc < 1000 || pc > {last[h - 1]} || sqn > 0 || n <= 0 || G.error != 0) {{ break; }}\n    }}\n    if (pc > {last[h - 1]} && sqn == 0) {{ rest(); n -= 1; }}\n    if (sqn > 0) {{ sndflush(); }}\n  }}\n}}\n'
    r = 'fn rest() {\n' + ''.join(f'  if (pc <= {last[i]}) {{ step{i}(); return; }}\n' for i in range(h, len(groups))) + '  fail(40, pc);\n}\n'
    j = out.index('fn steps('); return t[:a] + out[:j] + r + out[j:] + t[e:]
texts = {n: cut(t) if 'fn step() {' in t else t for n, t in texts.items()}
os.makedirs(f'{src}/gen', exist_ok=True)
def lit(v):
    return str(v) if -2147483648 < v < 2147483648 else f'i32({v & 0xffffffff}u)'
def lump(m):
    a, b = name8(m.group(1)); return f'vec2<u32>({a}u, {b}u)'
bad = False
for n, t in texts.items():
    t = re.sub(r'//[^\n]*', '', t)
    t = re.sub(r'"([^"\n]{1,8})"', lump, t)      # "NAME" stands for a lump name
    used = set(re.findall(r'\b[A-Z][A-Za-z]*_\w+|\b(?:N[A-Z]+|ISZ)\b', t))
    declared = set(re.findall(r'\bconst (\w+)', t))
    head = ''.join(f'const {c}: i32 = {lit(C[c])};\n' for c in sorted(used & set(C)))
    miss = {u for u in used - set(C) - declared if re.match(r'(ACT|S|SFX|MT|MF|SPR|TX|T|MUS|I|GA|PC)_', u)}
    if miss: print(n, 'unknown names:', sorted(miss)); bad = True
    t = re.sub(r'[ \t]+\n', '\n', t); t = re.sub(r'\n{2,}', '\n', t)
    open(f'{src}/gen/{n}.wgsl', 'w').write(head + t)
open(f'{src}/gen/tables.bin', 'wb').write(struct.pack(f'<{len(T)}I', *T))
import base64
# sizes and places of the shared structures, for the hosts (every member has 4-byte parts only)
structs = {}; consts = {k: v for k, v in C.items()}
for m in re.finditer(r'const (\w+): i32 = (-?\d+)', common): consts[m.group(1)] = int(m.group(2))
consts['SAVEAT'] = consts['OHDR'] + 65536 + 2000000
def size(t):
    t = t.strip()
    m = re.match(r'array<(.*),\s*(\w+)>$', t)
    if m: n = m.group(2); return size(m.group(1)) * (int(n) if n.isdigit() else consts[n])
    if t in ('i32', 'u32', 'f32'): return 4
    return structs[t][1]
for m in re.finditer(r'struct (\w+) \{(.*?)\}', re.sub(r'//[^\n]*', '', common), re.S):
    off = 0; f = {}
    for part in re.findall(r'(\w+)\s*:\s*(array<.*?,\s*\w+>|\w+)\s*(?:,|$)', m.group(2).strip() + ','):
        f[part[0]] = off; off += size(part[1])
    structs[m.group(1)] = (f, off)
lay = {'G': structs['Game'][1], 'P': structs['Params'][1], 'R': structs['Rend'][1]}
lay['Psav'] = structs['Params'][0]['sav']
for k in ('pc', 'error', 'errarg'): lay['G_' + k] = structs['Game'][0][k]
for k in ('pl', 'mo', 'sec', 'ln', 'spechit', 'sq', 'sqn', 'chans'): lay['G_' + k] = structs['Game'][0][k]
for k, v in structs['Player'][0].items(): lay['PL_' + k] = v
for k, v in structs['Rend'][0].items(): lay['R_' + k] = v
for k, v in consts.items():
    if k.startswith('PV_') or k.startswith('O') and k.isupper() or k in ('FREC', 'SAVEAT'): lay[k] = v
open(f'{src}/gen/layout.txt', 'w').write(''.join(f'{k} {v}\n' for k, v in lay.items()))
mods = ',\n'.join(json.dumps(n) + ':' + json.dumps(open(f'{src}/gen/{n}.wgsl').read()) for n in texts)
open(f'{src}/gen/shaders.js', 'w').write('"use strict";\nconst SHADERS={\n' + mods + '};\nconst TABLES64="' + base64.b64encode(open(f'{src}/gen/tables.bin','rb').read()).decode() + '";\nconst LAYOUT=' + json.dumps(lay) + ';\n')
json.dump({k: v for k, v in C.items() if k[:3] in ('GA_', 'PC_')}, open(f'{src}/gen/labels.json', 'w'), indent=0)
sys.exit(1 if bad else 0)
