// The automap (chapter 10 section 3.5 to 3.7), with the painted squares the player knows below the lines
fn am_mx(x: i32) -> i32 { return mul(x - g[U_AX], g[U_ASC]) >> 16u; }
fn am_my(y: i32) -> i32 { return 168 - (mul(y - g[U_AY], g[U_ASC]) >> 16u); }
fn side(x: i32, y: i32) -> i32 { return select(0, 1, y < 0) | select(0, 2, y >= 168) | select(0, 4, x < 0) | select(0, 8, x >= 320); }
fn line(x1: i32, y1: i32, x2: i32, y2: i32, c: u32) {
  let r = g[U_AX] + g[U_AW]; let t = g[U_AY] + g[U_AH]; if ((y1 > t && y2 > t) || (y1 < g[U_AY] && y2 < g[U_AY]) || (x1 < g[U_AX] && x2 < g[U_AX]) || (x1 > r && x2 > r)) { return; }
  var ax = am_mx(x1); var ay = am_my(y1); var bx = am_mx(x2); var by = am_my(y2); var s1 = side(ax, ay); var s2 = side(bx, by); if ((s1 & s2) != 0) { return; }
  for (var i = 0; i < 12 && (s1 | s2) != 0; i++) {
    let s = select(s2, s1, s1 != 0); let dx = bx - ax; let dy = by - ay; var nx = 0; var ny = 0;
    if ((s & 1) != 0) { nx = ax + dx * ay / (ay - by); } else if ((s & 2) != 0) { nx = ax + dx * (ay - 168) / (ay - by); ny = 167; } else if ((s & 8) != 0) { nx = 319; ny = ay + dy * (319 - ax) / dx; } else { ny = ay + dy * -ax / dx; }
    if (s1 != 0) { ax = nx; ay = ny; s1 = side(ax, ay); } else { bx = nx; by = ny; s2 = side(bx, by); } if ((s1 & s2) != 0) { return; }
  }
  if ((s1 | s2) != 0) { return; }
  let a = 2 * abs(bx - ax); let b = 2 * abs(by - ay); let sx = select(1, -1, bx < ax); let sy = select(1, -1, by < ay); var x = ax; var y = ay;
  if (a > b) { var d = b - a / 2; for (var i = 0; i < 400; i++) { pic[AML + y * 320 + x] = c; if (x == bx) { break; } if (d >= 0) { y += sy; d -= a; } x += sx; d += b; } }
  else { var d = a - b / 2; for (var i = 0; i < 400; i++) { pic[AML + y * 320 + x] = c; if (y == by) { break; } if (d >= 0) { x += sx; d -= b; } y += sy; d += a; } }
}
const ARROW = array<i32, 28>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 299593, 1198372, 0, 599186, -299593, -1048576, 0, -1348168, 299593, -1048576, 0, -1348168, -299593, -748983, 0, -1048576, 299593, -748983, 0, -1048576, -299593);
const ARROW2 = array<i32, 64>(-1048576, 0, 1198372, 0, 1198372, 0, 599186, 199728, 1198372, 0, 599186, -199728, -1048576, 0, -1348168, 199728, -1048576, 0, -1348168, -199728, -748983, 0, -1048576, 199728, -748983, 0, -1048576, -199728, -599186, 0, -599186, -199728,
  -599186, -199728, -399458, -199728, -399458, -199728, -399458, 299593, -199728, 0, -199728, -199728, -199728, -199728, 0, -199728, 0, -199728, 0, 299593, 199728, 299593, 199728, -171196, 199728, -171196, 237177, -208645, 237177, -208645, 319565, -171196);
const TRI = array<i32, 12>(-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, -524288, 734000, -524288, -734000);
fn turned(x: i32, y: i32, o: i32) -> vec2<i32> { let a = g[o + M_ANG]; if (a == 0) { return vec2(x + g[o + M_X], y + g[o + M_Y]); } return vec2(mul(x, fcos(a)) - mul(y, fsin(a)) + g[o + M_X], mul(x, fsin(a)) + mul(y, fcos(a)) + g[o + M_Y]); }
@compute @workgroup_size(1) fn main() {
  for (var y = 0; y < 168; y++) { let my = g[U_AY] + mul((167 - y) * U + U / 2, g[U_AISC]); for (var x = 0; x < 320; x++) { var c = 0u;
    if (g[G_NY] + g[G_NT] > 0) { let mx = g[U_AX] + mul(x * U + U / 2, g[U_AISC]); let s = sq_of(fx(mx), fx(my)); if (s != 0) { let k = ((my >> 20u) - g[G_SQY]) * g[G_SQW] + (mx >> 20u) - g[G_SQX]; if (g[U_VALLMAP] != 0 || g[U_ACHEAT] != 0 || (k < KNOWNN && pic[KNOWN + k * 3] != 0u)) { c = select(202u, 218u, s == 1); } } }
    pic[AML + y * 320 + x] = c; } }
  if (g[U_AGRID] != 0) { let w = 128 * U; let r = g[U_AX] + g[U_AW]; let t = g[U_AY] + g[U_AH];
    var s = g[U_AX]; var m = (s - g[G_BMX]) % w; if (m != 0) { s += w - m; } for (; s < r; s += w) { line(s, g[U_AY], s, t, 104u); } s = g[U_AY]; m = (s - g[G_BMY]) % w; if (m != 0) { s += w - m; } for (; s < t; s += w) { line(g[U_AX], s, r, s, 104u); } }
  let ch = g[U_ACHEAT]; let p = local(); let allmap = g[p + P_POW + 4] != 0;
  for (var i = 0; i < g[G_NUMLINES]; i++) {
    let l = g[G_LINES] + i * LS; let f = g[l + L_FLAGS]; var c = 0u;
    if (ch == 0 && (f & 128) != 0) { continue; }
    if (ch != 0 || (f & 256) != 0) { let b = g[l + L_BS]; let a = g[l + L_FS];
      if (b == 0) { c = 176u; } else if (g[l + L_SPECIAL] == 39) { c = 184u; } else if ((f & 32) != 0) { c = 176u; } else if (g[a + C_FLOOR] != g[b + C_FLOOR]) { c = 64u; } else if (g[a + C_CEIL] != g[b + C_CEIL]) { c = 231u; } else if (ch != 0) { c = 96u; } else { continue; } }
    else if (allmap) { c = 99u; } else { continue; }
    line(g[l], g[l + 1], g[l + 2], g[l + 3], c);
  }
  for (var k = 0; k < 4; k++) {
    let q = pofs(k); let o = g[q + P_MO]; if (g[q + P_IN] == 0 || (g[G_NET] == 0 && k != g[G_CONSOLE]) || (g[G_DM] != 0 && k != g[G_CONSOLE])) { continue; } var c = 209u; var cheat = ch != 0 && g[G_NET] == 0;
    if (g[G_NET] != 0) { c = select(array<u32, 4>(112u, 96u, 64u, 176u)[k], 246u, g[q + P_POW + 2] != 0); }
    for (var i = 0; i < select(7, 16, cheat); i++) { var v = vec4(0, 0, 0, 0); if (cheat) { v = vec4(ARROW2[i * 4], ARROW2[i * 4 + 1], ARROW2[i * 4 + 2], ARROW2[i * 4 + 3]); } else { v = vec4(ARROW[i * 4], ARROW[i * 4 + 1], ARROW[i * 4 + 2], ARROW[i * 4 + 3]); } let a = turned(v.x, v.y, o); let b = turned(v.z, v.w, o); line(a.x, a.y, b.x, b.y, c); }
  }
  if (ch == 2) { for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && (g[o + M_FLAGS] & MF_NOSECTOR) == 0) { for (var i = 0; i < 3; i++) { let a = turned(TRI[i * 4], TRI[i * 4 + 1], o); let b = turned(TRI[i * 4 + 2], TRI[i * 4 + 3], o); line(a.x, a.y, b.x, b.y, 112u); } } } }
  pic[AML + 84 * 320 + 160] = 96u;
  for (var i = 0; i < 10; i++) { let q = MARKS + i * 3; if (g[q] == 0) { continue; } let x = am_mx(g[q + 1]); let y = am_my(g[q + 2]); if (x < 0 || x > 315 || y < 0 || y > 162) { continue; }
    let l = lump(nth(N"AMMNUM0", 6, i)); if (l < 0) { continue; } let pp = lpos(l); for (var c = 0; c < ws(pp); c++) { var s = pp + wi(pp + 8 + c * 4); for (var n = 0; n < 20; n++) { let top = wb(s); if (top == 255) { break; } let len = wb(s + 1); for (var j = 0; j < len; j++) { let xx = x + c - ws(pp + 4); let yy = y + top + j - ws(pp + 6); if (xx >= 0 && xx < 320 && yy >= 0 && yy < 168) { pic[AML + yy * 320 + xx] = u32(wb(s + 3 + j)); } } s += len + 4; } } }
}
