// ui_menu.wgsl — pause sign, menus, notes and questions (spec 10 §0.4 steps 7-8, §4.1, §4.5, §4.6) and the
// screen melt (spec 10 §7, 09 §14.2). One thread.
// mode 0: after the border: pause sign and menu into the picture, then melt start / melt steps.
// mode 1: during a melt, the menu again on top of the melted picture.
// GPLv2.

fn menu_xy(m: i32) -> vec2<i32> {
  switch (m) {
    case 0: { return vec2(97, select(64, 72, commercial())); }
    case 1, 2: { return vec2(48, 63); }
    case 3: { return vec2(60, 37); }
    case 4: { return vec2(80, 64); }
    case 5, 6: { return vec2(80, 54); }
    case 7: { return vec2(280, 185); }
    default: { return vec2(330, select(175, 165, commercial())); }
  }
}
fn item_g(m: i32, i: i32) -> i32 {
  switch (m) {
    case 0: {
      var a = array<i32, 6>(G_M_NGAME, G_M_OPTION, G_M_LOADG, G_M_SAVEG, G_M_RDTHIS, G_M_QUITG);
      if (commercial() && i == 4) { return G_M_QUITG; }
      return a[clamp(i, 0, 5)];
    }
    case 1: { return G_M_EPI1 + i; }
    case 2: { var a = array<i32, 5>(G_M_JKILL, G_M_ROUGH, G_M_HURT, G_M_ULTRA, G_M_NMARE); return a[clamp(i, 0, 4)]; }
    case 3: { var a = array<i32, 8>(G_M_ENDGAM, G_M_MESSG, G_M_DETAIL, G_M_SCRNSZ, -1, G_M_MSENS, -1, G_M_SVOL); return a[clamp(i, 0, 7)]; }
    case 4: { var a = array<i32, 4>(G_M_SFXVOL, -1, G_M_MUSVOL, -1); return a[clamp(i, 0, 3)]; }
    default: { return -1; }
  }
}
fn menu_items(m: i32) -> i32 {
  switch (m) {
    case 0: { return select(6, 5, commercial()); }
    case 1: { return select(3, 4, hdr(H_GAMEMODE) == 2); }
    case 2: { return 5; } case 3: { return 8; } case 4: { return 4; } case 5, 6: { return 6; }
    default: { return 1; }
  }
}
fn thermo(x: i32, y: i32, n: i32, v: i32, t: i32) {
  var xx = x;
  draw_g(xx, y, G_M_THERML, t); xx += 8;
  for (var i = 0; i < n; i++) { draw_g(xx, y, G_M_THERMM, t); xx += 8; }
  draw_g(xx, y, G_M_THERMR, t);
  draw_g(x + 8 + v * 8, y, G_M_THERMO, t);
}
fn m_drawer(t: i32) {
  gs.ui.inhelpscreens = 0;
  if (gs.ui.msg_to_print != 0) {
    let fh = font_height();
    let n = gs.ui.msglen;
    var lines = 1;
    for (var i = 0; i < n; i++) { if (gs.ui.msgbuf[i] == 10) { lines++; } }
    var y = 100 - (lines * fh) / 2;
    var start = 0;
    for (var g = 0; g < 64; g++) {
      if (start >= n) { break; }
      var e = start;
      for (var k = 0; k < 320; k++) { if (e >= n || gs.ui.msgbuf[e] == 10) { break; } e++; }
      let x = 160 - string_width(SRC_MSGBUF, start, e) / 2;
      write_text(x, y, SRC_MSGBUF, start, e, t);
      y += fh;
      start = e + 1;
    }
    return;
  }
  if (gs.ui.menuactive == 0) { return; }
  let m = gs.ui.menu_cur; let p = menu_xy(m);
  switch (m) {
    case 0: { draw_g(94, 2, G_M_DOOM, t); }
    case 1: { draw_g(54, 38, G_M_EPISOD, t); }
    case 2: { draw_g(96, 14, G_M_NEWG, t); draw_g(54, 38, G_M_SKILL, t); }
    case 3: {
      draw_g(108, 15, G_M_OPTTTL, t);
      draw_g(p.x + 175, p.y + 16 * 2, select(G_M_GDHIGH, G_M_GDLOW, gs.ui.setdetail != 0), t);
      draw_g(p.x + 120, p.y + 16 * 1, select(G_M_MSGOFF, G_M_MSGON, gs.ui.showmessages != 0), t);
      thermo(p.x, p.y + 16 * 6, 10, gs.ui.mouse_sens, t);
      thermo(p.x, p.y + 16 * 4, 9, gs.ui.setblocks - 3, t);
    }
    case 4: {
      draw_g(60, 38, G_M_SVOL, t);
      thermo(p.x, p.y + 16, 16, gs.snd.sfxvolume, t);
      thermo(p.x, p.y + 16 * 3, 16, gs.snd.musicvolume, t);
    }
    case 5, 6: {
      draw_g(72, 28, select(G_M_LOADG, G_M_SAVEG, m == 6), t);
      for (var i = 0; i < 6; i++) {
        let y = p.y + 16 * i;
        draw_g(p.x - 8, y + 7, G_M_LSLEFT, t);
        for (var k = 0; k < 24; k++) { draw_g(p.x + 8 * k, y + 7, G_M_LSCNTR, t); }
        draw_g(p.x + 8 * 24, y + 7, G_M_LSRGHT, t);
        write_text(p.x, y, SRC_SAVE - i, 0, src_len(SRC_SAVE - i), t);
      }
      if (m == 6 && gs.ui.save_enter != 0) {
        let s = SRC_SAVE - gs.ui.save_slot;
        let w = string_width(s, 0, src_len(s));
        write_text(p.x + w, p.y + 16 * gs.ui.save_slot, SRC_UNDERSCORE, 0, 1, t);
      }
    }
    default: { gs.ui.inhelpscreens = 1; }   // the page itself is drawn by the parallel pass
  }
  var y = p.y;
  for (var i = 0; i < menu_items(m); i++) {
    let g = item_g(m, i);
    if (g >= 0) { draw_g_opt(p.x, y, g, t); }
    y += 16;
  }
  draw_g(p.x - 32, p.y - 5 + gs.ui.item_on * 16, G_M_SKULL1 + gs.ui.which_skull, t);
}

// one melt step for every strip; true if a strip changed
fn melt_step() -> bool {
  var changed = false;
  for (var i = 0; i < 160; i++) {
    let v = gs.ui.melt_y[i];
    if (v < 0) { gs.ui.melt_y[i] = v + 1; changed = true; }
    else if (v < 200) {
      var dy = 8; if (v < 16) { dy = v + 1; }
      if (v + dy >= 200) { dy = 200 - v; }
      gs.ui.melt_y[i] = v + dy; changed = true;
    }
  }
  return changed;
}
fn melt_steps() {
  var tics = io.realtics - gs.ui.melt_last;
  if (tics < 1) { tics = 1; } if (tics > 40) { tics = 40; }
  gs.ui.melt_last = io.realtics;
  var any = false;
  for (var k = 0; k < tics; k++) { if (melt_step()) { any = true; } }
  scr.showdisp = 1;
  if (!any) { gs.ui.wipe = 0; }
}

fn menu_frame() {
  if (prm.mode == 1) { if (scr.showdisp != 0) { m_drawer(TG_DISP); } return; }
  if (gs.ui.wipe != 0) { melt_steps(); return; }
  // 7. pause sign
  if (gs.g.paused != 0 && gs.ui.j_help < 0) {
    var y = gs.ui.view_y + 4; if (gs.ui.automapactive != 0) { y = 4; }
    draw_g(gs.ui.view_x + (gs.ui.view_w - 68) / 2, y, G_M_PAUSE, TG_PIX);
  }
  // 8. menu
  m_drawer(TG_PIX);
  // the melt begins: 320 display draws, then the first step
  if (gs.ui.wipe_now != 0) {
    snd_flush();
    var prev = -(m_random() % 16);
    gs.ui.melt_y[0] = prev;
    for (var i = 1; i < 320; i++) {
      var v = prev + (m_random() % 3) - 1;
      if (v > 0) { v = 0; } else if (v == -16) { v = -15; }
      if (i < 160) { gs.ui.melt_y[i] = v; }
      prev = v;
    }
    gs.ui.wipe = 1; gs.ui.melt_last = io.realtics - 1;
    melt_steps();
  }
}
@compute @workgroup_size(1) fn main() {
  if (gs.g.error != 0 || gs.ui.started == 0) { return; }
  menu_frame();
  ui_flush();
}
