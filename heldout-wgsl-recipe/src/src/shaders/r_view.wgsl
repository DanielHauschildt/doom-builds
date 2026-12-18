// r_view.wgsl — the 3D view (chapter 09, textures/sprites of chapter 03 §4).
// Single-threaded port of the classic renderer. Everything lives in R (binding 13), layout below (i32 words).
// Big helpers have one call site each (GPU compilers inline every call).

// ---- R layout
const RH_FIRSTFLAT: i32 = 1;   // lump number of the first flat
const RH_SKYFLAT: i32 = 2;     // flat number of F_SKY1
const RH_NUMTEX: i32 = 3;
const RH_FUZZPOS: i32 = 4;     // shadow pattern step, kept across pictures
const RH_PAL: i32 = 5;         // palette 0..13 used by I_FinishFrame_RGBA (set by the UI)
const RH_BLOCKS: i32 = 6;      // view size set by R_SetViewSize (0: use G.cfg_screenblocks / G.cfg_detail)
const RH_DETAIL: i32 = 7;
const RH_SIZEKEY: i32 = 8;     // view size the angle/slope tables were made for
const RH_FRAME: i32 = 9;       // picture counter (sector marks)
const RC_CMAP: i32 = 256;      // COLORMAP: 34 light tables x 256, one color per word
const RC_PAL: i32 = 9216;      // PLAYPAL: 14 x 256 words, r | g << 8 | b << 16
const RT_TEX: i32 = 12800;     // 8 words per texture: width, widthmask, height, first column, comp start, comp end
const RT_COLS: i32 = 45568;    // column addresses (see r_byte)
const RS_SPR: i32 = 307712;    // per sprite 262 words: numframes, 29 x (rotate, 8 x (lump * 2 + flip))
const RN_NAMES: i32 = 344064;  // normalized lump names (init only)
const RP_PNAMES: i32 = 376832; // patch lumps (init only)
const RW_SECMARK: i32 = 380928;
const RW_SOLID: i32 = 385024;
const RW_DS: i32 = 385280;     // 256 drawsegs x 16
const RW_VP: i32 = 389376;     // 129 visplanes x 656: height, pic, light, minx, maxx, .., top[322] at 8, bottom[322] at 330
const RW_VS: i32 = 474000;     // 130 vissprites x 16 (128, 129: weapon)
const RW_FCLIP: i32 = 476080;
const RW_CCLIP: i32 = 476400;
const RW_SPANSTART: i32 = 476720;
const RW_X2A: i32 = 476976;
const RW_A2X: i32 = 477312;
const RW_YSLOPE: i32 = 481408;
const RW_DISTSCALE: i32 = 481608;
const RW_CLIPB: i32 = 481928;
const RW_CLIPT: i32 = 482248;
const RW_VSORT: i32 = 482568;
const RW_MQ: i32 = 482704;     // queue of masked ranges: kind, index, x1, x2
const RW_OPEN: i32 = 483728;   // openings (16-bit values, sign extended)
const RT_COMP: i32 = 786432;   // put-together texture columns, 4 bytes per word
const RT_COMP_BYTES: i32 = 21495808;

const RNF_SUB: i32 = 0x8000;
const VPSZ: i32 = 656;
const MAXDRAWSEGS: i32 = 256;
const MAXVISPLANES: i32 = 128;
const MAXVISSPRITES: i32 = 128;

// ---- per picture state
var<private> rv_x: i32; var<private> rv_y: i32; var<private> rv_z: i32; var<private> rv_ang: u32;
var<private> rv_sin: i32; var<private> rv_cos: i32;
var<private> rv_W: i32; var<private> rv_H: i32; var<private> rv_V: i32; var<private> rv_wx: i32; var<private> rv_wy: i32; var<private> rv_ds: i32;
var<private> rv_cx: i32; var<private> rv_cy: i32; var<private> rv_cxf: i32; var<private> rv_cyf: i32;
var<private> rv_extra: i32; var<private> rv_fixed: i32; var<private> rv_clipangle: u32;
var<private> rv_skyflat: i32; var<private> rv_fuzz: i32; var<private> rv_frame: i32;
var<private> rv_ndraw: i32; var<private> rv_nvp: i32; var<private> rv_nopen: i32; var<private> rv_nvs: i32; var<private> rv_nsolid: i32;
var<private> rv_planes: array<i32, 2>;   // floor, ceiling surface of the current subsector
var<private> rv_front: i32;
var<private> rv_rng: array<i32, 160>;
var<private> rv_bx: i32; var<private> rv_by: i32;   // basexscale, baseyscale

// ---------------------------------------------------------------- small helpers
fn s16(v: i32) -> i32 { return (v << 16u) >> 16u; }
// byte of a picture: bit 31 set = put-together columns in R, else a byte of the WAD file (0 after its end)
fn r_byte(a: u32) -> u32 {
  if ((a & 0x80000000u) != 0u) {
    let o = a & 0x7fffffffu;
    return (bitcast<u32>(R[RT_COMP + i32(o >> 2u)]) >> ((o & 3u) * 8u)) & 255u;
  }
  if (a >= arrayLength(&wad) * 4u) { return 0u; }
  return wad_byte(a);
}
fn r_anim(istex: i32, pic: i32) -> i32 {
  if (G.anim_valid == 0) { return pic; }
  for (var k = 0; k < G.numanims; k++) {
    let a = G.anims[k];
    if (a.x == istex && pic >= a.z && pic < a.z + a.w) { return a.z + (G.anim_t[k] + pic) % a.w; }
  }
  return pic;
}
fn r_texcol(t: i32, col: i32) -> u32 {
  let b = RT_TEX + t * 8;
  return bitcast<u32>(R[RT_COLS + R[b + 3] + (col & R[b + 1])]);
}
fn r_light_q(light: i32) -> i32 { return clamp((light >> 4u) + rv_extra, 0, 15); }
// light table for walls and objects (q = light step, j = scale >> 12, at most 47)
fn r_scalelight(q: i32, j: i32) -> i32 {
  if (rv_fixed >= 0) { return rv_fixed; }
  return clamp(60 - 4 * q - (160 * j) / rv_V, 0, 31);
}
fn r_wall_q(seg: i32) -> i32 {
  let s = segs[seg]; let a = vertexes[s.v1]; let b = vertexes[s.v2];
  var q = (sectors[s.frontsector].lightlevel >> 4u) + rv_extra;
  if (a.y == b.y) { q--; } else if (a.x == b.x) { q++; }
  return clamp(q, 0, 15);
}
fn r_wall_j(scale: i32) -> i32 { return i32(min(bitcast<u32>(scale) >> 12u, 47u)); }
fn r_point_on_side(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) { if (x <= lx) { return select(0, 1, ldy > 0); } return select(0, 1, ldy < 0); }
  if (ldy == 0) { if (y <= ly) { return select(0, 1, ldx < 0); } return select(0, 1, ldx > 0); }
  let dx = x - lx; let dy = y - ly;
  if (((ldy ^ ldx ^ dx ^ dy) & MININT) != 0) { if (((ldy ^ dx) & MININT) != 0) { return 1; } return 0; }
  let left = FixedMul(ldy >> 16u, dx);
  let right = FixedMul(dy, ldx >> 16u);
  if (right < left) { return 0; }
  return 1;
}
fn r_clipv(kind: i32, base: i32, x: i32) -> i32 {
  if (kind == 2) { return rv_H; }
  if (kind == 3) { return -1; }
  return R[RW_OPEN + base + x];
}
fn vp_top(p: i32, x: i32) -> i32 { return RW_VP + p * VPSZ + 9 + x; }
fn vp_bot(p: i32, x: i32) -> i32 { return RW_VP + p * VPSZ + 331 + x; }

// ---------------------------------------------------------------- init (chapter 03 §4)
fn r_find(n0: u32, n1: u32) -> i32 {
  for (var i = min(io.args[29], 16384) - 1; i >= 0; i--) {
    if (bitcast<u32>(R[RN_NAMES + 2 * i]) == n0 && bitcast<u32>(R[RN_NAMES + 2 * i + 1]) == n1) { return i; }
  }
  return -1;
}
fn r_put_byte(b: i32, v: u32) {
  if (b < 0 || b >= RT_COMP_BYTES) { return; }
  let w = RT_COMP + (b >> 2u); let sh = u32(b & 3) * 8u;
  R[w] = bitcast<i32>((bitcast<u32>(R[w]) & ~(255u << sh)) | (v << sh));
}

fn R_Init() {
  let nl = min(io.args[29], 16384);
  for (var i = 0; i < nl; i++) {
    let n = norm_name(dir[i].name0, dir[i].name1);
    R[RN_NAMES + 2 * i] = bitcast<i32>(n.x); R[RN_NAMES + 2 * i + 1] = bitcast<i32>(n.y);
  }
  // fixed names: PLAYPAL COLORMAP F_START F_SKY1 S_START S_END PNAMES TEXTURE1 TEXTURE2
  var nms = array<u32, 18>(
    nm4(80u, 76u, 65u, 89u), nm4(80u, 65u, 76u, 0u), nm4(67u, 79u, 76u, 79u), nm4(82u, 77u, 65u, 80u),
    nm4(70u, 95u, 83u, 84u), nm4(65u, 82u, 84u, 0u), nm4(70u, 95u, 83u, 75u), nm4(89u, 49u, 0u, 0u),
    nm4(83u, 95u, 83u, 84u), nm4(65u, 82u, 84u, 0u), nm4(83u, 95u, 69u, 78u), nm4(68u, 0u, 0u, 0u),
    nm4(80u, 78u, 65u, 77u), nm4(69u, 83u, 0u, 0u), nm4(84u, 69u, 88u, 84u), nm4(85u, 82u, 69u, 49u),
    nm4(84u, 69u, 88u, 84u), nm4(85u, 82u, 69u, 50u));
  var lm = array<i32, 9>();
  for (var k = 0; k < 9; k++) { lm[k] = r_find(nms[2 * k], nms[2 * k + 1]); }
  // light tables and palettes
  if (lm[1] >= 0) { let p = lump_pos(lm[1]); for (var i = 0; i < 34 * 256; i++) { R[RC_CMAP + i] = i32(wad_byte(p + u32(i))); } }
  if (lm[0] >= 0) {
    let p = lump_pos(lm[0]);
    for (var i = 0; i < 14 * 256; i++) { let o = p + u32(i * 3); R[RC_PAL + i] = i32(wad_byte(o) | (wad_byte(o + 1u) << 8u) | (wad_byte(o + 2u) << 16u)); }
  }
  R[RH_FIRSTFLAT] = lm[2] + 1;
  R[RH_SKYFLAT] = lm[3] - (lm[2] + 1);
  R[RH_FUZZPOS] = 0; R[RH_PAL] = 0; R[RH_BLOCKS] = 0; R[RH_SIZEKEY] = -1; R[RH_FRAME] = 0;
  // patch names
  var npn = 0;
  if (lm[6] >= 0) {
    let p = lump_pos(lm[6]);
    npn = clamp(wad_s32(p), 0, 4096);
    for (var i = 0; i < npn; i++) {
      let n = norm_name(wad_u32(p + 4u + u32(i * 8)), wad_u32(p + 8u + u32(i * 8)));
      R[RP_PNAMES + i] = r_find(n.x, n.y);
    }
  }
  // textures; scratch in the openings area: patch count, column offset, lump (-1 put together, -2 none)
  let PC = RW_OPEN; let OF = RW_OPEN + 65536; let LU = RW_OPEN + 131072;
  var nt = 0; var ncol = 0; var comp = 0;
  for (var k = 0; k < 2; k++) {
    let l = lm[7 + k];
    if (l < 0) { continue; }
    let p = lump_pos(l);
    let n = wad_s32(p);
    for (var i = 0; i < n; i++) {
      if (nt >= 4096) { break; }
      let o = p + wad_u32(p + 4u + u32(i * 4));
      let w = max(wad_s16(o + 12u), 0); let h = wad_s16(o + 14u); let np = wad_s16(o + 20u);
      var j = 1; while (j * 2 <= w) { j = j << 1u; }
      if (ncol + w > 262144) { break; }
      for (var x = 0; x < w; x++) { R[PC + x] = 0; R[LU + x] = -2; R[OF + x] = 0; }
      // two passes over the patches: 0 = lookup, 1 = put together
      var csize = 0; let cbase = comp;
      for (var pas = 0; pas < 2; pas++) {
        if (pas == 1) {
          // decide put-together columns; stop at the first column without a patch
          for (var x = 0; x < w; x++) {
            if (R[PC + x] == 0) { break; }
            if (R[PC + x] > 1) { R[LU + x] = -1; R[OF + x] = csize & 0xffff; csize += h; }
          }
          let n8 = (csize + 7) & ~7;
          for (var b = cbase >> 2u; b < ((cbase + n8 + 256) >> 2u); b++) { if (b < RT_COMP_BYTES / 4) { R[RT_COMP + b] = 0; } }
          r_put_byte(cbase + n8, u32(n8 + 40) & 255u); r_put_byte(cbase + n8 + 1, u32(n8 + 40) >> 8u);
          r_put_byte(cbase + n8 + 2, u32(n8 + 40) >> 16u); r_put_byte(cbase + n8 + 16, 1u);
          r_put_byte(cbase + n8 + 20, 0x11u); r_put_byte(cbase + n8 + 21, 0x4Au); r_put_byte(cbase + n8 + 22, 0x1Du);
        }
        for (var pi = 0; pi < np; pi++) {
          let po = o + 22u + u32(pi * 10);
          let ox = wad_s16(po); let oy = wad_s16(po + 2u); let pn = wad_s16(po + 4u);
          if (pn < 0 || pn >= npn) { continue; }
          let pl = R[RP_PNAMES + pn];
          if (pl < 0) { continue; }
          let pp = lump_pos(pl);
          let x2 = min(ox + wad_s16(pp), w);
          for (var x = max(ox, 0); x < x2; x++) {
            let co = wad_s32(pp + 8u + u32((x - ox) * 4));
            if (pas == 0) {
              R[PC + x] = (R[PC + x] + 1) & 255; R[LU + x] = pl; R[OF + x] = (co + 3) & 0xffff;
            } else if (R[LU + x] == -1) {
              // draw the patch column into the cache (strip start is copied, also when clipped at the top)
              var src = pp + bitcast<u32>(co);
              let dst = cbase + R[OF + x];
              for (var g = 0; g < 256; g++) {
                let td = i32(wad_byte(src));
                if (td == 255) { break; }
                let len = i32(wad_byte(src + 1u));
                var cnt = len; var pos = oy + td;
                if (pos < 0) { cnt += pos; pos = 0; }
                if (pos + cnt > h) { cnt = h - pos; }
                for (var q = 0; q < cnt; q++) { r_put_byte(dst + pos + q, wad_byte(src + 3u + u32(q))); }
                src += u32(len + 4);
              }
            }
          }
        }
      }
      let n8 = (csize + 7) & ~7;
      let tb = RT_TEX + nt * 8;
      R[tb] = w; R[tb + 1] = j - 1; R[tb + 2] = h; R[tb + 3] = ncol; R[tb + 4] = cbase; R[tb + 5] = cbase + n8;
      for (var x = 0; x < w; x++) {
        let lu = R[LU + x];
        var a = 0x80000000u | u32(cbase);
        if (lu >= 0) { a = lump_pos(lu) + u32(R[OF + x]); }
        else if (lu == -1) { a = 0x80000000u | u32(cbase + R[OF + x]); }
        R[RT_COLS + ncol + x] = bitcast<i32>(a);
      }
      ncol += w; comp = cbase + n8 + 256; nt++;
    }
  }
  R[RH_NUMTEX] = nt;
  // sprites (chapter 03 §4.5)
  let first = lm[4] + 1; let last = lm[5] - 1;
  let modified = io.args[29] > io.args[30];
  for (var s = 0; s < NUMSPRITES; s++) {
    let base = RS_SPR + s * 262;
    for (var f = 0; f < 29 * 9; f++) { R[base + 1 + f] = -1; }
    var maxf = -1;
    let sn = D[T_SPRNAMES + s];
    if (lm[4] >= 0 && lm[5] >= 0) {
      for (var l = first; l <= last && l < nl; l++) {
        if (R[RN_NAMES + 2 * l] != sn) { continue; }
        let n1 = bitcast<u32>(R[RN_NAMES + 2 * l + 1]);
        for (var m = 0; m < 2; m++) {
          let c = (n1 >> u32(16 * m)) & 0xffffu;
          if (c == 0u) { break; }
          let fr = i32(c & 255u) - 65; let rot = i32(c >> 8u) - 48;
          var lump = l;
          if (m == 0 && modified) { let pl = r_find(bitcast<u32>(sn), n1); if (pl >= 0) { lump = pl; } }
          if (fr < 0 || fr >= 29 || rot < 0 || rot > 8) { continue; }
          maxf = max(maxf, fr);
          let fb = base + 1 + fr * 9;
          if (rot == 0) { R[fb] = 0; for (var r = 0; r < 8; r++) { R[fb + 1 + r] = lump * 2 + m; } }
          else { R[fb] = 1; R[fb + rot] = lump * 2 + m; }
        }
      }
    }
    R[base] = maxf + 1;
  }
}

fn R_SetViewSize(blocks: i32, detail: i32) { R[RH_BLOCKS] = blocks; R[RH_DETAIL] = detail; }

// ---------------------------------------------------------------- the screen in RGBA (chapter 09 §1.3)
fn I_FinishFrame_RGBA() {
  let pal = RC_PAL + clamp(R[RH_PAL], 0, 13) * 256;
  let gm = T_GAMMA + clamp(G.cfg_gamma, 0, 4) * 256;
  for (var i = 0; i < 64000; i++) {
    let c = bitcast<u32>(R[pal + i32(scr[i] & 255u)]);
    let r = u32(D[gm + i32(c & 255u)]) & 0xfcu;
    let g = u32(D[gm + i32((c >> 8u) & 255u)]) & 0xfcu;
    let b = u32(D[gm + i32((c >> 16u) & 255u)]) & 0xfcu;
    scr[320000 + i] = r | (g << 8u) | (b << 16u) | 0xff000000u;
  }
}

// ---------------------------------------------------------------- columns and spans
// mode 0: pixel (frac >> 16) & 127; 1: player colors (no remainder, greens replaced from tr); 2: shadow
fn R_DrawCol(x: i32, yl_in: i32, yh_in: i32, src: u32, texmid: i32, iscale: i32, cmap: i32, mode: i32, tr: i32) {
  var yl = yl_in; var yh = yh_in;
  if (mode == 2) { if (yl == 0) { yl = 1; } if (yh == rv_H - 1) { yh = rv_H - 2; } }
  if (yh < yl || x < 0 || x >= rv_W || yl < 0 || yh >= 200) { return; }
  var pos = (rv_wy + yl) * 320 + rv_wx + (x << u32(rv_ds));
  var frac = texmid + (yl - rv_cy) * iscale;
  let cm = RC_CMAP + cmap * 256;
  for (var y = yl; y <= yh; y++) {
    if (pos >= 63999) { break; }
    if (mode == 2) {
      let bit = (select(0x2de19u, 0xaf21ddb5u, rv_fuzz < 32) >> u32(rv_fuzz & 31)) & 1u;
      let off = select(-320, 320, bit == 1u);
      scr[pos] = u32(R[RC_CMAP + 6 * 256 + i32(scr[pos + off] & 255u)]);
      if (rv_ds == 1) { scr[pos + 1] = u32(R[RC_CMAP + 6 * 256 + i32(scr[pos + 1 + off] & 255u)]); }
      rv_fuzz++; if (rv_fuzz == 50) { rv_fuzz = 0; }
    } else {
      var t = frac >> 16u;
      if (mode == 0) { t = t & 127; }
      var p = i32(r_byte(src + bitcast<u32>(t)));
      if (mode == 1 && p >= 112 && p < 128) { p = tr + p - 112; }
      let c = u32(R[cm + p]);
      scr[pos] = c;
      if (rv_ds == 1) { scr[pos + 1] = c; }
    }
    pos += 320; frac += iscale;
  }
}

var<private> rv_ph: i32; var<private> rv_pq: i32; var<private> rv_pflat: u32;
fn R_MapPlane(y: i32, x1: i32, x2: i32) {
  if (x2 < x1 || x1 < 0 || x2 >= rv_W || y < 0 || y >= rv_H) { return; }
  let distance = FixedMul(rv_ph, R[RW_YSLOPE + y]);
  let length = FixedMul(distance, R[RW_DISTSCALE + x1]);
  let angle = fineidx(rv_ang + bitcast<u32>(R[RW_X2A + x1]));
  let xfrac = rv_x + FixedMul(finecosine(angle), length);
  let yfrac = -rv_y - FixedMul(finesine(angle), length);
  let xstep = FixedMul(distance, rv_bx); let ystep = FixedMul(distance, rv_by);
  var cmap = rv_fixed;
  if (cmap < 0) { cmap = clamp(60 - 4 * rv_pq - 80 / (i32(min(bitcast<u32>(distance) >> 20u, 127u)) + 1), 0, 31); }
  let cm = RC_CMAP + cmap * 256;
  var N = ((bitcast<u32>(xfrac >> 6u) & 0xffffu) << 16u) | (bitcast<u32>(yfrac >> 6u) & 0xffffu);
  let st = ((bitcast<u32>(xstep >> 6u) & 0xffffu) << 16u) | (bitcast<u32>(ystep >> 6u) & 0xffffu);
  var pos = (rv_wy + y) * 320 + rv_wx + (x1 << u32(rv_ds));
  for (var x = x1; x <= x2; x++) {
    let spot = ((N >> 10u) & 63u) * 64u + (N >> 26u);
    let c = u32(R[cm + i32(r_byte(rv_pflat + spot))]);
    scr[pos] = c;
    if (rv_ds == 1) { scr[pos + 1] = c; }
    N += st; pos += 1 << u32(rv_ds);
  }
}

// ---------------------------------------------------------------- view setup (§2, §3)
fn R_SetupView(p: i32) {
  var blocks = R[RH_BLOCKS]; var det = R[RH_DETAIL];
  if (blocks == 0) { blocks = G.cfg_screenblocks; det = G.cfg_detail; }
  blocks = clamp(blocks, 3, 11); det = clamp(det, 0, 1);
  if (blocks == 11) { rv_V = 320; rv_H = 200; } else { rv_V = blocks * 32; rv_H = (blocks * 168 / 10) & ~7; }
  rv_ds = det; rv_W = rv_V >> u32(det);
  rv_cy = rv_H / 2; rv_cx = rv_W / 2; rv_cxf = rv_cx << 16u; rv_cyf = rv_cy << 16u;
  rv_wx = (320 - rv_V) >> 1u; rv_wy = select((168 - rv_H) >> 1u, 0, rv_V == 320);
  let key = blocks * 2 + det;
  if (R[RH_SIZEKEY] != key) {
    R[RH_SIZEKEY] = key;
    let focal = FixedDiv(rv_cxf, finetangent(3072));
    for (var i = 0; i < 4096; i++) {
      let t = finetangent(i);
      var v = 0;
      if (t > 2 * FRACUNIT) { v = -1; } else if (t < -2 * FRACUNIT) { v = rv_W + 1; }
      else { v = clamp((rv_cxf - FixedMul(t, focal) + FRACUNIT - 1) >> 16u, -1, rv_W + 1); }
      R[RW_A2X + i] = v;
    }
    for (var x = 0; x <= rv_W; x++) {
      var i = 0;
      while (i < 4095 && R[RW_A2X + i] > x) { i++; }
      R[RW_X2A + x] = bitcast<i32>((u32(i) << 19u) - ANG90);
    }
    for (var i = 0; i < 4096; i++) {
      if (R[RW_A2X + i] == -1) { R[RW_A2X + i] = 0; } else if (R[RW_A2X + i] == rv_W + 1) { R[RW_A2X + i] = rv_W; }
    }
    for (var i = 0; i < rv_H; i++) {
      let dy = iabs(((i - rv_H / 2) << 16u) + FRACUNIT / 2);
      R[RW_YSLOPE + i] = FixedDiv((rv_V / 2) << 16u, dy);
    }
    for (var i = 0; i < rv_W; i++) {
      R[RW_DISTSCALE + i] = FixedDiv(FRACUNIT, iabs(finecosine(fineidx(bitcast<u32>(R[RW_X2A + i])))));
    }
  }
  rv_clipangle = bitcast<u32>(R[RW_X2A]);
  // the eye
  let pl = G.players[p];
  let m = mo[pl.mo];
  rv_x = m.x; rv_y = m.y; rv_ang = m.angle; rv_z = pl.viewz; rv_extra = pl.extralight;
  rv_sin = finesine(fineidx(rv_ang)); rv_cos = finecosine(fineidx(rv_ang));
  rv_fixed = select(-1, pl.fixedcolormap, pl.fixedcolormap != 0);
  rv_skyflat = R[RH_SKYFLAT]; rv_fuzz = R[RH_FUZZPOS];
  rv_frame = R[RH_FRAME] + 1; R[RH_FRAME] = rv_frame;
  // clear
  R[RW_SOLID] = -0x7fffffff; R[RW_SOLID + 1] = -1; R[RW_SOLID + 2] = rv_W; R[RW_SOLID + 3] = 0x7fffffff; rv_nsolid = 2;
  rv_ndraw = 0; rv_nvp = 0; rv_nopen = 0; rv_nvs = 0;
  for (var i = 0; i < rv_W; i++) { R[RW_FCLIP + i] = rv_H; R[RW_CCLIP + i] = -1; }
  let a = fineidx(rv_ang - ANG90);
  rv_bx = FixedDiv(finecosine(a), rv_cxf);
  rv_by = -FixedDiv(finesine(a), rv_cxf);
}

// ---------------------------------------------------------------- surfaces (§6.1)
fn R_FindPlane(h_in: i32, pic: i32, light_in: i32) -> i32 {
  var h = h_in; var light = light_in;
  if (pic == rv_skyflat) { h = 0; light = 0; }
  for (var i = 0; i < rv_nvp; i++) {
    let b = RW_VP + i * VPSZ;
    if (R[b] == h && R[b + 1] == pic && R[b + 2] == light) { return i; }
  }
  if (rv_nvp >= MAXVISPLANES) { return rv_nvp - 1; }
  let p = rv_nvp; rv_nvp++;
  let b = RW_VP + p * VPSZ;
  R[b] = h; R[b + 1] = pic; R[b + 2] = light; R[b + 3] = 320; R[b + 4] = -1;
  for (var x = 0; x < 322; x++) { R[b + 8 + x] = 255; }
  return p;
}
fn R_CheckPlane(p: i32, start: i32, stop: i32) -> i32 {
  let b = RW_VP + p * VPSZ;
  let minx = R[b + 3]; let maxx = R[b + 4];
  let intrl = max(start, minx); let unionl = min(start, minx);
  let intrh = min(stop, maxx); let unionh = max(stop, maxx);
  var x = intrl;
  for (; x <= intrh; x++) { if (R[vp_top(p, x)] != 255) { break; } }
  if (x > intrh) { R[b + 3] = unionl; R[b + 4] = unionh; return p; }
  if (rv_nvp >= MAXVISPLANES) { return p; }
  let n = rv_nvp; rv_nvp++;
  let nb = RW_VP + n * VPSZ;
  R[nb] = R[b]; R[nb + 1] = R[b + 1]; R[nb + 2] = R[b + 2]; R[nb + 3] = start; R[nb + 4] = stop;
  for (var i = 0; i < 322; i++) { R[nb + 8 + i] = 255; }
  return n;
}

// ---------------------------------------------------------------- wall pieces (§5)
fn R_PointToDist(x: i32, y: i32) -> i32 {
  var dx = iabs(x - rv_x); var dy = iabs(y - rv_y);
  if (dx == 0 && dy == 0) { return 0; }
  if (dy > dx) { let t = dx; dx = dy; dy = t; }
  let angle = (tantoangle(FixedDiv(dy, dx) >> 5u) + ANG90) >> ANGLETOFINESHIFT;
  return FixedDiv(dx, finesine(i32(angle)));
}
fn R_ScaleFromGlobalAngle(visangle: u32, normal: u32, dist: i32) -> i32 {
  let sinea = finesine(fineidx(ANG90 + (visangle - rv_ang)));
  let sineb = finesine(fineidx(ANG90 + (visangle - normal)));
  let num = FixedMul(rv_cxf, sineb) << u32(rv_ds);
  let den = FixedMul(dist, sinea);
  if (den > (num >> 16u)) { return clamp(FixedDiv(num, den), 256, 64 * FRACUNIT); }
  return 64 * FRACUNIT;
}

// one stretch of a wall piece: §5.2-§5.5, §9.1
fn R_StoreWallRange(seg: i32, start: i32, stop: i32, angle1: u32) {
  if (rv_ndraw >= MAXDRAWSEGS) { return; }
  let sg = segs[seg];
  let sd = sides[sg.sidedef];
  let ld = sg.linedef;
  let lflags = lines[ld].flags;
  lines[ld].flags = lflags | ML_MAPPED;
  let fs = sectors[rv_front];
  let hasback = sg.backsector >= 0;
  var bs = fs;
  if (hasback) { bs = sectors[sg.backsector]; }
  let normal = sg.angle + ANG90;
  var offa = bitcast<u32>(iabs(bitcast<i32>(normal - angle1)));
  if (offa > ANG90) { offa = ANG90; }
  let hyp = R_PointToDist(vertexes[sg.v1].x, vertexes[sg.v1].y);
  let dist = FixedMul(hyp, finesine(fineidx(ANG90 - offa)));
  let dsb = RW_DS + rv_ndraw * 16;
  var scale = 0; var scale2 = 0; var scalestep = 0;
  for (var k = 0; k < 2; k++) {
    let xx = select(start, stop, k == 1);
    let s = R_ScaleFromGlobalAngle(rv_ang + bitcast<u32>(R[RW_X2A + xx]), normal, dist);
    if (k == 0) { scale = s; scale2 = s; } else if (stop > start) { scale2 = s; scalestep = (scale2 - scale) / (stop - start); }
  }
  R[dsb] = seg; R[dsb + 1] = start; R[dsb + 2] = stop; R[dsb + 3] = scale; R[dsb + 4] = scale2; R[dsb + 5] = scalestep;
  var worldtop = fs.ceilingheight - rv_z;
  var worldbottom = fs.floorheight - rv_z;
  var midtex = 0; var toptex = 0; var bottex = 0; var masked = false;
  var midmid = 0; var topmid = 0; var botmid = 0;
  var sil = 0; var bsil = 0; var tsil = 0; var topkind = 0; var botkind = 0;
  var maskbase = 0;
  var markfloor = true; var markceil = true;
  var worldhigh = 0; var worldlow = 0;
  if (!hasback) {
    midtex = r_anim(1, sd.midtexture);
    if ((lflags & ML_DONTPEGBOTTOM) != 0) { midmid = fs.floorheight + (R[RT_TEX + sd.midtexture * 8 + 2] << 16u) - rv_z; }
    else { midmid = worldtop; }
    midmid += sd.rowoffset;
    sil = 3; topkind = 2; botkind = 3; bsil = MAXINT; tsil = MININT;
  } else {
    if (fs.floorheight > bs.floorheight) { sil = 1; bsil = fs.floorheight; }
    else if (bs.floorheight > rv_z) { sil = 1; bsil = MAXINT; }
    if (fs.ceilingheight < bs.ceilingheight) { sil |= 2; tsil = fs.ceilingheight; }
    else if (bs.ceilingheight < rv_z) { sil |= 2; tsil = MININT; }
    if (bs.ceilingheight <= fs.floorheight) { botkind = 3; bsil = MAXINT; sil |= 1; }
    if (bs.floorheight >= fs.ceilingheight) { topkind = 2; tsil = MININT; sil |= 2; }
    worldhigh = bs.ceilingheight - rv_z; worldlow = bs.floorheight - rv_z;
    if (fs.ceilingpic == rv_skyflat && bs.ceilingpic == rv_skyflat) { worldtop = worldhigh; }
    markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
    markceil = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
    if (bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight) { markceil = true; markfloor = true; }
    if (worldhigh < worldtop) {
      toptex = r_anim(1, sd.toptexture);
      if ((lflags & ML_DONTPEGTOP) != 0) { topmid = worldtop; }
      else { topmid = bs.ceilingheight + (R[RT_TEX + sd.toptexture * 8 + 2] << 16u) - rv_z; }
    }
    if (worldlow > worldbottom) {
      bottex = r_anim(1, sd.bottomtexture);
      if ((lflags & ML_DONTPEGBOTTOM) != 0) { botmid = worldtop; } else { botmid = worldlow; }
    }
    topmid += sd.rowoffset; botmid += sd.rowoffset;
    if (sd.midtexture != 0) {
      masked = true;
      maskbase = rv_nopen - start;
      rv_nopen += stop + 1 - start;
    }
  }
  let segtex = midtex != 0 || toptex != 0 || bottex != 0 || masked;
  var rw_offset = 0; var centerangle = 0u; var lq = 0;
  if (segtex) {
    var oa = normal - angle1;
    if (oa > ANG180) { oa = 0u - oa; }
    if (oa > ANG90) { oa = ANG90; }
    rw_offset = FixedMul(hyp, finesine(fineidx(oa)));
    if (normal - angle1 < ANG180) { rw_offset = -rw_offset; }
    rw_offset += sd.textureoffset + sg.offset;
    centerangle = ANG90 + rv_ang - normal;
    lq = r_wall_q(seg);
  }
  if (fs.floorheight >= rv_z) { markfloor = false; }
  if (fs.ceilingheight <= rv_z && fs.ceilingpic != rv_skyflat) { markceil = false; }
  worldtop = worldtop >> 4u; worldbottom = worldbottom >> 4u;
  let topstep = -FixedMul(scalestep, worldtop);
  var topfrac = (rv_cyf >> 4u) - FixedMul(worldtop, scale);
  let bottomstep = -FixedMul(scalestep, worldbottom);
  var bottomfrac = (rv_cyf >> 4u) - FixedMul(worldbottom, scale);
  var pixhigh = 0; var pixhighstep = 0; var pixlow = 0; var pixlowstep = 0;
  if (hasback) {
    worldhigh = worldhigh >> 4u; worldlow = worldlow >> 4u;
    if (worldhigh < worldtop) { pixhigh = (rv_cyf >> 4u) - FixedMul(worldhigh, scale); pixhighstep = -FixedMul(scalestep, worldhigh); }
    if (worldlow > worldbottom) { pixlow = (rv_cyf >> 4u) - FixedMul(worldlow, scale); pixlowstep = -FixedMul(scalestep, worldlow); }
  }
  // the ceiling first, then the floor
  for (var k = 1; k >= 0; k--) {
    let mk = select(markfloor, markceil, k == 1);
    if (mk && rv_planes[k] >= 0) { rv_planes[k] = R_CheckPlane(rv_planes[k], start, stop); }
  }
  let fp = rv_planes[0]; let cp = rv_planes[1];
  // the columns (§5.4)
  var rs = scale;
  for (var x = start; x <= stop; x++) {
    let cc = R[RW_CCLIP + x]; let fc = R[RW_FCLIP + x];
    let yl = max((topfrac + 4095) >> 12u, cc + 1);
    if (markceil && cp >= 0) {
      let top = cc + 1; let bottom = min(yl - 1, fc - 1);
      if (top <= bottom) { R[vp_top(cp, x)] = top & 255; R[vp_bot(cp, x)] = bottom & 255; }
    }
    let yh = min(bottomfrac >> 12u, fc - 1);
    if (markfloor && fp >= 0) {
      let top = max(yh + 1, cc + 1); let bottom = fc - 1;
      if (top <= bottom) { R[vp_top(fp, x)] = top & 255; R[vp_bot(fp, x)] = bottom & 255; }
    }
    var texcol = 0; var cmap = 0; var iscale = 0;
    if (segtex) {
      let an = fineidx(centerangle + bitcast<u32>(R[RW_X2A + x]));
      texcol = (rw_offset - FixedMul(finetangent(an), dist)) >> 16u;
      cmap = r_scalelight(lq, r_wall_j(rs));
      iscale = bitcast<i32>(0xffffffffu / bitcast<u32>(rs));
    }
    // up to two texture runs: (tex, first row, last row, texturemid)
    var nd = 0; var dt = array<i32, 2>(); var d1 = array<i32, 2>(); var d2 = array<i32, 2>(); var dm = array<i32, 2>();
    if (midtex != 0) {
      dt[0] = midtex; d1[0] = yl; d2[0] = yh; dm[0] = midmid; nd = 1;
      R[RW_CCLIP + x] = s16(rv_H); R[RW_FCLIP + x] = -1;
    } else {
      var ncc = cc; var nfc = fc;
      if (toptex != 0) {
        let mid = min(pixhigh >> 12u, fc - 1);
        pixhigh += pixhighstep;
        if (mid >= yl) { dt[nd] = toptex; d1[nd] = yl; d2[nd] = mid; dm[nd] = topmid; nd++; ncc = mid; } else { ncc = yl - 1; }
      } else if (markceil) { ncc = yl - 1; }
      if (bottex != 0) {
        let mid = max((pixlow + 4095) >> 12u, ncc + 1);
        pixlow += pixlowstep;
        if (mid <= yh) { dt[nd] = bottex; d1[nd] = mid; d2[nd] = yh; dm[nd] = botmid; nd++; nfc = mid; } else { nfc = yh + 1; }
      } else if (markfloor) { nfc = yh + 1; }
      R[RW_CCLIP + x] = s16(ncc); R[RW_FCLIP + x] = s16(nfc);
      if (masked) { R[RW_OPEN + maskbase + x] = s16(texcol); }
    }
    for (var k = 0; k < nd; k++) {
      if (dt[k] > 0 && dt[k] < R[RH_NUMTEX]) {
        R_DrawCol(x, d1[k], d2[k], r_texcol(dt[k], texcol), dm[k], iscale, cmap, 0, 0);
      }
    }
    rs += scalestep; topfrac += topstep; bottomfrac += bottomstep;
  }
  // limits for objects (§9.1)
  if (((sil & 2) != 0 || masked) && topkind == 0) {
    for (var x = start; x <= stop; x++) { R[RW_OPEN + rv_nopen + x - start] = R[RW_CCLIP + x]; }
    topkind = 1; R[dsb + 12] = rv_nopen - start; rv_nopen += stop + 1 - start;
  }
  if (((sil & 1) != 0 || masked) && botkind == 0) {
    for (var x = start; x <= stop; x++) { R[RW_OPEN + rv_nopen + x - start] = R[RW_FCLIP + x]; }
    botkind = 1; R[dsb + 13] = rv_nopen - start; rv_nopen += stop + 1 - start;
  }
  if (masked && (sil & 2) == 0) { sil |= 2; tsil = MININT; }
  if (masked && (sil & 1) == 0) { sil |= 1; bsil = MAXINT; }
  R[dsb + 6] = sil; R[dsb + 7] = bsil; R[dsb + 8] = tsil; R[dsb + 9] = topkind; R[dsb + 10] = botkind;
  R[dsb + 11] = select(0, 1, masked); R[dsb + 14] = maskbase;
  rv_ndraw++;
}

// closed columns (§5.1 stretches): fills rv_rng with the stretches to draw, returns their number
fn R_ClipWall(first: i32, last: i32, solid: bool) -> i32 {
  var n = 0;
  var start = 0;
  while (R[RW_SOLID + start * 2 + 1] < first - 1) { start++; }
  let sf = R[RW_SOLID + start * 2];
  if (first < sf) {
    if (last < sf - 1) {
      rv_rng[0] = first; rv_rng[1] = last;
      if (solid && rv_nsolid < 120) {
        for (var i = rv_nsolid; i > start; i--) { R[RW_SOLID + i * 2] = R[RW_SOLID + i * 2 - 2]; R[RW_SOLID + i * 2 + 1] = R[RW_SOLID + i * 2 - 1]; }
        R[RW_SOLID + start * 2] = first; R[RW_SOLID + start * 2 + 1] = last; rv_nsolid++;
      }
      return 1;
    }
    rv_rng[0] = first; rv_rng[1] = sf - 1; n = 1;
    if (solid) { R[RW_SOLID + start * 2] = first; }
  }
  if (last <= R[RW_SOLID + start * 2 + 1]) { return n; }
  var next = start;
  while (last >= R[RW_SOLID + next * 2 + 2] - 1) {
    if (n < 78) { rv_rng[2 * n] = R[RW_SOLID + next * 2 + 1] + 1; rv_rng[2 * n + 1] = R[RW_SOLID + next * 2 + 2] - 1; n++; }
    next++;
    if (last <= R[RW_SOLID + next * 2 + 1]) {
      if (solid) { R[RW_SOLID + start * 2 + 1] = R[RW_SOLID + next * 2 + 1]; }
      break;
    }
  }
  if (last > R[RW_SOLID + next * 2 + 1]) {
    rv_rng[2 * n] = R[RW_SOLID + next * 2 + 1] + 1; rv_rng[2 * n + 1] = last; n++;
    if (solid) { R[RW_SOLID + start * 2 + 1] = last; }
  }
  if (solid && next != start) {
    // remove the ranges start + 1 .. next
    var j = start + 1; var i = next + 1;
    for (; i < rv_nsolid; i++) { R[RW_SOLID + j * 2] = R[RW_SOLID + i * 2]; R[RW_SOLID + j * 2 + 1] = R[RW_SOLID + i * 2 + 1]; j++; }
    rv_nsolid = j;
  }
  return n;
}

fn R_AddLine(seg: i32) {
  let sg = segs[seg];
  var angle1 = PointToAngle2(rv_x, rv_y, vertexes[sg.v1].x, vertexes[sg.v1].y);
  var angle2 = PointToAngle2(rv_x, rv_y, vertexes[sg.v2].x, vertexes[sg.v2].y);
  let span = angle1 - angle2;
  if (span >= ANG180) { return; }
  let rw_angle1 = angle1;
  angle1 -= rv_ang; angle2 -= rv_ang;
  var tspan = angle1 + rv_clipangle;
  if (tspan > 2u * rv_clipangle) { tspan -= 2u * rv_clipangle; if (tspan >= span) { return; } angle1 = rv_clipangle; }
  tspan = rv_clipangle - angle2;
  if (tspan > 2u * rv_clipangle) { tspan -= 2u * rv_clipangle; if (tspan >= span) { return; } angle2 = 0u - rv_clipangle; }
  let x1 = R[RW_A2X + fineidx(angle1 + ANG90)];
  let x2 = R[RW_A2X + fineidx(angle2 + ANG90)];
  if (x1 == x2) { return; }
  let fs = sectors[rv_front];
  var solid = sg.backsector < 0;
  if (!solid) {
    let bs = sectors[sg.backsector];
    if (bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight) { solid = true; }
    else if (bs.ceilingheight == fs.ceilingheight && bs.floorheight == fs.floorheight &&
             bs.ceilingpic == fs.ceilingpic && bs.floorpic == fs.floorpic && bs.lightlevel == fs.lightlevel &&
             sides[sg.sidedef].midtexture == 0) { return; }
  }
  let n = R_ClipWall(x1, x2 - 1, solid);
  for (var i = 0; i < n; i++) { R_StoreWallRange(seg, rv_rng[2 * i], rv_rng[2 * i + 1], rw_angle1); }
}

// ---------------------------------------------------------------- objects (§8)
fn r_sprite_lump(sprite: i32, frame: i32, rot: i32) -> i32 {
  if (sprite < 0 || sprite >= NUMSPRITES) { return -1; }
  let b = RS_SPR + sprite * 262;
  let f = frame & 0x7fff;
  if (f >= R[b]) { return -1; }
  let fb = b + 1 + f * 9;
  if (R[fb] == 1) { return R[fb + 1 + rot]; }
  return R[fb + 1];
}

fn R_ProjectSprite(t: i32, lq: i32) {
  let th = mo[t];
  let tr_x = th.x - rv_x; let tr_y = th.y - rv_y;
  let tz = FixedMul(tr_x, rv_cos) + FixedMul(tr_y, rv_sin);
  if (tz < 4 * FRACUNIT) { return; }
  let xscale = FixedDiv(rv_cxf, tz);
  var tx = -(FixedMul(tr_y, rv_cos) - FixedMul(tr_x, rv_sin));
  if (iabs(tx) > (tz << 2u)) { return; }
  let rot = i32((PointToAngle2(rv_x, rv_y, th.x, th.y) - th.angle + 0x90000000u) >> 29u);
  let lf = r_sprite_lump(th.sprite, th.frame, rot);
  if (lf < 0) { return; }
  let lump = lf >> 1u; let flip = (lf & 1) != 0;
  let pp = lump_pos(lump);
  let width = wad_s16(pp) << 16u;
  tx -= wad_s16(pp + 4u) << 16u;
  let x1 = (rv_cxf + FixedMul(tx, xscale)) >> 16u;
  if (x1 > rv_W) { return; }
  tx += width;
  let x2 = ((rv_cxf + FixedMul(tx, xscale)) >> 16u) - 1;
  if (x2 < 0) { return; }
  if (rv_nvs >= MAXVISSPRITES) { return; }
  let vb = RW_VS + rv_nvs * 16; rv_nvs++;
  let gzt = th.z + (wad_s16(pp + 6u) << 16u);
  let vx1 = max(x1, 0);
  let iscale = FixedDiv(FRACUNIT, xscale);
  var startfrac = 0; var xiscale = iscale;
  if (flip) { startfrac = width - 1; xiscale = -iscale; }
  if (vx1 > x1) { startfrac += xiscale * (vx1 - x1); }
  var cmap = 0;
  if ((th.flags & MF_SHADOWED) != 0) { cmap = -1; }
  else if (rv_fixed >= 0) { cmap = rv_fixed; }
  else if ((th.frame & 0x8000) != 0) { cmap = 0; }
  else { cmap = r_scalelight(lq, min(xscale >> u32(12 - rv_ds), 47)); }
  R[vb] = vx1; R[vb + 1] = min(x2, rv_W - 1); R[vb + 2] = th.x; R[vb + 3] = th.y; R[vb + 4] = th.z; R[vb + 5] = gzt;
  R[vb + 6] = startfrac; R[vb + 7] = xscale << u32(rv_ds); R[vb + 8] = xiscale; R[vb + 9] = gzt - rv_z;
  R[vb + 10] = lump; R[vb + 11] = cmap; R[vb + 12] = th.flags;
}

// the weapon pictures go to vissprites 128 and 129 (lump -1: none)
fn R_ProjectPSprites(p: i32) {
  let pl = G.players[p];
  let lq = r_light_q(sectors[subsectors[mo[pl.mo].subsector].sector].lightlevel);
  let pscale = (FRACUNIT * rv_W) / 320; let piscale = (FRACUNIT * 320) / rv_W;
  for (var i = 0; i < 2; i++) {
    let vb = RW_VS + (128 + i) * 16;
    R[vb + 10] = -1;
    let ps = pl.psp[i];
    if (ps.state == 0) { continue; }
    let lf = r_sprite_lump(st_sprite(ps.state), st_frame(ps.state), 0);
    if (lf < 0) { continue; }
    let lump = lf >> 1u; let flip = (lf & 1) != 0;
    let pp = lump_pos(lump);
    let width = wad_s16(pp) << 16u;
    var tx = ps.sx - 160 * FRACUNIT - (wad_s16(pp + 4u) << 16u);
    let x1 = (rv_cxf + FixedMul(tx, pscale)) >> 16u;
    if (x1 > rv_W) { continue; }
    tx += width;
    let x2 = ((rv_cxf + FixedMul(tx, pscale)) >> 16u) - 1;
    if (x2 < 0) { continue; }
    let vx1 = max(x1, 0);
    var startfrac = 0; var xiscale = piscale;
    if (flip) { xiscale = -piscale; startfrac = width - 1; }
    if (vx1 > x1) { startfrac += xiscale * (vx1 - x1); }
    let inv = pl.powers[pw_invisibility];
    var cmap = 0;
    if (inv > 4 * 32 || (inv & 8) != 0) { cmap = -1; }
    else if (rv_fixed >= 0) { cmap = rv_fixed; }
    else if ((st_frame(ps.state) & 0x8000) != 0) { cmap = 0; }
    else { cmap = r_scalelight(lq, 47); }
    R[vb] = vx1; R[vb + 1] = min(x2, rv_W - 1);
    R[vb + 6] = startfrac; R[vb + 7] = pscale << u32(rv_ds); R[vb + 8] = xiscale;
    R[vb + 9] = 100 * FRACUNIT + FRACUNIT / 2 - (ps.sy - (wad_s16(pp + 6u) << 16u));
    R[vb + 10] = lump; R[vb + 11] = cmap; R[vb + 12] = 0;
  }
}

// ---------------------------------------------------------------- the way through the level (§5.1)
fn R_CheckBBox(node: i32, side: i32) -> bool {
  let nd = nodes[node];
  let o = side * 4;
  let top = nd.bbox[o]; let bottom = nd.bbox[o + 1]; let left = nd.bbox[o + 2]; let right = nd.bbox[o + 3];
  var boxx = 2; if (rv_x <= left) { boxx = 0; } else if (rv_x < right) { boxx = 1; }
  var boxy = 2; if (rv_y >= top) { boxy = 0; } else if (rv_y > bottom) { boxy = 1; }
  let boxpos = (boxy << 2u) + boxx;
  if (boxpos == 5) { return true; }
  // corners (x1, y1, x2, y2) as bbox indices, 2 bits each
  var ck = array<u32, 11>(0x63u, 0x23u, 0x27u, 0u, 0x62u, 0u, 0x37u, 0u, 0x72u, 0x76u, 0x36u);
  let c = ck[boxpos];
  let bb = array<i32, 4>(top, bottom, left, right);
  var angle1 = PointToAngle2(rv_x, rv_y, bb[c & 3u], bb[(c >> 2u) & 3u]) - rv_ang;
  var angle2 = PointToAngle2(rv_x, rv_y, bb[(c >> 4u) & 3u], bb[(c >> 6u) & 3u]) - rv_ang;
  let span = angle1 - angle2;
  if (span >= ANG180) { return true; }
  var tspan = angle1 + rv_clipangle;
  if (tspan > 2u * rv_clipangle) { tspan -= 2u * rv_clipangle; if (tspan >= span) { return false; } angle1 = rv_clipangle; }
  tspan = rv_clipangle - angle2;
  if (tspan > 2u * rv_clipangle) { tspan -= 2u * rv_clipangle; if (tspan >= span) { return false; } angle2 = 0u - rv_clipangle; }
  let sx1 = R[RW_A2X + fineidx(angle1 + ANG90)];
  var sx2 = R[RW_A2X + fineidx(angle2 + ANG90)];
  if (sx1 == sx2) { return false; }
  sx2--;
  var s = 0;
  while (R[RW_SOLID + s * 2 + 1] < sx2) { s++; }
  if (sx1 >= R[RW_SOLID + s * 2] && sx2 <= R[RW_SOLID + s * 2 + 1]) { return false; }
  return true;
}

var<private> rv_stk_n: array<i32, 256>;
var<private> rv_stk_c: array<i32, 256>;
fn R_RenderBSP() {
  rv_stk_n[0] = select(G.numnodes - 1, RNF_SUB, G.numnodes == 0); rv_stk_c[0] = -1;
  var sp = 1;
  while (sp > 0) {
    sp--;
    let n = rv_stk_n[sp]; let c = rv_stk_c[sp];
    if (c >= 0) { if (!R_CheckBBox(c >> 1u, c & 1)) { continue; } }
    if ((n & RNF_SUB) == 0) {
      let nd = nodes[n];
      let side = r_point_on_side(rv_x, rv_y, nd.x, nd.y, nd.dx, nd.dy);
      if (sp > 250) { continue; }
      rv_stk_n[sp] = nd.children[side ^ 1]; rv_stk_c[sp] = n * 2 + (side ^ 1); sp++;
      rv_stk_n[sp] = nd.children[side]; rv_stk_c[sp] = -1; sp++;
      continue;
    }
    // a subsector
    let sub = subsectors[n & ~RNF_SUB];
    rv_front = sub.sector;
    let fs = sectors[rv_front];
    rv_planes[0] = -1; rv_planes[1] = -1;
    for (var k = 0; k < 2; k++) {
      let ceil = k == 1;
      let h = select(fs.floorheight, fs.ceilingheight, ceil);
      let pic = select(fs.floorpic, fs.ceilingpic, ceil);
      let vis = select(h < rv_z, h > rv_z || pic == rv_skyflat, ceil);
      if (vis) { rv_planes[k] = R_FindPlane(h, pic, fs.lightlevel); }
    }
    // the sector's objects, once per picture
    if (R[RW_SECMARK + rv_front] != rv_frame) {
      R[RW_SECMARK + rv_front] = rv_frame;
      let lq = r_light_q(fs.lightlevel);
      var t = fs.thinglist; var guard = 0;
      while (t >= 0 && guard < 4096) {
        if (mo[t].removed == 0) { R_ProjectSprite(t, lq); }
        t = mo[t].snext; guard++;
      }
    }
    for (var i = 0; i < sub.numlines; i++) { R_AddLine(sub.firstline + i); }
  }
}

// ---------------------------------------------------------------- drawing the surfaces (§6)
fn R_DrawPlanes() {
  for (var p = 0; p < rv_nvp; p++) {
    let b = RW_VP + p * VPSZ;
    let minx = R[b + 3]; let maxx = R[b + 4];
    if (minx > maxx) { continue; }
    let pic = R[b + 1];
    if (pic == rv_skyflat) {
      let st = G.skytexture;
      if (st <= 0 || st >= R[RH_NUMTEX]) { continue; }
      let iscale = ((FRACUNIT * 320) / rv_W) >> u32(rv_ds);
      for (var x = minx; x <= maxx; x++) {
        let yl = R[vp_top(p, x)]; let yh = R[vp_bot(p, x)];
        if (yl <= yh) {
          let col = i32((rv_ang + bitcast<u32>(R[RW_X2A + x])) >> 22u);
          R_DrawCol(x, yl, yh, r_texcol(st, col), 100 * FRACUNIT, iscale, 0, 0, 0);
        }
      }
      continue;
    }
    let lump = R[RH_FIRSTFLAT] + r_anim(0, pic);
    rv_pflat = select(0xffffffffu - 4096u, lump_pos(lump), lump >= 0 && lump < io.args[29]);
    rv_ph = iabs(R[b] - rv_z);
    rv_pq = r_light_q(R[b + 2]);
    R[vp_top(p, maxx + 1)] = 255; R[vp_top(p, minx - 1)] = 255;
    for (var x = minx; x <= maxx + 1; x++) {
      let t1 = R[vp_top(p, x - 1)]; let b1 = R[vp_bot(p, x - 1)];
      var t2 = R[vp_top(p, x)]; var b2 = R[vp_bot(p, x)];
      var a = t1; var bb = b1;
      loop {
        var row = -1;
        if (a < t2 && a <= bb) { row = a; a++; }
        else if (bb > b2 && bb >= a) { row = bb; bb--; }
        else { break; }
        R_MapPlane(row, R[RW_SPANSTART + row], x - 1);
      }
      while (t2 < a && t2 <= b2) { R[RW_SPANSTART + t2] = x; t2++; }
      while (b2 > bb && b2 >= t2) { R[RW_SPANSTART + b2] = x; b2--; }
    }
  }
}

// ---------------------------------------------------------------- objects, walls with holes, weapon (§9, §10, §11)
// kind 0: wall with holes, index = drawseg; kind 1: object (clip arrays CLIPT/CLIPB); kind 2: weapon
fn R_DrawMaskedRange(kind: i32, idx: i32, x1: i32, x2: i32) {
  var texmid = 0; var spryscale = 0; var scalestep = 0; var cmap = 0; var mode = 0; var tr = 0;
  var tex = 0; var lq = 0; var frac = 0; var xiscale = 0; var pp = 0u; var pw = 0;
  var tk = 0; var bk = 0; var tb = 0; var bb = 0; var mb = 0;
  var cstart = 0u; var cend = 0u;
  if (kind == 0) {
    let db = RW_DS + idx * 16;
    let sg = segs[R[db]];
    let fs = sectors[sg.frontsector]; let bs = sectors[max(sg.backsector, 0)];
    let sd = sides[sg.sidedef];
    tex = r_anim(1, sd.midtexture);
    if (tex <= 0 || tex >= R[RH_NUMTEX]) { return; }
    lq = r_wall_q(R[db]);
    scalestep = R[db + 5];
    spryscale = R[db + 3] + (x1 - R[db + 1]) * scalestep;
    tk = R[db + 9]; bk = R[db + 10]; tb = R[db + 12]; bb = R[db + 13]; mb = R[db + 14];
    if ((lines[sg.linedef].flags & ML_DONTPEGBOTTOM) != 0) {
      texmid = max(fs.floorheight, bs.floorheight) + (R[RT_TEX + tex * 8 + 2] << 16u) - rv_z;
    } else {
      texmid = min(fs.ceilingheight, bs.ceilingheight) - rv_z;
    }
    texmid += sd.rowoffset;
    cstart = 0x80000000u | u32(R[RT_TEX + tex * 8 + 4]); cend = 0x80000000u | u32(R[RT_TEX + tex * 8 + 5]);
  } else {
    let vb = RW_VS + idx * 16;
    cmap = R[vb + 11];
    let fl = R[vb + 12];
    let cv = (fl & MF_COLOR) >> 26u;
    if (cmap < 0) { mode = 2; } else if (cv != 0) { mode = 1; tr = 128 - 32 * cv; }
    texmid = R[vb + 9]; spryscale = R[vb + 7]; frac = R[vb + 6]; xiscale = R[vb + 8];
    pp = lump_pos(R[vb + 10]); pw = wad_s16(pp);
    tk = select(4, 3, kind == 2); bk = select(5, 2, kind == 2);
  }
  for (var x = x1; x <= x2; x++) {
    var col = 0u; var iscale = 0; var draw = true;
    var ctop = 0; var cbot = 0;
    if (kind == 0) {
      let mc = R[RW_OPEN + mb + x];
      if (mc == 32767) { draw = false; }
      else {
        cmap = r_scalelight(lq, r_wall_j(spryscale));
        iscale = bitcast<i32>(0xffffffffu / bitcast<u32>(spryscale));
        col = r_texcol(tex, mc) - 3u;
        R[RW_OPEN + mb + x] = 32767;
        if ((col & 0x80000000u) != 0u && col + 3u == cstart) { draw = false; }
      }
    } else {
      let tc = frac >> 16u;
      if (tc < 0 || tc >= pw) { draw = false; }
      else { col = pp + wad_u32(pp + 8u + u32(tc * 4)); }
      iscale = iabs(xiscale) >> u32(rv_ds);
    }
    if (tk == 4) { ctop = R[RW_CLIPT + x]; } else { ctop = r_clipv(tk, tb, x); }
    if (bk == 5) { cbot = R[RW_CLIPB + x]; } else { cbot = r_clipv(bk, bb, x); }
    if (draw) {
      // strips of the column (§8.3)
      let topscreen0 = rv_cyf - FixedMul(texmid, spryscale);
      for (var g = 0; g < 256; g++) {
        if ((col & 0x80000000u) != 0u && col >= cend) { break; }
        let td = i32(r_byte(col));
        if (td == 255) { break; }
        let len = i32(r_byte(col + 1u));
        let topscreen = topscreen0 + spryscale * td;
        let bottomscreen = topscreen + spryscale * len;
        let yl = max((topscreen + FRACUNIT - 1) >> 16u, ctop + 1);
        let yh = min((bottomscreen - 1) >> 16u, cbot - 1);
        if (yl <= yh) { R_DrawCol(x, yl, yh, col + 3u, texmid - (td << 16u), iscale, cmap, mode, tr); }
        col += u32(len + 4);
      }
    }
    spryscale += scalestep; frac += xiscale;
  }
}

fn R_DrawMasked() {
  // sort objects by scale, smallest first, stable
  let n = rv_nvs;
  for (var i = 0; i < n; i++) { R[RW_VSORT + i] = i; }
  for (var i = 0; i < n; i++) {
    var best = i;
    for (var j = i + 1; j < n; j++) { if (R[RW_VS + R[RW_VSORT + j] * 16 + 7] < R[RW_VS + R[RW_VSORT + best] * 16 + 7]) { best = j; } }
    let t = R[RW_VSORT + best];
    for (var j = best; j > i; j--) { R[RW_VSORT + j] = R[RW_VSORT + j - 1]; }
    R[RW_VSORT + i] = t;
  }
  for (var it = 0; it < n + 3; it++) {
    var nq = 0;
    if (it < n) {
      let v = R[RW_VSORT + it];
      let vb = RW_VS + v * 16;
      let sx1 = R[vb]; let sx2 = R[vb + 1]; let vscale = R[vb + 7]; let gz = R[vb + 4]; let gzt = R[vb + 5];
      for (var x = sx1; x <= sx2; x++) { R[RW_CLIPB + x] = -2; R[RW_CLIPT + x] = -2; }
      for (var d = rv_ndraw - 1; d >= 0; d--) {
        let db = RW_DS + d * 16;
        let dx1 = R[db + 1]; let dx2 = R[db + 2];
        if (dx1 > sx2 || dx2 < sx1 || (R[db + 6] == 0 && R[db + 11] == 0)) { continue; }
        let r1 = max(dx1, sx1); let r2 = min(dx2, sx2);
        let lowscale = min(R[db + 3], R[db + 4]); let scale = max(R[db + 3], R[db + 4]);
        var behind = scale < vscale;
        if (!behind && lowscale < vscale) {
          let sg = segs[R[db]]; let a = vertexes[sg.v1]; let b = vertexes[sg.v2];
          behind = r_point_on_side(R[vb + 2], R[vb + 3], a.x, a.y, b.x - a.x, b.y - a.y) == 0;
        }
        if (behind) {
          if (R[db + 11] != 0 && nq < 256) { let q = RW_MQ + nq * 4; R[q] = 0; R[q + 1] = d; R[q + 2] = r1; R[q + 3] = r2; nq++; }
          continue;
        }
        var sil = R[db + 6];
        if (gz >= R[db + 7]) { sil &= ~1; }
        if (gzt <= R[db + 8]) { sil &= ~2; }
        if (sil == 0) { continue; }
        for (var x = r1; x <= r2; x++) {
          if ((sil & 1) != 0 && R[RW_CLIPB + x] == -2) { R[RW_CLIPB + x] = r_clipv(R[db + 10], R[db + 13], x); }
          if ((sil & 2) != 0 && R[RW_CLIPT + x] == -2) { R[RW_CLIPT + x] = r_clipv(R[db + 9], R[db + 12], x); }
        }
      }
      for (var x = sx1; x <= sx2; x++) {
        if (R[RW_CLIPB + x] == -2) { R[RW_CLIPB + x] = rv_H; }
        if (R[RW_CLIPT + x] == -2) { R[RW_CLIPT + x] = -1; }
      }
      let q = RW_MQ + nq * 4; R[q] = 1; R[q + 1] = v; R[q + 2] = sx1; R[q + 3] = sx2; nq++;
    } else if (it == n) {
      for (var d = rv_ndraw - 1; d >= 0; d--) {
        let db = RW_DS + d * 16;
        if (R[db + 11] != 0 && nq < 256) { let q = RW_MQ + nq * 4; R[q] = 0; R[q + 1] = d; R[q + 2] = R[db + 1]; R[q + 3] = R[db + 2]; nq++; }
      }
    } else {
      let v = 128 + it - n - 1;
      let vb = RW_VS + v * 16;
      if (R[vb + 10] >= 0) { let q = RW_MQ; R[q] = 2; R[q + 1] = v; R[q + 2] = R[vb]; R[q + 3] = R[vb + 1]; nq = 1; }
    }
    for (var k = 0; k < nq; k++) {
      let q = RW_MQ + k * 4;
      R_DrawMaskedRange(R[q], R[q + 1], R[q + 2], R[q + 3]);
    }
  }
}

// ---------------------------------------------------------------- the whole view (§13 steps 2-6)
fn R_RenderPlayerView(p: i32) {
  let pl = G.players[p];
  if (pl.mo < 0) { return; }
  R_SetupView(p);
  R_RenderBSP();
  R_DrawPlanes();
  R_ProjectPSprites(p);
  R_DrawMasked();
  R[RH_FUZZPOS] = rv_fuzz;
}
