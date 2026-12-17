const T_SINE = 20480;
const T_ATAN = 30720;
const T_RND = 32769;
const OP_SETR = 1;
const OP_REMOVE = 2;
const OP_SPLAT = 3;
const OP_STATE = 4;
const OP_STATE2 = 5;
const OP_XY = 6;
const OP_XYSTEP = 7;
const OP_XYSTEP2 = 8;
const OP_XYEND = 9;
const OP_MOBJZ = 10;
const OP_VERT = 11;
const OP_MOBJANIM = 12;
const OP_COMEBACK = 13;
const OPE_MOVE1 = 14;
const OP_EXPLODE = 14;
const OP_EXPLODE2 = 15;
const OP_TRYMOVE = 16;
const OP_TRYMOVE2 = 17;
const OP_XSPEC = 18;
const OP_CHECKPOS = 19;
const OP_SKULLEND = 20;
const OP_TELEMOVE = 21;
const OP_TELESCAN = 22;
const OP_SLIDE = 23;
const OP_SLIDE2 = 24;
const OP_SLIDE3 = 25;
const OP_STAIR = 26;
const OPE_MOVE2 = 27;
const OP_STAIR2 = 27;
const OP_AIM = 28;
const OP_SHOOT = 29;
const OP_SHOOT2 = 30;
const OP_BLAST = 31;
const OP_SQUEEZE = 32;
const OP_SQUEEZE1 = 33;
const OP_SQUEEZE2 = 34;
const OP_CRUSHBLOOD = 35;
const OP_PLANE = 36;
const OP_PLANE2 = 37;
const OP_DAMAGE = 38;
const OP_DAMAGE2 = 39;
const OP_SURR = 40;
const OP_SURR2 = 41;
const OP_KILL = 42;
const OP_KILL2 = 43;
const OP_COVERED = 44;
const OP_COVERED2 = 45;
const OP_COVERED3 = 46;
const OP_COVERED4 = 47;
const OP_SETPSP = 48;
const OP_SETPSP2 = 49;
const OP_PSPR = 50;
const OP_PSPREND = 51;
const OP_BRINGUP = 52;
const OP_FIRE = 53;
const OP_NOISE = 54;
const A_LIGHT_OFF = 55;
const A_LIGHT_1 = 56;
const A_LIGHT_2 = 57;
const A_WEAPON_READY = 58;
const A_RAISE_WEAPON = 59;
const A_LOWER_WEAPON = 60;
const A_REFIRE = 61;
const A_CLOSE_SUPER_SHOTGUN = 62;
const A_CHECK_RELOAD = 63;
const A_GUN_FLASH = 64;
const A_OPEN_SUPER_SHOTGUN = 65;
const A_LOAD_SUPER_SHOTGUN = 66;
const A_BFG_CHARGE_SOUND = 67;
const A_FIRE_PISTOL = 68;
const A_FIRE_SHOTGUN = 69;
const A_FIRE_SUPER_SHOTGUN = 70;
const A_FIRE_CHAINGUN = 71;
const OP_SETSLOPE = 72;
const OP_PBULLETS = 73;
const A_PUNCH = 74;
const A_SAW = 75;
const OP_BLOW = 76;
const OP_BLOW2 = 77;
const A_FIRE_ROCKET = 78;
const A_FIRE_PLASMA = 79;
const A_FIRE_BFG = 80;
const OP_AFTERBFG = 81;
const OP_PMISSILE = 82;
const OP_PMISSILE2 = 83;
const OP_MISSCHK = 84;
const OP_MISSCHK2 = 85;
const A_BFG_RAYS = 86;
const OP_RAY = 87;
const OP_PLAYER = 88;
const OP_SPEC11 = 89;
const OP_PLAYER2 = 90;
const OP_USE = 91;
const OP_POWERS = 92;
const OP_SPAWNPL = 93;
const OPE_PLAY4 = 94;
const OP_SEE = 94;
const OP_LOOKPL = 95;
const OP_LOOKPL2 = 96;
const A_LOOK_FOR_A_TARGET = 97;
const OP_LOOK2 = 98;
const OP_LOOK3 = 99;
const A_CHASE = 100;
const A_ARCH_VILE_CHASE = 101;
const A_CHASE_WITH_HOOF_STEP = 102;
const A_CHASE_WITH_METAL_STEP = 103;
const A_CHASE_WITH_ARACHNOTRON_STEP = 104;
const OP_CHLOST = 105;
const OP_CHMELEE = 106;
const OP_DECIDE = 107;
const OP_CHSHOOT = 108;
const OP_JUSTATT = 109;
const OP_CHNET = 110;
const OPE_MON1 = 111;
const OP_CHNET2 = 111;
const OP_CHWALK = 112;
const OP_CHWALK2 = 113;
const OP_CHNOISE = 114;
const OP_PMOVE = 115;
const OP_PMOVE2 = 116;
const OP_PMUSE = 117;
const OP_TRYWALK = 118;
const OP_TRYWALK2 = 119;
const OP_NEWDIR = 120;
const A_FACE_TARGET = 121;
const A_ZOMBIEMAN_SHOT = 122;
const A_SHOTGUN_GUY_SHOT = 123;
const A_CHAINGUNNER_SHOT = 124;
const OP_MBULLETS = 125;
const OPE_MON2 = 126;
const A_CHAINGUNNER_KEEPS_FIRING = 126;
const A_MASTERMIND_KEEPS_FIRING = 127;
const OP_KEEP = 128;
const A_IMP_ATTACK = 129;
const A_DEMON_BITE = 130;
const A_CACODEMON_ATTACK = 131;
const A_BARON_ATTACK = 132;
const A_REVENANT_PUNCH = 133;
const OP_CLAW = 134;
const A_CYBERDEMON_ROCKET = 135;
const A_ARACHNOTRON_SHOT = 136;
const OP_MISSILE = 137;
const A_REVENANT_SWING = 138;
const A_REVENANT_LAUNCH = 139;
const OP_HOMESET = 140;
const A_HOMING = 141;
const A_MANCUBUS_READY = 142;
const A_MANCUBUS_VOLLEY_1 = 143;
const A_MANCUBUS_VOLLEY_2 = 144;
const A_MANCUBUS_VOLLEY_3 = 145;
const OP_TURNMISS = 146;
const A_ARCH_VILE_START = 147;
const A_ARCH_VILE_MARK = 148;
const A_FIRE_FOLLOWS = 149;
const A_FIRE_FOLLOWS_WITH_CRACKLE = 150;
const A_FIRE_STARTS = 151;
const OP_FIREMOVE = 152;
const A_ARCH_VILE_BLAST = 153;
const OP_VILE2 = 154;
const OP_VILE3 = 155;
const A_LOST_SOUL_CHARGE = 156;
const A_PAIN_ELEMENTAL_ATTACK = 157;
const OP_SPIT2 = 158;
const A_PAIN_SOUND = 159;
const A_BECOME_PASSABLE = 160;
const A_DEATH_CRY = 161;
const A_EXPLODE = 162;
const A_ICON_WAKES = 163;
const A_ICON_PAIN = 164;
const A_ICON_DEATH_EXPLOSIONS = 165;
const OP_ICLOOP = 166;
const OP_ICEXP = 167;
const OP_SHORT7 = 168;
const A_ICON_EXPLOSION_AGAIN = 169;
const A_ICON_ENDS_LEVEL = 170;
const A_SPIT_CUBE = 171;
const OP_CUBESET = 172;
const A_CUBE_FLIES = 173;
const A_CUBE_FLIES_WITH_SOUND = 174;
const OP_CUBE2 = 175;
const OP_START = 176;
const OP_AFTERUSE = 177;
const OP_CROSS = 178;
const OP_USESPEC = 179;
const OP_SHOOTSPEC = 180;
const OP_TELEPORT = 181;
const OP_TELE2 = 182;
const OP_DOOR = 183;
const OP_DOOR2 = 184;
const OP_FLOOR = 185;
const OP_FLOOR2 = 186;
const OP_CEIL = 187;
const OP_CEIL2 = 188;
const OP_LIFT = 189;
const OP_LIFT2 = 190;
const OP_SPECIALS = 191;
const OP_ENDTIC = 192;
const OPE_SPEC2 = 193;
const OP_TIC = 193;
const OP_ACTION = 194;
const OP_SETDEMO = 195;
const OP_INITGAME = 196;
const OP_LEVEL = 197;
const OP_THINGS = 198;
const OP_DMPLAYERS = 199;
const OP_LEVELEND = 200;
const OP_COMMANDS = 201;
const OP_PHASE = 202;
const OP_THINKERS = 203;
const OP_THINK = 204;
const OP_TICEND = 205;
const OPE_MAIN1 = 206;
const OP_LIGHT = 206;
const T_STATES = 33025;
const MT_PLAYER = 0;
const MT_ZOMBIEMAN = 1;
const MT_SHOTGUN_GUY = 2;
const MT_ARCH_VILE = 3;
const MT_ARCH_VILE_FIRE = 4;
const MT_REVENANT = 5;
const MT_REVENANT_MISSILE = 6;
const MT_SMOKE = 7;
const MT_MANCUBUS = 8;
const MT_MANCUBUS_SHOT = 9;
const MT_CHAINGUNNER = 10;
const MT_IMP = 11;
const MT_DEMON = 12;
const MT_SPECTRE = 13;
const MT_CACODEMON = 14;
const MT_BARON = 15;
const MT_BARON_SHOT = 16;
const MT_HELL_KNIGHT = 17;
const MT_LOST_SOUL = 18;
const MT_SPIDER_MASTERMIND = 19;
const MT_ARACHNOTRON = 20;
const MT_CYBERDEMON = 21;
const MT_PAIN_ELEMENTAL = 22;
const MT_SS_SOLDIER = 23;
const MT_COMMANDER_KEEN = 24;
const MT_ICON_OF_SIN = 25;
const MT_CUBE_TARGET = 27;
const MT_SPAWN_CUBE = 28;
const MT_SPAWN_FIRE = 29;
const MT_BARREL = 30;
const MT_IMP_SHOT = 31;
const MT_CACODEMON_SHOT = 32;
const MT_ROCKET = 33;
const MT_PLASMA_SHOT = 34;
const MT_BFG_SHOT = 35;
const MT_ARACHNOTRON_SHOT = 36;
const MT_BULLET_PUFF = 37;
const MT_BLOOD = 38;
const MT_TELEPORT_FOG = 39;
const MT_ITEM_FOG = 40;
const MT_TELEPORT_DESTINATION = 41;
const MT_BFG_HIT = 42;
const MT_INVULNERABILITY = 56;
const MT_PARTIAL_INVISIBILITY = 58;
const MT_CLIP = 63;
const MT_CHAINGUN_PICKUP = 73;
const MT_SHOTGUN_PICKUP = 77;
const T_THINGS = 40761;
const T_WEAPONS = 44049;
const sfx_pistol = 1;
const sfx_shotgn = 2;
const sfx_dshtgn = 4;
const sfx_dbopn = 5;
const sfx_dbcls = 6;
const sfx_dbload = 7;
const sfx_bfg = 9;
const sfx_sawup = 10;
const sfx_sawidl = 11;
const sfx_sawful = 12;
const sfx_sawhit = 13;
const sfx_pstart = 18;
const sfx_pstop = 19;
const sfx_doropn = 20;
const sfx_dorcls = 21;
const sfx_stnmov = 22;
const sfx_swtchn = 23;
const sfx_itemup = 32;
const sfx_wpnup = 33;
const sfx_oof = 34;
const sfx_telept = 35;
const sfx_posit1 = 36;
const sfx_posit2 = 37;
const sfx_posit3 = 38;
const sfx_bgsit1 = 39;
const sfx_bgsit2 = 40;
const sfx_skepch = 53;
const sfx_vilatk = 54;
const sfx_claw = 55;
const sfx_skeswg = 56;
const sfx_bspwlk = 79;
const sfx_noway = 81;
const sfx_barexp = 82;
const sfx_punch = 83;
const sfx_hoof = 84;
const sfx_metal = 85;
const sfx_bdopn = 88;
const sfx_bdcls = 89;
const sfx_itmbk = 90;
const sfx_flame = 91;
const sfx_flamst = 92;
const sfx_getpow = 93;
const sfx_bospit = 94;
const sfx_boscub = 95;
const sfx_bossit = 96;
const sfx_bospn = 97;
const sfx_bosdth = 98;
const sfx_manatk = 99;
const SPR_ARM1 = 55;
const SPR_ARM2 = 56;
const SPR_BON1 = 60;
const SPR_BON2 = 61;
const SPR_BKEY = 62;
const SPR_RKEY = 63;
const SPR_YKEY = 64;
const SPR_BSKU = 65;
const SPR_RSKU = 66;
const SPR_YSKU = 67;
const SPR_STIM = 68;
const SPR_MEDI = 69;
const SPR_SOUL = 70;
const SPR_PINV = 71;
const SPR_PSTR = 72;
const SPR_PINS = 73;
const SPR_MEGA = 74;
const SPR_SUIT = 75;
const SPR_PMAP = 76;
const SPR_PVIS = 77;
const SPR_CLIP = 78;
const SPR_AMMO = 79;
const SPR_ROCK = 80;
const SPR_BROK = 81;
const SPR_CELL = 82;
const SPR_CELP = 83;
const SPR_SHEL = 84;
const SPR_SBOX = 85;
const SPR_BPAK = 86;
const SPR_BFUG = 87;
const SPR_MGUN = 88;
const SPR_CSAW = 89;
const SPR_LAUN = 90;
const SPR_PLAS = 91;
const SPR_SHOT = 92;
const SPR_SGN2 = 93;
const TX_PICKUP_GREEN_ARMOR = 0;
const TX_PICKUP_BLUE_ARMOR = 1;
const TX_PICKUP_HEALTH_BONUS = 2;
const TX_PICKUP_ARMOR_BONUS = 3;
const TX_PICKUP_STIMPACK = 4;
const TX_PICKUP_MEDIKIT_WHEN_BADLY_HURT = 5;
const TX_PICKUP_MEDIKIT = 6;
const TX_PICKUP_SOULSPHERE = 7;
const TX_PICKUP_MEGASPHERE = 8;
const TX_PICKUP_BLUE_KEYCARD = 9;
const TX_PICKUP_YELLOW_KEYCARD = 10;
const TX_PICKUP_RED_KEYCARD = 11;
const TX_PICKUP_BLUE_SKULL_KEY = 12;
const TX_PICKUP_YELLOW_SKULL_KEY = 13;
const TX_PICKUP_RED_SKULL_KEY = 14;
const TX_PICKUP_INVULNERABILITY = 15;
const TX_PICKUP_BERSERK_PACK = 16;
const TX_PICKUP_PARTIAL_INVISIBILITY = 17;
const TX_PICKUP_RADIATION_SUIT = 18;
const TX_PICKUP_COMPUTER_MAP = 19;
const TX_PICKUP_LIGHT_VISOR = 20;
const TX_PICKUP_CLIP = 21;
const TX_PICKUP_BOX_OF_BULLETS = 22;
const TX_PICKUP_ROCKET = 23;
const TX_PICKUP_BOX_OF_ROCKETS = 24;
const TX_PICKUP_ENERGY_CELL = 25;
const TX_PICKUP_CELL_PACK = 26;
const TX_PICKUP_SHELLS = 27;
const TX_PICKUP_BOX_OF_SHELLS = 28;
const TX_PICKUP_BACKPACK = 29;
const TX_PICKUP_BFG = 30;
const TX_PICKUP_CHAINGUN = 31;
const TX_PICKUP_CHAINSAW = 32;
const TX_PICKUP_ROCKET_LAUNCHER = 33;
const TX_PICKUP_PLASMA_RIFLE = 34;
const TX_PICKUP_SHOTGUN = 35;
const TX_PICKUP_SUPER_SHOTGUN = 36;
const TX_NEED_BLUE_KEY_FOR_SWITCH = 37;
const TX_NEED_BLUE_KEY_FOR_DOOR = 38;
const TX_NEED_RED_KEY_FOR_SWITCH = 39;
const TX_NEED_RED_KEY_FOR_DOOR = 40;
const TX_NEED_YELLOW_KEY_FOR_SWITCH = 41;
const TX_NEED_YELLOW_KEY_FOR_DOOR = 42;
const TX_V_STORM_READY = 300;
const M_TPREV = 1;
const M_TNEXT = 2;
const M_X = 3;
const M_Y = 4;
const M_Z = 5;
const M_ANG = 6;
const M_MX = 7;
const M_MY = 8;
const M_MZ = 9;
const M_FLOORZ = 10;
const M_CEILZ = 11;
const M_RADIUS = 12;
const M_HEIGHT = 13;
const M_HEALTH = 14;
const M_STATE = 15;
const M_TICS = 16;
const M_SPRITE = 17;
const M_FRAME = 18;
const M_FLAGS = 19;
const M_TYPE = 20;
const M_DIR = 21;
const M_COUNT = 22;
const M_REACT = 23;
const M_THRESH = 24;
const M_LOOK = 25;
const M_TARGET = 26;
const M_TRACER = 27;
const M_PLAYER = 28;
const M_SNEXT = 29;
const M_SPREV = 30;
const M_BNEXT = 31;
const M_BPREV = 32;
const M_SSEC = 33;
const M_SEC = 34;
const M_SPX = 35;
const M_SPY = 36;
const M_SPANG = 37;
const M_SPTYPE = 38;
const M_SPOPT = 39;
const M_INLIST = 41;
const M_MARK = 42;
const M_PX = 43;
const M_PY = 44;
const M_PZ = 45;
const M_SEED = 46;
const V_0 = 3;
const V_1 = 4;
const V_2 = 5;
const V_3 = 6;
const V_4 = 7;
const V_5 = 8;
const V_6 = 9;
const V_7 = 10;
const V_8 = 11;
const V_9 = 12;
const V_10 = 13;
const TI_NUM = 0;
const TI_SPAWN = 1;
const TI_HEALTH = 2;
const TI_SEE = 3;
const TI_SEESND = 4;
const TI_REACT = 5;
const TI_ATKSND = 6;
const TI_PAIN = 7;
const TI_PCHANCE = 8;
const TI_PAINSND = 9;
const TI_MELEE = 10;
const TI_MISSILE = 11;
const TI_DEATH = 12;
const TI_XDEATH = 13;
const TI_DEATHSND = 14;
const TI_SPEED = 15;
const TI_RADIUS = 16;
const TI_HEIGHT = 17;
const TI_MASS = 18;
const TI_DAMAGE = 19;
const TI_ACTSND = 20;
const TI_FLAGS = 21;
const C_FLOOR = 0;
const C_CEIL = 1;
const C_LIGHT = 2;
const C_SPECIAL = 3;
const C_TAG = 4;
const C_FPIC = 5;
const C_CPIC = 6;
const C_DATA = 7;
const C_NOISE = 8;
const C_SNDTGT = 9;
const C_THINGS = 10;
const C_LN = 11;
const C_LB = 12;
const C_SOX = 13;
const C_SOY = 14;
const C_BX0 = 15;
const C_BX1 = 16;
const C_BY0 = 17;
const C_BY1 = 18;
const C_VALID = 19;
const C_NUM = 20;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const L_FLAGS = 6;
const L_SPECIAL = 7;
const L_TAG = 8;
const L_SD0 = 9;
const L_TOP = 11;
const L_BOT = 12;
const L_LEFT = 13;
const L_RIGHT = 14;
const L_SLOPE = 15;
const L_FS = 16;
const L_BS = 17;
const L_VALID = 18;
const L_SPLAT = 19;
const L_NUM = 20;
const D_XO = 0;
const D_TOP = 2;
const D_BOT = 3;
const D_MID = 4;
const E_LINE = 7;
const N_C0 = 12;
const P_IN = 0;
const P_LIFE = 1;
const P_MO = 2;
const P_VIEWZ = 3;
const P_VH = 4;
const P_DVH = 5;
const P_BOB = 6;
const P_HEALTH = 7;
const P_ARMOR = 8;
const P_ATYPE = 9;
const P_READY = 10;
const P_PEND = 11;
const P_AMMO = 12;
const P_MAXA = 16;
const P_OWN = 20;
const P_KEYS = 29;
const P_POW = 35;
const P_PACK = 41;
const P_KILLS = 42;
const P_ITEMS = 43;
const P_SECRETS = 44;
const P_RED = 45;
const P_BONUS = 46;
const P_XLIGHT = 47;
const P_FIXCM = 48;
const P_REFIRE = 49;
const P_ATKDN = 50;
const P_USEDN = 51;
const P_CHEATS = 52;
const P_ATTACKER = 53;
const P_PS = 54;
const P_FRAGS = 62;
const P_DIDSEC = 66;
const P_MSG = 67;
const P_CF = 68;
const P_CS = 69;
const P_CT = 70;
const P_CB = 71;
const P_METER = 73;
const P_POINTS = 74;
const P_DIVE = 75;
const P_PROT = 76;
const P_COVERED = 77;
const P_GIVEUP = 78;
const P_HOLD = 79;
const P_SQ = 80;
const P_SX = 81;
const P_SY = 82;
const P_SA = 83;
const P_SVALID = 84;
const P_DIVET = 85;
const P_BLUE = 86;
const K_DOOR = 1;
const K_FLOOR = 2;
const K_CEIL = 3;
const K_LIFT = 4;
const K_BROKEN = 5;
const K_STROBE = 6;
const K_GLOW = 7;
const K_FIRE = 8;
const GA_NONE = 0;
const GA_LOADLEVEL = 1;
const GA_NEWGAME = 2;
const GA_PLAYDEMO = 5;
const GA_COMPLETED = 6;
const GA_VICTORY = 7;
const GA_WORLDDONE = 8;
const G_NY = 240;
const G_NT = 241;
const G_SQY = 242;
const G_SQW = 243;
const G_SQX = 244;
const G_BMX = 245;
const G_BMY = 246;
const G_NUMLINES = 247;
const G_LINES = 248;
const G_NET = 249;
const G_CONSOLE = 250;
const G_DM = 251;
const G_HEAD = 252;
const G_FATAL = 256;
const G_NUMNODES = 260;
const G_SSECS = 261;
const G_NODES = 262;
const G_VIEW = 263;
const G_BLOCKS = 264;
const G_DETAIL = 265;
const G_NODRAW = 266;
const G_BOT = 267;
const G_DRAWMODE = 268;
const G_MSTEPS = 269;
const G_AMAP0 = 270;
const G_PHASE = 271;
const G_AMAP = 272;
const G_VIEWPL = 273;
const G_GAMECLOCK = 274;
const G_INIT = 275;
const G_TICDONE = 276;
const G_LOADREQ = 277;
const G_SQH = 279;
const G_SECS = 280;
const G_RECCMD = 283;
const G_RND = 284;
const G_NUMSEC = 285;
const G_SIDES = 287;
const G_NSPEC = 288;
const G_COUNTDOWN = 290;
const G_SQ = 291;
const G_CLOCK = 292;
const G_EPISODE = 293;
const G_MAP = 294;
const G_EDITION = 295;
const G_LEFT = 296;
const G_LASTMAP = 297;
const G_NEXTMAP = 298;
const G_MENU = 299;
const G_PAUSED = 300;
const G_SKYFLAT = 303;
const G_NUMSW = 304;
const G_LI = 305;
const G_NSKILL = 307;
const G_NEPI = 308;
const G_NMAP = 309;
const G_ACTION = 310;
const G_DEMO = 311;
const G_USERGAME = 312;
const G_TITLENEXT = 313;
const G_SKILL = 314;
const G_DEMOONCE = 315;
const G_DEMOPOS = 316;
const G_DE = 317;
const G_CMDF = 318;
const G_CMDS = 319;
const G_CMDT = 320;
const G_CMDB = 321;
const G_QUIT = 322;
const G_RUN = 323;
const G_SP = 324;
const G_SAVEREQ = 325;
const G_RND2 = 326;
const G_WMN = 327;
const G_WIPE = 328;
const G_SNDRESET = 329;
const G_BMW = 330;
const G_BMH = 331;
const G_BMAP = 332;
const G_LSTAGE = 333;
const G_FUEL = 336;
const G_VALID = 337;
const G_NUMTHINGS = 340;
const G_THINGPOS = 341;
const G_REJPOS = 342;
const G_REJLEN = 343;
const G_SEGS = 345;
const G_BLINKS = 346;
const G_BMMAX = 347;
const G_LLIST = 348;
const G_TOTLL = 353;
const G_SQIN = 354;
const G_ANIMCLOCK = 358;
const G_R = 359;
const G_SNDN = 360;
const G_FREE = 361;
const G_NFREE = 362;
const G_TAIL = 363;
const G_MARKNO = 364;
const G_TMTHING = 365;
const G_LTARGET = 366;
const G_SEED = 367;
const G_IQH = 368;
const G_IQT = 369;
const G_OPRANGE = 370;
const G_OPTOP = 371;
const G_OPBOT = 372;
const G_OPLOW = 373;
const G_NICPT = 374;
const G_BSLOPE = 375;
const G_TRX = 376;
const G_TRY = 377;
const G_TRDX = 378;
const G_TRDY = 379;
const G_PREVSKILL = 380;
const G_FAST = 381;
const G_SKYTEX = 382;
const G_SECRETEXIT = 383;
const G_NOMON = 384;
const G_RESPOPT = 385;
const G_KEEPOPT = 386;
const G_SOLONET = 387;
const G_DP = 388;
const G_WISTART = 389;
const G_FINSTART = 390;
const G_RESPAWN = 391;
const G_TOTKILL = 392;
const G_TOTITEM = 393;
const G_TOTSECRET = 394;
const G_NDMS = 395;
const G_HADMON = 396;
const G_ICON = 397;
const G_LEVTIC = 398;
const G_FLOATOK = 399;
const G_TMFLOOR = 400;
const G_MISS = 401;
const G_NICON = 402;
const G_ICONAT = 403;
const G_ICFLIP = 404;
const G_HITLINE = 405;
const G_RANGE = 406;
const G_TMCEIL = 407;
const G_CEILLINE = 408;
const G_TMDROP = 409;
const G_CRUSH = 410;
const G_NOFIT = 411;
const G_AIMANG = 412;
const G_SHMO = 413;
const G_SHAN = 414;
const G_SHRANGE = 415;
const G_SHSLOPE = 416;
const G_SHDMG = 417;
const G_SHPAINT = 418;
const G_ONGROUND = 419;
const G_CAMRESET = 420;
const G_TIMER = 421;
const G_TIMELIMIT = 422;
const G_NSCROLL = 423;
const U_INDONE = 849;
// State buffer g: globals, players, task stack, tables, WAD directory, object pool, level. Pointers are places in g; 0 is none.
// Angles are i32 and compared as u32.
@group(0) @binding(0) var<storage, read_write> g: array<i32>;
@group(0) @binding(1) var<storage, read> wad: array<u32>;
const U = 65536;
const IMAX = 2147483647;
const IMIN = -2147483648;
const ANG45 = 0x20000000;
const ANG90 = 0x40000000;
const ANG180 = -2147483648;
const ANG270 = -1073741824;
const PL = 1024;          // players, PLS ints each
const PLS = 160;
const STACK = 2048;       // tasks of 8 ints
const SPECHIT = 8192;     // touched lines
const ICPT = 8704;        // crossings: fraction, pointer, kind
const SNDQ = 12800;       // sounds started in this tic: source, id, sx, sy, lx, ly, lang, kind
const SCRATCH = 14336;    // 2048 ints
const DIRB = 65536;       // WAD directory etc.: name0 name1 pos size
const MAXLUMP = 8192;
const LHASH = DIRB + MAXLUMP * 4;       // 16384 places: lump + 1
const TEXB = LHASH + 16384;             // textures: name0 name1 width height patches wadpos atlas(u16 places) mask
const THASH = TEXB + 2048 * 8;          // 4096 places
const SPRB = THASH + 4096;              // per sprite: first frame, count
const SPRF = SPRB + 512;                // frames: 9 ints: rotations?, 8 x lump + 65536 * mirrored
const ANIMB = SPRF + 9 * 2048;          // isflat, first, count
const SWB = ANIMB + 256;                // texture pairs
const LEVSCR = SWB + 256;               // scratch of the level loader
const PNB = LEVSCR + 8192;              // PNAMES -> lump
const WMARK = PNB + 8192;               // splats on walls
const IQ0 = WMARK + 4096;               // items to come back
const BTN = IQ0 + 512;                  // switches that return: line, part, texture, time, sector
const SCRL = BTN + 128;                 // walls that scroll
const DMST = SCRL + 64;                 // deathmatch starts
const ICONT = DMST + 32;                // targets of the Icon's cubes
const RING = LEVSCR;                    // lines of the state check, 16 numbers each
const RINGN = 256;
const UIB = DMST + 64;                  // screen, input and sound (not part of a saved game)
const UIBN = 16384;
const EVQ = UIB;                        // input waiting: kind, a, b, c
const CHN = UIB + 256;                  // sounds playing: source id volume direction place(16.16) length data step
const WIV = UIB + 352;                  // numbers of the intermission: 4 players x 8, then goals 4 x 8
const FONT = UIB + 416;                 // where the letters are
const SAVD = UIB + 480;                 // names of saved games: length and 24 letters, six times
const EDITB = UIB + 640;
const MARKS = UIB + 672;
const KEYB = UIB + 704;                 // keys held
const UIQ = UIB + 960;                  // sounds of menus and keys to start: how many, then their numbers
const DLB = UIB + 1024;                 // what to draw on the screen of 320 x 200: kind x y a b c
const DLN = 1500;
const SPL = UIB + 10240;                // objects in the picture, 16 numbers each
const SPLN = 320;
const MELT = UIB + 15360;
const CAM = UIB + 15600;
const DOTS = UIB + 15700;               // aiming line
const POOL = UIB + UIBN;
const POOLN = 6144;
const NULLMO = POOL;                    // an object at 0, 0, 0
const HEAP = POOL + POOLN * 48;
const STATEINTS = 1600000;
const KNOWNN = 700000;                  // most squares of which the picture remembers what is known
// objects

const MOS = 48;
const K_MOBJ = 9;
// movers: kind prev next and then the values in the order of chapter 14


const MF_SPECIAL = 1; const MF_SOLID = 2; const MF_SHOOTABLE = 4; const MF_NOSECTOR = 8; const MF_NOBLOCKMAP = 16; const MF_AMBUSH = 32;
const MF_JUSTHIT = 64; const MF_JUSTATTACKED = 128; const MF_SPAWNCEILING = 256; const MF_NOGRAVITY = 512; const MF_DROPOFF = 1024;
const MF_PICKUP = 2048; const MF_NOCLIP = 4096; const MF_FLOAT = 16384; const MF_TELEPORT = 32768; const MF_MISSILE = 65536;
const MF_DROPPED = 131072; const MF_SHADOW = 262144; const MF_NOBLOOD = 524288; const MF_CORPSE = 1048576; const MF_INFLOAT = 2097152;
const MF_COUNTKILL = 4194304; const MF_COUNTITEM = 8388608; const MF_SKULLFLY = 16777216; const MF_NOTDM = 33554432; const MF_SURR = 0x10000000;

const TIS = 24;

const CS = 24;

const LS = 22;

const DS = 6;

const ES = 10;

const NS = 14;

fn mul(a: i32, b: i32) -> i32 {
  let ah = a >> 16u; let al = a & 0xffff; let bh = b >> 16u; let bl = b & 0xffff;
  return ((ah * bh) << 16u) + ah * bl + al * bh + i32((u32(al) * u32(bl)) >> 16u);
}
fn div(a: i32, b: i32) -> i32 {
  if ((abs(a) >> 14u) >= abs(b)) { return select(IMAX, IMIN, (a ^ b) < 0); }
  let ub = max(u32(abs(b)), 1u); let ua = u32(abs(a));
  var q = ua / ub; var r = ua % ub;
  if (ub < 65536u) { q = (q << 16u) | ((r << 16u) / ub); }
  else if (ub < 0x1000000u) { r = r << 8u; q = (q << 8u) | (r / ub); r = (r % ub) << 8u; q = (q << 8u) | (r / ub); }
  else { for (var i = 0; i < 16; i++) { r = r << 1u; q = q << 1u; if (r >= ub) { r -= ub; q |= 1u; } } }
  return select(i32(q), -i32(q), (a ^ b) < 0);
}
fn mul64(a: i32, b: i32) -> vec2<u32> {   // low, high of the exact signed product
  let ua = u32(abs(a)); let ub = u32(abs(b));
  let al = ua & 0xffffu; let ah = ua >> 16u; let bl = ub & 0xffffu; let bh = ub >> 16u;
  let ll = al * bl; let m1 = ah * bl + (ll >> 16u); let m2 = al * bh + (m1 & 0xffffu);
  var lo = (m2 << 16u) | (ll & 0xffffu); var hi = ah * bh + (m1 >> 16u) + (m2 >> 16u);
  if ((a ^ b) < 0) { lo = ~lo + 1u; hi = ~hi + select(0u, 1u, lo == 0u); }
  return vec2(lo, hi);
}
fn cmpprod(a: i32, b: i32, c: i32, d: i32) -> i32 {  // sign of a*b - c*d
  let p = mul64(a, b); let q = mul64(c, d);
  if (p.y != q.y) { return select(-1, 1, i32(p.y) > i32(q.y)); }
  if (p.x == q.x) { return 0; }
  return select(-1, 1, p.x > q.x);
}
// is x, y strictly to the left of the way from px, py in direction dx, dy (exact)
fn leftof(px: i32, py: i32, dx: i32, dy: i32, x: i32, y: i32) -> bool { return cmpprod(dx, y - py, dy, x - px) > 0; }
fn fsin(an: i32) -> i32 { return g[T_SINE + i32(u32(an) >> 19u)]; }
fn fcos(an: i32) -> i32 { return g[T_SINE + 2048 + i32(u32(an) >> 19u)]; }
fn adist(x: i32, y: i32) -> i32 {
  let dx = abs(x); let dy = abs(y);
  return dx + dy - (select(dy, dx, dx < dy) >> 1u);
}
fn r2a(x: i32, y: i32) -> i32 {
  if (x == 0 && y == 0) { return 0; }
  let ax = abs(x); let ay = abs(y); let xl = ax > ay;
  let lo = u32(select(ay, ax, xl)); let sh = u32(select(ax, ay, xl));
  var k = 2048u;
  if (lo >= 512u) { k = min(2048u, (sh << 3u) / (lo >> 8u)); }
  let p = g[T_ATAN + i32(k)];
  if (x >= 0) {
    if (y >= 0) { if (xl) { return p; } return ANG90 - 1 - p; }
    if (xl) { return -p; } return ANG270 + p;
  }
  if (y >= 0) { if (xl) { return IMAX - p; } return ANG90 + p; }
  if (xl) { return ANG180 + p; } return ANG270 - 1 - p;
}
fn ti(t: i32, f: i32) -> i32 { return g[T_THINGS + t * TIS + f]; }
fn stf(s: i32, f: i32) -> i32 { return g[T_STATES + s * 8 + f]; }
fn wb(p: i32) -> i32 { return i32((wad[u32(p) >> 2u] >> ((u32(p) & 3u) * 8u)) & 255u); }
fn ws(p: i32) -> i32 { let v = wb(p) | (wb(p + 1) << 8u); return (v << 16u) >> 16u; }
fn wi(p: i32) -> i32 { if ((p & 3) == 0) { return i32(wad[u32(p) >> 2u]); } return wb(p) | (wb(p + 1) << 8u) | (wb(p + 2) << 16u) | (wb(p + 3) << 24u); }
fn axis_side(x: i32, y: i32, lx: i32, ly: i32, dx: i32, dy: i32) -> i32 {
  if (dx == 0) { if (x <= lx) { return select(0, 1, dy > 0); } return select(0, 1, dy < 0); }
  if (y <= ly) { return select(0, 1, dx < 0); } return select(0, 1, dx > 0);
}
fn line_side(x: i32, y: i32, l: i32) -> i32 {
  let dx = g[l + L_DX]; let dy = g[l + L_DY]; let lx = g[l + L_X1]; let ly = g[l + L_Y1];
  if (dx == 0 || dy == 0) { return axis_side(x, y, lx, ly, dx, dy); }
  return select(1, 0, mul(y - ly, dx >> 16u) < mul(dy >> 16u, x - lx));
}
fn div_side(x: i32, y: i32, lx: i32, ly: i32, dx: i32, dy: i32) -> i32 {
  if (dx == 0 || dy == 0) { return axis_side(x, y, lx, ly, dx, dy); }
  let ox = x - lx; let oy = y - ly;
  if ((dy ^ dx ^ ox ^ oy) < 0) { return select(0, 1, (dy ^ ox) < 0); }
  return select(1, 0, mul(oy >> 8u, dx >> 8u) < mul(dy >> 8u, ox >> 8u));
}
fn subsec_at(x: i32, y: i32) -> i32 {     // pointer to the subsector record: sector, count, first piece
  var n = g[G_NUMNODES] - 1;
  if (n < 0) { return g[G_SSECS]; }
  let nb = g[G_NODES];
  for (var i = 0; i < 400; i++) {
    let p = nb + n * NS;
    let lx = g[p]; let ly = g[p + 1]; let dx = g[p + 2]; let dy = g[p + 3];
    var s = 0;
    if (dx == 0 || dy == 0) { s = axis_side(x, y, lx, ly, dx, dy); }
    else {
      let ox = x - lx; let oy = y - ly;
      if ((dy ^ dx ^ ox ^ oy) < 0) { s = select(0, 1, (dy ^ ox) < 0); }
      else { s = select(1, 0, mul(oy, dx >> 16u) < mul(dy >> 16u, ox)); }
    }
    n = g[p + N_C0 + s];
    if ((n & 0x8000) != 0) { break; }
  }
  return g[G_SSECS] + (n & 0x7fff) * 3;
}
fn upc(c: i32) -> i32 { return select(c, c - 32, c >= 97 && c <= 122); }
fn up4(v: i32) -> i32 { return upc(v & 255) | (upc((v >> 8u) & 255) << 8u) | (upc((v >> 16u) & 255) << 16u) | (upc((v >> 24u) & 255) << 24u); }
// a name of 8 bytes as two numbers in capitals, zero after its end
fn name8(a0: i32, b0: i32) -> vec2<i32> {
  var v = vec2(0, 0); var end = false;
  for (var i = 0u; i < 8u; i++) {
    let c = upc((select(b0, a0, i < 4u) >> ((i & 3u) * 8u)) & 255);
    if (c == 0) { end = true; }
    if (!end) { if (i < 4u) { v.x |= c << (i * 8u); } else { v.y |= c << ((i - 4u) * 8u); } }
  }
  return v;
}
fn hash8(n: vec2<i32>) -> i32 { let h = (u32(n.x) * 2654435761u) ^ (u32(n.y) * 2246822519u); return i32((h ^ (h >> 15u)) & 0xfffffu); }
fn lump(n: vec2<i32>) -> i32 {            // number of the last lump with this name, or -1
  var h = hash8(n) & 16383;
  for (var i = 0; i < 16384; i++) {
    let k = g[LHASH + h]; if (k == 0) { return -1; }
    if (g[DIRB + (k - 1) * 4] == n.x && g[DIRB + (k - 1) * 4 + 1] == n.y) { return k - 1; }
    h = (h + 1) & 16383;
  }
  return -1;
}
fn lpos(l: i32) -> i32 { return g[DIRB + l * 4 + 2]; }
fn lsize(l: i32) -> i32 { return g[DIRB + l * 4 + 3]; }
fn texnum(n: vec2<i32>) -> i32 {
  if ((n.x & 255) == 45) { return 0; }
  var h = hash8(n) & 4095;
  for (var i = 0; i < 4096; i++) {
    let k = g[THASH + h]; if (k == 0) { return 0; }
    if (g[TEXB + (k - 1) * 8] == n.x && g[TEXB + (k - 1) * 8 + 1] == n.y) { return k - 1; }
    h = (h + 1) & 4095;
  }
  return 0;
}
// the title pages, numbers of chapter 10
// names that only the hosts write: G_VIEW G_BLOCKS G_DETAIL G_NODRAW G_BOT G_DRAWMODE G_MSTEPS G_AMAP0

// Tasks. The rules call each other in circles, which WGSL can't, so every rule that can lead to another big rule is a task on a
// stack: op and up to seven values. A rule pushes what comes after it first, then what it needs now. R is the last answer.
var<private> sp: i32; var<private> R: i32; var<private> fuel: i32;
var<private> A: i32; var<private> B: i32; var<private> C: i32; var<private> D: i32; var<private> E: i32; var<private> F: i32; var<private> H: i32;
var<private> clock: i32;      // level clock
fn push7(op: i32, a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, h: i32) {
  g[sp] = op; g[sp + 1] = a; g[sp + 2] = b; g[sp + 3] = c; g[sp + 4] = d; g[sp + 5] = e; g[sp + 6] = f; g[sp + 7] = h; sp += 8;
}
fn push(op: i32, a: i32, b: i32, c: i32) { push7(op, a, b, c, 0, 0, 0, 0); }
fn push5(op: i32, a: i32, b: i32, c: i32, d: i32, e: i32) { push7(op, a, b, c, d, e, 0, 0); }
fn rnd() -> i32 { let i = (g[G_RND] + 1) & 255; g[G_RND] = i; return g[T_RND + i]; }
fn subr() -> i32 { let x = rnd(); return x - rnd(); }
fn snd_at(src: i32, id: i32, x: i32, y: i32) {
  let n = min(g[G_SNDN], 190);      // the last place is for those too many
  let q = SNDQ + n * 8; let l = g[PL + g[G_CONSOLE] * PLS + P_MO];
  g[q] = src; g[q + 1] = id; g[q + 2] = x; g[q + 3] = y; g[q + 4] = g[l + M_X]; g[q + 5] = g[l + M_Y]; g[q + 6] = g[l + M_ANG]; g[q + 7] = l;
  g[G_SNDN] = n + 1;
}
fn snd(mo: i32, id: i32) { if (id != 0) { snd_at(mo, id, g[mo + M_X], g[mo + M_Y]); } }
fn snd_sec(s: i32, id: i32) { snd_at(s, id, g[s + C_SOX], g[s + C_SOY]); }
fn snd0(id: i32) { snd_at(0, id, 0, 0); }
fn message(p: i32, t: i32) { g[p + P_MSG] = t + 1; }
fn plofs(i: i32) -> i32 { return PL + i * PLS; }
fn pl_of(mo: i32) -> i32 { let p = g[mo + M_PLAYER]; return select(0, PL + (p - 1) * PLS, p != 0); }
// ---- objects and movers
fn alloc(kind: i32) -> i32 {
  let p = g[G_FREE]; if (p == 0) { g[G_FATAL] = 4; return POOL + MOS; }
  g[G_FREE] = g[p + 1]; g[G_NFREE] -= 1;
  for (var i = 0; i < MOS; i++) { g[p + i] = 0; }
  g[p] = kind; g[p + M_INLIST] = 1; let t = g[G_TAIL]; g[p + M_TPREV] = t;
  if (t != 0) { g[t + M_TNEXT] = p; } else { g[G_HEAD] = p; }
  g[G_TAIL] = p; return p;
}
fn free_pool() {        // everything is free
  for (var i = 0; i < MOS; i++) { g[POOL + i] = 0; }
  var n = 0; for (var i = POOLN - 1; i > 0; i--) { let p = POOL + i * MOS; g[p] = 0; g[p + M_INLIST] = 0; g[p + 1] = n; n = p; }
  g[G_FREE] = n; g[G_NFREE] = POOLN - 1; g[G_HEAD] = 0; g[G_TAIL] = 0;
}
fn mark(p: i32, m: i32) { if (p != 0) { g[p + M_MARK] = m; } }
// removed objects keep their place while something still refers to them (chapter 04 §1.3)
fn collect() {
  g[G_MARKNO] += 1; let m = g[G_MARKNO];
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_MOBJ) { mark(g[t + M_TARGET], m); mark(g[t + M_TRACER], m); } }
  for (var i = 0; i < 4; i++) { mark(g[plofs(i) + P_ATTACKER], m); mark(g[plofs(i) + P_MO], m); }
  for (var i = 0; i < g[G_NUMSEC]; i++) { mark(g[g[G_SECS] + i * CS + C_SNDTGT], m); }
  mark(g[G_TMTHING], m); mark(g[G_LTARGET], m);
  var n = 0; var c = 0;
  for (var i = POOLN - 1; i > 0; i--) { let p = POOL + i * MOS; if (g[p] == 0 && g[p + M_INLIST] == 0 && g[p + M_MARK] != m) { g[p + 1] = n; n = p; c++; } }
  g[G_FREE] = n; g[G_NFREE] = c;
}
fn unlist(t: i32) {     // out of the order of creation; it keeps its own next
  let p = g[t + M_TPREV]; let n = g[t + M_TNEXT];
  if (p != 0) { g[p + M_TNEXT] = n; } else { g[G_HEAD] = n; }
  if (n != 0) { g[n + M_TPREV] = p; } else { g[G_TAIL] = p; }
  g[t + M_INLIST] = 0;
}
fn cell_of(x: i32, y: i32) -> i32 {
  let c = (x - g[G_BMX]) >> 23u; let r = (y - g[G_BMY]) >> 23u;
  if (c < 0 || r < 0 || c >= g[G_BMW] || r >= g[G_BMH]) { return -1; }
  let k = r * g[G_BMW] + c; return select(-1, k, k < g[G_BMMAX]);
}
fn unlink(mo: i32) {
  let fl = g[mo + M_FLAGS];
  if ((fl & MF_NOSECTOR) == 0) {
    let n = g[mo + M_SNEXT]; let p = g[mo + M_SPREV];
    if (n != 0) { g[n + M_SPREV] = p; } if (p != 0) { g[p + M_SNEXT] = n; } else { g[g[mo + M_SEC] + C_THINGS] = n; }
  }
  if ((fl & MF_NOBLOCKMAP) == 0) {
    let n = g[mo + M_BNEXT]; let p = g[mo + M_BPREV];
    if (n != 0) { g[n + M_BPREV] = p; }
    if (p != 0) { g[p + M_BNEXT] = n; } else { let k = cell_of(g[mo + M_X], g[mo + M_Y]); if (k >= 0) { g[g[G_BLINKS] + k] = n; } }
  }
}
fn linkmo(mo: i32) {
  let ss = subsec_at(g[mo + M_X], g[mo + M_Y]); let s = g[ss]; g[mo + M_SSEC] = ss; g[mo + M_SEC] = s; let fl = g[mo + M_FLAGS];
  if ((fl & MF_NOSECTOR) == 0) { let h = g[s + C_THINGS]; g[mo + M_SPREV] = 0; g[mo + M_SNEXT] = h; if (h != 0) { g[h + M_SPREV] = mo; } g[s + C_THINGS] = mo; }
  if ((fl & MF_NOBLOCKMAP) == 0) {
    let k = cell_of(g[mo + M_X], g[mo + M_Y]); g[mo + M_BPREV] = 0; g[mo + M_BNEXT] = 0;
    if (k >= 0) { let q = g[G_BLINKS] + k; let h = g[q]; g[mo + M_BNEXT] = h; if (h != 0) { g[h + M_BPREV] = mo; } g[q] = mo; }
  }
}
fn is_monster(mo: i32) -> bool { return (ti(g[mo + M_TYPE], TI_FLAGS) & MF_COUNTKILL) != 0 || g[mo + M_TYPE] == MT_LOST_SOUL; }
fn setst(mo: i32, s: i32) { let p = T_STATES + s * 8; g[mo + M_STATE] = s; g[mo + M_TICS] = g[p + 2]; g[mo + M_SPRITE] = g[p]; g[mo + M_FRAME] = g[p + 1]; }
const ONFLOOR = IMIN; const ONCEIL = IMAX;
fn spawn(x: i32, y: i32, z: i32, t: i32) -> i32 {
  let mo = alloc(K_MOBJ); let p = T_THINGS + t * TIS;
  g[mo + M_TYPE] = t; g[mo + M_X] = x; g[mo + M_Y] = y; g[mo + M_RADIUS] = g[p + TI_RADIUS]; g[mo + M_HEIGHT] = g[p + TI_HEIGHT]; g[mo + M_FLAGS] = g[p + TI_FLAGS]; g[mo + M_HEALTH] = g[p + TI_HEALTH];
  if (g[G_SKILL] != 4) { g[mo + M_REACT] = g[p + TI_REACT]; }
  g[mo + M_LOOK] = rnd() % 4; setst(mo, g[p + TI_SPAWN]); linkmo(mo);
  let s = g[mo + M_SEC]; let fz = g[s + C_FLOOR]; let cz = g[s + C_CEIL]; g[mo + M_FLOORZ] = fz; g[mo + M_CEILZ] = cz;
  var zz = z; if (z == ONFLOOR) { zz = fz; } if (z == ONCEIL) { zz = cz - g[p + TI_HEIGHT]; }
  g[mo + M_Z] = zz; g[mo + M_PX] = x; g[mo + M_PY] = y; g[mo + M_PZ] = zz;
  if (is_monster(mo)) { g[G_LEFT] += 1; }
  g[G_SEED] += 1; g[mo + M_SEED] = g[G_SEED];
  return mo;
}
fn shorten(mo: i32, m: i32) { g[mo + M_TICS] = max(1, g[mo + M_TICS] - (rnd() & m)); }
fn remove(mo: i32) {
  if (g[mo] == 0) { return; }
  let fl = g[mo + M_FLAGS]; let t = g[mo + M_TYPE];
  if ((fl & MF_SPECIAL) != 0 && (fl & MF_DROPPED) == 0 && t != MT_INVULNERABILITY && t != MT_PARTIAL_INVISIBILITY) {
    let h = g[G_IQH]; let q = IQ0 + h * 4; g[q] = g[mo + M_SPX]; g[q + 1] = g[mo + M_SPY]; g[q + 2] = g[mo + M_SPANG] | (g[mo + M_SPTYPE] << 16u); g[q + 3] = clock;
    g[G_IQH] = (h + 1) & 127; if (g[G_IQH] == g[G_IQT]) { g[G_IQT] = (g[G_IQT] + 1) & 127; }
  }
  if (is_monster(mo) && (fl & MF_SURR) == 0) { g[G_LEFT] -= 1; }
  unlink(mo); if (g[G_SNDN] >= 0) { snd_at(mo, 0, 0, 0); } g[mo] = 0;
}
// ---- paint
fn sq_index(x: i32, y: i32) -> i32 {
  let c = (x >> 20u) - g[G_SQX]; let r = (y >> 20u) - g[G_SQY];
  if (c < 0 || r < 0 || c >= g[G_SQW] || r >= g[G_SQH]) { return -1; }
  return r * g[G_SQW] + c;
}
fn sq_at(x: i32, y: i32) -> i32 { let k = sq_index(x, y); if (k < 0) { return 0; } return (g[g[G_SQ] + (k >> 4u)] >> (u32(k & 15) * 2u)) & 3; }
// lines that stop paint: without a back side or with an opening of 0 or less
fn stops_paint(l: i32) -> bool { let b = g[l + L_BS]; if (b == 0) { return true; } let f = g[l + L_FS]; return min(g[f + C_CEIL], g[b + C_CEIL]) <= max(g[f + C_FLOOR], g[b + C_FLOOR]); }
fn crosses(l: i32, x: i32, y: i32, tx: i32, ty: i32) -> bool {
  let x1 = g[l]; let y1 = g[l + 1]; let x2 = g[l + 2]; let y2 = g[l + 3];
  return leftof(x, y, tx - x, ty - y, x1, y1) != leftof(x, y, tx - x, ty - y, x2, y2) && leftof(x1, y1, x2 - x1, y2 - y1, x, y) != leftof(x1, y1, x2 - x1, y2 - y1, tx, ty);
}
// collects the stopping lines that touch a box into SCRATCH; returns their number
fn gather(x0: i32, y0: i32, x1: i32, y1: i32) -> i32 {
  var n = 0; let v = g[G_VALID] + 1; g[G_VALID] = v; let w = g[G_BMW]; let h = g[G_BMH];
  let c0 = max(0, (x0 - g[G_BMX]) >> 23u); let c1 = min(w - 1, (x1 - g[G_BMX]) >> 23u); let r0 = max(0, (y0 - g[G_BMY]) >> 23u); let r1 = min(h - 1, (y1 - g[G_BMY]) >> 23u);
  for (var r = r0; r <= r1; r++) { for (var c = c0; c <= c1; c++) {
    var p = g[G_BMAP] + g[g[G_BMAP] + 4 + r * w + c];
    for (; g[p] != -1; p++) {
      let l = g[G_LINES] + g[p] * LS; fuel--; if (g[l + L_VALID] == v) { continue; } g[l + L_VALID] = v;
      if (g[l + L_RIGHT] < x0 || g[l + L_LEFT] > x1 || g[l + L_TOP] < y0 || g[l + L_BOT] > y1 || !stops_paint(l)) { continue; }
      if (n < 2000) { g[SCRATCH + n] = l; n++; }
    } } }
  return n;
}
fn add_point(p: i32) {
  if (g[G_EDITION] == 0 || g[p + P_METER] >= 100) { return; }
  g[p + P_POINTS] += 1;
  if (g[p + P_POINTS] >= 40) { g[p + P_POINTS] = 0; g[p + P_METER] += 1; if (g[p + P_METER] == 100) { message(p, TX_V_STORM_READY); } }
}
// A splat at x, y with a radius in units. side 1 yours 2 theirs; pl: the player who gets the points, or 0
fn splat(x: i32, y: i32, r: i32, side: i32, p: i32) {
  let rr = r * U; let n = gather(x - rr, y - rr, x + rr, y + rr); let w = g[G_SQW];
  let c0 = max(0, ((x - rr) >> 20u) - g[G_SQX]); let c1 = min(w - 1, ((x + rr) >> 20u) - g[G_SQX]); let r0 = max(0, ((y - rr) >> 20u) - g[G_SQY]); let r1 = min(g[G_SQH] - 1, ((y + rr) >> 20u) - g[G_SQY]);
  for (var j = r0; j <= r1; j++) { let my = ((j + g[G_SQY]) * 16 + 8) * U;
    for (var i = c0; i <= c1; i++) {
      let mx = ((i + g[G_SQX]) * 16 + 8) * U; let k = j * w + i; fuel--;
      if (((g[g[G_SQIN] + (k >> 5u)] >> (u32(k) & 31u)) & 1) == 0) { continue; }
      let q = g[G_SQ] + (k >> 4u); let s = u32(k & 15) * 2u; let old = (g[q] >> s) & 3; if (old == side) { continue; }
      let dx = mx - x; let dy = my - y; let a = mul64(dx, dx); let b = mul64(dy, dy); let lo = a.x + b.x; let hi = a.y + b.y + select(0u, 1u, lo < a.x);
      if (hi > u32(r * r) || (hi == u32(r * r) && lo != 0u)) { continue; }
      var ok = true; for (var t = 0; t < n; t++) { if (crosses(g[SCRATCH + t], x, y, mx, my)) { ok = false; break; } }
      if (!ok) { continue; }
      g[q] = (g[q] & ~(3 << s)) | (side << s);
      if (old == 1) { g[G_NY] -= 1; } if (old == 2) { g[G_NT] -= 1; }
      if (side == 1) { g[G_NY] += 1; if (p != 0) { add_point(p); } } else { g[G_NT] += 1; }
    } }
}
// the newest 512 splats on walls, only for the eye: line, side, along, height, radius, colour, relative to, next of this line
fn wallmark(l: i32, x: i32, y: i32, z: i32, r: i32, side: i32) {
  let n = g[G_WMN]; let w = WMARK + (n & 511) * 8; g[G_WMN] = n + 1;
  if (n >= 512) { // the oldest leaves the list of its line
    var at = g[w] + L_SPLAT; for (var i = 0; i < 512; i++) { if (g[at] == 0) { break; } if (g[at] == w) { g[at] = g[w + 7]; break; } at = g[at] + 7; }
  }
  let s = line_side(x, y, l); let f = g[l + L_FS + s]; let b = g[l + L_FS + (s ^ 1)];
  // what moves with it: 0 nothing, 1 the ceiling behind (upper part), 2 the floor behind (lower part)
  var rel = 0; if (b != 0) { if (z >= g[b + C_CEIL]) { rel = 1; } else if (z <= g[b + C_FLOOR]) { rel = 2; } }
  var zz = z; if (rel == 1) { zz -= g[b + C_CEIL]; } if (rel == 2) { zz -= g[b + C_FLOOR]; }
  g[w] = l; g[w + 1] = s; g[w + 2] = adist(x - g[l], y - g[l + 1]); 
  let ln = sqrt(pow(f32(g[l + L_DX]) / 65536.0, 2.0) + pow(f32(g[l + L_DY]) / 65536.0, 2.0));
  g[w + 2] = i32((f32(x - g[l]) / 65536.0 * f32(g[l + L_DX]) / 65536.0 + f32(y - g[l + 1]) / 65536.0 * f32(g[l + L_DY]) / 65536.0) / max(ln, 1.0));
  g[w + 3] = zz >> 16u; g[w + 4] = min(r, 64) | (side << 8u) | (rel << 12u) | ((n & 0xffff) << 16u);
  g[w + 5] = clock; g[w + 7] = g[l + L_SPLAT]; g[l + L_SPLAT] = w;
}
// ---- sight (chapter 05 §13)
fn ssd(x: i32, y: i32, lx: i32, ly: i32, dx: i32, dy: i32) -> i32 {
  if (dx == 0) { if (x == lx) { return 2; } if (x <= lx) { return select(0, 1, dy > 0); } return select(0, 1, dy < 0); }
  if (dy == 0) { if (x == ly) { return 2; } if (y <= ly) { return select(0, 1, dx < 0); } return select(0, 1, dx > 0); }
  let a = (dy >> 16u) * ((x - lx) >> 16u); let b = ((y - ly) >> 16u) * (dx >> 16u);
  if (b < a) { return 0; } return select(1, 2, a == b);
}
fn cross_frac(x: i32, y: i32, p: i32, q: i32, u: i32, v: i32, r: i32, s: i32) -> i32 {
  let den = mul(s >> 8u, p) - mul(r >> 8u, q); if (den == 0) { return 0; }
  return div(mul((u - x) >> 8u, s) + mul((y - v) >> 8u, r), den);
}
fn rejected(a: i32, b: i32) -> bool {
  let n = a * g[G_NUMSEC] + b; let k = n >> 3u; var v = 0; let len = g[G_REJLEN];
  if (k < len) { v = wb(g[G_REJPOS] + k); }
  else { let m = k - len; var w = 0; if (m < 4) { w = 4 * g[G_TOTLL] + 24; } else if (m >= 8 && m < 12) { w = 50; } else if (m >= 12 && m < 16) { w = 0x1d4a11; } v = (w >> (u32(m & 3) * 8u)) & 255; }
  return ((v >> (u32(n) & 7u)) & 1) != 0;
}
fn sight(v: i32, t: i32) -> bool {
  if (rejected(g[g[v + M_SEC] + C_NUM], g[g[t + M_SEC] + C_NUM])) { return false; }
  let eye = g[v + M_Z] + g[v + M_HEIGHT] - (g[v + M_HEIGHT] >> 2u); var bot = g[t + M_Z] - eye; var top = bot + g[t + M_HEIGHT];
  let x = g[v + M_X]; let y = g[v + M_Y]; let x2 = g[t + M_X]; let y2 = g[t + M_Y]; let dx = x2 - x; let dy = y2 - y;
  let vc = g[G_VALID] + 1; g[G_VALID] = vc; let nb = g[G_NODES];
  var st: array<i32, 96>; var n = 1; st[0] = select(g[G_NUMNODES] - 1, 0x8000, g[G_NUMNODES] == 0);
  while (n > 0) {
    n--; let k = st[n]; fuel--;
    if ((k & 0x8000) == 0) {
      let p = nb + k * NS; let lx = g[p]; let ly = g[p + 1]; let ldx = g[p + 2]; let ldy = g[p + 3];
      var s = ssd(x, y, lx, ly, ldx, ldy); if (s == 2) { s = 0; }
      if (s != ssd(x2, y2, lx, ly, ldx, ldy) && n < 94) { st[n] = g[p + N_C0 + (s ^ 1)]; n++; }
      st[n] = g[p + N_C0 + s]; n++; continue;
    }
    let ss = g[G_SSECS] + (k & 0x7fff) * 3; let first = g[ss + 2]; let c = g[ss + 1];
    for (var i = 0; i < c; i++) {
      let l = g[g[G_SEGS] + (first + i) * ES + E_LINE]; if (g[l + L_VALID] == vc) { continue; } g[l + L_VALID] = vc;
      let lx = g[l]; let ly = g[l + 1]; let ldx = g[l + L_DX]; let ldy = g[l + L_DY];
      if (ssd(lx, ly, x, y, dx, dy) == ssd(g[l + 2], g[l + 3], x, y, dx, dy)) { continue; }
      if (ssd(x, y, lx, ly, ldx, ldy) == ssd(x2, y2, lx, ly, ldx, ldy)) { continue; }
      let b = g[l + L_BS]; if (b == 0 || (g[l + L_FLAGS] & 4) == 0) { return false; }
      let f = g[l + L_FS]; let ff = g[f + C_FLOOR]; let bf = g[b + C_FLOOR]; let fc = g[f + C_CEIL]; let bc = g[b + C_CEIL];
      if (ff == bf && fc == bc) { continue; }
      let ot = min(fc, bc); let ob = max(ff, bf); if (ob >= ot) { return false; }
      let fr = cross_frac(x, y, dx, dy, lx, ly, ldx, ldy);
      if (ff != bf) { bot = max(bot, div(ob - eye, fr)); }
      if (fc != bc) { top = min(top, div(ot - eye, fr)); }
      if (top <= bot) { return false; }
    }
  }
  return true;
}
// does a monster see it? A player who dives is hidden from 128 units on (variant §5)
fn cansee(m: i32, t: i32) -> bool {
  let p = pl_of(t); if (p != 0 && g[p + P_DIVE] != 0 && adist(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]) >= 128 * U) { return false; }
  return sight(m, t);
}
// ---- openings and traces (chapter 05 §1.5, §7)
fn opening(l: i32) {
  let b = g[l + L_BS]; if (b == 0) { g[G_OPRANGE] = 0; return; }
  let f = g[l + L_FS]; let t = min(g[f + C_CEIL], g[b + C_CEIL]); let ff = g[f + C_FLOOR]; let bf = g[b + C_FLOOR];
  g[G_OPTOP] = t; g[G_OPBOT] = max(ff, bf); g[G_OPLOW] = min(ff, bf); g[G_OPRANGE] = t - max(ff, bf);
}
fn add_crossing(fr: i32, what: i32, kind: i32) {
  let n = g[G_NICPT] + 1; g[G_NICPT] = n;
  if (n <= 1360) { let q = ICPT + (n - 1) * 3; g[q] = fr; g[q + 1] = what; g[q + 2] = kind; }
  if (n > 130 && n < 151) {            // chapter 05 §14.2
    let lo = (fr << 16u) >> 16u; let hi = fr >> 16u;
    switch (n) {
      case 131: { g[G_OPBOT] = kind; }
      case 143: { g[G_BSLOPE] = kind; }
      case 145: { g[PL + P_SA] = lo; g[PL + PLS + P_SX] = 0; }
      case 146: { g[PL + 2 * PLS + P_SX] = kind; g[PL + 2 * PLS + P_SY] = 0; }
      case 147: { g[PL + 3 * PLS + P_SX] = hi; g[PL + 3 * PLS + P_SY] = kind; g[PL + 3 * PLS + P_SA] = 0; }
      case 148: { g[G_BMW] = kind; }
      case 149: { g[G_BMX] = fr; g[G_BMY] = kind; }
      case 150: { g[G_BMH] = fr; }
      default: {}
    }
  }
}
fn trace(ax: i32, ay: i32, bx: i32, by: i32, things: bool) {
  var x1 = ax; var y1 = ay; g[G_NICPT] = 0; let vc = g[G_VALID] + 1; g[G_VALID] = vc;
  if (((x1 - g[G_BMX]) & 0x7fffff) == 0) { x1 += U; } if (((y1 - g[G_BMY]) & 0x7fffff) == 0) { y1 += U; }
  let dx = bx - x1; let dy = by - y1; g[G_TRX] = x1; g[G_TRY] = y1; g[G_TRDX] = dx; g[G_TRDY] = dy;
  let ox = x1 - g[G_BMX]; let oy = y1 - g[G_BMY]; let ex = bx - g[G_BMX]; let ey = by - g[G_BMY];
  var mx = ox >> 23u; var my = oy >> 23u; let tx = ex >> 23u; let ty = ey >> 23u; var sx = 0; var sy = 0; var xp = U; var yp = U; var ystep = 256 * U; var xstep = 256 * U;
  if (tx != mx) { let f = (ox >> 7u) & 65535; sx = select(-1, 1, tx > mx); xp = select(f, U - f, tx > mx); ystep = div(ey - oy, abs(ex - ox)); }
  if (ty != my) { let f = (oy >> 7u) & 65535; sy = select(-1, 1, ty > my); yp = select(f, U - f, ty > my); xstep = div(ex - ox, abs(ey - oy)); }
  var yi = (oy >> 7u) + mul(xp, ystep); var xi = (ox >> 7u) + mul(yp, xstep);
  let long = dx > 16 * U || dy > 16 * U || dx < -16 * U || dy < -16 * U; let pos = (dx ^ dy) > 0;
  for (var c = 0; c < 64; c++) {
    fuel--;
    if (mx >= 0 && my >= 0 && mx < g[G_BMW] && my < g[G_BMH]) {
      let k = my * g[G_BMW] + mx; var p = g[G_BMAP] + g[g[G_BMAP] + 4 + k];
      for (; g[p] != -1; p++) {
        let l = g[G_LINES] + g[p] * LS; if (g[l + L_VALID] == vc) { continue; } g[l + L_VALID] = vc;
        let lx = g[l]; let ly = g[l + 1]; let lx2 = g[l + 2]; let ly2 = g[l + 3];
        if (long) { if (div_side(lx, ly, x1, y1, dx, dy) == div_side(lx2, ly2, x1, y1, dx, dy)) { continue; } }
        else { if (line_side(x1, y1, l) == line_side(x1 + dx, y1 + dy, l)) { continue; } }
        let f = cross_frac(x1, y1, dx, dy, lx, ly, lx2 - lx, ly2 - ly); if (f >= 0) { add_crossing(f, l, 1); }
      }
      if (things) { for (var t = g[g[G_BLINKS] + k]; t != 0; t = g[t + M_BNEXT]) {
        let r = g[t + M_RADIUS]; let cx = g[t + M_X]; let cy = g[t + M_Y]; let qx = cx - r; let wx = cx + r; let qy = select(cy - r, cy + r, pos); let wy = select(cy + r, cy - r, pos);
        if (div_side(qx, qy, x1, y1, dx, dy) == div_side(wx, wy, x1, y1, dx, dy)) { continue; }
        let f = cross_frac(x1, y1, dx, dy, qx, qy, wx - qx, wy - qy); if (f >= 0) { add_crossing(f, t, 0); }
      } }
    }
    if (mx == tx && my == ty) { break; }
    if ((yi >> 16u) == my) { yi += ystep; mx += sx; } else if ((xi >> 16u) == mx) { xi += xstep; my += sy; }
  }
}
var<private> ifrac: i32; var<private> iwhat: i32; var<private> ikind: i32;
fn next_crossing(limit: i32) -> bool {  // the nearest one left
  let n = min(g[G_NICPT], 1360); var best = IMAX; var at = -1;
  for (var i = 0; i < n; i++) { let f = g[ICPT + i * 3]; if (f < best) { best = f; at = i; } }
  if (at < 0 || best > limit) { return false; }
  let q = ICPT + at * 3; ifrac = best; iwhat = g[q + 1]; ikind = g[q + 2]; g[q] = IMAX; return true;
}

// Moving, touching, sliding, aiming, shots, blasts, squeezing (chapters 04 and 05)
const NOCREDIT = 1;
fn sky_ceiling(s: i32) -> bool { return g[s + C_CPIC] == g[G_SKYFLAT]; }
// splat where something explodes: radius and side by type (variant §3.1, §4.2)
fn explosion_paint(mo: i32) {
  let o = g[mo + M_TARGET]; let p = select(0, pl_of(o), o != 0); var r = 0; var side = 2; var pts = 0;
  switch (g[mo + M_TYPE]) {
    case MT_ROCKET: { r = 128; if (p != 0) { side = 1; pts = p; } else if (o == 0) { r = 0; } }
    case MT_PLASMA_SHOT: { r = 40; side = 1; pts = p; }
    case MT_BFG_SHOT: { r = 192; side = 1; }
    case MT_IMP_SHOT, MT_CACODEMON_SHOT: { r = 32; }
    case MT_BARON_SHOT, MT_REVENANT_MISSILE: { r = 40; }
    case MT_ARACHNOTRON_SHOT: { r = 24; }
    case MT_MANCUBUS_SHOT: { r = 56; }
    default: {}
  }
  if (r == 0) { return; }
  push5(OP_SPLAT, g[mo + M_X], g[mo + M_Y], r, side, pts);
  let l = g[G_HITLINE]; if (l != 0) { wallmark(l, g[mo + M_X], g[mo + M_Y], g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u), r, side); }
}
fn puff(x: i32, y: i32, z: i32) {
  let zz = z + (subr() << 10u); let t = spawn(x, y, zz, MT_BULLET_PUFF); g[t + M_MZ] = U; shorten(t, 3); if (g[G_RANGE] == 64 * U) { setst(t, 95); }
}
fn blood(x: i32, y: i32, z: i32, dmg: i32, side: i32) {
  let zz = z + (subr() << 10u); let t = spawn(x, y, zz, MT_BLOOD); g[t + M_MZ] = 2 * U; shorten(t, 3); g[t + M_SPOPT] = side;
  if (dmg <= 12 && dmg >= 9) { setst(t, 91); } else if (dmg < 9) { setst(t, 92); }
}
fn vertical(mo: i32) {
  var z = g[mo + M_Z]; let fl = g[mo + M_FLAGS]; let p = pl_of(mo); var fz = g[mo + M_FLOORZ]; var mz = g[mo + M_MZ]; let tg = g[mo + M_TARGET];
  if (p != 0 && z < fz) { g[p + P_VH] -= fz - z; g[p + P_DVH] = (41 * U - g[p + P_VH]) >> 3u; }
  z += mz;
  if ((fl & MF_FLOAT) != 0 && tg != 0 && (fl & (MF_SKULLFLY | MF_INFLOAT)) == 0) {
    let d = adist(g[mo + M_X] - g[tg + M_X], g[mo + M_Y] - g[tg + M_Y]); let gap = g[tg + M_Z] + (g[mo + M_HEIGHT] >> 1u) - z;
    if (gap < 0 && d < -(gap * 3)) { z -= 4 * U; } else if (gap > 0 && d < gap * 3) { z += 4 * U; }
  }
  var boom = false;
  if (z <= fz) {
    let ult = g[G_EDITION] == 2;
    if (ult && (fl & MF_SKULLFLY) != 0) { mz = -mz; }
    if (mz < 0) { if (p != 0 && mz < -8 * U) { g[p + P_DVH] = mz >> 3u; g[mo + M_Z] = z; snd(mo, sfx_oof); } mz = 0; }
    z = fz;
    if (!ult && (fl & MF_SKULLFLY) != 0) { mz = -mz; }
    if ((fl & MF_MISSILE) != 0 && (fl & MF_NOCLIP) == 0) { boom = true; }
  } else if ((fl & MF_NOGRAVITY) == 0) { if (mz == 0) { mz = -2 * U; } else { mz -= U; } }
  if (!boom && z + g[mo + M_HEIGHT] > g[mo + M_CEILZ]) {
    if (mz > 0) { mz = 0; }
    z = g[mo + M_CEILZ] - g[mo + M_HEIGHT];
    if ((fl & MF_SKULLFLY) != 0) { mz = -mz; }
    if ((fl & MF_MISSILE) != 0 && (fl & MF_NOCLIP) == 0) { boom = true; }
  }
  g[mo + M_Z] = z; g[mo + M_MZ] = mz;
  if (boom) { g[G_HITLINE] = 0; push(OP_EXPLODE, mo, 0, 0); }
}
// step 3 and 4 of the position check; answers 0 blocked 1 free
fn check_lines(mo: i32, x: i32, y: i32) -> i32 {
  let r = g[mo + M_RADIUS]; var top = y + r; var bot = y - r; var left = x - r; var right = x + r; let vc = g[G_VALID] + 1; g[G_VALID] = vc;
  let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY]; let pl = g[mo + M_PLAYER]; let mis = (g[mo + M_FLAGS] & MF_MISSILE) != 0;
  let c0 = (left - ox) >> 23u; let c1 = (right - ox) >> 23u; let r0 = (bot - oy) >> 23u; let r1 = (top - oy) >> 23u;
  for (var c = c0; c <= c1; c++) { for (var q = r0; q <= r1; q++) {
    if (c < 0 || q < 0 || c >= w || q >= h) { continue; }
    var p = g[G_BMAP] + g[g[G_BMAP] + 4 + q * w + c];
    for (; g[p] != -1; p++) {
      let l = g[G_LINES] + g[p] * LS; fuel--; if (g[l + L_VALID] == vc) { continue; } g[l + L_VALID] = vc;
      if (right <= g[l + L_LEFT] || left >= g[l + L_RIGHT] || top <= g[l + L_BOT] || bot >= g[l + L_TOP]) { continue; }
      let sl = g[l + L_SLOPE];
      if (sl == 2) { if (line_side(left, top, l) == line_side(right, bot, l)) { continue; } }
      else if (sl == 3) { if (line_side(right, top, l) == line_side(left, bot, l)) { continue; } }
      else if (sl == 0) { let a = top > g[l + 1]; let b = bot > g[l + 1]; if (a == b) { continue; } }
      else { let a = left < g[l]; let b = right < g[l]; if (a == b) { continue; } }
      if (g[l + L_BS] == 0) { g[G_HITLINE] = l; return 0; }
      if (!mis) { let fl = g[l + L_FLAGS]; if ((fl & 1) != 0 || (pl == 0 && (fl & 2) != 0)) { return 0; } }
      opening(l); g[G_HITLINE] = l;
      if (g[G_OPTOP] < g[G_TMCEIL]) { g[G_TMCEIL] = g[G_OPTOP]; g[G_CEILLINE] = l; }
      g[G_TMFLOOR] = max(g[G_TMFLOOR], g[G_OPBOT]); g[G_TMDROP] = min(g[G_TMDROP], g[G_OPLOW]);
      if (g[l + L_SPECIAL] != 0) {
        let n = g[G_NSPEC]; if (n < 500) { g[SPECHIT + n] = l; g[G_NSPEC] = n + 1; }
        if (n >= 8) { let v = 0x1c09c98 + g[l + L_NUM] * 62; if (n == 8) { top = v; } if (n == 9) { bot = v; } if (n == 10) { left = v; } if (n == 11) { right = v; }
          if (n == 12) { g[G_CRUSH] = 1; } if (n == 13) { g[G_NOFIT] = 0; } }
      }
    }
  } }
  return 1;
}
fn place_check(mo: i32, x: i32, y: i32) {     // step 1
  g[G_TMTHING] = mo; let s = g[subsec_at(x, y)]; g[G_CEILLINE] = 0; let f = g[s + C_FLOOR]; g[G_TMFLOOR] = f; g[G_TMDROP] = f; g[G_TMCEIL] = g[s + C_CEIL]; g[G_NSPEC] = 0;
}
fn step_move1(op: i32) {
  switch (op) {
    case OP_SETR: { R = A; }
    case OP_REMOVE: { remove(A); }
    case OP_SPLAT: { splat(A, B, C, D, E); }
    case OP_STATE: {      // chapter 04 §2
      let mo = A; var s = B;
      for (var i = 0; i < 1000; i++) {
        if (s == 0) { remove(mo); return; }
        setst(mo, s); let act = stf(s, 3);
        if (act != 0) { push(OP_STATE2, mo, s, 0); push(act, mo, 0, 0); return; }
        if (g[mo + M_TICS] != 0) { return; }
        s = stf(s, 4);
      }
      g[G_FATAL] = 5;
    }
    case OP_STATE2: { if (g[A + M_TICS] == 0) { push(OP_STATE, A, stf(B, 4), 0); } }
    // ---- an object's turn
    case OP_XY: {
      let mo = A; var mx = g[mo + M_MX]; var my = g[mo + M_MY];
      if (mx == 0 && my == 0) { g[mo + M_FLAGS] &= ~MF_SKULLFLY; g[mo + M_MZ] = 0; push(OP_STATE, mo, ti(g[mo + M_TYPE], TI_SPAWN), 0); return; }
      mx = clamp(mx, -30 * U, 30 * U); my = clamp(my, -30 * U, 30 * U); g[mo + M_MX] = mx; g[mo + M_MY] = my;
      let p = g[mo + M_PLAYER]; push(OP_XYEND, mo, p, 0);
      if (mx > 15 * U || my > 15 * U || (p != 0 && (mx < -15 * U || my < -15 * U))) { push(OP_XYSTEP, mo, mx >> 1u, my >> 1u); mx /= 2; my /= 2; }
      push(OP_XYSTEP, mo, mx, my);
    }
    case OP_XYSTEP: { if (g[A] == 0) { return; } push(OP_XYSTEP2, A, 0, 0); push(OP_TRYMOVE, A, g[A + M_X] + B, g[A + M_Y] + C); }
    case OP_XYSTEP2: {
      if (R != 0) { return; }
      let mo = A;
      if (g[mo + M_PLAYER] != 0) { push(OP_SLIDE, mo, 0, 0); return; }
      if ((g[mo + M_FLAGS] & MF_MISSILE) != 0) {
        let l = g[G_CEILLINE]; if (l != 0 && g[l + L_BS] != 0 && sky_ceiling(g[l + L_BS])) { remove(mo); return; }
        push(OP_EXPLODE, mo, 0, 0); return;
      }
      g[mo + M_MX] = 0; g[mo + M_MY] = 0;
    }
    case OP_XYEND: {
      let mo = A; if (g[mo] == 0) { return; } let fl = g[mo + M_FLAGS];
      if ((fl & (MF_MISSILE | MF_SKULLFLY)) != 0 || g[mo + M_Z] > g[mo + M_FLOORZ]) { return; }
      let mx = g[mo + M_MX]; let my = g[mo + M_MY]; let q = U / 4;
      if ((fl & MF_CORPSE) != 0 && (mx > q || mx < -q || my > q || my < -q) && g[mo + M_FLOORZ] != g[g[mo + M_SEC] + C_FLOOR]) { return; }
      let p = select(0, plofs(B - 1), B != 0);
      if (mx > -0x1000 && mx < 0x1000 && my > -0x1000 && my < 0x1000 && (p == 0 || (g[p + P_CF] == 0 && g[p + P_CS] == 0))) {
        if (p != 0) { let b = g[p + P_MO]; let s = g[b + M_STATE]; if (s >= 150 && s <= 153) { setst(b, 149); } }
        g[mo + M_MX] = 0; g[mo + M_MY] = 0;
      } else { g[mo + M_MX] = mul(mx, 0xe800); g[mo + M_MY] = mul(my, 0xe800); }
    }
    case OP_MOBJZ: {
      let mo = A; if (g[mo] == 0) { return; }
      push(OP_MOBJANIM, mo, 0, 0);
      if (g[mo + M_Z] != g[mo + M_FLOORZ] || g[mo + M_MZ] != 0) { push(OP_VERT, mo, 0, 0); }
      if ((g[mo + M_FLAGS] & MF_MISSILE) != 0) {     // paint under a flying shot
        let t = g[mo + M_TYPE]; let o = g[mo + M_TARGET];
        if (t == MT_PLASMA_SHOT) { push5(OP_SPLAT, g[mo + M_X], g[mo + M_Y], 16, 1, select(0, pl_of(o), o != 0)); }
        if (t == MT_BFG_SHOT) { push5(OP_SPLAT, g[mo + M_X], g[mo + M_Y], 48, 1, 0); }
      }
    }
    case OP_VERT: { vertical(A); }
    case OP_MOBJANIM: {
      let mo = A; if (g[mo] == 0) { return; }
      if (g[mo + M_TICS] != -1) { let t = g[mo + M_TICS] - 1; g[mo + M_TICS] = t; if (t == 0) { push(OP_STATE, mo, stf(g[mo + M_STATE], 4), 0); } return; }
      if ((g[mo + M_FLAGS] & MF_COUNTKILL) == 0 || (g[mo + M_FLAGS] & MF_SURR) != 0 || g[G_RESPAWN] == 0) { return; }
      g[mo + M_COUNT] += 1; if (g[mo + M_COUNT] < 420 || (clock & 31) != 0) { return; } if (rnd() > 4) { return; }
      push(OP_COMEBACK, mo, 0, 0); push(OP_CHECKPOS, mo, g[mo + M_SPX] << 16u, g[mo + M_SPY] << 16u);
    }
    case OP_COMEBACK: {   // chapter 04 §8.1
      if (R == 0) { return; }
      let mo = A; let x = g[mo + M_SPX] << 16u; let y = g[mo + M_SPY] << 16u;
      let f1 = spawn(g[mo + M_X], g[mo + M_Y], g[g[mo + M_SEC] + C_FLOOR], MT_TELEPORT_FOG); snd(f1, sfx_telept);
      let s = g[subsec_at(x, y)]; let f2 = spawn(x, y, g[s + C_FLOOR], MT_TELEPORT_FOG); snd(f2, sfx_telept);
      let t = g[mo + M_TYPE]; let n = spawn(x, y, select(ONFLOOR, ONCEIL, (ti(t, TI_FLAGS) & MF_SPAWNCEILING) != 0), t);
      for (var i = M_SPX; i <= M_SPOPT; i++) { g[n + i] = g[mo + i]; }
      g[n + M_ANG] = ANG45 * (g[mo + M_SPANG] / 45); if ((g[mo + M_SPOPT] & 8) != 0) { g[n + M_FLAGS] |= MF_AMBUSH; }
      g[n + M_REACT] = 18; remove(mo);
    }
    default: {}
  }
}
fn step_move2(op: i32) {
  switch (op) {
    case OP_EXPLODE: {    // chapter 04 §6.1
      let mo = A; g[mo + M_MX] = 0; g[mo + M_MY] = 0; g[mo + M_MZ] = 0;
      push(OP_EXPLODE2, mo, 0, 0); push(OP_STATE, mo, ti(g[mo + M_TYPE], TI_DEATH), 0); explosion_paint(mo);
    }
    case OP_EXPLODE2: { shorten(A, 3); g[A + M_FLAGS] &= ~MF_MISSILE; snd(A, ti(g[A + M_TYPE], TI_DEATHSND)); }
    // ---- moving
    case OP_TRYMOVE: { g[G_FLOATOK] = 0; push(OP_TRYMOVE2, A, B, C); push(OP_CHECKPOS, A, B, C); }
    case OP_TRYMOVE2: {
      if (R == 0) { return; }
      let mo = A; let fl = g[mo + M_FLAGS]; let tf = g[G_TMFLOOR]; let tc = g[G_TMCEIL]; R = 0;
      if ((fl & MF_NOCLIP) == 0) {
        let z = g[mo + M_Z]; let h = g[mo + M_HEIGHT];
        if (tc - tf < h) { return; } g[G_FLOATOK] = 1;
        if ((fl & MF_TELEPORT) == 0 && (tc - z < h || tf - z > 24 * U)) { return; }
        if ((fl & (MF_DROPOFF | MF_FLOAT)) == 0 && tf - g[G_TMDROP] > 24 * U) { return; }
      }
      let ox = g[mo + M_X]; let oy = g[mo + M_Y]; unlink(mo); g[mo + M_FLOORZ] = tf; g[mo + M_CEILZ] = tc; g[mo + M_X] = B; g[mo + M_Y] = C; linkmo(mo); R = 1;
      if ((fl & (MF_TELEPORT | MF_NOCLIP)) == 0) { if (g[G_NSPEC] > 0) { push(OP_XSPEC, mo, ox, oy); } else { g[G_NSPEC] = -1; } }
    }
    case OP_XSPEC: {      // touched lines, last to first
      for (var i = 0; i < 500; i++) {
        var n = g[G_NSPEC]; if (n <= 0) { g[G_NSPEC] = -1; R = 1; return; }
        n--; g[G_NSPEC] = n; let l = g[SPECHIT + n]; let os = line_side(B, C, l);
        if (line_side(g[A + M_X], g[A + M_Y], l) != os && g[l + L_SPECIAL] != 0) { push(OP_XSPEC, A, B, C); push(OP_CROSS, l, os, A); return; }
      }
    }
    case OP_CHECKPOS: {   // chapter 05 §3: A object, B C place
      let mo = A; let x = B; let y = C; let fl = g[mo + M_FLAGS]; place_check(mo, x, y); g[G_HITLINE] = 0;
      if ((fl & MF_NOCLIP) != 0) { R = 1; return; }
      let r = g[mo + M_RADIUS]; let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY];
      let c0 = (x - r - ox - 32 * U) >> 23u; let c1 = (x + r - ox + 32 * U) >> 23u; let r0 = (y - r - oy - 32 * U) >> 23u; let r1 = (y + r - oy + 32 * U) >> 23u;
      for (var c = c0; c <= c1; c++) { for (var q = r0; q <= r1; q++) {
        if (c < 0 || q < 0 || c >= w || q >= h) { continue; }
        var t = g[g[G_BLINKS] + q * w + c];
        for (; t != 0; t = g[t + M_BNEXT]) {
          fuel--; let tf = g[t + M_FLAGS]; if ((tf & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE)) == 0) { continue; }
          let bd = g[t + M_RADIUS] + r; if (abs(g[t + M_X] - x) >= bd || abs(g[t + M_Y] - y) >= bd || t == mo) { continue; }
          if ((fl & MF_SKULLFLY) != 0) {
            let dmg = (rnd() % 8 + 1) * ti(g[mo + M_TYPE], TI_DAMAGE);
            push(OP_SKULLEND, 0, 0, 0); push5(OP_DAMAGE, t, mo, mo, dmg, 0); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 32, 2, 0); return;
          }
          if ((fl & MF_MISSILE) != 0) {
            let z = g[mo + M_Z]; let tz = g[t + M_Z]; if (z > tz + g[t + M_HEIGHT] || z + g[mo + M_HEIGHT] < tz) { continue; }
            let o = g[mo + M_TARGET];
            if (o != 0) { let a = g[o + M_TYPE]; let b = g[t + M_TYPE];
              if (a == b || (a == MT_BARON && b == MT_HELL_KNIGHT) || (a == MT_HELL_KNIGHT && b == MT_BARON)) { if (t == o) { continue; } if (b != MT_PLAYER) { R = 0; return; } } }
            if ((tf & MF_SHOOTABLE) == 0) { if ((tf & MF_SOLID) != 0) { R = 0; return; } continue; }
            let dmg = (rnd() % 8 + 1) * ti(g[mo + M_TYPE], TI_DAMAGE);
            push(OP_SETR, 0, 0, 0); push5(OP_DAMAGE, t, mo, o, dmg, select(0, NOCREDIT, g[mo + M_TYPE] == MT_BFG_SHOT)); return;
          }
          if ((tf & MF_SPECIAL) != 0) { if ((fl & MF_PICKUP) != 0) { touch_item(t, mo); } if ((tf & MF_SOLID) != 0) { R = 0; return; } continue; }
          if ((tf & MF_SOLID) != 0) {
            if (g[t + M_PLAYER] != 0 && g[mo + M_PLAYER] != 0 && abs(g[t + M_X] - g[mo + M_X]) < bd && abs(g[t + M_Y] - g[mo + M_Y]) < bd) { continue; }
            R = 0; return;
          }
        }
      } }
      R = check_lines(mo, x, y);
    }
    case OP_SKULLEND: {   // the object of the last position check stops (chapter 05 §3.2)
      let t = g[G_TMTHING]; g[t + M_FLAGS] &= ~MF_SKULLFLY; g[t + M_MX] = 0; g[t + M_MY] = 0; g[t + M_MZ] = 0; push(OP_SETR, 0, 0, 0); push(OP_STATE, t, ti(g[t + M_TYPE], TI_SPAWN), 0);
    }
    // ---- teleport placement: A object B C place, D cell column E row F the object handled last
    case OP_TELEMOVE: { place_check(A, B, C); push7(OP_TELESCAN, A, B, C, IMIN, 0, 0, 0); }
    case OP_TELESCAN: {
      let mo = A; let r = g[mo + M_RADIUS]; let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY];
      let c0 = (B - r - ox - 32 * U) >> 23u; let c1 = (B + r - ox + 32 * U) >> 23u; let r0 = (C - r - oy - 32 * U) >> 23u; let r1 = (C + r - oy + 32 * U) >> 23u;
      var c = D; var q = E; var t = F; if (c == IMIN) { c = c0; q = r0; }
      for (; c <= c1; c++) { for (; q <= r1; q++) {
        if (c < 0 || q < 0 || c >= w || q >= h) { t = 0; continue; }
        if (t == 0) { t = g[g[G_BLINKS] + q * w + c]; } else { t = g[t + M_BNEXT]; }
        for (; t != 0; t = g[t + M_BNEXT]) {
          if ((g[t + M_FLAGS] & MF_SHOOTABLE) == 0 || t == mo) { continue; }
          let bd = g[t + M_RADIUS] + r; if (abs(g[t + M_X] - B) >= bd || abs(g[t + M_Y] - C) >= bd) { continue; }
          if (g[mo + M_PLAYER] == 0 && g[G_MAP] != 30) { R = 0; return; }
          push7(OP_TELESCAN, A, B, C, c, q, t, H); push5(OP_DAMAGE, t, mo, mo, 10000, H); return;
        }
        t = 0;
      } q = r0; }
      let s = g[subsec_at(B, C)]; unlink(mo); g[mo + M_FLOORZ] = g[s + C_FLOOR]; g[mo + M_CEILZ] = g[s + C_CEIL]; g[mo + M_X] = B; g[mo + M_Y] = C; linkmo(mo); R = 1;
      g[mo + M_PX] = B; g[mo + M_PY] = C;
    }
    // ---- sliding
    case OP_SLIDE: {      // A object, B tries made
      let mo = A; if (B == 2) { push(OP_STAIR, mo, 0, 0); return; }
      let x = g[mo + M_X]; let y = g[mo + M_Y]; let r = g[mo + M_RADIUS]; let mx = g[mo + M_MX]; let my = g[mo + M_MY];
      let lx = x + select(-r, r, mx > 0); let tx = x - select(-r, r, mx > 0); let ly = y + select(-r, r, my > 0); let ty = y - select(-r, r, my > 0);
      var best = U + 1; var line = 0;
      for (var k = 0; k < 3; k++) {
        let sx = select(lx, tx, k == 1); let sy = select(ly, ty, k == 2); trace(sx, sy, sx + mx, sy + my, false);
        while (next_crossing(U)) {
          let l = iwhat; let fr = ifrac;
          if ((g[l + L_FLAGS] & 4) == 0) { if (line_side(x, y, l) == 1) { continue; } }
          else { opening(l); let h = g[mo + M_HEIGHT]; let z = g[mo + M_Z]; if (!(g[G_OPRANGE] < h || g[G_OPTOP] - z < h || g[G_OPBOT] - z > 24 * U)) { continue; } }
          if (fr < best) { best = fr; line = l; }
          break;
        }
      }
      if (best == U + 1) { push(OP_STAIR, mo, 0, 0); return; }
      push5(OP_SLIDE2, mo, B + 1, best, line, 0); let f = best - 0x800; R = 1;
      if (f > 0) { push(OP_TRYMOVE, mo, x + mul(mx, f), y + mul(my, f)); }
    }
    case OP_SLIDE2: {
      let mo = A; if (R == 0) { push(OP_STAIR, mo, 0, 0); return; }
      let rem = min(U, U - C); if (rem <= 0) { return; }
      var tx = mul(g[mo + M_MX], rem); var ty = mul(g[mo + M_MY], rem); let l = D; let sl = g[l + L_SLOPE];
      if (sl == 0) { ty = 0; } else if (sl == 1) { tx = 0; } else {
        var la = r2a(g[l + L_DX], g[l + L_DY]); if (line_side(g[mo + M_X], g[mo + M_Y], l) == 1) { la += ANG180; }
        var da = r2a(tx, ty) - la; if (u32(da) > 0x80000000u) { da += ANG180; }
        let n = mul(adist(tx, ty), fcos(da)); tx = mul(n, fcos(la)); ty = mul(n, fsin(la));
      }
      g[mo + M_MX] = tx; g[mo + M_MY] = ty; push(OP_SLIDE3, mo, B, 0); push(OP_TRYMOVE, mo, g[mo + M_X] + tx, g[mo + M_Y] + ty);
    }
    case OP_SLIDE3: { if (R == 0) { push(OP_SLIDE, A, B, 0); } }
    case OP_STAIR: { push(OP_STAIR2, A, 0, 0); push(OP_TRYMOVE, A, g[A + M_X], g[A + M_Y] + g[A + M_MY]); }
    default: {}
  }
}
fn step_move3(op: i32) {
  switch (op) {
    case OP_STAIR2: { if (R == 0) { push(OP_TRYMOVE, A, g[A + M_X] + g[A + M_MX], g[A + M_Y]); } }
    // ---- aiming: A shooter B angle C range D tries (3: also 5.6 degrees to both sides). R is the slope, G_AIMANG the angle
    case OP_AIM: {
      let mo = A; var an = B; g[G_LTARGET] = 0; var slope = 0;
      for (var k = 0; k < D; k++) {
        if (k == 1) { an = B + 0x4000000; } if (k == 2) { an = B - 0x4000000; }
        let x = g[mo + M_X]; let y = g[mo + M_Y]; let ru = C >> 16u; trace(x, y, x + ru * fcos(an), y + ru * fsin(an), true);
        let sz = g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u) + 8 * U; var top = 40960; var bot = -40960; g[G_RANGE] = C; slope = 0;
        while (next_crossing(U)) {
          let w = iwhat; let dist = mul(C, ifrac);
          if (ikind == 1) {
            if ((g[w + L_FLAGS] & 4) == 0) { break; } opening(w); if (g[G_OPBOT] >= g[G_OPTOP]) { break; }
            let f = g[w + L_FS]; let b = g[w + L_BS];
            if (b == 0 || g[f + C_FLOOR] != g[b + C_FLOOR]) { bot = max(bot, div(g[G_OPBOT] - sz, dist)); }
            if (b == 0 || g[f + C_CEIL] != g[b + C_CEIL]) { top = min(top, div(g[G_OPTOP] - sz, dist)); }
            if (top <= bot) { break; } continue;
          }
          if (w == mo || (g[w + M_FLAGS] & MF_SHOOTABLE) == 0) { continue; }
          let tt = div(g[w + M_Z] + g[w + M_HEIGHT] - sz, dist); if (tt < bot) { continue; } let tb = div(g[w + M_Z] - sz, dist); if (tb > top) { continue; }
          slope = (min(tt, top) + max(tb, bot)) / 2; g[G_LTARGET] = w; break;
        }
        if (g[G_LTARGET] != 0) { break; }
      }
      R = slope; g[G_AIMANG] = an;
    }
    // ---- a shot: A shooter B angle C range D slope E damage F paint: radius + 256 * side + 1024 drips
    case OP_SHOOT: {
      g[G_SHMO] = A; g[G_SHAN] = B; g[G_SHRANGE] = C; g[G_SHSLOPE] = D; g[G_SHDMG] = E; g[G_SHPAINT] = F; g[G_RANGE] = C;
      let x = g[A + M_X]; let y = g[A + M_Y]; let ru = C >> 16u; trace(x, y, x + ru * fcos(B), y + ru * fsin(B), true); push(OP_SHOOT2, 0, 0, 0);
    }
    case OP_SHOOT2: {     // A: the line just handled by its special, with B its fraction
      let mo = g[G_SHMO]; let range = g[G_SHRANGE]; let slope = g[G_SHSLOPE]; let paint = g[G_SHPAINT]; let dmg = g[G_SHDMG];
      let sz = g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u) + 8 * U; var l = A; var hit = 0; var fr = 0; let side = (paint >> 8u) & 3; let rad = paint & 255; let pts = pl_of(mo);
      for (var i = 0; i < 1400; i++) {
        if (l == 0) {
          if (!next_crossing(U)) { break; }
          if (ikind == 0) {
            let w = iwhat; if (w == mo || (g[w + M_FLAGS] & MF_SHOOTABLE) == 0) { continue; }
            let d = mul(range, ifrac); if (div(g[w + M_Z] + g[w + M_HEIGHT] - sz, d) < slope || div(g[w + M_Z] - sz, d) > slope) { continue; }
            hit = w; fr = ifrac - div(10 * U, range); break;
          }
          l = iwhat; let sp = g[l + L_SPECIAL];
          if (sp == 24 || sp == 46 || sp == 47) { push(OP_SHOOT2, l, ifrac, 0); push(OP_SHOOTSPEC, l, mo, 0); return; }
        } else { ifrac = B; }
        let d = mul(range, ifrac); var stop = (g[l + L_FLAGS] & 4) == 0;
        if (!stop) { opening(l); let f = g[l + L_FS]; let b = g[l + L_BS];
          if ((b == 0 || g[f + C_FLOOR] != g[b + C_FLOOR]) && div(g[G_OPBOT] - sz, d) > slope) { stop = true; }
          if ((b == 0 || g[f + C_CEIL] != g[b + C_CEIL]) && div(g[G_OPTOP] - sz, d) < slope) { stop = true; } }
        if (stop) { hit = l; fr = ifrac - div(4 * U, range); break; }
        l = 0;
      }
      let x = g[G_TRX] + mul(g[G_TRDX], fr); let y = g[G_TRY] + mul(g[G_TRDY], fr); let dist = mul(fr, range); let z = sz + mul(slope, dist);
      if ((paint & 1024) != 0) { for (var k = 1; k <= 4; k++) { let d = k * 64 * U; if (hit == 0 || d <= dist) {
        let an = g[G_SHAN]; splat(g[mo + M_X] + mul(d, fcos(an)), g[mo + M_Y] + mul(d, fsin(an)), 16, 1, pts); } } }
      if (hit == 0) { return; }
      if (l != 0) { if (rad != 0) { push5(OP_SPLAT, x, y, rad, side, select(0, pts, side == 1)); }
        let f = g[l + L_FS]; let b = g[l + L_BS]; let sky = sky_ceiling(f) && (z > g[f + C_CEIL] || (b != 0 && sky_ceiling(b)));
        if (!sky) { puff(x, y, z); if (rad != 0) { wallmark(l, x, y, z, rad, side); } } return;
      }
      if ((g[hit + M_FLAGS] & MF_NOBLOOD) != 0) { puff(x, y, z); } else { blood(x, y, z, dmg, select(1, 2, g[hit + M_PLAYER] != 0)); }
      if (dmg != 0) { push5(OP_DAMAGE, hit, mo, mo, dmg, 0); }
      if (rad != 0) { push5(OP_SPLAT, x, y, rad, side, select(0, pts, side == 1)); }
    }
    // ---- a blast: A place B to blame C strength D flags E row F column H object handled last
    case OP_BLAST: {
      let mo = A; let x = g[mo + M_X]; let y = g[mo + M_Y]; let dd = C * U; let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY];
      let c0 = (x - dd - ox) >> 23u; let c1 = (x + dd - ox) >> 23u; let r0 = (y - dd - oy) >> 23u; let r1 = (y + dd - oy) >> 23u; var q = E; var c = F; var t = H; if (q == IMIN) { q = r0; c = c0; }
      for (; q <= r1; q++) { for (; c <= c1; c++) {
        if (c < 0 || q < 0 || c >= w || q >= h) { t = 0; continue; }
        if (t == 0) { t = g[g[G_BLINKS] + q * w + c]; } else { t = g[t + M_BNEXT]; }
        for (; t != 0; t = g[t + M_BNEXT]) {
          fuel--; if ((g[t + M_FLAGS] & MF_SHOOTABLE) == 0 || g[t + M_TYPE] == MT_CYBERDEMON || g[t + M_TYPE] == MT_SPIDER_MASTERMIND) { continue; }
          let d = max(0, (max(abs(g[t + M_X] - x), abs(g[t + M_Y] - y)) - g[t + M_RADIUS]) >> 16u); if (d >= C) { continue; }
          if (sight(t, mo)) { push7(OP_BLAST, A, B, C, D, q, c, t); push5(OP_DAMAGE, t, mo, B, C - d, D); return; }
        }
        t = 0;
      } c = c0; }
    }
    // ---- squeeze check: A sector B crushing C column D row E object handled last
    case OP_SQUEEZE: { g[G_NOFIT] = 0; g[G_CRUSH] = B; push5(OP_SQUEEZE1, A, 0, g[A + C_BX0], g[A + C_BY0], 0); }
    case OP_SQUEEZE1: {
      var c = C; var q = D; var t = E; let w = g[G_BMW];
      for (; c <= g[A + C_BX1]; c++) { for (; q <= g[A + C_BY1]; q++) {
        if (c >= 0 && q >= 0 && c < w && q < g[G_BMH]) {
          if (t == 0) { t = g[g[G_BLINKS] + q * w + c]; } else { t = g[t + M_BNEXT]; }
          if (t != 0) { push5(OP_SQUEEZE1, A, 0, c, q, t); push(OP_SQUEEZE2, t, select(0, 1, g[t + M_Z] == g[t + M_FLOORZ]), 0); push(OP_CHECKPOS, t, g[t + M_X], g[t + M_Y]); return; }
        }
        t = 0;
      } q = g[A + C_BY0]; }
    }
    case OP_SQUEEZE2: {   // A object B stood on the floor
      let t = A; let tf = g[G_TMFLOOR]; let tc = g[G_TMCEIL]; g[t + M_FLOORZ] = tf; g[t + M_CEILZ] = tc; let h = g[t + M_HEIGHT];
      if (B != 0) { g[t + M_Z] = tf; } else if (g[t + M_Z] + h > tc) { g[t + M_Z] = tc - h; }
      if ((g[t + M_FLAGS] & MF_SURR) != 0 || tc - tf >= h) { return; }
      if (g[t + M_HEALTH] <= 0) { setst(t, 895); g[t + M_FLAGS] &= ~MF_SOLID; g[t + M_HEIGHT] = 0; g[t + M_RADIUS] = 0; return; }
      if ((g[t + M_FLAGS] & MF_DROPPED) != 0) { remove(t); return; }
      if ((g[t + M_FLAGS] & MF_SHOOTABLE) == 0) { return; }
      g[G_NOFIT] = 1;
      if (g[G_CRUSH] != 0 && (clock & 3) == 0) { push(OP_CRUSHBLOOD, t, 0, 0); push5(OP_DAMAGE, t, 0, 0, 10, 0); }
    }
    case OP_CRUSHBLOOD: { let b = spawn(g[A + M_X], g[A + M_Y], g[A + M_Z] + g[A + M_HEIGHT] / 2, MT_BLOOD); g[b + M_SPOPT] = select(1, 2, g[A + M_PLAYER] != 0); g[b + M_MX] = subr() << 12u; g[b + M_MY] = subr() << 12u; }
    // ---- moving a plane: A sector B speed C goal D crushing E 0 floor 1 ceiling F direction. R: 0 moved 1 blocked 2 arrived
    case OP_PLANE: {
      let q = A + C_FLOOR + E; let old = g[q]; let last = select(old + B > C, old - B < C, F < 0);
      if (last) { g[q] = C; push5(OP_PLANE2, A, old, q, D, 9); } else { g[q] = old + select(B, -B, F < 0); push5(OP_PLANE2, A, old, q, D, E * 2 + select(0, 1, F < 0)); }
      push(OP_SQUEEZE, A, D, 0);
    }
    case OP_PLANE2: {     // E: 9 last step, 0 floor up, 1 floor down, 2 ceiling up, 3 ceiling down
      if (g[G_NOFIT] == 0) { R = select(0, 2, E == 9); return; }
      if (E == 2) { R = 0; return; }
      if ((E == 0 || E == 3) && D == 1) { R = 1; return; }
      g[C] = B; push(OP_SETR, select(1, 2, E == 9), 0, 0); push(OP_SQUEEZE, A, D, 0);
    }
    default: {}
  }
}

// The player: turns, weapons, items, damage, surrender, being covered (chapters 04 and 07, variant sections 1 to 6)
fn wpn(w: i32, f: i32) -> i32 { return g[T_WEAPONS + w * 8 + f]; }    // 0 ammo 1 raise 2 lower 3 ready 4 fire 5 flash
fn cost(w: i32) -> i32 { switch (w) { case 1, 3, 5: { return 2; } case 2: { return 12; } case 4: { return 20; } case 7: { return 1; } case 8: { return 24; } default: { return 0; } } }
fn enough(p: i32) -> bool { return g[p + P_AMMO] >= cost(g[p + P_READY]); }
fn owned(p: i32, w: i32) -> bool { return g[p + P_OWN + w] != 0 && (w != 6 || g[p + P_METER] >= 100); }
fn pick(p: i32) -> i32 {
  if (owned(p, 5) && g[G_EDITION] != 0) { return 5; } if (owned(p, 8) && g[G_EDITION] == 3) { return 8; }
  if (owned(p, 3)) { return 3; } if (owned(p, 2)) { return 2; } if (owned(p, 1)) { return 1; } if (owned(p, 7)) { return 7; } if (owned(p, 4)) { return 4; } return 0;
}
fn tank(p: i32, n: i32) -> bool { if (g[p + P_AMMO] == g[p + P_MAXA]) { return false; } g[p + P_AMMO] = min(g[p + P_AMMO] + n, g[p + P_MAXA]); return true; }
fn heal(p: i32, n: i32, top: i32) -> bool { if (top == 100 && g[p + P_HEALTH] >= 100) { return false; } g[p + P_HEALTH] = min(g[p + P_HEALTH] + n, top); g[g[p + P_MO] + M_HEALTH] = g[p + P_HEALTH]; return true; }
fn armor(p: i32, c: i32) -> bool { if (g[p + P_ARMOR] >= 100 * c) { return false; } g[p + P_ATYPE] = c; g[p + P_ARMOR] = 100 * c; return true; }
fn touch_item(it: i32, mo: i32) {
  let dz = g[it + M_Z] - g[mo + M_Z]; if (dz > g[mo + M_HEIGHT] || dz < -8 * U || g[mo + M_HEALTH] <= 0) { return; }
  let p = pl_of(mo); if (p == 0) { return; }
  var ok = true; var m = 0; var s = sfx_itemup; var wp = -1; var key = -1; let drop = (g[it + M_FLAGS] & MF_DROPPED) != 0; let net = g[G_NET] != 0;
  let small = select(20, 10, drop);
  let spr = g[it + M_SPRITE];
  if (spr < SPR_STIM) { switch (spr) {
    case SPR_ARM1: { ok = armor(p, 1); m = TX_PICKUP_GREEN_ARMOR; }
    case SPR_ARM2: { ok = armor(p, 2); m = TX_PICKUP_BLUE_ARMOR; }
    case SPR_BON1: { ok = heal(p, 1, 200); m = TX_PICKUP_HEALTH_BONUS; }
    case SPR_BON2: { g[p + P_ARMOR] = min(200, g[p + P_ARMOR] + 1); if (g[p + P_ATYPE] == 0) { g[p + P_ATYPE] = 1; } m = TX_PICKUP_ARMOR_BONUS; }
    case SPR_SOUL: { ok = heal(p, 100, 200); m = TX_PICKUP_SOULSPHERE; s = sfx_getpow; }
    case SPR_MEGA: { if (g[G_EDITION] != 3) { return; } ok = heal(p, 200, 200); armor(p, 2); m = TX_PICKUP_MEGASPHERE; s = sfx_getpow; }
    case SPR_BKEY: { key = 0; m = TX_PICKUP_BLUE_KEYCARD; }
    case SPR_YKEY: { key = 1; m = TX_PICKUP_YELLOW_KEYCARD; }
    case SPR_RKEY: { key = 2; m = TX_PICKUP_RED_KEYCARD; }
    case SPR_BSKU: { key = 3; m = TX_PICKUP_BLUE_SKULL_KEY; }
    case SPR_YSKU: { key = 4; m = TX_PICKUP_YELLOW_SKULL_KEY; }
    case SPR_RSKU: { key = 5; m = TX_PICKUP_RED_SKULL_KEY; }
    default: { g[G_FATAL] = 11; return; } } }
  else if (spr < SPR_CLIP) { switch (spr) {
    case SPR_STIM: { ok = heal(p, 10, 100); m = TX_PICKUP_STIMPACK; }
    case SPR_MEDI: { ok = heal(p, 25, 100); m = select(TX_PICKUP_MEDIKIT, TX_PICKUP_MEDIKIT_WHEN_BADLY_HURT, g[p + P_HEALTH] < 25); }
    case SPR_PINV: { g[p + P_POW] = 1050; m = TX_PICKUP_INVULNERABILITY; s = sfx_getpow; }
    case SPR_PSTR: { heal(p, 100, 100); g[p + P_POW + 1] = 1; if (g[p + P_READY] != 0) { g[p + P_PEND] = 0; } m = TX_PICKUP_BERSERK_PACK; s = sfx_getpow; }
    case SPR_PINS: { g[p + P_POW + 2] = 2100; g[g[p + P_MO] + M_FLAGS] |= MF_SHADOW; m = TX_PICKUP_PARTIAL_INVISIBILITY; s = sfx_getpow; }
    case SPR_SUIT: { g[p + P_POW + 3] = 2100; m = TX_PICKUP_RADIATION_SUIT; s = sfx_getpow; }
    case SPR_PMAP: { if (g[p + P_POW + 4] != 0) { ok = false; } else { g[p + P_POW + 4] = 1; } m = TX_PICKUP_COMPUTER_MAP; s = sfx_getpow; }
    case SPR_PVIS: { g[p + P_POW + 5] = 4200; m = TX_PICKUP_LIGHT_VISOR; s = sfx_getpow; }
    default: { g[G_FATAL] = 11; return; } } }
  else if (spr < SPR_BPAK) { switch (spr) {
    case SPR_CLIP: { ok = tank(p, small); m = TX_PICKUP_CLIP; }
    case SPR_AMMO: { ok = tank(p, 80); m = TX_PICKUP_BOX_OF_BULLETS; }
    case SPR_ROCK: { ok = tank(p, small); m = TX_PICKUP_ROCKET; }
    case SPR_BROK: { ok = tank(p, 80); m = TX_PICKUP_BOX_OF_ROCKETS; }
    case SPR_CELL: { ok = tank(p, small); m = TX_PICKUP_ENERGY_CELL; }
    case SPR_CELP: { ok = tank(p, 80); m = TX_PICKUP_CELL_PACK; }
    case SPR_SHEL: { ok = tank(p, small); m = TX_PICKUP_SHELLS; }
    case SPR_SBOX: { ok = tank(p, 80); m = TX_PICKUP_BOX_OF_SHELLS; }
    default: { g[G_FATAL] = 11; return; } } }
  else { switch (spr) {
    case SPR_BPAK: { if (g[p + P_PACK] == 0) { for (var i = 0; i < 4; i++) { g[p + P_MAXA + i] *= 2; } g[p + P_PACK] = 1; } g[p + P_AMMO] = g[p + P_MAXA]; m = TX_PICKUP_BACKPACK; }
    case SPR_BFUG: { if (g[G_EDITION] == 0 || g[p + P_METER] >= 100) { return; } g[p + P_METER] = 100; m = TX_PICKUP_BFG; s = sfx_wpnup; }
    case SPR_MGUN: { wp = 3; m = TX_PICKUP_CHAINGUN; }
    case SPR_CSAW: { wp = 7; m = TX_PICKUP_CHAINSAW; }
    case SPR_LAUN: { wp = 4; m = TX_PICKUP_ROCKET_LAUNCHER; }
    case SPR_PLAS: { wp = 5; m = TX_PICKUP_PLASMA_RIFLE; }
    case SPR_SHOT: { wp = 2; m = TX_PICKUP_SHOTGUN; }
    case SPR_SGN2: { wp = 8; m = TX_PICKUP_SUPER_SHOTGUN; }
    default: { g[G_FATAL] = 11; return; }
  } }
  let local = p == plofs(g[G_CONSOLE]);
  if (wp >= 0) {
    s = sfx_wpnup; let have = g[p + P_OWN + wp] != 0;
    if (net && g[G_DM] != 2 && !drop) { if (!have) { g[p + P_BONUS] += 6; g[p + P_OWN + wp] = 1; tank(p, 40); g[p + P_PEND] = wp; if (local) { snd0(s); } } return; }
    ok = tank(p, select(40, 20, drop)); if (!have) { g[p + P_OWN + wp] = 1; g[p + P_PEND] = wp; ok = true; }
  }
  if (key >= 0) { if (g[p + P_KEYS + key] == 0) { message(p, m); g[p + P_BONUS] = 6; g[p + P_KEYS + key] = 1; } if (net) { return; } }
  else { if (!ok) { return; } message(p, m); }
  if ((g[it + M_FLAGS] & MF_COUNTITEM) != 0) { g[p + P_ITEMS] += 1; }
  remove(it);
  g[p + P_BONUS] += 6; if (local) { snd0(s); }
}
// the place 40 units in front of a player, or the own one behind a wall
fn front(mo: i32) -> vec2<i32> {
  let x = g[mo + M_X]; let y = g[mo + M_Y]; let tx = x + 40 * fcos(g[mo + M_ANG]); let ty = y + 40 * fsin(g[mo + M_ANG]);
  let n = gather(min(x, tx), min(y, ty), max(x, tx), max(y, ty));
  for (var i = 0; i < n; i++) { if (crosses(g[SCRATCH + i], x, y, tx, ty)) { return vec2(x, y); } }
  return vec2(tx, ty);
}
fn reborn(p: i32) {
  var keep: array<i32, 16>; for (var i = 0; i < 4; i++) { keep[i] = g[p + P_FRAGS + i]; }
  keep[4] = g[p + P_KILLS]; keep[5] = g[p + P_ITEMS]; keep[6] = g[p + P_SECRETS]; keep[7] = g[p + P_IN]; keep[8] = g[p + P_SX]; keep[9] = g[p + P_SY]; keep[10] = g[p + P_SA]; keep[11] = g[p + P_SVALID]; keep[12] = g[p + P_MO];
  for (var i = 0; i < PLS; i++) { g[p + i] = 0; }
  for (var i = 0; i < 4; i++) { g[p + P_FRAGS + i] = keep[i]; }
  g[p + P_KILLS] = keep[4]; g[p + P_ITEMS] = keep[5]; g[p + P_SECRETS] = keep[6]; g[p + P_IN] = keep[7]; g[p + P_SX] = keep[8]; g[p + P_SY] = keep[9]; g[p + P_SA] = keep[10]; g[p + P_SVALID] = keep[11]; g[p + P_MO] = keep[12];
  g[p + P_ATKDN] = 1; g[p + P_USEDN] = 1; g[p + P_HEALTH] = 100; g[p + P_READY] = 1; g[p + P_PEND] = 1; g[p + P_OWN] = 1; g[p + P_OWN + 1] = 1; g[p + P_OWN + 6] = select(0, 1, g[G_EDITION] != 0);
  g[p + P_AMMO] = 200; g[p + P_MAXA] = 200; g[p + P_MAXA + 1] = 50; g[p + P_MAXA + 2] = 300; g[p + P_MAXA + 3] = 50;
}
fn level_special(tag: i32, cls: i32, ty: i32) { push5(OP_START, cls, ty, 0, tag, 0); }
// the last boss of a level and the last Keen (chapter 06 section 7.1), at the moment of the surrender
fn boss(mo: i32) {
  let t = g[mo + M_TYPE]; let d2 = g[G_EDITION] == 3; let e = g[G_EPISODE]; let m = g[G_MAP]; var what = 0;
  if (t == MT_COMMANDER_KEEN) { what = 5; }
  else if (d2) { if (m == 7) { if (t == MT_MANCUBUS) { what = 1; } if (t == MT_ARACHNOTRON) { what = 2; } } }
  else if (t == MT_MANCUBUS || t == MT_BARON || t == MT_SPIDER_MASTERMIND || t == MT_ARACHNOTRON || t == MT_CYBERDEMON) {
    if (e == 4 && m == 6) { if (t == MT_CYBERDEMON) { what = 4; } }
    else if (m == 8) {
      if (e == 1) { if (t == MT_BARON) { what = 1; } } else if (e == 2) { if (t == MT_CYBERDEMON) { what = 3; } } else if (e == 3) { if (t == MT_SPIDER_MASTERMIND) { what = 3; } }
      else if (e == 4) { if (t == MT_SPIDER_MASTERMIND) { what = 1; } } else { what = 3; }
    }
  }
  if (what == 0) { return; }
  if (what != 5) { var ok = false; for (var i = 0; i < 4; i++) { if (g[plofs(i) + P_IN] != 0 && g[plofs(i) + P_HEALTH] > 0) { ok = true; } } if (!ok) { return; } }
  for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && o != mo && g[o + M_TYPE] == t && g[o + M_HEALTH] > 0) { return; } }
  switch (what) { case 1: { level_special(666, 2, 1); } case 2: { level_special(667, 2, 5); } case 3: { exit_level(false); } case 4: { level_special(666, 1, 6); } default: { level_special(666, 1, 3); } }
}
fn step_play1(op: i32) {
  switch (op) {
    // ---- damage: A victim B cause C attacker D amount E flags
    case OP_DAMAGE: {
      let t = A; let p = pl_of(t); if (p != 0 && g[p + P_MO] != t) { return; }
      let fl = g[t + M_FLAGS]; if ((fl & MF_SHOOTABLE) == 0 || g[t + M_HEALTH] <= 0) { return; }
      if ((fl & MF_SKULLFLY) != 0) { g[t + M_MX] = 0; g[t + M_MY] = 0; g[t + M_MZ] = 0; }
      var d = D; if (p != 0 && g[G_SKILL] == 0) { d = d >> 1u; }
      let cp = select(0, pl_of(C), C != 0);
      if (B != 0 && (fl & MF_NOCLIP) == 0 && !(cp != 0 && g[cp + P_READY] == 7)) {
        var f = d * 8192 * 100 / ti(g[t + M_TYPE], TI_MASS); var an = r2a(g[t + M_X] - g[B + M_X], g[t + M_Y] - g[B + M_Y]);
        if (d < 40 && d > g[t + M_HEALTH] && g[t + M_Z] - g[B + M_Z] > 64 * U) { if ((rnd() & 1) != 0) { an += ANG180; f *= 4; } }
        g[t + M_MX] += mul(f, fcos(an)); g[t + M_MY] += mul(f, fsin(an));
      }
      if (p != 0) {
        if (g[g[t + M_SEC] + C_SPECIAL] == 11 && d >= g[t + M_HEALTH]) { d = g[t + M_HEALTH] - 1; }
        if (g[p + P_PROT] != 0 || (d < 1000 && ((g[p + P_CHEATS] & 2) != 0 || g[p + P_POW] != 0))) { return; }
        if (g[p + P_ATYPE] != 0) { var s = select(d / 2, d / 3, g[p + P_ATYPE] == 1); if (g[p + P_ARMOR] <= s) { s = g[p + P_ARMOR]; g[p + P_ATYPE] = 0; } g[p + P_ARMOR] -= s; d -= s; }
        g[p + P_HEALTH] = max(0, g[p + P_HEALTH] - d); g[p + P_ATTACKER] = C; g[p + P_RED] = min(100, g[p + P_RED] + d);
        if (g[p + P_HEALTH] == 0) {
          let me = (p - PL) / PLS; if (cp != 0) { g[cp + P_FRAGS + me] += 1; } else if (C == 0) { g[p + P_FRAGS + me] += 1; }
          push(OP_COVERED, t, p, 0); return;
        }
      }
      g[t + M_HEALTH] -= d;
      if (g[t + M_HEALTH] <= 0) { if (is_monster(t)) { push(OP_SURR, t, C, E); } else { push(OP_KILL, t, C, 0); } return; }
      push(OP_DAMAGE2, t, C, 0);
      if (rnd() < ti(g[t + M_TYPE], TI_PCHANCE) && (fl & MF_SKULLFLY) == 0) { g[t + M_FLAGS] |= MF_JUSTHIT; push(OP_STATE, t, ti(g[t + M_TYPE], TI_PAIN), 0); }
    }
    case OP_DAMAGE2: {
      let t = A; let ty = g[t + M_TYPE]; g[t + M_REACT] = 0;
      if ((g[t + M_THRESH] == 0 || ty == MT_ARCH_VILE) && B != 0 && B != t && g[B + M_TYPE] != MT_ARCH_VILE) {
        g[t + M_TARGET] = B; g[t + M_THRESH] = 100;
        if (g[t + M_STATE] == ti(ty, TI_SPAWN) && ti(ty, TI_SEE) != 0) { push(OP_STATE, t, ti(ty, TI_SEE), 0); }
      }
    }
    case OP_SURR: {       // A monster B attacker C flags
      let t = A; let ty = g[t + M_TYPE]; let p = select(0, pl_of(B), B != 0);
      if ((g[t + M_FLAGS] & MF_SURR) == 0) { g[G_LEFT] -= 1; }
      g[t + M_HEALTH] = 0; g[t + M_FLAGS] = (g[t + M_FLAGS] & ~(MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_NOGRAVITY | MF_SHADOW)) | MF_DROPOFF | MF_SURR;
      g[t + M_MX] = 0; g[t + M_MY] = 0; g[t + M_TARGET] = 0;
      if ((g[t + M_FLAGS] & MF_COUNTKILL) != 0) { if (p != 0) { g[p + P_KILLS] += 1; } else if (g[G_NET] == 0) { g[PL + P_KILLS] += 1; } }
      setst(t, ti(ty, TI_PAIN)); g[t + M_TICS] = -1; snd(t, ti(ty, TI_PAINSND)); push(OP_SURR2, t, 0, 0);
      if (p != 0) { push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 64, 1, select(p, 0, (C & NOCREDIT) != 0)); }
    }
    case OP_SURR2: {
      var d = 0; switch (g[A + M_TYPE]) { case MT_ZOMBIEMAN, MT_SS_SOLDIER: { d = MT_CLIP; } case MT_SHOTGUN_GUY: { d = MT_SHOTGUN_PICKUP; } case MT_CHAINGUNNER: { d = MT_CHAINGUN_PICKUP; } default: {} }
      if (d != 0) { let m = spawn(g[A + M_X], g[A + M_Y], ONFLOOR, d); g[m + M_FLAGS] |= MF_DROPPED; }
      boss(A);
    }
    case OP_KILL: {       // barrels and the Icon die as in the original
      let t = A; let ty = g[t + M_TYPE]; g[t + M_FLAGS] = (g[t + M_FLAGS] & ~(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_NOGRAVITY)) | MF_CORPSE | MF_DROPOFF; g[t + M_HEIGHT] = g[t + M_HEIGHT] >> 2u;
      push(OP_KILL2, t, 0, 0); push(OP_STATE, t, select(ti(ty, TI_DEATH), ti(ty, TI_XDEATH), g[t + M_HEALTH] < -ti(ty, TI_HEALTH) && ti(ty, TI_XDEATH) != 0), 0);
    }
    case OP_KILL2: { shorten(A, 3); }
    case OP_COVERED: {    // variant section 6: A body B player
      let t = A; let p = B; g[p + P_PROT] = 105; g[p + P_HEALTH] = 100; g[p + P_AMMO] = g[p + P_MAXA]; g[t + M_HEALTH] = 100; g[t + M_TARGET] = 0; g[p + P_BLUE] = 35;
      push(OP_COVERED4, t, p, 0); push7(OP_COVERED3, g[G_TMTHING], g[G_TMFLOOR], g[G_TMCEIL], g[G_TMDROP], g[G_CEILLINE], g[G_NSPEC], 0);
      push(OP_COVERED2, t, p, 0); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 96, 2, 0);
    }
    case OP_COVERED2: {   // C tries made so far in deathmatch, D the start tried
      var x = g[B + P_SX]; var y = g[B + P_SY]; var a = g[B + P_SA];
      if (g[G_DM] != 0 && g[G_NDMS] > 0) {
        if (C > 0 && (R != 0 || C == 20)) { x = g[DMST + D * 3]; y = g[DMST + D * 3 + 1]; a = g[DMST + D * 3 + 2]; }
        else { let k = rnd() % g[G_NDMS]; push5(OP_COVERED2, A, B, C + 1, k, 0); push(OP_CHECKPOS, A, g[DMST + k * 3] << 16u, g[DMST + k * 3 + 1] << 16u); return; }
      }
      x = x << 16u; y = y << 16u; push7(OP_TELE2, A, ANG45 * (a / 45), x, y, g[A + M_X], g[A + M_Y], g[A + M_Z]); push(OP_TELEMOVE, A, x, y);
    }
    case OP_COVERED3: { g[G_TMTHING] = A; g[G_TMFLOOR] = B; g[G_TMCEIL] = C; g[G_TMDROP] = D; g[G_CEILLINE] = E; g[G_NSPEC] = F; }
    case OP_COVERED4: { g[B + P_COVERED] += 1; push5(OP_SPLAT, g[A + M_X], g[A + M_Y], 64, 1, 0); }
    // ---- weapon pictures: A player B 0 weapon 4 flash C state
    case OP_SETPSP: {
      let q = A + P_PS + B; var s = C;
      for (var i = 0; i < 1000; i++) {
        g[q] = s; if (s == 0) { return; } g[q + 1] = stf(s, 2); if (stf(s, 5) != 0) { g[q + 2] = stf(s, 5) << 16u; g[q + 3] = stf(s, 6) << 16u; }
        let a = stf(s, 3); if (a != 0) { push(OP_SETPSP2, A, B, 0); push(a, A, B, 0); return; }
        if (g[q + 1] != 0) { return; } s = stf(s, 4);
      }
      g[G_FATAL] = 5;
    }
    case OP_SETPSP2: { let q = A + P_PS + B; if (g[q] != 0 && g[q + 1] == 0) { push(OP_SETPSP, A, B, stf(g[q], 4)); } }
    case OP_PSPR: { let q = A + P_PS + B; if (g[q] != 0 && g[q + 1] != -1) { let t = g[q + 1] - 1; g[q + 1] = t; if (t == 0) { push(OP_SETPSP, A, B, stf(g[q], 4)); } } }
    default: {}
  }
}
fn step_play2(op: i32) {
  switch (op) {
    case OP_PSPREND: { g[A + P_PS + 6] = g[A + P_PS + 2]; g[A + P_PS + 7] = g[A + P_PS + 3]; }
    case OP_BRINGUP: { let p = A; if (g[p + P_PEND] == 10) { g[p + P_PEND] = g[p + P_READY]; } let w = g[p + P_PEND]; if (w == 7) { snd(g[p + P_MO], sfx_sawup); } g[p + P_PEND] = 10; g[p + P_PS + 3] = 128 * U; push(OP_SETPSP, p, 0, wpn(w, 1)); }
    case OP_FIRE: { setst(g[A + P_MO], 154); push(OP_NOISE, g[A + P_MO], 0, 0); push(OP_SETPSP, A, 0, wpn(g[A + P_READY], 4)); }
    case OP_NOISE: {      // chapter 06 section 1
      let vc = g[G_VALID] + 1; g[G_VALID] = vc; var n = 1; let s0 = g[A + M_SEC]; g[SCRATCH] = s0; g[s0 + C_VALID] = vc; g[s0 + C_NOISE] = 1; g[s0 + C_SNDTGT] = A;
      while (n > 0) { n--; let s = g[SCRATCH + n]; let v = g[s + C_NOISE];
        for (var i = 0; i < g[s + C_LN]; i++) { fuel--;
          let l = g[g[s + C_LB] + i]; let o = nb(l, s); if (o == 0) { continue; } if (min(g[s + C_CEIL], g[o + C_CEIL]) <= max(g[s + C_FLOOR], g[o + C_FLOOR])) { continue; }
          var w = v; if ((g[l + L_FLAGS] & 64) != 0) { if (v == 2) { continue; } w = 2; }
          if (g[o + C_VALID] == vc && g[o + C_NOISE] <= w) { continue; } g[o + C_VALID] = vc; g[o + C_NOISE] = w; g[o + C_SNDTGT] = A; if (n < 2040) { g[SCRATCH + n] = o; n++; }
        } }
    }
    case A_LIGHT_OFF: { g[A + P_XLIGHT] = 0; }
 case A_LIGHT_1: { g[A + P_XLIGHT] = 1; }
 case A_LIGHT_2: { g[A + P_XLIGHT] = 2; }
    case A_WEAPON_READY: {
      let p = A; let mo = g[p + P_MO]; let q = p + P_PS + B; let w = g[p + P_READY];
      if (g[mo + M_STATE] == 154 || g[mo + M_STATE] == 155) { setst(mo, 149); }
      if (w == 7 && g[q] == 67) { snd(mo, sfx_sawidl); }
      if (w == 6 && g[p + P_METER] < 100 && g[p + P_PEND] == 10) { g[p + P_PEND] = pick(p); }
      if (g[p + P_PEND] != 10 || g[p + P_HEALTH] == 0) { push(OP_SETPSP, p, 0, wpn(w, 2)); return; }
      if ((g[p + P_CB] & 1) != 0 && g[p + P_DIVE] == 0) {
        if (g[p + P_ATKDN] == 0 || (w != 4 && w != 6)) {
          if (enough(p)) { g[p + P_ATKDN] = 1; push(OP_FIRE, p, 0, 0); return; }
          if (g[p + P_ATKDN] == 0) { g[p + P_ATKDN] = 1; snd(mo, sfx_noway); }
        }
      } else { g[p + P_ATKDN] = 0; }
      let a = (128 * clock) & 8191; g[q + 2] = U + mul(g[p + P_BOB], g[T_SINE + 2048 + a]); g[q + 3] = 32 * U + mul(g[p + P_BOB], g[T_SINE + (a & 4095)]);
    }
    case A_RAISE_WEAPON: { let q = A + P_PS + B; g[q + 3] -= 6 * U; if (g[q + 3] > 32 * U) { return; } g[q + 3] = 32 * U; push(OP_SETPSP, A, 0, wpn(g[A + P_READY], 3)); }
    case A_LOWER_WEAPON: { let q = A + P_PS + B; g[q + 3] += 6 * U; if (g[q + 3] < 128 * U) { return; } if (g[A + P_HEALTH] == 0) { g[q] = 0; return; } g[A + P_READY] = g[A + P_PEND]; push(OP_BRINGUP, A, 0, 0); }
    case A_REFIRE, A_CLOSE_SUPER_SHOTGUN: {
      if (op == A_CLOSE_SUPER_SHOTGUN) { snd(g[A + P_MO], sfx_dbcls); }
      if ((g[A + P_CB] & 1) != 0 && g[A + P_DIVE] == 0 && g[A + P_PEND] == 10 && g[A + P_HEALTH] != 0 && enough(A)) { g[A + P_REFIRE] += 1; push(OP_FIRE, A, 0, 0); } else { g[A + P_REFIRE] = 0; }
    }
    case A_CHECK_RELOAD: {}
    case A_GUN_FLASH: { setst(g[A + P_MO], 155); push(OP_SETPSP, A, 4, wpn(g[A + P_READY], 5)); }
    default: {}
  }
}
fn step_play3(op: i32) {
  switch (op) {
    case A_OPEN_SUPER_SHOTGUN: { snd(g[A + P_MO], sfx_dbopn); }
 case A_LOAD_SUPER_SHOTGUN: { snd(g[A + P_MO], sfx_dbload); }
    case A_BFG_CHARGE_SOUND: { snd(g[A + P_MO], sfx_bfg); }
    case A_FIRE_PISTOL, A_FIRE_SHOTGUN, A_FIRE_SUPER_SHOTGUN, A_FIRE_CHAINGUN: {
      let p = A; let mo = g[p + P_MO]; let w = g[p + P_READY]; if (op == A_FIRE_CHAINGUN && !enough(p)) { return; }
      var s = sfx_pistol; var n = 1; var k = select(1, 0, g[p + P_REFIRE] == 0); var fs = wpn(w, 5);
      if (op == A_FIRE_SHOTGUN) { s = sfx_shotgn; n = 7; k = 2; } if (op == A_FIRE_SUPER_SHOTGUN) { s = sfx_dshtgn; n = 20; k = 3; } if (op == A_FIRE_CHAINGUN) { fs += g[p + P_PS + B] - 52; }
      snd(mo, s); setst(mo, 155); g[p + P_AMMO] = max(0, g[p + P_AMMO] - cost(w));
      push(OP_PBULLETS, mo, n, k); push(OP_SETSLOPE, 0, 0, 0); push5(OP_AIM, mo, g[mo + M_ANG], 1024 * U, 3, 0); push(OP_SETPSP, p, 4, fs);
    }
    case OP_SETSLOPE: { g[G_BSLOPE] = R; }
    case OP_PBULLETS: {   // A shooter B bullets left C 0 accurate 1 inaccurate 2 pellet 3 super shotgun
      if (B == 0) { return; } push(OP_PBULLETS, A, B - 1, C);
      let d = 5 * (rnd() % 3 + 1); var an = g[A + M_ANG]; var sl = g[G_BSLOPE];
      if (C == 1 || C == 2) { an += subr() << 18u; } if (C == 3) { an += subr() << 19u; sl += subr() << 5u; }
      push7(OP_SHOOT, A, an, 2048 * U, sl, d, select(32, 24, C >= 2) | 256 | 1024, 0);
    }
    case A_PUNCH, A_SAW: {
      let p = A; let mo = g[p + P_MO]; let saw = op == A_SAW; if (saw) { if (!enough(p)) { return; } g[p + P_AMMO] -= 1; }
      var d = (rnd() % 10 + 1) * 2; if (!saw && g[p + P_POW + 1] != 0) { d *= 10; }
      let an = g[mo + M_ANG] + (subr() << 18u); let range = 64 * U + select(0, 1, saw);
      push5(OP_BLOW, mo, an, range, d, select(0, 1, saw)); push5(OP_AIM, mo, an, range, 1, 0);
    }
    case OP_BLOW: { let at = front(A); push(OP_BLOW2, A, g[G_LTARGET], E); push7(OP_SHOOT, A, B, C, R, D, 0, 0); push5(OP_SPLAT, at.x, at.y, select(24, 48, E != 0), 1, pl_of(A)); }
    case OP_BLOW2: {      // A body B what the aim found C saw
      if (B == 0) { if (C != 0) { snd(A, sfx_sawful); } return; }
      let to = r2a(g[B + M_X] - g[A + M_X], g[B + M_Y] - g[A + M_Y]); if (C == 0) { snd(A, sfx_punch); g[A + M_ANG] = to; return; }
      snd(A, sfx_sawhit); let d = u32(to - g[A + M_ANG]);
      if (d > 0x80000000u) { if (d < 0xFCCCCCCDu) { g[A + M_ANG] = to + 0x030C30C3; } else { g[A + M_ANG] -= 0x03333333; } } else { if (d > 0x03333333u) { g[A + M_ANG] = to - 0x030C30C3; } else { g[A + M_ANG] += 0x03333333; } }
      g[A + M_FLAGS] |= MF_JUSTATTACKED;
    }
    case A_FIRE_ROCKET: { g[A + P_AMMO] = max(0, g[A + P_AMMO] - 20); push(OP_PMISSILE, g[A + P_MO], MT_ROCKET, 0); }
    case A_FIRE_PLASMA: { g[A + P_AMMO] = max(0, g[A + P_AMMO] - 2); push(OP_PMISSILE, g[A + P_MO], MT_PLASMA_SHOT, 0); push(OP_SETPSP, A, 4, wpn(g[A + P_READY], 5) + (rnd() & 1)); }
    case A_FIRE_BFG: { g[A + P_METER] = 0; g[A + P_POINTS] = 0; push(OP_AFTERBFG, A, 0, 0); push(OP_PMISSILE, g[A + P_MO], MT_BFG_SHOT, 0); }
    case OP_AFTERBFG: { g[A + P_PEND] = pick(A); }
    default: {}
  }
}
fn step_play4(op: i32) {
  switch (op) {
    case OP_PMISSILE: { push(OP_PMISSILE2, A, B, 0); push5(OP_AIM, A, g[A + M_ANG], 1024 * U, 3, 0); }
    case OP_PMISSILE2: {
      var an = g[G_AIMANG]; var sl = R; if (g[G_LTARGET] == 0) { an = g[A + M_ANG]; sl = 0; }
      let m = spawn(g[A + M_X], g[A + M_Y], g[A + M_Z] + 32 * U, B); snd(m, ti(B, TI_SEESND)); g[m + M_TARGET] = A; g[m + M_ANG] = an; let sp = ti(B, TI_SPEED);
      g[m + M_MX] = mul(sp, fcos(an)); g[m + M_MY] = mul(sp, fsin(an)); g[m + M_MZ] = mul(sp, sl); push(OP_MISSCHK, m, 0, 0);
    }
    case OP_MISSCHK: {
      shorten(A, 3); let x = g[A + M_X] + (g[A + M_MX] >> 1u); let y = g[A + M_Y] + (g[A + M_MY] >> 1u); g[A + M_X] = x; g[A + M_Y] = y; g[A + M_Z] += g[A + M_MZ] >> 1u;
      push(OP_MISSCHK2, A, 0, 0); push(OP_TRYMOVE, A, x, y);
    }
    case OP_MISSCHK2: { if (R == 0) { push(OP_EXPLODE, A, 0, 0); } }
    case A_BFG_RAYS: {    // A shot B ray
      if (B == 40) { return; } push(A_BFG_RAYS, A, B + 1, 0); let s = select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0);
      push(OP_RAY, s, 0, 0); push5(OP_AIM, s, g[A + M_ANG] - ANG45 + B * 0x01999999, 1024 * U, 1, 0);
    }
    case OP_RAY: {
      let t = g[G_LTARGET]; if (t == 0) { return; } spawn(g[t + M_X], g[t + M_Y], g[t + M_Z] + (g[t + M_HEIGHT] >> 2u), MT_BFG_HIT);
      var d = 0; for (var i = 0; i < 15; i++) { d += (rnd() & 7) + 1; } let s = select(A, 0, A == NULLMO);
      push5(OP_DAMAGE, t, s, s, d, NOCREDIT); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 96, 1, 0);
    }
    // ---- a player's tic (chapter 04 section 9, variant section 5)
    case OP_PLAYER: {
      let p = A; let mo = g[p + P_MO]; if (g[p + P_IN] == 0) { return; }
      if ((g[p + P_CHEATS] & 1) != 0) { g[mo + M_FLAGS] |= MF_NOCLIP; } else { g[mo + M_FLAGS] &= ~MF_NOCLIP; }
      if ((g[mo + M_FLAGS] & MF_JUSTATTACKED) != 0) { g[p + P_CT] = 0; g[p + P_CF] = 100; g[p + P_CS] = 0; g[mo + M_FLAGS] &= ~MF_JUSTATTACKED; }
      let cb = g[p + P_CB]; let x = g[mo + M_X]; let y = g[mo + M_Y]; let z = g[mo + M_Z];
      if (g[G_NET] == 0 && (cb & 194) == 66) { g[p + P_GIVEUP] += 1; if (g[p + P_GIVEUP] == 70) { g[p + P_LIFE] = 2; } } else { g[p + P_GIVEUP] = 0; }
      if (g[p + P_PROT] != 0) { g[p + P_PROT] -= 1; }
      var sq = 0; if (z <= g[mo + M_FLOORZ]) { sq = sq_at(x, y); } let dive = sq == 1 && (cb & 192) == 64; g[p + P_DIVE] = select(0, 1, dive); g[p + P_SQ] = sq; let suit = g[p + P_POW + 3] != 0;
      if (sq == 2 && !suit && (clock & 15) == 0 && g[p + P_HEALTH] > 50) { g[p + P_HEALTH] -= 1; g[mo + M_HEALTH] -= 1; }
      if (dive && (clock & 7) == 0 && g[p + P_HEALTH] < 100) { g[p + P_HEALTH] += 1; g[mo + M_HEALTH] += 1; }
      var a = g[p + P_AMMO]; let ma = g[p + P_MAXA]; if ((clock & 15) == 0) { a = min(ma, a + 1); } if (dive) { a = min(ma, a + 2); } g[p + P_AMMO] = a;
      if (g[mo + M_REACT] != 0) { g[mo + M_REACT] -= 1; } else {
        let an = g[mo + M_ANG] + (g[p + P_CT] << 16u); g[mo + M_ANG] = an; g[G_ONGROUND] = select(0, 1, z <= g[mo + M_FLOORZ]); let cf = g[p + P_CF]; let cs = g[p + P_CS];
        if (g[G_ONGROUND] != 0) {
          var k = 4; if (sq == 1) { k = select(5, 7, dive); } if (sq == 2 && !suit) { k = 2; }
          let pf = (cf * 2048 * k) >> 2u; let ps = (cs * 2048 * k) >> 2u; let a2 = an - ANG90;
          if (cf != 0) { g[mo + M_MX] += mul(pf, fcos(an)); g[mo + M_MY] += mul(pf, fsin(an)); } if (cs != 0) { g[mo + M_MX] += mul(ps, fcos(a2)); g[mo + M_MY] += mul(ps, fsin(a2)); }
        }
        if ((cf != 0 || cs != 0) && g[mo + M_STATE] == 149) { setst(mo, 150); }
      }
      let mx = g[mo + M_MX]; let my = g[mo + M_MY]; let bob = min(16 * U, (mul(mx, mx) + mul(my, my)) >> 2u); g[p + P_BOB] = bob;
      if (g[G_ONGROUND] == 0 || (g[p + P_CHEATS] & 4) != 0) { g[p + P_VIEWZ] = z + g[p + P_VH]; }
      else {
        var vh = g[p + P_VH] + g[p + P_DVH]; var dv = g[p + P_DVH]; if (vh > 41 * U) { vh = 41 * U; dv = 0; } if (vh < 41 * U / 2) { vh = 41 * U / 2; if (dv <= 0) { dv = 1; } }
        if (dv != 0) { dv += U / 4; if (dv == 0) { dv = 1; } } g[p + P_VH] = vh; g[p + P_DVH] = dv;
        g[p + P_VIEWZ] = min(z + vh + mul(bob / 2, g[T_SINE + ((409 * clock) & 8191)]), g[mo + M_CEILZ] - 4 * U);
      }
      push(OP_PLAYER2, p, mo, 0); let s = g[mo + M_SEC]; let sp = g[s + C_SPECIAL];
      if (sp != 0 && z == g[s + C_FLOOR]) {
        let t32 = (clock & 31) == 0;
        switch (sp) {
          case 5: { if (!suit && t32) { push5(OP_DAMAGE, mo, 0, 0, 10, 0); } } case 7: { if (!suit && t32) { push5(OP_DAMAGE, mo, 0, 0, 5, 0); } }
          case 4, 16: { var hurt = !suit; if (suit) { hurt = rnd() < 5; } if (hurt && t32) { push5(OP_DAMAGE, mo, 0, 0, 20, 0); } }
          case 9: { g[p + P_SECRETS] += 1; g[s + C_SPECIAL] = 0; }
          case 11: { g[p + P_CHEATS] &= ~2; push(OP_SPEC11, p, 0, 0); if (t32) { push5(OP_DAMAGE, mo, 0, 0, 20, 0); } }
          default: { g[G_FATAL] = 12; }
        }
      }
    }
    case OP_SPEC11: { if (g[A + P_HEALTH] <= 10) { exit_level(false); } }
    case OP_PLAYER2: {
      let p = A; let mo = B; if ((g[p + P_CB] & 128) != 0) { g[p + P_CB] = 0; } let cb = g[p + P_CB];
      if ((cb & 4) != 0) {
        var w = (cb >> 3u) & 7; if (w == 0 && g[p + P_OWN + 7] != 0 && !(g[p + P_READY] == 7 && g[p + P_POW + 1] != 0)) { w = 7; }
        if (w == 2 && g[G_EDITION] == 3 && g[p + P_OWN + 8] != 0 && g[p + P_READY] != 8) { w = 8; }
        if (owned(p, w) && g[p + P_READY] != w && !(g[G_EDITION] == 0 && (w == 5 || w == 6))) { g[p + P_PEND] = w; }
      }
      push(OP_POWERS, p, mo, 0); push(OP_PSPREND, p, 0, 0); push(OP_PSPR, p, 4, 0); push(OP_PSPR, p, 0, 0);
      if ((cb & 2) != 0) { if (g[p + P_USEDN] == 0) { g[p + P_USEDN] = 1; push(OP_USE, mo, 0, 0); } } else { g[p + P_USEDN] = 0; }
    }
    case OP_USE: {
      let x = g[A + M_X]; let y = g[A + M_Y]; trace(x, y, x + 64 * fcos(g[A + M_ANG]), y + 64 * fsin(g[A + M_ANG]), false);
      while (next_crossing(U)) { let l = iwhat;
        if (g[l + L_SPECIAL] == 0) { opening(l); if (g[G_OPRANGE] <= 0) { snd(A, sfx_noway); return; } continue; }
        push(OP_USESPEC, l, line_side(x, y, l), A); return; }
    }
    case OP_POWERS: {
      let p = A; let w = p + P_POW; if (g[w + 1] != 0) { g[w + 1] += 1; } if (g[w] != 0) { g[w] -= 1; } if (g[w + 2] != 0) { g[w + 2] -= 1; if (g[w + 2] == 0) { g[B + M_FLAGS] &= ~MF_SHADOW; } }
      if (g[w + 5] != 0) { g[w + 5] -= 1; } if (g[w + 3] != 0) { g[w + 3] -= 1; } if (g[p + P_RED] != 0) { g[p + P_RED] -= 1; } if (g[p + P_BONUS] != 0) { g[p + P_BONUS] -= 1; } if (g[p + P_BLUE] != 0) { g[p + P_BLUE] -= 1; }
      var f = 0; if (g[w] != 0) { if (g[w] > 128 || (g[w] & 8) != 0) { f = 32; } } else if (g[w + 5] != 0) { if (g[w + 5] > 128 || (g[w + 5] & 8) != 0) { f = 1; } } g[p + P_FIXCM] = f;
      // for the eye only: how far the view has sunk while diving
      g[p + P_DIVET] = clamp(g[p + P_DIVET] + select(-1, 1, g[p + P_DIVE] != 0), 0, 8);
    }
    case OP_SPAWNPL: {    // A number B C place in units D angle in degrees
      let p = plofs(A); if (g[p + P_IN] == 0) { return; } if (g[p + P_LIFE] == 2) { reborn(p); }
      let mo = spawn(B << 16u, C << 16u, ONFLOOR, MT_PLAYER); g[mo + M_FLAGS] |= A << 26u; g[mo + M_ANG] = ANG45 * (D / 45); g[mo + M_PLAYER] = A + 1; g[mo + M_HEALTH] = g[p + P_HEALTH]; g[p + P_MO] = mo;
      g[p + P_LIFE] = 0; g[p + P_REFIRE] = 0; g[p + P_RED] = 0; g[p + P_BONUS] = 0; g[p + P_XLIGHT] = 0; g[p + P_FIXCM] = 0; g[p + P_MSG] = 0; g[p + P_VH] = 41 * U;
      g[p + P_PS] = 0; g[p + P_PS + 4] = 0; g[p + P_PEND] = g[p + P_READY]; if (g[G_DM] != 0) { for (var i = 0; i < 6; i++) { g[p + P_KEYS + i] = 1; } } push(OP_BRINGUP, p, 0, 0);
    }
    default: {}
  }
}

// Monsters (chapter 06, variant section 4)
fn face(m: i32) { let t = g[m + M_TARGET]; if (t == 0) { return; } g[m + M_FLAGS] &= ~MF_AMBUSH; g[m + M_ANG] = r2a(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]); if ((g[t + M_FLAGS] & MF_SHADOW) != 0) { g[m + M_ANG] += subr() << 21u; } }
fn dist_to(m: i32, t: i32) -> i32 { return adist(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]); }
fn near(m: i32) -> bool { let t = g[m + M_TARGET]; return dist_to(m, t) < 44 * U + ti(g[t + M_TYPE], TI_RADIUS); }
fn turn_to(m: i32, an: i32) { let s = ti(g[m + M_TYPE], TI_SPEED); g[m + M_ANG] = an; g[m + M_MX] = mul(s, fcos(an)); g[m + M_MY] = mul(s, fsin(an)); }
fn fastm() -> bool { return g[G_SKILL] == 4 || g[G_FAST] != 0; }
fn charge(m: i32) {
  let t = g[m + M_TARGET]; if (t == 0) { return; } g[m + M_FLAGS] |= MF_SKULLFLY; snd(m, ti(g[m + M_TYPE], TI_ATKSND)); face(m);
  let an = g[m + M_ANG]; g[m + M_MX] = mul(20 * U, fcos(an)); g[m + M_MY] = mul(20 * U, fsin(an)); let n = max(1, dist_to(m, t) / (20 * U)); g[m + M_MZ] = (g[t + M_Z] + (g[t + M_HEIGHT] >> 1u) - g[m + M_Z]) / n;
}
fn step_mon1(op: i32) {
  switch (op) {
    case OP_SEE: { R = select(0, 1, cansee(A, B)); }
    // looking for a player: A monster B all around C looked at so far D the last slot + 1
    case OP_LOOKPL: {
      let m = A; let stop = select(D - 1, (g[m + M_LOOK] - 1) & 3, D == 0); var c = C;
      for (var i = 0; i < 20; i++) {
        let k = g[m + M_LOOK]; let p = plofs(k);
        if (g[p + P_IN] != 0) {
          if (c == 2 || k == stop) { R = 0; return; } c++;
          if (g[p + P_HEALTH] > 0) { push5(OP_LOOKPL2, m, B, c, stop + 1, 0); push(OP_SEE, m, g[p + P_MO], 0); return; }
        }
        g[m + M_LOOK] = (k + 1) & 3;
      }
      R = 0;
    }
    case OP_LOOKPL2: {
      let m = A; let t = g[plofs(g[m + M_LOOK]) + P_MO]; var ok = R != 0;
      if (ok && B == 0) { let d = u32(r2a(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]) - g[m + M_ANG]); if (d > 0x40000000u && d < 0xC0000000u && dist_to(m, t) > 64 * U) { ok = false; } }
      if (ok) { g[m + M_TARGET] = t; R = 1; } else { g[m + M_LOOK] = (g[m + M_LOOK] + 1) & 3; push5(OP_LOOKPL, m, B, C, D, 0); }
    }
    case A_LOOK_FOR_A_TARGET: {
      let m = A; g[m + M_THRESH] = 0; let t = g[g[m + M_SEC] + C_SNDTGT];
      if (t != 0 && (g[t + M_FLAGS] & MF_SHOOTABLE) != 0) { g[m + M_TARGET] = t; if ((g[m + M_FLAGS] & MF_AMBUSH) == 0) { R = 1; push(OP_LOOK3, m, 0, 0); return; } push(OP_LOOK2, m, 0, 0); push(OP_SEE, m, t, 0); return; }
      push(OP_LOOK3, m, 0, 0); push(OP_LOOKPL, m, 0, 0);
    }
    case OP_LOOK2: { push(OP_LOOK3, A, 0, 0); if (R == 0) { push(OP_LOOKPL, A, 0, 0); } }
    case OP_LOOK3: {
      if (R == 0) { return; } let t = g[A + M_TYPE]; var s = ti(t, TI_SEESND);
      if (s == sfx_posit1 || s == sfx_posit2 || s == sfx_posit3) { s = sfx_posit1 + rnd() % 3; } else if (s == sfx_bgsit1 || s == sfx_bgsit2) { s = sfx_bgsit1 + rnd() % 2; }
      if (s != 0) { if (t == MT_SPIDER_MASTERMIND || t == MT_CYBERDEMON) { snd0(s); } else { snd(A, s); } } push(OP_STATE, A, ti(t, TI_SEE), 0);
    }
    // ---- chasing
    case A_CHASE, A_ARCH_VILE_CHASE, A_CHASE_WITH_HOOF_STEP, A_CHASE_WITH_METAL_STEP, A_CHASE_WITH_ARACHNOTRON_STEP: {
      let m = A; if (op == A_CHASE_WITH_HOOF_STEP) { snd(m, sfx_hoof); } if (op == A_CHASE_WITH_METAL_STEP) { snd(m, sfx_metal); } if (op == A_CHASE_WITH_ARACHNOTRON_STEP) { snd(m, sfx_bspwlk); }
      if (g[m + M_REACT] != 0) { g[m + M_REACT] -= 1; } let t = g[m + M_TARGET];
      if (g[m + M_THRESH] != 0) { if (t == 0 || g[t + M_HEALTH] <= 0) { g[m + M_THRESH] = 0; } else { g[m + M_THRESH] -= 1; } }
      if (g[m + M_DIR] < 8) { let a = g[m + M_ANG] & (-0x20000000); let d = a - (g[m + M_DIR] << 29u); g[m + M_ANG] = a + select(select(0, ANG45, d < 0), -ANG45, d > 0); }
      if (t == 0 || (g[t + M_FLAGS] & MF_SHOOTABLE) == 0) { push(OP_CHLOST, m, 0, 0); push(OP_LOOKPL, m, 1, 0); return; }
      if ((g[m + M_FLAGS] & MF_JUSTATTACKED) != 0) { g[m + M_FLAGS] &= ~MF_JUSTATTACKED; if (!fastm()) { push(OP_NEWDIR, m, 0, 0); } return; }
      R = 0; push(OP_CHMELEE, m, 0, 0); if (ti(g[m + M_TYPE], TI_MELEE) != 0 && near(m)) { push(OP_SEE, m, t, 0); }
    }
    case OP_CHLOST: { if (R == 0) { push(OP_STATE, A, ti(g[A + M_TYPE], TI_SPAWN), 0); } }
    case OP_CHMELEE: {
      let m = A; let ty = g[m + M_TYPE]; if (R != 0) { snd(m, ti(ty, TI_ATKSND)); push(OP_STATE, m, ti(ty, TI_MELEE), 0); return; }
      R = 0; push(OP_CHSHOOT, m, 0, 0); if (ti(ty, TI_MISSILE) != 0 && (fastm() || g[m + M_COUNT] == 0)) { push(OP_DECIDE, m, 0, 0); push(OP_SEE, m, g[m + M_TARGET], 0); }
    }
    case OP_DECIDE: {     // chapter 06 section 3.2
      let m = A; if (R == 0) { return; } if ((g[m + M_FLAGS] & MF_JUSTHIT) != 0) { g[m + M_FLAGS] &= ~MF_JUSTHIT; return; }
      R = 0; if (g[m + M_REACT] != 0) { return; } let ty = g[m + M_TYPE]; var d = dist_to(m, g[m + M_TARGET]) - 64 * U; if (ti(ty, TI_MELEE) == 0) { d -= 128 * U; } d = d >> 16u;
      if (ty == MT_ARCH_VILE && d > 896) { return; } if (ty == MT_REVENANT) { if (d < 196) { return; } d = d >> 1u; }
      if (ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL) { d = d >> 1u; } d = min(d, 200); if (ty == MT_CYBERDEMON) { d = min(d, 160); }
      if (rnd() >= d) { R = 1; }
    }
    case OP_CHSHOOT: {
      let m = A; if (R != 0) { push(OP_JUSTATT, m, 0, 0); push(OP_STATE, m, ti(g[m + M_TYPE], TI_MISSILE), 0); return; }
      if (g[G_NET] != 0 && g[m + M_THRESH] == 0) { push(OP_CHNET, m, 0, 0); push(OP_SEE, m, g[m + M_TARGET], 0); } else { push(OP_CHWALK, m, 0, 0); }
    }
    case OP_JUSTATT: { g[A + M_FLAGS] |= MF_JUSTATTACKED; }
    case OP_CHNET: { push(OP_CHNET2, A, R, 0); if (R == 0) { push(OP_LOOKPL, A, 1, 0); } }
    default: {}
  }
}
fn step_mon2(op: i32) {
  switch (op) {
    case OP_CHNET2: { if (B != 0 || R == 0) { push(OP_CHWALK, A, 0, 0); } }
    case OP_CHWALK: { push(OP_CHNOISE, A, 0, 0); g[A + M_COUNT] -= 1; if (g[A + M_COUNT] < 0) { push(OP_NEWDIR, A, 0, 0); } else { push(OP_CHWALK2, A, 0, 0); push(OP_PMOVE, A, 0, 0); } }
    case OP_CHWALK2: { if (R == 0) { push(OP_NEWDIR, A, 0, 0); } }
    case OP_CHNOISE: { let s = ti(g[A + M_TYPE], TI_ACTSND); if (s != 0) { if (rnd() < 3) { snd(A, s); } } }
    // ---- walking
    case OP_PMOVE: {
      let m = A; let d = g[m + M_DIR]; R = 0; if (d == 8) { return; } if (d < 0 || d > 8) { g[G_FATAL] = 13; return; }
      var s = ti(g[m + M_TYPE], TI_SPEED); if ((g[m + M_FLAGS] & MF_FLOAT) == 0 && sq_at(g[m + M_X], g[m + M_Y]) == 1) { s = max(1, s >> 1u); }
      var dx = 0; var dy = 0; if (d == 0) { dx = U; } if (d == 4) { dx = -U; } if (d == 2) { dy = U; } if (d == 6) { dy = -U; } if (d == 1 || d == 7) { dx = 47000; } if (d == 3 || d == 5) { dx = -47000; } if (d == 1 || d == 3) { dy = 47000; } if (d == 5 || d == 7) { dy = -47000; }
      push(OP_PMOVE2, m, 0, 0); push(OP_TRYMOVE, m, g[m + M_X] + s * dx, g[m + M_Y] + s * dy);
    }
    case OP_PMOVE2: {
      let m = A; let fl = g[m + M_FLAGS]; if (R != 0) { g[m + M_FLAGS] = fl & ~MF_INFLOAT; if ((fl & MF_FLOAT) == 0) { g[m + M_Z] = g[m + M_FLOORZ]; } R = 1; return; }
      if ((fl & MF_FLOAT) != 0 && g[G_FLOATOK] != 0) { g[m + M_Z] += select(-4 * U, 4 * U, g[m + M_Z] < g[G_TMFLOOR]); g[m + M_FLAGS] |= MF_INFLOAT; R = 1; return; }
      if (g[G_NSPEC] == 0) { R = 0; return; } g[m + M_DIR] = 8; R = 0; push(OP_PMUSE, m, 0, 1);
    }
    case OP_PMUSE: { let good = B | select(R, 0, C != 0); let n = g[G_NSPEC] - 1; g[G_NSPEC] = n; if (n < 0) { R = good; return; } push(OP_PMUSE, A, good, 0); push(OP_USESPEC, g[SPECHIT + n], 0, A); }
    case OP_TRYWALK: { g[A + M_DIR] = B; push(OP_TRYWALK2, A, 0, 0); push(OP_PMOVE, A, 0, 0); }
    case OP_TRYWALK2: { if (R != 0) { g[A + M_COUNT] = rnd() & 15; R = 1; } }
    case OP_NEWDIR: {     // A monster B stage C old D back E, F first and second wish H place in the round
      let m = A; var st = B; var old = C; var back = D; var d1 = E; var d2 = F; var k = H; if (st > 0 && R != 0) { return; }
      let t = g[m + M_TARGET]; if (t == 0) { g[G_FATAL] = 10; return; } let dx = g[t + M_X] - g[m + M_X]; let dy = g[t + M_Y] - g[m + M_Y]; var go = -1;
      loop {
        switch (st) {
          case 0: { old = g[m + M_DIR]; back = select(8, (old + 4) & 7, old != 8); d1 = select(select(8, 4, dx < -10 * U), 0, dx > 10 * U); d2 = select(select(8, 2, dy > 10 * U), 6, dy < -10 * U);
            if (d1 != 8 && d2 != 8) { let g1 = select(select(1, 7, dy < 0), select(3, 5, dy < 0), dx < 0); if (g1 != back) { go = g1; } } st = 1; }
          case 1: { if (rnd() > 200 || abs(dy) > abs(dx)) { let s = d1; d1 = d2; d2 = s; } if (d1 == back) { d1 = 8; } if (d2 == back) { d2 = 8; } if (d1 != 8) { go = d1; } st = 2; }
          case 2: { if (d2 != 8) { go = d2; } st = 3; }
          case 3: { if (old != 8) { go = old; } st = 4; }
          case 4: { st = select(6, 5, (rnd() & 1) != 0); k = select(7, 0, st == 5); }
          case 5: { if (k > 7) { st = 7; } else { if (k != back) { go = k; } k++; } }
          case 6: { if (k < 0) { st = 7; } else { if (k != back) { go = k; } k--; } }
          case 7: { if (back != 8) { go = back; } st = 8; }
          default: { g[m + M_DIR] = 8; return; }
        }
        if (go >= 0) { push7(OP_NEWDIR, m, st, old, back, d1, d2, k); push(OP_TRYWALK, m, go, 0); return; }
      }
    }
    // ---- attacks
    case A_FACE_TARGET: { face(A); }
    case A_ZOMBIEMAN_SHOT, A_SHOTGUN_GUY_SHOT, A_CHAINGUNNER_SHOT: {
      if (g[A + M_TARGET] == 0) { return; } face(A); snd(A, select(sfx_shotgn, sfx_pistol, op == A_ZOMBIEMAN_SHOT));
      push5(OP_MBULLETS, A, select(1, 3, op == A_SHOTGUN_GUY_SHOT), g[A + M_ANG], 0, 1); push5(OP_AIM, A, g[A + M_ANG], 2048 * U, 1, 0);
    }
    case OP_MBULLETS: { let sl = select(D, R, E != 0); if (B == 0) { return; } push5(OP_MBULLETS, A, B - 1, C, sl, 0); let an = C + (subr() << 20u); let d = (rnd() % 5 + 1) * 3; push7(OP_SHOOT, A, an, 2048 * U, sl, d, 24 | 512, 0); }
    default: {}
  }
}
fn step_mon3(op: i32) {
  switch (op) {
    case A_CHAINGUNNER_KEEPS_FIRING, A_MASTERMIND_KEEPS_FIRING: {
      face(A); if (rnd() < select(10, 40, op == A_CHAINGUNNER_KEEPS_FIRING)) { return; } let t = g[A + M_TARGET]; R = 0; push(OP_KEEP, A, 0, 0); if (t != 0 && g[t + M_HEALTH] > 0) { push(OP_SEE, A, t, 0); }
    }
    case OP_KEEP: { if (R == 0) { push(OP_STATE, A, ti(g[A + M_TYPE], TI_SEE), 0); } }
    case A_IMP_ATTACK, A_DEMON_BITE, A_CACODEMON_ATTACK, A_BARON_ATTACK, A_REVENANT_PUNCH: {
      if (g[A + M_TARGET] == 0) { return; } if (op != A_BARON_ATTACK) { face(A); } R = 0; push(OP_CLAW, A, op, 0); if (near(A)) { push(OP_SEE, A, g[A + M_TARGET], 0); }
    }
    case OP_CLAW: {
      let t = g[A + M_TARGET]; if (R == 0) { var mt = 0; if (B == A_IMP_ATTACK) { mt = MT_IMP_SHOT; } if (B == A_CACODEMON_ATTACK) { mt = MT_CACODEMON_SHOT; } if (B == A_BARON_ATTACK) { mt = MT_BARON_SHOT; } if (mt != 0) { push(OP_MISSILE, A, mt, 0); } return; }
      var d = 0; switch (B) { case A_IMP_ATTACK: { snd(A, sfx_claw); d = (rnd() % 8 + 1) * 3; } case A_DEMON_BITE: { d = (rnd() % 10 + 1) * 4; } case A_CACODEMON_ATTACK: { d = (rnd() % 6 + 1) * 10; }
        case A_BARON_ATTACK: { snd(A, sfx_claw); d = (rnd() % 8 + 1) * 10; } default: { d = (rnd() % 10 + 1) * 6; snd(A, sfx_skepch); } }
      push5(OP_DAMAGE, t, A, A, d, 0); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 32, 2, 0);
    }
    case A_CYBERDEMON_ROCKET: { if (g[A + M_TARGET] != 0) { face(A); push(OP_MISSILE, A, MT_ROCKET, 0); } }
    case A_ARACHNOTRON_SHOT: { if (g[A + M_TARGET] != 0) { face(A); push(OP_MISSILE, A, MT_ARACHNOTRON_SHOT, 0); } }
    case OP_MISSILE: {    // A monster B type C how much higher D target, if not the monster's own
      let t = select(select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0), D, D != 0); let z = g[A + M_Z] + C; let m = spawn(g[A + M_X], g[A + M_Y], z + 32 * U, B); g[G_MISS] = m; snd(m, ti(B, TI_SEESND)); g[m + M_TARGET] = A;
      var an = r2a(g[t + M_X] - g[A + M_X], g[t + M_Y] - g[A + M_Y]); if ((g[t + M_FLAGS] & MF_SHADOW) != 0) { an += subr() << 20u; } turn_to(m, an);
      g[m + M_MZ] = (g[t + M_Z] - z) / max(1, dist_to(A, t) / max(1, ti(B, TI_SPEED))); push(OP_MISSCHK, m, 0, 0);
    }
    case A_REVENANT_SWING: { if (g[A + M_TARGET] != 0) { face(A); snd(A, sfx_skeswg); } }
    case A_REVENANT_LAUNCH: { if (g[A + M_TARGET] != 0) { face(A); push(OP_HOMESET, g[A + M_TARGET], 0, 0); push(OP_MISSILE, A, MT_REVENANT_MISSILE, 16 * U); } }
    case OP_HOMESET: { let m = g[G_MISS]; g[m + M_X] += g[m + M_MX]; g[m + M_Y] += g[m + M_MY]; g[m + M_TRACER] = A; }
    case A_HOMING: {
      let m = A; if ((g[G_GAMECLOCK] & 3) != 0) { return; } puff(g[m + M_X], g[m + M_Y], g[m + M_Z]);
      let s = spawn(g[m + M_X] - g[m + M_MX], g[m + M_Y] - g[m + M_MY], g[m + M_Z], MT_SMOKE); g[s + M_MZ] = U; shorten(s, 3); let t = g[m + M_TRACER]; if (t == 0) { return; } if (g[t + M_HEALTH] <= 0) { return; }
      let to = r2a(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]); var an = g[m + M_ANG];
      if (to != an) { if (u32(to - an) > 0x80000000u) { an -= 0x0C000000; if (u32(to - an) < 0x80000000u) { an = to; } } else { an += 0x0C000000; if (u32(to - an) > 0x80000000u) { an = to; } } } turn_to(m, an);
      let n = max(1, dist_to(m, t) / ti(g[m + M_TYPE], TI_SPEED)); let cl = (g[t + M_Z] + 40 * U - g[m + M_Z]) / n; g[m + M_MZ] += select(U / 8, -U / 8, cl < g[m + M_MZ]);
    }
    case A_MANCUBUS_READY: { face(A); snd(A, sfx_manatk); }
    case A_MANCUBUS_VOLLEY_1, A_MANCUBUS_VOLLEY_2, A_MANCUBUS_VOLLEY_3: {
      face(A); let w = 0x08000000; var a = w; var b = w; var c = 0; if (op == A_MANCUBUS_VOLLEY_2) { a = -w; b = -2 * w; } if (op == A_MANCUBUS_VOLLEY_3) { a = 0; b = w / 2; c = -w / 2; }
      g[A + M_ANG] += a; push(OP_TURNMISS, b, 0, 0); push(OP_MISSILE, A, MT_MANCUBUS_SHOT, 0); if (c != 0) { push(OP_TURNMISS, c, 0, 0); } push(OP_MISSILE, A, MT_MANCUBUS_SHOT, 0);
    }
    default: {}
  }
}
fn step_mon4(op: i32) {
  switch (op) {
    case OP_TURNMISS: { let m = g[G_MISS]; turn_to(m, g[m + M_ANG] + A); }
    case A_ARCH_VILE_START: { snd(A, sfx_vilatk); }
    case A_ARCH_VILE_MARK: { let t = g[A + M_TARGET]; if (t == 0) { return; } face(A); let f = spawn(g[t + M_X], g[t + M_X], g[t + M_Z], MT_ARCH_VILE_FIRE); g[A + M_TRACER] = f; g[f + M_TARGET] = A; g[f + M_TRACER] = t; push(A_FIRE_FOLLOWS, f, 0, 0); }
    case A_FIRE_FOLLOWS, A_FIRE_FOLLOWS_WITH_CRACKLE, A_FIRE_STARTS: {
      if (op == A_FIRE_FOLLOWS_WITH_CRACKLE) { snd(A, sfx_flame); } if (op == A_FIRE_STARTS) { snd(A, sfx_flamst); }
      let t = g[A + M_TRACER]; if (t == 0) { return; } push(OP_FIREMOVE, A, t, 0); push(OP_SEE, select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0), t, 0);
    }
    case OP_FIREMOVE: { if (R == 0) { return; } unlink(A); g[A + M_X] = g[B + M_X] + 24 * fcos(g[B + M_ANG]); g[A + M_Y] = g[B + M_Y] + 24 * fsin(g[B + M_ANG]); g[A + M_Z] = g[B + M_Z]; linkmo(A); }
    case A_ARCH_VILE_BLAST: { let t = g[A + M_TARGET]; if (t == 0) { return; } face(A); push(OP_VILE2, A, t, 0); push(OP_SEE, A, t, 0); }
    case OP_VILE2: { if (R == 0) { return; } snd(A, sfx_barexp); push(OP_VILE3, A, B, 0); push5(OP_DAMAGE, B, A, A, 20, 0); push5(OP_SPLAT, g[B + M_X], g[B + M_Y], 96, 2, 0); }
    case OP_VILE3: {
      if ((g[A + M_FLAGS] & MF_SURR) != 0) { return; } g[B + M_MZ] = 1000 * U / ti(g[B + M_TYPE], TI_MASS); let f = g[A + M_TRACER]; if (f == 0) { return; }
      let an = g[A + M_ANG]; g[f + M_X] = g[B + M_X] - 24 * fcos(an); g[f + M_Y] = g[B + M_Y] - 24 * fsin(an); push7(OP_BLAST, f, A, 70, 0, IMIN, 0, 0);
    }
    case A_LOST_SOUL_CHARGE: { charge(A); }
    case A_PAIN_ELEMENTAL_ATTACK: {
      if (g[A + M_TARGET] == 0) { return; } face(A); var n = 0; for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && g[o + M_TYPE] == MT_LOST_SOUL) { n++; } } if (n > 20) { return; }
      let st = 4 * U + 3 * (ti(MT_PAIN_ELEMENTAL, TI_RADIUS) + ti(MT_LOST_SOUL, TI_RADIUS)) / 2; let an = g[A + M_ANG]; let s = spawn(g[A + M_X] + mul(st, fcos(an)), g[A + M_Y] + mul(st, fsin(an)), g[A + M_Z] + 8 * U, MT_LOST_SOUL);
      push(OP_SPIT2, A, s, 0); push(OP_TRYMOVE, s, g[s + M_X], g[s + M_Y]);
    }
    case OP_SPIT2: { if (R == 0) { push5(OP_DAMAGE, B, A, A, 10000, 0); } else { g[B + M_TARGET] = g[A + M_TARGET]; charge(B); } }
    case A_PAIN_SOUND: { snd(A, ti(g[A + M_TYPE], TI_PAINSND)); }
    case A_BECOME_PASSABLE: { g[A + M_FLAGS] &= ~MF_SOLID; }
    default: {}
  }
}
fn step_mon5(op: i32) {
  switch (op) {
    case A_DEATH_CRY: { if (!is_monster(A)) { snd(A, ti(g[A + M_TYPE], TI_DEATHSND)); } }
    case A_EXPLODE: {
      let o = g[A + M_TARGET]; push7(OP_BLAST, A, o, 128, 0, IMIN, 0, 0);
      if (g[A + M_TYPE] == MT_BARREL) { let p = select(0, pl_of(o), o != 0); push5(OP_SPLAT, g[A + M_X], g[A + M_Y], 128, select(2, 1, p != 0), p); }
    }
    // ---- the Icon of Sin
    case A_ICON_WAKES: { var n = 0; for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && g[o + M_TYPE] == MT_CUBE_TARGET && n < 32) { g[ICONT + n] = o; n++; } } g[G_NICON] = n; g[G_ICONAT] = 0; snd0(sfx_bossit); }
    case A_ICON_PAIN: { snd0(sfx_bospn); }
    case A_ICON_DEATH_EXPLOSIONS: { push(OP_ICLOOP, A, g[A + M_X] - 196 * U, 0); }
    case OP_ICLOOP: { if (B >= g[A + M_X] + 320 * U) { snd0(sfx_bosdth); return; } push(OP_ICLOOP, A, B + 8 * U, 0); push(OP_ICEXP, B, g[A + M_Y] - 320 * U, 0); }
    case OP_ICEXP: { let m = spawn(A, B, 128 + rnd() * 2 * U, MT_ROCKET); g[m + M_MZ] = rnd() * 512; push(OP_SHORT7, m, 0, 0); push(OP_STATE, m, 799, 0); }
    case OP_SHORT7: { shorten(A, 7); }
    case A_ICON_EXPLOSION_AGAIN: { push(OP_ICEXP, g[A + M_X] + subr() * 2048, g[A + M_Y], 0); }
    case A_ICON_ENDS_LEVEL: { exit_level(false); }
    case A_SPIT_CUBE: {
      g[G_ICFLIP] ^= 1; if (g[G_SKILL] <= 1 && g[G_ICFLIP] == 0) { return; } if (g[G_NICON] == 0) { return; }
      let t = g[ICONT + g[G_ICONAT]]; g[G_ICONAT] = (g[G_ICONAT] + 1) % g[G_NICON]; push(OP_CUBESET, A, t, 0); push5(OP_MISSILE, A, MT_SPAWN_CUBE, 0, t, 0);
    }
    case OP_CUBESET: { let m = g[G_MISS]; g[m + M_TARGET] = B; let my = g[m + M_MY]; let tc = stf(g[m + M_STATE], 2); if (my != 0 && tc != 0) { g[m + M_REACT] = (g[B + M_Y] - g[A + M_Y]) / my / tc; } snd0(sfx_bospit); }
    case A_CUBE_FLIES, A_CUBE_FLIES_WITH_SOUND: {
      if (op == A_CUBE_FLIES_WITH_SOUND) { snd(A, sfx_boscub); } g[A + M_REACT] -= 1; if (g[A + M_REACT] != 0) { return; }
      let t = select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0); let x = g[t + M_X]; let y = g[t + M_Y]; let z = g[t + M_Z]; let f = spawn(x, y, z, MT_SPAWN_FIRE); snd(f, sfx_telept); let r = rnd(); var k = MT_BARON;
      if (r < 50) { k = MT_IMP; } else if (r < 90) { k = MT_DEMON; } else if (r < 120) { k = MT_SPECTRE; } else if (r < 130) { k = MT_PAIN_ELEMENTAL; } else if (r < 160) { k = MT_CACODEMON; } else if (r < 162) { k = MT_ARCH_VILE; } else if (r < 172) { k = MT_REVENANT; } else if (r < 192) { k = MT_ARACHNOTRON; } else if (r < 222) { k = MT_MANCUBUS; } else if (r < 246) { k = MT_HELL_KNIGHT; }
      let m = spawn(x, y, z, k); push(OP_REMOVE, A, 0, 0); push(OP_TELEMOVE, m, x, y); push(OP_CUBE2, m, 0, 0); push(OP_LOOKPL, m, 1, 0);
    }
    default: {}
  }
}
fn step_mon6(op: i32) {
  switch (op) {
    case OP_CUBE2: { if (R != 0) { push(OP_STATE, A, ti(g[A + M_TYPE], TI_SEE), 0); } }
    default: {}
  }
}

// Doors, floors, stairs, ceilings, lifts, lights, switches, teleports (chapter 08)


fn nb(l: i32, s: i32) -> i32 { if ((g[l + L_FLAGS] & 4) == 0) { return 0; } let f = g[l + L_FS]; return select(f, g[l + L_BS], f == s); }
// 0 lowest floor, 1 highest floor, 2 next floor, 3 lowest ceiling, 4 highest ceiling, 5 darkest light, 6 brightest light
fn around(s: i32, what: i32) -> i32 {
  var v = 0; var lim = g[s + C_FLOOR]; var n = 0;
  switch (what) { case 0: { v = lim; } case 1: { v = -500 * U; } case 2: { v = IMAX; } case 3: { v = IMAX; } case 5: { v = g[s + C_LIGHT]; } default: {} }
  for (var i = 0; i < g[s + C_LN]; i++) {
    let o = nb(g[g[s + C_LB] + i], s); if (o == 0) { continue; } let f = g[o + C_FLOOR]; let c = g[o + C_CEIL]; let l = g[o + C_LIGHT];
    switch (what) {
      case 0: { v = min(v, f); } case 1: { v = max(v, f); }
      case 2: { if (f > lim) { v = min(v, f); n++; if (n == 22) { lim = f; } if (n > 22) { g[G_FATAL] = 6; } } }
      case 3: { v = min(v, c); } case 4: { v = max(v, c); } case 5: { v = min(v, l); } default: { v = max(v, l); }
    }
  }
  if (what == 2 && n == 0) { return g[s + C_FLOOR]; } return v;
}
fn next_tagged(tag: i32, after: i32) -> i32 { for (var i = after + 1; i < g[G_NUMSEC]; i++) { if (g[g[G_SECS] + i * CS + C_TAG] == tag) { return i; } } return -1; }
fn mover(kind: i32, sec: i32) -> i32 { let m = alloc(kind); if (kind <= K_LIFT) { g[sec + C_DATA] = m; } return m; }
fn new_floor(s: i32, ty: i32, crush: i32, dir: i32, goal: i32, speed: i32, sp: i32, fl: i32) {
  let m = mover(K_FLOOR, s); g[m + V_0] = ty; g[m + V_1] = crush; g[m + V_2] = s; g[m + V_3] = dir; g[m + V_4] = sp; g[m + V_5] = fl; g[m + V_6] = goal; g[m + V_7] = speed;
}
fn new_door(s: i32, ty: i32, top: i32, dir: i32, wait: i32, left: i32) {
  let m = mover(K_DOOR, s); g[m + V_0] = ty; g[m + V_1] = s; g[m + V_2] = top; g[m + V_3] = select(2 * U, 8 * U, ty >= 5); g[m + V_4] = dir; g[m + V_5] = wait; g[m + V_6] = left;
}
fn new_strobe(s: i32, dark: i32, sync: bool) {
  let m = mover(K_STROBE, s); let lo = around(s, 5); let hi = g[s + C_LIGHT]; g[m + V_0] = s; g[m + V_2] = select(lo, 0, lo == hi); g[m + V_3] = hi; g[m + V_4] = dark; g[m + V_5] = 5;
  g[s + C_SPECIAL] = 0; if (sync) { g[m + V_1] = 1; } else { g[m + V_1] = (rnd() & 7) + 1; }
}
fn exit_level(secret: bool) {
  g[G_SECRETEXIT] = select(0, 1, secret && !(g[G_EDITION] == 3 && lump(vec2(0x3350414d, 0x31)) < 0)); g[G_ACTION] = GA_COMPLETED;
}
fn shortest_texture(s: i32) -> i32 {
  var v = IMAX; for (var i = 0; i < g[s + C_LN]; i++) { let l = g[g[s + C_LB] + i]; if ((g[l + L_FLAGS] & 4) == 0) { continue; }
    for (var k = 0; k < 2; k++) { let d = g[l + L_SD0 + k]; if (d >= 0) { v = min(v, g[TEXB + g[g[G_SIDES] + d * DS + D_BOT] * 8 + 3] << 16u); } } }
  return v;
}
// Starts what a line does: class, type; tag; the line or 0. Answers whether something started.
fn start(cls: i32, ty: i32, amount: i32, tag: i32, l: i32) -> bool {
  var ok = false; let fs = select(0, g[l + L_FS], l != 0);
  if (cls == 5 && ty >= 3) { for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_CEIL && g[t + V_7] == tag && g[t + V_6] == 0 && g[t + V_9] != 0) { g[t + V_6] = g[t + V_8]; } } }
  if (cls == 7 && ty == 0) { for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_LIFT && g[t + V_9] == tag && g[t + V_6] == 3) { g[t + V_6] = g[t + V_7]; } } }
  if (cls == 6 || cls == 8) {
    for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) {
      if (cls == 6 && g[t] == K_CEIL && g[t + V_7] == tag && g[t + V_6] != 0 && g[t + V_9] != 0) { g[t + V_8] = g[t + V_6]; g[t + V_6] = 0; ok = true; }
      if (cls == 8 && g[t] == K_LIFT && g[t + V_9] == tag && g[t + V_6] != 3) { g[t + V_7] = g[t + V_6]; g[t + V_6] = 3; ok = true; }
    }
    return ok;
  }
  var bright = 0;
  for (var n = next_tagged(tag, -1); n >= 0; n = next_tagged(tag, n)) {
    let s = g[G_SECS] + n * CS; let own = g[s + C_FLOOR]; fuel -= 20;
    if (cls == 9 && ty < 4) {
      if (ty == 0 && bright == 0) { bright = around(s, 6); }
      var v = bright; if (ty == 1) { v = 255; } if (ty == 2) { v = 35; } if (ty == 3) { v = around(s, 5); } g[s + C_LIGHT] = v; ok = true; continue;
    }
    if (g[s + C_DATA] != 0) { continue; }
    ok = true;
    switch (cls) {
      case 9: { new_strobe(s, 35, false); }
      case 1: {
        let top = select(around(s, 3) - 4 * U, g[s + C_CEIL], ty == 1); let close = ty == 1 || ty == 2 || ty == 7;
        new_door(s, ty, top, select(1, -1, close), 150, 0);
        if (close) { snd_sec(s, select(sfx_dorcls, sfx_bdcls, ty == 7)); } else if (top != g[s + C_CEIL]) { snd_sec(s, select(sfx_doropn, sfx_bdopn, ty >= 5)); }
      }
      case 2: {
        var dir = 1; var speed = U; var goal = 0; var crush = 0; var sp = 0; var fl = 0;
        switch (ty) {
          case 0: { dir = -1; goal = around(s, 1); }
          case 1: { dir = -1; goal = around(s, 0); }
          case 2: { dir = -1; speed = 4 * U; goal = around(s, 1); if (goal != own) { goal += 8 * U; } }
          case 3, 9: { goal = min(around(s, 3), g[s + C_CEIL]); if (ty == 9) { goal -= 8 * U; crush = 1; } }
          case 4: { goal = around(s, 2); } case 10: { speed = 4 * U; goal = around(s, 2); }
          case 5: { goal = own + shortest_texture(s); }
          case 7: { goal = own + 24 * U; } case 12: { goal = own + 512 * U; }
          case 8: { goal = own + 24 * U; g[s + C_FPIC] = g[fs + C_FPIC]; g[s + C_SPECIAL] = g[fs + C_SPECIAL]; }
          default: { dir = -1; goal = around(s, 0); fl = g[s + C_FPIC]; var q = s;       // 6: lower and change
            for (var i = 0; i < g[q + C_LN]; i++) {
              let at = g[s + C_LB] + i; if (at >= g[G_LLIST] + g[G_TOTLL]) { break; } let k = g[at]; if ((g[k + L_FLAGS] & 4) == 0) { continue; }
              q = select(g[k + L_FS], g[k + L_BS], g[k + L_FS] == s); if (g[q + C_FLOOR] == goal) { fl = g[q + C_FPIC]; sp = g[q + C_SPECIAL]; break; }
            } }
        }
        new_floor(s, ty, crush, dir, goal, speed, sp, fl);
      }
      case 3: {   // stairs
        let step = select(8, 16, ty == 1) * U; let speed = select(U / 4, 4 * U, ty == 1); var h = own + step; new_floor(s, 0, 10, 1, h, speed, 0, 0);
        var q = s; let flat = g[s + C_FPIC]; var more = true;
        while (more) { more = false;
          for (var i = 0; i < g[q + C_LN]; i++) {
            let k = g[g[q + C_LB] + i]; if ((g[k + L_FLAGS] & 4) == 0 || g[k + L_FS] != q) { continue; } let o = g[k + L_BS]; if (o == 0 || g[o + C_FPIC] != flat) { continue; }
            h += step; if (g[o + C_DATA] != 0) { continue; } q = o; new_floor(q, 0, 10, 1, h, speed, 0, 0); more = true; break;
          } }
        n = g[q + C_NUM];
      }
      case 4: {   // donut
        let ring = nb(g[g[s + C_LB]], s); if (ring == 0) { return true; }
        for (var i = 0; i < g[ring + C_LN]; i++) {
          let k = g[g[ring + C_LB] + i]; let m = g[k + L_BS]; if (m == s) { continue; }
          let goal = select(0, g[m + C_FLOOR], m != 0); let flat = select(22, g[m + C_FPIC], m != 0);
          new_floor(ring, 11, 0, 1, goal, U / 2, 0, flat); new_floor(s, 0, 0, -1, goal, U / 2, 0, 0); break;
        }
      }
      case 5: {
        let m = mover(K_CEIL, s); g[m + V_0] = ty; g[m + V_1] = s; g[m + V_4] = select(U, 2 * U, ty == 4); g[m + V_5] = select(0, 1, ty >= 3); g[m + V_6] = select(-1, 1, ty == 1); g[m + V_7] = g[s + C_TAG];
        if (ty == 0) { g[m + V_2] = own; } else if (ty != 1) { g[m + V_2] = own + 8 * U; } if (ty == 1) { g[m + V_3] = around(s, 4); } if (ty >= 3) { g[m + V_3] = g[s + C_CEIL]; }
        var c = 0; for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_CEIL && g[t + V_9] != 0) { c++; } } g[m + V_9] = select(0, 1, c < 30);
      }
      case 7: {
        let m = mover(K_LIFT, s); g[m + V_0] = s; g[m + V_9] = tag; g[m + V_10] = ty; var speed = 4 * U; var lo = 0; var hi = own; var wait = 105; var ph = 1; var sn = sfx_pstart;
        if (ty == 2) { speed = U / 2; hi = own + amount * U; wait = 0; ph = 0; g[s + C_FPIC] = g[fs + C_FPIC]; sn = sfx_stnmov; }
        else if (ty == 3) { speed = U / 2; hi = around(s, 2); wait = 0; ph = 0; g[s + C_FPIC] = g[fs + C_FPIC]; g[s + C_SPECIAL] = 0; sn = sfx_stnmov; }
        else { lo = around(s, 0); if (ty == 4) { speed = 8 * U; } if (ty == 0) { speed = U; hi = max(own, around(s, 1)); ph = rnd() & 1; } }
        g[m + V_1] = speed; g[m + V_2] = lo; g[m + V_3] = hi; g[m + V_4] = wait; g[m + V_6] = ph; snd_sec(s, sn);
      }
      default: {}
    }
  }
  return ok;
}
// how it is set off (1 cross once 2 cross again 3 use once 4 use again 5 shoot once 6 shoot again), class, type, amount or key (1 blue 2 red 3 yellow)
// as one number: how + class * 10 + type * 1000 + (amount or key) * 100000
const SPECIALS = array<i32, 142>(
  0, 0, 3011, 2011, 11, 3021, 4051, 33, 31, 43,
  1071, 113, 91, 1091, 3202073, 2402073, 1011, 4091, 4023, 21,
  3073, 1073, 3071, 1023, 3025, 3051, 0, 0, 0, 13,
  5021, 0, 0, 0, 0, 2091, 2021, 6021, 1021, 101,
  1051, 53, 2014, 54, 2051, 24, 3016, 3075, 0, 3053,
  2013, 123, 112, 71, 81, 9023, 9021, 61, 7021, 8021,
  1024, 3014, 1074, 14, 3024, 9024, 2402074, 3202074, 3074, 4024,
  2024, 2023, 2052, 3052, 62, 2012, 1012, 4052, 0, 2092,
  92, 1092, 1022, 22, 6022, 0, 3012, 72, 1072, 82,
  12, 3022, 7022, 8022, 9022, 3072, 5022, 102, 2022, 106014,
  1031, 3023, 23, 3013, 3091, 5012, 6012, 7012, 5011, 6011,
  7011, 5013, 6013, 7013, 5014, 6014, 7014, 0, 0, 4021,
  4072, 4071, 4073, 4074, 122, 101, 102, 1033, 4022, 10022,
  10021, 10023, 10024, 106013, 206014, 206013, 306014, 306013, 1094, 2094,
  12023, 5051,);
fn special(n: i32) -> vec4<i32> { if (n < 0 || n > 141) { return vec4(0, 0, 0, 0); } var tab = SPECIALS; let v = tab[n]; return vec4(v % 10, v / 10 % 100, v / 1000 % 100, v / 100000); }
fn change_switch(l: i32, again: bool) {
  if (!again) { g[l + L_SPECIAL] = 0; } let sd = g[G_SIDES] + g[l + L_SD0] * DS;
  for (var i = 0; i < g[G_NUMSW]; i++) { let t = g[SWB + i]; if (t == 0) { continue; } var w = -1;
    if (g[sd + D_TOP] == t) { w = D_TOP; } else if (g[sd + D_MID] == t) { w = D_MID; } else if (g[sd + D_BOT] == t) { w = D_BOT; } if (w < 0) { continue; }
    if (g[BTN + 3] != 0) { snd_sec(g[BTN + 4], sfx_swtchn); } else { snd0(sfx_swtchn); }
    g[sd + w] = g[SWB + (i ^ 1)];
    if (again) { var at = -1; for (var b = 0; b < 16; b++) { let q = BTN + b * 5; if (g[q + 3] != 0 && g[q] == l) { return; } if (g[q + 3] == 0 && at < 0) { at = q; } }
      if (at < 0) { g[G_FATAL] = 7; return; } g[at] = l; g[at + 1] = w; g[at + 2] = t; g[at + 3] = 35; g[at + 4] = g[l + L_FS]; }
    return;
  }
}
fn has_key(p: i32, k: i32) -> bool { let i = select(select(1, 2, k == 2), 0, k == 1); return g[p + P_KEYS + i] != 0 || g[p + P_KEYS + i + 3] != 0; }
fn direct_door(l: i32, mo: i32) {
  let n = g[l + L_SPECIAL]; let p = pl_of(mo); var key = 0;
  if (n == 26 || n == 32) { key = 1; } if (n == 28 || n == 33) { key = 2; } if (n == 27 || n == 34) { key = 3; }
  if (key != 0) { if (p == 0) { return; } if (!has_key(p, key)) { message(p, select(select(TX_NEED_YELLOW_KEY_FOR_DOOR, TX_NEED_RED_KEY_FOR_DOOR, key == 2), TX_NEED_BLUE_KEY_FOR_DOOR, key == 1)); snd0(sfx_oof); return; } }
  let s = g[l + L_BS]; if (s == 0) { g[G_FATAL] = 8; return; } let m = g[s + C_DATA];
  if (m != 0 && (n == 1 || n == 26 || n == 27 || n == 28 || n == 117)) { if (g[m + V_4] == -1) { g[m + V_4] = 1; } else if (p != 0) { g[m + V_4] = -1; } return; }
  snd_sec(s, select(sfx_doropn, sfx_bdopn, n == 117 || n == 118)); var ty = 0; if (n >= 31 && n <= 34) { ty = 3; } if (n == 117) { ty = 5; } if (n == 118) { ty = 6; }
  if (ty == 3 || ty == 6) { g[l + L_SPECIAL] = 0; } new_door(s, ty, around(s, 3) - 4 * U, 1, 150, 0);
}
fn step_spec1(op: i32) {
  switch (op) {
    case OP_START: { R = select(0, 1, start(A, B, C, D, E)); }
    case OP_AFTERUSE: { if (R != 0 || B != 0) { change_switch(A, C != 0); } R = 1; }
    case OP_CROSS: {      // A line B side it came from C object
      let n = g[A + L_SPECIAL]; let t = g[C + M_TYPE];
      if (g[C + M_PLAYER] == 0) {
        if (t == MT_ROCKET || t == MT_PLASMA_SHOT || t == MT_BFG_SHOT || t == MT_IMP_SHOT || t == MT_CACODEMON_SHOT || t == MT_BARON_SHOT) { return; }
        if (n != 4 && n != 10 && n != 88 && n != 39 && n != 97 && n != 125 && n != 126) { return; }
      } else if (n == 125 || n == 126) { return; }
      let i = special(n); if (i.x != 1 && i.x != 2) { return; }
      if (i.x == 1) { g[A + L_SPECIAL] = 0; }
      if (i.y == 10) { push(OP_TELEPORT, A, B, C); } else if (i.y >= 11) { exit_level(i.y == 12); } else { push5(OP_START, i.y, i.z, i.w, g[A + L_TAG], A); }
    }
    case OP_USESPEC: {    // A line B side C object; R 1 if it counts as a success
      let n = g[A + L_SPECIAL]; if (B != 0) { R = select(0, 1, n == 124); return; }
      if (g[C + M_PLAYER] == 0 && ((g[A + L_FLAGS] & 32) != 0 || (n != 1 && (n < 32 || n > 34)))) { R = 0; return; }
      R = 1; if (n == 1 || (n >= 26 && n <= 28) || (n >= 31 && n <= 34) || n == 117 || n == 118) { direct_door(A, C); return; }
      let i = special(n); if (i.x != 3 && i.x != 4) { return; }
      if (i.y == 1 && i.w != 0) { let p = pl_of(C); if (p == 0) { return; } if (!has_key(p, i.w)) { message(p, select(select(TX_NEED_YELLOW_KEY_FOR_SWITCH, TX_NEED_RED_KEY_FOR_SWITCH, i.w == 2), TX_NEED_BLUE_KEY_FOR_SWITCH, i.w == 1)); snd0(sfx_oof); return; } }
      if (i.y >= 11) { change_switch(A, false); exit_level(i.y == 12); return; }
      push(OP_AFTERUSE, A, select(0, 1, i.y == 9), i.x - 3); push5(OP_START, i.y, i.z, i.w, g[A + L_TAG], A);
    }
    case OP_SHOOTSPEC: {  // A line B object
      let n = g[A + L_SPECIAL]; if (g[B + M_PLAYER] == 0 && n != 46) { return; }
      let i = special(n); push(OP_AFTERUSE, A, 1, i.x - 5); push5(OP_START, i.y, i.z, i.w, g[A + L_TAG], A);
    }
    case OP_TELEPORT: {   // A line B side C object
      if (B == 1 || (g[C + M_FLAGS] & MF_MISSILE) != 0) { return; }
      for (var n = next_tagged(g[A + L_TAG], -1); n >= 0; n = next_tagged(g[A + L_TAG], n)) { let s = g[G_SECS] + n * CS;
        for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_MOBJ && g[t + M_TYPE] == MT_TELEPORT_DESTINATION && g[t + M_SEC] == s) {
          push7(OP_TELE2, C, g[t + M_ANG], g[t + M_X], g[t + M_Y], g[C + M_X], g[C + M_Y], g[C + M_Z]); push(OP_TELEMOVE, C, g[t + M_X], g[t + M_Y]); return; } } }
    }
    case OP_TELE2: {      // chapter 08 §9 steps 3 to 7: A object B angle C D place E F H old x y z
      if (R == 0) { return; } let mo = A; let p = pl_of(mo); let z = g[mo + M_FLOORZ]; g[mo + M_Z] = z; g[mo + M_PZ] = z; if (p != 0) { g[p + P_VIEWZ] = z + g[p + P_VH]; g[G_CAMRESET] = 1; }
      let f = spawn(E, F, H, MT_TELEPORT_FOG); snd(f, sfx_telept); let k = spawn(C + 20 * fcos(B), D + 20 * fsin(B), z, MT_TELEPORT_FOG); snd(k, sfx_telept);
      if (p != 0) { g[mo + M_REACT] = 18; } g[mo + M_ANG] = B; g[mo + M_MX] = 0; g[mo + M_MY] = 0; g[mo + M_MZ] = 0;
    }
    // ---- turns
    case OP_DOOR: { let s = g[A + V_1]; let d = g[A + V_4];
      if (d == 0 || d == 2) { let c = g[A + V_6] - 1; g[A + V_6] = c; if (c != 0) { return; } let ty = g[A + V_0];
        if (d == 2) { if (ty == 4) { g[A + V_4] = 1; g[A + V_0] = 0; snd_sec(s, sfx_doropn); } return; }
        if (ty == 0) { g[A + V_4] = -1; snd_sec(s, sfx_dorcls); } else if (ty == 5) { g[A + V_4] = -1; snd_sec(s, sfx_bdcls); } else if (ty == 1) { g[A + V_4] = 1; snd_sec(s, sfx_doropn); } return; }
      push(OP_DOOR2, A, d, 0); push7(OP_PLANE, s, g[A + V_3], select(g[A + V_2], g[s + C_FLOOR], d == -1), 0, 1, d, 0);
    }
    case OP_DOOR2: { let s = g[A + V_1]; let ty = g[A + V_0];
      if (R == 2) {
        if (B == -1) { if (ty == 0 || ty == 2 || ty == 5 || ty == 7) { g[s + C_DATA] = 0; g[A] = 0; if (ty >= 5) { snd_sec(s, sfx_bdcls); } } else if (ty == 1) { g[A + V_4] = 0; g[A + V_6] = 1050; } }
        else { if (ty == 0 || ty == 5) { g[A + V_4] = 0; g[A + V_6] = g[A + V_5]; } else if (ty == 1 || ty == 3 || ty == 6) { g[s + C_DATA] = 0; g[A] = 0; } }
      } else if (R == 1 && B == -1 && ty != 2 && ty != 7) { g[A + V_4] = 1; snd_sec(s, sfx_doropn); }
    }
    case OP_FLOOR: { push(OP_FLOOR2, A, 0, 0); push7(OP_PLANE, g[A + V_2], g[A + V_7], g[A + V_6], g[A + V_1], 0, g[A + V_3], 0); }
    case OP_FLOOR2: { let s = g[A + V_2]; if ((clock & 7) == 0) { snd_sec(s, sfx_stnmov); } if (R != 2) { return; }
      g[s + C_DATA] = 0; let ty = g[A + V_0]; if ((ty == 11 && g[A + V_3] == 1) || (ty == 6 && g[A + V_3] == -1)) { g[s + C_SPECIAL] = g[A + V_4]; g[s + C_FPIC] = g[A + V_5]; }
      g[A] = 0; snd_sec(s, sfx_pstop);
    }
    case OP_CEIL: { let d = g[A + V_6]; if (d == 0) { return; } push(OP_CEIL2, A, d, 0); push7(OP_PLANE, g[A + V_1], g[A + V_4], select(g[A + V_2], g[A + V_3], d == 1), select(g[A + V_5], 0, d == 1), 1, d, 0); }
    case OP_CEIL2: { let s = g[A + V_1]; let ty = g[A + V_0]; if ((clock & 7) == 0 && ty != 5) { snd_sec(s, sfx_stnmov); }
      if (R == 2) {
        if (ty <= 2) { if ((B == 1 && ty == 1) || (B == -1 && ty != 1)) { if (g[A + V_9] != 0) { g[s + C_DATA] = 0; g[A] = 0; } } return; }
        if (ty == 5) { snd_sec(s, sfx_pstop); } if (B == -1 && ty != 4) { g[A + V_4] = U; } g[A + V_6] = -B;
      } else if (R == 1 && B == -1 && (ty == 2 || ty == 3 || ty == 5)) { g[A + V_4] = U / 8; }
    }
    default: {}
  }
}
fn step_spec2(op: i32) {
  switch (op) {
    case OP_LIFT: { let s = g[A + V_0]; let ph = g[A + V_6];
      if (ph == 0) { push(OP_LIFT2, A, 0, 0); push7(OP_PLANE, s, g[A + V_1], g[A + V_3], 0, 0, 1, 0); }
      if (ph == 1) { push(OP_LIFT2, A, 1, 0); push7(OP_PLANE, s, g[A + V_1], g[A + V_2], 0, 0, -1, 0); }
      if (ph == 2) { let c = g[A + V_5] - 1; g[A + V_5] = c; if (c == 0) { g[A + V_6] = select(1, 0, g[s + C_FLOOR] == g[A + V_2]); snd_sec(s, sfx_pstart); } }
    }
    case OP_LIFT2: { let s = g[A + V_0]; let ty = g[A + V_10];
      if (B == 0) { if ((ty == 2 || ty == 3) && (clock & 7) == 0) { snd_sec(s, sfx_stnmov); }
        if (R == 1) { g[A + V_5] = g[A + V_4]; g[A + V_6] = 1; snd_sec(s, sfx_pstart); } else if (R == 2) { g[A + V_5] = g[A + V_4]; g[A + V_6] = 2; snd_sec(s, sfx_pstop); if (ty != 0) { g[s + C_DATA] = 0; g[A] = 0; } }
      } else if (R == 2) { g[A + V_5] = g[A + V_4]; g[A + V_6] = 2; snd_sec(s, sfx_pstop); }
    }
    case OP_SPECIALS: {   // chapter 08 §12
      g[G_TIMER] = select(-1, g[G_TIMELIMIT] * 2100, g[G_DM] != 0 && g[G_TIMELIMIT] > 0);
      for (var i = 0; i < g[G_NUMSEC]; i++) { let s = g[G_SECS] + i * CS;
        switch (g[s + C_SPECIAL]) {
          case 1: { let m = mover(K_BROKEN, s); g[m + V_0] = s; g[m + V_2] = g[s + C_LIGHT]; g[m + V_3] = around(s, 5); g[m + V_4] = 64; g[m + V_5] = 7; g[m + V_1] = (rnd() & 64) + 1; g[s + C_SPECIAL] = 0; }
          case 2: { new_strobe(s, 15, false); } case 3: { new_strobe(s, 35, false); } case 4: { new_strobe(s, 15, false); g[s + C_SPECIAL] = 4; }
          case 8: { let m = mover(K_GLOW, s); g[m + V_0] = s; g[m + V_1] = around(s, 5); g[m + V_2] = g[s + C_LIGHT]; g[m + V_3] = -1; g[s + C_SPECIAL] = 0; }
          case 9: { g[G_TOTSECRET] += 1; }
          case 10: { new_door(s, 0, 0, 0, 0, 1050); g[s + C_SPECIAL] = 0; }
          case 12: { new_strobe(s, 35, true); } case 13: { new_strobe(s, 15, true); }
          case 14: { new_door(s, 4, around(s, 3) - 4 * U, 2, 150, 10500); g[s + C_SPECIAL] = 0; }
          case 17: { let m = mover(K_FIRE, s); g[m + V_0] = s; g[m + V_1] = 4; g[m + V_2] = g[s + C_LIGHT]; g[m + V_3] = around(s, 5) + 16; g[s + C_SPECIAL] = 0; }
          default: {}
        } }
      var n = 0; for (var i = 0; i < g[G_NUMLINES]; i++) { let l = g[G_LINES] + i * LS; if (g[l + L_SPECIAL] == 48 && n < 64) { g[SCRL + n] = l; n++; } } g[G_NSCROLL] = n;
      for (var i = 0; i < 80; i++) { g[BTN + i] = 0; }
    }
    case OP_ENDTIC: {     // after all turns: timer, scrolling walls, switches, items, clock, winning
      if (g[G_TIMER] > 0) { g[G_TIMER] -= 1; if (g[G_TIMER] == 0) { exit_level(false); } }
      g[G_ANIMCLOCK] = clock;
      for (var i = 0; i < g[G_NSCROLL]; i++) { let l = g[SCRL + i]; if (g[l + L_SPECIAL] == 48) { g[g[G_SIDES] + g[l + L_SD0] * DS + D_XO] += U; } }
      for (var i = 0; i < 16; i++) { let q = BTN + i * 5; if (g[q + 3] != 0) { g[q + 3] -= 1; if (g[q + 3] == 0) { g[g[G_SIDES] + g[g[q] + L_SD0] * DS + g[q + 1]] = g[q + 2]; snd_at(q, sfx_swtchn, select(0, g[q + 8], i < 15), 0); g[q] = 0; } } }
      if (g[G_DM] == 2 && g[G_IQH] != g[G_IQT]) { let q = IQ0 + g[G_IQT] * 4;
        if (clock - g[q + 3] >= 1050) { let x = g[q] << 16u; let y = g[q + 1] << 16u; let s = g[subsec_at(x, y)]; let f = spawn(x, y, g[s + C_FLOOR], MT_ITEM_FOG); snd(f, sfx_itmbk);
          let dn = g[q + 2] >> 16u; for (var t = 0; t < 137; t++) { if (ti(t, TI_NUM) == dn) { let m = spawn(x, y, select(ONFLOOR, ONCEIL, (ti(t, TI_FLAGS) & MF_SPAWNCEILING) != 0), t); let an = (g[q + 2] << 16u) >> 16u;
            g[m + M_SPX] = g[q]; g[m + M_SPY] = g[q + 1]; g[m + M_SPANG] = an; g[m + M_SPTYPE] = dn; g[m + M_ANG] = ANG45 * (an / 45); break; } }
          g[G_IQT] = (g[G_IQT] + 1) & 127; } }
      clock += 1; g[G_CLOCK] = clock;
      // variant §1: all monsters have surrendered
      if (g[G_HADMON] != 0 && g[G_ICON] == 0) {
        if (g[G_LEFT] > 0) { g[G_COUNTDOWN] = -1; }
        else if (g[G_COUNTDOWN] < 0) { g[G_COUNTDOWN] = 1050; for (var i = 0; i < 4; i++) { g[plofs(i) + P_HOLD] = 0; } }
        else {
          g[G_COUNTDOWN] -= 1; var done = g[G_COUNTDOWN] == 0;
          for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] != 0) { if ((g[p + P_CB] & 2) != 0) { g[p + P_HOLD] += 1; } else { g[p + P_HOLD] = 0; } if (g[p + P_HOLD] == 35) { done = true; } } }
          if (done && g[G_ACTION] != GA_COMPLETED) { exit_level(false); }
        }
      }
    }
    default: {}
  }
}

// The order of a tic, the start of games and levels, recordings (chapters 01, 04 and 12)
fn fast_rules(nm: bool) {
  let was = g[G_PREVSKILL] == 4;
  if (g[G_FAST] != 0 || (nm && !was)) { for (var s = 477; s <= 489; s++) { let q = T_STATES + s * 8 + 2; g[q] = g[q] >> 1u; } shot_speed(20, 20); }
  else if (was && !nm) { for (var s = 477; s <= 489; s++) { let q = T_STATES + s * 8 + 2; g[q] *= 2; } shot_speed(15, 10); }
}
fn shot_speed(a: i32, b: i32) { g[T_THINGS + MT_BARON_SHOT * TIS + TI_SPEED] = a * U; g[T_THINGS + MT_CACODEMON_SHOT * TIS + TI_SPEED] = b * U; g[T_THINGS + MT_IMP_SHOT * TIS + TI_SPEED] = b * U; }
fn sky_texture() { var n = 0; if (g[G_EDITION] == 3) { n = select(select(1, 2, g[G_MAP] >= 12), 3, g[G_MAP] >= 21); } else { n = select(1, g[G_EPISODE], g[G_EPISODE] >= 1 && g[G_EPISODE] <= 4); } g[G_SKYTEX] = texnum(vec2(0x30594b53 + (n << 24u), 0)); }
fn next_map() {
  let m = g[G_MAP]; let sec = g[G_SECRETEXIT] != 0; g[G_LASTMAP] = m; if (g[G_NEXTMAP] == 0) { g[G_NEXTMAP] = 1; }
  if (g[G_EDITION] == 3) {
    if (sec) { if (m == 15) { g[G_NEXTMAP] = 31; } if (m == 31) { g[G_NEXTMAP] = 32; } } else { g[G_NEXTMAP] = select(m + 1, 16, m == 31 || m == 32); }
  } else if (sec) { g[G_NEXTMAP] = 9; }
  else if (m == 9) { switch (g[G_EPISODE]) { case 1: { g[G_NEXTMAP] = 4; } case 2: { g[G_NEXTMAP] = 6; } case 3: { g[G_NEXTMAP] = 7; } case 4: { g[G_NEXTMAP] = 3; } default: {} } }
  else { g[G_NEXTMAP] = m + 1; }
}
fn demo_end() {
  g[G_DEMO] = 0; if (g[G_DEMOONCE] != 0) { g[G_QUIT] = 1; sp = STACK; return; }
  g[G_NET] = 0; g[G_DM] = 0; g[G_NOMON] = 0; g[G_RESPOPT] = 0; g[G_FAST] = 0; for (var i = 1; i < 4; i++) { g[plofs(i) + P_IN] = 0; } g[G_CONSOLE] = 0; g[G_TITLENEXT] = 1;
}
fn step_main1(op: i32) {
  switch (op) {
    case OP_TIC: {
      push(OP_TICEND, 0, 0, 0); push(OP_PHASE, 0, 0, 0); push(OP_COMMANDS, 0, 0, 0); push(OP_ACTION, 0, 0, 0); g[G_SNDN] = 0;
      for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] != 0 && g[p + P_LIFE] == 2 && g[G_PHASE] == 1) { g[G_ACTION] = GA_LOADLEVEL; } }
    }
    case OP_ACTION: {
      let a = g[G_ACTION]; if (a == GA_NONE) { return; } g[G_ACTION] = GA_NONE; push(OP_ACTION, 0, 0, 0);
      switch (a) {
        case GA_LOADLEVEL: { push(OP_LEVEL, 0, 0, 0); }
        case GA_NEWGAME: {
          g[G_DEMO] = 0; g[G_NET] = 0; g[G_DM] = 0; for (var i = 1; i < 4; i++) { g[plofs(i) + P_IN] = 0; } g[PL + P_IN] = 1; g[G_CONSOLE] = 0; if (g[G_KEEPOPT] == 0) { g[G_RESPOPT] = 0; g[G_FAST] = 0; g[G_NOMON] = 0; } g[G_KEEPOPT] = 0;
          push(OP_INITGAME, g[G_NSKILL], g[G_NEPI], g[G_NMAP]);
        }
        case GA_PLAYDEMO: {
          let d = g[G_DEMOPOS]; if (wb(d) != 109) { g[G_FATAL] = 20; return; }
          g[G_DM] = wb(d + 4); g[G_RESPOPT] = wb(d + 5); g[G_FAST] = wb(d + 6); g[G_NOMON] = wb(d + 7); g[G_CONSOLE] = wb(d + 8) & 3; for (var i = 0; i < 4; i++) { g[plofs(i) + P_IN] = select(0, 1, wb(d + 9 + i) != 0); }
          g[G_NET] = select(0, 1, wb(d + 10) != 0 || g[G_SOLONET] != 0); g[G_DP] = d + 13; g[G_USERGAME] = 0; push(OP_SETDEMO, 1, 0, 0); push(OP_INITGAME, wb(d + 1), wb(d + 2), wb(d + 3));
        }
        case GA_COMPLETED: {
          for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] == 0) { continue; } for (var k = 0; k < 12; k++) { g[p + P_KEYS + k] = 0; } g[g[p + P_MO] + M_FLAGS] &= ~MF_SHADOW; g[p + P_XLIGHT] = 0; g[p + P_FIXCM] = 0; g[p + P_RED] = 0; g[p + P_BONUS] = 0; }
          g[G_AMAP] = 0; if (g[G_EDITION] != 3) { if (g[G_MAP] == 8) { g[G_ACTION] = GA_VICTORY; return; } if (g[G_MAP] == 9) { for (var i = 0; i < 4; i++) { g[plofs(i) + P_DIDSEC] = 1; } } }
          next_map(); g[G_PHASE] = 2; g[G_WISTART] = 1;
        }
        case GA_VICTORY: { g[G_PHASE] = 3; g[G_FINSTART] = 1; }
        case GA_WORLDDONE: { g[G_MAP] = g[G_NEXTMAP]; push(OP_LEVEL, 0, 0, 0); }
        default: {}
      }
    }
    case OP_SETDEMO: { g[G_DEMO] = A; }
    case OP_INITGAME: {   // A skill B episode C map
      g[G_PAUSED] = 0; g[G_PREVSKILL] = g[G_SKILL]; g[G_SKILL] = min(A, 4); var e = B; if (g[G_EDITION] == 2) { if (e == 0) { e = 4; } } else if (g[G_EDITION] < 2) { e = clamp(e, 1, 3); if (g[G_EDITION] == 0) { e = 1; } } else if (e < 1) { e = 1; }
      var m = max(C, 1); if (g[G_EDITION] != 3) { m = min(m, 9); } g[G_EPISODE] = e; g[G_MAP] = m; g[G_RND] = 0; g[G_RND2] = 0; g[G_RESPAWN] = select(0, 1, g[G_SKILL] == 4 || g[G_RESPOPT] != 0);
      fast_rules(g[G_SKILL] == 4); for (var i = 0; i < 4; i++) { g[plofs(i) + P_LIFE] = 2; } g[G_DEMO] = 0; g[G_AMAP] = 0; g[G_USERGAME] = 1; sky_texture(); push(OP_LEVEL, 0, 0, 0);
    }
    case OP_LEVEL: {
      g[G_PHASE] = 1; g[G_WIPE] = 1; g[G_PAUSED] = 0; clock = 0; g[G_CLOCK] = 0; g[G_TOTKILL] = 0; g[G_TOTITEM] = 0; g[G_TOTSECRET] = 0; g[G_NDMS] = 0; g[G_IQH] = 0; g[G_IQT] = 0; g[G_LEFT] = 0; g[G_COUNTDOWN] = -1; g[G_HADMON] = 0; g[G_ICON] = 0; g[G_WMN] = 0; g[G_LTARGET] = 0; g[G_TMTHING] = 0; g[G_LEVTIC] = 0;
      for (var i = 0; i < 4; i++) { let p = plofs(i); for (var k = 0; k < 4; k++) { g[p + P_FRAGS + k] = 0; } g[p + P_KILLS] = 0; g[p + P_ITEMS] = 0; g[p + P_SECRETS] = 0; g[p + P_ATTACKER] = 0; g[p + P_MO] = NULLMO; g[p + P_DIVE] = 0; g[p + P_PROT] = 0; g[p + P_GIVEUP] = 0; g[p + P_HOLD] = 0; g[p + P_BLUE] = 0; g[p + P_DIVET] = 0; g[p + P_SQ] = 0; }
      g[plofs(g[G_CONSOLE]) + P_VIEWZ] = 1; g[G_VIEWPL] = g[G_CONSOLE]; g[G_SNDN] = 0; g[G_SNDRESET] = 1; free_pool(); g[G_LOADREQ] = 1; g[G_LSTAGE] = 0; g[G_LI] = 0; push(OP_THINGS, 0, 0, 0);
    }
    case OP_THINGS: {
      for (var i = A; i < g[G_NUMTHINGS]; i++) {
        if (fuel < 0) { push(OP_THINGS, i, 0, 0); return; }
        let q = g[G_THINGPOS] + i * 10; let x = ws(q); let y = ws(q + 2); let a = ws(q + 4); let n = ws(q + 6); let o = ws(q + 8);
        if (g[G_EDITION] != 3 && ((n >= 64 && n <= 69) || n == 71 || n == 84 || n == 88 || n == 89)) { break; }
        if (n == 11) { let k = g[G_NDMS]; if (k < 10) { g[DMST + k * 3] = x; g[DMST + k * 3 + 1] = y; g[DMST + k * 3 + 2] = a; g[G_NDMS] = k + 1; } continue; } if (n <= 0) { continue; }
        if (n <= 4) { let p = plofs(n - 1); g[p + P_SX] = x; g[p + P_SY] = y; g[p + P_SA] = a; g[p + P_SVALID] = 1; if (g[G_DM] == 0) { push(OP_THINGS, i + 1, 0, 0); push5(OP_SPAWNPL, n - 1, x, y, a, 0); return; } continue; }
        if ((o & 16) != 0 && g[G_NET] == 0) { continue; } let sk = g[G_SKILL]; let bit = select(select(1 << u32(sk - 1), 4, sk == 4), 1, sk == 0); if ((o & bit) == 0) { continue; }
        var t = -1; for (var k = 0; k < 137; k++) { if (ti(k, TI_NUM) == n) { t = k; break; } } if (t < 0) { g[G_FATAL] = 21; return; } fuel -= 100;
        let f = ti(t, TI_FLAGS); if (g[G_DM] != 0 && (f & MF_NOTDM) != 0) { continue; } if (g[G_NOMON] != 0 && (t == MT_LOST_SOUL || (f & MF_COUNTKILL) != 0)) { continue; }
        let m = spawn(x << 16u, y << 16u, select(ONFLOOR, ONCEIL, (f & MF_SPAWNCEILING) != 0), t); g[m + M_SPX] = x; g[m + M_SPY] = y; g[m + M_SPANG] = a; g[m + M_SPTYPE] = n; g[m + M_SPOPT] = o;
        if (g[m + M_TICS] > 0) { g[m + M_TICS] = 1 + rnd() % g[m + M_TICS]; } if ((f & MF_COUNTKILL) != 0) { g[G_TOTKILL] += 1; } if ((f & MF_COUNTITEM) != 0) { g[G_TOTITEM] += 1; } g[m + M_ANG] = ANG45 * (a / 45); if ((o & 8) != 0) { g[m + M_FLAGS] |= MF_AMBUSH; }
        if (t == MT_ICON_OF_SIN) { g[G_ICON] = 1; }
      }
      push(OP_LEVELEND, 0, 0, 0); push(OP_SPECIALS, 0, 0, 0); push(OP_DMPLAYERS, 0, 0, 0);
    }
    case OP_DMPLAYERS: {  // A player
      if (A == 4 || g[G_DM] == 0) { return; } push(OP_DMPLAYERS, A + 1, 0, 0); let p = plofs(A); if (g[p + P_IN] == 0) { return; } let n = g[G_NDMS]; if (n < 4) { g[G_FATAL] = 22; return; }
      for (var i = 0; i < 20; i++) { let q = DMST + (rnd() % n) * 3; var ok = true; for (var j = 0; j < A; j++) { let o = plofs(j); if (g[o + P_IN] != 0 && g[g[o + P_MO] + M_X] == g[q] << 16u && g[g[o + P_MO] + M_Y] == g[q + 1] << 16u) { ok = false; } } if (ok) { push5(OP_SPAWNPL, A, g[q], g[q + 1], g[q + 2], 0); return; } }
      push5(OP_SPAWNPL, A, g[p + P_SX], g[p + P_SY], g[p + P_SA], 0);
    }
    case OP_LEVELEND: { g[G_HADMON] = select(0, 1, g[G_LEFT] > 0); g[G_IQH] = 0; g[G_IQT] = 0; for (var i = 0; i < 4; i++) { if (g[plofs(i) + P_IN] != 0 && g[plofs(i) + P_MO] == NULLMO) { g[G_FATAL] = 23; } } }
    case OP_COMMANDS: {
      for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] == 0) { continue; }
        if (g[G_DEMO] != 0) { let d = g[G_DP]; if (d >= g[G_DE] || wb(d) == 128) { demo_end(); if (g[G_QUIT] != 0) { return; } if (g[p + P_IN] == 0) { continue; } }
          else { g[p + P_CF] = (wb(d) << 24u) >> 24u; g[p + P_CS] = (wb(d + 1) << 24u) >> 24u; g[p + P_CT] = (wb(d + 2) << 24u) >> 16u; g[p + P_CB] = wb(d + 3); g[G_DP] = d + 4; continue; } }
        if (i == g[G_CONSOLE]) { g[p + P_CF] = g[G_CMDF]; g[p + P_CS] = g[G_CMDS]; g[p + P_CT] = g[G_CMDT]; g[p + P_CB] = g[G_CMDB]; g[G_CMDB] = 0; }
      }
      g[G_RECCMD] = (g[PL + P_CF] & 255) | ((g[PL + P_CS] & 255) << 8u) | (((g[PL + P_CT] >> 8u) & 255) << 16u) | (g[PL + P_CB] << 24u);
      for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] != 0 && (g[p + P_CB] & 128) != 0) { if ((g[p + P_CB] & 3) == 1) { g[G_PAUSED] ^= 1; } if ((g[p + P_CB] & 3) == 2 && g[G_DEMO] == 0) { g[G_SAVEREQ] = ((g[p + P_CB] >> 2u) & 7) + 1; } } }
    }
    case OP_PHASE: {
      if (g[G_PHASE] != 1) { return; } if (g[G_PAUSED] != 0) { return; } if (g[G_MENU] != 0 && g[G_NET] == 0 && g[G_DEMO] == 0 && g[plofs(g[G_CONSOLE]) + P_VIEWZ] != 1) { return; }
      if (g[G_NFREE] < 1500) { collect(); } push(OP_ENDTIC, 0, 0, 0); push(OP_THINKERS, 0, 0, 0); for (var i = 3; i >= 0; i--) { push(OP_PLAYER, plofs(i), 0, 0); }
    }
    case OP_THINKERS: { push(OP_THINK, g[G_HEAD], 0, 0); }
    case OP_THINK: {      // A next in the order, or with B the one that has just had its turn
      var t = A; if (B != 0) { t = g[A + M_TNEXT]; if (g[A] == 0) { unlist(A); } }
      let nm = g[G_RESPAWN] != 0;
      for (; t != 0;) {
        fuel--; let k = g[t]; if (k == 0) { let n = g[t + M_TNEXT]; unlist(t); t = n; continue; }
        if (k == K_MOBJ) {
          if ((g[t + M_MX] | g[t + M_MY] | g[t + M_MZ]) == 0 && (g[t + M_FLAGS] & MF_SKULLFLY) == 0 && g[t + M_Z] == g[t + M_FLOORZ]) {
            let c = g[t + M_TICS]; if (c == -1 && !nm) { t = g[t + M_TNEXT]; continue; } if (c > 1) { g[t + M_TICS] = c - 1; t = g[t + M_TNEXT]; continue; }
          }
          push(OP_THINK, t, 1, 0); push(OP_MOBJZ, t, 0, 0); if (g[t + M_MX] != 0 || g[t + M_MY] != 0 || (g[t + M_FLAGS] & MF_SKULLFLY) != 0) { push(OP_XY, t, 0, 0); } return;
        }
        push(OP_THINK, t, 1, 0);
        switch (k) { case K_DOOR: { push(OP_DOOR, t, 0, 0); } case K_FLOOR: { push(OP_FLOOR, t, 0, 0); } case K_CEIL: { push(OP_CEIL, t, 0, 0); } case K_LIFT: { push(OP_LIFT, t, 0, 0); } default: { push(OP_LIGHT, t, 0, 0); } } return;
      }
    }
    case OP_TICEND: { g[G_TICDONE] = 1; g[G_LEVTIC] += 1; }
    default: {}
  }
}
fn step_main2(op: i32) {
  switch (op) {
    case OP_LIGHT: { let k = g[A]; let s = g[A + V_0]; let li = g[s + C_LIGHT];
      if (k == K_GLOW) { let d = g[A + V_3]; let v = li + 8 * d; g[s + C_LIGHT] = v; if (d == -1) { if (v <= g[A + V_1]) { g[s + C_LIGHT] = v + 8; g[A + V_3] = 1; } } else if (v >= g[A + V_2]) { g[s + C_LIGHT] = v - 8; g[A + V_3] = -1; } return; }
      let c = g[A + V_1] - 1; g[A + V_1] = c; if (c != 0) { return; }
      if (k == K_BROKEN) { if (li == g[A + V_2]) { g[s + C_LIGHT] = g[A + V_3]; g[A + V_1] = (rnd() & g[A + V_5]) + 1; } else { g[s + C_LIGHT] = g[A + V_2]; g[A + V_1] = (rnd() & g[A + V_4]) + 1; } }
      else if (k == K_STROBE) { if (li == g[A + V_2]) { g[s + C_LIGHT] = g[A + V_3]; g[A + V_1] = g[A + V_5]; } else { g[s + C_LIGHT] = g[A + V_2]; g[A + V_1] = g[A + V_4]; } }
      else { let a = (rnd() & 3) * 16; if (li - a < g[A + V_3]) { g[s + C_LIGHT] = g[A + V_3]; } else { g[s + C_LIGHT] = g[A + V_2] - a; } g[A + V_1] = 4; }
    }
    default: {}
  }
}

// The passes of the simulation. This one starts each tic and has the frequent tasks: thinking, moving, looking, lights
@compute @workgroup_size(1) fn main() {
  if (g[G_INIT] != 4 || g[G_LOADREQ] != 0 || g[G_FATAL] != 0 || g[G_QUIT] != 0 || g[G_TICDONE] != 0) { return; }
  fuel = g[G_FUEL]; sp = g[G_SP]; R = g[G_R]; clock = g[G_CLOCK];
  if (sp <= STACK) { if (g[G_RUN] <= 0 || g[U_INDONE] == 0) { return; } g[G_RUN] -= 1; sp = STACK; push(OP_TIC, 0, 0, 0); }
  while (sp > STACK && fuel > 0 && g[G_LOADREQ] == 0 && g[G_FATAL] == 0) {
    if (sp > STACK + 6000) { g[G_FATAL] = 9; sp = STACK; break; }
    let op = g[sp - 8]; if (!((op < OPE_MOVE2) || (op >= OPE_PLAY4 && op < OPE_MON2) || (op >= OPE_SPEC2))) { break; }        // a task for one of the other passes
    sp -= 8; A = g[sp + 1]; B = g[sp + 2]; C = g[sp + 3]; D = g[sp + 4]; E = g[sp + 5]; F = g[sp + 6]; H = g[sp + 7]; fuel -= 3;
    if (op < OPE_MON1) {
      if (op < OPE_MOVE1) {
        step_move1(op);
      } else {
        if (op < OPE_MOVE2) {
          step_move2(op);
        } else {
          step_mon1(op);
        }
      }
    } else {
      if (op < OPE_MON2) {
        step_mon2(op);
      } else {
        if (op < OPE_MAIN1) {
          step_main1(op);
        } else {
          step_main2(op);
        }
      }
    }
  }
  g[G_SP] = sp; g[G_R] = R;
}
