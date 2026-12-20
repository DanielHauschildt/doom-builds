// sim_map.wgsl — position checks, moves, teleport placement, sliding, traces, aiming, shots, using, blasts,
// squeeze checks, sight and noise (spec 05, 06 §1). GPLv2.

const MAXRADIUS: i32 = 2097152;      // 32 units
const MELEERANGE: i32 = 4194304;     // 64 units
const MISSILERANGE: i32 = 134217728; // 2048 units
const USERANGE: i32 = 4194304;

fn mabs(a: i32) -> i32 { return iabs(a); }
fn sec_of(m: i32) -> i32 { return gs.mobjs[m].sector; }

// ------------------------------------------------------------ lines of a cell (spec 05 §2)
fn cell_lines_ofs(bx: i32, by: i32) -> i32 {
  if (bx < 0 || by < 0 || bx >= lvl.bmapwidth || by >= lvl.bmapheight) { return -1; }
  return lvl.blockmap[4 + by * lvl.bmapwidth + bx];
}
fn cell_things(bx: i32, by: i32) -> i32 {
  if (bx < 0 || by < 0 || bx >= lvl.bmapwidth || by >= lvl.bmapheight) { return -1; }
  let c = by * lvl.bmapwidth + bx;
  if (c >= MAXCELLS) { return -1; }
  return gs.blocklinks[c];
}
fn bmx(x: i32) -> i32 { return (x - lvl.bmaporgx) >> MAPBLOCKSHIFT; }
fn bmy(y: i32) -> i32 { return (y - lvl.bmaporgy) >> MAPBLOCKSHIFT; }

// PIT_CheckLine (spec 05 §3.3). returns false if blocking
fn check_line(ld: i32) -> bool {
  let l = &gs.lines[ld];
  if (gs.g.tmbbox[BOXRIGHT] <= (*l).bb_left || gs.g.tmbbox[BOXLEFT] >= (*l).bb_right ||
      gs.g.tmbbox[BOXTOP] <= (*l).bb_bottom || gs.g.tmbbox[BOXBOTTOM] >= (*l).bb_top) { return true; }
  if (box_on_line_side(gs.g.tmbbox[BOXTOP], gs.g.tmbbox[BOXBOTTOM], gs.g.tmbbox[BOXLEFT], gs.g.tmbbox[BOXRIGHT], ld) != -1) { return true; }
  if ((*l).side1 == -1) { return false; }
  let tm = gs.g.tmthing;
  if ((gs.mobjs[tm].flags & MF_MISSILE) == 0) {
    if (((*l).flags & ML_BLOCKING) != 0) { return false; }
    if (gs.mobjs[tm].player < 0 && ((*l).flags & ML_BLOCKMONSTERS) != 0) { return false; }
  }
  line_opening(ld);
  if (gs.g.opentop < gs.g.tmceilingz) { gs.g.tmceilingz = gs.g.opentop; gs.g.ceilingline = ld; }
  if (gs.g.openbottom > gs.g.tmfloorz) { gs.g.tmfloorz = gs.g.openbottom; }
  if (gs.g.lowfloor < gs.g.tmdropoffz) { gs.g.tmdropoffz = gs.g.lowfloor; }
  if ((*l).special != 0) {
    let n = gs.g.numspechit;
    if (n < MAXSPECHIT) { gs.g.spechit[n] = ld; }
    // more than 8 touched lines overwrite other values (spec 05 §14.1)
    let v = 0x01C09C98 + 62 * ld;
    switch (n) {
      case 8: { gs.g.tmbbox[BOXTOP] = v; }
      case 9: { gs.g.tmbbox[BOXBOTTOM] = v; }
      case 10: { gs.g.tmbbox[BOXLEFT] = v; }
      case 11: { gs.g.tmbbox[BOXRIGHT] = v; }
      case 12: { if (gs.m.in_cs != 0) { gs.g.crushchange = 1; } }
      case 13: { if (gs.m.in_cs != 0) { gs.g.nofit = 0; } }
      default: {}
    }
    gs.g.numspechit = n + 1;
  }
  return true;
}
// the line part of a position check (lines never call back)
fn check_lines() -> bool {
  let xl = bmx(gs.g.tmbbox[BOXLEFT]); let xh = bmx(gs.g.tmbbox[BOXRIGHT]);
  let yl = bmy(gs.g.tmbbox[BOXBOTTOM]); let yh = bmy(gs.g.tmbbox[BOXTOP]);
  for (var bx = xl; bx <= xh; bx++) {
    for (var by = yl; by <= yh; by++) {
      var o = cell_lines_ofs(bx, by);
      if (o < 0) { continue; }
      for (var k = 0; k < 4096; k++) {
        if (o >= lvl.numblockmap) { break; }
        let ld = lvl.blockmap[o];
        if (ld == -1) { break; }
        o += 1;
        if (ld < 0 || ld >= lvl.numlines) { continue; }
        if (gs.lines[ld].validcount == gs.g.validcount) { continue; }
        gs.lines[ld].validcount = gs.g.validcount;
        if (!check_line(ld)) { return false; }
      }
    }
  }
  return true;
}
fn setup_check(m: i32, x: i32, y: i32) {
  gs.g.tmthing = m; gs.g.tmflags = gs.mobjs[m].flags;
  gs.g.tmx = x; gs.g.tmy = y;
  let r = gs.mobjs[m].radius;
  gs.g.tmbbox[BOXTOP] = y + r; gs.g.tmbbox[BOXBOTTOM] = y - r;
  gs.g.tmbbox[BOXRIGHT] = x + r; gs.g.tmbbox[BOXLEFT] = x - r;
  let sec = sector_at(x, y);
  gs.g.ceilingline = -1;
  gs.g.tmfloorz = gs.sectors[sec].floorh; gs.g.tmdropoffz = gs.sectors[sec].floorh;
  gs.g.tmceilingz = gs.sectors[sec].ceilh;
  gs.g.validcount += 1;
  gs.g.numspechit = 0;
}

// P_CheckPosition (spec 05 §3). locals: 0 m 1 x 2 y 3 xl 4 xh 5 yl 6 yh 7 bx 8 by 9 thing
fn m_checkpos() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: {
        let m = L(0);
        setup_check(m, L(1), L(2));
        if ((gs.g.tmflags & MF_NO_CLIPPING) != 0) { ret(1); return; }
        SL(3, bmx(gs.g.tmbbox[BOXLEFT] - MAXRADIUS)); SL(4, bmx(gs.g.tmbbox[BOXRIGHT] + MAXRADIUS));
        SL(5, bmy(gs.g.tmbbox[BOXBOTTOM] - MAXRADIUS)); SL(6, bmy(gs.g.tmbbox[BOXTOP] + MAXRADIUS));
        SL(7, L(3)); SL(8, L(5)); SL(9, cell_things(L(3), L(5)));
        pc = 1;
      }
      case 1: { // next thing
        if (L(7) > L(4)) { if (check_lines()) { ret(1); } else { ret(0); } return; }
        let th = L(9);
        if (th == -1) {
          var by = L(8) + 1; var bx = L(7);
          if (by > L(6)) { by = L(5); bx += 1; }
          SL(7, bx); SL(8, by);
          if (bx <= L(4)) { SL(9, cell_things(bx, by)); }
          continue;
        }
        // PIT_CheckThing
        let tm = gs.g.tmthing;
        let fl = gs.mobjs[th].flags;
        if ((fl & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE)) == 0) { pc = 2; continue; }
        let blockdist = gs.mobjs[th].radius + gs.mobjs[tm].radius;
        if (mabs(gs.mobjs[th].x - gs.g.tmx) >= blockdist || mabs(gs.mobjs[th].y - gs.g.tmy) >= blockdist) { pc = 2; continue; }
        if (th == tm) { pc = 2; continue; }
        if ((gs.mobjs[tm].flags & MF_CHARGING) != 0) {
          let damage = ((p_random() % 8) + 1) * mi(gs.mobjs[tm].mtype, MI_DAMAGE);
          call(F_DAMAGE, 3, th, tm, tm, damage); return;
        }
        if ((gs.mobjs[tm].flags & MF_MISSILE) != 0) {
          if (gs.mobjs[tm].z > gs.mobjs[th].z + gs.mobjs[th].height) { pc = 2; continue; }
          if (gs.mobjs[tm].z + gs.mobjs[tm].height < gs.mobjs[th].z) { pc = 2; continue; }
          let tg = gs.mobjs[tm].targ;
          if (tg >= 0) {
            let tt = gs.mobjs[tg].mtype; let ht = gs.mobjs[th].mtype;
            if (tt == ht || (tt == MT_HELL_KNIGHT && ht == MT_BARON) || (tt == MT_BARON && ht == MT_HELL_KNIGHT)) {
              if (th == tg) { pc = 2; continue; }
              if (ht != MT_PLAYER) { ret(0); return; }
            }
          }
          if ((fl & MF_SHOOTABLE) == 0) {
            if ((fl & MF_SOLID) != 0) { ret(0); return; }
            pc = 2; continue;
          }
          let damage = ((p_random() % 8) + 1) * mi(gs.mobjs[tm].mtype, MI_DAMAGE);
          call(F_DAMAGE, 4, th, tm, tg, damage); return;
        }
        if ((fl & MF_PICKUP) != 0) {
          let solid = (fl & MF_SOLID) != 0;
          if ((gs.g.tmflags & MF_PICKS_UP_ITEMS) != 0) { touch_special_thing(th, tm); }
          if (solid) { ret(0); return; }
          pc = 2; continue;
        }
        if ((fl & MF_SOLID) != 0) { ret(0); return; }
        pc = 2;
      }
      case 2: { // advance to the next object in the list the current one is in
        SL(9, gs.mobjs[L(9)].bnext);
        pc = 1;
      }
      case 3: { // after a charging soul hit something
        let tm = gs.g.tmthing;
        gs.mobjs[tm].flags &= ~MF_CHARGING;
        gs.mobjs[tm].momx = 0; gs.mobjs[tm].momy = 0; gs.mobjs[tm].momz = 0;
        call(F_SETSTATE, 5, tm, mi(gs.mobjs[tm].mtype, MI_SPAWNSTATE), 0, 0); return;
      }
      case 4: { ret(0); return; }
      case 5: { ret(0); return; }
      default: { ret(0); return; }
    }
  }
}

// P_TryMove (spec 05 §4). locals 0 m 1 x 2 y 3 oldx 4 oldy
fn m_trymove() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: { gs.g.floatok = 0; call(F_CHECKPOS, 1, L(0), L(1), L(2), 0); return; }
      case 1: {
        if (gs.m.rv == 0) { ret(0); return; }
        let m = L(0);
        let fl = gs.mobjs[m].flags;
        if ((fl & MF_NO_CLIPPING) == 0) {
          if (gs.g.tmceilingz - gs.g.tmfloorz < gs.mobjs[m].height) { ret(0); return; }
          gs.g.floatok = 1;
          if ((fl & MF_TELEPORTING) == 0 && gs.g.tmceilingz - gs.mobjs[m].z < gs.mobjs[m].height) { ret(0); return; }
          if ((fl & MF_TELEPORTING) == 0 && gs.g.tmfloorz - gs.mobjs[m].z > 24 * FRACUNIT) { ret(0); return; }
          if ((fl & (MF_CROSSES_LEDGES | MF_FLOATS)) == 0 && gs.g.tmfloorz - gs.g.tmdropoffz > 24 * FRACUNIT) { ret(0); return; }
        }
        unset_thing_position(m);
        SL(3, gs.mobjs[m].x); SL(4, gs.mobjs[m].y);
        gs.mobjs[m].floorz = gs.g.tmfloorz; gs.mobjs[m].ceilingz = gs.g.tmceilingz;
        gs.mobjs[m].x = L(1); gs.mobjs[m].y = L(2);
        set_thing_position(m);
        if ((fl & (MF_TELEPORTING | MF_NO_CLIPPING)) != 0) { ret(1); return; }
        pc = 2;
      }
      case 2: { // crossed lines, last touched first
        let n = gs.g.numspechit;
        gs.g.numspechit = n - 1;
        if (n == 0) { ret(1); return; }
        if (n < 0) { ret(1); return; }   // already below 0 after a check within the check
        let k = n - 1;
        if (k >= MAXSPECHIT) { continue; }
        let ld = gs.g.spechit[k];
        let m = L(0);
        let side = point_on_line_side(gs.mobjs[m].x, gs.mobjs[m].y, ld);
        let oldside = point_on_line_side(L(3), L(4), ld);
        if (side != oldside && gs.lines[ld].special != 0) {
          call(F_SPECIAL, 2, ld, oldside, m, 0); return;
        }
      }
      default: { ret(1); return; }
    }
  }
}

// P_TeleportMove (spec 05 §5). locals 0 m 1 x 2 y 3 xl 4 xh 5 yl 6 yh 7 bx 8 by 9 thing
fn m_telemove() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: {
        setup_check(L(0), L(1), L(2));
        SL(3, bmx(gs.g.tmbbox[BOXLEFT] - MAXRADIUS)); SL(4, bmx(gs.g.tmbbox[BOXRIGHT] + MAXRADIUS));
        SL(5, bmy(gs.g.tmbbox[BOXBOTTOM] - MAXRADIUS)); SL(6, bmy(gs.g.tmbbox[BOXTOP] + MAXRADIUS));
        SL(7, L(3)); SL(8, L(5)); SL(9, cell_things(L(3), L(5)));
        pc = 1;
      }
      case 1: {
        if (L(7) > L(4)) {
          let m = L(0);
          unset_thing_position(m);
          gs.mobjs[m].floorz = gs.g.tmfloorz; gs.mobjs[m].ceilingz = gs.g.tmceilingz;
          gs.mobjs[m].x = L(1); gs.mobjs[m].y = L(2);
          set_thing_position(m);
          ret(1); return;
        }
        let th = L(9);
        if (th == -1) {
          var by = L(8) + 1; var bx = L(7);
          if (by > L(6)) { by = L(5); bx += 1; }
          SL(7, bx); SL(8, by);
          if (bx <= L(4)) { SL(9, cell_things(bx, by)); }
          continue;
        }
        let tm = gs.g.tmthing;
        if ((gs.mobjs[th].flags & MF_SHOOTABLE) == 0) { pc = 2; continue; }
        let blockdist = gs.mobjs[th].radius + gs.mobjs[tm].radius;
        if (mabs(gs.mobjs[th].x - gs.g.tmx) >= blockdist || mabs(gs.mobjs[th].y - gs.g.tmy) >= blockdist) { pc = 2; continue; }
        if (th == tm) { pc = 2; continue; }
        if (gs.mobjs[tm].player < 0 && gs.g.gamemap != 30) { ret(0); return; }
        call(F_DAMAGE, 2, th, tm, tm, 10000); return;
      }
      case 2: { SL(9, gs.mobjs[L(9)].bnext); pc = 1; }
      default: { ret(0); return; }
    }
  }
}

// ------------------------------------------------------------ traces (spec 05 §7)
// collects crossings into gs.g.intercepts; flags: 1 lines, 2 things
const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;

fn add_intercept(frac: i32, isline: i32, d: i32) {
  let n = gs.g.numintercepts;
  if (n < MAXINTERCEPTS) { gs.g.intercepts[n] = Intercept(frac, isline, d, 0); }
  gs.g.numintercepts = n + 1;
  // more than 130 crossings overwrite other values (spec 05 §14.2)
  let c = n + 1;
  if (c >= 131) {
    switch (c) {
      case 131: { gs.g.openbottom = isline; }
      case 143: { gs.g.bulletslope = isline; }
      case 145: {
        let lo = (frac << 16) >> 16; let hi = frac >> 16;
        gs.g.playerstarts[0].angle = lo; gs.g.playerstarts[0].ttype = hi; gs.g.playerstarts[0].options = isline;
        gs.g.playerstarts[1].x = 0;
      }
      case 146: {
        let lo = (frac << 16) >> 16; let hi = frac >> 16;
        gs.g.playerstarts[1].ttype = lo; gs.g.playerstarts[1].options = hi;
        gs.g.playerstarts[2].x = isline; gs.g.playerstarts[2].y = 0;
      }
      case 147: {
        let lo = (frac << 16) >> 16; let hi = frac >> 16;
        gs.g.playerstarts[2].options = lo;
        gs.g.playerstarts[3].x = hi; gs.g.playerstarts[3].y = isline; gs.g.playerstarts[3].angle = 0;
      }
      case 148: { lvl.bmapwidth = isline; }
      case 149: { lvl.bmaporgx = frac; lvl.bmaporgy = isline; }
      case 150: { lvl.bmapheight = frac; }
      default: {}
    }
  }
}

fn add_line_intercepts(ld: i32) {
  let l = &gs.lines[ld];
  var s1: i32; var s2: i32;
  if (gs.g.tr_dx > FRACUNIT * 16 || gs.g.tr_dy > FRACUNIT * 16 || gs.g.tr_dx < -FRACUNIT * 16 || gs.g.tr_dy < -FRACUNIT * 16) {
    s1 = point_on_divline_side((*l).v1x, (*l).v1y, gs.g.tr_x, gs.g.tr_y, gs.g.tr_dx, gs.g.tr_dy);
    s2 = point_on_divline_side((*l).v2x, (*l).v2y, gs.g.tr_x, gs.g.tr_y, gs.g.tr_dx, gs.g.tr_dy);
  } else {
    s1 = point_on_line_side(gs.g.tr_x, gs.g.tr_y, ld);
    s2 = point_on_line_side(gs.g.tr_x + gs.g.tr_dx, gs.g.tr_y + gs.g.tr_dy, ld);
  }
  if (s1 == s2) { return; }
  let frac = intercept_vector(gs.g.tr_x, gs.g.tr_y, gs.g.tr_dx, gs.g.tr_dy, (*l).v1x, (*l).v1y, (*l).dx, (*l).dy);
  if (frac < 0) { return; }
  add_intercept(frac, 1, ld);
}
fn add_thing_intercepts(t: i32) {
  let tracepositive = (gs.g.tr_dx ^ gs.g.tr_dy) > 0;
  let m = &gs.mobjs[t];
  var x1: i32; var y1: i32; var x2: i32; var y2: i32;
  if (tracepositive) {
    x1 = (*m).x - (*m).radius; y1 = (*m).y + (*m).radius;
    x2 = (*m).x + (*m).radius; y2 = (*m).y - (*m).radius;
  } else {
    x1 = (*m).x - (*m).radius; y1 = (*m).y - (*m).radius;
    x2 = (*m).x + (*m).radius; y2 = (*m).y + (*m).radius;
  }
  let s1 = point_on_divline_side(x1, y1, gs.g.tr_x, gs.g.tr_y, gs.g.tr_dx, gs.g.tr_dy);
  let s2 = point_on_divline_side(x2, y2, gs.g.tr_x, gs.g.tr_y, gs.g.tr_dx, gs.g.tr_dy);
  if (s1 == s2) { return; }
  let frac = intercept_vector(gs.g.tr_x, gs.g.tr_y, gs.g.tr_dx, gs.g.tr_dy, x1, y1, x2 - x1, y2 - y1);
  if (frac < 0) { return; }
  add_intercept(frac, 0, t);
}
fn cell_add(mapx: i32, mapy: i32, flags: i32) {
  if ((flags & PT_ADDLINES) != 0) {
    var o = cell_lines_ofs(mapx, mapy);
    if (o >= 0) {
      for (var k = 0; k < 4096; k++) {
        if (o >= lvl.numblockmap) { break; }
        let ld = lvl.blockmap[o];
        if (ld == -1) { break; }
        o += 1;
        if (ld < 0 || ld >= lvl.numlines) { continue; }
        if (gs.lines[ld].validcount == gs.g.validcount) { continue; }
        gs.lines[ld].validcount = gs.g.validcount;
        add_line_intercepts(ld);
      }
    }
  }
  if ((flags & PT_ADDTHINGS) != 0) {
    var t = cell_things(mapx, mapy);
    for (var k = 0; k < MAXMOBJS && t != -1; k++) { add_thing_intercepts(t); t = gs.mobjs[t].bnext; }
  }
}
// P_PathTraverse, collecting part (spec 05 §7.1)
fn path_collect(x1i: i32, y1i: i32, x2i: i32, y2i: i32, flags: i32) {
  var x1 = x1i; var y1 = y1i; var x2 = x2i; var y2 = y2i;
  gs.g.validcount += 1;
  gs.g.numintercepts = 0;
  if (((x1 - lvl.bmaporgx) & (128 * FRACUNIT - 1)) == 0) { x1 += FRACUNIT; }
  if (((y1 - lvl.bmaporgy) & (128 * FRACUNIT - 1)) == 0) { y1 += FRACUNIT; }
  gs.g.tr_x = x1; gs.g.tr_y = y1; gs.g.tr_dx = x2 - x1; gs.g.tr_dy = y2 - y1;
  x1 -= lvl.bmaporgx; y1 -= lvl.bmaporgy;
  let xt1 = x1 >> MAPBLOCKSHIFT; let yt1 = y1 >> MAPBLOCKSHIFT;
  x2 -= lvl.bmaporgx; y2 -= lvl.bmaporgy;
  let xt2 = x2 >> MAPBLOCKSHIFT; let yt2 = y2 >> MAPBLOCKSHIFT;
  var mapxstep: i32; var mapystep: i32; var partial: i32; var ystep: i32; var xstep: i32;
  var yintercept: i32; var xintercept: i32;
  if (xt2 > xt1) { mapxstep = 1; partial = FRACUNIT - ((x1 >> 7u) & (FRACUNIT - 1)); ystep = fixdiv(y2 - y1, iabs(x2 - x1)); }
  else if (xt2 < xt1) { mapxstep = -1; partial = (x1 >> 7u) & (FRACUNIT - 1); ystep = fixdiv(y2 - y1, iabs(x2 - x1)); }
  else { mapxstep = 0; partial = FRACUNIT; ystep = 256 * FRACUNIT; }
  yintercept = (y1 >> 7u) + fixmul(partial, ystep);
  if (yt2 > yt1) { mapystep = 1; partial = FRACUNIT - ((y1 >> 7u) & (FRACUNIT - 1)); xstep = fixdiv(x2 - x1, iabs(y2 - y1)); }
  else if (yt2 < yt1) { mapystep = -1; partial = (y1 >> 7u) & (FRACUNIT - 1); xstep = fixdiv(x2 - x1, iabs(y2 - y1)); }
  else { mapystep = 0; partial = FRACUNIT; xstep = 256 * FRACUNIT; }
  xintercept = (x1 >> 7u) + fixmul(partial, xstep);
  var mapx = xt1; var mapy = yt1;
  for (var count = 0; count < 64; count++) {
    cell_add(mapx, mapy, flags);
    if (mapx == xt2 && mapy == yt2) { break; }
    if ((yintercept >> 16u) == mapy) { yintercept += ystep; mapx += mapxstep; }
    else if ((xintercept >> 16u) == mapx) { xintercept += xstep; mapy += mapystep; }
  }
}
// picks the nearest crossing that is left (P_TraverseIntercepts step); -1 if none within the trace
fn next_intercept() -> i32 {
  var dist = MAXINT; var best = -1;
  let n = min(gs.g.numintercepts, MAXINTERCEPTS);
  for (var i = 0; i < n; i++) {
    if (gs.g.intercepts[i].frac < dist) { dist = gs.g.intercepts[i].frac; best = i; }
  }
  if (dist > FRACUNIT) { return -1; }
  return best;
}

// ------------------------------------------------------------ aiming (spec 05 §8), a leaf
fn aim_traverse_cb(ii: i32) -> bool {
  let inr = gs.g.intercepts[ii];
  if (inr.isline != 0) {
    let li = inr.d;
    if ((gs.lines[li].flags & ML_TWOSIDED) == 0) { return false; }
    line_opening(li);
    if (gs.g.openbottom >= gs.g.opentop) { return false; }
    let dist = fixmul(gs.g.attackrange, inr.frac);
    let f = gs.lines[li].front; let b = gs.lines[li].back;
    var floordiff = true; var ceildiff = true;
    if (b >= 0) { floordiff = gs.sectors[f].floorh != gs.sectors[b].floorh; ceildiff = gs.sectors[f].ceilh != gs.sectors[b].ceilh; }
    if (floordiff) {
      let slope = fixdiv(gs.g.openbottom - gs.g.shootz, dist);
      if (slope > gs.g.bottomslope) { gs.g.bottomslope = slope; }
    }
    if (ceildiff) {
      let slope = fixdiv(gs.g.opentop - gs.g.shootz, dist);
      if (slope < gs.g.topslope) { gs.g.topslope = slope; }
    }
    if (gs.g.topslope <= gs.g.bottomslope) { return false; }
    return true;
  }
  let th = inr.d;
  if (th == gs.g.shootthing) { return true; }
  if ((gs.mobjs[th].flags & MF_SHOOTABLE) == 0) { return true; }
  let dist = fixmul(gs.g.attackrange, inr.frac);
  var thingtopslope = fixdiv(gs.mobjs[th].z + gs.mobjs[th].height - gs.g.shootz, dist);
  if (thingtopslope < gs.g.bottomslope) { return true; }
  var thingbottomslope = fixdiv(gs.mobjs[th].z - gs.g.shootz, dist);
  if (thingbottomslope > gs.g.topslope) { return true; }
  if (thingtopslope > gs.g.topslope) { thingtopslope = gs.g.topslope; }
  if (thingbottomslope < gs.g.bottomslope) { thingbottomslope = gs.g.bottomslope; }
  gs.g.aimslope = (thingtopslope + thingbottomslope) / 2;
  gs.g.linetarget = th;
  return false;
}
fn mobj_xyzh(m: i32) -> vec4<i32> {
  if (m < 0) { return vec4<i32>(0, 0, 0, 0); }
  return vec4<i32>(gs.mobjs[m].x, gs.mobjs[m].y, gs.mobjs[m].z, gs.mobjs[m].height);
}
fn aim_line_attack(t1: i32, angle: u32, distance: i32) -> i32 {
  let a = ang_fine(angle);
  gs.g.shootthing = t1;
  let p = mobj_xyzh(t1);
  let x2 = p.x + (distance >> 16u) * finecosine(a);
  let y2 = p.y + (distance >> 16u) * finesine(a);
  gs.g.shootz = p.z + (p.w >> 1u) + 8 * FRACUNIT;
  gs.g.topslope = 100 * FRACUNIT / 160;
  gs.g.bottomslope = -100 * FRACUNIT / 160;
  gs.g.attackrange = distance;
  gs.g.linetarget = -1;
  path_collect(p.x, p.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS);
  let n = gs.g.numintercepts;
  for (var c = 0; c < n && c < MAXINTERCEPTS; c++) {
    let i = next_intercept();
    if (i < 0) { break; }
    if (!aim_traverse_cb(i)) { break; }
    gs.g.intercepts[i].frac = MAXINT;
  }
  if (gs.g.linetarget >= 0) { return gs.g.aimslope; }
  return 0;
}

// ------------------------------------------------------------ shots (spec 05 §9). locals 0 t1 1 angle 2 distance 3 slope 4 damage 5 count
fn hitpoint(frac: i32) -> vec3<i32> {
  let x = gs.g.tr_x + fixmul(gs.g.tr_dx, frac);
  let y = gs.g.tr_y + fixmul(gs.g.tr_dy, frac);
  let z = gs.g.shootz + fixmul(gs.g.aimslope, fixmul(frac, gs.g.attackrange));
  return vec3<i32>(x, y, z);
}
fn m_lineattack() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: {
        let t1 = L(0);
        let a = ang_fine(u32(L(1)));
        gs.g.shootthing = t1;
        gs.g.la_damage = L(4);
        let p = mobj_xyzh(t1);
        let x2 = p.x + (L(2) >> 16u) * finecosine(a);
        let y2 = p.y + (L(2) >> 16u) * finesine(a);
        gs.g.shootz = p.z + (p.w >> 1u) + 8 * FRACUNIT;
        gs.g.attackrange = L(2);
        gs.g.aimslope = L(3);
        path_collect(p.x, p.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS);
        SL(5, gs.g.numintercepts);
        pc = 1;
      }
      case 1: {
        let cnt = L(5);
        if (cnt <= 0) { ret(0); return; }
        SL(5, cnt - 1);
        let ii = next_intercept();
        if (ii < 0) { ret(0); return; }
        SL(6, ii);
        let inr = gs.g.intercepts[ii];
        if (inr.isline != 0 && gs.lines[inr.d].special != 0) { call(F_SPECIAL, 3, inr.d, 0, gs.g.shootthing, 2); return; }
        pc = 3;
      }
      case 3: {
        let ii = L(6);
        let inr = gs.g.intercepts[ii];
        if (inr.isline != 0) {
          let li = inr.d;
          var hit = false;
          if ((gs.lines[li].flags & ML_TWOSIDED) == 0) { hit = true; }
          else {
            line_opening(li);
            let dist = fixmul(gs.g.attackrange, inr.frac);
            let f = gs.lines[li].front; let b = gs.lines[li].back;
            var floordiff = true; var ceildiff = true;
            if (b >= 0) { floordiff = gs.sectors[f].floorh != gs.sectors[b].floorh; ceildiff = gs.sectors[f].ceilh != gs.sectors[b].ceilh; }
            if (floordiff) { if (fixdiv(gs.g.openbottom - gs.g.shootz, dist) > gs.g.aimslope) { hit = true; } }
            if (!hit && ceildiff) { if (fixdiv(gs.g.opentop - gs.g.shootz, dist) < gs.g.aimslope) { hit = true; } }
          }
          if (!hit) { gs.g.intercepts[ii].frac = MAXINT; pc = 1; continue; }
          // hit line
          let frac = inr.frac - fixdiv(4 * FRACUNIT, gs.g.attackrange);
          let hp = hitpoint(frac);
          let f = gs.lines[li].front;
          if (gs.sectors[f].ceilpic == lvl.skyflat) {
            if (hp.z > gs.sectors[f].ceilh) { ret(0); return; }
            let b = gs.lines[li].back;
            if (b >= 0 && gs.sectors[b].ceilpic == lvl.skyflat) { ret(0); return; }
          }
          spawn_puff(hp.x, hp.y, hp.z);
          ret(0); return;
        }
        let th = inr.d;
        if (th == gs.g.shootthing) { gs.g.intercepts[ii].frac = MAXINT; pc = 1; continue; }
        if ((gs.mobjs[th].flags & MF_SHOOTABLE) == 0) { gs.g.intercepts[ii].frac = MAXINT; pc = 1; continue; }
        let dist = fixmul(gs.g.attackrange, inr.frac);
        let thingtopslope = fixdiv(gs.mobjs[th].z + gs.mobjs[th].height - gs.g.shootz, dist);
        if (thingtopslope < gs.g.aimslope) { gs.g.intercepts[ii].frac = MAXINT; pc = 1; continue; }
        let thingbottomslope = fixdiv(gs.mobjs[th].z - gs.g.shootz, dist);
        if (thingbottomslope > gs.g.aimslope) { gs.g.intercepts[ii].frac = MAXINT; pc = 1; continue; }
        let frac = inr.frac - fixdiv(10 * FRACUNIT, gs.g.attackrange);
        let hp = hitpoint(frac);
        if ((gs.mobjs[th].flags & MF_NO_BLOOD) != 0) { spawn_puff(hp.x, hp.y, hp.z); }
        else { spawn_blood(hp.x, hp.y, hp.z, gs.g.la_damage); }
        if (gs.g.la_damage != 0) { call(F_DAMAGE, 2, th, gs.g.shootthing, gs.g.shootthing, gs.g.la_damage); return; }
        ret(0); return;
      }
      default: { ret(0); return; }
    }
  }
}

// ------------------------------------------------------------ using (spec 05 §10), a leaf
fn use_lines(p: i32) -> i32 {
  let mo = gs.players[p].mo;
  gs.g.usething = mo;
  let a = ang_fine(gs.mobjs[mo].angle);
  let x1 = gs.mobjs[mo].x; let y1 = gs.mobjs[mo].y;
  let x2 = x1 + (USERANGE >> 16u) * finecosine(a);
  let y2 = y1 + (USERANGE >> 16u) * finesine(a);
  path_collect(x1, y1, x2, y2, PT_ADDLINES);
  let n = gs.g.numintercepts;
  for (var c = 0; c < n && c < MAXINTERCEPTS; c++) {
    let i = next_intercept();
    if (i < 0) { break; }
    let li = gs.g.intercepts[i].d;
    if (gs.lines[li].special == 0) {
      line_opening(li);
      if (gs.g.openrange <= 0) { s_start(mo, SFX_NOWAY); break; }
      gs.g.intercepts[i].frac = MAXINT;
      continue;
    }
    var side = 0;
    if (point_on_line_side(gs.mobjs[mo].x, gs.mobjs[mo].y, li) == 1) { side = 1; }
    return li * 2 + side;
  }
  return -1;
}

// ------------------------------------------------------------ sliding (spec 05 §6). leaf trace + machine moves
fn slide_traverse_cb(ii: i32) -> bool {
  let inr = gs.g.intercepts[ii];
  let li = inr.d;
  let sm = gs.g.slidemo;
  var blocking = false;
  if ((gs.lines[li].flags & ML_TWOSIDED) == 0) {
    if (point_on_line_side(gs.mobjs[sm].x, gs.mobjs[sm].y, li) != 0) { return true; }
    blocking = true;
  } else {
    line_opening(li);
    if (gs.g.openrange < gs.mobjs[sm].height) { blocking = true; }
    else if (gs.g.opentop - gs.mobjs[sm].z < gs.mobjs[sm].height) { blocking = true; }
    else if (gs.g.openbottom - gs.mobjs[sm].z > 24 * FRACUNIT) { blocking = true; }
  }
  if (!blocking) { return true; }
  if (inr.frac < gs.g.bestslidefrac) {
    gs.g.secondslidefrac = gs.g.bestslidefrac; gs.g.secondslideline = gs.g.bestslideline;
    gs.g.bestslidefrac = inr.frac; gs.g.bestslideline = li;
  }
  return false;
}
fn slide_trace(x1: i32, y1: i32, x2: i32, y2: i32) {
  path_collect(x1, y1, x2, y2, PT_ADDLINES);
  let n = gs.g.numintercepts;
  for (var c = 0; c < n && c < MAXINTERCEPTS; c++) {
    let i = next_intercept();
    if (i < 0) { break; }
    if (!slide_traverse_cb(i)) { break; }
    gs.g.intercepts[i].frac = MAXINT;
  }
}
fn hit_slide_line(ld: i32) {
  let sm = gs.g.slidemo;
  if (gs.lines[ld].slopetype == ST_HORIZONTAL) { gs.g.tmymove = 0; return; }
  if (gs.lines[ld].slopetype == ST_VERTICAL) { gs.g.tmxmove = 0; return; }
  let side = point_on_line_side(gs.mobjs[sm].x, gs.mobjs[sm].y, ld);
  var lineangle = point_to_angle2(0, 0, gs.lines[ld].dx, gs.lines[ld].dy);
  if (side == 1) { lineangle += ANG180; }
  let moveangle = point_to_angle2(0, 0, gs.g.tmxmove, gs.g.tmymove);
  var deltaangle = moveangle - lineangle;
  if (deltaangle > ANG180) { deltaangle += ANG180; }
  let la = ang_fine(lineangle); let da = ang_fine(deltaangle);
  let movelen = aprox_dist(gs.g.tmxmove, gs.g.tmymove);
  let newlen = fixmul(movelen, finecosine(da));
  gs.g.tmxmove = fixmul(newlen, finecosine(la));
  gs.g.tmymove = fixmul(newlen, finesine(la));
}
// locals 0 mo 1 hitcount 2 phase
fn m_slide() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: { gs.g.slidemo = L(0); SL(1, 0); pc = 1; }
      case 1: { // retry
        let mo = L(0);
        let hc = L(1) + 1; SL(1, hc);
        if (hc == 3) { pc = 10; continue; }   // stairstep
        var leadx: i32; var trailx: i32; var leady: i32; var traily: i32;
        let r = gs.mobjs[mo].radius;
        if (gs.mobjs[mo].momx > 0) { leadx = gs.mobjs[mo].x + r; trailx = gs.mobjs[mo].x - r; }
        else { leadx = gs.mobjs[mo].x - r; trailx = gs.mobjs[mo].x + r; }
        if (gs.mobjs[mo].momy > 0) { leady = gs.mobjs[mo].y + r; traily = gs.mobjs[mo].y - r; }
        else { leady = gs.mobjs[mo].y - r; traily = gs.mobjs[mo].y + r; }
        gs.g.bestslidefrac = FRACUNIT + 1;
        let mx = gs.mobjs[mo].momx; let my = gs.mobjs[mo].momy;
        for (var k = 0; k < 3; k++) {
          var sx = leadx; var sy = leady;
          if (k == 1) { sx = trailx; } else if (k == 2) { sy = traily; }
          slide_trace(sx, sy, sx + mx, sy + my);
        }
        if (gs.g.bestslidefrac == FRACUNIT + 1) { pc = 10; continue; }
        gs.g.bestslidefrac -= 0x800;
        if (gs.g.bestslidefrac > 0) {
          let newx = fixmul(mx, gs.g.bestslidefrac);
          let newy = fixmul(my, gs.g.bestslidefrac);
          call(F_TRYMOVE, 2, mo, gs.mobjs[mo].x + newx, gs.mobjs[mo].y + newy, 0); return;
        }
        pc = 3;
      }
      case 2: { if (gs.m.rv == 0) { pc = 10; continue; } pc = 3; }
      case 3: {
        let mo = L(0);
        gs.g.bestslidefrac = FRACUNIT - (gs.g.bestslidefrac + 0x800);
        if (gs.g.bestslidefrac > FRACUNIT) { gs.g.bestslidefrac = FRACUNIT; }
        if (gs.g.bestslidefrac <= 0) { ret(0); return; }
        gs.g.tmxmove = fixmul(gs.mobjs[mo].momx, gs.g.bestslidefrac);
        gs.g.tmymove = fixmul(gs.mobjs[mo].momy, gs.g.bestslidefrac);
        hit_slide_line(gs.g.bestslideline);
        gs.mobjs[mo].momx = gs.g.tmxmove; gs.mobjs[mo].momy = gs.g.tmymove;
        call(F_TRYMOVE, 4, mo, gs.mobjs[mo].x + gs.g.tmxmove, gs.mobjs[mo].y + gs.g.tmymove, 0); return;
      }
      case 4: { if (gs.m.rv == 0) { pc = 1; continue; } ret(0); return; }
      case 10: { // stairstep
        let mo = L(0);
        call(F_TRYMOVE, 11, mo, gs.mobjs[mo].x, gs.mobjs[mo].y + gs.mobjs[mo].momy, 0); return;
      }
      case 11: {
        if (gs.m.rv != 0) { ret(0); return; }
        let mo = L(0);
        call(F_TRYMOVE, 12, mo, gs.mobjs[mo].x + gs.mobjs[mo].momx, gs.mobjs[mo].y, 0); return;
      }
      default: { ret(0); return; }
    }
  }
}

// ------------------------------------------------------------ blasts (spec 05 §11). locals 0 spot 1 source 2 damage 3 xl 4 xh 5 yl 6 yh 7 x 8 y 9 thing
fn m_radius() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: {
        let spot = L(0);
        let dist = L(2) << 16u;
        SL(6, bmy(gs.mobjs[spot].y + dist)); SL(5, bmy(gs.mobjs[spot].y - dist));
        SL(4, bmx(gs.mobjs[spot].x + dist)); SL(3, bmx(gs.mobjs[spot].x - dist));
        gs.g.bombspot = spot; gs.g.bombsource = L(1); gs.g.bombdamage = L(2);
        SL(8, L(5)); SL(7, L(3)); SL(9, cell_things(L(3), L(5)));
        pc = 1;
      }
      case 1: {
        if (L(8) > L(6)) { ret(0); return; }
        let th = L(9);
        if (th == -1) {
          var x = L(7) + 1; var y = L(8);
          if (x > L(4)) { x = L(3); y += 1; }
          SL(7, x); SL(8, y);
          if (y <= L(6)) { SL(9, cell_things(x, y)); }
          continue;
        }
        if ((gs.mobjs[th].flags & MF_SHOOTABLE) == 0) { pc = 2; continue; }
        let ty = gs.mobjs[th].mtype;
        if (ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND) { pc = 2; continue; }
        let bs = gs.g.bombspot;
        let dx = mabs(gs.mobjs[th].x - gs.mobjs[bs].x); let dy = mabs(gs.mobjs[th].y - gs.mobjs[bs].y);
        var dist = max(dx, dy);
        dist = (dist - gs.mobjs[th].radius) >> 16u;
        if (dist < 0) { dist = 0; }
        if (dist >= gs.g.bombdamage) { pc = 2; continue; }
        SL(10, gs.g.bombdamage - dist);
        call(F_SIGHT, 3, th, bs, 0, 0); return;
      }
      case 3: {
        if (gs.m.rv != 0) { call(F_DAMAGE, 2, L(9), gs.g.bombspot, gs.g.bombsource, L(10)); return; }
        pc = 2;
      }
      case 2: { SL(9, gs.mobjs[L(9)].bnext); pc = 1; }
      default: { ret(0); return; }
    }
  }
}

// ------------------------------------------------------------ squeeze check (spec 05 §12). locals 0 sector 1 crunch 2 x 3 y 4 thing 5 onfloor
fn m_changesector() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: {
        let s = L(0);
        gs.g.nofit = 0; gs.g.crushchange = L(1);
        SL(2, gs.sectors[s].bb_left); SL(3, gs.sectors[s].bb_bottom);
        SL(4, cell_things(L(2), L(3)));
        pc = 1;
      }
      case 1: {
        let s = L(0);
        if (L(2) > gs.sectors[s].bb_right) { ret(gs.g.nofit); return; }
        let th = L(4);
        if (th == -1) {
          var y = L(3) + 1; var x = L(2);
          if (y > gs.sectors[s].bb_top) { y = gs.sectors[s].bb_bottom; x += 1; }
          SL(2, x); SL(3, y);
          if (x <= gs.sectors[s].bb_right) { SL(4, cell_things(x, y)); }
          continue;
        }
        // P_ThingHeightClip
        SL(5, select(0, 1, gs.mobjs[th].z == gs.mobjs[th].floorz));
        gs.m.in_cs += 1;
        call(F_CHECKPOS, 2, th, gs.mobjs[th].x, gs.mobjs[th].y, 0); return;
      }
      case 2: {
        gs.m.in_cs -= 1;
        let th = L(4);
        gs.mobjs[th].floorz = gs.g.tmfloorz; gs.mobjs[th].ceilingz = gs.g.tmceilingz;
        if (L(5) != 0) { gs.mobjs[th].z = gs.mobjs[th].floorz; }
        else if (gs.mobjs[th].z + gs.mobjs[th].height > gs.mobjs[th].ceilingz) { gs.mobjs[th].z = gs.mobjs[th].ceilingz - gs.mobjs[th].height; }
        if (gs.mobjs[th].ceilingz - gs.mobjs[th].floorz >= gs.mobjs[th].height) { pc = 5; continue; }
        if (gs.mobjs[th].health <= 0) {
          call(F_SETSTATE, 3, th, S_CRUSHED_REMAINS, 0, 0); return;
        }
        if ((gs.mobjs[th].flags & MF_DROPPED) != 0) { remove_mobj(th); pc = 5; continue; }
        if ((gs.mobjs[th].flags & MF_SHOOTABLE) == 0) { pc = 5; continue; }
        gs.g.nofit = 1;
        if (gs.g.crushchange != 0 && (gs.g.leveltime & 3) == 0) { call(F_DAMAGE, 4, th, -1, -1, 10); return; }
        pc = 5;
      }
      case 3: {
        let th = L(4);
        gs.mobjs[th].flags &= ~MF_SOLID; gs.mobjs[th].height = 0; gs.mobjs[th].radius = 0;
        pc = 5;
      }
      case 4: {
        let th = L(4);
        let mo = spawn_mobj(gs.mobjs[th].x, gs.mobjs[th].y, gs.mobjs[th].z + gs.mobjs[th].height / 2, MT_BLOOD);
        let r1 = p_random(); let r2 = p_random();
        gs.mobjs[mo].momx = (r1 - r2) << 12u;
        let r3 = p_random(); let r4 = p_random();
        gs.mobjs[mo].momy = (r3 - r4) << 12u;
        pc = 5;
      }
      case 5: { SL(4, gs.mobjs[L(4)].bnext); pc = 1; }
      default: { ret(0); return; }
    }
  }
}

// ------------------------------------------------------------ sight (spec 05 §13), a leaf
fn sight_side(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) {
    if (x == lx) { return 2; }
    if (x <= lx) { return select(0, 1, ldy > 0); }
    return select(0, 1, ldy < 0);
  }
  if (ldy == 0) {
    if (x == ly) { return 2; }
    if (y <= ly) { return select(0, 1, ldx < 0); }
    return select(0, 1, ldx > 0);
  }
  let dx = x - lx; let dy = y - ly;
  let left = (ldy >> 16u) * (dx >> 16u);
  let right = (dy >> 16u) * (ldx >> 16u);
  if (right < left) { return 0; }
  if (left == right) { return 2; }
  return 1;
}
var<private> sg_top: i32;
var<private> sg_bottom: i32;
var<private> sg_z: i32;
fn cross_subsector(num: i32) -> bool {
  let ss = lvl.ss[num];
  for (var k = 0; k < ss.numlines; k++) {
    let sg = lvl.segs[ss.firstline + k];
    let li = sg.line;
    if (gs.lines[li].validcount == gs.g.validcount) { continue; }
    gs.lines[li].validcount = gs.g.validcount;
    let l = gs.lines[li];
    var s1 = sight_side(l.v1x, l.v1y, gs.g.st_x, gs.g.st_y, gs.g.st_dx, gs.g.st_dy);
    var s2 = sight_side(l.v2x, l.v2y, gs.g.st_x, gs.g.st_y, gs.g.st_dx, gs.g.st_dy);
    if (s1 == s2) { continue; }
    s1 = sight_side(gs.g.st_x, gs.g.st_y, l.v1x, l.v1y, l.dx, l.dy);
    s2 = sight_side(gs.g.t2x, gs.g.t2y, l.v1x, l.v1y, l.dx, l.dy);
    if (s1 == s2) { continue; }
    if ((l.flags & ML_TWOSIDED) == 0) { return false; }
    let front = sg.front; let back = sg.back;
    if (back < 0 || back >= MAXSECTORS - 1) { return false; }
    let ff = gs.sectors[front].floorh; let bf = gs.sectors[back].floorh;
    let fc = gs.sectors[front].ceilh; let bc = gs.sectors[back].ceilh;
    if (ff == bf && fc == bc) { continue; }
    let opentop = min(fc, bc);
    let openbottom = max(ff, bf);
    if (openbottom >= opentop) { return false; }
    let frac = intercept_vector(gs.g.st_x, gs.g.st_y, gs.g.st_dx, gs.g.st_dy, l.v1x, l.v1y, l.dx, l.dy);
    if (ff != bf) { let slope = fixdiv(openbottom - sg_z, frac); if (slope > sg_bottom) { sg_bottom = slope; } }
    if (fc != bc) { let slope = fixdiv(opentop - sg_z, frac); if (slope < sg_top) { sg_top = slope; } }
    if (sg_top <= sg_bottom) { return false; }
  }
  return true;
}
var<private> sg_stack_n: array<i32, 128>;
var<private> sg_stack_s: array<i32, 128>;
fn check_sight(t1: i32, t2: i32) -> bool {
  let s1 = gs.mobjs[t1].sector; let s2 = gs.mobjs[t2].sector;
  let pnum = s1 * lvl.numsectors + s2;
  let bytenum = pnum >> 3u;
  let bit = pnum & 7;
  let word = lvl.reject[u32(bytenum) >> 2u];
  let byte = (word >> (u32(bytenum & 3) * 8u)) & 255u;
  if (((byte >> u32(bit)) & 1u) != 0u) { return false; }
  gs.g.validcount += 1;
  sg_z = gs.mobjs[t1].z + gs.mobjs[t1].height - (gs.mobjs[t1].height >> 2u);
  sg_top = gs.mobjs[t2].z + gs.mobjs[t2].height - sg_z;
  sg_bottom = gs.mobjs[t2].z - sg_z;
  gs.g.st_x = gs.mobjs[t1].x; gs.g.st_y = gs.mobjs[t1].y;
  gs.g.t2x = gs.mobjs[t2].x; gs.g.t2y = gs.mobjs[t2].y;
  gs.g.st_dx = gs.mobjs[t2].x - gs.mobjs[t1].x; gs.g.st_dy = gs.mobjs[t2].y - gs.mobjs[t1].y;
  var n = lvl.numnodes - 1;
  if (lvl.numnodes == 0) { n = 0x8000; }
  var depth = 0;
  for (var guard = 0; guard < 100000; guard++) {
    // descend
    for (var d2 = 0; d2 < 128; d2++) {
      if ((n & 0x8000) != 0) { break; }
      let nd = &lvl.nodes[n];
      var side = sight_side(gs.g.st_x, gs.g.st_y, (*nd).x, (*nd).y, (*nd).dx, (*nd).dy);
      if (side == 2) { side = 0; }
      if (depth >= 128) { return false; }
      sg_stack_n[depth] = n; sg_stack_s[depth] = side; depth += 1;
      if (side == 0) { n = (*nd).child0; } else { n = (*nd).child1; }
    }
    if (!cross_subsector(n & 0x7fff)) { return false; }
    // ascend
    var found = false;
    for (var d3 = 0; d3 < 130; d3++) {
      if (depth == 0) { return true; }
      depth -= 1;
      let pn = sg_stack_n[depth]; let s = sg_stack_s[depth];
      let nd = &lvl.nodes[pn];
      if (s == sight_side(gs.g.t2x, gs.g.t2y, (*nd).x, (*nd).y, (*nd).dx, (*nd).dy)) { continue; }
      if ((s ^ 1) == 0) { n = (*nd).child0; } else { n = (*nd).child1; }
      found = true; break;
    }
    if (!found) { return true; }
  }
  return true;
}

// ------------------------------------------------------------ noise (spec 06 §1), a leaf with its own stack
var<private> ns_sec: array<i32, 1024>;
var<private> ns_blk: array<i32, 1024>;
var<private> ns_i: array<i32, 1024>;
fn noise_alert(targ_: i32, emitter: i32) {
  gs.g.soundtarget = targ_;
  gs.g.validcount += 1;
  var depth = 0;
  // enter sector
  var sec = gs.mobjs[emitter].sector; var blocks = 0;
  for (var guard = 0; guard < 200000; guard++) {
    // try to enter (sec, blocks)
    var entered = false;
    if (sec >= 0) {
      if (!(gs.sectors[sec].validcount == gs.g.validcount && gs.sectors[sec].soundtraversed <= blocks + 1)) {
        gs.sectors[sec].validcount = gs.g.validcount;
        gs.sectors[sec].soundtraversed = blocks + 1;
        gs.sectors[sec].soundtarget = targ_;
        if (depth >= 1024) { return; }
        ns_sec[depth] = sec; ns_blk[depth] = blocks; ns_i[depth] = 0; depth += 1;
        entered = true;
      }
    }
    // continue iterating lines of the top frame
    var next = false;
    for (var g2 = 0; g2 < 100000; g2++) {
      if (depth == 0) { return; }
      let fsec = ns_sec[depth - 1]; let fblk = ns_blk[depth - 1]; let i = ns_i[depth - 1];
      if (i >= gs.sectors[fsec].linecount) { depth -= 1; continue; }
      ns_i[depth - 1] = i + 1;
      let ck = lvl.linebuf[gs.sectors[fsec].lineoff + i];
      let l = gs.lines[ck];
      if ((l.flags & ML_TWOSIDED) == 0) { continue; }
      line_opening(ck);   // sets the last opening too (spec 05 §0.2)
      if (gs.g.openrange <= 0) { continue; }
      var other: i32;
      if (gs.sides[l.side0].sector == fsec) { other = gs.sides[l.side1].sector; } else { other = gs.sides[l.side0].sector; }
      if ((l.flags & ML_SOUNDBLOCK) != 0) {
        if (fblk == 0) { sec = other; blocks = 1; next = true; break; }
      } else { sec = other; blocks = fblk; next = true; break; }
    }
    if (!next) { return; }
  }
}
