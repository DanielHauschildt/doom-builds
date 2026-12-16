// Chapter 09: the software renderer.
// r_bsp (serial) walks the BSP and emits column and span commands; r_colsA, r_spans and
// r_colsB rasterize them in parallel, one invocation per view column / row, in the
// original order per pixel. Fuzz positions are assigned at emit time, so the parallel
// rasterization is exact.
const NULLREF = MININT;
const PW_INVIS = 2;
const MAXVISPLANES = 128;
const SIL_BOTTOM = 1;
const SIL_TOP = 2;
const VPS = 324;
const ML_MAPPED = 256;
const ML_DONTPEGTOP = 8;
const ML_DONTPEGBOTTOM = 16;
const FF_FULLBRIGHT = 0x8000;

var<private> listB: bool;
var<private> pf: array<i32, 170>;      // visible pieces of the current seg
var<private> pe: array<i32, 170>;
var<private> pixhigh: i32;             // keep their value from wall to wall like the original's globals
var<private> pixhighstep: i32;
var<private> pixlow: i32;
var<private> pixlowstep: i32;
var<private> rwx1: i32;
var<private> rwx2: i32;

// R_ExecuteSetViewSize, R_InitTextureMapping, R_InitLightTables
@compute @workgroup_size(1)
fn r_init() {
  let blocks = g.opt_screenblocks; let detail = g.opt_detail;
  if (R.setup != 0 && R.blocks == blocks && R.detail == detail) { return; }
  if (R.setup == 0) {
    R.st_lastattack = -1; R.st_oldhealth = -1; R.wstate = -1; R.st_palette = -1; R.rgbpal = -1; R.o_face = -1;
  }
  R.setup = 1; R.blocks = blocks; R.detail = detail; R.borderfull = 1;
  let sw = select(blocks * 32, 320, blocks >= 11); let vh = select((blocks * 168 / 10) & ~7, 200, blocks >= 11);
  let vw = sw >> u32(detail);
  R.scaledwidth = sw; R.viewheight = vh; R.viewwidth = vw;
  R.centerx = vw / 2; R.centery = vh / 2;
  R.vwx = (320 - sw) / 2; R.vwy = select((168 - vh) / 2, 0, sw == 320);
  R.pscale = FRACUNIT * vw / 320; R.piscale = FRACUNIT * 320 / vw;
  let cxf = R.centerx << 16u;
  let focal = fixeddiv(cxf, T.finetangent[3072]);
  for (var i = 0; i < 4096; i++) {
    let ft = T.finetangent[i];
    var t = clamp((cxf - fixedmul(ft, focal) + FRACUNIT - 1) >> 16u, -1, vw + 1);
    if (ft > 2 * FRACUNIT) { t = -1; } else if (ft < -2 * FRACUNIT) { t = vw + 1; }
    R.v2x[i] = t;
  }
  var i = 0;
  for (var x = vw; x >= 0; x--) {       // viewangletox never increases, so the search can continue
    loop { if (R.v2x[i] <= x) { break; } i++; }
    R.x2v[x] = (u32(i) << 19u) - ANG90;
  }
  for (var k = 0; k < 4096; k++) { R.v2x[k] = clamp(R.v2x[k], 0, vw); }
  R.clipangle = R.x2v[0];
  for (var k = 0; k < vh; k++) {
    R.yslope[k] = fixeddiv((sw / 2) * FRACUNIT, abs(((k - vh / 2) << 16u) + FRACUNIT / 2));
  }
  for (var k = 0; k < vw; k++) { R.distscale[k] = fixeddiv(FRACUNIT, abs(fcos(R.x2v[k]))); }
  for (var l = 0; l < 16; l++) {
    let start = (15 - l) * 4;
    for (var j = 0; j < 48; j++) { R.scalelight[l * 48 + j] = T.colormap + 256 * clamp(start - j * 320 / sw / 2, 0, 31); }
    for (var j = 0; j < 128; j++) {
      R.zlight[l * 128 + j] = T.colormap + 256 * clamp(start - (fixeddiv(160 * FRACUNIT, (j + 1) << 20u) >> 12u) / 2, 0, 31);
    }
  }
  for (var k = 0; k < 320; k++) { R.openings[k] = vh; R.openings[320 + k] = -1; }
}

// emit one column post for the rasterizer; frac as in R_DrawColumn
fn emitcol(x: i32, yl0: i32, yh0: i32, step: i32, mid: i32, src: i32, end: i32, cm: i32, kind: i32) {
  var yl = yl0; var yh = yh0; var c = cm;
  if (kind < 0) {
    if (yl == 0) { yl = 1; }
    if (yh == R.viewheight - 1) { yh = R.viewheight - 2; }
  }
  if (yh < yl) { return; }
  if (kind < 0) { c = R.fuzzpos; R.fuzzpos = (c + yh - yl + 1) % 50; }
  let n = R.ncols + 1;
  if (n >= 65536) { fatal(40, n); return; }
  R.ncols = n;
  R.cols[n] = ColCmd(0, yl, yh, mid + (yl - R.centery) * step, step, src, end, c, kind);
  if (listB) {
    let t = R.tailB[x]; if (t != 0) { R.cols[t].next = n; } else { R.headB[x] = n; }
    R.tailB[x] = n;
  } else {
    let t = R.tailA[x]; if (t != 0) { R.cols[t].next = n; } else { R.headA[x] = n; }
    R.tailA[x] = n;
  }
}

fn getcolumn(tex: i32, col: i32) -> i32 { return i32(wad[T.tex[tex].colofs + (col & T.tex[tex].wmask)]); }

fn scalefromangle(visangle: u32, normal: u32, dist: i32) -> i32 {
  let sa = fsin(ANG90 + (visangle - R.viewangle)); let sb = fsin(ANG90 + (visangle - normal));
  let num = fixedmul(R.centerx << 16u, sb) << u32(R.detail);
  let den = fixedmul(dist, sa);
  if (den > (num >> 16u)) { return clamp(fixeddiv(num, den), 256, 64 * FRACUNIT); }
  return 64 * FRACUNIT;
}

fn pointonsegside(x: i32, y: i32, s: i32) -> i32 {
  let lx = w.segs[s].x1; let ly = w.segs[s].y1;
  let ldx = w.segs[s].x2 - lx; let ldy = w.segs[s].y2 - ly;
  if (ldx == 0) { return select(b2i(ldy < 0), b2i(ldy > 0), x <= lx); }
  if (ldy == 0) { return select(b2i(ldx > 0), b2i(ldx < 0), y <= ly); }
  let dx = x - lx; let dy = y - ly;
  if ((ldy ^ ldx ^ dx ^ dy) < 0) { return b2i((ldy ^ dx) < 0); }
  return b2i(fixedmul(dy, ldx >> 16u) >= fixedmul(ldy >> 16u, dx));
}

fn newplane(h: i32, pic: i32, light: i32, x1: i32, x2: i32) -> i32 {
  let n = R.npl;
  if (n >= 320) { fatal(42, n); return 0; }
  R.npl = n + 1;
  R.vp[n] = Visplane(h, pic, light, x1, x2);
  for (var x = 0; x < 320; x++) { R.vtop[n * VPS + x + 1] = 255; }
  return n;
}
fn findplane(h0: i32, pic: i32, light0: i32) -> i32 {
  var h = h0; var li = light0;
  if (pic == T.skyflat) { h = 0; li = 0; }
  for (var i = 0; i < R.npl; i++) {
    if (R.vp[i].height == h && R.vp[i].pic == pic && R.vp[i].light == li) { return i; }
  }
  if (R.npl >= MAXVISPLANES) { fatal(41, R.npl); }
  return newplane(h, pic, li, 320, -1);
}
fn checkplane(p: i32, start: i32, stop: i32) -> i32 {
  let mn = R.vp[p].minx; let mx = R.vp[p].maxx;
  let il = max(mn, start); let ih = min(mx, stop);
  var x = il;
  loop { if (x > ih) { break; } if (R.vtop[p * VPS + x + 1] != 255) { break; } x++; }
  if (x > ih) { R.vp[p].minx = min(mn, start); R.vp[p].maxx = max(mx, stop); return p; }
  return newplane(R.vp[p].height, R.vp[p].pic, R.vp[p].light, start, stop);
}

fn mapplane(y: i32, x1: i32, x2: i32, planeheight: i32, bxs: i32, bys: i32, zl: i32, src: i32) {
  let dist = fixedmul(planeheight, R.yslope[y]);
  let xs = fixedmul(dist, bxs); let ys = fixedmul(dist, bys);
  let len = fixedmul(dist, R.distscale[x1]);
  let a = R.viewangle + R.x2v[x1];
  let xf = R.viewx + fixedmul(fcos(a), len); let yf = -R.viewy - fixedmul(fsin(a), len);
  var cm = R.fixedcm;
  if (cm == 0) { cm = R.zlight[zl + i32(min(u32(dist) >> 20u, 127u))]; }
  let n = R.nspans + 1;
  if (n >= 32768) { fatal(43, n); return; }
  R.nspans = n;
  R.spans[n] = SpanCmd(0, x1, x2, ((u32(xf) << 10u) & 0xFFFF0000u) | ((u32(yf) >> 6u) & 0xFFFFu),
    ((u32(xs) << 10u) & 0xFFFF0000u) | ((u32(ys) >> 6u) & 0xFFFFu), cm, src);
  let t = R.rowtail[y]; if (t != 0) { R.spans[t].next = n; } else { R.rowhead[y] = n; }
  R.rowtail[y] = n;
}

// R_StoreWallRange + R_RenderSegLoop for seg s, columns start..stop. Planes in fp/cp (-1 none).
var<private> floorplane: i32;
var<private> ceilingplane: i32;
var<private> rw_angle1: u32;
fn storewall(s: i32, start: i32, stop: i32) {
  let d = R.nds;
  if (d >= 256) { return; }
  let line = w.segs[s].line; let sd = w.segs[s].side; let fs = w.segs[s].fs; let bs = w.segs[s].bs;
  let lflags = w.lines[line].flags;
  w.lines[line].flags = lflags | ML_MAPPED;
  let normal = w.segs[s].angle + ANG90;
  let doff = normal - rw_angle1;
  let oa = min(u32(abs(i32(doff))), ANG90);
  // R_PointToDist
  let adx = abs(w.segs[s].x1 - R.viewx); let ady = abs(w.segs[s].y1 - R.viewy);
  let mx = max(adx, ady); let mn = min(adx, ady);
  var hyp = 0;
  if (mx != 0) { hyp = fixeddiv(mx, fsin(T.tantoangle[fixeddiv(mn, mx) >> 5u] + ANG90)); }
  let dist = fixedmul(hyp, fsin(ANG90 - oa));

  var scale = scalefromangle(R.viewangle + R.x2v[start], normal, dist);
  var scale2 = scale; var sstep = 0;
  if (stop > start) {
    scale2 = scalefromangle(R.viewangle + R.x2v[stop], normal, dist);
    sstep = (scale2 - scale) / (stop - start);
  }
  let ffh = w.sectors[fs].floorheight; let fch = w.sectors[fs].ceilingheight;
  let rowofs = w.sides[sd].rowoffset;
  var worldtop = fch - R.viewz; var worldbottom = ffh - R.viewz; var worldhigh = 0; var worldlow = 0;
  var midtex = 0; var toptex = 0; var bottex = 0; var masked = false;
  var markfloor = true; var markceiling = true;
  var midmid = 0; var topmid = 0; var botmid = 0;
  var sil = 0; var bsil = 0; var tsil = 0; var rtop = NULLREF; var rbot = NULLREF; var rcol = NULLREF;
  if (bs < 0) {
    let mt = w.sides[sd].midtexture;
    midtex = T.textrans[mt];
    if ((lflags & ML_DONTPEGBOTTOM) != 0) { midmid = ffh + (T.tex[mt].height << 16u) - R.viewz; } else { midmid = worldtop; }
    midmid += rowofs;
    sil = 3; rtop = 0; rbot = 320; bsil = MAXINT; tsil = MININT;
  } else {
    let bfh = w.sectors[bs].floorheight; let bch = w.sectors[bs].ceilingheight;
    if (ffh > bfh) { sil = SIL_BOTTOM; bsil = ffh; } else if (bfh > R.viewz) { sil = SIL_BOTTOM; bsil = MAXINT; }
    if (fch < bch) { sil |= SIL_TOP; tsil = fch; } else if (bch < R.viewz) { sil |= SIL_TOP; tsil = MININT; }
    if (bch <= ffh) { rbot = 320; bsil = MAXINT; sil |= SIL_BOTTOM; }
    if (bfh >= fch) { rtop = 0; tsil = MININT; sil |= SIL_TOP; }
    worldhigh = bch - R.viewz; worldlow = bfh - R.viewz;
    let fcp = w.sectors[fs].ceilingpic; let bcp = w.sectors[bs].ceilingpic;
    if (fcp == T.skyflat && bcp == T.skyflat) { worldtop = worldhigh; }
    let ldiff = w.sectors[bs].lightlevel != w.sectors[fs].lightlevel; let closed = bch <= ffh || bfh >= fch;
    markfloor = worldlow != worldbottom || w.sectors[bs].floorpic != w.sectors[fs].floorpic || ldiff || closed;
    markceiling = worldhigh != worldtop || bcp != fcp || ldiff || closed;
    if (worldhigh < worldtop) {
      let t = w.sides[sd].toptexture;
      toptex = T.textrans[t];
      if ((lflags & ML_DONTPEGTOP) != 0) { topmid = worldtop; } else { topmid = bch + (T.tex[t].height << 16u) - R.viewz; }
    }
    if (worldlow > worldbottom) {
      bottex = T.textrans[w.sides[sd].bottomtexture];
      botmid = select(worldlow, worldtop, (lflags & ML_DONTPEGBOTTOM) != 0);
    }
    topmid += rowofs; botmid += rowofs;
    if (w.sides[sd].midtexture != 0) {
      masked = true;
      rcol = R.lastopening - start;
      R.lastopening += stop + 1 - start;
    }
  }
  let textured = masked || (midtex | toptex | bottex) != 0;
  var rwofs = 0; var center = 0u; var lights = 0;
  if (textured) {
    var o2 = doff;
    if (o2 > ANG180) { o2 = ~o2 + 1u; }
    o2 = min(o2, ANG90);
    rwofs = fixedmul(hyp, fsin(o2));
    if (doff < ANG180) { rwofs = -rwofs; }
    rwofs += w.sides[sd].textureoffset + w.segs[s].offset;
    center = ANG90 + R.viewangle - normal;
    lights = 48 * walllight(s, fs);
  }
  if (ffh >= R.viewz) { markfloor = false; }
  if (fch <= R.viewz && w.sectors[fs].ceilingpic != T.skyflat) { markceiling = false; }
  worldtop >>= 4u; worldbottom >>= 4u;
  let cy4 = (R.centery << 16u) >> 4u;
  let topstep = -fixedmul(sstep, worldtop); var topfrac = cy4 - fixedmul(worldtop, scale);
  let botstep = -fixedmul(sstep, worldbottom); var botfrac = cy4 - fixedmul(worldbottom, scale);
  if (bs >= 0) {
    worldhigh >>= 4u; worldlow >>= 4u;
    if (worldhigh < worldtop) { pixhigh = cy4 - fixedmul(worldhigh, scale); pixhighstep = -fixedmul(sstep, worldhigh); }
    if (worldlow > worldbottom) { pixlow = cy4 - fixedmul(worldlow, scale); pixlowstep = -fixedmul(sstep, worldlow); }
  }
  if (markceiling) { if (ceilingplane >= 0) { ceilingplane = checkplane(ceilingplane, start, stop); } else { markceiling = false; } }
  if (markfloor) { if (floorplane >= 0) { floorplane = checkplane(floorplane, start, stop); } else { markfloor = false; } }

  let cpb = ceilingplane * VPS + 1; let fpb = floorplane * VPS + 1;
  var rs = scale;
  for (var x = start; x <= stop; x++) {
    var cc = R.cclip[x]; var fc = R.fclip[x];
    let yl = max((topfrac + 4095) >> 12u, cc + 1);
    if (markceiling) {
      let top = cc + 1; let bottom = min(yl - 1, fc - 1);
      if (top <= bottom) { R.vtop[cpb + x] = top; R.vbot[cpb + x] = bottom; }
    }
    let yh = min(botfrac >> 12u, fc - 1);
    if (markfloor) {
      let top = max(yh + 1, cc + 1); let bottom = fc - 1;
      if (top <= bottom) { R.vtop[fpb + x] = top; R.vbot[fpb + x] = bottom; }
    }
    var texcol = 0; var cm = 0; var isc = 0;
    if (textured) {
      let a = i32((center + R.x2v[x]) >> 19u);
      var tn = 0;
      if (a < 4096) { tn = T.finetangent[a]; } else { tn = T.finesine[a - 4096]; }
      texcol = (rwofs - fixedmul(tn, dist)) >> 16u;
      cm = R.fixedcm;
      if (cm == 0) { cm = R.scalelight[lights + i32(min(u32(rs) >> 12u, 47u))]; }
      isc = i32(0xFFFFFFFFu / u32(rs));
    }
    if (midtex != 0) {
      emitcol(x, yl, yh, isc, midmid, getcolumn(midtex, texcol), MAXINT, cm, 0);
      cc = R.viewheight; fc = -1;
    } else if (bs < 0) {
      // one-sided wall without a texture: only the clip arrays move (HOM)
      if (markceiling) { cc = yl - 1; }
      if (markfloor) { fc = yh + 1; }
    } else {
      if (toptex != 0) {
        let mid = min(pixhigh >> 12u, fc - 1);
        pixhigh += pixhighstep;
        if (mid >= yl) { emitcol(x, yl, mid, isc, topmid, getcolumn(toptex, texcol), MAXINT, cm, 0); cc = mid; } else { cc = yl - 1; }
      } else if (markceiling) { cc = yl - 1; }
      if (bottex != 0) {
        let mid = max((pixlow + 4095) >> 12u, cc + 1);
        pixlow += pixlowstep;
        if (mid <= yh) { emitcol(x, mid, yh, isc, botmid, getcolumn(bottex, texcol), MAXINT, cm, 0); fc = mid; } else { fc = yh + 1; }
      } else if (markfloor) { fc = yh + 1; }
      if (masked) { R.openings[rcol + x] = (texcol << 16u) >> 16u; }
    }
    R.cclip[x] = cc; R.fclip[x] = fc;
    rs += sstep; topfrac += topstep; botfrac += botstep;
  }

  if (((sil & SIL_TOP) != 0 || masked) && rtop == NULLREF) {
    rtop = R.lastopening - start;
    for (var x = start; x <= stop; x++) { R.openings[rtop + x] = R.cclip[x]; }
    R.lastopening += stop + 1 - start;
  }
  if (((sil & SIL_BOTTOM) != 0 || masked) && rbot == NULLREF) {
    rbot = R.lastopening - start;
    for (var x = start; x <= stop; x++) { R.openings[rbot + x] = R.fclip[x]; }
    R.lastopening += stop + 1 - start;
  }
  if (R.lastopening > 80000) { fatal(44, R.lastopening); R.lastopening = 1280; }
  if (masked && (sil & SIL_TOP) == 0) { sil |= SIL_TOP; tsil = MININT; }
  if (masked && (sil & SIL_BOTTOM) == 0) { sil |= SIL_BOTTOM; bsil = MAXINT; }
  R.ds[d] = Drawseg(s, start, stop, scale, scale2, sstep, sil, bsil, tsil, rtop, rbot, rcol);
  R.nds = d + 1;
}
// light row with fake contrast
fn walllight(s: i32, fs: i32) -> i32 {
  var l = (w.sectors[fs].lightlevel >> 4u) + R.extralight;
  if (w.segs[s].y1 == w.segs[s].y2) { l--; } else if (w.segs[s].x1 == w.segs[s].x2) { l++; }
  return clamp(l, 0, 15);
}

// column range of an angle pair; false = not visible. span >= ANG180 is reported in `wide`.
var<private> wide: bool;
fn anglerange(a1: u32, a2: u32) -> bool {
  let span = a1 - a2;
  wide = span >= ANG180;
  if (wide) { return false; }
  let ca = R.clipangle;
  var x1 = a1 - R.viewangle; var x2 = a2 - R.viewangle;
  var ok = true;
  var ts = x1 + ca;
  if (ts > 2u * ca) { ts -= 2u * ca; if (ts >= span) { ok = false; } x1 = ca; }
  ts = ca - x2;
  if (ts > 2u * ca) { ts -= 2u * ca; if (ts >= span) { ok = false; } x2 = ~ca + 1u; }
  rwx1 = R.v2x[(x1 + ANG90) >> 19u]; rwx2 = R.v2x[(x2 + ANG90) >> 19u];
  return ok && rwx1 != rwx2;
}

fn checkbbox(n: i32, side: i32) -> bool {
  let b = side * 4;
  let top = w.nodes[n].bbox[b]; let bottom = w.nodes[n].bbox[b + 1]; let left = w.nodes[n].bbox[b + 2]; let right = w.nodes[n].bbox[b + 3];
  let bx = select(select(2, 1, R.viewx < right), 0, R.viewx <= left);
  let by = select(select(2, 1, R.viewy > bottom), 0, R.viewy >= top);
  if (bx == 1 && by == 1) { return true; }
  // silhouette corners of the box as seen from the 8 outside regions
  let k = by * 4 + bx;
  var c = vec4(right, top, left, bottom);
  switch k {
    case 0: { c = vec4(right, top, left, bottom); }
    case 1: { c = vec4(right, top, left, top); }
    case 2: { c = vec4(right, bottom, left, top); }
    case 4: { c = vec4(left, top, left, bottom); }
    case 6: { c = vec4(right, bottom, right, top); }
    case 8: { c = vec4(left, top, right, bottom); }
    case 9: { c = vec4(left, bottom, right, bottom); }
    case 10: { c = vec4(left, bottom, right, top); }
    default: {}
  }
  let vis = anglerange(p2a(R.viewx, R.viewy, c.x, c.y), p2a(R.viewx, R.viewy, c.z, c.w));
  if (wide) { return true; }
  if (!vis) { return false; }
  let sx1 = rwx1; let sx2 = rwx2 - 1;
  var s = 0;
  loop { if (R.solidl[s] >= sx2) { break; } s++; }
  return !(sx1 >= R.solidf[s] && sx2 <= R.solidl[s]);
}

// R_ProjectSprite
fn project(m: i32, lights: i32) {
  let trx = mo[m].x - R.viewx; let tr_y = mo[m].y - R.viewy;
  let tz = fixedmul(trx, R.viewcos) + fixedmul(tr_y, R.viewsin);
  if (tz < 4 * FRACUNIT) { return; }
  let xscale = fixeddiv(R.centerx << 16u, tz);
  var tx = fixedmul(trx, R.viewsin) - fixedmul(tr_y, R.viewcos);
  if (abs(tx) > (tz << 2u)) { return; }
  let fr = mo[m].frame;
  let f = T.sprites[mo[m].sprite].first + (fr & 0x7fff);
  if ((fr & 0x7fff) >= T.sprites[mo[m].sprite].num) { fatal(45, mo[m].sprite); return; }
  var rot = 0;
  if (T.sprframes[f].rotate != 0) {
    rot = i32((p2a(R.viewx, R.viewy, mo[m].x, mo[m].y) - mo[m].angle + (ANG45 / 2u) * 9u) >> 29u);
  }
  let lump = T.sprframes[f].lump[rot]; let flip = T.sprframes[f].flip[rot] != 0;
  let wd = T.sprlumps[lump].width << 16u;
  tx -= T.sprlumps[lump].offset << 16u;
  let cxf = R.centerx << 16u;
  let x1 = (cxf + fixedmul(tx, xscale)) >> 16u;
  if (x1 > R.viewwidth) { return; }
  tx += wd;
  let x2 = ((cxf + fixedmul(tx, xscale)) >> 16u) - 1;
  if (x2 < 0) { return; }
  if (R.nvis >= 128) { return; }
  let n = R.nvis; R.nvis = n + 1;
  let gzt = mo[m].z + (T.sprlumps[lump].topoffset << 16u);
  var isc = fixeddiv(FRACUNIT, xscale);
  var sf = 0;
  if (flip) { sf = wd - 1; isc = -isc; }
  let vx1 = max(x1, 0);
  if (vx1 > x1) { sf += isc * (vx1 - x1); }
  var cm = R.fixedcm;
  if ((mo[m].flags & MF_SHADOW) != 0) { cm = -1; }
  else if (cm == 0) {
    if ((fr & FF_FULLBRIGHT) != 0) { cm = T.colormap; }
    else { cm = R.scalelight[lights + min(xscale >> u32(12 - R.detail), 47)]; }
  }
  R.vis[n] = Vissprite(vx1, min(x2, R.viewwidth - 1), mo[m].x, mo[m].y, mo[m].z, gzt, sf, xscale << u32(R.detail), isc, gzt - R.viewz, lump, cm, mo[m].flags);
}

// R_DrawMaskedColumn: p = byte offset of a post list
fn maskedcol(x: i32, p0: i32, mid: i32, scale: i32, isc: i32, fcr: i32, ccr: i32, end: i32, cm: i32, kind: i32) {
  let topscr = (R.centery << 16u) - fixedmul(mid, scale);
  let fc = R.openings[fcr + x]; let cc = R.openings[ccr + x];
  var p = p0; var guard = 0;
  loop {
    let td = wad8(p);
    if (td == 255 || guard > 128) { break; }
    guard++;
    let len = wad8(p + 1);
    let ts = topscr + scale * td; let bs = ts + scale * len;
    let yl = max((ts + FRACUNIT - 1) >> 16u, cc + 1);
    let yh = min((bs - 1) >> 16u, fc - 1);
    if (yl <= yh) { emitcol(x, yl, yh, isc, mid - (td << 16u), p + 3, end, cm, kind); }
    p += len + 4;
  }
}

fn r_masked() {
  listB = true;
  // R_SortVisSprites: stable ascending scale
  let n = R.nvis;
  for (var i = 0; i < n; i++) {
    let s = R.vis[i].scale;
    var j = i - 1;
    loop { if (j < 0) { break; } if (R.vis[R.order[j]].scale <= s) { break; } R.order[j + 1] = R.order[j]; j--; }
    R.order[j + 1] = i;
  }
  // R_DrawPlayerSprites: prepared as two extra vissprites
  let p = g.consoleplayer;
  let lr = 48 * clamp((w.sectors[secof(pl[p].mo)].lightlevel >> 4u) + R.extralight, 0, 15) + 47;
  for (var i = 0; i < 2; i++) {
    R.order[n + 1 + i] = -1;
    let st = pl[p].psp[i].state;
    if (st <= 0) { continue; }
    let fr = T.states[st].frame;
    let f = T.sprites[T.states[st].sprite].first + (fr & 0x7fff);
    let lump = T.sprframes[f].lump[0]; let flip = T.sprframes[f].flip[0] != 0;
    let wd = T.sprlumps[lump].width << 16u; let cxf = R.centerx << 16u;
    let tx = pl[p].psp[i].sx - 160 * FRACUNIT - (T.sprlumps[lump].offset << 16u);
    let x1 = (cxf + fixedmul(tx, R.pscale)) >> 16u;
    let x2 = ((cxf + fixedmul(tx + wd, R.pscale)) >> 16u) - 1;
    if (x1 > R.viewwidth || x2 < 0) { continue; }
    var isc = R.piscale; var sf = 0;
    if (flip) { isc = -isc; sf = wd - 1; }
    let vx1 = max(x1, 0);
    if (vx1 > x1) { sf += isc * (vx1 - x1); }
    let inv = pl[p].powers[PW_INVIS];
    var cm = R.fixedcm;
    if (inv > 128 || (inv & 8) != 0) { cm = -1; }
    else if (cm == 0) { if ((fr & FF_FULLBRIGHT) != 0) { cm = T.colormap; } else { cm = R.scalelight[lr]; } }
    R.vis[129 + i] = Vissprite(vx1, min(x2, R.viewwidth - 1), 0, 0, 0, 0, sf, R.pscale << u32(R.detail), isc,
      (100 << 16u) + FRACUNIT / 2 - (pl[p].psp[i].sy - (T.sprlumps[lump].topoffset << 16u)), lump, cm, 0);
    R.order[n + 1 + i] = 129 + i;
  }
  // sprites far to near, then (i == n) the remaining masked walls, then the weapon
  for (var i = 0; i < n + 3; i++) {
    var v = 0; let issprite = i < n; let isweapon = i > n;
    if (i != n) { v = R.order[i]; if (v < 0) { continue; } }
    let sx1 = R.vis[v].x1; let sx2 = R.vis[v].x2;
    if (!isweapon) {
      let sscale = R.vis[v].scale; let gz = R.vis[v].gz; let gzt = R.vis[v].gzt;
      if (issprite) { for (var x = sx1; x <= sx2; x++) { R.openings[640 + x] = -2; R.openings[960 + x] = -2; } }
      for (var d = R.nds - 1; d >= 0; d--) {
        let dx1 = R.ds[d].x1; let dx2 = R.ds[d].x2; let mcol = R.ds[d].mcol;
        var sil = R.ds[d].silhouette;
        var r1 = dx1; var r2 = dx2; var behind = true;
        if (issprite) {
          if (dx1 > sx2 || dx2 < sx1 || (sil == 0 && mcol == NULLREF)) { continue; }
          r1 = max(dx1, sx1); r2 = min(dx2, sx2);
          let a = R.ds[d].scale1; let b = R.ds[d].scale2;
          behind = max(a, b) < sscale;
          if (!behind && min(a, b) < sscale) { behind = pointonsegside(R.vis[v].gx, R.vis[v].gy, R.ds[d].seg) == 0; }
        }
        if (behind) {
          if (mcol == NULLREF) { continue; }
          // R_RenderMaskedSegRange
          let s = R.ds[d].seg; let sd = w.segs[s].side; let fs = w.segs[s].fs; let bs = w.segs[s].bs;
          let tex = T.textrans[w.sides[sd].midtexture];
          let lights = 48 * walllight(s, fs);
          var mid = min(w.sectors[fs].ceilingheight, w.sectors[bs].ceilingheight) - R.viewz;
          if ((w.lines[w.segs[s].line].flags & ML_DONTPEGBOTTOM) != 0) {
            mid = max(w.sectors[fs].floorheight, w.sectors[bs].floorheight) + (T.tex[tex].height << 16u) - R.viewz;
          }
          mid += w.sides[sd].rowoffset;
          let sstep = R.ds[d].scalestep;
          var sc = R.ds[d].scale1 + (r1 - dx1) * sstep;
          for (var x = r1; x <= r2; x++) {
            let col = R.openings[mcol + x];
            if (col != 0x7fff) {
              var cm = R.fixedcm;
              if (cm == 0) { cm = R.scalelight[lights + i32(min(u32(sc) >> 12u, 47u))]; }
              maskedcol(x, getcolumn(tex, col) - 3, mid, sc, i32(0xFFFFFFFFu / u32(sc)), R.ds[d].bottom, R.ds[d].top, MAXINT, cm, 0);
              R.openings[mcol + x] = 0x7fff;
            }
            sc += sstep;
          }
          continue;
        }
        if (gz >= R.ds[d].bsil) { sil &= ~SIL_BOTTOM; }
        if (gzt <= R.ds[d].tsil) { sil &= ~SIL_TOP; }
        if (sil != 0) {
          let rb = R.ds[d].bottom; let rt = R.ds[d].top;
          for (var x = r1; x <= r2; x++) {
            if ((sil & SIL_BOTTOM) != 0 && R.openings[640 + x] == -2) { R.openings[640 + x] = R.openings[rb + x]; }
            if ((sil & SIL_TOP) != 0 && R.openings[960 + x] == -2) { R.openings[960 + x] = R.openings[rt + x]; }
          }
        }
      }
    }
    if (i == n) { continue; }
    if (issprite) {
      for (var x = sx1; x <= sx2; x++) {
        if (R.openings[640 + x] == -2) { R.openings[640 + x] = R.viewheight; }
        if (R.openings[960 + x] == -2) { R.openings[960 + x] = -1; }
      }
    }
    // R_DrawVisSprite
    let lump = R.vis[v].lump; let lo = T.sprlumps[lump].ofs; let end = T.sprlumps[lump].end;
    let xi = R.vis[v].xiscale; var frac = R.vis[v].startfrac;
    let isc = abs(xi) >> u32(R.detail);
    var kind = 0; let cm = R.vis[v].cm;
    if (cm < 0) { kind = -1; } else { kind = (R.vis[v].flags >> 26u) & 3; }
    let fcr = select(640, 0, isweapon); let ccr = select(960, 320, isweapon);
    for (var x = sx1; x <= sx2; x++) {
      let c = clamp(frac >> 16u, 0, T.sprlumps[lump].width - 1);
      maskedcol(x, lo + wad32(lo + 8 + c * 4), R.vis[v].texturemid, R.vis[v].scale, isc, fcr, ccr, end, cm, kind);
      frac += xi;
    }
  }
}

fn r_planes() {
  if (R.npl > MAXVISPLANES) { fatal(41, R.npl); }
  if (R.lastopening - 1280 > 20480) { fatal(44, R.lastopening - 1280); }
  let ba = R.viewangle - ANG90; let cxf = R.centerx << 16u;
  let bxs = fixeddiv(fcos(ba), cxf); let bys = -fixeddiv(fsin(ba), cxf);
  for (var p = 0; p < R.npl; p++) {
    let mn = R.vp[p].minx; let mx = R.vp[p].maxx; let b = p * VPS + 1;
    if (mn > mx) { continue; }
    if (R.vp[p].pic == T.skyflat) {
      let isc = R.piscale >> u32(R.detail);
      for (var x = mn; x <= mx; x++) {
        let yl = R.vtop[b + x]; let yh = R.vbot[b + x];
        if (yl <= yh) { emitcol(x, yl, yh, isc, 100 * FRACUNIT, getcolumn(g.skytexture, i32((R.viewangle + R.x2v[x]) >> 22u)), MAXINT, T.colormap, 0); }
      }
      continue;
    }
    let src = T.lumps[T.firstflat + T.flattrans[R.vp[p].pic]].ofs;
    let ph = abs(R.vp[p].height - R.viewz);
    let zl = 128 * clamp((R.vp[p].light >> 4u) + R.extralight, 0, 15);
    R.vtop[b + mx + 1] = 255; R.vtop[b + mn - 1] = 255;
    for (var x = mn; x <= mx + 1; x++) {
      var t1 = R.vtop[b + x - 1]; var b1 = R.vbot[b + x - 1]; var t2 = R.vtop[b + x]; var b2 = R.vbot[b + x];
      loop {                       // both closing loops of R_MakeSpans: top edge, then bottom edge
        var y = -1;
        if (t1 < t2 && t1 <= b1) { y = t1; t1++; }
        else if (b1 > b2 && b1 >= t1) { y = b1; b1--; }
        if (y < 0) { break; }
        mapplane(y, R.spanstart[y], x - 1, ph, bxs, bys, zl, src);
      }
      loop { if (!(t2 < t1 && t2 <= b2)) { break; } R.spanstart[t2] = x; t2++; }
      loop { if (!(b2 > b1 && b2 >= t2)) { break; } R.spanstart[b2] = x; b2--; }
    }
  }
}

fn r_visible() -> bool { return g.framevalid != 0 && g.gamestate == 0 && g.automapactive == 0 && g.err == 0; }

@compute @workgroup_size(1)
fn r_bsp() {
  if (!r_visible()) { return; }
  // R_SetupFrame
  let p = g.consoleplayer; let pm = pl[p].mo;
  R.framecount++;
  R.viewx = mo[pm].x; R.viewy = mo[pm].y; R.viewz = pl[p].viewz; R.viewangle = mo[pm].angle;
  R.viewsin = fsin(R.viewangle); R.viewcos = fcos(R.viewangle);
  R.extralight = pl[p].extralight;
  R.fixedcm = select(0, T.colormap + 256 * pl[p].fixedcolormap, pl[p].fixedcolormap != 0);
  R.ncols = 0; R.nspans = 0; R.npl = 0; R.nds = 0; R.nvis = 0; R.lastopening = 1280;
  let vw = R.viewwidth;
  for (var x = 0; x < vw; x++) {
    R.headA[x] = 0; R.tailA[x] = 0; R.headB[x] = 0; R.tailB[x] = 0; R.cclip[x] = -1; R.fclip[x] = R.viewheight;
  }
  for (var y = 0; y < 200; y++) { R.rowhead[y] = 0; R.rowtail[y] = 0; }
  R.solidf[0] = -0x7fffffff; R.solidl[0] = -1; R.solidf[1] = vw; R.solidl[1] = 0x7fffffff; R.newend = 2;
  listB = false;

  // R_RenderBSPNode with an explicit stack; entries with CHK first test bbox[side] of their node
  var stack: array<i32, 256>;
  var top = 1;
  stack[0] = select(g.numnodes - 1, NF_SUBSECTOR, g.numnodes == 0);
  loop {
    if (top == 0 || g.err != 0) { break; }
    top--;
    var cur = stack[top];
    if ((cur & 0x100000) != 0) {
      let n = cur & 0xffff; let side = (cur >> 17u) & 1;
      if (!checkbbox(n, side)) { continue; }
      if (side == 0) { cur = w.nodes[n].c0; } else { cur = w.nodes[n].c1; }
    }
    if ((cur & NF_SUBSECTOR) == 0) {
      let side = R_PointOnSide(R.viewx, R.viewy, cur);
      stack[top] = cur | 0x100000 | ((side ^ 1) << 17u);
      if (side == 0) { stack[top + 1] = w.nodes[cur].c0; } else { stack[top + 1] = w.nodes[cur].c1; }
      top += 2;
      if (top > 250) { fatal(46, top); break; }
      continue;
    }
    // R_Subsector
    let ss = cur & 0x7fff; let fs = w.ss[ss].sector;
    floorplane = -1; ceilingplane = -1;
    for (var k = 0; k < 2; k++) {
      if (k == 0) { if (w.sectors[fs].floorheight >= R.viewz) { continue; } }
      else if (!(w.sectors[fs].ceilingheight > R.viewz || w.sectors[fs].ceilingpic == T.skyflat)) { continue; }
      let h = select(w.sectors[fs].ceilingheight, w.sectors[fs].floorheight, k == 0);
      let pic = select(w.sectors[fs].ceilingpic, w.sectors[fs].floorpic, k == 0);
      let pn = findplane(h, pic, w.sectors[fs].lightlevel);
      if (k == 0) { floorplane = pn; } else { ceilingplane = pn; }
    }
    if (R.secdone[fs] != R.framecount) {       // R_AddSprites
      R.secdone[fs] = R.framecount;
      let lights = 48 * clamp((w.sectors[fs].lightlevel >> 4u) + R.extralight, 0, 15);
      var m = w.sectors[fs].thinglist;
      loop { if (m == 0) { break; } project(m, lights); m = mo[m].snext; }
    }
    for (var s = w.ss[ss].first; s < w.ss[ss].first + w.ss[ss].num; s++) {   // R_AddLine
      let a1 = p2a(R.viewx, R.viewy, w.segs[s].x1, w.segs[s].y1);
      let a2 = p2a(R.viewx, R.viewy, w.segs[s].x2, w.segs[s].y2);
      if (!anglerange(a1, a2)) { continue; }
      rw_angle1 = a1;
      let bs = w.segs[s].bs; let sfs = w.segs[s].fs;
      var solid = bs < 0;
      if (!solid) {
        let bc = w.sectors[bs].ceilingheight; let bf = w.sectors[bs].floorheight; let fc = w.sectors[fs].ceilingheight; let ff = w.sectors[fs].floorheight;
        if (bc <= ff || bf >= fc) { solid = true; }
        else if (bc == fc && bf == ff && w.sectors[bs].ceilingpic == w.sectors[fs].ceilingpic && w.sectors[bs].floorpic == w.sectors[fs].floorpic
          && w.sectors[bs].lightlevel == w.sectors[fs].lightlevel && w.sides[w.segs[s].side].midtexture == 0) { continue; }
      }
      // R_ClipSolidWallSegment / R_ClipPassWallSegment: collect the visible pieces, then store them
      let first = rwx1; let last = rwx2 - 1;
      var np = 0;
      var st = 0;
      loop { if (R.solidl[st] >= first - 1) { break; } st++; }
      var done = false; var crunch = false; var next = st;
      if (first < R.solidf[st]) {
        if (last < R.solidf[st] - 1) {
          pf[0] = first; pe[0] = last; np = 1; done = true;
          if (solid) {
            var k = R.newend; R.newend = k + 1;
            loop { if (k == st) { break; } R.solidf[k] = R.solidf[k - 1]; R.solidl[k] = R.solidl[k - 1]; k--; }
            R.solidf[st] = first; R.solidl[st] = last;
          }
        } else {
          pf[0] = first; pe[0] = R.solidf[st] - 1; np = 1;
          if (solid) { R.solidf[st] = first; }
        }
      }
      if (!done && last > R.solidl[st]) {
        loop {
          if (last < R.solidf[next + 1] - 1) {
            pf[np] = R.solidl[next] + 1; pe[np] = last; np++;
            if (solid) { R.solidl[st] = last; crunch = true; }
            break;
          }
          pf[np] = R.solidl[next] + 1; pe[np] = R.solidf[next + 1] - 1; np++;
          next++;
          if (last <= R.solidl[next]) { if (solid) { R.solidl[st] = R.solidl[next]; crunch = true; } break; }
          if (np > 168) { break; }
        }
        if (crunch && next != st) {
          loop {
            let old = next; next++;
            if (old == R.newend) { break; }
            st++; R.solidf[st] = R.solidf[next]; R.solidl[st] = R.solidl[next];
          }
          R.newend = st + 1;
        }
      }
      for (var k = 0; k < np; k++) { storewall(s, pf[k], pe[k]); }
    }
  }
  r_planes();
  r_masked();
}

// ---- rasterizers --------------------------------------------------------------------
// fuzzoffset[0..49]: bit set = one row down, clear = one row up
const FUZZ0 = 0xAF21DDB5u;
const FUZZ1 = 0x0002DE19u;
fn drawcols(x: i32, head: i32) {
  var c = head;
  let lowd = R.detail != 0;
  let base = R.vwy * 320 + R.vwx + (x << u32(R.detail));
  var y = 1; var yh = 0; var frac = 0; var step = 0; var src = 0; var end = 0; var cm = 0; var kind = 0;
  loop {
    if (y > yh) {
      if (c == 0) { break; }
      y = R.cols[c].yl; yh = R.cols[c].yh; frac = R.cols[c].frac; step = R.cols[c].step;
      src = R.cols[c].src; end = R.cols[c].end; cm = R.cols[c].cm; kind = R.cols[c].kind;
      c = R.cols[c].next;
    }
    let d = base + y * 320;
    if (kind >= 0) {
      var i = frac >> 16u;
      if (kind == 0) { i &= 127; }
      var t = 0;
      if (i >= 0 && src + i < end) { t = wad8(src + i); }
      if (kind > 0 && t >= 0x70 && t <= 0x7f) { t = 0x80 - kind * 0x20 + (t & 15); }
      let v = u32(wad8(cm + t));
      R.fb[d] = v;
      if (lowd) { R.fb[d + 1] = v; }
      frac += step;
    } else {
      let o = select(-320, 320, ((select(FUZZ0, FUZZ1, cm >= 32) >> (u32(cm) & 31u)) & 1u) != 0u);
      R.fb[d] = u32(wad8(T.colormap + 1536 + i32(R.fb[d + o])));
      if (lowd) { R.fb[d + 1] = u32(wad8(T.colormap + 1536 + i32(R.fb[d + 1 + o]))); }
      cm = select(cm + 1, 0, cm == 49);
    }
    y++;
  }
}
@compute @workgroup_size(8)
fn r_colsA(@builtin(global_invocation_id) id: vec3<u32>) {
  let x = i32(id.x);
  if (x < R.viewwidth && r_visible()) { drawcols(x, R.headA[x]); }
}
@compute @workgroup_size(8)
fn r_colsB(@builtin(global_invocation_id) id: vec3<u32>) {
  let x = i32(id.x);
  if (x < R.viewwidth && r_visible()) { drawcols(x, R.headB[x]); }
}
@compute @workgroup_size(8)
fn r_spans(@builtin(global_invocation_id) id: vec3<u32>) {
  let y = i32(id.x);
  if (y >= R.viewheight || !r_visible()) { return; }
  let lowd = R.detail != 0;
  let base = (y + R.vwy) * 320 + R.vwx;
  var c = R.rowhead[y];
  var x = 1; var x2 = 0; var pos = 0u; var step = 0u; var cm = 0; var src = 0;
  loop {
    if (x > x2) {
      if (c == 0) { break; }
      x = R.spans[c].x1; x2 = R.spans[c].x2; pos = R.spans[c].pos; step = R.spans[c].step; cm = R.spans[c].cm; src = R.spans[c].src;
      c = R.spans[c].next;
    }
    let spot = i32((pos >> 26u) | ((pos >> 4u) & 0xFC0u));
    let v = u32(wad8(cm + wad8(src + spot)));
    if (lowd) { R.fb[base + 2 * x] = v; R.fb[base + 2 * x + 1] = v; } else { R.fb[base + x] = v; }
    pos += step;
    x++;
  }
}
