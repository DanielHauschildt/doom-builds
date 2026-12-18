"""Tables, constants and the declaration of the game state (all numbers the network carries)."""
import numpy as np
from net import wad as W
from net import dsl
from net.machine import declare_machine_state

FU = 65536
ANG45, ANG90, ANG180, ANG270 = 0x20000000, 0x40000000, 0x80000000, 0xC0000000

FLAGS = {k: v for k, v in W.json.load(open(W.os.path.join(W.DATA, 'flags.json')))['data'].items()}
FLAGBIT = {k: int(np.log2(v)) for k, v in FLAGS.items() if k != 'color'}

STATES = W.jload('states.json')
THINGS = W.jload('things.json')
WEAPONS = W.jload('weapons.json')
SOUNDS = W.jload('sounds.json')
SOUND_ID = {s['name']: s['sound'] for s in SOUNDS}
SINE = np.array(W.jload('sine.json'), np.int64)
TANGENT = np.array(W.jload('tangent.json'), np.int64)
ATAN = np.array(W.jload('arctangent.json'), np.int64)
RNDTABLE = np.array(W.jload('random.json'), np.int64)
SWITCHES = W.jload('switches.json')
NSTATES = len(STATES)
NTYPES = len(THINGS)

TYPE_BY_LABEL = {t['label']: t['type'] for t in THINGS}
STATE_BY_LABEL = {}
for s in STATES:
    STATE_BY_LABEL.setdefault(s['label'], s['state'])


def T(label):
    return TYPE_BY_LABEL[label]


def S(label):
    return STATE_BY_LABEL[label]


def snd(name):
    return SOUND_ID[name] if name else 0


def tstate(t, key):
    v = t[key]
    return v['state'] if v else 0


def type_table(fn):
    return np.array([fn(t) for t in THINGS], np.int64)


TT_HEALTH = type_table(lambda t: t['health'])
TT_SPEED = type_table(lambda t: t['speed'])
TT_RADIUS = type_table(lambda t: t['radius'])
TT_HEIGHT = type_table(lambda t: t['height'])
TT_MASS = type_table(lambda t: t['mass'])
TT_DAMAGE = type_table(lambda t: t['damage'])
TT_REACT = type_table(lambda t: t['reaction time'])
TT_PAIN = type_table(lambda t: t['pain chance'])
TT_FLAGS = type_table(lambda t: t['flags'])
TT_SPAWN = type_table(lambda t: tstate(t, 'first state'))
TT_SEE = type_table(lambda t: tstate(t, 'see state'))
TT_PAINST = type_table(lambda t: tstate(t, 'pain state'))
TT_MELEE = type_table(lambda t: tstate(t, 'melee state'))
TT_MISSILE = type_table(lambda t: tstate(t, 'missile state'))
TT_DEATH = type_table(lambda t: tstate(t, 'death state'))
TT_XDEATH = type_table(lambda t: tstate(t, 'gib state'))
TT_RAISE = type_table(lambda t: tstate(t, 'raise state'))
TT_SEESND = type_table(lambda t: snd(t['see sound']))
TT_ATKSND = type_table(lambda t: snd(t['attack sound']))
TT_PAINSND = type_table(lambda t: snd(t['pain sound']))
TT_DEATHSND = type_table(lambda t: snd(t['death sound']))
TT_ACTSND = type_table(lambda t: snd(t['active sound']))
TT_DOOMED = type_table(lambda t: t['thing number'] if t['thing number'] is not None else -1)

ST_TICS = ST_NEXT = ST_ACTION = ST_SPRITE = ST_FRAME = None
ACTIONS = sorted(set(s['action'] for s in STATES if s['action']))
ACTION_ID = {a: i + 1 for i, a in enumerate(ACTIONS)}


def load_state_tables(w):
    """Applies the game file's patch (chapter 15) and builds the state tables."""
    global ST_TICS, ST_NEXT, ST_ACTION, ST_SPRITE, ST_FRAME
    W.dehacked_frames(w, STATES)
    ST_TICS = np.array([s['duration'] for s in STATES], np.int64)
    ST_NEXT = np.array([s['next'] for s in STATES], np.int64)
    ST_ACTION = np.array([ACTION_ID.get(s['action'], 0) for s in STATES], np.int64)
    ST_SPRITE = np.array([s['sprite number'] for s in STATES], np.int64)
    ST_FRAME = np.array([s['frame'] + (0x8000 if s['full bright'] else 0) for s in STATES], np.int64)


class Cfg:
    MAXM = 320      # object slots
    MAXMV = 64      # mover slots (doors, floors, ceilings, lifts, lights)
    MAXPL = 1       # player slots compiled
    NSPEC = 16      # touched lines kept
    NBTN = 16       # switch return places
    NSND = 8        # sound events per tic (output only)
    NAPPS = 320     # applications of the step block per tic


I32 = (dsl.I32MIN, dsl.I32MAX)
U32 = (0, (1 << 32) - 1)

MO_FIELDS = {
    'used': (0, 1), 'seq': (0, 1 << 40), 'type': (0, NTYPES - 1), 'x': I32, 'y': I32, 'z': I32, 'angle': U32,
    'momx': I32, 'momy': I32, 'momz': I32, 'state': (0, NSTATES - 1), 'tics': (-1, 1 << 20), 'flags': U32,
    'health': I32, 'radius': I32, 'height': I32, 'floorz': I32, 'ceilingz': I32,
    'target': (-1, 1 << 20), 'tracer': (-1, 1 << 20), 'lastlook': (0, 3), 'movedir': (0, 8),
    'movecount': I32, 'reaction': I32, 'threshold': I32, 'player': (-1, 3), 'sector': (0, 1 << 16),
    'cell': (-1, 1 << 20), 'link': (0, 1 << 40), 'bx': (-(1 << 10), 1 << 10), 'by': (-(1 << 10), 1 << 10),
    'spx': (-32768, 32767), 'spy': (-32768, 32767), 'spangle': (-32768, 32767), 'sptype': (-32768, 32767),
    'spopt': (-32768, 32767), 'stag': (-32768, 32767),
}
MV_FIELDS = {
    'used': (0, 1), 'seq': (0, 1 << 40), 'kind': (0, 15), 'type': (0, 31), 'sector': (0, 1 << 16), 'dir': (-1, 3),
    'speed': I32, 'top': I32, 'bot': I32, 'wait': I32, 'count': I32, 'crush': (0, 15), 'tag': (-32768, 32767),
    'newspecial': I32, 'tex': I32, 'olddir': (-1, 3), 'maxl': I32, 'minl': I32, 'maxt': I32, 'mint': I32,
    'listed': (0, 1),
}
MV_DOOR, MV_FLOOR, MV_CEIL, MV_PLAT, MV_FLASH, MV_STROBE, MV_FIRE, MV_GLOW = range(1, 9)

PL_FIELDS = {
    'ingame': (0, 1), 'mo': (-1, 1 << 20), 'state': (0, 2), 'health': I32, 'armor': I32, 'armortype': (0, 2),
    'backpack': (0, 1), 'ready': (0, 9), 'pending': (0, 10), 'attackdown': (0, 1), 'usedown': (0, 1),
    'cheats': I32, 'refire': I32, 'kills': I32, 'items': I32, 'secrets': I32, 'damagecount': I32,
    'bonuscount': I32, 'attacker': (-1, 1 << 20), 'extralight': I32, 'fixedcolormap': I32,
    'viewz': I32, 'viewheight': I32, 'deltaviewheight': I32, 'bob': I32,
    'ps0_state': (0, NSTATES - 1), 'ps0_tics': (-1, 1 << 20), 'ps0_sx': I32, 'ps0_sy': I32,
    'ps1_state': (0, NSTATES - 1), 'ps1_tics': (-1, 1 << 20), 'ps1_sx': I32, 'ps1_sy': I32,
    'didsecret': (0, 1), 'message': (0, 1 << 16),
    'cmd_fwd': (-128, 127), 'cmd_side': (-128, 127), 'cmd_turn': (-32768, 32767), 'cmd_btn': (0, 255),
}
for i in range(6):
    PL_FIELDS['power%d' % i] = I32
    PL_FIELDS['card%d' % i] = (0, 1)
for i in range(9):
    PL_FIELDS['own%d' % i] = (0, 1)
for i in range(4):
    PL_FIELDS['ammo%d' % i] = I32
    PL_FIELDS['maxammo%d' % i] = I32


SERVICE_ARGS = {'spawn': ['type', 'x', 'y', 'z', 'zmode'], 'cplines': ['thing', 'x', 'y', 'nolines'],
                'trace': ['x1', 'y1', 'x2', 'y2', 'mode', 'who', 'shootz', 'range', 'slope'],
                'sight': ['t1', 't2']}


def declare_state(st, m):
    cfg = Cfg
    declare_machine_state(st)
    for f, (lo, hi) in MO_FIELDS.items():
        st.add('mo_' + f, cfg.MAXM, lo, hi)
    for f, (lo, hi) in MV_FIELDS.items():
        st.add('mv_' + f, cfg.MAXMV, lo, hi)
    for p in range(cfg.MAXPL):
        for f, (lo, hi) in PL_FIELDS.items():
            st.add('p%d_%s' % (p, f), 1, lo, hi)
    ns = m.nsec
    for f in ('floor', 'ceil'):
        st.add('sec_' + f, ns, *I32)
    st.add('sec_light', ns, -32768, 32767)
    st.add('sec_special', ns, -32768, 32767)
    st.add('sec_floorpic', ns, -(1 << 16), 1 << 16)
    st.add('sec_ceilpic', ns, -(1 << 16), 1 << 16)
    st.add('sec_mover', ns, -1, Cfg.MAXMV)
    st.add('sec_sndtarget', ns, -1, 1 << 20)
    st.add('sec_sndtrav', ns, 0, 2)
    st.add('sec_noise', ns, 0, 3)
    st.add('ln_special', m.nlines, -32768, 32767)
    st.add('sd_top', len(m.sides), 0, 1 << 16)
    st.add('sd_mid', len(m.sides), 0, 1 << 16)
    st.add('sd_bot', len(m.sides), 0, 1 << 16)
    st.add('sd_bh', len(m.sides), -(1 << 31), 1 << 31)
    st.add('sd_xoff', len(m.sides), *I32)
    for name, lo, hi in [
        ('rnd', 0, 255), ('leveltime', 0, 1 << 31), ('gametic', 0, 1 << 31), ('seqctr', 0, 1 << 40),
        ('linkctr', 0, 1 << 40), ('allocptr', 0, 1 << 20), ('cursor', -1, 1 << 40),
        ('tm_thing', -1, 1 << 20), ('tm_floorz', *I32), ('tm_ceilingz', *I32), ('tm_dropoffz', *I32),
        ('tm_ceilline', -1, 1 << 20), ('numspechit', -1, 1 << 10), ('floatok', 0, 1),
        ('open_top', *I32), ('open_bottom', *I32), ('attackrange', *I32), ('linetarget', -1, 1 << 20),
        ('onground', 0, 1), ('totalkills', 0, 1 << 20), ('totalitems', 0, 1 << 20),
        ('totalsecret', 0, 1 << 20), ('exitlevel', 0, 2), ('levelstart', 0, 1), ('nonetgame', 0, 1),
        ('skill', 0, 4), ('gamemap', 0, 99), ('respawnmon', 0, 1), ('fastmon', 0, 1), ('nomonsters', 0, 1),
        ('spawned', -1, 1 << 20), ('tm_sector', 0, 1 << 16), ('cp_blocked', 0, 1), ('nsnd', 0, 1 << 10), ('stat_nontrivial', 0, 1 << 20),
        ('stat_maxapps', 0, 1 << 20),
        ('insetup', 0, 1),
    ]:
        st.add(name, 1, lo, hi)
    st.add('spechit', cfg.NSPEC, -1, 1 << 20)
    for name, lo, hi in [('pending_drop', 0, 1), ('bulletslope', *I32), ('sight_result', 0, 1),
                         ('tr_found', 0, 1), ('tr_kind', 0, 3), ('tr_id', -1, 1 << 20), ('tr_frac', *I32),
                         ('tr_side', 0, 1), ('tr_aimslope', *I32), ('tr_x', *I32), ('tr_y', *I32),
                         ('tr_dx', *I32), ('tr_dy', *I32)]:
        st.add(name, 1, lo, hi)
    for svc, args in SERVICE_ARGS.items():
        st.add('req_' + svc, 1, 0, 1)
        for a in args:
            st.add('a_%s_%s' % (svc, a), 1, *I32)
    for f in ('line', 'where', 'tex', 'timer'):
        st.add('btn_' + f, cfg.NBTN, -1, 1 << 20)
    st.add('snd_id', cfg.NSND, 0, 255)
    st.add('snd_src', cfg.NSND, -2, 1 << 20)  # object slot, -1 none (full volume), -2 sector point
    st.add('snd_x', cfg.NSND, *I32)
    st.add('snd_y', cfg.NSND, *I32)
