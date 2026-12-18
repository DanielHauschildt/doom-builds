// procs_map.wgsl — machine procedures of chapter 05 and 04: position check, moves, teleport placement,
// sliding, shots, blasts, squeeze check, moving planes, object turns, missiles, damage and death.

const L_RET0: i32 = 1;
const L_RETRV: i32 = 2;
fn p_ret0() { mret(0); }
fn p_retrv() { mret(rv); }

// generic cell cursor kept in frame slots b..b+6: xl, xh, yl, yh, cx, cy, cur (-2: load cell)
fn cursor_init(b: i32, xl: i32, xh: i32, yl: i32, yh: i32) {
  SL(b, xl); SL(b + 1, xh); SL(b + 2, yl); SL(b + 3, yh); SL(b + 4, xl); SL(b + 5, yl); SL(b + 6, -2);
}
fn cursor_next(b: i32, youter: bool) -> i32 {
  for (var guard = 0; guard < 1000000; guard++) {
    var cur = L(b + 6);
    if (cur == -2) {
      let cx = L(b + 4); let cy = L(b + 5);
      if (cx > L(b + 1) || cy > L(b + 3)) { return -1; }
      if (cx < 0 || cy < 0 || cx >= G.bmapwidth || cy >= G.bmapheight) { cur = -1; }
      else { cur = MA[MA_BLOCKLINKS + cy * G.bmapwidth + cx]; }
      SL(b + 6, cur);
    }
    if (cur != -1) { return cur; }
    var cx = L(b + 4); var cy = L(b + 5);
    if (youter) {
      cx = cx + 1;
      if (cx > L(b + 1)) { cx = L(b); cy = cy + 1; }
      if (cy > L(b + 3)) { return -1; }
    } else {
      cy = cy + 1;
      if (cy > L(b + 3)) { cy = L(b + 2); cx = cx + 1; }
      if (cx > L(b + 1)) { return -1; }
    }
    SL(b + 4, cx); SL(b + 5, cy); SL(b + 6, -2);
  }
  return -1;
}
fn cursor_advance(b: i32) { SL(b + 6, mo[L(b + 6)].bnext); }

// ---------------------------------------------------------------- P_CheckPosition: thing, x, y -> 1 free / 0 blocked
const L_CHECKPOS: i32 = 10;
const L_CHECKPOS_2: i32 = 11;
fn p_checkpos() {
  if (cp_setup(ar[0], ar[1], ar[2])) { mret(1); return; }
  let r = cp_things();
  if (r == 1) { mret(select(0, 1, cp_lines())); return; }
  if (r == 0) { mret(0); return; }
  let tm = G.tmthing;
  if (r == 2) { a4(G.cp_victim, tm, mo[tm].targ, G.cp_dmg); mcall(L_DAMAGE, L_RET0); return; }
  a4(G.cp_victim, tm, tm, G.cp_dmg); mcall(L_DAMAGE, L_CHECKPOS_2);
}
fn p_checkpos_2() {
  let t = G.tmthing;   // may be another object now (chapter 05 §3.2)
  mo[t].flags = mo[t].flags & ~MF_CHARGING;
  mo[t].momx = 0; mo[t].momy = 0; mo[t].momz = 0;
  a2(t, info(mo[t].mtype, MI_SPAWNSTATE)); mcall(L_SETSTATE, L_RET0);
}

// ---------------------------------------------------------------- P_TryMove: thing, x, y -> 1/0
const L_TRYMOVE: i32 = 20;
const L_TRYMOVE_1: i32 = 21;
const L_TRYMOVE_2: i32 = 22;
const L_TRYMOVE_3: i32 = 23;
fn p_trymove() {
  enter(7); SL(0, ar[0]); SL(1, ar[1]); SL(2, ar[2]);
  G.floatok = 0;
  a3(L(0), L(1), L(2)); mcall(L_CHECKPOS, L_TRYMOVE_1);
}
fn p_trymove_1() {
  if (rv == 0) { mret(0); return; }
  let t = L(0);
  let fl = mo[t].flags;
  if ((fl & MF_NO_CLIPPING) == 0) {
    if (G.tmceilingz - G.tmfloorz < mo[t].height) { mret(0); return; }
    G.floatok = 1;
    if ((fl & MF_TELEPORTING) == 0 && G.tmceilingz - mo[t].z < mo[t].height) { mret(0); return; }
    if ((fl & MF_TELEPORTING) == 0 && G.tmfloorz - mo[t].z > 24 * FRACUNIT) { mret(0); return; }
    if ((fl & (MF_CROSSES_LEDGES | MF_FLOATS)) == 0 && G.tmfloorz - G.tmdropoffz > 24 * FRACUNIT) { mret(0); return; }
  }
  P_UnsetThingPosition(t);
  SL(3, mo[t].x); SL(4, mo[t].y);
  mo[t].floorz = G.tmfloorz; mo[t].ceilingz = G.tmceilingz;
  mo[t].x = L(1); mo[t].y = L(2);
  P_SetThingPosition(t);
  if ((mo[t].flags & (MF_TELEPORTING | MF_NO_CLIPPING)) != 0) { mret(1); return; }
  pc = L_TRYMOVE_2;
}
fn p_trymove_2() {
  let t = L(0);
  loop { if (wd(50090)) { break; }
    let n = G.numspechit;
    G.numspechit = n - 1;
    if (n == 0) { mret(1); return; }
    if (n < 0 || n > 1024) { mret(1); return; }
    let ld = G.spechit[n - 1];
    let side = P_PointOnLineSide(mo[t].x, mo[t].y, ld);
    let oldside = P_PointOnLineSide(L(3), L(4), ld);
    if (side != oldside && lines[ld].special != 0) {
      SL(5, ld); SL(6, oldside);
      a4(ld, t, oldside, 0); mcall(L_LINESPECIAL, L_TRYMOVE_3); return;
    }
  }
}
// rv 1: the crossed line teleports (its special was already cleared if it works once)
fn p_trymove_3() {
  if (rv == 1) { a3(L(5), L(6), L(0)); mcall(L_TELEPORT, L_TRYMOVE_2); return; }
  pc = L_TRYMOVE_2;
}

// ---------------------------------------------------------------- EV_Teleport: line, side, thing -> 1/0
const L_TELEPORT: i32 = 30;
const L_TELEPORT_1: i32 = 31;
fn p_teleport() {
  let line = ar[0]; let side = ar[1]; let thing = ar[2];
  if ((mo[thing].flags & MF_MISSILE) != 0) { mret(0); return; }
  if (side == 1) { mret(0); return; }
  let tag = lines[line].tag;
  for (var i = 0; i < G.numsectors; i++) {
    if (sectors[i].tag != tag) { continue; }
    var th = G.th_head;
    while (th != -1) { if (wd(50121)) { break; }
      if (th < MAXMOBJ && mo[th].removed == 0 && mo[th].mtype == MT_TELEPORT_DESTINATION && sector_of(th) == i) {
        enter(5); SL(0, thing); SL(1, th); SL(2, mo[thing].x); SL(3, mo[thing].y); SL(4, mo[thing].z);
        a3(thing, mo[th].x, mo[th].y); mcall(L_TELEMOVE, L_TELEPORT_1); return;
      }
      th = th_next(th);
    }
  }
  mret(0);
}
fn p_teleport_1() {
  if (rv == 0) { mret(0); return; }
  let thing = L(0); let m = L(1);
  mo[thing].z = mo[thing].floorz;
  let p = mo[thing].player;
  if (p != -1) { G.players[p].viewz = mo[thing].z + G.players[p].viewheight; }
  var fog = P_SpawnMobj(L(2), L(3), L(4), MT_TELEPORT_FOG);
  S_StartSound(fog, SFX_TELEPT);
  let an = fineidx(mo[m].angle);
  fog = P_SpawnMobj(mo[m].x + 20 * finecosine(an), mo[m].y + 20 * finesine(an), mo[thing].z, MT_TELEPORT_FOG);
  S_StartSound(fog, SFX_TELEPT);
  if (p != -1) { mo[thing].reactiontime = 18; }
  mo[thing].angle = mo[m].angle;
  mo[thing].momx = 0; mo[thing].momy = 0; mo[thing].momz = 0;
  mret(1);
}

// ---------------------------------------------------------------- P_TeleportMove: thing, x, y -> 1/0
const L_TELEMOVE: i32 = 35;
const L_TELEMOVE_1: i32 = 36;
const L_TELEMOVE_2: i32 = 37;
fn p_telemove() {
  enter(10);
  let thing = ar[0]; let x = ar[1]; let y = ar[2];
  SL(7, thing); SL(8, x); SL(9, y);
  G.tmthing = thing; G.tmflags = mo[thing].flags; G.tmx = x; G.tmy = y;
  let r = mo[thing].radius;
  G.tmbbox[BOXTOP] = y + r; G.tmbbox[BOXBOTTOM] = y - r; G.tmbbox[BOXRIGHT] = x + r; G.tmbbox[BOXLEFT] = x - r;
  let ss = R_PointInSubsector(x, y);
  G.ceilingline = -1;
  let sec = subsectors[ss].sector;
  G.tmfloorz = sectors[sec].floorheight; G.tmdropoffz = G.tmfloorz; G.tmceilingz = sectors[sec].ceilingheight;
  G.validcount = G.validcount + 1;
  G.numspechit = 0;
  let xl = (G.tmbbox[BOXLEFT] - G.bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
  let xh = (G.tmbbox[BOXRIGHT] - G.bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
  let yl = (G.tmbbox[BOXBOTTOM] - G.bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
  let yh = (G.tmbbox[BOXTOP] - G.bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
  cursor_init(0, xl, xh, yl, yh);
  pc = L_TELEMOVE_1;
}
fn p_telemove_1() {
  loop { if (wd(50173)) { break; }
    let t = cursor_next(0, false);
    if (t == -1) { break; }
    let tm = G.tmthing;
    if ((mo[t].flags & MF_SHOOTABLE) != 0) {
      let blockdist = mo[t].radius + mo[tm].radius;
      if (!(iabs(mo[t].x - G.tmx) >= blockdist || iabs(mo[t].y - G.tmy) >= blockdist) && t != tm) {
        if (mo[tm].player == -1 && G.gamemap != 30) { mret(0); return; }
        a4(t, tm, tm, 10000); mcall(L_DAMAGE, L_TELEMOVE_2); return;
      }
    }
    cursor_advance(0);
  }
  let thing = L(7);
  P_UnsetThingPosition(thing);
  mo[thing].floorz = G.tmfloorz; mo[thing].ceilingz = G.tmceilingz;
  mo[thing].x = L(8); mo[thing].y = L(9);
  P_SetThingPosition(thing);
  mret(1);
}
fn p_telemove_2() { cursor_advance(0); pc = L_TELEMOVE_1; }

// ---------------------------------------------------------------- P_SlideMove: mo
const L_SLIDE: i32 = 40;
const L_SLIDE_RETRY: i32 = 41;
const L_SLIDE_1: i32 = 42;
const L_SLIDE_2: i32 = 43;
const L_SLIDE_3: i32 = 44;
const L_SLIDE_STAIR: i32 = 45;
const L_SLIDE_4: i32 = 46;
fn p_slide() { enter(2); SL(0, ar[0]); SL(1, 0); G.slidemo = ar[0]; pc = L_SLIDE_RETRY; }
fn p_slide_retry() {
  let m = L(0);
  let hc = L(1) + 1; SL(1, hc);
  if (hc == 3) { pc = L_SLIDE_STAIR; return; }
  var leadx: i32; var leady: i32; var trailx: i32; var traily: i32;
  let r = mo[m].radius;
  if (mo[m].momx > 0) { leadx = mo[m].x + r; trailx = mo[m].x - r; } else { leadx = mo[m].x - r; trailx = mo[m].x + r; }
  if (mo[m].momy > 0) { leady = mo[m].y + r; traily = mo[m].y - r; } else { leady = mo[m].y - r; traily = mo[m].y + r; }
  G.bestslidefrac = FRACUNIT + 1;
  let mx = mo[m].momx; let my = mo[m].momy;
  for (var k = 0; k < 3; k++) {
    let sx = select(leadx, trailx, k == 1); let sy = select(leady, traily, k == 2);
    path_collect(sx, sy, sx + mx, sy + my, PT_ADDLINES); slide_traverse_all();
  }
  if (G.bestslidefrac == FRACUNIT + 1) { pc = L_SLIDE_STAIR; return; }
  G.bestslidefrac = G.bestslidefrac - 0x800;
  if (G.bestslidefrac > 0) {
    let newx = FixedMul(mo[m].momx, G.bestslidefrac);
    let newy = FixedMul(mo[m].momy, G.bestslidefrac);
    a3(m, mo[m].x + newx, mo[m].y + newy); mcall(L_TRYMOVE, L_SLIDE_1); return;
  }
  pc = L_SLIDE_2;
}
fn p_slide_1() { if (rv == 0) { pc = L_SLIDE_STAIR; return; } pc = L_SLIDE_2; }
fn p_slide_2() {
  let m = L(0);
  G.bestslidefrac = FRACUNIT - (G.bestslidefrac + 0x800);
  if (G.bestslidefrac > FRACUNIT) { G.bestslidefrac = FRACUNIT; }
  if (G.bestslidefrac <= 0) { mret(0); return; }
  G.tmxmove = FixedMul(mo[m].momx, G.bestslidefrac);
  G.tmymove = FixedMul(mo[m].momy, G.bestslidefrac);
  P_HitSlideLine(G.bestslideline);
  mo[m].momx = G.tmxmove; mo[m].momy = G.tmymove;
  a3(m, mo[m].x + G.tmxmove, mo[m].y + G.tmymove); mcall(L_TRYMOVE, L_SLIDE_3);
}
fn p_slide_3() { if (rv == 0) { pc = L_SLIDE_RETRY; return; } mret(0); }
fn p_slide_stair() { let m = L(0); a3(m, mo[m].x, mo[m].y + mo[m].momy); mcall(L_TRYMOVE, L_SLIDE_4); }
fn p_slide_4() {
  if (rv != 0) { mret(0); return; }
  let m = L(0); a3(m, mo[m].x + mo[m].momx, mo[m].y); mcall(L_TRYMOVE, L_RET0);
}

// ---------------------------------------------------------------- P_LineAttack: t1, angle, distance, slope, damage
const L_LINEATTACK: i32 = 50;
const L_LINEATTACK_1: i32 = 51;
fn p_lineattack() {
  enter(1);
  line_attack_setup(ar[0], bitcast<u32>(ar[1]), ar[2], ar[3], ar[4]);
  SL(0, shoot_traverse());
  // lines with shoot specials met by the trace react first (they were queued during the traversal)
  mcall(L_SHOOTSPECIALS, L_LINEATTACK_1);
}
fn p_lineattack_1() {
  let th = L(0);
  if (th == -1) { mret(0); return; }
  a4(th, G.shootthing, G.shootthing, G.la_damage); mcall(L_DAMAGE, L_RET0);
}

// ---------------------------------------------------------------- P_RadiusAttack: spot, source, damage
const L_RADIUS: i32 = 55;
const L_RADIUS_1: i32 = 56;
const L_RADIUS_2: i32 = 57;
fn p_radius() {
  enter(7);
  let spot = ar[0]; let damage = ar[2];
  let dist = damage << 16u;
  let yh = (mo[spot].y + dist - G.bmaporgy) >> MAPBLOCKSHIFT;
  let yl = (mo[spot].y - dist - G.bmaporgy) >> MAPBLOCKSHIFT;
  let xh = (mo[spot].x + dist - G.bmaporgx) >> MAPBLOCKSHIFT;
  let xl = (mo[spot].x - dist - G.bmaporgx) >> MAPBLOCKSHIFT;
  G.bombspot = spot; G.bombsource = ar[1]; G.bombdamage = damage;
  cursor_init(0, xl, xh, yl, yh);
  pc = L_RADIUS_1;
}
fn p_radius_1() {
  loop { if (wd(50278)) { break; }
    let t = cursor_next(0, true);
    if (t == -1) { mret(0); return; }
    if ((mo[t].flags & MF_SHOOTABLE) != 0 && mo[t].mtype != MT_CYBERDEMON && mo[t].mtype != MT_SPIDER_MASTERMIND) {
      let spot = G.bombspot;
      let dx = iabs(mo[t].x - mo[spot].x); let dy = iabs(mo[t].y - mo[spot].y);
      var dist = dy; if (dx > dy) { dist = dx; }
      dist = (dist - mo[t].radius) >> 16u;
      if (dist < 0) { dist = 0; }
      if (dist < G.bombdamage && P_CheckSight(t, spot)) {
        a4(t, spot, G.bombsource, G.bombdamage - dist); mcall(L_DAMAGE, L_RADIUS_2); return;
      }
    }
    cursor_advance(0);
  }
}
fn p_radius_2() { cursor_advance(0); pc = L_RADIUS_1; }

// ---------------------------------------------------------------- P_ChangeSector: sector, crunch -> nofit
const L_CHSEC: i32 = 60;
const L_CHSEC_1: i32 = 61;
const L_CHSEC_2: i32 = 62;
const L_CHSEC_3: i32 = 63;
const L_CHSEC_4: i32 = 64;
fn p_chsec() {
  enter(9);
  let sec = ar[0];
  SL(7, sec);
  G.nofit = 0; G.crushchange = ar[1]; G.in_chsec = G.in_chsec + 1;
  cursor_init(0, sectors[sec].blockbox[BOXLEFT], sectors[sec].blockbox[BOXRIGHT], sectors[sec].blockbox[BOXBOTTOM], sectors[sec].blockbox[BOXTOP]);
  pc = L_CHSEC_1;
}
fn p_chsec_1() {
  let t = cursor_next(0, false);
  if (t == -1) { G.in_chsec = G.in_chsec - 1; mret(G.nofit); return; }
  SL(8, select(0, 1, mo[t].z == mo[t].floorz));
  a3(t, mo[t].x, mo[t].y); mcall(L_CHECKPOS, L_CHSEC_2);
}
fn p_chsec_2() {
  let t = L(6);
  mo[t].floorz = G.tmfloorz; mo[t].ceilingz = G.tmceilingz;
  if (L(8) != 0) { mo[t].z = mo[t].floorz; }
  else if (mo[t].z + mo[t].height > mo[t].ceilingz) { mo[t].z = mo[t].ceilingz - mo[t].height; }
  if (mo[t].ceilingz - mo[t].floorz >= mo[t].height) { cursor_advance(0); pc = L_CHSEC_1; return; }
  if (mo[t].health <= 0) { a2(t, S_CRUSHED_REMAINS); mcall(L_SETSTATE, L_CHSEC_3); return; }
  if ((mo[t].flags & MF_DROPPED) != 0) { P_RemoveMobj(t); cursor_advance(0); pc = L_CHSEC_1; return; }
  if ((mo[t].flags & MF_SHOOTABLE) == 0) { cursor_advance(0); pc = L_CHSEC_1; return; }
  G.nofit = 1;
  if (G.crushchange != 0 && (G.leveltime & 3) == 0) { a4(t, -1, -1, 10); mcall(L_DAMAGE, L_CHSEC_4); return; }
  cursor_advance(0); pc = L_CHSEC_1;
}
fn p_chsec_3() {
  let t = L(6);
  mo[t].flags = mo[t].flags & ~MF_SOLID; mo[t].height = 0; mo[t].radius = 0;
  cursor_advance(0); pc = L_CHSEC_1;
}
fn p_chsec_4() {
  let t = L(6);
  let b = P_SpawnMobj(mo[t].x, mo[t].y, mo[t].z + mo[t].height / 2, MT_BLOOD);
  mo[b].momx = P_SubRandom() << 12u;
  mo[b].momy = P_SubRandom() << 12u;
  cursor_advance(0); pc = L_CHSEC_1;
}

// ---------------------------------------------------------------- T_MovePlane: sector, speed, dest, crush, floorOrCeiling, direction
// result: 0 ok, 1 crushed (blocked), 2 pastdest (arrived)
const L_MOVEPLANE: i32 = 70;
const L_MP_PAST: i32 = 71;
const L_MP_RET2: i32 = 72;
const L_MP_DOWNF: i32 = 73;
const L_MP_RET1: i32 = 74;
const L_MP_UPF: i32 = 75;
const L_MP_DOWNC: i32 = 76;
fn mp_get(sec: i32, foc: i32) -> i32 { if (foc == 0) { return sectors[sec].floorheight; } return sectors[sec].ceilingheight; }
fn mp_set(sec: i32, foc: i32, v: i32) { if (foc == 0) { sectors[sec].floorheight = v; } else { sectors[sec].ceilingheight = v; } }
fn p_moveplane() {
  enter(7);
  for (var i = 0; i < 6; i++) { SL(i, ar[i]); }
  let sec = L(0); let speed = L(1); let dest = L(2); let crush = L(3); let foc = L(4); let dir = L(5);
  let h = mp_get(sec, foc);
  SL(6, h);
  if (dir == -1) {
    if (h - speed < dest) { mp_set(sec, foc, dest); a2(sec, crush); mcall(L_CHSEC, L_MP_PAST); return; }
    mp_set(sec, foc, h - speed);
    a2(sec, crush);
    if (foc == 0) { mcall(L_CHSEC, L_MP_DOWNF); } else { mcall(L_CHSEC, L_MP_DOWNC); }
    return;
  }
  if (dir == 1) {
    if (h + speed > dest) { mp_set(sec, foc, dest); a2(sec, crush); mcall(L_CHSEC, L_MP_PAST); return; }
    mp_set(sec, foc, h + speed);
    a2(sec, crush);
    if (foc == 0) { mcall(L_CHSEC, L_MP_UPF); } else { mcall(L_CHSEC, L_RET0); }
    return;
  }
  mret(0);
}
fn p_mp_past() {
  if (rv == 1) { mp_set(L(0), L(4), L(6)); a2(L(0), L(3)); mcall(L_CHSEC, L_MP_RET2); return; }
  mret(2);
}
fn p_mp_ret2() { mret(2); }
fn p_mp_ret1() { mret(1); }
fn p_mp_downf() {
  if (rv == 1) { mp_set(L(0), 0, L(6)); a2(L(0), L(3)); mcall(L_CHSEC, L_MP_RET1); return; }
  mret(0);
}
fn p_mp_upf() {   // floor up and ceiling down share this rule
  if (rv == 1) {
    if (L(3) == 1) { mret(1); return; }
    mp_set(L(0), L(4), L(6)); a2(L(0), L(3)); mcall(L_CHSEC, L_MP_RET1); return;
  }
  mret(0);
}
fn p_mp_downc() { p_mp_upf(); }

// ---------------------------------------------------------------- P_MobjThinker: m
const L_MOBJTHINK: i32 = 80;
const L_MOBJTHINK_1: i32 = 81;
const L_MOBJTHINK_2: i32 = 82;
fn p_mobjthink() {
  enter(1); let m = ar[0]; SL(0, m);
  if (mo[m].momx != 0 || mo[m].momy != 0 || (mo[m].flags & MF_CHARGING) != 0) { a1(m); mcall(L_XYMOVE, L_MOBJTHINK_1); return; }
  pc = L_MOBJTHINK_1;
}
fn p_mobjthink_1() {
  let m = L(0);
  if (mo[m].removed != 0) { mret(0); return; }
  if (mo[m].z != mo[m].floorz || mo[m].momz != 0) {
    if (zmovement(m)) { a1(m); mcall(L_EXPLODE, L_MOBJTHINK_2); return; }
  }
  pc = L_MOBJTHINK_2;
}
fn p_mobjthink_2() {
  let m = L(0);
  if (mo[m].removed != 0) { mret(0); return; }
  if (mo[m].tics != -1) {
    mo[m].tics = mo[m].tics - 1;
    if (mo[m].tics == 0) { a2(m, st_next(mo[m].state)); mcall(L_SETSTATE, L_RET0); return; }
    mret(0); return;
  }
  if ((mo[m].flags & MF_COUNTS_AS_KILL) == 0) { mret(0); return; }
  if (G.respawnmonsters == 0) { mret(0); return; }
  mo[m].movecount = mo[m].movecount + 1;
  if (mo[m].movecount < 12 * 35) { mret(0); return; }
  if ((G.leveltime & 31) != 0) { mret(0); return; }
  if (P_Random() > 4) { mret(0); return; }
  a1(m); mcall(L_NIGHTMARE, L_RET0);
}
// vertical movement (chapter 04 §4.2); returns true if the missile explodes
fn zmovement(m: i32) -> bool {
  let p = mo[m].player;
  if (p != -1 && mo[m].z < mo[m].floorz) {
    G.players[p].viewheight = G.players[p].viewheight - (mo[m].floorz - mo[m].z);
    G.players[p].deltaviewheight = (VIEWHEIGHT - G.players[p].viewheight) >> 3u;
  }
  mo[m].z = mo[m].z + mo[m].momz;
  let tg = mo[m].targ;
  if ((mo[m].flags & MF_FLOATS) != 0 && tg != -1) {
    if ((mo[m].flags & MF_CHARGING) == 0 && (mo[m].flags & MF_ADJUSTING_HEIGHT) == 0) {
      let dist = AproxDistance(mo[m].x - mo[tg].x, mo[m].y - mo[tg].y);
      let delta = (mo[tg].z + (mo[m].height >> 1u)) - mo[m].z;
      if (delta < 0 && dist < -(delta * 3)) { mo[m].z = mo[m].z - FLOATSPEED; }
      else if (delta > 0 && dist < delta * 3) { mo[m].z = mo[m].z + FLOATSPEED; }
    }
  }
  if (mo[m].z <= mo[m].floorz) {
    let ultimate = G.gameversion >= EXE_ULTIMATE;
    if (ultimate && (mo[m].flags & MF_CHARGING) != 0) { mo[m].momz = -mo[m].momz; }
    if (mo[m].momz < 0) {
      if (p != -1 && mo[m].momz < -GRAVITY * 8) {
        G.players[p].deltaviewheight = mo[m].momz >> 3u;
        S_StartSound(m, SFX_OOF);
      }
      mo[m].momz = 0;
    }
    mo[m].z = mo[m].floorz;
    if (!ultimate && (mo[m].flags & MF_CHARGING) != 0) { mo[m].momz = -mo[m].momz; }
    if ((mo[m].flags & MF_MISSILE) != 0 && (mo[m].flags & MF_NO_CLIPPING) == 0) { return true; }
  } else if ((mo[m].flags & MF_NO_GRAVITY) == 0) {
    if (mo[m].momz == 0) { mo[m].momz = -GRAVITY * 2; } else { mo[m].momz = mo[m].momz - GRAVITY; }
  }
  if (mo[m].z + mo[m].height > mo[m].ceilingz) {
    if (mo[m].momz > 0) { mo[m].momz = 0; }
    mo[m].z = mo[m].ceilingz - mo[m].height;
    if ((mo[m].flags & MF_CHARGING) != 0) { mo[m].momz = -mo[m].momz; }
    if ((mo[m].flags & MF_MISSILE) != 0 && (mo[m].flags & MF_NO_CLIPPING) == 0) { return true; }
  }
  return false;
}

// ---------------------------------------------------------------- P_XYMovement: m
const L_XYMOVE: i32 = 90;
const L_XYMOVE_LOOP: i32 = 91;
const L_XYMOVE_1: i32 = 92;
const L_XYMOVE_2: i32 = 93;
fn p_xymove() {
  enter(4); let m = ar[0]; SL(0, m);
  if (mo[m].momx == 0 && mo[m].momy == 0) {
    if ((mo[m].flags & MF_CHARGING) != 0) {
      mo[m].flags = mo[m].flags & ~MF_CHARGING;
      mo[m].momx = 0; mo[m].momy = 0; mo[m].momz = 0;
      a2(m, info(mo[m].mtype, MI_SPAWNSTATE)); mcall(L_SETSTATE, L_RET0); return;
    }
    mret(0); return;
  }
  SL(1, mo[m].player);
  mo[m].momx = clamp(mo[m].momx, -MAXMOVE, MAXMOVE);
  mo[m].momy = clamp(mo[m].momy, -MAXMOVE, MAXMOVE);
  SL(2, mo[m].momx); SL(3, mo[m].momy);
  pc = L_XYMOVE_LOOP;
}
fn p_xymove_loop() {
  let m = L(0); var xmove = L(2); var ymove = L(3);
  var tx: i32; var ty: i32;
  if (xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2) {
    tx = mo[m].x + xmove / 2; ty = mo[m].y + ymove / 2;
    xmove = xmove >> 1u; ymove = ymove >> 1u;
  } else {
    tx = mo[m].x + xmove; ty = mo[m].y + ymove; xmove = 0; ymove = 0;
  }
  SL(2, xmove); SL(3, ymove);
  a3(m, tx, ty); mcall(L_TRYMOVE, L_XYMOVE_1);
}
fn p_xymove_1() {
  let m = L(0);
  if (rv == 0) {
    if (mo[m].player != -1) { a1(m); mcall(L_SLIDE, L_XYMOVE_2); return; }
    if ((mo[m].flags & MF_MISSILE) != 0) {
      let cl = G.ceilingline;
      if (cl != -1 && lines[cl].backsector != -1 && sectors[lines[cl].backsector].ceilingpic == G.skyflatnum) {
        P_RemoveMobj(m); mret(0); return;
      }
      a1(m); mcall(L_EXPLODE, L_XYMOVE_2); return;
    }
    mo[m].momx = 0; mo[m].momy = 0;
  }
  pc = L_XYMOVE_2;
}
fn p_xymove_2() {
  if (L(2) != 0 || L(3) != 0) { pc = L_XYMOVE_LOOP; return; }
  let m = L(0); let p = L(1);
  if (p != -1 && (G.players[p].cheats & CF_NOMOMENTUM) != 0) { mo[m].momx = 0; mo[m].momy = 0; mret(0); return; }
  if ((mo[m].flags & (MF_MISSILE | MF_CHARGING)) != 0) { mret(0); return; }
  if (mo[m].z > mo[m].floorz) { mret(0); return; }
  let mx = mo[m].momx; let my = mo[m].momy;
  if ((mo[m].flags & MF_CORPSE) != 0) {
    if (mx > FRACUNIT / 4 || mx < -FRACUNIT / 4 || my > FRACUNIT / 4 || my < -FRACUNIT / 4) {
      if (mo[m].floorz != sectors[sector_of(m)].floorheight) { mret(0); return; }
    }
  }
  if (mx > -STOPSPEED && mx < STOPSPEED && my > -STOPSPEED && my < STOPSPEED &&
      (p == -1 || (G.players[p].cmd_forward == 0 && G.players[p].cmd_side == 0))) {
    if (p != -1) {
      let pm = G.players[p].mo;
      if (u32(mo[pm].state - S_PLAYER_CHASE_1) < 4u) { set_state_noaction(pm, S_PLAYER); }
    }
    mo[m].momx = 0; mo[m].momy = 0;
  } else {
    mo[m].momx = FixedMul(mx, FRICTION); mo[m].momy = FixedMul(my, FRICTION);
  }
  mret(0);
}

// ---------------------------------------------------------------- P_ExplodeMissile: m
const L_EXPLODE: i32 = 100;
const L_EXPLODE_1: i32 = 101;
fn p_explode() {
  enter(1); let m = ar[0]; SL(0, m);
  mo[m].momx = 0; mo[m].momy = 0; mo[m].momz = 0;
  a2(m, info(mo[m].mtype, MI_DEATHSTATE)); mcall(L_SETSTATE, L_EXPLODE_1);
}
fn p_explode_1() {
  let m = L(0);
  mo[m].tics = mo[m].tics - (P_Random() & 3);
  if (mo[m].tics < 1) { mo[m].tics = 1; }
  mo[m].flags = mo[m].flags & ~MF_MISSILE;
  let ds = info(mo[m].mtype, MI_DEATHSOUND);
  if (ds != 0) { S_StartSound(m, ds); }
  mret(0);
}

// ---------------------------------------------------------------- P_NightmareRespawn: m
const L_NIGHTMARE: i32 = 105;
const L_NIGHTMARE_1: i32 = 106;
fn p_nightmare() {
  enter(3); let m = ar[0]; SL(0, m);
  let x = mo[m].sp_x << 16u; let y = mo[m].sp_y << 16u;
  SL(1, x); SL(2, y);
  a3(m, x, y); mcall(L_CHECKPOS, L_NIGHTMARE_1);
}
fn p_nightmare_1() {
  if (rv == 0) { mret(0); return; }
  let m = L(0); let x = L(1); let y = L(2);
  var ss = R_PointInSubsector(mo[m].x, mo[m].y);
  var f = P_SpawnMobj(mo[m].x, mo[m].y, sectors[subsectors[ss].sector].floorheight, MT_TELEPORT_FOG);
  S_StartSound(f, SFX_TELEPT);
  ss = R_PointInSubsector(x, y);
  f = P_SpawnMobj(x, y, sectors[subsectors[ss].sector].floorheight, MT_TELEPORT_FOG);
  S_StartSound(f, SFX_TELEPT);
  var z = ONFLOORZ;
  if ((info(mo[m].mtype, MI_FLAGS) & MF_HANGS_FROM_CEILING) != 0) { z = ONCEILINGZ; }
  let n = P_SpawnMobj(x, y, z, mo[m].mtype);
  mo[n].sp_x = mo[m].sp_x; mo[n].sp_y = mo[m].sp_y; mo[n].sp_angle = mo[m].sp_angle; mo[n].sp_type = mo[m].sp_type; mo[n].sp_options = mo[m].sp_options;
  mo[n].angle = ang_of_deg(mo[m].sp_angle);
  if ((mo[m].sp_options & 8) != 0) { mo[n].flags = mo[n].flags | MF_AMBUSH; }
  mo[n].reactiontime = 18;
  P_RemoveMobj(m);
  mret(0);
}

// ---------------------------------------------------------------- missiles
// P_SpawnMissile: source, dest, type -> missile
const L_SPAWNMISSILE: i32 = 110;
const L_SPAWNMISSILE_1: i32 = 111;
fn p_spawnmissile() {
  enter(1);
  let src = ar[0]; let dest = ar[1]; let t = ar[2];
  let th = P_SpawnMobj(mo[src].x, mo[src].y, mo[src].z + 32 * FRACUNIT, t);
  let ss = info(t, MI_SEESOUND);
  if (ss != 0) { S_StartSound(th, ss); }
  mo[th].targ = src;
  var dx = 0; var dy = 0; var dz = 0; var dfl = 0;
  if (dest != -1) { dx = mo[dest].x; dy = mo[dest].y; dz = mo[dest].z; dfl = mo[dest].flags; }
  var an = PointToAngle2(mo[src].x, mo[src].y, dx, dy);
  if ((dfl & MF_SHADOWED) != 0) { an = an + bitcast<u32>(P_SubRandom() << 20u); }
  mo[th].angle = an;
  let fi = fineidx(an);
  let speed = info(t, MI_SPEED);
  mo[th].momx = FixedMul(speed, finecosine(fi));
  mo[th].momy = FixedMul(speed, finesine(fi));
  var dist = AproxDistance(dx - mo[src].x, dy - mo[src].y);
  dist = dist / speed;
  if (dist < 1) { dist = 1; }
  mo[th].momz = (dz - mo[src].z) / dist;
  SL(0, th);
  a1(th); mcall(L_CHECKMSPAWN, L_SPAWNMISSILE_1);
}
fn p_spawnmissile_1() { mret(L(0)); }
// P_CheckMissileSpawn: th
const L_CHECKMSPAWN: i32 = 115;
const L_CHECKMSPAWN_1: i32 = 116;
fn p_checkmspawn() {
  enter(1); let th = ar[0]; SL(0, th);
  mo[th].tics = mo[th].tics - (P_Random() & 3);
  if (mo[th].tics < 1) { mo[th].tics = 1; }
  mo[th].x = mo[th].x + (mo[th].momx >> 1u);
  mo[th].y = mo[th].y + (mo[th].momy >> 1u);
  mo[th].z = mo[th].z + (mo[th].momz >> 1u);
  a3(th, mo[th].x, mo[th].y); mcall(L_TRYMOVE, L_CHECKMSPAWN_1);
}
fn p_checkmspawn_1() {
  if (rv == 0) { a1(L(0)); mcall(L_EXPLODE, L_RET0); return; }
  mret(0);
}
// P_SpawnPlayerMissile: source, type
const L_SPAWNPMISSILE: i32 = 120;
fn p_spawnpmissile() {
  let src = ar[0]; let t = ar[1];
  var an = mo[src].angle;
  var slope = aim_spread(src, an);
  an = G.aim_angle;
  if (G.linetarget == -1) { an = mo[src].angle; slope = 0; }
  let th = P_SpawnMobj(mo[src].x, mo[src].y, mo[src].z + 32 * FRACUNIT, t);
  let ss = info(t, MI_SEESOUND);
  if (ss != 0) { S_StartSound(th, ss); }
  mo[th].targ = src;
  mo[th].angle = an;
  let speed = info(t, MI_SPEED);
  mo[th].momx = FixedMul(speed, finecosine(fineidx(an)));
  mo[th].momy = FixedMul(speed, finesine(fineidx(an)));
  mo[th].momz = FixedMul(speed, slope);
  a1(th); mcall(L_CHECKMSPAWN, L_RET0);
}

// ---------------------------------------------------------------- P_DamageMobj: tgt, inflictor, source, damage
const L_DAMAGE: i32 = 130;
const L_DAMAGE_1: i32 = 131;
fn p_damage() {
  enter(4);
  let tgt = ar[0]; let inflictor = ar[1]; let source = ar[2]; var damage = ar[3];
  SL(0, tgt); SL(1, inflictor); SL(2, source);
  if ((mo[tgt].flags & MF_SHOOTABLE) == 0) { mret(0); return; }
  if (mo[tgt].health <= 0) { mret(0); return; }
  if ((mo[tgt].flags & MF_CHARGING) != 0) { mo[tgt].momx = 0; mo[tgt].momy = 0; mo[tgt].momz = 0; }
  let p = mo[tgt].player;
  if (p != -1 && G.gameskill == 0) { damage = damage >> 1u; }
  if (inflictor != -1 && (mo[tgt].flags & MF_NO_CLIPPING) == 0 &&
      (source == -1 || mo[source].player == -1 || G.players[mo[source].player].readyweapon != wp_chainsaw)) {
    var ang = PointToAngle2(mo[inflictor].x, mo[inflictor].y, mo[tgt].x, mo[tgt].y);
    var thrust = damage * (FRACUNIT >> 3u) * 100 / info(mo[tgt].mtype, MI_MASS);
    if (damage < 40 && damage > mo[tgt].health && mo[tgt].z - mo[inflictor].z > 64 * FRACUNIT && (P_Random() & 1) != 0) {
      ang = ang + ANG180; thrust = thrust * 4;
    }
    let fi = fineidx(ang);
    mo[tgt].momx = mo[tgt].momx + FixedMul(thrust, finecosine(fi));
    mo[tgt].momy = mo[tgt].momy + FixedMul(thrust, finesine(fi));
  }
  if (p != -1) {
    if (sectors[sector_of(tgt)].special == 11 && damage >= mo[tgt].health) { damage = mo[tgt].health - 1; }
    if (damage < 1000 && ((G.players[p].cheats & CF_GODMODE) != 0 || G.players[p].powers[pw_invulnerability] != 0)) { mret(0); return; }
    if (G.players[p].armortype != 0) {
      var saved: i32;
      if (G.players[p].armortype == 1) { saved = damage / 3; } else { saved = damage / 2; }
      if (G.players[p].armorpoints <= saved) { saved = G.players[p].armorpoints; G.players[p].armortype = 0; }
      G.players[p].armorpoints = G.players[p].armorpoints - saved;
      damage = damage - saved;
    }
    G.players[p].health = G.players[p].health - damage;
    if (G.players[p].health < 0) { G.players[p].health = 0; }
    G.players[p].attacker = source;
    G.players[p].damagecount = G.players[p].damagecount + damage;
    if (G.players[p].damagecount > 100) { G.players[p].damagecount = 100; }
  }
  mo[tgt].health = mo[tgt].health - damage;
  SL(3, damage);
  if (mo[tgt].health <= 0) { a2(source, tgt); mcall(L_KILL, L_RET0); return; }
  if (P_Random() < info(mo[tgt].mtype, MI_PAINCHANCE) && (mo[tgt].flags & MF_CHARGING) == 0) {
    mo[tgt].flags = mo[tgt].flags | MF_JUST_HURT;
    a2(tgt, info(mo[tgt].mtype, MI_PAINSTATE)); mcall(L_SETSTATE, L_DAMAGE_1); return;
  }
  pc = L_DAMAGE_1;
}
fn p_damage_1() {
  let tgt = L(0); let source = L(2);
  mo[tgt].reactiontime = 0;
  if ((mo[tgt].threshold == 0 || mo[tgt].mtype == MT_ARCH_VILE) && source != -1 && (source != tgt || G.gameversion == EXE_1_2) && mo[source].mtype != MT_ARCH_VILE) {
    mo[tgt].targ = source;
    mo[tgt].threshold = 100;
    let t = mo[tgt].mtype;
    if (mo[tgt].state == info(t, MI_SPAWNSTATE) && info(t, MI_SEESTATE) != 0) {
      a2(tgt, info(t, MI_SEESTATE)); mcall(L_SETSTATE, L_RET0); return;
    }
  }
  mret(0);
}

// ---------------------------------------------------------------- P_KillMobj: source, tgt
const L_KILL: i32 = 135;
const L_KILL_1: i32 = 136;
const L_KILL_2: i32 = 137;
fn p_kill() {
  enter(2);
  let source = ar[0]; let tgt = ar[1];
  SL(0, source); SL(1, tgt);
  var fl = mo[tgt].flags & ~(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
  if (mo[tgt].mtype != MT_LOST_SOUL) { fl = fl & ~MF_NO_GRAVITY; }
  fl = fl | MF_CORPSE | MF_CROSSES_LEDGES;
  mo[tgt].flags = fl;
  mo[tgt].height = mo[tgt].height >> 2u;
  let tp = mo[tgt].player;
  if (source != -1 && mo[source].player != -1) {
    let sp = mo[source].player;
    if ((fl & MF_COUNTS_AS_KILL) != 0) { G.players[sp].killcount = G.players[sp].killcount + 1; }
    if (tp != -1) { G.players[sp].frags[tp] = G.players[sp].frags[tp] + 1; }
  } else if (G.netgame == 0 && (fl & MF_COUNTS_AS_KILL) != 0) {
    G.players[0].killcount = G.players[0].killcount + 1;
  }
  if (tp != -1) {
    if (source == -1) { G.players[tp].frags[tp] = G.players[tp].frags[tp] + 1; }
    mo[tgt].flags = mo[tgt].flags & ~MF_SOLID;
    G.players[tp].playerstate = PST_DEAD;
    a3(tp, 0, weap(G.players[tp].readyweapon, WI_DOWN)); mcall(L_SETPSPR, L_KILL_1); return;
  }
  pc = L_KILL_1;
}
fn p_kill_1() {
  let tgt = L(1);
  let tp = mo[tgt].player;
  if (tp != -1 && tp == G.consoleplayer && G.automapactive != 0) { AM_Stop(); }
  let t = mo[tgt].mtype;
  var st = info(t, MI_DEATHSTATE);
  if (mo[tgt].health < -info(t, MI_SPAWNHEALTH) && info(t, MI_XDEATHSTATE) != 0) { st = info(t, MI_XDEATHSTATE); }
  a2(tgt, st); mcall(L_SETSTATE, L_KILL_2);
}
fn p_kill_2() {
  let tgt = L(1);
  mo[tgt].tics = mo[tgt].tics - (P_Random() & 3);
  if (mo[tgt].tics < 1) { mo[tgt].tics = 1; }
  var item = -1;
  let t = mo[tgt].mtype;
  if (t == MT_SS_SOLDIER || t == MT_ZOMBIEMAN) { item = MT_CLIP; }
  else if (t == MT_SHOTGUN_GUY) { item = MT_SHOTGUN_PICKUP; }
  else if (t == MT_CHAINGUNNER) { item = MT_CHAINGUN_PICKUP; }
  if (item != -1 && G.gameversion != EXE_CHEX) {
    let d = P_SpawnMobj(mo[tgt].x, mo[tgt].y, ONFLOORZ, item);
    mo[d].flags = mo[d].flags | MF_DROPPED;
  }
  mret(0);
}

// ---------------------------------------------------------------- P_SetMobjState: m, state -> 1 if still there
const L_SETSTATE: i32 = 140;
const L_SETSTATE_LOOP: i32 = 141;
const L_SETSTATE_2: i32 = 142;
fn p_setstate() { enter(3); SL(0, ar[0]); SL(1, ar[1]); SL(2, 0); pc = L_SETSTATE_LOOP; }
fn p_setstate_loop() {
  let m = L(0); var s = L(1);
  for (var guard = 0; guard < 10000; guard++) {
    if (s == 0) { mo[m].state = 0; P_RemoveMobj(m); mret(0); return; }
    mo[m].state = s; mo[m].tics = st_tics(s); mo[m].sprite = st_sprite(s); mo[m].frame = st_frame(s);
    SL(1, s);
    let act = st_action(s);
    if (act != 0) {
      if (mobj_action_is_machine(act)) { a1(m); mcall(L_ACT + act, L_SETSTATE_2); return; }
      mobj_action_leaf(m, act);
    }
    if (mo[m].tics != 0) { mret(1); return; }
    s = st_next(s);
  }
  fatal_error_code(9010);
  mret(0);
}
fn p_setstate_2() {
  let m = L(0);
  if (mo[m].tics != 0) { mret(1); return; }
  let n = L(2) + 1; SL(2, n);
  if (n > 10000) { fatal_error_code(9010); mret(0); return; }
  SL(1, st_next(L(1)));
  pc = L_SETSTATE_LOOP;
}

fn dispatch_map(p: i32) {
  switch (p) {
    case L_RET0: { p_ret0(); }
    case L_RETRV: { p_retrv(); }
    case L_CHECKPOS: { p_checkpos(); }
    case L_CHECKPOS_2: { p_checkpos_2(); }
    case L_TRYMOVE: { p_trymove(); }
    case L_TRYMOVE_1: { p_trymove_1(); }
    case L_TRYMOVE_2: { p_trymove_2(); }
    case L_TRYMOVE_3: { p_trymove_3(); }
    case L_TELEPORT: { p_teleport(); }
    case L_TELEPORT_1: { p_teleport_1(); }
    case L_TELEMOVE: { p_telemove(); }
    case L_TELEMOVE_1: { p_telemove_1(); }
    case L_TELEMOVE_2: { p_telemove_2(); }
    case L_SLIDE: { p_slide(); }
    case L_SLIDE_RETRY: { p_slide_retry(); }
    case L_SLIDE_1: { p_slide_1(); }
    case L_SLIDE_2: { p_slide_2(); }
    case L_SLIDE_3: { p_slide_3(); }
    case L_SLIDE_STAIR: { p_slide_stair(); }
    case L_SLIDE_4: { p_slide_4(); }
    case L_LINEATTACK: { p_lineattack(); }
    case L_LINEATTACK_1: { p_lineattack_1(); }
    case L_RADIUS: { p_radius(); }
    case L_RADIUS_1: { p_radius_1(); }
    case L_RADIUS_2: { p_radius_2(); }
    case L_CHSEC: { p_chsec(); }
    case L_CHSEC_1: { p_chsec_1(); }
    case L_CHSEC_2: { p_chsec_2(); }
    case L_CHSEC_3: { p_chsec_3(); }
    case L_CHSEC_4: { p_chsec_4(); }
    case L_MOVEPLANE: { p_moveplane(); }
    case L_MP_PAST: { p_mp_past(); }
    case L_MP_RET2: { p_mp_ret2(); }
    case L_MP_DOWNF: { p_mp_downf(); }
    case L_MP_RET1: { p_mp_ret1(); }
    case L_MP_UPF: { p_mp_upf(); }
    case L_MP_DOWNC: { p_mp_downc(); }
    case L_MOBJTHINK: { p_mobjthink(); }
    case L_MOBJTHINK_1: { p_mobjthink_1(); }
    case L_MOBJTHINK_2: { p_mobjthink_2(); }
    case L_XYMOVE: { p_xymove(); }
    case L_XYMOVE_LOOP: { p_xymove_loop(); }
    case L_XYMOVE_1: { p_xymove_1(); }
    case L_XYMOVE_2: { p_xymove_2(); }
    case L_EXPLODE: { p_explode(); }
    case L_EXPLODE_1: { p_explode_1(); }
    case L_NIGHTMARE: { p_nightmare(); }
    case L_NIGHTMARE_1: { p_nightmare_1(); }
    case L_SPAWNMISSILE: { p_spawnmissile(); }
    case L_SPAWNMISSILE_1: { p_spawnmissile_1(); }
    case L_CHECKMSPAWN: { p_checkmspawn(); }
    case L_CHECKMSPAWN_1: { p_checkmspawn_1(); }
    case L_SPAWNPMISSILE: { p_spawnpmissile(); }
    case L_DAMAGE: { p_damage(); }
    case L_DAMAGE_1: { p_damage_1(); }
    case L_KILL: { p_kill(); }
    case L_KILL_1: { p_kill_1(); }
    case L_KILL_2: { p_kill_2(); }
    case L_SETSTATE: { p_setstate(); }
    case L_SETSTATE_LOOP: { p_setstate_loop(); }
    case L_SETSTATE_2: { p_setstate_2(); }
    default: { fatal_error_code(9000); }
  }
}
