// sim_enemy.wgsl — monster behavior (spec 06). Actions run as machine functions with the object in local 0. GPLv2.

const DI_NODIR: i32 = 8;
fn xspeed(d: i32) -> i32 { let t = array<i32, 8>(65536, 47000, 0, -47000, -65536, -47000, 0, 47000); return t[d]; }
fn yspeed(d: i32) -> i32 { let t = array<i32, 8>(0, 47000, 65536, 47000, 0, -47000, -65536, -47000); return t[d]; }

fn tgt(m: i32) -> i32 { return gs.mobjs[m].targ; }

// P_LookForPlayers (spec 06 §2.1). machine: locals 0 actor 1 allaround 2 count 3 stop 4 body
fn m_look() {
  var pc = gs.m.pc[gs.m.sp];
  let a = L(0);
  for (var g = 0; g < 16; g++) {
    if (pc == 0) { SL(2, 0); SL(3, (gs.mobjs[a].lastlook - 1) & 3); pc = 1; }
    if (pc == 1) {
      let ll = gs.mobjs[a].lastlook;
      if (gs.g.playeringame[ll] != 0) {
        let cc = L(2); SL(2, cc + 1);
        if (cc == 2 || ll == L(3)) { ret(0); return; }
        let pm = gs.players[ll].mo;
        if (gs.players[ll].health > 0) { SL(4, pm); call(F_SIGHT, 2, a, pm, 0, 0); return; }
      }
      gs.mobjs[a].lastlook = (ll + 1) & 3;
      continue;
    }
    // pc 2: sight known
    pc = 1;
    var ok = gs.m.rv != 0;
    let pm = L(4);
    if (ok && L(1) == 0) {
      let an = point_to_angle2(gs.mobjs[a].x, gs.mobjs[a].y, gs.mobjs[pm].x, gs.mobjs[pm].y) - gs.mobjs[a].angle;
      if (an > ANG90 && an < ANG270) {
        let dist = aprox_dist(gs.mobjs[pm].x - gs.mobjs[a].x, gs.mobjs[pm].y - gs.mobjs[a].y);
        if (dist > MELEERANGE) { ok = false; }
      }
    }
    if (ok) { gs.mobjs[a].targ = pm; ret(1); return; }
    gs.mobjs[a].lastlook = (gs.mobjs[a].lastlook + 1) & 3;
  }
  fatal(231, 0, 0);
}
// P_CheckMeleeRange. machine: locals 0 actor
fn m_meleerange() {
  let a = L(0);
  let t = tgt(a);
  if (t < 0) { ret(0); return; }
  let dist = aprox_dist(gs.mobjs[t].x - gs.mobjs[a].x, gs.mobjs[t].y - gs.mobjs[a].y);
  if (dist >= MELEERANGE - 20 * FRACUNIT + mi(gs.mobjs[t].mtype, MI_RADIUS)) { ret(0); return; }
  SL(1, t); tail(F_SIGHT);
}
// P_CheckMissileRange. machine: locals 0 actor
fn m_missilerange() {
  let a = L(0);
  let t = tgt(a);
  if (gs.m.pc[gs.m.sp] == 0) { call(F_SIGHT, 1, a, t, 0, 0); return; }
  if (gs.m.rv == 0) { ret(0); return; }
  if ((gs.mobjs[a].flags & MF_JUST_HURT) != 0) { gs.mobjs[a].flags &= ~MF_JUST_HURT; ret(1); return; }
  if (gs.mobjs[a].reactiontime != 0) { ret(0); return; }
  let ty = gs.mobjs[a].mtype;
  var dist = aprox_dist(gs.mobjs[a].x - gs.mobjs[t].x, gs.mobjs[a].y - gs.mobjs[t].y) - 64 * FRACUNIT;
  if (mi(ty, MI_MELEESTATE) == 0) { dist -= 128 * FRACUNIT; }
  dist = dist >> 16u;
  if (ty == MT_ARCH_VILE) { if (dist > 14 * 64) { ret(0); return; } }
  if (ty == MT_REVENANT) { if (dist < 196) { ret(0); return; } dist = dist >> 1u; }
  if (ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL) { dist = dist >> 1u; }
  if (dist > 200) { dist = 200; }
  if (ty == MT_CYBERDEMON && dist > 160) { dist = 160; }
  if (p_random() < dist) { ret(0); return; }
  ret(1); return;
}
fn face_target(a: i32) {
  let t = tgt(a);
  if (t < 0) { return; }
  gs.mobjs[a].flags &= ~MF_AMBUSH;
  gs.mobjs[a].angle = point_to_angle2(gs.mobjs[a].x, gs.mobjs[a].y, gs.mobjs[t].x, gs.mobjs[t].y);
  if ((gs.mobjs[t].flags & MF_SHADOWED) != 0) { let r1 = p_random(); let r2 = p_random(); gs.mobjs[a].angle += u32((r1 - r2) << 21u); }
}
fn is_mobj_alive_thinker(node: i32) -> bool { return gs.thinker_kind[node] == TK_MOBJ; }

// next crossed line a monster tries to use (good = L(1))
fn monmove_next() {
  let a = L(0);
  for (var k = 0; k < 100000; k++) {
    let n = gs.g.numspechit;
    gs.g.numspechit = n - 1;
    if (n <= 0) { break; }
    if (n - 1 < MAXSPECHIT) { call(F_SPECIAL, 2, gs.g.spechit[n - 1], 0, a, 1); return; }
  }
  ret(L(1));
}
// P_Move (spec 06 §4.1). locals 0 actor 1 good
fn m_monmove() {
  let pc = gs.m.pc[gs.m.sp];
  let a = L(0);
  if (pc == 2) {
    if (gs.m.rv != 0) { SL(1, 1); }
    monmove_next(); return;
  }
  if (pc == 0) {
    let d = gs.mobjs[a].movedir;
    if (d == DI_NODIR) { ret(0); return; }
    if (d < 0 || d >= 8) { fatal(230, d, 0); ret(0); return; }
    let spd = mi(gs.mobjs[a].mtype, MI_SPEED);
    call(F_TRYMOVE, 1, a, gs.mobjs[a].x + spd * xspeed(d), gs.mobjs[a].y + spd * yspeed(d), 0); return;
  }
  if (gs.m.rv == 0) {
    if ((gs.mobjs[a].flags & MF_FLOATS) != 0 && gs.g.floatok != 0) {
      if (gs.mobjs[a].z < gs.g.tmfloorz) { gs.mobjs[a].z += FLOATSPEED; } else { gs.mobjs[a].z -= FLOATSPEED; }
      gs.mobjs[a].flags |= MF_ADJUSTING_HEIGHT;
      ret(1); return;
    }
    if (gs.g.numspechit == 0) { ret(0); return; }
    gs.mobjs[a].movedir = DI_NODIR;
    SL(1, 0);
    monmove_next(); return;
  }
  gs.mobjs[a].flags &= ~MF_ADJUSTING_HEIGHT;
  if ((gs.mobjs[a].flags & MF_FLOATS) == 0) { gs.mobjs[a].z = gs.mobjs[a].floorz; }
  ret(1);
}
// P_TryWalk. locals 0 actor
fn m_trywalk() {
  if (gs.m.pc[gs.m.sp] == 0) { call(F_MONMOVE, 1, L(0), 0, 0, 0); return; }
  if (gs.m.rv == 0) { ret(0); return; }
  gs.mobjs[L(0)].movecount = p_random() & 15;
  ret(1);
}
// P_NewChaseDir (spec 06 §4.3). locals 0 actor 1 olddir 2 turnaround 3 d1 4 d2 5 tdir 6 dirstep
fn m_newchasedir() {
  var pc = gs.m.pc[gs.m.sp];
  let a = L(0);
  for (var g = 0; g < 64; g++) {
    switch (pc) {
      case 0: {
        let t = tgt(a);
        if (t < 0) { fatal(231, a, 0); ret(0); return; }
        let olddir = gs.mobjs[a].movedir;
        let opp = array<i32, 9>(4, 5, 6, 7, 0, 1, 2, 3, 8);
        let turnaround = opp[clamp(olddir, 0, 8)];
        SL(1, olddir); SL(2, turnaround);
        let dx = gs.mobjs[t].x - gs.mobjs[a].x; let dy = gs.mobjs[t].y - gs.mobjs[a].y;
        var d1 = DI_NODIR; var d2 = DI_NODIR;
        if (dx > 10 * FRACUNIT) { d1 = 0; } else if (dx < -10 * FRACUNIT) { d1 = 4; }
        if (dy < -10 * FRACUNIT) { d2 = 6; } else if (dy > 10 * FRACUNIT) { d2 = 2; }
        SL(7, dx); SL(8, dy);
        SL(3, d1); SL(4, d2);
        if (d1 != DI_NODIR && d2 != DI_NODIR) {
          let diags = array<i32, 4>(3, 1, 5, 7);
          gs.mobjs[a].movedir = diags[(select(0, 1, dy < 0) << 1u) + select(0, 1, dx > 0)];
          if (gs.mobjs[a].movedir != turnaround) { call(F_TRYWALK, 1, a, 0, 0, 0); return; }
        }
        pc = 2;
      }
      case 1: { if (gs.m.rv != 0) { ret(0); return; } pc = 2; }
      case 2: {
        var d1 = L(3); var d2 = L(4);
        if (p_random() > 200 || iabs(L(8)) > iabs(L(7))) { let t = d1; d1 = d2; d2 = t; }
        if (d1 == L(2)) { d1 = DI_NODIR; }
        if (d2 == L(2)) { d2 = DI_NODIR; }
        SL(3, d1); SL(4, d2);
        if (d1 != DI_NODIR) { gs.mobjs[a].movedir = d1; call(F_TRYWALK, 3, a, 0, 0, 0); return; }
        pc = 4;
      }
      case 3: { if (gs.m.rv != 0) { ret(0); return; } pc = 4; }
      case 4: {
        if (L(4) != DI_NODIR) { gs.mobjs[a].movedir = L(4); call(F_TRYWALK, 5, a, 0, 0, 0); return; }
        pc = 6;
      }
      case 5: { if (gs.m.rv != 0) { ret(0); return; } pc = 6; }
      case 6: {
        if (L(1) != DI_NODIR) { gs.mobjs[a].movedir = L(1); call(F_TRYWALK, 7, a, 0, 0, 0); return; }
        pc = 8;
      }
      case 7: { if (gs.m.rv != 0) { ret(0); return; } pc = 8; }
      case 8: {
        if ((p_random() & 1) != 0) { SL(5, 0); SL(6, 1); } else { SL(5, 7); SL(6, -1); }
        pc = 9;
      }
      case 9: { // loop over all directions
        let td = L(5);
        if (td < 0 || td > 7) { pc = 11; continue; }
        SL(5, td + L(6));
        if (td != L(2)) { gs.mobjs[a].movedir = td; call(F_TRYWALK, 10, a, 0, 0, 0); return; }
      }
      case 10: { if (gs.m.rv != 0) { ret(0); return; } pc = 9; }
      case 11: {
        if (L(2) != DI_NODIR) { gs.mobjs[a].movedir = L(2); call(F_TRYWALK, 12, a, 0, 0, 0); return; }
        pc = 13;
      }
      case 12: { if (gs.m.rv != 0) { ret(0); return; } pc = 13; }
      default: { gs.mobjs[a].movedir = DI_NODIR; ret(0); return; }
    }
  }
}

// A_Look (spec 06 §2)
fn a_look() {
  let a = L(0);
  var pc = gs.m.pc[gs.m.sp];
  if (pc == 5) { ret(0); return; }
  if (pc == 0) {
    gs.mobjs[a].threshold = 0;
    let targ = gs.sectors[gs.mobjs[a].sector].soundtarget;
    pc = 2;
    if (targ >= 0 && (gs.mobjs[targ].flags & MF_SHOOTABLE) != 0) {
      gs.mobjs[a].targ = targ;
      if ((gs.mobjs[a].flags & MF_AMBUSH) != 0) { call(F_SIGHT, 1, a, targ, 0, 0); return; }
      pc = 3;
    }
  }
  if (pc == 1) { if (gs.m.rv != 0) { pc = 3; } else { pc = 2; } }
  if (pc == 2) { call(F_LOOK, 4, a, 0, 0, 0); return; }
  if (pc == 4 && gs.m.rv == 0) { ret(0); return; }
  let ty = gs.mobjs[a].mtype;
  let ss = mi(ty, MI_SEESOUND);
  if (ss != 0) {
    var sound = ss;
    if (ss == SFX_POSIT1 || ss == SFX_POSIT2 || ss == SFX_POSIT3) { sound = SFX_POSIT1 + p_random() % 3; }
    else if (ss == SFX_BGSIT1 || ss == SFX_BGSIT2) { sound = SFX_BGSIT1 + p_random() % 2; }
    if (ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON) { s_start(-1, sound); } else { s_start(a, sound); }
  }
  call(F_SETSTATE, 5, a, mi(ty, MI_SEESTATE), 0, 0);
}

// A_Chase (spec 06 §5). locals 0 actor
fn a_chase() {
  var pc = gs.m.pc[gs.m.sp];
  let a = L(0);
  for (var g = 0; g < 32; g++) {
    switch (pc) {
      case 0: {
        if (gs.mobjs[a].reactiontime != 0) { gs.mobjs[a].reactiontime -= 1; }
        if (gs.mobjs[a].threshold != 0) {
          let t = tgt(a);
          if (t < 0 || gs.mobjs[t].health <= 0) { gs.mobjs[a].threshold = 0; } else { gs.mobjs[a].threshold -= 1; }
        }
        if (gs.mobjs[a].movedir < 8) {
          gs.mobjs[a].angle &= (7u << 29u);
          let delta = i32(gs.mobjs[a].angle - (u32(gs.mobjs[a].movedir) << 29u));
          if (delta > 0) { gs.mobjs[a].angle -= ANG45; } else if (delta < 0) { gs.mobjs[a].angle += ANG45; }
        }
        let t = tgt(a);
        let ty = gs.mobjs[a].mtype;
        if (t < 0 || (gs.mobjs[t].flags & MF_SHOOTABLE) == 0) { call(F_LOOK, 6, a, 1, 0, 0); return; }
        if ((gs.mobjs[a].flags & MF_JUST_ATTACKED) != 0) {
          gs.mobjs[a].flags &= ~MF_JUST_ATTACKED;
          if (gs.g.gameskill != 4 && gs.g.fastparm == 0) { call(F_NEWCHASEDIR, 20, a, 0, 0, 0); return; }
          ret(0); return;
        }
        if (mi(ty, MI_MELEESTATE) != 0) { call(F_MELEERANGE, 7, a, 0, 0, 0); return; }
        pc = 8;
      }
      case 6: {
        if (gs.m.rv != 0) { ret(0); return; }
        call(F_SETSTATE, 20, a, mi(gs.mobjs[a].mtype, MI_SPAWNSTATE), 0, 0); return;
      }
      case 7: {
        let ty = gs.mobjs[a].mtype;
        if (gs.m.rv != 0) {
          let snd = mi(ty, MI_ATTACKSOUND);
          if (snd != 0) { s_start(a, snd); }
          call(F_SETSTATE, 20, a, mi(ty, MI_MELEESTATE), 0, 0); return;
        }
        pc = 8;
      }
      case 8: {
        pc = 2;
        if (mi(gs.mobjs[a].mtype, MI_MISSILESTATE) != 0) {
          if (!(gs.g.gameskill < 4 && gs.g.fastparm == 0 && gs.mobjs[a].movecount != 0)) {
            call(F_MISSILERANGE, 9, a, 0, 0, 0); return;
          }
        }
      }
      case 9: {
        if (pc == 9 && gs.m.rv != 0) { call(F_SETSTATE, 1, a, mi(gs.mobjs[a].mtype, MI_MISSILESTATE), 0, 0); return; }
        pc = 2;
      }
      case 1: { gs.mobjs[a].flags |= MF_JUST_ATTACKED; ret(0); return; }
      case 2: { // nomissile
        if (gs.g.netgame != 0 && gs.mobjs[a].threshold == 0) { call(F_SIGHT, 10, a, tgt(a), 0, 0); return; }
        pc = 11;
      }
      case 10: {
        if (gs.m.rv == 0) { call(F_LOOK, 12, a, 1, 0, 0); return; }
        pc = 11;
      }
      case 12: {
        if (pc == 12 && gs.m.rv != 0) { ret(0); return; }
        pc = 11;
      }
      case 11: {
        gs.mobjs[a].movecount -= 1;
        if (gs.mobjs[a].movecount < 0) { call(F_NEWCHASEDIR, 4, a, 0, 0, 0); return; }
        call(F_MONMOVE, 3, a, 0, 0, 0); return;
      }
      case 3: { if (gs.m.rv == 0) { call(F_NEWCHASEDIR, 4, a, 0, 0, 0); return; } pc = 4; }
      case 4: {
        let snd = mi(gs.mobjs[a].mtype, MI_ACTIVESOUND);
        if (snd != 0 && p_random() < 3) { s_start(a, snd); }
        ret(0); return;
      }
      default: { ret(0); return; }
    }
  }
}

// bullets of monsters (spec 06 §6.2). locals 0 actor 1 bangle 2 slope 3 count
fn a_bullets(kind: i32) {
  var pc = gs.m.pc[gs.m.sp];
  let a = L(0);
  if (pc == 0) {
    let t = tgt(a);
    if (t < 0) { ret(0); return; }
    if (kind == 0) { face_target(a); s_start(a, SFX_PISTOL); SL(3, 1); }
    else { s_start(a, SFX_SHOTGN); face_target(a); SL(3, select(1, 3, kind == 1)); }
    SL(1, i32(gs.mobjs[a].angle));
    call(F_AIM, 5, a, i32(gs.mobjs[a].angle), MISSILERANGE, 0); return;
  }
  if (pc == 5) { SL(2, gs.m.rv); pc = 1; }
  let n = L(3);
  if (n <= 0) { ret(0); return; }
  SL(3, n - 1);
  let r1 = p_random(); let r2 = p_random();
  let angle = u32(L(1)) + u32((r1 - r2) << 20u);
  let damage = ((p_random() % 5) + 1) * 3;
  call(F_LINEATTACK, 1, a, i32(angle), MISSILERANGE, L(2)); SL(4, damage);
}
fn a_refire(limit: i32) {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 1) { ret(0); return; }
  if (pc == 0) {
    face_target(a);
    if (p_random() < limit) { ret(0); return; }
    let t = tgt(a);
    if (t >= 0 && gs.mobjs[t].health > 0) { call(F_SIGHT, 2, a, t, 0, 0); return; }
  } else if (gs.m.rv != 0) { ret(0); return; }
  call(F_SETSTATE, 1, a, mi(gs.mobjs[a].mtype, MI_SEESTATE), 0, 0);
}
// claws, bites and simple missiles (spec 06 §6.3)
fn a_melee_or_missile(face: bool, sound: i32, mult: i32, dice: i32, missile: i32) {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 1) { ret(0); return; }
  let t = tgt(a);
  if (pc == 0) {
    if (t < 0) { ret(0); return; }
    if (face) { face_target(a); }
    if (dice > 0) { call(F_MELEERANGE, 2, a, 0, 0, 0); return; }
  }
  if (pc == 2 && gs.m.rv != 0) {
    if (sound != 0) { s_start(a, sound); }
    let damage = (p_random() % dice + 1) * mult;
    call(F_DAMAGE, 1, t, a, a, damage); return;
  }
  if (missile >= 0) { call(F_SPAWNMISSILE, 1, a, t, missile, 0); return; }
  ret(0);
}
fn a_skel_fist() {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 1) { ret(0); return; }
  let t = tgt(a);
  if (pc == 0) {
    if (t < 0) { ret(0); return; }
    face_target(a);
    call(F_MELEERANGE, 2, a, 0, 0, 0); return;
  }
  if (gs.m.rv != 0) {
    let damage = ((p_random() % 10) + 1) * 6;
    s_start(a, SFX_SKEPCH);
    call(F_DAMAGE, 1, t, a, a, damage); return;
  }
  ret(0);
}
fn a_skel_missile() {
  let a = L(0);
  if (gs.m.pc[gs.m.sp] == 0) {
    let t = tgt(a);
    if (t < 0) { ret(0); return; }
    face_target(a);
    gs.mobjs[a].z += 16 * FRACUNIT;
    call(F_SPAWNMISSILE, 1, a, t, MT_REVENANT_MISSILE, 0); return;
  }
  gs.mobjs[a].z -= 16 * FRACUNIT;
  let mo = gs.m.rv;
  gs.mobjs[mo].x += gs.mobjs[mo].momx; gs.mobjs[mo].y += gs.mobjs[mo].momy;
  gs.mobjs[mo].tracer = tgt(a);
  ret(0);
}
fn a_tracer() {
  let a = L(0);
  if ((gs.g.gametic & 3) != 0) { ret(0); return; }
  spawn_puff(gs.mobjs[a].x, gs.mobjs[a].y, gs.mobjs[a].z);
  let th = spawn_mobj(gs.mobjs[a].x - gs.mobjs[a].momx, gs.mobjs[a].y - gs.mobjs[a].momy, gs.mobjs[a].z, MT_SMOKE);
  gs.mobjs[th].momz = FRACUNIT;
  gs.mobjs[th].tics -= p_random() & 3;
  if (gs.mobjs[th].tics < 1) { gs.mobjs[th].tics = 1; }
  let dest = gs.mobjs[a].tracer;
  if (dest < 0 || gs.mobjs[dest].health <= 0) { ret(0); return; }
  let exact = point_to_angle2(gs.mobjs[a].x, gs.mobjs[a].y, gs.mobjs[dest].x, gs.mobjs[dest].y);
  if (exact != gs.mobjs[a].angle) {
    if (exact - gs.mobjs[a].angle > 0x80000000u) {
      gs.mobjs[a].angle -= 0x0C000000u;
      if (exact - gs.mobjs[a].angle < 0x80000000u) { gs.mobjs[a].angle = exact; }
    } else {
      gs.mobjs[a].angle += 0x0C000000u;
      if (exact - gs.mobjs[a].angle > 0x80000000u) { gs.mobjs[a].angle = exact; }
    }
  }
  let e = ang_fine(gs.mobjs[a].angle);
  let speed = mi(gs.mobjs[a].mtype, MI_SPEED);
  gs.mobjs[a].momx = fixmul(speed, finecosine(e));
  gs.mobjs[a].momy = fixmul(speed, finesine(e));
  var dist = aprox_dist(gs.mobjs[dest].x - gs.mobjs[a].x, gs.mobjs[dest].y - gs.mobjs[a].y);
  if (speed != 0) { dist = dist / speed; }
  if (dist < 1) { dist = 1; }
  let slope = (gs.mobjs[dest].z + 40 * FRACUNIT - gs.mobjs[a].z) / dist;
  if (slope < gs.mobjs[a].momz) { gs.mobjs[a].momz -= FRACUNIT / 8; } else { gs.mobjs[a].momz += FRACUNIT / 8; }
  ret(0);
}
fn turn_missile(mo: i32, d: u32) {
  gs.mobjs[mo].angle += d;
  let an = ang_fine(gs.mobjs[mo].angle);
  let speed = mi(gs.mobjs[mo].mtype, MI_SPEED);
  gs.mobjs[mo].momx = fixmul(speed, finecosine(an));
  gs.mobjs[mo].momy = fixmul(speed, finesine(an));
}
const FATSPREAD: u32 = 0x08000000u;
// mancubus volleys (spec 06 §6.5). locals 0 actor
fn a_fat(v: i32) {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  switch (pc) {
    case 0: {
      face_target(a);
      if (v == 1) { gs.mobjs[a].angle += FATSPREAD; }
      if (v == 2) { gs.mobjs[a].angle -= FATSPREAD; }
      call(F_SPAWNMISSILE, 1, a, tgt(a), MT_MANCUBUS_SHOT, 0); return;
    }
    case 1: {
      if (v == 3) { turn_missile(gs.m.rv, 0u - FATSPREAD / 2u); }
      call(F_SPAWNMISSILE, 2, a, tgt(a), MT_MANCUBUS_SHOT, 0); return;
    }
    case 2: {
      if (v == 1) { turn_missile(gs.m.rv, FATSPREAD); }
      if (v == 2) { turn_missile(gs.m.rv, 0u - FATSPREAD * 2u); }
      if (v == 3) { turn_missile(gs.m.rv, FATSPREAD / 2u); }
      ret(0); return;
    }
    default: { ret(0); return; }
  }
}
// arch-vile (spec 06 §6.6). locals 0 actor 1 xl 2 xh 3 yl 4 yh 5 bx 6 by 7 thing
fn a_vile_chase() {
  var pc = gs.m.pc[gs.m.sp];
  let a = L(0);
  for (var g = 0; g < 1000000; g++) {
    switch (pc) {
      case 0: {
        let d = gs.mobjs[a].movedir;
        if (d == DI_NODIR || d < 0 || d > 7) { pc = 20; continue; }
        let spd = mi(gs.mobjs[a].mtype, MI_SPEED);
        gs.g.viletryx = gs.mobjs[a].x + spd * xspeed(d);
        gs.g.viletryy = gs.mobjs[a].y + spd * yspeed(d);
        SL(1, bmx(gs.g.viletryx - MAXRADIUS * 2)); SL(2, bmx(gs.g.viletryx + MAXRADIUS * 2));
        SL(3, bmy(gs.g.viletryy - MAXRADIUS * 2)); SL(4, bmy(gs.g.viletryy + MAXRADIUS * 2));
        gs.g.vileobj = a;
        SL(5, L(1)); SL(6, L(3)); SL(7, cell_things(L(1), L(3)));
        pc = 1;
      }
      case 1: {
        if (L(5) > L(2)) { pc = 20; continue; }
        let th = L(7);
        if (th == -1) {
          var by = L(6) + 1; var bx = L(5);
          if (by > L(4)) { by = L(3); bx += 1; }
          SL(5, bx); SL(6, by);
          if (bx <= L(2)) { SL(7, cell_things(bx, by)); }
          continue;
        }
        // PIT_VileCheck
        if ((gs.mobjs[th].flags & MF_CORPSE) == 0 || gs.mobjs[th].tics != -1 || mi(gs.mobjs[th].mtype, MI_RAISESTATE) == 0) { pc = 3; continue; }
        let maxdist = mi(gs.mobjs[th].mtype, MI_RADIUS) + mi(MT_ARCH_VILE, MI_RADIUS);
        if (mabs(gs.mobjs[th].x - gs.g.viletryx) > maxdist || mabs(gs.mobjs[th].y - gs.g.viletryy) > maxdist) { pc = 3; continue; }
        gs.g.corpsehit = th;
        gs.mobjs[th].momx = 0; gs.mobjs[th].momy = 0;
        gs.mobjs[th].height = gs.mobjs[th].height << 2u;
        call(F_CHECKPOS, 2, th, gs.mobjs[th].x, gs.mobjs[th].y, 0); return;
      }
      case 2: {
        let ch = gs.g.corpsehit;
        gs.mobjs[ch].height = gs.mobjs[ch].height >> 2u;
        if (gs.m.rv == 0) { pc = 3; continue; }
        // raise it
        let temp = gs.mobjs[a].targ;
        gs.mobjs[a].targ = ch;
        face_target(a);
        gs.mobjs[a].targ = temp;
        call(F_SETSTATE, 4, a, S_ARCH_VILE_HEAL_1, 0, 0); return;
      }
      case 3: { SL(7, gs.mobjs[L(7)].bnext); pc = 1; }
      case 4: {
        let ch = gs.g.corpsehit;
        s_start(ch, SFX_SLOP);
        call(F_SETSTATE, 5, ch, mi(gs.mobjs[ch].mtype, MI_RAISESTATE), 0, 0); return;
      }
      case 5: {
        let ch = gs.g.corpsehit;
        let ty = gs.mobjs[ch].mtype;
        gs.mobjs[ch].height = gs.mobjs[ch].height << 2u;
        gs.mobjs[ch].flags = mi(ty, MI_FLAGS);
        gs.mobjs[ch].health = mi(ty, MI_SPAWNHEALTH);
        gs.mobjs[ch].targ = -1;
        ret(0); return;
      }
      case 20: { tail(F_A_BASE + A_CHASE); return; }
      default: { ret(0); return; }
    }
  }
}
fn m_firefollow() {
  let f = L(0);
  let dest = gs.mobjs[f].tracer;
  if (gs.m.pc[gs.m.sp] == 0) {
    if (dest < 0) { ret(0); return; }
    let vt = gs.mobjs[f].targ;
    if (vt < 0) { ret(0); return; }
    call(F_SIGHT, 1, vt, dest, 0, 0); return;
  }
  if (gs.m.rv == 0) { ret(0); return; }
  let an = ang_fine(gs.mobjs[dest].angle);
  unset_thing_position(f);
  gs.mobjs[f].x = gs.mobjs[dest].x + fixmul(24 * FRACUNIT, finecosine(an));
  gs.mobjs[f].y = gs.mobjs[dest].y + fixmul(24 * FRACUNIT, finesine(an));
  gs.mobjs[f].z = gs.mobjs[dest].z;
  set_thing_position(f);
  ret(0);
}
fn a_vile_target() {
  let a = L(0);
  let t = tgt(a);
  if (t < 0) { ret(0); return; }
  face_target(a);
  let fog = spawn_mobj(gs.mobjs[t].x, gs.mobjs[t].x, gs.mobjs[t].z, MT_ARCH_VILE_FIRE);
  gs.mobjs[a].tracer = fog;
  gs.mobjs[fog].targ = a;
  gs.mobjs[fog].tracer = t;
  SL(0, fog); tail(F_FIREFOLLOW);
}
fn a_vile_attack() {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  let t = tgt(a);
  if (pc == 0) {
    if (t < 0) { ret(0); return; }
    face_target(a);
    call(F_SIGHT, 2, a, t, 0, 0); return;
  }
  if (pc == 2) {
    if (gs.m.rv == 0) { ret(0); return; }
    s_start(a, SFX_BAREXP);
    call(F_DAMAGE, 1, t, a, a, 20); return;
  }
  if (pc == 1) {
    gs.mobjs[t].momz = 1000 * FRACUNIT / mi(gs.mobjs[t].mtype, MI_MASS);
    let an = ang_fine(gs.mobjs[a].angle);
    let fire = gs.mobjs[a].tracer;
    if (fire < 0) { ret(0); return; }
    gs.mobjs[fire].x = gs.mobjs[t].x - fixmul(24 * FRACUNIT, finecosine(an));
    gs.mobjs[fire].y = gs.mobjs[t].y - fixmul(24 * FRACUNIT, finesine(an));
    call(F_RADIUS, 3, fire, a, 70, 0); return;
  }
  ret(0);
}
// lost soul charge (spec 06 §6.7)
fn skull_attack(a: i32) {
  let dest = tgt(a);
  if (dest < 0) { return; }
  gs.mobjs[a].flags |= MF_CHARGING;
  s_start(a, mi(gs.mobjs[a].mtype, MI_ATTACKSOUND));
  face_target(a);
  let an = ang_fine(gs.mobjs[a].angle);
  gs.mobjs[a].momx = fixmul(20 * FRACUNIT, finecosine(an));
  gs.mobjs[a].momy = fixmul(20 * FRACUNIT, finesine(an));
  var dist = aprox_dist(gs.mobjs[dest].x - gs.mobjs[a].x, gs.mobjs[dest].y - gs.mobjs[a].y);
  dist = dist / (20 * FRACUNIT);
  if (dist < 1) { dist = 1; }
  gs.mobjs[a].momz = (gs.mobjs[dest].z + (gs.mobjs[dest].height >> 1u) - gs.mobjs[a].z) / dist;
}
// A_PainShootSkull (spec 06 §6.8). locals 0 actor 1 angle 2 newmobj
fn m_painshoot() {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    var count = 0;
    var t = gs.thinker_next[0];
    for (var k = 0; k < NUMTHINKERNODES && t != 0; k++) {
      if (gs.thinker_kind[t] == TK_MOBJ && gs.mobjs[t - 1].mtype == MT_LOST_SOUL) { count += 1; }
      t = gs.thinker_next[t];
    }
    if (count > 20) { ret(0); return; }
    let an = ang_fine(u32(L(1)));
    let prestep = 4 * FRACUNIT + 3 * (mi(gs.mobjs[a].mtype, MI_RADIUS) + mi(MT_LOST_SOUL, MI_RADIUS)) / 2;
    let x = gs.mobjs[a].x + fixmul(prestep, finecosine(an));
    let y = gs.mobjs[a].y + fixmul(prestep, finesine(an));
    let z = gs.mobjs[a].z + 8 * FRACUNIT;
    let nm = spawn_mobj(x, y, z, MT_LOST_SOUL);
    SL(2, nm);
    call(F_TRYMOVE, 1, nm, gs.mobjs[nm].x, gs.mobjs[nm].y, 0); return;
  }
  if (pc == 1) {
    let nm = L(2);
    if (gs.m.rv == 0) { call(F_DAMAGE, 2, nm, a, a, 10000); return; }
    gs.mobjs[nm].targ = tgt(a);
    skull_attack(nm);
  }
  ret(0);
}
fn a_pain_attack() {
  let a = L(0);
  if (gs.m.pc[gs.m.sp] != 0) { ret(0); return; }
  if (tgt(a) < 0) { ret(0); return; }
  face_target(a);
  call(F_PAINSHOOT, 1, a, i32(gs.mobjs[a].angle), 0, 0);
}
fn a_pain_die() {
  let a = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) { gs.mobjs[a].flags &= ~MF_SOLID; }
  if (pc < 3) { call(F_PAINSHOOT, pc + 1, a, i32(gs.mobjs[a].angle + ANG90 * u32(pc + 1)), 0, 0); return; }
  ret(0);
}
fn a_scream() {
  let a = L(0);
  let ds = mi(gs.mobjs[a].mtype, MI_DEATHSOUND);
  if (ds == 0) { ret(0); return; }
  var sound = ds;
  if (ds == SFX_PODTH1 || ds == SFX_PODTH2 || ds == SFX_PODTH3) { sound = SFX_PODTH1 + p_random() % 3; }
  else if (ds == SFX_BGDTH1 || ds == SFX_BGDTH2) { sound = SFX_BGDTH1 + p_random() % 2; }
  let ty = gs.mobjs[a].mtype;
  if (ty == MT_SPIDER_MASTERMIND || ty == MT_CYBERDEMON) { s_start(-1, sound); } else { s_start(a, sound); }
  ret(0);
}
fn other_alive_of_type(m: i32) -> bool {
  var t = gs.thinker_next[0];
  for (var k = 0; k < NUMTHINKERNODES && t != 0; k++) {
    if (gs.thinker_kind[t] == TK_MOBJ) {
      let m2 = t - 1;
      if (m2 != m && gs.mobjs[m2].mtype == gs.mobjs[m].mtype && gs.mobjs[m2].health > 0) { return true; }
    }
    t = gs.thinker_next[t];
  }
  return false;
}
// A_BossDeath (spec 06 §7.1)
fn a_boss_death() {
  let m = L(0);
  if (gs.m.pc[gs.m.sp] != 0) { ret(0); return; }
  let ty = gs.mobjs[m].mtype;
  let map = gs.g.gamemap; let ep = gs.g.gameepisode;
  if (commercial()) {
    if (map != 7) { ret(0); return; }
    if (ty != MT_MANCUBUS && ty != MT_ARACHNOTRON) { ret(0); return; }
  } else {
    switch (ep) {
      case 1: { if (map != 8 || ty != MT_BARON) { ret(0); return; } }
      case 2: { if (map != 8 || ty != MT_CYBERDEMON) { ret(0); return; } }
      case 3: { if (map != 8 || ty != MT_SPIDER_MASTERMIND) { ret(0); return; } }
      case 4: {
        if (map == 6) { if (ty != MT_CYBERDEMON) { ret(0); return; } }
        else if (map == 8) { if (ty != MT_SPIDER_MASTERMIND) { ret(0); return; } }
        else { ret(0); return; }
      }
      default: { if (map != 8) { ret(0); return; } }
    }
  }
  var alive = false;
  for (var i = 0; i < 4; i++) { if (gs.g.playeringame[i] != 0 && gs.players[i].health > 0) { alive = true; } }
  if (!alive) { ret(0); return; }
  if (other_alive_of_type(m)) { ret(0); return; }
  var code = 0; var tag = 666;
  if (commercial()) {
    if (ty == MT_MANCUBUS) { code = ACT_FLOOR | (1 << 8u); }
    if (ty == MT_ARACHNOTRON) { code = ACT_FLOOR | (5 << 8u); tag = 667; }
  } else {
    if (ep == 1) { code = ACT_FLOOR | (1 << 8u); }
    if (ep == 4) {
      if (map == 6) { code = ACT_DOOR | (6 << 8u); }
      if (map == 8) { code = ACT_FLOOR | (1 << 8u); }
    }
  }
  if (code != 0) { call(F_SPECIAL, 1, tag, code, -1, 3); return; }
  g_exit_level();
  ret(0);
}
fn a_keen_die() {
  let m = L(0);
  gs.mobjs[m].flags &= ~MF_SOLID;
  if (gs.m.pc[gs.m.sp] != 0 || other_alive_of_type(m)) { ret(0); return; }
  call(F_SPECIAL, 1, 666, ACT_DOOR | (3 << 8u), -1, 3);
}
// Icon of Sin (spec 06 §8)
fn a_brain_awake() {
  gs.g.numbraintargets = 0; gs.g.braintargeton = 0;
  var t = gs.thinker_next[0];
  for (var k = 0; k < NUMTHINKERNODES && t != 0; k++) {
    if (gs.thinker_kind[t] == TK_MOBJ && gs.mobjs[t - 1].mtype == MT_CUBE_TARGET) {
      if (gs.g.numbraintargets < 32) { gs.g.braintargets[gs.g.numbraintargets] = t - 1; }
      gs.g.numbraintargets += 1;
    }
    t = gs.thinker_next[t];
  }
  s_start(-1, SFX_BOSSIT);
  ret(0);
}
// locals 0 mo 1 x 2 th
fn a_brain_scream() {
  var pc = gs.m.pc[gs.m.sp];
  let m = L(0);
  for (var g = 0; g < 4; g++) {
    if (pc == 0) { SL(1, gs.mobjs[m].x - 196 * FRACUNIT); pc = 1; }
    if (pc == 1) {
      let x = L(1);
      if (x >= gs.mobjs[m].x + 320 * FRACUNIT) { s_start(-1, SFX_BOSDTH); ret(0); return; }
      let y = gs.mobjs[m].y - 320 * FRACUNIT;
      let z = 128 + p_random() * 2 * FRACUNIT;
      let th = spawn_mobj(x, y, z, MT_ROCKET);
      gs.mobjs[th].momz = p_random() * 512;
      SL(2, th);
      call(F_SETSTATE, 2, th, S_ICON_EXPLOSION_1, 0, 0); return;
    }
    if (pc == 2) {
      let th = L(2);
      gs.mobjs[th].tics -= p_random() & 7;
      if (gs.mobjs[th].tics < 1) { gs.mobjs[th].tics = 1; }
      SL(1, L(1) + FRACUNIT * 8);
      pc = 1;
    }
  }
}
fn a_brain_explode() {
  let m = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    let r1 = p_random(); let r2 = p_random();
    let x = gs.mobjs[m].x + (r1 - r2) * 2048;
    let y = gs.mobjs[m].y;
    let z = 128 + p_random() * 2 * FRACUNIT;
    let th = spawn_mobj(x, y, z, MT_ROCKET);
    gs.mobjs[th].momz = p_random() * 512;
    SL(2, th);
    call(F_SETSTATE, 1, th, S_ICON_EXPLOSION_1, 0, 0); return;
  }
  let th = L(2);
  gs.mobjs[th].tics -= p_random() & 7;
  if (gs.mobjs[th].tics < 1) { gs.mobjs[th].tics = 1; }
  ret(0);
}
fn a_brain_spit() {
  let m = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    gs.g.brain_easy ^= 1;
    if (gs.g.gameskill <= 1 && gs.g.brain_easy == 0) { ret(0); return; }
    let n = min(gs.g.numbraintargets, 32);
    if (n <= 0) { ret(0); return; }
    let targ = gs.g.braintargets[gs.g.braintargeton % n];
    gs.g.braintargeton = (gs.g.braintargeton + 1) % n;
    SL(1, targ);
    call(F_SPAWNMISSILE, 1, m, targ, MT_SPAWN_CUBE, 0); return;
  }
  let targ = L(1);
  let nm = gs.m.rv;
  gs.mobjs[nm].targ = targ;
  let my = gs.mobjs[nm].momy; let tics = st_tics(gs.mobjs[nm].state);
  if (my != 0 && tics != 0) { gs.mobjs[nm].reactiontime = ((gs.mobjs[targ].y - gs.mobjs[m].y) / my) / tics; }
  s_start(-1, SFX_BOSPIT);
  ret(0);
}
// locals 0 mo 1 newmobj
fn a_spawn_fly() {
  let m = L(0);
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    gs.mobjs[m].reactiontime -= 1;
    if (gs.mobjs[m].reactiontime != 0) { ret(0); return; }
    let targ = tgt(m);
    let tp = mobj_xyzh(targ);
    let fog = spawn_mobj(tp.x, tp.y, tp.z, MT_SPAWN_FIRE);
    s_start(fog, SFX_TELEPT);
    let r = p_random();
    var ty: i32;
    if (r < 50) { ty = MT_IMP; } else if (r < 90) { ty = MT_DEMON; } else if (r < 120) { ty = MT_SPECTRE; }
    else if (r < 130) { ty = MT_PAIN_ELEMENTAL; } else if (r < 160) { ty = MT_CACODEMON; } else if (r < 162) { ty = MT_ARCH_VILE; }
    else if (r < 172) { ty = MT_REVENANT; } else if (r < 192) { ty = MT_ARACHNOTRON; } else if (r < 222) { ty = MT_MANCUBUS; }
    else if (r < 246) { ty = MT_HELL_KNIGHT; } else { ty = MT_BARON; }
    let nm = spawn_mobj(tp.x, tp.y, tp.z, ty);
    SL(1, nm);
    call(F_LOOK, 3, nm, 1, 0, 0); return;
  }
  if (gs.m.pc[gs.m.sp] == 3) {
    let nm = L(1);
    if (gs.m.rv != 0) { call(F_SETSTATE, 1, nm, mi(gs.mobjs[nm].mtype, MI_SEESTATE), 0, 0); return; }
    gs.m.pc[gs.m.sp] = 1;
  }
  if (gs.m.pc[gs.m.sp] == 1) {
    let nm = L(1);
    call(F_TELEMOVE, 2, nm, gs.mobjs[nm].x, gs.mobjs[nm].y, 0); return;
  }
  remove_mobj(m);
  ret(0);
}

// dispatcher of all actions (weapon actions are in sim_pspr.wgsl)
// the actions every chasing monster uses, also in group 0 (few pipeline switches)
fn is_chase_action(a: i32) -> bool {
  return a == A_LOOK_FOR_A_TARGET || a == A_CHASE || a == A_CHASE_WITH_HOOF_STEP || a == A_CHASE_WITH_METAL_STEP || a == A_CHASE_WITH_ARACHNOTRON_STEP;
}
fn m_act_chase(a: i32) {
  let m = L(0);
  switch (a) {
    case A_LOOK_FOR_A_TARGET: { a_look(); }
    case A_CHASE: { a_chase(); }
    default: {
      if (a == A_CHASE_WITH_HOOF_STEP) { s_start(m, SFX_HOOF); }
      else if (a == A_CHASE_WITH_METAL_STEP) { s_start(m, SFX_METAL); }
      else { s_start(m, SFX_BSPWLK); }
      tail(F_A_BASE + A_CHASE);
    }
  }
}
// monster actions, part 1 (group 5)
fn m_act1(a: i32) {
  let m = L(0);
  switch (a) {
    case A_LOOK_FOR_A_TARGET: { a_look(); }
    case A_CHASE: { a_chase(); }
    case A_CHASE_WITH_HOOF_STEP, A_CHASE_WITH_METAL_STEP, A_CHASE_WITH_ARACHNOTRON_STEP: {
      if (a == A_CHASE_WITH_HOOF_STEP) { s_start(m, SFX_HOOF); }
      else if (a == A_CHASE_WITH_METAL_STEP) { s_start(m, SFX_METAL); }
      else { s_start(m, SFX_BSPWLK); }
      tail(F_A_BASE + A_CHASE);
    }
    case A_FACE_TARGET: { face_target(m); ret(0); }
    case A_ZOMBIEMAN_SHOT: { a_bullets(0); }
    case A_SHOTGUN_GUY_SHOT: { a_bullets(1); }
    case A_CHAINGUNNER_SHOT: { a_bullets(2); }
    case A_CHAINGUNNER_KEEPS_FIRING: { a_refire(40); }
    case A_MASTERMIND_KEEPS_FIRING: { a_refire(10); }
    case A_IMP_ATTACK: { a_melee_or_missile(true, SFX_CLAW, 3, 8, MT_IMP_SHOT); }
    case A_DEMON_BITE: { a_melee_or_missile(true, 0, 4, 10, -1); }
    case A_CACODEMON_ATTACK: { a_melee_or_missile(true, 0, 10, 6, MT_CACODEMON_SHOT); }
    case A_BARON_ATTACK: { a_melee_or_missile(false, SFX_CLAW, 10, 8, MT_BARON_SHOT); }
    case A_CYBERDEMON_ROCKET: { a_melee_or_missile(true, 0, 0, 0, MT_ROCKET); }
    case A_ARACHNOTRON_SHOT: { a_melee_or_missile(true, 0, 0, 0, MT_ARACHNOTRON_SHOT); }
    case A_REVENANT_SWING: { if (tgt(m) >= 0) { face_target(m); s_start(m, SFX_SKESWG); } ret(0); }
    case A_REVENANT_PUNCH: { a_skel_fist(); }
    case A_REVENANT_LAUNCH: { a_skel_missile(); }
    case A_HOMING: { a_tracer(); }
    case A_MANCUBUS_READY: { face_target(m); s_start(m, SFX_MANATK); ret(0); }
    case A_MANCUBUS_VOLLEY_1: { a_fat(1); }
    case A_MANCUBUS_VOLLEY_2: { a_fat(2); }
    case A_MANCUBUS_VOLLEY_3: { a_fat(3); }
    case A_ARCH_VILE_CHASE: { a_vile_chase(); }
    case A_ARCH_VILE_START: { s_start(m, SFX_VILATK); ret(0); }
    case A_ARCH_VILE_MARK: { a_vile_target(); }
    case A_ARCH_VILE_BLAST: { a_vile_attack(); }
    case A_FIRE_FOLLOWS: { tail(F_FIREFOLLOW); }
    case A_FIRE_FOLLOWS_WITH_CRACKLE: { s_start(m, SFX_FLAME); tail(F_FIREFOLLOW); }
    case A_FIRE_STARTS: { s_start(m, SFX_FLAMST); tail(F_FIREFOLLOW); }
    case A_LOST_SOUL_CHARGE: { skull_attack(m); ret(0); }
    default: { fatal(232, a, 0); ret(0); }
  }
}
// monster and other actions, part 2 (group 6)
fn m_act2(a: i32) {
  let m = L(0);
  switch (a) {
    case A_PAIN_ELEMENTAL_ATTACK: { a_pain_attack(); }
    case A_PAIN_ELEMENTAL_DEATH: { a_pain_die(); }
    case A_PAIN_SOUND: { let s = mi(gs.mobjs[m].mtype, MI_PAINSOUND); if (s != 0) { s_start(m, s); } ret(0); }
    case A_BECOME_PASSABLE: { gs.mobjs[m].flags &= ~MF_SOLID; ret(0); }
    case A_DEATH_CRY: { a_scream(); }
    case A_GIB_SOUND: { s_start(m, SFX_SLOP); ret(0); }
    case A_PLAYER_DEATH_CRY: {
      var s = SFX_PLDETH;
      if (commercial() && gs.mobjs[m].health < -50) { s = SFX_PDIEHI; }
      s_start(m, s); ret(0);
    }
    case A_EXPLODE: { if (gs.m.pc[gs.m.sp] == 0) { call(F_RADIUS, 1, m, gs.mobjs[m].targ, 128, 0); } else { ret(0); } }
    case A_LAST_BOSS: { a_boss_death(); }
    case A_LAST_KEEN: { a_keen_die(); }
    case A_ICON_WAKES: { a_brain_awake(); }
    case A_ICON_PAIN: { s_start(-1, SFX_BOSPN); ret(0); }
    case A_ICON_DEATH_EXPLOSIONS: { a_brain_scream(); }
    case A_ICON_ENDS_LEVEL: { g_exit_level(); ret(0); }
    case A_ICON_EXPLOSION_AGAIN: { a_brain_explode(); }
    case A_SPIT_CUBE: { a_brain_spit(); }
    case A_CUBE_FLIES: { a_spawn_fly(); }
    case A_CUBE_FLIES_WITH_SOUND: { if (gs.m.pc[gs.m.sp] == 0) { s_start(m, SFX_BOSCUB); } a_spawn_fly(); }
    case A_BFG_RAYS: { a_bfg_spray(); }
    default: { fatal(232, a, 1); ret(0); }
  }
}
fn is_act2(a: i32) -> bool {
  switch (a) {
    case A_PAIN_ELEMENTAL_ATTACK, A_PAIN_ELEMENTAL_DEATH, A_PAIN_SOUND, A_BECOME_PASSABLE, A_DEATH_CRY, A_GIB_SOUND, A_PLAYER_DEATH_CRY, A_EXPLODE, A_LAST_BOSS, A_LAST_KEEN, A_ICON_WAKES, A_ICON_PAIN, A_ICON_DEATH_EXPLOSIONS, A_ICON_ENDS_LEVEL, A_ICON_EXPLOSION_AGAIN, A_SPIT_CUBE, A_CUBE_FLIES, A_CUBE_FLIES_WITH_SOUND, A_BFG_RAYS: { return true; }
    default: { return false; }
  }
}
