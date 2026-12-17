// The squares the viewed player knows: middle and 8 points of the edge, with their sectors (views section 4)
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let k = i32(id.x + id.y * 65536u * 64u); let w = g[G_SQW]; if (k >= w * g[G_SQH] || k >= KNOWNN) { return; } let o = KNOWN + k * 3;
  if (g[U_KNOWNEW] != 0) { pic[o] = 0u; pic[o + 1] = 0u; pic[o + 2] = 0u; }
  var m = pic[o]; if (m == 511u) { return; }
  let x = f32((k % w + g[G_SQX]) * 16 + 8) - fx(g[U_VBX]); let y = f32((k / w + g[G_SQY]) * 16 + 8) - fx(g[U_VBY]);
  // quick way out: the whole square is behind what ends the view
  let d = sqrt(x * x + y * y); if (d > 24.0) { let a = i32(floor(atan2(y, x) * 1303.7972938)) + 8192; let sp = i32(12.0 / d * 1304.0) + 1; var far = 0.0; for (var i = -2; i <= 2; i++) { far = max(far, bitcast<f32>(pic[VISB + ((a + i * sp / 2) & 8191) * 2 + 1])); } if (far < d - 13.0) { return; } }
  for (var i = 0; i < 9; i++) {
    if ((m & (1u << u32(i))) != 0u) { continue; }
    var px = 0.0; var py = 0.0; if (i > 0) { let c = select(i - 1, i, i > 4); px = f32(c % 3 - 1) * 7.9; py = f32(c / 3 - 1) * 7.9; }
    if (!seen_from_body(x + px, y + py)) { continue; } m |= 1u << u32(i);
    let s = u32((g[subsec_at(g[U_VBX] + i32((x + px) * 65536.0), g[U_VBY] + i32((y + py) * 65536.0))] - g[G_SECS]) / CS + 1);
    for (var j = 0; j < 4; j++) { let q = o + 1 + j / 2; let sh = u32(j & 1) * 16u; let v = (pic[q] >> sh) & 0xffffu; if (v == s) { break; } if (v == 0u) { pic[q] |= s << sh; break; } }
  }
  pic[o] = m;
}
