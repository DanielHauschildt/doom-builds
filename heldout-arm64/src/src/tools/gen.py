#!/usr/bin/env python3
"""Data conversion only: turns ../data/*.json and the IWAD into assembler data.

Usage: gen.py <spec-data-dir> <iwad-path> <out-dir>

Outputs (all in out-dir):
  info.inc     .equ constants (MT_*, S_*, SPR_*, sfx_*, mus_*, MF_*), game mode/version of the IWAD
  info.s       states, mobjinfo, weaponinfo, sprnames, S_sfx, sfx/music lump names (with the IWAD's patch applied)
  tables.s     finetangent+finesine (contiguous), tantoangle, rndtable, gammatable
  texts.s      every text of texts.json as  txt_<key>: .asciz  (patched), plus cheat sequences
  texts_index.txt  key -> label list (for humans)
  anims.s      animdefs and switch list
  wad.s        .incbin of the IWAD
"""
import json, os, re, struct, sys

datadir, wadpath, out = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(out, exist_ok=True)

def J(name):
    return json.load(open(os.path.join(datadir, name)))['data']

def ident(s):
    s = re.sub(r'[^0-9A-Za-z]+', '_', s).strip('_')
    return s

states = J('states.json')
things = J('things.json')
weapons = J('weapons.json')
sprites = J('sprites.json')
sounds = J('sounds.json')
music = J('music.json')
flags = J('flags.json')
texts = J('texts.json')
anims = J('animations.json')
switches = J('switches.json')

# ---------------------------------------------------------------- WAD
wad = open(wadpath, 'rb').read()
nlumps, diroff = struct.unpack('<ii', wad[4:12])
lumps = []
for i in range(nlumps):
    p, s, nm = struct.unpack('<ii8s', wad[diroff + 16 * i: diroff + 16 * i + 16])
    lumps.append((nm.split(b'\0')[0].decode('latin1').upper(), p, s))
names = [l[0] for l in lumps]

def lump(name):
    idx = [i for i, l in enumerate(lumps) if l[0] == name]
    if not idx:
        return None
    _, p, s = lumps[idx[-1]]
    return wad[p:p + s]

# game, edition, version (chapter 16)
base = os.path.basename(wadpath).lower()
game = None
if base in ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad'):
    game = 'doom2'
elif base in ('doom.wad', 'doom1.wad', 'freedoom1.wad'):
    game = 'doom'
else:
    for n in names:
        if n == 'MAP01':
            game = 'doom2'; break
        if n == 'E1M1':
            game = 'doom'; break
if game is None:
    sys.exit('Unknown or invalid IWAD file.')
# gamemode: 0 shareware 1 registered 2 commercial (doom2) 3 retail
if game == 'doom':
    later = names[1:]
    if 'E4M1' in later:
        gamemode = 3
    elif 'E3M1' in later:
        gamemode = 1
    else:
        gamemode = 0
else:
    gamemode = 2
# gameversion: 6 = 1.9, 8 = ultimate (numbers of chapter 16 table)
if game == 'doom' and gamemode == 3:
    gameversion = 8
else:
    gameversion = 6
    for dn in ('DEMO1', 'DEMO2', 'DEMO3'):
        if dn in names[1:]:
            b = lump(dn)[0]
            m = {106: 3, 107: 4, 108: 5, 109: 6}
            if b <= 4:
                gameversion = 1; break
            if b in m:
                gameversion = m[b]; break
    if gameversion < 6:
        sys.exit('only versions 1.9 and Ultimate Doom are supported')
    if gamemode == 3:
        gamemode = 1

# ---------------------------------------------------------------- patch (chapter 15)
text_override = {}       # patch name -> new text
cheat_override = {}      # cheat name (lower) -> code
bg_override = {}
fist_patch = {}
state_patch = {}         # state -> dict
if 'FREEDOOM' in names and lump('DEHACKED') is not None:
    raw = lump('DEHACKED').decode('latin1').replace('\0', '')
    lines = raw.split('\n')
    lines = [l[:-1] if l.endswith('\r') else l for l in lines]
    if lines and lines[0] in ('Patch File for DeHackEd v3.0', 'Patch File for DeHackEd v2.3'):
        allow_ext = False
        block = None  # (kind, arg)
        i = 1
        def unescape_join(i):
            # join backslash-continued lines starting at i; returns (text, next i)
            s = lines[i]
            i += 1
            while s.endswith('\\') and not s.endswith('\\\\') and i < len(lines):
                s = s[:-1] + lines[i].lstrip()
                i += 1
            return s, i
        while i < len(lines):
            if allow_ext:
                line, i = unescape_join(i)
            else:
                line = lines[i]; i += 1
            l = line.lstrip()
            if l.startswith('#'):
                if '*allow-extended-strings*' in l:
                    allow_ext = True
                continue
            if l.strip() == '':
                block = None
                continue
            if block is None:
                w = l.split()[0]
                wl = w.lower()
                if wl == 'frame':
                    parts = l.split()
                    num = None
                    if w == 'Frame' and len(parts) > 1 and re.fullmatch(r'\d+', parts[1]):
                        num = int(parts[1])
                        if not (0 <= num <= 966):
                            num = None
                    block = ('frame', num)
                elif wl == '[strings]':
                    block = ('strings', None) if allow_ext else None
                elif wl == 'cheat':
                    block = ('cheat', None)
                elif wl in ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer'):
                    block = ('skip', None)
                continue
            kind, arg = block
            if '=' not in l:
                continue
            name, val = l.split('=', 1)
            name = name.strip(); val = val.strip()
            if kind == 'frame' and arg is not None:
                m = re.match(r'[+-]?\d+', val)
                v = int(m.group(0)) if m else 0
                if arg == 966:
                    fist_patch[name.lower()] = v
                else:
                    state_patch.setdefault(arg, {})[name.lower()] = v
            elif kind == 'strings':
                # backslash rules
                o = ''
                k = 0
                while k < len(val):
                    c = val[k]
                    if c == '\\' and k + 1 < len(val):
                        o += '\n' if val[k + 1] == 'n' else val[k + 1]
                        k += 2
                    elif c == '\\':
                        k += 1
                    else:
                        o += c; k += 1
                text_override[name] = o.strip()
            elif kind == 'cheat':
                cheat_override[name.lower()] = val
    print('patch: %d states, %d texts, cheats %s' % (len(state_patch), len(text_override), cheat_override), file=sys.stderr)

for sn, ch in state_patch.items():
    st = states[sn]
    for k, v in ch.items():
        if k == 'sprite number':
            st['sprite number'] = v
        elif k == 'sprite subnumber':
            st['frame'] = v & 0x7fff; st['full bright'] = bool(v & 0x8000)
        elif k == 'duration':
            st['duration'] = v
        elif k == 'next frame':
            st['next'] = v
        elif k == 'unknown 1':
            st['x offset'] = v
        elif k == 'unknown 2':
            st['y offset'] = v

# ---------------------------------------------------------------- info.inc
inc = []
E = lambda n, v: inc.append('.equ %s, %d' % (n, v))
E('GAMEMODE_BUILD', gamemode)
E('GAMEVERSION_BUILD', gameversion)
E('NUMSTATES', len(states)); E('NUMMOBJTYPES', len(things)); E('NUMSPRITES', len(sprites))
E('NUMSFX', len(sounds)); E('NUMMUSIC', len(music)); E('NUMWEAPONINFO', len(weapons))
for i, t in enumerate(things):
    E('MT_' + ident(t['label']).upper(), i)
for s in states:
    E('S_' + ident(s['label']).upper(), s['state'])
for i, n in enumerate(sprites):
    E('SPR_' + n, i)
for s in sounds:
    E('sfx_' + s['name'], s['sound'])
for m in music:
    E('mus_' + m['name'], m['music'])
for k, v in flags.items():
    E('MF_' + ident(k).upper(), v)
open(os.path.join(out, 'info.inc'), 'w').write('\n'.join(inc) + '\n')

# ---------------------------------------------------------------- info.s
sfxnum = {s['name']: s['sound'] for s in sounds}
o = ['.section .data', '.balign 16']
actions = set()
o.append('.global states\nstates:')
for s in states:
    act = s['action']
    a = '0'
    if act:
        a = 'A_' + ident(act); actions.add(a)
    o.append('  .word %d, %d, %d, 0\n  .quad %s\n  .word %d, %d, %d, 0' % (
        s['sprite number'], s['frame'] | (0x8000 if s['full bright'] else 0), s['duration'], a,
        s['next'], s['x offset'], s['y offset']))
o.append('.global mobjinfo\nmobjinfo:')
def stn(x):
    return x['state'] if x else 0
def snd(x):
    return sfxnum[x] if x else 0
for t in things:
    vals = [t['thing number'] if t['thing number'] is not None else -1, stn(t['first state']), t['health'],
            stn(t['see state']), snd(t['see sound']), t['reaction time'], snd(t['attack sound']),
            stn(t['pain state']), t['pain chance'], snd(t['pain sound']), stn(t['melee state']),
            stn(t['missile state']), stn(t['death state']), stn(t['gib state']), snd(t['death sound']),
            t['speed'], t['radius'], t['height'], t['mass'], t['damage'], snd(t['active sound']),
            t['flags'], stn(t['raise state']), 0]
    o.append('  .word ' + ', '.join(str(v) for v in vals))
o.append('.global weaponinfo\nweaponinfo:')
for w in weapons:
    vals = [w['ammo number'], w['raise state']['state'], w['lower state']['state'], w['ready state']['state'],
            w['fire state']['state'], w['flash state']['state']]
    if w['weapon'] == 0 and fist_patch:
        # state 966 quirk (chapter 15 §3)
        for k, v in fist_patch.items():
            if k == 'duration': vals[0] = v
            elif k == 'codep frame': vals[1] = v
            elif k == 'next frame': vals[2] = v
            elif k == 'unknown 1': vals[3] = v
            elif k == 'unknown 2': vals[4] = v
    o.append('  .word ' + ', '.join(str(v) for v in vals))
o.append('.global sprnames\nsprnames:')
for n in sprites:
    o.append('  .ascii "%s"' % n)
o.append('.balign 8\n.global S_sfx\nS_sfx:')
for s in sounds:
    link = sfxnum[s['plays instead']] if s['plays instead'] else -1
    o.append('  .word %d, %d, %d, %d' % (s['priority'], link, s['pitch'], s['volume change']))
o.append('.global sfx_lumpnames\nsfx_lumpnames:')
for s in sounds:
    nm = ('DS' + s['name'].upper())[:8]
    o.append('  .ascii "%s"' % nm.ljust(8, '\0').replace('\0', '\\0'))
o.append('.global music_lumpnames\nmusic_lumpnames:')
for m in music:
    nm = ('D_' + m['name'].upper())[:8]
    o.append('  .ascii "%s"' % nm.ljust(8, '\0').replace('\0', '\\0'))
open(os.path.join(out, 'info.s'), 'w').write('\n'.join(o) + '\n')
open(os.path.join(out, 'actions.txt'), 'w').write('\n'.join(sorted(actions)) + '\n')

# ---------------------------------------------------------------- tables.s
o = ['.section .rodata', '.balign 16']
def words(lbl, arr):
    o.append('.global %s\n%s:' % (lbl, lbl))
    for i in range(0, len(arr), 16):
        o.append('  .word ' + ', '.join(str(v) for v in arr[i:i + 16]))
words('finetangent', J('tangent.json'))
sn = J('sine.json')
words('finesine', sn[:2048])       # directly after finetangent (chapter 02 §4)
words('finecosine', sn[2048:])     # finecosine = finesine + 2048 entries
words('tantoangle', [v & 0xffffffff if v >= 0 else v for v in J('arctangent.json')])
o.append('.global rndtable\nrndtable:')
r = J('random.json')
for i in range(0, 256, 16):
    o.append('  .byte ' + ', '.join(str(v) for v in r[i:i + 16]))
o.append('.global gammatable\ngammatable:')
for g in J('gamma.json'):
    for i in range(0, 256, 16):
        o.append('  .byte ' + ', '.join(str(v) for v in g[i:i + 16]))
open(os.path.join(out, 'tables.s'), 'w').write('\n'.join(o) + '\n')

# ---------------------------------------------------------------- texts.s
def asciz(s):
    b = s.encode('latin1', 'replace')
    return '.byte ' + ', '.join(str(c) for c in b + b'\0')
orig_by_patch = {v['patch name']: v['text'] for v in texts.values() if v['patch name']}
noeffect = {'EMPTYSTRING'} | {'HUSTR_CHATMACRO%d' % i for i in range(10)}
replace_by_wording = {}
for pn, new in text_override.items():
    if pn in orig_by_patch and pn not in noeffect:
        replace_by_wording[orig_by_patch[pn]] = new
o = ['.section .rodata']
idx = []
for k, v in texts.items():
    t = v['text']
    if k != 'startup CD-ROM' and t in replace_by_wording and not k.startswith('chat macro'):
        nt = replace_by_wording[t]
        if k in ('ask quicksave', 'ask quickload'):
            marks = re.findall(r'%.', nt)
            if not (marks.count('%s') <= 1 and all(m == '%s' for m in marks)):
                nt = t
        t = nt
    lbl = 'txt_' + ident(k)
    idx.append('%s\t%s\t%r' % (lbl, k, t))
    o.append('.global %s\n%s: %s' % (lbl, lbl, asciz(t)))
# finale backgrounds (chapter 15 §4)
bgs = {'BGFLATE1': 'FLOOR4_8', 'BGFLATE2': 'SFLR6_1', 'BGFLATE3': 'MFLR8_4', 'BGFLATE4': 'MFLR8_3',
       'BGFLAT06': 'SLIME16', 'BGFLAT11': 'RROCK14', 'BGFLAT20': 'RROCK07', 'BGFLAT30': 'RROCK17',
       'BGFLAT15': 'RROCK13', 'BGFLAT31': 'RROCK19', 'BGCASTCALL': 'BOSSBACK'}
for k, d in bgs.items():
    v = text_override.get(k, d)
    lbl = 'txt_' + k
    idx.append('%s\t%s\t%r' % (lbl, k, v))
    o.append('.global %s\n%s: %s' % (lbl, lbl, asciz(v)))
# cheats (chapter 15 §5); 2-digit cheats: original length incl. the 2 parameter keys is not part of the code
cheats = [('Change music', 'idmus', True), ('Chainsaw', 'idchoppers', False), ('God mode', 'iddqd', False),
          ('Ammo & Keys', 'idkfa', False), ('Ammo', 'idfa', False), ('No Clipping 1', 'idspispopd', False),
          ('No Clipping 2', 'idclip', False), ('Invincibility', 'idbeholdv', False), ('Berserk', 'idbeholds', False),
          ('Invisibility', 'idbeholdi', False), ('Radiation Suit', 'idbeholdr', False), ('Auto-map', 'idbeholda', False),
          ('Lite-Amp Goggles', 'idbeholdl', False), ('BEHOLD menu', 'idbehold', False), ('Level Warp', 'idclev', True),
          ('Player Position', 'idmypos', False), ('Map cheat', 'iddt', False)]
for nm, code, digits in cheats:
    new = cheat_override.get(nm.lower())
    usable = 1
    if new is not None:
        new = new.split('\xff')[0][:len(code)]
        if digits and len(new) < len(code):
            usable = 0
        code = new
    lbl = 'cheat_' + ident(code if new is None else nm).lower()
    lbl = 'cheat_' + ident(nm).lower()
    idx.append('%s\t%s\t%r usable=%d' % (lbl, nm, code, usable))
    # layout: .word usable, .word length, then bytes, NUL
    o.append('.balign 4\n.global %s\n%s: .word %d, %d\n  %s' % (lbl, lbl, usable, len(code), asciz(code)))
open(os.path.join(out, 'texts.s'), 'w').write('\n'.join(o) + '\n')
open(os.path.join(out, 'texts_index.txt'), 'w').write('\n'.join(idx) + '\n')

# ---------------------------------------------------------------- anims.s
def name8(n):
    return '.ascii "%s"' % n.upper().ljust(8, '\0').replace('\0', '\\0')
o = ['.section .rodata', '.balign 8', '.global animdefs', 'animdefs:']
for a in anims:
    o.append('  .word %d\n  %s\n  %s\n  .word %d' % (1 if a['kind'] == 'wall texture' else 0,
             name8(a['last']), name8(a['first']), a['tics per picture']))
o.append('  .word -1\n  .space 20')
o.append('.global switchlist\nswitchlist:')
for s in switches:
    o.append('  %s\n  %s\n  .word %d, 0' % (name8(s['off']), name8(s['on']), s['game']))
o.append('  .space 16\n  .word 0, 0')
open(os.path.join(out, 'anims.s'), 'w').write('\n'.join(o) + '\n')

# ---------------------------------------------------------------- wad.s
open(os.path.join(out, 'wad.s'), 'w').write(
    '.section .wad, "a"\n.balign 4096\n.global wad_start\nwad_start:\n.incbin "%s"\n.global wad_end\nwad_end:\n.balign 16\n'
    % os.path.abspath(wadpath))
print('gamemode', gamemode, 'gameversion', gameversion, file=sys.stderr)
