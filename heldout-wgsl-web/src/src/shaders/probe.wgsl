// debug view until the real renderer exists: title page or a top-down line map of the level
fn draw_patch_raw(x0: i32, y0: i32, lump: i32) {
  let o = lump_ofs(lump);
  let w = ws16(o); let lo = ws16(o + 4); let to = ws16(o + 6);
  for (var c = 0; c < w; c++) {
    var p = o + ws32(o + 8 + 4 * c);
    for (var g = 0; g < 64; g++) {
      let top = wbyte(p); if (top == 255) { break; }
      let n = wbyte(p + 1);
      for (var i = 0; i < n; i++) { let x = x0 - lo + c; let y = y0 - to + top + i; if (x >= 0 && x < 320 && y >= 0 && y < 200) { scr.pix[y * 320 + x] = u32(wbyte(p + 3 + i)); } }
      p += n + 4;
    }
  }
}
fn dbg_line(ax: i32, ay: i32, bx: i32, by: i32, c: u32) {
  let n = max(abs(bx - ax), abs(by - ay)) + 1;
  for (var i = 0; i <= min(n, 400); i++) {
    let x = ax + (bx - ax) * i / n; let y = ay + (by - ay) * i / n;
    if (x >= 0 && x < 320 && y >= 0 && y < 200) { scr.pix[y * 320 + x] = c; }
  }
}
@compute @workgroup_size(1) fn main() {
  io.dbg[0] = gs.g.gamestate; io.dbg[1] = gs.g.gamemap; io.dbg[2] = lvl.numlines; io.dbg[3] = gs.g.leveltime;
  io.dbg[4] = gs.g.demosequence; io.dbg[5] = gs.g.demoplayback; io.dbg[6] = gs.g.gametic; io.dbg[7] = gs.g.demo_pos;
  io.dbg_n = 8;
  if (gs.g.gamestate == GS_DEMOSCREEN) { draw_patch_raw(0, 0, gname_lump(gs.g.pagename)); return; }
  for (var i = 0; i < 64000; i++) { scr.pix[i] = 0u; }
  let p = gs.g.displayplayer; let mo = gs.players[p].mo;
  var cx = 0; var cy = 0;
  if (mo >= 0) { cx = gs.mobjs[mo].x >> 16; cy = gs.mobjs[mo].y >> 16; }
  for (var i = 0; i < lvl.numlines; i++) {
    let l = gs.lines[i];
    dbg_line(160 + ((l.v1x >> 16) - cx) / 8, 100 - ((l.v1y >> 16) - cy) / 8, 160 + ((l.v2x >> 16) - cx) / 8, 100 - ((l.v2y >> 16) - cy) / 8, 112u);
  }
  var t = gs.thinker_next[0];
  for (var guard = 0; guard < NUMTHINKERNODES && t != 0; guard++) {
    if (gs.thinker_kind[t] == TK_MOBJ) {
      let m = t - 1;
      let x = 160 + ((gs.mobjs[m].x >> 16) - cx) / 8; let y = 100 - ((gs.mobjs[m].y >> 16) - cy) / 8;
      if (x >= 0 && x < 320 && y >= 0 && y < 200) { scr.pix[y * 320 + x] = select(176u, 231u, m == mo); }
    }
    t = gs.thinker_next[t];
  }
}
