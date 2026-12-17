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
