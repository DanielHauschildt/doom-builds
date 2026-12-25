// Shared by the drawing shaders: picture buffer, atlas, light, paint, walking along a line through the map
@group(0) @binding(2) var<storage, read_write> pic: array<u32>;
@group(0) @binding(3) var<storage, read_write> atlas: array<u32>;
const VWB = 0;                  // the level: colour, 256 known, 512 visible, 1024 floor
const DEP = 256000;             // distance of each pixel (f32)
const FLH = 512000;             // height of a floor, a ceiling + 100000, 1e9 for walls (f32)
const MSK = 768000;             // walls with holes of each column: 8 x 6 numbers
const UIL = 800000;             // status bar, texts, menus: colour + 1, 0 is clear
const AML = 864000;             // automap
const OLDP = 920000;            // the picture before, for melts
const CURP = 1176000;           // the picture
const OUTP = 1432000;           // the picture as red, green, blue for the page
const VISB = 1688000;           // 8192 directions: line that ends the view, square of its distance
const TRN = 1704384;            // what an animation adds to the number of a flat (4096) and of a texture (2048)
const LUM = 1710528;            // brightness of the 256 colours
const FLR = 1710784;            // darkest and lightest of each flat (4096)
const SPCT = 1714880;           // 256 free
const PRING = 1716000;          // pictures for the native host: 16 places
const PSLOT = 64600;            // 64000 words of colours, 256 of palette, 315 of sound, then numbers
const AUDR = 2749600;           // sound for the page: 64 places of 315
const KNOWN = 2769760;          // per square: seen points, four sectors
const PICWORDS = 4869760;
const SPT = 0;                  // atlas: place, width | height << 16, left, top for each sprite picture
const ATB = 16384;
const ATLASWORDS = 12500000;
fn cf(i: i32) -> f32 { return bitcast<f32>(g[CAM + i]); }
fn setcf(i: i32, v: f32) { g[CAM + i] = bitcast<i32>(v); }
fn fx(v: i32) -> f32 { return f32(v) / 65536.0; }
fn lightmap(t: i32, c: i32) -> i32 { return wb(g[U_CMAP] + t * 256 + c); }
fn texel(tex: i32, col: i32, row: i32) -> i32 { let q = TEXB + tex * 8; let k = g[q + 6] + col * g[q + 3] + row; return i32((atlas[ATB + (k >> 1u)] >> (u32(k & 1) * 16u)) & 0xffffu); }
fn spot(s: i32, col: i32, row: i32) -> i32 { let h = i32(atlas[SPT + s * 4 + 1] >> 16u); let k = i32(atlas[SPT + s * 4]) + col * h + row; return i32((atlas[ATB + (k >> 1u)] >> (u32(k & 1) * 16u)) & 0xffffu); }
fn shown_tex(t: i32) -> i32 { return t + i32(pic[TRN + 4096 + (t & 2047)]); }
fn flat_at(f: i32, x: f32, y: f32) -> i32 { let n = f + i32(pic[TRN + (f & 4095)]); return wb(lpos(g[G_FLAT0] + n) + ((-i32(ceil(y))) & 63) * 64 + (i32(floor(x)) & 63)); }
fn lum(c: i32) -> f32 { return f32(pic[LUM + c]) / 255.0; }
// light tables (chapter 09 section 4; views section 4)
fn wall_table(q0: i32, scale: f32) -> i32 { if (g[CAM + 14] != 0) { return g[CAM + 14]; } let q = clamp(q0, 0, 15); return clamp(60 - 4 * q - (160 * min(i32(scale * 16.0), 47)) / g[CAM + 12], 0, 31); }
fn flat_table(l: i32, d: f32) -> i32 { if (g[CAM + 14] != 0) { return g[CAM + 14]; } let q = clamp((l >> 4u) + g[CAM + 13], 0, 15); return clamp(60 - 4 * q - 80 / (min(i32(d / 16.0), 127) + 1), 0, 31); }
fn top_table(l: i32) -> i32 { if (g[CAM + 14] != 0) { return g[CAM + 14]; } return 31 - 2 * clamp((l >> 4u) + g[CAM + 13], 0, 15); }
// ---- fixed patterns
fn h2(x: i32, y: i32) -> u32 { var h = u32(x) * 374761393u + u32(y) * 668265263u; h = (h ^ (h >> 13u)) * 1274126177u; return h ^ (h >> 16u); }
fn r2(x: i32, y: i32) -> f32 { return f32(h2(x, y) & 0xffffu) / 65535.0; }
fn noise(x: f32, y: f32, s: i32) -> f32 {
  let xi = i32(floor(x)); let yi = i32(floor(y)); var a = x - floor(x); var b = y - floor(y); a = a * a * (3.0 - 2.0 * a); b = b * b * (3.0 - 2.0 * b);
  return mix(mix(r2(xi + s * 131, yi), r2(xi + 1 + s * 131, yi), a), mix(r2(xi + s * 131, yi + 1), r2(xi + 1 + s * 131, yi + 1), a), b);
}
fn sq_of(x: f32, y: f32) -> i32 {
  let c = i32(floor(x / 16.0)) - g[G_SQX]; let r = i32(floor(y / 16.0)) - g[G_SQY]; if (c < 0 || r < 0 || c >= g[G_SQW] || r >= g[G_SQH]) { return 0; }
  let k = r * g[G_SQW] + c; return (g[g[G_SQ] + (k >> 4u)] >> (u32(k & 15) * 2u)) & 3;
}
fn waved(x: f32, y: f32) -> vec2<f32> {
  let a = vec2(noise(x / 10.0, y / 10.0, 1), noise(x / 10.0, y / 10.0, 2)) - 0.5; let b = vec2(noise(x / 3.7, y / 3.7, 3), noise(x / 3.7, y / 3.7, 4)) - 0.5;
  return vec2(x, y) + clamp(a * 13.0 + b * 4.0, vec2(-6.0), vec2(6.0));
}
// colour of the floor at a place, with its paint, the bulge of a diver and the wake
fn floor_colour(f: i32, x: f32, y: f32) -> i32 {
  if (f == g[G_SKYFLAT]) { return 0; }
  let c = flat_at(f, x, y); if (g[G_NY] + g[G_NT] == 0) { return c; }
  let w = waved(x, y); var side = sq_of(w.x, w.y);
  if (side != 1) { for (var i = 0; i < g[CAM + 26]; i++) { let q = CAM + 60 + i * 4; if (length(vec2(x - bitcast<f32>(g[q]), y - bitcast<f32>(g[q + 1]))) < 16.0) { side = 1; } } }
  if (side == 0) { return c; }
  let r = pic[FLR + (f & 4095)]; let lo = f32(r & 255u); let hi = f32((r >> 8u) & 255u); let l = f32(pic[LUM + c]);
  var k = 6.0 - (l - (lo + hi) * 0.5) / max((hi - lo) * 0.5, 24.0) * 3.6;
  k = clamp(k + (noise(x / 9.0, y / 9.0, 7) - 0.5) * 2.4, 3.0, 11.0);
  if (sq_of(w.x + 1.6, w.y - 1.6) != side) { k += 3.0; } else if (sq_of(w.x - 1.8, w.y + 1.8) != side) { k -= 3.0; }
  let cx = i32(floor(x / 11.0)); let cy = i32(floor(y / 11.0)); let h = h2(cx, cy + 977);
  if ((h & 7u) == 0u) { let dx = x - (f32(cx) * 11.0 + 3.0 + f32((h >> 4u) & 7u) * 0.7); let dy = y - (f32(cy) * 11.0 + 3.0 + f32((h >> 8u) & 7u) * 0.7); if (dx * dx * 0.4 + dy * dy + dx * dy * 0.5 < 0.7 + f32((h >> 12u) & 3u) * 0.45) { k = 0.6; } }
  for (var i = 0; i < g[CAM + 26]; i++) {
    let q = CAM + 60 + i * 4; let ex = x - bitcast<f32>(g[q]); let ey = y - bitcast<f32>(g[q + 1]); let d = sqrt(ex * ex + ey * ey); let v = vec2(bitcast<f32>(g[q + 2]), bitcast<f32>(g[q + 3])); let sp = length(v);
    if (d < 16.0) { k = 5.5 - (ey - ex) / 16.0 * 4.5 * (0.4 + d / 16.0); if (d > 14.2) { k += 3.0; } if (length(vec2(ex + 5.0, ey - 5.0)) < 2.6) { k = 0.0; } }
    else if (sp > 1.0) { let a = -(ex * v.x + ey * v.y) / sp; let b = abs(ex * v.y - ey * v.x) / sp; let ln = min(sp * 7.0, 80.0); if (a > 0.0 && a < ln) { let o = b - (13.0 + a * 0.22); if (abs(o) < 2.2) { k += select(3.5, -4.5, o < 0.0) * (1.0 - a / ln); } else if (b < 12.0) { k += sin(a * 0.55 - f32(g[G_CLOCK]) * 0.5) * 2.2 * (1.0 - a / ln); } } }
  }
  return select(192, 208, side == 1) + clamp(i32(round(k)), 0, 15);
}
// ---- along a line through the map: every wall that is crossed, in order
var<private> wx: i32; var<private> wy: i32; var<private> wd: vec2<f32>; var<private> wc: vec2<i32>; var<private> wt: vec2<f32>; var<private> wdt: vec2<f32>; var<private> wst: vec2<i32>; var<private> wt0: f32; var<private> wend: bool; var<private> wmin: f32;
var<private> whl: array<i32, 32>; var<private> wht: array<f32, 32>; var<private> whn: i32; var<private> wrec: array<i32, 8>; var<private> wri: i32; var<private> wsteps: i32;
var<private> hitl: i32; var<private> hitt: f32; var<private> hitback: bool;    // answer: line, distance, seen from its back
fn wk_start(x: i32, y: i32, dir: vec2<f32>, tmin: f32) {
  wx = x; wy = y; wd = dir; wmin = tmin; wend = false; whn = 0; wri = 0; wsteps = 0; for (var i = 0; i < 8; i++) { wrec[i] = 0; }
  let ox = fx(x - g[G_BMX]); let oy = fx(y - g[G_BMY]); var t = tmin; let lim = vec2(f32(g[G_BMW]) * 128.0, f32(g[G_BMH]) * 128.0);
  // from outside: go to the edge of the map first
  for (var a = 0; a < 2; a++) { let o = select(oy, ox, a == 0); let d = dir[a]; if (d > 0.0 && o + d * t < 0.0) { t = max(t, -o / d); } if (d < 0.0 && o + d * t > lim[a]) { t = max(t, (lim[a] - o) / d); } }
  wt0 = t; let p = vec2(ox, oy) + dir * t; wc = vec2(clamp(i32(floor(p.x / 128.0)), 0, g[G_BMW] - 1), clamp(i32(floor(p.y / 128.0)), 0, g[G_BMH] - 1));
  wst = vec2(select(-1, 1, dir.x > 0.0), select(-1, 1, dir.y > 0.0));
  wt = vec2(1e30, 1e30); wdt = vec2(1e30, 1e30);
  if (dir.x != 0.0) { wdt.x = 128.0 / abs(dir.x); wt.x = (f32(wc.x + select(0, 1, dir.x > 0.0)) * 128.0 - ox) / dir.x; }
  if (dir.y != 0.0) { wdt.y = 128.0 / abs(dir.y); wt.y = (f32(wc.y + select(0, 1, dir.y > 0.0)) * 128.0 - oy) / dir.y; }
}
fn wk_next() -> bool {
  loop {
    if (whn > 0) {
      var b = 0; for (var i = 1; i < whn; i++) { if (wht[i] < wht[b]) { b = i; } }
      hitl = whl[b]; hitt = wht[b]; whn--; whl[b] = whl[whn]; wht[b] = wht[whn]; wrec[wri & 7] = hitl; wri++;
      hitback = fx(g[hitl + L_DX]) * wd.y - fx(g[hitl + L_DY]) * wd.x <= 0.0; return true;
    }
    if (wend) { hitl = 0; return false; }
    let t1 = min(wt.x, wt.y); let k = wc.y * g[G_BMW] + wc.x;
    var p = g[G_BMAP] + g[g[G_BMAP] + 4 + k];
    for (var i = 0; i < 400; i++) {
      let n = g[p]; p++; if (n == -1) { break; }
      let l = g[G_LINES] + n * LS; let x1 = fx(g[l] - wx); let y1 = fx(g[l + 1] - wy); let x2 = fx(g[l + 2] - wx); let y2 = fx(g[l + 3] - wy);
      let s1 = wd.x * y1 - wd.y * x1; let s2 = wd.x * y2 - wd.y * x2; if ((s1 >= 0.0) == (s2 >= 0.0)) { continue; }
      let ex = x2 - x1; let ey = y2 - y1; let t = (x1 * ey - y1 * ex) / (wd.x * ey - wd.y * ex);
      if (t < max(wmin + 0.001, wt0 - 0.02) || t > t1 + 0.02 || whn >= 32) { continue; }
      var old = false; for (var j = 0; j < 8; j++) { if (wrec[j] == l) { old = true; } } if (old) { continue; }
      whl[whn] = l; wht[whn] = t; whn++;
    }
    wt0 = t1; wsteps++;
    if (wt.x < wt.y) { wc.x += wst.x; wt.x += wdt.x; } else { wc.y += wst.y; wt.y += wdt.y; }
    if (wc.x < 0 || wc.y < 0 || wc.x >= g[G_BMW] || wc.y >= g[G_BMH] || wsteps > 600) { wend = true; }
  }
  return false;
}
fn blocks_view(l: i32) -> bool { let b = g[l + L_BS]; if (b == 0) { return true; } let f = g[l + L_FS]; return min(g[f + C_CEIL], g[b + C_CEIL]) <= max(g[f + C_FLOOR], g[b + C_FLOOR]); }
// ---- what the viewed player sees and knows (views section 4). Places are relative to the body.
fn seen_from_body(x: f32, y: f32) -> bool {
  if (x == 0.0 && y == 0.0) { return true; }
  let a = (i32(floor(atan2(y, x) * 1303.7972938)) + 8192) & 8191; let l = i32(pic[VISB + a * 2]); if (l == 0) { return true; }
  let vx = fx(g[l] - g[U_VBX]); let vy = fx(g[l + 1] - g[U_VBY]); let ex = fx(g[l + L_DX]); let ey = fx(g[l + L_DY]); let m = 1.0 / sqrt(ex * ex + ey * ey);
  let s0 = (ex * -vy - ey * -vx) * m; let s = (ex * (y - vy) - ey * (x - vx)) * m; return select((s < 0.5), (s > -0.5), s0 >= 0.0);
}
fn lists(k: i32, s: i32) -> bool { let a = pic[KNOWN + k * 3 + 1]; let b = pic[KNOWN + k * 3 + 2]; let v = u32(s + 1); return (a & 0xffffu) == v || (a >> 16u) == v || (b & 0xffffu) == v || (b >> 16u) == v; }
fn known(x: f32, y: f32, sec: i32) -> bool {     // map units
  if (g[U_VALLMAP] != 0) { return true; }
  let c = i32(floor(x / 16.0)) - g[G_SQX]; let r = i32(floor(y / 16.0)) - g[G_SQY]; let w = g[G_SQW]; let h = g[G_SQH]; if (c < 0 || r < 0 || c >= w || r >= h || w * h > KNOWNN) { return false; }
  let k = r * w + c; let s = (sec - g[G_SECS]) / CS; if (lists(k, s)) { return true; } if (pic[KNOWN + k * 3] == 0u) { return false; }
  return (c > 0 && lists(k - 1, s)) || (c < w - 1 && lists(k + 1, s)) || (r > 0 && lists(k - w, s)) || (r < h - 1 && lists(k + w, s));
}
// splats on walls near a place along a line
var<private> spn: i32; var<private> spw: array<i32, 12>;
fn find_splats(l: i32, side: i32, along: f32) {
  spn = 0; var w = g[l + L_SPLAT];
  for (var i = 0; i < 200 && w != 0 && spn < 12; i++) { if (g[w] == l && g[w + 1] == side && abs(along - f32(g[w + 2])) < 33.0) { spw[spn] = w; spn++; } w = g[w + 7]; }
}
// part: 0 middle 1 upper 2 lower. cz and fz: ceiling and floor behind, with which a splat on these parts moves
fn wall_colour(c: i32, along: f32, z: f32, part: i32, cz: f32, fz: f32) -> i32 {
  var side = 0; var edge = true; var wet = false;
  for (var i = 0; i < spn; i++) {
    let w = spw[i]; let v = g[w + 4]; let rel = (v >> 12u) & 3; if (rel != part) { continue; } let sd2 = (v >> 8u) & 3; if (side != 0 && sd2 != side) { continue; }
    let r = min(f32(v & 255), 32.0); let sd = (v >> 16u) & 0xffff; let du = along - f32(g[w + 2]); var dz = z - f32(g[w + 3]); if (rel == 1) { dz -= cz; } if (rel == 2) { dz -= fz; }
    let d = length(vec2(du, dz)); let an = atan2(dz, du) / 6.2831853 + 0.5; let sw = (sd * 37) & 1023;
    // a ragged round edge: the pattern goes once around without a seam
    let a1 = an * 9.0; let n1 = mix(r2(i32(a1), sw), r2((i32(a1) + 1) % 9, sw), smoothstep(0.0, 1.0, fract(a1))); let a2 = an * 23.0; let n2 = mix(r2(i32(a2), sw + 1), r2((i32(a2) + 1) % 23, sw + 1), smoothstep(0.0, 1.0, fract(a2)));
    let rr = r * (0.6 + 0.22 * n1 + 0.18 * n2 * n2); var inside = d < rr; var e = d > rr - 1.2;
    if (!inside && d < r * 1.05) { let cell = vec2<i32>(floor(vec2(du, dz) / 6.0)); let h = h2(cell.x + sw, cell.y); if ((h & 3u) == 0u) { let o = vec2(du, dz) - (vec2<f32>(cell) + 0.5) * 6.0; inside = length(o) < 0.8 + f32((h >> 4u) & 7u) * 0.2; e = false; } }
    if (!inside && dz < 0.0) {
      for (var k = 0; k < 3; k++) { let h = h2(sw, k + 5); if (k == 2 && (h & 1u) == 0u) { continue; }
        let ox = (f32(k) - 0.9 + f32((h >> 2u) & 15u) / 15.0 * 0.9 - 0.45) * r * 0.46; let full = r * (0.75 + f32((h >> 8u) & 15u) / 14.0); let len = full * min(1.0, f32(g[G_CLOCK] - g[w + 5] + 8) / (30.0 + f32((h >> 12u) & 31u)));
        let half = (0.55 + r * 0.022) * (1.0 + 0.5 * clamp(1.0 + dz / len, 0.0, 1.0)); if ((abs(du - ox) < half && dz > -len) || length(vec2(du - ox, (dz + len) * 0.7)) < half * 1.45) { inside = true; e = du - ox > half * 0.35; } } }
    if (!inside) { continue; }
    side = sd2; edge = edge && e; let gl = vec2<i32>(floor(vec2(du, dz) / 7.0)); let hg = h2(gl.x * 3 + sw, gl.y); if (hg % 13u == 0u && d < rr - 3.0) { let o = vec2(du, dz) - (vec2<f32>(gl) + 0.3 + vec2(f32((hg >> 8u) & 7u), f32((hg >> 12u) & 7u)) * 0.06) * 7.0; wet = wet || o.x * o.x * 0.35 + o.y * o.y < 0.9; }
  }
  if (side == 0) { return c; }
  var k = 6.4 - (lum(c) - 0.27) * 9.0; k = clamp(k, 3.0, 10.0); if (edge) { k += 2.6; } if (wet) { k = 1.0; }
  return select(192, 208, side == 1) + clamp(i32(k), 0, 15);
}
