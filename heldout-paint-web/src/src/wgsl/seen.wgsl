// Marks the lines that the first person view would draw, for the automap (views section 1)
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let p = PL + g[G_VIEWPL] * PLS; let mo = g[p + P_MO]; let ez = fx(g[p + P_VIEWZ]); let a = f32(u32(g[mo + M_ANG]) >> 8u) * 6.283185307 / 16777216.0; let s = (f32(id.x) + 0.5) / 160.0 - 1.0;
  let dir = vec2(cos(a) + sin(a) * s, sin(a) - cos(a) * s); var hi = 0.525; var lo = -0.525; wk_start(g[mo + M_X], g[mo + M_Y], dir, 0.0);
  for (var i = 0; i < 900; i++) { if (!wk_next()) { return; } let l = hitl; let F = select(g[l + L_FS], g[l + L_BS], hitback); let K = select(g[l + L_BS], g[l + L_FS], hitback); if (F == 0) { continue; }
    if (K == 0) { g[l + L_FLAGS] |= 256; return; }
    let t = max(hitt, 0.05); let fc = fx(min(g[F + C_CEIL], g[K + C_CEIL])); let ff = fx(max(g[F + C_FLOOR], g[K + C_FLOOR]));
    if (g[F + C_CEIL] != g[K + C_CEIL] || g[F + C_FLOOR] != g[K + C_FLOOR] || g[F + C_CPIC] != g[K + C_CPIC] || g[F + C_FPIC] != g[K + C_FPIC] || g[F + C_LIGHT] != g[K + C_LIGHT] || g[g[G_SIDES] + g[l + L_SD0] * DS + D_MID] != 0) { g[l + L_FLAGS] |= 256; }
    hi = min(hi, (fc - ez) / t); lo = max(lo, (ff - ez) / t); if (hi <= lo || fc <= ff) { return; } }
}
