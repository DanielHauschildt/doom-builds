const MF_dropped: i32 = 131072;
const MF_not_in_blockmap: i32 = 16;
const MF_not_in_sector_list: i32 = 8;
const MF_pickup: i32 = 1;
const MT_invulnerability: i32 = 56;
const MT_partial_invisibility: i32 = 58;
const NSTATES: i32 = 967;
const NTYPES: i32 = 137;
const T_ATAN: i32 = 14336;
const T_CHARS: i32 = 31097;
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
var<private> q: i32; var<private> at0: i32;
fn r1() -> i32 { q += 1; return wb(q - 1); }
fn r2() -> i32 { q += 2; return ws(q - 2); }
fn r4() -> i32 { q += 4; return wi(q - 4); }
fn align() { q = at0 + ((q - at0 + 3) & ~3); }
fn add(t: i32) { let l = G.thtail; G.thn[t] = 0; G.thp[t] = l; if (l != 0) { G.thn[l] = t; } else { G.thhead = t; } G.thtail = t; }
fn side(s: i32) { if (s < 0) { return; } G.sd[s].xoff = r2() << 16u; G.sd[s].yoff = r2() << 16u; G.sd[s].top = r2(); G.sd[s].bot = r2(); G.sd[s].mid = r2(); usetex(G.sd[s].top); usetex(G.sd[s].bot); usetex(G.sd[s].mid); }
fn usetex(t: i32) { if (t < 0 || t >= G.numtex) { fail(82, t); } }
@compute @workgroup_size(1)
fn main() {
  if (G.pc != UNSAVEPC || G.error != 0) { return; }
  at0 = P.v[PV_SAVEOFF]; q = at0 + 50;
  for (var t = G.thhead; t != 0; t = G.thn[t]) {
    if (t >= MAXMO) { continue; } let m = G.mo[t]; if (m.gone != 0) { continue; }
    if ((m.flags & MF_pickup) != 0 && (m.flags & MF_dropped) == 0 && m.typ != MT_invulnerability && m.typ != MT_partial_invisibility) {
      let h = G.itqhead; G.itq[h] = MapThing(m.spx, m.spy, m.spang, m.sptype, m.spopts); G.itqtime[h] = G.leveltime;
      G.itqhead = (h + 1) & 127; if (G.itqhead == G.itqtail) { G.itqtail = (G.itqtail + 1) & 127; }
    }
  }
  G.thhead = 0; G.thtail = 0; G.moalloc = 0; G.mvalloc = 0; G.bodyq = 0; G.sqn = 0;
  for (var i = 0; i < MAXMO; i++) { G.mo[i].gone = 2; } for (var i = 0; i < MAXMV; i++) { G.mv[i].gone = 2; }
  for (var i = 0; i < G.bmapw * G.bmaph; i++) { G.blk[i] = 0; } for (var i = 0; i < 30; i++) { G.activeceil[i] = 0; G.activeplat[i] = 0; }
  for (var p = 0; p < 4; p++) {
    if (G.pl[p].ingame == 0) { continue; } align(); q += 4; G.pl[p].pst = r4(); G.pl[p].fwd = (r1() << 24u) >> 24u; G.pl[p].side = (r1() << 24u) >> 24u; G.pl[p].turn = r2(); q += 3; G.pl[p].buttons = r1();
    G.pl[p].viewz = r4(); G.pl[p].viewheight = r4(); G.pl[p].dvh = r4(); G.pl[p].bob = r4(); G.pl[p].health = r4(); G.pl[p].armorpts = r4(); G.pl[p].armortype = r4();
    for (var i = 0; i < 6; i++) { G.pl[p].powers[i] = r4(); } for (var i = 0; i < 6; i++) { G.pl[p].cards[i] = r4(); } G.pl[p].backpack = r4(); for (var i = 0; i < 4; i++) { G.pl[p].frags[i] = r4(); }
    G.pl[p].ready = r4(); G.pl[p].pending = r4(); for (var i = 0; i < 9; i++) { G.pl[p].owned[i] = r4(); } for (var i = 0; i < 4; i++) { G.pl[p].ammo[i] = r4(); } for (var i = 0; i < 4; i++) { G.pl[p].maxammo[i] = r4(); }
    G.pl[p].attackdown = r4(); G.pl[p].usedown = r4(); G.pl[p].cheats = r4(); G.pl[p].refire = r4(); G.pl[p].kills = r4(); G.pl[p].items = r4(); G.pl[p].secrets = r4(); q += 4;
    G.pl[p].damagecount = r4(); G.pl[p].bonuscount = r4(); q += 4; G.pl[p].extralight = r4(); G.pl[p].fixedcm = r4(); G.pl[p].colormap = r4();
    for (var i = 0; i < 2; i++) { G.pl[p].psp[i].st = r4(); G.pl[p].psp[i].tics = r4(); G.pl[p].psp[i].sx = r4(); G.pl[p].psp[i].sy = r4(); } G.pl[p].didsecret = r4();
    G.pl[p].mo = 0; G.pl[p].attacker = 0; G.pl[p].msg = -1;
  }
  for (var i = 0; i < G.numsectors; i++) {
    G.sec[i].floorh = r2() << 16u; G.sec[i].ceilh = r2() << 16u; G.sec[i].floorpic = r2(); G.sec[i].ceilpic = r2(); G.sec[i].light = r2(); G.sec[i].special = r2(); G.sec[i].tag = r2();
    G.sec[i].mover = 0; G.sec[i].heard = 0; G.sec[i].noise = 0; G.sec[i].things = 0;
  }
  for (var i = 0; i < G.numlines; i++) { G.ln[i].flags = r2(); G.ln[i].special = r2(); G.ln[i].tag = r2(); side(G.ln[i].side0); side(G.ln[i].side1); }
  let fin = at0 + P.v[PV_SAVELEN];
  for (var m = 1; ; m++) {
    let k = r1(); if (k == 0) { break; } if (k != 1 || q >= fin || m >= MAXMO - 8) { fail(81, k); break; } align();
    var o: Mobj; q += 12; o.x = r4(); o.y = r4(); o.z = r4(); q += 8; o.angle = r4(); o.sprite = r4(); o.frame = r4(); q += 20; o.radius = r4(); o.height = r4(); o.momx = r4(); o.momy = r4(); o.momz = r4(); q += 4;
    o.typ = r4(); q += 4; o.tics = r4(); o.st = r4(); o.flags = r4(); o.health = r4(); o.movedir = r4(); o.movecount = r4(); q += 4; o.reaction = r4(); o.threshold = r4(); o.player = r4() - 1; o.lastlook = r4();
    o.spx = r2(); o.spy = r2(); o.spang = r2(); o.sptype = r2(); o.spopts = r2(); q += 4;
    if (o.typ < 0 || o.typ >= NTYPES || o.st < 0 || o.st >= NSTATES || o.player > 3) { fail(83, m); break; }
    if (o.player >= 0) { G.pl[o.player].mo = m; }
    o.subsec = ptss(o.x, o.y); let s = G.ss[o.subsec].sec; o.sec = s; o.floorz = G.sec[s].floorh; o.ceilingz = G.sec[s].ceilh;
    if ((o.flags & MF_not_in_sector_list) == 0) { let h = G.sec[s].things; o.snext = h; if (h != 0) { G.mo[h].sprev = m; } G.sec[s].things = m; }
    if ((o.flags & MF_not_in_blockmap) == 0) {
      let bx = (o.x - G.bmapx) >> 23u; let by = (o.y - G.bmapy) >> 23u;
      if (bx >= 0 && by >= 0 && bx < G.bmapw && by < G.bmaph) { let c = by * G.bmapw + bx; let h = G.blk[c]; o.bnext = h; if (h != 0) { G.mo[h].bprev = m; } G.blk[c] = m; }
    }
    G.mo[m] = o; add(m); G.moalloc = m;
  }
  var nc = 0; var np = 0;
  for (var i = 1; G.error == 0; i++) {
    let k = r1(); if (k == 7) { break; } if (k > 7 || q >= fin || i >= MAXMV) { fail(81, k); break; } align();
    var m = Mover(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0); q += 8; let run = r4();
    switch (k) {
      case 0: { m.kind = 3; m.typ = r4(); m.sec = r4(); m.low = r4(); m.dest = r4(); m.speed = r4(); m.crush = r4(); m.dir = r4(); m.tag = r4(); m.olddir = r4(); m.paused = i32(run == 0); if (nc < 30) { m.slot = nc; G.activeceil[nc] = i; nc += 1; } }
      case 1: { m.kind = 1; m.typ = r4(); m.sec = r4(); m.dest = r4(); m.speed = r4(); m.dir = r4(); m.wait = r4(); m.count = r4(); }
      case 2: { m.kind = 2; m.typ = r4(); m.crush = r4(); m.sec = r4(); m.dir = r4(); m.newspecial = r4(); m.newpic = r2(); m.dest = r4(); m.speed = r4(); }
      case 3: { m.kind = 4; m.sec = r4(); m.speed = r4(); m.low = r4(); m.dest = r4(); m.wait = r4(); m.count = r4(); m.dir = r4(); m.olddir = r4(); m.crush = r4(); m.tag = r4(); m.typ = r4(); m.paused = i32(run == 0); if (np < 30) { m.slot = np; G.activeplat[np] = i; np += 1; } else { fail(84, 0); } }
      case 4: { m.kind = 5; m.sec = r4(); m.count = r4(); m.dest = r4(); m.low = r4(); m.wait = r4(); m.olddir = r4(); }
      case 5: { m.kind = 6; m.sec = r4(); m.count = r4(); m.low = r4(); m.dest = r4(); m.wait = r4(); m.olddir = r4(); }
      default: { m.kind = 7; m.sec = r4(); m.low = r4(); m.dest = r4(); m.dir = r4(); }
    }
    if (m.sec < 0 || m.sec >= G.numsectors) { fail(83, m.sec); break; }
    if (m.kind <= 4) { G.sec[m.sec].mover = MAXMO + i; }
    G.mv[i] = m; add(MAXMO + i); G.mvalloc = i;
  }
  if (r1() != 0x1D) { fail(81, 0x1D); }
  G.st_first = 1; O[2] = u32(G.error); O[3] = u32(G.errarg);
  G.pc = G.stk[G.sp - 1]; G.sp -= 1;
}
