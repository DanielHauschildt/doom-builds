// ---- puts together the columns with several patches of the textures that this level needs ----
var<private> base: i32;
fn put(i: i32, v: i32) { let s = u32(i & 3) * 8u; let a = base + (i >> 2u); G.comp[a] = (G.comp[a] & ~(255u << s)) | (u32(v) << s); }
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let t = i32(id.x); if (G.pc != COMPPC || t >= G.numtex) { return; }
  if (G.tex[t].need != 1) { return; }
  let d = G.tex[t].def; let w = G.tex[t].w; let h = G.tex[t].h; let c0 = G.tex[t].cols; let n = ws(d + 20);
  base = G.tex[t].comp >> 2u;
  for (var i = 0; i < (G.tex[t].compsize >> 2u); i++) { G.comp[base + i] = 0u; }
  for (var i = 0; i < n; i++) {
    let q = d + 22 + i * 10; let ox = ws(q); let oy = ws(q + 2); let l = G.pnlump[ws(q + 4)]; if (l < 0) { continue; }
    let b = lpos(l); let pw = ws(b);
    for (var x = max(ox, 0); x < min(ox + pw, w); x++) {
      let c = G.texcol[c0 + x]; if (c >= 0) { continue; } let o = c & 0x7fffffff; if (c == -1) { continue; }
      var p = b + wi(b + 8 + 4 * (x - ox));
      loop {
        let top = wb(p); if (top == 255) { break; } var cnt = wb(p + 1); var y = oy + top; let s = p + 3; p += cnt + 4;
        if (y < 0) { cnt += y; y = 0; } if (y + cnt > h) { cnt = h - y; }
        for (var k = 0; k < cnt; k++) { put(o + y + k, wb(s + k)); }
      }
    }
  }
  let e = (G.tex[t].used + 7) & ~7; // what the original's memory holds after the last column (09 §7)
  G.comp[base + (e >> 2u)] = u32(e + 40); G.comp[base + (e >> 2u) + 4] = 1u; G.comp[base + (e >> 2u) + 5] = 0x1D4A11u;
  G.tex[t].need = 2;
}
