// ---- chapter 11: which waiting sounds start, on which channel, and how loud; before each picture the running ones follow their sources ----
fn heard(x: i32, y: i32, lx: i32, ly: i32, la: i32) -> vec2<i32> { // volume (0: not audible) and direction
  let V = G.sfxvol * 8; var d = adist(x - lx, y - ly); let m8 = G.map == 8;
  if (d > 1200 * FU) { if (!m8) { return vec2<i32>(0, 0); } d = 1200 * FU; }
  let a = ptoa(lx, ly, x, y); var g = a - la; if (u32(a) <= u32(la)) { g -= 1; }
  let dir = 128 - (fmul(96 * FU, fsin(g)) >> 16u); let n = (1200 * FU - d) >> 16u; var v = V;
  if (d >= 200 * FU) { if (m8) { v = 15 + (V - 15) * n / 1000; } else { v = V * n / 1000; } }
  return vec2<i32>(max(v, 0), dir);
}
fn start(i: i32) {
  let s = G.sq[i].sfx; let org = G.sq[i].org;
  if (s == -1) { for (var c = 0; c < 8; c++) { if (G.chans[c].org == org) { G.chans[c].sfx = 0; } } return; } // the object is gone
  if (s < 1 || s >= NSFX) { fail(80, s); return; } var v = vec2<i32>(G.sfxvol * 8, 128); let mine = org == 0 || org == G.sq[i].lm;
  if (!mine) {
    v = heard(G.sq[i].x, G.sq[i].y, G.sq[i].lx, G.sq[i].ly, G.sq[i].la); if (G.sq[i].x == G.sq[i].lx && G.sq[i].y == G.sq[i].ly) { v.y = 128; }
    if (v.x <= 0) { return; }
  }
  if (s != SFX_itemup && s != SFX_tink) { _ = drnd(); }
  for (var c = 0; c < 8; c++) { if (G.chans[c].sfx != 0 && G.chans[c].org == org) { G.chans[c].sfx = 0; break; } }
  var k = -1; for (var c = 0; c < 8; c++) { if (G.chans[c].sfx == 0) { k = c; break; } }
  let pr = T[T_SFX + s * 4]; if (k < 0) { for (var c = 0; c < 8; c++) { if (T[T_SFX + G.chans[c].sfx * 4] >= pr) { k = c; break; } } } if (k < 0) { return; }
  let l = findlump(vec2<u32>(u32(T[T_SFX + s * 4 + 1]), u32(T[T_SFX + s * 4 + 2]))); if (l < 0) { fail(81, s); return; }
  let a = lpos(l); let n = llen(l); var len = 0; var step = 4096; if (n >= 8) { let c = wi(a + 4); if (wu(a) == 3 && c <= n - 8 && c > 48) { len = c - 32; step = (wu(a + 2) * 4096 + 5512) / 11025; } }
  G.chans[k] = Chan(s, org, v.x, v.y, 0, a + 24, len, step);
}
@compute @workgroup_size(1)
fn main() {
  if ((G.pc != SNDPC && G.pc != DRAWPC) || G.error != 0) { return; }
  for (var i = 0; i < G.sqn; i++) { start(i); } G.sqn = 0;
  if (G.pc == SNDPC) { G.pc = G.stk[G.sp - 1]; G.sp -= 1; return; }
  let me = G.pl[G.consolep].mo;
  if (G.wiping == 0) {
    for (var c = 0; c < 8; c++) {
      if (G.chans[c].sfx == 0) { continue; } if ((G.chans[c].pos >> 12u) >= G.chans[c].len) { G.chans[c].sfx = 0; continue; }
      let o = G.chans[c].org; if (o == 0 || o == me) { continue; } var x = 0; var y = 0;
      if (o < 0x100000) { x = G.mo[o].x; y = G.mo[o].y; }
      else if (o < 0x200000) { x = G.sec[o - 0x100000].sx; y = G.sec[o - 0x100000].sy; } else { let b = o - 0x200000; if (b < 15) { x = G.buttons[b + 1].time; } }
      let v = heard(x, y, G.mo[me].x, G.mo[me].y, G.mo[me].angle); if (v.x <= 0) { G.chans[c].sfx = 0; } else { G.chans[c].vol = v.x; G.chans[c].sep = v.y; }
    }
  }
  // how much sound belongs to this picture: 315 samples for a 35th of a second
  for (var c = 0; c < 8; c++) { G.chans[c].pos += R.mixn * G.chans[c].rate; } // what the last picture played
  if ((P.v[PV_FLAGS] & 4) != 0) { R.mixn = 315; }
  else if (R.mixseq == P.v[PV_SEQ]) { R.mixn = 0; } else { R.mixn = 315 * clamp(P.v[PV_CLOCK], 0, 8); O[10] = u32(R.mixn); O[11] = u32(P.v[PV_SEQ]); } R.mixseq = P.v[PV_SEQ];
}
