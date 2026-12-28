#!/usr/bin/env python3
# glue: builds the engine module. It only concatenates WAT files, substitutes named
# constants (@NAME) and turns data/*.json into data segments, as BUILD.md allows.
import json, os, re, struct, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.dirname(HERE)
DATA = os.path.join(SRC, 'data')
WATDIR = os.path.join(SRC, 'wat')
OUT = os.path.join(SRC, 'build')

def load(name):
    with open(os.path.join(DATA, name + '.json')) as f:
        return json.load(f)['data']

def cname(s):
    return re.sub(r'[^A-Z0-9]+', '_', s.upper()).strip('_')

consts = {}
def const(name, value):
    if name in consts and consts[name] != value:
        raise SystemExit('constant %s defined twice (%r, %r)' % (name, consts[name], value))
    consts[name] = value

# ---- named constants from consts.txt files
for fn in sorted(os.listdir(WATDIR)):
    if fn.endswith('.consts'):
        for line in open(os.path.join(WATDIR, fn)):
            line = line.split('#', 1)[0].strip()
            if not line:
                continue
            k, v = line.split()[:2]
            const(k, int(v, 0))

# ---- data blob
BASE = consts['DATA_BASE']
blob = bytearray()
def place(name, data, align=8):
    while len(blob) % align:
        blob.append(0)
    const(name, BASE + len(blob))
    blob.extend(data)

def i32s(vals):
    return b''.join(struct.pack('<i', v) for v in vals)

states = load('states')
actions = ['none']
for s in states:
    a = s['action']
    if a and a not in actions:
        actions.append(a)
for i, a in enumerate(actions):
    const('A_' + cname(a), i)
const('NUM_ACTIONS', len(actions))
rec = bytearray()
for s in states:
    const('S_' + cname(s['label']), s['state'])
    frame = s['frame'] | (0x8000 if s['full bright'] else 0)
    rec += i32s([s['sprite number'], frame, s['duration'], actions.index(s['action']) if s['action'] else 0,
                 s['next'], s['x offset'], s['y offset'], 0])
place('T_STATES', rec)
const('NUM_STATES', len(states))

sounds = load('sounds')
sndidx = {s['name']: s['sound'] for s in sounds}
for s in sounds:
    const('SFX_' + cname(s['name']), s['sound'])
const('NUM_SFX', len(sounds))
names = bytearray()
rec = bytearray()
for s in sounds:
    link = sndidx[s['plays instead']] if s['plays instead'] else 0
    nm = s['name'].upper().encode()[:6].ljust(8, b'\0')
    rec += i32s([s['priority'], link, s['pitch'], s['volume change']]) + nm + i32s([-1, 0, 0, 0])
place('T_SFX', rec)   # 40 bytes each: prio, link, pitch, volchange, name[8], lump, data, len, rate

things = load('things')
def st(x):
    return x['state'] if x else 0
def sn(x):
    return sndidx[x] if x else 0
rec = bytearray()
for t in things:
    const('MT_' + cname(t['label']), t['type'])
    rec += i32s([t['thing number'] if t['thing number'] is not None else -1, st(t['first state']), t['health'],
                 st(t['see state']), sn(t['see sound']), t['reaction time'], sn(t['attack sound']),
                 st(t['pain state']), t['pain chance'], sn(t['pain sound']), st(t['melee state']),
                 st(t['missile state']), st(t['death state']), st(t['gib state']), sn(t['death sound']),
                 t['speed'], t['radius'], t['height'], t['mass'], t['damage'], sn(t['active sound']),
                 t['flags'], st(t['raise state']), 0])
place('T_MOBJINFO', rec)
const('NUM_MOBJTYPES', len(things))
# labels of the object types, for the companion's report
lab = bytearray(); offs = []
for t in things:
    offs.append(len(lab)); lab += t['label'].encode('latin1') + b'\0'
place('T_THINGLABELTXT', lab)
place('T_THINGLABEL', i32s([consts['T_THINGLABELTXT'] + o for o in offs]))

for k, v in load('flags').items():
    const('MF_' + cname(k), v)

rec = bytearray()
for w in load('weapons'):
    rec += i32s([w['ammo number'], st(w['raise state']), st(w['lower state']), st(w['ready state']),
                 st(w['fire state']), st(w['flash state']), 0, 0])
place('T_WEAPONS', rec)

spr = load('sprites')
for i, s in enumerate(spr):
    const('SPR_' + cname(s), i)
place('T_SPRNAMES', b''.join(s.encode().ljust(4, b'\0') for s in spr))
const('NUM_SPRITES', len(spr))

place('T_TANGENT', i32s(load('tangent')))
place('T_SINE', i32s(load('sine')), 4)   # directly after the tangent table (spec 02 §4)
if consts['T_SINE'] != consts['T_TANGENT'] + 4096 * 4:
    raise SystemExit('sine must follow tangent')
place('T_ATAN', i32s(load('arctangent')))
place('T_RANDOM', bytes(load('random')))
place('T_GAMMA', b''.join(bytes(g) for g in load('gamma')))

rec = bytearray()
for s in load('switches'):
    rec += s['off'].encode().ljust(8, b'\0') + s['on'].encode().ljust(8, b'\0') + i32s([s['game'], 0, 0, 0])
place('T_SWITCHES', rec)       # 32 bytes each
const('NUM_SWITCHES', len(load('switches')))
rec = bytearray()
for a in load('animations'):
    rec += i32s([1 if a['kind'] == 'wall texture' else 0]) + a['first'].encode().ljust(9, b'\0')[:9].ljust(12, b'\0') \
        + a['last'].encode().ljust(9, b'\0')[:9].ljust(12, b'\0') + i32s([a['tics per picture'], 0, 0, 0])
place('T_ANIMDEFS', rec)       # 44 bytes each
const('NUM_ANIMDEFS', len(load('animations')))

mus = load('music')
for m in mus:
    const('MUS_' + cname(m['name']), m['music'])
place('T_MUSNAMES', b''.join(m['name'].upper().encode()[:6].ljust(8, b'\0') for m in mus))
const('NUM_MUSIC', len(mus))

texts = load('texts')
strs = bytearray()
ptrs = []
pnames = []
keys = list(texts.keys())
# strings are placed after the pointer tables
tbl_size = len(keys) * 4
for i, k in enumerate(keys):
    const('TXT_' + cname(k), i)
const('NUM_TEXTS', len(keys))
place('T_TEXTPTR', bytes(tbl_size * 2 + len(keys) * 4))  # pointer, patch name pointer, default pointer
tp = consts['T_TEXTPTR']
const('T_TEXTPATCH', tp + tbl_size)
const('T_TEXTDEF', tp + tbl_size * 2)
def addstr(s):
    while len(blob) % 4:
        blob.append(0)
    a = BASE + len(blob)
    blob.extend(s.encode('latin-1') + b'\0')
    return a
for i, k in enumerate(keys):
    a = addstr(texts[k]['text'])
    p = addstr(texts[k]['patch name']) if texts[k].get('patch name') else 0
    off = tp - BASE
    struct.pack_into('<i', blob, off + i * 4, a)
    struct.pack_into('<i', blob, off + tbl_size + i * 4, p)
    struct.pack_into('<i', blob, off + tbl_size * 2 + i * 4, a)

# extra strings declared in WAT files: (; str NAME "text" ;) lines
STRRE = re.compile(r'\(;\s*str\s+([A-Z0-9_]+)\s+"((?:[^"\\]|\\.)*)"\s*;\)')
wat_files = sorted(f for f in os.listdir(WATDIR) if f.endswith('.wat'))
sources = []
for fn in wat_files:
    src = open(os.path.join(WATDIR, fn)).read()
    sources.append((fn, src))
    for m in STRRE.finditer(src):
        s = bytes(m.group(2), 'latin-1').decode('unicode_escape')
        const('STR_' + m.group(1), addstr(s))

# callbacks: (; cb CB_NAME $func ;) lines give table slots for call_indirect
CBRE = re.compile(r'\(;\s*cb\s+(CB_[A-Z0-9_]+)\s+(\$[A-Za-z0-9_]+)\s*;\)')
cbfuncs = []
for fn, src in sources:
    for m in CBRE.finditer(src):
        const(m.group(1), len(cbfuncs))
        cbfuncs.append(m.group(2))

const('DATA_END', BASE + len(blob))
if BASE + len(blob) > consts['DATA_LIMIT']:
    raise SystemExit('data too large')

# ---- module text
TOKRE = re.compile(r'@([A-Z][A-Z0-9_]*)')
out = ['(module']
for fn, src in sources:
    def rep(m):
        n = m.group(1)
        if n not in consts:
            raise SystemExit('%s: unknown constant @%s' % (fn, n))
        return str(consts[n])
    out.append(';; ---- file ' + fn)
    out.append(TOKRE.sub(rep, src))
out.append('(table %d funcref)' % max(1, len(cbfuncs)))
if cbfuncs:
    out.append('(elem (i32.const 0) func %s)' % ' '.join(cbfuncs))
def wat_bytes(b):
    return ''.join('\\%02x' % c for c in b)
out.append('(data (i32.const %d) "%s")' % (BASE, wat_bytes(blob)))
out.append(')')
os.makedirs(OUT, exist_ok=True)
watpath = os.path.join(OUT, 'engine.wat')
with open(watpath, 'w') as f:
    f.write('\n'.join(out))
with open(os.path.join(OUT, 'consts.json'), 'w') as f:
    json.dump(consts, f, indent=0, sort_keys=True)
wasm = os.path.join(OUT, 'engine.wasm')
if '--parse-only' in sys.argv:
    # syntax check only (names and types not checked), for work on single files
    # errors about names defined in files not written yet are left out
    r = subprocess.run(['wat2wasm', '--no-check', watpath, '-o', os.devnull], capture_output=True, text=True)
    errs = [e for e in re.split(r'\n(?=/)', r.stderr.strip()) if e and 'undefined' not in e.split('\n')[0]]
    print('\n'.join(errs))
    print('missing names:', ' '.join(sorted(set(re.findall(r'undefined \w+ variable "(\$\w+)"', r.stderr)))))
    sys.exit(1 if errs else 0)
r = subprocess.run(['wat2wasm', watpath, '-o', wasm])
if r.returncode:
    sys.exit(r.returncode)
print('engine.wasm', os.path.getsize(wasm), 'bytes')
