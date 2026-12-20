// r_prep.wgsl — R_SetupFrame and the per-size tables (spec 09 §2, §3, §6.2). 4096 threads. GPLv2.

fn r_x_of(i: i32, W: i32, cxf: i32, focal: i32) -> i32 {
  let t = finetangent(i);
  if (t > 131072) { return 0; }
  if (t < -131072) { return W; }
  let v = (cxf - fixmul(t, focal) + 65535) >> 16u;
  return clamp(v, 0, W);
}

@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) gid3: vec3<u32>) {
  let gid = i32(gid3.x);
  let win = r_window();
  let d = r_detail();
  let V = win.z; let H = win.w; let W = V >> u32(d);
  let cx = W / 2; let cy = H / 2;
  let cxf = cx << 16u;
  let focal = fixdiv(cxf, finetangent(3072));
  let p = gs.g.displayplayer;
  let mo = gs.players[p].mo;
  var act = r_view_active() && mo >= 0 && W > 0 && W <= 320 && H > 0 && H <= 200;
  if (gid == 0) {
    rs.fr.on_ = select(0, 1, act);
  }
  if (!act) { return; }
  let viewangle = gs.mobjs[mo].angle;
  if (gid == 0) {
    let fr = &rs.fr;
    (*fr).player = p;
    (*fr).viewx = gs.mobjs[mo].x; (*fr).viewy = gs.mobjs[mo].y; (*fr).viewz = gs.players[p].viewz;
    (*fr).viewangle = viewangle;
    (*fr).viewsin = finesine(ang_fine(viewangle)); (*fr).viewcos = finecosine(ang_fine(viewangle));
    (*fr).extralight = gs.players[p].extralight;
    (*fr).fixedcm = gs.players[p].fixedcolormap;
    (*fr).V = V; (*fr).W = W; (*fr).H = H; (*fr).d = d; (*fr).vx = win.x; (*fr).vy = win.y;
    (*fr).centerx = cx; (*fr).centery = cy; (*fr).centerxfrac = cxf; (*fr).centeryfrac = cy << 16u;
    let a = ang_fine(viewangle - ANG90);
    (*fr).basexscale = fixdiv(finecosine(a), cxf);
    (*fr).baseyscale = -fixdiv(finesine(a), cxf);
    (*fr).pspritescale = (65536 * W) / 320;
    (*fr).pspriteiscale = (65536 * 320) / W;
    (*fr).skytex = gs.g.skytexture; (*fr).skyflat = hdr(H_SKYFLAT);
    (*fr).ndrawsegs = 0; (*fr).nplanes = 0; (*fr).nvis = 0; (*fr).ncols = 0; (*fr).nopen = 0;
  }
  if (gid < 4096) { rs.vatox[gid] = r_x_of(gid, W, cxf, focal); }
  if (gid <= W) {
    // smallest index whose column is at most gid (the columns fall with the index)
    var lo = 0; var hi = 4095;
    for (var g = 0; g < 13; g++) {
      if (lo >= hi) { break; }
      let mid = (lo + hi) >> 1u;
      if (r_x_of(mid, W, cxf, focal) <= gid) { hi = mid; } else { lo = mid + 1; }
    }
    let ang = (u32(lo) << 19u) - ANG90;
    rs.xtoang[gid] = ang;
    if (gid == 0) { rs.fr.clipangle = ang; }
    if (gid < W) {
      rs.distscale[gid] = fixdiv(65536, iabs(finecosine(ang_fine(ang))));
    }
  }
  if (gid < H) {
    let dy = iabs(((gid - cy) << 16u) + 32768);
    rs.yslope[gid] = fixdiv((V / 2) << 16u, dy);
  }
  if (gid < 2560) { atomicStore(&rs.colmask[gid], 0u); }
}
