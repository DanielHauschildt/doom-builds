#!/usr/bin/env python3
"""Turn freedoom2.wad + spec data/*.json into a VICE REU image and asm include files.

Only format conversion / packing happens here: WAD lumps are re-laid out into fixed
size records, names are resolved to numbers, tables are copied. All game logic
(including derived level data such as line boxes, sector line lists, centers) runs
on the C64.
usage: pack.py SPECDIR WAD OUTDIR [overlay.bin ...]
"""
import json, struct, sys, os, re

SPEC, WAD, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
OVERLAYS = sys.argv[4:]
DATA = os.path.join(SPEC, 'data')
REU_SIZE = 16 * 1024 * 1024
reu = bytearray(REU_SIZE)

def J(name):
    return json.load(open(os.path.join(DATA, name)))['data']

def put(addr, b):
    reu[addr:addr + len(b)] = b

# ---------------------------------------------------------------- WAD
wad = open(WAD, 'rb').read()
_, nl, do = struct.unpack('<4sii', wad[:12])
lumps = []
for i in range(nl):
    off, sz, nm = struct.unpack('<ii8s', wad[do + 16 * i:do + 16 * i + 16])
    lumps.append((nm.split(b'\0')[0].decode('latin1').upper(), off, sz))
def lump_index(name):  # last one wins
    name = name.upper()
    for i in range(len(lumps) - 1, -1, -1):
        if lumps[i][0] == name:
            return i
    return -1
def lump_data(i):
    _, off, sz = lumps[i]
    return wad[off:off + sz]

# ---------------------------------------------------------------- dehacked (chapter 15)
states = J('states.json')
things = J('things.json')
weapons = J('weapons.json')
texts = J('texts.json')
patched_text = {}
if lump_index('FREEDOOM') >= 0 and lump_index('DEHACKED') >= 0:
    raw = lump_data(lump_index('DEHACKED')).decode('latin1').replace('\0', '')
    lines = raw.split('\n')
    lines = [l[:-1] if l.endswith('\r') else l for l in lines]
    # join backslash continuations
    joined = []
    i = 0
    allow_ext = False
    block = None
    frame = None
    while i < len(lines):
        l = lines[i]
        i += 1
        while l.endswith('\\') and i < len(lines):
            l = l[:-1] + lines[i].lstrip()
            i += 1
        s = l.lstrip()
        if s.startswith('#'):
            if '*allow-extended-strings*' in s:
                allow_ext = True
            continue
        if s.strip() == '':
            block = None
            continue
        if block is None:
            w = s.split()[0]
            if w == 'Frame':
                parts = s.split()
                block = 'frame'
                frame = int(parts[1]) if len(parts) > 1 and parts[1].isdigit() else None
                if frame is not None and not (0 <= frame <= 966):
                    frame = None
            elif w == '[STRINGS]' and allow_ext:
                block = 'strings'
            elif w.lower() in ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer', 'cheat', 'frame', '[pars]', '[strings]'):
                block = 'skip'
            continue
        if '=' not in s:
            continue
        k, v = s.split('=', 1)
        k = k.strip(); v = v.strip()
        if block == 'frame' and frame is not None:
            m = re.match(r'[+-]?\d+', v)
            val = int(m.group(0)) if m else 0
            kl = k.lower()
            st = states[frame]
            if kl == 'sprite number':
                st['sprite number'] = val
            elif kl == 'sprite subnumber':
                st['frame'] = val & 0x7fff
                st['full bright'] = bool(val & 0x8000)
            elif kl == 'duration':
                st['duration'] = val
            elif kl == 'next frame':
                st['next'] = val
        elif block == 'strings':
            v = v.replace('\\n', '\n')
            patched_text[k] = v
def text(key):
    t = texts[key]
    return patched_text.get(t.get('patch name'), t['text'])

# ---------------------------------------------------------------- tables
TANG = 0x010000
SINE = 0x014000
ATAN = 0x01E000
STATES = 0x021000
INFO = 0x023000
DOOMED = 0x025000
TEXH = 0x026000
MAPDIR = 0x027000
TEXCOL = 0x028000
FLATCOL = 0x029000
SPRCOL = 0x02A000
VA2X = 0x02B000
ARCHIVE = 0x100000
for i, v in enumerate(J('tangent.json')):
    put(TANG + 4 * i, struct.pack('<i', v))
for i, v in enumerate(J('sine.json')):
    put(SINE + 4 * i, struct.pack('<i', v))
for i, v in enumerate(J('arctangent.json')):
    put(ATAN + 4 * i, struct.pack('<I', v & 0xffffffff))
rnd = J('random.json')

# renderer tables for a 40 column view with a 90 degree field of view
_tang = J('tangent.json')
VIEWW = 40
def _fmul(a, b):
    return (a * b) >> 16
def _fdiv(a, b):
    if (abs(a) >> 14) >= abs(b):
        return -0x80000000 if (a ^ b) < 0 else 0x7fffffff
    return int(a * 65536 / b)
_cx = (VIEWW // 2) << 16
_focal = _fdiv(_cx, _tang[8192 // 4 + 2048 // 2])
va2x = []
for i in range(4096):
    t = _tang[i]
    if t > 2 * 65536:
        t = -1
    elif t < -2 * 65536:
        t = VIEWW + 1
    else:
        t = _fmul(t, _focal)
        t = (_cx - t + 65535) >> 16
        t = max(-1, min(VIEWW + 1, t))
    va2x.append(t)
x2va = []
for x in range(VIEWW + 1):
    i = 0
    while va2x[i] > x:
        i += 1
    x2va.append(((i << 19) - 0x40000000) & 0xffffffff)
va2x = [0 if t == -1 else (VIEWW if t == VIEWW + 1 else t) for t in va2x]
for i, t in enumerate(va2x):
    reu[VA2X + i] = t

actions = sorted(set(s['action'] for s in states if s['action']))
act_id = {a: i + 1 for i, a in enumerate(actions)}
def asmname(a):
    return 'A_' + re.sub(r'[^A-Za-z0-9]+', '_', a)

for s in states:
    fr = (s['frame'] & 0x7f) | (0x80 if s['full bright'] else 0)
    put(STATES + 8 * s['state'], struct.pack('<BBhBHB', s['sprite number'], fr, s['duration'],
                                               act_id.get(s['action'], 0), s['next'], 0))

sounds = J('sounds.json')
snd_id = {s['name']: s['sound'] for s in sounds}
def st(x):
    return x['state'] if x else 0
def sd(x):
    return snd_id[x] if x else 0
INFO_FIELDS = [  # name, offset, size
    ('DOOMEDNUM', 0, 2), ('SPAWNSTATE', 2, 2), ('SPAWNHEALTH', 4, 4), ('SEESTATE', 8, 2), ('SEESOUND', 10, 1),
    ('REACTIONTIME', 11, 1), ('ATTACKSOUND', 12, 1), ('PAINCHANCE', 13, 2), ('PAINSTATE', 16, 2), ('PAINSOUND', 18, 1),
    ('MELEESTATE', 20, 2), ('MISSILESTATE', 22, 2), ('DEATHSTATE', 24, 2), ('XDEATHSTATE', 26, 2), ('DEATHSOUND', 28, 1),
    ('ACTIVESOUND', 29, 1), ('SPEED', 32, 4), ('RADIUS', 36, 4), ('HEIGHT', 40, 4), ('MASS', 44, 4), ('DAMAGE', 48, 4),
    ('FLAGS', 52, 4), ('RAISESTATE', 56, 2)]
for t in things:
    b = bytearray(64)
    def w(off, size, v):
        b[off:off + size] = (v & ((1 << (8 * size)) - 1)).to_bytes(size, 'little')
    w(0, 2, t['thing number'] or 0)
    w(2, 2, st(t['first state'])); w(4, 4, t['health']); w(8, 2, st(t['see state'])); w(10, 1, sd(t['see sound']))
    w(11, 1, t['reaction time']); w(12, 1, sd(t['attack sound'])); w(13, 2, t['pain chance']); w(16, 2, st(t['pain state']))
    w(18, 1, sd(t['pain sound'])); w(20, 2, st(t['melee state'])); w(22, 2, st(t['missile state']))
    w(24, 2, st(t['death state'])); w(26, 2, st(t['gib state'])); w(28, 1, sd(t['death sound']))
    w(29, 1, sd(t['active sound'])); w(32, 4, t['speed']); w(36, 4, t['radius']); w(40, 4, t['height'])
    w(44, 4, t['mass']); w(48, 4, t['damage']); w(52, 4, t['flags']); w(56, 2, st(t['raise state']))
    put(INFO + 64 * t['type'], b)
for t in reversed(things):  # first type with the number wins
    if t['thing number'] is not None and 0 < t['thing number'] < 4096:
        reu[DOOMED + t['thing number']] = t['type'] + 1

# ---------------------------------------------------------------- textures and flats
def read_textures():
    pn = lump_data(lump_index('PNAMES'))
    texs = []
    for nm in ('TEXTURE1', 'TEXTURE2'):
        i = lump_index(nm)
        if i < 0:
            continue
        d = lump_data(i)
        n = struct.unpack('<i', d[:4])[0]
        for k in range(n):
            o = struct.unpack('<i', d[4 + 4 * k:8 + 4 * k])[0]
            name = d[o:o + 8].split(b'\0')[0].decode('latin1').upper()
            w, h = struct.unpack('<hh', d[o + 12:o + 16])
            texs.append((name, w, h))
    return texs
textures = read_textures()
tex_num = {}
for i, (n, w, h) in enumerate(textures):
    tex_num.setdefault(n, i)
def texnum(name):
    name = name.upper()
    if name.startswith('-'):
        return 0
    return tex_num[name]
for i, (n, w, h) in enumerate(textures):
    put(TEXH + 2 * i, struct.pack('<h', h))
fstart = lump_index('F_START')
def flatnum(name):
    i = lump_index(name)
    assert i >= 0, name
    return i - (fstart + 1)
skyflat = flatnum('F_SKY1')

# colors for the renderer: average palette color of textures and flats, mapped to C64 colors
pal = lump_data(lump_index('PLAYPAL'))[:768]
C64PAL = [(0, 0, 0), (255, 255, 255), (136, 57, 50), (103, 182, 189), (139, 63, 150), (85, 160, 73), (64, 49, 141),
          (191, 206, 114), (139, 84, 41), (87, 66, 0), (184, 105, 98), (80, 80, 80), (120, 120, 120), (148, 224, 137),
          (120, 105, 196), (159, 159, 159)]
def c64col(rgb):
    best = None
    for i, c in enumerate(C64PAL):
        d = sum((a - b) ** 2 for a, b in zip(rgb, c))
        if best is None or d < best[0]:
            best = (d, i)
    return best[1]
def avg_pixels(px):
    if not px:
        return 11
    r = sum(pal[3 * p] for p in px) / len(px)
    g = sum(pal[3 * p + 1] for p in px) / len(px)
    b = sum(pal[3 * p + 2] for p in px) / len(px)
    # boost a bit, the averages are dull
    m = max(r, g, b, 1)
    k = min(1.6, 200 / m)
    return c64col((r * k, g * k, b * k))
def patch_pixels(d, limit=4000):
    w = struct.unpack('<h', d[:2])[0]
    px = []
    for c in range(0, w, max(1, w // 16)):
        o = struct.unpack('<i', d[8 + 4 * c:12 + 4 * c])[0]
        while d[o] != 255 and len(px) < limit:
            n = d[o + 1]
            px.extend(d[o + 3:o + 3 + n])
            o += n + 4
    return px
pnames_d = lump_data(lump_index('PNAMES'))
pnames = [pnames_d[4 + 8 * i:12 + 8 * i].split(b'\0')[0].decode('latin1').upper() for i in range(struct.unpack('<i', pnames_d[:4])[0])]
def tex_color(ti):
    # first patch of the texture
    for nm in ('TEXTURE1', 'TEXTURE2'):
        pass
    return None
tcol = {}
tbase = 0
for nm in ('TEXTURE1', 'TEXTURE2'):
    i = lump_index(nm)
    if i < 0:
        continue
    d = lump_data(i)
    n = struct.unpack('<i', d[:4])[0]
    for k in range(n):
        o = struct.unpack('<i', d[4 + 4 * k:8 + 4 * k])[0]
        npatch = struct.unpack('<h', d[o + 20:o + 22])[0]
        px = []
        for p in range(min(npatch, 3)):
            pi = struct.unpack('<h', d[o + 22 + 10 * p + 4:o + 22 + 10 * p + 6])[0]
            li = lump_index(pnames[pi])
            if li >= 0:
                px += patch_pixels(lump_data(li))
        reu[TEXCOL + tbase + k] = avg_pixels(px)
    tbase += n
fend = lump_index('F_END')
for i in range(fstart + 1, fend):
    d = lump_data(i)
    reu[FLATCOL + i - (fstart + 1)] = avg_pixels(list(d[::7])) if len(d) >= 4096 else 11
reu[FLATCOL + skyflat] = 14
# sprites: color of first picture per sprite name
sprites = J('sprites.json')
sstart, send = lump_index('S_START'), lump_index('S_END')
for si, sn in enumerate(sprites):
    col = 7
    for li in range(sstart + 1, send):
        if lumps[li][0].startswith(sn.upper()) and lumps[li][2] > 8:
            col = avg_pixels(patch_pixels(lump_data(li)))
            break
    reu[SPRCOL + si] = col

# ---------------------------------------------------------------- maps
def pack_maps():
    """Archive: compact near-WAD records; the C64 expands them into the working area at level start.
    things 10 (raw), lines 14 (raw), sides 12 (xoff,yoff,top,bottom,mid,sector), verts 4 (raw), segs 12 (raw),
    ssectors 4 (raw), nodes 28 (raw), sectors 14 (floor,ceil,floorpic,ceilpic,light,special,tag), reject, blockmap raw."""
    addr = ARCHIVE
    for m in range(1, 33):
        mi = lump_index('MAP%02d' % m)
        if mi < 0:
            continue
        L = [lump_data(mi + k) for k in range(1, 11)]
        things_l, lines_l, sides_l, verts_l, segs_l, ssec_l, nodes_l, sec_l, rej_l, bm_l = L
        nth, nli, nsi, nve = len(things_l) // 10, len(lines_l) // 14, len(sides_l) // 30, len(verts_l) // 4
        nse, nss, nno, nsc = len(segs_l) // 12, len(ssec_l) // 4, len(nodes_l) // 28, len(sec_l) // 26
        base = addr + 64
        def alloc(n):
            nonlocal base
            a = base
            base += (n + 15) & ~15
            return a
        nm = lambda x: x.split(b'\0')[0].decode('latin1')
        a_th = alloc(10 * nth); put(a_th, things_l[:10 * nth])
        a_li = alloc(14 * nli); put(a_li, lines_l[:14 * nli])
        a_si = alloc(12 * nsi)
        for i in range(nsi):
            xo, yo, t1, t2, t3, sc = struct.unpack('<hh8s8s8sh', sides_l[30 * i:30 * i + 30])
            put(a_si + 12 * i, struct.pack('<hhhhhh', xo, yo, texnum(nm(t1)), texnum(nm(t2)), texnum(nm(t3)), sc))
        a_ve = alloc(4 * nve); put(a_ve, verts_l[:4 * nve])
        a_se = alloc(12 * nse); put(a_se, segs_l[:12 * nse])
        a_ss = alloc(4 * nss); put(a_ss, ssec_l[:4 * nss])
        a_no = alloc(28 * nno); put(a_no, nodes_l[:28 * nno])
        a_sc = alloc(14 * nsc)
        for i in range(nsc):
            fh, ch, ff, cf, li, spc, tg = struct.unpack('<hh8s8shhh', sec_l[26 * i:26 * i + 26])
            put(a_sc + 14 * i, struct.pack('<hhhhhhh', fh, ch, flatnum(nm(ff)), flatnum(nm(cf)), li, spc, tg))
        a_rj = alloc(len(rej_l)); put(a_rj, rej_l)
        a_bm = alloc(len(bm_l)); put(a_bm, bm_l)
        hdr = struct.pack('<HHHHHHHHII', nth, nli, nsi, nve, nse, nss, nno, nsc, len(rej_l), len(bm_l) // 2)
        hdr += struct.pack('<10I', a_th, a_li, a_si, a_ve, a_se, a_ss, a_no, a_sc, a_rj, a_bm)
        put(addr, hdr)
        put(MAPDIR + 4 * m, struct.pack('<I', addr))
        addr = (base + 0xff) & ~0xff
    return addr
archive_end = pack_maps()
assert archive_end <= 0xA00000, hex(archive_end)

# ---------------------------------------------------------------- overlays
ov_addr = 0
ovl_info = []
for f in OVERLAYS:
    b = open(f, 'rb').read()
    put(ov_addr, b)
    ovl_info.append((ov_addr, len(b)))
    ov_addr += (len(b) + 255) & ~255
assert ov_addr <= TANG

open(os.path.join(OUT, 'doom.reu'), 'wb').write(reu)

# ---------------------------------------------------------------- asm includes
inc = []
def eq(name, v):
    inc.append('%s = %d' % (name, v))
for n, v in [('REU_TANG', TANG), ('REU_SINE', SINE), ('REU_ATAN', ATAN), ('REU_STATES', STATES), ('REU_INFO', INFO),
             ('REU_DOOMED', DOOMED), ('REU_TEXH', TEXH), ('REU_MAPDIR', MAPDIR), ('REU_TEXCOL', TEXCOL),
             ('REU_FLATCOL', FLATCOL), ('REU_SPRCOL', SPRCOL), ('REU_VA2X', VA2X), ('SKYFLATNUM', skyflat), ('NUMSTATES', len(states)),
             ('NUMTYPES', len(things))]:
    eq(n, v)
for n, o, s in INFO_FIELDS:
    eq('MI_' + n, o)
for s in sounds:
    eq('sfx_' + s['name'], s['sound'])
for t in things:
    eq('MT_' + re.sub(r'[^A-Za-z0-9]+', '_', t['label']).upper(), t['type'])
for k, v in json.load(open(os.path.join(DATA, 'flags.json')))['data'].items():
    eq('MF_' + re.sub(r'[^A-Za-z0-9]+', '_', k).upper(), v)
for s in states:
    eq('S_' + re.sub(r'[^A-Za-z0-9]+', '_', s['label']).upper(), s['state'])
for a in actions:
    eq('ACT_' + re.sub(r'[^A-Za-z0-9]+', '_', a).upper(), act_id[a])
eq('NUMACTIONS', len(actions) + 1)
for si, sn in enumerate(sprites):
    eq('SPR_' + sn, si)
open(os.path.join(OUT, 'gen_consts.inc'), 'w').write('\n'.join(inc) + '\n')

# action jump table (lo/hi of addr-1)
lines_ = ['; generated action dispatch table', '.segment "RODATA"', 'action_lo:', '  .byte 0']
for a in actions:
    lines_.append('  .byte <(%s-1)' % asmname(a))
lines_.append('action_hi:')
lines_.append('  .byte 0')
for a in actions:
    lines_.append('  .byte >(%s-1)' % asmname(a))
open(os.path.join(OUT, 'gen_actions.inc'), 'w').write('\n'.join(lines_) + '\n')

# random table, weapons, switches, animations, texts
o = ['.segment "RODATA"', 'rndtable:']
for i in range(0, 256, 16):
    o.append('  .byte ' + ','.join(str(x) for x in rnd[i:i + 16]))
o.append('x2va: .dword ' + ','.join(str(v) for v in x2va))
amap = {'bullets': 0, 'shells': 1, 'cells': 2, 'rockets': 3, 'none': 5}
for fld, key in [('upstate', 'raise state'), ('downstate', 'lower state'), ('readystate', 'ready state'),
                 ('atkstate', 'fire state'), ('flashstate', 'flash state')]:
    o.append('wp_%s_lo: .byte %s' % (fld, ','.join(str(w[key]['state'] & 255) for w in weapons)))
    o.append('wp_%s_hi: .byte %s' % (fld, ','.join(str(w[key]['state'] >> 8) for w in weapons)))
o.append('wp_ammo: .byte %s' % ','.join(str(w['ammo number']) for w in weapons))
sw = [s for s in J('switches.json')]
o.append('NUMSWITCHPAIRS = %d' % len(sw))
o.append('switch_tex: ; off,on pairs')
for s in sw:
    o.append('  .word %d,%d' % (texnum(s['off']), texnum(s['on'])))
anims = []
for a in J('animations.json'):
    if a['kind'] == 'flat':
        if lump_index(a['first']) < 0:
            continue
        anims.append((1, flatnum(a['first']), flatnum(a['last'])))
    else:
        if a['first'].upper() not in tex_num:
            continue
        anims.append((0, texnum(a['first']), texnum(a['last'])))
o.append('NUMANIMS = %d' % len(anims))
o.append('anim_tab: ; isflat, first, last(word)')
for a in anims:
    o.append('  .byte %d' % a[0])
    o.append('  .word %d,%d' % (a[1], a[2]))
def asc(s):
    s = s.replace('\n', ' ')
    return ','.join(str(ord(c) & 0x7f) for c in s) + ',0'
for key, t in texts.items():
    if not (key.startswith(('pickup', 'need', 'cheat')) or (key.startswith('title MAP'))):
        continue
    lab = 'txt_' + re.sub(r'[^A-Za-z0-9]+', '_', key)
    o.append('%s: .byte %s' % (lab, asc(text(key))))
open(os.path.join(OUT, 'gen_data.inc'), 'w').write('\n'.join(o) + '\n')
print('archive end %06x, overlays %s, textures %d, actions %d' % (archive_end, ovl_info, len(textures), len(actions)))
