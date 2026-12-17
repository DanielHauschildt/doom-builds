const SFX_pistol: i32 = 1;
const TX_cast_zombieman: i32 = 279;
const T_ATAN: i32 = 14336;
const T_CHARS: i32 = 31097;
const T_GAMMA: i32 = 16641;
const T_RND: i32 = 16385;
const T_SINE: i32 = 4096;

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
var<private> pc: i32; var<private> sp: i32; var<private> rv: i32;
var<private> stk: array<i32, 512>;
var<private> a0: i32; var<private> a1: i32; var<private> a2: i32; var<private> a3: i32; var<private> a4: i32; var<private> a5: i32;
var<private> rndx: i32;
fn push(v: i32) { stk[sp] = v; sp += 1; }
fn pop() -> i32 { sp -= 1; return stk[sp]; }
fn top(k: i32) -> i32 { return stk[sp - 1 - k]; }
fn call(f: i32, r: i32) { push(r); pc = f; }
fn ret(v: i32) { rv = v; pc = pop(); }
fn rnd() -> i32 { rndx = (rndx + 1) & 255; return T[T_RND + rndx]; }
fn rsub() -> i32 { let a = rnd(); return a - rnd(); }
fn restore() {
  pc = G.pc; sp = G.sp; rv = G.rv; rndx = G.rnd;
  a0 = G.a[0]; a1 = G.a[1]; a2 = G.a[2]; a3 = G.a[3]; a4 = G.a[4]; a5 = G.a[5];
  for (var i = 0; i < sp; i++) { stk[i] = G.stk[i]; }
}
fn save() {
  G.pc = pc; G.sp = sp; G.rv = rv; G.rnd = rndx;
  G.a[0] = a0; G.a[1] = a1; G.a[2] = a2; G.a[3] = a3; G.a[4] = a4; G.a[5] = a5;
  for (var i = 0; i < sp; i++) { G.stk[i] = stk[i]; }
}
var<private> sqo: array<i32, 8>; var<private> sqs: array<i32, 8>; var<private> sqn: i32;
fn snd(org: i32, sfx: i32) { if (sqn < 8) { sqo[sqn] = org; sqs[sqn] = sfx; sqn += 1; } }
fn sndflush() { let n = sqn; sqn = 0; if ((P.v[PV_FLAGS] & 2) == 0) { for (var i = 0; i < n; i++) { sndq(sqo[i], sqs[i]); } } }
fn sndq(org: i32, sfx: i32) {
  if (sfx == 0) { return; }
  let n = G.sqn; if (n >= SQMAX) { return; }
  G.sqn = n + 1;
  var q = Sfxq(sfx, org, 0, 0, 0, 0, 0, 0);
  if (org > 0 && org < 0x100000) { q.x = G.mo[org].x; q.y = G.mo[org].y; }
  else if (org >= 0x200000) { let b = org - 0x200000; if (b < 15) { q.x = G.buttons[b + 1].time; } }
  else if (org >= 0x100000) { q.x = G.sec[org - 0x100000].sx; q.y = G.sec[org - 0x100000].sy; }
  let m = G.pl[G.consolep].mo; q.lm = m;
  q.lx = G.mo[m].x; q.ly = G.mo[m].y; q.la = G.mo[m].angle;
  G.sq[n] = q;
}
fn setmsg(p: i32, t: i32) { G.pl[p].msg = t; }
fn cmd(op: i32, a: i32, b: i32, x: i32, y: i32, c: i32, d: i32, e: i32) { let n = R.ncmd; if (n < MAXCMD) { R.cmds[n] = Cmd(op, a, x, y, b, c, d, e); R.ncmd = n + 1; } }
fn pic(n: vec2<u32>, x: i32, y: i32) { cmd(1, i32(n.x), i32(n.y), x, y, 0, 0, 0); }
fn pica(n: vec2<u32>, x: i32, y: i32, al: i32) { cmd(1, i32(n.x), i32(n.y), x, y, 0, 0, al); }
fn dg(n: vec2<u32>, p: i32, d: i32) -> vec2<u32> { let v = u32(48 + d) << (u32(p & 3) * 8u); if (p < 4) { return vec2<u32>(n.x | v, n.y); } return vec2<u32>(n.x, n.y | v); }
fn plump(n: vec2<u32>) -> i32 { let l = findlump(n); if (l < 0) { return 0; } return lpos(l); }
fn text(t: i32, o: i32, n: i32, x0: i32, y0: i32, lh: i32) {
  var x = x0; var y = y0; if (t < 0) { return; }
  for (var i = 0; i < n; i++) {
    var c = G.heap[o + i]; if (c == 10 && lh > 0) { x = x0; y += lh; continue; } if (c >= 97 && c <= 122) { c -= 32; }
    if (c < 33 || c > 95) { x += 4; if (x >= 320 && lh == 0) { return; } continue; }
    let w = G.fontw[c - 33]; if (x + w > 320) { return; } cmd(1, lpos(G.fontl[c - 33]), 0, x, y, 0, 4, 0); x += w;
  }
}
fn tid(t: i32, x: i32, y: i32, lh: i32, most: i32) { if (t >= 0) { text(t, G.txo[t], min(G.txl[t], most), x, y, lh); } }
fn width(o: i32, n: i32) -> i32 { var w = 0; for (var i = 0; i < n; i++) { var c = G.heap[o + i]; if (c >= 97 && c <= 122) { c -= 32; } if (c < 33 || c > 95) { w += 4; } else { w += G.fontw[c - 33]; } } return w; }
fn fonth() -> i32 { return ws(lpos(G.fontl[0]) + 2); }
fn number(kind: i32, v0: i32, x: i32, y: i32, most: i32, least: i32, w: i32) {
  if (v0 == 1994) { return; } var v = abs(v0); var k = 0; var xx = x;
  loop {
    if (k >= most || (v == 0 && k >= least)) { break; } xx -= w; let d = v % 10; v /= 10; k += 1;
    var n = dg(vec2<u32>(1314149459u, 19797u), 6, d); if (kind == 1) { n = dg(vec2<u32>(1398363219u, 5068110u), 7, d); } else if (kind == 2) { n = dg(vec2<u32>(1431193943u, 77u), 5, d); } pic(n, xx, y);
  }
  if (v0 < 0) { if (kind == 2) { cmd(1, i32(vec2<u32>(1229801815u, 5461326u).x), i32(vec2<u32>(1229801815u, 5461326u).y), xx - 8, y, 0, 2, 0); } else { cmd(1, i32(vec2<u32>(1297372243u, 1398099529u).x), i32(vec2<u32>(1297372243u, 1398099529u).y), xx - 8, y, 0, 2, 0); } }
}
fn stnum(kind: i32, v: i32, x: i32, y: i32, n: i32, w: i32, h: i32) {
  cmd(2, 0, w * n, x - w * n, y, h, 0, 0); number(kind, max(v, select(-99, -9, n == 2)), x, y, n, 1, w);
}
fn field(n: vec2<u32>, x: i32, y: i32) { let p = plump(n); if (p > 0) { cmd(2, 0, ws(p), x - ws(p + 4), y - ws(p + 6), ws(p + 2), 0, 0); } }
fn facename(f: i32) -> vec2<u32> {
  if (f == 40) { return vec2<u32>(1195791443u, 3163215u); } if (f == 41) { return vec2<u32>(1145459795u, 809779525u); } let p = f >> 3u; let k = f & 7;
  if (k < 3) { return dg(dg(vec2<u32>(1397118035u, 84u), 5, p), 6, k); } if (k == 3) { return dg(dg(vec2<u32>(1413895251u, 82u), 5, p), 6, 0); } if (k == 4) { return dg(dg(vec2<u32>(1413895251u, 76u), 5, p), 6, 0); }
  if (k == 5) { return dg(vec2<u32>(1330009171u, 4735829u), 7, p); } if (k == 6) { return dg(vec2<u32>(1162237011u, 19542u), 6, p); } return dg(vec2<u32>(1262900307u, 5000265u), 7, p);
}
fn statusbar(all: bool) {
  let p = G.consolep; let big = plump(vec2<u32>(1314149459u, 3165525u)); let sml = plump(vec2<u32>(1398363219u, 810374478u)); let bw = ws(big); let bh = ws(big + 2); let sw = ws(sml); let sh = ws(sml + 2); let dm = G.deathmatch != 0;
  if (all) { cmd(2, 0, 320, 0, 168, 32, 0, 0); }
  let am = array<i32, 9>(5, 0, 1, 0, 3, 2, 2, 5, 1)[G.pl[p].ready]; var v = 1994; if (am < 5) { v = G.pl[p].ammo[am]; }
  stnum(0, v, 44, 171, 3, bw, bh);
  for (var i = 0; i < 4; i++) { let y = 173 + 6 * select(i, 5 - i, i > 1); stnum(1, G.pl[p].ammo[i], 288, y, 3, sw, sh); stnum(1, G.pl[p].maxammo[i], 314, y, 3, sw, sh); }
  if (all) { pic(vec2<u32>(1347703891u, 1414415186u), 90, 171); } stnum(0, G.pl[p].health, 90, 171, 3, bw, bh);
  if (all) { pic(vec2<u32>(1347703891u, 1414415186u), 221, 171); } stnum(0, G.pl[p].armorpts, 221, 171, 3, bw, bh);
  if (!dm) {
    if (all) { pic(vec2<u32>(1380013139u, 21325u), 104, 168); }
    for (var i = 0; i < 6; i++) {
      let have = G.pl[p].owned[i + 1]; let old = G.st_oldnum[i]; let x = 111 + 12 * (i % 3); let y = 172 + 10 * (i / 3); if (old == have && !all) { continue; }
      let g = dg(vec2<u32>(1313297491u, 19797u), 6, i + 2); let o = dg(vec2<u32>(1398363219u, 5068110u), 7, i + 2); if (old >= 0) { field(select(g, o, old != 0), x, y); } pic(select(g, o, have != 0), x, y); G.st_oldnum[i] = have;
    }
  }
  if (G.st_face != G.st_oldface || all) { if (G.st_oldface >= 0) { field(facename(G.st_oldface), 143, 168); } pic(facename(G.st_face), 143, 168); G.st_oldface = G.st_face; }
  for (var i = 0; i < 3; i++) {
    let k = G.st_keys[i]; let o = G.st_oldkey[i]; if (k < 0 || (k == o && !all)) { continue; }
    if (o >= 0) { field(dg(vec2<u32>(1162564691u, 21337u), 6, o), 239, 171 + 10 * i); } pic(dg(vec2<u32>(1162564691u, 21337u), 6, k), 239, 171 + 10 * i); G.st_oldkey[i] = k;
  }
  if (dm) { stnum(0, G.st_frags, 138, 171, 2, bw, bh); }
}
fn palette() {
  let p = G.consolep; var red = G.pl[p].damagecount; var n = 0; let suit = G.pl[p].powers[PW_SUIT];
  if (G.pl[p].powers[PW_STR] != 0) { red = max(red, 12 - (G.pl[p].powers[PW_STR] >> 6u)); }
  if (red != 0) { n = min((red + 7) >> 3u, 7) + 1; } else if (G.pl[p].bonuscount != 0) { n = min((G.pl[p].bonuscount + 7) >> 3u, 3) + 9; } else if (suit > 128 || (suit & 8) != 0) { n = 13; }
  if (n != G.st_pal) { G.st_pal = n; G.showpal = n; }
}
fn amx(x: i32) -> i32 { return fmul(x - G.am_x, G.am_scale) >> 16u; }
fn amy(y: i32) -> i32 { return 168 - (fmul(y - G.am_y, G.am_scale) >> 16u); }
fn outc(x: i32, y: i32) -> i32 { return select(select(0, 4, y >= 168), 8, y < 0) | select(select(0, 2, x >= 320), 1, x < 0); }
fn amline(x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
  let t = G.am_y + G.am_h; let r = G.am_x + G.am_w;
  if ((y1 > t && y2 > t) || (y1 < G.am_y && y2 < G.am_y) || (x1 < G.am_x && x2 < G.am_x) || (x1 > r && x2 > r)) { return; }
  var ax = amx(x1); var ay = amy(y1); var bx = amx(x2); var by = amy(y2); var ca = outc(ax, ay); var cb_ = outc(bx, by);
  if ((ca & cb_) != 0) { return; }
  for (var g = 0; g < 8 && (ca | cb_) != 0; g++) {
    let c = select(cb_, ca, ca != 0); var x = 0; var y = 0; let dx = bx - ax;
    if ((c & 8) != 0) { x = ax + dx * ay / (ay - by); y = 0; } else if ((c & 4) != 0) { x = ax + dx * (ay - 168) / (ay - by); y = 167; }
    else if ((c & 2) != 0) { y = ay + (by - ay) * (319 - ax) / dx; x = 319; } else { y = ay + (by - ay) * (0 - ax) / dx; x = 0; }
    if (ca != 0) { ax = x; ay = y; ca = outc(x, y); } else { bx = x; by = y; cb_ = outc(x, y); }
    if ((ca & cb_) != 0) { return; }
  }
  cmd(6, 0, bx, ax, ay, by, color, 0);
}
const ARROW = array<i32, 28>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 299593, 1198372, 0, 599186, -299593, -1048576, 0, -1348168, 299593, -1048576, 0, -1348168, -299593, -748983, 0, -1048576, 299593, -748983, 0, -1048576, -299593);
const CHEATARROW = array<i32, 64>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 199728, 1198372, 0, 599186, -199728, -1048576, 0, -1348168, 199728, -1048576, 0, -1348168, -199728, -748983, 0, -1048576, 199728, -748983, 0, -1048576, -199728, -599186, 0, -599186, -199728,
  -599186, -199728, -399458, -199728, -399458, -199728, -399458, 299593, -199728, 0, -199728, -199728, -199728, -199728, 0, -199728, 0, -199728, 0, 299593, 199728, 299593, 199728, -171196, 199728, -171196, 237177, -208645, 237177, -208645, 319565, -171196);
const THINGSHAPE = array<i32, 12>(-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, -524288, 734000, -524288, -734000);
fn shape(kind: i32, m: i32, color: i32) {
  let n = array<i32, 3>(7, 16, 3)[kind]; let a = G.mo[m].angle; let c = fcos(a); let s = fsin(a);
  for (var i = 0; i < n; i++) {
    var q = array<i32, 4>(0, 0, 0, 0); for (var k = 0; k < 4; k++) { let j = i * 4 + k; if (kind == 0) { q[k] = ARROW[j]; } else if (kind == 1) { q[k] = CHEATARROW[j]; } else { q[k] = THINGSHAPE[j]; } }
    if (a != 0) { q = array<i32, 4>(fmul(q[0], c) - fmul(q[1], s), fmul(q[0], s) + fmul(q[1], c), fmul(q[2], c) - fmul(q[3], s), fmul(q[2], s) + fmul(q[3], c)); }
    amline(q[0] + G.mo[m].x, q[1] + G.mo[m].y, q[2] + G.mo[m].x, q[3] + G.mo[m].y, color);
  }
}
fn automap() {
  cmd(4, 0, 320, 0, 0, 168, 0, 0); let ch = G.am_cheat; let r = G.am_x + G.am_w; let t = G.am_y + G.am_h;
  if (G.am_grid != 0) {
    for (var k = 0; k < 2; k++) {
      var a = select(G.am_y, G.am_x, k == 0); let o = select(G.bmapy, G.bmapx, k == 0); let e = select(t, r, k == 0); let m = (a - o) % (128 * FU); if (m != 0) { a += 128 * FU - m; }
      while (a < e) { if (k == 0) { amline(a, G.am_y, a, t, 104); } else { amline(G.am_x, a, r, a, 104); } a += 128 * FU; }
    }
  }
  let map = G.pl[am_player()].powers[PW_MAP] != 0;
  for (var i = 0; i < G.numlines; i++) {
    let fl = G.ln[i].flags; let f = G.ln[i].front; let b = G.ln[i].back; var c = 0;
    if (ch == 0 && (fl & 128) != 0) { continue; }
    if (ch == 0 && (fl & 256) == 0) { if (!map) { continue; } c = 99; }
    else if (b < 0) { c = 176; } else if (G.ln[i].special == 39) { c = 184; } else if ((fl & 32) != 0) { c = 176; }
    else if (G.sec[f].floorh != G.sec[b].floorh) { c = 64; } else if (G.sec[f].ceilh != G.sec[b].ceilh) { c = 231; } else if (ch != 0) { c = 96; } else { continue; }
    amline(G.ln[i].x1, G.ln[i].y1, G.ln[i].x2, G.ln[i].y2, c);
  }
  if (G.netgame == 0) { shape(i32(ch != 0), G.pl[am_player()].mo, 209); }
  else { for (var p = 0; p < 4; p++) {
    if (G.pl[p].ingame == 0 || (G.deathmatch != 0 && p != G.consolep && G.singledemo == 0)) { continue; }
    shape(0, G.pl[p].mo, select(array<i32, 4>(112, 96, 64, 176)[p], 246, G.pl[p].powers[PW_INVIS] != 0));
  } }
  if (ch == 2) { for (var s = 0; s < G.numsectors; s++) { var m = G.sec[s].things; while (m != 0) { shape(2, m, 112); m = G.mo[m].snext; } } }
  cmd(4, 0, 1, 160, 84, 1, 96, 0);
  for (var i = 0; i < 10; i++) { if (G.am_markx[i] != -1) { let x = amx(G.am_markx[i]); let y = amy(G.am_marky[i]); if (x >= 0 && x <= 315 && y >= 0 && y <= 162) { pic(dg(vec2<u32>(1313688897u, 19797u), 6, i), x, y); } } }
}
fn am_player() -> i32 { var p = G.consolep; if (G.pl[p].ingame == 0) { p = 0; while (p < 3 && G.pl[p].ingame == 0) { p += 1; } } return p; }
fn slider(x: i32, y: i32, n: i32, v: i32) {
  pic(vec2<u32>(1213488973u, 1280135749u), x, y); for (var i = 0; i < n; i++) { pic(vec2<u32>(1213488973u, 1296912965u), x + 8 + 8 * i, y); } pic(vec2<u32>(1213488973u, 1380799045u), x + 8 + 8 * n, y); pic(vec2<u32>(1213488973u, 1330467397u), x + 8 + 8 * v, y);
}
fn menu() {
  G.inhelp = 0; let m = G.menu; let h = fonth(); if (m == 0) { return; }
  if (G.menumsg != 0) {
    let t = G.menumsg - 1; let o = G.txo[t]; let n = G.txl[t]; var lines = 1; for (var i = 0; i < n; i++) { if (G.heap[o + i] == 10) { lines += 1; } }
    var y = 100 - (lines * h) / 2; var s = 0;
    for (var i = 0; i <= n; i++) { if (i == n || G.heap[o + i] == 10) { text(0, o + s, i - s, 160 - width(o + s, i - s) / 2, y, 0); y += h; s = i + 1; } }
    return;
  }
  if (m < 0) { return; }
  let d2 = G.commercial != 0; var x = 60; var y = 37; var n = 0;
  switch (m) {
    case 1: { x = 97; y = select(64, 72, d2); pic(vec2<u32>(1329880909u, 19791u), 94, 2); n = select(6, 5, d2); }
    case 2: { x = 48; y = 63; pic(vec2<u32>(1346723661u, 1146049353u), 54, 38); n = G.episodes; if (G.shareware != 0) { n = 3; } }
    case 3: { x = 48; y = 63; pic(vec2<u32>(1162764109u, 18263u), 96, 14); pic(vec2<u32>(1263755085u, 5000265u), 54, 38); n = 5; }
    case 4: {
      pic(vec2<u32>(1347379021u, 1280595028u), 108, 15); pic(select(vec2<u32>(1397579597u, 1179012935u), vec2<u32>(1397579597u, 5132103u), G.showmsg != 0), 180, 53); pic(select(vec2<u32>(1145528141u, 1212631368u), vec2<u32>(1145528141u, 5721932u), G.setdetail != 0), 235, 69);
      slider(60, 101, 9, G.setvsize - 3); slider(60, 133, 10, G.mousesens); n = 8;
    }
    case 5: { x = 80; y = 64; pic(vec2<u32>(1448304461u, 19535u), 60, 38); slider(80, 80, 16, G.sfxvol); slider(80, 112, 16, G.musvol); n = 4; }
    case 6, 7: {
      x = 80; y = 54; pic(select(vec2<u32>(1095982925u, 4670806u), vec2<u32>(1330405197u, 4670529u), m == 6), 72, 28);
      for (var i = 0; i < 6; i++) {
        let yy = y + 16 * i; pic(vec2<u32>(1397514061u, 1413891404u), 72, yy + 7); for (var k = 0; k < 24; k++) { pic(vec2<u32>(1397514061u, 1381256771u), 80 + 8 * k, yy + 7); } pic(vec2<u32>(1397514061u, 1414022994u), 272, yy + 7);
        let o = HEAPSZ - 512 * 5 + i * 40; var l = 0; while (l < 24 && G.savestr[i * 24 + l] != 0) { G.heap[o + l] = G.savestr[i * 24 + l]; l += 1; }
        if (G.saveedit != 0 && G.saveslot == i) { G.heap[o + l] = 95; l += 1; } text(0, o, l, x, yy, 12);
      }
    }
    case 8, 9: {
      G.inhelp = 1; let two = G.ultimate == 0 && !d2; x = 330; y = 175; if (d2) { pic(vec2<u32>(1347175752u, 0u), 0, 0); y = 165; }
      else { let first = m == 8 && two; pic(select(vec2<u32>(1347175752u, 49u), vec2<u32>(1347175752u, 50u), first), 0, 0); if (first) { x = 280; y = 185; } }
    }
    default: {}
  }
  for (var i = 0; i < n; i++) {
    var t = vec2<u32>(0u, 0u);
    switch (m) {
      case 1: { t = array<vec2<u32>, 6>(vec2<u32>(1196318541u, 4541761u), vec2<u32>(1347379021u, 1313818964u), vec2<u32>(1330405197u, 4670529u), vec2<u32>(1095982925u, 4670806u), vec2<u32>(1146249037u, 1397311572u), vec2<u32>(1431396173u, 4674633u))[select(i, 5, d2 && i == 4)]; }
      case 2: { t = dg(vec2<u32>(1346723661u, 73u), 5, i + 1); } case 3: { t = array<vec2<u32>, 5>(vec2<u32>(1263165261u, 5000265u), vec2<u32>(1330798413u, 4736853u), vec2<u32>(1430806349u, 21586u), vec2<u32>(1280663373u, 4280916u), vec2<u32>(1296981837u, 4543041u))[i]; }
      case 4: { t = array<vec2<u32>, 8>(vec2<u32>(1313169229u, 1296123716u), vec2<u32>(1162698573u, 4674387u), vec2<u32>(1162108749u, 1279869268u), vec2<u32>(1129537357u, 1515408978u), vec2<u32>(0u, 0u), vec2<u32>(1397579597u, 5459525u), vec2<u32>(0u, 0u), vec2<u32>(1448304461u, 19535u))[i]; }
      default: { if (i == 0) { t = vec2<u32>(1179869005u, 1280267864u); } if (i == 2) { t = vec2<u32>(1431134029u, 1280267859u); } }
    }
    if (t.x != 0u) { cmd(1, i32(t.x), i32(t.y), x, y + 16 * i, 0, 2, 0); }
  }
  pic(select(vec2<u32>(1263755085u, 843861077u), vec2<u32>(1263755085u, 827083861u), G.skullw == 0), x - 32, y - 5 + 16 * select(G.menuitem, 0, m >= 8));
}
fn percent(v: i32, x: i32, y: i32, w: i32) { if (v >= 0) { pic(vec2<u32>(1129335127u, 21582u), x, y); number(2, v, x, y, 9, 1, w); } }
fn time(v: i32, x: i32, y: i32, w: i32) {
  if (v < 0) { return; } if (v > 3599) { pica(vec2<u32>(1431521623u, 5458755u), x, y, 2); return; }
  number(2, v % 60, x, y, 2, 2, w); pica(vec2<u32>(1329809751u, 5132108u), x - 2 * w, y, 2); if (v >= 60) { number(2, v / 60, x - 2 * w - ws(plump(vec2<u32>(1329809751u, 5132108u))), y, 2, 2, w); }
}
fn mapname(n: i32) -> vec2<u32> { if (G.commercial != 0) { return dg(dg(vec2<u32>(1279874883u, 86u), 5, n / 10), 6, n % 10); } return dg(dg(vec2<u32>(1447840087u, 0u), 4, G.wi_epsd), 5, n); }
fn below(n: vec2<u32>, of_: vec2<u32>) { cmd(1, i32(n.x), i32(n.y), 0, 2 + 5 * ws(plump(of_) + 2) / 4, 0, 0, 1); }
const SPOTS = array<i32, 54>(185, 164, 148, 143, 69, 122, 209, 102, 116, 89, 166, 55, 71, 56, 135, 29, 71, 24, 254, 25, 97, 50, 188, 64, 128, 78, 214, 92, 133, 130, 208, 136, 148, 140, 235, 158, 156, 168, 48, 154, 174, 95, 265, 75, 130, 48, 279, 23, 198, 48, 140, 25, 281, 136);
fn onspot(n: vec2<u32>, m: i32) -> bool {
  let i = (G.wi_epsd * 9 + m) * 2; let x = SPOTS[i]; let y = SPOTS[i + 1]; let p = plump(n); let l = x - ws(p + 4); let t = y - ws(p + 6);
  if (l < 0 || t < 0 || l + ws(p) >= 320 || t + ws(p + 2) >= 200) { return false; } pic(n, x, y); return true;
}
fn intermission() {
  let ep = G.wi_epsd; let d2 = G.commercial != 0; let st = G.wi_state; let me = G.consolep;
  pic(select(dg(vec2<u32>(1095584087u, 80u), 5, ep), vec2<u32>(1163152969u, 1128878162u), d2 || ep > 2), 0, 0);
  if (!d2 && ep <= 2) {
    let n = array<i32, 3>(10, 9, 6)[ep]; let pos = array<i32, 50>(224, 104, 184, 160, 112, 136, 72, 112, 88, 96, 64, 48, 192, 40, 136, 16, 80, 16, 64, 24, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 192, 144, 128, 136, 104, 168, 40, 136, 160, 96, 104, 80, 120, 32, 40, 0);
    let o = array<i32, 3>(0, 10, 19)[ep];
    for (var i = 0; i < n; i++) { if (G.wi_an[i].ctr >= 0) { let k = select(i, 4, ep == 1 && i == 8); pic(dg(dg(dg(dg(dg(vec2<u32>(4278615u, 0u), 3, ep), 4, 0), 5, k), 6, 0), 7, G.wi_an[i].ctr), pos[(o + i) * 2], pos[(o + i) * 2 + 1]); } }
  }
  if (st != 0) {
    if (!d2 && ep <= 2) {
      let last = select(G.wi_last, G.wi_next - 1, G.wi_last == 8);
      for (var i = 0; i <= last; i++) { _ = onspot(vec2<u32>(1347635543u, 5521740u), i); } if (G.wi_didsecret != 0) { _ = onspot(vec2<u32>(1347635543u, 5521740u), 8); }
      if (G.wi_ptr != 0 || st == 2) { if (!onspot(vec2<u32>(1381321047u, 12360u), G.wi_next)) { _ = onspot(vec2<u32>(1381321047u, 12616u), G.wi_next); } }
    }
    if (!d2 || G.wi_next != 30) { pica(vec2<u32>(1313163607u, 5391700u), 0, 2, 1); let n = mapname(G.wi_next); below(n, n); }
    return;
  }
  let big = plump(vec2<u32>(1431193943u, 12365u)); let w = ws(big);
  if (d2 && G.wi_last == 32) { pica(vec2<u32>(4606295u, 0u), 0, 2, 1); } else { let n = mapname(G.wi_last); pica(n, 0, 2, 1); below(vec2<u32>(4606295u, 0u), n); }
  if (G.deathmatch != 0) {
    pica(vec2<u32>(1397573975u, 21588u), 269, 45, 3); pic(vec2<u32>(1229670743u, 5460556u), 10, 100); pic(vec2<u32>(1129728343u, 5459284u), 5, 50);
    for (var i = 0; i < 4; i++) {
      if (G.pl[i].ingame == 0) { continue; } let x = 82 + 40 * i; let y = 68 + 33 * i; let b = dg(vec2<u32>(1112560723u, 0u), 4, i);
      let o = ws(plump(b)) / 2; pic(b, x - o, 35); pic(b, 42 - o, y); if (i == me) { pic(vec2<u32>(1145459795u, 809779525u), x - o, 35); pic(vec2<u32>(1397118035u, 3223636u), 42 - o, y); }
      for (var j = 0; j < 4; j++) { if (G.pl[j].ingame != 0) { number(2, G.wi_dm[i * 4 + j], 82 + 40 * j + w, y + 10, 2, 2, w); } } number(2, G.wi_tot[i], 269 + w, y + 10, 2, 2, w);
    }
  } else if (G.netgame != 0) {
    let fr = G.wi_dofrags != 0; let L = 32 + ws(plump(vec2<u32>(1397118035u, 3223636u))) / 2 + select(32, 0, fr); let pw = ws(plump(vec2<u32>(1129335127u, 21582u))); let top = plump(vec2<u32>(1397705047u, 19284u));
    pica(vec2<u32>(1397705047u, 19284u), L + 64, 50, 2); pica(select(vec2<u32>(1397705047u, 18772u), vec2<u32>(1112492375u, 74u), findlump(vec2<u32>(1112492375u, 74u)) >= 0), L + 128, 50, 2); pica(vec2<u32>(1397705047u, 21332u), L + 192, 50, 2); if (fr) { pica(vec2<u32>(1380338007u, 21319u), L + 256, 50, 2); }
    var y = 50 + ws(top + 2);
    for (var i = 0; i < 4; i++) {
      if (G.pl[i].ingame == 0) { continue; } let b = dg(vec2<u32>(1112560723u, 0u), 4, i); let x = L - ws(plump(b)); pic(b, x, y); if (i == me) { pic(vec2<u32>(1397118035u, 3223636u), x, y); }
      percent(G.wi_pk[i], L + 64 - pw, y + 10, w); percent(G.wi_pi[i], L + 128 - pw, y + 10, w); percent(G.wi_ps[i], L + 192 - pw, y + 10, w); if (fr) { number(2, G.wi_f[i], L + 256, y + 10, 9, 1, w); } y += 33;
    }
  } else {
    let h = 3 * ws(big + 2) / 2; pic(vec2<u32>(1397705047u, 19284u), 50, 50); percent(G.wi_pk[me], 270, 50, w); pic(vec2<u32>(1397705047u, 18772u), 50, 50 + h); percent(G.wi_pi[me], 270, 50 + h, w);
    pic(vec2<u32>(1129531735u, 3298386u), 50, 50 + 2 * h); percent(G.wi_ps[me], 270, 50 + 2 * h, w); pic(vec2<u32>(1230260567u, 17741u), 16, 168); time(G.wi_time, 144, 168, w); if (ep < 3 || d2) { pic(vec2<u32>(1095780695u, 82u), 176, 168); time(G.wi_parc, 304, 168, w); }
  }
}
fn finale() {
  if (G.f_stage == 0) {
    let l = findlump(vec2<u32>(u32(G.bgname[G.f_flat * 2]), u32(G.bgname[G.f_flat * 2 + 1]))); if (l < 0) { fail(71, G.f_flat); return; } cmd(5, lpos(l), 0, 0, 0, 0, 0, 0);
    tid(G.f_text, 10, 10, 11, max((G.f_count - 10) / 3, 0)); return;
  }
  if (G.f_stage == 2) {
    pic(vec2<u32>(u32(G.bgname[20]), u32(G.bgname[21])), 0, 0); let t = TX_cast_zombieman + G.f_cast; tid(t, 160 - width(G.txo[t], G.txl[t]) / 2, 180, 0, 80);
    let s = G.f_caststate; let k = G.sprdefs[G.states[s].sprite].first + (G.states[s].frame & 0x7fff); cmd(1, lpos(G.sprframes[k].lump[0]), 0, 160, 170, 0, 4 | (G.sprframes[k].flip & 1), 0); return;
  }
  switch (G.episode) {
    case 1: { pic(select(vec2<u32>(1347175752u, 50u), vec2<u32>(1145393731u, 21577u), G.ultimate != 0), 0, 0); } case 2: { pic(vec2<u32>(1413695830u, 844714575u), 0, 0); } case 4: { pic(vec2<u32>(1346653765u, 17225u), 0, 0); }
    case 3: {
      let c = G.f_count; cmd(7, plump(vec2<u32>(1112884816u, 50u)), plump(vec2<u32>(1112884816u, 49u)), clamp(320 - (c - 230) / 2, 0, 320), 0, 0, 0, 0);
      if (c >= 1130) { var n = 0; if (c >= 1180) { n = min((c - 1180) / 5, 6); if (n > G.f_laststage) { sndq(0, SFX_pistol); G.f_laststage = n; } } pic(dg(vec2<u32>(4476485u, 0u), 3, n), 108, 68); }
    }
    default: {}
  }
}
fn colors() {
  for (var i = 0; i < 256; i++) {
    let o = G.playpal + G.showpal * 768 + i * 3; let r = wb(o); let g = wb(o + 1); let b = wb(o + 2); var c = vec3<i32>(r, g / 4, b / 4);
    if (!(r >= 80 && r >= 2 * g && r >= 2 * b)) { let y = (77 * r + 150 * g + 29 * b) / 256; c = vec3<i32>(select(255 - (255 - y) * (255 - y) / 128, y * y / 128, y < 128)); }
    let q = T_GAMMA + G.gamma * 256; R.pal[i] = u32((T[q + c.x] & 0xfc) | ((T[q + c.y] & 0xfc) << 8u) | ((T[q + c.z] & 0xfc) << 16u));
  }
}
@compute @workgroup_size(1)
fn main() {
  if (R.on == 0 || G.error != 0) { return; } R.ncmd = 0;
  if (R.on == 2) { menu(); resolve(); return; }
  let ph = G.phase; let small = R.sw < 320;
  if (ph == 0 && G.gametic != 0) {
    let h = fonth(); let bar = G.vsize != 11 || G.amactive != 0;
    if (G.amactive != 0) { automap(); } else if (small) { cmd(3, 0, 320, 0, 0, 2 * (h + 1), 0, 0); }
    if (G.st_first == 2) { for (var i = 0; i < 6; i++) { G.st_oldnum[i] = -1; } for (var i = 0; i < 3; i++) { G.st_oldkey[i] = -1; } G.st_oldface = -1; G.st_first = 0; G.st_refresh = 1; }
    if (R.melt != 0 || (R.vh != 200 && G.fullbar != 0) || (G.oldhelp != 0 && G.inhelp == 0)) { G.st_refresh = 1; }
    palette(); if (bar) { statusbar(G.st_refresh != 0); } G.st_refresh = 0; G.fullbar = i32(R.vh == 200);
    if (G.hu_on != 0) { tid(G.hu_text, 0, 0, 0, 80); } if (G.amactive != 0) { tid(G.hu_title, 0, 167 - h, 0, 80); }
  } else if (ph == 1) { intermission(); } else if (ph == 2) { finale(); }
  else if (ph == 3 && G.pagelump >= 0) { cmd(1, lpos(G.pagelump), 0, 0, 0, 0, 4, 0); }
  if (ph != G.oldphase && ph != 0) { G.showpal = 0; }
  if (ph == 0 && G.oldphase != 0) { G.oldvact = 0; }
  if (ph == 0 && G.amactive == 0 && small) {
    if (G.menu != 0 || G.oldmenu != 0 || G.oldvact == 0) { G.borderdraw = 3; }
    if (G.borderdraw > 0) { cmd(3, 0, 320, 0, 0, 168, 0, 0); G.borderdraw -= 1; }
  }
  G.oldmenu = i32(G.menu != 0); G.oldvact = G.viewactive; G.oldhelp = G.inhelp; G.oldphase = ph; G.lastvphase = ph;
  if (G.paused != 0) { pic(vec2<u32>(1095786317u, 4543317u), R.vx0 + (R.sw - 68) / 2, select(R.vy0, 0, G.amactive != 0) + 4); }
  menu(); resolve(); colors();
  if (R.melt != 0) {
    var f = -(drnd() % 16); R.wy[0] = f;
    for (var i = 1; i < 320; i++) { f += drnd() % 3 - 1; if (f > 0) { f = 0; } if (f == -16) { f = -15; } if (i < 160) { R.wy[i] = f; } }
  }
}
fn resolve() {
  for (var i = 0; i < R.ncmd; i++) {
    let c = R.cmds[i]; if (c.op != 1) { continue; } var a = c.a;
    if ((c.d & 4) == 0) { let l = findlump(cut8(u32(c.a), u32(c.b))); if (l < 0) { R.cmds[i].op = 0; if ((c.d & 2) == 0) { fail(72, i); } continue; } a = lpos(l); }
    let w = ws(a); let h = ws(a + 2); var x = c.x; if (c.e == 1) { x = (320 - w) / 2; } else if (c.e == 2) { x -= w; } else if (c.e == 3) { x -= w / 2; }
    x -= ws(a + 4); let y = c.y - ws(a + 6); if (x < 0 || y < 0 || x + w > 320 || y + h > 200) { fail(73, i); R.cmds[i].op = 0; continue; }
    R.cmds[i].a = a; R.cmds[i].x = x; R.cmds[i].y = y; R.cmds[i].b = w; R.cmds[i].c = h;
  }
  if (R.ncmd > 0) { let l = findlump(vec2<u32>(1094866003u, 82u)); R.barl = -1; R.barr = 0; if (l >= 0) { R.barl = lpos(l); } else { R.barl = plump(vec2<u32>(1112364115u, 5001793u)); R.barr = plump(vec2<u32>(1112364115u, 5395009u)); } R.barface = 0; if (G.netgame != 0) { R.barface = plump(vec2<u32>(1111905363u, 48u)); }
    R.bflat = plump(select(vec2<u32>(1330596934u, 845100882u), vec2<u32>(1380864583u, 4932431u), G.commercial != 0)); let n = array<vec2<u32>, 8>(vec2<u32>(1380209218u, 21599u), vec2<u32>(1380209218u, 16991u), vec2<u32>(1380209218u, 19551u), vec2<u32>(1380209218u, 21087u), vec2<u32>(1380209218u, 5002335u), vec2<u32>(1380209218u, 5395551u), vec2<u32>(1380209218u, 4997727u), vec2<u32>(1380209218u, 5390943u)); for (var i = 0; i < 8; i++) { R.brdr[i] = plump(n[i]); } }
}
