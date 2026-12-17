const ISZ: i32 = 24;
const I_speed: i32 = 2;
const NANIM: i32 = 22;
const NSPR: i32 = 138;
const NSTATES: i32 = 967;
const NSW: i32 = 40;
const NTX: i32 = 298;
const NTYPES: i32 = 137;
const TX_ask_quickload: i32 = 80;
const TX_ask_quicksave: i32 = 79;
const TX_empty_slot: i32 = 86;
const TX_startup_CD_ROM: i32 = 297;
const T_ANIM: i32 = 29573;
const T_ATAN: i32 = 14336;
const T_CHARS: i32 = 31097;
const T_INFO: i32 = 26093;
const T_RND: i32 = 16385;
const T_SINE: i32 = 4096;
const T_SPR: i32 = 29381;
const T_STATES: i32 = 17921;
const T_SWITCH: i32 = 29705;
const T_TXT: i32 = 29905;
const T_WEAP: i32 = 29519;

const FU: i32 = 65536;
const MAXMO: i32 = 16384;
const MAXMV: i32 = 8192;
const NTH: i32 = 24576;
const MAXSEC: i32 = 8192;
const PHSEC: i32 = 8191;
const BMAPCELLS: i32 = 65536;
const NTEXT: i32 = 420;
const HEAPSZ: i32 = 131072;
const STKSZ: i32 = 512;
const SQMAX: i32 = 512;
const LOADPC: i32 = 500; const HASHPC: i32 = 501; const SAVEPC: i32 = 502; const UNSAVEPC: i32 = 503; const COMPPC: i32 = 504; const DRAWPC: i32 = 505; const SNDPC: i32 = 506;
const ACTN_NONE: i32 = 0; const ACTN_LOADLEVEL: i32 = 1; const ACTN_NEWGAME: i32 = 2; const ACTN_LOADGAME: i32 = 3; const ACTN_SAVEGAME: i32 = 4; const ACTN_PLAYDEMO: i32 = 5; const ACTN_COMPLETED: i32 = 6; const ACTN_VICTORY: i32 = 7; const ACTN_WORLDDONE: i32 = 8; const ACTN_SHOT: i32 = 9;
const OHDR: i32 = 64;
struct Mobj {
  x: i32, y: i32, z: i32, angle: i32,
  momx: i32, momy: i32, momz: i32, floorz: i32,
  ceilingz: i32, radius: i32, height: i32, health: i32,
  typ: i32, st: i32, tics: i32, sprite: i32,
  frame: i32, flags: i32, movedir: i32, movecount: i32,
  reaction: i32, threshold: i32, lastlook: i32, tgt: i32,
  tracer: i32, player: i32, snext: i32, sprev: i32,
  bnext: i32, bprev: i32, subsec: i32, sec: i32,
  spx: i32, spy: i32, spang: i32, sptype: i32,
  spopts: i32, gone: i32, num: i32, pad: i32,
}
struct Mover {
  kind: i32, typ: i32, sec: i32, dir: i32,
  speed: i32, dest: i32, low: i32, crush: i32,
  wait: i32, count: i32, olddir: i32, tag: i32,
  newspecial: i32, newpic: i32, gone: i32, paused: i32,
  slot: i32, p0: i32, p1: i32, p2: i32,
}
struct Psp { st: i32, tics: i32, sx: i32, sy: i32 }
struct Player {
  ingame: i32, mo: i32, pst: i32, fwd: i32,
  side: i32, turn: i32, buttons: i32, chat: i32,
  viewz: i32, viewheight: i32, dvh: i32, bob: i32,
  health: i32, armorpts: i32, armortype: i32, backpack: i32,
  powers: array<i32, 6>, cards: array<i32, 6>,
  frags: array<i32, 4>,
  ready: i32, pending: i32, attackdown: i32, usedown: i32,
  owned: array<i32, 9>, cheats: i32, refire: i32, kills: i32,
  ammo: array<i32, 4>, maxammo: array<i32, 4>,
  items: i32, secrets: i32, msg: i32, damagecount: i32,
  bonuscount: i32, attacker: i32, extralight: i32, fixedcm: i32,
  psp: array<Psp, 2>,
  didsecret: i32, turbo: i32, colormap: i32, pad: i32,
}
struct Sector {
  floorh: i32, ceilh: i32, floorpic: i32, ceilpic: i32,
  light: i32, special: i32, tag: i32, things: i32,
  heard: i32, noise: i32, valid: i32, mover: i32,
  lstart: i32, lcount: i32, sx: i32, sy: i32,
  bx0: i32, bx1: i32, by0: i32, by1: i32,
}
struct Line {
  x1: i32, y1: i32, dx: i32, dy: i32,
  x2: i32, y2: i32, flags: i32, special: i32,
  tag: i32, side0: i32, side1: i32, front: i32,
  back: i32, valid: i32, p0: i32, p1: i32,
}
struct Side { xoff: i32, yoff: i32, top: i32, bot: i32, mid: i32, sec: i32 }
struct Seg { x1: i32, y1: i32, x2: i32, y2: i32, angle: i32, offset: i32, line: i32, side: i32, front: i32, back: i32 }
struct Node { x: i32, y: i32, dx: i32, dy: i32, box: array<i32, 8>, kid: array<i32, 2> }
struct Ssec { sec: i32, num: i32, first: i32, valid: i32 }
struct State { sprite: i32, frame: i32, tics: i32, act: i32, next: i32, xoff: i32, yoff: i32, pad: i32 }
struct MapThing { x: i32, y: i32, ang: i32, typ: i32, opts: i32 }
struct Incpt { frac: i32, isline: i32, id: i32 }
struct Button { line: i32, where_: i32, tex: i32, time: i32, sec: i32 }
struct Sfxq { sfx: i32, org: i32, x: i32, y: i32, lx: i32, ly: i32, la: i32, lm: i32 }
struct Chan { sfx: i32, org: i32, vol: i32, sep: i32, pos: i32, data: i32, len: i32, rate: i32 }
struct Tex { w: i32, h: i32, mask: i32, cols: i32, comp: i32, compsize: i32, n0: i32, n1: i32, def: i32, need: i32, used: i32 }
struct Anim { flat_: i32, first: i32, count: i32, pad: i32 }
struct SprFrame { rot: i32, lump: array<i32, 8>, flip: i32, p0: i32, p1: i32 }
struct SprDef { first: i32, num: i32 }
struct Cheat { len: i32, prog: i32, params: i32, p0: i32, p1: i32, off: i32 }
struct WiAnim { ctr: i32, nexttic: i32 }
struct Game {
  pc: i32, sp: i32, rv: i32, error: i32,
  errarg: i32, inited: i32, rnd: i32, drnd: i32,
  a: array<i32, 8>,
  stk: array<i32, 512>,
  commercial: i32, ultimate: i32, episodes: i32, shareware: i32,
  action: i32, phase: i32, lastphase: i32, wipe: i32,
  gametic: i32, leveltime: i32, episode: i32, map: i32,
  skill: i32, netgame: i32, deathmatch: i32, respawnm: i32,
  fast: i32, nomon: i32, paused: i32, consolep: i32,
  displayp: i32, viewactive: i32, usergame: i32, demoplay: i32,
  demopos: i32, demoend: i32, singledemo: i32, demoseq: i32,
  advancedemo: i32, pagetic: i32, pagelump: i32, secretexit: i32,
  nextmap: i32, d_skill: i32, d_episode: i32, d_map: i32,
  skytex: i32, skyflat: i32, totkills: i32, totitems: i32,
  totsecret: i32, parttime: i32, timelimit: i32, leveltimer: i32,
  ticsleft: i32, ticsdone: i32, quit: i32, ticstart: i32,
  respawnparm: i32, fastparm: i32, nomonparm: i32, warpgo: i32,
  hashcount: i32, frames: i32, seq: i32, dumplen: i32, nextcmd: i32, menutic: i32, bossflip: i32, nbossspots: i32,
  tmthing: i32, tmflags: i32, tmx: i32, tmy: i32,
  tmtop: i32, tmbottom: i32, tmleft: i32, tmright: i32,
  tmfloorz: i32, tmceilingz: i32, tmdropoffz: i32, ceilline: i32,
  numspec: i32, floatok: i32, opentop: i32, openbot: i32,
  openrange: i32, lowfloor: i32, attackrange: i32, linetarget: i32,
  validcount: i32, onground: i32, bulletslope: i32, cs_crush: i32,
  cs_nofit: i32, itqhead: i32, itqtail: i32, bodyq: i32,
  numlines: i32, numsides: i32, numsectors: i32, numsegs: i32,
  numssec: i32, numnodes: i32, numverts: i32, numthings: i32,
  maplump: i32, thingsoff: i32, bmapoff: i32, bmapx: i32,
  bmapy: i32, bmapw: i32, bmaph: i32, rejoff: i32,
  rejlen: i32, totlines: i32, ndmstarts: i32, nscroll: i32,
  thhead: i32, thtail: i32, moalloc: i32, mvalloc: i32,
  curth: i32, sqn: i32, newspec: i32, nanims: i32,
  numlumps: i32, numtex: i32, numflats: i32, firstflat: i32,
  firstspr: i32, lastspr: i32, nsprframes: i32, compused: i32,
  texcolused: i32, heapused: i32, numswitch: i32, playpal: i32,
  colormap: i32, fontbase: i32, savebusy: i32, loadslot: i32,
  st_time: i32, st_rank: i32, st_face: i32, st_fire: i32,
  st_oldhealth: i32, st_first: i32, st_pal: i32, st_refresh: i32,
  st_owned: array<i32, 9>, st_keys: array<i32, 3>,
  st_oldnum: array<i32, 6>, st_oldface: i32, st_oldkey: array<i32, 3>, st_frags: i32, st_stopped: i32,
  hu_count: i32, hu_on: i32, hu_text: i32, hu_prot: i32,
  hu_force: i32, showmsg: i32, hu_title: i32, hu_chat: i32,
  chatq: array<i32, 128>, chatqh: i32, chatqt: i32, chatto: i32, chatlen: i32,
  chatline: array<i32, 84>,
  inchat: array<i32, 336>, inchatlen: array<i32, 4>, inchatto: array<i32, 4>, chatself: i32, shiftdown: i32, altdown: i32, hu_pad: i32,
  vsize: i32, detail: i32, setvsize: i32, setdetail: i32,
  needsize: i32, fuzzpos: i32, gamma: i32, showpal: i32,
  borderdraw: i32, oldvact: i32, oldmenu: i32, oldphase: i32,
  oldauto: i32, fullbar: i32, inhelp: i32, oldvheight: i32,
  wiping: i32, lastvphase: i32, musicwant: i32, musicloop: i32, oldhelp: i32,
  amactive: i32, am_x: i32, am_y: i32, am_w: i32,
  am_h: i32, am_scale: i32, am_iscale: i32, am_min: i32,
  am_max: i32, am_follow: i32, am_grid: i32, am_cheat: i32,
  am_big: i32, am_ox: i32, am_oy: i32, am_ow: i32,
  am_oh: i32, am_lastmap: i32, am_lastep: i32, am_panx: i32,
  am_pany: i32, am_zoom: i32, am_fx: i32, am_fy: i32,
  am_minx: i32, am_miny: i32, am_maxx: i32, am_maxy: i32,
  am_marknum: i32, am_stopped: i32, am_chp: i32, am_started: i32,
  am_markx: array<i32, 10>, am_marky: array<i32, 10>,
  menu: i32, menuitem: i32, menulast: array<i32, 12>, skullc: i32, skullw: i32,
  menumsg: i32, menuact: i32, evdone: i32, msgneedin: i32, saveedit: i32,
  saveslot: i32, savelen: i32, quickslot: i32, menuep: i32,
  savestr: array<i32, 144>, savehave: array<i32, 6>, saveold: array<i32, 24>,
  sfxvol: i32, musvol: i32, mousesens: i32, mousewait: i32,
  mousex: i32, mousey: i32, quitwait: i32, saved: i32,
  keys: array<i32, 256>, mbtn: i32, mdx: i32, mdy: i32, turnheld: i32,
  sendpause: i32, sendsave: i32, nextweap: i32, dcf: array<i32, 6>,
  inl: array<i32, 4>,
  dc: array<i32, 6>, c_fwd: i32, c_side: i32, c_turn: i32, c_btn: i32, evi: i32, newseq: i32, wantload: i32, wantmenu: i32, inscreen: i32, chtkey: i32,
  wi_state: i32, wi_cnt: i32, wi_bcnt: i32, wi_acc: i32,
  wi_sp: i32, wi_pause: i32, wi_ptr: i32, wi_epsd: i32,
  wi_last: i32, wi_next: i32, wi_didsecret: i32, wi_maxk: i32,
  wi_maxi: i32, wi_maxs: i32, wi_par: i32, wi_dofrags: i32,
  wi_k: array<i32, 4>, wi_i: array<i32, 4>, wi_s: array<i32, 4>, wi_f: array<i32, 4>,
  wi_pk: array<i32, 4>, wi_pi: array<i32, 4>, wi_ps: array<i32, 4>, wi_pt: array<i32, 4>,
  wi_fr: array<i32, 16>, wi_dm: array<i32, 16>, wi_tot: array<i32, 4>,
  wi_time: i32, wi_parc: i32, wi_mapcnt: i32, wi_pad: i32,
  wi_an: array<WiAnim, 10>,
  f_stage: i32, f_count: i32, f_text: i32, f_flat: i32,
  f_cast: i32, f_casttics: i32, f_caststate: i32, f_castframes: i32,
  f_castdeath: i32, f_castmelee: i32, f_castatk: i32, f_laststage: i32,
  bgname: array<i32, 24>,
  pl: array<Player, 4>,
  starts: array<MapThing, 4>,
  dmstarts: array<MapThing, 10>,
  bodyque: array<i32, 32>,
  itq: array<MapThing, 128>, itqtime: array<i32, 128>,
  activeceil: array<i32, 30>, activeplat: array<i32, 30>,
  buttons: array<Button, 16>,
  spechit: array<i32, 512>,
  incpt: array<Incpt, 2048>,
  bspots: array<i32, 128>,
  scroll: array<i32, 64>,
  chans: array<Chan, 16>,
  sq: array<Sfxq, 512>,
  cheats: array<Cheat, 18>,
  cheatseq: array<i32, 360>,
  states: array<State, 1024>,
  mspeed: array<i32, 144>,
  weapons: array<i32, 64>,
  txo: array<i32, 420>, txl: array<i32, 420>,
  anims: array<Anim, 32>,
  switches: array<i32, 128>,
  sprdefs: array<SprDef, 144>,
  sprframes: array<SprFrame, 2048>,
  fontl: array<i32, 64>,
  fontw: array<i32, 64>,
  textrans: array<i32, 8192>,
  flattrans: array<i32, 8192>,
  mo: array<Mobj, 16384>,
  mv: array<Mover, 8192>,
  thn: array<i32, 24576>, thp: array<i32, 24576>,
  sec: array<Sector, 8192>,
  ln: array<Line, 32768>,
  sd: array<Side, 65536>,
  seg: array<Seg, 65536>,
  nd: array<Node, 32768>,
  ss: array<Ssec, 32768>,
  vx: array<i32, 65536>, vy: array<i32, 65536>,
  seclines: array<i32, 65536>,
  nstk: array<i32, 65536>,
  blk: array<i32, 65536>,
  lhash: array<i32, 16384>, lnext: array<i32, 16384>,
  tex: array<Tex, 8192>,
  thash: array<i32, 4096>, tnext: array<i32, 8192>,
  pnlump: array<i32, 16384>,
  heap: array<i32, 131072>,
  texcol: array<i32, 1048576>,
  comp: array<u32, 2097152>,
}
struct Params { v: array<i32, 64>, ev: array<i32, 1024>, sav: array<i32, 36> }
const PV_FLAGS: i32 = 0;
const PV_TICS: i32 = 1;
const PV_NAME0: i32 = 2;
const PV_NAME1: i32 = 3;
const PV_DEMOOFF: i32 = 4;
const PV_DEMOLEN: i32 = 5;
const PV_SKILL: i32 = 6;
const PV_EPI: i32 = 7;
const PV_MAP: i32 = 8;
const PV_START: i32 = 9;
const PV_STEPS: i32 = 10;
const PV_DUMPTIC: i32 = 11;
const PV_OUTCAP: i32 = 12;
const PV_WADNAME: i32 = 13;
const PV_BLOCKS: i32 = 14;
const PV_DETAIL: i32 = 15;
const PV_NEV: i32 = 16;
const PV_SEQ: i32 = 17;
const PV_GAMEFLAGS: i32 = 18;
const PV_CLOCK: i32 = 19;
const PV_SAVEOFF: i32 = 20;
const PV_SAVELEN: i32 = 21;
const PV_SAVEHAVE: i32 = 22;
const PV_FRAMEBYTES: i32 = 23;
const PV_TIMER: i32 = 24;
const PV_TURBO: i32 = 25;
const PV_SFXVOL: i32 = 26;
const PV_AUDIO: i32 = 27;
const PV_SAVESEQ: i32 = 28;
const PV_FRAMECAP: i32 = 29;
const PV_TIMELIMIT: i32 = 30;
const PV_EVFIRST: i32 = 33;
const PV_SAVEACK: i32 = 32;
const PV_EXITAT: i32 = 34;
const SAVEAT: i32 = OHDR + 65536 + 2000000;
const PV_WADLEN: i32 = 31;
const FREC: i32 = 16576;
const OFR: i32 = 2162752;
const CUSTOM: i32 = 419; const QUESTION: i32 = 418;
const PW_INVUL: i32 = 0; const PW_STR: i32 = 1; const PW_INVIS: i32 = 2;
const PW_SUIT: i32 = 3; const PW_MAP: i32 = 4; const PW_VISOR: i32 = 5;
const A90: i32 = 0x40000000;
const A45: i32 = 0x20000000;
@group(0) @binding(0) var<storage, read_write> G: Game;
@group(0) @binding(1) var<storage, read> W: array<u32>;
@group(0) @binding(2) var<storage, read> T: array<i32>;
@group(0) @binding(3) var<storage, read> P: Params;
@group(0) @binding(4) var<storage, read_write> O: array<u32>;
@group(0) @binding(5) var<storage, read_write> R: Rend;
const MAXVS: i32 = 128; const MAXCMD: i32 = 8192; const MAXWC: i32 = 65536;
struct Dseg {
  x1: i32, x2: i32, s1: i32, s2: i32,
  step: i32, sil: i32, bsil: i32, tsil: i32,
  seg: i32, clip: i32, midtex: i32, center: i32,
  dist: i32, offs: i32, q: i32, fixed: i32,
}
struct Vis {
  x1: i32, x2: i32, scale: i32, xstep: i32,
  start: i32, tmid: i32, lump: i32, table: i32,
  trans: i32, gx: i32, gy: i32, gz: i32,
  gzt: i32, vstep: i32, p0: i32, p1: i32,
}
struct Plane { h: i32, pic: i32, light: i32, x1: i32, x2: i32 }
struct Wcol { rows: i32, tex: u32, vstep: i32, tmid: i32, table: i32, next: i32 }
struct Cmd { op: i32, a: i32, x: i32, y: i32, b: i32, c: i32, d: i32, e: i32 }
struct Rend {
  on: i32, nds: i32, nvis: i32, npl: i32,
  ncmd: i32, nwc: i32, view: i32, melt: i32,
  vw: i32, vh: i32, vx0: i32, vy0: i32,
  det: i32, sw: i32, cx: i32, cy: i32,
  eyex: i32, eyey: i32, eyez: i32, eyea: i32,
  extra: i32, fixedt: i32, npsp: i32, nfuzz: i32,
  areas: i32, nclip: i32, nremem: i32, key: i32,
  skytex: i32, stamp: i32, drawn: i32, seq: i32,
  order: array<i32, 136>,
  ds: array<Dseg, 256>,
  vis: array<Vis, 136>,
  pl: array<Plane, 129>,
  cmds: array<Cmd, 8192>,
  wchead: array<i32, 320>, wctail: array<i32, 320>,
  wc: array<Wcol, 65536>,
  clips: array<i32, 81920>,
  plrow: array<i32, 41280>,
  xtoa: array<i32, 321>, atox: array<i32, 4096>,
  secdone: array<i32, 8192>,
  walk: array<i32, 1024>,
  fuzz: array<i32, 43520>,
  pid: array<i32, 64000>,
  fb: array<u32, 64000>,
  wold: array<u32, 64000>,
  wnew: array<u32, 64000>,
  wy: array<i32, 160>,
  wmoved: i32, fzpass: i32, mixn: i32, mixseq: i32, barl: i32, barr: i32, barface: i32, bflat: i32, brdr: array<i32, 8>,
  pal: array<u32, 256>,
  rgba: array<u32, 64000>,
}
fn wb(a: i32) -> i32 { return i32((W[a >> 2u] >> (u32(a & 3) * 8u)) & 255u); }
fn ws(a: i32) -> i32 { let v = wb(a) | (wb(a + 1) << 8u); return (v << 16u) >> 16u; }
fn wu(a: i32) -> i32 { return wb(a) | (wb(a + 1) << 8u); }
fn wi(a: i32) -> i32 {
  let s = u32(a & 3) * 8u; let i = a >> 2u;
  if (s == 0u) { return i32(W[i]); }
  return i32((W[i] >> s) | (W[i + 1] << (32u - s)));
}
fn ldir(l: i32) -> i32 { return i32(W[2]) + l * 16; }
fn lpos(l: i32) -> i32 { return wi(ldir(l)); }
fn llen(l: i32) -> i32 { return wi(ldir(l) + 4); }
fn up4(v: u32) -> u32 {
  var r = v;
  for (var s = 0u; s < 32u; s += 8u) { let c = (v >> s) & 255u; if (c >= 97u && c <= 122u) { r -= 32u << s; } }
  return r;
}
fn cut8(a: u32, b: u32) -> vec2<u32> {
  var x = a; var y = b;
  for (var s = 0u; s < 32u; s += 8u) { if (((x >> s) & 255u) == 0u) { x = x & ((1u << s) - 1u); y = 0u; break; } }
  for (var s = 0u; s < 32u; s += 8u) { if (((y >> s) & 255u) == 0u) { y = y & ((1u << s) - 1u); break; } }
  return vec2<u32>(x, y);
}
fn nhash(n: vec2<u32>) -> i32 { let h = (n.x * 0x9E3779B1u) ^ (n.y * 0x85EBCA77u); return i32((h ^ (h >> 15u)) & 16383u); }
fn lname(l: i32) -> vec2<u32> {
  let d = ldir(l); return cut8(up4(u32(wi(d + 8))), up4(u32(wi(d + 12))));
}
fn findlump(n: vec2<u32>) -> i32 {
  var l = G.lhash[nhash(n)];
  while (l > 0) { let nm = lname(l - 1); if (nm.x == n.x && nm.y == n.y) { return l - 1; } l = G.lnext[l - 1]; }
  return -1;
}
fn fail(c: i32, arg: i32) { if (G.error == 0) { G.error = c; G.errarg = arg; } }
fn fmul(a: i32, b: i32) -> i32 {
  let al = u32(a) & 0xffffu; let ah = a >> 16u; let bl = u32(b) & 0xffffu; let bh = b >> 16u;
  return ((ah * bh) << 16u) + ah * i32(bl) + bh * i32(al) + i32((al * bl) >> 16u);
}
fn divlu(u1: u32, u0: u32, v0: u32) -> u32 {
  let s = countLeadingZeros(v0); let v = v0 << s; let vn1 = v >> 16u; let vn0 = v & 0xffffu;
  var un32 = u1 << s; if (s > 0u) { un32 |= u0 >> (32u - s); }
  let un10 = u0 << s; let un1 = un10 >> 16u; let un0 = un10 & 0xffffu;
  var q1 = un32 / vn1; var rh = un32 - q1 * vn1;
  if (q1 >= 65536u || q1 * vn0 > rh * 65536u + un1) { q1 -= 1u; rh += vn1;
    if (rh < 65536u && (q1 >= 65536u || q1 * vn0 > rh * 65536u + un1)) { q1 -= 1u; } }
  let un21 = un32 * 65536u + un1 - q1 * v;
  var q0 = un21 / vn1; rh = un21 - q0 * vn1;
  if (q0 >= 65536u || q0 * vn0 > rh * 65536u + un0) { q0 -= 1u; rh += vn1;
    if (rh < 65536u && (q0 >= 65536u || q0 * vn0 > rh * 65536u + un0)) { q0 -= 1u; } }
  return q1 * 65536u + q0;
}
fn fdiv(a: i32, b: i32) -> i32 {
  let aa = abs(a); let ab = abs(b);
  if ((aa >> 14u) >= ab) { return select(0x7fffffff, i32(0x80000000u), (a ^ b) < 0); }
  let ua = u32(aa); let ub = u32(ab);
  let q = i32(divlu((ua >> 16u) % ub, ua << 16u, ub));
  return select(q, -q, (a ^ b) < 0);
}
fn fsin(a: i32) -> i32 { return T[T_SINE + i32(u32(a) >> 19u)]; }
fn fcos(a: i32) -> i32 { return T[T_SINE + 2048 + i32(u32(a) >> 19u)]; }
fn sdiv(a: i32, b: i32) -> i32 { let l = u32(a); let s = u32(b); if (s < 512u) { return 2048; } return i32(min((l << 3u) / (s >> 8u), 2048u)); }
fn ptoa(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
  let dx = x2 - x1; let dy = y2 - y1;
  if (dx == 0 && dy == 0) { return 0; }
  let ax = select(dx, -dx, dx < 0); let ay = select(dy, -dy, dy < 0);
  let xl = ax > ay;
  let p = T[T_ATAN + sdiv(select(ax, ay, xl), select(ay, ax, xl))];
  if (dx >= 0) {
    if (dy >= 0) { if (xl) { return p; } return A90 - 1 - p; }
    if (xl) { return -p; }
    return bitcast<i32>(0xC0000000u) + p;
  }
  if (dy >= 0) { if (xl) { return 0x7fffffff - p; } return A90 + p; }
  if (xl) { return bitcast<i32>(0x80000000u) + p; }
  return bitcast<i32>(0xBFFFFFFFu) - p;
}
fn adist(dx: i32, dy: i32) -> i32 { let a = abs(dx); let b = abs(dy); if (a < b) { return a + b - (a >> 1u); } return a + b - (b >> 1u); }
fn nodeside(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> i32 {
  if (ndx == 0) { if (x <= nx) { return i32(ndy > 0); } return i32(ndy < 0); }
  if (ndy == 0) { if (y <= ny) { return i32(ndx < 0); } return i32(ndx > 0); }
  let dx = x - nx; let dy = y - ny;
  if ((ndy ^ ndx ^ dx ^ dy) < 0) { return i32((ndy ^ dx) < 0); }
  return i32(fmul(dy, ndx >> 16u) >= fmul(ndy >> 16u, dx));
}
fn ptss(x: i32, y: i32) -> i32 {
  if (G.numnodes == 0) { return 0; }
  var n = G.numnodes - 1;
  while ((n & 0x8000) == 0) {
    let s = nodeside(x, y, G.nd[n].x, G.nd[n].y, G.nd[n].dx, G.nd[n].dy);
    n = G.nd[n].kid[s];
  }
  return n & 0x7fff;
}
fn ptsec(x: i32, y: i32) -> i32 { return G.ss[ptss(x, y)].sec; }
fn tch(i: i32) -> i32 { return (T[T_CHARS + (i >> 2u)] >> (u32(i & 3) * 8u)) & 255; }
fn texfind(n: vec2<u32>) -> i32 {
  if ((n.x & 255u) == 45u) { return 0; }
  var t = G.thash[nhash(n) & 4095];
  while (t > 0) { if (u32(G.tex[t - 1].n0) == n.x && u32(G.tex[t - 1].n1) == n.y) { return t - 1; } t = G.tnext[t - 1]; }
  return -1;
}
fn name8(a: i32) -> vec2<u32> { return cut8(up4(u32(wi(a))), up4(u32(wi(a + 4)))); }
fn drnd() -> i32 { G.drnd = (G.drnd + 1) & 255; return T[T_RND + G.drnd]; }
var<private> ln: i32; var<private> dp: i32; var<private> de: i32;
fn white(c: i32) -> bool { return c == 32 || (c >= 9 && c <= 13); }
fn rawch() -> i32 {
  loop {
    if (dp >= de) { return -1; }
    let c = wb(dp); dp += 1;
    if (c == 0 || (c == 13 && dp < de && wb(dp) == 10)) { continue; }
    return c;
  }
  return -1;
}
fn readline(text: bool) -> bool {
  ln = 0; if (dp >= de) { return false; }
  var skip = true;
  loop {
    var c = rawch(); if (c < 0 || c == 10) { break; }
    if (skip && white(c)) { continue; }
    skip = false;
    if (c == 92 && text) { c = rawch(); if (c < 0) { break; } if (c == 10) { skip = true; continue; } if (c == 110) { c = 10; } }
    if (ln < 5999) { G.nstk[ln] = c; ln += 1; }
  }
  return true;
}
fn low(c: i32) -> i32 { return select(c, c + 32, c >= 65 && c <= 90); }
fn eqs(a: i32, n: i32, s: vec2<i32>, nocase: bool) -> bool {
  if (n != s.y) { return false; }
  for (var i = 0; i < n; i++) { var x = G.nstk[a + i]; var y = tch(s.x + i); if (nocase) { x = low(x); y = low(y); } if (x != y) { return false; } }
  return true;
}
fn num(a: i32, e: i32) -> i32 {
  var i = a; var neg = false; if (i < e && (G.nstk[i] == 45 || G.nstk[i] == 43)) { neg = G.nstk[i] == 45; i += 1; }
  var v = 0; while (i < e && G.nstk[i] >= 48 && G.nstk[i] <= 57) { v = v * 10 + G.nstk[i] - 48; i += 1; }
  return select(v, -v, neg);
}
fn setcheat(i: i32, s: vec2<i32>, par: i32) {
  G.cheats[i] = Cheat(s.y, 0, par, 0, 0, s.y);
  for (var k = 0; k < s.y; k++) { G.cheatseq[i * 20 + k] = tch(s.x + k); }
}
fn cheatname(e: i32) -> i32 {
  let n = array<vec2<i32>, 17>(vec2<i32>(16333, 8), vec2<i32>(16341, 4), vec2<i32>(16345, 11), vec2<i32>(16356, 12), vec2<i32>(16368, 13), vec2<i32>(16381, 13), vec2<i32>(16394, 7), vec2<i32>(16401, 12), vec2<i32>(16413, 14),
    vec2<i32>(16427, 8), vec2<i32>(16435, 16), vec2<i32>(16451, 11), vec2<i32>(16462, 8), vec2<i32>(16470, 15), vec2<i32>(16485, 10), vec2<i32>(16495, 9), vec2<i32>(16504, 13));
  for (var i = 0; i < 17; i++) { if (eqs(0, e, n[i], true)) { if (i == 16) { return select(-1, 4, G.commercial != 0); } if (i == 4 && G.commercial != 0) { return -1; } return i; } }
  return -1;
}
fn strtext(e: i32, v: i32, ve: i32) {
  if (e == 10 && eqs(0, e, vec2<i32>(16517, 10), false)) { setbg(10, v, ve); return; }
  if (e == 8 && G.nstk[0] == 66 && G.nstk[1] == 71 && G.nstk[2] == 70) {
    let n = array<vec2<i32>, 10>(vec2<i32>(16527, 8), vec2<i32>(16535, 8), vec2<i32>(16543, 8), vec2<i32>(16551, 8), vec2<i32>(16559, 8), vec2<i32>(16567, 8), vec2<i32>(16575, 8), vec2<i32>(16583, 8), vec2<i32>(16591, 8), vec2<i32>(16599, 8));
    for (var i = 0; i < 10; i++) { if (eqs(0, e, n[i], false)) { setbg(i, v, ve); } }
    return;
  }
  for (var t = 0; t < NTX; t++) {
    let q = T_TXT + t * 4; if (T[q + 3] != e || e == 0) { continue; }
    if (!eqs(0, e, vec2<i32>(T[q + 2], e), false)) { continue; }
    if (t == TX_empty_slot || t == TX_startup_CD_ROM) { return; }
    if (t == TX_ask_quicksave || t == TX_ask_quickload) {
      var k = 0; for (var i = v; i < ve; i++) { if (G.nstk[i] == 37) { i += 1; if (i >= ve) { return; } if (G.nstk[i] == 37) { continue; } if (G.nstk[i] != 115 || k > 0) { return; } k += 1; } }
    }
    let h = G.heapused; for (var i = v; i < ve; i++) { G.heap[h + i - v] = G.nstk[i]; } G.heapused = h + ve - v;
    let o = T[q]; let l = T[q + 1];
    for (var u = 0; u < NTX; u++) {
      let w = T_TXT + u * 4; if (T[w + 1] != l) { continue; }
      var same = true; for (var i = 0; i < l; i++) { if (tch(T[w] + i) != tch(o + i)) { same = false; break; } }
      if (same && u != TX_empty_slot && u != TX_startup_CD_ROM) { G.txo[u] = h; G.txl[u] = ve - v; }
    }
    return;
  }
}
fn setbg(i: i32, v: i32, ve: i32) {
  var a = 0u; var b = 0u;
  for (var k = 0; k < 8 && v + k < ve; k++) { if (k < 4) { a |= u32(G.nstk[v + k]) << (u32(k) * 8u); } else { b |= u32(G.nstk[v + k]) << (u32(k - 4) * 8u); } }
  let n = cut8(up4(a), up4(b)); G.bgname[i * 2] = i32(n.x); G.bgname[i * 2 + 1] = i32(n.y);
}
fn patchtext() {
  let l = findlump(vec2<u32>(1095255364u, 1145391939u)); if (l < 0) { return; }
  dp = lpos(l); de = dp + llen(l); var blk = 0; var allow = false; var st = -1;
  if (!readline(false)) { return; }
  if (!eqs(0, ln, vec2<i32>(16607, 28), false) && !eqs(0, ln, vec2<i32>(16635, 28), false)) { return; }
  loop {
    if (!readline(blk == 2)) { break; }
    if (ln == 0) { blk = 0; continue; }
    if (G.nstk[0] == 35) { for (var i = 0; i + 24 <= ln; i++) { if (eqs(i, 24, vec2<i32>(16663, 24), false)) { allow = true; } } continue; }
    if (blk == 0) {
      var e = 0; while (e < ln && !white(G.nstk[e])) { e += 1; }
      let kw = array<vec2<i32>, 10>(vec2<i32>(16687, 5), vec2<i32>(16692, 9), vec2<i32>(16701, 5), vec2<i32>(16706, 5), vec2<i32>(16711, 6), vec2<i32>(16341, 4), vec2<i32>(16717, 4), vec2<i32>(16721, 5), vec2<i32>(16726, 4), vec2<i32>(16730, 7)); var w = -1;
      for (var i = 0; i < 10; i++) { if (eqs(0, e, kw[i], true)) { w = i; } }
      if (w == 0) {
        blk = 1; st = -1; var i = e; while (i < ln && white(G.nstk[i])) { i += 1; }
        if (G.nstk[0] == 70 && G.nstk[1] == 114 && G.nstk[2] == 97 && G.nstk[3] == 109 && G.nstk[4] == 101 && i < ln) { st = num(i, ln); if (st < 0 || st >= NSTATES) { st = -1; } }
      } else if (w == 1) { if (allow) { blk = 2; } } else if (w == 2) { blk = 3; } else if (w > 2) { blk = 4; }
      continue;
    }
    var q = 0; while (q < ln && G.nstk[q] != 61) { q += 1; } if (q == ln || blk == 4) { continue; }
    var e = q; while (e > 0 && white(G.nstk[e - 1])) { e -= 1; }
    var v = q + 1; while (v < ln && white(G.nstk[v])) { v += 1; } var ve = ln; while (ve > v && white(G.nstk[ve - 1])) { ve -= 1; }
    if (blk == 1 && st >= 0) {
      let x = num(v, ve); var f = -1;
      let fw = array<vec2<i32>, 7>(vec2<i32>(16737, 13), vec2<i32>(16750, 16), vec2<i32>(16766, 8), vec2<i32>(16774, 10), vec2<i32>(16784, 9), vec2<i32>(16793, 9), vec2<i32>(16802, 11));
      for (var i = 0; i < 7; i++) { if (eqs(0, e, fw[i], true)) { f = i; } }
      if (st == 966) {
        switch (f) { case 2: { G.weapons[0] = x; } case 6: { G.weapons[1] = x; } case 3: { G.weapons[2] = x; } case 4: { G.weapons[3] = x; } case 5: { G.weapons[4] = x; } default: { return; } }
        continue;
      }
      switch (f) { case 0: { G.states[st].sprite = x; } case 1: { G.states[st].frame = x; } case 2: { G.states[st].tics = x; } case 3: { G.states[st].next = x; } case 4: { G.states[st].xoff = x; } case 5: { G.states[st].yoff = x; } default: {} }
    } else if (blk == 2) { strtext(e, v, ve); }
    else if (blk == 3 && (P.v[PV_GAMEFLAGS] & 64) == 0) {
      let c = cheatname(e); if (c < 0) { continue; }
      let ol = G.cheats[c].off; var n = 0;
      while (v + n < ve && n < ol && G.nstk[v + n] != 255) { G.cheatseq[c * 20 + n] = G.nstk[v + n]; n += 1; }
      G.cheats[c].len = n; if (G.cheats[c].params > 0 && n < ol) { G.cheats[c].len = -1; }
    }
  }
}
@compute @workgroup_size(1)
fn main() {
  let stage = G.inited;
  if (stage == 0) {
    let n = i32(W[1]); G.numlumps = n; if (n > 16384) { fail(1, n); return; }
    for (var i = 0; i < 16384; i++) { G.lhash[i] = 0; }
    for (var l = 0; l < n; l++) { let h = nhash(lname(l)); G.lnext[l] = G.lhash[h]; G.lhash[h] = l + 1; }
    var game = P.v[PV_WADNAME];
    if (game == 0) { for (var l = 0; l < n; l++) { let m = lname(l); let a = vec2<u32>(810565965u, 49u); let b = vec2<u32>(827142469u, 0u); if (m.x == a.x && m.y == a.y) { game = 2; break; } if (m.x == b.x && m.y == b.y) { game = 1; break; } } }
    if (game == 0) { fail(2, 0); return; }
    if (game == 2) { G.commercial = 1; G.episodes = 1; }
    else if (findlump(vec2<u32>(827143237u, 0u)) > 0) { G.ultimate = 1; G.episodes = 4; }
    else if (findlump(vec2<u32>(827142981u, 0u)) > 0) { G.episodes = 3; } else { G.shareware = 1; G.episodes = 1; }
    G.playpal = lpos(findlump(vec2<u32>(1497451600u, 4997456u))); G.colormap = lpos(findlump(vec2<u32>(1330401091u, 1346456914u)));
    for (var i = 0; i < NSTATES; i++) { let q = T_STATES + i * 8; G.states[i] = State(T[q], T[q + 1], T[q + 2], T[q + 3], T[q + 4], T[q + 5], T[q + 6], 0); }
    for (var i = 0; i < 54; i++) { G.weapons[i] = T[T_WEAP + i]; }
    for (var i = 0; i < NTYPES; i++) { G.mspeed[i] = T[T_INFO + i * ISZ + I_speed]; }
    var h = 0;
    for (var i = 0; i < NTX; i++) { let o = T[T_TXT + i * 4]; let l = T[T_TXT + i * 4 + 1]; G.txo[i] = h; G.txl[i] = l; for (var k = 0; k < l; k++) { G.heap[h + k] = tch(o + k); } h += l; }
    G.heapused = h;
    G.dcf[0] = 100; G.dcf[1] = 50;
    let noclip = select(vec2<i32>(16813, 10), vec2<i32>(16823, 6), G.commercial != 0);
    setcheat(0, vec2<i32>(16829, 5), 0); setcheat(1, vec2<i32>(16834, 4), 0); setcheat(2, vec2<i32>(16838, 5), 0); setcheat(3, vec2<i32>(16843, 5), 2); setcheat(4, noclip, 0);
    setcheat(5, vec2<i32>(16848, 9), 0); setcheat(6, vec2<i32>(16857, 9), 0); setcheat(7, vec2<i32>(16866, 9), 0); setcheat(8, vec2<i32>(16875, 9), 0); setcheat(9, vec2<i32>(16884, 9), 0); setcheat(10, vec2<i32>(16893, 9), 0);
    setcheat(11, vec2<i32>(16902, 8), 0); setcheat(12, vec2<i32>(16910, 10), 0); setcheat(13, vec2<i32>(16920, 7), 0); setcheat(14, vec2<i32>(16927, 6), 2); setcheat(15, vec2<i32>(16933, 4), 0);
    defaultbg();
    if ((P.v[PV_FLAGS] & 8) == 0 && findlump(vec2<u32>(1162170950u, 1297043268u)) >= 0) { patchtext(); }
  } else if (stage == 1) {
    let pn = lpos(findlump(vec2<u32>(1296125520u, 21317u))); let np = wi(pn); if (np > 16384) { fail(3, np); return; }
    for (var i = 0; i < np; i++) { G.pnlump[i] = findlump(name8(pn + 4 + i * 8)); }
    var t = 0; var cols = 0;
    for (var k = 0; k < 2; k++) {
      let l = findlump(select(vec2<u32>(1415071060u, 843403861u), vec2<u32>(1415071060u, 826626645u), k == 0)); if (l < 0) { if (k == 0) { fail(4, 0); } continue; }
      let b = lpos(l); let n = wi(b);
      for (var i = 0; i < n; i++) {
        let d = b + wi(b + 4 + i * 4); let nm = name8(d); let w = ws(d + 12);
        var m = 1; while (m * 2 <= w) { m *= 2; }
        if (t >= 8192) { fail(5, t); return; }
        G.tex[t] = Tex(w, ws(d + 14), m - 1, cols, 0, 0, i32(nm.x), i32(nm.y), d, 0, 0); cols += w; t += 1;
      }
    }
    if (cols > 1048576) { fail(6, cols); }
    G.numtex = t; G.texcolused = cols;
    for (var i = t - 1; i >= 0; i--) { let h = nhash(vec2<u32>(u32(G.tex[i].n0), u32(G.tex[i].n1))) & 4095; G.tnext[i] = G.thash[h]; G.thash[h] = i + 1; G.textrans[i] = i; }
    G.firstflat = findlump(vec2<u32>(1414750022u, 5526081u)) + 1; G.numflats = findlump(vec2<u32>(1313169222u, 68u)) - G.firstflat; for (var i = 0; i < min(G.numflats, 8192); i++) { G.flattrans[i] = i; }
    G.skyflat = findlump(vec2<u32>(1263755078u, 12633u)) - G.firstflat;
    for (var i = 0; i < NANIM; i++) {
      let q = T_ANIM + i * 6; let a = vec2<u32>(u32(T[q + 1]), u32(T[q + 2])); let b = vec2<u32>(u32(T[q + 3]), u32(T[q + 4])); var f = 0; var e = 0;
      if (T[q] != 0) { let x = findlump(a); if (x < 0) { continue; } f = x - G.firstflat; e = findlump(b) - G.firstflat; } else { f = texfind(a); if (f < 0) { continue; } e = texfind(b); }
      if (e <= f) { fail(7, i); } G.anims[G.nanims] = Anim(T[q], f, e - f + 1, 0); G.nanims += 1;
    }
    let lim = select(select(2, 1, G.shareware != 0), 3, G.commercial != 0);
    for (var i = 0; i < NSW; i++) {
      let q = T_SWITCH + i * 5; if (T[q] > lim) { continue; }
      let a = texfind(vec2<u32>(u32(T[q + 1]), u32(T[q + 2]))); let b = texfind(vec2<u32>(u32(T[q + 3]), u32(T[q + 4]))); if (a < 0 || b < 0) { fail(8, i); }
      G.switches[G.numswitch * 2] = a; G.switches[G.numswitch * 2 + 1] = b; G.numswitch += 1;
    }
  } else if (stage == 2) {
    let s0 = findlump(vec2<u32>(1414750035u, 5526081u)) + 1; let s1 = findlump(vec2<u32>(1313169235u, 68u)); G.firstspr = s0; G.lastspr = s1;
    for (var pass_ = 0; pass_ < 2; pass_++) {
      for (var l = s0; l < s1; l++) {
        let nm = lname(l); var sp = -1; for (var i = 0; i < NSPR; i++) { if (u32(T[T_SPR + i]) == nm.x) { sp = i; break; } } if (sp < 0) { continue; }
        for (var k = 0u; k < 2u; k++) {
          let f = i32((nm.y >> (k * 16u)) & 255u); if (k == 1u && f == 0) { break; } let fr = f - 65; let r = i32((nm.y >> (k * 16u + 8u)) & 255u) - 48;
          if (fr < 0 || fr > 28 || r < 0 || r > 8) { fail(9, l); return; }
          if (pass_ == 0) { G.sprdefs[sp].num = max(G.sprdefs[sp].num, fr + 1); continue; }
          let x = G.sprdefs[sp].first + fr; if (x >= 2048) { fail(10, x); return; }
          if (r == 0) { if (G.sprframes[x].rot != 0) { fail(11, l); } G.sprframes[x].rot = 1; for (var i = 0; i < 8; i++) { G.sprframes[x].lump[i] = l; } if (k == 1u) { G.sprframes[x].flip = 255; } }
          else { if (G.sprframes[x].rot == 1) { fail(11, l); } G.sprframes[x].rot = 2; if (G.sprframes[x].lump[r - 1] != 0) { fail(12, l); } G.sprframes[x].lump[r - 1] = l; if (k == 1u) { G.sprframes[x].flip |= 1 << u32(r - 1); } }
        }
      }
      if (pass_ == 0) { var f = 0; for (var i = 0; i < NSPR; i++) { G.sprdefs[i].first = f; f += G.sprdefs[i].num; } G.nsprframes = f; }
    }
    for (var i = 0; i < G.nsprframes; i++) { if (G.sprframes[i].rot == 0) { fail(13, i); } for (var k = 0; k < 8; k++) { if (G.sprframes[i].lump[k] == 0) { fail(13, i); } } }
    let b = cut8(0x46435453u, 0x304E4Eu);
    for (var i = 0; i < 63; i++) { let c = u32(i + 33); let l = findlump(vec2<u32>(b.x, 0x4Eu | ((48u + c / 100u) << 8u) | ((48u + (c / 10u) % 10u) << 16u) | ((48u + c % 10u) << 24u))); G.fontl[i] = l; if (l >= 0) { G.fontw[i] = ws(lpos(l)); } }
    G.pc = 1;
  }
  G.inited = stage + 1;
}
fn defaultbg() {
  let n = array<vec2<u32>, 11>(vec2<u32>(1330596934u, 945763410u), vec2<u32>(1380730451u, 3235638u), vec2<u32>(1380730445u, 3432248u), vec2<u32>(1380730445u, 3366712u), vec2<u32>(1296649299u, 3551557u), vec2<u32>(1129271890u, 3420491u), vec2<u32>(1129271890u, 3616843u), vec2<u32>(1129271890u, 3617099u), vec2<u32>(1129271890u, 3354955u), vec2<u32>(1129271890u, 3748171u), vec2<u32>(1397968706u, 1262698818u));
  for (var i = 0; i < 11; i++) { G.bgname[i * 2] = i32(n[i].x); G.bgname[i * 2 + 1] = i32(n[i].y); }
}
