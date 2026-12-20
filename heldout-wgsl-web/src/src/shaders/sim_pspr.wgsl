// sim_pspr.wgsl — the player's tic, weapon pictures and weapon actions (spec 04 §9, 07 §1-3). GPLv2.

const WEAPONTOP: i32 = 2097152;     // 32 units
const WEAPONBOTTOM: i32 = 8388608;  // 128 units
const BFGCELLS: i32 = 40;

fn psp_state(p: i32, i: i32) -> i32 { return gs.players[p].psp[i].state; }

// P_SetPsprite (spec 07 §1.1). locals 0 player 1 position 2 state
fn m_setpsp() {
  var pc = gs.m.pc[gs.m.sp];
  let p = L(0); let pos = L(1);
  for (var g = 0; g < 100000; g++) {
    if (pc == 0) {
      let st = L(2);
      if (st == 0) { gs.players[p].psp[pos].state = -1; ret(0); return; }
      gs.players[p].psp[pos].state = st;
      gs.players[p].psp[pos].tics = st_tics(st);
      if (st_xoff(st) != 0) {
        gs.players[p].psp[pos].sx = st_xoff(st) << 16u;
        gs.players[p].psp[pos].sy = st_yoff(st) << 16u;
      }
      let a = st_action(st);
      if (a != 0) { call(F_PACTION, 1, p, pos, a, 0); return; }
      pc = 1;
    }
    if (pc == 1) {
      let cur = gs.players[p].psp[pos].state;
      if (cur < 0) { ret(0); return; }
      if (gs.players[p].psp[pos].tics != 0) { ret(0); return; }
      let c = L(3) + 1; SL(3, c);
      if (c > 10000) { fatal(240, cur, 0); ret(0); return; }
      SL(2, st_next(cur));
      pc = 0;
    }
  }
}

// P_MovePsprites (spec 07 §1.2). locals 0 player 1 index
fn m_movepsp() {
  var pc = gs.m.pc[gs.m.sp];
  let p = L(0);
  for (var g = 0; g < 8; g++) {
    if (pc == 0 || pc == 1) {
      let i = pc;
      gs.m.pc[gs.m.sp] = i + 1;
      let st = gs.players[p].psp[i].state;
      if (st >= 0 && gs.players[p].psp[i].tics != -1) {
        gs.players[p].psp[i].tics -= 1;
        if (gs.players[p].psp[i].tics == 0) { call(F_SETPSP, i + 1, p, i, st_next(st), 0); return; }
      }
      pc = i + 1;
      continue;
    }
    gs.players[p].psp[1].sx = gs.players[p].psp[0].sx;
    gs.players[p].psp[1].sy = gs.players[p].psp[0].sy;
    ret(0); return;
  }
}

fn choose_weapon(p: i32) {
  let pl = &gs.players[p];
  let shareware = hdr(H_GAMEMODE) == 0;
  if ((*pl).weaponowned[WP_PLASMA] != 0 && (*pl).ammo[2] != 0 && !shareware) { (*pl).pendingweapon = WP_PLASMA; }
  else if ((*pl).weaponowned[WP_SUPERSHOTGUN] != 0 && (*pl).ammo[1] > 2 && commercial()) { (*pl).pendingweapon = WP_SUPERSHOTGUN; }
  else if ((*pl).weaponowned[WP_CHAINGUN] != 0 && (*pl).ammo[0] != 0) { (*pl).pendingweapon = WP_CHAINGUN; }
  else if ((*pl).weaponowned[WP_SHOTGUN] != 0 && (*pl).ammo[1] != 0) { (*pl).pendingweapon = WP_SHOTGUN; }
  else if ((*pl).ammo[0] != 0) { (*pl).pendingweapon = WP_PISTOL; }
  else if ((*pl).weaponowned[WP_CHAINSAW] != 0) { (*pl).pendingweapon = WP_CHAINSAW; }
  else if ((*pl).weaponowned[WP_MISSILE] != 0 && (*pl).ammo[3] != 0) { (*pl).pendingweapon = WP_MISSILE; }
  else if ((*pl).weaponowned[WP_BFG] != 0 && (*pl).ammo[2] > 40 && !shareware) { (*pl).pendingweapon = WP_BFG; }
  else { (*pl).pendingweapon = WP_FIST; }
}
// P_CheckAmmo (spec 07 §2.5). locals 0 player
fn m_checkammo() {
  let p = L(0);
  if (gs.m.pc[gs.m.sp] != 0) { ret(0); return; }
  let rw = gs.players[p].readyweapon;
  let ammo = wi_ammo(rw);
  var count = 1;
  if (rw == WP_BFG) { count = BFGCELLS; } else if (rw == WP_SUPERSHOTGUN) { count = 2; }
  if (ammo == AM_NOAMMO || gs.players[p].ammo[ammo] >= count) { ret(1); return; }
  choose_weapon(p);
  call(F_SETPSP, 1, p, 0, wi_down(gs.players[p].readyweapon), 0);
}
// P_FireWeapon (spec 07 §2.4). locals 0 player
fn m_fireweapon() {
  let p = L(0);
  let pc = gs.m.pc[gs.m.sp];
  let mo = gs.players[p].mo;
  if (pc == 0) { call(F_CHECKAMMO, 1, p, 0, 0, 0); return; }
  if (pc == 1) {
    if (gs.m.rv == 0) { ret(0); return; }
    call(F_SETSTATE, 2, mo, S_PLAYER_ATTACK_1, 0, 0); return;
  }
  if (pc == 2) { call(F_SETPSP, 3, p, 0, wi_atk(gs.players[p].readyweapon), 0); return; }
  noise_alert(mo, mo);
  ret(0);
}
// P_BringUpWeapon (spec 07 §2.1). locals 0 player
fn m_bringup() {
  let p = L(0);
  if (gs.m.pc[gs.m.sp] != 0) { ret(0); return; }
  if (gs.players[p].pendingweapon == WP_NOCHANGE) { gs.players[p].pendingweapon = gs.players[p].readyweapon; }
  if (gs.players[p].pendingweapon == WP_CHAINSAW) { s_start(gs.players[p].mo, SFX_SAWUP); }
  let ns = wi_up(gs.players[p].pendingweapon);
  gs.players[p].pendingweapon = WP_NOCHANGE;
  gs.players[p].psp[0].sy = WEAPONBOTTOM;
  call(F_SETPSP, 1, p, 0, ns, 0);
}
// aim straight, then 1/64 circle left, then right; slope returned, angle in gs.g.aim_angle. locals 0 mo 1 k 2 angle
fn m_aim3() {
  let mo = L(0);
  if (gs.m.pc[gs.m.sp] == 0) { SL(1, 0); SL(2, i32(gs.mobjs[mo].angle)); }
  else {
    if (gs.g.linetarget >= 0 || L(1) == 2) { gs.g.aim_angle = L(2); ret(gs.m.rv); return; }
    SL(1, L(1) + 1);
    if (L(1) == 1) { SL(2, L(2) + 0x04000000); } else { SL(2, L(2) - 0x08000000); }
  }
  call(F_AIM, 1, mo, L(2), 16 * 64 * FRACUNIT, 0);
}
// P_GunShot. locals 0 mo 1 accurate
fn m_gunshot() {
  let mo = L(0);
  if (gs.m.pc[gs.m.sp] != 0) { ret(0); return; }
  let damage = 5 * (p_random() % 3 + 1);
  var angle = gs.mobjs[mo].angle;
  if (L(1) == 0) { let r1 = p_random(); let r2 = p_random(); angle += u32((r1 - r2) << 18u); }
  call(F_LINEATTACK, 1, mo, i32(angle), MISSILERANGE, gs.g.bulletslope); SL(4, damage);
}

// weapon actions. locals 0 player 1 psp(position) ; 2.. free
fn weapon_action(a: i32) {
  var pc = gs.m.pc[gs.m.sp];
  let p = L(0); let pos = L(1);
  let mo = gs.players[p].mo;
  let rw = gs.players[p].readyweapon;
  switch (a) {
    case A_WEAPON_READY: {
      if (pc == 0) {
        let ms = gs.mobjs[mo].state;
        if (ms == S_PLAYER_ATTACK_1 || ms == S_PLAYER_ATTACK_2) { call(F_SETSTATE, 1, mo, S_PLAYER, 0, 0); return; }
        pc = 1;
      }
      if (pc == 1) {
        if (rw == WP_CHAINSAW && gs.players[p].psp[pos].state == S_CHAINSAW_READY) { s_start(mo, SFX_SAWIDL); }
        if (gs.players[p].pendingweapon != WP_NOCHANGE || gs.players[p].health == 0) {
          call(F_SETPSP, 2, p, 0, wi_down(rw), 0); return;
        }
        if ((gs.players[p].cmd_buttons & BT_ATTACK) != 0) {
          if (gs.players[p].attackdown == 0 || (rw != WP_MISSILE && rw != WP_BFG)) {
            gs.players[p].attackdown = 1;
            call(F_FIREWEAPON, 2, p, 0, 0, 0); return;
          }
        } else { gs.players[p].attackdown = 0; }
        let angle = (128 * gs.g.leveltime) & 8191;
        gs.players[p].psp[pos].sx = FRACUNIT + fixmul(gs.players[p].bob, finecosine(angle));
        let a2 = angle & 4095;
        gs.players[p].psp[pos].sy = WEAPONTOP + fixmul(gs.players[p].bob, finesine(a2));
      }
      ret(0);
    }
    case A_LOWER_WEAPON: {
      if (pc == 0) {
        gs.players[p].psp[pos].sy += 6 * FRACUNIT;
        if (gs.players[p].psp[pos].sy < WEAPONBOTTOM) { ret(0); return; }
        if (gs.players[p].playerstate == PST_DEAD) { gs.players[p].psp[pos].sy = WEAPONBOTTOM; ret(0); return; }
        if (gs.players[p].health == 0) { call(F_SETPSP, 1, p, 0, 0, 0); return; }
        gs.players[p].readyweapon = gs.players[p].pendingweapon;
        call(F_BRINGUP, 1, p, 0, 0, 0); return;
      }
      ret(0);
    }
    case A_RAISE_WEAPON: {
      if (pc == 0) {
        gs.players[p].psp[pos].sy -= 6 * FRACUNIT;
        if (gs.players[p].psp[pos].sy > WEAPONTOP) { ret(0); return; }
        gs.players[p].psp[pos].sy = WEAPONTOP;
        call(F_SETPSP, 1, p, 0, wi_ready(rw), 0); return;
      }
      ret(0);
    }
    case A_GUN_FLASH: {
      if (pc == 0) { call(F_SETSTATE, 1, mo, S_PLAYER_ATTACK_2, 0, 0); return; }
      if (pc == 1) { call(F_SETPSP, 2, p, 1, wi_flash(rw), 0); return; }
      ret(0);
    }
    case A_REFIRE, A_CLOSE_SUPER_SHOTGUN: {
      if (pc == 0) {
        if (a == A_CLOSE_SUPER_SHOTGUN) { s_start(mo, SFX_DBCLS); }
        if ((gs.players[p].cmd_buttons & BT_ATTACK) != 0 && gs.players[p].pendingweapon == WP_NOCHANGE && gs.players[p].health != 0) {
          gs.players[p].refire += 1;
          call(F_FIREWEAPON, 1, p, 0, 0, 0); return;
        }
        gs.players[p].refire = 0;
        call(F_CHECKAMMO, 1, p, 0, 0, 0); return;
      }
      ret(0);
    }
    case A_CHECK_RELOAD: { if (pc == 0) { call(F_CHECKAMMO, 1, p, 0, 0, 0); return; } ret(0); }
    case A_LIGHT_OFF: { gs.players[p].extralight = 0; ret(0); }
    case A_LIGHT_1: { gs.players[p].extralight = 1; ret(0); }
    case A_LIGHT_2: { gs.players[p].extralight = 2; ret(0); }
    case A_OPEN_SUPER_SHOTGUN: { s_start(mo, SFX_DBOPN); ret(0); }
    case A_LOAD_SUPER_SHOTGUN: { s_start(mo, SFX_DBLOAD); ret(0); }
    case A_BFG_CHARGE_SOUND: { s_start(mo, SFX_BFG); ret(0); }
    case A_PUNCH, A_SAW: {
      if (pc == 0) {
        var damage: i32;
        var range = MELEERANGE;
        if (a == A_PUNCH) {
          damage = (p_random() % 10 + 1) << 1u;
          if (gs.players[p].powers[PW_STRENGTH] != 0) { damage *= 10; }
        } else { damage = 2 * (p_random() % 10 + 1); range = MELEERANGE + 1; }
        let r1 = p_random(); let r2 = p_random();
        let angle = gs.mobjs[mo].angle + u32((r1 - r2) << 18u);
        SL(2, damage); SL(3, i32(angle)); SL(4, range);
        call(F_AIM, 5, mo, i32(angle), range, 0); return;
      }
      if (pc == 5) { let dmg = L(2); call(F_LINEATTACK, 1, mo, L(3), L(4), gs.m.rv); SL(4, dmg); return; }
      let lt = gs.g.linetarget;
      if (a == A_PUNCH) {
        if (lt >= 0) {
          s_start(mo, SFX_PUNCH);
          gs.mobjs[mo].angle = point_to_angle2(gs.mobjs[mo].x, gs.mobjs[mo].y, gs.mobjs[lt].x, gs.mobjs[lt].y);
        }
        ret(0); return;
      }
      if (lt < 0) { s_start(mo, SFX_SAWFUL); ret(0); return; }
      s_start(mo, SFX_SAWHIT);
      let angle = point_to_angle2(gs.mobjs[mo].x, gs.mobjs[mo].y, gs.mobjs[lt].x, gs.mobjs[lt].y);
      let d = angle - gs.mobjs[mo].angle;
      if (d > ANG180) {
        if (d < 0xFCCCCCCDu) { gs.mobjs[mo].angle = angle + 0x030C30C3u; } else { gs.mobjs[mo].angle -= 0x03333333u; }
      } else {
        if (d > 0x03333333u) { gs.mobjs[mo].angle = angle - 0x030C30C3u; } else { gs.mobjs[mo].angle += 0x03333333u; }
      }
      gs.mobjs[mo].flags |= MF_JUST_ATTACKED;
      ret(0);
    }
    case A_FIRE_PISTOL, A_FIRE_SHOTGUN, A_FIRE_SUPER_SHOTGUN, A_FIRE_CHAINGUN: {
      // locals 2 bullets left
      if (pc == 0) {
        if (a == A_FIRE_PISTOL || a == A_FIRE_CHAINGUN) { s_start(mo, SFX_PISTOL); }
        else if (a == A_FIRE_SHOTGUN) { s_start(mo, SFX_SHOTGN); }
        else { s_start(mo, SFX_DSHTGN); }
        if (a == A_FIRE_CHAINGUN && gs.players[p].ammo[wi_ammo(rw)] == 0) { ret(0); return; }
        call(F_SETSTATE, 1, mo, S_PLAYER_ATTACK_2, 0, 0); return;
      }
      if (pc == 1) {
        let am = wi_ammo(rw);
        if (a == A_FIRE_SUPER_SHOTGUN) { gs.players[p].ammo[am] -= 2; } else { gs.players[p].ammo[am] -= 1; }
        var fs = wi_flash(rw);
        if (a == A_FIRE_CHAINGUN) { fs = fs + gs.players[p].psp[pos].state - S_CHAINGUN_FIRE_1; }
        call(F_SETPSP, 2, p, 1, fs, 0); return;
      }
      if (pc == 2) { call(F_AIM3, 6, mo, 0, 0, 0); return; }
      if (pc == 6) {
        gs.g.bulletslope = gs.m.rv;
        var n = 1;
        if (a == A_FIRE_SHOTGUN) { n = 7; } else if (a == A_FIRE_SUPER_SHOTGUN) { n = 20; }
        SL(2, n);
        gs.m.pc[gs.m.sp] = 3; pc = 3;
      }
      let n = L(2);
      if (n <= 0) { ret(0); return; }
      SL(2, n - 1);
      if (a == A_FIRE_SUPER_SHOTGUN) {
        let damage = 5 * (p_random() % 3 + 1);
        let r1 = p_random(); let r2 = p_random();
        let angle = gs.mobjs[mo].angle + u32((r1 - r2) << 19u);
        let r3 = p_random(); let r4 = p_random();
        call(F_LINEATTACK, 3, mo, i32(angle), MISSILERANGE, gs.g.bulletslope + ((r3 - r4) << 5u)); SL(4, damage); return;
      }
      var accurate = 0;
      if (a != A_FIRE_SHOTGUN && gs.players[p].refire == 0) { accurate = 1; }
      call(F_GUNSHOT, 3, mo, accurate, 0, 0);
    }
    case A_FIRE_ROCKET: {
      if (pc == 0) { gs.players[p].ammo[wi_ammo(rw)] -= 1; call(F_PLAYERMISSILE, 1, mo, MT_ROCKET, 0, 0); return; }
      ret(0);
    }
    case A_FIRE_BFG: {
      if (pc == 0) { gs.players[p].ammo[wi_ammo(rw)] -= BFGCELLS; call(F_PLAYERMISSILE, 1, mo, MT_BFG_SHOT, 0, 0); return; }
      ret(0);
    }
    case A_FIRE_PLASMA: {
      if (pc == 0) {
        gs.players[p].ammo[wi_ammo(rw)] -= 1;
        call(F_SETPSP, 1, p, 1, wi_flash(rw) + (p_random() & 1), 0); return;
      }
      if (pc == 1) { call(F_PLAYERMISSILE, 2, mo, MT_PLASMA_SHOT, 0, 0); return; }
      ret(0);
    }
    default: { ret(0); }
  }
}

// A_BFGSpray (spec 07 §3.7). locals 0 mo 1 i
fn a_bfg_spray() {
  let m = L(0);
  let src = gs.mobjs[m].targ;
  if (gs.m.pc[gs.m.sp] != 2) {
    let i = L(1);
    if (i >= 40) { ret(0); return; }
    SL(1, i + 1);
    let an = gs.mobjs[m].angle - ANG45 + 0x01999999u * u32(i);
    call(F_AIM, 2, src, i32(an), 16 * 64 * FRACUNIT, 0); return;
  }
  {
    let lt = gs.g.linetarget;
    if (lt < 0) { gs.m.pc[gs.m.sp] = 1; return; }
    spawn_mobj(gs.mobjs[lt].x, gs.mobjs[lt].y, gs.mobjs[lt].z + (gs.mobjs[lt].height >> 2u), MT_BFG_HIT);
    var damage = 0;
    for (var j = 0; j < 15; j++) { damage += (p_random() & 7) + 1; }
    call(F_DAMAGE, 1, lt, src, src, damage); return;
  }
}

// P_PlayerInSpecialSector (spec 08 §3.2). locals 0 player
fn m_specsector() {
  let p = L(0);
  let pc = gs.m.pc[gs.m.sp];
  let mo = gs.players[p].mo;
  let s = gs.mobjs[mo].sector;
  if (pc == 0) {
    if (gs.mobjs[mo].z != gs.sectors[s].floorh) { ret(0); return; }
    let lt = gs.g.leveltime & 31;
    switch (gs.sectors[s].special) {
      case 5: { if (gs.players[p].powers[PW_IRONFEET] == 0 && lt == 0) { call(F_DAMAGE, 1, mo, -1, -1, 10); return; } }
      case 7: { if (gs.players[p].powers[PW_IRONFEET] == 0 && lt == 0) { call(F_DAMAGE, 1, mo, -1, -1, 5); return; } }
      case 4, 16: {
        if (gs.players[p].powers[PW_IRONFEET] == 0 || p_random() < 5) { if (lt == 0) { call(F_DAMAGE, 1, mo, -1, -1, 20); return; } }
      }
      case 9: { gs.players[p].secretcount += 1; gs.sectors[s].special = 0; }
      case 11: {
        gs.players[p].cheats &= ~CF_GODMODE;
        if (lt == 0) { call(F_DAMAGE, 2, mo, -1, -1, 20); return; }
        if (gs.players[p].health <= 10) { g_exit_level(); }
      }
      default: { fatal(241, gs.sectors[s].special, 0); }
    }
    ret(0); return;
  }
  if (pc == 2) { if (gs.players[p].health <= 10) { g_exit_level(); } }
  ret(0);
}

// P_CalcHeight (spec 04 §9.4)
fn calc_height(p: i32) {
  let mo = gs.players[p].mo;
  var bob = fixmul(gs.mobjs[mo].momx, gs.mobjs[mo].momx) + fixmul(gs.mobjs[mo].momy, gs.mobjs[mo].momy);
  bob = bob >> 2u;
  if (bob > 16 * FRACUNIT) { bob = 16 * FRACUNIT; }
  gs.players[p].bob = bob;
  if ((gs.players[p].cheats & CF_NOMOMENTUM) != 0 || gs.g.onground == 0) {
    gs.players[p].viewz = gs.mobjs[mo].z + gs.players[p].viewheight;
    return;
  }
  let angle = (409 * gs.g.leveltime) & 8191;
  let b = fixmul(gs.players[p].bob / 2, finesine(angle));
  if (gs.players[p].playerstate == PST_LIVE) {
    gs.players[p].viewheight += gs.players[p].deltaviewheight;
    if (gs.players[p].viewheight > VIEWHEIGHT) { gs.players[p].viewheight = VIEWHEIGHT; gs.players[p].deltaviewheight = 0; }
    if (gs.players[p].viewheight < VIEWHEIGHT / 2) {
      gs.players[p].viewheight = VIEWHEIGHT / 2;
      if (gs.players[p].deltaviewheight <= 0) { gs.players[p].deltaviewheight = 1; }
    }
    if (gs.players[p].deltaviewheight != 0) {
      gs.players[p].deltaviewheight += FRACUNIT / 4;
      if (gs.players[p].deltaviewheight == 0) { gs.players[p].deltaviewheight = 1; }
    }
  }
  gs.players[p].viewz = gs.mobjs[mo].z + gs.players[p].viewheight + b;
  if (gs.players[p].viewz > gs.mobjs[mo].ceilingz - 4 * FRACUNIT) { gs.players[p].viewz = gs.mobjs[mo].ceilingz - 4 * FRACUNIT; }
}
fn thrust(p: i32, angle: u32, mv: i32) {
  let mo = gs.players[p].mo;
  let a = ang_fine(angle);
  gs.mobjs[mo].momx += fixmul(mv, finecosine(a));
  gs.mobjs[mo].momy += fixmul(mv, finesine(a));
}

// P_PlayerThink (spec 04 §9.2). locals 0 player
fn m_playerthink() {
  var pc = gs.m.pc[gs.m.sp];
  let p = L(0);
  let mo = gs.players[p].mo;
  for (var g = 0; g < 32; g++) {
    switch (pc) {
      case 0: {
        if ((gs.players[p].cheats & CF_NOCLIP) != 0) { gs.mobjs[mo].flags |= MF_NO_CLIPPING; } else { gs.mobjs[mo].flags &= ~MF_NO_CLIPPING; }
        if ((gs.mobjs[mo].flags & MF_JUST_ATTACKED) != 0) {
          gs.players[p].cmd_angle = 0; gs.players[p].cmd_forward = 100; gs.players[p].cmd_side = 0;
          gs.mobjs[mo].flags &= ~MF_JUST_ATTACKED;
        }
        if (gs.players[p].playerstate == PST_DEAD) { pc = 20; continue; }
        if (gs.mobjs[mo].reactiontime != 0) { gs.mobjs[mo].reactiontime -= 1; pc = 2; continue; }
        // P_MovePlayer
        gs.mobjs[mo].angle += u32(gs.players[p].cmd_angle << 16u);
        gs.g.onground = select(0, 1, gs.mobjs[mo].z <= gs.mobjs[mo].floorz);
        if (gs.players[p].cmd_forward != 0 && gs.g.onground != 0) { thrust(p, gs.mobjs[mo].angle, gs.players[p].cmd_forward * 2048); }
        if (gs.players[p].cmd_side != 0 && gs.g.onground != 0) { thrust(p, gs.mobjs[mo].angle - ANG90, gs.players[p].cmd_side * 2048); }
        if ((gs.players[p].cmd_forward != 0 || gs.players[p].cmd_side != 0) && gs.mobjs[mo].state == S_PLAYER) {
          call(F_SETSTATE, 2, mo, S_PLAYER_CHASE_1, 0, 0); return;
        }
        pc = 2;
      }
      case 2: {
        calc_height(p);
        if (gs.sectors[gs.mobjs[mo].sector].special != 0) { call(F_SPECSECTOR, 3, p, 0, 0, 0); return; }
        pc = 3;
      }
      case 3: {
        if ((gs.players[p].cmd_buttons & BT_SPECIAL) != 0) { gs.players[p].cmd_buttons = 0; }
        let b = gs.players[p].cmd_buttons;
        if ((b & BT_CHANGE) != 0) {
          var nw = (b & BT_WEAPONMASK) >> u32(BT_WEAPONSHIFT);
          if (nw == WP_FIST && gs.players[p].weaponowned[WP_CHAINSAW] != 0 &&
              !(gs.players[p].readyweapon == WP_CHAINSAW && gs.players[p].powers[PW_STRENGTH] != 0)) { nw = WP_CHAINSAW; }
          if (commercial() && nw == WP_SHOTGUN && gs.players[p].weaponowned[WP_SUPERSHOTGUN] != 0 && gs.players[p].readyweapon != WP_SUPERSHOTGUN) { nw = WP_SUPERSHOTGUN; }
          if (gs.players[p].weaponowned[nw] != 0 && nw != gs.players[p].readyweapon) {
            if ((nw != WP_PLASMA && nw != WP_BFG) || hdr(H_GAMEMODE) != 0) { gs.players[p].pendingweapon = nw; }
          }
        }
        if ((b & BT_USE) != 0) {
          if (gs.players[p].usedown == 0) { gs.players[p].usedown = 1; let u = use_lines(p); if (u >= 0) { call(F_SPECIAL, 30, u >> 1u, u & 1, mo, 1); return; } }
        } else { gs.players[p].usedown = 0; }
        call(F_MOVEPSP, 4, p, 0, 0, 0); return;
      }
      case 4: {
        let pl = &gs.players[p];
        if ((*pl).powers[PW_STRENGTH] != 0) { (*pl).powers[PW_STRENGTH] += 1; }
        if ((*pl).powers[PW_INVULNERABILITY] != 0) { (*pl).powers[PW_INVULNERABILITY] -= 1; }
        if ((*pl).powers[PW_INVISIBILITY] != 0) {
          (*pl).powers[PW_INVISIBILITY] -= 1;
          if ((*pl).powers[PW_INVISIBILITY] == 0) { gs.mobjs[mo].flags &= ~MF_SHADOWED; }
        }
        if ((*pl).powers[PW_INFRARED] != 0) { (*pl).powers[PW_INFRARED] -= 1; }
        if ((*pl).powers[PW_IRONFEET] != 0) { (*pl).powers[PW_IRONFEET] -= 1; }
        if ((*pl).damagecount != 0) { (*pl).damagecount -= 1; }
        if ((*pl).bonuscount != 0) { (*pl).bonuscount -= 1; }
        let iv = (*pl).powers[PW_INVULNERABILITY]; let ir = (*pl).powers[PW_INFRARED];
        if (iv != 0) { if (iv > 4 * 32 || (iv & 8) != 0) { (*pl).fixedcolormap = 32; } else { (*pl).fixedcolormap = 0; } }
        else if (ir != 0) { if (ir > 4 * 32 || (ir & 8) != 0) { (*pl).fixedcolormap = 1; } else { (*pl).fixedcolormap = 0; } }
        else { (*pl).fixedcolormap = 0; }
        ret(0); return;
      }
      case 30: { call(F_MOVEPSP, 4, p, 0, 0, 0); return; }
      case 20: { call(F_MOVEPSP, 21, p, 0, 0, 0); return; }  // P_DeathThink
      case 21: {
        if (gs.players[p].viewheight > 6 * FRACUNIT) { gs.players[p].viewheight -= FRACUNIT; }
        if (gs.players[p].viewheight < 6 * FRACUNIT) { gs.players[p].viewheight = 6 * FRACUNIT; }
        gs.players[p].deltaviewheight = 0;
        gs.g.onground = select(0, 1, gs.mobjs[mo].z <= gs.mobjs[mo].floorz);
        calc_height(p);
        let at = gs.players[p].attacker;
        if (at >= 0 && at != mo) {
          let angle = point_to_angle2(gs.mobjs[mo].x, gs.mobjs[mo].y, gs.mobjs[at].x, gs.mobjs[at].y);
          let delta = angle - gs.mobjs[mo].angle;
          if (delta < 0x038E38E3u || delta > (0u - 0x038E38E3u)) {
            gs.mobjs[mo].angle = angle;
            if (gs.players[p].damagecount != 0) { gs.players[p].damagecount -= 1; }
          } else if (delta < ANG180) { gs.mobjs[mo].angle += 0x038E38E3u; }
          else { gs.mobjs[mo].angle -= 0x038E38E3u; }
        } else if (gs.players[p].damagecount != 0) { gs.players[p].damagecount -= 1; }
        if ((gs.players[p].cmd_buttons & BT_USE) != 0) { gs.players[p].playerstate = PST_REBORN; }
        ret(0); return;
      }
      default: { ret(0); return; }
    }
  }
}
