// ---- the drawing commands of ui.wgsl, one screen column each ----
var<private> c: array<i32, 200>; var<private> bk: array<i32, 200>; var<private> sx: i32;
// column of a graphic with its corner at x, y, into rows r0 to r1 - 1 of the picture (or of the border)
fn pcol(a: i32, x: i32, y: i32, mirror: bool, r0: i32, r1: i32, border: bool) {
  if (a <= 0) { return; } let w = ws(a); var k = sx - x; if (k < 0 || k >= w) { return; } if (mirror) { k = w - 1 - k; }
  var p = a + wi(a + 8 + k * 4);
  for (var g = 0; g < 256; g++) {
    let t = wb(p); if (t == 255) { break; } let n = wb(p + 1);
    for (var i = max(0, r0 - y - t); i < min(n, r1 - y - t); i++) { let v = wb(p + 3 + i); if (border) { bk[y + t + i] = v; } else { c[y + t + i] = v; } }
    p += n + 4;
  }
}
fn bcol(i: i32, x: i32, y: i32) { let a = R.brdr[i]; if (a > 0) { pcol(a, x - ws(a + 4), y - ws(a + 6), false, 0, 168, true); } }
fn borderpattern() {
  for (var y = 0; y < 168; y++) { bk[y] = wb(R.bflat + (y & 63) * 64 + (sx & 63)); }
  let l = R.vx0; let t = R.vy0; let r = l + R.sw - 1; let b = t + R.vh - 1;
  if (sx >= l) { let x = l + ((sx - l) & ~7); if (x <= r) { bcol(0, x, t - 8); bcol(1, x, b + 1); } }
  for (var y = t; y <= b; y += 8) { if (sx < l) { bcol(2, l - 8, y); } if (sx > r) { bcol(3, r + 1, y); } }
  if (sx < l) { bcol(4, l - 8, t - 8); bcol(6, l - 8, b + 1); } if (sx > r) { bcol(5, r + 1, t - 8); bcol(7, r + 1, b + 1); }
}
@compute @workgroup_size(8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  sx = i32(id.x); if (R.on == 0) { return; } var haveb = false; let ncmd = R.ncmd;
  if (ncmd > 0) {
    for (var y = 0; y < 200; y++) { c[y] = i32(R.fb[y * 320 + sx]); }
    for (var i = 0; i < ncmd; i++) {
      let op = R.cmds[i].op; let x = R.cmds[i].x; let y = R.cmds[i].y; let w = R.cmds[i].b; let h = R.cmds[i].c; let col = R.cmds[i].d;
      if (op == 6) { // line from x, y to w, h
        if (sx < min(x, w) || sx > max(x, w)) { continue; }
        let dx = abs(w - x); let dy = abs(h - y); let n = abs(sx - x); let s = select(-1, 1, h > y);
        if (dx > dy) { c[y + s * ((2 * dy * n + dx) / (2 * dx))] = col; }
        else {
          var k0 = 0; var k1 = dy; if (dx > 0) { if (n > 0) { k0 = (2 * dy * n - dy + 2 * dx - 1) / (2 * dx); } k1 = min(dy, (2 * dy * (n + 1) - dy + 2 * dx - 1) / (2 * dx) - 1); }
          for (var k = k0; k <= k1; k++) { c[y + s * k] = col; }
        }
        continue;
      }
      if (op == 5) { for (var r = 0; r < 200; r++) { c[r] = wb(R.cmds[i].a + (r & 63) * 64 + (sx & 63)); } continue; }
      if (op == 7) { let k = x + sx; if (k < 320) { let keep = sx; sx = k; pcol(R.cmds[i].a, 0, 0, false, 0, 200, false); sx = keep; } else { let keep = sx; sx = k - 320; pcol(w, 0, 0, false, 0, 200, false); sx = keep; } continue; }
      if (sx < x || sx >= x + w) { continue; }
      switch (op) {
        case 1: { pcol(R.cmds[i].a, x, y, (col & 1) != 0, 0, 200, false); }
        case 2: {
          pcol(R.barl, -ws(R.barl + 4), 168 - ws(R.barl + 6), false, y, y + h, false); if (R.barr > 0) { pcol(R.barr, 104 - ws(R.barr + 4), 168 - ws(R.barr + 6), false, y, y + h, false); }
          if (R.barface > 0) { pcol(R.barface, 143 - ws(R.barface + 4), 168 - ws(R.barface + 6), false, y, y + h, false); }
        }
        case 3: {
          if (!haveb) { haveb = true; borderpattern(); } let inx = sx >= R.vx0 && sx < R.vx0 + R.sw;
          for (var r = y; r < y + h; r++) { if (!inx || r < R.vy0 || r >= R.vy0 + R.vh) { c[r] = bk[r]; } }
        }
        case 4: { for (var r = y; r < y + h; r++) { c[r] = col; } }
        default: {}
      }
    }
    for (var y = 0; y < 200; y++) { R.fb[y * 320 + sx] = u32(c[y]); }
  }
  if (R.on == 1 && R.melt != 0) { for (var y = 0; y < 200; y++) { R.wnew[y * 320 + sx] = R.fb[y * 320 + sx]; } }
}
