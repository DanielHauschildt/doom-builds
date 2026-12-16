// Chapter 10: 2D drawing. Drawing calls are queued in order and executed by one loop.
const OP_PATCH = 0;            // a x, b y, c patch offset -> screen
const OP_PATCHBG = 1;          // same -> status bar background (screen 4)
const OP_RESTORE = 2;          // a x, b y, c w, d h: background -> screen
const OP_BORDER = 3;           // a y0, b y1: view border flat rows (outside the view window)
const UI_STBAR = 0;
const UI_MINUS = 1;
const UI_PERCENT = 2;
const UI_ARMSBG = 3;
const UI_FB0 = 4;
const UI_TALL = 5;
const UI_SHORT = 15;
const UI_KEYS = 25;
const UI_GNUM = 31;
const UI_FACES = 41;
const UI_FONT = 83;
const UI_BRDR = 146;           // T B L R TL TR BL BR
const UI_PAUSE = 154;

fn q(op: i32, a: i32, b: i32, c: i32, d: i32) {
  let n = R.nui;
  if (n < 2048) { R.uiq[n] = UiCmd(op, a, b, c, d); R.nui = n + 1; }
}
fn patch_(x: i32, y: i32, id: i32) { q(OP_PATCH, x, y, T.ui[id], 0); }
// restore the rectangle of patch id from the bar background
fn unpatch(x: i32, y: i32, id: i32) {
  let o = T.ui[id];
  q(OP_RESTORE, x - wads16(o + 4), y - wads16(o + 6), wad16(o), wad16(o + 2));
}

fn drawnum(x0: i32, y: i32, width: i32, font: i32, v: i32) {
  var n = v; let neg = n < 0;
  if (neg) { if (width == 2) { n = max(n, -9); } else { n = max(n, -99); } n = -n; }
  let wd = wad16(T.ui[font]); let ht = wad16(T.ui[font] + 2);
  q(OP_RESTORE, x0 - width * wd, y, width * wd, ht);
  if (n == 1994) { return; }
  var x = x0; var k = width;
  loop {
    x -= wd;
    patch_(x, y, font + n % 10);
    n /= 10; k--;
    if (n == 0 || k == 0) { break; }
  }
  if (neg) { patch_(x - 8, y, UI_MINUS); }
}

fn statusbar() {
  let p = g.consoleplayer;
  let on = R.viewheight != 200 || g.automapactive != 0;
  // ST_doPaletteStuff
  var cnt = pl[p].damagecount;
  if (pl[p].powers[1] != 0) { cnt = max(cnt, 12 - (pl[p].powers[1] >> 6u)); }
  var pal = 0;
  if (cnt != 0) { pal = min((cnt + 7) >> 3u, 7) + 1; }
  else if (pl[p].bonuscount != 0) { pal = min((pl[p].bonuscount + 7) >> 3u, 3) + 9; }
  else if (pl[p].powers[3] > 128 || (pl[p].powers[3] & 8) != 0) { pal = 13; }
  R.st_palette = pal;
  let refresh = R.st_first != 0;
  R.st_first = 0;
  if (!on) { return; }
  if (refresh) {
    q(OP_PATCHBG, 0, 0, T.ui[UI_STBAR], 0);
    if (g.netgame != 0) { q(OP_PATCHBG, 143, 0, T.ui[UI_FB0], 0); }
    q(OP_RESTORE, 0, 168, 320, 32);
  }
  let am = T.weapons[pl[p].readyweapon].ammo;
  for (var i = 0; i < 12; i++) {
    var x = 0; var y = 171; var wd = 3; var f = UI_TALL; var v = 0;
    if (i == 0) { x = 44; v = 1994; if (am < 4) { v = pl[p].ammo[am]; } }
    else if (i <= 8) {
      let a = (i - 1) >> 1u; f = UI_SHORT;
      y = 173 + 6 * select(a, 5 - a, a >= 2);          // rows: bullets, shells, rockets, cells
      if ((i & 1) == 1) { x = 288; v = pl[p].ammo[a]; } else { x = 314; v = pl[p].maxammo[a]; }
    }
    else if (i == 9) { x = 90; v = pl[p].health; if (refresh) { patch_(90, 171, UI_PERCENT); } }
    else if (i == 10) { x = 221; v = pl[p].armorpoints; if (refresh) { patch_(221, 171, UI_PERCENT); } }
    else { continue; }
    drawnum(x, y, wd, f, v);
  }
  if (g.deathmatch == 0) {
    if (refresh) { patch_(104, 168, UI_ARMSBG); }
    for (var i = 0; i < 6; i++) {
      let v = pl[p].weaponowned[i + 1];
      let x = 111 + (i % 3) * 12; let y = 172 + (i / 3) * 10;
      let old = R.o_arms[i];
      if (refresh || old != v) {
        if (old >= 0) { unpatch(x, y, select(UI_GNUM, UI_SHORT, old != 0) + i + 2); }
        patch_(x, y, select(UI_GNUM, UI_SHORT, v != 0) + i + 2);
        R.o_arms[i] = v;
      }
    }
  }
  if (refresh || R.o_face != R.st_face) {
    if (R.o_face >= 0) { unpatch(143, 168, UI_FACES + R.o_face); }
    patch_(143, 168, UI_FACES + R.st_face);
    R.o_face = R.st_face;
  }
  for (var i = 0; i < 3; i++) {
    var k = -1;
    if (pl[p].cards[i] != 0) { k = i; }
    if (pl[p].cards[i + 3] != 0) { k = i + 3; }
    let old = R.o_key[i];
    if (k >= 0 && (refresh || old != k)) {
      if (old >= 0) { unpatch(239, 171 + 10 * i, UI_KEYS + old); }
      patch_(239, 171 + 10 * i, UI_KEYS + k);
      R.o_key[i] = k;
    }
  }
  if (g.deathmatch != 0) {
    var fr = -pl[p].frags[p];
    for (var i = 0; i < 4; i++) { if (i != p) { fr += pl[p].frags[i]; } }
    drawnum(138, 171, 2, UI_TALL, fr);
  }
}

fn textline(x0: i32, y: i32, str: i32) {
  let o = T.strs[str * 2]; let n = T.strs[str * 2 + 1];
  var x = x0;
  for (var i = 0; i < n; i++) {
    var c = wad8(o + i);
    if (c >= 97 && c <= 122) { c -= 32; }
    if (c >= 33 && c <= 95) {
      let id = UI_FONT + c - 33; let wd = wad16(T.ui[id]);
      if (x + wd > 320) { break; }
      patch_(x, y, id);
      x += wd;
    } else { x += 4; if (x >= 320) { break; } }
  }
}

fn border() {
  if (R.scaledwidth == 320) { return; }
  // whole border when needed, otherwise only the rows the message line can touch (HU_Erase)
  let y1 = select(9, 168, R.borderfull != 0);
  q(OP_BORDER, 0, y1, 0, 0);
  let x = R.vwx; let y = R.vwy; let wd = R.scaledwidth; let h = R.viewheight;
  if (R.borderfull != 0 || y < 17) {
    for (var i = 0; i < wd; i += 8) { patch_(x + i, y - 8, UI_BRDR); }
    patch_(x - 8, y - 8, UI_BRDR + 4); patch_(x + wd, y - 8, UI_BRDR + 5);
  }
  if (R.borderfull != 0) {
    for (var i = 0; i < wd; i += 8) { patch_(x + i, y + h, UI_BRDR + 1); }
    for (var i = 0; i < h; i += 8) { patch_(x - 8, y + i, UI_BRDR + 2); patch_(x + wd, y + i, UI_BRDR + 3); }
    patch_(x - 8, y + h, UI_BRDR + 6); patch_(x + wd, y + h, UI_BRDR + 7);
  }
  R.borderfull = 0;
}

fn uiexec() {
  for (var i = 0; i < R.nui; i++) {
    let c = R.uiq[i];
    if (c.op <= OP_PATCHBG) {
      let o = c.c; let wd = wad16(o); let h = wad16(o + 2);
      let x = c.a - wads16(o + 4); let y = c.b - wads16(o + 6);
      if (o == 0 || x < 0 || y < 0 || x + wd > 320 || y + h > 200) { continue; }
      for (var k = 0; k < wd; k++) {
        var p = o + wad32(o + 8 + 4 * k);
        loop {
          let td = wad8(p);
          if (td == 255) { break; }
          let n = wad8(p + 1);
          for (var j = 0; j < n; j++) {
            let d = (y + td + j) * 320 + x + k; let v = u32(wad8(p + 3 + j));
            if (c.op == OP_PATCH) { R.fb[d] = v; } else { R.bg[d] = v; }
          }
          p += n + 4;
        }
      }
    } else if (c.op == OP_RESTORE) {
      for (var y = max(c.b, 168); y < min(c.b + c.d, 200); y++) {
        for (var x = c.a; x < c.a + c.c; x++) { R.fb[y * 320 + x] = R.bg[(y - 168) * 320 + x]; }
      }
    } else if (c.op == OP_BORDER) {
      for (var y = c.a; y < c.b; y++) {
        let inside = y >= R.vwy && y < R.vwy + R.viewheight;
        for (var x = 0; x < 320; x++) {
          if (inside && x >= R.vwx) { if (x < R.vwx + R.scaledwidth) { continue; } }
          R.fb[y * 320 + x] = u32(wad8(T.backflat + (y & 63) * 64 + (x & 63)));
        }
      }
    }
  }
}

@compute @workgroup_size(1)
fn ui_main() {
  if (g.framevalid == 0 || g.done != 0 || g.err != 0) { return; }
  R.nui = 0;
  if (g.gamestate == 0) {
    statusbar();
    border();
    if (R.msgon != 0) { textline(0, 0, R.msg); }
    if (g.paused != 0) { patch_(R.vwx + (R.scaledwidth - 68) / 2, select(4, R.vwy + 4, g.automapactive == 0), UI_PAUSE); }
  }
  uiexec();
  let key = R.st_palette * 8 + g.gamma;
  if (key != R.rgbpal) {
    R.rgbpal = key;
    let o = T.playpal + 768 * max(R.st_palette, 0);
    for (var i = 0; i < 256; i++) {
      var v = 0u;
      for (var k = 0; k < 3; k++) { v |= (u32(T.gamma[g.gamma * 256 + wad8(o + i * 3 + k)]) & 0xFCu) << u32(8 * k); }
      R.rgb[i] = v;
    }
  }
}

// palette lookup and RGB24 packing: 4 pixels -> 3 words
@compute @workgroup_size(64)
fn r_pack(@builtin(global_invocation_id) id: vec3<u32>) {
  if (g.framevalid == 0 || g.gamestate != 0 || g.done != 0) { return; }
  let i = id.x;
  if (i >= 16000u) { return; }
  let o = u32(VIDOUT + g.nframes * 48000) + i * 3u;
  let a = R.rgb[R.fb[i * 4u]]; let b = R.rgb[R.fb[i * 4u + 1u]]; let c = R.rgb[R.fb[i * 4u + 2u]]; let d = R.rgb[R.fb[i * 4u + 3u]];
  out[o] = a | (b << 24u);
  out[o + 1u] = (b >> 8u) | (c << 16u);
  out[o + 2u] = (c >> 16u) | (d << 8u);
}
