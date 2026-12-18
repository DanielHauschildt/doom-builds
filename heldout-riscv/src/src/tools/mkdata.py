#!/usr/bin/env python3
# Data conversion only: turns ../data/*.json and the game file's DEHACKED lump
# into assembler data (tables.s) and symbolic constants (gen.inc).
# No game logic lives here.
import json, re, struct, sys, os

datadir, wadpath, outdir = sys.argv[1], sys.argv[2], sys.argv[3]

def load(name):
    return json.load(open(os.path.join(datadir, name)))['data']

def sym(s):
    return re.sub(r'[^A-Za-z0-9]+', '_', s).strip('_').upper()

states = load('states.json')
things = load('things.json')
weapons = load('weapons.json')
sprites = load('sprites.json')
sounds = load('sounds.json')
music = load('music.json')
flags = load('flags.json')
sine = load('sine.json')
tangent = load('tangent.json')
atan = load('arctangent.json')
rnd = load('random.json')
gamma = load('gamma.json')
switches = load('switches.json')
anims = load('animations.json')
texts = load('texts.json')

ACTIONS = {
 'light off':'A_Light0','weapon ready':'A_WeaponReady','lower weapon':'A_Lower','raise weapon':'A_Raise',
 'punch':'A_Punch','refire':'A_ReFire','fire pistol':'A_FirePistol','light 1':'A_Light1',
 'fire shotgun':'A_FireShotgun','light 2':'A_Light2','fire super shotgun':'A_FireShotgun2',
 'check reload':'A_CheckReload','open super shotgun':'A_OpenShotgun2','load super shotgun':'A_LoadShotgun2',
 'close super shotgun':'A_CloseShotgun2','fire chaingun':'A_FireCGun','gun flash':'A_GunFlash',
 'fire rocket':'A_FireMissile','saw':'A_Saw','fire plasma':'A_FirePlasma','BFG charge sound':'A_BFGsound',
 'fire BFG':'A_FireBFG','BFG rays':'A_BFGSpray','explode':'A_Explode','pain sound':'A_Pain',
 'player death cry':'A_PlayerScream','become passable':'A_Fall','gib sound':'A_XScream',
 'look for a target':'A_Look','chase':'A_Chase','face target':'A_FaceTarget','zombieman shot':'A_PosAttack',
 'death cry':'A_Scream','shotgun guy shot':'A_SPosAttack','arch-vile chase':'A_VileChase',
 'arch-vile start':'A_VileStart','arch-vile mark':'A_VileTarget','arch-vile blast':'A_VileAttack',
 'fire starts':'A_StartFire','fire follows':'A_Fire','fire follows with crackle':'A_FireCrackle',
 'homing':'A_Tracer','revenant swing':'A_SkelWhoosh','revenant punch':'A_SkelFist',
 'revenant launch':'A_SkelMissile','mancubus ready':'A_FatRaise','mancubus volley 1':'A_FatAttack1',
 'mancubus volley 2':'A_FatAttack2','mancubus volley 3':'A_FatAttack3','last boss':'A_BossDeath',
 'chaingunner shot':'A_CPosAttack','chaingunner keeps firing':'A_CPosRefire','imp attack':'A_TroopAttack',
 'demon bite':'A_SargAttack','cacodemon attack':'A_HeadAttack','baron attack':'A_BruisAttack',
 'lost soul charge':'A_SkullAttack','chase with metal step':'A_Metal','mastermind keeps firing':'A_SpidRefire',
 'chase with arachnotron step':'A_BabyMetal','arachnotron shot':'A_BspiAttack','chase with hoof step':'A_Hoof',
 'cyberdemon rocket':'A_CyberAttack','pain elemental attack':'A_PainAttack','pain elemental death':'A_PainDie',
 'last Keen':'A_KeenDie','Icon pain':'A_BrainPain','Icon death explosions':'A_BrainScream',
 'Icon ends level':'A_BrainDie','Icon wakes':'A_BrainAwake','spit cube':'A_BrainSpit',
 'cube flies with sound':'A_SpawnSound','cube flies':'A_SpawnFly','Icon explosion again':'A_BrainExplode',
}

MTNAMES = ['PLAYER','POSSESSED','SHOTGUY','VILE','FIRE','UNDEAD','TRACER','SMOKE','FATSO','FATSHOT',
 'CHAINGUY','TROOP','SERGEANT','SHADOWS','HEAD','BRUISER','BRUISERSHOT','KNIGHT','SKULL','SPIDER',
 'BABY','CYBORG','PAIN','WOLFSS','KEEN','BOSSBRAIN','BOSSSPIT','BOSSTARGET','SPAWNSHOT','SPAWNFIRE',
 'BARREL','TROOPSHOT','HEADSHOT','ROCKET','PLASMA','BFG','ARACHPLAZ','PUFF','BLOOD','TFOG','IFOG',
 'TELEPORTMAN','EXTRABFG']

sndidx = {s['name']: s['sound'] for s in sounds}
def snd(n):
    return 0 if n is None else sndidx[n]
def st(x):
    return 0 if x is None else x['state']

# ---------------------------------------------------------------- DEHACKED
texts_by_patch = {}
for k, v in texts.items():
    if v.get('patch name'):
        texts_by_patch[v['patch name']] = k
text_value = {k: v['text'] for k, v in texts.items()}
CHEATS = {'change music':'idmus','chainsaw':'idchoppers','god mode':'iddqd','ammo & keys':'idkfa',
 'ammo':'idfa','no clipping 1':'idspispopd','no clipping 2':'idclip','invincibility':'idbeholdv',
 'berserk':'idbeholds','invisibility':'idbeholdi','radiation suit':'idbeholdr','auto-map':'idbeholda',
 'lite-amp goggles':'idbeholdl','behold menu':'idbehold','level warp':'idclev','player position':'idmypos',
 'map cheat':'iddt'}
cheat_codes = dict(CHEATS)
bgnames = {}

def read_wad(path):
    d = open(path, 'rb').read()
    n, off = struct.unpack('<ii', d[4:12])
    lumps = []
    for i in range(n):
        o, l, nm = struct.unpack('<ii8s', d[off+16*i:off+16*i+16])
        lumps.append((nm.split(b'\0')[0].decode('latin1').upper(), o, l))
    return d, lumps

wad, lumps = read_wad(wadpath)
names = [l[0] for l in lumps]
deh = None
if 'FREEDOOM' in names and 'DEHACKED' in names:
    i = len(names) - 1 - names[::-1].index('DEHACKED')
    deh = wad[lumps[i][1]:lumps[i][1]+lumps[i][2]].decode('latin1')

def apply_deh(txt):
    raw = txt.replace('\0', '').split('\n')
    raw = [l[:-1] if l.endswith('\r') else l for l in raw]
    first = raw[0]
    if first not in ('Patch File for DeHackEd v3.0', 'Patch File for DeHackEd v2.3'):
        return
    ext = False
    i = 1
    block = None  # ('frame', n) / ('strings',) / ('cheat',) / ('skip',)
    def esc_join(lines, i):
        # backslash processing for text blocks
        out = ''
        while True:
            l = lines[i]
            if l.endswith('\\') and not l.endswith('\\\\') and i + 1 < len(lines):
                out += l[:-1]
                i += 1
                lines[i] = lines[i].lstrip()
                continue
            out += l
            return out, i
    while i < len(raw):
        line = raw[i]
        if block and block[0] == 'strings':
            line, i = esc_join(raw, i)
        s = line.lstrip()
        i += 1
        if s.startswith('#'):
            if '*allow-extended-strings*' in s:
                ext = True
            continue
        if s.strip() == '':
            block = None
            continue
        if block is None:
            w = s.split()[0] if s.split() else ''
            wl = w.lower()
            if w == 'Frame' or wl == 'frame':
                parts = s.split()
                n = None
                if w == 'Frame' and len(parts) > 1 and re.fullmatch(r'\d+', parts[1]):
                    n = int(parts[1])
                    if n > 966: n = None
                block = ('frame', n)
            elif s.startswith('[STRINGS]') and ext:
                block = ('strings',)
            elif wl == 'cheat':
                block = ('cheat',)
            elif wl in ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer'):
                block = ('skip',)
            continue
        if '=' not in s:
            continue
        name, val = s.split('=', 1)
        name = name.strip(); val = val.strip()
        if block[0] == 'frame' and block[1] is not None:
            n = block[1]
            m = re.match(r'[+-]?\d+', val)
            v = int(m.group(0)) if m else 0
            nl = name.lower()
            if n == 966:
                w = weapons[0]
                if nl == 'duration': w['ammo number'] = v
                elif nl == 'codep frame': w['raise state'] = {'state': v}
                elif nl == 'next frame': w['lower state'] = {'state': v}
                elif nl == 'unknown 1': w['ready state'] = {'state': v}
                elif nl == 'unknown 2': w['fire state'] = {'state': v}
                else: return
                continue
            S = states[n]
            if nl == 'sprite number': S['sprite number'] = v
            elif nl == 'sprite subnumber':
                S['frame'] = v & 0x7fff; S['full bright'] = bool(v & 0x8000)
                S['rawframe'] = v
            elif nl == 'duration': S['duration'] = v
            elif nl == 'next frame': S['next'] = v
            elif nl == 'unknown 1': S['x offset'] = v
            elif nl == 'unknown 2': S['y offset'] = v
        elif block[0] == 'strings':
            v = ''
            j = 0
            while j < len(val):
                c = val[j]
                if c == '\\' and j + 1 < len(val):
                    v += '\n' if val[j+1] == 'n' else val[j+1]
                    j += 2
                    continue
                v += c; j += 1
            if name in ('EMPTYSTRING',) or name.startswith('HUSTR_CHATMACRO'):
                continue
            if name in ('BGFLATE1','BGFLATE2','BGFLATE3','BGFLATE4','BGFLAT06','BGFLAT11','BGFLAT20',
                        'BGFLAT30','BGFLAT15','BGFLAT31','BGCASTCALL'):
                bgnames[name] = v
                continue
            if name in texts_by_patch:
                key = texts_by_patch[name]
                if key == 'startup CD-ROM':
                    continue
                orig = texts[key]['text']
                if key in ('ask quicksave', 'ask quickload'):
                    if v.count('%s') > 1 or re.search(r'%[^s]', v):
                        continue
                for k2, t2 in texts.items():
                    if t2['text'] == orig:
                        text_value[k2] = v
        elif block[0] == 'cheat':
            nl = name.lower()
            if nl in CHEATS:
                orig = CHEATS[nl]
                code = val.split('\xff')[0][:len(orig)]
                cheat_codes[nl] = code

if deh:
    apply_deh(deh)

# ---------------------------------------------------------------- output
inc = []
out = []
E = inc.append
O = out.append
E('# generated by tools/mkdata.py - do not edit')
E('.equ NUMSTATES, %d' % len(states))
E('.equ NUMMOBJTYPES, %d' % len(things))
E('.equ NUMSPRITES, %d' % len(sprites))
E('.equ NUMSFX, %d' % len(sounds))
E('.equ NUMMUSIC, %d' % len(music))
E('.equ NUMTEXTS, %d' % len(texts))
for k, v in flags.items():
    E('.equ MF_%s, %d' % (sym(k), v))
for i, t in enumerate(things):
    if i < len(MTNAMES):
        E('.equ MT_%s, %d' % (MTNAMES[i], i))
    else:
        E('.equ MT_MISC%d, %d' % (i - len(MTNAMES), i))
    E('.equ MTL_%s, %d   # %s' % (sym(t['label']), i, t['label']))
for s in states:
    E('.equ S_%s, %d' % (sym(s['label']), s['state']))
for i, n in enumerate(sprites):
    E('.equ SPR_%s, %d' % (n, i))
for s in sounds:
    E('.equ SFX_%s, %d' % (sym(s['name']), s['sound']))
for m in music:
    E('.equ MUS_%s, %d' % (sym(m['name']), m['music']))
tkeys = list(texts.keys())
for i, k in enumerate(tkeys):
    E('.equ TXT_%s, %d' % (sym(k), i))
E('.equ SIZEOF_STATE, 40')
E('.equ SIZEOF_MOBJINFO, 96')
E('.equ SIZEOF_WEAPONINFO, 24')
E('.equ SIZEOF_SFXINFO, 32')

def asciz(s):
    b = s.encode('latin1')
    return '.byte ' + ','.join(str(c) for c in b + b'\0')

O('# generated by tools/mkdata.py - do not edit')
O('.section .data')
O('.balign 8')
O('.globl states')
O('states:')
actions_used = set()
for s in states:
    fr = s.get('rawframe', s['frame'] | (0x8000 if s['full bright'] else 0))
    act = ACTIONS[s['action']] if s['action'] else None
    if act: actions_used.add(act)
    O('  .word %d, %d, %d, %d' % (s['sprite number'], fr, s['duration'], s['state']))
    O('  .dword %s' % (act if act else '0'))
    O('  .word %d, %d, %d, 0' % (s['next'], s['x offset'], s['y offset']))
O('.balign 8')
O('.globl mobjinfo')
O('mobjinfo:')
for t in things:
    vals = [t['thing number'] if t['thing number'] is not None else -1, st(t['first state']), t['health'],
            st(t['see state']), snd(t['see sound']), t['reaction time'], snd(t['attack sound']),
            st(t['pain state']), t['pain chance'], snd(t['pain sound']), st(t['melee state']),
            st(t['missile state']), st(t['death state']), st(t['gib state']), snd(t['death sound']),
            t['speed'], t['radius'], t['height'], t['mass'], t['damage'], snd(t['active sound']),
            t['flags'], st(t['raise state']), 0]
    O('  .word ' + ', '.join(str(v) for v in vals))
O('.globl weaponinfo')
O('weaponinfo:')
for w in weapons:
    O('  .word %d, %d, %d, %d, %d, %d' % (w['ammo number'], w['raise state']['state'], w['lower state']['state'],
      w['ready state']['state'], w['fire state']['state'], w['flash state']['state']))
O('.balign 8')
O('.globl sfxinfo')
O('sfxinfo:')
for s in sounds:
    link = sndidx[s['plays instead']] if s['plays instead'] else -1
    O('  .dword sfxname_%d' % s['sound'])
    O('  .word %d, %d, %d, %d' % (s['priority'], link, s['pitch'], s['volume change']))
    O('  .dword 0')
O('.section .rodata')
for s in sounds:
    O('sfxname_%d: %s' % (s['sound'], asciz(s['name'])))
O('.balign 8')
O('.globl musicnames')
O('musicnames:   # 8 bytes each, lowercase name, zero padded')
for m in music:
    n = m['name'].encode('latin1')[:8]
    O('  .byte ' + ','.join(str(c) for c in n + b'\0' * (8 - len(n))))
O('.globl sprnames')
O('sprnames:   # 4 bytes each')
for n in sprites:
    O('  .ascii "%s"' % n)
O('.balign 4')
O('.globl finetangent')
O('finetangent:')
for i in range(0, len(tangent), 16):
    O('  .word ' + ','.join(str(v) for v in tangent[i:i+16]))
O('.globl finesine')
O('finesine:')
for i in range(0, len(sine), 16):
    O('  .word ' + ','.join(str(v) for v in sine[i:i+16]))
O('.globl finecosine')
O('.equ finecosine, finesine + 2048*4')
O('.globl tantoangle')
O('tantoangle:')
for i in range(0, len(atan), 16):
    O('  .word ' + ','.join(str(v & 0xffffffff) for v in atan[i:i+16]))
O('.globl rndtable')
O('rndtable:')
for i in range(0, 256, 32):
    O('  .byte ' + ','.join(str(v) for v in rnd[i:i+32]))
O('.globl gammatable')
O('gammatable:')
for g in gamma:
    for i in range(0, 256, 32):
        O('  .byte ' + ','.join(str(v) for v in g[i:i+32]))
O('.balign 4')
O('.globl switchlist')
O('switchlist:   # 20 bytes each: off name[9], on name[9], game (half); ends with game 0')
for s in switches:
    a = s['off'].encode()[:8]; b = s['on'].encode()[:8]
    O('  .byte ' + ','.join(str(c) for c in a + b'\0' * (9 - len(a)) + b + b'\0' * (9 - len(b))))
    O('  .half %d' % s['game'])
O('  .fill 18,1,0')
O('  .half 0')
O('.balign 4')
O('.globl animdefs')
O('animdefs:   # 24 bytes each: istexture (word), last name[9], first name[9], pad 2; ends with istexture -1')
for a in anims:
    ist = 1 if a['kind'] != 'flat' else 0
    f = a['first'].encode()[:8]; l = a['last'].encode()[:8]
    O('  .word %d' % ist)
    O('  .byte ' + ','.join(str(c) for c in l + b'\0' * (9 - len(l)) + f + b'\0' * (9 - len(f))) + ',0,0')
O('  .word -1')
O('  .fill 20,1,0')
O('.balign 8')
O('.globl textptrs')
O('textptrs:')
for i, k in enumerate(tkeys):
    O('  .dword txt_%d' % i)
for i, k in enumerate(tkeys):
    O('txt_%d: %s   # %s' % (i, asciz(text_value[k]), k))
O('.balign 8')
O('.globl cheatcodes')
O('cheatcodes:   # 17 entries x 16 bytes, zero padded, order: ' + ', '.join(CHEATS.keys()))
for k in CHEATS:
    c = cheat_codes[k].encode('latin1')[:15]
    O('  .byte ' + ','.join(str(x) for x in c + b'\0' * (16 - len(c))))
for i, k in enumerate(CHEATS):
    E('.equ CHEAT_%s, %d' % (sym(k), i))
O('.globl bgflatnames')
O('bgflatnames:  # 11 x 9 bytes: BGFLATE1..4, BGFLAT06,11,20,30,15,31, BGCASTCALL; empty = not patched')
for k in ('BGFLATE1','BGFLATE2','BGFLATE3','BGFLATE4','BGFLAT06','BGFLAT11','BGFLAT20','BGFLAT30',
          'BGFLAT15','BGFLAT31','BGCASTCALL'):
    v = bgnames.get(k, '').encode('latin1')[:8]
    O('  .byte ' + ','.join(str(x) for x in v + b'\0' * (9 - len(v))))
base = os.path.basename(wadpath).lower()
O('.globl wad_filename')
O('wad_filename: ' + asciz(base))
O('.balign 16')
O('.globl wad_start')
O('.globl wad_end')
O('wad_start:')
O('  .incbin "%s"' % os.path.abspath(wadpath))
O('wad_end:')
O('.balign 8')

open(os.path.join(outdir, 'gen.inc'), 'w').write('\n'.join(inc) + '\n')
open(os.path.join(outdir, 'tables.s'), 'w').write('\n'.join(out) + '\n')
open(os.path.join(outdir, 'actions.txt'), 'w').write('\n'.join(sorted(actions_used)) + '\n')
