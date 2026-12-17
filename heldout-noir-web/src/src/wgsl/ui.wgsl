// ---- chapter 10: what is drawn besides the view, as a list of drawing commands ----
// 1 graphic (a, b: name or place; d: 1 mirrored, 2 may be missing, 4 place known; e: 1 centered, 2 ends at x, 3 half its width left of x; c: graphic whose height counts for y)
// 2 part of the empty bar, 3 border pattern, 4 rectangle of color d, 5 flat everywhere, 6 line, 7 the two pictures of episode 3 side by side
fn cmd(op: i32, a: i32, b: i32, x: i32, y: i32, c: i32, d: i32, e: i32) { let n = R.ncmd; if (n < MAXCMD) { R.cmds[n] = Cmd(op, a, x, y, b, c, d, e); R.ncmd = n + 1; } }
fn pic(n: vec2<u32>, x: i32, y: i32) { cmd(1, i32(n.x), i32(n.y), x, y, 0, 0, 0); }
fn pica(n: vec2<u32>, x: i32, y: i32, al: i32) { cmd(1, i32(n.x), i32(n.y), x, y, 0, 0, al); }
fn dg(n: vec2<u32>, p: i32, d: i32) -> vec2<u32> { let v = u32(48 + d) << (u32(p & 3) * 8u); if (p < 4) { return vec2<u32>(n.x | v, n.y); } return vec2<u32>(n.x, n.y | v); } // one more digit at place p
fn plump(n: vec2<u32>) -> i32 { let l = findlump(n); if (l < 0) { return 0; } return lpos(l); }
// a text; ends before column 320
fn text(t: i32, o: i32, n: i32, x0: i32, y0: i32, lh: i32) {
  var x = x0; var y = y0; if (t < 0) { return; }
  for (var i = 0; i < n; i++) {
    var c = G.heap[o + i]; if (c == 10 && lh > 0) { x = x0; y += lh; continue; } if (c >= 97 && c <= 122) { c -= 32; }
    if (c < 33 || c > 95) { x += 4; if (x >= 320 && lh == 0) { return; } continue; }
    let w = G.fontw[c - 33]; if (x + w > 320) { return; } cmd(1, lpos(G.fontl[c - 33]), 0, x, y, 0, 4, 0); x += w;
  }
}
fn tid(t: i32, x: i32, y: i32, lh: i32, most: i32) { if (t >= 0) { text(t, G.txo[t], min(G.txl[t], most), x, y, lh); } }
fn width(o: i32, n: i32) -> i32 { var w = 0; for (var i = 0; i < n; i++) { var c = G.heap[o + i]; if (c >= 97 && c <= 122) { c -= 32; } if (c < 33 || c > 95) { w += 4; } else { w += G.fontw[c - 33]; } } return w; }
fn fonth() -> i32 { return ws(lpos(G.fontl[0]) + 2); }
// a number that ends left of x; least: digits at least
fn number(kind: i32, v0: i32, x: i32, y: i32, most: i32, least: i32, w: i32) {
  if (v0 == 1994) { return; } var v = abs(v0); var k = 0; var xx = x;
  loop {
    if (k >= most || (v == 0 && k >= least)) { break; } xx -= w; let d = v % 10; v /= 10; k += 1;
    var n = dg("STTNUM", 6, d); if (kind == 1) { n = dg("STYSNUM", 7, d); } else if (kind == 2) { n = dg("WINUM", 5, d); } pic(n, xx, y);
  }
  if (v0 < 0) { if (kind == 2) { cmd(1, i32("WIMINUS".x), i32("WIMINUS".y), xx - 8, y, 0, 2, 0); } else { cmd(1, i32("STTMINUS".x), i32("STTMINUS".y), xx - 8, y, 0, 2, 0); } }
}
// ---- status bar (§1) ----
fn stnum(kind: i32, v: i32, x: i32, y: i32, n: i32, w: i32, h: i32) {
  cmd(2, 0, w * n, x - w * n, y, h, 0, 0); number(kind, max(v, select(-99, -9, n == 2)), x, y, n, 1, w);
}
fn field(n: vec2<u32>, x: i32, y: i32) { let p = plump(n); if (p > 0) { cmd(2, 0, ws(p), x - ws(p + 4), y - ws(p + 6), ws(p + 2), 0, 0); } }
fn facename(f: i32) -> vec2<u32> {
  if (f == 40) { return "STFGOD0"; } if (f == 41) { return "STFDEAD0"; } let p = f >> 3u; let k = f & 7;
  if (k < 3) { return dg(dg("STFST", 5, p), 6, k); } if (k == 3) { return dg(dg("STFTR", 5, p), 6, 0); } if (k == 4) { return dg(dg("STFTL", 5, p), 6, 0); }
  if (k == 5) { return dg("STFOUCH", 7, p); } if (k == 6) { return dg("STFEVL", 6, p); } return dg("STFKILL", 7, p);
}
fn statusbar(all: bool) {
  let p = G.consolep; let big = plump("STTNUM0"); let sml = plump("STYSNUM0"); let bw = ws(big); let bh = ws(big + 2); let sw = ws(sml); let sh = ws(sml + 2); let dm = G.deathmatch != 0;
  if (all) { cmd(2, 0, 320, 0, 168, 32, 0, 0); }
  let am = array<i32, 9>(5, 0, 1, 0, 3, 2, 2, 5, 1)[G.pl[p].ready]; var v = 1994; if (am < 5) { v = G.pl[p].ammo[am]; }
  stnum(0, v, 44, 171, 3, bw, bh);
  for (var i = 0; i < 4; i++) { let y = 173 + 6 * select(i, 5 - i, i > 1); stnum(1, G.pl[p].ammo[i], 288, y, 3, sw, sh); stnum(1, G.pl[p].maxammo[i], 314, y, 3, sw, sh); }
  if (all) { pic("STTPRCNT", 90, 171); } stnum(0, G.pl[p].health, 90, 171, 3, bw, bh);
  if (all) { pic("STTPRCNT", 221, 171); } stnum(0, G.pl[p].armorpts, 221, 171, 3, bw, bh);
  if (!dm) {
    if (all) { pic("STARMS", 104, 168); }
    for (var i = 0; i < 6; i++) {
      let have = G.pl[p].owned[i + 1]; let old = G.st_oldnum[i]; let x = 111 + 12 * (i % 3); let y = 172 + 10 * (i / 3); if (old == have && !all) { continue; }
      let g = dg("STGNUM", 6, i + 2); let o = dg("STYSNUM", 7, i + 2); if (old >= 0) { field(select(g, o, old != 0), x, y); } pic(select(g, o, have != 0), x, y); G.st_oldnum[i] = have;
    }
  }
  if (G.st_face != G.st_oldface || all) { if (G.st_oldface >= 0) { field(facename(G.st_oldface), 143, 168); } pic(facename(G.st_face), 143, 168); G.st_oldface = G.st_face; }
  for (var i = 0; i < 3; i++) {
    let k = G.st_keys[i]; let o = G.st_oldkey[i]; if (k < 0 || (k == o && !all)) { continue; }
    if (o >= 0) { field(dg("STKEYS", 6, o), 239, 171 + 10 * i); } pic(dg("STKEYS", 6, k), 239, 171 + 10 * i); G.st_oldkey[i] = k;
  }
  if (dm) { stnum(0, G.st_frags, 138, 171, 2, bw, bh); }
}
fn palette() { // §1.5
  let p = G.consolep; var red = G.pl[p].damagecount; var n = 0; let suit = G.pl[p].powers[PW_SUIT];
  if (G.pl[p].powers[PW_STR] != 0) { red = max(red, 12 - (G.pl[p].powers[PW_STR] >> 6u)); }
  if (red != 0) { n = min((red + 7) >> 3u, 7) + 1; } else if (G.pl[p].bonuscount != 0) { n = min((G.pl[p].bonuscount + 7) >> 3u, 3) + 9; } else if (suit > 128 || (suit & 8) != 0) { n = 13; }
  if (n != G.st_pal) { G.st_pal = n; G.showpal = n; }
}
// ---- automap (§3.5 to §3.7) ----
fn amx(x: i32) -> i32 { return fmul(x - G.am_x, G.am_scale) >> 16u; }
fn amy(y: i32) -> i32 { return 168 - (fmul(y - G.am_y, G.am_scale) >> 16u); }
fn outc(x: i32, y: i32) -> i32 { return select(select(0, 4, y >= 168), 8, y < 0) | select(select(0, 2, x >= 320), 1, x < 0); }
fn amline(x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
  let t = G.am_y + G.am_h; let r = G.am_x + G.am_w;
  if ((y1 > t && y2 > t) || (y1 < G.am_y && y2 < G.am_y) || (x1 < G.am_x && x2 < G.am_x) || (x1 > r && x2 > r)) { return; }
  var ax = amx(x1); var ay = amy(y1); var bx = amx(x2); var by = amy(y2); var ca = outc(ax, ay); var cb_ = outc(bx, by);
  if ((ca & cb_) != 0) { return; }
  for (var g = 0; g < 8 && (ca | cb_) != 0; g++) {
    let c = select(cb_, ca, ca != 0); var x = 0; var y = 0; let dx = bx - ax;
    if ((c & 8) != 0) { x = ax + dx * ay / (ay - by); y = 0; } else if ((c & 4) != 0) { x = ax + dx * (ay - 168) / (ay - by); y = 167; }
    else if ((c & 2) != 0) { y = ay + (by - ay) * (319 - ax) / dx; x = 319; } else { y = ay + (by - ay) * (0 - ax) / dx; x = 0; }
    if (ca != 0) { ax = x; ay = y; ca = outc(x, y); } else { bx = x; by = y; cb_ = outc(x, y); }
    if ((ca & cb_) != 0) { return; }
  }
  cmd(6, 0, bx, ax, ay, by, color, 0);
}
const ARROW = array<i32, 28>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 299593, 1198372, 0, 599186, -299593, -1048576, 0, -1348168, 299593, -1048576, 0, -1348168, -299593, -748983, 0, -1048576, 299593, -748983, 0, -1048576, -299593);
const CHEATARROW = array<i32, 64>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 199728, 1198372, 0, 599186, -199728, -1048576, 0, -1348168, 199728, -1048576, 0, -1348168, -199728, -748983, 0, -1048576, 199728, -748983, 0, -1048576, -199728, -599186, 0, -599186, -199728,
  -599186, -199728, -399458, -199728, -399458, -199728, -399458, 299593, -199728, 0, -199728, -199728, -199728, -199728, 0, -199728, 0, -199728, 0, 299593, 199728, 299593, 199728, -171196, 199728, -171196, 237177, -208645, 237177, -208645, 319565, -171196);
const THINGSHAPE = array<i32, 12>(-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, -524288, 734000, -524288, -734000);
fn shape(kind: i32, m: i32, color: i32) {
  let n = array<i32, 3>(7, 16, 3)[kind]; let a = G.mo[m].angle; let c = fcos(a); let s = fsin(a);
  for (var i = 0; i < n; i++) {
    var q = array<i32, 4>(0, 0, 0, 0); for (var k = 0; k < 4; k++) { let j = i * 4 + k; if (kind == 0) { q[k] = ARROW[j]; } else if (kind == 1) { q[k] = CHEATARROW[j]; } else { q[k] = THINGSHAPE[j]; } }
    if (a != 0) { q = array<i32, 4>(fmul(q[0], c) - fmul(q[1], s), fmul(q[0], s) + fmul(q[1], c), fmul(q[2], c) - fmul(q[3], s), fmul(q[2], s) + fmul(q[3], c)); }
    amline(q[0] + G.mo[m].x, q[1] + G.mo[m].y, q[2] + G.mo[m].x, q[3] + G.mo[m].y, color);
  }
}
fn automap() {
  cmd(4, 0, 320, 0, 0, 168, 0, 0); let ch = G.am_cheat; let r = G.am_x + G.am_w; let t = G.am_y + G.am_h;
  if (G.am_grid != 0) {
    for (var k = 0; k < 2; k++) {
      var a = select(G.am_y, G.am_x, k == 0); let o = select(G.bmapy, G.bmapx, k == 0); let e = select(t, r, k == 0); let m = (a - o) % (128 * FU); if (m != 0) { a += 128 * FU - m; }
      while (a < e) { if (k == 0) { amline(a, G.am_y, a, t, 104); } else { amline(G.am_x, a, r, a, 104); } a += 128 * FU; }
    }
  }
  let map = G.pl[am_player()].powers[PW_MAP] != 0;
  for (var i = 0; i < G.numlines; i++) {
    let fl = G.ln[i].flags; let f = G.ln[i].front; let b = G.ln[i].back; var c = 0;
    if (ch == 0 && (fl & 128) != 0) { continue; }
    if (ch == 0 && (fl & 256) == 0) { if (!map) { continue; } c = 99; }
    else if (b < 0) { c = 176; } else if (G.ln[i].special == 39) { c = 184; } else if ((fl & 32) != 0) { c = 176; }
    else if (G.sec[f].floorh != G.sec[b].floorh) { c = 64; } else if (G.sec[f].ceilh != G.sec[b].ceilh) { c = 231; } else if (ch != 0) { c = 96; } else { continue; }
    amline(G.ln[i].x1, G.ln[i].y1, G.ln[i].x2, G.ln[i].y2, c);
  }
  if (G.netgame == 0) { shape(i32(ch != 0), G.pl[am_player()].mo, 209); }
  else { for (var p = 0; p < 4; p++) {
    if (G.pl[p].ingame == 0 || (G.deathmatch != 0 && p != G.consolep && G.singledemo == 0)) { continue; }
    shape(0, G.pl[p].mo, select(array<i32, 4>(112, 96, 64, 176)[p], 246, G.pl[p].powers[PW_INVIS] != 0));
  } }
  if (ch == 2) { for (var s = 0; s < G.numsectors; s++) { var m = G.sec[s].things; while (m != 0) { shape(2, m, 112); m = G.mo[m].snext; } } }
  cmd(4, 0, 1, 160, 84, 1, 96, 0);
  for (var i = 0; i < 10; i++) { if (G.am_markx[i] != -1) { let x = amx(G.am_markx[i]); let y = amy(G.am_marky[i]); if (x >= 0 && x <= 315 && y >= 0 && y <= 162) { pic(dg("AMMNUM", 6, i), x, y); } } }
}
fn am_player() -> i32 { var p = G.consolep; if (G.pl[p].ingame == 0) { p = 0; while (p < 3 && G.pl[p].ingame == 0) { p += 1; } } return p; }
// ---- menus (§4) ----
fn slider(x: i32, y: i32, n: i32, v: i32) {
  pic("M_THERML", x, y); for (var i = 0; i < n; i++) { pic("M_THERMM", x + 8 + 8 * i, y); } pic("M_THERMR", x + 8 + 8 * n, y); pic("M_THERMO", x + 8 + 8 * v, y);
}
fn menu() {
  G.inhelp = 0; let m = G.menu; let h = fonth(); if (m == 0) { return; }
  if (G.menumsg != 0) {
    let t = G.menumsg - 1; let o = G.txo[t]; let n = G.txl[t]; var lines = 1; for (var i = 0; i < n; i++) { if (G.heap[o + i] == 10) { lines += 1; } }
    var y = 100 - (lines * h) / 2; var s = 0;
    for (var i = 0; i <= n; i++) { if (i == n || G.heap[o + i] == 10) { text(0, o + s, i - s, 160 - width(o + s, i - s) / 2, y, 0); y += h; s = i + 1; } }
    return;
  }
  if (m < 0) { return; }
  let d2 = G.commercial != 0; var x = 60; var y = 37; var n = 0;
  switch (m) {
    case 1: { x = 97; y = select(64, 72, d2); pic("M_DOOM", 94, 2); n = select(6, 5, d2); }
    case 2: { x = 48; y = 63; pic("M_EPISOD", 54, 38); n = G.episodes; if (G.shareware != 0) { n = 3; } }
    case 3: { x = 48; y = 63; pic("M_NEWG", 96, 14); pic("M_SKILL", 54, 38); n = 5; }
    case 4: {
      pic("M_OPTTTL", 108, 15); pic(select("M_MSGOFF", "M_MSGON", G.showmsg != 0), 180, 53); pic(select("M_GDHIGH", "M_GDLOW", G.setdetail != 0), 235, 69);
      slider(60, 101, 9, G.setvsize - 3); slider(60, 133, 10, G.mousesens); n = 8;
    }
    case 5: { x = 80; y = 64; pic("M_SVOL", 60, 38); slider(80, 80, 16, G.sfxvol); slider(80, 112, 16, G.musvol); n = 4; }
    case 6, 7: {
      x = 80; y = 54; pic(select("M_SAVEG", "M_LOADG", m == 6), 72, 28);
      for (var i = 0; i < 6; i++) {
        let yy = y + 16 * i; pic("M_LSLEFT", 72, yy + 7); for (var k = 0; k < 24; k++) { pic("M_LSCNTR", 80 + 8 * k, yy + 7); } pic("M_LSRGHT", 272, yy + 7);
        let o = HEAPSZ - 512 * 5 + i * 40; var l = 0; while (l < 24 && G.savestr[i * 24 + l] != 0) { G.heap[o + l] = G.savestr[i * 24 + l]; l += 1; }
        if (G.saveedit != 0 && G.saveslot == i) { G.heap[o + l] = 95; l += 1; } text(0, o, l, x, yy, 12);
      }
    }
    case 8, 9: {
      G.inhelp = 1; let two = G.ultimate == 0 && !d2; x = 330; y = 175; if (d2) { pic("HELP", 0, 0); y = 165; }
      else { let first = m == 8 && two; pic(select("HELP1", "HELP2", first), 0, 0); if (first) { x = 280; y = 185; } }
    }
    default: {}
  }
  for (var i = 0; i < n; i++) {
    var t = vec2<u32>(0u, 0u);
    switch (m) {
      case 1: { t = array<vec2<u32>, 6>("M_NGAME", "M_OPTION", "M_LOADG", "M_SAVEG", "M_RDTHIS", "M_QUITG")[select(i, 5, d2 && i == 4)]; }
      case 2: { t = dg("M_EPI", 5, i + 1); } case 3: { t = array<vec2<u32>, 5>("M_JKILL", "M_ROUGH", "M_HURT", "M_ULTRA", "M_NMARE")[i]; }
      case 4: { t = array<vec2<u32>, 8>("M_ENDGAM", "M_MESSG", "M_DETAIL", "M_SCRNSZ", vec2<u32>(0u, 0u), "M_MSENS", vec2<u32>(0u, 0u), "M_SVOL")[i]; }
      default: { if (i == 0) { t = "M_SFXVOL"; } if (i == 2) { t = "M_MUSVOL"; } }
    }
    if (t.x != 0u) { cmd(1, i32(t.x), i32(t.y), x, y + 16 * i, 0, 2, 0); }
  }
  pic(select("M_SKULL2", "M_SKULL1", G.skullw == 0), x - 32, y - 5 + 16 * select(G.menuitem, 0, m >= 8));
}
// ---- intermission (§5) ----
fn percent(v: i32, x: i32, y: i32, w: i32) { if (v >= 0) { pic("WIPCNT", x, y); number(2, v, x, y, 9, 1, w); } }
fn time(v: i32, x: i32, y: i32, w: i32) {
  if (v < 0) { return; } if (v > 3599) { pica("WISUCKS", x, y, 2); return; }
  number(2, v % 60, x, y, 2, 2, w); pica("WICOLON", x - 2 * w, y, 2); if (v >= 60) { number(2, v / 60, x - 2 * w - ws(plump("WICOLON")), y, 2, 2, w); }
}
fn mapname(n: i32) -> vec2<u32> { if (G.commercial != 0) { return dg(dg("CWILV", 5, n / 10), 6, n % 10); } return dg(dg("WILV", 4, G.wi_epsd), 5, n); }
fn below(n: vec2<u32>, of_: vec2<u32>) { cmd(1, i32(n.x), i32(n.y), 0, 2 + 5 * ws(plump(of_) + 2) / 4, 0, 0, 1); }
const SPOTS = array<i32, 54>(185, 164, 148, 143, 69, 122, 209, 102, 116, 89, 166, 55, 71, 56, 135, 29, 71, 24, 254, 25, 97, 50, 188, 64, 128, 78, 214, 92, 133, 130, 208, 136, 148, 140, 235, 158, 156, 168, 48, 154, 174, 95, 265, 75, 130, 48, 279, 23, 198, 48, 140, 25, 281, 136);
fn onspot(n: vec2<u32>, m: i32) -> bool {
  let i = (G.wi_epsd * 9 + m) * 2; let x = SPOTS[i]; let y = SPOTS[i + 1]; let p = plump(n); let l = x - ws(p + 4); let t = y - ws(p + 6);
  if (l < 0 || t < 0 || l + ws(p) >= 320 || t + ws(p + 2) >= 200) { return false; } pic(n, x, y); return true;
}
fn intermission() {
  let ep = G.wi_epsd; let d2 = G.commercial != 0; let st = G.wi_state; let me = G.consolep;
  pic(select(dg("WIMAP", 5, ep), "INTERPIC", d2 || ep > 2), 0, 0);
  if (!d2 && ep <= 2) {
    let n = array<i32, 3>(10, 9, 6)[ep]; let pos = array<i32, 50>(224, 104, 184, 160, 112, 136, 72, 112, 88, 96, 64, 48, 192, 40, 136, 16, 80, 16, 64, 24, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 192, 144, 128, 136, 104, 168, 40, 136, 160, 96, 104, 80, 120, 32, 40, 0);
    let o = array<i32, 3>(0, 10, 19)[ep];
    for (var i = 0; i < n; i++) { if (G.wi_an[i].ctr >= 0) { let k = select(i, 4, ep == 1 && i == 8); pic(dg(dg(dg(dg(dg("WIA", 3, ep), 4, 0), 5, k), 6, 0), 7, G.wi_an[i].ctr), pos[(o + i) * 2], pos[(o + i) * 2 + 1]); } }
  }
  if (st != 0) { // map and end
    if (!d2 && ep <= 2) {
      let last = select(G.wi_last, G.wi_next - 1, G.wi_last == 8);
      for (var i = 0; i <= last; i++) { _ = onspot("WISPLAT", i); } if (G.wi_didsecret != 0) { _ = onspot("WISPLAT", 8); }
      if (G.wi_ptr != 0 || st == 2) { if (!onspot("WIURH0", G.wi_next)) { _ = onspot("WIURH1", G.wi_next); } }
    }
    if (!d2 || G.wi_next != 30) { pica("WIENTER", 0, 2, 1); let n = mapname(G.wi_next); below(n, n); }
    return;
  }
  let big = plump("WINUM0"); let w = ws(big);
  if (d2 && G.wi_last == 32) { pica("WIF", 0, 2, 1); } else { let n = mapname(G.wi_last); pica(n, 0, 2, 1); below("WIF", n); }
  if (G.deathmatch != 0) {
    pica("WIMSTT", 269, 45, 3); pic("WIKILRS", 10, 100); pic("WIVCTMS", 5, 50);
    for (var i = 0; i < 4; i++) {
      if (G.pl[i].ingame == 0) { continue; } let x = 82 + 40 * i; let y = 68 + 33 * i; let b = dg("STPB", 4, i);
      let o = ws(plump(b)) / 2; pic(b, x - o, 35); pic(b, 42 - o, y); if (i == me) { pic("STFDEAD0", x - o, 35); pic("STFST01", 42 - o, y); }
      for (var j = 0; j < 4; j++) { if (G.pl[j].ingame != 0) { number(2, G.wi_dm[i * 4 + j], 82 + 40 * j + w, y + 10, 2, 2, w); } } number(2, G.wi_tot[i], 269 + w, y + 10, 2, 2, w);
    }
  } else if (G.netgame != 0) {
    let fr = G.wi_dofrags != 0; let L = 32 + ws(plump("STFST01")) / 2 + select(32, 0, fr); let pw = ws(plump("WIPCNT")); let top = plump("WIOSTK");
    pica("WIOSTK", L + 64, 50, 2); pica(select("WIOSTI", "WIOBJ", findlump("WIOBJ") >= 0), L + 128, 50, 2); pica("WIOSTS", L + 192, 50, 2); if (fr) { pica("WIFRGS", L + 256, 50, 2); }
    var y = 50 + ws(top + 2);
    for (var i = 0; i < 4; i++) {
      if (G.pl[i].ingame == 0) { continue; } let b = dg("STPB", 4, i); let x = L - ws(plump(b)); pic(b, x, y); if (i == me) { pic("STFST01", x, y); }
      percent(G.wi_pk[i], L + 64 - pw, y + 10, w); percent(G.wi_pi[i], L + 128 - pw, y + 10, w); percent(G.wi_ps[i], L + 192 - pw, y + 10, w); if (fr) { number(2, G.wi_f[i], L + 256, y + 10, 9, 1, w); } y += 33;
    }
  } else {
    let h = 3 * ws(big + 2) / 2; pic("WIOSTK", 50, 50); percent(G.wi_pk[me], 270, 50, w); pic("WIOSTI", 50, 50 + h); percent(G.wi_pi[me], 270, 50 + h, w);
    pic("WISCRT2", 50, 50 + 2 * h); percent(G.wi_ps[me], 270, 50 + 2 * h, w); pic("WITIME", 16, 168); time(G.wi_time, 144, 168, w); if (ep < 3 || d2) { pic("WIPAR", 176, 168); time(G.wi_parc, 304, 168, w); }
  }
}
// ---- finale (§6) ----
fn finale() {
  if (G.f_stage == 0) {
    let l = findlump(vec2<u32>(u32(G.bgname[G.f_flat * 2]), u32(G.bgname[G.f_flat * 2 + 1]))); if (l < 0) { fail(71, G.f_flat); return; } cmd(5, lpos(l), 0, 0, 0, 0, 0, 0);
    tid(G.f_text, 10, 10, 11, max((G.f_count - 10) / 3, 0)); return;
  }
  if (G.f_stage == 2) {
    pic(vec2<u32>(u32(G.bgname[20]), u32(G.bgname[21])), 0, 0); let t = TX_cast_zombieman + G.f_cast; tid(t, 160 - width(G.txo[t], G.txl[t]) / 2, 180, 0, 80);
    let s = G.f_caststate; let k = G.sprdefs[G.states[s].sprite].first + (G.states[s].frame & 0x7fff); cmd(1, lpos(G.sprframes[k].lump[0]), 0, 160, 170, 0, 4 | (G.sprframes[k].flip & 1), 0); return;
  }
  switch (G.episode) {
    case 1: { pic(select("HELP2", "CREDIT", G.ultimate != 0), 0, 0); } case 2: { pic("VICTORY2", 0, 0); } case 4: { pic("ENDPIC", 0, 0); }
    case 3: {
      let c = G.f_count; cmd(7, plump("PFUB2"), plump("PFUB1"), clamp(320 - (c - 230) / 2, 0, 320), 0, 0, 0, 0);
      if (c >= 1130) { var n = 0; if (c >= 1180) { n = min((c - 1180) / 5, 6); if (n > G.f_laststage) { sndq(0, SFX_pistol); G.f_laststage = n; } } pic(dg("END", 3, n), 108, 68); }
    }
    default: {}
  }
}
fn colors() { // the palette shown: the variant's grey and red, then brightness, then 64 steps (VARIANT §1, 09 §1.3)
  for (var i = 0; i < 256; i++) {
    let o = G.playpal + G.showpal * 768 + i * 3; let r = wb(o); let g = wb(o + 1); let b = wb(o + 2); var c = vec3<i32>(r, g / 4, b / 4);
    if (!(r >= 80 && r >= 2 * g && r >= 2 * b)) { let y = (77 * r + 150 * g + 29 * b) / 256; c = vec3<i32>(select(255 - (255 - y) * (255 - y) / 128, y * y / 128, y < 128)); }
    let q = T_GAMMA + G.gamma * 256; R.pal[i] = u32((T[q + c.x] & 0xfc) | ((T[q + c.y] & 0xfc) << 8u) | ((T[q + c.z] & 0xfc) << 16u));
  }
}
@compute @workgroup_size(1)
fn main() {
  if (R.on == 0 || G.error != 0) { return; } R.ncmd = 0;
  if (R.on == 2) { menu(); resolve(); return; }
  let ph = G.phase; let small = R.sw < 320;
  if (ph == 0 && G.gametic != 0) {
    let h = fonth(); let bar = G.vsize != 11 || G.amactive != 0;
    if (G.amactive != 0) { automap(); } else if (small) { cmd(3, 0, 320, 0, 0, 2 * (h + 1), 0, 0); }
    if (G.st_first == 2) { for (var i = 0; i < 6; i++) { G.st_oldnum[i] = -1; } for (var i = 0; i < 3; i++) { G.st_oldkey[i] = -1; } G.st_oldface = -1; G.st_first = 0; G.st_refresh = 1; }
    if (R.melt != 0 || (R.vh != 200 && G.fullbar != 0) || (G.oldhelp != 0 && G.inhelp == 0)) { G.st_refresh = 1; }
    palette(); if (bar) { statusbar(G.st_refresh != 0); } G.st_refresh = 0; G.fullbar = i32(R.vh == 200);
    if (G.hu_on != 0) { tid(G.hu_text, 0, 0, 0, 80); } if (G.amactive != 0) { tid(G.hu_title, 0, 167 - h, 0, 80); }
  } else if (ph == 1) { intermission(); } else if (ph == 2) { finale(); }
  else if (ph == 3 && G.pagelump >= 0) { cmd(1, lpos(G.pagelump), 0, 0, 0, 0, 4, 0); }
  if (ph != G.oldphase && ph != 0) { G.showpal = 0; }
  if (ph == 0 && G.oldphase != 0) { G.oldvact = 0; }
  if (ph == 0 && G.amactive == 0 && small) {
    if (G.menu != 0 || G.oldmenu != 0 || G.oldvact == 0) { G.borderdraw = 3; }
    if (G.borderdraw > 0) { cmd(3, 0, 320, 0, 0, 168, 0, 0); G.borderdraw -= 1; }
  }
  G.oldmenu = i32(G.menu != 0); G.oldvact = G.viewactive; G.oldhelp = G.inhelp; G.oldphase = ph; G.lastvphase = ph;
  if (G.paused != 0) { pic("M_PAUSE", R.vx0 + (R.sw - 68) / 2, select(R.vy0, 0, G.amactive != 0) + 4); }
  menu(); resolve(); colors();
  if (R.melt != 0) {
    var f = -(drnd() % 16); R.wy[0] = f;
    for (var i = 1; i < 320; i++) { f += drnd() % 3 - 1; if (f > 0) { f = 0; } if (f == -16) { f = -15; } if (i < 160) { R.wy[i] = f; } }
  }
}
fn resolve() { // names to places
  for (var i = 0; i < R.ncmd; i++) {
    let c = R.cmds[i]; if (c.op != 1) { continue; } var a = c.a;
    if ((c.d & 4) == 0) { let l = findlump(cut8(u32(c.a), u32(c.b))); if (l < 0) { R.cmds[i].op = 0; if ((c.d & 2) == 0) { fail(72, i); } continue; } a = lpos(l); }
    let w = ws(a); let h = ws(a + 2); var x = c.x; if (c.e == 1) { x = (320 - w) / 2; } else if (c.e == 2) { x -= w; } else if (c.e == 3) { x -= w / 2; }
    x -= ws(a + 4); let y = c.y - ws(a + 6); if (x < 0 || y < 0 || x + w > 320 || y + h > 200) { fail(73, i); R.cmds[i].op = 0; continue; }
    R.cmds[i].a = a; R.cmds[i].x = x; R.cmds[i].y = y; R.cmds[i].b = w; R.cmds[i].c = h;
  }
  if (R.ncmd > 0) { let l = findlump("STBAR"); R.barl = -1; R.barr = 0; if (l >= 0) { R.barl = lpos(l); } else { R.barl = plump("STMBARL"); R.barr = plump("STMBARR"); } R.barface = 0; if (G.netgame != 0) { R.barface = plump("STFB0"); }
    R.bflat = plump(select("FLOOR7_2", "GRNROCK", G.commercial != 0)); let n = array<vec2<u32>, 8>("BRDR_T", "BRDR_B", "BRDR_L", "BRDR_R", "BRDR_TL", "BRDR_TR", "BRDR_BL", "BRDR_BR"); for (var i = 0; i < 8; i++) { R.brdr[i] = plump(n[i]); } }
}
