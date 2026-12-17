// Once at the start: textures put together, pictures of objects, brightness tables. One place (u16) per pixel, 256 marks a filled one.
fn put(k: i32, v: i32) { let q = ATB + (k >> 1u); let s = u32(k & 1) * 16u; atlas[q] = (atlas[q] & ~(0xffffu << s)) | (u32(v) << s); }
fn drawpatch(p: i32, place: i32, w: i32, h: i32, ox: i32, oy: i32) {
  let pw = ws(p); for (var c = max(0, -ox); c < pw && c + ox < w; c++) {
    var q = p + wi(p + 8 + c * 4);
    for (var n = 0; n < 200; n++) { let top = wb(q); if (top == 255) { break; } let len = wb(q + 1); for (var i = 0; i < len; i++) { let y = oy + top + i; if (y >= 0 && y < h) { put(place + (c + ox) * h + y, wb(q + 3 + i) | 256); } } q += len + 4; }
  }
}
@compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = i32(id.x) + g[U_ATBASE];
  if (i == 0) {           // sizes and places of the pictures of objects; brightness
    var at = (g[G_ATLAS] + 1) & ~1; let n = min(g[G_SPR1] - g[G_SPR0], 4000);
    for (var s = 0; s < n; s++) { let p = lpos(g[G_SPR0] + s); if (lsize(g[G_SPR0] + s) < 8) { continue; } let w = ws(p); let h = ws(p + 2); atlas[SPT + s * 4] = u32(at); atlas[SPT + s * 4 + 1] = u32(w | (h << 16u)); atlas[SPT + s * 4 + 2] = u32(ws(p + 4)); atlas[SPT + s * 4 + 3] = u32(ws(p + 6)); at += (w * h + 1) & ~1; }
    if ((at >> 1u) + ATB > ATLASWORDS) { g[G_FATAL] = 30; }
    g[U_CMAP] = lpos(lump(N"COLORMAP")); g[U_PLAY] = lpos(lump(N"PLAYPAL"));
    for (var c = 0; c < 256; c++) { let q = g[U_PLAY] + c * 3; pic[LUM + c] = u32((wb(q) * 77 + wb(q + 1) * 151 + wb(q + 2) * 28) >> 8u); }
    return;
  }
  if (i < 4096) { let s = i - 1; if (s < min(g[G_SPR1] - g[G_SPR0], 4000) && lsize(g[G_SPR0] + s) >= 8) { let wh = atlas[SPT + s * 4 + 1]; drawpatch(lpos(g[G_SPR0] + s), i32(atlas[SPT + s * 4]), i32(wh & 0xffffu), i32(wh >> 16u), 0, 0); } return; }
  if (i < 8192) { let l = g[G_FLAT0] + i - 4096; if (l < g[G_NUMLUMPS]) { if (lsize(l) == 4096) { var lo = 255u; var hi = 0u; for (var k = 0; k < 4096; k += 7) { let v = pic[LUM + wb(lpos(l) + k)]; lo = min(lo, v); hi = max(hi, v); } pic[FLR + i - 4096] = lo | (hi << 8u); } } return; }
  let t = i - 8192; if (t >= g[G_NUMTEX]) { return; }
  let q = TEXB + t * 8; let p = g[q + 5]; for (var k = 0; k < g[q + 4]; k++) { let e = p + 22 + k * 10; let l = g[PNB + ws(e + 4)]; if (l >= 0) { drawpatch(lpos(l), g[q + 6], g[q + 2], g[q + 3], ws(e), ws(e + 2)); } }
}
