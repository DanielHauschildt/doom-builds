const T_SINE = 20480;
const T_ATAN = 30720;
const T_STATES = 33025;
const T_THINGS = 40761;
const C_FLOOR = 0;
const C_CEIL = 1;
const C_LIGHT = 2;
const C_SPECIAL = 3;
const C_TAG = 4;
const C_FPIC = 5;
const C_CPIC = 6;
const C_LN = 11;
const C_LB = 12;
const C_SOX = 13;
const C_SOY = 14;
const C_BX0 = 15;
const C_BX1 = 16;
const C_BY0 = 17;
const C_BY1 = 18;
const C_NUM = 20;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const L_FLAGS = 6;
const L_SPECIAL = 7;
const L_TAG = 8;
const L_SD0 = 9;
const L_SD1 = 10;
const L_TOP = 11;
const L_BOT = 12;
const L_LEFT = 13;
const L_RIGHT = 14;
const L_SLOPE = 15;
const L_FS = 16;
const L_BS = 17;
const L_NUM = 20;
const D_XO = 0;
const D_YO = 1;
const D_TOP = 2;
const D_BOT = 3;
const D_MID = 4;
const D_SEC = 5;
const E_ANG = 4;
const E_OFF = 5;
const E_SIDE = 6;
const E_LINE = 7;
const E_FS = 8;
const E_BS = 9;
const N_C0 = 12;
const N_C1 = 13;
const G_NY = 240;
const G_NT = 241;
const G_SQY = 242;
const G_SQW = 243;
const G_SQX = 244;
const G_BMX = 245;
const G_BMY = 246;
const G_NUMLINES = 247;
const G_LINES = 248;
const G_FATAL = 256;
const G_FLAT0 = 257;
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
const G_LOADREQ = 277;
const G_LEVELNO = 278;
const G_SQH = 279;
const G_SECS = 280;
const G_NUMSEC = 285;
const G_NUMSIDES = 286;
const G_SIDES = 287;
const G_NIN = 289;
const G_SQ = 291;
const G_EPISODE = 293;
const G_MAP = 294;
const G_EDITION = 295;
const G_LI = 305;
const G_BMW = 330;
const G_BMH = 331;
const G_BMAP = 332;
const G_LSTAGE = 333;
const G_MAPLUMP = 334;
const G_HEAPTOP = 335;
const G_FUEL = 336;
const G_VALID = 337;
const G_NUMSEGS = 338;
const G_NUMSS = 339;
const G_NUMTHINGS = 340;
const G_THINGPOS = 341;
const G_REJPOS = 342;
const G_REJLEN = 343;
const G_BML = 344;
const G_SEGS = 345;
const G_BLINKS = 346;
const G_BMMAX = 347;
const G_LLIST = 348;
const G_MINX = 349;
const G_MAXX = 350;
const G_MINY = 351;
const G_MAXY = 352;
const G_TOTLL = 353;
const G_SQIN = 354;
const G_SQWORDS = 355;
const G_ROWS = 356;
const G_RTOP = 357;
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

// Turns the lumps of a map into the records of the state buffer (chapter 03 §2) and works out the squares (variant §2.1).
// Works in portions: G_LSTAGE and G_LI say where it is.
fn lp(k: i32) -> i32 { return lpos(g[G_MAPLUMP] + k); }
fn cnt(k: i32, size: i32) -> i32 { return lsize(g[G_MAPLUMP] + k) / size; }
fn grab(n: i32) -> i32 { let p = g[G_HEAPTOP]; g[G_HEAPTOP] = p + n; for (var i = 0; i < n; i++) { g[p + i] = 0; } return p; }
fn vx(i: i32) -> i32 { return ws(lp(4) + i * 4) << 16u; }
fn vy(i: i32) -> i32 { return ws(lp(4) + i * 4 + 2) << 16u; }
fn u16at(p: i32) -> i32 { return ws(p) & 0xffff; }
fn n8(p: i32) -> vec2<i32> { let a = p & 3; if (a == 0) { return name8(wi(p), wi(p + 4)); }
  let lo = ws(p) & 0xffff; let hi = ws(p + 6) & 0xffff; let m = wi(p + 2); return name8(lo | (m << 16u), ((m >> 16u) & 0xffff) | (hi << 16u)); }
fn flatnum(p: i32) -> i32 { return lump(n8(p)) - g[G_FLAT0]; }
fn next() { g[G_LSTAGE] += 1; g[G_LI] = 0; }
@compute @workgroup_size(1) fn main() {
  if (g[G_LOADREQ] == 0 || g[G_INIT] != 4) { return; }
  var fuel = g[G_FUEL];
  for (var guard = 0; guard < 64; guard++) {
    if (fuel <= 0) { return; }
    let st = g[G_LSTAGE]; var i = g[G_LI];
    switch (st) {
      case 0: {
        var n = vec2(0, 0); let e = g[G_EPISODE]; let m = g[G_MAP];
        if (g[G_EDITION] == 3) { n = vec2(0x3050414d + ((m / 10) << 24u), 48 + m % 10); } else { n = vec2(0x304d3045 + (e << 8u) + (m << 24u), 0); }
        let l = lump(n); if (l < 0) { g[G_FATAL] = 2; return; }
        g[G_MAPLUMP] = l; g[G_HEAPTOP] = HEAP; g[G_VALID] = 1;
        g[G_NUMSEC] = cnt(8, 26); g[G_NUMLINES] = cnt(2, 14); g[G_NUMSIDES] = cnt(3, 30); g[G_NUMSEGS] = cnt(5, 12); g[G_NUMSS] = cnt(6, 4); g[G_NUMNODES] = cnt(7, 28);
        g[G_NUMTHINGS] = cnt(1, 10); g[G_THINGPOS] = lp(1); g[G_REJPOS] = lp(9); g[G_REJLEN] = lsize(l + 9);
        let b = lp(10); g[G_BMX] = ws(b) << 16u; g[G_BMY] = ws(b + 2) << 16u; g[G_BMW] = ws(b + 4); g[G_BMH] = ws(b + 6); g[G_BML] = lsize(l + 10) / 2;
        g[G_SECS] = g[G_HEAPTOP]; g[G_HEAPTOP] += (g[G_NUMSEC] + 1) * CS; g[G_LINES] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMLINES] * LS;
        g[G_SIDES] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMSIDES] * DS; g[G_SSECS] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMSS] * 3;
        g[G_SEGS] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMSEGS] * ES; g[G_NODES] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMNODES] * NS;
        g[G_BMAP] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_BML]; g[G_BLINKS] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_BMW] * g[G_BMH]; g[G_BMMAX] = g[G_BMW] * g[G_BMH];
        g[G_LLIST] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMLINES] * 2;
        g[G_MINX] = IMAX; g[G_MAXX] = IMIN; g[G_MINY] = IMAX; g[G_MAXY] = IMIN;
        next();
      }
      case 1: { // sectors, and the made-up one
        while (i <= g[G_NUMSEC] && fuel > 0) {
          let s = g[G_SECS] + i * CS; let p = lp(8) + i * 26; for (var k = 0; k < CS; k++) { g[s + k] = 0; }
          if (i < g[G_NUMSEC]) { g[s + C_FLOOR] = ws(p) << 16u; g[s + C_CEIL] = ws(p + 2) << 16u; g[s + C_FPIC] = flatnum(p + 4); g[s + C_CPIC] = flatnum(p + 12);
            g[s + C_LIGHT] = ws(p + 20); g[s + C_SPECIAL] = ws(p + 22); g[s + C_TAG] = ws(p + 24); }
          else { g[s + C_FLOOR] = 1675863; g[s + C_CEIL] = 7341812; }
          g[s + C_NUM] = i; g[s + C_BX0] = IMAX; g[s + C_BX1] = IMIN; g[s + C_BY0] = IMAX; g[s + C_BY1] = IMIN; i++; fuel -= 12;
        }
        g[G_LI] = i; if (i > g[G_NUMSEC]) { next(); }
      }
      case 2: {
        while (i < g[G_NUMSIDES] && fuel > 0) {
          let s = g[G_SIDES] + i * DS; let p = lp(3) + i * 30;
          g[s + D_XO] = ws(p) << 16u; g[s + D_YO] = ws(p + 2) << 16u; g[s + D_TOP] = texnum(n8(p + 4)); g[s + D_BOT] = texnum(n8(p + 12)); g[s + D_MID] = texnum(n8(p + 20));
          g[s + D_SEC] = g[G_SECS] + u16at(p + 28) * CS; i++; fuel -= 14;
        }
        g[G_LI] = i; if (i >= g[G_NUMSIDES]) { next(); }
      }
      case 3: {
        while (i < g[G_NUMLINES] && fuel > 0) {
          let l = g[G_LINES] + i * LS; let p = lp(2) + i * 14; for (var k = 0; k < LS; k++) { g[l + k] = 0; }
          let a = u16at(p); let b = u16at(p + 2); let x1 = vx(a); let y1 = vy(a); let x2 = vx(b); let y2 = vy(b);
          g[l] = x1; g[l + 1] = y1; g[l + 2] = x2; g[l + 3] = y2; let dx = x2 - x1; let dy = y2 - y1; g[l + L_DX] = dx; g[l + L_DY] = dy;
          g[l + L_FLAGS] = u16at(p + 4); g[l + L_SPECIAL] = ws(p + 6); g[l + L_TAG] = ws(p + 8); g[l + L_NUM] = i;
          g[l + L_LEFT] = min(x1, x2); g[l + L_RIGHT] = max(x1, x2); g[l + L_BOT] = min(y1, y2); g[l + L_TOP] = max(y1, y2);
          // 0 horizontal 1 vertical 2 rising 3 falling
          g[l + L_SLOPE] = select(select(select(3, 2, (dx ^ dy) >= 0 && div(dy, dx) > 0), 0, dy == 0), 1, dx == 0);
          let s0 = ws(p + 10); let s1 = ws(p + 12); g[l + L_SD0] = s0; g[l + L_SD1] = s1;
          if (s0 == -1) { g[G_FATAL] = 3; return; }
          let fs = g[g[G_SIDES] + s0 * DS + D_SEC]; g[l + L_FS] = fs; g[fs + C_LN] += 1;
          if (s1 != -1) { let bs = g[g[G_SIDES] + s1 * DS + D_SEC]; g[l + L_BS] = bs; if (bs != fs) { g[bs + C_LN] += 1; } }
          g[G_MINX] = min(g[G_MINX], min(x1, x2)); g[G_MAXX] = max(g[G_MAXX], max(x1, x2)); g[G_MINY] = min(g[G_MINY], min(y1, y2)); g[G_MAXY] = max(g[G_MAXY], max(y1, y2));
          i++; fuel -= 12;
        }
        g[G_LI] = i; if (i >= g[G_NUMLINES]) { next(); }
      }
      case 4: { // subsectors, splits, blockmap
        for (; i < g[G_NUMSS]; i++) { let s = g[G_SSECS] + i * 3; let p = lp(6) + i * 4; g[s + 1] = u16at(p); g[s + 2] = u16at(p + 2); }
        for (i = 0; i < g[G_NUMNODES]; i++) { let n = g[G_NODES] + i * NS; let p = lp(7) + i * 28;
          for (var k = 0; k < 12; k++) { g[n + k] = ws(p + k * 2) << 16u; } g[n + N_C0] = u16at(p + 24); g[n + N_C1] = u16at(p + 26); }
        for (i = 0; i < g[G_BML]; i++) { g[g[G_BMAP] + i] = ws(lp(10) + i * 2); }
        for (i = 0; i < g[G_BMMAX]; i++) { g[g[G_BLINKS] + i] = 0; }
        fuel -= 20000; next();
      }
      case 5: {
        while (i < g[G_NUMSEGS] && fuel > 0) {
          let s = g[G_SEGS] + i * ES; let p = lp(5) + i * 12; let a = u16at(p); let b = u16at(p + 2);
          g[s] = vx(a); g[s + 1] = vy(a); g[s + 2] = vx(b); g[s + 3] = vy(b); g[s + E_ANG] = ws(p + 4) << 16u; g[s + E_OFF] = ws(p + 10) << 16u;
          let l = g[G_LINES] + u16at(p + 6) * LS; let sd = u16at(p + 8); let d = g[G_SIDES] + g[l + L_SD0 + sd] * DS; g[s + E_SIDE] = d; g[s + E_LINE] = l; g[s + E_FS] = g[d + D_SEC];
          g[s + E_BS] = 0;
          if ((g[l + L_FLAGS] & 4) != 0) { let o = g[l + L_SD0 + (sd ^ 1)]; if (o == -1) { g[s + E_BS] = g[G_SECS] + g[G_NUMSEC] * CS; } else { g[s + E_BS] = g[g[G_SIDES] + o * DS + D_SEC]; } }
          i++; fuel -= 8;
        }
        g[G_LI] = i; if (i >= g[G_NUMSEGS]) { for (var k = 0; k < g[G_NUMSS]; k++) { let s = g[G_SSECS] + k * 3; g[s] = g[g[G_SEGS] + g[s + 2] * ES + E_FS]; } next(); }
      }
      case 6: { // the lists of lines of each sector, with their boxes
        var p = g[G_LLIST];
        for (var k = 0; k < g[G_NUMSEC]; k++) { let s = g[G_SECS] + k * CS; g[s + C_LB] = p; p += g[s + C_LN]; g[s + C_LN] = 0; }
        g[G_TOTLL] = p - g[G_LLIST]; g[p] = 0;
        for (var k = 0; k < g[G_NUMLINES]; k++) {
          let l = g[G_LINES] + k * LS;
          for (var j = 0; j < 2; j++) {
            let s = g[l + L_FS + j]; if (s == 0 || (j == 1 && s == g[l + L_FS])) { continue; }
            g[g[s + C_LB] + g[s + C_LN]] = l; g[s + C_LN] += 1;
            for (var v = 0; v < 2; v++) { let x = g[l + v * 2]; let y = g[l + v * 2 + 1];
              if (x < g[s + C_BX0]) { g[s + C_BX0] = x; } else if (x > g[s + C_BX1]) { g[s + C_BX1] = x; }
              if (y < g[s + C_BY0]) { g[s + C_BY0] = y; } else if (y > g[s + C_BY1]) { g[s + C_BY1] = y; } }
          }
        }
        for (var k = 0; k < g[G_NUMSEC]; k++) { let s = g[G_SECS] + k * CS; let ox = g[G_BMX]; let oy = g[G_BMY];
          if (g[s + C_LN] > 0) { g[s + C_SOX] = (g[s + C_BX0] + g[s + C_BX1]) / 2; g[s + C_SOY] = (g[s + C_BY0] + g[s + C_BY1]) / 2; }
          g[s + C_BX0] = max(0, (g[s + C_BX0] - ox - 32 * U) >> 23u); g[s + C_BX1] = min(g[G_BMW] - 1, (g[s + C_BX1] - ox + 32 * U) >> 23u);
          g[s + C_BY0] = max(0, (g[s + C_BY0] - oy - 32 * U) >> 23u); g[s + C_BY1] = min(g[G_BMH] - 1, (g[s + C_BY1] - oy + 32 * U) >> 23u); }
        // squares
        g[G_SQX] = g[G_MINX] >> 20u; g[G_SQY] = g[G_MINY] >> 20u; g[G_SQW] = (g[G_MAXX] >> 20u) - g[G_SQX] + 1; g[G_SQH] = (g[G_MAXY] >> 20u) - g[G_SQY] + 1;
        let n = g[G_SQW] * g[G_SQH]; g[G_SQ] = g[G_HEAPTOP]; g[G_SQIN] = g[G_SQ] + (n + 15) / 16; g[G_SQWORDS] = (n + 15) / 16;
        g[G_HEAPTOP] = g[G_SQIN] + (n + 31) / 32; for (var k = g[G_SQ]; k < g[G_HEAPTOP]; k++) { g[k] = 0; }
        g[G_NIN] = 0; g[G_NY] = 0; g[G_NT] = 0;
        g[G_ROWS] = g[G_HEAPTOP]; g[G_RTOP] = g[G_ROWS] + g[G_SQH]; for (var k = 0; k < g[G_SQH]; k++) { g[g[G_ROWS] + k] = 0; }
        fuel -= 30000; next();
      }
      case 7: { // where lines cross the rows: records x (rounded down), rest, divisor, line, next; sorted by x
        while (i < g[G_NUMLINES] && fuel > 0) {
          let l = g[G_LINES] + i * LS; let x1 = g[l] >> 16u; let y1 = g[l + 1] >> 16u; let dx = g[l + L_DX] >> 16u; let dy = g[l + L_DY] >> 16u;
          let lo = min(y1, y1 + dy); let hi = max(y1, y1 + dy); i++; fuel -= 2;
          if (dy == 0) { continue; }
          for (var j = (lo - 8 + 15) >> 4u; 16 * j + 8 < hi; j++) {
            let n1 = u32(abs(32 * j + 17 - 2 * y1)); let d = u32(2 * abs(dy)); let pr = n1 * u32(abs(dx));
            var q = i32(pr / d); var r = i32(pr % d); if (dx < 0) { q = -q; if (r != 0) { q -= 1; r = i32(d) - r; } }
            let x = x1 + q; let rec = g[G_RTOP]; g[G_RTOP] = rec + 5; g[rec] = x; g[rec + 1] = r; g[rec + 2] = i32(d); g[rec + 3] = l;
            var at = g[G_ROWS] + j - g[G_SQY];
            loop { let o = g[at]; fuel -= 1; if (o == 0) { break; } if (g[o] > x) { break; } if (g[o] == x && cmpprod(g[o + 1], i32(d), r, g[o + 2]) > 0) { break; } at = o + 4; }
            g[rec + 4] = g[at]; g[at] = rec;
          }
        }
        g[G_LI] = i; if (i >= g[G_NUMLINES]) { next(); }
      }
      case 8: {
        while (i < g[G_SQH] && fuel > 0) {
          var o = g[g[G_ROWS] + i];
          for (var c = 0; c < g[G_SQW]; c++) {
            let px = 16 * (c + g[G_SQX]) + 8;
            while (o != 0 && g[o] < px) { o = g[o + 4]; }
            if (o == 0) { break; }
            let l = g[o + 3];
            if (g[l + L_DY] < 0 || g[l + L_SD1] != -1) { let k = i * g[G_SQW] + c; g[g[G_SQIN] + (k >> 5u)] |= 1 << (u32(k) & 31u); g[G_NIN] += 1; }
          }
          i++; fuel -= g[G_SQW];
        }
        g[G_LI] = i; if (i >= g[G_SQH]) { next(); }
      }
      default: { g[G_LOADREQ] = 0; g[G_LSTAGE] = 0; g[G_LI] = 0; g[G_LEVELNO] += 1; return; }
    }
  }
}
