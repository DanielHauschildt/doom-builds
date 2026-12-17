#!/usr/bin/env python3
"""Concatenates the WGSL files into one file per pipeline, gives numbers to named
constants, and turns data/*.json into one array (gen/tables.bin).  It contains no
game logic: everything that happens in the game is written in shaders/*.wgsl."""
import json, os, re, struct, sys
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, 'data')
SH = os.path.join(ROOT, 'shaders')
GEN = os.path.join(ROOT, 'gen')
J = lambda n: json.load(open(os.path.join(DATA, n + '.json')))['data']
ident = lambda s: re.sub(r'[^A-Za-z0-9]', '_', s)
wrap = lambda v: ((v + 2**31) % 2**32) - 2**31

consts = {}                       # name -> number
image = []                        # the table image, i32 words
def region(name, size, data=None):
    consts[name] = len(image)
    d = list(data or [])
    assert len(d) <= size, (name, len(d), size)
    image.extend(d + [0] * (size - len(d)))

cfg = {'J': J}
exec(open(os.path.join(ROOT, 'tools', 'pipelines.py')).read(), cfg)
files = {f[:-5]: open(os.path.join(SH, f)).read() for f in sorted(os.listdir(SH)) if f.endswith('.wgsl')}
alltext = re.sub(r'//[^\n]*', '', '\n'.join(files.values()))

# ---- program counter names: every "case P_x:" gets a number
pcs = []
owner = {}
for fn_, t in files.items():
    for m in re.finditer(r'case ((?:P_\w+,?)+)', re.sub(r'//[^\n]*', '', t)):
        for q in m.group(1).split(','):
            if q and owner.setdefault(q, fn_) != fn_: sys.exit('state %s is in %s and %s' % (q, owner[q], fn_))
            if q and q not in pcs: pcs.append(q)
for i, p in enumerate(pcs): consts[p] = i + 1

# ---- tables from data/*.json
sounds, music, sprites = J('sounds'), J('music'), J('sprites')
states, things, weapons = J('states'), J('things'), J('weapons')
for s in sounds: consts['SFX_' + s['name']] = s['sound']
for m in music: consts['MUS_' + m['name']] = m['music']
for i, s in enumerate(sprites): consts['SPR_' + s] = i
for s in states: consts['ST_' + ident(s['label'])] = s['state']
for t in things: consts['MT_' + ident(t['label'])] = t['type']
for k, v in J('flags').items(): consts['MF_' + ident(k)] = v
sid = {s['name']: s['sound'] for s in sounds}
def name8(s):
    b = s.upper().encode()[:8].ljust(8, b'\0')
    return list(struct.unpack('<ii', b))
def actpc(a):
    if a is None: return 0
    n = 'P_A_' + ident(a)
    if n not in consts: sys.stderr.write('missing action %s\n' % n); return 0
    return consts[n]
region('NULLS', 128)
region('TANT', 4096, J('tangent'))
region('SINT', 10240, J('sine'))
region('ATANT', 2049, J('arctangent'))
region('RNDT', 256, J('random'))
consts['STSZ'] = 8
region('STT', 967 * 8, sum([[s['sprite number'], s['frame'] + (32768 if s['full bright'] else 0), s['duration'],
       actpc(s['action']), s['next'], s['x offset'], s['y offset'], 0] for s in states], []))
stn = lambda x: x['state'] if x else 0
TF = ['DOOMED', 'SPAWNST', 'HEALTH', 'SEEST', 'SEESND', 'REACT', 'ATKSND', 'PAINST', 'PAINCH', 'PAINSND', 'MELEEST', 'MISSST',
      'DEATHST', 'XDEATHST', 'DEATHSND', 'SPEED', 'RADIUS', 'HEIGHT', 'MASS', 'DAMAGE', 'ACTSND', 'FLAGS', 'RAISEST']
for i, f in enumerate(TF): consts['I_' + f] = i
consts['TISZ'] = 24
rows = []
for t in things:
    sn = lambda k: sid[t[k]] if t[k] else 0
    r = [-1 if t['thing number'] is None else t['thing number'], stn(t['first state']), t['health'], stn(t['see state']), sn('see sound'),
         t['reaction time'], sn('attack sound'), stn(t['pain state']), t['pain chance'], sn('pain sound'), stn(t['melee state']),
         stn(t['missile state']), stn(t['death state']), stn(t['gib state']), sn('death sound'), t['speed'], t['radius'], t['height'],
         t['mass'], t['damage'], sn('active sound'), wrap(t['flags']), stn(t['raise state'])]
    rows += r + [0] * (24 - len(r))
region('TIT', 137 * 24, rows)
region('WPT', 9 * 8, sum([[w['ammo number'], stn(w['raise state']), stn(w['lower state']), stn(w['ready state']), stn(w['fire state']),
       stn(w['flash state']), 0, 0] for w in weapons], []))
region('SFXT', 110 * 4, sum([name8('DS' + (s['plays instead'] or s['name'])) + [s['priority'], (sid[s['plays instead']] if s['plays instead'] else 0)]
       for s in sounds], []))
region('MUST', 68 * 2, sum([name8('D_' + m['name']) for m in music], []))
region('SPRN', 138, [struct.unpack('<i', s.encode())[0] for s in sprites])
an = J('animations')
region('ANIMD', len(an) * 6, sum([[1 if a['kind'] == 'flat' else 0] + name8(a['first']) + name8(a['last']) + [a['tics per picture']] for a in an], []))
consts['NANIMD'] = len(an)
sw = J('switches')
region('SWD', len(sw) * 5, sum([name8(s['off']) + name8(s['on']) + [s['game']] for s in sw], []))
consts['NSWD'] = len(sw)
region('GAMMAT', 1280, sum(J('gamma'), []))
# texts: byte address (in g, times 4), length, checksum of the patch name, number of the first text with this wording
texts = json.load(open(os.path.join(DATA, 'texts.json')))['data']
def fnv(b):
    h = 0x811C9DC5
    for c in b: h = ((h ^ c) * 0x01000193) & 0xffffffff
    return h
blob, rows, first = b'', [], {}
for i, (k, v) in enumerate(texts.items()):
    consts['TX_' + ident(k)] = i
    if v['patch name']: consts.setdefault('TXP_' + ident(v['patch name']), i)
    b = v['text'].encode('latin1')
    first.setdefault(v['text'], i)
    rows.append([len(blob), len(b), wrap(fnv(v['patch name'].encode())) if v['patch name'] else 0, first[v['text']]])
    blob += b
NT = len(rows)
consts['NTEXT'] = NT
consts['TX_DYN'], consts['TX_NONE'] = NT, NT + 1
region('TXTT', (NT + 2) * 4)
region('TXTB', 24576)
base = consts['TXTB'] * 4
blob = blob.ljust((len(blob) + 3) // 4 * 4, b'\0')
w = struct.unpack('<%di' % (len(blob) // 4), blob)
image[consts['TXTB']:consts['TXTB'] + len(w)] = w
consts['TXTB_USED'] = len(blob)
for i, r in enumerate(rows): image[consts['TXTT'] + 4 * i:consts['TXTT'] + 4 * i + 4] = [r[0] + base] + r[1:]
region('DYNB', 256)
image[consts['TXTT'] + 4 * NT:consts['TXTT'] + 4 * NT + 4] = [consts['DYNB'] * 4, 0, 0, -1]
image[consts['TXTT'] + 4 * NT + 4:consts['TXTT'] + 4 * NT + 8] = [consts['DYNB'] * 4, 0, 0, -1]
# small constant tables used by the shaders (from the spec's text)
for n, v in cfg['TABLES'].items():
    region('T_' + n, len(v), [wrap(x) for x in v])
def chars(s): return [len(s), len(s)] + [ord(c) for c in s] + [0] * (14 - len(s))
region('CHEATT', 18 * 16, sum([chars(c) for _, c in cfg['CHEATS']], []))
region('CHEATN', 18, [wrap(fnv(n.upper().encode())) for n, _ in cfg['CHEATS']])
region('BGN', 11, [wrap(fnv(n.encode())) for n, _ in cfg['BACKS']])
region('BGF', 22, sum([name8(f) for _, f in cfg['BACKS']], []))
# pictures used by name
names = []
for fam in cfg['FAMILIES']:
    consts['LN_' + fam[0]] = -len(names) - 1000000
    names += fam[1]
for m in re.finditer(r'\bLN_(\w+)', alltext):
    if 'LN_' + m.group(1) not in consts:
        consts['LN_' + m.group(1)] = -len(names) - 1000000
        names.append(m.group(1).upper())
region('LNNAME', len(names) * 2, sum([name8(n) for n in names], []))
region('LNTAB', len(names))
consts['NLN'] = len(names)
for k in list(consts):
    if k.startswith('LN_'): consts[k] = -(consts[k] + 1000000) + consts['LNTAB']
# scalars: every G_x gets a word
gs = sorted(set(re.findall(r'\bG_[A-Z0-9_]+\b', alltext + ' ' + cfg['HOST_SCALARS'])))
region('GSCAL', 1024)
for i, n in enumerate(gs): consts[n] = consts['GSCAL'] + i
assert len(gs) <= 1024
consts['TABLES_END'] = len(image)
tables = list(image)
# ---- regions without contents: only their place is needed
pos = len(image)
for n, size in cfg['REGIONS']:
    consts[n] = pos
    pos += size
consts['G_WORDS'] = pos
for n, v in cfg['CONSTS'].items(): consts[n] = v
for pre, lst in cfg['FIELDS'].items():
    i = 0
    for n in lst.split():
        n, _, size = n.partition(':')
        consts[pre + n] = i
        i += int(size or 1)

PREFIX = re.compile(r'\b(?:%s)\b' % '|'.join(sorted(map(re.escape, consts), key=len, reverse=True))) if 0 else None
def finish(text):
    # named constants -> "const NAME:i32=number;" for those that are used
    body = re.sub(r'//[^\n]*', '', text)
    body = re.sub(r'\n\s*\n+', '\n', body)
    body = re.sub(r'NM\("([^"]*)"\)', lambda m: 'i32(%d),i32(%d)' % tuple(name8(m.group(1))), body)
    body = re.sub(r'HSTR\("([^"]*)"\)', lambda m: 'i32(%d)' % wrap(fnv(m.group(1).encode())), body)
    used = sorted(set(re.findall(r'\b[A-Z][A-Za-z0-9_]*\b', body)) & set(consts))
    local = set(re.findall(r'\bconst (\w+)', body))
    head = ''.join('const %s:i32=i32(%d);\n' % (u, wrap(consts[u])) for u in used if u not in local)
    miss = [x for x in set(re.findall(r'\b(?:%s)_\w+\b' % '|'.join(cfg['CHECK']), body)) if x not in consts and x not in local]
    if miss: sys.stderr.write('UNDEFINED: %s\n' % ' '.join(sorted(miss))); sys.exit(1)
    return head + body
os.makedirs(GEN, exist_ok=True)
man = []
have = {}
for p in cfg['PIPES']:
    if p['kind'] == 'seq':
        cases = '\n'.join(files[m] for m in p['mods'])
        have[p['name']] = set(q for m in re.findall(r'case ((?:P_\w+,?)+)', re.sub(r'//[^\n]*', '', cases)) for q in m.split(','))
        libs = '\n'.join(files[m] for m in p.get('libs', []))
        text = files['lib'] + '\n' + libs + '\n' + files['seq'].replace('/*CASES*/', cases)
    else:
        text = '\n'.join(files[m] for m in p['mods'])
    out = finish(text)
    open(os.path.join(GEN, p['name'] + '.wgsl'), 'w').write(out)
    man.append({k: v for k, v in p.items() if k not in ('mods', 'libs')})
got = set().union(*have.values())
lost = [p for p in pcs if p not in got]
if lost: sys.stderr.write('cases in no pipeline: %s\n' % lost)
tables += [0] * (-len(tables) % 64)
open(os.path.join(GEN, 'tables.bin'), 'wb').write(struct.pack('<%di' % len(tables), *tables))
hostc = {n: consts[n] for n in cfg['HOST_CONSTS'].split()}
hostc.update({n: consts[n] for n in gs if n in cfg['HOST_SCALARS'].split()})
json.dump({'pipes': man, 'chains': cfg['CHAINS'], 'const': hostc}, open(os.path.join(GEN, 'manifest.json'), 'w'), indent=1)
with open(os.path.join(GEN, 'manifest.rs'), 'w') as f:
    f.write('pub const PIPES:&[(&str,&str,[u32;3])]=&[\n')
    for p in man: f.write('("%s",include_str!("%s.wgsl"),[%d,%d,1]),\n' % (p['name'], p['name'], p['wg'][0], p['wg'][1]))
    f.write('];\n')
    for n, c in cfg['CHAINS'].items(): f.write('pub const CHAIN_%s:&[usize]=&%s;\n' % (n.upper(), [[q['name'] for q in man].index(x) for x in c]))
    for n, v in hostc.items(): f.write('pub const %s:usize=%d;\n' % (n, v))
if '-v' in sys.argv:
    print('words', pos, 'scalars', len(gs), 'pcs', len(pcs))
    for p in man: print(p['name'], os.path.getsize(os.path.join(GEN, p['name'] + '.wgsl')), len(have.get(p['name'], [])))
    json.dump({'pcs': pcs, 'consts': consts}, open('/tmp/consts.json', 'w'))
# a value that is read but never written is nearly always a mistake
written = set(re.findall(r'g\[(G_\w+)\](?:=(?!=)|[-+|&*^]=|&=)', alltext)) | set(cfg['HOST_SCALARS'].split())
never = [x for x in gs if x not in written]
if never: sys.stderr.write('read but never written: %s\n' % ' '.join(never))
