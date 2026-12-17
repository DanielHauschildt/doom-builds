# What goes into which pipeline, the layout of the state array, and tables copied from the spec's text.
def line_table(rows):
    t = [0] * 142
    for code, specials in rows:
        for s in specials: t[s] = code
    return t
DOOR, FLOOR, CEIL, LIFT, STAIR, DONUT, LIGHT, LBRIGHT, LDARK, STROBE, EXIT, TELE, STOPC, STOPL = [256 * i for i in range(1, 15)]
ONCE, AGAIN = 0x20000, 0x10000
KEY = lambda n: n << 20
ROWS = [  # effect, cross once, cross again, use once, use again (chapter 08 section 2)
 (DOOR + 0, 4, 90, 29, 63), (DOOR + 1, 16, 76, 0, 0), (DOOR + 2, 3, 75, 50, 42), (DOOR + 3, 2, 86, 103, 61),
 (DOOR + 5, 108, 105, 111, 114), (DOOR + 6, 109, 106, 112, 115), (DOOR + 7, 110, 107, 113, 116),
 (DOOR + 6 + KEY(1), 0, 0, 133, 99), (DOOR + 6 + KEY(3), 0, 0, 135, 134), (DOOR + 6 + KEY(2), 0, 0, 137, 136),
 (FLOOR + 0, 19, 83, 102, 45), (FLOOR + 1, 38, 82, 23, 60), (FLOOR + 2, 36, 98, 71, 70), (FLOOR + 3, 5, 91, 101, 64),
 (FLOOR + 9, 56, 94, 55, 65), (FLOOR + 4, 119, 128, 18, 69), (FLOOR + 10, 130, 129, 131, 132), (FLOOR + 7, 58, 92, 0, 0),
 (FLOOR + 8, 59, 93, 0, 0), (FLOOR + 12, 0, 0, 140, 0), (FLOOR + 5, 30, 96, 0, 0), (FLOOR + 6, 37, 84, 0, 0),
 (STAIR + 0, 8, 0, 7, 0), (STAIR + 1, 100, 0, 127, 0), (DONUT, 0, 0, 9, 0),
 (CEIL + 0, 0, 0, 41, 43), (CEIL + 1, 40, 0, 0, 0), (CEIL + 2, 44, 72, 0, 0), (CEIL + 3, 25, 73, 49, 0), (CEIL + 4, 6, 77, 0, 0),
 (CEIL + 5, 141, 0, 0, 0), (STOPC, 57, 74, 0, 0),
 (LIFT + 1, 10, 88, 21, 62), (LIFT + 4, 121, 120, 122, 123), (LIFT + 0, 53, 87, 0, 0), (LIFT + 3, 22, 95, 20, 68),
 (LIFT + 2, 0, 0, 15, 66), (LIFT + 6, 0, 0, 14, 67), (STOPL, 54, 89, 0, 0),
 (LBRIGHT, 12, 80, 0, 0), (LIGHT + 1, 13, 81, 0, 138), (LIGHT + 0, 35, 79, 0, 139), (LDARK, 104, 0, 0, 0), (STROBE, 17, 0, 0, 0),
 (TELE, 39, 97, 0, 0), (TELE, 125, 126, 0, 0), (EXIT + 0, 0, 52, 11, 0), (EXIT + 1, 0, 124, 51, 0)]
cross, use = [0] * 142, [0] * 142
for e, a, b, c, d in ROWS:
    if a: cross[a] = e + ONCE
    if b: cross[b] = e
    if c: use[c] = e
    if d: use[d] = e + AGAIN
SID = {s['name']: s['sound'] for s in J('sounds')}
MTY = {t['label']: t['type'] for t in J('things')}
MENUS = [ # names of the items, letters (chapter 10 section 4.1)
 (['NGAME', 'OPTION', 'LOADG', 'SAVEG', 'RDTHIS', 'QUITG'], 'nolsrq'), (['EPI1', 'EPI2', 'EPI3', 'EPI4'], 'ktit'), (['JKILL', 'ROUGH', 'HURT', 'ULTRA', 'NMARE'], 'ihhun'),
 (['ENDGAM', 'MESSG', 'DETAIL', 'SCRNSZ', '', 'MSENS', '', 'SVOL'], 'emgs\0m\0s'), (['SFXVOL', '', 'MUSVOL', ''], 's\0m\0'), ([''] * 6, '123456'), ([''] * 6, '123456'), ([''], '\1'), ([''], '\1')]
ARROW = [(-1048576, 0, 1198372, 0), (1198372, 0, 599186, 299593), (1198372, 0, 599186, -299593), (-1048576, 0, -1348168, 299593), (-1048576, 0, -1348168, -299593), (-748983, 0, -1048576, 299593), (-748983, 0, -1048576, -299593)]
ARROW2 = [(-1048576, 0, 1198372, 0), (1198372, 0, 599186, 199728), (1198372, 0, 599186, -199728), (-1048576, 0, -1348168, 199728), (-1048576, 0, -1348168, -199728), (-748983, 0, -1048576, 199728), (-748983, 0, -1048576, -199728), (-599186, 0, -599186, -199728),
 (-599186, -199728, -399458, -199728), (-399458, -199728, -399458, 299593), (-199728, 0, -199728, -199728), (-199728, -199728, 0, -199728), (0, -199728, 0, 299593), (199728, 299593, 199728, -171196), (199728, -171196, 237177, -208645), (237177, -208645, 319565, -171196)]
CASTS = [(154, 'dshtgn'), (185, 'pistol'), (218, 'shotgn'), (256, 'vilatk'), (336, 'skeswg'), (338, 'skepch'), (340, 'skeatk'), (377, 'firsht'), (380, 'firsht'), (383, 'firsht'), (417, 'shotgn'), (418, 'shotgn'), (419, 'shotgn'), (454, 'claw'), (486, 'sgtatk'),
 (505, 'firsht'), (538, 'firsht'), (567, 'firsht'), (590, 'sklatk'), (616, 'shotgn'), (617, 'shotgn'), (648, 'plasma'), (685, 'rlaunc'), (687, 'rlaunc'), (689, 'rlaunc'), (710, 'sklatk')]
CASTT = ['zombieman', 'shotgun guy', 'chaingunner', 'imp', 'demon', 'lost soul', 'cacodemon', 'hell knight', 'baron', 'arachnotron', 'pain elemental', 'revenant', 'mancubus', 'arch-vile', 'spider mastermind', 'cyberdemon', 'player']
flat = lambda l: [v for r in l for v in r]
TABLES = {
 'MENUX': [97, 48, 48, 60, 80, 80, 80, 0, 0], 'MENUY': [64, 63, 63, 37, 64, 54, 54, 0, 0], 'MENUN': [6, 4, 5, 8, 4, 6, 6, 1, 1], 'MENUP': [-1, 0, 1, 0, 3, 0, 0, 0, 7],
 'MLETTER': flat([[ord(c) for c in l.ljust(8, '\0')] for _, l in MENUS]), 'WPORDER': [0, 7, 1, 2, 8, 3, 4, 5, 6],
 'SAVEKIND': [4, 2, 3, 5, 6, 7, 8], 'VERTEXT': list(__import__('struct').unpack('<4i', b'version 109'.ljust(16, b'\0'))),
 'QUITS1': [SID[n] for n in 'pldeth dmpain popain slop telept posit1 posit3 sgtatk'.split()], 'QUITS2': [SID[n] for n in 'vilact getpow boscub slop skeswg kntdth bspact sgtatk'.split()],
 'ARROW': flat(ARROW), 'ARROW2': flat(ARROW2), 'AMOBJ': [-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, -524288, 734000, -524288, -734000], 'AMPCOL': [112, 96, 64, 176],
 'CASTS': flat([(a, SID[b]) for a, b in CASTS]), 'CASTT': [MTY[n] for n in CASTT], 'WIANN': [10, 9, 6],
 'WIAPOS': flat([(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)] + [(128, 136)] * 7 + [(192, 144), (128, 136)] + [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)]),
 'WIPOS': flat([(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24), (254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158),
   (156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)]),
 'CROSS': cross, 'USE': use,
 'LOAD': [10, 4, 20, 1], 'TURBON': sum([list((n + ': ').encode().ljust(8, b'\0')) for n in ('Green', 'Indigo', 'Brown', 'Red')], []),
 'FUZZ': [int(c == '+') for c in '+-+-++-++-' '+++-+++---' '-+--++++-+' '-++--++---' '-++++-++-+'],
 'FOGX': [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160],
 'FOGY': [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720],
 'MVSEC': [0, 0, 1, 2, 1, 0, 0, 0, 0, 0], 'MVLEN': [0, 0, 7, 8, 9, 11, 6, 6, 4, 4],
 'PAR': [30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135,
         30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
         240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30, 0],
}
CHEATS = [('Change music', 'idmus'), ('Chainsaw', 'idchoppers'), ('God mode', 'iddqd'), ('Ammo & Keys', 'idkfa'), ('Ammo', 'idfa'),
 ('No Clipping 1', 'idspispopd'), ('No Clipping 2', 'idclip'), ('Invincibility', 'idbeholdv'), ('Berserk', 'idbeholds'),
 ('Invisibility', 'idbeholdi'), ('Radiation Suit', 'idbeholdr'), ('Auto-map', 'idbeholda'), ('Lite-Amp Goggles', 'idbeholdl'),
 ('BEHOLD menu', 'idbehold'), ('Level Warp', 'idclev'), ('Player Position', 'idmypos'), ('Map cheat', 'iddt'), ('-', '')]
BACKS = [('BGFLATE1', 'FLOOR4_8'), ('BGFLATE2', 'SFLR6_1'), ('BGFLATE3', 'MFLR8_4'), ('BGFLATE4', 'MFLR8_3'), ('BGFLAT06', 'SLIME16'),
 ('BGFLAT11', 'RROCK14'), ('BGFLAT20', 'RROCK07'), ('BGFLAT30', 'RROCK17'), ('BGFLAT15', 'RROCK13'), ('BGFLAT31', 'RROCK19'), ('BGCASTCALL', 'BOSSBACK')]
PAIN = lambda p: ['STFST%d%d' % (p, i) for i in range(3)] + ['STFTR%d0' % p, 'STFTL%d0' % p, 'STFOUCH%d' % p, 'STFEVL%d' % p, 'STFKILL%d' % p]
FAMILIES = [('STCFN', ['STCFN%03d' % i for i in range(33, 96)]), ('STTNUM', ['STTNUM%d' % i for i in range(10)]), ('STYSNUM', ['STYSNUM%d' % i for i in range(10)]),
 ('STGNUM', ['STGNUM%d' % i for i in range(10)]), ('STKEYS', ['STKEYS%d' % i for i in range(6)]), ('FACE', sum([PAIN(p) for p in range(5)], []) + ['STFGOD0', 'STFDEAD0']),
 ('STFB', ['STFB%d' % i for i in range(4)]), ('STPB', ['STPB%d' % i for i in range(4)]), ('WINUM', ['WINUM%d' % i for i in range(10)]), ('WIMAP0', ['WIMAP%d' % i for i in range(3)]), ('END', ['END%d' % i for i in range(7)]),
 ('MI', flat([[('M_' + n if n else '') for n in (l + [''] * 8)[:8]] for l, _ in MENUS])), ('AMMNUM', ['AMMNUM%d' % i for i in range(10)])]
HOST_SCALARS = '''G_GO G_FREE G_TICLIMIT G_DRAWON G_HASHON G_DUMPTIC G_BEGIN G_NEWSKILL G_NEWEP G_NEWMAP G_DEMOADR G_DEMOLEN G_DEMON0 G_DEMON1
 G_OPTRESPAWN G_OPTFAST G_OPTNOMON G_OPTSOLONET G_OPTTIMER G_DEATHMATCH G_NODEH G_NOCHEATDEH G_VERSION G_GAMEKIND G_BUDGET G_PC G_SP G_OUTN G_ERR G_ERRARG
 G_FDTIC G_FDUMP G_VIDEO G_AUDIO G_FRN G_AUN G_SETBLOCKS G_SETDETAIL G_VSIZENEW G_OPTMSGS G_SFXVOL G_SNDCHANS
 G_ACTION G_NOW G_EVMADE G_SAVED G_SAVELEN G_LOADREQ G_LOADED G_LOADSLOT G_EPISODE G_MAP G_LEVELTIME G_NOINPUT G_AUSEQ G_FRAMES G_SHOWADR G_OPTWASD G_ALWAYSRUN G_TURBO G_MSENS G_MUSVOL G_GAMMA G_QUIT G_VIEWADD G_PHASE G_MUSICWANT G_MELTING G_MENUON
 G_DONE G_GAMETIC G_STEPS G_DUMPN G_DUMPING G_INITED'''
HOST_CONSTS = 'P_INIT P_WAIT P_OUTWAIT P_HALT G_WORDS GSCAL OUTQ OUTMAX DUMPQ DUMPIX DUMPMAX TABLES_END FB PRES PALRGB FRQ AUQ FRMAX AUMAX EVQ KEYS SLOTD SAVEB STK PLR'
CONSTS = dict(NCASTS=len(CASTS), K_RIGHT=174, K_LEFT=172, K_UP=173, K_DOWN=175, K_CTRL=157, K_SHIFT=182, K_ALT=184, K_PAUSE=255, K_NEXTW=1, K_PREVW=2,
 **{'K_F%d' % i: (186 + i if i <= 10 else 204 + i) for i in range(1, 13)},
 P_HALT=9999, K_OBJ=1, K_DOOR=2, K_FLOOR=3, K_CEIL=4, K_LIFT=5, K_BROKEN=6, K_STROBE=7, K_GLOW=8, K_FIRE=9,
 THSZ=48, MAXTH=16384, LSZ=24, SSZ=28, SDSZ=8, SGSZ=12, SUBSZ=4, NODSZ=16, PLSZ=128, BTNSZ=8, TEXSZ=12, PNMAX=8192, TCOLMAX=160000, TCOMPMAX=1500000, FLATMAX=8192, RSTSZ=32, VISSZ=16, PLNSZ=8, CMDMAX=3072, FRMAX=8, AUMAX=8, TEXMAX=2048, SNDQMAX=256, STKSZ=16384,
 ONFLOOR=-2**31, ONCEIL=2**31 - 1, OUTMAX=4096, DUMPMAX=262144,
 MODE_SHAREWARE=0, MODE_REGISTERED=1, MODE_DOOM2=2, MODE_RETAIL=3, VER_ULTIMATE=8, VER_FINAL=9, VER_CHEX=11,
 EV_DOOR=DOOR, EV_FLOOR=FLOOR, EV_CEIL=CEIL, EV_LIFT=LIFT, EV_STAIR=STAIR, EV_DONUT=DONUT, EV_LIGHT=LIGHT, EV_LBRIGHT=LBRIGHT, EV_LDARK=LDARK,
 EV_STROBE=STROBE, EV_EXIT=EXIT, EV_TELE=TELE, EV_STOPC=STOPC, EV_STOPL=STOPL,
 GA_LOADLEVEL=1, GA_NEWGAME=2, GA_LOADGAME=3, GA_SAVEGAME=4, GA_PLAYDEMO=5, GA_COMPLETED=6, GA_VICTORY=7, GA_WORLDDONE=8)
REGIONS = [('STK', 16384), ('SNDQ', 256 * 8), ('SPECH', 256), ('SIGHTST', 256), ('INTC', 4096), ('IQUE', 768), ('BRAINT', 32), ('JUNK', 32),
 ('PSTART', 24), ('DMST', 50), ('SPOT', 5), ('BODYQ', 32), ('CMDQ', 40), ('CEILL', 30), ('LIFTL', 30), ('SCROLLL', 64), ('SWTEX', 128), ('ANIMT', 128), ('LBUF', 4096),
 ('PLR', 512), ('LDIR', 16384), ('LHASH', 8192), ('THASH', 4096), ('TEXD', 2048 * 12), ('PNL', 8192), ('FLATANIM', 8192), ('TCOL', 320000), ('TCOMP', 1500000), ('EVQ', 256), ('KEYS', 256), ('CHPROG', 18), ('CHPAR', 4), ('DCLK', 6), ('MARKS', 30), ('MSAVE', 9), ('SLOTD', 48), ('SAVOLD', 8), ('SAVDESC', 8), ('NOTEB', 128), ('WIV', 40), ('WIAN', 20), ('SAVEB', 45056), ('SBOLD', 16), ('STKEY', 4), ('HMSG', 32), ('CHATB', 32), ('MELT', 160), ('PALRGB', 256), ('CHAN', 128),
 ('FB', 64000), ('OLD', 64000), ('SHOWB', 64000), ('PRES', 64000), ('PMAP', 64000), ('VXA', 4096), ('XVA', 321), ('YSL', 200), ('DSC', 320), ('CLO', 10), ('PHT', 256), ('PLN', 128 * 8), ('PMSK', 1280), ('RST', 256 * 32), ('SMSK', 5120),
 ('VIS', 136 * 16), ('VORD', 128), ('COLL', 320 * 512), ('COLN', 320), ('FZC', 136 * 320), ('UCMD', 3072 * 8), ('FRQ', 48000 * 8), ('AUQ', 315 * 8), ('TEXH', 2048), ('TEXANIM', 2048), ('SPRF', 138 * 29 * 9),
 ('OUTQ', 4096 * 12), ('DUMPIX', 8), ('DUMPQ', 262144),
 ('BMAP', 65536), ('BLINK', 32768), ('VERT', 16384), ('LIN', 8192 * 24), ('SID', 12288 * 8), ('SEG', 16384 * 12), ('SUB', 8192 * 4), ('NOD', 8192 * 16), ('SECL', 16384),
 ('SEC', 1024 * 28), ('SEC_END', 0), ('BTN', 128), ('BTN_END', 0), ('THK', 16384 * 48), ('THK_END', 48)]
FIELDS = {
 'O_': 'KIND NEXT PREV X Y Z ANG MX MY MZ FLOORZ CEILZ RADIUS HEIGHT HEALTH STATE TICS SPRITE FRAME FLAGS MOVEDIR MOVECOUNT REACT THRESH LASTLOOK TARGET TRACER PLAYER TYPE SNEXT SPREV BNEXT BPREV SECTOR SPX SPY SPANG SPTYPE SPOPT NUM TI',
 'M_': 'x x x 0 1 2 3 4 5 6 7 8 9 10 11 12',
 'S_': 'FLOORH CEILH FPIC CPIC LIGHT SPECIAL TAG NOISE SNDT THLIST MOVER LCOUNT LSTART SOX SOY BXL BXH BYL BYH NVALID VALID RVALID',
 'L_': 'V1X V1Y V2X V2Y DX DY FLAGS SPECIAL TAG SIDE0 SIDE1 SLOPE BBT BBB BBL BBR FRONT BACK VALID',
 'SD_': 'XOFF YOFF UPPER LOWER MID SECTOR',
 'SG_': 'V1X V1Y V2X V2Y ANG LINE SIDE OFFSET FRONT BACK',
 'B_': 'LINE WHERE TEX TIMER SECTOR',
 'PL_': 'MO LIFE FWD SIDE TURN BUTTONS CHAT VIEWZ VHEIGHT DVH BOB HEALTH ARMOR ARMCLASS POWER:6 CARDS:6 BACKPACK FRAGS:4 READY PENDING OWNED:9 AMMO:4 MAXAMMO:4 ATKDOWN USEDOWN CHEATS REFIRE KILLS ITEMS SECRETS MSG DMGCNT BONUSCNT ATTACKER EXTRALIGHT FIXEDMAP PSP:8 DIDSECRET IN',
}
CHECK = ['P', 'G', 'O', 'M', 'S', 'L', 'SD', 'SG', 'B', 'PL', 'I', 'T', 'K', 'SFX', 'MUS', 'ST', 'MT', 'MF', 'TX', 'TXP', 'SPR', 'EV', 'GA', 'MODE', 'VER', 'LN']
SIMLIB = ['simlib', 'evlib']
PIPES = [
 dict(name='init', kind='seq', wg=[1, 1], mods=['m_init'], libs=['namelib', 'dehlib', 'givelib']),
 dict(name='load', kind='seq', wg=[1, 1], mods=['m_load', 'm_state', 'm_play'], libs=SIMLIB + ['namelib', 'playlib']),
 dict(name='game', kind='seq', wg=[1, 1], mods=['m_game', 'm_think'], libs=SIMLIB + ['namelib', 'wilib']),
 dict(name='hud', kind='seq', wg=[1, 1], mods=['m_hud', 'm_draw', 'm_sound', 'm_amap'], libs=['amlib', 'namelib', 'uilib', 'hudlib', 'msglib', 'sndlib']),
 dict(name='save', kind='seq', wg=[1, 1], mods=['m_save', 'm_state'], libs=SIMLIB + ['savelib']),
 dict(name='input', kind='seq', wg=[1, 1], mods=['m_input'], libs=['inlib', 'givelib']),
 dict(name='menu', kind='seq', wg=[1, 1], mods=['m_menu'], libs=['namelib', 'uilib', 'menulib']),
 dict(name='wi', kind='seq', wg=[1, 1], mods=['m_wi'], libs=['namelib', 'uilib', 'wilib', 'wilib2']),
 dict(name='view', kind='seq', wg=[1, 1], mods=['m_view'], libs=['rseqlib']),
 dict(name='amap', kind='par', wg=[256, 1], mods=['p_amap']),
 dict(name='show', kind='par', wg=[1000, 1], mods=['lib', 'p_show']),
 dict(name='tex', kind='par', wg=[256, 1], mods=['lib', 'p_tex']),
 dict(name='col', kind='par', wg=[10, 1], mods=['lib', 'rowlib', 'p_col']),
 dict(name='paint', kind='par', wg=[40, 1], mods=['lib', 'rlib', 'rowlib', 'p_paint']),
 dict(name='floor', kind='par', wg=[25, 1], mods=['lib', 'rlib', 'p_floor']),
 dict(name='mask', kind='par', wg=[40, 1], mods=['lib', 'rlib', 'p_mask']),
 dict(name='ui', kind='par', wg=[40, 1], mods=['lib', 'p_ui']),
 dict(name='mix', kind='par', wg=[40, 1], mods=['lib', 'p_mix']),
 dict(name='core', kind='seq', wg=[1, 1], mods=['m_think', 'm_state', 'm_pos', 'm_sight', 'm_ai'], libs=SIMLIB),
 dict(name='play', kind='seq', wg=[1, 1], mods=['m_play', 'm_weap', 'm_state', 'm_pos'], libs=SIMLIB + ['playlib', 'givelib']),
 dict(name='act', kind='seq', wg=[1, 1], mods=['m_path', 'm_dmg', 'm_miss', 'm_state', 'm_pos', 'm_sight'], libs=SIMLIB),
 dict(name='atk', kind='seq', wg=[1, 1], mods=['m_atk', 'm_miss', 'm_state', 'm_pos'], libs=SIMLIB),
 dict(name='spec', kind='seq', wg=[1, 1], mods=['m_spec', 'm_mover', 'm_state', 'm_pos', 'm_think'], libs=SIMLIB),
 dict(name='hash', kind='seq', wg=[1, 1], mods=['m_hash'], libs=['hashlib']),
]
CHAINS = {'INIT': ['init', 'tex'], 'ROUND': ['game', 'save', 'hud', 'wi', 'hud', 'load', 'play', 'act', 'core', 'atk', 'act', 'spec', 'core', 'act', 'hash'],
 'DRAW': ['game', 'input', 'show', 'menu', 'input', 'wi', 'hud', 'amap', 'mix', 'hud', 'view', 'col', 'view', 'paint', 'floor', 'view', 'mask', 'view', 'mask', 'hud', 'menu', 'hud', 'ui', 'hud']}
