// ui_common.wgsl — drawing helpers shared by the UI pipelines (spec 10 §0.2–0.3, 09 §1.2). GPLv2.

const UI_ERR_MISSING: i32 = 300;   // a graphic is missing from the game file (arg: G_* name id)
const UI_ERR_OFFSCREEN: i32 = 301; // a graphic doesn't lie on the screen (args: G_* id or -lump, x)

// draw targets
const TG_PIX: i32 = 0;   // the picture
const TG_DISP: i32 = 1;  // what is shown during a melt
const TG_BACK: i32 = 2;  // the border pattern (rows 0..167)
const TG_BG: i32 = 3;    // the empty status bar (rows 168..199)

// message codes made by the UI (player.message)
const MSGU_MARK: i32 = -20;    // "marked spot" + number in msgarg[0]
const MSGU_EXTRA: i32 = -21;   // text in gs.ui.hu_extra

// text sources for the text routines
const SRC_MSGBUF: i32 = -1; const SRC_HUMSG: i32 = -2; const SRC_TITLE: i32 = -3; const SRC_CHAT: i32 = -4;
const SRC_EXTRA: i32 = -5; const SRC_UNDERSCORE: i32 = -6;
const SRC_SAVE: i32 = -10;   // -10 - slot
const SRC_CHATIN: i32 = -20; // -20 - player

fn src_len(s: i32) -> i32 {
  if (s >= 0) { return text_len(s); }
  switch (s) {
    case -1: { return gs.ui.msglen; }
    case -2: { return gs.ui.hu_msglen; }
    case -3: { return gs.ui.hu_titlelen; }
    case -4: { return gs.ui.chat_len; }
    case -5: { return gs.ui.hu_extralen; }
    case -6: { return 1; }
    default: {}
  }
  if (s <= -10 && s > -16) {
    let k = -10 - s; var n = 0;
    for (var i = 0; i < 24; i++) { if (gs.ui.save_strings[k * 24 + i] == 0) { break; } n++; }
    return n;
  }
  if (s <= -20 && s > -24) { return gs.ui.chat_inlen[-20 - s]; }
  return 0;
}
fn src_char(s: i32, i: i32) -> i32 {
  if (s >= 0) { return text_char(s, i); }
  switch (s) {
    case -1: { return gs.ui.msgbuf[clamp(i, 0, 319)]; }
    case -2: { return gs.ui.hu_msg[clamp(i, 0, 79)]; }
    case -3: { return gs.ui.hu_title[clamp(i, 0, 79)]; }
    case -4: { return gs.ui.chat_line[clamp(i, 0, 79)]; }
    case -5: { return gs.ui.hu_extra[clamp(i, 0, 95)]; }
    case -6: { return 95; }
    default: {}
  }
  if (s <= -10 && s > -16) { return gs.ui.save_strings[(-10 - s) * 24 + clamp(i, 0, 23)]; }
  if (s <= -20 && s > -24) { return gs.ui.chat_in[(-20 - s) * 80 + clamp(i, 0, 79)]; }
  return 0;
}

fn toupper(c: i32) -> i32 { if (c >= 97 && c <= 122) { return c - 32; } return c; }

// ---------------------------------------------------------------- pixels
fn back_get(x: i32, y: i32) -> u32 { let i = y * 320 + x; return (gs.ui.back[i >> 2u] >> (u32(i & 3) * 8u)) & 255u; }
fn back_put(x: i32, y: i32, c: u32) {
  let i = y * 320 + x; let sh = u32(i & 3) * 8u;
  gs.ui.back[i >> 2u] = (gs.ui.back[i >> 2u] & ~(255u << sh)) | ((c & 255u) << sh);
}
fn ui_put(t: i32, x: i32, y: i32, c: u32) {
  if (x < 0 || x >= 320 || y < 0 || y >= 200) { return; }
  switch (t) {
    case 0: { scr.pix[y * 320 + x] = c; }
    case 1: { scr.disp[y * 320 + x] = c; }
    case 2: { if (y < 168) { back_put(x, y, c); } }
    default: { if (y >= 168) { scr.bg[(y - 168) * 320 + x] = c; } }
  }
}

// ---------------------------------------------------------------- graphics (picture format, chapter 03)
fn g_lump(g: i32) -> i32 { return gname_lump(g); }
fn patch_w(l: i32) -> i32 { return wu16(lump_ofs(l)); }
fn patch_h(l: i32) -> i32 { return wu16(lump_ofs(l) + 2); }
fn patch_lo(l: i32) -> i32 { return ws16(lump_ofs(l) + 4); }
fn patch_to(l: i32) -> i32 { return ws16(lump_ofs(l) + 6); }
fn gw(g: i32) -> i32 { let l = g_lump(g); if (l < 0) { return 0; } return patch_w(l); }
fn gh(g: i32) -> i32 { let l = g_lump(g); if (l < 0) { return 0; } return patch_h(l); }

// Drawing is queued (gs.ui.ops) and done by ui_flush() at the end of a pipeline, so the drawing code exists only once.
// op word a: x+512 (10 bits) | y+512 (10 bits) << 10 | target << 20 | flip << 22 | kind << 23 ; word b: lump, or w | h << 16
fn ui_emit(a: i32, b: i32) {
  let n = gs.ui.nops;
  if (n >= 2048) { return; }
  gs.ui.ops[2 * n] = a; gs.ui.ops[2 * n + 1] = b; gs.ui.nops = n + 1;
}
// picture lump l at (x, y) with its offsets; id is reported on errors
fn draw_lump(x: i32, y: i32, l: i32, t: i32, flip: bool, id: i32) {
  if (l < 0) { fatal(UI_ERR_MISSING, id, 0); return; }
  ui_emit(((x + 512) & 1023) | (((y + 512) & 1023) << 10u) | (t << 20u) | (select(0, 1, flip) << 22u), l);
}
// restore a rectangle of the picture from the empty status bar
fn copy_bg(x: i32, y: i32, w: i32, h: i32) { ui_emit((x + 512) | ((y + 512) << 10u) | (1 << 23u), w | (h << 16u)); }
fn ui_flush() {
  for (var k = 0; k < min(gs.ui.nops, 2048); k++) {
    let a = gs.ui.ops[2 * k]; let b = gs.ui.ops[2 * k + 1];
    let x0 = (a & 1023) - 512; let y0 = ((a >> 10u) & 1023) - 512; let t = (a >> 20u) & 3;
    if ((a >> 23u) != 0) {
      let w = b & 0xffff; let h = b >> 16u;
      for (var yy = max(y0, 168); yy < min(y0 + h, 200); yy++) {
        for (var xx = max(x0, 0); xx < min(x0 + w, 320); xx++) { scr.pix[yy * 320 + xx] = scr.bg[(yy - 168) * 320 + xx]; }
      }
      continue;
    }
    let o = lump_ofs(b); let w = wu16(o); let flip = ((a >> 22u) & 1) != 0;
    let px = x0 - ws16(o + 4); let py = y0 - ws16(o + 6);
    if (px < 0 || px + w > 320 || py < 0 || py + wu16(o + 2) > 200) { fatal(UI_ERR_OFFSCREEN, -1 - b, x0); continue; }
    for (var c = 0; c < min(w, 320); c++) {
      var sc = c; if (flip) { sc = w - 1 - c; }
      var p = o + ws32(o + 8 + 4 * sc);
      for (var g = 0; g < 128; g++) {
        let top = wbyte(p); if (top == 255) { break; }
        let n = wbyte(p + 1);
        for (var i = 0; i < n; i++) { ui_put(t, px + c, py + top + i, u32(wbyte(p + 3 + i))); }
        p += n + 4;
      }
    }
  }
  gs.ui.nops = 0;
}
fn draw_g(x: i32, y: i32, g: i32, t: i32) { draw_lump(x, y, g_lump(g), t, false, g); }
// a graphic that may be missing (left out then)
fn draw_g_opt(x: i32, y: i32, g: i32, t: i32) { if (g_lump(g) >= 0) { draw_lump(x, y, g_lump(g), t, false, g); } }

// one pixel of picture l placed with its top left corner at (x0, y0); -1 = transparent (for parallel drawing)
fn patch_pixel(l: i32, x0: i32, y0: i32, px: i32, py: i32) -> i32 {
  if (l < 0) { return -1; }
  let o = lump_ofs(l);
  let w = wu16(o);
  let c = px - x0; if (c < 0 || c >= w) { return -1; }
  let r = py - y0; if (r < 0) { return -1; }
  var p = o + ws32(o + 8 + 4 * c);
  for (var g = 0; g < 128; g++) {
    let top = wbyte(p); if (top == 255) { break; }
    let n = wbyte(p + 1);
    if (r >= top && r < top + n) { return wbyte(p + 3 + r - top); }
    p += n + 4;
  }
  return -1;
}

// ---------------------------------------------------------------- font and texts (spec 10 §0.3, §4.1)
fn font_g(c: i32) -> i32 { return G_STCFN033 + c - 33; }
fn font_height() -> i32 { return gh(G_STCFN033); }
fn char_step(c0: i32) -> i32 { let c = toupper(c0); if (c >= 33 && c <= 95) { return gw(font_g(c)); } return 4; }
// width of the characters [i0, i1) of a text (M_StringWidth)
fn string_width(s: i32, i0: i32, i1: i32) -> i32 {
  var w = 0;
  for (var i = i0; i < min(i1, i0 + 400); i++) { w += char_step(src_char(s, i)); }
  return w;
}
// M_WriteText: line breaks go back to x and 12 down; a character beyond column 320 ends the text
fn write_text(x: i32, y: i32, s: i32, i0: i32, i1: i32, t: i32) {
  var cx = x; var cy = y;
  for (var i = i0; i < min(i1, i0 + 400); i++) {
    let c = toupper(src_char(s, i));
    if (c == 0) { break; }
    if (c == 10) { cx = x; cy += 12; continue; }
    if (c < 33 || c > 95) { cx += 4; continue; }
    let w = gw(font_g(c));
    if (cx + w > 320) { break; }
    draw_g(cx, cy, font_g(c), t);
    cx += w;
  }
}
// HUlib_drawTextLine (spec 10 §2.1)
fn draw_hu_line(s: i32, x: i32, y: i32, cursor: bool) {
  var cx = x;
  let n = min(src_len(s), 80);
  for (var i = 0; i < n; i++) {
    let c = toupper(src_char(s, i));
    if (c != 32 && c >= 33 && c <= 95) {
      let w = gw(font_g(c));
      if (cx + w > 320) { break; }
      draw_g(cx, y, font_g(c), TG_PIX);
      cx += w;
    } else {
      cx += 4; if (cx >= 320) { break; }
    }
  }
  if (cursor && cx + gw(font_g(95)) <= 320) { draw_g(cx, y, font_g(95), TG_PIX); }
}

// ---------------------------------------------------------------- view window (spec 09 §2)
fn view_rect(blocks: i32) -> vec4<i32> {
  if (blocks >= 11) { return vec4<i32>(0, 0, 320, 200); }
  if (blocks == 10) { return vec4<i32>(0, 0, 320, 168); }
  let w = blocks * 32; let h = (blocks * 168 / 10) & ~7;
  return vec4<i32>((320 - w) / 2, (168 - h) / 2, w, h);
}

// the local player whose bar, messages and colors are shown
fn local_player() -> i32 { return gs.g.consoleplayer; }

// ---------------------------------------------------------------- automap scale (spec 10 §3.1)
fn ftom(x: i32) -> i32 { return fixmul(x << 16u, gs.ui.scale_ftom); }
fn mtof(x: i32) -> i32 { return fixmul(x, gs.ui.scale_mtof) >> 16u; }
fn am_activate_new_scale() {
  gs.ui.m_x += gs.ui.m_w / 2; gs.ui.m_y += gs.ui.m_h / 2;
  gs.ui.m_w = ftom(320); gs.ui.m_h = ftom(168);
  gs.ui.m_x -= gs.ui.m_w / 2; gs.ui.m_y -= gs.ui.m_h / 2;
  gs.ui.m_x2 = gs.ui.m_x + gs.ui.m_w; gs.ui.m_y2 = gs.ui.m_y + gs.ui.m_h;
}
fn am_close(feed: bool) {
  gs.ui.automapactive = 0;
  if (feed) { gs.ui.am_stopped = 1; gs.ui.am_feed += 1; }
}
