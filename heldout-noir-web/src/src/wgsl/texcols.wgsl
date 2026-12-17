// ---- where each column of each wall texture comes from (03 §4.2), one texture per invocation ----
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let t = i32(id.x); if (t >= G.numtex) { return; }
  let d = G.tex[t].def; let w = G.tex[t].w; let h = G.tex[t].h; let c0 = G.tex[t].cols; let n = ws(d + 20); var used = 0; var bad = false;
  for (var x = 0; x < w; x++) {
    var k = 0; var adr = -1;
    for (var i = 0; i < n; i++) {
      let q = d + 22 + i * 10; let ox = ws(q); if (x < ox) { continue; }
      let l = G.pnlump[ws(q + 4)]; if (l < 0) { G.texcol[c0 + x] = -1; continue; }
      let b = lpos(l); if (x >= ox + ws(b)) { continue; }
      k += 1; adr = b + ((wi(b + 8 + 4 * (x - ox)) + 3) & 0xffff);
    }
    k &= 255; if (k == 0) { bad = true; }
    if (k > 1 && !bad) { G.texcol[c0 + x] = i32(0x80000000u) | used; used += h; } else { G.texcol[c0 + x] = adr; }
  }
  G.tex[t].used = used; G.tex[t].compsize = (used + 163) & ~3;
}
