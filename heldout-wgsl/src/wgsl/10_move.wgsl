// Chapter 05: position checks, movement, traversal, hitscan, sight.

fn addspec(l: i32) {
  let n = g.numspechit;
  if (n < 256) { g.spechit[n] = l; }
  g.numspechit = n + 1;
  if (n + 1 > 8) {                     // spechit overflow emulation (Quirk 6)
    let addr = 0x01C09C98 + l * 0x3E;
    if (n + 1 <= 12) { g.tmbbox[n + 1 - 9] = addr; }
    else if (n + 1 == 13) { g.crushchange = addr; }
    else if (n + 1 == 14) { g.nofit = addr; }
  }
}

fn tm_init(m: i32, x: i32, y: i32) {
  g.tmthing = m; g.tmflags = mo[m].flags; g.tmx = x; g.tmy = y;
  let r = mo[m].radius;
  g.tmbbox[0] = y + r; g.tmbbox[1] = y - r; g.tmbbox[2] = x - r; g.tmbbox[3] = x + r;
  let s = R_PointInSubsector(x, y);
  let sec = w.ss[s].sector;
  g.tmss = s;
  g.ceilingline = -1;
  g.tmfloorz = w.sectors[sec].floorheight; g.tmdropoffz = g.tmfloorz;
  g.tmceilingz = w.sectors[sec].ceilingheight;
  g.validcount++;
  g.numspechit = 0;
}

fn blockhead(bx: i32, by: i32) -> i32 {
  if (bx < 0 || by < 0 || bx >= g.bmapwidth || by >= g.bmapheight) { return 0; }
  return w.blocklinks[by * g.bmapwidth + bx];
}

// PIT_CheckLine over all cells touched by tmbbox; returns false when blocked
fn checklines() -> bool {
  let xl = (g.tmbbox[2] - g.bmaporgx) >> 23u; let xh = (g.tmbbox[3] - g.bmaporgx) >> 23u;
  let yl = (g.tmbbox[1] - g.bmaporgy) >> 23u; let yh = (g.tmbbox[0] - g.bmaporgy) >> 23u;
  let vc = g.validcount;
  let missile = (mo[g.tmthing].flags & MF_MISSILE) != 0;
  let isplayer = mo[g.tmthing].player != 0;
  var ok = true;
  for (var bx = xl; bx <= xh && ok; bx++) {
    for (var by = yl; by <= yh && ok; by++) {
      if (bx >= 0 && by >= 0 && bx < g.bmapwidth && by < g.bmapheight) {
        var p = w.bmap[4 + by * g.bmapwidth + bx];
        loop {
          let l = w.bmap[p];
          if (l == -1 || !ok) { break; }
          p++;
          if (w.lines[l].validcount != vc) {
            w.lines[l].validcount = vc;
            if (!(g.tmbbox[3] <= w.lines[l].bl || g.tmbbox[2] >= w.lines[l].br
               || g.tmbbox[0] <= w.lines[l].bb || g.tmbbox[1] >= w.lines[l].bt)) {
              if (P_BoxOnLineSide(g.tmbbox[0], g.tmbbox[1], g.tmbbox[2], g.tmbbox[3], l) == -1) {
                let lf = w.lines[l].flags;
                if (w.lines[l].bs == -1) { ok = false; }
                else if (!missile && ((lf & ML_BLOCKING) != 0 || (!isplayer && (lf & ML_BLOCKMONSTERS) != 0))) { ok = false; }
                else {
                  P_LineOpening(l);
                  if (g.opentop < g.tmceilingz) { g.tmceilingz = g.opentop; g.ceilingline = l; }
                  if (g.openbottom > g.tmfloorz) { g.tmfloorz = g.openbottom; }
                  if (g.lowfloor < g.tmdropoffz) { g.tmdropoffz = g.lowfloor; }
                  if (w.lines[l].special != 0) { addspec(l); }
                }
              }
            }
          }
        }
      }
    }
  }
  return ok;
}

// next unconsumed intercept with smallest frac, or -1 when past maxfrac
fn nextintercept() -> i32 {
  var best = -1; var dist = MAXINT;
  for (var i = 0; i < g.numint; i++) {
    if (w.inter[i].frac < dist) { dist = w.inter[i].frac; best = i; }
  }
  if (dist > FRACUNIT) { return -1; }
  return best;
}

fn icept_write(loc: i32, v: i32) {     // Quirk 7: the 22-region overflow table
  if (loc == 12) { g.lowfloor = v; }
  else if (loc == 16) { g.openbottom = v; }
  else if (loc == 20) { g.opentop = v; }
  else if (loc == 24) { g.openrange = v; }
  else if (loc == 160) { g.bulletslope = v; }
  else if (loc >= 176 && loc < 216) {
    let i = (loc - 176) / 2;
    ps_write(i, (v << 16u) >> 16u);
    ps_write(i + 1, v >> 16u);
  }
  else if (loc == 220) { g.bmapwidth = v; }
  else if (loc == 228) { g.bmaporgx = v; }
  else if (loc == 232) { g.bmaporgy = v; }
  else if (loc == 240) { g.bmapheight = v; }
}
fn ps_write(i: i32, v: i32) {
  let p = i / 5; let f = i % 5;
  if (p < 4) {
    if (f == 0) { g.playerstarts[p].x = v; } else if (f == 1) { g.playerstarts[p].y = v; }
    else if (f == 2) { g.playerstarts[p].angle = v; } else if (f == 3) { g.playerstarts[p].ty = v; }
    else { g.playerstarts[p].options = v; }
  }
}
fn addintercept(frac: i32, isline: i32, d: i32) {
  let n = g.numint;
  if (n < 1024) { w.inter[n] = Intercept(frac, isline, d); g.numint = n + 1; }
  if (n > 128) {
    let loc = (n - 129) * 12;
    icept_write(loc, frac); icept_write(loc + 4, isline); icept_write(loc + 8, d);
  }
}

fn vm_move() {
  switch pc {
    // ---------------------------------------------------------------- P_CheckPosition(thing, x, y)
    // locals: 4 bx, 5 by, 6 cur mobj, 7 xh, 8 yl, 9 yh
    case q_CheckPos: {
      tm_init(L(1), L(2), L(3));
      if ((g.tmflags & MF_NOCLIP) != 0) { ret(1); }
      else {
        let xl = (g.tmbbox[2] - g.bmaporgx - MAXRADIUS) >> 23u;
        let yl = (g.tmbbox[1] - g.bmaporgy - MAXRADIUS) >> 23u;
        SL(4, xl); SL(5, yl); SL(8, yl);
        SL(7, (g.tmbbox[3] - g.bmaporgx + MAXRADIUS) >> 23u);
        SL(9, (g.tmbbox[0] - g.bmaporgy + MAXRADIUS) >> 23u);
        SL(6, blockhead(xl, yl));
        pc = q_CP_Things;
      }
    }
    case q_CP_Things: {
      var bx = L(4); var by = L(5); var c = L(6);
      let xh = L(7); let yl = L(8); let yh = L(9);
      let tm = g.tmthing;
      let tr = mo[tm].radius;
      var done = false;
      loop {
        if (done) { break; }
        if (c == 0) {
          by++;
          if (by > yh) { by = yl; bx++; }
          if (bx > xh) { done = true; if (checklines()) { ret(1); } else { ret(0); } }
          else { c = blockhead(bx, by); }
        } else {
          let f = mo[c].flags;
          let nx = mo[c].bnext;
          if ((f & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE)) == 0) { c = nx; }
          else {
            let bd = mo[c].radius + tr;
            if (abs(mo[c].x - g.tmx) >= bd || abs(mo[c].y - g.tmy) >= bd || c == tm) { c = nx; }
            else {
              let tf = mo[tm].flags;
              if ((tf & (MF_SKULLFLY | MF_MISSILE)) == 0 && (f & MF_SPECIAL) == 0) {
                if ((f & MF_SOLID) != 0) { done = true; ret(0); } else { c = nx; }
              } else {
                SL(4, bx); SL(5, by); SL(6, c);
                done = true;
                pc = q_CP_Thing2;
              }
            }
          }
        }
      }
    }
    case q_CP_Thing2: {                  // interacting cases of PIT_CheckThing
      let c = L(6); let tm = g.tmthing;
      let f = mo[c].flags; let tf = mo[tm].flags;
      if ((tf & MF_SKULLFLY) != 0) {
        let dmg = (P_Random() % 8 + 1) * T.info[mo[tm].ty].damage;
        call4(q_Damage, q_CP_Skull, c, tm, tm, dmg);
      } else if ((tf & MF_MISSILE) != 0) {
        let tg = mo[tm].tgt;
        var res = -1;                    // -1: do damage, 0: stop, 1: continue
        if (mo[tm].z > mo[c].z + mo[c].height) { res = 1; }
        else if (mo[tm].z + mo[tm].height < mo[c].z) { res = 1; }
        else {
          if (tg != 0) {
            let a = mo[tg].ty; let b = mo[c].ty;
            if (a == b || (a == MT_KNIGHT && b == MT_BRUISER) || (a == MT_BRUISER && b == MT_KNIGHT)) {
              if (c == tg) { res = 1; }
              else if (b != MT_PLAYER) { res = 0; }
            }
          }
          if (res == -1 && (f & MF_SHOOTABLE) == 0) { res = b2i((f & MF_SOLID) == 0); }
        }
        if (res == 1) { SL(6, mo[c].bnext); pc = q_CP_Things; }
        else if (res == 0) { ret(0); }
        else {
          let dmg = (P_Random() % 8 + 1) * T.info[mo[tm].ty].damage;
          call4(q_Damage, q_Ret0, c, tm, tg, dmg);
        }
      } else {                            // MF_SPECIAL
        SL(10, f & MF_SOLID);
        if ((g.tmflags & MF_PICKUP) != 0) { call2(q_Touch, q_CP_Touched, c, tm); }
        else { pc = q_CP_Touched; }
      }
    }
    case q_CP_Skull: {
      let tm = g.tmthing;
      mo[tm].flags &= ~MF_SKULLFLY;
      mo[tm].momx = 0; mo[tm].momy = 0; mo[tm].momz = 0;
      call2(q_SetState, q_Ret0, tm, T.info[mo[tm].ty].spawnstate);
    }
    case q_CP_Touched: {
      if (L(10) != 0) { ret(0); }
      else { SL(6, mo[L(6)].bnext); pc = q_CP_Things; }
    }
    case q_Ret0: { ret(0); }
    case q_Ret1: { ret(1); }

    // ---------------------------------------------------------------- P_TryMove(thing, x, y)
    case q_TryMove: {
      g.floatok = 0;
      call3(q_CheckPos, q_TM1, L(1), L(2), L(3));
    }
    case q_TM1: {
      let m = L(1);
      var ok = rv != 0;
      if (ok && (mo[m].flags & MF_NOCLIP) == 0) {
        let fl = mo[m].flags; let h = mo[m].height;
        if (g.tmceilingz - g.tmfloorz < h) { ok = false; }
        else {
          g.floatok = 1;
          if ((fl & MF_TELEPORT) == 0 && (g.tmceilingz - mo[m].z < h || g.tmfloorz - mo[m].z > 24 * FRACUNIT)) { ok = false; }
          else if ((fl & (MF_DROPOFF | MF_FLOAT)) == 0 && g.tmfloorz - g.tmdropoffz > 24 * FRACUNIT) { ok = false; }
        }
      }
      if (!ok) { ret(0); }
      else {
        P_UnsetThingPosition(m);
        SL(4, mo[m].x); SL(5, mo[m].y);
        mo[m].floorz = g.tmfloorz; mo[m].ceilingz = g.tmceilingz;
        mo[m].x = L(2); mo[m].y = L(3);
        P_SetThingPositionSS(m, g.tmss);
        if ((mo[m].flags & (MF_TELEPORT | MF_NOCLIP)) != 0) { ret(1); } else { pc = q_TM2; }
      }
    }
    case q_TM2: {
      let m = L(1);
      loop {
        let old = g.numspechit;
        g.numspechit = old - 1;
        if (old == 0) { ret(1); break; }
        let l = g.spechit[old - 1];
        let side = P_PointOnLineSide(mo[m].x, mo[m].y, l);
        let oldside = P_PointOnLineSide(L(4), L(5), l);
        if (side != oldside && w.lines[l].special != 0) {
          call3(q_CrossLine, q_TM2, l, oldside, m);
          break;
        }
      }
    }

    // ---------------------------------------------------------------- P_TeleportMove(thing, x, y)
    case q_TeleportMove: {
      tm_init(L(1), L(2), L(3));
      let xl = (g.tmbbox[2] - g.bmaporgx - MAXRADIUS) >> 23u;
      let yl = (g.tmbbox[1] - g.bmaporgy - MAXRADIUS) >> 23u;
      SL(4, xl); SL(5, yl); SL(8, yl);
      SL(7, (g.tmbbox[3] - g.bmaporgx + MAXRADIUS) >> 23u);
      SL(9, (g.tmbbox[0] - g.bmaporgy + MAXRADIUS) >> 23u);
      SL(6, blockhead(xl, yl));
      pc = q_TP_Loop;
    }
    case q_TP_Loop: {
      var bx = L(4); var by = L(5); var c = L(6);
      let tm = g.tmthing; let m = L(1);
      var done = false;
      loop {
        if (done) { break; }
        if (c == 0) {
          by++;
          if (by > L(9)) { by = L(8); bx++; }
          if (bx > L(7)) {
            done = true;
            P_UnsetThingPosition(m);
            mo[m].floorz = g.tmfloorz; mo[m].ceilingz = g.tmceilingz;
            mo[m].x = L(2); mo[m].y = L(3);
            P_SetThingPositionSS(m, g.tmss);
            ret(1);
          } else { c = blockhead(bx, by); }
        } else {
          let bd = mo[c].radius + mo[tm].radius;
          if ((mo[c].flags & MF_SHOOTABLE) == 0 || abs(mo[c].x - g.tmx) >= bd || abs(mo[c].y - g.tmy) >= bd || c == tm) {
            c = mo[c].bnext;
          } else {
            done = true;
            if (mo[tm].player == 0 && g.gamemap != 30) { ret(0); }
            else {
              SL(4, bx); SL(5, by); SL(6, c);
              call4(q_Damage, q_TP_Next, c, tm, tm, 10000);
            }
          }
        }
      }
    }
    case q_TP_Next: { SL(6, mo[L(6)].bnext); pc = q_TP_Loop; }

    // ---------------------------------------------------------------- P_PathTraverse, collection part
    // (x1, y1, x2, y2, flags); fills w.inter. Pure except validcount and overflow emulation.
    case q_Path: {
      var x1 = L(1); var y1 = L(2); var x2 = L(3); var y2 = L(4);
      let flags = L(5);
      g.validcount++;
      let vc = g.validcount;
      g.numint = 0;
      if (((x1 - g.bmaporgx) & (128 * FRACUNIT - 1)) == 0) { x1 += FRACUNIT; }
      if (((y1 - g.bmaporgy) & (128 * FRACUNIT - 1)) == 0) { y1 += FRACUNIT; }
      let tx = x1; let ty = y1; let tdx = x2 - x1; let tdy = y2 - y1;
      g.trx = tx; g.try_ = ty; g.trdx = tdx; g.trdy = tdy;
      x1 -= g.bmaporgx; y1 -= g.bmaporgy; x2 -= g.bmaporgx; y2 -= g.bmaporgy;
      let xt1 = x1 >> 23u; let yt1 = y1 >> 23u; let xt2 = x2 >> 23u; let yt2 = y2 >> 23u;
      var mapxstep = 0; var partial = FRACUNIT; var ystep = 256 * FRACUNIT;
      if (xt2 != xt1) {
        let fr = (x1 >> 7u) & 0xffff;
        if (xt2 > xt1) { mapxstep = 1; partial = FRACUNIT - fr; } else { mapxstep = -1; partial = fr; }
        ystep = fixeddiv(y2 - y1, abs(x2 - x1));
      }
      var yintercept = (y1 >> 7u) + fixedmul(partial, ystep);
      var mapystep = 0; partial = FRACUNIT; var xstep = 256 * FRACUNIT;
      if (yt2 != yt1) {
        let fr = (y1 >> 7u) & 0xffff;
        if (yt2 > yt1) { mapystep = 1; partial = FRACUNIT - fr; } else { mapystep = -1; partial = fr; }
        xstep = fixeddiv(x2 - x1, abs(y2 - y1));
      }
      var xintercept = (x1 >> 7u) + fixedmul(partial, xstep);
      let long_ = tdx > 16 * FRACUNIT || tdy > 16 * FRACUNIT || tdx < -16 * FRACUNIT || tdy < -16 * FRACUNIT;
      let tpos = (tdx ^ tdy) > 0;
      var mapx = xt1; var mapy = yt1;
      for (var count = 0; count < 64; count++) {
        if (mapx >= 0 && mapy >= 0 && mapx < g.bmapwidth && mapy < g.bmapheight) {
          let cell = mapy * g.bmapwidth + mapx;
          if ((flags & 1) != 0) {
            var p = w.bmap[4 + cell];
            loop {
              let l = w.bmap[p];
              if (l == -1) { break; }
              p++;
              if (w.lines[l].validcount != vc) {
                w.lines[l].validcount = vc;
                var s1 = 0; var s2 = 0;
                if (long_) {
                  s1 = P_PointOnDivlineSide(w.lines[l].x1, w.lines[l].y1, tx, ty, tdx, tdy);
                  s2 = P_PointOnDivlineSide(w.lines[l].x2, w.lines[l].y2, tx, ty, tdx, tdy);
                } else {
                  s1 = P_PointOnLineSide(tx, ty, l);
                  s2 = P_PointOnLineSide(tx + tdx, ty + tdy, l);
                }
                if (s1 != s2) {
                  let frac = P_InterceptVector(tx, ty, tdx, tdy, w.lines[l].x1, w.lines[l].y1, w.lines[l].dx, w.lines[l].dy);
                  if (frac >= 0) { addintercept(frac, 1, l); }
                }
              }
            }
          }
          if ((flags & 2) != 0) {
            var c = w.blocklinks[cell];
            loop {
              if (c == 0) { break; }
              let r = mo[c].radius;
              let ax = mo[c].x - r; let bx = mo[c].x + r;
              let ay = select(mo[c].y - r, mo[c].y + r, tpos); let by = select(mo[c].y + r, mo[c].y - r, tpos);
              let s1 = P_PointOnDivlineSide(ax, ay, tx, ty, tdx, tdy);
              let s2 = P_PointOnDivlineSide(bx, by, tx, ty, tdx, tdy);
              if (s1 != s2) {
                let frac = P_InterceptVector(tx, ty, tdx, tdy, ax, ay, bx - ax, by - ay);
                if (frac >= 0) { addintercept(frac, 0, c); }
              }
              c = mo[c].bnext;
            }
          }
        }
        if (mapx == xt2 && mapy == yt2) { break; }
        if ((yintercept >> 16u) == mapy) { yintercept += ystep; mapx += mapxstep; }
        else if ((xintercept >> 16u) == mapx) { xintercept += xstep; mapy += mapystep; }
      }
      ret(1);
    }

    // ---------------------------------------------------------------- P_AimLineAttack(t1, angle, distance) -> slope
    case q_Aim: {
      let t = L(1); let a = u32(L(2)); let d = L(3);
      g.shootthing = t;
      g.shootz = mo[t].z + (mo[t].height >> 1u) + 8 * FRACUNIT;
      g.topslope = 100 * FRACUNIT / 160; g.bottomslope = -100 * FRACUNIT / 160;
      g.attackrange = d; g.linetarget = 0;
      call5(q_Path, q_Aim1, mo[t].x, mo[t].y, mo[t].x + (d >> 16u) * fcos(a), mo[t].y + (d >> 16u) * fsin(a), 3);
    }
    case q_Aim1: {
      loop {
        let i = nextintercept();
        if (i < 0) { break; }
        let frac = w.inter[i].frac; let d = w.inter[i].d;
        let dist = fixedmul(g.attackrange, frac);
        if (w.inter[i].isline != 0) {
          if ((w.lines[d].flags & ML_TWOSIDED) == 0) { break; }
          P_LineOpening(d);
          if (g.openbottom >= g.opentop) { break; }
          let f = w.lines[d].fs; let b = w.lines[d].bs;
          if (w.sectors[f].floorheight != w.sectors[b].floorheight) {
            g.bottomslope = max(g.bottomslope, fixeddiv(g.openbottom - g.shootz, dist));
          }
          if (w.sectors[f].ceilingheight != w.sectors[b].ceilingheight) {
            g.topslope = min(g.topslope, fixeddiv(g.opentop - g.shootz, dist));
          }
          if (g.topslope <= g.bottomslope) { break; }
        } else if (d != g.shootthing && (mo[d].flags & MF_SHOOTABLE) != 0) {
          let ts = fixeddiv(mo[d].z + mo[d].height - g.shootz, dist);
          if (ts >= g.bottomslope) {
            let bs = fixeddiv(mo[d].z - g.shootz, dist);
            if (bs <= g.topslope) {
              g.aimslope = (min(ts, g.topslope) + max(bs, g.bottomslope)) / 2;
              g.linetarget = d;
              break;
            }
          }
        }
        w.inter[i].frac = MAXINT;
      }
      ret(select(0, g.aimslope, g.linetarget != 0));
    }

    // ---------------------------------------------------------------- P_LineAttack(t1, angle, distance, slope, damage)
    case q_LineAttack: {
      let t = L(1); let a = u32(L(2)); let d = L(3);
      g.shootthing = t; g.la_damage = L(5);
      g.shootz = mo[t].z + (mo[t].height >> 1u) + 8 * FRACUNIT;
      g.attackrange = d; g.aimslope = L(4);
      call5(q_Path, q_LA1, mo[t].x, mo[t].y, mo[t].x + (d >> 16u) * fcos(a), mo[t].y + (d >> 16u) * fsin(a), 3);
    }
    case q_LA1: {                        // fetch next intercept; gun specials first
      let i = nextintercept();
      SL(6, i);
      if (i < 0) { ret(1); }
      else if (w.inter[i].isline != 0 && w.lines[w.inter[i].d].special != 0) {
        call2(q_ShootLine, q_LA2, g.shootthing, w.inter[i].d);
      } else { pc = q_LA2; }
    }
    case q_LA2: {                        // PTR_ShootTraverse
      let i = L(6);
      let infrac = w.inter[i].frac; let d = w.inter[i].d;
      let dist = fixedmul(g.attackrange, infrac);
      var hit = 0;                       // 1 = line, 2 = thing
      if (w.inter[i].isline != 0) {
        hit = 1;
        if ((w.lines[d].flags & ML_TWOSIDED) != 0) {
          P_LineOpening(d);
          let f = w.lines[d].fs; let b = w.lines[d].bs;
          hit = 0;
          if (w.sectors[f].floorheight != w.sectors[b].floorheight
              && fixeddiv(g.openbottom - g.shootz, dist) > g.aimslope) { hit = 1; }
          else if (w.sectors[f].ceilingheight != w.sectors[b].ceilingheight
              && fixeddiv(g.opentop - g.shootz, dist) < g.aimslope) { hit = 1; }
        }
      } else if (d != g.shootthing && (mo[d].flags & MF_SHOOTABLE) != 0) {
        if (fixeddiv(mo[d].z + mo[d].height - g.shootz, dist) >= g.aimslope
            && fixeddiv(mo[d].z - g.shootz, dist) <= g.aimslope) { hit = 2; }
      }
      if (hit == 0) { w.inter[i].frac = MAXINT; pc = q_LA1; }
      else {
        let frac = infrac - fixeddiv(select(4, 10, hit == 2) * FRACUNIT, g.attackrange);
        let x = g.trx + fixedmul(g.trdx, frac);
        let y = g.try_ + fixedmul(g.trdy, frac);
        let z = g.shootz + fixedmul(g.aimslope, fixedmul(frac, g.attackrange));
        if (hit == 1) {
          var sky = false;
          let f = w.lines[d].fs; let b = w.lines[d].bs;
          if (w.sectors[f].ceilingpic == T.skyflat) {
            if (z > w.sectors[f].ceilingheight) { sky = true; }
            else if (b != -1 && w.sectors[b].ceilingpic == T.skyflat) { sky = true; }
          }
          if (sky) { ret(0); } else { call3(q_Puff, q_Ret0, x, y, z); }
        } else {
          SL(7, d);
          if ((mo[d].flags & MF_NOBLOOD) != 0) { call3(q_Puff, q_LA3, x, y, z); }
          else { call4(q_Blood, q_LA3, x, y, z, g.la_damage); }
        }
      }
    }
    case q_LA3: {
      if (g.la_damage != 0) { call4(q_Damage, q_Ret0, L(7), g.shootthing, g.shootthing, g.la_damage); }
      else { ret(0); }
    }

    // ---------------------------------------------------------------- P_UseLines(player index)
    case q_UseLines: {
      let m = pl[L(1)].mo; let a = mo[m].angle;
      call5(q_Path, q_Use1, mo[m].x, mo[m].y, mo[m].x + 64 * fcos(a), mo[m].y + 64 * fsin(a), 1);
    }
    case q_Use1: {
      let m = pl[L(1)].mo;
      loop {
        let i = nextintercept();
        if (i < 0) { ret(1); break; }
        let l = w.inter[i].d;
        if (w.lines[l].special != 0) {
          call3(q_UseLine, q_Ret0, m, l, P_PointOnLineSide(mo[m].x, mo[m].y, l));
          break;
        }
        P_LineOpening(l);
        if (g.openrange <= 0) { S_StartSound(m, sfx_noway); ret(0); break; }
        w.inter[i].frac = MAXINT;
      }
    }

    // ---------------------------------------------------------------- P_SlideMove(mo)
    // locals: 2 hitcount, 3 leadx, 4 trailx, 5 leady, 6 traily
    case q_Slide: { SL(2, 0); pc = q_SlideRetry; }
    case q_SlideRetry: {
      let m = L(1);
      let h = L(2) + 1; SL(2, h);
      if (h == 3) { pc = q_SlideStair; }
      else {
        let r = mo[m].radius;
        let sx = select(-r, r, mo[m].momx > 0); let sy = select(-r, r, mo[m].momy > 0);
        SL(3, mo[m].x + sx); SL(4, mo[m].x - sx); SL(5, mo[m].y + sy); SL(6, mo[m].y - sy);
        g.bestslidefrac = FRACUNIT + 1;
        SL(7, 0);
        pc = q_SlideTrace;
      }
    }
    case q_SlideTrace: {
      let m = L(1); let k = L(7); SL(7, k + 1);
      if (k == 3) { pc = q_SlideDone; }
      else {
        let x = select(L(3), L(4), k == 1); let y = select(L(5), L(6), k == 2);
        call5(q_Path, q_SlideTrav, x, y, x + mo[m].momx, y + mo[m].momy, 1);
      }
    }
    case q_SlideTrav: {                  // PTR_SlideTraverse
      let m = L(1);
      loop {
        let i = nextintercept();
        if (i < 0) { break; }
        let l = w.inter[i].d;
        var blocking = false;
        if ((w.lines[l].flags & ML_TWOSIDED) == 0) {
          blocking = P_PointOnLineSide(mo[m].x, mo[m].y, l) == 0;
        } else {
          P_LineOpening(l);
          blocking = g.openrange < mo[m].height || g.opentop - mo[m].z < mo[m].height
                  || g.openbottom - mo[m].z > 24 * FRACUNIT;
        }
        if (blocking) {
          if (w.inter[i].frac < g.bestslidefrac) { g.bestslidefrac = w.inter[i].frac; g.bestslideline = l; }
          break;
        }
        w.inter[i].frac = MAXINT;
      }
      pc = q_SlideTrace;
    }
    case q_SlideDone: {
      let m = L(1);
      if (g.bestslidefrac == FRACUNIT + 1) { pc = q_SlideStair; }
      else {
        g.bestslidefrac -= 0x800;
        if (g.bestslidefrac > 0) {
          let nx = fixedmul(mo[m].momx, g.bestslidefrac); let ny = fixedmul(mo[m].momy, g.bestslidefrac);
          call3(q_TryMove, q_Slide2, m, mo[m].x + nx, mo[m].y + ny);
        } else { rv = 1; pc = q_Slide2; }
      }
    }
    case q_Slide2: {
      let m = L(1);
      if (rv == 0) { pc = q_SlideStair; }
      else {
        var f = FRACUNIT - (g.bestslidefrac + 0x800);
        if (f > FRACUNIT) { f = FRACUNIT; }
        g.bestslidefrac = f;
        if (f <= 0) { ret(0); }
        else {
          g.tmxmove = fixedmul(mo[m].momx, f); g.tmymove = fixedmul(mo[m].momy, f);
          // P_HitSlideLine
          let l = g.bestslideline;
          let st = w.lines[l].slopetype;
          if (st == ST_HORIZONTAL) { g.tmymove = 0; }
          else if (st == ST_VERTICAL) { g.tmxmove = 0; }
          else {
            let side = P_PointOnLineSide(mo[m].x, mo[m].y, l);
            var la = p2a(0, 0, w.lines[l].dx, w.lines[l].dy);
            if (side == 1) { la += ANG180; }
            let ma = p2a(0, 0, g.tmxmove, g.tmymove);
            var da = ma - la;
            if (da > ANG180) { da += ANG180; }
            let ml = aproxdist(g.tmxmove, g.tmymove);
            let nl = fixedmul(ml, fcos(da));
            g.tmxmove = fixedmul(nl, fcos(la)); g.tmymove = fixedmul(nl, fsin(la));
          }
          mo[m].momx = g.tmxmove; mo[m].momy = g.tmymove;
          call3(q_TryMove, q_Slide3, m, mo[m].x + g.tmxmove, mo[m].y + g.tmymove);
        }
      }
    }
    case q_Slide3: { if (rv == 0) { pc = q_SlideRetry; } else { ret(0); } }
    case q_SlideStair: {
      let m = L(1);
      call3(q_TryMove, q_SlideStair2, m, mo[m].x, mo[m].y + mo[m].momy);
    }
    case q_SlideStair2: {
      let m = L(1);
      if (rv == 0) { call3(q_TryMove, q_Ret0, m, mo[m].x + mo[m].momx, mo[m].y); } else { ret(0); }
    }

    // ---------------------------------------------------------------- P_CheckSight(t1, t2)
    case q_Sight: {
      let t1 = L(1); let t2 = L(2);
      let pnum = secof(t1) * g.numsectors + secof(t2);
      let byte_ = pnum >> 3u;
      var vis = true;
      if (byte_ < g.rejectlen && (wad8(g.rejectofs + byte_) & (1 << u32(pnum & 7))) != 0) { vis = false; }
      else {
        g.validcount++;
        let vc = g.validcount;
        let zs = mo[t1].z + mo[t1].height - (mo[t1].height >> 2u);
        var top = mo[t2].z + mo[t2].height - zs;
        var bot = mo[t2].z - zs;
        let sx = mo[t1].x; let sy = mo[t1].y; let x2 = mo[t2].x; let y2 = mo[t2].y;
        let sdx = x2 - sx; let sdy = y2 - sy;
        var n = g.numnodes - 1;
        var depth = 0;
        if (n < 0) { n = NF_SUBSECTOR; }
        loop {
          if ((n & NF_SUBSECTOR) == 0) {
            let nx = w.nodes[n].x; let ny = w.nodes[n].y; let ndx = w.nodes[n].dx; let ndy = w.nodes[n].dy;
            var side = P_DivlineSide(sx, sy, nx, ny, ndx, ndy);
            if (side == 2) { side = 0; }
            let near = select(w.nodes[n].c1, w.nodes[n].c0, side == 0);
            if (side != P_DivlineSide(x2, y2, nx, ny, ndx, ndy)) {
              w.rs[depth] = select(w.nodes[n].c0, w.nodes[n].c1, side == 0);
              depth++;
            }
            n = near;
            continue;
          }
          // P_CrossSubsector
          let s = n & 0x7fff;
          let first = w.ss[s].first; let cnt = w.ss[s].num;
          for (var i = first; i < first + cnt; i++) {
            let l = w.segs[i].line;
            if (w.lines[l].validcount == vc) { continue; }
            w.lines[l].validcount = vc;
            let lx = w.lines[l].x1; let ly = w.lines[l].y1; let ldx = w.lines[l].dx; let ldy = w.lines[l].dy;
            if (P_DivlineSide(lx, ly, sx, sy, sdx, sdy) == P_DivlineSide(w.lines[l].x2, w.lines[l].y2, sx, sy, sdx, sdy)) { continue; }
            if (P_DivlineSide(sx, sy, lx, ly, ldx, ldy) == P_DivlineSide(x2, y2, lx, ly, ldx, ldy)) { continue; }
            if ((w.lines[l].flags & ML_TWOSIDED) == 0) { vis = false; break; }
            let f = w.segs[i].fs; let b = w.segs[i].bs;
            let ff = w.sectors[f].floorheight; let bf = w.sectors[b].floorheight;
            let fc = w.sectors[f].ceilingheight; let bc = w.sectors[b].ceilingheight;
            if (ff == bf && fc == bc) { continue; }
            let ot = min(fc, bc); let ob = max(ff, bf);
            if (ob >= ot) { vis = false; break; }
            let frac = P_InterceptVector(sx, sy, sdx, sdy, lx, ly, ldx, ldy);
            if (ff != bf) { bot = max(bot, fixeddiv(ob - zs, frac)); }
            if (fc != bc) { top = min(top, fixeddiv(ot - zs, frac)); }
            if (top <= bot) { vis = false; break; }
          }
          if (!vis || depth == 0) { break; }
          depth--;
          n = w.rs[depth];
        }
        g.topslope = top; g.bottomslope = bot;
      }
      ret(b2i(vis));
    }

    // ---------------------------------------------------------------- P_RadiusAttack(spot, source, damage)
    // locals 4 x, 5 y, 6 cur, 7 xl, 8 xh, 9 yh, 10 dist
    case q_Radius: {
      let s = L(1); let d = L(3) << 16u;
      let yl = (mo[s].y - d - g.bmaporgy) >> 23u; let xl = (mo[s].x - d - g.bmaporgx) >> 23u;
      SL(5, yl); SL(9, (mo[s].y + d - g.bmaporgy) >> 23u);
      SL(4, xl); SL(7, xl); SL(8, (mo[s].x + d - g.bmaporgx) >> 23u);
      SL(6, blockhead(xl, yl));
      pc = q_RA_Loop;
    }
    case q_RA_Loop: {
      var x = L(4); var y = L(5); var c = L(6);
      let s = L(1); let dmg = L(3);
      loop {
        if (c == 0) {
          x++;
          if (x > L(8)) { x = L(7); y++; }
          if (y > L(9)) { ret(0); break; }
          c = blockhead(x, y);
        } else {
          let ty = mo[c].ty;
          if ((mo[c].flags & MF_SHOOTABLE) != 0 && ty != MT_CYBORG && ty != MT_SPIDER) {
            let d = max((max(abs(mo[c].x - mo[s].x), abs(mo[c].y - mo[s].y)) - mo[c].radius) >> 16u, 0);
            if (d < dmg) {
              SL(4, x); SL(5, y); SL(6, c); SL(10, d);
              call2(q_Sight, q_RA_Seen, c, s);
              break;
            }
          }
          c = mo[c].bnext;
        }
      }
    }
    case q_RA_Seen: {
      if (rv != 0) { call4(q_Damage, q_RA_Next, L(6), L(1), L(2), L(3) - L(10)); } else { pc = q_RA_Next; }
    }
    case q_RA_Next: { SL(6, mo[L(6)].bnext); pc = q_RA_Loop; }

    // ---------------------------------------------------------------- P_ChangeSector(sector, crunch) -> nofit
    // locals 4 x, 5 y, 6 cur, 7 onfloor
    case q_ChangeSector: {
      let s = L(1);
      g.nofit = 0; g.crushchange = L(2);
      SL(4, w.sectors[s].bleft); SL(5, w.sectors[s].bbottom - 1); SL(6, 0);
      pc = q_CS_Loop;
    }
    case q_CS_Loop: {
      let s = L(1);
      var x = L(4); var y = L(5); var c = L(6);
      loop {
        if (c != 0) {
          SL(4, x); SL(5, y); SL(6, c);
          SL(7, b2i(mo[c].z == mo[c].floorz));
          call3(q_CheckPos, q_CS_Clip, c, mo[c].x, mo[c].y);
          break;
        }
        y++;
        if (y > w.sectors[s].btop) { y = w.sectors[s].bbottom; x++; }
        if (x > w.sectors[s].bright || w.sectors[s].bbottom > w.sectors[s].btop) { ret(g.nofit); break; }
        c = blockhead(x, y);
      }
    }
    case q_CS_Clip: {                    // rest of P_ThingHeightClip + PIT_ChangeSector
      let c = L(6);
      mo[c].floorz = g.tmfloorz; mo[c].ceilingz = g.tmceilingz;
      if (L(7) != 0) { mo[c].z = mo[c].floorz; }
      else if (mo[c].z + mo[c].height > mo[c].ceilingz) { mo[c].z = mo[c].ceilingz - mo[c].height; }
      if (mo[c].ceilingz - mo[c].floorz >= mo[c].height) { pc = q_CS_Next; }
      else if (mo[c].health <= 0) { call2(q_SetState, q_CS_Gib, c, S_GIBS); }
      else if ((mo[c].flags & MF_DROPPED) != 0) { P_RemoveMobj(c); pc = q_CS_Next; }
      else if ((mo[c].flags & MF_SHOOTABLE) == 0) { pc = q_CS_Next; }
      else {
        g.nofit = 1;
        if (g.crushchange != 0 && (g.leveltime & 3) == 0) { call4(q_Damage, q_CS_Blood, c, 0, 0, 10); }
        else { pc = q_CS_Next; }
      }
    }
    case q_CS_Gib: {
      let c = L(6);
      mo[c].flags &= ~MF_SOLID; mo[c].height = 0; mo[c].radius = 0;
      pc = q_CS_Next;
    }
    case q_CS_Blood: {
      let c = L(6);
      call4(q_SpawnMobj, q_CS_Blood2, mo[c].x, mo[c].y, mo[c].z + mo[c].height / 2, MT_BLOOD);
    }
    case q_CS_Blood2: {
      let m = rv;
      mo[m].momx = P_SubRandom() << 12u;
      mo[m].momy = P_SubRandom() << 12u;
      pc = q_CS_Next;
    }
    case q_CS_Next: { SL(6, mo[L(6)].bnext); pc = q_CS_Loop; }
    default: {}
  }
}

fn P_DivlineSide(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> i32 {
  if (ndx == 0) {
    if (x == nx) { return 2; }
    return select(b2i(ndy < 0), b2i(ndy > 0), x <= nx);
  }
  if (ndy == 0) {
    if (x == ny) { return 2; }           // original bug: x against node.y
    return select(b2i(ndx > 0), b2i(ndx < 0), y <= ny);
  }
  let left = (ndy >> 16u) * ((x - nx) >> 16u);
  let right = ((y - ny) >> 16u) * (ndx >> 16u);
  if (right < left) { return 0; }
  return select(1, 2, left == right);
}
