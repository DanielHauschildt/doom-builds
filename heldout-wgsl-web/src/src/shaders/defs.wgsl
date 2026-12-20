// defs.wgsl — shared buffer layout for every compute pipeline.
// GPLv2. Behaviour follows the doom-spec description of id Software's GPL engine.
//
// Conventions: object/mover/sector/line references are indices, -1 means "none".
// Fixed point = i32 raw (1 unit = 65536). Angles are u32.

const FRACBITS: i32 = 16;
const FRACUNIT: i32 = 65536;
const MAXINT: i32 = 2147483647;
const MININT: i32 = -2147483648;
const ANG45: u32 = 0x20000000u;
const ANG90: u32 = 0x40000000u;
const ANG180: u32 = 0x80000000u;
const ANG270: u32 = 0xC0000000u;

const MAXMOBJS: i32 = 8192;
const MAXMOVERS: i32 = 2048;
const MAXSECTORS: i32 = 1024;   // index MAXSECTORS-1 is never a real sector
const MAXLINES: i32 = 8192;
const MAXSIDES: i32 = 12288;
const MAXVERTS: i32 = 8192;
const MAXSEGS: i32 = 12288;
const MAXSUBSECTORS: i32 = 4096;
const MAXNODES: i32 = 4096;
const MAXBLOCKMAP: i32 = 65536;
const MAXCELLS: i32 = 16384;
const MAXREJECTWORDS: i32 = 40000;
const MAXLINEBUF: i32 = 16384;
const MAXTEXTURES: i32 = 2048;
const MAXFLATS: i32 = 1024;
const MAXSPECHIT: i32 = 64;
const MAXINTERCEPTS: i32 = 1024;
const NUMTHINKERNODES: i32 = 1 + MAXMOBJS + MAXMOVERS; // node 0 = list head; node 1+i = mobj i; node 1+MAXMOBJS+j = mover j

// Thinker kinds
const TK_NONE: i32 = 0;
const TK_MOBJ: i32 = 1;
const TK_CEILING: i32 = 2;
const TK_DOOR: i32 = 3;
const TK_FLOOR: i32 = 4;
const TK_PLAT: i32 = 5;
const TK_FLASH: i32 = 6;   // broken light
const TK_STROBE: i32 = 7;
const TK_GLOW: i32 = 8;
const TK_FIRE: i32 = 9;

// Game states (phase)
const GS_LEVEL: i32 = 0;
const GS_INTERMISSION: i32 = 1;
const GS_FINALE: i32 = 2;
const GS_DEMOSCREEN: i32 = 3;

// Pending changes (gameaction)
const GA_NOTHING: i32 = 0;
const GA_LOADLEVEL: i32 = 1;
const GA_NEWGAME: i32 = 2;
const GA_LOADGAME: i32 = 3;
const GA_SAVEGAME: i32 = 4;
const GA_PLAYDEMO: i32 = 5;
const GA_COMPLETED: i32 = 6;
const GA_VICTORY: i32 = 7;
const GA_WORLDDONE: i32 = 8;
const GA_SCREENSHOT: i32 = 9;

// player life
const PST_LIVE: i32 = 0;
const PST_DEAD: i32 = 1;
const PST_REBORN: i32 = 2;
const MAXPLAYERS: i32 = 4;

// powers
const PW_INVULNERABILITY: i32 = 0;
const PW_STRENGTH: i32 = 1;
const PW_INVISIBILITY: i32 = 2;
const PW_IRONFEET: i32 = 3;
const PW_ALLMAP: i32 = 4;
const PW_INFRARED: i32 = 5;

// weapons
const WP_FIST: i32 = 0;
const WP_PISTOL: i32 = 1;
const WP_SHOTGUN: i32 = 2;
const WP_CHAINGUN: i32 = 3;
const WP_MISSILE: i32 = 4;
const WP_PLASMA: i32 = 5;
const WP_BFG: i32 = 6;
const WP_CHAINSAW: i32 = 7;
const WP_SUPERSHOTGUN: i32 = 8;
const WP_NOCHANGE: i32 = 10;
const AM_NOAMMO: i32 = 5;

// cheats bits
const CF_NOCLIP: i32 = 1;
const CF_GODMODE: i32 = 2;
const CF_NOMOMENTUM: i32 = 4;

// ticcmd buttons
const BT_ATTACK: i32 = 1;
const BT_USE: i32 = 2;
const BT_CHANGE: i32 = 4;
const BT_WEAPONMASK: i32 = 56;
const BT_WEAPONSHIFT: i32 = 3;
const BT_SPECIAL: i32 = 128;
const BTS_PAUSE: i32 = 1;
const BTS_SAVEGAME: i32 = 2;
const BTS_SAVEMASK: i32 = 28;
const BTS_SAVESHIFT: i32 = 2;

// ------------------------------------------------------------------ objects
struct Mobj {
  x: i32, y: i32, z: i32,
  snext: i32, sprev: i32,          // sector thing list
  bnext: i32, bprev: i32,          // blockmap cell list
  angle: u32,
  sprite: i32, frame: i32,         // frame includes 0x8000 full-bright bit
  ss: i32,                         // subsector it was last linked in
  floorz: i32, ceilingz: i32,
  radius: i32, height: i32,
  momx: i32, momy: i32, momz: i32,
  validcount: i32,
  mtype: i32,
  tics: i32, state: i32, flags: i32, health: i32,
  movedir: i32, movecount: i32,
  targ: i32,
  reactiontime: i32, threshold: i32,
  player: i32,                     // player number 0..3 or -1
  lastlook: i32,
  sp_x: i32, sp_y: i32, sp_angle: i32, sp_type: i32, sp_options: i32, // map entry
  tracer: i32,
  bcell: i32,                      // cell it is linked in, -1 none
  inlevel: i32,                    // 1 = exists, 0 = removed (values stay readable)
  sector: i32,                     // sector of ss (cached)
  pad0: i32, pad1: i32,
}

// Movers (doors, floors, ceilings, lifts, lights). One generic record; field use per kind:
//  ceiling: mtype sector low=bottomheight high=topheight speed crush direction tag olddirection
//  door:    mtype sector high=topheight speed direction wait=topwait count=topcountdown
//  floor:   mtype crush sector direction newspecial texture low=floordestheight speed
//  plat:    sector speed low high wait count status olddirection(oldstatus) crush tag mtype
//  flash:   sector count maxlight minlight maxtime mintime
//  strobe:  sector count minlight maxlight darktime brighttime
//  glow:    sector minlight maxlight direction
//  fire:    sector count maxlight minlight
struct Mover {
  kind: i32, sector: i32, mtype: i32, speed: i32, direction: i32, olddirection: i32,
  crush: i32, tag: i32, low: i32, high: i32, wait: i32, count: i32,
  newspecial: i32, texture: i32, status: i32,
  maxlight: i32, minlight: i32, maxtime: i32, mintime: i32, darktime: i32, brighttime: i32,
  inlevel: i32, paused_list: i32, pad: i32,
}

struct Psp { state: i32, tics: i32, sx: i32, sy: i32 }

struct Player {
  mo: i32, playerstate: i32,
  cmd_forward: i32, cmd_side: i32, cmd_angle: i32, cmd_consist: i32, cmd_chat: i32, cmd_buttons: i32,
  viewz: i32, viewheight: i32, deltaviewheight: i32, bob: i32,
  health: i32, armorpoints: i32, armortype: i32,
  powers: array<i32, 6>, cards: array<i32, 6>, backpack: i32,
  frags: array<i32, 4>,
  readyweapon: i32, pendingweapon: i32,
  weaponowned: array<i32, 9>,
  ammo: array<i32, 4>, maxammo: array<i32, 4>,
  attackdown: i32, usedown: i32, cheats: i32, refire: i32,
  killcount: i32, itemcount: i32, secretcount: i32,
  message: i32,                     // text id (TXT_*) or -1; MSG_* specials below
  msgarg: array<i32, 3>,
  damagecount: i32, bonuscount: i32, attacker: i32,
  extralight: i32, fixedcolormap: i32, colormap: i32,
  psp: array<Psp, 2>,
  didsecret: i32,
  turbo_mark: i32,
  pad: array<i32, 4>,
}
const MSG_MYPOS: i32 = -2;    // msgarg = angle, x, y  ("ang=0x%x;x,y=(0x%x,0x%x)")
const MSG_TURBO: i32 = -3;    // msgarg[0] = player number ("%s is turbo!")
const MSG_LEFT: i32 = -4;     // msgarg[0] = player number+1
const MSG_SCREENSHOT: i32 = -5;
const MSG_GAMMA: i32 = -6;    // msgarg[0] = level

// ------------------------------------------------------------------ map
struct Sector {
  floorh: i32, ceilh: i32, floorpic: i32, ceilpic: i32,
  light: i32, special: i32, tag: i32,
  soundtraversed: i32, soundtarget: i32,
  specialdata: i32,                // attached mover or -1
  thinglist: i32,
  validcount: i32,
  linecount: i32, lineoff: i32,    // into lvl.linebuf
  bb_top: i32, bb_bottom: i32, bb_left: i32, bb_right: i32, // block range (cells)
  sox: i32, soy: i32,              // sound origin (center)
  pad: array<i32, 2>,
}
struct Line {
  v1x: i32, v1y: i32, v2x: i32, v2y: i32,
  dx: i32, dy: i32,
  flags: i32, special: i32, tag: i32,
  side0: i32, side1: i32,
  bb_top: i32, bb_bottom: i32, bb_left: i32, bb_right: i32,
  slopetype: i32,                  // 0 horizontal, 1 vertical, 2 positive, 3 negative
  front: i32, back: i32,
  validcount: i32, v1: i32, v2: i32, pad: i32,
}
const ST_HORIZONTAL: i32 = 0;
const ST_VERTICAL: i32 = 1;
const ST_POSITIVE: i32 = 2;
const ST_NEGATIVE: i32 = 3;
const ML_BLOCKING: i32 = 1;
const ML_BLOCKMONSTERS: i32 = 2;
const ML_TWOSIDED: i32 = 4;
const ML_DONTPEGTOP: i32 = 8;
const ML_DONTPEGBOTTOM: i32 = 16;
const ML_SECRET: i32 = 32;
const ML_SOUNDBLOCK: i32 = 64;
const ML_DONTDRAW: i32 = 128;
const ML_MAPPED: i32 = 256;

struct Side { textureoffset: i32, rowoffset: i32, toptexture: i32, bottomtexture: i32, midtexture: i32, sector: i32, pad: array<i32, 2> }

struct Seg { v1x: i32, v1y: i32, v2x: i32, v2y: i32, offset: i32, angle: u32, side: i32, line: i32, front: i32, back: i32, sidenum: i32, pad: i32 }
struct Subsector { numlines: i32, firstline: i32, sector: i32, pad: i32 }
struct Node { x: i32, y: i32, dx: i32, dy: i32, bbox: array<i32, 8>, child0: i32, child1: i32, pad: array<i32, 2> }
// bbox: [0..3] = right child box top,bottom,left,right ; [4..7] = left child box

struct Lvl {
  numverts: i32, numsegs: i32, numss: i32, numnodes: i32, numlines: i32, numsides: i32, numsectors: i32,
  bmaporgx: i32, bmaporgy: i32, bmapwidth: i32, bmapheight: i32, numblockmap: i32,
  rejectbytes: i32, linebufcount: i32, skyflat: i32, mapnum: i32,
  pad: array<i32, 16>,
  verts: array<vec2<i32>, MAXVERTS>,
  segs: array<Seg, MAXSEGS>,
  ss: array<Subsector, MAXSUBSECTORS>,
  nodes: array<Node, MAXNODES>,
  blockmap: array<i32, MAXBLOCKMAP>,     // raw lump values (sign-extended 16 bit)
  reject: array<u32, MAXREJECTWORDS>,    // bytes packed little endian, incl. quirk bytes after the end
  linebuf: array<i32, MAXLINEBUF>,       // concatenated sector line lists
}

// ------------------------------------------------------------------ game state
struct MapThing { x: i32, y: i32, angle: i32, ttype: i32, options: i32 }

struct Button { line: i32, where_: i32, btexture: i32, btimer: i32, sector: i32 }

struct Intercept { frac: i32, isline: i32, d: i32, pad: i32 }

struct Game {
  gamestate: i32, gameaction: i32, gameskill: i32, gameepisode: i32, gamemap: i32,
  d_skill: i32, d_episode: i32, d_map: i32,
  respawnmonsters: i32, fastparm: i32, nomonsters: i32, respawnparm: i32,
  netgame: i32, deathmatch: i32, playeringame: array<i32, 4>,
  consoleplayer: i32, displayplayer: i32,
  paused: i32, sendpause: i32, sendsave: i32, savegameslot: i32,
  usergame: i32, viewactive: i32,
  demoplayback: i32, demorecording: i32, singledemo: i32, netdemo: i32, timingdemo: i32,
  demo_pos: i32, demo_end: i32,        // byte positions in wad buffer
  gametic: i32, leveltime: i32, levelstarttic: i32,
  totalkills: i32, totalitems: i32, totalsecret: i32,
  secretexit: i32, rndindex: i32, prndindex: i32,
  oldskill: i32,                        // skill of the game before (for fast monsters)
  skytexture: i32,
  // intermission info (wminfo)
  wm_epsd: i32, wm_didsecret: i32, wm_last: i32, wm_next: i32, wm_maxkills: i32, wm_maxitems: i32,
  wm_maxsecret: i32, wm_maxfrags: i32, wm_partime: i32, wm_pnum: i32,
  wm_in: array<i32, 4>, wm_skills: array<i32, 4>, wm_sitems: array<i32, 4>, wm_ssecret: array<i32, 4>,
  wm_stime: array<i32, 4>, wm_frags: array<i32, 16>,
  // demo title loop
  demosequence: i32, pagetic: i32, pagename: i32, advancedemo: i32,
  // level
  playerstarts: array<MapThing, 4>, havestart: array<i32, 4>,
  dmstarts: array<MapThing, 10>, numdmstarts: i32,
  bodyque: array<i32, 32>, bodyqueslot: i32,
  iq_spot: array<MapThing, 128>, iq_time: array<i32, 128>, iquehead: i32, iquetail: i32,
  braintargets: array<i32, 32>, numbraintargets: i32, braintargeton: i32, brain_easy: i32,
  activeceilings: array<i32, 30>, activeplats: array<i32, 30>,
  buttons: array<Button, 16>,
  scrolllines: array<i32, 64>, numscroll: i32,
  levelTimer: i32, levelTimeCount: i32,
  // movement / traversal globals (spec 05 §0.2)
  validcount: i32,
  tmthing: i32, tmflags: i32, tmx: i32, tmy: i32, tmbbox: array<i32, 4>,
  tmfloorz: i32, tmceilingz: i32, tmdropoffz: i32, ceilingline: i32, floatok: i32,
  numspechit: i32, spechit: array<i32, MAXSPECHIT>,
  opentop: i32, openbottom: i32, openrange: i32, lowfloor: i32,
  linetarget: i32, shootthing: i32, shootz: i32, aimslope: i32, attackrange: i32, la_damage: i32,
  topslope: i32, bottomslope: i32,
  bombsource: i32, bombspot: i32, bombdamage: i32,
  crushchange: i32, nofit: i32,
  usething: i32,
  sightzstart: i32, st_x: i32, st_y: i32, st_dx: i32, st_dy: i32, t2x: i32, t2y: i32,
  tr_x: i32, tr_y: i32, tr_dx: i32, tr_dy: i32,      // trace divline
  numintercepts: i32, intercepts: array<Intercept, MAXINTERCEPTS>,
  bestslidefrac: i32, secondslidefrac: i32, bestslideline: i32, secondslideline: i32,
  slidemo: i32, tmxmove: i32, tmymove: i32,
  onground: i32,
  soundtarget: i32,
  vileobj: i32, viletryx: i32, viletryy: i32, corpsehit: i32,
  bulletslope: i32,
  // commands
  maketic: i32, lastrealtic: i32,
  localcmds: array<vec4<i32>, 16>,     // forward, side, angle, buttons(+chat<<8)
  ticdup: i32,
  turnheld: i32, lookheld: i32,
  gamekeydown: array<i32, 256>,
  mousebuttons: array<i32, 3>, mousex: i32, mousey: i32,
  dclicktime: i32, dclickstate: i32, dclicks: i32, dclicktime2: i32, dclickstate2: i32, dclicks2: i32,
  nextweapon_req: i32,                 // +1 next, -1 previous, 0 none
  turbo_scale: i32,
  savedescription_set: i32,
  // cheats progress
  cheatpos: array<i32, 24>,
  // misc
  error: i32,                           // nonzero = fatal error code
  errarg: array<i32, 4>,
  levelload: i32,                       // 1 = a level must be loaded by the setup pipelines this tic
  ticphase: i32,
  // requests from the simulation to the UI / sound code (handled in the UI pipelines)
  req_ststart: i32, req_hustart: i32, req_sndstart: i32, req_wipe: i32, req_wistart: i32, req_fstart: i32, req_amstop: i32,
  req_music: i32,                       // music number to change to (0 = none pending)
  ntics: i32,                           // tics to run in this frame (set by the events pipeline)
  evq: array<vec4<i32>, 64>, evq_head: i32, evq_tail: i32,   // input reports waiting (ring of 64, spec 01 §2.1)
  advancedemo_pending: i32, defdemo: i32, startup_done: i32,
  reborn_req: i32,
  aim_angle: i32,
  pad: array<i32, 30>,
}

struct Snd {
  ch_sfx: array<i32, 8>, ch_origin: array<i32, 8>, ch_pos: array<i32, 8>, ch_len: array<i32, 8>,
  ch_start: array<i32, 8>, ch_vol: array<i32, 8>, ch_sep: array<i32, 8>, ch_prio: array<i32, 8>,
  ch_x: array<i32, 8>, ch_y: array<i32, 8>, ch_rate: array<i32, 8>,
  sfxvolume: i32, musicvolume: i32, numchannels: i32,
  qn: i32,                             // queued events this tic
  q: array<vec4<i32>, 256>,           // (kind<<16 | sfx, origin, x, y)
  ql: array<vec4<i32>, 256>,          // listener (valid, x, y, angle) at queue time
  music: i32, music_looping: i32,
  mixn: i32, pad: array<i32, 7>,
}

struct Mach {
  f: array<i32, 192>, pc: array<i32, 192>, l: array<i32, 3072>,
  sp: i32, rv: i32, in_cs: i32, running: i32,
  tphase: i32,      // 0 no tic in progress, 1 part A done, 2 machine started (part C follows when it ends)
  tdone: i32,       // tics finished in this picture
  switches: i32,    // pipeline switches (statistics)
  pad: array<i32, 5>,
}
struct GS {
  g: Game,
  players: array<Player, 4>,
  snd: Snd,
  ui: UiState,                         // defined in ui_defs.wgsl
  rp: RPersist,                        // defined in r_defs.wgsl
  numsectors_dummy: i32,
  thinker_prev: array<i32, NUMTHINKERNODES>,
  thinker_next: array<i32, NUMTHINKERNODES>,
  thinker_kind: array<i32, NUMTHINKERNODES>,  // TK_* ; negative = removed, waiting to be unlinked
  mobj_free: array<i32, MAXMOBJS>, mobj_free_head: i32, mobj_free_tail: i32, mobj_free_count: i32,
  mover_free: array<i32, MAXMOVERS>, mover_free_count: i32,
  mobjs: array<Mobj, MAXMOBJS>,
  movers: array<Mover, MAXMOVERS>,
  sectors: array<Sector, MAXSECTORS>,
  lines: array<Line, MAXLINES>,
  sides: array<Side, MAXSIDES>,
  blocklinks: array<i32, MAXCELLS>,
  texturetranslation: array<i32, MAXTEXTURES>,
  flattranslation: array<i32, MAXFLATS>,
  m: Mach,                             // stack of the simulation machine (sim_machine.wgsl)
}

// ------------------------------------------------------------------ screen
struct Scr {
  pix: array<u32, 64000>,     // the picture (color numbers), 320x200, never cleared
  old: array<u32, 64000>,     // melt: start picture
  disp: array<u32, 64000>,    // what is shown while melting
  bg: array<u32, 10240>,      // status bar background (320x32)
  palette: i32, showdisp: i32, gamma: i32, frame: i32,
}

// ------------------------------------------------------------------ io (JS <-> GPU)
const IO_MAXEV: i32 = 128;
struct Io {
  // ---- written by JS each frame
  realtics: i32, nevents: i32, audio_req: i32, hidden: i32,
  argc: i32, args: array<i32, 15>,     // startup options (see main.js)
  events: array<vec4<i32>, IO_MAXEV>,  // type, data1, data2, data3
  // ---- written by GPU, read back by JS (starts at IO_OUT)
  out_flags: i32, quit: i32, error: i32, ntics_run: i32,
  errarg: array<i32, 4>,
  music: i32, music_loop: i32, audio_n: i32, gametic: i32,
  dbg_n: i32, pad: array<i32, 3>,
  audio: array<i32, 4096>,             // interleaved left/right samples, signed 16-bit range
  dbg: array<i32, 4096>,
}
const IO_OUT_WORDS: i32 = 4 + 15 + 1 + 4 * IO_MAXEV; // word offset of out_flags

struct Params { mode: i32, k: i32, a: i32, b: i32 }

@group(0) @binding(0) var<storage, read> wad: array<u32>;
@group(0) @binding(1) var<storage, read_write> tab: array<i32>;
@group(0) @binding(2) var<storage, read_write> gs: GS;
@group(0) @binding(3) var<storage, read_write> lvl: Lvl;
@group(0) @binding(4) var<storage, read_write> scr: Scr;
@group(0) @binding(5) var<storage, read_write> rs: RScratch;  // defined in r_defs.wgsl
@group(0) @binding(6) var<storage, read_write> io: Io;
@group(0) @binding(7) var<uniform> prm: Params;

// ------------------------------------------------------------------ runtime table header (tab[T_HDR + H_*]), filled by main.js
const H_NUMTEXTURES: i32 = 0;
const H_TEXTURES: i32 = 1;      // per texture 8 ints: width, height, widthmask, coltable, compstart, compend, name0, name1
const H_NUMFLATS: i32 = 2;
const H_FLATS: i32 = 3;         // per flat: byte offset of the 4096 bytes in wad[] (or -1)
const H_SPRITES: i32 = 4;       // per sprite: numframes, framebase ; per frame (at framebase): rotate, lump[8], flip[8] (17 ints)
const H_LUMPS: i32 = 5;         // per lump: byte offset, size
const H_NUMLUMPS: i32 = 6;
const H_GNAMES: i32 = 7;        // per G_* name: lump index or -1
const H_TEXTS: i32 = 8;         // per text: offset (into tab, chars as ints), length
const H_MAPS: i32 = 9;          // per map 1..40 (index map): lump index of marker, sidetex offset, sectorflat offset (3 ints)
const H_SWITCHES: i32 = 10;     // count at [0], then pairs (off, on)
const H_ANIMS: i32 = 11;        // count at [0], then (istexture, picnum, basepic, speed)
const H_SKYFLAT: i32 = 12;      // flat number of F_SKY1
const H_COLORMAP: i32 = 13;     // byte offset of COLORMAP lump in wad[]
const H_PLAYPAL: i32 = 14;      // byte offset of PLAYPAL lump
const H_DEMOS: i32 = 15;        // 4 x (byte offset, size), -1 if missing
const H_COMMERCIAL: i32 = 16;   // 1 = Doom II
const H_FIRSTSPRITELUMP: i32 = 17;
const H_NUMSPRITELUMPS: i32 = 18;
const H_SPRLUMPS: i32 = 19;     // per sprite lump (index from S_START+1): byte offset of patch
const H_GAMEMODE: i32 = 20;     // 0 shareware 1 registered 2 retail 3 commercial
const H_CHEATS: i32 = 21;       // cheat sequences: per cheat 16 ints (len, chars...) in order of ch01 §9.3 table (see main.js)
const H_TEXNAMEOK: i32 = 22;
const H_SKYTEX: i32 = 23;     // texture numbers of SKY1..SKY4 (-1 if missing)

// ------------------------------------------------------------------ basic helpers shared by all pipelines
fn hdr(i: i32) -> i32 { return tab[T_HDR + i]; }

// byte read from the wad/texture pool; out of range reads 0 (spec 09 §7)
fn wbyte(addr: i32) -> i32 {
  if (addr < 0 || (addr >> 2) >= i32(arrayLength(&wad))) { return 0; }
  return i32((wad[u32(addr) >> 2u] >> ((u32(addr) & 3u) * 8u)) & 255u);
}
fn wu16(addr: i32) -> i32 { return wbyte(addr) | (wbyte(addr + 1) << 8); }
fn ws16(addr: i32) -> i32 { return (wu16(addr) << 16) >> 16; }
fn ws32(addr: i32) -> i32 { return wu16(addr) | (wu16(addr + 2) << 16); }

fn lump_ofs(l: i32) -> i32 { return tab[hdr(H_LUMPS) + 2 * l]; }
fn lump_size(l: i32) -> i32 { return tab[hdr(H_LUMPS) + 2 * l + 1]; }
fn gname_lump(g: i32) -> i32 { return tab[hdr(H_GNAMES) + g]; }

fn st_sprite(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ]; }
fn st_frame(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ + 1]; }
fn st_tics(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ + 2]; }
fn st_action(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ + 3]; }
fn st_next(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ + 4]; }
fn st_xoff(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ + 5]; }
fn st_yoff(s: i32) -> i32 { return tab[T_STATES + s * STATE_SZ + 6]; }

const MI_DOOMEDNUM: i32 = 0; const MI_SPAWNSTATE: i32 = 1; const MI_SPAWNHEALTH: i32 = 2; const MI_SEESTATE: i32 = 3;
const MI_SEESOUND: i32 = 4; const MI_REACTIONTIME: i32 = 5; const MI_ATTACKSOUND: i32 = 6; const MI_PAINSTATE: i32 = 7;
const MI_PAINCHANCE: i32 = 8; const MI_PAINSOUND: i32 = 9; const MI_MELEESTATE: i32 = 10; const MI_MISSILESTATE: i32 = 11;
const MI_DEATHSTATE: i32 = 12; const MI_XDEATHSTATE: i32 = 13; const MI_DEATHSOUND: i32 = 14; const MI_SPEED: i32 = 15;
const MI_RADIUS: i32 = 16; const MI_HEIGHT: i32 = 17; const MI_MASS: i32 = 18; const MI_DAMAGE: i32 = 19;
const MI_ACTIVESOUND: i32 = 20; const MI_FLAGS: i32 = 21; const MI_RAISESTATE: i32 = 22;
fn mi(t: i32, f: i32) -> i32 { return tab[T_MOBJINFO + t * MI_SZ + f]; }

fn wi_ammo(w: i32) -> i32 { return tab[T_WEAPONS + w * WI_SZ]; }
fn wi_up(w: i32) -> i32 { return tab[T_WEAPONS + w * WI_SZ + 1]; }
fn wi_down(w: i32) -> i32 { return tab[T_WEAPONS + w * WI_SZ + 2]; }
fn wi_ready(w: i32) -> i32 { return tab[T_WEAPONS + w * WI_SZ + 3]; }
fn wi_atk(w: i32) -> i32 { return tab[T_WEAPONS + w * WI_SZ + 4]; }
fn wi_flash(w: i32) -> i32 { return tab[T_WEAPONS + w * WI_SZ + 5]; }

fn finesine(i: i32) -> i32 { return tab[T_SINE + i]; }
fn finecosine(i: i32) -> i32 { return tab[T_SINE + 2048 + i]; }
fn finetangent(i: i32) -> i32 { return tab[T_TAN + i]; }   // reads into sine past 4095 (spec 02 §4)
fn ang_fine(a: u32) -> i32 { return i32(a >> 19u); }

fn commercial() -> bool { return hdr(H_COMMERCIAL) != 0; }

// display random (M_Random)
fn m_random() -> i32 { gs.g.rndindex = (gs.g.rndindex + 1) & 255; return tab[T_RND + gs.g.rndindex]; }

// text access: chars stored as ints in tab
fn text_len(t: i32) -> i32 { return tab[hdr(H_TEXTS) + 2 * t + 1]; }
fn text_char(t: i32, i: i32) -> i32 { return tab[tab[hdr(H_TEXTS) + 2 * t] + i]; }

fn fatal(code: i32, a: i32, b: i32) { if (gs.g.error == 0) { gs.g.error = code; gs.g.errarg[0] = a; gs.g.errarg[1] = b; } }

// --- fixed point (spec 02 §2, §3)
fn fixmul(a: i32, b: i32) -> i32 {
  // exact (a*b) >> 16 with floor, keep low 32 bits
  let al = u32(a) & 0xFFFFu; let ah = a >> 16;
  let bl = u32(b) & 0xFFFFu; let bh = b >> 16;
  // a*b = ah*bh<<32 + (ah*bl + al*bh)<<16 + al*bl ; result = (a*b)>>16 low 32 bits
  let lo = al * bl;                         // u32, fits
  let mid1 = ah * i32(bl);                  // fits in i32? ah in [-32768,32767], bl<65536 -> |mid| < 2^31
  let mid2 = i32(al) * bh;
  // result = (ah*bh << 16) + mid1 + mid2 + (lo >> 16), wrapping
  return ((ah * bh) << 16) + mid1 + mid2 + i32(lo >> 16u);
}
fn iabs(a: i32) -> i32 { if (a < 0) { return -a; } return a; }  // -MININT == MININT
// 64-bit helpers via u32 pairs for division
fn fixdiv(a: i32, b: i32) -> i32 {
  if ((iabs(a) >> 14) >= iabs(b)) {
    if ((a ^ b) < 0) { return MININT; }
    return MAXINT;
  }
  // exact (a << 16) / b truncated toward zero, low 32 bits
  let neg = (a < 0) != (b < 0);
  let ua = u32(iabs(a));    // for MININT gives 0x80000000 as u32: correct magnitude
  let ub = u32(iabs(b));
  if (ub == 0u) { return 0; }
  // long division of the 48-bit number ua << 16 (the quotient fits in 31 bits)
  var r: u32 = 0u; var q: u32 = 0u;
  let nb = 48 + min(lvl.pad[15], 0);   // 48; not a constant, so the loop isn't unrolled
  for (var i = nb - 1; i >= 0; i--) {
    var bit: u32;
    if (i >= 16) { bit = (ua >> u32(i - 16)) & 1u; } else { bit = 0u; }
    let top = r >> 31u;
    r = (r << 1u) | bit;
    q = q << 1u;
    if (top != 0u || r >= ub) { r = r - ub; q = q | 1u; }
  }
  var r2 = q;
  if (neg) { r2 = ~r2 + 1u; }
  return i32(r2);
}
