// r_masked.wgsl — objects, walls with holes and the weapon (spec 09 §8-12). One thread per view column:
// everything drawn here stays inside its column, so each thread follows the original order for its column.
// prm.mode 0: count the shadow rows of each shadowed object per column (for the shadow pattern, §12.1);
// prm.mode 1: draw. GPLv2.

var<private> drawn: array<u32, 8>;

fn r_masked_col(d: i32, x: i32) {
  let ds = &rs.ds[d];
  let i = x - (*ds).x1;
  let c = rs.cols[(*ds).base + i];
  let texcol = sext16(c.z);
  if (texcol == 32767) { return; }
  let tex = (*ds).masked;
  let scale = (*ds).scale1 + i * (*ds).scalestep;
  var cm = rs.fr.fixedcm;
  if (cm == 0) { cm = r_scalelight((*ds).masklight, i32(min(u32(scale) >> 12u, 47u)), rs.fr.V); }
  let sprtopscreen = rs.fr.centeryfrac - fixmul((*ds).maskmid, scale);
  let iscale = i32(0xffffffffu / u32(scale));
  let addr = r_tex_col(tex, texcol);
  var colend = 0;
  if (r_tex_col_comp(tex, texcol) != 0) {
    let th = hdr(H_TEXTURES) + 8 * tex;
    if (addr == tab[th + 4]) { return; }
    colend = tab[th + 5];
  }
  var ctop = r_lo(c.w); var cbot = r_hi(c.w);
  if ((*ds).topfix != 0) { ctop = rs.fr.H; }
  if ((*ds).botfix != 0) { cbot = -1; }
  r_draw_strips(x, addr - 3, colend, sprtopscreen, scale, iscale, (*ds).maskmid, ctop, cbot, 0, cm, 0, 0);
}

fn r_vis_col(s: i32, x: i32, ctop: i32, cbot: i32, count: bool) -> i32 {
  let v = &rs.vis[s];
  let frac = (*v).startfrac + (x - (*v).x1) * (*v).xiscale;
  let tc = frac >> 16u;
  let pofs = (*v).pofs;
  if (tc < 0 || tc >= ws16(pofs)) { fatal(330, tc, s); return 0; }
  let col = pofs + ws32(pofs + 8 + 4 * tc);
  let iscale = iabs((*v).xiscale) >> u32(rs.fr.d);
  let sprtopscreen = rs.fr.centeryfrac - fixmul((*v).texturemid, (*v).scale);
  var mode = 0; var fuzz = 0;
  if ((*v).cm < 0) {
    if (count) { mode = 3; } else { mode = 2; fuzz = rs.fstart[s * 320 + x]; }
  } else if ((*v).trans != 0) { mode = 1; }
  return r_draw_strips(x, col, 0, sprtopscreen, (*v).scale, iscale, (*v).texturemid, ctop, cbot, mode, (*v).cm, (*v).trans, fuzz);
}

// limits of object s in column x from the stretches (spec 09 §9.2); draws walls with holes behind it
fn r_sprite_clip(s: i32, x: i32, draw: bool) -> vec2<i32> {
  let v = &rs.vis[s];
  var ctop = -2; var cbot = -2;
  let H = rs.fr.H;
  for (var w = 7; w >= 0; w--) {
    var bits = atomicLoad(&rs.colmask[x * 8 + w]);
    for (var g = 0; g < 32; g++) {
      if (bits == 0u) { break; }
      let b = 31 - i32(countLeadingZeros(bits));
      bits = bits & ~(1u << u32(b));
      let d = w * 32 + b;
      let ds = &rs.ds[d];
      var lowscale = (*ds).scale1; var scale = (*ds).scale2;
      if ((*ds).scale1 > (*ds).scale2) { lowscale = (*ds).scale2; scale = (*ds).scale1; }
      var behind = scale < (*v).scale;
      if (!behind && lowscale < (*v).scale) {
        let sg = &lvl.segs[(*ds).seg];
        behind = r_point_on_side((*v).gx, (*v).gy, (*sg).v1x, (*sg).v1y, (*sg).v2x - (*sg).v1x, (*sg).v2y - (*sg).v1y) == 0;
      }
      if (behind) {
        if (draw && (*ds).pad != 0 && ((drawn[w] >> u32(b)) & 1u) == 0u) {
          drawn[w] = drawn[w] | (1u << u32(b));
          r_masked_col(d, x);
        }
        continue;
      }
      var sil = (*ds).sil;
      if ((*v).gz >= (*ds).bsil) { sil = sil & ~1; }
      if ((*v).gzt <= (*ds).tsil) { sil = sil & ~2; }
      if ((sil & 3) == 0) { continue; }
      let c = rs.cols[(*ds).base + x - (*ds).x1];
      if ((sil & 1) != 0 && cbot == -2) { cbot = select(r_hi(c.w), -1, (*ds).botfix != 0); }
      if ((sil & 2) != 0 && ctop == -2) { ctop = select(r_lo(c.w), H, (*ds).topfix != 0); }
    }
  }
  if (cbot == -2) { cbot = H; }
  if (ctop == -2) { ctop = -1; }
  return vec2<i32>(ctop, cbot);
}

@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  if (rs.fr.on_ == 0) { return; }
  let x = i32(gid.x);
  if (x >= rs.fr.W) { return; }
  let nvis = rs.fr.nvis;
  let H = rs.fr.H;
  if (prm.mode == 0) {
    for (var s = 0; s < nvis; s++) {
      if (rs.vis[s].cm >= 0 || x < rs.vis[s].x1 || x > rs.vis[s].x2) { continue; }
      let cl = r_sprite_clip(s, x, false);
      rs.fcnt[s * 320 + x] = r_vis_col(s, x, cl.x, cl.y, true);
    }
    for (var s = 128; s < 130; s++) {
      if (rs.vis[s].on == 0 || rs.vis[s].cm >= 0 || x < rs.vis[s].x1 || x > rs.vis[s].x2) { continue; }
      rs.fcnt[s * 320 + x] = r_vis_col(s, x, -1, H, true);
    }
    return;
  }
  for (var w = 0; w < 8; w++) { drawn[w] = 0u; }
  for (var r = 0; r < nvis; r++) {
    let s = rs.order[r];
    if (x < rs.vis[s].x1 || x > rs.vis[s].x2) { continue; }
    let cl = r_sprite_clip(s, x, true);
    r_vis_col(s, x, cl.x, cl.y, false);
  }
  // walls with holes that remain, from the last stretch to the first (spec 09 §10)
  for (var w = 7; w >= 0; w--) {
    var bits = atomicLoad(&rs.colmask[x * 8 + w]) & ~drawn[w];
    for (var g = 0; g < 32; g++) {
      if (bits == 0u) { break; }
      let b = 31 - i32(countLeadingZeros(bits));
      bits = bits & ~(1u << u32(b));
      let d = w * 32 + b;
      if (rs.ds[d].pad != 0) { r_masked_col(d, x); }
    }
  }
  // the weapon, then the flash (spec 09 §11)
  for (var s = 128; s < 130; s++) {
    if (rs.vis[s].on == 0 || x < rs.vis[s].x1 || x > rs.vis[s].x2) { continue; }
    r_vis_col(s, x, -1, H, false);
  }
}
