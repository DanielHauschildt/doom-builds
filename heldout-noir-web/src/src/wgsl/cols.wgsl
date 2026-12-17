// ---- one screen column each: start of a melt, walls and sky, which surface is seen in which row ----
@compute @workgroup_size(8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let sx = i32(id.x); if (R.on == 0) { return; }
  if (R.on == 2) { // a picture of the running melt
    let f = max(R.wy[sx >> 1u], 0);
    for (var y = 0; y < 200; y++) { if (y < f) { R.fb[y * 320 + sx] = R.wnew[y * 320 + sx]; } else { R.fb[y * 320 + sx] = R.wold[(y - f) * 320 + sx]; } }
    return;
  }
  if (R.melt != 0) { for (var y = 0; y < 200; y++) { R.wold[y * 320 + sx] = R.fb[y * 320 + sx]; } }
  if (R.view == 0 || sx < R.vx0 || sx >= R.vx0 + R.sw) { return; }
  let x = (sx - R.vx0) >> u32(R.det); let o = R.vy0 * 320 + sx; let first = (sx & R.det) == 0;
  if (first) { for (var y = 0; y < R.vh; y++) { R.pid[y * 320 + x] = 0; } }
  var c = R.wchead[x];
  while (c >= 0) {
    let w = R.wc[c]; let a = tcol(i32(w.tex >> 16u), i32(w.tex & 0xffffu));
    var f = w.tmid + ((w.rows & 0xffff) - R.cy) * w.vstep;
    for (var y = w.rows & 0xffff; y <= (w.rows >> 16u); y++) { R.fb[o + y * 320] = u32(shade(w.table, px(a + ((f >> 16u) & 127)))); f += w.vstep; }
    c = w.next;
  }
  for (var p = 0; p < R.npl; p++) {
    let r = R.plrow[p * 320 + x]; if (r == -1) { continue; } let y1 = r & 0xffff; let y2 = r >> 16u;
    if (R.pl[p].pic == G.skyflat) {
      let a = tcol(R.skytex, i32(u32(R.eyea + R.xtoa[x]) >> 22u)); let v = (FU * 320 / R.vw) >> u32(R.det); var f = 100 * FU + (y1 - R.cy) * v;
      for (var y = y1; y <= y2; y++) { R.fb[o + y * 320] = u32(shade(0, px(a + ((f >> 16u) & 127)))); f += v; }
    } else if (first) { for (var y = y1; y <= y2; y++) { R.pid[y * 320 + x] = p + 1; } }
  }
}
