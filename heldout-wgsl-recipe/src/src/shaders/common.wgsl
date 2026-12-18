// common.wgsl — shared declarations: buffers, structs, fixed-point math, tables, random numbers, WAD access.
// Everything here is used by all modules (sim, render, ui, sound).

const FRACBITS: u32 = 16u;
const FRACUNIT: i32 = 65536;
const MAXINT: i32 = 2147483647;
const MININT: i32 = -2147483648;
const ANG45: u32 = 0x20000000u;
const ANG90: u32 = 0x40000000u;
const ANG180: u32 = 0x80000000u;
const ANG270: u32 = 0xC0000000u;
const ANGLETOFINESHIFT: u32 = 19u;
const FINEMASK: i32 = 8191;

// capacities
const MAXMOBJ: i32 = 65536;
const MAXMOVER: i32 = 8192;
const MAXSECTORS: i32 = 4096;
const MAXLINES: i32 = 16384;
const MAXSIDES: i32 = 24576;
const MAXVERTEXES: i32 = 16384;
const MAXSEGS: i32 = 32768;
const MAXSUBSECTORS: i32 = 16384;
const MAXNODES: i32 = 16384;
const MAXSPECHIT: i32 = 1024;
const MAXINTERCEPTS: i32 = 8192;

// aux map array (MA) layout, in i32 words
const MA_BMAP: i32 = 0;            // blockmap lump, sign-extended 16-bit values (max 262144 entries)
const MA_BLOCKLINKS: i32 = 262144; // head object per cell (max 131072 cells)
const MA_LINEBUF: i32 = 393216;    // sector line lists (max 65536)
const MA_REJECT: i32 = 458752;     // reject bytes, one per word? no: packed 4 per word (max 1M bytes -> 262144 words)
const MA_SIZE: i32 = 720896;

struct Mobj {
  x: i32, y: i32, z: i32,
  snext: i32, sprev: i32, bnext: i32, bprev: i32,
  angle: u32,
  sprite: i32, frame: i32,
  subsector: i32,
  floorz: i32, ceilingz: i32,
  radius: i32, height: i32,
  momx: i32, momy: i32, momz: i32,
  validcount: i32,
  mtype: i32, tics: i32, state: i32, flags: i32, health: i32,
  movedir: i32, movecount: i32, targ: i32, reactiontime: i32, threshold: i32,
  player: i32,      // -1 none, else player number
  lastlook: i32,
  sp_x: i32, sp_y: i32, sp_angle: i32, sp_type: i32, sp_options: i32,
  tracer: i32,
  removed: i32,     // 1 once removed
  blockcell: i32,   // cell number it is linked in, -1 none
  tnext: i32, tprev: i32, // thinker list (unified ids)
  sndorg: i32,      // unused padding
}

// movers (doors, floors, ceilings, lifts, lights). Field use depends on kind.
const TK_NONE: i32 = 0;
const TK_CEILING: i32 = 1;
const TK_DOOR: i32 = 2;
const TK_FLOOR: i32 = 3;
const TK_PLAT: i32 = 4;
const TK_FLASH: i32 = 5;   // broken light
const TK_STROBE: i32 = 6;
const TK_GLOW: i32 = 7;
const TK_FIRE: i32 = 8;    // fire flicker
struct Mover {
  kind: i32, removed: i32, tnext: i32, tprev: i32,
  sector: i32, mtype: i32, speed: i32, crush: i32,
  direction: i32, olddirection: i32, tag: i32,
  topheight: i32, bottomheight: i32,      // ceiling: top/bottom; door: topheight; floor: floordestheight in topheight
  topwait: i32, topcountdown: i32,        // door wait / remaining wait; plat wait / count
  newspecial: i32, texture: i32,           // floor
  low: i32, high: i32, status: i32, oldstatus: i32, // plat
  count: i32, minlight: i32, maxlight: i32, darktime: i32, brighttime: i32, // lights
  inlist: i32, pad: i32,
}

struct Psp { state: i32, tics: i32, sx: i32, sy: i32 }

struct Player {
  mo: i32, playerstate: i32,
  cmd_forward: i32, cmd_side: i32, cmd_angleturn: i32, cmd_consistancy: i32, cmd_chatchar: i32, cmd_buttons: i32,
  viewz: i32, viewheight: i32, deltaviewheight: i32, bob: i32,
  health: i32, armorpoints: i32, armortype: i32,
  powers: array<i32, 6>,
  cards: array<i32, 6>,
  backpack: i32,
  frags: array<i32, 4>,
  readyweapon: i32, pendingweapon: i32,
  weaponowned: array<i32, 9>,
  ammo: array<i32, 4>,
  maxammo: array<i32, 4>,
  attackdown: i32, usedown: i32, cheats: i32, refire: i32,
  killcount: i32, itemcount: i32, secretcount: i32,
  message: i32,          // text id, -1 none, -2 dynamic text in G.dynmsg
  damagecount: i32, bonuscount: i32, attacker: i32,
  extralight: i32, fixedcolormap: i32, colormap: i32,
  psp: array<Psp, 2>,
  didsecret: i32,
  turbo_mark: i32,
  pad0: i32, pad1: i32,
}

struct Vertex { x: i32, y: i32 }
struct Sector {
  floorheight: i32, ceilingheight: i32, floorpic: i32, ceilingpic: i32,
  lightlevel: i32, special: i32, tag: i32,
  soundtraversed: i32, soundtarget: i32,
  blockbox: array<i32, 4>,   // top, bottom, left, right (cell rows/cols)
  soundorg_x: i32, soundorg_y: i32,
  validcount: i32, thinglist: i32, specialdata: i32,
  linecount: i32, lines: i32,   // index into MA_LINEBUF
  sndtraversed_tmp: i32, pad: i32,
}
struct Line {
  v1: i32, v2: i32, dx: i32, dy: i32, flags: i32, special: i32, tag: i32,
  side0: i32, side1: i32,
  bbox: array<i32, 4>,   // top, bottom, left, right
  slopetype: i32, frontsector: i32, backsector: i32, validcount: i32,
  pad0: i32,
}
struct Side { textureoffset: i32, rowoffset: i32, toptexture: i32, bottomtexture: i32, midtexture: i32, sector: i32 }
struct Seg { v1: i32, v2: i32, offset: i32, angle: u32, sidedef: i32, linedef: i32, frontsector: i32, backsector: i32 }
struct Subsector { numlines: i32, firstline: i32, sector: i32, pad: i32 }
struct Node { x: i32, y: i32, dx: i32, dy: i32, bbox: array<i32, 8>, children: array<i32, 2> }

// slope types
const ST_HORIZONTAL: i32 = 0;
const ST_VERTICAL: i32 = 1;
const ST_POSITIVE: i32 = 2;
const ST_NEGATIVE: i32 = 3;
// bbox indices
const BOXTOP: i32 = 0;
const BOXBOTTOM: i32 = 1;
const BOXLEFT: i32 = 2;
const BOXRIGHT: i32 = 3;
// line flags
const ML_BLOCKING: i32 = 1;
const ML_BLOCKMONSTERS: i32 = 2;
const ML_TWOSIDED: i32 = 4;
const ML_DONTPEGTOP: i32 = 8;
const ML_DONTPEGBOTTOM: i32 = 16;
const ML_SECRET: i32 = 32;
const ML_SOUNDBLOCK: i32 = 64;
const ML_DONTDRAW: i32 = 128;
const ML_MAPPED: i32 = 256;

struct LumpDir { filepos: u32, size: i32, name0: u32, name1: u32 }

@group(0) @binding(0) var<storage, read> wad: array<u32>;
@group(0) @binding(1) var<storage, read_write> D: array<i32>;      // data tables (tables.bin + runtime tables)
@group(0) @binding(2) var<storage, read_write> G: Globals;
@group(0) @binding(3) var<storage, read_write> mo: array<Mobj>;
@group(0) @binding(4) var<storage, read_write> mv: array<Mover>;
@group(0) @binding(5) var<storage, read_write> sectors: array<Sector>;
@group(0) @binding(6) var<storage, read_write> lines: array<Line>;
@group(0) @binding(7) var<storage, read_write> sides: array<Side>;
@group(0) @binding(8) var<storage, read_write> vertexes: array<Vertex>;
@group(0) @binding(9) var<storage, read_write> segs: array<Seg>;
@group(0) @binding(10) var<storage, read_write> subsectors: array<Subsector>;
@group(0) @binding(11) var<storage, read_write> nodes: array<Node>;
@group(0) @binding(12) var<storage, read_write> MA: array<i32>;     // blockmap, blocklinks, line lists, reject
@group(0) @binding(13) var<storage, read_write> R: array<i32>;      // render data (textures, flats, sprites, colormaps)
@group(0) @binding(14) var<storage, read_write> scr: array<u32>;    // screens: palette indices, one per word
@group(0) @binding(15) var<storage, read_write> io: IoBuf;
@group(0) @binding(16) var<storage, read> dir: array<LumpDir>;
@group(0) @binding(17) var<storage, read_write> U: array<i32>;      // ui/sound state, laid out by those modules

// ---------------------------------------------------------------- host interface
// io layout in 32-bit words (the host uses the same offsets, see main.rs)
struct IoBuf {
  now_step: i32, nevents: i32, realtime_ms: i32, flags_in: i32,       // 0..3
  args: array<i32, 60>,                                               // 4..63
  events: array<vec4<i32>, 512>,                                      // 64..2111: type, data1, data2, data3
  quit: i32, draw: i32, ntext: i32, nerr: i32,                        // 2112..2115
  freq: i32, flen: i32, fnamelen: i32, freq_arg: i32,                 // 2116..2119
  audio_n: i32, audio_rate: i32, music_cmd: i32, music_arg: i32,      // 2120..2123
  tics_run: i32, palette: i32, gamma: i32, frames: i32,               // 2124..2127
  text: array<u32, 8192>,                                             // 2128..10319 one char per word
  err: array<u32, 2048>,                                              // 10320..12367
  fname: array<u32, 64>,                                              // 12368..12431
  dbg: array<i32, 64>,                                                // 12432..12495
  audio: array<i32, 8192>,                                            // 12496..20687
  filebuf: array<u32, 262144>,                                        // 20688.. bytes packed 4 per word
}
const IO_OUT_WORDS: i32 = 20688;

// ---------------------------------------------------------------- fixed-point math
fn umul64(a: u32, b: u32) -> vec2<u32> {
  let al = a & 0xffffu; let ah = a >> 16u; let bl = b & 0xffffu; let bh = b >> 16u;
  let ll = al * bl; let lh = al * bh; let hl = ah * bl; let hh = ah * bh;
  let mid = (ll >> 16u) + (lh & 0xffffu) + (hl & 0xffffu);
  let lo = (ll & 0xffffu) | (mid << 16u);
  let hi = hh + (lh >> 16u) + (hl >> 16u) + (mid >> 16u);
  return vec2<u32>(lo, hi);
}
fn smul64(a: i32, b: i32) -> vec2<u32> {
  var r = umul64(bitcast<u32>(a), bitcast<u32>(b));
  if (a < 0) { r.y = r.y - bitcast<u32>(b); }
  if (b < 0) { r.y = r.y - bitcast<u32>(a); }
  return r;
}
fn FixedMul(a: i32, b: i32) -> i32 {
  // a = ah * 2^16 + al: (a * b) >> 16 = ah * b + al * bh + (al * bl) >> 16, all modulo 2^32
  let al = bitcast<u32>(a) & 0xffffu; let ah = a >> 16u;
  let bl = bitcast<u32>(b) & 0xffffu; let bh = b >> 16u;
  return ah * b + bitcast<i32>(al) * bh + bitcast<i32>((al * bl) >> 16u);
}
fn iabs(a: i32) -> i32 { if (a < 0) { return -a; } return a; }
// unsigned 64 / 32 -> low 32 bits of the quotient (restoring division)
// unsigned (hi:lo) / d where hi < d, so the quotient fits 32 bits (restoring division over the 32 low bits)
fn udiv64(hi_in: u32, lo_in: u32, d: u32) -> u32 {
  if (hi_in == 0u) { return lo_in / d; }
  var rem: u32 = hi_in; var q: u32 = 0u; var lo = lo_in;
  for (var i = 0; i < 32; i++) {
    let top = rem >> 31u;
    rem = (rem << 1u) | (lo >> 31u);
    lo = lo << 1u;
    q = q << 1u;
    if (top != 0u || rem >= d) { rem = rem - d; q = q | 1u; }
  }
  return q;
}
fn FixedDiv(a: i32, b: i32) -> i32 {
  if ((iabs(a) >> 14u) >= iabs(b)) {
    if ((a ^ b) < 0) { return MININT; }
    return MAXINT;
  }
  // (a << 16) / b exactly, truncated toward zero, low 32 bits kept
  let neg = (a < 0) != (b < 0);
  let ua = bitcast<u32>(select(a, -a, a < 0));   // magnitude (MININT stays 0x80000000 = 2^31)
  let ub = bitcast<u32>(select(b, -b, b < 0));
  let hi = ua >> 16u; let lo = ua << 16u;
  let q = udiv64(hi, lo, ub);
  if (neg) { return -bitcast<i32>(q); }
  return bitcast<i32>(q);
}
fn fdiv_trunc(a: i32, b: i32) -> i32 { return a / b; }   // WGSL i32 division truncates toward zero
fn imin(a: i32, b: i32) -> i32 { return min(a, b); }
fn imax(a: i32, b: i32) -> i32 { return max(a, b); }

// ---------------------------------------------------------------- tables
fn finesine(i: i32) -> i32 { return D[T_SINE + i]; }
fn finecosine(i: i32) -> i32 { return D[T_SINE + 2048 + i]; }
fn finetangent(i: i32) -> i32 { return D[T_TAN + i]; }
fn tantoangle(i: i32) -> u32 { return bitcast<u32>(D[T_ATAN + i]); }
fn fineidx(a: u32) -> i32 { return i32(a >> ANGLETOFINESHIFT); }

// state table accessors (mutable through patches)
fn st_sprite(s: i32) -> i32 { return D[T_STATES + s * 8]; }
fn st_frame(s: i32) -> i32 { return D[T_STATES + s * 8 + 1]; }
fn st_tics(s: i32) -> i32 { return D[T_STATES + s * 8 + 2]; }
fn st_action(s: i32) -> i32 { return D[T_STATES + s * 8 + 3]; }
fn st_next(s: i32) -> i32 { return D[T_STATES + s * 8 + 4]; }
fn st_misc1(s: i32) -> i32 { return D[T_STATES + s * 8 + 5]; }
fn st_misc2(s: i32) -> i32 { return D[T_STATES + s * 8 + 6]; }
fn info(t: i32, f: i32) -> i32 { return D[T_INFO + t * 24 + f]; }
fn weap(w: i32, f: i32) -> i32 { return D[T_WEAP + w * 6 + f]; }
const WI_AMMO: i32 = 0;
const WI_UP: i32 = 1;
const WI_DOWN: i32 = 2;
const WI_READY: i32 = 3;
const WI_ATK: i32 = 4;
const WI_FLASH: i32 = 5;

// ---------------------------------------------------------------- random numbers
fn P_Random() -> i32 {
  G.prndindex = (G.prndindex + 1) & 255;
  return D[T_RND + G.prndindex];
}
fn M_Random_raw() -> i32 {
  G.rndindex = (G.rndindex + 1) & 255;
  return D[T_RND + G.rndindex];
}
fn P_SubRandom() -> i32 { let a = P_Random(); return a - P_Random(); }

// ---------------------------------------------------------------- angles & distance
fn SlopeDiv(num: u32, den: u32) -> i32 {
  if (den < 512u) { return 2048; }
  let ans = (num << 3u) / (den >> 8u);
  if (ans <= 2048u) { return i32(ans); }
  return 2048;
}
fn PointToAngle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
  var x = x2 - x1; var y = y2 - y1;
  if (x == 0 && y == 0) { return 0u; }
  if (x >= 0) {
    if (y >= 0) {
      if (x > y) { return tantoangle(SlopeDiv(bitcast<u32>(y), bitcast<u32>(x))); }
      return ANG90 - 1u - tantoangle(SlopeDiv(bitcast<u32>(x), bitcast<u32>(y)));
    }
    y = -y;
    if (x > y) { return 0u - tantoangle(SlopeDiv(bitcast<u32>(y), bitcast<u32>(x))); }
    return ANG270 + tantoangle(SlopeDiv(bitcast<u32>(x), bitcast<u32>(y)));
  }
  x = -x;
  if (y >= 0) {
    if (x > y) { return ANG180 - 1u - tantoangle(SlopeDiv(bitcast<u32>(y), bitcast<u32>(x))); }
    return ANG90 + tantoangle(SlopeDiv(bitcast<u32>(x), bitcast<u32>(y)));
  }
  y = -y;
  if (x > y) { return ANG180 + tantoangle(SlopeDiv(bitcast<u32>(y), bitcast<u32>(x))); }
  return ANG270 - 1u - tantoangle(SlopeDiv(bitcast<u32>(x), bitcast<u32>(y)));
}
fn AproxDistance(dx_in: i32, dy_in: i32) -> i32 {
  let dx = iabs(dx_in); let dy = iabs(dy_in);
  if (dx < dy) { return dx + dy - (dx >> 1u); }
  return dx + dy - (dy >> 1u);
}

// ---------------------------------------------------------------- WAD access
fn wad_byte(o: u32) -> u32 { return (wad[o >> 2u] >> ((o & 3u) * 8u)) & 255u; }
fn wad_u16(o: u32) -> u32 { return wad_byte(o) | (wad_byte(o + 1u) << 8u); }
fn wad_s16(o: u32) -> i32 { return (bitcast<i32>(wad_u16(o) << 16u)) >> 16u; }
fn wad_u32(o: u32) -> u32 {
  if ((o & 3u) == 0u) { return wad[o >> 2u]; }
  return wad_byte(o) | (wad_byte(o + 1u) << 8u) | (wad_byte(o + 2u) << 16u) | (wad_byte(o + 3u) << 24u);
}
fn wad_s32(o: u32) -> i32 { return bitcast<i32>(wad_u32(o)); }
fn lump_pos(l: i32) -> u32 { return dir[l].filepos; }
fn lump_len(l: i32) -> i32 { return dir[l].size; }
fn upc(c: u32) -> u32 { if (c >= 97u && c <= 122u) { return c - 32u; } return c; }
fn upc4(w: u32) -> u32 {
  return upc(w & 255u) | (upc((w >> 8u) & 255u) << 8u) | (upc((w >> 16u) & 255u) << 16u) | (upc(w >> 24u) << 24u);
}
// names are compared up to 8 chars, a zero ends the name
fn norm_name(n0: u32, n1: u32) -> vec2<u32> {
  var a = upc4(n0); var b = upc4(n1);
  // cut at first zero byte
  var z = false;
  var ra = 0u; var rb = 0u;
  for (var i = 0u; i < 4u; i++) { let c = (a >> (i * 8u)) & 255u; if (c == 0u) { z = true; } if (!z) { ra = ra | (c << (i * 8u)); } }
  for (var i = 0u; i < 4u; i++) { let c = (b >> (i * 8u)) & 255u; if (c == 0u) { z = true; } if (!z) { rb = rb | (c << (i * 8u)); } }
  return vec2<u32>(ra, rb);
}
// last lump with this name, -1 if none
fn W_CheckNumForName(n0: u32, n1: u32) -> i32 {
  let n = norm_name(n0, n1);
  for (var i = G.numlumps - 1; i >= 0; i--) {
    let d = norm_name(dir[i].name0, dir[i].name1);
    if (d.x == n.x && d.y == n.y) { return i; }
  }
  return -1;
}
// pack up to 8 ascii chars given as array-less helpers
fn nm4(a: u32, b: u32, c: u32, d: u32) -> u32 { return a | (b << 8u) | (c << 16u) | (d << 24u); }

// ---------------------------------------------------------------- texts
// text t: chars at D[T_CHARS + G.txt_off[t]] ... (patched texts live after T_CHARS_END)
fn txt_off(t: i32) -> i32 { return D[T_TXT + t * 4]; }
fn txt_len(t: i32) -> i32 { return D[T_TXT + t * 4 + 1]; }
fn txt_char(t: i32, i: i32) -> i32 { return D[T_CHARS + D[T_TXT + t * 4] + i]; }
