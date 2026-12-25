const T_SINE = 20480;
const T_ATAN = 30720;
const T_STATES = 33025;
const T_THINGS = 40761;
const M_X = 3;
const M_Y = 4;
const M_Z = 5;
const M_FLOORZ = 10;
const M_RADIUS = 12;
const C_FLOOR = 0;
const C_CEIL = 1;
const C_LIGHT = 2;
const C_FPIC = 5;
const C_CPIC = 6;
const L_X1 = 0;
const L_Y1 = 1;
const L_DX = 4;
const L_DY = 5;
const L_FLAGS = 6;
const L_SD0 = 9;
const L_FS = 16;
const L_BS = 17;
const L_SPLAT = 19;
const D_XO = 0;
const D_YO = 1;
const D_TOP = 2;
const D_BOT = 3;
const D_MID = 4;
const N_C0 = 12;
const G_NY = 240;
const G_NT = 241;
const G_SQY = 242;
const G_SQW = 243;
const G_SQX = 244;
const G_BMX = 245;
const G_BMY = 246;
const G_LINES = 248;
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
const G_SQH = 279;
const G_SECS = 280;
const G_SIDES = 287;
const G_SQ = 291;
const G_CLOCK = 292;
const G_SKYFLAT = 303;
const G_BMW = 330;
const G_BMH = 331;
const G_BMAP = 332;
const G_SKYTEX = 382;
const U_VALLMAP = 746;
const U_CMAP = 750;
const U_VBX = 761;
const U_VBY = 762;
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

// Walls, floors, ceilings and sky, one column of the picture per invocation, walking from near to far (chapter 09, views sections 3 to 6)
var<private> cx: i32; var<private> W: i32; var<private> X0: i32; var<private> D: i32;
fn px(r: i32) -> i32 { return (r + g[CAM + 8]) * W + X0; }
fn store(r: i32, c: i32, d: f32, h: f32) { let q = px(r); for (var i = 0; i < D; i++) { pic[VWB + q + i] = u32(c); pic[DEP + q + i] = bitcast<u32>(d); pic[FLH + q + i] = bitcast<u32>(h); } }
// the column of a wall: which texture, where its top is
var<private> u: f32;
fn wrap(t: i32, col: i32) -> i32 { return col & g[TEXB + t * 8 + 7]; }
fn wall_px(tex: i32, col: i32, z: f32, topz: f32) -> i32 { let h = g[TEXB + tex * 8 + 3]; let v = i32(floor(topz - z)); return texel(tex, col, ((v % h) + h) % h); }
fn light_step(l: i32, sec: i32) -> i32 { return (g[sec + C_LIGHT] >> 4u) + g[CAM + 13] + select(select(0, 1, g[l + L_DX] == 0 && g[l + L_DY] != 0), -1, g[l + L_DY] == 0); }
fn side_of(l: i32, back: bool) -> i32 { return g[G_SIDES] + g[l + L_SD0 + select(0, 1, back)] * DS; }
fn along_at(l: i32, back: bool, x: f32, y: f32) -> f32 {      // from where this side begins
  let dx = fx(g[l + L_DX]); let dy = fx(g[l + L_DY]); let m = 1.0 / sqrt(dx * dx + dy * dy); let a = ((x - fx(g[l])) * dx + (y - fx(g[l + 1])) * dy) * m; return select(a, 1.0 / m - a, back);
}
fn perspective() {
  let vw = g[CAM + 5] / D; let vh = g[CAM + 6]; let f = cf(10); let ez = cf(2); let ca = cf(3); let sa = cf(4); let s = ((f32(cx) + 0.5) * f32(D) - f32(g[CAM + 5]) * 0.5) / f; let mid = f32(vh) * 0.5;
  let dir = vec2(ca + sa * s, sa - ca * s); let ex = cf(0); let ey = cf(1); let lsc = f * select(1.0, 0.5, g[G_VIEW] == 1);
  var U0 = 0; var B = vh; var nm = 0; let mk = MSK + (cx * D) * 48; pic[mk] = 0u;
  let skyw = g[G_SKYTEX]; let sa2 = atan2(dir.y, dir.x); let skycol = wrap(skyw, i32(floor(sa2 * 1024.0 / 6.283185307)) & 1023); let skyst = select(160.0 / f, 1.0, false);
  wk_start(g[CAM + 27], g[CAM + 28], dir, 0.0);
  for (var guard = 0; guard < 900 && U0 < B; guard++) {
    if (!wk_next()) { break; }
    let l = hitl; let t = max(hitt, 0.05); let F = select(g[l + L_FS], g[l + L_BS], hitback); let K = select(g[l + L_BS], g[l + L_FS], hitback); if (F == 0) { continue; }
    let yk = f / t; var fc = fx(g[F + C_CEIL]); let ff = fx(g[F + C_FLOOR]); let fsky = g[F + C_CPIC] == g[G_SKYFLAT]; var kc = 0.0; var kf = 0.0; var ksky = false;
    if (K != 0) { kc = fx(g[K + C_CEIL]); kf = fx(g[K + C_FLOOR]); ksky = g[K + C_CPIC] == g[G_SKYFLAT]; if (fsky && ksky) { fc = kc; } }
    let rc = clamp(i32(ceil(mid - (fc - ez) * yk - 0.5)), U0, B); let rf = clamp(i32(ceil(mid - (ff - ez) * yk - 0.5)), U0, B);
    // ceiling, sky
    if (fsky) { for (var r = U0; r < rc; r++) { let v = i32(floor(100.0 + (f32(r) + 0.5 - mid) * skyst)); store(r, texel(shown_tex(skyw), skycol, ((v % 128) + 128) % g[TEXB + skyw * 8 + 3]) & 255, 1e8, 1e9); } }
    else if (g[F + C_CEIL] > i32(ez * 65536.0)) { let hh = abs(fx(g[F + C_CEIL]) - ez); for (var r = U0; r < rc; r++) { let d = hh * f / max(abs(f32(r) + 0.5 - mid), 0.25); store(r, lightmap(flat_table(g[F + C_LIGHT], d), flat_at(g[F + C_CPIC], ex + dir.x * d, ey + dir.y * d)), d, fx(g[F + C_CEIL]) + 100000.0); } }
    if (ff < ez) { for (var r = max(rf, rc); r < B; r++) { let d = (ez - ff) * f / max(f32(r) + 0.5 - mid, 0.25); store(r, lightmap(flat_table(g[F + C_LIGHT], d), floor_colour(g[F + C_FPIC], ex + dir.x * d, ey + dir.y * d)), d, ff); } }
    // the wall
    let sd = side_of(l, hitback); let hx = ex + dir.x * t; let hy = ey + dir.y * t; let al = along_at(l, hitback, hx, hy); let col = i32(floor(al + fx(g[sd + D_XO]))); let yo = fx(g[sd + D_YO]); let tb = wall_table(light_step(l, F), lsc / t); let fl = g[l + L_FLAGS];
    let geo = along_at(l, false, hx, hy); if (g[l + L_SPLAT] != 0) { find_splats(l, select(0, 1, hitback), geo); } else { spn = 0; }
    if (K == 0) {
      let tn = g[sd + D_MID]; if (tn != 0) { let tx = shown_tex(tn); let topz = yo + select(fc, ff + f32(g[TEXB + tn * 8 + 3]), (fl & 16) != 0); let c = wrap(tx, col);
        for (var r = rc; r < rf; r++) { let z = ez - (f32(r) + 0.5 - mid) / yk; store(r, lightmap(tb, wall_colour(wall_px(tx, c, z, topz) & 255, geo, z, 0, 0.0, 0.0)), t, 1e9); } }
      U0 = B; break;
    }
    var nu = rc; var nb = rf;
    if (kc < fc) { let rk = clamp(i32(ceil(mid - (kc - ez) * yk - 0.5)), rc, B); let tn = g[sd + D_TOP]; if (tn != 0) { let tx = shown_tex(tn); let topz = yo + select(kc + f32(g[TEXB + tn * 8 + 3]), fc, (fl & 8) != 0); let c = wrap(tx, col);
        for (var r = rc; r < min(rk, rf); r++) { let z = ez - (f32(r) + 0.5 - mid) / yk; store(r, lightmap(tb, wall_colour(wall_px(tx, c, z, topz) & 255, geo, z, 1, kc, kf)), t, 1e9); } nu = min(rk, max(rf, rc)); } }
    if (kf > ff) { let rk = clamp(i32(ceil(mid - (kf - ez) * yk - 0.5)), nu, B); let tn = g[sd + D_BOT]; if (tn != 0) { let tx = shown_tex(tn); let topz = yo + select(kf, fx(g[F + C_CEIL]), (fl & 16) != 0); let c = wrap(tx, col);
        for (var r = rk; r < rf; r++) { let z = ez - (f32(r) + 0.5 - mid) / yk; store(r, lightmap(tb, wall_colour(wall_px(tx, c, z, topz) & 255, geo, z, 2, kc, kf)), t, 1e9); } nb = min(rf, rk); } }
    U0 = max(U0, nu); B = min(B, max(nb, U0));
    if (g[sd + D_MID] != 0 && nm < 7 && U0 < B) { let q = mk + 1 + nm * 6; pic[q] = bitcast<u32>(t); pic[q + 1] = u32(l | select(0, 0x40000000, hitback)); pic[q + 2] = u32(U0); pic[q + 3] = u32(B); pic[q + 4] = u32(col); pic[q + 5] = u32(tb); nm++; pic[mk] = u32(nm); }
    if (min(kc, fx(g[F + C_CEIL])) <= max(kf, ff)) { break; }
  }
  for (var r = U0; r < B; r++) { store(r, 0, 1e8, 1e9); }
}
// ---- views 2 and 3
fn put2(r: i32, c: i32, table: i32, vis: bool, d: f32, h: f32, fl: i32) {
  if (r < 0 || r >= 336) { return; } let q = r * 640 + X0; let o = pic[VWB + q]; if ((o & 512u) != 0u || (!vis && (o & 256u) != 0u)) { return; }
  var t = table; if (!vis) { t = select(min(table + 12, 31), 31, g[CAM + 14] != 0); }
  pic[VWB + q] = u32(lightmap(t, c) | select(256, 512, vis) | fl); pic[DEP + q] = bitcast<u32>(d); pic[FLH + q] = bitcast<u32>(h);
}
fn fence(l: i32) -> bool { return g[l + L_BS] != 0 && (g[l + L_FLAGS] & 1) != 0 && g[side_of(l, false) + D_MID] != 0; }
fn column_of(l: i32, sd: i32, back: bool, x: f32, y: f32) -> i32 { return i32(floor(along_at(l, back, x, y) + fx(g[sd + D_XO]))); }
fn isometric() {
  let bx = cf(16); let by = cf(17); let hc = cf(18); let zm = cf(15); let k = (f32(X0) + 0.5 - 320.0) / (0.625 * zm);
  let s0 = -(168.0 / zm + max(cf(31) - hc, 0.0) * 0.75) / 0.3125 - 8.0; let s1 = (168.0 / zm - min(cf(30) - hc, 0.0) * 0.75) / 0.3125 + 8.0;
  let sx = (s0 + k) * 0.5; let sy = (s0 - k) * 0.5; wk_start(g[U_VBX] + i32(sx * 65536.0), g[U_VBY] + i32(sy * 65536.0), vec2(0.5, 0.5), 0.0); var fro = s0;
  for (var guard = 0; guard < 1500; guard++) {
    if (!wk_next()) { break; } let l = hitl; let s = s0 + hitt; let F = select(g[l + L_FS], g[l + L_BS], hitback); let K = select(g[l + L_BS], g[l + L_FS], hitback); let e = (s + k) * 0.5; let n = (s - k) * 0.5;
    if (F != 0) {
      let ff = fx(g[F + C_FLOOR]); let off = (ff - hc) * 0.75; let tb = top_table(g[F + C_LIGHT]);
      let ra = i32(ceil(168.0 - (s * 0.3125 + off) * zm - 0.5)); let rb = i32(ceil(168.0 - (fro * 0.3125 + off) * zm - 0.5));
      for (var r = max(ra, 0); r < min(rb, 336); r++) {
        if ((pic[VWB + r * 640 + X0] & 512u) != 0u) { continue; }
        let ps = ((168.0 - f32(r) - 0.5) / zm - off) / 0.3125; let pe = (ps + k) * 0.5; let pn = (ps - k) * 0.5; let v = seen_from_body(pe, pn); if (!v && !known(bx + pe, by + pn, F)) { continue; }
        put2(r, floor_colour(g[F + C_FPIC], bx + pe, by + pn), tb, v, ps, ff, 1024);
      }
      // the side that faces the camera
      let fc = fx(g[F + C_CEIL]); let top = min(fc, ff + 96.0); let sd = side_of(l, hitback); let col = column_of(l, sd, hitback, bx + e, by + n); let yo = fx(g[sd + D_YO]); let fl = g[l + L_FLAGS]; let geo = along_at(l, false, bx + e, by + n);
      let dx = fx(g[l + L_DX]); let dy = fx(g[l + L_DY]); let m = select(1.0, -1.0, hitback) / sqrt(dx * dx + dy * dy); let oe = e + dy * m; let on = n - dx * m; let vis = seen_from_body(oe, on);
      if (vis || known(bx + oe, by + on, F)) {
        if (g[l + L_SPLAT] != 0) { find_splats(l, select(0, 1, hitback), geo); } else { spn = 0; }
        var kf = ff; var kc = fc; if (K != 0) { kf = fx(g[K + C_FLOOR]); kc = fx(g[K + C_CEIL]); } let bothsky = K != 0 && g[F + C_CPIC] == g[G_SKYFLAT] && g[max(K, 1) + C_CPIC] == g[G_SKYFLAT]; let opn = min(fc, kc) - max(ff, kf);
        for (var part = 0; part < 4; part++) {
          var tn = 0; var z0 = 0.0; var z1 = 0.0; var topz = 0.0; var once = false;
          if (part == 0) { if (K != 0) { continue; } tn = g[sd + D_MID]; z0 = ff; z1 = top; topz = select(fc, ff + f32(g[TEXB + tn * 8 + 3]), (fl & 16) != 0); }
          if (part == 1) { if (K == 0 || kf <= ff) { continue; } tn = g[sd + D_BOT]; z0 = ff; z1 = select(kf, min(kf, top), opn <= 0.0); topz = select(kf, fc, (fl & 16) != 0); }
          if (part == 2) { if (K == 0 || bothsky || kc >= fc || opn >= 56.0) { continue; } tn = g[sd + D_TOP]; z0 = select(min(fc, kc), max(ff, min(kf, fc)), opn <= 0.0); z1 = top; topz = select(kc + f32(g[TEXB + tn * 8 + 3]), fc, (fl & 8) != 0); }
          if (part == 3) { if (!fence(l)) { continue; } tn = g[sd + D_MID]; z0 = max(ff, kf); z1 = min(z0 + 64.0, min(fc, kc)); topz = select(min(fc, kc), z0 + f32(g[TEXB + tn * 8 + 3]), (fl & 16) != 0); once = true; }
          if (tn == 0 || z1 <= z0) { continue; } topz += yo; let tx = shown_tex(tn); let c = wrap(tx, col);
          let r0 = i32(ceil(168.0 - (s * 0.3125 + (z1 - hc) * 0.75) * zm - 0.5)); let r1 = i32(ceil(168.0 - (s * 0.3125 + (z0 - hc) * 0.75) * zm - 0.5));
          for (var r = max(r0, 0); r < min(r1, 336); r++) {
            let z = ((168.0 - f32(r) - 0.5) / zm - s * 0.3125) / 0.75 + hc; if (once && (topz - z < 0.0 || topz - z >= f32(g[TEXB + tn * 8 + 3]))) { continue; } let v = wall_px(tx, c, z, topz); if (once && v < 256) { continue; }
            put2(r, wall_colour(v & 255, geo, z, select(part, 0, part == 3) % 3 + select(0, 0, part == 0), kc, kf), tb, vis, s, 1e9, 0);
          }
        }
      }
    }
    fro = s; if (168.0 - (s * 0.3125 + (cf(30) - hc) * 0.75) * zm < 0.0) { break; }
  }
}
fn fromabove() {
  let bx = cf(16); let by = cf(17); let sc = 0.75 * cf(15); let e = (f32(X0) + 0.5 - 320.0) / sc; let s0 = -168.0 / sc - 2.0;
  wk_start(g[U_VBX] + i32(e * 65536.0), g[U_VBY] + i32(s0 * 65536.0), vec2(0.0, 1.0), 0.0); var fro = s0;
  for (var guard = 0; guard < 900; guard++) {
    if (!wk_next()) { break; } let s = s0 + hitt; let F = select(g[hitl + L_FS], g[hitl + L_BS], hitback);
    if (F != 0) { let tb = top_table(g[F + C_LIGHT]); let ff = fx(g[F + C_FLOOR]);
      for (var r = max(i32(ceil(168.0 - s * sc - 0.5)), 0); r < min(i32(ceil(168.0 - fro * sc - 0.5)), 336); r++) { let n = (168.0 - f32(r) - 0.5) / sc; let v = seen_from_body(e, n); if (!v && !known(bx + e, by + n, F)) { continue; }
        var dark = 0; if (v) { for (var i = 0; i < g[CAM + 22]; i++) { let q = SPL + i * 16; let o = g[q]; if (g[q + 1] < 0 || g[o + M_Z] <= g[o + M_FLOORZ]) { continue; } let rx = fx(g[o + M_RADIUS]); let a = (bx + e - fx(g[o + M_X])) / rx; let b = (by + n - fx(g[o + M_Y])) / rx * 2.0; if (a * a + b * b < 1.0) { dark = 10; } } }
        put2(r, floor_colour(g[F + C_FPIC], bx + e, by + n), min(tb + dark, 31), v, n, ff, 1024); } }
    fro = s; if (s * sc > 170.0) { break; }
  }
}
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let view = g[G_VIEW]; W = g[CAM + 9]; D = select(1, g[CAM + 11], view == 0); cx = i32(id.x);
  if (view < 2) { if (cx * D >= g[CAM + 5]) { return; } X0 = g[CAM + 7] + cx * D; perspective(); }
  else { X0 = cx; for (var r = 0; r < 336; r++) { let q = r * 640 + cx; pic[VWB + q] = 0u; pic[DEP + q] = 0x7e967699u; pic[FLH + q] = 0x4e6e6b28u; } if (view == 2) { isometric(); } else { fromabove(); } }
}
