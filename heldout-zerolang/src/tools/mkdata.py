#!/usr/bin/env python3
"""Turn the spec's data tables (~/spec/data/*.json) into the data blob src/data/data.hex and docs/TABLES.md.

Only data bytes are produced here (tables, strings, pointers into the copied blob). No instruction.
The blob is placed in the read-only segment and copied at startup to T = 0x10200000.
"""
import json, os, struct

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPEC = os.path.expanduser('~/spec/data')
T = 0x10200000


def load(name):
    return json.load(open(os.path.join(SPEC, name + '.json')))['data']


states = load('states'); things = load('things'); weapons = load('weapons'); flags = load('flags')
sprites = load('sprites'); sounds = load('sounds'); music = load('music'); anims = load('animations')
switches = load('switches'); texts = load('texts'); gamma = load('gamma'); rnd = load('random')
sine = load('sine'); tangent = load('tangent'); atan = load('arctangent')

actions = sorted(set(s['action'] for s in states if s['action']))
action_id = {a: i + 1 for i, a in enumerate(actions)}
sound_id = {s['name']: s['sound'] for s in sounds}

blob = bytearray()
sections = []  # (name, offset, size, note)


def section(name, data, note='', align=16):
    while len(blob) % align:
        blob.append(0)
    sections.append((name, len(blob), len(data), note))
    blob.extend(data)
    return T + sections[-1][1]


def i32(v):
    return struct.pack('<i', v)


def u32(v):
    return struct.pack('<I', v & 0xffffffff)


def name8(s):
    b = s.encode('latin1')[:8]
    return b + b'\0' * (8 - len(b))


section('FINETANGENT', b''.join(i32(v) for v in tangent), '4096 × int32; FINESINE follows directly (spec 02 §4)')
assert len(blob) == 16384
section('FINESINE', b''.join(i32(v) for v in sine), '10240 × int32; finecosine = FINESINE + 2048·4', align=4)
section('TANTOANGLE', b''.join(u32(v) for v in atan), '2049 × uint32')
section('RNDTABLE', bytes(rnd), '256 bytes')


def st(x):
    return x['state'] if x else 0


sd = bytearray()
for s in states:
    fr = s['frame'] | (0x8000 if s['full bright'] else 0)
    sd += struct.pack('<iiiiiiii', s['sprite number'], fr, s['duration'], action_id.get(s['action'], 0),
                      s['next'], s['x offset'], s['y offset'], s['state'])
section('STATES', sd, '967 × 32: sprite, frame(|0x8000 bright), tics, action id, nextstate, misc1, misc2, index')

md = bytearray()
for t in things:
    snd = lambda k: sound_id[t[k]] if t[k] else 0
    rec = [t['thing number'] if t['thing number'] is not None else -1, st(t['first state']), t['health'],
           st(t['see state']), snd('see sound'), t['reaction time'], snd('attack sound'), st(t['pain state']),
           t['pain chance'], snd('pain sound'), st(t['melee state']), st(t['missile state']), st(t['death state']),
           st(t['gib state']), snd('death sound'), t['speed'], t['radius'], t['height'], t['mass'], t['damage'],
           snd('active sound'), t['flags'], st(t['raise state']), t['type']]
    md += b''.join(i32(v) for v in rec)
section('MOBJINFO', md, '137 × 96 (DESIGN §9.10)')

ammo_none = 5
wd = bytearray()
for w in weapons:
    wd += b''.join(i32(v) for v in [w['ammo number'], st(w['raise state']), st(w['lower state']),
                                    st(w['ready state']), st(w['fire state']), st(w['flash state'])])
section('WEAPONINFO', wd, '9 × 24: ammo, upstate, downstate, readystate, atkstate, flashstate')

section('SPRNAMES', b''.join(name8(s) for s in sprites), '138 × 8: four letters + zeros')

sfx = bytearray()
for s in sounds:
    link = sound_id[s['plays instead']] if s['plays instead'] else -1
    lump = ('DS' + s['name']).upper() if s['sound'] else ''
    sfx += name8(s['name']) + i32(s['priority']) + i32(link) + i32(s['pitch']) + i32(s['volume change']) + name8(lump)
section('SFX', sfx, f'{len(sounds)} × 32: name[8], priority, link (−1), pitch, volume, lumpname[8]')

mus = bytearray()
for m in music:
    mus += name8(m['name']) + name8(('D_' + m['name']).upper() if m['music'] else '')
section('MUSIC', mus, f'{len(music)} × 16: name[8], lumpname[8]')

an = bytearray()
for a in anims:
    an += i32(1 if a['kind'] != 'flat' else 0) + i32(a['tics per picture']) + name8(a['first']) + name8(a['last']) + b'\0' * 8
an += i32(-1) + b'\0' * 28
section('ANIMDEFS', an, f'{len(anims)} × 32 + end record (kind −1): kind (0 flat, 1 wall), tics, first[8], last[8]')

sw = bytearray()
for s in switches:
    sw += name8(s['off']) + name8(s['on']) + i32(s['game']) + b'\0' * 12
sw += b'\0' * 16 + i32(0) + b'\0' * 12
section('SWITCHES', sw, f'{len(switches)} × 32 + end record (game 0): off[8], on[8], game')

section('GAMMA', bytes(v for row in gamma for v in row), '5 × 256')

keys = list(texts.keys())
nt = len(keys)
# text pointer table, patch-name pointer table, then strings
ptr_off = None
strings = bytearray()
str_pos = {}
patch_pos = {}
for k in keys:
    str_pos[k] = len(strings)
    strings += texts[k]['text'].encode('latin1') + b'\0'
for k in keys:
    pn = texts[k].get('patch name')
    if pn:
        patch_pos[k] = len(strings)
        strings += pn.encode('latin1') + b'\0'
while len(blob) % 16:
    blob.append(0)
tp = len(blob)
tpatch = tp + 4 * nt
tstr = tpatch + 4 * nt
tabs = bytearray()
for k in keys:
    tabs += u32(T + tstr + str_pos[k])
for k in keys:
    tabs += u32(T + tstr + patch_pos[k]) if k in patch_pos else u32(0)
section('TEXTPTR', tabs[:4 * nt], f'{nt} × ptr to the current text (DEHACKED may replace)', align=16)
section('TEXTPATCH', tabs[4 * nt:], f'{nt} × ptr to the patch name or 0', align=4)
section('TEXTDATA', strings, 'NUL-terminated strings', align=4)
assert sections[-3][1] == tp and sections[-1][1] == tstr

assert len(blob) <= 0x50000, len(blob)
# ---- write data.hex
os.makedirs(os.path.join(ROOT, 'src', 'data'), exist_ok=True)
lines = ['; Zerodoom data blob, generated by tools/mkdata.py from ~/spec/data (copied to T = 0x10200000 at start)',
         '; data:']
marks = {off: name for name, off, _, _ in sections}
for i in range(0, len(blob), 16):
    for off in sorted(marks):
        if i <= off < i + 16:
            lines.append(f'; {marks[off]} at T+{off:#x} = {T + off:#x}')
    lines.append(f'{i:06x}: ' + ' '.join(f'{b:02x}' for b in blob[i:i + 16]))
open(os.path.join(ROOT, 'src', 'data', 'data.hex'), 'w').write('\n'.join(lines) + '\n')

# ---- write TABLES.md
md = ['# Tables (generated by tools/mkdata.py)', '',
      'The blob is copied to T = 0x10200000 at startup. Addresses below are absolute.', '',
      '| Table | Address | Bytes | Layout |', '|---|---|---|---|']
for name, off, size, note in sections:
    md.append(f'| {name} | {T + off:#010x} | {size} | {note} |')
md += ['', '## Action ids (state field 12)', '', '| id | action |', '|---|---|']
md += [f'| {i} | {a} |' for a, i in action_id.items()]
md += ['', '## Object types (mobjinfo index)', '', '| type | label | thing number |', '|---|---|---|']
md += [f"| {t['type']} | {t['label']} | {t['thing number']} |" for t in things]
md += ['', '## Sounds', '', ', '.join(f"{s['sound']} {s['name']}" for s in sounds)]
md += ['', '## Music', '', ', '.join(f"{m['music']} {m['name']}" for m in music)]
md += ['', '## Sprites', '', ', '.join(f'{i} {s}' for i, s in enumerate(sprites))]
md += ['', '## Flags', '', ', '.join(f'{k} = {v:#x}' for k, v in flags.items())]
md += ['', '## Texts (index → key; pointer at TEXTPTR + 4·index)', '', '| index | key | patch name |', '|---|---|---|']
md += [f"| {i} | {k} | {texts[k].get('patch name') or ''} |" for i, k in enumerate(keys)]
md += ['', 'State labels: see ~/spec/data/states.json (index = state number).']
open(os.path.join(ROOT, 'docs', 'TABLES.md'), 'w').write('\n'.join(md) + '\n')
print('blob', len(blob), 'bytes;', len(sections), 'sections;', len(actions), 'actions;', nt, 'texts')
