// maputl.wgsl — leaf parts of chapter 05: position check scans, traces, aiming, using, sight, noise.

// ---------------------------------------------------------------- touched lines (with the overflow of §14.1)
fn add_spechit(l: i32) {
  let n = G.numspechit;
  if (n >= 0 && n < 1024) { G.spechit[n] = l; }
  let v = 0x01C09C98 + 62 * l;
  switch (n) {
    case 8: { G.tmbbox[BOXTOP] = v; }
    case 9: { G.tmbbox[BOXBOTTOM] = v; }
    case 10: { G.tmbbox[BOXLEFT] = v; }
    case 11: { G.tmbbox[BOXRIGHT] = v; }
    case 12: { if (G.in_chsec != 0) { G.crushchange = 1; } }
    case 13: { if (G.in_chsec != 0) { G.nofit = 0; } }
    default: {}
  }
  G.numspechit = n + 1;
}

// ---------------------------------------------------------------- position check (chapter 05 §3), leaf parts
// step 1; returns 1 if the object has no clipping (place free, done)
fn cp_setup(thing: i32, x: i32, y: i32) -> bool {
  G.tmthing = thing; G.tmflags = mo[thing].flags;
  G.tmx = x; G.tmy = y;
  let r = mo[thing].radius;
  G.tmbbox[BOXTOP] = y + r; G.tmbbox[BOXBOTTOM] = y - r; G.tmbbox[BOXRIGHT] = x + r; G.tmbbox[BOXLEFT] = x - r;
  let ss = R_PointInSubsector(x, y);
  G.ceilingline = -1;
  let sec = subsectors[ss].sector;
  G.tmfloorz = sectors[sec].floorheight; G.tmdropoffz = G.tmfloorz;
  G.tmceilingz = sectors[sec].ceilingheight;
  G.validcount = G.validcount + 1;
  G.numspechit = 0;
  return (G.tmflags & MF_NO_CLIPPING) != 0;
}
// objects; returns 1 free, 0 blocked, 2 missile hit (damage G.cp_dmg to G.cp_victim), 3 charge hit
fn cp_things() -> i32 {
  let xl = (G.tmbbox[BOXLEFT] - G.bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
  let xh = (G.tmbbox[BOXRIGHT] - G.bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
  let yl = (G.tmbbox[BOXBOTTOM] - G.bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
  let yh = (G.tmbbox[BOXTOP] - G.bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
  for (var bx = xl; bx <= xh; bx++) {
    for (var by = yl; by <= yh; by++) {
      if (bx < 0 || by < 0 || bx >= G.bmapwidth || by >= G.bmapheight) { continue; }
      var t = MA[MA_BLOCKLINKS + by * G.bmapwidth + bx];
      while (t != -1) { if (wd(30046)) { break; }
        let r = pit_checkthing(t);
        if (r != 1) { return r; }
        t = mo[t].bnext;
      }
    }
  }
  return 1;
}
fn pit_checkthing(t: i32) -> i32 {
  let tf = mo[t].flags;
  if ((tf & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE)) == 0) { return 1; }
  let tm = G.tmthing;
  let blockdist = mo[t].radius + mo[tm].radius;
  if (iabs(mo[t].x - G.tmx) >= blockdist || iabs(mo[t].y - G.tmy) >= blockdist) { return 1; }
  if (t == tm) { return 1; }
  let mf = mo[tm].flags;
  if ((mf & MF_CHARGING) != 0) {
    G.cp_dmg = ((P_Random() % 8) + 1) * info(mo[tm].mtype, MI_DAMAGE);
    G.cp_victim = t;
    return 3;
  }
  if ((mf & MF_MISSILE) != 0) {
    if (mo[tm].z > mo[t].z + mo[t].height) { return 1; }
    if (mo[tm].z + mo[tm].height < mo[t].z) { return 1; }
    let src = mo[tm].targ;
    if (src != -1) {
      let st = mo[src].mtype; let tt = mo[t].mtype;
      if (st == tt || (st == MT_HELL_KNIGHT && tt == MT_BARON) || (st == MT_BARON && tt == MT_HELL_KNIGHT)) {
        if (t == src) { return 1; }
        if (tt != MT_PLAYER) { return 0; }
      }
    }
    if ((tf & MF_SHOOTABLE) == 0) { return select(1, 0, (tf & MF_SOLID) != 0); }
    G.cp_dmg = ((P_Random() % 8) + 1) * info(mo[tm].mtype, MI_DAMAGE);
    G.cp_victim = t;
    return 2;
  }
  if ((tf & MF_PICKUP) != 0) {
    let solid = (tf & MF_SOLID) != 0;
    if ((G.tmflags & MF_PICKS_UP_ITEMS) != 0) { P_TouchSpecialThing(t, tm); }
    return select(1, 0, solid);
  }
  return select(1, 0, (tf & MF_SOLID) != 0);
}
// lines; returns true if free
fn cp_lines() -> bool {
  let xl = (G.tmbbox[BOXLEFT] - G.bmaporgx) >> MAPBLOCKSHIFT;
  let xh = (G.tmbbox[BOXRIGHT] - G.bmaporgx) >> MAPBLOCKSHIFT;
  let yl = (G.tmbbox[BOXBOTTOM] - G.bmaporgy) >> MAPBLOCKSHIFT;
  let yh = (G.tmbbox[BOXTOP] - G.bmaporgy) >> MAPBLOCKSHIFT;
  for (var bx = xl; bx <= xh; bx++) {
    for (var by = yl; by <= yh; by++) {
      if (bx < 0 || by < 0 || bx >= G.bmapwidth || by >= G.bmapheight) { continue; }
      var k = MA[MA_BMAP + 4 + by * G.bmapwidth + bx];
      loop { if (wd(30101)) { break; }
        let l = MA[MA_BMAP + k];
        if (l == -1) { break; }
        k = k + 1;
        if (lines[l].validcount == G.validcount) { continue; }
        lines[l].validcount = G.validcount;
        if (!pit_checkline(l)) { return false; }
      }
    }
  }
  return true;
}
fn pit_checkline(l: i32) -> bool {
  let ln = lines[l];
  if (G.tmbbox[BOXRIGHT] <= ln.bbox[BOXLEFT] || G.tmbbox[BOXLEFT] >= ln.bbox[BOXRIGHT] ||
      G.tmbbox[BOXTOP] <= ln.bbox[BOXBOTTOM] || G.tmbbox[BOXBOTTOM] >= ln.bbox[BOXTOP]) { return true; }
  if (P_BoxOnLineSide(G.tmbbox[BOXTOP], G.tmbbox[BOXBOTTOM], G.tmbbox[BOXLEFT], G.tmbbox[BOXRIGHT], l) != -1) { return true; }
  if (ln.side1 == -1) { return false; }
  let tm = G.tmthing;
  if ((mo[tm].flags & MF_MISSILE) == 0) {
    if ((ln.flags & ML_BLOCKING) != 0) { return false; }
    if (mo[tm].player == -1 && (ln.flags & ML_BLOCKMONSTERS) != 0) { return false; }
  }
  P_LineOpening(l);
  if (G.opentop < G.tmceilingz) { G.tmceilingz = G.opentop; G.ceilingline = l; }
  if (G.openbottom > G.tmfloorz) { G.tmfloorz = G.openbottom; }
  if (G.lowfloor < G.tmdropoffz) { G.tmdropoffz = G.lowfloor; }
  if (ln.special != 0) { add_spechit(l); }
  return true;
}

// ---------------------------------------------------------------- traces (chapter 05 §7)
const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;
fn add_intercept(frac: i32, isline: i32, idx: i32) {
  let n = G.intercept_n;
  if (n < MAXINTERCEPTS) { G.intercepts[n] = vec4<i32>(frac, isline, idx, 0); }
  G.intercept_n = n + 1;
  // §14.2: crossings from the 131st on overwrite other values
  let cnt = n + 1;
  if (cnt >= 131 && cnt <= 150) {
    let low = (frac << 16u) >> 16u; let high = frac >> 16u;
    switch (cnt) {
      case 131: { G.openbottom = isline; }
      case 143: { G.bulletslope = isline; }
      case 145: { G.playerstarts[2] = low; G.playerstarts[3] = high; G.playerstarts[4] = isline; G.playerstarts[5] = 0; }
      case 146: { G.playerstarts[8] = low; G.playerstarts[9] = high; G.playerstarts[10] = isline; G.playerstarts[11] = 0; }
      case 147: { G.playerstarts[14] = low; G.playerstarts[15] = high; G.playerstarts[16] = isline; G.playerstarts[17] = 0; }
      case 148: { G.bmapwidth = isline; }
      case 149: { G.bmaporgx = frac; G.bmaporgy = isline; }
      case 150: { G.bmapheight = frac; }
      default: {}
    }
  }
}
fn pit_addline(l: i32) {
  let ln = lines[l];
  let v1 = vertexes[ln.v1]; let v2 = vertexes[ln.v2];
  var s1: i32; var s2: i32;
  if (G.trace_dx > FRACUNIT * 16 || G.trace_dy > FRACUNIT * 16 || G.trace_dx < -FRACUNIT * 16 || G.trace_dy < -FRACUNIT * 16) {
    s1 = P_PointOnDivlineSide(v1.x, v1.y, G.trace_x, G.trace_y, G.trace_dx, G.trace_dy);
    s2 = P_PointOnDivlineSide(v2.x, v2.y, G.trace_x, G.trace_y, G.trace_dx, G.trace_dy);
  } else {
    s1 = P_PointOnLineSide(G.trace_x, G.trace_y, l);
    s2 = P_PointOnLineSide(G.trace_x + G.trace_dx, G.trace_y + G.trace_dy, l);
  }
  if (s1 == s2) { return; }
  let frac = P_InterceptVector(G.trace_x, G.trace_y, G.trace_dx, G.trace_dy, v1.x, v1.y, ln.dx, ln.dy);
  if (frac < 0) { return; }
  add_intercept(frac, 1, l);
}
fn pit_addthing(t: i32) {
  let tracepositive = (G.trace_dx ^ G.trace_dy) > 0;
  let r = mo[t].radius; let tx = mo[t].x; let ty = mo[t].y;
  var x1: i32; var y1: i32; var x2: i32; var y2: i32;
  if (tracepositive) { x1 = tx - r; y1 = ty + r; x2 = tx + r; y2 = ty - r; }
  else { x1 = tx - r; y1 = ty - r; x2 = tx + r; y2 = ty + r; }
  let s1 = P_PointOnDivlineSide(x1, y1, G.trace_x, G.trace_y, G.trace_dx, G.trace_dy);
  let s2 = P_PointOnDivlineSide(x2, y2, G.trace_x, G.trace_y, G.trace_dx, G.trace_dy);
  if (s1 == s2) { return; }
  let frac = P_InterceptVector(G.trace_x, G.trace_y, G.trace_dx, G.trace_dy, x1, y1, x2 - x1, y2 - y1);
  if (frac < 0) { return; }
  add_intercept(frac, 0, t);
}
// walk the grid and collect crossings
fn path_collect(x1_in: i32, y1_in: i32, x2_in: i32, y2_in: i32, flags: i32) {
  G.validcount = G.validcount + 1;
  G.intercept_n = 0;
  var x1 = x1_in; var y1 = y1_in; var x2 = x2_in; var y2 = y2_in;
  if (((x1 - G.bmaporgx) & (128 * FRACUNIT - 1)) == 0) { x1 = x1 + FRACUNIT; }
  if (((y1 - G.bmaporgy) & (128 * FRACUNIT - 1)) == 0) { y1 = y1 + FRACUNIT; }
  G.trace_x = x1; G.trace_y = y1; G.trace_dx = x2 - x1; G.trace_dy = y2 - y1;
  x1 = x1 - G.bmaporgx; y1 = y1 - G.bmaporgy;
  let xt1 = x1 >> MAPBLOCKSHIFT; let yt1 = y1 >> MAPBLOCKSHIFT;
  x2 = x2 - G.bmaporgx; y2 = y2 - G.bmaporgy;
  let xt2 = x2 >> MAPBLOCKSHIFT; let yt2 = y2 >> MAPBLOCKSHIFT;
  var mapxstep = 0; var mapystep = 0; var partial = 0; var xstep = 0; var ystep = 0;
  if (xt2 > xt1) { mapxstep = 1; partial = FRACUNIT - ((x1 >> 7u) & (FRACUNIT - 1)); ystep = FixedDiv(y2 - y1, iabs(x2 - x1)); }
  else if (xt2 < xt1) { mapxstep = -1; partial = (x1 >> 7u) & (FRACUNIT - 1); ystep = FixedDiv(y2 - y1, iabs(x2 - x1)); }
  else { mapxstep = 0; partial = FRACUNIT; ystep = 256 * FRACUNIT; }
  var yintercept = (y1 >> 7u) + FixedMul(partial, ystep);
  if (yt2 > yt1) { mapystep = 1; partial = FRACUNIT - ((y1 >> 7u) & (FRACUNIT - 1)); xstep = FixedDiv(x2 - x1, iabs(y2 - y1)); }
  else if (yt2 < yt1) { mapystep = -1; partial = (y1 >> 7u) & (FRACUNIT - 1); xstep = FixedDiv(x2 - x1, iabs(y2 - y1)); }
  else { mapystep = 0; partial = FRACUNIT; xstep = 256 * FRACUNIT; }
  var xintercept = (x1 >> 7u) + FixedMul(partial, xstep);
  var mapx = xt1; var mapy = yt1;
  for (var count = 0; count < 64; count++) {
    let inside = mapx >= 0 && mapy >= 0 && mapx < G.bmapwidth && mapy < G.bmapheight;
    if ((flags & PT_ADDLINES) != 0 && inside) {
      var k = MA[MA_BMAP + 4 + mapy * G.bmapwidth + mapx];
      loop { if (wd(30211)) { break; }
        let l = MA[MA_BMAP + k];
        if (l == -1) { break; }
        k = k + 1;
        if (lines[l].validcount == G.validcount) { continue; }
        lines[l].validcount = G.validcount;
        pit_addline(l);
      }
    }
    // the grid values may have changed through the overflow of §14.2
    let inside2 = mapx >= 0 && mapy >= 0 && mapx < G.bmapwidth && mapy < G.bmapheight;
    if ((flags & PT_ADDTHINGS) != 0 && inside2) {
      var t = MA[MA_BLOCKLINKS + mapy * G.bmapwidth + mapx];
      while (t != -1) { if (wd(30224)) { break; } pit_addthing(t); t = mo[t].bnext; }
    }
    if (mapx == xt2 && mapy == yt2) { break; }
    if ((yintercept >> 16u) == mapy) { yintercept = yintercept + ystep; mapx = mapx + mapxstep; }
    else if ((xintercept >> 16u) == mapx) { xintercept = xintercept + xstep; mapy = mapy + mapystep; }
  }
}
// next crossing by rising fraction; returns index or -1 when none is left at or below maxfrac
fn next_intercept(maxfrac: i32) -> i32 {
  var dist = MAXINT; var best = -1;
  let n = min(G.intercept_n, MAXINTERCEPTS);
  for (var i = 0; i < n; i++) {
    if (G.intercepts[i].w != 0) { continue; }
    if (G.intercepts[i].x < dist) { dist = G.intercepts[i].x; best = i; }
  }
  if (best == -1) { return -1; }
  if (dist > maxfrac) { return -1; }
  G.intercepts[best].w = 1;
  return best;
}

// ---------------------------------------------------------------- sliding traces
fn slide_traverse_all() {
  loop { if (wd(30247)) { break; }
    let i = next_intercept(FRACUNIT);
    if (i < 0) { return; }
    let l = G.intercepts[i].z; let frac = G.intercepts[i].x;
    let sm = G.slidemo;
    var blocking = false;
    if ((lines[l].flags & ML_TWOSIDED) == 0) {
      if (P_PointOnLineSide(mo[sm].x, mo[sm].y, l) != 0) { continue; }
      blocking = true;
    } else {
      P_LineOpening(l);
      if (G.openrange < mo[sm].height) { blocking = true; }
      else if (G.opentop - mo[sm].z < mo[sm].height) { blocking = true; }
      else if (G.openbottom - mo[sm].z > 24 * FRACUNIT) { blocking = true; }
    }
    if (blocking) {
      if (frac < G.bestslidefrac) {
        G.secondslidefrac = G.bestslidefrac; G.secondslideline = G.bestslideline;
        G.bestslidefrac = frac; G.bestslideline = l;
      }
      return;
    }
  }
}
fn P_HitSlideLine(l: i32) {
  let ln = lines[l];
  if (ln.slopetype == ST_HORIZONTAL) { G.tmymove = 0; return; }
  if (ln.slopetype == ST_VERTICAL) { G.tmxmove = 0; return; }
  let side = P_PointOnLineSide(mo[G.slidemo].x, mo[G.slidemo].y, l);
  var lineangle = PointToAngle2(0, 0, ln.dx, ln.dy);
  if (side == 1) { lineangle = lineangle + ANG180; }
  let moveangle = PointToAngle2(0, 0, G.tmxmove, G.tmymove);
  var deltaangle = moveangle - lineangle;
  if (deltaangle > ANG180) { deltaangle = deltaangle + ANG180; }
  let la = fineidx(lineangle); let da = fineidx(deltaangle);
  let movelen = AproxDistance(G.tmxmove, G.tmymove);
  let newlen = FixedMul(movelen, finecosine(da));
  G.tmxmove = FixedMul(newlen, finecosine(la));
  G.tmymove = FixedMul(newlen, finesine(la));
}

// ---------------------------------------------------------------- aiming (chapter 05 §8)
// the three tries of player attacks: straight, then 5.6 degrees left, then 5.6 degrees right (one call site of the trace)
fn aim_spread(t1: i32, an0: u32) -> i32 {
  var an = an0; var slope = 0;
  for (var k = 0; k < 3; k++) {
    if (k == 1) { an = an + (1u << 26u); }
    if (k == 2) { an = an - (2u << 26u); }
    slope = P_AimLineAttack(t1, an, 16 * 64 * FRACUNIT);
    G.aim_angle = an;
    if (G.linetarget != -1) { break; }
  }
  return slope;
}
fn P_AimLineAttack(t1: i32, angle: u32, distance: i32) -> i32 {
  let an = fineidx(angle);
  G.shootthing = t1;
  var sx = 0; var sy = 0; var sz = 0; var sh = 0;
  if (t1 >= 0) { sx = mo[t1].x; sy = mo[t1].y; sz = mo[t1].z; sh = mo[t1].height; }
  let x2 = sx + (distance >> 16u) * finecosine(an);
  let y2 = sy + (distance >> 16u) * finesine(an);
  G.shootz = sz + (sh >> 1u) + 8 * FRACUNIT;
  G.topslope = 40960; G.bottomslope = -40960;
  G.attackrange = distance;
  G.linetarget = -1;
  path_collect(sx, sy, x2, y2, PT_ADDLINES | PT_ADDTHINGS);
  loop { if (wd(30301)) { break; }
    let i = next_intercept(FRACUNIT);
    if (i < 0) { break; }
    let frac = G.intercepts[i].x; let idx = G.intercepts[i].z;
    if (G.intercepts[i].y != 0) {
      let ln = lines[idx];
      if ((ln.flags & ML_TWOSIDED) == 0) { break; }
      P_LineOpening(idx);
      if (G.openbottom >= G.opentop) { break; }
      let dist = FixedMul(G.attackrange, frac);
      let noback = ln.backsector == -1;
      if (noback || sectors[ln.frontsector].floorheight != sectors[ln.backsector].floorheight) {
        let slope = FixedDiv(G.openbottom - G.shootz, dist);
        if (slope > G.bottomslope) { G.bottomslope = slope; }
      }
      if (noback || sectors[ln.frontsector].ceilingheight != sectors[ln.backsector].ceilingheight) {
        let slope = FixedDiv(G.opentop - G.shootz, dist);
        if (slope < G.topslope) { G.topslope = slope; }
      }
      if (G.topslope <= G.bottomslope) { break; }
      continue;
    }
    let th = idx;
    if (th == G.shootthing) { continue; }
    if ((mo[th].flags & MF_SHOOTABLE) == 0) { continue; }
    let dist = FixedMul(G.attackrange, frac);
    var thingtopslope = FixedDiv(mo[th].z + mo[th].height - G.shootz, dist);
    if (thingtopslope < G.bottomslope) { continue; }
    var thingbottomslope = FixedDiv(mo[th].z - G.shootz, dist);
    if (thingbottomslope > G.topslope) { continue; }
    if (thingtopslope > G.topslope) { thingtopslope = G.topslope; }
    if (thingbottomslope < G.bottomslope) { thingbottomslope = G.bottomslope; }
    G.aimslope = (thingtopslope + thingbottomslope) / 2;
    G.linetarget = th;
    break;
  }
  if (G.linetarget != -1) { return G.aimslope; }
  return 0;
}
// shot traversal (chapter 05 §9); stops at the first hit. Returns the object to damage, or -1.
fn shoot_traverse() -> i32 {
  loop { if (wd(30342)) { break; }
    let i = next_intercept(FRACUNIT);
    if (i < 0) { return -1; }
    let ifrac = G.intercepts[i].x; let idx = G.intercepts[i].z;
    if (G.intercepts[i].y != 0) {
      let li = idx;
      if (lines[li].special != 0) { P_ShootSpecialLine(G.shootthing, li); }
      let ln = lines[li];
      var hit = false;
      if ((ln.flags & ML_TWOSIDED) == 0) { hit = true; }
      else {
        P_LineOpening(li);
        let dist = FixedMul(G.attackrange, ifrac);
        let noback = ln.backsector == -1;
        if (noback || sectors[ln.frontsector].floorheight != sectors[ln.backsector].floorheight) {
          let slope = FixedDiv(G.openbottom - G.shootz, dist);
          if (slope > G.aimslope) { hit = true; }
        }
        if (!hit && (noback || sectors[ln.frontsector].ceilingheight != sectors[ln.backsector].ceilingheight)) {
          let slope = FixedDiv(G.opentop - G.shootz, dist);
          if (slope < G.aimslope) { hit = true; }
        }
      }
      if (!hit) { continue; }
      let frac = ifrac - FixedDiv(4 * FRACUNIT, G.attackrange);
      let x = G.trace_x + FixedMul(G.trace_dx, frac);
      let y = G.trace_y + FixedMul(G.trace_dy, frac);
      let z = G.shootz + FixedMul(G.aimslope, FixedMul(frac, G.attackrange));
      let fs = sectors[ln.frontsector];
      if (fs.ceilingpic == G.skyflatnum) {
        if (z > fs.ceilingheight) { return -1; }
        if (ln.backsector != -1 && sectors[ln.backsector].ceilingpic == G.skyflatnum) { return -1; }
      }
      P_SpawnPuff(x, y, z);
      return -1;
    }
    let th = idx;
    if (th == G.shootthing) { continue; }
    if ((mo[th].flags & MF_SHOOTABLE) == 0) { continue; }
    let dist = FixedMul(G.attackrange, ifrac);
    let thingtopslope = FixedDiv(mo[th].z + mo[th].height - G.shootz, dist);
    if (thingtopslope < G.aimslope) { continue; }
    let thingbottomslope = FixedDiv(mo[th].z - G.shootz, dist);
    if (thingbottomslope > G.aimslope) { continue; }
    let frac = ifrac - FixedDiv(10 * FRACUNIT, G.attackrange);
    let x = G.trace_x + FixedMul(G.trace_dx, frac);
    let y = G.trace_y + FixedMul(G.trace_dy, frac);
    let z = G.shootz + FixedMul(G.aimslope, FixedMul(frac, G.attackrange));
    if ((mo[th].flags & MF_NO_BLOOD) != 0) { P_SpawnPuff(x, y, z); }
    else { P_SpawnBlood(x, y, z, G.la_damage); }
    if (G.la_damage != 0) { return th; }
    return -1;
  }
  return -1;
}
// start of a shot: sets up the trace; the machine then runs shoot_traverse and the damage
fn line_attack_setup(t1: i32, angle: u32, distance: i32, slope: i32, damage: i32) {
  let an = fineidx(angle);
  G.shootthing = t1; G.la_damage = damage;
  let x2 = mo[t1].x + (distance >> 16u) * finecosine(an);
  let y2 = mo[t1].y + (distance >> 16u) * finesine(an);
  G.shootz = mo[t1].z + (mo[t1].height >> 1u) + 8 * FRACUNIT;
  G.attackrange = distance;
  G.aimslope = slope;
  path_collect(mo[t1].x, mo[t1].y, x2, y2, PT_ADDLINES | PT_ADDTHINGS);
}

// ---------------------------------------------------------------- using (chapter 05 §10)
fn P_UseLines(p: i32) {
  let m = G.players[p].mo;
  G.usething = m;
  G.use_line = -1;
  let an = fineidx(mo[m].angle);
  let x1 = mo[m].x; let y1 = mo[m].y;
  let x2 = x1 + (USERANGE >> 16u) * finecosine(an);
  let y2 = y1 + (USERANGE >> 16u) * finesine(an);
  path_collect(x1, y1, x2, y2, PT_ADDLINES);
  loop { if (wd(30419)) { break; }
    let i = next_intercept(FRACUNIT);
    if (i < 0) { return; }
    let l = G.intercepts[i].z;
    if (lines[l].special == 0) {
      P_LineOpening(l);
      if (G.openrange <= 0) { S_StartSound(G.usething, SFX_NOWAY); return; }
      continue;
    }
    var side = 0;
    if (P_PointOnLineSide(mo[G.usething].x, mo[G.usething].y, l) == 1) { side = 1; }
    // the effect runs in the machine: the caller does mcall(L_LINESPECIAL) with (use_line, usething, use_side, 1)
    G.use_line = l; G.use_side = side;
    return;
  }
}

// ---------------------------------------------------------------- sight (chapter 05 §13)
fn P_DivlineSide(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> i32 {
  if (ndx == 0) {
    if (x == nx) { return 2; }
    if (x <= nx) { return select(0, 1, ndy > 0); }
    return select(0, 1, ndy < 0);
  }
  if (ndy == 0) {
    if (x == ny) { return 2; }
    if (y <= ny) { return select(0, 1, ndx < 0); }
    return select(0, 1, ndx > 0);
  }
  let dx = x - nx; let dy = y - ny;
  let left = (ndy >> 16u) * (dx >> 16u);
  let right = (dy >> 16u) * (ndx >> 16u);
  if (right < left) { return 0; }
  if (left == right) { return 2; }
  return 1;
}
fn P_CrossSubsector(num: i32) -> bool {
  let ss = subsectors[num];
  for (var k = 0; k < ss.numlines; k++) {
    let sg = segs[ss.firstline + k];
    let l = sg.linedef;
    if (lines[l].validcount == G.validcount) { continue; }
    lines[l].validcount = G.validcount;
    let ln = lines[l];
    let v1 = vertexes[ln.v1]; let v2 = vertexes[ln.v2];
    var s1 = P_DivlineSide(v1.x, v1.y, G.st_x, G.st_y, G.st_dx, G.st_dy);
    var s2 = P_DivlineSide(v2.x, v2.y, G.st_x, G.st_y, G.st_dx, G.st_dy);
    if (s1 == s2) { continue; }
    let ddx = v2.x - v1.x; let ddy = v2.y - v1.y;
    s1 = P_DivlineSide(G.st_x, G.st_y, v1.x, v1.y, ddx, ddy);
    s2 = P_DivlineSide(G.t2x, G.t2y, v1.x, v1.y, ddx, ddy);
    if (s1 == s2) { continue; }
    if ((ln.flags & ML_TWOSIDED) == 0 || ln.side1 == -1) { return false; }
    let front = sectors[sg.frontsector]; let back = sectors[sg.backsector];
    if (front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight) { continue; }
    var opentop: i32; var openbottom: i32;
    if (front.ceilingheight < back.ceilingheight) { opentop = front.ceilingheight; } else { opentop = back.ceilingheight; }
    if (front.floorheight > back.floorheight) { openbottom = front.floorheight; } else { openbottom = back.floorheight; }
    if (openbottom >= opentop) { return false; }
    let frac = P_InterceptVector(G.st_x, G.st_y, G.st_dx, G.st_dy, v1.x, v1.y, ddx, ddy);
    if (front.floorheight != back.floorheight) {
      let slope = FixedDiv(openbottom - G.sightzstart, frac);
      if (slope > G.s_bottomslope) { G.s_bottomslope = slope; }
    }
    if (front.ceilingheight != back.ceilingheight) {
      let slope = FixedDiv(opentop - G.sightzstart, frac);
      if (slope < G.s_topslope) { G.s_topslope = slope; }
    }
    if (G.s_topslope <= G.s_bottomslope) { return false; }
  }
  return true;
}
fn reject_bit(pnum: i32) -> bool {
  let byte = pnum >> 3u;
  var b = 0;
  if (byte < G.rejectlen + 16) { b = (MA[MA_REJECT + (byte >> 2u)] >> (u32(byte & 3) * 8u)) & 255; }
  return (b & (1 << u32(pnum & 7))) != 0;
}
fn P_CheckSight(t1: i32, t2: i32) -> bool {
  let s1 = sector_of(t1); let s2 = sector_of(t2);
  let pnum = s1 * G.numsectors + s2;
  if (reject_bit(pnum)) { return false; }
  G.validcount = G.validcount + 1;
  G.sightzstart = mo[t1].z + mo[t1].height - (mo[t1].height >> 2u);
  G.s_topslope = (mo[t2].z + mo[t2].height) - G.sightzstart;
  G.s_bottomslope = mo[t2].z - G.sightzstart;
  G.st_x = mo[t1].x; G.st_y = mo[t1].y; G.t2x = mo[t2].x; G.t2y = mo[t2].y;
  G.st_dx = mo[t2].x - mo[t1].x; G.st_dy = mo[t2].y - mo[t1].y;
  // depth-first walk of the node tree with an explicit stack: (node, phase, side)
  var stack: array<vec3<i32>, 96>;
  var top = 0;
  stack[0] = vec3<i32>(G.numnodes - 1, 0, 0);
  var result = true;   // result of the last finished call
  var iters = 0;
  loop { if (wd(30512)) { break; }
    iters = iters + 1;
    if (iters > 200000) { io.dbg[8] = t1; io.dbg[9] = t2; io.dbg[10] = top; io.dbg[11] = stack[top].x; io.dbg[12] = stack[top].y; io.dbg[13] = G.numnodes; io.dbg[14] = mo[t1].mtype; io.dbg[15] = mo[t2].mtype; fatal_error_code(30513); break; }
    if (top < 0) { break; }
    let e = stack[top];
    let bsp = e.x;
    if ((bsp & NF_SUBSECTOR) != 0) {
      var ssn = bsp & ~NF_SUBSECTOR;
      if (bsp == -1) { ssn = 0; }
      result = P_CrossSubsector(ssn);
      top = top - 1;
      continue;
    }
    let nd = nodes[bsp];
    if (e.y == 1 && !result) { top = top - 1; continue; }   // result false propagates
    var dside = -1;
    if (e.y < 2) { dside = P_DivlineSide(select(G.st_x, G.t2x, e.y == 1), select(G.st_y, G.t2y, e.y == 1), nd.x, nd.y, nd.dx, nd.dy); }
    if (e.y == 0) {
      var side = dside;
      if (side == 2) { side = 0; }
      stack[top] = vec3<i32>(bsp, 1, side);
      top = top + 1;
      stack[top] = vec3<i32>(nd.children[side], 0, 0);
      continue;
    }
    if (e.y == 1) {
      if (e.z == dside) { result = true; top = top - 1; continue; }
      stack[top] = vec3<i32>(bsp, 2, e.z);
      top = top + 1;
      stack[top] = vec3<i32>(nd.children[e.z ^ 1], 0, 0);
      continue;
    }
    // phase 2: result of the far side is the result
    top = top - 1;
  }
  return result;
}

// ---------------------------------------------------------------- noise (chapter 06 §1)
fn P_NoiseAlert(tgt: i32, emitter: i32) {
  G.validcount = G.validcount + 1;
  var stack: array<vec3<i32>, 256>;  // sector, soundblocks, next line index
  var top = 0;
  // enter the first sector
  var sec = sector_of(emitter); var blocks = 0;
  var entering = true;
  loop { if (wd(30552)) { break; }
    if (entering) {
      entering = false;
      if (!(sectors[sec].validcount == G.validcount && sectors[sec].soundtraversed <= blocks + 1)) {
        sectors[sec].validcount = G.validcount;
        sectors[sec].soundtraversed = blocks + 1;
        sectors[sec].soundtarget = tgt;
        if (top < 256) { stack[top] = vec3<i32>(sec, blocks, 0); top = top + 1; }
      }
    }
    if (top == 0) { break; }
    let e = stack[top - 1];
    let s = e.x;
    if (e.z >= sectors[s].linecount) { top = top - 1; continue; }
    stack[top - 1].z = e.z + 1;
    let check = MA[MA_LINEBUF + sectors[s].lines + e.z];
    let ln = lines[check];
    if ((ln.flags & ML_TWOSIDED) == 0) { continue; }
    if (ln.side1 == -1) { continue; }
    let f = sectors[ln.frontsector]; let b = sectors[ln.backsector];
    let opentop = min(f.ceilingheight, b.ceilingheight);
    let openbottom = max(f.floorheight, b.floorheight);
    if (opentop - openbottom <= 0) { continue; }
    var other: i32;
    if (sides[ln.side0].sector == s) { other = sides[ln.side1].sector; } else { other = sides[ln.side0].sector; }
    if ((ln.flags & ML_SOUNDBLOCK) != 0) {
      if (e.y == 0) { sec = other; blocks = 1; entering = true; }
    } else { sec = other; blocks = e.y; entering = true; }
  }
}
