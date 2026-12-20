// r_bsp.wgsl — the sequential part of the 3D view (spec 09 §5.1-5.4, §6.1, §8.1-8.2, §9.1, §11, §15).
// One workgroup of 64 threads. Thread 0 walks the tree of splits, clips wall pieces against closed columns,
// keeps surfaces, stretches and vissprites; for each stretch all 64 threads run its columns (rows of walls,
// surfaces and the per-column clip arrays U/L). GPLv2.

const RB_WG: i32 = 32;   // threads of the workgroup
var<workgroup> wcc: array<i32, 320>;            // U: last row covered from above
var<workgroup> wfc: array<i32, 320>;            // L: first row covered from below
var<workgroup> wpb: array<atomic<u32>, 1280>;   // per surface: columns that have rows
var<workgroup> wjob: i32;
var<workgroup> wjp: array<i32, 32>;             // parameters of the stretch to run

// ---- thread 0 state
var<private> vx_: i32; var<private> vy_: i32; var<private> vz_: i32; var<private> va_: u32;
var<private> W_: i32; var<private> H_: i32; var<private> d_: i32; var<private> V_: i32;
var<private> clipangle_: u32; var<private> cyf_: i32; var<private> cxf_: i32;
var<private> extralight_: i32; var<private> fixedcm_: i32; var<private> skyflat_: i32; var<private> stamp_: i32;
var<private> stk: array<i32, 160>; var<private> sp: i32;
var<private> cur_ss: i32; var<private> seg_i: i32; var<private> seg_end: i32;
var<private> in_seg: bool; var<private> s_first: i32; var<private> s_last: i32; var<private> s_scan: i32;
var<private> s_solid: bool; var<private> cur_seg: i32; var<private> rw_angle1: u32;
var<private> frontsector: i32; var<private> floorplane: i32; var<private> ceilingplane: i32;
var<private> closed: array<u32, 11>;
var<private> solidcount: i32;
var<private> nds: i32; var<private> ncols: i32; var<private> nopen: i32; var<private> npl: i32; var<private> nvis: i32;
var<private> pkey: array<vec3<i32>, 128>;

// ---- closed columns (bit set = closed; columns from W on are closed)
fn c_closed(x: i32) -> bool {
  if (x < 0 || x >= 352) { return true; }
  return ((closed[x >> 5u] >> u32(x & 31)) & 1u) != 0u;
}
fn rmask(lo: i32, hi: i32, w: i32) -> u32 {   // bits of word w within [lo, hi]
  let a = max(lo - w * 32, 0); let b = min(hi - w * 32, 31);
  if (a > b) { return 0u; }
  let m_hi = select((2u << u32(b)) - 1u, 0xffffffffu, b == 31);
  return m_hi & ~((1u << u32(a)) - 1u);
}
// first open column in [lo, hi], or -1
fn c_find_open(lo: i32, hi: i32) -> i32 {
  if (lo > hi) { return -1; }
  for (var w = lo >> 5u; w <= (hi >> 5u) && w < 11; w++) {
    let b = ~closed[w] & rmask(lo, hi, w);
    if (b != 0u) { return w * 32 + i32(countTrailingZeros(b)); }
  }
  return -1;
}
// first closed column in [lo, hi], or hi + 1
fn c_find_closed(lo: i32, hi: i32) -> i32 {
  if (lo > hi) { return hi + 1; }
  for (var w = lo >> 5u; w <= (hi >> 5u) && w < 11; w++) {
    let b = closed[w] & rmask(lo, hi, w);
    if (b != 0u) { return w * 32 + i32(countTrailingZeros(b)); }
  }
  return hi + 1;
}
// closing [first, last]: the counter of closed areas (spec 09 §15)
fn c_close(first: i32, last: i32) {
  let a = first - 1; let b = last + 1;
  var n = select(0, 1, c_closed(a));
  for (var w = max(a + 1, 0) >> 5u; w <= (b >> 5u) && w < 11; w++) {
    var prev = 1u;
    if (w > 0) { prev = closed[w - 1] >> 31u; }
    let starts = closed[w] & ~((closed[w] << 1u) | prev);
    n += i32(countOneBits(starts & rmask(a + 1, b, w)));
  }
  if (n == 0) { solidcount += 1; } else if (n >= 2) { solidcount += 2 - n; }
  for (var w = first >> 5u; w <= (last >> 5u) && w < 11; w++) { closed[w] = closed[w] | rmask(first, last, w); }
}

// ---- surfaces (spec 09 §6.1)
fn pl_clear_bits(p: i32) { for (var k = 0; k < R_PBW; k++) { atomicStore(&wpb[p * R_PBW + k], 0u); } }
fn pl_new(h: i32, pic: i32, light: i32, minx: i32, maxx: i32) -> i32 {
  if (npl >= R_MAXVISPLANES) { fatal(310, npl, 0); return -1; }
  let p = npl; npl += 1;
  pkey[p] = vec3<i32>(h, pic, light);
  rs.planes[p] = RPlane(h, pic, light, minx, maxx, 0, 0, 0);
  pl_clear_bits(p);
  return p;
}
fn r_find_plane(h0: i32, pic: i32, light0: i32) -> i32 {
  var h = h0; var light = light0;
  if (pic == skyflat_) { h = 0; light = 0; }
  let k = vec3<i32>(h, pic, light);
  for (var i = 0; i < npl; i++) { if (all(pkey[i] == k)) { return i; } }
  return pl_new(h, pic, light, 320, -1);
}
fn r_check_plane(pl: i32, start: i32, stop: i32) -> i32 {
  if (pl < 0) { return pl; }
  let minx = rs.planes[pl].minx; let maxx = rs.planes[pl].maxx;
  var intrl: i32; var unionl: i32; var intrh: i32; var unionh: i32;
  if (start < minx) { intrl = minx; unionl = start; } else { unionl = minx; intrl = start; }
  if (stop > maxx) { intrh = maxx; unionh = stop; } else { unionh = maxx; intrh = stop; }
  var used = false;
  if (intrl <= intrh) {
    for (var w = intrl >> 5u; w <= (intrh >> 5u) && w < R_PBW; w++) {
      if ((atomicLoad(&wpb[pl * R_PBW + w]) & rmask(intrl, intrh, w)) != 0u) { used = true; break; }
    }
  }
  if (!used) { rs.planes[pl].minx = unionl; rs.planes[pl].maxx = unionh; return pl; }
  let n = pl_new(pkey[pl].x, pkey[pl].y, pkey[pl].z, start, stop);
  if (n < 0) { return pl; }
  return n;
}

// ---- distance and scale (spec 02 §7, 09 §5.2)
fn r_point_to_dist(x: i32, y: i32) -> i32 {
  var dx = iabs(x - vx_); var dy = iabs(y - vy_);
  if (dy > dx) { let t = dx; dx = dy; dy = t; }
  if (dx == 0 && dy == 0) { return 0; }
  let a = (r_tantoangle(fixdiv(dy, dx) >> 5u) + ANG90) >> 19u;
  return fixdiv(dx, finesine(i32(a)));
}
fn r_scale_global(visangle: u32, normal: u32, dist: i32) -> i32 {
  let anglea = ANG90 + (visangle - va_);
  let angleb = ANG90 + (visangle - normal);
  let sinea = finesine(ang_fine(anglea));
  let sineb = finesine(ang_fine(angleb));
  let num = fixmul(cxf_, sineb) << u32(d_);
  let den = fixmul(dist, sinea);
  if (den > (num >> 16u)) {
    var s = fixdiv(num, den);
    if (s > 64 * FRACUNIT) { s = 64 * FRACUNIT; } else if (s < 256) { s = 256; }
    return s;
  }
  return 64 * FRACUNIT;
}

// ---- a stretch (R_StoreWallRange). Returns true when the columns must be run.
fn r_store_wall_range(start: i32, stop: i32) -> bool {
  if (nds >= R_MAXDRAWSEGS) { return false; }
  let sg = lvl.segs[cur_seg];
  let line = sg.line;
  gs.lines[line].flags = gs.lines[line].flags | ML_MAPPED;
  let sd = gs.sides[sg.sidenum];
  let lflags = gs.lines[line].flags;
  let normal = sg.angle + ANG90;
  var offsetangle = u32(iabs(i32(normal - rw_angle1)));
  if (offsetangle > ANG90) { offsetangle = ANG90; }
  let distangle = ANG90 - offsetangle;
  let hyp = r_point_to_dist(sg.v1x, sg.v1y);
  let rw_distance = fixmul(hyp, finesine(ang_fine(distangle)));
  let scale1 = r_scale_global(va_ + rs.xtoang[start], normal, rw_distance);
  var scale2 = scale1; var step = 0;
  if (stop > start) {
    scale2 = r_scale_global(va_ + rs.xtoang[stop], normal, rw_distance);
    step = (scale2 - scale1) / (stop - start);
  }
  let fs = gs.sectors[frontsector];
  let back = sg.back;
  var worldtop = fs.ceilh - vz_;
  let worldbottom = fs.floorh - vz_;
  var midtex = 0; var toptex = 0; var bottex = 0; var masked = 0;
  var midmid = 0; var topmid = 0; var botmid = 0; var maskmid = 0;
  var markfloor = false; var markceil = false;
  var sil = 0; var bsil = 0; var tsil = 0; var topfix = 0; var botfix = 0;
  var worldhigh = 0; var worldlow = 0;
  if (back < 0) {
    midtex = gs.texturetranslation[sd.midtexture];
    markfloor = true; markceil = true;
    if ((lflags & ML_DONTPEGBOTTOM) != 0) { midmid = fs.floorh + r_tex_height(sd.midtexture) - vz_; } else { midmid = worldtop; }
    midmid += sd.rowoffset;
    sil = 3; topfix = 1; botfix = 1; bsil = MAXINT; tsil = MININT;
  } else {
    let bs = gs.sectors[back];
    if (fs.floorh > bs.floorh) { sil = 1; bsil = fs.floorh; } else if (bs.floorh > vz_) { sil = 1; bsil = MAXINT; }
    if (fs.ceilh < bs.ceilh) { sil |= 2; tsil = fs.ceilh; } else if (bs.ceilh < vz_) { sil |= 2; tsil = MININT; }
    if (bs.ceilh <= fs.floorh) { botfix = 1; bsil = MAXINT; sil |= 1; }
    if (bs.floorh >= fs.ceilh) { topfix = 1; tsil = MININT; sil |= 2; }
    worldhigh = bs.ceilh - vz_; worldlow = bs.floorh - vz_;
    if (fs.ceilpic == skyflat_ && bs.ceilpic == skyflat_) { worldtop = worldhigh; }
    markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.light != fs.light;
    markceil = worldhigh != worldtop || bs.ceilpic != fs.ceilpic || bs.light != fs.light;
    if (bs.ceilh <= fs.floorh || bs.floorh >= fs.ceilh) { markceil = true; markfloor = true; }
    if (worldhigh < worldtop) {
      toptex = gs.texturetranslation[sd.toptexture];
      if ((lflags & ML_DONTPEGTOP) != 0) { topmid = worldtop; } else { topmid = bs.ceilh + r_tex_height(sd.toptexture) - vz_; }
    }
    if (worldlow > worldbottom) {
      bottex = gs.texturetranslation[sd.bottomtexture];
      if ((lflags & ML_DONTPEGBOTTOM) != 0) { botmid = worldtop; } else { botmid = worldlow; }
    }
    topmid += sd.rowoffset; botmid += sd.rowoffset;
    if (sd.midtexture != 0) {
      masked = gs.texturetranslation[sd.midtexture];
      // top edge of the wall with holes (spec 09 §10), with the height of the texture shown
      let sf = gs.sectors[sg.front];
      if ((lflags & ML_DONTPEGBOTTOM) != 0) { maskmid = max(sf.floorh, bs.floorh) + r_tex_height(masked) - vz_; }
      else { maskmid = min(sf.ceilh, bs.ceilh) - vz_; }
      maskmid += sd.rowoffset;
    }
  }
  let hasmask = sd.midtexture != 0 && back >= 0;
  let segtextured = midtex != 0 || toptex != 0 || bottex != 0 || hasmask;
  var rw_offset = 0; var centerangle = 0u;
  if (segtextured) {
    var oa = normal - rw_angle1;
    if (oa > ANG180) { oa = 0u - oa; }
    if (oa > ANG90) { oa = ANG90; }
    rw_offset = fixmul(hyp, finesine(ang_fine(oa)));
    if (normal - rw_angle1 < ANG180) { rw_offset = -rw_offset; }
    rw_offset += sd.textureoffset + sg.offset;
    centerangle = ANG90 + va_ - normal;
  }
  var q = (fs.light >> 4u) + extralight_;
  if (sg.v1y == sg.v2y) { q -= 1; } else if (sg.v1x == sg.v2x) { q += 1; }
  var mq = (gs.sectors[sg.front].light >> 4u) + extralight_;
  if (sg.v1y == sg.v2y) { mq -= 1; } else if (sg.v1x == sg.v2x) { mq += 1; }

  if (fs.floorh >= vz_) { markfloor = false; }
  if (fs.ceilh <= vz_ && fs.ceilpic != skyflat_) { markceil = false; }
  let wt = worldtop >> 4u; let wb = worldbottom >> 4u;
  let cyf4 = cyf_ >> 4u;
  let topstep = -fixmul(step, wt);
  let topfrac = cyf4 - fixmul(wt, scale1);
  let bottomstep = -fixmul(step, wb);
  let bottomfrac = cyf4 - fixmul(wb, scale1);
  var pixhigh = 0; var pixhighstep = 0; var pixlow = 0; var pixlowstep = 0;
  if (back >= 0) {
    let wh = worldhigh >> 4u; let wl = worldlow >> 4u;
    pixhigh = cyf4 - fixmul(wh, scale1); pixhighstep = -fixmul(step, wh);
    pixlow = cyf4 - fixmul(wl, scale1); pixlowstep = -fixmul(step, wl);
  }
  if (markceil) { ceilingplane = r_check_plane(ceilingplane, start, stop); }
  if (markfloor) { floorplane = r_check_plane(floorplane, start, stop); }

  // remembered columns and the final silhouette (spec 09 §9.1, §15)
  let width = stop - start + 1;
  if (hasmask) { nopen += width; }
  if (((sil & 2) != 0 || hasmask) && topfix == 0) { nopen += width; }
  if (((sil & 1) != 0 || hasmask) && botfix == 0) { nopen += width; }
  if (hasmask && (sil & 2) == 0) { sil |= 2; tsil = MININT; }
  if (hasmask && (sil & 1) == 0) { sil |= 1; bsil = MAXINT; }
  let relevant = sil != 0 || hasmask;

  let d = nds; nds += 1;
  let base = ncols; ncols += width;
  var ds: RDseg;
  ds.x1 = start; ds.x2 = stop; ds.scale1 = scale1; ds.scale2 = scale2; ds.scalestep = step;
  ds.sil = sil; ds.bsil = bsil; ds.tsil = tsil; ds.seg = cur_seg; ds.base = base; ds.topfix = topfix; ds.botfix = botfix;
  ds.masked = select(0, masked, hasmask); ds.midtex = midtex; ds.toptex = toptex; ds.bottex = bottex;
  ds.midmid = midmid; ds.topmid = topmid; ds.botmid = botmid; ds.light = q; ds.maskmid = maskmid; ds.masklight = mq;
  ds.relevant = select(0, 1, relevant);
  // a wall with holes whose texture number is 0 still takes part (texture 0 exists); remember "has one"
  ds.pad = select(0, 1, hasmask);
  rs.ds[d] = ds;

  var fl = 0;
  if (markceil) { fl |= 1; }
  if (markfloor) { fl |= 2; }
  if (midtex != 0) { fl |= 4; }
  if (toptex != 0) { fl |= 8; }
  if (bottex != 0) { fl |= 16; }
  if (hasmask) { fl |= 32; }
  if (segtextured) { fl |= 64; }
  if (relevant) { fl |= 128; }
  wjp[0] = start; wjp[1] = stop; wjp[2] = base; wjp[3] = d; wjp[4] = fl;
  wjp[6] = topfrac; wjp[7] = topstep; wjp[8] = bottomfrac; wjp[9] = bottomstep;
  wjp[10] = pixhigh; wjp[11] = pixhighstep; wjp[12] = pixlow; wjp[13] = pixlowstep;
  wjp[14] = ceilingplane; wjp[15] = floorplane; wjp[16] = i32(centerangle); wjp[17] = rw_offset; wjp[18] = rw_distance;
  wjp[19] = H_;
  return true;
}

// ---- objects (spec 09 §8)
fn r_sprite_frame(spr: i32, frame: i32) -> i32 {   // tab offset of the frame record or -1
  if (spr < 0 || spr >= NUMSPRITES) { fatal(320, spr, frame); return -1; }
  let sh = hdr(H_SPRITES) + 2 * spr;
  let fi = frame & 0x7fff;
  if (fi >= tab[sh]) { fatal(321, spr, fi); return -1; }
  return tab[sh + 1] + 17 * fi;
}
fn r_project_sprite(m: i32, q: i32) {
  let mo = &gs.mobjs[m];
  let mx = (*mo).x; let my = (*mo).y;
  let viewsin = finesine(ang_fine(va_)); let viewcos = finecosine(ang_fine(va_));
  let tr_x = mx - vx_; let tr_y = my - vy_;
  let tz = fixmul(tr_x, viewcos) - (-fixmul(tr_y, viewsin));
  if (tz < 4 * FRACUNIT) { return; }
  let xscale = fixdiv(cxf_, tz);
  var tx = -(fixmul(tr_y, viewcos) + (-fixmul(tr_x, viewsin)));
  if (iabs(tx) > (tz << 2u)) { return; }
  let fb = r_sprite_frame((*mo).sprite, (*mo).frame);
  if (fb < 0) { return; }
  var lump: i32; var flip: i32;
  if (tab[fb] != 0) {
    let ang = r_point_to_angle2(vx_, vy_, mx, my);
    let rot = i32((ang - (*mo).angle + 0x90000000u) >> 29u);
    lump = tab[fb + 1 + rot]; flip = tab[fb + 9 + rot];
  } else { lump = tab[fb + 1]; flip = tab[fb + 9]; }
  let pofs = tab[hdr(H_SPRLUMPS) + lump];
  let pw = ws16(pofs) << 16u; let lo = ws16(pofs + 4) << 16u; let to = ws16(pofs + 6) << 16u;
  tx -= lo;
  let x1 = (cxf_ + fixmul(tx, xscale)) >> 16u;
  if (x1 > W_) { return; }
  tx += pw;
  let x2 = ((cxf_ + fixmul(tx, xscale)) >> 16u) - 1;
  if (x2 < 0) { return; }
  let idx = nvis; nvis += 1;
  if (idx >= R_MAXVIS) { return; }
  var v: RVis;
  v.scale = xscale << u32(d_);
  v.gx = mx; v.gy = my; v.gz = (*mo).z; v.gzt = (*mo).z + to;
  v.texturemid = v.gzt - vz_;
  v.x1 = max(x1, 0); v.x2 = min(x2, W_ - 1);
  let iscale = fixdiv(FRACUNIT, xscale);
  if (flip != 0) { v.startfrac = pw - 1; v.xiscale = -iscale; } else { v.startfrac = 0; v.xiscale = iscale; }
  if (v.x1 > x1) { v.startfrac += v.xiscale * (v.x1 - x1); }
  v.pofs = pofs;
  let fl = (*mo).flags;
  if ((fl & MF_SHADOWED) != 0) { v.cm = -1; }
  else if (fixedcm_ != 0) { v.cm = fixedcm_; }
  else if (((*mo).frame & 0x8000) != 0) { v.cm = 0; }
  else { v.cm = r_scalelight(q, min(xscale >> u32(12 - d_), 47), V_); }
  v.trans = (fl & MF_COLOR) >> 26u;
  v.on = 1;
  rs.vis[idx] = v;
}
fn r_add_sprites(sec: i32) {
  if (rs.secmark[sec] == stamp_) { return; }
  rs.secmark[sec] = stamp_;
  let q = (gs.sectors[sec].light >> 4u) + extralight_;
  var m = gs.sectors[sec].thinglist;
  for (var g = 0; g < MAXMOBJS; g++) {
    if (m < 0) { break; }
    r_project_sprite(m, q);
    m = gs.mobjs[m].snext;
  }
}
fn r_psprites() {
  let p = rs.fr.player;
  let mo = gs.players[p].mo;
  let q = (gs.sectors[gs.mobjs[mo].sector].light >> 4u) + extralight_;
  let pss = rs.fr.pspritescale; let psi = rs.fr.pspriteiscale;
  for (var i = 0; i < 2; i++) {
    rs.vis[128 + i].on = 0;
    let st = gs.players[p].psp[i].state;
    if (st <= 0) { continue; }
    let frame = st_frame(st);
    let fb = r_sprite_frame(st_sprite(st), frame);
    if (fb < 0) { continue; }
    let lump = tab[fb + 1]; let flip = tab[fb + 9];
    let pofs = tab[hdr(H_SPRLUMPS) + lump];
    let pw = ws16(pofs) << 16u; let lo = ws16(pofs + 4) << 16u; let to = ws16(pofs + 6) << 16u;
    var tx = gs.players[p].psp[i].sx - 160 * FRACUNIT;
    tx -= lo;
    let x1 = (cxf_ + fixmul(tx, pss)) >> 16u;
    if (x1 > W_) { continue; }
    tx += pw;
    let x2 = ((cxf_ + fixmul(tx, pss)) >> 16u) - 1;
    if (x2 < 0) { continue; }
    var v: RVis;
    v.texturemid = (100 << 16u) + 32768 - (gs.players[p].psp[i].sy - to);
    v.x1 = max(x1, 0); v.x2 = min(x2, W_ - 1);
    v.scale = pss << u32(d_);
    if (flip != 0) { v.xiscale = -psi; v.startfrac = pw - 1; } else { v.xiscale = psi; v.startfrac = 0; }
    if (v.x1 > x1) { v.startfrac += v.xiscale * (v.x1 - x1); }
    v.pofs = pofs;
    let inv = gs.players[p].powers[PW_INVISIBILITY];
    if (inv > 128 || (inv & 8) != 0) { v.cm = -1; }
    else if (fixedcm_ != 0) { v.cm = fixedcm_; }
    else if ((frame & 0x8000) != 0) { v.cm = 0; }
    else { v.cm = r_scalelight(q, 47, V_); }
    v.trans = 0; v.on = 1;
    rs.vis[128 + i] = v;
  }
}

// ---- the walk (R_RenderBSPNode, R_Subsector, R_AddLine, R_CheckBBox)
fn r_angle_to_x(a: u32) -> i32 { return rs.vatox[(a + ANG90) >> 19u]; }
fn r_check_bbox(n: i32, side: i32) -> bool {
  let o = side * 4;
  let top = lvl.nodes[n].bbox[o]; let bottom = lvl.nodes[n].bbox[o + 1];
  let left = lvl.nodes[n].bbox[o + 2]; let right = lvl.nodes[n].bbox[o + 3];
  var boxx = 2; var boxy = 2;
  if (vx_ <= left) { boxx = 0; } else if (vx_ < right) { boxx = 1; }
  if (vy_ >= top) { boxy = 0; } else if (vy_ > bottom) { boxy = 1; }
  let bp = boxy * 4 + boxx;
  if (bp == 5) { return true; }
  var cc = 0u;
  switch (bp) {
    case 0: { cc = 99u; } case 1: { cc = 35u; } case 2: { cc = 39u; } case 4: { cc = 98u; }
    case 6: { cc = 55u; } case 8: { cc = 114u; } case 9: { cc = 118u; } case 10: { cc = 54u; }
    default: { cc = 0u; }
  }
  var coord = array<i32, 4>(top, bottom, left, right);
  let x1 = coord[cc & 3u]; let y1 = coord[(cc >> 2u) & 3u]; let x2 = coord[(cc >> 4u) & 3u]; let y2 = coord[(cc >> 6u) & 3u];
  var angle1 = r_point_to_angle2(vx_, vy_, x1, y1) - va_;
  var angle2 = r_point_to_angle2(vx_, vy_, x2, y2) - va_;
  let span = angle1 - angle2;
  if (span >= ANG180) { return true; }
  var tspan = angle1 + clipangle_;
  if (tspan > 2u * clipangle_) { tspan -= 2u * clipangle_; if (tspan >= span) { return false; } angle1 = clipangle_; }
  tspan = clipangle_ - angle2;
  if (tspan > 2u * clipangle_) { tspan -= 2u * clipangle_; if (tspan >= span) { return false; } angle2 = 0u - clipangle_; }
  let sx1 = r_angle_to_x(angle1); let sx2 = r_angle_to_x(angle2);
  if (sx1 == sx2) { return false; }
  return c_find_open(sx1, sx2 - 1) >= 0;
}
fn r_add_line(sgi: i32) {
  let sg = &lvl.segs[sgi];
  var angle1 = r_point_to_angle2(vx_, vy_, (*sg).v1x, (*sg).v1y);
  var angle2 = r_point_to_angle2(vx_, vy_, (*sg).v2x, (*sg).v2y);
  let span = angle1 - angle2;
  if (span >= ANG180) { return; }
  let a1 = angle1;
  angle1 -= va_; angle2 -= va_;
  var tspan = angle1 + clipangle_;
  if (tspan > 2u * clipangle_) { tspan -= 2u * clipangle_; if (tspan >= span) { return; } angle1 = clipangle_; }
  tspan = clipangle_ - angle2;
  if (tspan > 2u * clipangle_) { tspan -= 2u * clipangle_; if (tspan >= span) { return; } angle2 = 0u - clipangle_; }
  let x1 = r_angle_to_x(angle1); let x2 = r_angle_to_x(angle2);
  if (x1 == x2) { return; }
  let back = (*sg).back;
  var solid = false;
  if (back < 0) { solid = true; }
  else {
    let fs = gs.sectors[frontsector]; let bs = gs.sectors[back];
    if (bs.ceilh <= fs.floorh || bs.floorh >= fs.ceilh) { solid = true; }
    else if (bs.ceilh == fs.ceilh && bs.floorh == fs.floorh) {
      if (bs.ceilpic == fs.ceilpic && bs.floorpic == fs.floorpic && bs.light == fs.light
          && gs.sides[(*sg).sidenum].midtexture == 0) { return; }
    }
  }
  rw_angle1 = a1; cur_seg = sgi;
  in_seg = true; s_first = x1; s_last = x2 - 1; s_scan = x1; s_solid = solid;
}
fn r_start_subsector(n: i32) {
  let ss = lvl.ss[n];
  frontsector = ss.sector;
  let fs = gs.sectors[frontsector];
  if (fs.floorh < vz_) { floorplane = r_find_plane(fs.floorh, fs.floorpic, fs.light); } else { floorplane = -1; }
  if (fs.ceilh > vz_ || fs.ceilpic == skyflat_) { ceilingplane = r_find_plane(fs.ceilh, fs.ceilpic, fs.light); } else { ceilingplane = -1; }
  r_add_sprites(frontsector);
  cur_ss = n; seg_i = ss.firstline; seg_end = ss.firstline + ss.numlines;
}
// runs the walk until the next stretch needs its columns; false when the walk is done
fn r_produce() -> bool {
  for (var guard = 0; guard < 400000; guard++) {
    if (gs.g.error != 0) { return false; }
    if (in_seg) {
      let x = c_find_open(s_scan, s_last);
      if (x < 0) {
        in_seg = false;
        if (s_solid) { c_close(s_first, s_last); }
        continue;
      }
      let e = c_find_closed(x, s_last) - 1;
      s_scan = e + 1;
      if (r_store_wall_range(x, e)) { return true; }
      continue;
    }
    if (cur_ss >= 0) {
      if (seg_i < seg_end) { r_add_line(seg_i); seg_i += 1; continue; }
      if (solidcount > 32) { fatal(311, solidcount, 0); }
      cur_ss = -1;
      continue;
    }
    if (sp <= 0) { return false; }
    sp -= 1;
    let e = stk[sp];
    if (e >= 0x10000) {
      let n = (e >> 1u) & 0x7fff; let side = e & 1;
      if (r_check_bbox(n, side)) {
        if (side == 0) { stk[sp] = lvl.nodes[n].child0; } else { stk[sp] = lvl.nodes[n].child1; }
        sp += 1;
      }
      continue;
    }
    if ((e & 0x8000) != 0) { r_start_subsector(e & 0x7fff); continue; }
    if (sp + 2 > 160) { fatal(312, sp, 0); return false; }
    let side = r_point_on_side(vx_, vy_, lvl.nodes[e].x, lvl.nodes[e].y, lvl.nodes[e].dx, lvl.nodes[e].dy);
    stk[sp] = 0x10000 | (e << 1u) | (side ^ 1); sp += 1;
    if (side == 0) { stk[sp] = lvl.nodes[e].child0; } else { stk[sp] = lvl.nodes[e].child1; }
    sp += 1;
  }
  return false;
}

// ---- the columns of a stretch (R_RenderSegLoop without the pixels), run by all threads
fn pl_mark(p: i32, x: i32, top: i32, bot: i32) {
  rs.ptb[p * 320 + x] = u32(top & 255) | (u32(bot & 255) << 8u);
  let bit = 1u << u32(x & 31);
  if ((top & 255) != 255) { atomicOr(&wpb[p * R_PBW + (x >> 5u)], bit); }
  else { atomicAnd(&wpb[p * R_PBW + (x >> 5u)], ~bit); }
}
fn r_columns(lid: i32) {
  let start = wjp[0]; let stop = wjp[1]; let base = wjp[2]; let d = wjp[3]; let fl = wjp[4];
  let H = wjp[19];
  let markceil = (fl & 1) != 0; let markfloor = (fl & 2) != 0;
  for (var x = start + lid; x <= stop; x += RB_WG) {
    let i = x - start;
    let topfrac = wjp[6] + i * wjp[7];
    let bottomfrac = wjp[8] + i * wjp[9];
    var cc = wcc[x]; var fc = wfc[x];
    var yl = (topfrac + 4095) >> 12u;
    if (yl < cc + 1) { yl = cc + 1; }
    if (markceil && wjp[14] >= 0) {
      let top = cc + 1; var bot = yl - 1;
      if (bot >= fc) { bot = fc - 1; }
      if (top <= bot) { pl_mark(wjp[14], x, top, bot); }
    }
    var yh = bottomfrac >> 12u;
    if (yh >= fc) { yh = fc - 1; }
    if (markfloor && wjp[15] >= 0) {
      var top = yh + 1; let bot = fc - 1;
      if (top <= cc) { top = cc + 1; }
      if (top <= bot) { pl_mark(wjp[15], x, top, bot); }
    }
    var texcol = 0;
    if ((fl & 64) != 0) {
      let a = (u32(wjp[16]) + rs.xtoang[x]) >> 19u;
      texcol = (wjp[17] - fixmul(finetangent(i32(a)), wjp[18])) >> 16u;
    }
    var ra = R_EMPTY; var rb = R_EMPTY;
    if ((fl & 4) != 0) {
      ra = r_pack(yl, yh);
      cc = H; fc = -1;
    } else {
      if ((fl & 8) != 0) {
        var mid = (wjp[10] + i * wjp[11]) >> 12u;
        if (mid >= fc) { mid = fc - 1; }
        if (mid >= yl) { ra = r_pack(yl, mid); cc = mid; } else { cc = yl - 1; }
      } else if (markceil) { cc = yl - 1; }
      cc = sext16(cc);
      if ((fl & 16) != 0) {
        var mid = (wjp[12] + i * wjp[13] + 4095) >> 12u;
        if (mid <= cc) { mid = cc + 1; }
        if (mid <= yh) { rb = r_pack(mid, yh); fc = mid; } else { fc = yh + 1; }
      } else if (markfloor) { fc = yh + 1; }
    }
    cc = sext16(cc); fc = sext16(fc);
    wcc[x] = cc; wfc[x] = fc;
    rs.cols[base + i] = vec4<i32>(ra, rb, texcol, (cc & 0xffff) | (fc << 16u));
    if ((fl & 128) != 0) { atomicOr(&rs.colmask[x * 8 + (d >> 5u)], 1u << u32(d & 31)); }
  }
}

@compute @workgroup_size(RB_WG) fn main(@builtin(local_invocation_index) lidu: u32) {
  let lid = i32(lidu);
  if (lid == 0) { wjob = rs.fr.on_; }
  let act = workgroupUniformLoad(&wjob);
  if (act == 0) { return; }
  let H = rs.fr.H;
  for (var x = lid; x < 320; x += RB_WG) { wcc[x] = -1; wfc[x] = H; }
  for (var k = lid; k < 1280; k += RB_WG) { atomicStore(&wpb[k], 0u); }
  if (lid == 0) {
    vx_ = rs.fr.viewx; vy_ = rs.fr.viewy; vz_ = rs.fr.viewz; va_ = rs.fr.viewangle;
    W_ = rs.fr.W; H_ = H; d_ = rs.fr.d; V_ = rs.fr.V; clipangle_ = rs.fr.clipangle;
    cyf_ = rs.fr.centeryfrac; cxf_ = rs.fr.centerxfrac;
    extralight_ = rs.fr.extralight; fixedcm_ = rs.fr.fixedcm; skyflat_ = rs.fr.skyflat;
    gs.rp.framecount += 1; stamp_ = gs.rp.framecount;
    for (var w = 0; w < 11; w++) { closed[w] = ~rmask(0, W_ - 1, w); }
    solidcount = 2;
    sp = 1;
    if (lvl.numnodes == 0) { stk[0] = 0x8000; } else { stk[0] = lvl.numnodes - 1; }
    cur_ss = -1; in_seg = false;
    nds = 0; ncols = 0; nopen = 0; npl = 0; nvis = 0;
  }
  workgroupBarrier();
  for (var it = 0; it < 300; it++) {
    if (lid == 0) { wjob = select(0, 1, r_produce()); }
    let job = workgroupUniformLoad(&wjob);
    if (job == 0) { break; }
    r_columns(lid);
    workgroupBarrier();
  }
  if (lid == 0) {
    if (nopen > R_MAXOPENINGS) { fatal(313, nopen, 0); }
    r_psprites();
    rs.fr.ndrawsegs = nds; rs.fr.ncols = ncols; rs.fr.nopen = nopen; rs.fr.nplanes = npl; rs.fr.nvis = min(nvis, R_MAXVIS);
  }
  for (var k = lid; k < 1280; k += RB_WG) { rs.pbits[k] = atomicLoad(&wpb[k]); }
}
