const T_SINE = 20480;
const T_ATAN = 30720;
const T_STATES = 33025;
const T_THINGS = 40761;
const M_TNEXT = 2;
const M_X = 3;
const M_Y = 4;
const M_Z = 5;
const M_ANG = 6;
const M_TYPE = 20;
const M_DIR = 21;
const M_COUNT = 22;
const M_REACT = 23;
const M_THRESH = 24;
const M_LOOK = 25;
const M_TARGET = 26;
const M_TRACER = 27;
const M_PLAYER = 28;
const M_NUM = 40;
const V_0 = 3;
const C_DATA = 7;
const C_NOISE = 8;
const C_SNDTGT = 9;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const L_FLAGS = 6;
const L_SPECIAL = 7;
const N_C0 = 12;
const P_IN = 0;
const P_LIFE = 1;
const P_MO = 2;
const P_VIEWZ = 3;
const P_HEALTH = 7;
const P_READY = 10;
const P_PEND = 11;
const P_AMMO = 12;
const P_OWN = 20;
const P_KEYS = 29;
const P_POW = 35;
const P_PACK = 41;
const P_KILLS = 42;
const P_RED = 45;
const P_REFIRE = 49;
const P_ATKDN = 50;
const P_USEDN = 51;
const P_CHEATS = 52;
const P_ATTACKER = 53;
const P_PS = 54;
const P_METER = 73;
const P_POINTS = 74;
const P_DIVE = 75;
const P_PROT = 76;
const P_COVERED = 77;
const P_GIVEUP = 78;
const P_HOLD = 79;
const K_DOOR = 1;
const K_FLOOR = 2;
const K_CEIL = 3;
const K_LIFT = 4;
const K_GLOW = 7;
const K_FIRE = 8;
const G_NY = 240;
const G_NT = 241;
const G_SQW = 243;
const G_NUMLINES = 247;
const G_LINES = 248;
const G_CONSOLE = 250;
const G_HEAD = 252;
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
const G_GAMECLOCK = 274;
const G_TICDONE = 276;
const G_SQH = 279;
const G_SECS = 280;
const G_HASHON = 281;
const G_RINGN = 282;
const G_RECCMD = 283;
const G_RND = 284;
const G_NUMSEC = 285;
const G_NUMSIDES = 286;
const G_SIDES = 287;
const G_NSPEC = 288;
const G_NIN = 289;
const G_COUNTDOWN = 290;
const G_SQ = 291;
const G_CLOCK = 292;
const G_EPISODE = 293;
const G_MAP = 294;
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

// The state check (chapter 14, variant section 8): one record of 16 numbers per tic
var<private> h: u32;
fn z() { h = 0x811C9DC5u; }
fn w(v: i32) { let x = u32(v); h = (h ^ (x & 255u)) * 0x01000193u; h = (h ^ ((x >> 8u) & 255u)) * 0x01000193u; h = (h ^ ((x >> 16u) & 255u)) * 0x01000193u; h = (h ^ (x >> 24u)) * 0x01000193u; }
fn num(p: i32) -> i32 { if (p == 0) { return -1; } if (g[p] != K_MOBJ) { return -1; } return g[p + M_NUM]; }
fn psp(q: i32) { w(select(g[q], -1, g[q] == 0)); w(g[q + 1]); w(g[q + 2]); w(g[q + 3]); }
fn run(a: i32, n: i32) { for (var i = 0; i < n; i++) { w(g[a + i]); } }
fn secnum(s: i32) -> i32 { return (s - g[G_SECS]) / CS; }
@compute @workgroup_size(1) fn main() {
  if (g[G_TICDONE] != 2) { return; } g[G_TICDONE] = 3;
  if (g[G_HASHON] == 0) { return; }
  if (g[G_PHASE] != 1) { let o = RING + (g[G_RINGN] & (RINGN - 1)) * 16; g[G_RINGN] += 1; g[o + 1] = 0; g[o + 12] = g[G_RECCMD]; return; }
  let o = RING + (g[G_RINGN] & (RINGN - 1)) * 16; g[G_RINGN] += 1; var all: array<u32, 7>;
  z(); w(g[G_RND]); all[0] = h; var nm = 0;
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_MOBJ) { g[t + M_NUM] = nm; nm++; } }
  z();
  for (var i = 0; i < 4; i++) { let p = PL + i * PLS; w(g[p + P_IN]); if (g[p + P_IN] == 0) { continue; } let mo = g[p + P_MO];
    w(g[p + P_LIFE]); w(num(mo)); w(g[mo + M_X]); w(g[mo + M_Y]); w(g[mo + M_Z]); run(mo + M_ANG, 4); run(p + P_VIEWZ, 4); run(p + P_HEALTH, 3); w(g[p + P_READY]); w(g[p + P_PEND]); run(p + P_AMMO, 8); run(p + P_OWN, 9);
    w(g[p + P_KEYS]); w(g[p + P_KEYS + 1]); w(g[p + P_KEYS + 2]); run(p + P_KEYS + 3, 3); run(p + P_POW, 6); w(g[p + P_PACK]); run(p + P_KILLS, 3); run(p + P_RED, 4); w(g[p + P_REFIRE]); w(g[p + P_ATKDN]); w(g[p + P_USEDN]); w(g[p + P_CHEATS]); w(num(g[p + P_ATTACKER])); psp(p + P_PS); psp(p + P_PS + 4);
  }
  all[1] = h; z(); w(nm);
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] != K_MOBJ) { continue; }
    w(g[t + M_TYPE]); run(t + M_X, 17); w(g[t + M_DIR]); w(g[t + M_COUNT]); w(g[t + M_REACT]); w(g[t + M_THRESH]); w(g[t + M_LOOK]); w(num(g[t + M_TARGET])); w(num(g[t + M_TRACER])); w(g[t + M_PLAYER] - 1); }
  all[2] = h; z();
  for (var i = 0; i < g[G_NUMSEC]; i++) { let s = g[G_SECS] + i * CS; run(s, 7); w(select(0, 1, g[s + C_DATA] != 0)); w(g[s + C_NOISE]); w(num(g[s + C_SNDTGT])); }
  all[3] = h; z();
  for (var i = 0; i < g[G_NUMLINES]; i++) { let l = g[G_LINES] + i * LS; w(g[l + L_SPECIAL]); w(g[l + L_FLAGS] & ~256); }
  for (var i = 0; i < g[G_NUMSIDES]; i++) { run(g[G_SIDES] + i * DS, 5); }
  all[4] = h; z();
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { let k = g[t]; if (k == 0 || k == K_MOBJ) { continue; } w(k);
    var n = 7; var sc = 0; switch (k) { case K_DOOR: { sc = 1; } case K_FLOOR: { n = 8; sc = 2; } case K_CEIL: { n = 9; sc = 1; } case K_LIFT: { n = 11; } case K_GLOW, K_FIRE: { n = 4; } default: { n = 6; } }
    for (var i = 0; i < n; i++) { let v = g[t + V_0 + i]; w(select(v, secnum(v), i == sc)); } }
  w(g[G_NSPEC]); all[5] = h; z();
  w(g[G_NIN]); w(g[G_NY]); w(g[G_NT]); w(g[G_COUNTDOWN]);
  for (var i = 0; i < 4; i++) { let p = PL + i * PLS; if (g[p + P_IN] != 0) { w(g[p + P_METER]); w(g[p + P_POINTS]); w(g[p + P_DIVE]); w(g[p + P_PROT]); w(g[p + P_COVERED]); w(g[p + P_GIVEUP]); w(g[p + P_HOLD]); } }
  let n = g[G_SQW] * g[G_SQH]; let sq = g[G_SQ]; let p4 = 1345077009u; let p64 = 1721526529u;   // powers of the prime
  for (var i = 0; i < n; i += 16) { let v = u32(g[sq + (i >> 4u)]); let c = min(16, n - i); if (v == 0u && c == 16) { h *= p64; continue; } for (var k = 0u; k < u32(c); k++) { h = (h ^ ((v >> (k * 2u)) & 3u)) * p4; } }
  all[6] = h; z(); w(g[G_CLOCK]); w(g[G_GAMECLOCK]); w(g[G_EPISODE]); w(g[G_MAP]); for (var i = 0; i < 7; i++) { w(i32(all[i])); }
  g[o] = g[G_GAMECLOCK]; g[o + 1] = g[G_EPISODE]; g[o + 2] = g[G_MAP]; g[o + 3] = g[G_CLOCK]; g[o + 4] = g[G_RND]; for (var i = 1; i < 7; i++) { g[o + 4 + i] = i32(all[i]); } g[o + 11] = i32(h); g[o + 12] = g[G_RECCMD];
  let cp = PL + g[G_CONSOLE] * PLS; g[o + 13] = (g[g[cp + P_MO] + M_X] & -65536) | ((g[g[cp + P_MO] + M_Y] >> 16u) & 0xffff); g[o + 14] = (g[cp + P_HEALTH] & 255) | (g[cp + P_COVERED] << 8u) | (g[cp + P_KILLS] << 16u); g[o + 15] = (g[cp + P_READY] & 15) | (g[cp + P_DIVE] << 4u) | (g[cp + P_METER] << 8u) | (g[cp + P_AMMO] << 16u);
}
