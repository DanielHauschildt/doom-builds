// r_common.wgsl — helpers shared by the renderer pipelines (spec 09). GPLv2.

const R_EMPTY: i32 = 1;   // packed row range "none" (first 1, last 0)

// ---- the view window (spec 09 §2). The single place that knows about the UI fields.
// returns (left column, top row, width V, height H); detail via r_detail()
fn r_window() -> vec4<i32> {
  if (gs.ui.view_w > 0 && gs.ui.view_h > 0) {
    return vec4<i32>(gs.ui.view_x, gs.ui.view_y, gs.ui.view_w, gs.ui.view_h);
  }
  // FALLBACK until the UI fills view_x/y/w/h: full-width view above the status bar
  return vec4<i32>(0, 0, 320, 168);
}
fn r_detail() -> i32 { if (gs.ui.detail != 0) { return 1; } return 0; }
// whether the 3D view is drawn in this picture
fn r_view_active() -> bool {
  if (gs.ui.view_on == 1) { return true; }
  // FALLBACK until the UI exists (it never sets view_on / view_w): draw while a level is shown
  if (gs.ui.view_w == 0 && gs.g.gamestate == GS_LEVEL && gs.ui.automapactive == 0) { return true; }
  return false;
}

fn r_pack(a: i32, b: i32) -> i32 { if (a > b) { return R_EMPTY; } return (a & 0xffff) | (b << 16u); }
fn r_lo(w: i32) -> i32 { return (w << 16u) >> 16u; }
fn r_hi(w: i32) -> i32 { return w >> 16u; }
fn sext16(v: i32) -> i32 { return (v << 16u) >> 16u; }

fn r_tantoangle(i: i32) -> u32 { return u32(tab[T_ATAN + i]); }
fn r_slope_div(num: u32, den: u32) -> i32 {
  if (den < 512u) { return 2048; }
  let ans = (num << 3u) / (den >> 8u);
  if (ans <= 2048u) { return i32(ans); }
  return 2048;
}
// angle from (x1,y1) to (x2,y2) (spec 02 §5)
fn r_point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
  var x = x2 - x1; var y = y2 - y1;
  if (x == 0 && y == 0) { return 0u; }
  if (x >= 0) {
    if (y >= 0) {
      if (x > y) { return r_tantoangle(r_slope_div(u32(y), u32(x))); }
      return ANG90 - 1u - r_tantoangle(r_slope_div(u32(x), u32(y)));
    }
    y = -y;
    if (x > y) { return 0u - r_tantoangle(r_slope_div(u32(y), u32(x))); }
    return ANG270 + r_tantoangle(r_slope_div(u32(x), u32(y)));
  }
  x = -x;
  if (y >= 0) {
    if (x > y) { return ANG180 - 1u - r_tantoangle(r_slope_div(u32(y), u32(x))); }
    return ANG90 + r_tantoangle(r_slope_div(u32(x), u32(y)));
  }
  y = -y;
  if (x > y) { return ANG180 + r_tantoangle(r_slope_div(u32(y), u32(x))); }
  return ANG270 - 1u - r_tantoangle(r_slope_div(u32(x), u32(y)));
}
// side of a point against a line from (lx,ly) with lengths (ldx,ldy) (spec 05 §1.3 / 09 §5.6); 0 = front (right)
fn r_point_on_side(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) { if (x <= lx) { return select(0, 1, ldy > 0); } return select(0, 1, ldy < 0); }
  if (ldy == 0) { if (y <= ly) { return select(0, 1, ldx < 0); } return select(0, 1, ldx > 0); }
  let dx = x - lx; let dy = y - ly;
  if (((ldy ^ ldx ^ dx ^ dy) & MININT) != 0) {
    if (((ldy ^ dx) & MININT) != 0) { return 1; }
    return 0;
  }
  let left = fixmul(ldy >> 16u, dx);
  let right = fixmul(dy, ldx >> 16u);
  if (right < left) { return 0; }
  return 1;
}

// light tables (spec 09 §4)
fn r_scalelight(q0: i32, j0: i32, V: i32) -> i32 {
  let q = clamp(q0, 0, 15); let j = min(j0, 47);
  return clamp(60 - 4 * q - (160 * j) / V, 0, 31);
}
fn r_zlight(q0: i32, j0: i32) -> i32 {
  let q = clamp(q0, 0, 15); let j = min(j0, 127);
  return clamp(60 - 4 * q - 80 / (j + 1), 0, 31);
}
fn r_cmap(cm: i32, c: i32) -> u32 { return u32(wbyte(hdr(H_COLORMAP) + cm * 256 + c)); }

// texture column -> byte address of its first pixel (spec 09 §7), column number taken modulo the texture width
fn r_tex_col(tex: i32, col: i32) -> i32 {
  let th = hdr(H_TEXTURES) + 8 * tex;
  let c = col & tab[th + 2];
  return tab[tab[th + 3] + 2 * c];
}
fn r_tex_col_comp(tex: i32, col: i32) -> i32 {
  let th = hdr(H_TEXTURES) + 8 * tex;
  let c = col & tab[th + 2];
  return tab[tab[th + 3] + 2 * c + 1];
}
fn r_tex_height(tex: i32) -> i32 { return tab[hdr(H_TEXTURES) + 8 * tex + 1] << 16u; }

// write one view pixel (low detail: two screen pixels)
fn r_put(x: i32, y: i32, c: u32) {
  let fr = &rs.fr;
  let sy = (*fr).vy + y;
  if (y < 0 || y >= (*fr).H || sy < 0 || sy >= 200) { return; }
  let sx = (*fr).vx + (x << u32((*fr).d));
  if (sx < 0 || sx >= 320) { return; }
  scr.pix[sy * 320 + sx] = c;
  if ((*fr).d != 0 && sx + 1 < 320) { scr.pix[sy * 320 + sx + 1] = c; }
}

// a column of strips (patch post format) clipped to (ctop, cbot), spec 09 §8.3.
// mode: 0 normal (cm, remainder 128), 1 translated (no remainder), 2 shadow, 3 count shadow rows only.
// fuzz: shadow step at the start; returns shadow rows drawn (modes 2, 3).
fn r_draw_strips(x: i32, col0: i32, colend: i32, sprtopscreen: i32, spryscale: i32, iscale: i32, texmid: i32,
                 ctop: i32, cbot: i32, mode: i32, cm: i32, trans: i32, fuzz0: i32) -> i32 {
  let fr = &rs.fr;
  let H = (*fr).H; let cy = (*fr).centery;
  var col = col0;
  var fuzz = fuzz0; var nrows = 0;
  for (var g = 0; g < 128; g++) {
    if (colend > 0 && col >= colend) { break; }
    let topdelta = wbyte(col);
    if (topdelta == 255) { break; }
    let len = wbyte(col + 1);
    let topscreen = sprtopscreen + spryscale * topdelta;
    let bottomscreen = topscreen + spryscale * len;
    var yl = (topscreen + 65535) >> 16u;
    var yh = (bottomscreen - 1) >> 16u;
    if (yh >= cbot) { yh = cbot - 1; }
    if (yl <= ctop) { yl = ctop + 1; }
    if (yl <= yh) {
      let src = col + 3;
      let tm = texmid - (topdelta << 16u);
      if (mode >= 2) {
        if (yl == 0) { yl = 1; }
        if (yh == H - 1) { yh = H - 2; }
        if (yh >= yl) {
          let n = yh - yl + 1;
          if (mode == 2) {
            r_fuzz_rows(x, yl, yh, fuzz);
          }
          nrows += n; fuzz = (fuzz + n) % 50;
        }
      } else {
        if (yl < 0 || yh >= 200) { fatal(301, yl, yh); }
        let ylc = max(yl, 0); let yhc = min(yh, H - 1);
        for (var y = ylc; y <= yhc; y++) {
          var p = (tm + (y - cy) * iscale) >> 16u;
          var c: i32;
          if (mode == 1) {
            c = wbyte(src + p);
            if (c >= 0x70 && c <= 0x7f) { c = select(select(0x20, 0x40, trans == 2), 0x60, trans == 1) + (c & 15); }
          } else { c = wbyte(src + (p & 127)); }
          r_put(x, y, r_cmap(cm, c));
        }
      }
    }
    col = col + len + 4;
  }
  return nrows;
}
// shadow: pattern of 50 steps, 1 = row below (spec 09 §12.1)
const FUZZ_LO: u32 = 0xaf21ddb5u;   // bits for steps 1..32 (bit i = step i+1)
const FUZZ_HI: u32 = 0x2de19u;       // steps 33..50
fn r_fuzz_dir(p: i32) -> i32 {
  var b: u32;
  if (p < 32) { b = (FUZZ_LO >> u32(p)) & 1u; } else { b = (FUZZ_HI >> u32(p - 32)) & 1u; }
  return select(-1, 1, b == 1u);
}
fn r_fuzz_rows(x: i32, yl: i32, yh: i32, fuzz0: i32) {
  let fr = &rs.fr;
  var f = fuzz0;
  let sx0 = (*fr).vx + (x << u32((*fr).d));
  let nx = 1 << u32((*fr).d);
  let cm6 = hdr(H_COLORMAP) + 6 * 256;
  for (var y = yl; y <= yh; y++) {
    let sy = (*fr).vy + y;
    let dir = r_fuzz_dir(f);
    for (var k = 0; k < nx; k++) {
      let sx = sx0 + k;
      if (sx < 320 && sy >= 1 && sy < 199) {
        let src = scr.pix[(sy + dir) * 320 + sx];
        scr.pix[sy * 320 + sx] = u32(wbyte(cm6 + i32(src)));
      }
    }
    f = f + 1; if (f >= 50) { f = 0; }
  }
}
