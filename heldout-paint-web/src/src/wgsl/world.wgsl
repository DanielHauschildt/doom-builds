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
