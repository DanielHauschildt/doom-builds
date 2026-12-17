const T_SINE = 20480;
const T_ATAN = 30720;
const T_RND = 32769;
const T_STATES = 33025;
const MT_ARCH_VILE_FIRE = 4;
const MT_REVENANT_MISSILE = 6;
const MT_SMOKE = 7;
const MT_MANCUBUS_SHOT = 9;
const MT_BARON_SHOT = 16;
const MT_LOST_SOUL = 18;
const MT_IMP_SHOT = 31;
const MT_CACODEMON_SHOT = 32;
const MT_ROCKET = 33;
const MT_PLASMA_SHOT = 34;
const MT_BFG_SHOT = 35;
const MT_ARACHNOTRON_SHOT = 36;
const MT_BULLET_PUFF = 37;
const MT_BLOOD = 38;
const MT_BFG_HIT = 42;
const T_THINGS = 40761;
const sfx_itemup = 32;
const sfx_tink = 87;
const T_SNDPRI = 44121;
const T_SNDNAME = 44230;
const NANIM = 22;
const T_TEXT = 44896;
const T_TEXTB = 46436;
const M_TNEXT = 2;
const M_X = 3;
const M_Y = 4;
const M_Z = 5;
const M_ANG = 6;
const M_MX = 7;
const M_MY = 8;
const M_FLOORZ = 10;
const M_RADIUS = 12;
const M_HEIGHT = 13;
const M_HEALTH = 14;
const M_STATE = 15;
const M_SPRITE = 17;
const M_FRAME = 18;
const M_FLAGS = 19;
const M_TYPE = 20;
const M_TARGET = 26;
const M_PLAYER = 28;
const M_SEC = 34;
const M_SPOPT = 39;
const M_SEED = 46;
const TI_NUM = 0;
const TI_SPAWN = 1;
const TI_HEALTH = 2;
const TI_FLAGS = 21;
const C_FLOOR = 0;
const C_CEIL = 1;
const C_LIGHT = 2;
const C_CPIC = 6;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const L_FS = 16;
const L_BS = 17;
const L_SPLAT = 19;
const N_C0 = 12;
const P_IN = 0;
const P_MO = 2;
const P_VIEWZ = 3;
const P_HEALTH = 7;
const P_READY = 10;
const P_POW = 35;
const P_XLIGHT = 47;
const P_FIXCM = 48;
const P_PS = 54;
const P_MSG = 67;
const P_DIVE = 75;
const P_DIVET = 85;
const G_CHEATCODE = 16;
const G_CHEATPOS = 208;
const G_NY = 240;
const G_NT = 241;
const G_SQY = 242;
const G_SQW = 243;
const G_SQX = 244;
const G_BMX = 245;
const G_BMY = 246;
const G_LINES = 248;
const G_CONSOLE = 250;
const G_HEAD = 252;
const G_SPR0 = 255;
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
const G_PHASE = 271;
const G_AMAP = 272;
const G_VIEWPL = 273;
const G_SQH = 279;
const G_SECS = 280;
const G_NUMSEC = 285;
const G_SQ = 291;
const G_CLOCK = 292;
const G_EPISODE = 293;
const G_MAP = 294;
const G_SKYFLAT = 303;
const G_RND2 = 326;
const G_BMW = 330;
const G_BMH = 331;
const G_BMAP = 332;
const G_MINX = 349;
const G_MAXX = 350;
const G_MINY = 351;
const G_MAXY = 352;
const G_ANIMCLOCK = 358;
const U_AX = 740;
const U_ASC = 741;
const U_AY = 742;
const U_AW = 743;
const U_AH = 744;
const U_AISC = 745;
const U_VALLMAP = 746;
const U_CMAP = 750;
const U_PW = 752;
const U_PICTICS = 760;
const U_VBX = 761;
const U_VBY = 762;
const U_CAMRESET = 766;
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
const U_ZOOM = 821;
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

// Shared by the drawing shaders: picture buffer, atlas, light, paint, walking along a line through the map
@group(0) @binding(2) var<storage, read_write> pic: array<u32>;
@group(0) @binding(3) var<storage, read_write> atlas: array<u32>;
const VWB = 0;                  // the level: colour, 256 known, 512 visible, 1024 floor
const DEP = 256000;             // distance of each pixel (f32)
const FLH = 512000;             // height of a floor, a ceiling + 100000, 1e9 for walls (f32)
const MSK = 768000;             // walls with holes of each column: 8 x 6 numbers
const UIL = 800000;             // status bar, texts, menus: colour + 1, 0 is clear
const AML = 864000;             // automap
const OLDP = 920000;            // the picture before, for melts
const CURP = 1176000;           // the picture
const OUTP = 1432000;           // the picture as red, green, blue for the page
const VISB = 1688000;           // 8192 directions: line that ends the view, square of its distance
const TRN = 1704384;            // what an animation adds to the number of a flat (4096) and of a texture (2048)
const LUM = 1710528;            // brightness of the 256 colours
const FLR = 1710784;            // darkest and lightest of each flat (4096)
const SPCT = 1714880;           // 256 free
const PRING = 1716000;          // pictures for the native host: 16 places
const PSLOT = 64600;            // 64000 words of colours, 256 of palette, 315 of sound, then numbers
const AUDR = 2749600;           // sound for the page: 64 places of 315
const KNOWN = 2769760;          // per square: seen points, four sectors
const PICWORDS = 4869760;
const SPT = 0;                  // atlas: place, width | height << 16, left, top for each sprite picture
const ATB = 16384;
const ATLASWORDS = 12500000;
fn cf(i: i32) -> f32 { return bitcast<f32>(g[CAM + i]); }
fn setcf(i: i32, v: f32) { g[CAM + i] = bitcast<i32>(v); }
fn fx(v: i32) -> f32 { return f32(v) / 65536.0; }
fn lightmap(t: i32, c: i32) -> i32 { return wb(g[U_CMAP] + t * 256 + c); }
fn texel(tex: i32, col: i32, row: i32) -> i32 { let q = TEXB + tex * 8; let k = g[q + 6] + col * g[q + 3] + row; return i32((atlas[ATB + (k >> 1u)] >> (u32(k & 1) * 16u)) & 0xffffu); }
fn spot(s: i32, col: i32, row: i32) -> i32 { let h = i32(atlas[SPT + s * 4 + 1] >> 16u); let k = i32(atlas[SPT + s * 4]) + col * h + row; return i32((atlas[ATB + (k >> 1u)] >> (u32(k & 1) * 16u)) & 0xffffu); }
fn shown_tex(t: i32) -> i32 { return t + i32(pic[TRN + 4096 + (t & 2047)]); }
fn flat_at(f: i32, x: f32, y: f32) -> i32 { let n = f + i32(pic[TRN + (f & 4095)]); return wb(lpos(g[G_FLAT0] + n) + ((-i32(ceil(y))) & 63) * 64 + (i32(floor(x)) & 63)); }
fn lum(c: i32) -> f32 { return f32(pic[LUM + c]) / 255.0; }
// light tables (chapter 09 section 4; views section 4)
fn wall_table(q0: i32, scale: f32) -> i32 { if (g[CAM + 14] != 0) { return g[CAM + 14]; } let q = clamp(q0, 0, 15); return clamp(60 - 4 * q - (160 * min(i32(scale * 16.0), 47)) / g[CAM + 12], 0, 31); }
fn flat_table(l: i32, d: f32) -> i32 { if (g[CAM + 14] != 0) { return g[CAM + 14]; } let q = clamp((l >> 4u) + g[CAM + 13], 0, 15); return clamp(60 - 4 * q - 80 / (min(i32(d / 16.0), 127) + 1), 0, 31); }
fn top_table(l: i32) -> i32 { if (g[CAM + 14] != 0) { return g[CAM + 14]; } return 31 - 2 * clamp((l >> 4u) + g[CAM + 13], 0, 15); }
// ---- fixed patterns
fn h2(x: i32, y: i32) -> u32 { var h = u32(x) * 374761393u + u32(y) * 668265263u; h = (h ^ (h >> 13u)) * 1274126177u; return h ^ (h >> 16u); }
fn r2(x: i32, y: i32) -> f32 { return f32(h2(x, y) & 0xffffu) / 65535.0; }
fn noise(x: f32, y: f32, s: i32) -> f32 {
  let xi = i32(floor(x)); let yi = i32(floor(y)); var a = x - floor(x); var b = y - floor(y); a = a * a * (3.0 - 2.0 * a); b = b * b * (3.0 - 2.0 * b);
  return mix(mix(r2(xi + s * 131, yi), r2(xi + 1 + s * 131, yi), a), mix(r2(xi + s * 131, yi + 1), r2(xi + 1 + s * 131, yi + 1), a), b);
}
fn sq_of(x: f32, y: f32) -> i32 {
  let c = i32(floor(x / 16.0)) - g[G_SQX]; let r = i32(floor(y / 16.0)) - g[G_SQY]; if (c < 0 || r < 0 || c >= g[G_SQW] || r >= g[G_SQH]) { return 0; }
  let k = r * g[G_SQW] + c; return (g[g[G_SQ] + (k >> 4u)] >> (u32(k & 15) * 2u)) & 3;
}
fn waved(x: f32, y: f32) -> vec2<f32> {
  let a = vec2(noise(x / 10.0, y / 10.0, 1), noise(x / 10.0, y / 10.0, 2)) - 0.5; let b = vec2(noise(x / 3.7, y / 3.7, 3), noise(x / 3.7, y / 3.7, 4)) - 0.5;
  return vec2(x, y) + clamp(a * 13.0 + b * 4.0, vec2(-6.0), vec2(6.0));
}
// colour of the floor at a place, with its paint, the bulge of a diver and the wake
fn floor_colour(f: i32, x: f32, y: f32) -> i32 {
  if (f == g[G_SKYFLAT]) { return 0; }
  let c = flat_at(f, x, y); if (g[G_NY] + g[G_NT] == 0) { return c; }
  let w = waved(x, y); var side = sq_of(w.x, w.y);
  if (side != 1) { for (var i = 0; i < g[CAM + 26]; i++) { let q = CAM + 60 + i * 4; if (length(vec2(x - bitcast<f32>(g[q]), y - bitcast<f32>(g[q + 1]))) < 16.0) { side = 1; } } }
  if (side == 0) { return c; }
  let r = pic[FLR + (f & 4095)]; let lo = f32(r & 255u); let hi = f32((r >> 8u) & 255u); let l = f32(pic[LUM + c]);
  var k = 6.0 - (l - (lo + hi) * 0.5) / max((hi - lo) * 0.5, 24.0) * 3.6;
  k = clamp(k + (noise(x / 9.0, y / 9.0, 7) - 0.5) * 2.4, 3.0, 11.0);
  if (sq_of(w.x + 1.6, w.y - 1.6) != side) { k += 3.0; } else if (sq_of(w.x - 1.8, w.y + 1.8) != side) { k -= 3.0; }
  let cx = i32(floor(x / 11.0)); let cy = i32(floor(y / 11.0)); let h = h2(cx, cy + 977);
  if ((h & 7u) == 0u) { let dx = x - (f32(cx) * 11.0 + 3.0 + f32((h >> 4u) & 7u) * 0.7); let dy = y - (f32(cy) * 11.0 + 3.0 + f32((h >> 8u) & 7u) * 0.7); if (dx * dx * 0.4 + dy * dy + dx * dy * 0.5 < 0.7 + f32((h >> 12u) & 3u) * 0.45) { k = 0.6; } }
  for (var i = 0; i < g[CAM + 26]; i++) {
    let q = CAM + 60 + i * 4; let ex = x - bitcast<f32>(g[q]); let ey = y - bitcast<f32>(g[q + 1]); let d = sqrt(ex * ex + ey * ey); let v = vec2(bitcast<f32>(g[q + 2]), bitcast<f32>(g[q + 3])); let sp = length(v);
    if (d < 16.0) { k = 5.5 - (ey - ex) / 16.0 * 4.5 * (0.4 + d / 16.0); if (d > 14.2) { k += 3.0; } if (length(vec2(ex + 5.0, ey - 5.0)) < 2.6) { k = 0.0; } }
    else if (sp > 1.0) { let a = -(ex * v.x + ey * v.y) / sp; let b = abs(ex * v.y - ey * v.x) / sp; let ln = min(sp * 7.0, 80.0); if (a > 0.0 && a < ln) { let o = b - (13.0 + a * 0.22); if (abs(o) < 2.2) { k += select(3.5, -4.5, o < 0.0) * (1.0 - a / ln); } else if (b < 12.0) { k += sin(a * 0.55 - f32(g[G_CLOCK]) * 0.5) * 2.2 * (1.0 - a / ln); } } }
  }
  return select(192, 208, side == 1) + clamp(i32(round(k)), 0, 15);
}
// ---- along a line through the map: every wall that is crossed, in order
var<private> wx: i32; var<private> wy: i32; var<private> wd: vec2<f32>; var<private> wc: vec2<i32>; var<private> wt: vec2<f32>; var<private> wdt: vec2<f32>; var<private> wst: vec2<i32>; var<private> wt0: f32; var<private> wend: bool; var<private> wmin: f32;
var<private> whl: array<i32, 32>; var<private> wht: array<f32, 32>; var<private> whn: i32; var<private> wrec: array<i32, 8>; var<private> wri: i32; var<private> wsteps: i32;
var<private> hitl: i32; var<private> hitt: f32; var<private> hitback: bool;    // answer: line, distance, seen from its back
fn wk_start(x: i32, y: i32, dir: vec2<f32>, tmin: f32) {
  wx = x; wy = y; wd = dir; wmin = tmin; wend = false; whn = 0; wri = 0; wsteps = 0; for (var i = 0; i < 8; i++) { wrec[i] = 0; }
  let ox = fx(x - g[G_BMX]); let oy = fx(y - g[G_BMY]); var t = tmin; let lim = vec2(f32(g[G_BMW]) * 128.0, f32(g[G_BMH]) * 128.0);
  // from outside: go to the edge of the map first
  for (var a = 0; a < 2; a++) { let o = select(oy, ox, a == 0); let d = dir[a]; if (d > 0.0 && o + d * t < 0.0) { t = max(t, -o / d); } if (d < 0.0 && o + d * t > lim[a]) { t = max(t, (lim[a] - o) / d); } }
  wt0 = t; let p = vec2(ox, oy) + dir * t; wc = vec2(clamp(i32(floor(p.x / 128.0)), 0, g[G_BMW] - 1), clamp(i32(floor(p.y / 128.0)), 0, g[G_BMH] - 1));
  wst = vec2(select(-1, 1, dir.x > 0.0), select(-1, 1, dir.y > 0.0));
  wt = vec2(1e30, 1e30); wdt = vec2(1e30, 1e30);
  if (dir.x != 0.0) { wdt.x = 128.0 / abs(dir.x); wt.x = (f32(wc.x + select(0, 1, dir.x > 0.0)) * 128.0 - ox) / dir.x; }
  if (dir.y != 0.0) { wdt.y = 128.0 / abs(dir.y); wt.y = (f32(wc.y + select(0, 1, dir.y > 0.0)) * 128.0 - oy) / dir.y; }
}
fn wk_next() -> bool {
  loop {
    if (whn > 0) {
      var b = 0; for (var i = 1; i < whn; i++) { if (wht[i] < wht[b]) { b = i; } }
      hitl = whl[b]; hitt = wht[b]; whn--; whl[b] = whl[whn]; wht[b] = wht[whn]; wrec[wri & 7] = hitl; wri++;
      hitback = fx(g[hitl + L_DX]) * wd.y - fx(g[hitl + L_DY]) * wd.x <= 0.0; return true;
    }
    if (wend) { hitl = 0; return false; }
    let t1 = min(wt.x, wt.y); let k = wc.y * g[G_BMW] + wc.x;
    var p = g[G_BMAP] + g[g[G_BMAP] + 4 + k];
    for (var i = 0; i < 400; i++) {
      let n = g[p]; p++; if (n == -1) { break; }
      let l = g[G_LINES] + n * LS; let x1 = fx(g[l] - wx); let y1 = fx(g[l + 1] - wy); let x2 = fx(g[l + 2] - wx); let y2 = fx(g[l + 3] - wy);
      let s1 = wd.x * y1 - wd.y * x1; let s2 = wd.x * y2 - wd.y * x2; if ((s1 >= 0.0) == (s2 >= 0.0)) { continue; }
      let ex = x2 - x1; let ey = y2 - y1; let t = (x1 * ey - y1 * ex) / (wd.x * ey - wd.y * ex);
      if (t < max(wmin + 0.001, wt0 - 0.02) || t > t1 + 0.02 || whn >= 32) { continue; }
      var old = false; for (var j = 0; j < 8; j++) { if (wrec[j] == l) { old = true; } } if (old) { continue; }
      whl[whn] = l; wht[whn] = t; whn++;
    }
    wt0 = t1; wsteps++;
    if (wt.x < wt.y) { wc.x += wst.x; wt.x += wdt.x; } else { wc.y += wst.y; wt.y += wdt.y; }
    if (wc.x < 0 || wc.y < 0 || wc.x >= g[G_BMW] || wc.y >= g[G_BMH] || wsteps > 600) { wend = true; }
  }
  return false;
}
fn blocks_view(l: i32) -> bool { let b = g[l + L_BS]; if (b == 0) { return true; } let f = g[l + L_FS]; return min(g[f + C_CEIL], g[b + C_CEIL]) <= max(g[f + C_FLOOR], g[b + C_FLOOR]); }
// ---- what the viewed player sees and knows (views section 4). Places are relative to the body.
fn seen_from_body(x: f32, y: f32) -> bool {
  if (x == 0.0 && y == 0.0) { return true; }
  let a = (i32(floor(atan2(y, x) * 1303.7972938)) + 8192) & 8191; let l = i32(pic[VISB + a * 2]); if (l == 0) { return true; }
  let vx = fx(g[l] - g[U_VBX]); let vy = fx(g[l + 1] - g[U_VBY]); let ex = fx(g[l + L_DX]); let ey = fx(g[l + L_DY]); let m = 1.0 / sqrt(ex * ex + ey * ey);
  let s0 = (ex * -vy - ey * -vx) * m; let s = (ex * (y - vy) - ey * (x - vx)) * m; return select((s < 0.5), (s > -0.5), s0 >= 0.0);
}
fn lists(k: i32, s: i32) -> bool { let a = pic[KNOWN + k * 3 + 1]; let b = pic[KNOWN + k * 3 + 2]; let v = u32(s + 1); return (a & 0xffffu) == v || (a >> 16u) == v || (b & 0xffffu) == v || (b >> 16u) == v; }
fn known(x: f32, y: f32, sec: i32) -> bool {     // map units
  if (g[U_VALLMAP] != 0) { return true; }
  let c = i32(floor(x / 16.0)) - g[G_SQX]; let r = i32(floor(y / 16.0)) - g[G_SQY]; let w = g[G_SQW]; let h = g[G_SQH]; if (c < 0 || r < 0 || c >= w || r >= h || w * h > KNOWNN) { return false; }
  let k = r * w + c; let s = (sec - g[G_SECS]) / CS; if (lists(k, s)) { return true; } if (pic[KNOWN + k * 3] == 0u) { return false; }
  return (c > 0 && lists(k - 1, s)) || (c < w - 1 && lists(k + 1, s)) || (r > 0 && lists(k - w, s)) || (r < h - 1 && lists(k + w, s));
}
// splats on walls near a place along a line
var<private> spn: i32; var<private> spw: array<i32, 12>;
fn find_splats(l: i32, side: i32, along: f32) {
  spn = 0; var w = g[l + L_SPLAT];
  for (var i = 0; i < 200 && w != 0 && spn < 12; i++) { if (g[w] == l && g[w + 1] == side && abs(along - f32(g[w + 2])) < 33.0) { spw[spn] = w; spn++; } w = g[w + 7]; }
}
// part: 0 middle 1 upper 2 lower. cz and fz: ceiling and floor behind, with which a splat on these parts moves
fn wall_colour(c: i32, along: f32, z: f32, part: i32, cz: f32, fz: f32) -> i32 {
  var side = 0; var edge = true; var wet = false;
  for (var i = 0; i < spn; i++) {
    let w = spw[i]; let v = g[w + 4]; let rel = (v >> 12u) & 3; if (rel != part) { continue; } let sd2 = (v >> 8u) & 3; if (side != 0 && sd2 != side) { continue; }
    let r = min(f32(v & 255), 32.0); let sd = (v >> 16u) & 0xffff; let du = along - f32(g[w + 2]); var dz = z - f32(g[w + 3]); if (rel == 1) { dz -= cz; } if (rel == 2) { dz -= fz; }
    let d = length(vec2(du, dz)); let an = atan2(dz, du) / 6.2831853 + 0.5; let sw = (sd * 37) & 1023;
    // a ragged round edge: the pattern goes once around without a seam
    let a1 = an * 9.0; let n1 = mix(r2(i32(a1), sw), r2((i32(a1) + 1) % 9, sw), smoothstep(0.0, 1.0, fract(a1))); let a2 = an * 23.0; let n2 = mix(r2(i32(a2), sw + 1), r2((i32(a2) + 1) % 23, sw + 1), smoothstep(0.0, 1.0, fract(a2)));
    let rr = r * (0.6 + 0.22 * n1 + 0.18 * n2 * n2); var inside = d < rr; var e = d > rr - 1.2;
    if (!inside && d < r * 1.05) { let cell = vec2<i32>(floor(vec2(du, dz) / 6.0)); let h = h2(cell.x + sw, cell.y); if ((h & 3u) == 0u) { let o = vec2(du, dz) - (vec2<f32>(cell) + 0.5) * 6.0; inside = length(o) < 0.8 + f32((h >> 4u) & 7u) * 0.2; e = false; } }
    if (!inside && dz < 0.0) {
      for (var k = 0; k < 3; k++) { let h = h2(sw, k + 5); if (k == 2 && (h & 1u) == 0u) { continue; }
        let ox = (f32(k) - 0.9 + f32((h >> 2u) & 15u) / 15.0 * 0.9 - 0.45) * r * 0.46; let full = r * (0.75 + f32((h >> 8u) & 15u) / 14.0); let len = full * min(1.0, f32(g[G_CLOCK] - g[w + 5] + 8) / (30.0 + f32((h >> 12u) & 31u)));
        let half = (0.55 + r * 0.022) * (1.0 + 0.5 * clamp(1.0 + dz / len, 0.0, 1.0)); if ((abs(du - ox) < half && dz > -len) || length(vec2(du - ox, (dz + len) * 0.7)) < half * 1.45) { inside = true; e = du - ox > half * 0.35; } } }
    if (!inside) { continue; }
    side = sd2; edge = edge && e; let gl = vec2<i32>(floor(vec2(du, dz) / 7.0)); let hg = h2(gl.x * 3 + sw, gl.y); if (hg % 13u == 0u && d < rr - 3.0) { let o = vec2(du, dz) - (vec2<f32>(gl) + 0.3 + vec2(f32((hg >> 8u) & 7u), f32((hg >> 12u) & 7u)) * 0.06) * 7.0; wet = wet || o.x * o.x * 0.35 + o.y * o.y < 0.9; }
  }
  if (side == 0) { return c; }
  var k = 6.4 - (lum(c) - 0.27) * 9.0; k = clamp(k, 3.0, 10.0); if (edge) { k += 2.6; } if (wet) { k = 1.0; }
  return select(192, 208, side == 1) + clamp(i32(k), 0, 15);
}

// Once per picture: where the camera is, which objects are in the picture, the aiming mark
const BLOODY = array<i32, 40>(10, 12, 15, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 36, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 73, 74, 75, 76, 77, 78, 79, 80, 81);
fn opening_holds(l: i32, z: f32) -> bool { let b = g[l + L_BS]; if (b == 0) { return false; } let f = g[l + L_FS]; return z < fx(min(g[f + C_CEIL], g[b + C_CEIL])) && z > fx(max(g[f + C_FLOOR], g[b + C_FLOOR])); }
fn follow(have: f32, want: f32, least: f32, most: f32, n: i32) -> f32 {
  var h = have; for (var i = 0; i < n; i++) { let d = want - h; var s = max(abs(d) * 0.25, least); if (s > abs(d)) { s = abs(d); } h += select(-s, s, d > 0.0); }
  return clamp(h, want - most, want + most);
}
var<private> n: i32;
fn add(k: i32, depth: f32) -> i32 {  // keeps the list sorted from far to near; returns the place
  if (n >= SPLN - 1) { return -1; } var i = n; n++;
  for (; i > 0; i--) { let q = SPL + (i - 1) * 16; if (bitcast<f32>(g[q + 7]) >= depth) { break; } for (var j = 0; j < 16; j++) { g[q + 16 + j] = g[q + j]; } }
  let q = SPL + i * 16; for (var j = 0; j < 16; j++) { g[q + j] = 0; } g[q] = k; g[q + 7] = bitcast<i32>(depth); return q;
}
fn f2i(v: f32) -> i32 { return bitcast<i32>(v); }
// 0 as it is, 1 orange, 2 blue
fn tint(o: i32) -> i32 {
  let t = g[o + M_TYPE]; let w = g[o + M_TARGET]; var mine = false; if (w != 0) { mine = g[w + M_PLAYER] != 0; }
  switch (t) {
    case MT_PLASMA_SHOT, MT_BFG_SHOT, MT_BFG_HIT, MT_BULLET_PUFF: { return 1; }
    case MT_BLOOD: { return select(1, 2, g[o + M_SPOPT] == 2); }
    case MT_ROCKET: { return select(2, 1, mine) + select(4, 0, g[o + M_STATE] != ti(t, TI_SPAWN)); }
    case MT_IMP_SHOT, MT_CACODEMON_SHOT, MT_BARON_SHOT, MT_REVENANT_MISSILE, MT_ARACHNOTRON_SHOT, MT_MANCUBUS_SHOT, MT_ARCH_VILE_FIRE, MT_SMOKE: { return 2; }
    default: { return 0; }
  }
}
@compute @workgroup_size(1) fn main() {
  // what animations show now
  for (var i = 0; i < NANIM; i++) { let q = ANIMB + i * 3; let c = g[q + 2]; if (c < 2) { continue; } for (var k = 0; k < c; k++) { let b = select(4096, 0, g[q] == 1) + g[q + 1] + k; pic[TRN + (b & 8191)] = u32((g[G_ANIMCLOCK] / 8 + g[q + 1] + k) % c - k); } }
  if (g[G_PHASE] != 1) { return; }
  let p = pofs(g[G_VIEWPL]); let mo = g[p + P_MO]; let view = g[G_VIEW]; let steps = g[U_PICTICS]; let bx = fx(g[mo + M_X]); let by = fx(g[mo + M_Y]); let bz = fx(g[mo + M_Z]);
  let a = f32(u32(g[mo + M_ANG]) >> 8u) * 6.283185307 / 16777216.0; var ca = cos(a); var sa = sin(a); let floorz = fx(g[mo + M_FLOORZ]);
  let far = length(vec2(bx - cf(44), by - cf(45))) > 64.0 * f32(steps) || g[U_CAMRESET] != 0; g[U_CAMRESET] = 0; setcf(44, bx); setcf(45, by);
  g[CAM + 13] = g[p + P_XLIGHT]; g[CAM + 14] = g[p + P_FIXCM]; let zoom = 1.0 + 0.5 * f32(g[U_ZOOM]); setcf(15, zoom); setcf(16, bx); setcf(17, by);
  // divers
  var nd = 0; for (var i = 0; i < 4; i++) { let q = pofs(i); if (g[q + P_IN] != 0 && g[q + P_DIVE] != 0) { let m = g[q + P_MO]; let o = CAM + 60 + nd * 4; g[o] = f2i(fx(g[m + M_X])); g[o + 1] = f2i(fx(g[m + M_Y])); g[o + 2] = f2i(fx(g[m + M_MX])); g[o + 3] = f2i(fx(g[m + M_MY])); nd++; } } g[CAM + 26] = nd;
  var ex = bx; var ey = by; var ez = fx(g[p + P_VIEWZ]); var vw = 640; var vh = 336; var left = 0; var top = 0; var focal = 320.0; g[CAM + 12] = 320; g[CAM + 11] = 1; var chess = 0;
  if (view == 0) {
    let b = g[G_BLOCKS]; vw = min(b * 32, 320); vh = select(select((168 * b / 10) & ~7, 168, b == 10), 200, b == 11); if (b > 9) { vw = 320; } left = (320 - vw) / 2; top = select(select((168 - vh) / 2, 0, b >= 10), 0, b >= 10);
    g[CAM + 12] = vw; g[CAM + 11] = 1 + g[G_DETAIL]; focal = f32(vw) * 0.5; ez = mix(ez, floorz + 12.0, f32(g[p + P_DIVET]) / 8.0);
  }
  if (view == 1) {
    let z = follow(select(cf(40), bz, far), bz, 1.0, 24.0, select(steps, 0, far)); setcf(40, z); ez = z + 53.0;
    let d = vec2(-112.0 * ca + 20.0 * sa, -112.0 * sa - 20.0 * ca); let len = length(d); var dist = len;
    wk_start(g[mo + M_X], g[mo + M_Y], d / len, 0.0); for (var i = 0; i < 60; i++) { if (!wk_next()) { break; } if (hitt > len + 8.0) { break; } if (!opening_holds(hitl, ez)) { let lx = fx(g[hitl + L_DX]); let ly = fx(g[hitl + L_DY]); let sn = abs(d.x * ly - d.y * lx) / (len * max(length(vec2(lx, ly)), 0.001)); dist = clamp(hitt - 8.0 / max(sn, 0.07), 0.0, len); break; } }
    if (!far) { dist = min(dist, cf(41) + 8.0 * f32(steps)); } setcf(41, dist); ex = bx + d.x / len * dist; ey = by + d.y / len * dist;
    let s = g[subsec_at(i32(ex * 65536.0), i32(ey * 65536.0))]; let lo = fx(g[s + C_FLOOR]) + 8.0; let hi = fx(g[s + C_CEIL]) - 8.0; ez = select(clamp(ez, lo, max(lo, hi)), (lo + hi) * 0.5, lo > hi); chess = select(select(0, 1, dist < 48.0), 2, dist < 24.0);
  }
  if (view >= 2) { let h = follow(select(cf(42), floorz, far), floorz, 4.0, 1e6, select(steps, 0, far)); let c = clamp(h, bz - 64.0, bz + 64.0); setcf(42, c); setcf(18, c); ez = c; }
  setcf(0, ex); setcf(1, ey); setcf(2, ez); setcf(3, ca); setcf(4, sa); g[CAM + 5] = vw; g[CAM + 6] = vh; g[CAM + 7] = left; g[CAM + 8] = top; g[CAM + 9] = g[U_PW]; setcf(10, focal); g[CAM + 25] = chess;
  g[CAM + 27] = i32(ex * 65536.0); g[CAM + 28] = i32(ey * 65536.0); if (view == 0) { g[CAM + 27] = g[mo + M_X]; g[CAM + 28] = g[mo + M_Y]; }
  // the heights that matter in view 2
  var lo = 1e9; var hi = -1e9; for (var i = 0; i < g[G_NUMSEC]; i++) { let q = g[G_SECS] + i * CS; lo = min(lo, fx(g[q + C_FLOOR])); hi = max(hi, fx(g[q + C_FLOOR]) + 100.0); } setcf(30, lo); setcf(31, hi);
  // objects
  n = 0; let cx = f32(vw) * 0.5; let cy = f32(vh) * 0.5;
  for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) {
    if (g[o] != K_MOBJ || (g[o + M_FLAGS] & MF_NOSECTOR) != 0) { continue; }
    let me = o == mo; if (me && view == 0) { continue; } let t = g[o + M_TYPE]; let num = ti(t, TI_NUM); let pl = g[o + M_PLAYER];
    if (pl != 0 && g[pofs(pl - 1) + P_MO] == o && g[pofs(pl - 1) + P_DIVE] != 0) { continue; }
    if (num > 9 && (ti(t, TI_FLAGS) & (MF_SPECIAL | MF_COUNTKILL)) == 0) { var skip = false; for (var i = 0; i < 40; i++) { if (BLOODY[i] == num) { skip = true; } } if (skip) { continue; } }
    let x = fx(g[o + M_X]); let y = fx(g[o + M_Y]); let z = fx(g[o + M_Z]); var depth = 0.0; var sx = 0.0; var sy = 0.0; var sc = 1.0; var an = 0.0;
    if (view < 2) { let dx = x - ex; let dy = y - ey; depth = dx * ca + dy * sa; if (depth < 4.0) { continue; } let side = dx * sa - dy * ca; if (abs(side) > depth * 1.3 + 150.0) { continue; } sc = focal / depth; sx = cx + side * sc; sy = cy - (z - ez) * sc; an = atan2(dy, dx); if (me && chess == 2) { continue; } }
    else {
      let dx = x - bx; let dy = y - by; let vis = seen_from_body(dx, dy) || me; if (!vis) { continue; } sc = 0.75 * zoom;
      if (view == 2) { sx = 320.0 + (dx - dy) * 0.625 * zoom; sy = 168.0 - ((dx + dy) * 0.3125 + (z - ez) * 0.75) * zoom; depth = dx + dy; an = 0.785398; }
      else { sx = 320.0 + dx * sc; sy = 168.0 - (dy + max(0.0, z - fx(g[o + M_FLOORZ])) * 0.5) * sc; depth = dy; an = 1.570796; }
      if (sx < -150.0 || sx > 790.0 || sy < -10.0 || sy > 600.0) { continue; }
    }
    let spr = g[o + M_SPRITE]; let fr = g[o + M_FRAME] & 0x7fff; if (fr >= g[SPRB + spr * 2 + 1]) { continue; } let fq = SPRF + (g[SPRB + spr * 2] + fr) * 9;
    var rot = 0; if (g[fq] != 0) { let oa = f32(u32(g[o + M_ANG]) >> 8u) * 6.283185307 / 16777216.0; rot = i32(floor((an - oa) / 0.785398163 + 4.5 + 16.0)) & 7; }
    let lf = g[fq + 1 + rot]; if (lf < 0) { continue; } let s = (lf & 0xffff) - g[G_SPR0]; if (s < 0) { continue; } let wh = i32(atlas[SPT + s * 4 + 1]); let w = f32(wh & 0xffff); let lo2 = f32(i32(atlas[SPT + s * 4 + 2])); let to = f32(i32(atlas[SPT + s * 4 + 3]));
    let q = add(o, depth); if (q < 0) { continue; }
    g[q + 1] = s; g[q + 2] = lf >> 16u; let x1 = sx - lo2 * sc; g[q + 3] = f2i(x1); g[q + 4] = f2i(x1 + w * sc); g[q + 5] = f2i(sy - to * sc); g[q + 6] = f2i(sc);
    let sec = g[o + M_SEC]; var tb = 0; if (g[CAM + 14] != 0) { tb = g[CAM + 14]; } else if (g[o + M_FRAME] >= 0x8000) { tb = 0; } else if (view < 2) { tb = wall_table((g[sec + C_LIGHT] >> 4u) + g[CAM + 13], sc * select(1.0, 0.5, view == 1)); } else { tb = top_table(g[sec + C_LIGHT]); }
    g[q + 8] = tb; let live = (g[o + M_FLAGS] & MF_SHOOTABLE) != 0 && g[o + M_HEALTH] > 0; let surr = (g[o + M_FLAGS] & MF_SURR) != 0; let mon = (ti(t, TI_FLAGS) & MF_COUNTKILL) != 0 || t == MT_LOST_SOUL;
    g[q + 9] = select(0, 1, (g[o + M_FLAGS] & MF_SHADOW) != 0) | select(0, 2, me) | select(0, 4, live) | select(0, 8, surr) | select(0, 16, me && chess == 1);
    g[q + 10] = (g[o + M_FLAGS] >> 26u) & 3; var part = 0.0; if (mon) { part = select(clamp(1.0 - f32(g[o + M_HEALTH]) / f32(max(ti(t, TI_HEALTH), 1)), 0.0, 1.0), 1.0, surr); } g[q + 11] = f2i(part); g[q + 12] = g[o + M_SEED]; g[q + 13] = tint(o); g[q + 14] = f2i(z); g[q + 15] = f2i(z + fx(g[o + M_HEIGHT]));
    if (surr) { let hx = sx; let ty = sy - to * sc; let f = add(o, depth - 0.01); if (f >= 0) { g[f + 1] = -1; g[f + 3] = f2i(hx - 1.5 * sc); g[f + 4] = f2i(hx + 15.0 * sc); g[f + 5] = f2i(ty - 17.0 * sc); g[f + 6] = f2i(sc); g[f + 8] = tb; g[f + 12] = g[o + M_SEED]; g[f + 14] = f2i(z + 10.0); g[f + 15] = f2i(z + 40.0); } }
  }
  // the weapon in view 0
  if (view == 0 && g[p + P_DIVE] == 0) {
    for (var k = 0; k < 8; k += 4) {
      let st = g[p + P_PS + k]; if (st == 0) { continue; } let fq = SPRF + (g[SPRB + stf(st, 0) * 2] + (stf(st, 1) & 0x7fff)) * 9; let lf = g[fq + 1]; let s = (lf & 0xffff) - g[G_SPR0]; let wh = i32(atlas[SPT + s * 4 + 1]); let sc = f32(vw) / 320.0;
      let q = add(0, -1.0 - f32(k)); if (q < 0) { continue; } let x1 = cx + (fx(g[p + P_PS + k + 2]) - 160.0 - f32(i32(atlas[SPT + s * 4 + 2]))) * sc; g[q + 1] = s; g[q + 2] = lf >> 16u; g[q + 3] = f2i(x1); g[q + 4] = f2i(x1 + f32(wh & 0xffff) * sc);
      g[q + 5] = f2i(cy - (100.5 - fx(g[p + P_PS + k + 3]) + f32(i32(atlas[SPT + s * 4 + 3]))) * sc); g[q + 6] = f2i(sc);
      let sec = g[mo + M_SEC]; g[q + 8] = select(select(clamp(60 - 4 * clamp((g[sec + C_LIGHT] >> 4u) + g[CAM + 13], 0, 15) - 160 * 47 / vw, 0, 31), 0, stf(st, 1) >= 0x8000), g[CAM + 14], g[CAM + 14] != 0);
      let iv = g[p + P_POW + 2]; g[q + 9] = select(0, 1, iv > 128 || (iv & 8) != 0); g[q + 13] = select(0, 1, k == 4 && (g[p + P_READY] == 5 || g[p + P_READY] == 6));
    }
  }
  g[CAM + 22] = n;
  // aiming mark of view 1 (views section 3)
  g[CAM + 20] = -100; if (view != 1 || g[p + P_HEALTH] <= 0) { return; }
  let sz = fx(g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u)) + 8.0; let dir = vec2(ca, sa); var tops = 100.0 / 160.0; var bots = -100.0 / 160.0; var slope = 0.0;
  var ob: array<i32, 48>; var ot: array<f32, 48>; var no = 0;
  for (var o = g[G_HEAD]; o != 0 && no < 48; o = g[o + M_TNEXT]) { if (g[o] != K_MOBJ || o == mo || (g[o + M_FLAGS] & MF_SHOOTABLE) == 0) { continue; } let d = vec2(fx(g[o + M_X] - g[mo + M_X]), fx(g[o + M_Y] - g[mo + M_Y])); let al = dot(d, dir); let r = fx(g[o + M_RADIUS]); if (al > 0.0 && al < 1060.0 && abs(d.x * sa - d.y * ca) < r * (abs(ca) + abs(sa))) { ob[no] = o; ot[no] = al; no++; } }
  var done = 0u; var limit = 1024.0;
  wk_start(g[mo + M_X], g[mo + M_Y], dir, 0.0); var more = wk_next();
  for (var i = 0; i < 300; i++) { var b = -1; for (var k = 0; k < no; k++) { if ((done & (1u << u32(k & 31))) == 0u && k < 32) { if (b < 0) { b = k; } else if (ot[k] < ot[b]) { b = k; } } }
    let lt = select(1e9, hitt, more); let bt = select(1e9, ot[max(b, 0)], b >= 0); if (min(lt, bt) > 1024.0) { break; }
    if (bt < lt) { done |= 1u << u32(b); let o = ob[b]; let u1 = min((fx(g[o + M_Z] + g[o + M_HEIGHT]) - sz) / bt, tops); let d1 = max((fx(g[o + M_Z]) - sz) / bt, bots); if (u1 < d1) { continue; } slope = (u1 + d1) * 0.5; break; }
    let b2 = g[hitl + L_BS]; let f = g[hitl + L_FS]; if (b2 == 0) { break; } let ot2 = fx(min(g[f + C_CEIL], g[b2 + C_CEIL])); let ob2 = fx(max(g[f + C_FLOOR], g[b2 + C_FLOOR])); if (ot2 <= ob2) { break; }
    if (g[f + C_FLOOR] != g[b2 + C_FLOOR]) { bots = max(bots, (ob2 - sz) / hitt); } if (g[f + C_CEIL] != g[b2 + C_CEIL]) { tops = min(tops, (ot2 - sz) / hitt); } if (tops <= bots) { break; } more = wk_next();
  }
  done = 0u; var at = -1.0; wk_start(g[mo + M_X], g[mo + M_Y], dir, 0.0); more = wk_next();
  for (var i = 0; i < 300; i++) { var b = -1; for (var k = 0; k < min(no, 32); k++) { if ((done & (1u << u32(k))) == 0u) { if (b < 0) { b = k; } else if (ot[k] < ot[b]) { b = k; } } }
    let lt = select(1e9, hitt, more); let bt = select(1e9, ot[max(b, 0)], b >= 0); if (min(lt, bt) > limit) { break; }
    if (bt < lt) { done |= 1u << u32(b); let o = ob[b]; if ((fx(g[o + M_Z] + g[o + M_HEIGHT]) - sz) / bt < slope || (fx(g[o + M_Z]) - sz) / bt > slope) { continue; } at = bt - 10.0; break; }
    let z = sz + slope * hitt; let f = g[hitl + L_FS]; let b2 = g[hitl + L_BS]; var stop = b2 == 0; if (b2 != 0) { stop = z < fx(max(g[f + C_FLOOR], g[b2 + C_FLOOR])) || z > fx(min(g[f + C_CEIL], g[b2 + C_CEIL])); }
    if (stop) { let near = select(f, b2, hitback); if (near != 0) { let sky = g[near + C_CPIC] == g[G_SKYFLAT]; var other = false; if (b2 != 0) { other = g[b2 + C_CPIC] == g[G_SKYFLAT] && g[f + C_CPIC] == g[G_SKYFLAT] && z > fx(min(g[f + C_CEIL], g[b2 + C_CEIL])); } if (!(sky && z > fx(g[near + C_CEIL])) && !other) { at = hitt - 2.0; } } break; } more = wk_next();
  }
  if (at < 0.0) { return; }
  let px = bx + ca * at - ex; let py = by + sa * at - ey; let d = px * ca + py * sa; if (d < 2.0) { return; } g[CAM + 20] = i32(round(cx + (px * sa - py * ca) * focal / d)); g[CAM + 21] = i32(round(cy - (sz + slope * at - ez) * focal / d));
}
