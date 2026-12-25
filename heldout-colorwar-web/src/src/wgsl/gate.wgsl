// Decides whether this round draws a picture, and writes how many groups each drawing step gets
@group(1) @binding(0) var<storage, read_write> ind: array<u32>;
fn setn(i: i32, n: i32) { ind[i * 3] = u32(n); ind[i * 3 + 1] = 1u; ind[i * 3 + 2] = 1u; }
// steps: 0 keep 1 vis 2 known 3 prep 4 world 5 lines 6 sprites 7 hud 8 amap 9 ui 10 final 11 seen 12 mix
@compute @workgroup_size(1) fn main() {
  for (var i = 0; i < 13; i++) { setn(i, 0); }
  if (g[G_INIT] != 4 || g[G_NODRAW] != 0) { return; }
  var go = false; if (g[G_DRAWMODE] == 1) { go = g[G_TICDONE] == 3 && g[U_PICS] == 1; } else { go = g[U_PICNO] != g[U_PICDRAWN] || g[U_MELTING] != 0; }
  if (!go || g[G_LOADREQ] != 0) { return; }
  if (g[U_MELTING] != 0) { // steps of the melt since the last picture (chapter 10 section 7)
    var left = false; for (var k = 0; k < max(g[G_MSTEPS], 1); k++) { for (var i = 0; i < 160; i++) { let v = g[MELT + i]; if (v >= 200) { continue; } left = true; g[MELT + i] = min(200, v + select(select(8, v + 1, v < 16), 1, v < 0)); } }
    if (!left) { g[U_MELTING] = 0; } }
  let fresh = g[U_PICNO] != g[U_PICDRAWN]; g[U_PICTICS] = clamp(g[U_PICNO] - g[U_PICDRAWN], 1, 8); g[U_PICDRAWN] = g[U_PICNO];
  let level = g[G_PHASE] == 1;
  if (fresh) {
    if (level) { let mo = g[pofs(g[G_VIEWPL]) + P_MO]; g[U_VBX] = g[mo + M_X]; g[U_VBY] = g[mo + M_Y]; g[U_VALLMAP] = g[pofs(g[G_VIEWPL]) + P_POW + 4];
      g[U_KNOWNEW] = 0; if (g[U_KNOWNLEV] != g[G_LEVELNO] || g[U_KNOWNPL] != g[G_VIEWPL]) { g[U_KNOWNLEV] = g[G_LEVELNO]; g[U_KNOWNPL] = g[G_VIEWPL]; g[U_KNOWNEW] = 1; g[U_CAMRESET] = 1; } }
    let w = select(640, 320, g[G_VIEW] == 0); g[U_PW] = w; g[U_PH] = w * 5 / 8;
    if (level) { setn(1, 128); setn(2, (min(g[G_SQW] * g[G_SQH], KNOWNN) + 63) / 64); }
    setn(3, 1); if (g[U_MELTNOW] != 0 && g[G_DRAWMODE] == 2) { setn(0, 4000); g[U_MELTNOW] = 0; g[U_MELTING] = 1; }
    if (level && g[G_AMAP] == 0) { setn(4, w / 8); if (g[G_VIEW] >= 2) { setn(5, 80); } setn(6, w / 8); }
    setn(7, 1); if (level) { setn(11, 40); } if (level && g[G_AMAP] != 0) { setn(8, 1); } setn(9, 5);
  }
  setn(10, g[U_PH] / 8);
  if (fresh) { g[U_SLOTN] += 1; }
}
