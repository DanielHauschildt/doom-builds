// sim_mobj.wgsl — states, an object's turn, movement, missiles, puffs, blood, removal, coming back (spec 04). GPLv2.

const MAXMOVE: i32 = 1966080;   // 30 units
const STOPSPEED: i32 = 0x1000;
const FRICTION: i32 = 0xe800;
const GRAVITY: i32 = 65536;
const FLOATSPEED: i32 = 262144;
const VIEWHEIGHT: i32 = 2686976; // 41 units

// P_RemoveMobj (spec 04 §3.2)
fn remove_mobj(m: i32) {
  let fl = gs.mobjs[m].flags;
  if ((fl & MF_PICKUP) != 0 && (fl & MF_DROPPED) == 0 && gs.mobjs[m].mtype != MT_INVULNERABILITY && gs.mobjs[m].mtype != MT_PARTIAL_INVISIBILITY) {
    let h = gs.g.iquehead;
    gs.g.iq_spot[h] = MapThing(gs.mobjs[m].sp_x, gs.mobjs[m].sp_y, gs.mobjs[m].sp_angle, gs.mobjs[m].sp_type, gs.mobjs[m].sp_options);
    gs.g.iq_time[h] = gs.g.leveltime;
    gs.g.iquehead = (h + 1) & 127;
    if (gs.g.iquehead == gs.g.iquetail) { gs.g.iquetail = (gs.g.iquetail + 1) & 127; }
  }
  unset_thing_position(m);
  s_stop(m);
  thinker_remove(1 + m);
  gs.mobjs[m].inlevel = 0;
}

// a state change whose states have no actions (puffs, blood): no machine needed
fn set_state_simple(m: i32, st0: i32) {
  var st = st0;
  for (var i = 0; i < 64; i++) {
    if (st == 0) { remove_mobj(m); return; }
    gs.mobjs[m].state = st; gs.mobjs[m].tics = st_tics(st);
    gs.mobjs[m].sprite = st_sprite(st); gs.mobjs[m].frame = st_frame(st);
    if (gs.mobjs[m].tics != 0) { return; }
    st = st_next(st);
  }
}

// P_SetMobjState (spec 04 §2). locals 0 m 1 state 2 next 3 count
fn m_setstate() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 100000; g++) {
    switch (pc) {
      case 0: {
        let m = L(0); let st = L(1);
        if (st == 0) { remove_mobj(m); ret(0); return; }
        gs.mobjs[m].state = st; gs.mobjs[m].tics = st_tics(st);
        gs.mobjs[m].sprite = st_sprite(st); gs.mobjs[m].frame = st_frame(st);
        SL(2, st_next(st));
        let a = st_action(st);
        if (a != 0) { call(F_ACTION, 1, m, a, 0, 0); return; }
        pc = 1;
      }
      case 1: {
        if (gs.mobjs[L(0)].tics != 0) { ret(1); return; }
        let c = L(3) + 1; SL(3, c);
        if (c > 10000) { fatal(210, L(1), 0); ret(0); return; }
        SL(1, L(2));
        pc = 0;
      }
      default: { ret(0); return; }
    }
  }
}
fn is_weapon_action(a: i32) -> bool {
  switch (a) {
    case A_WEAPON_READY, A_RAISE_WEAPON, A_LOWER_WEAPON, A_REFIRE, A_CHECK_RELOAD, A_GUN_FLASH, A_LIGHT_OFF, A_LIGHT_1, A_LIGHT_2,
         A_PUNCH, A_SAW, A_FIRE_PISTOL, A_FIRE_SHOTGUN, A_FIRE_SUPER_SHOTGUN, A_FIRE_CHAINGUN, A_OPEN_SUPER_SHOTGUN,
         A_LOAD_SUPER_SHOTGUN, A_CLOSE_SUPER_SHOTGUN, A_FIRE_ROCKET, A_FIRE_PLASMA, A_BFG_CHARGE_SOUND, A_FIRE_BFG: { return true; }
    default: { return false; }
  }
}
// locals 0 m 1 action
fn m_action() {
  let a = L(1);
  if (is_weapon_action(a)) { ret(0); return; }
  SL(1, 0);
  tail(F_A_BASE + a);
}
// locals 0 player 1 psp 2 action
fn m_paction() {
  let a = L(2);
  if (!is_weapon_action(a)) { ret(0); return; }
  SL(2, 0);
  tail(F_A_BASE + a);
}

// P_MobjThinker (spec 04 §4). locals 0 m
fn m_mobjthink() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 100; g++) {
    switch (pc) {
      case 0: {
        let m = L(0);
        if (gs.mobjs[m].momx != 0 || gs.mobjs[m].momy != 0 || (gs.mobjs[m].flags & MF_CHARGING) != 0) { call(F_XYMOVE, 1, m, 0, 0, 0); return; }
        pc = 1;
      }
      case 1: {
        let m = L(0);
        if (is_removed(m)) { ret(0); return; }
        if (gs.mobjs[m].z != gs.mobjs[m].floorz || gs.mobjs[m].momz != 0) { call(F_ZMOVE, 2, m, 0, 0, 0); return; }
        pc = 2;
      }
      case 2: {
        let m = L(0);
        if (is_removed(m)) { ret(0); return; }
        if (gs.mobjs[m].tics != -1) {
          gs.mobjs[m].tics -= 1;
          if (gs.mobjs[m].tics == 0) { call(F_SETSTATE, 3, m, st_next(gs.mobjs[m].state), 0, 0); return; }
          ret(0); return;
        }
        if ((gs.mobjs[m].flags & MF_COUNTS_AS_KILL) == 0) { ret(0); return; }
        if (gs.g.respawnmonsters == 0) { ret(0); return; }
        gs.mobjs[m].movecount += 1;
        if (gs.mobjs[m].movecount < 12 * 35) { ret(0); return; }
        if ((gs.g.leveltime & 31) != 0) { ret(0); return; }
        if (p_random() > 4) { ret(0); return; }
        tail(F_RESPAWN); return;
      }
      default: { ret(0); return; }
    }
  }
}

// P_XYMovement (spec 04 §4.1). locals 0 m 1 xmove 2 ymove 3 player
fn m_xymove() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 100; g++) {
    switch (pc) {
      case 0: {
        let m = L(0);
        if (gs.mobjs[m].momx == 0 && gs.mobjs[m].momy == 0) {
          if ((gs.mobjs[m].flags & MF_CHARGING) != 0) {
            gs.mobjs[m].flags &= ~MF_CHARGING;
            gs.mobjs[m].momx = 0; gs.mobjs[m].momy = 0; gs.mobjs[m].momz = 0;
            call(F_SETSTATE, 9, m, mi(gs.mobjs[m].mtype, MI_SPAWNSTATE), 0, 0); return;
          }
          ret(0); return;
        }
        SL(3, gs.mobjs[m].player);
        gs.mobjs[m].momx = clamp(gs.mobjs[m].momx, -MAXMOVE, MAXMOVE);
        gs.mobjs[m].momy = clamp(gs.mobjs[m].momy, -MAXMOVE, MAXMOVE);
        SL(1, gs.mobjs[m].momx); SL(2, gs.mobjs[m].momy);
        pc = 1;
      }
      case 1: { // one step
        let m = L(0);
        var xmove = L(1); var ymove = L(2);
        var tx: i32; var ty: i32;
        if (xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2) {
          tx = gs.mobjs[m].x + xmove / 2; ty = gs.mobjs[m].y + ymove / 2;
          xmove = xmove >> 1u; ymove = ymove >> 1u;
        } else {
          tx = gs.mobjs[m].x + xmove; ty = gs.mobjs[m].y + ymove;
          xmove = 0; ymove = 0;
        }
        SL(1, xmove); SL(2, ymove);
        call(F_TRYMOVE, 2, m, tx, ty, 0); return;
      }
      case 2: {
        let m = L(0);
        if (gs.m.rv == 0) {
          if (gs.mobjs[m].player >= 0) { call(F_SLIDE, 3, m, 0, 0, 0); return; }
          if ((gs.mobjs[m].flags & MF_MISSILE) != 0) {
            let cl = gs.g.ceilingline;
            if (cl >= 0) {
              let b = gs.lines[cl].back;
              if (b >= 0 && gs.sectors[b].ceilpic == lvl.skyflat) { remove_mobj(m); ret(0); return; }
            }
            call(F_EXPLODE, 3, m, 0, 0, 0); return;
          }
          gs.mobjs[m].momx = 0; gs.mobjs[m].momy = 0;
        }
        pc = 3;
      }
      case 3: {
        if (L(1) != 0 || L(2) != 0) { pc = 1; continue; }
        let m = L(0);
        let p = L(3);
        if (p >= 0 && (gs.players[p].cheats & CF_NOMOMENTUM) != 0) { gs.mobjs[m].momx = 0; gs.mobjs[m].momy = 0; ret(0); return; }
        if ((gs.mobjs[m].flags & (MF_MISSILE | MF_CHARGING)) != 0) { ret(0); return; }
        if (gs.mobjs[m].z > gs.mobjs[m].floorz) { ret(0); return; }
        if ((gs.mobjs[m].flags & MF_CORPSE) != 0) {
          if (gs.mobjs[m].momx > FRACUNIT / 4 || gs.mobjs[m].momx < -FRACUNIT / 4 || gs.mobjs[m].momy > FRACUNIT / 4 || gs.mobjs[m].momy < -FRACUNIT / 4) {
            if (gs.mobjs[m].floorz != gs.sectors[gs.mobjs[m].sector].floorh) { ret(0); return; }
          }
        }
        if (gs.mobjs[m].momx > -STOPSPEED && gs.mobjs[m].momx < STOPSPEED && gs.mobjs[m].momy > -STOPSPEED && gs.mobjs[m].momy < STOPSPEED &&
            (p < 0 || (gs.players[p].cmd_forward == 0 && gs.players[p].cmd_side == 0))) {
          gs.mobjs[m].momx = 0; gs.mobjs[m].momy = 0;
          if (p >= 0) {
            let pm = gs.players[p].mo;
            let st = gs.mobjs[pm].state;
            if (st >= S_PLAYER_CHASE_1 && st <= S_PLAYER_CHASE_4) { call(F_SETSTATE, 9, pm, S_PLAYER, 0, 0); return; }
          }
        } else {
          gs.mobjs[m].momx = fixmul(gs.mobjs[m].momx, FRICTION);
          gs.mobjs[m].momy = fixmul(gs.mobjs[m].momy, FRICTION);
        }
        ret(0); return;
      }
      default: { ret(0); return; }
    }
  }
}

// P_ZMovement (spec 04 §4.2); charging-soul order by version (spec 16 §16.5.1). locals 0 m
fn m_zmove() {
  let m = L(0);
  let p = gs.mobjs[m].player;
  if (p >= 0 && gs.mobjs[m].z < gs.mobjs[m].floorz) {
    gs.players[p].viewheight -= gs.mobjs[m].floorz - gs.mobjs[m].z;
    gs.players[p].deltaviewheight = (VIEWHEIGHT - gs.players[p].viewheight) >> 3u;
  }
  gs.mobjs[m].z += gs.mobjs[m].momz;
  let tg = gs.mobjs[m].targ;
  if ((gs.mobjs[m].flags & MF_FLOATS) != 0 && tg >= 0) {
    if ((gs.mobjs[m].flags & (MF_CHARGING | MF_ADJUSTING_HEIGHT)) == 0) {
      let dist = aprox_dist(gs.mobjs[m].x - gs.mobjs[tg].x, gs.mobjs[m].y - gs.mobjs[tg].y);
      let delta = (gs.mobjs[tg].z + (gs.mobjs[m].height >> 1u)) - gs.mobjs[m].z;
      if (delta < 0 && dist < -(delta * 3)) { gs.mobjs[m].z -= FLOATSPEED; }
      else if (delta > 0 && dist < (delta * 3)) { gs.mobjs[m].z += FLOATSPEED; }
    }
  }
  if (gs.mobjs[m].z <= gs.mobjs[m].floorz) {
    // Ultimate Doom and later (retail edition, spec 16 §16.5.1): reverse before landing
    let ultimate = hdr(H_GAMEMODE) == 2;
    if (ultimate && (gs.mobjs[m].flags & MF_CHARGING) != 0) { gs.mobjs[m].momz = -gs.mobjs[m].momz; }
    if (gs.mobjs[m].momz < 0) {
      if (p >= 0 && gs.mobjs[m].momz < -GRAVITY * 8) {
        gs.players[p].deltaviewheight = gs.mobjs[m].momz >> 3u;
        s_start(m, SFX_OOF);
      }
      gs.mobjs[m].momz = 0;
    }
    gs.mobjs[m].z = gs.mobjs[m].floorz;
    if (!ultimate && (gs.mobjs[m].flags & MF_CHARGING) != 0) { gs.mobjs[m].momz = -gs.mobjs[m].momz; }
    if ((gs.mobjs[m].flags & MF_MISSILE) != 0 && (gs.mobjs[m].flags & MF_NO_CLIPPING) == 0) { tail(F_EXPLODE); return; }
  } else if ((gs.mobjs[m].flags & MF_NO_GRAVITY) == 0) {
    if (gs.mobjs[m].momz == 0) { gs.mobjs[m].momz = -GRAVITY * 2; } else { gs.mobjs[m].momz -= GRAVITY; }
  }
  if (gs.mobjs[m].z + gs.mobjs[m].height > gs.mobjs[m].ceilingz) {
    if (gs.mobjs[m].momz > 0) { gs.mobjs[m].momz = 0; }
    gs.mobjs[m].z = gs.mobjs[m].ceilingz - gs.mobjs[m].height;
    if ((gs.mobjs[m].flags & MF_CHARGING) != 0) { gs.mobjs[m].momz = -gs.mobjs[m].momz; }
    if ((gs.mobjs[m].flags & MF_MISSILE) != 0 && (gs.mobjs[m].flags & MF_NO_CLIPPING) == 0) { tail(F_EXPLODE); return; }
  }
  ret(0);
}

// P_ExplodeMissile (spec 04 §6.1). locals 0 m
fn m_explode() {
  let pc = gs.m.pc[gs.m.sp];
  let m = L(0);
  if (pc == 0) {
    gs.mobjs[m].momx = 0; gs.mobjs[m].momy = 0; gs.mobjs[m].momz = 0;
    call(F_SETSTATE, 1, m, mi(gs.mobjs[m].mtype, MI_DEATHSTATE), 0, 0); return;
  }
  gs.mobjs[m].tics -= p_random() & 3;
  if (gs.mobjs[m].tics < 1) { gs.mobjs[m].tics = 1; }
  gs.mobjs[m].flags &= ~MF_MISSILE;
  let ds = mi(gs.mobjs[m].mtype, MI_DEATHSOUND);
  if (ds != 0) { s_start(m, ds); }
  ret(0);
}

// P_CheckMissileSpawn (spec 04 §6.2). locals 0 m
fn m_checkmspawn() {
  let pc = gs.m.pc[gs.m.sp];
  let m = L(0);
  if (pc == 0) {
    gs.mobjs[m].tics -= p_random() & 3;
    if (gs.mobjs[m].tics < 1) { gs.mobjs[m].tics = 1; }
    gs.mobjs[m].x += gs.mobjs[m].momx >> 1u;
    gs.mobjs[m].y += gs.mobjs[m].momy >> 1u;
    gs.mobjs[m].z += gs.mobjs[m].momz >> 1u;
    call(F_TRYMOVE, 1, m, gs.mobjs[m].x, gs.mobjs[m].y, 0); return;
  }
  if (pc == 1) {
    if (gs.m.rv == 0) { call(F_EXPLODE, 2, m, 0, 0, 0); return; }
  }
  ret(0);
}

// P_SpawnMissile (spec 04 §6.2). locals 0 source 1 dest 2 type 3 th. returns the missile
fn m_spawnmissile() {
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    let s = L(0); let d = L(1); let t = L(2);
    let th = spawn_mobj(gs.mobjs[s].x, gs.mobjs[s].y, gs.mobjs[s].z + 4 * 8 * FRACUNIT, t);
    SL(3, th);
    let ss = mi(t, MI_SEESOUND);
    if (ss != 0) { s_start(th, ss); }
    gs.mobjs[th].targ = s;
    let dp = mobj_xyzh(d);
    var an = point_to_angle2(gs.mobjs[s].x, gs.mobjs[s].y, dp.x, dp.y);
    if (d >= 0 && (gs.mobjs[d].flags & MF_SHADOWED) != 0) { let r1 = p_random(); let r2 = p_random(); an += u32((r1 - r2) << 20u); }
    gs.mobjs[th].angle = an;
    let a = ang_fine(an);
    let speed = mi(t, MI_SPEED);
    gs.mobjs[th].momx = fixmul(speed, finecosine(a));
    gs.mobjs[th].momy = fixmul(speed, finesine(a));
    var dist = aprox_dist(dp.x - gs.mobjs[s].x, dp.y - gs.mobjs[s].y);
    if (speed != 0) { dist = dist / speed; }
    if (dist < 1) { dist = 1; }
    gs.mobjs[th].momz = (dp.z - gs.mobjs[s].z) / dist;
    call(F_CHECKMSPAWN, 1, th, 0, 0, 0); return;
  }
  ret(L(3));
}

// P_SpawnPlayerMissile (spec 04 §6.2). locals 0 source 1 type
fn m_playermissile() {
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    let s = L(0); let t = L(1);
    call(F_AIM3, 3, s, 0, 0, 0); return;
  }
  if (pc == 3) {
    let s = L(0); let t = L(1);
    var an = u32(gs.g.aim_angle); var slope = gs.m.rv;
    if (gs.g.linetarget < 0) { an = gs.mobjs[s].angle; slope = 0; }
    let th = spawn_mobj(gs.mobjs[s].x, gs.mobjs[s].y, gs.mobjs[s].z + 4 * 8 * FRACUNIT, t);
    let ss = mi(t, MI_SEESOUND);
    if (ss != 0) { s_start(th, ss); }
    gs.mobjs[th].targ = s;
    gs.mobjs[th].angle = an;
    let speed = mi(t, MI_SPEED);
    gs.mobjs[th].momx = fixmul(speed, finecosine(ang_fine(an)));
    gs.mobjs[th].momy = fixmul(speed, finesine(ang_fine(an)));
    gs.mobjs[th].momz = fixmul(speed, slope);
    call(F_CHECKMSPAWN, 1, th, 0, 0, 0); return;
  }
  ret(0);
}

// P_SpawnPuff / P_SpawnBlood (spec 04 §6.3, §6.4)
fn spawn_puff(x: i32, y: i32, z0: i32) {
  let r1 = p_random(); let r2 = p_random();
  let z = z0 + ((r1 - r2) << 10u);
  let th = spawn_mobj(x, y, z, MT_BULLET_PUFF);
  gs.mobjs[th].momz = FRACUNIT;
  gs.mobjs[th].tics -= p_random() & 3;
  if (gs.mobjs[th].tics < 1) { gs.mobjs[th].tics = 1; }
  if (gs.g.attackrange == MELEERANGE) { set_state_simple(th, S_BULLET_PUFF_3); }
}
fn spawn_blood(x: i32, y: i32, z0: i32, damage: i32) {
  let r1 = p_random(); let r2 = p_random();
  let z = z0 + ((r1 - r2) << 10u);
  let th = spawn_mobj(x, y, z, MT_BLOOD);
  gs.mobjs[th].momz = FRACUNIT * 2;
  gs.mobjs[th].tics -= p_random() & 3;
  if (gs.mobjs[th].tics < 1) { gs.mobjs[th].tics = 1; }
  if (damage <= 12 && damage >= 9) { set_state_simple(th, S_BLOOD_2); }
  else if (damage < 9) { set_state_simple(th, S_BLOOD_3); }
}

fn type_of_doomednum(n: i32) -> i32 {
  for (var i = 0; i < NUMMOBJTYPES; i++) { if (mi(i, MI_DOOMEDNUM) == n) { return i; } }
  return NUMMOBJTYPES;
}

// P_NightmareRespawn (spec 04 §8.1). locals 0 m
fn m_respawn() {
  let pc = gs.m.pc[gs.m.sp];
  let m = L(0);
  if (pc == 0) {
    call(F_CHECKPOS, 1, m, gs.mobjs[m].sp_x << 16u, gs.mobjs[m].sp_y << 16u, 0); return;
  }
  if (gs.m.rv == 0) { ret(0); return; }
  let x = gs.mobjs[m].sp_x << 16u; let y = gs.mobjs[m].sp_y << 16u;
  var s = sector_at(gs.mobjs[m].x, gs.mobjs[m].y);
  var mo = spawn_mobj(gs.mobjs[m].x, gs.mobjs[m].y, gs.sectors[s].floorh, MT_TELEPORT_FOG);
  s_start(mo, SFX_TELEPT);
  s = sector_at(x, y);
  mo = spawn_mobj(x, y, gs.sectors[s].floorh, MT_TELEPORT_FOG);
  s_start(mo, SFX_TELEPT);
  let t = gs.mobjs[m].mtype;
  var z = ONFLOORZ;
  if ((mi(t, MI_FLAGS) & MF_HANGS_FROM_CEILING) != 0) { z = ONCEILINGZ; }
  mo = spawn_mobj(x, y, z, t);
  gs.mobjs[mo].sp_x = gs.mobjs[m].sp_x; gs.mobjs[mo].sp_y = gs.mobjs[m].sp_y; gs.mobjs[mo].sp_angle = gs.mobjs[m].sp_angle;
  gs.mobjs[mo].sp_type = gs.mobjs[m].sp_type; gs.mobjs[mo].sp_options = gs.mobjs[m].sp_options;
  gs.mobjs[mo].angle = ANG45 * u32(gs.mobjs[m].sp_angle / 45);
  if ((gs.mobjs[m].sp_options & 8) != 0) { gs.mobjs[mo].flags |= MF_AMBUSH; }
  gs.mobjs[mo].reactiontime = 18;
  remove_mobj(m);
  ret(0);
}

// P_RespawnSpecials (spec 04 §8.2)
fn respawn_specials() {
  if (gs.g.deathmatch != 2) { return; }
  if (gs.g.iquehead == gs.g.iquetail) { return; }
  let t = gs.g.iquetail;
  if (gs.g.leveltime - gs.g.iq_time[t] < 30 * 35) { return; }
  let mt = gs.g.iq_spot[t];
  let x = mt.x << 16u; let y = mt.y << 16u;
  let s = sector_at(x, y);
  var mo = spawn_mobj(x, y, gs.sectors[s].floorh, MT_ITEM_FOG);
  s_start(mo, SFX_ITMBK);
  let ty = type_of_doomednum(mt.ttype);
  if (ty >= NUMMOBJTYPES) { fatal(211, mt.ttype, 0); return; }
  var z = ONFLOORZ;
  if ((mi(ty, MI_FLAGS) & MF_HANGS_FROM_CEILING) != 0) { z = ONCEILINGZ; }
  mo = spawn_mobj(x, y, z, ty);
  gs.mobjs[mo].sp_x = mt.x; gs.mobjs[mo].sp_y = mt.y; gs.mobjs[mo].sp_angle = mt.angle; gs.mobjs[mo].sp_type = mt.ttype; gs.mobjs[mo].sp_options = mt.options;
  gs.mobjs[mo].angle = ANG45 * u32(mt.angle / 45);
  gs.g.iquetail = (t + 1) & 127;
}
