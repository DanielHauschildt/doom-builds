const T_SINE = 20480;
const T_ATAN = 30720;
const T_RND = 32769;
const T_STATES = 33025;
const T_THINGS = 40761;
const sfx_itemup = 32;
const sfx_tink = 87;
const T_SNDPRI = 44121;
const T_SNDNAME = 44230;
const TX_MARKED_SPOT = 52;
const TX_EMPTY_SLOT = 86;
const TX_QUIT_ENDING = 87;
const TX_TITLE_E1M1 = 124;
const TX_TITLE_EPISODE_5 = 160;
const TX_TITLE_MAP01 = 161;
const TX_CAST_ZOMBIEMAN = 279;
const TX_V_ALL_CLEAR = 298;
const TX_V_HOLD_USE_TO_LEAVE = 299;
const TX_V_PAINT = 301;
const TX_V_LEFT = 302;
const TX_V_STORM = 303;
const TX_V_PAINTED = 304;
const T_TEXT = 44896;
const T_TEXTB = 46436;
const T_GAMMA = 56689;
const M_X = 3;
const M_Y = 4;
const M_ANG = 6;
const C_FLOOR = 0;
const C_CEIL = 1;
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
const P_HEALTH = 7;
const P_ARMOR = 8;
const P_AMMO = 12;
const P_MAXA = 16;
const P_OWN = 20;
const P_KEYS = 29;
const P_POW = 35;
const P_RED = 45;
const P_BONUS = 46;
const P_FRAGS = 62;
const P_DIDSEC = 66;
const P_MSG = 67;
const P_METER = 73;
const G_CHEATCODE = 16;
const G_CHEATPOS = 208;
const U_WAN = 700;
const G_NY = 240;
const G_NT = 241;
const G_SQY = 242;
const G_SQW = 243;
const G_SQX = 244;
const G_BMX = 245;
const G_BMY = 246;
const G_LINES = 248;
const G_NET = 249;
const G_CONSOLE = 250;
const G_DM = 251;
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
const G_SQH = 279;
const G_SECS = 280;
const G_NIN = 289;
const G_COUNTDOWN = 290;
const G_SQ = 291;
const G_CLOCK = 292;
const G_EPISODE = 293;
const G_MAP = 294;
const G_EDITION = 295;
const G_LEFT = 296;
const G_LASTMAP = 297;
const G_NEXTMAP = 298;
const G_MENU = 299;
const G_PAUSED = 300;
const G_SKYFLAT = 303;
const G_RND2 = 326;
const G_BMW = 330;
const G_BMH = 331;
const G_BMAP = 332;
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
const U_CMAP = 750;
const U_PLAY = 751;
const U_VBX = 761;
const U_VBY = 762;
const U_QSLOT = 768;
const U_FACE = 769;
const U_MSGON = 770;
const U_MSGTX = 771;
const U_MSGN = 772;
const U_WIPH = 773;
const U_WIMODE = 774;
const U_WIP = 775;
const U_WIT = 776;
const U_WIPAR = 777;
const U_WIFR = 778;
const U_WIPTR = 779;
const U_FTEXT = 780;
const U_FST = 781;
const U_FCNT = 782;
const U_CAN = 783;
const U_CAS = 784;
const U_SKULL = 785;
const U_ITEM = 786;
const U_ASK = 787;
const U_ASKT = 788;
const U_ASKW = 789;
const U_NOMSG = 790;
const U_SENS = 791;
const U_SFXV = 792;
const U_MUSV = 793;
const U_EDIT = 794;
const U_GAMMA = 795;
const U_PAGE = 796;
const U_DLN = 797;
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

// The list of what is drawn on the screen of 320 x 200: status bar, texts, menus, intermission, finale (chapter 10), and the palette
var<private> dn: i32; var<private> fa: array<i32, 3>;
fn item(k: i32, x: i32, y: i32, a: i32, b: i32, c: i32) { if (dn >= DLN) { return; } let q = DLB + dn * 6; dn++; g[q] = k; g[q + 1] = x; g[q + 2] = y; g[q + 3] = a; g[q + 4] = b; g[q + 5] = c; }
fn patch_at(p: i32, x: i32, y: i32, k: i32) { item(k, x - ws(p + 4), y - ws(p + 6), p, ws(p), ws(p + 2)); }
fn P(n: vec2<i32>, x: i32, y: i32) { item(16, x, y, n.x, n.y, 0); }      // the name is looked up at the end: calls cost a lot of compile time
fn look_up() { for (var i = 0; i < dn; i++) { let q = DLB + i * 6; let k = g[q]; if (k < 16) { continue; } var p = g[q + 3]; g[q] = 1; if (k == 16) { let l = lump(vec2(p, g[q + 4])); g[q + 4] = 0; if (l < 0) { continue; } p = lpos(l); } g[q + 1] -= ws(p + 4); g[q + 2] -= ws(p + 6); g[q + 3] = p; g[q + 4] = ws(p); g[q + 5] = ws(p + 2); } }
fn pw(n: vec2<i32>) -> i32 { let l = lump(n); if (l < 0) { return 0; } return ws(lpos(l)); }
fn phh(n: vec2<i32>) -> i32 { let l = lump(n); if (l < 0) { return 0; } return ws(lpos(l) + 2); }
fn full(n: vec2<i32>) { P(n, 0, 0); }
// ---- texts
fn chr(c0: i32, x: i32, y: i32) -> i32 { let c = upc(c0); if (c < 33 || c > 95) { return x + 4; } let p = g[FONT + c - 33]; if (p == 0) { return x + 4; } let w = ws(p); if (x + w > 320) { return 400; } item(17, x, y, p, 0, 0); return x + w; }
fn dec(v: i32, x0: i32, y: i32) -> i32 { var x = x0; var d = 1; while (v / d >= 10) { d *= 10; } for (; d > 0; d /= 10) { x = chr(48 + (v / d) % 10, x, y); } return x; }
fn hex(v: i32, x0: i32, y: i32) -> i32 { var x = x0; var on = false; for (var i = 7; i >= 0; i--) { let d = (v >> (u32(i) * 4u)) & 15; if (d != 0 || i == 0) { on = true; } if (on) { x = chr(select(48 + d, 87 + d, d > 9), x, y); } } return x; }
fn desc(q: i32, x0: i32, y: i32) -> i32 { var x = x0; for (var i = 0; i < g[q]; i++) { x = chr(g[q + 1 + i], x, y); } return x; }
fn txt(t: i32, x0: i32, y0: i32, most: i32, step: i32) -> i32 {
  var x = x0; var y = y0; var a = 0; let n = min(txlen(t), most);
  for (var i = 0; i < n; i++) { let c = txc(t, i); if (c == 10) { x = x0; y += step; continue; } if (x >= 400) { break; }
    if (c == 37 && i + 1 < txlen(t)) { let d = txc(t, i + 1); if (d == 120) { x = hex(fa[a], x, y); a++; i++; continue; } if (d == 115) { x = desc(SAVD + (g[U_QSLOT] - 1) * 25, x, y); i++; continue; } }
    x = chr(c, x, y); }
  return x;
}
fn linew(t: i32, from0: i32) -> i32 { var w = 0; for (var i = from0; i < txlen(t); i++) { let c = txc(t, i); if (c == 10) { break; } if (c == 37 && txc(t, i + 1) == 115) { let q = SAVD + (g[U_QSLOT] - 1) * 25; for (var k = 0; k < g[q]; k++) { w += chw(g[q + 1 + k]); } i++; continue; } w += chw(c); } return w; }
fn lines_of(t: i32) -> i32 { var n = 1; for (var i = 0; i < txlen(t); i++) { if (txc(t, i) == 10) { n++; } } return n; }
fn centered(t: i32, y0: i32, step: i32) -> i32 {
  var y = y0; var i = 0; let n = txlen(t);
  loop { var x = 160 - linew(t, i) / 2; while (i < n) { let c = txc(t, i); i++; if (c == 10) { break; } if (c == 37 && i < n) { if (txc(t, i) == 115) { x = desc(SAVD + (g[U_QSLOT] - 1) * 25, x, y); i++; continue; } } x = chr(c, x, y); } y += step; if (i >= n) { break; } }
  return y;
}
fn declen(v: i32) -> i32 { var n = 1; var d = v; while (d >= 10) { d /= 10; n++; } return n; }
// ---- numbers with graphics, ending at x
fn num(x0: i32, y: i32, v0: i32, places: i32, base: vec2<i32>, at: i32, minus: vec2<i32>) -> i32 {
  if (v0 == 1994) { return x0; } var v = abs(v0); if (v0 < 0 && places == 2) { v = min(v, 9); } if (v0 < 0 && places == 3) { v = min(v, 99); }
  let w = pw(base); var x = x0; for (var i = 0; i < select(places, 9, places <= 0); i++) { x -= w; P(nth(base, at, v % 10), x, y); v /= 10; if (v == 0) { break; } } if (v0 < 0) { P(minus, x - 8, y); x -= 8; } return x;
}
fn winum(x: i32, y: i32, v: i32) -> i32 { return num(x, y, v, 0, vec2<i32>(1431193943, 12365), 5, vec2<i32>(1229801815, 5461326)); }
fn percent(x: i32, y: i32, v: i32) { if (v < 0) { return; } P(vec2<i32>(1129335127, 21582), x, y); let r = winum(x, y, v); }
fn two(x: i32, y: i32, v: i32) -> i32 { let w = pw(vec2<i32>(1431193943, 12365)); P(nth(vec2<i32>(1431193943, 12365), 5, v % 10), x - w, y); P(nth(vec2<i32>(1431193943, 12365), 5, (v / 10) % 10), x - 2 * w, y); return x - 2 * w; }
fn witime(x0: i32, y: i32, v: i32) {
  if (v < 0) { return; } if (v > 3599) { P(vec2<i32>(1431521623, 5458755), x0 - pw(vec2<i32>(1431521623, 5458755)), y); return; }
  var x = two(x0, y, v % 60); x -= pw(vec2<i32>(1329809751, 5132108)); P(vec2<i32>(1329809751, 5132108), x, y); if (v >= 60) { x = two(x, y, v / 60); }
}
// ---- status bar (section 1)
fn status_bar() {
  let p = local(); let stn = vec2<i32>(1314149459, 3165525); let sm = vec2<i32>(1398363219, 810374478); let mi = vec2<i32>(1297372243, 1398099529); let none = vec2(0, 0); var r = 0;
  if (lump(vec2<i32>(1094866003, 82)) >= 0) { P(vec2<i32>(1094866003, 82), 0, 168); } else { P(vec2<i32>(1112364115, 5001793), 0, 168); P(vec2<i32>(1112364115, 5395009), 104, 168); }
  if (g[G_NET] != 0) { P(vec2<i32>(1111905363, 48), 143, 168); }
  r = num(44, 171, g[p + P_AMMO], 3, stn, 6, mi);
  let order = array<i32, 4>(0, 1, 3, 2); for (var i = 0; i < 4; i++) { r = num(288, 173 + i * 6, g[p + P_AMMO + order[i]], 3, sm, 7, none); r = num(314, 173 + i * 6, g[p + P_MAXA + order[i]], 3, sm, 7, none); }
  P(vec2<i32>(1347703891, 1414415186), 90, 171); r = num(90, 171, g[p + P_HEALTH], 3, stn, 6, mi); P(vec2<i32>(1347703891, 1414415186), 221, 171); r = num(221, 171, g[p + P_ARMOR], 3, stn, 6, mi);
  if (g[G_DM] == 0) { P(vec2<i32>(1380013139, 21325), 104, 168); for (var i = 0; i < 6; i++) { let own = g[p + P_OWN + i + 1] != 0 && (i != 5 || g[p + P_METER] >= 100); P(nth(select(vec2<i32>(1313297491, 3296597), vec2<i32>(1398363219, 843928910), own), select(6, 7, own), i), 111 + (i % 3) * 12, 172 + (i / 3) * 10); } }
  else { var f = 0; let me = g[G_CONSOLE]; for (var i = 0; i < 4; i++) { f += select(1, -1, i == me) * g[p + P_FRAGS + i]; } r = num(138, 171, f, 2, stn, 6, mi); }
  let k = g[U_FACE] & 15; let l = g[U_FACE] >> 4u; var fn2 = vec2<i32>(1397118035, 3158100); var at = 5;
  switch (k) { case 0, 1, 2: { fn2 = nth(fn2, 6, k); } case 3: { fn2 = vec2<i32>(1413895251, 3158098); } case 4: { fn2 = vec2<i32>(1413895251, 3158092); } case 5: { fn2 = vec2<i32>(1330009171, 810042197); at = 7; } case 6: { fn2 = vec2<i32>(1162237011, 3165270); at = 6; } case 7: { fn2 = vec2<i32>(1262900307, 810306633); at = 7; } case 8: { fn2 = vec2<i32>(1195791443, 3163215); at = -1; } default: { fn2 = vec2<i32>(1145459795, 809779525); at = -1; } }
  if (at >= 0) { fn2 = nth(fn2, at, l); } P(fn2, 143, 168);
  for (var i = 0; i < 3; i++) { if (g[p + P_KEYS + i + 3] != 0) { P(nth(vec2<i32>(1162564691, 3167065), 6, i + 3), 239, 171 + i * 10); } else if (g[p + P_KEYS + i] != 0) { P(nth(vec2<i32>(1162564691, 3167065), 6, i), 239, 171 + i * 10); } }
}
fn border() {
  let b = g[G_BLOCKS]; let w = b * 32; let h = (168 * b / 10) & ~7; let l = (320 - w) / 2; let t = (168 - h) / 2; let f = lpos(select(lump(vec2<i32>(1330596934, 845100882)), lump(vec2<i32>(1380864583, 4932431)), g[G_EDITION] == 3));
  item(3, 0, 0, f, 320, t); item(3, 0, t + h, f, 320, 168 - t - h); item(3, 0, t, f, l, h); item(3, l + w, t, f, 320 - l - w, h);
  for (var x = l; x <= l + w - 8; x += 8) { P(vec2<i32>(1380209218, 21599), x, t - 8); P(vec2<i32>(1380209218, 16991), x, t + h); } for (var y = t; y <= t + h - 8; y += 8) { P(vec2<i32>(1380209218, 19551), l - 8, y); P(vec2<i32>(1380209218, 21087), l + w, y); }
  P(vec2<i32>(1380209218, 5002335), l - 8, t - 8); P(vec2<i32>(1380209218, 5395551), l + w, t - 8); P(vec2<i32>(1380209218, 4997727), l - 8, t + h); P(vec2<i32>(1380209218, 5390943), l + w, t + h);
}
fn hudline(t: i32, v: i32, y: i32, pct: bool) {
  var w = linew(t, 0) + 4; var d = v; loop { w += chw(48 + d % 10); d /= 10; if (d == 0) { break; } } if (pct) { w += chw(37); }
  var x = txt(t, 319 - w, y, 99, 9); x = dec(v, x + 4, y); if (pct) { x = chr(37, x, y); }
}
fn level() {
  let amap = g[G_AMAP] != 0; let view = g[G_VIEW]; let p = local(); let mo = g[p + P_MO]; var r = 0;
  if (amap) { item(5, 0, 0, 0, 320, 168); } else if (view == 0 && g[G_BLOCKS] < 10) { border(); }
  if (amap || view > 0 || g[G_BLOCKS] < 11) { status_bar(); }
  if (g[U_MSGON] != 0 && g[U_MSGTX] >= 0) { fa = array<i32, 3>(g[mo + M_ANG], g[mo + M_X], g[mo + M_Y]); r = txt(g[U_MSGTX], 0, 0, 80, 9); if (g[U_MSGTX] == TX_MARKED_SPOT) { r = dec(g[U_MSGN], r + 4, 0); } }
  let hy = select(0, 8, r > 240);      // below a long message
  if (amap) { var t = TX_TITLE_MAP01 + g[G_MAP] - 1; if (g[G_EDITION] != 3) { t = select(TX_TITLE_E1M1 + (g[G_EPISODE] - 1) * 9 + g[G_MAP] - 1, TX_TITLE_EPISODE_5, g[G_EPISODE] > 4); } if (g[G_EDITION] != 3 || g[G_MAP] <= 32) { r = txt(t, 0, 160, 80, 9); } }
  hudline(TX_V_PAINT, g[G_NY] * 100 / max(g[G_NIN], 1), hy, true); hudline(TX_V_LEFT, g[G_LEFT], hy + 8, false); hudline(TX_V_STORM, g[p + P_METER], hy + 16, false);
  if (g[G_COUNTDOWN] >= 0) { r = centered(TX_V_ALL_CLEAR, 56, 9); r = centered(TX_V_HOLD_USE_TO_LEAVE, 66, 9); }
}
// ---- intermission (section 5)
const SPOTS = array<i32, 54>(185, 164, 148, 143, 69, 122, 209, 102, 116, 89, 166, 55, 71, 56, 135, 29, 71, 24, 254, 25, 97, 50, 188, 64, 128, 78, 214, 92, 133, 130, 208, 136, 148, 140, 235, 158, 156, 168, 48, 154, 174, 95, 265, 75, 130, 48, 279, 23, 198, 48, 140, 25, 281, 136);
const APOS = array<i32, 52>(224, 104, 184, 160, 112, 136, 72, 112, 88, 96, 64, 48, 192, 40, 136, 16, 80, 16, 64, 24, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 192, 144, 128, 136, 0, 0, 104, 168, 40, 136, 160, 96, 104, 80, 120, 32, 40, 0);
fn mapname(m: i32) -> vec2<i32> { if (g[G_EDITION] == 3) { return nth(nth(vec2<i32>(1279874883, 3158102), 5, (m - 1) / 10), 6, (m - 1) % 10); } return nth(nth(vec2<i32>(1447840087, 12336), 4, g[G_EPISODE] - 1), 5, m - 1); }
fn mid(n: vec2<i32>, y: i32) { P(n, (320 - pw(n)) / 2, y); }
fn fits(n: vec2<i32>, x: i32, y: i32) -> bool { let l = lump(n); if (l < 0) { return false; } let p = lpos(l); let a = x - ws(p + 4); let b = y - ws(p + 6); return a >= 0 && b >= 0 && a + ws(p) < 320 && b + ws(p + 2) < 200; }
fn finished() { let m = mapname(g[G_LASTMAP]); if (g[G_EDITION] == 3 && g[G_LASTMAP] == 33) { mid(vec2<i32>(4606295, 0), 2); return; } mid(m, 2); mid(vec2<i32>(4606295, 0), 2 + 5 * phh(m) / 4); }
fn inter() {
  let e = g[G_EPISODE]; let d2 = g[G_EDITION] == 3; let w = WIV + g[G_CONSOLE] * 8; let ph = g[U_WIPH];
  if (d2 || e > 3) { full(vec2<i32>(1163152969, 1128878162)); } else { full(nth(vec2<i32>(1095584087, 12368), 5, e - 1));
    for (var i = 0; i < select(select(6, 9, e == 2), 10, e == 1); i++) { let a = g[U_WAN + i]; if (a < 0) { continue; } let q = (e - 1) * 20 + i * 2; P(nth(nth(nth(vec2<i32>(809584983, 808464432), 3, e - 1), 5, select(i, 4, e == 2 && i == 8)), 7, a), APOS[q], APOS[q + 1]); } }
  if (ph == 1) {
    let mode = g[U_WIMODE]; let wn = pw(vec2<i32>(1431193943, 12365)); finished();
    if (mode == 0) {
      let h = 3 * phh(vec2<i32>(1431193943, 12365)) / 2; P(vec2<i32>(1397705047, 19284), 50, 50); percent(270, 50, g[w]); P(vec2<i32>(1397705047, 18772), 50, 50 + h); percent(270, 50 + h, g[w + 1]); P(vec2<i32>(1129531735, 3298386), 50, 50 + 2 * h); percent(270, 50 + 2 * h, g[w + 2]);
      let r = txt(TX_V_PAINTED, 50, 50 + 3 * h + 3, 99, 9); percent(270, 50 + 3 * h, g[U_WIP]); P(vec2<i32>(1230260567, 17741), 16, 168); witime(144, 168, g[U_WIT]); if (d2 || e < 4) { P(vec2<i32>(1095780695, 82), 176, 168); witime(304, 168, g[U_WIPAR]); }
    } else if (mode == 1) {
      let L = 32 + pw(vec2<i32>(1397118035, 3223636)) / 2 + select(32, 0, g[U_WIFR] != 0); let pc = pw(vec2<i32>(1129335127, 21582)); P(vec2<i32>(1397705047, 19284), L + 64 - pw(vec2<i32>(1397705047, 19284)), 50); P(vec2<i32>(1397705047, 18772), L + 128 - pw(vec2<i32>(1397705047, 18772)), 50); P(vec2<i32>(1397705047, 21332), L + 192 - pw(vec2<i32>(1397705047, 21332)), 50); if (g[U_WIFR] != 0) { P(vec2<i32>(1380338007, 21319), L + 256 - pw(vec2<i32>(1380338007, 21319)), 50); }
      var y = 50 + phh(vec2<i32>(1397705047, 19284)); for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let b = nth(vec2<i32>(1112560723, 48), 4, i); P(b, L - pw(b), y); if (i == g[G_CONSOLE]) { P(vec2<i32>(1397118035, 3223636), L - pw(b), y); } let v = WIV + i * 8; percent(L + 64 - pc, y + 10, g[v]); percent(L + 128 - pc, y + 10, g[v + 1]); percent(L + 192 - pc, y + 10, g[v + 2]); if (g[U_WIFR] != 0) { let r = winum(L + 256, y + 10, g[v + 4]); } y += 33; }
      var x = txt(TX_V_PAINTED, 120, 190, 99, 9); x = dec(max(g[U_WIP], 0), x + 4, 190); x = chr(37, x, 190);
    } else {
      P(vec2<i32>(1397573975, 21588), 269 - pw(vec2<i32>(1397573975, 21588)) / 2, 45); P(vec2<i32>(1229670743, 5460556), 10, 100); P(vec2<i32>(1129728343, 5459284), 5, 50);
      for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let x = 82 + 40 * i; let y = 68 + 33 * i; let b = nth(vec2<i32>(1112560723, 48), 4, i); let hw = pw(b) / 2; P(b, x - hw, 35); P(b, 42 - hw, y); if (i == g[G_CONSOLE]) { P(vec2<i32>(1145459795, 809779525), x - hw, 35); P(vec2<i32>(1397118035, 3223636), 42 - hw, y); }
        for (var k = 0; k < 4; k++) { if (g[pofs(k) + P_IN] != 0) { let r = num(82 + 40 * k + wn, y + 10, g[WIV + i * 8 + k], 2, vec2<i32>(1431193943, 12365), 5, vec2<i32>(1229801815, 5461326)); } } let r = num(269 + wn, y + 10, g[WIV + i * 8 + 4], 2, vec2<i32>(1431193943, 12365), 5, vec2<i32>(1229801815, 5461326)); }
    }
    return;
  }
  if (!d2 && e <= 3) {
    let last = select(g[G_LASTMAP], g[G_NEXTMAP] - 1, g[G_LASTMAP] == 9); for (var m = 1; m <= last; m++) { let q = (e - 1) * 18 + (m - 1) * 2; if (fits(vec2<i32>(1347635543, 5521740), SPOTS[q], SPOTS[q + 1])) { P(vec2<i32>(1347635543, 5521740), SPOTS[q], SPOTS[q + 1]); } }
    let q9 = (e - 1) * 18 + 16; if (g[local() + P_DIDSEC] != 0 && fits(vec2<i32>(1347635543, 5521740), SPOTS[q9], SPOTS[q9 + 1])) { P(vec2<i32>(1347635543, 5521740), SPOTS[q9], SPOTS[q9 + 1]); }
    if (ph == 3 || g[U_WIPTR] != 0) { let q = (e - 1) * 18 + (g[G_NEXTMAP] - 1) * 2; if (fits(vec2<i32>(1381321047, 12360), SPOTS[q], SPOTS[q + 1])) { P(vec2<i32>(1381321047, 12360), SPOTS[q], SPOTS[q + 1]); } else if (fits(vec2<i32>(1381321047, 12616), SPOTS[q], SPOTS[q + 1])) { P(vec2<i32>(1381321047, 12616), SPOTS[q], SPOTS[q + 1]); } }
  }
  if (!(d2 && g[G_NEXTMAP] == 31)) { let m = mapname(g[G_NEXTMAP]); mid(vec2<i32>(1313163607, 5391700), 2); mid(m, 2 + 5 * phh(m) / 4); }
}
fn finale() {
  let e = g[G_EPISODE]; let t = g[U_FTEXT];
  if (g[U_FST] == 0) {
    var f = vec2<i32>(1330596934, 945763410); let m = g[G_MAP];
    if (g[G_EDITION] != 3) { switch (e) { case 1: {} case 2: { f = vec2<i32>(1380730451, 3235638); } case 3: { f = vec2<i32>(1380730445, 3432248); } default: { f = vec2<i32>(1380730445, 3366712); } } }
    else { switch (m) { case 6: { f = vec2<i32>(1296649299, 3551557); } case 11: { f = vec2<i32>(1129271890, 3420491); } case 20: { f = vec2<i32>(1129271890, 3616843); } case 30: { f = vec2<i32>(1129271890, 3617099); } case 15: { f = vec2<i32>(1129271890, 3354955); } default: { f = vec2<i32>(1129271890, 3748171); } } }
    let l = lump(f); if (l >= 0) { item(3, 0, 0, lpos(l), 320, 200); } let r = txt(t, 10, 10, max((g[U_FCNT] - 10) / 3, 0), 11); return;
  }
  if (g[U_FST] == 2) {
    full(vec2<i32>(1397968706, 1262698818)); let r = centered(TX_CAST_ZOMBIEMAN + g[U_CAN], 180, 9); let s = g[U_CAS]; let fq = SPRF + (g[SPRB + stf(s, 0) * 2] + (stf(s, 1) & 0x7fff)) * 9; let lf = g[fq + 1]; patch_at(lpos(lf & 0xffff), 160, 170, select(1, 2, (lf >> 16u) != 0)); return;
  }
  switch (e) { case 1: { full(select(vec2<i32>(1347175752, 50), vec2<i32>(1145393731, 21577), g[G_EDITION] == 2)); } case 2: { full(vec2<i32>(1413695830, 844714575)); } case 4: { full(vec2<i32>(1346653765, 17225)); }
    case 3: { let s = clamp(320 - (g[U_FCNT] - 230) / 2, 0, 320); for (var i = 0; i < 2; i++) { let l = lump(select(vec2<i32>(1112884816, 49), vec2<i32>(1112884816, 50), i == 0)); if (l >= 0) { let p = lpos(l); item(1, i * 320 - s, 0, p, ws(p), ws(p + 2)); } } if (g[U_FCNT] >= 1130) { P(nth(vec2<i32>(809782853, 0), 3, clamp((g[U_FCNT] - 1180) / 5, 0, 6)), 108, 68); } }
    default: {} }
}
// ---- menus (section 4)
fn slider(x: i32, y: i32, n: i32, v: i32) { P(vec2<i32>(1213488973, 1280135749), x, y); for (var k = 0; k < n; k++) { P(vec2<i32>(1213488973, 1296912965), x + 8 + 8 * k, y); } P(vec2<i32>(1213488973, 1380799045), x + 8 + 8 * n, y); P(vec2<i32>(1213488973, 1330467397), x + 8 + 8 * v, y); }
fn menu() {
  let m = g[G_MENU]; let sk = nth(vec2<i32>(1263755085, 827083861), 7, g[U_SKULL]); let i = g[U_ITEM];
  if (g[U_ASK] != 0) { let t = g[U_ASKT]; let quit = g[U_ASKW] == 3; let n = lines_of(t) + select(0, 1 + lines_of(TX_QUIT_ENDING), quit); let y = centered(t, 100 - n * 7 / 2, 7); if (quit) { let r = centered(TX_QUIT_ENDING, y + 7, 7); } return; }
  var x = 0; var y = 0; let d2 = g[G_EDITION] == 3;
  switch (m) {
    case 1: { x = 97; y = select(64, 72, d2); P(vec2<i32>(1329880909, 19791), 94, 2); P(vec2<i32>(1196318541, 4541761), x, y); P(vec2<i32>(1347379021, 1313818964), x, y + 16); P(vec2<i32>(1330405197, 4670529), x, y + 32); P(vec2<i32>(1095982925, 4670806), x, y + 48); if (!d2) { P(vec2<i32>(1146249037, 1397311572), x, y + 64); } P(vec2<i32>(1431396173, 4674633), x, y + select(80, 64, d2)); if (d2 && i == 5) { y -= 16; } }
    case 2: { x = 48; y = 63; P(vec2<i32>(1346723661, 1146049353), 54, 38); for (var k = 0; k < select(3, 4, g[G_EDITION] == 2); k++) { P(nth(vec2<i32>(1346723661, 12617), 5, k), x, y + 16 * k); } }
    case 3: { x = 48; y = 63; P(vec2<i32>(1162764109, 18263), 96, 14); P(vec2<i32>(1263755085, 5000265), 54, 38); P(vec2<i32>(1263165261, 5000265), x, y); P(vec2<i32>(1330798413, 4736853), x, y + 16); P(vec2<i32>(1430806349, 21586), x, y + 32); P(vec2<i32>(1280663373, 4280916), x, y + 48); P(vec2<i32>(1296981837, 4543041), x, y + 64); }
    case 4: { x = 60; y = 37; P(vec2<i32>(1347379021, 1280595028), 108, 15); P(vec2<i32>(1313169229, 1296123716), x, y); P(vec2<i32>(1162698573, 4674387), x, y + 16); P(select(vec2<i32>(1397579597, 5132103), vec2<i32>(1397579597, 1179012935), g[U_NOMSG] != 0), 180, 53); P(vec2<i32>(1162108749, 1279869268), x, y + 32); P(select(vec2<i32>(1145528141, 1212631368), vec2<i32>(1145528141, 5721932), g[G_DETAIL] != 0), 235, 69); P(vec2<i32>(1129537357, 1515408978), x, y + 48); slider(60, 101, 9, g[G_BLOCKS] - 3); P(vec2<i32>(1397579597, 5459525), x, y + 80); slider(60, 133, 10, g[U_SENS]); P(vec2<i32>(1448304461, 19535), x, y + 112); }
    case 5: { x = 80; y = 64; P(vec2<i32>(1448304461, 19535), 60, 38); P(vec2<i32>(1179869005, 1280267864), x, y); slider(80, 80, 16, g[U_SFXV]); P(vec2<i32>(1431134029, 1280267859), x, y + 32); slider(80, 112, 16, g[U_MUSV]); }
    case 6, 7: { x = 80; y = 54; P(select(vec2<i32>(1330405197, 4670529), vec2<i32>(1095982925, 4670806), m == 7), 72, 28); for (var s = 0; s < 6; s++) { let yy = y + 16 * s; P(vec2<i32>(1397514061, 1413891404), 72, yy + 7); for (var k = 0; k < 24; k++) { P(vec2<i32>(1397514061, 1381256771), 80 + 8 * k, yy + 7); } P(vec2<i32>(1397514061, 1414022994), 272, yy + 7);
        if (m == 7 && g[U_EDIT] == s + 1) { var r = desc(EDITB, 80, yy); r = chr(95, r, yy); } else if (g[SAVD + s * 25] > 0) { let r = desc(SAVD + s * 25, 80, yy); } else { let r = txt(TX_EMPTY_SLOT, 80, yy, 24, 9); } } }
    case 8: { full(select(select(vec2<i32>(1347175752, 50), vec2<i32>(1347175752, 49), g[G_EDITION] == 2), vec2<i32>(1347175752, 0), d2)); P(sk, select(select(248, 298, g[G_EDITION] == 2), 298, d2), select(select(180, 170, g[G_EDITION] == 2), 160, d2)); return; }
    default: { full(vec2<i32>(1347175752, 49)); P(sk, 298, 170); return; }
  }
  P(sk, x - 32, y - 5 + 16 * i);
}
fn palette() {
  var n = 0; var blue = 0; let p = local();
  if (g[G_PHASE] == 1) { var r = g[p + P_RED]; if (g[p + P_POW + 1] != 0) { r = max(r, 12 - (g[p + P_POW + 1] >> 6u)); }
    if (r > 0) { let k = min((r + 7) >> 3u, 7) + 1; if (g[p + P_RED] >= r) { blue = k; } else { n = k; blue = k; } n = 0; } else if (g[p + P_BONUS] != 0) { n = min((g[p + P_BONUS] + 7) >> 3u, 3) + 9; } else if (g[p + P_POW + 3] > 128 || (g[p + P_POW + 3] & 8) != 0) { n = 13; } }
  let q = g[U_PLAY] + n * 768; let gm = T_GAMMA + g[U_GAMMA] * 256; let want = vec3(8, 40, 255);
  for (var i = 0; i < 256; i++) { var c = vec3(wb(q + i * 3), wb(q + i * 3 + 1), wb(q + i * 3 + 2)); if (blue > 0) { c += (want - c) * blue / 9; } pic[SPCT + i] = u32((g[gm + c.x] & 252) | ((g[gm + c.y] & 252) << 8u) | ((g[gm + c.z] & 252) << 16u)); }
}
@compute @workgroup_size(1) fn main() {
  dn = 0;
  switch (g[G_PHASE]) { case 0: { full(select(select(vec2<i32>(1347175752, 50), vec2<i32>(1145393731, 21577), g[U_PAGE] == 1), vec2<i32>(1280592212, 1128878149), g[U_PAGE] == 0)); } case 1: { level(); } case 2: { inter(); } default: { finale(); } }
  if (g[G_PAUSED] != 0) { let v = g[G_VIEW] == 0 && g[G_PHASE] == 1; let wd = select(320, min(g[G_BLOCKS] * 32, 320), v); let top = select(0, (168 - ((168 * g[G_BLOCKS] / 10) & ~7)) / 2, v && g[G_BLOCKS] < 10 && g[G_AMAP] == 0); P(vec2<i32>(1095786317, 4543317), (320 - wd) / 2 + (wd - 68) / 2, top + 4); }
  if (g[G_MENU] != 0) { menu(); }
  look_up(); g[U_DLN] = dn; palette();
}
