// Objects and walls with holes, one column of the picture per invocation, from far to near (chapter 09 section 8, variant section 7)
var<private> X: i32; var<private> W: i32; var<private> own: array<u32, 12>; var<private> vh: i32; var<private> T0: i32;
fn ramp(base: i32, l: f32) -> i32 { return base + clamp(i32((1.0 - pow(l, 0.75)) * 15.0), 1, 15); }
fn hole_wall(q: i32) {
  let t = bitcast<f32>(pic[q]); let lb = i32(pic[q + 1]); let back = (lb & 0x40000000) != 0; let l = lb & 0x3fffffff; let sd = g[G_SIDES] + g[l + L_SD0 + select(0, 1, back)] * DS; let f = g[l + L_FS]; let b = g[l + L_BS];
  let tx = shown_tex(g[sd + D_MID]); let h = g[TEXB + tx * 8 + 3]; let col = i32(pic[q + 4]) & g[TEXB + tx * 8 + 7]; let tb = i32(pic[q + 5]); let yo = fx(g[sd + D_YO]);
  let topz = yo + select(fx(min(g[f + C_CEIL], g[b + C_CEIL])), fx(max(g[f + C_FLOOR], g[b + C_FLOOR])) + f32(h), (g[l + L_FLAGS] & 16) != 0); let yk = cf(10) / t; let mid = f32(vh) * 0.5; let ez = cf(2);
  for (var r = i32(pic[q + 2]); r < i32(pic[q + 3]); r++) { let v = i32(floor(topz - (ez - (f32(r) + 0.5 - mid) / yk))); if (v < 0 || v >= h) { continue; } let c = texel(tx, col, v); if (c < 256) { continue; } let k = (r + T0) * W + X; pic[VWB + k] = u32(lightmap(tb, c & 255)); own[r >> 5u] &= ~(1u << u32(r & 31)); }
}
fn sprite(q: i32, i: i32, second: bool) {
  let view = g[G_VIEW]; let xs = f32(X - g[CAM + 7]) + 0.5; let x1 = bitcast<f32>(g[q + 3]); let x2 = bitcast<f32>(g[q + 4]); if (xs < x1 || xs >= x2) { return; }
  let s = g[q + 1]; let sc = bitcast<f32>(g[q + 6]); let top = bitcast<f32>(g[q + 5]); let depth = bitcast<f32>(g[q + 7]); let fl = g[q + 9]; let me = (fl & 2) != 0; let z = bitcast<f32>(g[q + 14]); let zt = bitcast<f32>(g[q + 15]); let tb = g[q + 8]; let seed = g[q + 12];
  var h = 17; var col = 0; var w = 0; if (s >= 0) { let wh = i32(atlas[SPT + s * 4 + 1]); w = wh & 0xffff; h = wh >> 16u; col = clamp(i32((xs - x1) / sc), 0, w - 1); if (g[q + 2] != 0) { col = w - 1 - col; } }
  let part = bitcast<f32>(g[q + 11]); let thr = select(mix(0.2, 0.8, part), part * 2.0, part <= 0.0 || part >= 1.0); let tn = g[q + 13]; let trans = g[q + 10]; let weapon = depth < 0.0 && view == 0;
  for (var r = max(i32(ceil(top - 0.5)), 0); r < min(i32(ceil(top + f32(h) * sc - 0.5)), vh); r++) {
    let bit = 1u << u32(r & 31); if (second && (own[r >> 5u] & bit) != 0u) { continue; }
    let vf = (f32(r) + 0.5 - top) / sc; let row = clamp(i32(vf), 0, h - 1); var c = 0;
    if (s >= 0) { let v = spot(s, col, row); if (v < 256) { continue; } c = v & 255; }
    else { // the white flag: a stick, and cloth 14 wide that waves
      let fxx = (xs - x1) / sc; let ph = f32(g[G_CLOCK]) * 0.14 + f32(seed) * 1.7; if (fxx < 1.5) { c = 74; } else { if (fxx > 15.5) { continue; } let a = (fxx - 1.5) / 14.0; let wv = sin(a * 5.5 - ph) * 1.5 * a; let y = vf - 1.5 - wv; if (y < 0.0 || y > 8.5) { continue; } c = select(select(82, 4, cos(a * 5.5 - ph) > -0.35), 87, y > 7.7 || a > 0.95); } }
    let k = (r + T0) * W + X; let d = bitcast<f32>(pic[DEP + k]); let fh = bitcast<f32>(pic[FLH + k]); var hid = false; let odd = ((X + r) & 1) == 0;
    if (!weapon && view != 3) { hid = d < depth - 0.5; if (hid && fh < 50000.0) { hid = fh > z + 0.5; } else if (hid && fh < 500000.0) { hid = fh - 100000.0 < zt - 1.0 && fh - 100000.0 > z; } }
    if ((fl & 16) != 0 && !odd) { continue; }
    if (hid || second) { if (!odd || !(me || (view == 2 && (fl & 4) != 0))) { continue; } }
    if ((fl & 1) != 0) {
      if (view == 0 || weapon) { let up = (h2(X + r * 7, r + g[U_PICNO] * 13) & 1u) == 0u; let rr = clamp(r + select(1, -1, up), 0, vh - 1); c = lightmap(6, i32(pic[VWB + (rr + T0) * W + X] & 255u)); } else { c = lightmap(6, i32(pic[VWB + k] & 255u)); }
      pic[VWB + k] = u32(c) | 512u; if (me) { own[r >> 5u] |= bit; } continue;
    }
    if (trans != 0 && c >= 112 && c < 128) { c = c - 112 + select(select(32, 64, trans == 2), 96, trans == 1); }
    if (tn != 0) { c = ramp(select(192, 208, (tn & 1) == 1), min(lum(c) * select(1.25, 1.6, tn > 3), 1.0)); }
    else if (part > 0.0) { let nn = noise(f32(col) / 5.5 + f32((seed * 7) & 255), f32(row) / 5.5, 11) * 0.8 + noise(f32(col) / 2.1, f32(row) / 2.1 + f32(seed & 255), 12) * 0.2; if (nn < thr) { c = max(ramp(208, min(lum(c) * 1.25 + 0.06, 1.0)), 210); if (nn > thr - 0.035 && part < 1.0) { c = min(c + 3, 223); } } }
    pic[VWB + k] = u32(lightmap(tb, c)) | 512u; if (me) { own[r >> 5u] |= bit; } else { own[r >> 5u] &= ~bit; }
    if (X == g[U_PTX] && r == g[U_PTY] && (fl & 4) != 0 && !me && !second) { g[U_PTHIT] = g[q]; }
  }
}
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let view = g[G_VIEW]; W = g[CAM + 9]; vh = select(336, g[CAM + 6], view < 2); T0 = g[CAM + 8]; let vx = i32(id.x); if (vx >= g[CAM + 5]) { return; } X = vx + g[CAM + 7];
  if (vx == 0) { g[U_PTHIT] = 0; }
  let mk = MSK + (vx / select(1, g[CAM + 11], view == 0)) * g[CAM + 11] * 48; var nm = 0; if (view < 2) { nm = i32(pic[mk]); }
  let n = g[CAM + 22]; var me = -1;
  for (var i = 0; i < n; i++) {
    let q = SPL + i * 16; let depth = bitcast<f32>(g[q + 7]);
    while (nm > 0) { let m = mk + 1 + (nm - 1) * 6; if (bitcast<f32>(pic[m]) < depth) { break; } hole_wall(m); nm--; }
    if ((g[q + 9] & 2) != 0) { me = q; } sprite(q, i, false);
  }
  while (nm > 0) { hole_wall(mk + 1 + (nm - 1) * 6); nm--; }
  if (me >= 0) { sprite(me, 0, true); }
  // the aiming mark and the pointer
  if (view == 1) { let ax = g[CAM + 20]; let ay = g[CAM + 21]; if (X >= ax - 2 && X < ax + 2) { for (var r = max(ay - 2, 0); r < min(ay + 2, 336); r++) { pic[VWB + r * W + X] = 4u; } } }
  if (view >= 2 && g[U_AIMM] != 0) { let d = abs(X - g[U_PTX]); if (d <= 4) { if (d == 0) { for (var r = max(g[U_PTY] - 4, 0); r <= min(g[U_PTY] + 4, 335); r++) { pic[VWB + r * W + X] = 4u; } } else { pic[VWB + g[U_PTY] * W + X] = 4u; } } }
}
