// Puts level and screen together, melts, and writes the colours
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let y = i32(id.y * 0u + id.x); let w = g[U_PW]; let h = g[U_PH]; if (y >= h) { return; } let k = w / 320; let lev = g[G_PHASE] == 1 && g[G_AMAP] == 0; let p = PL + g[G_VIEWPL] * PLS; let bl = g[p + P_BLUE]; let cov = lev && bl > 0; let t = f32(36 - bl);
  let slot = PRING + (g[U_SLOTN] & 15) * PSLOT; var word = 0u; let mel = g[U_MELTING] != 0;
  for (var x = 0; x < w; x++) {
    let u = pic[UIL + (y / k) * 320 + x / k]; var c = 0u; let q = y * w + x;
    if (u != 0u) { c = u - 1u; } else if (lev) { c = pic[VWB + q] & 255u;
      if (cov) { let sx = f32(x) * f32(2 / k); let sy = f32(y) * f32(2 / k); let fall = t * t * (0.32 + 0.42 * noise(sx / 11.0, 3.0, 21)); let yy = sy - fall; if (yy > -6.0) { let n = noise(sx / 58.0, yy / 52.0, 22) * 0.75 + noise(sx / 15.0, yy / 22.0, 23) * 0.25; if (n > 0.4 + t * 0.003) { c = u32(192 + clamp(i32((n - 0.4) * 16.0 + (noise(sx / 9.0, yy / 14.0, 24) - 0.5) * 4.0 + select(0.0, 4.0, n < 0.43)), 0, 12)); } } } }
    pic[CURP + q] = c; var s = c;
    if (mel) { let v = max(g[MELT + x / k / 2], 0) * k; if (y >= v) { s = pic[OLDP + (y - v) * w + x]; } }
    var rgb = pic[SPCT + i32(s)] | 0xff000000u; if (g[U_BGRA] != 0) { rgb = (rgb & 0xff00ff00u) | ((rgb & 255u) << 16u) | ((rgb >> 16u) & 255u); }
    if (g[G_DRAWMODE] == 2 && k == 1) { let o = OUTP + y * 1280 + x * 2; pic[o] = rgb; pic[o + 1] = rgb; pic[o + 640] = rgb; pic[o + 641] = rgb; } else { pic[OUTP + q] = rgb; }   // the page always shows 640 x 400
    word |= c << (u32(x & 3) * 8u); if ((x & 3) == 3) { pic[slot + (q >> 2u)] = word; word = 0u; }
  }
  if (y == 0) { for (var i = 0; i < 256; i++) { pic[slot + 64000 + i] = pic[SPCT + i]; } pic[slot + 64571] = u32(g[G_GAMECLOCK]); pic[slot + 64572] = u32(g[G_PHASE]); pic[slot + 64573] = u32(w); pic[slot + 64574] = u32(h); }
}
