const T_SINE = 20480;
const T_ATAN = 30720;
const T_RND = 32769;
const T_STATES = 33025;
const MT_PLAYER = 0;
const MT_ZOMBIEMAN = 1;
const MT_SHOTGUN_GUY = 2;
const MT_ARCH_VILE = 3;
const MT_REVENANT = 5;
const MT_MANCUBUS = 8;
const MT_CHAINGUNNER = 10;
const MT_IMP = 11;
const MT_DEMON = 12;
const MT_CACODEMON = 14;
const MT_BARON = 15;
const MT_HELL_KNIGHT = 17;
const MT_LOST_SOUL = 18;
const MT_SPIDER_MASTERMIND = 19;
const MT_ARACHNOTRON = 20;
const MT_CYBERDEMON = 21;
const MT_PAIN_ELEMENTAL = 22;
const T_THINGS = 40761;
const sfx_pistol = 1;
const sfx_shotgn = 2;
const sfx_sgcock = 3;
const sfx_dshtgn = 4;
const sfx_plasma = 8;
const sfx_rlaunc = 14;
const sfx_firsht = 16;
const sfx_itemup = 32;
const sfx_sklatk = 51;
const sfx_sgtatk = 52;
const sfx_skepch = 53;
const sfx_vilatk = 54;
const sfx_claw = 55;
const sfx_skeswg = 56;
const sfx_pldeth = 57;
const sfx_barexp = 82;
const sfx_tink = 87;
const sfx_skeatk = 107;
const T_SNDPRI = 44121;
const T_SNDNAME = 44230;
const TX_FINALE_E1 = 257;
const TX_FINALE_MAP06 = 261;
const TX_FINALE_MAP11 = 262;
const TX_FINALE_MAP20 = 263;
const TX_FINALE_MAP30 = 264;
const TX_FINALE_MAP15 = 265;
const TX_FINALE_MAP31 = 266;
const T_TEXT = 44896;
const T_TEXTB = 46436;
const M_X = 3;
const M_Y = 4;
const M_ANG = 6;
const TI_SEE = 3;
const TI_SEESND = 4;
const TI_MELEE = 10;
const TI_MISSILE = 11;
const C_SOX = 13;
const C_SOY = 14;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const N_C0 = 12;
const P_IN = 0;
const P_MO = 2;
const P_HEALTH = 7;
const P_OWN = 20;
const P_POW = 35;
const P_KILLS = 42;
const P_ITEMS = 43;
const P_SECRETS = 44;
const P_RED = 45;
const P_BONUS = 46;
const P_ATKDN = 50;
const P_USEDN = 51;
const P_CHEATS = 52;
const P_ATTACKER = 53;
const P_FRAGS = 62;
const P_DIDSEC = 66;
const P_MSG = 67;
const P_CB = 71;
const G_CHEATCODE = 16;
const G_CHEATPOS = 208;
const GA_WORLDDONE = 8;
const U_WAN = 700;
const U_WAT = 710;
const U_FOWN = 720;
const G_NY = 240;
const G_NET = 249;
const G_CONSOLE = 250;
const G_DM = 251;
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
const G_GAMECLOCK = 274;
const G_TICDONE = 276;
const G_LEVELNO = 278;
const G_NIN = 289;
const G_CLOCK = 292;
const G_EPISODE = 293;
const G_MAP = 294;
const G_EDITION = 295;
const G_LASTMAP = 297;
const G_NEXTMAP = 298;
const G_ACTION = 310;
const G_TITLENEXT = 313;
const G_DEMOONCE = 315;
const G_RND2 = 326;
const G_WIPE = 328;
const G_SNDRESET = 329;
const G_MINX = 349;
const G_MAXX = 350;
const G_MINY = 351;
const G_MAXY = 352;
const G_SNDN = 360;
const G_SECRETEXIT = 383;
const G_WISTART = 389;
const G_FINSTART = 390;
const G_TOTKILL = 392;
const G_TOTITEM = 393;
const G_TOTSECRET = 394;
const U_AX = 740;
const U_ASC = 741;
const U_AY = 742;
const U_AW = 743;
const U_AH = 744;
const U_AISC = 745;
const U_PICS = 757;
const U_PICNO = 758;
const U_MELTNOW = 767;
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
const U_NOMSG = 790;
const U_SFXV = 792;
const U_MSGPRI = 798;
const U_CHA = 805;
const U_CHB = 806;
const U_ANOFOLLOW = 809;
const U_APANX = 810;
const U_APANY = 811;
const U_AZOOM = 812;
const U_AOX = 813;
const U_AOY = 814;
const U_AOW = 815;
const U_AMINS = 816;
const U_AFX = 817;
const U_AMARK = 818;
const U_MSGARG = 819;
const U_MSGCNT = 820;
const U_CADIE = 822;
const U_CAT = 823;
const U_CAF = 824;
const U_CAATK = 825;
const U_PAGET = 829;
const U_SKULLT = 852;
const U_AX1 = 861;
const U_AX0 = 862;
const U_AY1 = 863;
const U_AY0 = 864;
const U_AMAPNO = 865;
const U_WICLK = 866;
const U_WIHURRY = 867;
const U_WIST = 868;
const U_WIPAUSE = 869;
const U_WIGT = 870;
const U_WIGP = 871;
const U_WIGPA = 872;
const U_WIFRL = 873;
const U_WICNT = 874;
const U_FEND = 875;
const U_CAMEL = 876;
const U_FRANK = 877;
const U_FTIME = 878;
const U_FMO = 879;
const U_FLEV = 880;
const U_FOLD = 881;
const U_MSGPROT = 882;
const U_FFIRE = 883;
const U_AFY = 884;
const U_LASTKIND = 885;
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

// After each tic of the game: sounds, face, messages, automap, intermission, finale, title pages (chapters 01, 10, 11)

// ---- intermission (chapter 10, section 5). U_WIPH 1 numbers 2 map 3 end
const PARS1 = array<i32, 27>(30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135);
const PARS2 = array<i32, 32>(30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30);
fn par_of(e: i32, m: i32) -> i32 {
  if (g[G_EDITION] == 3) { if (m > 32) { return -168538955 / 35; } return PARS2[m - 1]; }
  if (e == 4) { return PARS2[clamp(m, 1, 9)]; } if (e < 1 || e > 3) { return 0; } return PARS1[(e - 1) * 9 + m - 1];
}
fn wi_anims() {        // set up: episodes 1 and 3 draw
  for (var i = 0; i < 10; i++) { g[U_WAN + i] = -1; g[U_WAT + i] = 0; }
  let e = g[G_EPISODE]; if (g[G_EDITION] == 3 || e > 3) { return; }
  if (e == 1) { for (var i = 0; i < 10; i++) { g[U_WAT + i] = g[U_WICLK] + 1 + rnd2() % 11; } }
  if (e == 2) { for (var i = 0; i < 9; i++) { g[U_WAT + i] = g[U_WICLK] + 1; } }
  if (e == 3) { for (var i = 0; i < 6; i++) { g[U_WAT + i] = g[U_WICLK] + 1 + rnd2() % select(11, 8, i == 5); } }
}
fn wi_anim_tic() {
  let e = g[G_EPISODE]; if (g[G_EDITION] == 3 || e > 3) { return; }
  let n = select(select(6, 9, e == 2), 10, e == 1);
  for (var i = 0; i < n; i++) {
    if (g[U_WICLK] != g[U_WAT + i]) { continue; }
    if (e == 2) { let a = g[U_WAN + i];
      if (i < 7) { if (g[G_NEXTMAP] == i + 2) { g[U_WAN + i] = 0; } }
      else if (i == 8) { if (g[G_NEXTMAP] == 9) { g[U_WAN + i] = 0; } }
      else if (g[G_NEXTMAP] == 9 && g[U_WIPH] != 1) { g[U_WAN + i] = min(a + 1, 2); g[U_WAT + i] = g[U_WICLK] + 11; }
    } else { g[U_WAN + i] = (g[U_WAN + i] + 1) % 3; g[U_WAT + i] = g[U_WICLK] + select(11, 8, e == 3 && i == 5); }
  }
}
fn wi_start() {
  g[U_WIPH] = 1; g[U_WICLK] = 0; g[U_WIHURRY] = 0; g[U_WIST] = 1; g[U_WIPAUSE] = 35; g[U_WIT] = -1; g[U_WIPAR] = -1;
  g[U_WIGT] = g[G_CLOCK] / 35; g[U_WIGP] = par_of(g[G_EPISODE], g[G_LASTMAP]); g[U_WIP] = -1; g[U_WIGPA] = g[G_NY] * 100 / max(g[G_NIN], 1);
  g[U_WIMODE] = select(select(0, 1, g[G_NET] != 0), 2, g[G_DM] != 0); g[U_WIFR] = 0; var sum = 0;
  for (var i = 0; i < 4; i++) { let p = pofs(i); let w = WIV + i * 8; let s = select(0, -1, g[U_WIMODE] == 0);
    for (var k = 0; k < 8; k++) { g[w + k] = s; g[w + 32 + k] = 0; }
    g[w + 32] = g[p + P_KILLS] * 100 / max(g[G_TOTKILL], 1); g[w + 33] = g[p + P_ITEMS] * 100 / max(g[G_TOTITEM], 1); g[w + 34] = g[p + P_SECRETS] * 100 / max(g[G_TOTSECRET], 1);
    var f = 0; for (var k = 0; k < 4; k++) { let v = g[p + P_FRAGS + k]; if (g[pofs(k) + P_IN] != 0) { if (k == i) { f -= v; } else { f += v; } } if (g[U_WIMODE] == 2) { g[w + 32 + k] = v; } }
    g[w + 36] = f; if (g[p + P_IN] != 0) { sum += f; } }
  if (g[U_WIMODE] == 1) { g[U_WIP] = 0; sum += g[U_WIFRL]; g[U_WIFR] = select(0, 1, sum != 0); g[U_WIFRL] = g[U_WIFR]; }
  wi_anims();
}
fn wi_all() { for (var i = 0; i < 4; i++) { for (var k = 0; k < 8; k++) { g[WIV + i * 8 + k] = g[WIV + 32 + i * 8 + k]; } } g[U_WIT] = g[U_WIGT]; g[U_WIPAR] = g[U_WIGP]; g[U_WIP] = g[U_WIGPA]; ui_sound(sfx_barexp); }
fn wi_next() {
  g[U_WIHURRY] = 0;
  if (g[G_EDITION] == 3) { g[U_WIPH] = 3; g[U_WICNT] = 10; } else { g[U_WIPH] = 2; g[U_WICNT] = 140; wi_anims(); }
}
fn wi_numbers() {
  let mode = g[U_WIMODE]; let last = select(12, 4, mode == 2);       // 12 the wait
  if (g[U_WIHURRY] != 0 && g[U_WIST] != last) { g[U_WIHURRY] = 0; wi_all(); g[U_WIST] = last; }
  let st = g[U_WIST]; let beat = (g[U_WICLK] & 3) == 0;
  if (st == last) { if (g[U_WIHURRY] != 0) { if (mode != 2) { ui_sound(sfx_sgcock); } wi_next(); } return; }
  if ((st & 1) == 1) { g[U_WIPAUSE] -= 1; if (g[U_WIPAUSE] == 0) { g[U_WIST] = st + 1; g[U_WIPAUSE] = 35; } return; }
  if (beat) { ui_sound(sfx_pistol); }
  if (mode == 2) {
    var moved = false; for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let w = WIV + i * 8;
      for (var k = 0; k < 4; k++) { if (g[pofs(k) + P_IN] != 0 && g[w + k] != g[w + 32 + k]) { g[w + k] = clamp(g[w + k] + select(1, -1, g[w + 32 + k] < 0), -99, 99); moved = true; } } g[w + 4] = clamp(g[w + 36], -99, 99); }
    if (!moved) { ui_sound(sfx_barexp); g[U_WIST] = 3; } return;
  }
  if (st <= 6) {         // 2 kills 4 items 6 secrets
    let k = st / 2 - 1; var more = false;
    for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0 || (mode == 0 && i != g[G_CONSOLE])) { continue; } let w = WIV + i * 8 + k; g[w] += 2; if (g[w] >= g[w + 32]) { g[w] = g[w + 32]; } else { more = true; } }
    if (!more) { ui_sound(sfx_barexp); g[U_WIST] = st + 1; } return;
  }
  if (st == 8) { g[U_WIP] += 2; if (g[U_WIP] >= g[U_WIGPA]) { g[U_WIP] = g[U_WIGPA]; ui_sound(sfx_barexp); g[U_WIST] = select(9, 11, mode == 1 && g[U_WIFR] == 0); } return; }
  if (mode == 1) { var more = false; for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let w = WIV + i * 8 + 4; g[w] += 1; if (g[w] >= g[w + 32]) { g[w] = g[w + 32]; } else { more = true; } } if (!more) { ui_sound(sfx_pldeth); g[U_WIST] = 11; } return; }
  g[U_WIT] = min(g[U_WIT] + 3, g[U_WIGT]); g[U_WIPAR] = min(g[U_WIPAR] + 3, g[U_WIGP]);
  if (g[U_WIT] >= g[U_WIGT] && g[U_WIPAR] >= g[U_WIGP]) { ui_sound(sfx_barexp); g[U_WIST] = 11; }
}
fn world_done() {
  if (g[G_SECRETEXIT] != 0) { g[local() + P_DIDSEC] = 1; }
  if (g[G_EDITION] == 3) { let m = g[G_LASTMAP]; if (m == 6 || m == 11 || m == 20 || m == 30 || (g[G_SECRETEXIT] != 0 && (m == 15 || m == 31))) { g[G_PHASE] = 3; finale_start(); return; } }
  g[G_ACTION] = GA_WORLDDONE;
}
fn intermission() {
  g[U_WICLK] += 1;
  for (var i = 0; i < 4; i++) { let p = pofs(i); if (g[p + P_IN] == 0) { continue; } let b = g[p + P_CB];
    if ((b & 1) != 0) { if (g[p + P_ATKDN] == 0) { g[U_WIHURRY] = 1; } g[p + P_ATKDN] = 1; } else { g[p + P_ATKDN] = 0; }
    if ((b & 2) != 0) { if (g[p + P_USEDN] == 0) { g[U_WIHURRY] = 1; } g[p + P_USEDN] = 1; } else { g[p + P_USEDN] = 0; } }
  wi_anim_tic();
  switch (g[U_WIPH]) {
    case 1: { wi_numbers(); }
    case 2: { g[U_WICNT] -= 1; if (g[U_WICNT] == 0 || g[U_WIHURRY] != 0) { g[U_WIPH] = 3; g[U_WICNT] = 10; g[U_WIHURRY] = 0; g[U_WIPTR] = 1; } else { g[U_WIPTR] = select(0, 1, (g[U_WICNT] & 31) < 20); } }
    default: { g[U_WICNT] -= 1; if (g[U_WICNT] == 0) { world_done(); } }
  }
}
// ---- finale (section 6). U_FST 0 text 1 picture 2 cast
fn finale_text() -> i32 {
  if (g[G_EDITION] != 3) { return TX_FINALE_E1 + clamp(g[G_EPISODE], 1, 4) - 1; }
  switch (g[G_MAP]) { case 6: { return TX_FINALE_MAP06; } case 11: { return TX_FINALE_MAP11; } case 20: { return TX_FINALE_MAP20; } case 30: { return TX_FINALE_MAP30; } case 15: { return TX_FINALE_MAP15; } default: { return TX_FINALE_MAP31; } }
}
fn finale_start() { g[G_AMAP] = 0; g[U_FST] = 0; g[U_FCNT] = 0; g[U_FTEXT] = finale_text(); g[U_FEND] = 0; }
const CAST = array<i32, 17>(MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER);
const CASTS = array<i32, 60>(154, sfx_dshtgn, 185, sfx_pistol, 218, sfx_shotgn, 256, sfx_vilatk, 336, sfx_skeswg, 338, sfx_skepch, 340, sfx_skeatk, 377, sfx_firsht, 380, sfx_firsht, 383, sfx_firsht,
  417, sfx_shotgn, 418, sfx_shotgn, 419, sfx_shotgn, 454, sfx_claw, 486, sfx_sgtatk, 505, sfx_firsht, 538, sfx_firsht, 567, sfx_firsht, 590, sfx_sklatk, 616, sfx_shotgn, 617, sfx_shotgn, 648, sfx_plasma, 685, sfx_rlaunc, 687, sfx_rlaunc, 689, sfx_rlaunc, 710, sfx_sklatk, 0, 0, 0, 0, 0, 0, 0, 0);
fn cast_start() { g[G_WIPE] = 1; g[U_FST] = 2; g[U_CAN] = 0; g[U_CAS] = ti(CAST[0], TI_SEE); g[U_CAT] = stf(g[U_CAS], 2); g[U_CADIE] = 0; g[U_CAF] = 0; g[U_CAMEL] = 0; g[U_CAATK] = 0; }
fn cast_tic() {
  g[U_CAT] -= 1; if (g[U_CAT] > 0) { return; }
  let s = g[U_CAS]; var endatk = false;
  if (stf(s, 2) == -1 || stf(s, 4) == 0) {
    let n = (g[U_CAN] + 1) % 17; g[U_CAN] = n; g[U_CADIE] = 0; let t = CAST[n]; ui_sound(ti(t, TI_SEESND)); g[U_CAS] = ti(t, TI_SEE); g[U_CAF] = 0;
  } else if (s == 154) { endatk = true; }
  else { let n = stf(s, 4); g[U_CAS] = n; g[U_CAF] += 1; for (var i = 0; i < 26; i++) { if (CASTS[i * 2] == n) { ui_sound(CASTS[i * 2 + 1]); } } }
  let t = CAST[g[U_CAN]];
  if (!endatk) {
    if (g[U_CAF] == 12) { g[U_CAATK] = 1; let m = g[U_CAMEL]; g[U_CAMEL] = 1 - m; var a = ti(t, select(TI_MISSILE, TI_MELEE, m != 0)); if (a == 0) { a = ti(t, select(TI_MELEE, TI_MISSILE, m != 0)); } g[U_CAS] = a; }
    if (g[U_CAATK] != 0 && (g[U_CAF] == 24 || g[U_CAS] == ti(t, TI_SEE))) { endatk = true; }
  }
  if (endatk) { g[U_CAATK] = 0; g[U_CAF] = 0; g[U_CAS] = ti(t, TI_SEE); }
  g[U_CAT] = stf(g[U_CAS], 2); if (g[U_CAT] == -1) { g[U_CAT] = 15; }
}
fn finale() {
  if (g[G_EDITION] == 3 && g[U_FCNT] > 50) { var b = 0; for (var i = 0; i < 4; i++) { b |= g[pofs(i) + P_CB]; } if (b != 0) { if (g[G_MAP] == 30) { cast_start(); } else { g[G_ACTION] = GA_WORLDDONE; } } }
  g[U_FCNT] += 1; if (g[U_FST] == 2) { cast_tic(); return; } if (g[G_EDITION] == 3) { return; }
  if (g[U_FST] == 0 && g[U_FCNT] > 3 * txlen(g[U_FTEXT]) + 250) { g[U_FCNT] = 0; g[U_FST] = 1; g[G_WIPE] = 1; }
  if (g[U_FST] == 1 && g[G_EPISODE] == 3 && g[U_FCNT] >= 1180) { let n = min((g[U_FCNT] - 1180) / 5, 6); if (n > g[U_FEND]) { g[U_FEND] = n; ui_sound(sfx_pistol); } }
}
// ---- the face (section 1.4): U_FACE 0-2 straight 3 turned A 4 turned B 5 ouch 6 grin 7 rage 8 god 9 dead, plus 16 x pain level
fn set_face(k: i32, rank: i32, time: i32) { g[U_FACE] = k + 16 * ((100 - min(g[local() + P_HEALTH], 100)) * 5 / 101); g[U_FRANK] = rank; g[U_FTIME] = time; }
fn face() {
  let p = local(); let mo = g[p + P_MO]; let r = rnd2(); let hp = g[p + P_HEALTH];
  if (g[U_FMO] != mo || g[U_FLEV] != g[G_LEVELNO]) { g[U_FMO] = mo; g[U_FLEV] = g[G_LEVELNO]; g[U_FACE] = 0; g[U_FOLD] = -1; for (var i = 0; i < 9; i++) { g[U_FOWN + i] = g[p + P_OWN + i]; } g[U_MSGON] = 0; g[U_MSGPROT] = 0; g[U_MSGPRI] = 0; }
  if (g[U_FRANK] < 10 && hp == 0) { set_face(9, 9, 1); }
  if (g[U_FRANK] < 9 && g[p + P_BONUS] != 0) { var d = false; for (var i = 0; i < 9; i++) { if (g[U_FOWN + i] != g[p + P_OWN + i]) { d = true; g[U_FOWN + i] = g[p + P_OWN + i]; } } if (d) { set_face(6, 8, 70); } }
  let up = hp - g[U_FOLD] > 20; let at = g[p + P_ATTACKER];
  if (g[U_FRANK] < 8 && g[p + P_RED] != 0 && at != 0 && at != mo) {
    var k = 5;
    if (!up) { let a = u32(r2a(g[at + M_X] - g[mo + M_X], g[at + M_Y] - g[mo + M_Y])); let b = u32(g[mo + M_ANG]); var d = 0u; var right = false;
      if (a > b) { d = a - b; right = d > 0x80000000u; } else { d = b - a; right = d <= 0x80000000u; } k = select(select(4, 3, right), 7, d < 0x20000000u); }
    set_face(k, 7, 35);
  }
  if (g[U_FRANK] < 7 && g[p + P_RED] != 0) { if (up) { set_face(5, 7, 35); } else { set_face(7, 6, 35); } }
  if (g[U_FRANK] < 6) { if (g[p + P_ATKDN] != 0) { if (g[U_FFIRE] == 0) { g[U_FFIRE] = 71; } else { g[U_FFIRE] -= 1; if (g[U_FFIRE] == 1) { set_face(7, 5, 1); g[U_FFIRE] = 2; } } } else { g[U_FFIRE] = 0; } }   // counts one more than the spec, 0 is none
  if (g[U_FRANK] < 5 && ((g[p + P_CHEATS] & 2) != 0 || g[p + P_POW] != 0)) { set_face(8, 4, 1); }
  if (g[U_FTIME] == 0) { set_face(r % 3, 0, 17); }
  g[U_FTIME] -= 1; g[U_FOLD] = hp;
}
fn messages() {
  let p = local();
  if (g[U_MSGCNT] != 0) { g[U_MSGCNT] -= 1; if (g[U_MSGCNT] == 0) { g[U_MSGON] = 0; g[U_MSGPROT] = 0; } }
  if (g[U_NOMSG] == 0 || g[U_MSGPRI] != 0) { if (g[p + P_MSG] != 0 && (g[U_MSGPROT] == 0 || g[U_MSGPRI] != 0)) { g[U_MSGTX] = g[p + P_MSG] - 1; g[U_MSGN] = g[U_MSGARG]; g[p + P_MSG] = 0; g[U_MSGON] = 1; g[U_MSGCNT] = 140; g[U_MSGPROT] = g[U_MSGPRI]; g[U_MSGPRI] = 0; } }
}
fn automap_tic() {
  let mo = g[local() + P_MO];
  if (g[U_ANOFOLLOW] == 0 && (g[U_AFX] != g[mo + M_X] || g[U_AFY] != g[mo + M_Y])) {
    g[U_AX] = am_px(mul(g[mo + M_X], g[U_ASC]) >> 16u) - g[U_AW] / 2; g[U_AY] = am_px(mul(g[mo + M_Y], g[U_ASC]) >> 16u) - g[U_AH] / 2; g[U_AFX] = g[mo + M_X]; g[U_AFY] = g[mo + M_Y];
  }
  if (g[U_AZOOM] != 0) { am_rescale(clamp(mul(g[U_ASC], select(64250, 66846, g[U_AZOOM] > 0)), g[U_AMINS], 344064)); }
  if (g[U_APANX] != 0 || g[U_APANY] != 0) { g[U_ANOFOLLOW] = 1; g[U_AFX] = IMAX; g[U_AX] += g[U_APANX]; g[U_AY] += g[U_APANY]; am_limit(); }
}
fn queued() { for (var i = 0; i < g[UIQ]; i++) { start_sound(0, g[UIQ + 1 + i], 0, 0, 0, 0, 0, -1); } g[UIQ] = 0; }
@compute @workgroup_size(1) fn main() {
  if (g[G_TICDONE] != 1) { return; } g[G_TICDONE] = 2;
  // the sounds of this tic, in order; places and listener are those of the moment they began
  if (g[U_PICS] != 0) { g[U_PICS] = 0; for (var c = 0; c < 8; c++) { let q = CHN + c * 12; if (g[q + 1] != 0) { g[q + 4] += (g[q + 7] * 315) >> 10u; if ((g[q + 4] >> 6u) >= g[q + 5]) { g[q + 1] = 0; } } } }
  if (g[G_SNDRESET] != 0) { g[G_SNDRESET] = 0; for (var c = 0; c < 8; c++) { g[CHN + c * 12 + 1] = 0; } }
  queued();
  for (var i = 0; i < g[G_SNDN]; i++) { let q = SNDQ + i * 8; if (g[q + 1] == 0) { stop_src(g[q]); } else { start_sound(g[q], g[q + 1], g[q + 2], g[q + 3], g[q + 4], g[q + 5], g[q + 6], g[q + 7]); } }
  g[G_SNDN] = 0;
  switch (g[G_PHASE]) {
    case 0: { g[U_PAGET] -= 1; if (g[U_PAGET] < 0) { g[G_TITLENEXT] = 1; } }
    case 1: { if (g[G_NODRAW] == 0) { face(); if (g[G_AMAP] != 0) { automap_tic(); } } messages(); }
    case 2: { if (g[G_WISTART] != 0) { g[G_WISTART] = 0; wi_start(); } intermission(); }
    default: { if (g[G_FINSTART] != 0) { g[G_FINSTART] = 0; finale_start(); } finale(); }
  }
  g[U_SKULL] = select(g[U_SKULL], 1 - g[U_SKULL], g[U_SKULLT] <= 1); g[U_SKULLT] = select(g[U_SKULLT] - 1, 8, g[U_SKULLT] <= 1);
  if (g[G_NODRAW] != 0) { return; } queued();
  // volumes follow the positions now
  let l = g[local() + P_MO];
  for (var c = 0; c < 8; c++) { let q = CHN + c * 12; let s = g[q]; if (g[q + 1] == 0 || s == 0 || s == l || g[G_PHASE] != 1) { continue; }
    var x = 0; var y = 0; if (s >= POOL && s < HEAP) { x = g[s + M_X]; y = g[s + M_Y]; } else { x = g[s + C_SOX]; y = g[s + C_SOY]; }
    let r = hear(x, y, g[l + M_X], g[l + M_Y], g[l + M_ANG]); if (r.z == 0) { g[q + 1] = 0; } else { g[q + 2] = r.x; g[q + 3] = r.y; } }
  // does this tic get a picture, and does it begin with a melt
  if (g[G_GAMECLOCK] == 0 && g[G_DEMOONCE] != 0) { return; }
  g[U_PICS] = 1; g[U_PICNO] += 1; g[U_MELTNOW] = 0;
  if (g[G_WIPE] != 0 || g[G_PHASE] != g[U_LASTKIND]) {
    g[U_MELTNOW] = 1; g[U_LASTKIND] = g[G_PHASE]; g[G_WIPE] = 0;
    var v = -(rnd2() & 15); g[MELT] = v; for (var i = 1; i < 320; i++) { v = clamp(v + rnd2() % 3 - 1, -15, 0); if (i < 160) { g[MELT + i] = v; } }
  }
}
