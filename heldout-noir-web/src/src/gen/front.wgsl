const MF_shadowed: i32 = 262144;
const NSPR: i32 = 138;
const T_ATAN: i32 = 14336;
const T_CHARS: i32 = 31097;
const T_RND: i32 = 16385;
const T_SINE: i32 = 4096;
const T_TAN: i32 = 0;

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
fn tabl(q: i32, sub: i32) -> i32 { if (R.fixedt != 0) { return R.fixedt; } return clamp(60 - 4 * q - sub, 0, 31); }
fn lstep(light: i32) -> i32 { return (light >> 4u) + R.extra - 2; }
fn wtable(q: i32, scale: i32) -> i32 { return tabl(clamp(q, 0, 15), 160 * min(i32(u32(scale) >> 12u), 47) / R.sw); }
fn shade(t: i32, c: i32) -> i32 { return wb(G.colormap + t * 256 + c); }
fn fb0(a: i32) -> i32 { if (a < 0 || a >= P.v[PV_WADLEN]) { return 0; } return wb(a); }
fn cb(a: i32) -> i32 { return i32((G.comp[a >> 2u] >> (u32(a & 3) * 8u)) & 255u); }
fn tcol(t: i32, c: i32) -> i32 {
  let a = G.texcol[G.tex[t].cols + (c & G.tex[t].mask)];
  if (a >= 0) { return a; } if (a == -1) { return i32(0x80000000u) | G.tex[t].comp; } return a + G.tex[t].comp;
}
fn px(a: i32) -> i32 { if (a >= 0) { return fb0(a); } return cb(a & 0x7fffffff); }
fn trowstep(s: i32) -> i32 { return i32(0xffffffffu / u32(s)); }
var<private> U: array<i32, 320>; var<private> L: array<i32, 320>; var<private> shutc: array<i32, 322>;
var<private> cpl: i32; var<private> fpl: i32; var<private> sx1: i32; var<private> sx2: i32; var<private> b0: i32;
fn setup() {
  let b = G.vsize; R.det = G.detail; R.sw = select(320, 32 * b, b < 10); R.vh = select(select(168, 200, b == 11), (168 * b / 10) & ~7, b < 10);
  R.vw = R.sw >> u32(R.det); R.vx0 = (320 - R.sw) / 2; R.vy0 = select((168 - R.vh) / 2, 0, b >= 10); R.cx = R.vw / 2; R.cy = R.vh / 2;
  let f = fdiv(R.cx << 16u, T[T_TAN + 3072]);
  for (var i = 0; i < 4096; i++) {
    let t = T[T_TAN + i]; var x = 0;
    if (t > 131072) { x = 0; } else if (t < -131072) { x = R.vw; } else { x = clamp(((R.cx << 16u) - fmul(t, f) + 65535) >> 16u, 0, R.vw); }
    R.atox[i] = x;
  }
  var i = 0; for (var x = R.vw; x >= 0; x--) { while (R.atox[i] > x) { i += 1; } R.xtoa[x] = (i << 19u) - A90; }
}
fn span(b: i32, e: i32) -> bool {
  let E = R.xtoa[0]; let sp_ = u32(b - e); var l = b - R.eyea; var r = e - R.eyea;
  var t = u32(l + E); let e2 = u32(2 * E);
  if (t > e2) { if (t - e2 >= sp_) { return false; } l = E; }
  t = u32(E - r); if (t > e2) { if (t - e2 >= sp_) { return false; } r = -E; }
  sx1 = R.atox[u32(l + A90) >> 19u]; sx2 = R.atox[u32(r + A90) >> 19u]; return sx1 != sx2;
}
fn boxseen(n: i32, k: i32) -> bool {
  let o = k * 4; let t = G.nd[n].box[o]; let b = G.nd[n].box[o + 1]; let l = G.nd[n].box[o + 2]; let r = G.nd[n].box[o + 3]; let x = R.eyex; let y = R.eyey;
  let we = select(select(2, 1, x < r), 0, x <= l); let ns = select(select(2, 1, y > b), 0, y >= t);
  if (we == 1 && ns == 1) { return true; }
  let c = array<i32, 9>(3 | (0 << 2u), 3 | (2 << 2u), 1 | (2 << 2u), 2 | (0 << 2u), 0, 1 | (3 << 2u), 2 | (1 << 2u), 0 | (1 << 2u), 0 | (3 << 2u))[ns * 3 + we];
  let a = ptoa(x, y, select(l, r, (c & 1) != 0), select(b, t, (c & 2) != 0)); let e = ptoa(x, y, select(l, r, (c & 4) != 0), select(b, t, (c & 8) != 0));
  if (a - e < 0) { return true; }
  if (!span(a, e)) { return false; }
  for (var i = sx1; i < sx2; i++) { if (shutc[i + 1] == 0) { return true; } }
  return false;
}
fn newplane(h: i32, pic: i32, light: i32) -> i32 {
  let n = R.npl; if (n >= 128) { fail(60, 0); return 0; }
  R.npl = n + 1; R.pl[n] = Plane(h, pic, light, 320, -1); for (var i = 0; i < R.vw; i++) { R.plrow[n * 320 + i] = -1; } return n;
}
fn findplane(h0: i32, pic: i32, l0: i32) -> i32 {
  var h = h0; var l = l0; if (pic == G.skyflat) { h = 0; l = 0; }
  for (var i = 0; i < R.npl; i++) { if (R.pl[i].h == h && R.pl[i].pic == pic && R.pl[i].light == l) { return i; } }
  return newplane(h, pic, l);
}
fn checkplane(p: i32, a: i32, b: i32) -> i32 {
  var used = false; for (var x = a; x <= b; x++) { if (R.plrow[p * 320 + x] != -1) { used = true; break; } }
  if (!used) { return p; } return newplane(R.pl[p].h, R.pl[p].pic, R.pl[p].light);
}
fn s16(v: i32) -> i32 { return (v << 16u) >> 16u; }
fn wall(x: i32, a: i32, z: i32, tex: i32, tc: i32, mid: i32, v: i32, table: i32) {
  if (a > z) { return; } if (a < 0 || z >= 200) { fail(61, x); return; }
  let n = R.nwc; if (n >= MAXWC) { return; } R.nwc = n + 1;
  R.wc[n] = Wcol(a | (z << 16u), (u32(tex) << 16u) | u32(tc & G.tex[tex].mask), v, mid, table, -1);
  if (R.wchead[x] < 0) { R.wchead[x] = n; } else { R.wc[R.wctail[x]].next = n; } R.wctail[x] = n;
}
fn pdist(x: i32, y: i32) -> i32 {
  let dx = abs(x - R.eyex); let dy = abs(y - R.eyey); let g = max(dx, dy); let s = min(dx, dy); if (g == 0) { return 0; }
  return fdiv(g, T[T_SINE + i32(u32(T[T_ATAN + (fdiv(s, g) >> 5u)] + A90) >> 19u)]);
}
fn truescale(x: i32, n: i32, D: i32) -> i32 {
  let g = A90 + R.eyea + R.xtoa[x] - n; let p = fmul(R.cx << 16u, fsin(g)) << u32(R.det); let w = fmul(D, fsin(A90 + R.xtoa[x]));
  if (w > (p >> 16u)) { return clamp(fdiv(p, w), 256, 64 * FU); } return 64 * FU;
}
fn stretch(sg: i32, x1: i32, x2: i32) {
  if (R.nds >= 256) { return; }
  let d = R.nds; R.nds = d + 1; let ln = G.seg[sg].line; let sd = G.seg[sg].side; G.ln[ln].flags |= 256; let fl = G.ln[ln].flags;
  let n = G.seg[sg].angle + A90; let df = n - b0; var s = df; if (s < 0) { s = -s; } if (u32(s) > u32(A90)) { s = A90; }
  let r = pdist(G.seg[sg].x1, G.seg[sg].y1); let D = fmul(r, fsin(A90 - s));
  let S1 = truescale(x1, n, D); var S2 = S1; var e = 0; if (x2 > x1) { S2 = truescale(x2, n, D); e = (S2 - S1) / (x2 - x1); }
  let f = G.seg[sg].front; let b = G.seg[sg].back; let fc = G.sec[f].ceilh; let ff = G.sec[f].floorh; let eye = R.eyez;
  var top = fc - eye; let bot = ff - eye; var bc = 0; var bf = 0; let yo = G.sd[sd].yoff; let cy = R.cy;
  var endc = true; var endf = true; var mid = 0; var up = 0; var lo = 0; var hole = 0; var mm = 0; var um = 0; var lm = 0;
  var sil = 3; var bsil = 0x7fffffff; var tsil = i32(0x80000000u); var fixedl = 3; var hi = 0; var low = 0;
  if (b < 0) {
    mid = G.sd[sd].mid; if ((fl & 16) != 0) { mm = ff + (G.tex[mid].h << 16u) - eye; } else { mm = top; } mm += yo;
  } else {
    sil = 0; fixedl = 0; bsil = 0; tsil = 0; bc = G.sec[b].ceilh; bf = G.sec[b].floorh;
    if (ff > bf) { sil = 1; bsil = ff; } else if (bf > eye) { sil = 1; bsil = 0x7fffffff; }
    if (fc < bc) { sil |= 2; tsil = fc; } else if (bc < eye) { sil |= 2; tsil = i32(0x80000000u); }
    if (bc <= ff) { fixedl |= 1; bsil = 0x7fffffff; sil |= 1; }
    if (bf >= fc) { fixedl |= 2; tsil = i32(0x80000000u); sil |= 2; }
    hi = bc - eye; low = bf - eye;
    if (G.sec[f].ceilpic == G.skyflat && G.sec[b].ceilpic == G.skyflat) { top = hi; }
    let lt = G.sec[f].light != G.sec[b].light;
    endf = low != bot || G.sec[f].floorpic != G.sec[b].floorpic || lt; endc = hi != top || G.sec[f].ceilpic != G.sec[b].ceilpic || lt;
    if (bc <= ff || bf >= fc) { endc = true; endf = true; }
    if (hi < top) { up = G.sd[sd].top; if ((fl & 8) != 0) { um = top; } else { um = bc + (G.tex[up].h << 16u) - eye; } um += yo; }
    if (low > bot) { lo = G.sd[sd].bot; if ((fl & 16) != 0) { lm = top; } else { lm = low; } lm += yo; }
    hole = G.sd[sd].mid;
    if (hole != 0) { if ((sil & 1) == 0) { sil |= 1; bsil = 0x7fffffff; } if ((sil & 2) == 0) { sil |= 2; tsil = i32(0x80000000u); } }
  }
  if (ff >= eye) { endf = false; } if (fc <= eye && G.sec[f].ceilpic != G.skyflat) { endc = false; }
  var o = fmul(r, fsin(s)); if (df >= 0) { o = -o; } o += G.sd[sd].xoff + G.seg[sg].offset;
  let center = A90 + R.eyea - n;
  var q = lstep(G.sec[f].light); if (G.seg[sg].y1 == G.seg[sg].y2) { q -= 1; } else if (G.seg[sg].x1 == G.seg[sg].x2) { q += 1; }
  let w = x2 - x1 + 1; let cl = R.nclip; R.nclip += w;
  R.nremem += w * (i32(hole != 0) + i32((sil & 2) != 0 && (fixedl & 2) == 0) + i32((sil & 1) != 0 && (fixedl & 1) == 0));
  R.ds[d] = Dseg(x1, x2, S1, S2, e, sil, bsil, tsil, sg, cl, hole, center, D, o, q, fixedl);
  if (endc) { if (cpl >= 0) { cpl = checkplane(cpl, x1, x2); } else { endc = false; } }
  if (endf) { if (fpl >= 0) { fpl = checkplane(fpl, x1, x2); } else { endf = false; } }
  let tmid = G.textrans[mid]; let tup = G.textrans[up]; let tlo = G.textrans[lo];
  let kt = top >> 4u; let kb = bot >> 4u; let kh = hi >> 4u; let kl = low >> 4u; let c0 = (cy << 16u) >> 4u;
  var rt = c0 - fmul(kt, S1); let dt = -fmul(e, kt); var rb = c0 - fmul(kb, S1); let db = -fmul(e, kb);
  var rh = c0 - fmul(kh, S1); let dh = -fmul(e, kh); var rl = c0 - fmul(kl, S1); let dl = -fmul(e, kl); var sc = S1;
  for (var x = x1; x <= x2; x++) {
    var a = max((rt + 4095) >> 12u, U[x] + 1);
    if (endc) { let y = min(a - 1, L[x] - 1); if (U[x] + 1 <= y) { R.plrow[cpl * 320 + x] = (U[x] + 1) | (y << 16u); R.pl[cpl].x1 = min(R.pl[cpl].x1, x); R.pl[cpl].x2 = max(R.pl[cpl].x2, x); } }
    let z = min(rb >> 12u, L[x] - 1);
    if (endf) { let y = max(z + 1, U[x] + 1); if (y <= L[x] - 1) { R.plrow[fpl * 320 + x] = y | ((L[x] - 1) << 16u); R.pl[fpl].x1 = min(R.pl[fpl].x1, x); R.pl[fpl].x2 = max(R.pl[fpl].x2, x); } }
    if ((mid | up | lo) != 0) {
      let tc = (o - fmul(T[T_TAN + i32(u32(center + R.xtoa[x]) >> 19u)], D)) >> 16u; let v = trowstep(sc); let tb = wtable(q, sc);
      if (mid != 0) { wall(x, a, z, tmid, tc, mm, v, tb); }
      if (up != 0) { let y = min(rh >> 12u, L[x] - 1); if (y >= a) { wall(x, a, y, tup, tc, um, v, tb); U[x] = s16(y); } else { U[x] = s16(a - 1); } }
      else if (b >= 0 && endc) { U[x] = s16(a - 1); }
      if (lo != 0) { let y = max((rl + 4095) >> 12u, U[x] + 1); if (y <= z) { wall(x, y, z, tlo, tc, lm, v, tb); L[x] = s16(y); } else { L[x] = s16(z + 1); } }
      else if (b >= 0 && endf) { L[x] = s16(z + 1); }
    } else if (b >= 0) { if (endc) { U[x] = s16(a - 1); } if (endf) { L[x] = s16(z + 1); } }
    var lu = U[x]; var ll = L[x]; if ((fixedl & 1) != 0) { ll = -1; } if ((fixedl & 2) != 0) { lu = R.vh; }
    R.clips[cl + x - x1] = (lu & 0xffff) | (ll << 16u);
    rt += dt; rb += db; rh += dh; rl += dl; sc += e;
  }
}
fn piece(sg: i32) {
  let a = ptoa(R.eyex, R.eyey, G.seg[sg].x1, G.seg[sg].y1); let e = ptoa(R.eyex, R.eyey, G.seg[sg].x2, G.seg[sg].y2);
  if (a - e < 0) { return; } if (!span(a, e)) { return; } b0 = a;
  let f = G.seg[sg].front; let b = G.seg[sg].back; var solid = b < 0;
  if (!solid) {
    let fc = G.sec[f].ceilh; let ff = G.sec[f].floorh; let bc = G.sec[b].ceilh; let bf = G.sec[b].floorh;
    solid = bc <= ff || bf >= fc;
    if (!solid && bc == fc && bf == ff && G.sec[f].ceilpic == G.sec[b].ceilpic && G.sec[f].floorpic == G.sec[b].floorpic && G.sec[f].light == G.sec[b].light && G.sd[G.seg[sg].side].mid == 0) { return; }
  }
  let x1 = sx1; let x2 = sx2; var x = x1;
  loop {
    while (x < x2 && shutc[x + 1] != 0) { x += 1; } if (x >= x2) { break; }
    let s = x; while (x < x2 && shutc[x + 1] == 0) { x += 1; } stretch(sg, s, x - 1);
  }
  if (solid) {
    var n = 0; for (var i = x1; i <= x2 + 1; i++) { if (shutc[i] != 0 && (i == x1 || shutc[i - 1] == 0)) { n += 1; } }
    if (n == 0) { R.areas += 1; } else if (n > 1) { R.areas += 2 - n; }
    for (var i = x1; i < x2; i++) { shutc[i + 1] = 1; }
  }
}
fn things(s: i32) {
  let q = clamp(lstep(G.sec[s].light), 0, 15); let C = fcos(R.eyea); let Z = fsin(R.eyea); let cf = R.cx << 16u;
  var m = G.sec[s].things;
  while (m != 0) {
    let t = m; m = G.mo[t].snext; let ox = G.mo[t].x - R.eyex; let oy = G.mo[t].y - R.eyey;
    let dep = fmul(ox, C) + fmul(oy, Z); if (dep < 4 * FU) { continue; }
    let sd = fmul(ox, Z) - fmul(oy, C); if (abs(sd) > (dep << 2u)) { continue; }
    let sp_ = G.mo[t].sprite; let fr = G.mo[t].frame & 0x7fff; if (sp_ < 0 || sp_ >= NSPR || fr >= G.sprdefs[sp_].num) { fail(62, t); return; }
    let k = G.sprdefs[sp_].first + fr; var v = 0;
    if (G.sprframes[k].rot == 2) { v = i32(u32(ptoa(R.eyex, R.eyey, G.mo[t].x, G.mo[t].y) - G.mo[t].angle + i32(0x90000000u)) >> 29u); }
    let lump = G.sprframes[k].lump[v]; let flip = ((G.sprframes[k].flip >> u32(v)) & 1) != 0; let pa = lpos(lump); let w = ws(pa);
    let a = fdiv(cf, dep); var tx = sd - (ws(pa + 4) << 16u);
    let x1 = (cf + fmul(tx, a)) >> 16u; if (x1 > R.vw) { continue; }
    tx += w << 16u; let x2 = ((cf + fmul(tx, a)) >> 16u) - 1; if (x2 < 0) { continue; }
    if (R.nvis >= MAXVS) { continue; }
    let n = R.nvis; R.nvis = n + 1; let i = fdiv(FU, a); let S = a << u32(R.det); let fl = G.mo[t].flags; let gzt = G.mo[t].z + (ws(pa + 6) << 16u);
    var st = select(0, (w << 16u) - 1, flip); let xs = select(i, -i, flip); let lx = max(x1, 0); if (lx > x1) { st += xs * (lx - x1); }
    var tb = 0; if ((fl & MF_shadowed) != 0) { tb = -1; } else if (R.fixedt != 0) { tb = R.fixedt; } else if ((G.mo[t].frame & 0x8000) == 0) { tb = wtable(q, S); }
    R.vis[n] = Vis(lx, min(x2, R.vw - 1), S, xs, st, gzt - R.eyez, pa, tb, (fl >> 26u) & 3, G.mo[t].x, G.mo[t].y, G.mo[t].z, gzt, i >> u32(R.det), 0, 0);
  }
}
fn subsector(n: i32) {
  let s = G.ss[n].sec; fpl = -1; cpl = -1; let fh = G.sec[s].floorh; let ch = G.sec[s].ceilh;
  if (fh < R.eyez) { fpl = findplane(fh, G.sec[s].floorpic, G.sec[s].light); }
  if (ch > R.eyez || G.sec[s].ceilpic == G.skyflat) { cpl = findplane(ch, G.sec[s].ceilpic, G.sec[s].light); }
  if (R.secdone[s] != R.stamp) { R.secdone[s] = R.stamp; things(s); }
  for (var i = 0; i < G.ss[n].num; i++) { piece(G.ss[n].first + i); }
  if (R.areas > 32) { fail(63, R.areas); }
}
fn weapon(p: i32) {
  let body = G.pl[p].mo; let q = clamp(lstep(G.sec[G.mo[body].sec].light), 0, 15); let inv = G.pl[p].powers[PW_INVIS];
  for (var k = 0; k < 2; k++) {
    let s = G.pl[p].psp[k].st; if (s <= 0) { continue; }
    let sp_ = G.states[s].sprite; let fr = G.states[s].frame & 0x7fff; if (sp_ < 0 || sp_ >= NSPR || fr >= G.sprdefs[sp_].num) { fail(64, s); return; }
    let f = G.sprdefs[sp_].first + fr; let pa = lpos(G.sprframes[f].lump[0]); let flip = (G.sprframes[f].flip & 1) != 0; let w = ws(pa);
    let a = FU * R.vw / 320; let i = FU * 320 / R.vw; let cf = R.cx << 16u;
    var tx = G.pl[p].psp[k].sx - 160 * FU - (ws(pa + 4) << 16u); let x1 = (cf + fmul(tx, a)) >> 16u; if (x1 > R.vw) { continue; }
    tx += w << 16u; let x2 = ((cf + fmul(tx, a)) >> 16u) - 1; if (x2 < 0) { continue; }
    var st = select(0, (w << 16u) - 1, flip); let xs = select(i, -i, flip); let lx = max(x1, 0); if (lx > x1) { st += xs * (lx - x1); }
    var tb = 0; if (inv > 128 || (inv & 8) != 0) { tb = -1; } else if (R.fixedt != 0) { tb = R.fixedt; } else if ((G.states[s].frame & 0x8000) == 0) { tb = tabl(q, 160 * 47 / R.sw); }
    R.vis[R.nvis + R.npsp] = Vis(lx, min(x2, R.vw - 1), a << u32(R.det), xs, st, 100 * FU + FU / 2 - G.pl[p].psp[k].sy + (ws(pa + 6) << 16u), pa, tb, 0, 0, 0, 0, 0, i >> u32(R.det), 0, 0);
    R.npsp += 1;
  }
}
fn scene() {
  let p = G.displayp; let body = G.pl[p].mo; R.eyex = G.mo[body].x; R.eyey = G.mo[body].y; R.eyez = G.pl[p].viewz; R.eyea = G.mo[body].angle;
  R.extra = G.pl[p].extralight; R.fixedt = G.pl[p].fixedcm; R.stamp += 1; R.nds = 0; R.nvis = 0; R.npsp = 0; R.npl = 0; R.nwc = 0; R.nclip = 0; R.nremem = 0; R.areas = 2; R.nfuzz = 0;
  R.skytex = G.textrans[G.skytex];
  for (var i = 0; i < 320; i++) { U[i] = -1; L[i] = R.vh; shutc[i + 1] = i32(i >= R.vw); R.wchead[i] = -1; } shutc[0] = 1; shutc[321] = 1;
  if (G.numnodes == 0) { subsector(0); }
  else {
    var sp_ = 0; var n = G.numnodes - 1; var go = true;
    loop {
      if (go) {
        while ((n & 0x8000) == 0) {
          let k = nodeside(R.eyex, R.eyey, G.nd[n].x, G.nd[n].y, G.nd[n].dx, G.nd[n].dy);
          if (sp_ >= 1024) { fail(65, 0); return; } R.walk[sp_] = n * 2 + (k ^ 1); sp_ += 1; n = G.nd[n].kid[k];
        }
        subsector(n & 0x7fff); if (G.error != 0) { return; }
      }
      if (sp_ == 0) { break; } sp_ -= 1; let w = R.walk[sp_];
      go = boxseen(w >> 1u, w & 1); if (go) { n = G.nd[w >> 1u].kid[w & 1]; }
    }
  }
  if (R.nremem > 20480) { fail(66, R.nremem); return; }
  for (var i = 0; i < R.nvis; i++) { var j = i; let s = R.vis[i].scale; while (j > 0 && R.vis[R.order[j - 1]].scale > s) { R.order[j] = R.order[j - 1]; j -= 1; } R.order[j] = i; }
  weapon(p); for (var i = 0; i < R.npsp; i++) { R.order[R.nvis + i] = R.nvis + i; }
  for (var i = 0; i < R.nvis + R.npsp; i++) { if (R.vis[R.order[i]].table < 0) { R.vis[R.order[i]].p0 = R.nfuzz; R.nfuzz += 1; } }
}
fn meltstep() -> bool {
  var any = false;
  for (var i = 0; i < 160; i++) {
    let f = R.wy[i]; if (f < 0) { R.wy[i] = f + 1; any = true; } else if (f < 200) { R.wy[i] = min(200, f + select(8, f + 1, f < 16)); any = true; }
  }
  return any;
}
@compute @workgroup_size(1)
fn main() {
  R.on = 0; if (G.pc != DRAWPC || G.error != 0) { return; }
  let ph = G.phase; R.drawn = 0;
  if (G.wiping != 0) {
    var n = 1; if (R.seq != P.v[PV_SEQ]) { n = max(1, P.v[PV_CLOCK]); } else if (R.seq == P.v[PV_SEQ]) { return; }
    R.seq = P.v[PV_SEQ]; R.on = 2; R.wmoved = 0; for (var i = 0; i < n; i++) { if (meltstep()) { R.wmoved = 1; } } return;
  }
  R.on = 1; R.seq = P.v[PV_SEQ];
  if (G.needsize != 0) { G.needsize = 0; G.vsize = G.setvsize; G.detail = G.setdetail; G.borderdraw = 3; G.oldphase = -1; }
  let key = G.vsize * 2 + G.detail + 100; if (R.key != key) { R.key = key; setup(); }
  R.melt = i32(ph != G.lastvphase || G.wipe != 0); G.wipe = 0; R.fzpass = 0;
  R.view = i32(ph == 0 && G.amactive == 0 && G.gametic != 0);
  if (R.view != 0) { scene(); }
}
