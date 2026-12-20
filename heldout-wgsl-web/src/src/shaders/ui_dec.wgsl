// ui_dec.wgsl — the order of the picture (spec 10 §0.4, 09 §2, §13, §14.1). One thread.
// mode 0 (before the 3D view): view size, melt start, strips behind texts, which background the parallel pass draws.
// mode 1 (after the 3D view): message, chat and map title, whether the whole border is painted, the help page job.
// GPLv2.

const BG_NONE: i32 = 0; const BG_PATCH: i32 = 1; const BG_FLAT: i32 = 2; const BG_BUNNY: i32 = 3; const BG_AMCLEAR: i32 = 4;

fn set_bg_patch(g: i32) {
  let l = g_lump(g);
  if (l < 0) { fatal(UI_ERR_MISSING, g, 0); return; }
  gs.ui.j_bg = BG_PATCH; gs.ui.j_bg_lump = l; gs.ui.j_bg_x = -patch_lo(l); gs.ui.j_bg_y = -patch_to(l);
}
fn view_width_cols() -> i32 { return gs.ui.view_w >> u32(gs.ui.detail); }

// HU_Erase: rows of message and chat line get the border back outside the view (spec 10 §0.5)
fn hu_erase() {
  if (gs.ui.automapactive != 0 || gs.ui.view_x == 0) { return; }
  let fh = font_height();
  let vx = gs.ui.view_x; let vy = gs.ui.view_y; let vh = gs.ui.view_h;
  for (var line = 0; line < 2; line++) {
    let y0 = line * (fh + 1);
    for (var y = y0; y < min(y0 + fh + 1, 168); y++) {
      if (y < vy || y >= vy + vh) {
        for (var x = 0; x < 320; x++) { scr.pix[y * 320 + x] = back_get(x, y); }
      } else {
        for (var x = 0; x < vx; x++) { scr.pix[y * 320 + x] = back_get(x, y); }
        let rs = vx + view_width_cols();
        for (var x = rs; x < min(rs + vx, 320); x++) { scr.pix[y * 320 + x] = back_get(x, y); }
      }
    }
  }
}

fn decide_pre() {
  gs.ui.j_copyold = 0; gs.ui.j_backfill = 0; gs.ui.j_bg = BG_NONE; gs.ui.j_border = 0; gs.ui.view_on = 0; gs.ui.wipe_now = 0;
  if (gs.ui.quit_at >= 0 && io.realtics >= gs.ui.quit_at) { io.quit = 1; }
  scr.gamma = gs.ui.usegamma;
  if (gs.ui.wipe != 0 || gs.ui.started == 0 || gs.g.gametic == 0) { return; }
  scr.showdisp = 0;
  // 1. view size or detail
  if (gs.ui.setsizeneeded != 0) {
    gs.ui.setsizeneeded = 0;
    gs.ui.screenblocks = gs.ui.setblocks; gs.ui.detail = gs.ui.setdetail;
    gs.ui.oldgamestate = -1; gs.ui.borderdrawcount = 3;
  }
  let r = view_rect(gs.ui.screenblocks);
  gs.ui.view_x = r.x; gs.ui.view_y = r.y; gs.ui.view_w = r.z; gs.ui.view_h = r.w;
  let gst = gs.g.gamestate;
  // 2. melt
  if (gst != gs.ui.wipegamestate) { gs.ui.wipe_now = 1; gs.ui.j_copyold = 1; }
  // 3. strips behind the texts
  if (gst == GS_LEVEL && gs.g.gametic != 0) { hu_erase(); }
  // 4. the screen
  gs.ui.redrawsbar = 0;
  switch (gst) {
    case 0: {
      if (gs.g.gametic != 0) {
        if (gs.ui.automapactive != 0) { gs.ui.j_bg = BG_AMCLEAR; }
        if (gs.ui.wipe_now != 0 || (gs.ui.view_h != 200 && gs.ui.fullscreen != 0)) { gs.ui.redrawsbar = 1; }
        if (gs.ui.inhelpscreensstate != 0 && gs.ui.inhelpscreens == 0) { gs.ui.redrawsbar = 1; }
        gs.ui.view_on = select(1, 0, gs.ui.automapactive != 0);
      }
    }
    case 1: {
      if (commercial() || gs.ui.wi_epsd > 2) { set_bg_patch(G_INTERPIC); } else { set_bg_patch(G_WIMAP0 + gs.ui.wi_epsd); }
    }
    case 2: {
      if (gs.ui.f_stage == 2) { set_bg_patch(G_BOSSBACK); }
      else if (gs.ui.f_stage == 0) {
        let l = g_lump(gs.ui.f_flat);
        if (l < 0) { fatal(UI_ERR_MISSING, gs.ui.f_flat, 0); } else { gs.ui.j_bg = BG_FLAT; gs.ui.j_bg_lump = l; }
      } else {
        switch (gs.g.gameepisode) {
          case 1: { set_bg_patch(select(G_HELP2, G_CREDIT, hdr(H_GAMEMODE) == 2)); }
          case 2: { set_bg_patch(G_VICTORY2); }
          case 3: { gs.ui.j_bg = BG_BUNNY; if (g_lump(G_PFUB1) < 0) { fatal(UI_ERR_MISSING, G_PFUB1, 0); } if (g_lump(G_PFUB2) < 0) { fatal(UI_ERR_MISSING, G_PFUB2, 0); } }
          case 4: { set_bg_patch(G_ENDPIC); }
          default: {}
        }
      }
    }
    default: { set_bg_patch(gs.g.pagename); }
  }
  // 5. palette 0 for a new kind of screen that isn't a level
  if (gst != gs.ui.oldgamestate && gst != GS_LEVEL) { scr.palette = 0; }
  // R_FillBackScreen
  if (gst == GS_LEVEL && gs.ui.oldgamestate != GS_LEVEL) {
    gs.ui.viewactivestate = 0;
    if (gs.ui.view_w != 320) { gs.ui.j_backfill = select(G_FLOOR7_2, G_GRNROCK, commercial()); }
  }
}

fn hu_drawer() {
  let fh = font_height();
  if (gs.ui.message_on != 0) { draw_hu_line(SRC_HUMSG, 0, 0, false); }
  if (gs.ui.chat_on != 0) { draw_hu_line(SRC_CHAT, 0, fh + 1, true); }
  if (gs.ui.automapactive != 0) { draw_hu_line(SRC_TITLE, 0, 167 - fh, false); }
}

fn decide_post() {
  // help page (drawn by the parallel pass under the menu, also during a melt)
  gs.ui.j_help = -1;
  if (gs.ui.menuactive != 0 && gs.ui.msg_to_print == 0 && gs.ui.menu_cur >= 7) {
    var g = G_HELP2;
    if (gs.ui.menu_cur == 8) { g = select(G_HELP1, G_HELP, commercial()); }
    gs.ui.j_help = g_lump(g);
    if (gs.ui.j_help < 0) { fatal(UI_ERR_MISSING, g, 0); }
  }
  if (gs.ui.wipe != 0 || gs.ui.started == 0 || gs.g.gametic == 0) { return; }
  let gst = gs.g.gamestate;
  if (gst == GS_LEVEL && gs.g.gametic != 0) { hu_drawer(); }
  // 6. the whole border
  if (gst == GS_LEVEL && gs.ui.automapactive == 0 && gs.ui.view_w != 320) {
    if (gs.ui.menuactive != 0 || gs.ui.menuactivestate != 0 || gs.ui.viewactivestate == 0) { gs.ui.borderdrawcount = 3; }
    if (gs.ui.borderdrawcount != 0) { gs.ui.j_border = 1; gs.ui.borderdrawcount -= 1; }
  }
  gs.ui.menuactivestate = gs.ui.menuactive; gs.ui.viewactivestate = gs.g.viewactive;
  gs.ui.inhelpscreensstate = gs.ui.inhelpscreens;
  gs.ui.oldgamestate = gst; gs.ui.wipegamestate = gst;
}

@compute @workgroup_size(1) fn main() {
  if (gs.g.error != 0) { return; }
  if (prm.mode == 0) { decide_pre(); } else { decide_post(); ui_flush(); }
}
