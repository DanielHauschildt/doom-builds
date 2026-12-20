// ui_par.wgsl — full-screen work with one thread per pixel (spec 10 §0.4, §6.2, §7; 09 §14).
// mode 0: melt start copy, border pattern fill, background of the screen (page, flat, end pictures, automap clear)
// mode 1: whole view border, help page
// mode 2: melt picture (old/new by strip), help page on it
// GPLv2.

fn flat_pixel(l: i32, x: i32, y: i32) -> u32 { return u32(wbyte(lump_ofs(l) + (y & 63) * 64 + (x & 63))); }

fn bunny_pixel(x: i32, y: i32) -> i32 {
  var scrolled = 320 - (gs.ui.f_count - 230) / 2;
  if (scrolled > 320) { scrolled = 320; }
  if (scrolled < 0) { scrolled = 0; }
  let c = x + scrolled;
  if (c < 320) { return patch_pixel(g_lump(G_PFUB2), 0, 0, c, y); }
  return patch_pixel(g_lump(G_PFUB1), 0, 0, c - 320, y);
}

@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let i = i32(gid.x);
  if (i >= 64000 || gs.g.error != 0) { return; }
  let x = i % 320; let y = i / 320;
  if (prm.mode == 0) {
    if (gs.ui.j_copyold != 0) { scr.old[i] = scr.pix[i]; }
    if (gs.ui.j_backfill != 0 && i < 13440) {
      let l = g_lump(gs.ui.j_backfill);
      if (l >= 0) {
        var w = 0u;
        for (var k = 0; k < 4; k++) { let p = i * 4 + k; w |= flat_pixel(l, p % 320, p / 320) << (u32(k) * 8u); }
        gs.ui.back[i] = w;
      }
    }
    switch (gs.ui.j_bg) {
      case 1: { let c = patch_pixel(gs.ui.j_bg_lump, gs.ui.j_bg_x, gs.ui.j_bg_y, x, y); if (c >= 0) { scr.pix[i] = u32(c); } }
      case 2: { scr.pix[i] = flat_pixel(gs.ui.j_bg_lump, x, y); }
      case 3: { let c = bunny_pixel(x, y); if (c >= 0) { scr.pix[i] = u32(c); } }
      case 4: { if (y < 168) { scr.pix[i] = 0u; } }
      default: {}
    }
  } else if (prm.mode == 1) {
    if (gs.ui.j_border != 0 && y < 168) {
      if (x < gs.ui.view_x || x >= gs.ui.view_x + gs.ui.view_w || y < gs.ui.view_y || y >= gs.ui.view_y + gs.ui.view_h) {
        scr.pix[i] = back_get(x, y);
      }
    }
    if (gs.ui.wipe == 0 && gs.ui.j_help >= 0) {
      let l = gs.ui.j_help;
      let c = patch_pixel(l, -patch_lo(l), -patch_to(l), x, y); if (c >= 0) { scr.pix[i] = u32(c); }
    }
  } else {
    if (scr.showdisp == 0) { return; }
    let v = max(gs.ui.melt_y[x >> 1u], 0);
    if (y < v) { scr.disp[i] = scr.pix[i]; } else { scr.disp[i] = scr.old[(y - v) * 320 + x]; }
    if (gs.ui.j_help >= 0) {
      let l = gs.ui.j_help;
      let c = patch_pixel(l, -patch_lo(l), -patch_to(l), x, y); if (c >= 0) { scr.disp[i] = u32(c); }
    }
  }
}
