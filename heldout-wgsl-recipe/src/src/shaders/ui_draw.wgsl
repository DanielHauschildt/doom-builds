// ui_draw.wgsl — drawing side of chapter 10 and the frame composition (D_Display, chapter 10 §0.4):
// status bar, messages, automap, menus, intermission, finale, title pages, view border, screen melt, palette.
// Patches are queued as draw requests and drawn by a single V_DrawPatch call site (compile time on lavapipe).

const DRW_BGFLAT: i32 = T_SIZE + 78336;
var<private> nreq: i32;

fn gfx(i: i32) -> i32 { return U[U_GFX + i]; }
fn pw(l: i32) -> i32 { return wad_s16(lump_pos(l)); }
fn ph(l: i32) -> i32 { return wad_s16(lump_pos(l) + 2u); }
fn plo(l: i32) -> i32 { return wad_s16(lump_pos(l) + 4u); }
fn pto(l: i32) -> i32 { return wad_s16(lump_pos(l) + 6u); }

// flags: 1 ignore offsets, 2 mirrored; columns [c0, c1) of the graphic (c1 < 0: all)
fn pushc(l: i32, x: i32, y: i32, fl: i32, c0: i32, c1: i32) {
  if (l < 0 || nreq >= MAXREQ) { return; }
  let b = U_REQ + nreq * 6;
  U[b] = l; U[b + 1] = x; U[b + 2] = y; U[b + 3] = fl; U[b + 4] = c0; U[b + 5] = c1;
  nreq = nreq + 1;
}
fn push(l: i32, x: i32, y: i32) { pushc(l, x, y, 0, 0, -1); }

fn V_DrawPatch(l: i32, x: i32, y: i32, fl: i32, c0: i32, c1in: i32) {
  let base = lump_pos(l);
  let w = wad_s16(base);
  var x0 = x; var y0 = y;
  if ((fl & 1) == 0) { x0 = x0 - wad_s16(base + 4u); y0 = y0 - wad_s16(base + 6u); }
  var c1 = c1in; if (c1 < 0 || c1 > w) { c1 = w; }
  for (var c = max(c0, 0); c < c1; c++) {
    let sx = x0 + c - c0;
    if (sx < 0 || sx >= 320) { continue; }
    var src = c; if ((fl & 2) != 0) { src = w - 1 - c; }
    var p = base + wad_u32(base + 8u + u32(src) * 4u);
    for (var guard = 0; guard < 256; guard++) {
      let top = i32(wad_byte(p));
      if (top == 255) { break; }
      let len = i32(wad_byte(p + 1u));
      for (var j = 0; j < len; j++) {
        let sy = y0 + top + j;
        if (sy >= 0 && sy < 200) { scr[sy * 320 + sx] = wad_byte(p + 3u + u32(j)); }
      }
      p = p + u32(len) + 4u;
    }
  }
}
fn flush() {
  for (var i = 0; i < nreq; i++) {
    let b = U_REQ + i * 6;
    V_DrawPatch(U[b], U[b + 1], U[b + 2], U[b + 3], U[b + 4], U[b + 5]);
  }
  nreq = 0;
}

// ---------------------------------------------------------------- text (§0.3)
fn tchr(kind: i32, id: i32, i: i32) -> i32 { if (kind == 0) { return txt_char(id, i); } return U[id + i]; }
fn font_lump(c0: i32) -> i32 {
  var c = c0; if (c >= 97 && c <= 122) { c = c - 32; }
  if (c < 33 || c > 95) { return -1; }
  return gfx(GFX_FONT + c - 33);
}
fn font_h() -> i32 { return ph(gfx(GFX_FONT)); }
// mode 0: one line of the HUD; 1: lines go back to x0 and down by lh; 2: each line centered on 160
fn draw_text(kind: i32, id: i32, n: i32, x0: i32, y0: i32, lh: i32, mode: i32) {
  var x = x0; var y = y0;
  var linestart = true;
  for (var i = 0; i < n; i++) {
    if (linestart && mode == 2) {
      var w = 0;
      for (var j = i; j < n; j++) {
        let c = tchr(kind, id, j);
        if (c == 10) { break; }
        let l = font_lump(c);
        if (l < 0) { w = w + 4; } else { w = w + pw(l); }
      }
      x = 160 - w / 2;
    }
    linestart = false;
    let c = tchr(kind, id, i);
    if (c == 10 && mode != 0) { x = select(x0, 0, mode == 2); y = y + lh; linestart = true; continue; }
    let l = font_lump(c);
    if (l < 0) { x = x + 4; if (mode == 0 && x >= 320) { break; } continue; }
    let w = pw(l);
    if (x + w > 320) { if (mode == 2) { continue; } break; }
    push(l, x, y);
    x = x + w;
  }
}
fn text_width(kind: i32, id: i32, n: i32) -> i32 {
  var w = 0;
  for (var i = 0; i < n; i++) { let l = font_lump(tchr(kind, id, i)); if (l < 0) { w = w + 4; } else { w = w + pw(l); } }
  return w;
}

// ---------------------------------------------------------------- view geometry (chapter 09)
fn view_w() -> i32 { let b = G.cfg_screenblocks; if (b >= 10) { return 320; } return b * 32; }
fn view_h() -> i32 { let b = G.cfg_screenblocks; if (b >= 11) { return 200; } if (b == 10) { return 168; } return (b * 168 / 10) & ~7; }
fn view_x() -> i32 { return (320 - view_w()) / 2; }
fn view_y() -> i32 { if (view_w() == 320) { return 0; } return (168 - view_h()) / 2; }

// flat lump l tiled over [x0, x1) x [y0, y1), leaving out the view when hole is set
fn fill_flat(l: i32, y1: i32, hole: bool) {
  if (l < 0) { return; }
  let base = lump_pos(l);
  let vx = view_x(); let vy = view_y(); let vw = view_w(); let vh = view_h();
  for (var y = 0; y < y1; y++) {
    for (var x = 0; x < 320; x++) {
      if (hole && x >= vx && x < vx + vw && y >= vy && y < vy + vh) { continue; }
      scr[y * 320 + x] = wad_byte(base + u32((y & 63) * 64 + (x & 63)));
    }
  }
}

// ---------------------------------------------------------------- status bar (§1)
fn st_num(v0: i32, digits: i32, xr: i32, y: i32, series: i32) {
  var v = v0; let neg = v < 0;
  if (neg) { if (digits == 2 && v < -9) { v = -9; } else if (digits == 3 && v < -99) { v = -99; } v = -v; }
  if (v == 1994) { return; }
  let dw = pw(gfx(series));
  var x = xr;
  if (v == 0) { push(gfx(series), x - dw, y); }
  var d = digits;
  while (v != 0 && d > 0) { x = x - dw; push(gfx(series + v % 10), x, y); v = v / 10; d = d - 1; }
  if (neg) { push(gfx(GFX_STTMINUS), x - 8, y); }
}
fn draw_statusbar() {
  let p = G.consoleplayer;
  let pl = G.players[p];
  if (gfx(GFX_STBAR) >= 0) { push(gfx(GFX_STBAR), 0, 168); }
  else { push(gfx(GFX_STMBARL), 0, 168); push(gfx(GFX_STMBARR), 104, 168); }
  if (G.netgame != 0) { push(gfx(GFX_STFB0 + U[U_STFB]), 143, 168); }
  let am = weap(pl.readyweapon, WI_AMMO);
  if (am != 5) { st_num(pl.ammo[am], 3, 44, 171, GFX_STTNUM); }
  push(gfx(GFX_STTPRCNT), 90, 171);
  st_num(pl.health, 3, 90, 171, GFX_STTNUM);
  if (G.deathmatch == 0) {
    push(gfx(GFX_STARMS), 104, 168);
    for (var i = 0; i < 6; i++) {
      let s = select(GFX_STGNUM, GFX_STYSNUM, pl.weaponowned[i + 1] != 0);
      push(gfx(s + 2 + i), 111 + (i % 3) * 12, 172 + (i / 3) * 10);
    }
  } else { st_num(U[U_FRAGS], 2, 138, 171, GFX_STTNUM); }
  let f = U[U_FACE];
  var fl = gfx(GFX_FACES + min(f, 39));
  if (f == 40) { fl = gfx(GFX_STFGOD0); } else if (f == 41) { fl = gfx(GFX_STFDEAD0); }
  push(fl, 143, 168);
  push(gfx(GFX_STTPRCNT), 221, 171);
  st_num(pl.armorpoints, 3, 221, 171, GFX_STTNUM);
  for (var i = 0; i < 3; i++) { let k = U[U_KEYS + i]; if (k >= 0) { push(gfx(GFX_STKEYS + k), 239, 171 + i * 10); } }
  let rows = array<i32, 4>(173, 179, 191, 185);
  for (var i = 0; i < 4; i++) {
    st_num(pl.ammo[i], 3, 288, rows[i], GFX_STYSNUM);
    st_num(pl.maxammo[i], 3, 314, rows[i], GFX_STYSNUM);
  }
}

// ---------------------------------------------------------------- automap (§3.5 to §3.7)
fn am_add(x1: i32, y1: i32, x2: i32, y2: i32, c: i32) {
  let n = U[AM_LINES - 1];
  if (n >= AM_MAXLINES) { return; }
  let b = AM_LINES + n * 5;
  U[b] = x1; U[b + 1] = y1; U[b + 2] = x2; U[b + 3] = y2; U[b + 4] = c;
  U[AM_LINES - 1] = n + 1;
}
fn am_shape(kind: i32, x: i32, y: i32, ang: u32, c: i32) {
  let arrow = array<i32, 28>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 299593, 1198372, 0, 599186, -299593,
    -1048576, 0, -1348168, 299593, -1048576, 0, -1348168, -299593, -748983, 0, -1048576, 299593, -748983, 0, -1048576, -299593);
  let cheat = array<i32, 64>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 199728, 1198372, 0, 599186, -199728,
    -1048576, 0, -1348168, 199728, -1048576, 0, -1348168, -199728, -748983, 0, -1048576, 199728, -748983, 0, -1048576, -199728,
    -599186, 0, -599186, -199728, -599186, -199728, -399458, -199728, -399458, -199728, -399458, 299593,
    -199728, 0, -199728, -199728, -199728, -199728, 0, -199728, 0, -199728, 0, 299593,
    199728, 299593, 199728, -171196, 199728, -171196, 237177, -208645, 237177, -208645, 319565, -171196);
  let tri = array<i32, 12>(-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, -524288, 734000, -524288, -734000);
  var n = 7; if (kind == 1) { n = 16; } else if (kind == 2) { n = 3; }
  let fa = fineidx(ang);
  let cs = finecosine(fa); let sn = finesine(fa);
  for (var i = 0; i < n; i++) {
    var p = array<i32, 4>(0, 0, 0, 0);
    for (var j = 0; j < 4; j++) {
      if (kind == 0) { p[j] = arrow[i * 4 + j]; } else if (kind == 1) { p[j] = cheat[i * 4 + j]; } else { p[j] = tri[i * 4 + j]; }
    }
    if (ang != 0u) {
      for (var j = 0; j < 2; j++) {
        let px = p[j * 2]; let py = p[j * 2 + 1];
        p[j * 2] = FixedMul(px, cs) - FixedMul(py, sn);
        p[j * 2 + 1] = FixedMul(px, sn) + FixedMul(py, cs);
      }
    }
    am_add(p[0] + x, p[1] + y, p[2] + x, p[3] + y, c);
  }
}
fn am_oc(x: i32, y: i32) -> i32 {
  var o = 0;
  if (y < 0) { o = 1; } else if (y >= 168) { o = 2; }
  if (x < 0) { o = o | 4; } else if (x >= 320) { o = o | 8; }
  return o;
}
fn am_line(mx1: i32, my1: i32, mx2: i32, my2: i32, c: i32) {
  let wx = U[AM_X]; let wy = U[AM_Y]; let wx2 = wx + U[AM_W]; let wy2 = wy + U[AM_H];
  if ((my1 > wy2 && my2 > wy2) || (my1 < wy && my2 < wy) || (mx1 < wx && mx2 < wx) || (mx1 > wx2 && mx2 > wx2)) { return; }
  var ax = FixedMul(mx1 - wx, U[AM_SCALE]) >> 16u; var ay = 168 - (FixedMul(my1 - wy, U[AM_SCALE]) >> 16u);
  var bx = FixedMul(mx2 - wx, U[AM_SCALE]) >> 16u; var by = 168 - (FixedMul(my2 - wy, U[AM_SCALE]) >> 16u);
  var o1 = am_oc(ax, ay); var o2 = am_oc(bx, by);
  if ((o1 & o2) != 0) { return; }
  for (var guard = 0; guard < 8 && (o1 | o2) != 0; guard++) {
    let out = select(o2, o1, o1 != 0);
    var tx = 0; var ty = 0;
    if ((out & 1) != 0) { tx = ax + ((bx - ax) * ay) / (ay - by); ty = 0; }
    else if ((out & 2) != 0) { tx = ax + ((bx - ax) * (ay - 168)) / (ay - by); ty = 167; }
    else if ((out & 8) != 0) { ty = ay + ((by - ay) * (319 - ax)) / (bx - ax); tx = 319; }
    else { ty = ay + ((by - ay) * (-ax)) / (bx - ax); tx = 0; }
    if (out == o1) { ax = tx; ay = ty; o1 = am_oc(ax, ay); } else { bx = tx; by = ty; o2 = am_oc(bx, by); }
    if ((o1 & o2) != 0) { return; }
  }
  if ((o1 | o2) != 0) { return; }
  let dx = bx - ax; let dy = by - ay;
  let aa = 2 * abs(dx); let bb = 2 * abs(dy);
  let sx = select(1, -1, dx < 0); let sy = select(1, -1, dy < 0);
  var x = ax; var y = ay;
  if (aa > bb) {
    var d = bb - aa / 2;
    for (var k = 0; k < 400; k++) {
      scr[y * 320 + x] = u32(c);
      if (x == bx) { return; }
      if (d >= 0) { y = y + sy; d = d - aa; }
      x = x + sx; d = d + bb;
    }
  } else {
    var d = aa - bb / 2;
    for (var k = 0; k < 400; k++) {
      scr[y * 320 + x] = u32(c);
      if (y == by) { return; }
      if (d >= 0) { x = x + sx; d = d - bb; }
      y = y + sy; d = d + aa;
    }
  }
}
fn draw_automap() {
  for (var i = 0; i < 320 * 168; i++) { scr[i] = 0u; }
  U[AM_LINES - 1] = 0;
  let wx = U[AM_X]; let wy = U[AM_Y]; let ww = U[AM_W]; let wh = U[AM_H];
  let blk = 128 << 16u;
  if (U[AM_GRID] != 0) {
    var s = wx; let r = (s - G.bmaporgx) % blk;
    if (r != 0) { s = s + blk - r; }
    for (var x = s; x < wx + ww; x = x + blk) { am_add(x, wy, x, wy + wh, 104); }
    s = wy; let r2 = (s - G.bmaporgy) % blk;
    if (r2 != 0) { s = s + blk - r2; }
    for (var y = s; y < wy + wh; y = y + blk) { am_add(wx, y, wx + ww, y, 104); }
  }
  let ch = U[AM_CHEAT];
  var pp = G.consoleplayer;
  if (G.playeringame[pp] == 0) { for (var i = 3; i >= 0; i--) { if (G.playeringame[i] != 0) { pp = i; } } }
  for (var i = 0; i < G.numlines; i++) {
    let l = lines[i];
    var c = -1;
    if (ch != 0 || (l.flags & 256) != 0) {
      if ((l.flags & 128) != 0 && ch == 0) { continue; }
      if (l.backsector == -1) { c = 176; }
      else if (l.special == 39) { c = 184; }
      else if ((l.flags & 32) != 0) { c = 176; }
      else if (sectors[l.backsector].floorheight != sectors[l.frontsector].floorheight) { c = 64; }
      else if (sectors[l.backsector].ceilingheight != sectors[l.frontsector].ceilingheight) { c = 231; }
      else if (ch != 0) { c = 96; }
    } else if (G.players[pp].powers[pw_allmap] != 0 && (l.flags & 128) == 0) { c = 99; }
    if (c >= 0) { am_add(vertexes[l.v1].x, vertexes[l.v1].y, vertexes[l.v2].x, vertexes[l.v2].y, c); }
  }
  // players, then things
  let cols = array<i32, 4>(112, 96, 64, 176);
  for (var i = 0; i < 4; i++) {
    var kind = -1; var c = 209; var who = i;
    if (G.netgame == 0) { if (i == 0) { who = pp; kind = select(0, 1, ch != 0); } }
    else if (G.playeringame[i] != 0 && !(G.deathmatch != 0 && G.singledemo == 0 && i != pp)) {
      kind = 0; c = select(cols[i], 246, G.players[i].powers[pw_invisibility] != 0);
    }
    let m = G.players[who].mo;
    if (kind >= 0 && m != -1) { am_shape(kind, mo[m].x, mo[m].y, mo[m].angle, c); }
  }
  if (ch == 2) {
    for (var s = 0; s < G.numsectors; s++) {
      var t = sectors[s].thinglist;
      for (var g = 0; g < 4096 && t != -1; g++) { am_shape(2, mo[t].x, mo[t].y, mo[t].angle, 112); t = mo[t].snext; }
    }
  }
  let n = U[AM_LINES - 1];
  for (var i = 0; i < n; i++) {
    let b = AM_LINES + i * 5;
    am_line(U[b], U[b + 1], U[b + 2], U[b + 3], U[b + 4]);
  }
  scr[84 * 320 + 160] = 96u;
  for (var i = 0; i < 10; i++) {
    let mx = U[AM_MARKS + i * 2];
    if (mx == -2147483647 - 1) { continue; }
    let fx = FixedMul(mx - wx, U[AM_SCALE]) >> 16u;
    let fy = 168 - (FixedMul(U[AM_MARKS + i * 2 + 1] - wy, U[AM_SCALE]) >> 16u);
    if (fx >= 0 && fx <= 315 && fy >= 0 && fy <= 162) { push(gfx(GFX_AMMNUM + i), fx, fy); }
  }
}

// ---------------------------------------------------------------- menus (§4)
fn draw_slider(x: i32, y: i32, n: i32, v: i32) {
  push(gfx(GFX_M_THERML), x, y);
  for (var k = 0; k < n; k++) { push(gfx(GFX_M_THERMM), x + 8 + 8 * k, y); }
  push(gfx(GFX_M_THERMR), x + 8 + 8 * n, y);
  push(gfx(GFX_M_THERMO), x + 8 + 8 * v, y);
}
fn draw_menu() {
  if (U[M_MSGTYPE] != 0) {
    // compose the text: for the quit question an empty line and the ending follow
    let t = U[M_MSGTXT];
    var n = 0;
    for (var i = 0; i < txt_len(t) && n < 390; i++) { U[M_MSGBUF + n] = txt_char(t, i); n = n + 1; }
    if (U[M_MSGACT] == 3) {
      U[M_MSGBUF + n] = 10; U[M_MSGBUF + n + 1] = 10; n = n + 2;
      for (var i = 0; i < txt_len(TXT_QUIT_ENDING) && n < 398; i++) { U[M_MSGBUF + n] = txt_char(TXT_QUIT_ENDING, i); n = n + 1; }
    }
    U[M_MSGLEN] = n;
    var nl = 1;
    for (var i = 0; i < U[M_MSGLEN]; i++) { if (U[M_MSGBUF + i] == 10) { nl = nl + 1; } }
    draw_text(1, M_MSGBUF, U[M_MSGLEN], 160, 100 - nl * font_h() / 2, font_h(), 2);
    return;
  }
  if (G.menuactive == 0) { return; }
  let m = U[M_CUR];
  let it = U[M_ON];
  var x = 48; var y = 63; var n = 0;
  var items = array<i32, 8>(-1, -1, -1, -1, -1, -1, -1, -1);
  let skull = gfx(GFX_M_SKULL1 + U[M_SKULL]);
  switch (m) {
    case 0: {
      x = 97; y = 64; push(gfx(GFX_M_DOOM), 94, 2);
      items = array<i32, 8>(GFX_M_NGAME, GFX_M_OPTION, GFX_M_LOADG, GFX_M_SAVEG, GFX_M_RDTHIS, GFX_M_QUITG, -1, -1);
      n = 6;
      if (G.gamemode == GM_COMMERCIAL) { y = 72; items[4] = GFX_M_QUITG; n = 5; }
    }
    case 1: {
      push(gfx(GFX_M_EPISOD), 54, 38);
      items = array<i32, 8>(GFX_M_EPI1, GFX_M_EPI2, GFX_M_EPI3, GFX_M_EPI4, -1, -1, -1, -1);
      n = select(3, 4, G.gameversion >= EXE_ULTIMATE);
    }
    case 2: {
      push(gfx(GFX_M_NEWG), 96, 14); push(gfx(GFX_M_SKILL), 54, 38);
      items = array<i32, 8>(GFX_M_JKILL, GFX_M_ROUGH, GFX_M_HURT, GFX_M_ULTRA, GFX_M_NMARE, -1, -1, -1); n = 5;
    }
    case 3: {
      x = 60; y = 37; push(gfx(GFX_M_OPTTTL), 108, 15);
      items = array<i32, 8>(GFX_M_ENDGAM, GFX_M_MESSG, GFX_M_DETAIL, GFX_M_SCRNSZ, -1, GFX_M_MSENS, -1, GFX_M_SVOL); n = 8;
      push(gfx(select(GFX_M_MSGOFF, GFX_M_MSGON, G.cfg_show_messages != 0)), 180, 53);
      push(gfx(select(GFX_M_GDHIGH, GFX_M_GDLOW, G.cfg_detail != 0)), 235, 69);
      draw_slider(60, 101, 9, G.cfg_screenblocks - 3);
      draw_slider(60, 133, 10, G.cfg_mouse_sens);
    }
    case 4: {
      x = 80; y = 64; push(gfx(GFX_M_SVOL), 60, 38);
      items = array<i32, 8>(GFX_M_SFXVOL, -1, GFX_M_MUSVOL, -1, -1, -1, -1, -1); n = 4;
      draw_slider(80, 80, 16, G.cfg_sfx_vol);
      draw_slider(80, 112, 16, G.cfg_mus_vol);
    }
    case 5, 6: {
      x = 80; y = 54; push(gfx(select(GFX_M_LOADG, GFX_M_SAVEG, m == 6)), 72, 28);
      for (var i = 0; i < 6; i++) {
        let yy = 54 + 16 * i;
        push(gfx(GFX_M_LSLEFT), 72, yy + 7);
        for (var k = 0; k < 24; k++) { push(gfx(GFX_M_LSCNTR), 80 + 8 * k, yy + 7); }
        push(gfx(GFX_M_LSRGHT), 272, yy + 7);
        draw_text(0, TXT_EMPTY_SLOT, txt_len(TXT_EMPTY_SLOT), 80, yy, 12, 1);
      }
      n = 6;
    }
    default: {
      // help pages (§4.6)
      var page = gfx(GFX_HELP); var sx = 298; var sy = 160;
      if (G.gamemode != GM_COMMERCIAL) {
        sy = 170;
        if (G.gameversion < EXE_ULTIMATE && m == 7) { page = gfx(GFX_HELP2); sx = 248; sy = 180; } else { page = gfx(GFX_HELP1); }
      } else if (G.gameversion >= EXE_FINAL) { sy = 170; }
      push(page, 0, 0);
      push(skull, sx, sy);
      return;
    }
  }
  for (var i = 0; i < n; i++) { if (items[i] >= 0) { push(gfx(items[i]), x, y + 16 * i); } }
  push(skull, x - 32, y - 5 + it * 16);
}

// ---------------------------------------------------------------- intermission (§5)
fn wi_num(n0: i32, x0: i32, y: i32, dig0: i32) -> i32 {
  let fw = pw(gfx(GFX_WINUM));
  var n = n0; var digits = dig0;
  if (digits < 0) {
    if (n == 0) { digits = 1; } else { digits = 0; var t = n; while (t != 0) { t = t / 10; digits = digits + 1; } }
  }
  let neg = n < 0; if (neg) { n = -n; }
  if (n == 1994) { return 0; }
  var x = x0;
  for (var d = 0; d < digits; d++) { x = x - fw; push(gfx(GFX_WINUM + n % 10), x, y); n = n / 10; }
  if (neg) { x = x - 8; push(gfx(GFX_WIMINUS), x, y); }
  return x;
}
fn wi_pct(x: i32, y: i32, p: i32) { if (p < 0) { return; } push(gfx(GFX_WIPCNT), x, y); wi_num(p, x, y, -1); }
fn wi_time(x0: i32, y: i32, t: i32) {
  if (t < 0) { return; }
  if (t <= 3599) {
    var x = x0; var dv = 1;
    loop {
      let n = (t / dv) % 60;
      x = wi_num(n, x, y, 2) - pw(gfx(GFX_WICOLON));
      dv = dv * 60;
      if (dv == 60 || t / dv != 0) { push(gfx(GFX_WICOLON), x, y); }
      if (t / dv == 0) { break; }
    }
  } else { push(gfx(GFX_WISUCKS), x0 - pw(gfx(GFX_WISUCKS)), y); }
}
fn digit(n: i32) -> u32 { return u32(48 + n); }
// the graphic of a map's name (0-based map number)
fn wi_lname(m: i32) -> i32 {
  if (G.gamemode == GM_COMMERCIAL) {
    return W_CheckNumForName(nm4(67u, 87u, 73u, 76u), nm4(86u, digit(m / 10), digit(m % 10), 0u));
  }
  return W_CheckNumForName(nm4(87u, 73u, 76u, 86u), nm4(digit(G.wm_epsd), digit(m), 0u, 0u));
}
fn wi_center(l: i32, y: i32) { if (l >= 0) { push(l, (320 - pw(l)) / 2, y); } }
fn wi_fits(l: i32, x: i32, y: i32) -> bool {
  if (l < 0) { return false; }
  let left = x - plo(l); let top = y - pto(l);
  return left >= 0 && top >= 0 && left + pw(l) < 320 && top + ph(l) < 200;
}
fn draw_intermission() {
  let ep = G.wm_epsd;
  let com = G.gamemode == GM_COMMERCIAL;
  if (!com && ep <= 2) { push(gfx(GFX_WIMAP0 + ep), 0, 0); } else { push(gfx(GFX_INTERPIC), 0, 0); }
  // animations
  if (!com && ep <= 2) {
    let ns = array<i32, 3>(10, 9, 6); let n = ns[ep];
    for (var i = 0; i < n; i++) {
      let c = U[WI_ANIM + i * 2];
      if (c < 0) { continue; }
      var x = 0; var y = 0;
      if (ep == 0) {
        let px = array<i32, 10>(224, 184, 112, 72, 88, 64, 192, 136, 80, 64);
        let py = array<i32, 10>(104, 160, 136, 112, 96, 48, 40, 16, 16, 24);
        x = px[i]; y = py[i];
      } else if (ep == 1) { x = select(128, 192, i == 7); y = select(136, 144, i == 7); }
      else {
        let px = array<i32, 6>(104, 40, 160, 104, 120, 40);
        let py = array<i32, 6>(168, 136, 96, 80, 32, 0);
        x = px[i]; y = py[i];
      }
      var a = i; if (ep == 1 && i == 8) { a = 4; }
      push(W_CheckNumForName(nm4(87u, 73u, 65u, digit(ep)), nm4(digit(a / 10), digit(a % 10), digit(c / 10), digit(c % 10))), x, y);
    }
  }
  let st = U[WI_STATE];
  if (st == 0) {
    // finished
    if (!com || G.wm_last < 32) {
      let ln = wi_lname(G.wm_last);
      wi_center(ln, 2);
      if (ln >= 0) { wi_center(gfx(GFX_WIF), 2 + 5 * ph(ln) / 4); }
    } else { wi_center(gfx(GFX_WIF), 2); }
    let me = G.wm_pnum;
    if (G.deathmatch != 0) {
      let tot = gfx(GFX_WIMSTT);
      push(tot, 269 - pw(tot) / 2, 45);
      push(gfx(GFX_WIKILRS), 10, 100);
      push(gfx(GFX_WIVCTMS), 5, 50);
      for (var i = 0; i < 4; i++) {
        if (G.playeringame[i] == 0) { continue; }
        let pb = gfx(GFX_STPB + i);
        let cx = 82 + 40 * i; let ry = 68 + 33 * i;
        push(pb, cx - pw(pb) / 2, 35); push(pb, 42 - pw(pb) / 2, ry);
        if (i == me) { push(gfx(GFX_STFDEAD0), cx - pw(pb) / 2, 35); push(gfx(GFX_FACES + 1), 42 - pw(pb) / 2, ry); }
      }
      let w = pw(gfx(GFX_WINUM));
      for (var i = 0; i < 4; i++) {
        if (G.playeringame[i] == 0) { continue; }
        let ry = 78 + 33 * i;
        for (var j = 0; j < 4; j++) { if (G.playeringame[j] != 0) { wi_num(U[WI_DM + i * 5 + j], 82 + 40 * j + w, ry, 2); } }
        wi_num(U[WI_DM + i * 5 + 4], 269 + w, ry, 2);
      }
    } else if (G.netgame != 0) {
      let star = gfx(GFX_FACES + 1);
      let df = U[WI_DOFRAGS];
      let L = 32 + pw(star) / 2 + select(32, 0, df != 0);
      let kl = gfx(GFX_WIOSTK);
      var il = gfx(GFX_WIOBJ); if (il < 0) { il = gfx(GFX_WIOSTI); }
      push(kl, L + 64 - pw(kl), 50); push(il, L + 128 - pw(il), 50);
      push(gfx(GFX_WIOSTS), L + 192 - pw(gfx(GFX_WIOSTS)), 50);
      if (df != 0) { push(gfx(GFX_WIFRGS), L + 256 - pw(gfx(GFX_WIFRGS)), 50); }
      var y = 50 + ph(kl);
      let pc = pw(gfx(GFX_WIPCNT));
      for (var i = 0; i < 4; i++) {
        if (G.playeringame[i] == 0) { continue; }
        let pb = gfx(GFX_STPB + i);
        push(pb, L - pw(pb), y);
        if (i == me) { push(star, L - pw(pb), y); }
        for (var w = 0; w < 3; w++) { wi_pct(L + 64 * (w + 1) - pc, y + 10, U[WI_COOP + i * 4 + w]); }
        if (df != 0) { wi_num(U[WI_COOP + i * 4 + 3], L + 256, y + 10, -1); }
        y = y + 33;
      }
    } else {
      let lh = 3 * ph(gfx(GFX_WINUM)) / 2;
      push(gfx(GFX_WIOSTK), 50, 50); wi_pct(270, 50, U[WI_CK]);
      push(gfx(GFX_WIOSTI), 50, 50 + lh); wi_pct(270, 50 + lh, U[WI_CI]);
      push(gfx(GFX_WISCRT2), 50, 50 + 2 * lh); wi_pct(270, 50 + 2 * lh, U[WI_CS]);
      push(gfx(GFX_WITIME), 16, 168); wi_time(144, 168, U[WI_CT]);
      if (ep < 3) { push(gfx(GFX_WIPAR), 176, 168); wi_time(304, 168, U[WI_CP]); }
    }
    return;
  }
  // map and end phases (§5.7)
  if (!com) {
    if (ep > 2) { }
    else {
      let lx = array<i32, 27>(185, 148, 69, 209, 116, 166, 71, 135, 71, 254, 97, 188, 128, 214, 133, 208, 148, 235,
                              156, 48, 174, 265, 130, 279, 198, 140, 281);
      let ly = array<i32, 27>(164, 143, 122, 102, 89, 55, 56, 29, 24, 25, 50, 64, 78, 92, 130, 136, 140, 158,
                              168, 154, 95, 75, 48, 23, 48, 25, 136);
      var last = G.wm_last; if (last == 8) { last = G.wm_next - 1; }
      let sp = gfx(GFX_WISPLAT);
      for (var i = 0; i <= last + 1 && i < 10; i++) {
        var node = i;
        if (i == last + 1) { if (G.wm_didsecret == 0) { continue; } node = 8; }
        if (wi_fits(sp, lx[ep * 9 + node], ly[ep * 9 + node])) { push(sp, lx[ep * 9 + node], ly[ep * 9 + node]); }
      }
      if (U[WI_PTRSEEN] != 0 && G.wm_next < 9) {
        let nx = lx[ep * 9 + G.wm_next]; let ny = ly[ep * 9 + G.wm_next];
        if (wi_fits(gfx(GFX_WIURH0), nx, ny)) { push(gfx(GFX_WIURH0), nx, ny); }
        else if (wi_fits(gfx(GFX_WIURH1), nx, ny)) { push(gfx(GFX_WIURH1), nx, ny); }
      }
    }
  }
  if (com && G.wm_next == 30) { return; }
  wi_center(gfx(GFX_WIENTER), 2);
  let nl = wi_lname(G.wm_next);
  if (nl >= 0) { wi_center(nl, 2 + 5 * ph(nl) / 4); }
}

// ---------------------------------------------------------------- finale (§6)
fn cast_sprite_push() {
  let s = U[F_CASTSTATE];
  let nm = upc4(bitcast<u32>(D[T_SPRNAMES + st_sprite(s)]));
  let fr = u32(65 + (st_frame(s) & 0x7fff));
  var lump = -1; var flip = 0;
  for (var i = G.numlumps - 1; i >= 0 && lump < 0; i--) {
    if (upc4(dir[i].name0) != nm) { continue; }
    let b = upc4(dir[i].name1);
    let c4 = b & 255u; let c5 = (b >> 8u) & 255u; let c6 = (b >> 16u) & 255u; let c7 = b >> 24u;
    if (c4 == fr && (c5 == 48u || c5 == 49u)) { lump = i; }
    else if (c6 == fr && (c7 == 48u || c7 == 49u)) { lump = i; flip = 2; }
  }
  if (lump >= 0) {
    if (flip != 0) { pushc(lump, 160 - plo(lump), 170 - pto(lump), 1 | 2, 0, -1); } else { push(lump, 160, 170); }
  }
}
fn draw_finale() {
  let stage = U[F_STAGE];
  let fc = U[F_COUNT];
  if (stage == 0) {
    fill_flat(W_CheckNumForName(bitcast<u32>(U[F_FLAT0]), bitcast<u32>(U[F_FLAT1])), 200, false);
    var n = (fc - 10) / 3; if (n < 0) { n = 0; }
    draw_text(0, U[F_TEXT], min(n, txt_len(U[F_TEXT])), 10, 10, 11, 1);
    return;
  }
  if (stage == 2) {
    var bg = gfx(GFX_BOSSBACK);
    if (D[DRW_BGFLAT + 20] != 0) { let l = W_CheckNumForName(bitcast<u32>(D[DRW_BGFLAT + 20]), bitcast<u32>(D[DRW_BGFLAT + 21])); if (l >= 0) { bg = l; } }
    push(bg, 0, 0);
    let t = TXT_CAST_ZOMBIEMAN + U[F_CASTNUM];
    draw_text(0, t, txt_len(t), 160 - text_width(0, t, txt_len(t)) / 2, 180, 12, 1);
    cast_sprite_push();
    return;
  }
  switch (G.gameepisode) {
    case 1: { push(gfx(select(GFX_HELP2, GFX_CREDIT, G.gameversion >= EXE_ULTIMATE)), 0, 0); }
    case 2: { push(gfx(GFX_VICTORY2), 0, 0); }
    case 4: { push(gfx(GFX_ENDPIC), 0, 0); }
    case 3: {
      let sc = clamp(320 - (fc - 230) / 2, 0, 320);
      pushc(gfx(GFX_PFUB2), 0, 0, 1, sc, 320);
      pushc(gfx(GFX_PFUB1), 320 - sc, 0, 1, 0, sc);
      if (fc >= 1130) {
        var e = 0; if (fc >= 1180) { e = min((fc - 1180) / 5, 6); }
        push(gfx(GFX_END + e), 108, 68);
      }
    }
    default: {}
  }
}

// ---------------------------------------------------------------- frame (§0.4)
fn draw_border() {
  let vx = view_x(); let vy = view_y(); let vw = view_w(); let vh = view_h();
  fill_flat(gfx(select(GFX_FLOOR7_2, GFX_GRNROCK, G.gamemode == GM_COMMERCIAL)), 168, true);
  for (var x = 0; x < vw; x = x + 8) { push(gfx(GFX_BRDR_T), vx + x, vy - 8); push(gfx(GFX_BRDR_B), vx + x, vy + vh); }
  for (var y = 0; y < vh; y = y + 8) { push(gfx(GFX_BRDR_L), vx - 8, vy + y); push(gfx(GFX_BRDR_R), vx + vw, vy + y); }
  push(gfx(GFX_BRDR_TL), vx - 8, vy - 8); push(gfx(GFX_BRDR_TR), vx + vw, vy - 8);
  push(gfx(GFX_BRDR_BL), vx - 8, vy + vh); push(gfx(GFX_BRDR_BR), vx + vw, vy + vh);
}
fn map_title() -> i32 {
  let m = G.gamemap;
  if (G.gamemode == GM_COMMERCIAL) {
    if (m > 32) { return -1; }
    if (G.gamemission == 2) { return TXT_TITLE_PLUTONIA_MAP01 + m - 1; }
    if (G.gamemission == 3) { return TXT_TITLE_TNT_MAP01 + m - 1; }
    return TXT_TITLE_MAP01 + m - 1;
  }
  if (G.gameepisode == 5) { return TXT_TITLE_EPISODE_5; }
  return TXT_TITLE_E1M1 + (G.gameepisode - 1) * 9 + m - 1;
}
fn draw_screen() {
  let gs = G.gamestate;
  if (gs == GS_LEVEL && G.gametic > 0) {
    let am = G.automapactive != 0;
    if (am) { draw_automap(); }
    if (G.cfg_screenblocks < 11 || am) { draw_statusbar(); }
    if (!am) {
      if (view_w() < 320) { draw_border(); }
      R_RenderPlayerView(G.displayplayer);
    }
    if (U[U_MSG_ON] != 0) { draw_text(1, U_MSG, U[U_MSG_LEN], 0, 0, 0, 0); }
    if (am) {
      let t = map_title();
      if (t >= 0) { draw_text(0, t, min(txt_len(t), 80), 0, 167 - font_h(), 0, 0); }
    }
  } else if (gs == GS_INTERMISSION) { draw_intermission(); }
  else if (gs == GS_FINALE) { draw_finale(); }
  else if (gs == GS_DEMOSCREEN) { if (G.pagelump >= 0) { pushc(G.pagelump, 0, 0, 0, 0, -1); } }
  if (G.paused != 0) {
    var y = view_y() + 4; if (G.automapactive != 0) { y = 4; }
    push(gfx(GFX_M_PAUSE), view_x() + (view_w() - 68) / 2, y);
  }
}

// palette of §1.5
fn frame_palette() -> i32 {
  if (G.gamestate != GS_LEVEL) { return 0; }
  let pl = G.players[G.consoleplayer];
  var cnt = pl.damagecount;
  if (pl.powers[pw_strength] != 0) { cnt = max(cnt, 12 - (pl.powers[pw_strength] >> 6u)); }
  if (cnt > 0) { return min((cnt + 7) >> 3u, 7) + 1; }
  if (pl.bonuscount > 0) { return min((pl.bonuscount + 7) >> 3u, 3) + 9; }
  if (pl.powers[pw_ironfeet] > 128 || (pl.powers[pw_ironfeet] & 8) != 0) { return 13; }
  return 0;
}
fn UI_FinishFrame(pal: i32) {
  let pp = gfx(GFX_PLAYPAL);
  if (pp < 0) { return; }
  let base = lump_pos(pp) + u32(pal * 768);
  let g = T_GAMMA + clamp(G.cfg_gamma, 0, 4) * 256;
  for (var i = 0; i < 64000; i++) {
    let o = base + scr[i] * 3u;
    let r = u32(D[g + i32(wad_byte(o))]); let gg = u32(D[g + i32(wad_byte(o + 1u))]); let b = u32(D[g + i32(wad_byte(o + 2u))]);
    scr[320000 + i] = r | (gg << 8u) | (b << 16u) | 0xff000000u;
  }
}

@compute @workgroup_size(1) fn rinit_main() {
  // rinit runs before init_main: take the number of lumps from the command arguments (index 29 = A_NUMLUMPS)
  if (G.numlumps == 0) { G.numlumps = io.args[29]; }
  for (var i = 0; i < NUMGFX; i++) { U[U_GFX + i] = W_CheckNumForName(GFXN[i * 2], GFXN[i * 2 + 1]); }
  U[U_WIPE] = 0; U[RV_BLOCKS] = -1; U[RV_DETAIL] = -1;
  R_Init();
}

@compute @workgroup_size(1) fn render_main() {
  nreq = 0;
  if (G.cfg_screenblocks != U[RV_BLOCKS] || G.cfg_detail != U[RV_DETAIL]) {
    R_SetViewSize(G.cfg_screenblocks, G.cfg_detail);
    U[RV_BLOCKS] = G.cfg_screenblocks; U[RV_DETAIL] = G.cfg_detail;
  }
  var start_wipe = false;
  if (U[U_WIPE] == 0 && G.gamestate != G.wipegamestate && G.nodrawers == 0) {
    start_wipe = true;
    for (var i = 0; i < 64000; i++) { scr[128000 + i] = scr[i]; }
  }
  for (var phase = 0; phase < 2; phase++) {
    if (phase == 0) {
      if (U[U_WIPE] != 0) { continue; }
      draw_screen();
    } else {
      G.wipegamestate = G.gamestate;
      if (start_wipe) {
        for (var i = 0; i < 64000; i++) { scr[192000 + i] = scr[i]; }
        // 320 display draws (§7)
        var v = -(M_Random_raw() % 16);
        U[U_WIPE + 1] = v;
        for (var i = 1; i < 320; i++) {
          v = v + M_Random_raw() % 3 - 1;
          if (v > 0) { v = 0; } else if (v == -16) { v = -15; }
          U[U_WIPE + 1 + i] = v;
        }
        U[U_WIPE] = 1; G.wipe_active = 1;
      }
      if (U[U_WIPE] != 0) {
        var done = true;
        for (var s = 0; s < 160; s++) {
          var y = U[U_WIPE + 1 + s];
          if (y < 0) { y = y + 1; done = false; }
          else if (y < 200) { var dy = 8; if (y < 16) { dy = y + 1; } y = min(y + dy, 200); done = false; }
          U[U_WIPE + 1 + s] = y;
          let v = max(y, 0);
          for (var r = 0; r < 200; r++) {
            for (var c = 0; c < 2; c++) {
              let x = s * 2 + c;
              if (r < v) { scr[r * 320 + x] = scr[192000 + r * 320 + x]; } else { scr[r * 320 + x] = scr[128000 + (r - v) * 320 + x]; }
            }
          }
        }
        if (done) { U[U_WIPE] = 0; G.wipe_active = 0; }
      }
      draw_menu();
    }
    flush();
  }
  UI_FinishFrame(frame_palette());
}
