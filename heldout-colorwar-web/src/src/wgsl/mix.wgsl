// The sounds of one tic: 315 pairs of samples (chapter 11 section 6)
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  if (g[G_TICDONE] != 3 || g[U_PICS] == 0 || g[G_NODRAW] != 0 || id.x >= 315u) { return; }
  var l = 0; var r = 0;
  for (var c = 0; c < 8; c++) {
    let q = CHN + c * 12; if (g[q + 1] == 0 || g[q + 5] == 0) { continue; } let at = g[q + 4] + ((g[q + 7] * i32(id.x)) >> 10u); let i = at >> 6u; if (i >= g[q + 5]) { continue; }
    let a = wb(g[q + 6] + i) - 128; let b = wb(g[q + 6] + i + 1) - 128; let s = a * 256 + (b - a) * (at & 63) * 4; let v = g[q + 2]; let d = g[q + 3];
    l += s * ((254 - d) * v / 127) / 255; r += s * (d * v / 127) / 255;
  }
  let w = u32(clamp(l, -32768, 32767) & 0xffff) | (u32(clamp(r, -32768, 32767)) << 16u); pic[AUDR + (g[U_PICNO] & 63) * 315 + i32(id.x)] = w;
  if (g[G_DRAWMODE] == 1) { pic[PRING + (g[U_SLOTN] & 15) * PSLOT + 64256 + i32(id.x)] = w; }
}
