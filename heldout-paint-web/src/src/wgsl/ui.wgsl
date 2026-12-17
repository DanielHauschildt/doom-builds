// Draws the list: one column of the screen of 320 x 200 per invocation
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let x = i32(id.x); if (x >= 320) { return; } for (var y = 0; y < 200; y++) { pic[UIL + y * 320 + x] = 0u; }
  for (var i = 0; i < g[U_DLN]; i++) {
    let q = DLB + i * 6; let k = g[q]; let c = x - g[q + 1]; let w = g[q + 4]; if (c < 0 || c >= w) { continue; } let y0 = g[q + 2]; let a = g[q + 3]; let h = g[q + 5];
    if (k <= 2) {
      let col = select(c, w - 1 - c, k == 2); var p = a + wi(a + 8 + col * 4);
      for (var n = 0; n < 200; n++) { let top = wb(p); if (top == 255) { break; } let len = wb(p + 1); for (var j = max(0, -(y0 + top)); j < min(len, 200 - y0 - top); j++) { pic[UIL + (y0 + top + j) * 320 + x] = u32(wb(p + 3 + j) + 1); } p += len + 4; }
    } else if (k == 3) { for (var y = max(y0, 0); y < min(y0 + h, 200); y++) { pic[UIL + y * 320 + x] = u32(wb(a + (y & 63) * 64 + (x & 63)) + 1); } }
    else if (k == 5) { for (var y = 0; y < 168; y++) { pic[UIL + y * 320 + x] = pic[AML + y * 320 + x] + 1u; } }
  }
}
