const T_SINE = 20480;
const T_ATAN = 30720;
const T_STATES = 33025;
const T_THINGS = 40761;
const T_SPRNAME = 44448;
const NSWITCH = 40;
const T_SWITCH = 44586;
const NANIM = 22;
const T_ANIM = 44786;
const NTEXT = 308;
const T_TEXT = 44896;
const T_TEXTMAX = 24576;
const TEXTBYTES = 16436;
const T_TEXTB = 46436;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const N_C0 = 12;
const G_CHEATCODE = 16;
const G_ATLAS = 253;
const G_SPR1 = 254;
const G_SPR0 = 255;
const G_FATAL = 256;
const G_FLAT0 = 257;
const G_NUMLUMPS = 258;
const G_NUMTEX = 259;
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
const G_INIT = 275;
const G_EDITION = 295;
const G_TEXTTOP = 301;
const G_NODEH = 302;
const G_SKYFLAT = 303;
const G_NUMSW = 304;
const G_LI = 305;
const G_SPRN = 306;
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

// Once at the start: WAD directory, textures, sprites, animations, switches, the patch in the DEHACKED lump.
fn n8(p: i32) -> vec2<i32> { return name8(wi(p), wi(p + 4)); }
fn lumpc(a: i32, b: i32) -> i32 { return lump(vec2(a, b)); }
fn add_textures(l: i32) {
  let p = lpos(l); let n = wi(p);
  for (var i = 0; i < n; i++) {
    let q = p + wi(p + 4 + 4 * i); let k = g[G_NUMTEX]; let t = TEXB + k * 8;
    let nm = n8(q); let w = ws(q + 12); let h = ws(q + 14);
    g[t] = nm.x; g[t + 1] = nm.y; g[t + 2] = w; g[t + 3] = h; g[t + 4] = ws(q + 20); g[t + 5] = q; g[t + 6] = g[G_ATLAS];
    var m = 1; while (m * 2 <= w) { m *= 2; }
    g[t + 7] = m - 1; g[G_ATLAS] += w * h;
    var s = hash8(nm) & 4095; var dup = false;
    while (g[THASH + s] != 0) { let o = g[THASH + s] - 1; if (g[TEXB + o * 8] == nm.x && g[TEXB + o * 8 + 1] == nm.y) { dup = true; break; } s = (s + 1) & 4095; }
    if (!dup) { g[THASH + s] = k + 1; }
    g[G_NUMTEX] = k + 1;
  }
}
// ---- patch
var<private> dp: i32; var<private> de: i32; var<private> ln: i32;   // place, end, length of the line in LEVSCR
fn lc(i: i32) -> i32 { if (i < ln) { return g[LEVSCR + i]; } return 0; }
fn isws(c: i32) -> bool { return c == 32 || (c >= 9 && c <= 13); }
fn readline(text: bool) {
  ln = 0; var skip = false;
  while (dp < de) {
    let c = wb(dp); dp++;
    if (c == 10) { break; }
    if (c == 0 || (c == 13 && dp < de && wb(dp) == 10)) { continue; }
    if (skip && isws(c)) { continue; }
    skip = false;
    if (text && c == 92) {
      var d = 0; if (dp < de) { d = wb(dp); dp++; }
      if (d == 13 && dp < de && wb(dp) == 10) { d = 10; dp++; }
      if (d == 10) { skip = true; continue; }
      g[LEVSCR + ln] = select(d, 10, d == 110); ln++; continue;
    }
    if (ln < 8000) { g[LEVSCR + ln] = c; ln++; }
  }
}
// compares the part a..b of the line with a word given as up to four packed numbers of 4 small letters
fn iseq(a: i32, b: i32, w: vec4<i32>) -> bool {
  for (var i = 0; i < 17; i++) {
    var c = 0; if (a + i < b) { c = lc(a + i); if (c >= 65 && c <= 90) { c += 32; } }
    var d = 0; if (i < 16) { d = (w[i / 4] >> (u32(i & 3) * 8u)) & 255; }
    if (c != d) { return false; } if (d == 0) { return true; }
  }
  return true;
}
fn num(a: i32) -> i32 {
  var i = a; var s = 1; var v = 0; while (isws(lc(i))) { i++; }
  if (lc(i) == 45) { s = -1; i++; } else if (lc(i) == 43) { i++; }
  while (lc(i) >= 48 && lc(i) <= 57) { v = v * 10 + lc(i) - 48; i++; }
  return v * s;
}
fn textb(p: i32) -> i32 { return (g[T_TEXTB + (p >> 2u)] >> (u32(p & 3) * 8u)) & 255; }
fn patch_text(a: i32, b: i32, va: i32, vb: i32) {
  for (var t = 0; t < NTEXT; t++) {
    let r = T_TEXT + t * 5; if (g[r + 3] != b - a || b == a) { continue; }
    var ok = true; for (var i = 0; i < b - a; i++) { if (textb(g[r + 2] + i) != lc(a + i)) { ok = false; break; } }
    if (!ok) { continue; }
    let o = g[G_TEXTTOP]; g[G_TEXTTOP] = o + vb - va;
    if (g[G_TEXTTOP] > TEXTBYTES + T_TEXTMAX) { return; }
    for (var i = 0; i < vb - va; i++) { let p = o + i; let s = u32(p & 3) * 8u; let w = T_TEXTB + (p >> 2u); g[w] = (g[w] & ~(255 << s)) | (lc(va + i) << s); }
    for (var u = 0; u < NTEXT; u++) { if (g[T_TEXT + u * 5 + 4] == g[r + 4]) { g[T_TEXT + u * 5] = o; g[T_TEXT + u * 5 + 1] = vb - va; } }
    return;
  }
}
fn patch_cheat(a: i32, b: i32, va: i32, vb: i32) {   // codes: 16 places of 12 letters each, see input.wgsl
  var k = -1;
  if (iseq(a, b, vec4(0x6e616863, 0x6d206567, 0x63697375, 0))) { k = 3; }        // change music
  if (iseq(a, b, vec4(0x69616863, 0x7761736e, 0, 0))) { k = 12; }                 // chainsaw
  if (iseq(a, b, vec4(0x20646f67, 0x65646f6d, 0, 0))) { k = 0; }                  // god mode
  if (iseq(a, b, vec4(0x6f6d6d61, 0x6b202620, 0x00737965, 0))) { k = 2; }         // ammo & keys
  if (iseq(a, b, vec4(0x6f6d6d61, 0, 0, 0))) { k = 1; }
  if (iseq(a, b, vec4(0x63206f6e, 0x7070696c, 0x20676e69, 0x00000031))) { k = 4; } // no clipping 1
  if (iseq(a, b, vec4(0x63206f6e, 0x7070696c, 0x20676e69, 0x00000032))) { k = 14; }
  if (k >= 0) {
    let c = g_cheats() + k * 12; let len = g[c + 11]; var n = 0;
    for (var i = 0; i < 11; i++) { if (i < len && va + i < vb && lc(va + i) != 255) { if (n == i) { g[c + i] = lc(va + i); n++; } } else { g[c + i] = 0; } }
  }
}
fn g_cheats() -> i32 { return G_CHEATCODE; }
fn apply_patch() {
  let l = lumpc(0x41484544, 0x44454b43);
  if (l < 0 || lumpc(0x45455246, 0x4d4f4f44) < 0 || g[G_NODEH] != 0) { return; }
  dp = lpos(l); de = dp + lsize(l); g[G_TEXTTOP] = TEXTBYTES;
  readline(false);
  if (!(ln >= 24 && lc(0) == 80 && lc(11) == 102)) { return; }                    // "Patch File for DeHackEd v"
  var block = 0; var num0 = -1; var ext = false;
  while (dp < de) {
    readline(block == 2);
    var a = 0; while (a < ln && isws(lc(a))) { a++; }
    if (lc(a) == 35) { for (var i = a; i < ln; i++) { if (lc(i) == 42 && lc(i + 1) == 97 && lc(i + 2) == 108 && lc(i + 7) == 101) { ext = true; } } continue; }
    if (a >= ln) { block = 0; continue; }
    var e = -1; for (var i = a; i < ln; i++) { if (lc(i) == 61) { e = i; break; } }
    if (block == 0) {
      var w = a; while (w < ln && !isws(lc(w))) { w++; }
      if (iseq(a, w, vec4(0x6d617266, 0x65, 0, 0))) { block = 1; num0 = num(w); if (lc(a) != 70 || lc(a + 1) != 114 || num0 < 0 || num0 > 966) { num0 = -1; } if (w >= ln) { num0 = -1; } }
      else if (iseq(a, w, vec4(0x7274735b, 0x73676e69, 0x5d, 0))) { if (ext) { block = 2; } }
      else if (iseq(a, w, vec4(0x61656863, 0x74, 0, 0))) { block = 3; }
      else if (iseq(a, w, vec4(0x6e696874, 0x67, 0, 0)) || iseq(a, w, vec4(0x70616577, 0x6e6f, 0, 0)) || iseq(a, w, vec4(0x6f6d6d61, 0, 0, 0)) || iseq(a, w, vec4(0x6373696d, 0, 0, 0))
        || iseq(a, w, vec4(0x6e756f73, 0x64, 0, 0)) || iseq(a, w, vec4(0x74786574, 0, 0, 0)) || iseq(a, w, vec4(0x6e696f70, 0x726574, 0, 0))) { block = 4; }
      continue;
    }
    if (e < 0) { continue; }
    var b = e; while (b > a && isws(lc(b - 1))) { b--; }
    var va = e + 1; while (va < ln && isws(lc(va))) { va++; }
    var vb = ln; while (vb > va && isws(lc(vb - 1))) { vb--; }
    if (block == 1 && num0 >= 0 && num0 < 966) {
      let s = T_STATES + num0 * 8; let v = num(va);
      if (iseq(a, b, vec4(0x69727073, 0x6e206574, 0x65626d75, 0x72))) { g[s] = v; }
      if (iseq(a, b, vec4(0x69727073, 0x73206574, 0x756e6275, 0x7265626d))) { g[s + 1] = v; }
      if (iseq(a, b, vec4(0x61727564, 0x6e6f6974, 0, 0))) { g[s + 2] = v; }
      if (iseq(a, b, vec4(0x7478656e, 0x61726620, 0x656d, 0))) { g[s + 4] = v; }
      if (iseq(a, b, vec4(0x6e6b6e75, 0x206e776f, 0x31, 0))) { g[s + 5] = v; }
      if (iseq(a, b, vec4(0x6e6b6e75, 0x206e776f, 0x32, 0))) { g[s + 6] = v; }
    }
    if (block == 2) { patch_text(a, b, va, vb); }
    if (block == 3) { patch_cheat(a, b, va, vb); }
  }
}
fn setcheat(k: i32, a: vec3<i32>, n: i32) { for (var i = 0; i < 11; i++) { g[G_CHEATCODE + k * 12 + i] = (a[i / 4] >> (u32(i & 3) * 8u)) & 255; } g[G_CHEATCODE + k * 12 + 11] = n; }

@compute @workgroup_size(1) fn main() {
  let stage = g[G_INIT];
  if (stage == 0) {
    let n = min(wi(4), MAXLUMP); let o = wi(8); g[G_NUMLUMPS] = n;
    for (var i = 0; i < n; i++) {
      let p = o + i * 16; let nm = n8(p + 8); let d = DIRB + i * 4;
      g[d] = nm.x; g[d + 1] = nm.y; g[d + 2] = wi(p); g[d + 3] = wi(p + 4);
      var h = hash8(nm) & 16383;                 // the last lump with a name wins
      while (g[LHASH + h] != 0) { let k = g[LHASH + h] - 1; if (g[DIRB + k * 4] == nm.x && g[DIRB + k * 4 + 1] == nm.y) { break; } h = (h + 1) & 16383; }
      g[LHASH + h] = i + 1;
    }
    g[G_INIT] = 1; return;
  }
  if (stage == 1) {
    // edition: 0 shareware 1 registered 2 retail 3 Doom II; by the first of MAP01 and E1M1
    let m1 = lumpc(0x3050414d, 0x31); let e1 = lumpc(0x314d3145, 0);
    g[G_EDITION] = select(select(0, 1, lumpc(0x314d3345, 0) > 0), 2, lumpc(0x314d3445, 0) > 0);
    if (m1 >= 0 && (e1 < 0 || m1 < e1)) { g[G_EDITION] = 3; }
    if (m1 < 0 && e1 < 0) { g[G_FATAL] = 1; }
    g[G_FLAT0] = lumpc(0x54535f46, 0x545241) + 1; g[G_SPR0] = lumpc(0x54535f53, 0x545241) + 1; g[G_SPR1] = lumpc(0x4e455f53, 0x44);
    g[G_SKYFLAT] = lumpc(0x4b535f46, 0x3159) - g[G_FLAT0];
    let pn = lpos(lumpc(0x4d414e50, 0x5345)); let np = wi(pn);
    for (var i = 0; i < np; i++) { g[PNB + i] = lump(n8(pn + 4 + i * 8)); }
    add_textures(lumpc(0x54584554, 0x31455255)); let t2 = lumpc(0x54584554, 0x32455255); if (t2 >= 0) { add_textures(t2); }
    for (var i = 0; i < NANIM; i++) {
      let a = T_ANIM + i * 5; let o = ANIMB + i * 3; let f = vec2(g[a + 1], g[a + 2]); let l = vec2(g[a + 3], g[a + 4]);
      var p0 = 0; var p1 = 0;
      if (g[a] == 1) { p0 = lump(f); p1 = lump(l); if (p0 < 0) { g[o + 2] = 0; continue; } p0 -= g[G_FLAT0]; p1 -= g[G_FLAT0]; }
      else { p0 = texnum(f); p1 = texnum(l); if (p0 == 0 || p1 == 0) { g[o + 2] = 0; continue; } }
      g[o] = g[a]; g[o + 1] = p0; g[o + 2] = p1 - p0 + 1;
    }
    var ns = 0; let lvl = select(select(1, 2, g[G_EDITION] > 0), 3, g[G_EDITION] == 3);
    for (var i = 0; i < NSWITCH; i++) { let a = T_SWITCH + i * 5; if (g[a + 4] <= lvl) { g[SWB + ns] = texnum(vec2(g[a], g[a + 1])); g[SWB + ns + 1] = texnum(vec2(g[a + 2], g[a + 3])); ns += 2; } }
    g[G_NUMSW] = ns; g[G_INIT] = 2; g[G_LI] = 0; return;
  }
  if (stage == 2) {          // sprites
    var fr: array<i32, 270>;
    for (var n = 0; n < 12; n++) {
      let s = g[G_LI]; if (s >= 138) { g[G_INIT] = 3; return; }
      for (var i = 0; i < 270; i++) { fr[i] = -1; }
      var mx = -1; let nm = g[T_SPRNAME + s];
      for (var l = g[G_SPR0]; l < g[G_SPR1]; l++) {
        if (g[DIRB + l * 4] != nm) { continue; }
        let v = g[DIRB + l * 4 + 1];
        for (var k = 0u; k < 2u; k++) {
          let f = ((v >> (k * 16u)) & 255) - 65; let r = ((v >> (k * 16u + 8u)) & 255) - 48;
          if (f < 0 || f > 28 || r < 0 || r > 8) { break; }
          mx = max(mx, f); let val = l | (i32(k) << 16u);
          if (r == 0) { fr[f * 9] = 0; for (var j = 1; j < 9; j++) { fr[f * 9 + j] = val; } } else { fr[f * 9] = 1; fr[f * 9 + r] = val; }
        }
      }
      g[SPRB + s * 2] = g[G_SPRN]; g[SPRB + s * 2 + 1] = mx + 1;
      for (var i = 0; i < (mx + 1) * 9; i++) { g[SPRF + g[G_SPRN] * 9 + i] = fr[i]; }
      g[G_SPRN] += mx + 1; g[G_LI] = s + 1;
    }
    return;
  }
  if (stage == 3) {
    setcheat(0, vec3(0x71646469, 0x64, 0), 5); setcheat(1, vec3(0x61666469, 0, 0), 4); setcheat(2, vec3(0x666b6469, 0x61, 0), 5);
    setcheat(3, vec3(0x756d6469, 0x73, 0), 5); setcheat(4, vec3(0x70736469, 0x6f707369, 0x64), 10);
    setcheat(5, vec3(0x65626469, 0x646c6f68, 0x76), 9); setcheat(6, vec3(0x65626469, 0x646c6f68, 0x73), 9); setcheat(7, vec3(0x65626469, 0x646c6f68, 0x69), 9);
    setcheat(8, vec3(0x65626469, 0x646c6f68, 0x72), 9); setcheat(9, vec3(0x65626469, 0x646c6f68, 0x61), 9); setcheat(10, vec3(0x65626469, 0x646c6f68, 0x6c), 9);
    setcheat(11, vec3(0x65626469, 0x646c6f68, 0), 8); setcheat(12, vec3(0x68636469, 0x6570706f, 0x7372), 10); setcheat(13, vec3(0x796d6469, 0x736f70, 0), 7);
    setcheat(14, vec3(0x6c636469, 0x7069, 0), 6); setcheat(15, vec3(0x6c636469, 0x7665, 0), 6);
    apply_patch();
    g[G_INIT] = 4;
  }
}
