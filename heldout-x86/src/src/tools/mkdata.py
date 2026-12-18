#!/usr/bin/env python3
"""Turns ../data/*.json and the IWAD's DEHACKED patch into NASM include files.

usage: mkdata.py <datadir> <iwad> <outdir>
Writes:
  info_consts.inc  constants (S_*, MT_*, SPR_*, sfx_*, mus_*, counts)
  info.inc         tables (states, mobjinfo, weaponinfo, names, math tables,
                   texts, switches, animations, cheat codes)
  action_stubs.inc STUB lines for every action routine
"""
import json, os, re, struct, sys

datadir, iwad, outdir = sys.argv[1:4]

def load(name):
    with open(os.path.join(datadir, name + '.json')) as f:
        return json.load(f)['data']

states = load('states')
things = load('things')
weapons = load('weapons')
sprites = load('sprites')
sounds = load('sounds')
music = load('music')
texts = load('texts')
switches = load('switches')
anims = load('animations')

ACTIONS = {
 'BFG charge sound': 'A_BFGsound', 'BFG rays': 'A_BFGSpray', 'Icon death explosions': 'A_BrainScream',
 'Icon ends level': 'A_BrainDie', 'Icon explosion again': 'A_BrainExplode', 'Icon pain': 'A_BrainPain',
 'Icon wakes': 'A_BrainAwake', 'arachnotron shot': 'A_BspiAttack', 'arch-vile blast': 'A_VileAttack',
 'arch-vile chase': 'A_VileChase', 'arch-vile mark': 'A_VileTarget', 'arch-vile start': 'A_VileStart',
 'baron attack': 'A_BruisAttack', 'become passable': 'A_Fall', 'cacodemon attack': 'A_HeadAttack',
 'chaingunner keeps firing': 'A_CPosRefire', 'chaingunner shot': 'A_CPosAttack', 'chase': 'A_Chase',
 'chase with arachnotron step': 'A_BabyMetal', 'chase with hoof step': 'A_Hoof', 'chase with metal step': 'A_Metal',
 'check reload': 'A_CheckReload', 'close super shotgun': 'A_CloseShotgun2', 'cube flies': 'A_SpawnFly',
 'cube flies with sound': 'A_SpawnSound', 'cyberdemon rocket': 'A_CyberAttack', 'death cry': 'A_Scream',
 'demon bite': 'A_SargAttack', 'explode': 'A_Explode', 'face target': 'A_FaceTarget', 'fire BFG': 'A_FireBFG',
 'fire chaingun': 'A_FireCGun', 'fire follows': 'A_Fire', 'fire follows with crackle': 'A_FireCrackle',
 'fire pistol': 'A_FirePistol', 'fire plasma': 'A_FirePlasma', 'fire rocket': 'A_FireMissile',
 'fire shotgun': 'A_FireShotgun', 'fire starts': 'A_StartFire', 'fire super shotgun': 'A_FireShotgun2',
 'gib sound': 'A_XScream', 'gun flash': 'A_GunFlash', 'homing': 'A_Tracer', 'imp attack': 'A_TroopAttack',
 'last Keen': 'A_KeenDie', 'last boss': 'A_BossDeath', 'light 1': 'A_Light1', 'light 2': 'A_Light2',
 'light off': 'A_Light0', 'load super shotgun': 'A_LoadShotgun2', 'look for a target': 'A_Look',
 'lost soul charge': 'A_SkullAttack', 'lower weapon': 'A_Lower', 'mancubus ready': 'A_FatRaise',
 'mancubus volley 1': 'A_FatAttack1', 'mancubus volley 2': 'A_FatAttack2', 'mancubus volley 3': 'A_FatAttack3',
 'mastermind keeps firing': 'A_SpidRefire', 'open super shotgun': 'A_OpenShotgun2',
 'pain elemental attack': 'A_PainAttack', 'pain elemental death': 'A_PainDie', 'pain sound': 'A_Pain',
 'player death cry': 'A_PlayerScream', 'punch': 'A_Punch', 'raise weapon': 'A_Raise', 'refire': 'A_ReFire',
 'revenant launch': 'A_SkelMissile', 'revenant punch': 'A_SkelFist', 'revenant swing': 'A_SkelWhoosh',
 'saw': 'A_Saw', 'shotgun guy shot': 'A_SPosAttack', 'spit cube': 'A_BrainSpit', 'weapon ready': 'A_WeaponReady',
 'zombieman shot': 'A_PosAttack',
}

def ident(label):
    s = re.sub(r'[^A-Za-z0-9]+', '_', label).strip('_').upper()
    return s

def uniq(names):
    seen = {}
    out = []
    for n in names:
        if n in seen:
            seen[n] += 1
            out.append('%s_%d' % (n, seen[n]))
        else:
            seen[n] = 0
            out.append(n)
    return out

# ---------------------------------------------------------------- WAD + DEHACKED
def read_wad(path):
    d = open(path, 'rb').read()
    n, o = struct.unpack('<ii', d[4:12])
    lumps = []
    for i in range(n):
        p, s, nm = struct.unpack('<ii8s', d[o + 16 * i:o + 16 * i + 16])
        lumps.append((nm.rstrip(b'\0').decode('latin1').upper(), d[p:p + s]))
    return lumps

lumps = read_wad(iwad)
names = [n for n, _ in lumps]
st = [dict(s) for s in states]
wp = [dict(w) for w in weapons]
text_values = {k: v['text'] for k, v in texts.items()}
CHEAT_DEFAULTS = {'change music': 'idmus', 'chainsaw': 'idchoppers', 'god mode': 'iddqd', 'ammo & keys': 'idkfa',
    'ammo': 'idfa', 'no clipping 1': 'idspispopd', 'no clipping 2': 'idclip', 'invincibility': 'idbeholdv',
    'berserk': 'idbeholds', 'invisibility': 'idbeholdi', 'radiation suit': 'idbeholdr', 'auto-map': 'idbeholda',
    'lite-amp goggles': 'idbeholdl', 'behold menu': 'idbehold', 'level warp': 'idclev', 'player position': 'idmypos',
    'map cheat': 'iddt'}
cheats = dict(CHEAT_DEFAULTS)
bgflats = {'BGFLATE1': 'FLOOR4_8', 'BGFLATE2': 'SFLR6_1', 'BGFLATE3': 'MFLR8_4', 'BGFLATE4': 'MFLR8_3',
           'BGFLAT06': 'SLIME16', 'BGFLAT11': 'RROCK14', 'BGFLAT20': 'RROCK07', 'BGFLAT30': 'RROCK17',
           'BGFLAT15': 'RROCK13', 'BGFLAT31': 'RROCK19', 'BGCASTCALL': 'BOSSBACK'}

def parse_int(v):
    m = re.match(r'\s*([+-]?\d+)', v)
    return int(m.group(1)) if m else 0

def apply_dehacked(raw):
    text = raw.replace(b'\0', b'').decode('latin1')
    lines = text.split('\n')
    lines = [l[:-1] if l.endswith('\r') else l for l in lines]
    if not lines or lines[0] not in ('Patch File for DeHackEd v3.0', 'Patch File for DeHackEd v2.3'):
        return
    allow = False
    block = None      # ('frame', n) / ('strings',) / ('cheat',) / ('skip',)
    i = 1
    patched_texts = {}
    while i < len(lines):
        line = lines[i]
        i += 1
        # backslash handling inside text blocks
        if block and block[0] == 'strings':
            while line.endswith('\\') and not line.endswith('\\\\') and i < len(lines):
                line = line[:-1] + lines[i].lstrip()
                i += 1
        s = line.lstrip()
        if s.startswith('#'):
            if '*allow-extended-strings*' in s:
                allow = True
            continue
        if s.strip() == '':
            block = None
            continue
        if block is None:
            w = s.split()[0]
            if w.lower() == 'frame':
                parts = s.split()
                ok = w == 'Frame' and len(parts) > 1 and re.fullmatch(r'\d+', parts[1]) and 0 <= int(parts[1]) <= 966
                block = ('frame', int(parts[1]) if ok else None)
            elif w.upper() == '[STRINGS]' and allow:
                block = ('strings',)
            elif w.lower() == 'cheat':
                block = ('cheat',)
            elif w.lower() in ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer'):
                block = ('skip',)
            continue
        if '=' not in s:
            continue
        name, value = s.split('=', 1)
        name = name.strip()
        value = value.strip()
        if block[0] == 'frame' and block[1] is not None:
            n = block[1]
            v = parse_int(value)
            nl = name.lower()
            if n == 966:
                w0 = wp[0]
                if nl == 'duration': w0['ammo number'] = v
                elif nl == 'codep frame': w0['raise state'] = {'state': v}
                elif nl == 'next frame': w0['lower state'] = {'state': v}
                elif nl == 'unknown 1': w0['ready state'] = {'state': v}
                elif nl == 'unknown 2': w0['fire state'] = {'state': v}
                else: return
                continue
            if nl == 'sprite number': st[n]['sprite number'] = v
            elif nl == 'sprite subnumber':
                st[n]['frame'] = v & 0x7fff
                st[n]['full bright'] = bool(v & 0x8000)
                st[n]['frame raw'] = v
            elif nl == 'duration': st[n]['duration'] = v
            elif nl == 'next frame': st[n]['next'] = v
            elif nl == 'unknown 1': st[n]['x offset'] = v
            elif nl == 'unknown 2': st[n]['y offset'] = v
        elif block[0] == 'strings':
            # process escapes
            out = ''
            j = 0
            while j < len(value):
                c = value[j]
                if c == '\\' and j + 1 < len(value):
                    out += '\n' if value[j + 1] == 'n' else value[j + 1]
                    j += 2
                else:
                    out += c
                    j += 1
            patched_texts[name] = out.strip()
        elif block[0] == 'cheat':
            key = name.lower()
            if key in cheats:
                orig = CHEAT_DEFAULTS[key]
                v = value.split('\xff')[0][:len(orig)]
                cheats[key] = v
    # texts
    by_patch = {v['patch name']: k for k, v in texts.items() if v['patch name']}
    for pname, val in patched_texts.items():
        if pname in bgflats:
            bgflats[pname] = val
            continue
        if pname in ('EMPTYSTRING',) or pname.startswith('HUSTR_CHATMACRO'):
            continue
        k = by_patch.get(pname)
        if k is None or k == 'startup CD-ROM':
            continue
        if k in ('ask quicksave', 'ask quickload'):
            markers = re.findall(r'%.', val)
            if len(markers) > 1 or (markers and markers[0] != '%s'):
                continue
        orig = texts[k]['text']
        for kk, vv in texts.items():
            if vv['text'] == orig and kk not in ('empty slot', 'startup CD-ROM') and not kk.startswith('chat macro'):
                text_values[kk] = val

if 'FREEDOOM' in names and 'DEHACKED' in names:
    idx = len(names) - 1 - names[::-1].index('DEHACKED')
    apply_dehacked(lumps[idx][1])

# ---------------------------------------------------------------- output helpers
def dbstr(s):
    """NASM db for a zero-terminated latin1 string."""
    parts = []
    cur = ''
    for ch in s:
        o = ord(ch)
        if 32 <= o < 127 and ch != '"':
            cur += ch
        else:
            if cur:
                parts.append('"%s"' % cur)
                cur = ''
            parts.append(str(o & 255))
    if cur:
        parts.append('"%s"' % cur)
    parts.append('0')
    return 'db ' + ', '.join(parts)

def name8(n):
    return 'db ' + ', '.join(['"%s"' % n] + ['0'] * (8 - len(n)))

state_ids = uniq(['S_' + ident(s['label']) for s in states])
mt_ids = uniq(['MT_' + ident(t['label']) for t in things])
sfx_index = {s['name']: s['sound'] for s in sounds}
mus_index = {m['name']: m['music'] for m in music}

def sfxnum(name):
    return 0 if name is None else sfx_index[name]

def stnum(ref):
    return 0 if ref is None else ref['state']

C = []
C.append('; generated by tools/mkdata.py - do not edit')
C.append('%%define NUMSTATES %d' % len(states))
C.append('%%define NUMMOBJTYPES %d' % len(things))
C.append('%%define NUMSPRITES %d' % len(sprites))
C.append('%%define NUMSFX %d' % len(sounds))
C.append('%%define NUMMUSIC %d' % len(music))
for i, n in enumerate(state_ids):
    C.append('%%define %s %d' % (n, i))
for i, n in enumerate(mt_ids):
    C.append('%%define %s %d' % (n, i))
for i, n in enumerate(sprites):
    C.append('%%define SPR_%s %d' % (n, i))
for s in sounds:
    C.append('%%define sfx_%s %d' % (s['name'], s['sound']))
for m in music:
    C.append('%%define mus_%s %d' % (m['name'], m['music']))
with open(os.path.join(outdir, 'info_consts.inc'), 'w') as f:
    f.write('\n'.join(C) + '\n')

D = []
D.append('; generated by tools/mkdata.py - do not edit')
D.append('align 4')
# states
D.append('GLOBAL_DATA states')
for i, s in enumerate(st):
    frame = s.get('frame raw', s['frame'] | (0x8000 if s['full bright'] else 0))
    act = ACTIONS[s['action']] if s['action'] else '0'
    D.append('    dd %d, %d, %d, %s, %d, %d, %d ; %d %s' % (
        s['sprite number'], frame, s['duration'], act, s['next'], s['x offset'], s['y offset'], i, s['label']))
# mobjinfo
D.append('GLOBAL_DATA mobjinfo')
for t in things:
    vals = [t['thing number'] if t['thing number'] is not None else -1, stnum(t['first state']), t['health'],
            stnum(t['see state']), sfxnum(t['see sound']), t['reaction time'], sfxnum(t['attack sound']),
            stnum(t['pain state']), t['pain chance'], stnum(t['death state']), stnum(t['melee state']),
            stnum(t['missile state']), stnum(t['gib state']), sfxnum(t['death sound']), t['speed'],
            t['radius'], t['height'], t['mass'], t['damage'], sfxnum(t['active sound']), t['flags'],
            stnum(t['raise state'])]
    D.append('    dd %s ; %s' % (', '.join(str(v) for v in vals), t['label']))
# weaponinfo
D.append('GLOBAL_DATA weaponinfo')
for w in wp:
    D.append('    dd %d, %d, %d, %d, %d, %d ; %s' % (w['ammo number'], w['raise state']['state'],
             w['lower state']['state'], w['ready state']['state'], w['fire state']['state'],
             w['flash state']['state'], w['label']))
# sprite names
D.append('GLOBAL_DATA sprnames')
for n in sprites:
    D.append('    dd sprname_%s' % n)
D.append('    dd 0')
for n in sprites:
    D.append('sprname_%s: db "%s", 0' % (n, n))
# sounds
D.append('align 4')
D.append('GLOBAL_DATA S_sfx')
for s in sounds:
    link = ('S_sfx + %d*sfxinfo_t_size' % sfx_index[s['plays instead']]) if s['plays instead'] else '0'
    D.append('    dd sfxname_%d, 0, %d, %s, %d, %d, 0, 0, -1' % (s['sound'], s['priority'], link, s['pitch'],
             s['volume change']))
for s in sounds:
    D.append('sfxname_%d: db "%s", 0' % (s['sound'], s['name']))
D.append('align 4')
D.append('GLOBAL_DATA S_music')
for m in music:
    D.append('    dd musname_%d, 0, 0, 0' % m['music'])
for m in music:
    D.append('musname_%d: db "%s", 0' % (m['music'], m['name']))
# math tables: finetangent directly followed by finesine (chapter 02 §4)
D.append('align 4')
D.append('GLOBAL_DATA finetangent')
tan = load('tangent')
for i in range(0, len(tan), 16):
    D.append('    dd ' + ', '.join(str(v) for v in tan[i:i + 16]))
D.append('GLOBAL_DATA finesine')
sine = load('sine')
for i in range(0, len(sine), 16):
    if i == 2048:
        D.append('GLOBAL_DATA finecosine')
    D.append('    dd ' + ', '.join(str(v) for v in sine[i:i + 16]))
D.append('GLOBAL_DATA tantoangle')
atan = load('arctangent')
for i in range(0, len(atan), 16):
    D.append('    dd ' + ', '.join(str(v & 0xffffffff) for v in atan[i:i + 16]))
D.append('GLOBAL_DATA rndtable')
rnd = load('random')
for i in range(0, 256, 16):
    D.append('    db ' + ', '.join(str(v) for v in rnd[i:i + 16]))
D.append('GLOBAL_DATA gammatable')
for g in load('gamma'):
    for i in range(0, 256, 16):
        D.append('    db ' + ', '.join(str(v) for v in g[i:i + 16]))
# texts
D.append('; texts (after the DEHACKED patch)')
for k in texts:
    D.append('GLOBAL_DATA txt_%s' % ident(k))
    D.append('    ' + dbstr(text_values[k]))
# cheats
D.append('; cheat key sequences (after the DEHACKED patch)')
for k, v in cheats.items():
    D.append('GLOBAL_DATA cheatseq_%s' % ident(k))
    D.append('    ' + dbstr(v))
for k, v in bgflats.items():
    D.append('GLOBAL_DATA name_%s' % k)
    D.append('    ' + dbstr(v))
# switches: off name, on name, game
D.append('align 4')
D.append('GLOBAL_DATA switchlist')
for s in switches:
    D.append('    ' + name8(s['off']) + ', ' + name8(s['on'])[3:])
    D.append('    dd %d' % s['game'])
D.append('    times 16 db 0')
D.append('    dd 0')
D.append('%%define NUMSWITCHDEFS %d' % len(switches))
# animations: kind (0 flat, 1 texture), last name, first name, speed
D.append('GLOBAL_DATA animdefs')
for a in anims:
    D.append('    dd %d' % (0 if a['kind'] == 'flat' else 1))
    D.append('    ' + name8(a['last']) + ', 0, ' + name8(a['first'])[3:] + ', 0, 0, 0')
    D.append('    dd %d' % a['tics per picture'])
D.append('    dd -1')
D.append('%%define NUMANIMDEFS %d' % len(anims))
with open(os.path.join(outdir, 'info.inc'), 'w') as f:
    f.write('\n'.join(D) + '\n')

with open(os.path.join(outdir, 'action_stubs.inc'), 'w') as f:
    for a in sorted(set(ACTIONS.values())):
        f.write('STUB %s\n' % a)

with open(os.path.join(outdir, 'texts_list.txt'), 'w') as f:
    for k in texts:
        f.write('txt_%s = %r\n' % (ident(k), text_values[k]))
print('mkdata: %d states, %d things, %d texts' % (len(states), len(things), len(texts)))
