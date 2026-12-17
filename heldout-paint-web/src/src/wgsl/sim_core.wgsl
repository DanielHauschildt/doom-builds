// Tasks. The rules call each other in circles, which WGSL can't, so every rule that can lead to another big rule is a task on a
// stack: op and up to seven values. A rule pushes what comes after it first, then what it needs now. R is the last answer.
var<private> sp: i32; var<private> R: i32; var<private> fuel: i32;
var<private> A: i32; var<private> B: i32; var<private> C: i32; var<private> D: i32; var<private> E: i32; var<private> F: i32; var<private> H: i32;
var<private> clock: i32;      // level clock
fn push7(op: i32, a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, h: i32) {
  g[sp] = op; g[sp + 1] = a; g[sp + 2] = b; g[sp + 3] = c; g[sp + 4] = d; g[sp + 5] = e; g[sp + 6] = f; g[sp + 7] = h; sp += 8;
}
fn push(op: i32, a: i32, b: i32, c: i32) { push7(op, a, b, c, 0, 0, 0, 0); }
fn push5(op: i32, a: i32, b: i32, c: i32, d: i32, e: i32) { push7(op, a, b, c, d, e, 0, 0); }
fn rnd() -> i32 { let i = (g[G_RND] + 1) & 255; g[G_RND] = i; return g[T_RND + i]; }
fn subr() -> i32 { let x = rnd(); return x - rnd(); }
fn snd_at(src: i32, id: i32, x: i32, y: i32) {
  let n = min(g[G_SNDN], 190);      // the last place is for those too many
  let q = SNDQ + n * 8; let l = g[PL + g[G_CONSOLE] * PLS + P_MO];
  g[q] = src; g[q + 1] = id; g[q + 2] = x; g[q + 3] = y; g[q + 4] = g[l + M_X]; g[q + 5] = g[l + M_Y]; g[q + 6] = g[l + M_ANG]; g[q + 7] = l;
  g[G_SNDN] = n + 1;
}
fn snd(mo: i32, id: i32) { if (id != 0) { snd_at(mo, id, g[mo + M_X], g[mo + M_Y]); } }
fn snd_sec(s: i32, id: i32) { snd_at(s, id, g[s + C_SOX], g[s + C_SOY]); }
fn snd0(id: i32) { snd_at(0, id, 0, 0); }
fn message(p: i32, t: i32) { g[p + P_MSG] = t + 1; }
fn plofs(i: i32) -> i32 { return PL + i * PLS; }
fn pl_of(mo: i32) -> i32 { let p = g[mo + M_PLAYER]; return select(0, PL + (p - 1) * PLS, p != 0); }
// ---- objects and movers
fn alloc(kind: i32) -> i32 {
  let p = g[G_FREE]; if (p == 0) { g[G_FATAL] = 4; return POOL + MOS; }
  g[G_FREE] = g[p + 1]; g[G_NFREE] -= 1;
  for (var i = 0; i < MOS; i++) { g[p + i] = 0; }
  g[p] = kind; g[p + M_INLIST] = 1; let t = g[G_TAIL]; g[p + M_TPREV] = t;
  if (t != 0) { g[t + M_TNEXT] = p; } else { g[G_HEAD] = p; }
  g[G_TAIL] = p; return p;
}
fn free_pool() {        // everything is free
  for (var i = 0; i < MOS; i++) { g[POOL + i] = 0; }
  var n = 0; for (var i = POOLN - 1; i > 0; i--) { let p = POOL + i * MOS; g[p] = 0; g[p + M_INLIST] = 0; g[p + 1] = n; n = p; }
  g[G_FREE] = n; g[G_NFREE] = POOLN - 1; g[G_HEAD] = 0; g[G_TAIL] = 0;
}
fn mark(p: i32, m: i32) { if (p != 0) { g[p + M_MARK] = m; } }
// removed objects keep their place while something still refers to them (chapter 04 §1.3)
fn collect() {
  g[G_MARKNO] += 1; let m = g[G_MARKNO];
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_MOBJ) { mark(g[t + M_TARGET], m); mark(g[t + M_TRACER], m); } }
  for (var i = 0; i < 4; i++) { mark(g[plofs(i) + P_ATTACKER], m); mark(g[plofs(i) + P_MO], m); }
  for (var i = 0; i < g[G_NUMSEC]; i++) { mark(g[g[G_SECS] + i * CS + C_SNDTGT], m); }
  mark(g[G_TMTHING], m); mark(g[G_LTARGET], m);
  var n = 0; var c = 0;
  for (var i = POOLN - 1; i > 0; i--) { let p = POOL + i * MOS; if (g[p] == 0 && g[p + M_INLIST] == 0 && g[p + M_MARK] != m) { g[p + 1] = n; n = p; c++; } }
  g[G_FREE] = n; g[G_NFREE] = c;
}
fn unlist(t: i32) {     // out of the order of creation; it keeps its own next
  let p = g[t + M_TPREV]; let n = g[t + M_TNEXT];
  if (p != 0) { g[p + M_TNEXT] = n; } else { g[G_HEAD] = n; }
  if (n != 0) { g[n + M_TPREV] = p; } else { g[G_TAIL] = p; }
  g[t + M_INLIST] = 0;
}
fn cell_of(x: i32, y: i32) -> i32 {
  let c = (x - g[G_BMX]) >> 23u; let r = (y - g[G_BMY]) >> 23u;
  if (c < 0 || r < 0 || c >= g[G_BMW] || r >= g[G_BMH]) { return -1; }
  let k = r * g[G_BMW] + c; return select(-1, k, k < g[G_BMMAX]);
}
fn unlink(mo: i32) {
  let fl = g[mo + M_FLAGS];
  if ((fl & MF_NOSECTOR) == 0) {
    let n = g[mo + M_SNEXT]; let p = g[mo + M_SPREV];
    if (n != 0) { g[n + M_SPREV] = p; } if (p != 0) { g[p + M_SNEXT] = n; } else { g[g[mo + M_SEC] + C_THINGS] = n; }
  }
  if ((fl & MF_NOBLOCKMAP) == 0) {
    let n = g[mo + M_BNEXT]; let p = g[mo + M_BPREV];
    if (n != 0) { g[n + M_BPREV] = p; }
    if (p != 0) { g[p + M_BNEXT] = n; } else { let k = cell_of(g[mo + M_X], g[mo + M_Y]); if (k >= 0) { g[g[G_BLINKS] + k] = n; } }
  }
}
fn linkmo(mo: i32) {
  let ss = subsec_at(g[mo + M_X], g[mo + M_Y]); let s = g[ss]; g[mo + M_SSEC] = ss; g[mo + M_SEC] = s; let fl = g[mo + M_FLAGS];
  if ((fl & MF_NOSECTOR) == 0) { let h = g[s + C_THINGS]; g[mo + M_SPREV] = 0; g[mo + M_SNEXT] = h; if (h != 0) { g[h + M_SPREV] = mo; } g[s + C_THINGS] = mo; }
  if ((fl & MF_NOBLOCKMAP) == 0) {
    let k = cell_of(g[mo + M_X], g[mo + M_Y]); g[mo + M_BPREV] = 0; g[mo + M_BNEXT] = 0;
    if (k >= 0) { let q = g[G_BLINKS] + k; let h = g[q]; g[mo + M_BNEXT] = h; if (h != 0) { g[h + M_BPREV] = mo; } g[q] = mo; }
  }
}
fn is_monster(mo: i32) -> bool { return (ti(g[mo + M_TYPE], TI_FLAGS) & MF_COUNTKILL) != 0 || g[mo + M_TYPE] == MT_LOST_SOUL; }
fn setst(mo: i32, s: i32) { let p = T_STATES + s * 8; g[mo + M_STATE] = s; g[mo + M_TICS] = g[p + 2]; g[mo + M_SPRITE] = g[p]; g[mo + M_FRAME] = g[p + 1]; }
const ONFLOOR = IMIN; const ONCEIL = IMAX;
fn spawn(x: i32, y: i32, z: i32, t: i32) -> i32 {
  let mo = alloc(K_MOBJ); let p = T_THINGS + t * TIS;
  g[mo + M_TYPE] = t; g[mo + M_X] = x; g[mo + M_Y] = y; g[mo + M_RADIUS] = g[p + TI_RADIUS]; g[mo + M_HEIGHT] = g[p + TI_HEIGHT]; g[mo + M_FLAGS] = g[p + TI_FLAGS]; g[mo + M_HEALTH] = g[p + TI_HEALTH];
  if (g[G_SKILL] != 4) { g[mo + M_REACT] = g[p + TI_REACT]; }
  g[mo + M_LOOK] = rnd() % 4; setst(mo, g[p + TI_SPAWN]); linkmo(mo);
  let s = g[mo + M_SEC]; let fz = g[s + C_FLOOR]; let cz = g[s + C_CEIL]; g[mo + M_FLOORZ] = fz; g[mo + M_CEILZ] = cz;
  var zz = z; if (z == ONFLOOR) { zz = fz; } if (z == ONCEIL) { zz = cz - g[p + TI_HEIGHT]; }
  g[mo + M_Z] = zz; g[mo + M_PX] = x; g[mo + M_PY] = y; g[mo + M_PZ] = zz;
  if (is_monster(mo)) { g[G_LEFT] += 1; }
  g[G_SEED] += 1; g[mo + M_SEED] = g[G_SEED];
  return mo;
}
fn shorten(mo: i32, m: i32) { g[mo + M_TICS] = max(1, g[mo + M_TICS] - (rnd() & m)); }
fn remove(mo: i32) {
  if (g[mo] == 0) { return; }
  let fl = g[mo + M_FLAGS]; let t = g[mo + M_TYPE];
  if ((fl & MF_SPECIAL) != 0 && (fl & MF_DROPPED) == 0 && t != MT_INVULNERABILITY && t != MT_PARTIAL_INVISIBILITY) {
    let h = g[G_IQH]; let q = IQ0 + h * 4; g[q] = g[mo + M_SPX]; g[q + 1] = g[mo + M_SPY]; g[q + 2] = g[mo + M_SPANG] | (g[mo + M_SPTYPE] << 16u); g[q + 3] = clock;
    g[G_IQH] = (h + 1) & 127; if (g[G_IQH] == g[G_IQT]) { g[G_IQT] = (g[G_IQT] + 1) & 127; }
  }
  if (is_monster(mo) && (fl & MF_SURR) == 0) { g[G_LEFT] -= 1; }
  unlink(mo); if (g[G_SNDN] >= 0) { snd_at(mo, 0, 0, 0); } g[mo] = 0;
}
// ---- paint
fn sq_index(x: i32, y: i32) -> i32 {
  let c = (x >> 20u) - g[G_SQX]; let r = (y >> 20u) - g[G_SQY];
  if (c < 0 || r < 0 || c >= g[G_SQW] || r >= g[G_SQH]) { return -1; }
  return r * g[G_SQW] + c;
}
fn sq_at(x: i32, y: i32) -> i32 { let k = sq_index(x, y); if (k < 0) { return 0; } return (g[g[G_SQ] + (k >> 4u)] >> (u32(k & 15) * 2u)) & 3; }
// lines that stop paint: without a back side or with an opening of 0 or less
fn stops_paint(l: i32) -> bool { let b = g[l + L_BS]; if (b == 0) { return true; } let f = g[l + L_FS]; return min(g[f + C_CEIL], g[b + C_CEIL]) <= max(g[f + C_FLOOR], g[b + C_FLOOR]); }
fn crosses(l: i32, x: i32, y: i32, tx: i32, ty: i32) -> bool {
  let x1 = g[l]; let y1 = g[l + 1]; let x2 = g[l + 2]; let y2 = g[l + 3];
  return leftof(x, y, tx - x, ty - y, x1, y1) != leftof(x, y, tx - x, ty - y, x2, y2) && leftof(x1, y1, x2 - x1, y2 - y1, x, y) != leftof(x1, y1, x2 - x1, y2 - y1, tx, ty);
}
// collects the stopping lines that touch a box into SCRATCH; returns their number
fn gather(x0: i32, y0: i32, x1: i32, y1: i32) -> i32 {
  var n = 0; let v = g[G_VALID] + 1; g[G_VALID] = v; let w = g[G_BMW]; let h = g[G_BMH];
  let c0 = max(0, (x0 - g[G_BMX]) >> 23u); let c1 = min(w - 1, (x1 - g[G_BMX]) >> 23u); let r0 = max(0, (y0 - g[G_BMY]) >> 23u); let r1 = min(h - 1, (y1 - g[G_BMY]) >> 23u);
  for (var r = r0; r <= r1; r++) { for (var c = c0; c <= c1; c++) {
    var p = g[G_BMAP] + g[g[G_BMAP] + 4 + r * w + c];
    for (; g[p] != -1; p++) {
      let l = g[G_LINES] + g[p] * LS; fuel--; if (g[l + L_VALID] == v) { continue; } g[l + L_VALID] = v;
      if (g[l + L_RIGHT] < x0 || g[l + L_LEFT] > x1 || g[l + L_TOP] < y0 || g[l + L_BOT] > y1 || !stops_paint(l)) { continue; }
      if (n < 2000) { g[SCRATCH + n] = l; n++; }
    } } }
  return n;
}
fn add_point(p: i32) {
  if (g[G_EDITION] == 0 || g[p + P_METER] >= 100) { return; }
  g[p + P_POINTS] += 1;
  if (g[p + P_POINTS] >= 40) { g[p + P_POINTS] = 0; g[p + P_METER] += 1; if (g[p + P_METER] == 100) { message(p, TX_V_STORM_READY); } }
}
// A splat at x, y with a radius in units. side 1 yours 2 theirs; pl: the player who gets the points, or 0
fn splat(x: i32, y: i32, r: i32, side: i32, p: i32) {
  let rr = r * U; let n = gather(x - rr, y - rr, x + rr, y + rr); let w = g[G_SQW];
  let c0 = max(0, ((x - rr) >> 20u) - g[G_SQX]); let c1 = min(w - 1, ((x + rr) >> 20u) - g[G_SQX]); let r0 = max(0, ((y - rr) >> 20u) - g[G_SQY]); let r1 = min(g[G_SQH] - 1, ((y + rr) >> 20u) - g[G_SQY]);
  for (var j = r0; j <= r1; j++) { let my = ((j + g[G_SQY]) * 16 + 8) * U;
    for (var i = c0; i <= c1; i++) {
      let mx = ((i + g[G_SQX]) * 16 + 8) * U; let k = j * w + i; fuel--;
      if (((g[g[G_SQIN] + (k >> 5u)] >> (u32(k) & 31u)) & 1) == 0) { continue; }
      let q = g[G_SQ] + (k >> 4u); let s = u32(k & 15) * 2u; let old = (g[q] >> s) & 3; if (old == side) { continue; }
      let dx = mx - x; let dy = my - y; let a = mul64(dx, dx); let b = mul64(dy, dy); let lo = a.x + b.x; let hi = a.y + b.y + select(0u, 1u, lo < a.x);
      if (hi > u32(r * r) || (hi == u32(r * r) && lo != 0u)) { continue; }
      var ok = true; for (var t = 0; t < n; t++) { if (crosses(g[SCRATCH + t], x, y, mx, my)) { ok = false; break; } }
      if (!ok) { continue; }
      g[q] = (g[q] & ~(3 << s)) | (side << s);
      if (old == 1) { g[G_NY] -= 1; } if (old == 2) { g[G_NT] -= 1; }
      if (side == 1) { g[G_NY] += 1; if (p != 0) { add_point(p); } } else { g[G_NT] += 1; }
    } }
}
// the newest 512 splats on walls, only for the eye: line, side, along, height, radius, colour, relative to, next of this line
fn wallmark(l: i32, x: i32, y: i32, z: i32, r: i32, side: i32) {
  let n = g[G_WMN]; let w = WMARK + (n & 511) * 8; g[G_WMN] = n + 1;
  if (n >= 512) { // the oldest leaves the list of its line
    var at = g[w] + L_SPLAT; for (var i = 0; i < 512; i++) { if (g[at] == 0) { break; } if (g[at] == w) { g[at] = g[w + 7]; break; } at = g[at] + 7; }
  }
  let s = line_side(x, y, l); let f = g[l + L_FS + s]; let b = g[l + L_FS + (s ^ 1)];
  // what moves with it: 0 nothing, 1 the ceiling behind (upper part), 2 the floor behind (lower part)
  var rel = 0; if (b != 0) { if (z >= g[b + C_CEIL]) { rel = 1; } else if (z <= g[b + C_FLOOR]) { rel = 2; } }
  var zz = z; if (rel == 1) { zz -= g[b + C_CEIL]; } if (rel == 2) { zz -= g[b + C_FLOOR]; }
  g[w] = l; g[w + 1] = s; g[w + 2] = adist(x - g[l], y - g[l + 1]); 
  let ln = sqrt(pow(f32(g[l + L_DX]) / 65536.0, 2.0) + pow(f32(g[l + L_DY]) / 65536.0, 2.0));
  g[w + 2] = i32((f32(x - g[l]) / 65536.0 * f32(g[l + L_DX]) / 65536.0 + f32(y - g[l + 1]) / 65536.0 * f32(g[l + L_DY]) / 65536.0) / max(ln, 1.0));
  g[w + 3] = zz >> 16u; g[w + 4] = min(r, 64) | (side << 8u) | (rel << 12u) | ((n & 0xffff) << 16u);
  g[w + 5] = clock; g[w + 7] = g[l + L_SPLAT]; g[l + L_SPLAT] = w;
}
// ---- sight (chapter 05 §13)
fn ssd(x: i32, y: i32, lx: i32, ly: i32, dx: i32, dy: i32) -> i32 {
  if (dx == 0) { if (x == lx) { return 2; } if (x <= lx) { return select(0, 1, dy > 0); } return select(0, 1, dy < 0); }
  if (dy == 0) { if (x == ly) { return 2; } if (y <= ly) { return select(0, 1, dx < 0); } return select(0, 1, dx > 0); }
  let a = (dy >> 16u) * ((x - lx) >> 16u); let b = ((y - ly) >> 16u) * (dx >> 16u);
  if (b < a) { return 0; } return select(1, 2, a == b);
}
fn cross_frac(x: i32, y: i32, p: i32, q: i32, u: i32, v: i32, r: i32, s: i32) -> i32 {
  let den = mul(s >> 8u, p) - mul(r >> 8u, q); if (den == 0) { return 0; }
  return div(mul((u - x) >> 8u, s) + mul((y - v) >> 8u, r), den);
}
fn rejected(a: i32, b: i32) -> bool {
  let n = a * g[G_NUMSEC] + b; let k = n >> 3u; var v = 0; let len = g[G_REJLEN];
  if (k < len) { v = wb(g[G_REJPOS] + k); }
  else { let m = k - len; var w = 0; if (m < 4) { w = 4 * g[G_TOTLL] + 24; } else if (m >= 8 && m < 12) { w = 50; } else if (m >= 12 && m < 16) { w = 0x1d4a11; } v = (w >> (u32(m & 3) * 8u)) & 255; }
  return ((v >> (u32(n) & 7u)) & 1) != 0;
}
fn sight(v: i32, t: i32) -> bool {
  if (rejected(g[g[v + M_SEC] + C_NUM], g[g[t + M_SEC] + C_NUM])) { return false; }
  let eye = g[v + M_Z] + g[v + M_HEIGHT] - (g[v + M_HEIGHT] >> 2u); var bot = g[t + M_Z] - eye; var top = bot + g[t + M_HEIGHT];
  let x = g[v + M_X]; let y = g[v + M_Y]; let x2 = g[t + M_X]; let y2 = g[t + M_Y]; let dx = x2 - x; let dy = y2 - y;
  let vc = g[G_VALID] + 1; g[G_VALID] = vc; let nb = g[G_NODES];
  var st: array<i32, 96>; var n = 1; st[0] = select(g[G_NUMNODES] - 1, 0x8000, g[G_NUMNODES] == 0);
  while (n > 0) {
    n--; let k = st[n]; fuel--;
    if ((k & 0x8000) == 0) {
      let p = nb + k * NS; let lx = g[p]; let ly = g[p + 1]; let ldx = g[p + 2]; let ldy = g[p + 3];
      var s = ssd(x, y, lx, ly, ldx, ldy); if (s == 2) { s = 0; }
      if (s != ssd(x2, y2, lx, ly, ldx, ldy) && n < 94) { st[n] = g[p + N_C0 + (s ^ 1)]; n++; }
      st[n] = g[p + N_C0 + s]; n++; continue;
    }
    let ss = g[G_SSECS] + (k & 0x7fff) * 3; let first = g[ss + 2]; let c = g[ss + 1];
    for (var i = 0; i < c; i++) {
      let l = g[g[G_SEGS] + (first + i) * ES + E_LINE]; if (g[l + L_VALID] == vc) { continue; } g[l + L_VALID] = vc;
      let lx = g[l]; let ly = g[l + 1]; let ldx = g[l + L_DX]; let ldy = g[l + L_DY];
      if (ssd(lx, ly, x, y, dx, dy) == ssd(g[l + 2], g[l + 3], x, y, dx, dy)) { continue; }
      if (ssd(x, y, lx, ly, ldx, ldy) == ssd(x2, y2, lx, ly, ldx, ldy)) { continue; }
      let b = g[l + L_BS]; if (b == 0 || (g[l + L_FLAGS] & 4) == 0) { return false; }
      let f = g[l + L_FS]; let ff = g[f + C_FLOOR]; let bf = g[b + C_FLOOR]; let fc = g[f + C_CEIL]; let bc = g[b + C_CEIL];
      if (ff == bf && fc == bc) { continue; }
      let ot = min(fc, bc); let ob = max(ff, bf); if (ob >= ot) { return false; }
      let fr = cross_frac(x, y, dx, dy, lx, ly, ldx, ldy);
      if (ff != bf) { bot = max(bot, div(ob - eye, fr)); }
      if (fc != bc) { top = min(top, div(ot - eye, fr)); }
      if (top <= bot) { return false; }
    }
  }
  return true;
}
// does a monster see it? A player who dives is hidden from 128 units on (variant §5)
fn cansee(m: i32, t: i32) -> bool {
  let p = pl_of(t); if (p != 0 && g[p + P_DIVE] != 0 && adist(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]) >= 128 * U) { return false; }
  return sight(m, t);
}
// ---- openings and traces (chapter 05 §1.5, §7)
fn opening(l: i32) {
  let b = g[l + L_BS]; if (b == 0) { g[G_OPRANGE] = 0; return; }
  let f = g[l + L_FS]; let t = min(g[f + C_CEIL], g[b + C_CEIL]); let ff = g[f + C_FLOOR]; let bf = g[b + C_FLOOR];
  g[G_OPTOP] = t; g[G_OPBOT] = max(ff, bf); g[G_OPLOW] = min(ff, bf); g[G_OPRANGE] = t - max(ff, bf);
}
fn add_crossing(fr: i32, what: i32, kind: i32) {
  let n = g[G_NICPT] + 1; g[G_NICPT] = n;
  if (n <= 1360) { let q = ICPT + (n - 1) * 3; g[q] = fr; g[q + 1] = what; g[q + 2] = kind; }
  if (n > 130 && n < 151) {            // chapter 05 §14.2
    let lo = (fr << 16u) >> 16u; let hi = fr >> 16u;
    switch (n) {
      case 131: { g[G_OPBOT] = kind; }
      case 143: { g[G_BSLOPE] = kind; }
      case 145: { g[PL + P_SA] = lo; g[PL + PLS + P_SX] = 0; }
      case 146: { g[PL + 2 * PLS + P_SX] = kind; g[PL + 2 * PLS + P_SY] = 0; }
      case 147: { g[PL + 3 * PLS + P_SX] = hi; g[PL + 3 * PLS + P_SY] = kind; g[PL + 3 * PLS + P_SA] = 0; }
      case 148: { g[G_BMW] = kind; }
      case 149: { g[G_BMX] = fr; g[G_BMY] = kind; }
      case 150: { g[G_BMH] = fr; }
      default: {}
    }
  }
}
fn trace(ax: i32, ay: i32, bx: i32, by: i32, things: bool) {
  var x1 = ax; var y1 = ay; g[G_NICPT] = 0; let vc = g[G_VALID] + 1; g[G_VALID] = vc;
  if (((x1 - g[G_BMX]) & 0x7fffff) == 0) { x1 += U; } if (((y1 - g[G_BMY]) & 0x7fffff) == 0) { y1 += U; }
  let dx = bx - x1; let dy = by - y1; g[G_TRX] = x1; g[G_TRY] = y1; g[G_TRDX] = dx; g[G_TRDY] = dy;
  let ox = x1 - g[G_BMX]; let oy = y1 - g[G_BMY]; let ex = bx - g[G_BMX]; let ey = by - g[G_BMY];
  var mx = ox >> 23u; var my = oy >> 23u; let tx = ex >> 23u; let ty = ey >> 23u; var sx = 0; var sy = 0; var xp = U; var yp = U; var ystep = 256 * U; var xstep = 256 * U;
  if (tx != mx) { let f = (ox >> 7u) & 65535; sx = select(-1, 1, tx > mx); xp = select(f, U - f, tx > mx); ystep = div(ey - oy, abs(ex - ox)); }
  if (ty != my) { let f = (oy >> 7u) & 65535; sy = select(-1, 1, ty > my); yp = select(f, U - f, ty > my); xstep = div(ex - ox, abs(ey - oy)); }
  var yi = (oy >> 7u) + mul(xp, ystep); var xi = (ox >> 7u) + mul(yp, xstep);
  let long = dx > 16 * U || dy > 16 * U || dx < -16 * U || dy < -16 * U; let pos = (dx ^ dy) > 0;
  for (var c = 0; c < 64; c++) {
    fuel--;
    if (mx >= 0 && my >= 0 && mx < g[G_BMW] && my < g[G_BMH]) {
      let k = my * g[G_BMW] + mx; var p = g[G_BMAP] + g[g[G_BMAP] + 4 + k];
      for (; g[p] != -1; p++) {
        let l = g[G_LINES] + g[p] * LS; if (g[l + L_VALID] == vc) { continue; } g[l + L_VALID] = vc;
        let lx = g[l]; let ly = g[l + 1]; let lx2 = g[l + 2]; let ly2 = g[l + 3];
        if (long) { if (div_side(lx, ly, x1, y1, dx, dy) == div_side(lx2, ly2, x1, y1, dx, dy)) { continue; } }
        else { if (line_side(x1, y1, l) == line_side(x1 + dx, y1 + dy, l)) { continue; } }
        let f = cross_frac(x1, y1, dx, dy, lx, ly, lx2 - lx, ly2 - ly); if (f >= 0) { add_crossing(f, l, 1); }
      }
      if (things) { for (var t = g[g[G_BLINKS] + k]; t != 0; t = g[t + M_BNEXT]) {
        let r = g[t + M_RADIUS]; let cx = g[t + M_X]; let cy = g[t + M_Y]; let qx = cx - r; let wx = cx + r; let qy = select(cy - r, cy + r, pos); let wy = select(cy + r, cy - r, pos);
        if (div_side(qx, qy, x1, y1, dx, dy) == div_side(wx, wy, x1, y1, dx, dy)) { continue; }
        let f = cross_frac(x1, y1, dx, dy, qx, qy, wx - qx, wy - qy); if (f >= 0) { add_crossing(f, t, 0); }
      } }
    }
    if (mx == tx && my == ty) { break; }
    if ((yi >> 16u) == my) { yi += ystep; mx += sx; } else if ((xi >> 16u) == mx) { xi += xstep; my += sy; }
  }
}
var<private> ifrac: i32; var<private> iwhat: i32; var<private> ikind: i32;
fn next_crossing(limit: i32) -> bool {  // the nearest one left
  let n = min(g[G_NICPT], 1360); var best = IMAX; var at = -1;
  for (var i = 0; i < n; i++) { let f = g[ICPT + i * 3]; if (f < best) { best = f; at = i; } }
  if (at < 0 || best > limit) { return false; }
  let q = ICPT + at * 3; ifrac = best; iwhat = g[q + 1]; ikind = g[q + 2]; g[q] = IMAX; return true;
}
