// Shared state layout. Every engine kernel (sim, hash, snd, ui, render) sees the same buffers.
// "Pointers" are indices; 0 is null for mobjs/specials/thinkers, -1 for "none" elsewhere.

const MAXMOBJ = 8192;          // thinker ids 1..8191 are mobjs
const MAXSPEC = 4096;          // thinker ids 8192.. are sector specials
const MAXTH = 12288;
const FRACUNIT = 65536;
const MAXINT = 2147483647;
const MININT = -2147483647 - 1;
const ANG45 = 0x20000000u;
const ANG90 = 0x40000000u;
const ANG180 = 0x80000000u;
const ANG270 = 0xC0000000u;
const ONFLOORZ = MININT;
const ONCEILINGZ = MAXINT;
const ORG_SECTOR = 0x10000;    // sound origin ids: mobj index | 0x10000+sector | 0x20000+button
const ORG_BUTTON = 0x20000;

// thinker function codes
const FN_FREE = 0;
const FN_REMOVED = -1;
const FN_MOBJ = 1;
const FN_DOOR = 2;
const FN_FLOOR = 3;
const FN_CEILING = 4;
const FN_PLAT = 5;
const FN_FLASH = 6;
const FN_STROBE = 7;
const FN_GLOW = 8;
const FN_FLICKER = 9;
const FN_STASIS = 10;          // "function == NULL": linked, skipped, still hashed

struct Mobj {
  x: i32, y: i32, z: i32, angle: u32,
  momx: i32, momy: i32, momz: i32,
  floorz: i32, ceilingz: i32, radius: i32, height: i32,
  ty: i32, tics: i32, state: i32, sprite: i32, frame: i32,
  flags: i32, health: i32, movedir: i32, movecount: i32,
  reactiontime: i32, threshold: i32, lastlook: i32,
  tgt: i32, tracer: i32, player: i32,      // player: 0 = none, else player number + 1
  snext: i32, sprev: i32, bnext: i32, bprev: i32, ss: i32,
  spx: i32, spy: i32, spang: i32, spty: i32, spopt: i32,   // spawnpoint
  idx: i32,                                // scratch: enumeration index (hash kernel)
}

struct Thinker { prev: i32, next: i32, func: i32 }

struct Special {
  kind: i32, ty: i32, sector: i32, topheight: i32, bottomheight: i32, speed: i32,
  direction: i32, topwait: i32, topcountdown: i32, crush: i32, newspecial: i32, texture: i32,
  dest: i32, tag: i32, olddirection: i32, low: i32, high: i32, wait: i32, count: i32,
  status: i32, oldstatus: i32, maxlight: i32, minlight: i32, maxtime: i32, mintime: i32,
  darktime: i32, brighttime: i32,
}

struct Sector {
  floorheight: i32, ceilingheight: i32, floorpic: i32, ceilingpic: i32,
  lightlevel: i32, special: i32, tag: i32,
  soundtraversed: i32, soundtarget: i32, validcount: i32,
  thinglist: i32, specialdata: i32,
  linecount: i32, firstline: i32,
  btop: i32, bbottom: i32, bleft: i32, bright: i32,
  sox: i32, soy: i32,
}

struct Line {
  x1: i32, y1: i32, x2: i32, y2: i32, dx: i32, dy: i32,
  flags: i32, special: i32, tag: i32, side0: i32, side1: i32,
  slopetype: i32, bt: i32, bb: i32, bl: i32, br: i32,
  fs: i32, bs: i32, validcount: i32,
}

struct Side {
  textureoffset: i32, rowoffset: i32, toptexture: i32, bottomtexture: i32, midtexture: i32, sector: i32,
}

struct Seg {
  x1: i32, y1: i32, x2: i32, y2: i32, angle: u32, offset: i32, line: i32, side: i32, fs: i32, bs: i32,
}

struct Subsector { first: i32, num: i32, sector: i32 }

struct Node {
  x: i32, y: i32, dx: i32, dy: i32,
  bbox: array<i32, 8>,
  c0: i32, c1: i32,
}

struct Psprite { state: i32, tics: i32, sx: i32, sy: i32 }   // state -1 = null

struct Player {
  mo: i32, playerstate: i32,
  fwd: i32, side: i32, turn: i32, buttons: i32,
  viewz: i32, viewheight: i32, deltaviewheight: i32, bob: i32,
  health: i32, armorpoints: i32, armortype: i32,
  powers: array<i32, 6>, cards: array<i32, 6>, backpack: i32, frags: array<i32, 4>,
  readyweapon: i32, pendingweapon: i32, weaponowned: array<i32, 9>,
  ammo: array<i32, 4>, maxammo: array<i32, 4>,
  attackdown: i32, usedown: i32, cheats: i32, refire: i32,
  killcount: i32, itemcount: i32, secretcount: i32, msg: i32, msgseq: i32,
  damagecount: i32, bonuscount: i32, attacker: i32, extralight: i32, fixedcolormap: i32,
  psp: array<Psprite, 2>, didsecret: i32,
}

struct MapThing { x: i32, y: i32, angle: i32, ty: i32, options: i32 }
struct Button { line: i32, where_: i32, btexture: i32, btimer: i32, sector: i32 }
struct Intercept { frac: i32, isline: i32, d: i32 }
struct SndEvent { sfx: i32, origin: i32, x: i32, y: i32, lx: i32, ly: i32, la: u32, lid: i32 }
struct SndChannel { sfx: i32, origin: i32, ox: i32, oy: i32, serial: i32 }   // voice of channel i = voice with the same serial
struct Voice { serial: i32, sfx: i32, pos: i32, end: i32, frac: i32, step: i32, lvol: i32, rvol: i32, start: i32 }   // serial 0 = free

// Global scalars and small arrays.
struct Globals {
  // host-visible block (first 32 words)
  err: i32, errarg: i32, done: i32, gametic: i32,
  gamestate: i32, leveltime: i32, gameepisode: i32, gamemap: i32,
  gameskill: i32, hashed: i32, framevalid: i32, stepcount: i32,
  quit: i32, nhash: i32, nframes: i32, levelnum: i32,
  // options written by the host before the first tic
  gamemode: i32, gameversion: i32, demo_p: i32, demo_end: i32,
  opt_nodraw: i32, opt_screenblocks: i32, opt_detail: i32, opt_deathmatch: i32,
  opt_interactive: i32, startskill: i32, startepisode: i32, startmap: i32,
  opt_nomonsters: i32, opt_respawn: i32, opt_fast: i32, opt_timer: i32,
  // live input (interactive play): one ticcmd
  in_fwd: i32, in_side: i32, in_turn: i32, in_buttons: i32,
  menuactive: i32, gamma: i32, opt_audio: i32, opt_video: i32,

  gameaction: i32, demoplayback: i32, singledemo: i32, netgame: i32,
  deathmatch: i32, respawnparm: i32, fastparm: i32, nomonsters: i32,
  respawnmonsters: i32, consoleplayer: i32, paused: i32, secretexit: i32,
  usergame: i32, viewactive: i32, automapactive: i32, dskill: i32,
  prndindex: i32, rndindex: i32, validcount: i32, levelstarttic: i32,
  playeringame: array<i32, 4>,
  totalkills: i32, totalitems: i32, totalsecret: i32, skytexture: i32,
  wm_next: i32, wm_last: i32, wm_epsd: i32, wm_partime: i32, wm_didsecret: i32, wm_leveltime: i32,

  // map counts
  numsectors: i32, numlines: i32, numsides: i32, numsegs: i32, numss: i32, numnodes: i32,
  rejectofs: i32, rejectlen: i32, bmaporgx: i32, bmaporgy: i32, bmapwidth: i32, bmapheight: i32,
  totallines: i32,

  // thinker pools
  mobjcur: i32, speccur: i32, curth: i32,
  // collision globals (chapter 05)
  tmthing: i32, tmflags: i32, tmx: i32, tmy: i32, tmbbox: array<i32, 4>,
  tmfloorz: i32, tmceilingz: i32, tmdropoffz: i32, ceilingline: i32, floatok: i32, tmss: i32,
  numspechit: i32, spechit: array<i32, 256>,
  opentop: i32, openbottom: i32, openrange: i32, lowfloor: i32,
  linetarget: i32, shootthing: i32, shootz: i32, la_damage: i32, attackrange: i32, aimslope: i32,
  topslope: i32, bottomslope: i32,
  trx: i32, try_: i32, trdx: i32, trdy: i32, numint: i32,
  crushchange: i32, nofit: i32, bulletslope: i32, onground: i32,
  tmxmove: i32, tmymove: i32, bestslidefrac: i32, bestslideline: i32,
  soundtarget: i32, corpsehit: i32, vilex: i32, viley: i32,
  brain_easy: i32, numbraintargets: i32, braintargeton: i32, braintargets: array<i32, 64>,
  iquehead: i32, iquetail: i32, bodyqueslot: i32,
  itemque: array<MapThing, 128>, itemtime: array<i32, 128>, bodyque: array<i32, 32>,
  playerstarts: array<MapThing, 4>, dmstarts: array<MapThing, 10>, numdmstarts: i32,
  activeceilings: array<i32, 30>, activeplats: array<i32, 30>,
  buttons: array<Button, 16>,
  numlinespecials: i32, linespecials: array<i32, 64>,
  leveltimer: i32, leveltimecount: i32,
  // intermission / finale / title loop (chapter 10)
  wi_state: i32, wi_sp: i32, wi_accel: i32, wi_cnt: i32, wi_bcnt: i32, wi_pause: i32, wi_pointer: i32,
  wi_c: array<i32, 5>, wi_t: array<i32, 5>, wi_ctr: array<i32, 10>, wi_next: array<i32, 10>,
  fin_stage: i32, fin_count: i32, fin_text: i32, fin_flat: i32, fin_laststage: i32,
  cast_num: i32, cast_state: i32, cast_tics: i32, cast_death: i32, cast_frames: i32, cast_melee: i32, cast_attacking: i32,
  wipeforce: i32, music: i32,
  // sound-start events of this tic, consumed by the snd kernel
  sndn: i32, sndq: array<SndEvent, 512>,
  // VM
  pc: i32, bp: i32,
  stk: array<i32, 8192>,
}

struct World {
  sectors: array<Sector, 2048>,
  lines: array<Line, 16384>,
  sides: array<Side, 24576>,
  segs: array<Seg, 24576>,
  ss: array<Subsector, 8192>,
  nodes: array<Node, 8192>,
  seclines: array<i32, 32768>,
  bmap: array<i32, 65536>,
  blocklinks: array<i32, 32768>,
  inter: array<Intercept, 1024>,
  rs: array<i32, 8192>,          // explicit stack for sound flood / BSP walks
}

struct State { sprite: i32, frame: i32, tics: i32, action: i32, next: i32, misc1: i32, misc2: i32 }
struct Info {
  doomednum: i32, spawnstate: i32, spawnhealth: i32, seestate: i32, seesound: i32, reactiontime: i32,
  attacksound: i32, painstate: i32, painchance: i32, painsound: i32, meleestate: i32, missilestate: i32,
  deathstate: i32, xdeathstate: i32, deathsound: i32, speed: i32, radius: i32, height: i32, mass: i32,
  damage: i32, activesound: i32, flags: i32, raisestate: i32,
}
struct Weapon { ammo: i32, up: i32, down: i32, ready: i32, atk: i32, flash: i32 }
struct Anim { istex: i32, pic: i32, base: i32, num: i32, speed: i32 }
struct Sfx { priority: i32, link: i32, lump_ofs: i32, lump_len: i32, link_pitch: i32, link_volume: i32 }   // lump_ofs -1 = missing
struct TexInfo { name0: u32, name1: u32, width: i32, height: i32, wmask: i32, colofs: i32, compofs: i32, compsize: i32 }   // colofs: word index of the column directory (byte offsets)
struct SpriteFrame { rotate: i32, lump: array<i32, 8>, flip: array<i32, 8> }
struct SpriteDef { first: i32, num: i32 }
struct SpriteLump { ofs: i32, width: i32, offset: i32, topoffset: i32, end: i32 }
struct LumpInfo { name0: u32, name1: u32, ofs: i32, len: i32 }

// Tables built by the host from data/*.json, DEHACKED and WAD directories.
// Read-write because G_InitNew patches states/mobjinfo for fast monsters.
struct Tables {
  finesine: array<i32, 10240>,
  finetangent: array<i32, 4096>,
  tantoangle: array<u32, 2049>,
  rnd: array<i32, 256>,
  states: array<State, 967>,
  info: array<Info, 137>,
  weapons: array<Weapon, 9>,
  sfx: array<Sfx, 109>,
  numanims: i32, anims: array<Anim, 32>,
  numswitches: i32, switches: array<i32, 100>,
  texheight0: i32,
  numlumps: i32, firstflat: i32, numflats: i32, numtextures: i32, skyflat: i32,
  skytex: array<i32, 4>,          // SKY1..SKY4 texture numbers
  has_map31: i32,
  playpal: i32, colormap: i32,    // lump offsets
  sprites: array<SpriteDef, 138>,
  sprframes: array<SpriteFrame, 4096>,
  sprlumps: array<SpriteLump, 4096>,
  backflat: i32, ui: array<i32, 512>,            // offsets of UI patches (see names in host)
  tex: array<TexInfo, 2048>,
  gamma: array<i32, 1280>,
  finflats: array<i32, 10>,       // lump offsets of the finale background flats
  flattrans: array<i32, 2048>,
  textrans: array<i32, 2048>,
  lumps: array<LumpInfo, 8192>,
  texhash: array<i32, 4096>,      // open addressing, name -> texture + 1
  lumphash: array<i32, 16384>,    // name -> last lump with that name + 1
  pars: array<i32, 96>,           // seconds: [ep*10+map] for Doom 1, [50+map] for Doom II
  strs: array<i32, 640>,          // (byte offset in wad buffer, length) pairs per STR_* id
}

// Renderer, status bar, HUD and sound state (nothing here influences the simulation).
struct ColCmd { next: i32, yl: i32, yh: i32, frac: i32, step: i32, src: i32, end: i32, cm: i32, kind: i32 }   // kind 0 normal, 1..3 translated, -1 fuzz (cm = fuzzpos)
struct SpanCmd { next: i32, x1: i32, x2: i32, pos: u32, step: u32, cm: i32, src: i32 }
struct Visplane { height: i32, pic: i32, light: i32, minx: i32, maxx: i32 }
struct Drawseg {
  seg: i32, x1: i32, x2: i32, scale1: i32, scale2: i32, scalestep: i32, silhouette: i32,
  bsil: i32, tsil: i32, top: i32, bottom: i32, mcol: i32,     // clip references: openings[ref + x]; MININT = null
}
struct Vissprite {
  x1: i32, x2: i32, gx: i32, gy: i32, gz: i32, gzt: i32, startfrac: i32, scale: i32, xiscale: i32,
  texturemid: i32, lump: i32, cm: i32, flags: i32,            // cm -1 = shadow
}
struct UiCmd { op: i32, a: i32, b: i32, c: i32, d: i32 }
struct Render {
  fb: array<u32, 64000>, bg: array<u32, 10240>,
  // view setup (chapter 09 section 5)
  setup: i32, blocks: i32, detail: i32, viewwidth: i32, scaledwidth: i32, viewheight: i32, vwx: i32, vwy: i32,
  centerx: i32, centery: i32, clipangle: u32, pscale: i32, piscale: i32,
  v2x: array<i32, 4096>, x2v: array<u32, 324>, yslope: array<i32, 200>, distscale: array<i32, 320>,
  scalelight: array<i32, 768>, zlight: array<i32, 2048>,
  // per frame
  framecount: i32, fuzzpos: i32, viewx: i32, viewy: i32, viewz: i32, viewangle: u32, viewsin: i32, viewcos: i32,
  extralight: i32, fixedcm: i32, ncols: i32, nspans: i32, npl: i32, nds: i32, nvis: i32, lastopening: i32,
  headA: array<i32, 320>, tailA: array<i32, 320>, headB: array<i32, 320>, tailB: array<i32, 320>,
  rowhead: array<i32, 200>, rowtail: array<i32, 200>, spanstart: array<i32, 200>,
  solidf: array<i32, 400>, solidl: array<i32, 400>, newend: i32,
  cclip: array<i32, 320>, fclip: array<i32, 320>,
  vp: array<Visplane, 320>, vtop: array<i32, 103680>, vbot: array<i32, 103680>,   // stride 324, column x at +x+1
  ds: array<Drawseg, 257>, vis: array<Vissprite, 136>, order: array<i32, 136>,
  openings: array<i32, 90000>,   // 0 viewheight, 320 -1, 640 clipbot, 960 cliptop, 1280 pool
  secdone: array<i32, 2048>,
  cols: array<ColCmd, 65536>, spans: array<SpanCmd, 32768>,
  // status bar, HUD
  st_first: i32, st_face: i32, st_facecount: i32, st_oldhealth: i32, st_priority: i32, st_lastattack: i32, st_palette: i32,
  st_rnd: i32, st_oldweap: array<i32, 9>,
  o_armsbg: i32, o_arms: array<i32, 6>, o_face: i32, o_key: array<i32, 3>,
  msg: i32, msgon: i32, msgcount: i32, borderfull: i32, fullscreen: i32,
  wstate: i32, wlevel: i32, rgbpal: i32, rgb: array<u32, 256>,
  nui: i32, uiq: array<UiCmd, 2048>,
  // sound
  chan: array<SndChannel, 8>, voice: array<Voice, 8>, voiceseq: i32,
}

@group(0) @binding(0) var<storage, read_write> g: Globals;
@group(0) @binding(1) var<storage, read_write> mo: array<Mobj, MAXMOBJ>;
@group(0) @binding(2) var<storage, read_write> th: array<Thinker, MAXTH>;
@group(0) @binding(3) var<storage, read_write> sp: array<Special, MAXSPEC>;
@group(0) @binding(4) var<storage, read_write> w: World;
@group(0) @binding(5) var<storage, read_write> T: Tables;
@group(0) @binding(6) var<storage, read_write> pl: array<Player, 4>;
@group(0) @binding(7) var<storage, read> wad: array<u32>;
@group(0) @binding(8) var<storage, read_write> out: array<u32>;   // results of a batch, read back by the host
@group(0) @binding(9) var<storage, read_write> R: Render;
const VIDOUT = 2048;           // word offset of packed RGB24 frames in `out` (48000 words each)
const AUDOUT = 4000000;        // word offset of audio: 315 stereo s16 samples per frame

fn wad8(o: i32) -> i32 { return i32((wad[o >> 2u] >> (u32(o & 3) * 8u)) & 255u); }
fn wad16(o: i32) -> i32 { return wad8(o) | (wad8(o + 1) << 8u); }
fn wads16(o: i32) -> i32 { return (wad16(o) << 16u) >> 16u; }
fn wad32(o: i32) -> i32 { return wad16(o) | (wad16(o + 2) << 16u); }
