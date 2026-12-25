const T_SINE = 20480;
const T_ATAN = 30720;
const T_RND = 32769;
const T_STATES = 33025;
const T_THINGS = 40761;
const sfx_itemup = 32;
const sfx_tink = 87;
const T_SNDPRI = 44121;
const T_SNDNAME = 44230;
const T_TEXT = 44896;
const T_TEXTB = 46436;
const M_X = 3;
const M_Y = 4;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const N_C0 = 12;
const P_MO = 2;
const P_POW = 35;
const P_MSG = 67;
const G_CHEATCODE = 16;
const G_CHEATPOS = 208;
const G_SQW = 243;
const G_CONSOLE = 250;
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
const G_INIT = 275;
const G_TICDONE = 276;
const G_LOADREQ = 277;
const G_LEVELNO = 278;
const G_SQH = 279;
const G_EPISODE = 293;
const G_MAP = 294;
const G_RND2 = 326;
const G_MINX = 349;
const G_MAXX = 350;
const G_MINY = 351;
const G_MAXY = 352;
const U_AX = 740;
const U_ASC = 741;
const U_AY = 742;
const U_AW = 743;
const U_AH = 744;
const U_AISC = 745;
const U_VALLMAP = 746;
const U_PW = 752;
const U_PH = 753;
const U_SLOTN = 754;
const U_MELTING = 755;
const U_PICS = 757;
const U_PICNO = 758;
const U_PICDRAWN = 759;
const U_PICTICS = 760;
const U_VBX = 761;
const U_VBY = 762;
const U_KNOWNEW = 763;
const U_KNOWNLEV = 764;
const U_KNOWNPL = 765;
const U_CAMRESET = 766;
const U_MELTNOW = 767;
const U_SFXV = 792;
const U_CHA = 805;
const U_CHB = 806;
const U_APANX = 810;
const U_APANY = 811;
const U_AZOOM = 812;
const U_AOX = 813;
const U_AOY = 814;
const U_AOW = 815;
const U_AMINS = 816;
const U_AFX = 817;
const U_AMARK = 818;
const U_AX1 = 861;
const U_AX0 = 862;
const U_AY1 = 863;
const U_AY0 = 864;
const U_AMAPNO = 865;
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

// Shared by input, the screen's tic and drawing: display draws, starting sounds (chapter 11), names and texts
fn rnd2() -> i32 { let i = (g[G_RND2] + 1) & 255; g[G_RND2] = i; return g[T_RND + i]; }
fn pofs(i: i32) -> i32 { return PL + i * PLS; }
fn nth(v: vec2<i32>, at: i32, d: i32) -> vec2<i32> { if (at < 4) { return vec2(v.x + (d << (u32(at) * 8u)), v.y); } return vec2(v.x, v.y + (d << (u32(at - 4) * 8u))); }
fn local() -> i32 { return pofs(g[G_CONSOLE]); }
// volume, direction, audible
fn hear(sx: i32, sy: i32, lx: i32, ly: i32, la: i32) -> vec3<i32> {
  let v0 = g[U_SFXV] * 8; let d = adist(lx - sx, ly - sy); let far = g[G_MAP] == 8;
  if (!far && d > 1200 * U) { return vec3(0, 0, 0); }
  let a = r2a(sx - lx, sy - ly); var an = a - la; if (u32(a) <= u32(la)) { an -= 1; }
  let dir = 128 - (mul(96 * U, fsin(an)) >> 16u);
  var v = v0;
  if (d >= 200 * U) { let n = (1200 * U - min(d, 1200 * U)) >> 16u; if (far) { v = 15 + (v0 - 15) * n / 1000; } else { v = v0 * n / 1000; } }
  return vec3(v, dir, select(0, 1, v > 0));
}
fn stop_src(src: i32) { for (var c = 0; c < 8; c++) { let q = CHN + c * 12; if (g[q + 1] != 0 && g[q] == src) { g[q + 1] = 0; return; } } }
fn start_sound(src: i32, id: i32, sx: i32, sy: i32, lx: i32, ly: i32, la: i32, listener: i32) {
  if (id < 1 || id > 108 || g[G_NODRAW] != 0) { return; }
  var r = vec3(g[U_SFXV] * 8, 128, 1);
  if (src != 0 && src != listener) { r = hear(sx, sy, lx, ly, la); if (sx == lx && sy == ly) { r.y = 128; } }
  if (r.z == 0) { return; }
  if (id != sfx_itemup && id != sfx_tink) { let x = rnd2(); }
  stop_src(src);
  var c = -1; for (var i = 0; i < 8; i++) { if (g[CHN + i * 12 + 1] == 0) { c = i; break; } }
  if (c < 0) { for (var i = 0; i < 8; i++) { if (g[T_SNDPRI + g[CHN + i * 12 + 1]] >= g[T_SNDPRI + id]) { c = i; break; } } }
  if (c < 0) { return; }
  let q = CHN + c * 12; g[q] = src; g[q + 1] = id; g[q + 2] = r.x; g[q + 3] = r.y; g[q + 4] = 0; g[q + 5] = 0; g[q + 6] = 0; g[q + 7] = U;
  let l = lump(vec2(g[T_SNDNAME + id * 2], g[T_SNDNAME + id * 2 + 1])); if (l < 0) { return; }
  let p = lpos(l); let n = wi(p + 4); if (lsize(l) < 8 || (ws(p) & 0xffff) != 3 || n > lsize(l) - 8 || n <= 48) { return; }
  g[q + 5] = n - 32; g[q + 6] = p + 8 + 16; g[q + 7] = i32(f32(ws(p + 2) & 0xffff) / 11025.0 * 65536.0);
}
fn ui_sound(id: i32) { let n = min(g[UIQ], 62); g[UIQ + 1 + n] = id; g[UIQ] = n + 1; }
fn tell(t: i32) { g[local() + P_MSG] = t + 1; }
fn txlen(t: i32) -> i32 { return g[T_TEXT + t * 5 + 1]; }
fn txc(t: i32, i: i32) -> i32 { let p = g[T_TEXT + t * 5] + i; return (g[T_TEXTB + (p >> 2u)] >> (u32(p & 3) * 8u)) & 255; }
fn chw(c0: i32) -> i32 { let c = upc(c0); if (c < 33 || c > 95) { return 4; } return ws(g[FONT + c - 33]); }
// ---- automap: the window (chapter 10, section 3)
fn am_px(n: i32) -> i32 { return mul(n * U, g[U_AISC]); }        // pixels in units
fn am_size() { g[U_AW] = am_px(320); g[U_AH] = am_px(168); }
fn am_rescale(s: i32) { g[U_ASC] = s; g[U_AISC] = div(U, s); g[U_AX] += g[U_AW] / 2; g[U_AY] += g[U_AH] / 2; am_size(); g[U_AX] -= g[U_AW] / 2; g[U_AY] -= g[U_AH] / 2; }
fn am_limit() {
  let hx = g[U_AW] / 2; let hy = g[U_AH] / 2;
  if (g[U_AX] + hx > g[U_AX1]) { g[U_AX] = g[U_AX1] - hx; } else if (g[U_AX] + hx < g[U_AX0]) { g[U_AX] = g[U_AX0] - hx; }
  if (g[U_AY] + hy > g[U_AY1]) { g[U_AY] = g[U_AY1] - hy; } else if (g[U_AY] + hy < g[U_AY0]) { g[U_AY] = g[U_AY0] - hy; }
}
fn am_open() {
  let pl = local(); let mo = g[pl + P_MO];
  if (g[U_AMAPNO] != g[G_MAP] + 100 * g[G_EPISODE]) {
    g[U_AMAPNO] = g[G_MAP] + 100 * g[G_EPISODE]; for (var i = 0; i < 10; i++) { g[MARKS + i * 3] = 0; } g[U_AMARK] = 0;
    g[U_AX0] = g[G_MINX]; g[U_AX1] = g[G_MAXX]; g[U_AY0] = g[G_MINY]; g[U_AY1] = g[G_MAXY];
    g[U_AMINS] = min(div(320 * U, g[U_AX1] - g[U_AX0]), div(168 * U, g[U_AY1] - g[U_AY0])); g[U_ASC] = div(g[U_AMINS], 45875);
    if (g[U_ASC] > 344064) { g[U_ASC] = g[U_AMINS]; } g[U_AISC] = div(U, g[U_ASC]);
  }
  g[U_APANX] = 0; g[U_APANY] = 0; g[U_AZOOM] = 0; am_size(); g[U_AX] = g[mo + M_X] - g[U_AW] / 2; g[U_AY] = g[mo + M_Y] - g[U_AH] / 2; am_limit();
  g[U_AOX] = g[U_AX]; g[U_AOY] = g[U_AY]; g[U_AOW] = g[U_AW]; g[U_AFX] = IMAX; g[G_AMAP] = 1;
}
fn am_close() { g[G_AMAP] = 0; for (var i = 0; i < 16; i++) { cheat_key(i, 0); } }
// one key for one cheat; true when it is complete. The two keys that idclev and idmus take are kept.
fn cheat_key(k: i32, c: i32) -> bool {
  let q = G_CHEATCODE + k * 12; let n = g[q + 11]; let at = G_CHEATPOS + k; let p = g[at]; let extra = select(0, 2, k == 3 || k == 15);
  if (p < n) { if (g[q + p] == c) { g[at] = p + 1; } else { g[at] = 0; } }
  else { g[U_CHA] = g[U_CHB]; g[U_CHB] = c; g[at] = p + 1; }
  if (g[at] == n + extra) { g[at] = 0; return true; }
  return false;
}

// Decides whether this round draws a picture, and writes how many groups each drawing step gets
@group(1) @binding(0) var<storage, read_write> ind: array<u32>;
fn setn(i: i32, n: i32) { ind[i * 3] = u32(n); ind[i * 3 + 1] = 1u; ind[i * 3 + 2] = 1u; }
// steps: 0 keep 1 vis 2 known 3 prep 4 world 5 lines 6 sprites 7 hud 8 amap 9 ui 10 final 11 seen 12 mix
@compute @workgroup_size(1) fn main() {
  for (var i = 0; i < 13; i++) { setn(i, 0); }
  if (g[G_INIT] != 4 || g[G_NODRAW] != 0) { return; }
  var go = false; if (g[G_DRAWMODE] == 1) { go = g[G_TICDONE] == 3 && g[U_PICS] == 1; } else { go = g[U_PICNO] != g[U_PICDRAWN] || g[U_MELTING] != 0; }
  if (!go || g[G_LOADREQ] != 0) { return; }
  if (g[U_MELTING] != 0) { // steps of the melt since the last picture (chapter 10 section 7)
    var left = false; for (var k = 0; k < max(g[G_MSTEPS], 1); k++) { for (var i = 0; i < 160; i++) { let v = g[MELT + i]; if (v >= 200) { continue; } left = true; g[MELT + i] = min(200, v + select(select(8, v + 1, v < 16), 1, v < 0)); } }
    if (!left) { g[U_MELTING] = 0; } }
  let fresh = g[U_PICNO] != g[U_PICDRAWN]; g[U_PICTICS] = clamp(g[U_PICNO] - g[U_PICDRAWN], 1, 8); g[U_PICDRAWN] = g[U_PICNO];
  let level = g[G_PHASE] == 1;
  if (fresh) {
    if (level) { let mo = g[pofs(g[G_VIEWPL]) + P_MO]; g[U_VBX] = g[mo + M_X]; g[U_VBY] = g[mo + M_Y]; g[U_VALLMAP] = g[pofs(g[G_VIEWPL]) + P_POW + 4];
      g[U_KNOWNEW] = 0; if (g[U_KNOWNLEV] != g[G_LEVELNO] || g[U_KNOWNPL] != g[G_VIEWPL]) { g[U_KNOWNLEV] = g[G_LEVELNO]; g[U_KNOWNPL] = g[G_VIEWPL]; g[U_KNOWNEW] = 1; g[U_CAMRESET] = 1; } }
    let w = select(640, 320, g[G_VIEW] == 0); g[U_PW] = w; g[U_PH] = w * 5 / 8;
    if (level) { setn(1, 128); setn(2, (min(g[G_SQW] * g[G_SQH], KNOWNN) + 63) / 64); }
    setn(3, 1); if (g[U_MELTNOW] != 0 && g[G_DRAWMODE] == 2) { setn(0, 4000); g[U_MELTNOW] = 0; g[U_MELTING] = 1; }
    if (level && g[G_AMAP] == 0) { setn(4, w / 8); if (g[G_VIEW] >= 2) { setn(5, 80); } setn(6, w / 8); }
    setn(7, 1); if (level) { setn(11, 40); } if (level && g[G_AMAP] != 0) { setn(8, 1); } setn(9, 5);
  }
  setn(10, g[U_PH] / 8);
  if (fresh) { g[U_SLOTN] += 1; }
}
