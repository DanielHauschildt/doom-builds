// r_planes.wgsl — floors, ceilings and sky (spec 09 §6). One thread per (view row, surface).
// The surfaces never share a pixel, so their order doesn't matter here. GPLv2.

fn pl_has(p: i32, x: i32, y: i32) -> bool {
  if (((rs.pbits[p * R_PBW + (x >> 5u)] >> u32(x & 31)) & 1u) == 0u) { return false; }
  let tb = rs.ptb[p * 320 + x];
  return y >= i32(tb & 255u) && y <= i32((tb >> 8u) & 255u);
}

@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  if (rs.fr.on_ == 0) { return; }
  let y = i32(gid.x); let p = i32(gid.y);
  if (y >= rs.fr.H || p >= rs.fr.nplanes) { return; }
  let pl = rs.planes[p];
  if (pl.minx > pl.maxx) { return; }
  let minx = max(pl.minx, 0); let maxx = min(pl.maxx, rs.fr.W - 1);
  let va = rs.fr.viewangle;
  if (pl.picnum == rs.fr.skyflat) {
    let iscale = rs.fr.pspriteiscale >> u32(rs.fr.d);
    let row = (((100 << 16u) + (y - rs.fr.centery) * iscale) >> 16u) & 127;
    let tex = rs.fr.skytex;
    for (var x = minx; x <= maxx; x++) {
      if (!pl_has(p, x, y)) { continue; }
      let col = i32((va + rs.xtoang[x]) >> 22u);
      r_put(x, y, r_cmap(0, wbyte(r_tex_col(tex, col) + row)));
    }
    return;
  }
  let flat = tab[hdr(H_FLATS) + gs.flattranslation[pl.picnum]];
  let planeheight = iabs(pl.height - rs.fr.viewz);
  let distance = fixmul(planeheight, rs.yslope[y]);
  let xstep = fixmul(distance, rs.fr.basexscale);
  let ystep = fixmul(distance, rs.fr.baseyscale);
  var cm = rs.fr.fixedcm;
  if (cm == 0) { cm = r_zlight((pl.light >> 4u) + rs.fr.extralight, i32(min(u32(distance) >> 20u, 127u))); }
  let step = (u32(xstep << 10u) & 0xffff0000u) | (u32(ystep >> 6u) & 0xffffu);
  var x = minx;
  for (var g = 0; g < 330; g++) {
    if (x > maxx) { break; }
    if (!pl_has(p, x, y)) { x += 1; continue; }
    // a run starts at x
    let length = fixmul(distance, rs.distscale[x]);
    let angle = ang_fine(va + rs.xtoang[x]);
    let xfrac = rs.fr.viewx + fixmul(finecosine(angle), length);
    let yfrac = -rs.fr.viewy - fixmul(finesine(angle), length);
    var pos = (u32(xfrac << 10u) & 0xffff0000u) | (u32(yfrac >> 6u) & 0xffffu);
    for (var g2 = 0; g2 < 330; g2++) {
      if (x > maxx || !pl_has(p, x, y)) { break; }
      let spot = i32(((pos >> 4u) & 0xfc0u) | (pos >> 26u));
      r_put(x, y, r_cmap(cm, wbyte(flat + spot)));
      pos += step;
      x += 1;
    }
  }
}
