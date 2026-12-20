// r_walls.wgsl — wall textures of the stretches (spec 09 §5.4, §5.5, §7). One thread per (column, stretch). GPLv2.

fn r_wall_rows(x: i32, rng: i32, tex: i32, texcol: i32, texmid: i32, iscale: i32, cm: i32) {
  let y1 = r_lo(rng); let y2 = r_hi(rng);
  if (rng == R_EMPTY || y1 > y2) { return; }
  if (y1 < 0 || y2 >= 200) { fatal(302, y1, y2); }
  let src = r_tex_col(tex, texcol);
  let cy = rs.fr.centery;
  let ya = max(y1, 0); let yb = min(y2, rs.fr.H - 1);
  for (var y = ya; y <= yb; y++) {
    let p = ((texmid + (y - cy) * iscale) >> 16u) & 127;
    r_put(x, y, r_cmap(cm, wbyte(src + p)));
  }
}

@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  if (rs.fr.on_ == 0) { return; }
  let x = i32(gid.x); let d = i32(gid.y);
  if (d >= rs.fr.ndrawsegs) { return; }
  let ds = &rs.ds[d];
  if (x < (*ds).x1 || x > (*ds).x2) { return; }
  if ((*ds).midtex == 0 && (*ds).toptex == 0 && (*ds).bottex == 0) { return; }
  let i = x - (*ds).x1;
  let c = rs.cols[(*ds).base + i];
  let scale = (*ds).scale1 + i * (*ds).scalestep;
  let iscale = i32(0xffffffffu / u32(scale));
  var cm = rs.fr.fixedcm;
  if (cm == 0) { cm = r_scalelight((*ds).light, i32(min(u32(scale) >> 12u, 47u)), rs.fr.V); }
  if ((*ds).midtex != 0) {
    r_wall_rows(x, c.x, (*ds).midtex, c.z, (*ds).midmid, iscale, cm);
    return;
  }
  if ((*ds).toptex != 0) { r_wall_rows(x, c.x, (*ds).toptex, c.z, (*ds).topmid, iscale, cm); }
  if ((*ds).bottex != 0) { r_wall_rows(x, c.y, (*ds).bottex, c.z, (*ds).botmid, iscale, cm); }
}
