// sim_inter.wgsl — items, damage and death (spec 07 §4-7). GPLv2.

const BONUSADD: i32 = 6;

fn give_ammo(p: i32, ammo: i32, num0: i32) -> bool {
  if (ammo == AM_NOAMMO) { return false; }
  if (ammo < 0 || ammo > 3) { fatal(220, ammo, 0); return false; }
  if (gs.players[p].ammo[ammo] == gs.players[p].maxammo[ammo]) { return false; }
  let clip = array<i32, 4>(10, 4, 20, 1);
  var num = num0;
  if (num != 0) { num *= clip[ammo]; } else { num = clip[ammo] / 2; }
  if (gs.g.gameskill == 0 || gs.g.gameskill == 4) { num = num << 1u; }
  let old = gs.players[p].ammo[ammo];
  gs.players[p].ammo[ammo] = min(old + num, gs.players[p].maxammo[ammo]);
  if (old != 0) { return true; }
  let rw = gs.players[p].readyweapon;
  switch (ammo) {
    case 0: { if (rw == WP_FIST) { if (gs.players[p].weaponowned[WP_CHAINGUN] != 0) { gs.players[p].pendingweapon = WP_CHAINGUN; } else { gs.players[p].pendingweapon = WP_PISTOL; } } }
    case 1: { if (rw == WP_FIST || rw == WP_PISTOL) { if (gs.players[p].weaponowned[WP_SHOTGUN] != 0) { gs.players[p].pendingweapon = WP_SHOTGUN; } } }
    case 2: { if (rw == WP_FIST || rw == WP_PISTOL) { if (gs.players[p].weaponowned[WP_PLASMA] != 0) { gs.players[p].pendingweapon = WP_PLASMA; } } }
    case 3: { if (rw == WP_FIST) { if (gs.players[p].weaponowned[WP_MISSILE] != 0) { gs.players[p].pendingweapon = WP_MISSILE; } } }
    default: {}
  }
  return true;
}
fn give_weapon(p: i32, w: i32, dropped: bool) -> bool {
  let ammo = wi_ammo(w);
  if (gs.g.netgame != 0 && gs.g.deathmatch != 2 && !dropped) {
    if (gs.players[p].weaponowned[w] != 0) { return false; }
    gs.players[p].bonuscount += BONUSADD;
    gs.players[p].weaponowned[w] = 1;
    if (gs.g.deathmatch != 0) { give_ammo(p, ammo, 5); } else { give_ammo(p, ammo, 2); }
    gs.players[p].pendingweapon = w;
    if (p == gs.g.consoleplayer) { s_start(-1, SFX_WPNUP); }
    return false;
  }
  var gaveammo = false;
  if (ammo != AM_NOAMMO) { gaveammo = give_ammo(p, ammo, select(2, 1, dropped)); }
  var gaveweapon = false;
  if (gs.players[p].weaponowned[w] == 0) { gaveweapon = true; gs.players[p].weaponowned[w] = 1; gs.players[p].pendingweapon = w; }
  return gaveweapon || gaveammo;
}
fn give_body(p: i32, num: i32) -> bool {
  if (gs.players[p].health >= 100) { return false; }
  gs.players[p].health = min(gs.players[p].health + num, 100);
  gs.mobjs[gs.players[p].mo].health = gs.players[p].health;
  return true;
}
fn give_armor(p: i32, t: i32) -> bool {
  let hits = t * 100;
  if (gs.players[p].armorpoints >= hits) { return false; }
  gs.players[p].armortype = t; gs.players[p].armorpoints = hits;
  return true;
}
fn give_card(p: i32, c: i32) {
  if (gs.players[p].cards[c] != 0) { return; }
  gs.players[p].bonuscount = BONUSADD;
  gs.players[p].cards[c] = 1;
}
fn give_power_item(p: i32, pw: i32) -> bool {
  switch (pw) {
    case 0: { gs.players[p].powers[0] = 30 * 35; return true; }
    case 2: { gs.players[p].powers[2] = 60 * 35; gs.mobjs[gs.players[p].mo].flags |= MF_SHADOWED; return true; }
    case 5: { gs.players[p].powers[5] = 120 * 35; return true; }
    case 3: { gs.players[p].powers[3] = 60 * 35; return true; }
    case 1: { give_body(p, 100); gs.players[p].powers[1] = 1; return true; }
    default: {}
  }
  if (gs.players[p].powers[pw] != 0) { return false; }
  gs.players[p].powers[pw] = 1;
  return true;
}

// P_TouchSpecialThing (spec 07 §5)
fn touch_special_thing(sp_: i32, toucher: i32) {
  let delta = gs.mobjs[sp_].z - gs.mobjs[toucher].z;
  if (delta > gs.mobjs[toucher].height || delta < -8 * FRACUNIT) { return; }
  var sound = SFX_ITEMUP;
  let p = gs.mobjs[toucher].player;
  if (gs.mobjs[toucher].health <= 0) { return; }
  if (p < 0) { return; }
  let dropped = (gs.mobjs[sp_].flags & MF_DROPPED) != 0;
  var msg = -1;
  switch (gs.mobjs[sp_].sprite) {
    case SPR_ARM1: { if (!give_armor(p, 1)) { return; } msg = TXTP_GOTARMOR; }
    case SPR_ARM2: { if (!give_armor(p, 2)) { return; } msg = TXTP_GOTMEGA; }
    case SPR_BON1: {
      gs.players[p].health = min(gs.players[p].health + 1, 200);
      gs.mobjs[gs.players[p].mo].health = gs.players[p].health; msg = TXTP_GOTHTHBONUS;
    }
    case SPR_BON2: {
      gs.players[p].armorpoints = min(gs.players[p].armorpoints + 1, 200);
      if (gs.players[p].armortype == 0) { gs.players[p].armortype = 1; }
      msg = TXTP_GOTARMBONUS;
    }
    case SPR_SOUL: {
      gs.players[p].health = min(gs.players[p].health + 100, 200);
      gs.mobjs[gs.players[p].mo].health = gs.players[p].health; msg = TXTP_GOTSUPER; sound = SFX_GETPOW;
    }
    case SPR_MEGA: {
      if (!commercial()) { return; }
      gs.players[p].health = 200; gs.mobjs[gs.players[p].mo].health = 200;
      give_armor(p, 2); msg = TXTP_GOTMSPHERE; sound = SFX_GETPOW;
    }
    case SPR_BKEY, SPR_YKEY, SPR_RKEY, SPR_BSKU, SPR_YSKU, SPR_RSKU: {
      var c = 0; var m = TXTP_GOTBLUECARD;
      switch (gs.mobjs[sp_].sprite) {
        case SPR_YKEY: { c = 1; m = TXTP_GOTYELWCARD; }
        case SPR_RKEY: { c = 2; m = TXTP_GOTREDCARD; }
        case SPR_BSKU: { c = 3; m = TXTP_GOTBLUESKUL; }
        case SPR_YSKU: { c = 4; m = TXTP_GOTYELWSKUL; }
        case SPR_RSKU: { c = 5; m = TXTP_GOTREDSKULL; }
        default: {}
      }
      if (gs.players[p].cards[c] == 0) { gs.players[p].message = m; }
      give_card(p, c);
      if (gs.g.netgame != 0) { return; }
    }
    case SPR_STIM: { if (!give_body(p, 10)) { return; } msg = TXTP_GOTSTIM; }
    case SPR_MEDI: {
      if (!give_body(p, 25)) { return; }
      if (gs.players[p].health < 25) { msg = TXTP_GOTMEDINEED; } else { msg = TXTP_GOTMEDIKIT; }
    }
    case SPR_PINV: { if (!give_power_item(p, 0)) { return; } msg = TXTP_GOTINVUL; sound = SFX_GETPOW; }
    case SPR_PSTR: {
      if (!give_power_item(p, 1)) { return; } msg = TXTP_GOTBERSERK;
      if (gs.players[p].readyweapon != WP_FIST) { gs.players[p].pendingweapon = WP_FIST; }
      sound = SFX_GETPOW;
    }
    case SPR_PINS: { if (!give_power_item(p, 2)) { return; } msg = TXTP_GOTINVIS; sound = SFX_GETPOW; }
    case SPR_SUIT: { if (!give_power_item(p, 3)) { return; } msg = TXTP_GOTSUIT; sound = SFX_GETPOW; }
    case SPR_PMAP: { if (!give_power_item(p, 4)) { return; } msg = TXTP_GOTMAP; sound = SFX_GETPOW; }
    case SPR_PVIS: { if (!give_power_item(p, 5)) { return; } msg = TXTP_GOTVISOR; sound = SFX_GETPOW; }
    case SPR_CLIP: { if (!give_ammo(p, 0, select(1, 0, dropped))) { return; } msg = TXTP_GOTCLIP; }
    case SPR_AMMO: { if (!give_ammo(p, 0, 5)) { return; } msg = TXTP_GOTCLIPBOX; }
    case SPR_ROCK: { if (!give_ammo(p, 3, 1)) { return; } msg = TXTP_GOTROCKET; }
    case SPR_BROK: { if (!give_ammo(p, 3, 5)) { return; } msg = TXTP_GOTROCKBOX; }
    case SPR_CELL: { if (!give_ammo(p, 2, 1)) { return; } msg = TXTP_GOTCELL; }
    case SPR_CELP: { if (!give_ammo(p, 2, 5)) { return; } msg = TXTP_GOTCELLBOX; }
    case SPR_SHEL: { if (!give_ammo(p, 1, 1)) { return; } msg = TXTP_GOTSHELLS; }
    case SPR_SBOX: { if (!give_ammo(p, 1, 5)) { return; } msg = TXTP_GOTSHELLBOX; }
    case SPR_BPAK: {
      if (gs.players[p].backpack == 0) {
        for (var i = 0; i < 4; i++) { gs.players[p].maxammo[i] *= 2; }
        gs.players[p].backpack = 1;
      }
      for (var i = 0; i < 4; i++) { give_ammo(p, i, 1); }
      msg = TXTP_GOTBACKPACK;
    }
    case SPR_BFUG: { if (!give_weapon(p, WP_BFG, false)) { return; } msg = TXTP_GOTBFG9000; sound = SFX_WPNUP; }
    case SPR_MGUN: { if (!give_weapon(p, WP_CHAINGUN, dropped)) { return; } msg = TXTP_GOTCHAINGUN; sound = SFX_WPNUP; }
    case SPR_CSAW: { if (!give_weapon(p, WP_CHAINSAW, false)) { return; } msg = TXTP_GOTCHAINSAW; sound = SFX_WPNUP; }
    case SPR_LAUN: { if (!give_weapon(p, WP_MISSILE, false)) { return; } msg = TXTP_GOTLAUNCHER; sound = SFX_WPNUP; }
    case SPR_PLAS: { if (!give_weapon(p, WP_PLASMA, false)) { return; } msg = TXTP_GOTPLASMA; sound = SFX_WPNUP; }
    case SPR_SHOT: { if (!give_weapon(p, WP_SHOTGUN, dropped)) { return; } msg = TXTP_GOTSHOTGUN; sound = SFX_WPNUP; }
    case SPR_SGN2: { if (!give_weapon(p, WP_SUPERSHOTGUN, dropped)) { return; } msg = TXTP_GOTSHOTGUN2; sound = SFX_WPNUP; }
    default: { fatal(221, gs.mobjs[sp_].sprite, 0); return; }
  }
  if (msg != -1) { gs.players[p].message = msg; }
  if ((gs.mobjs[sp_].flags & MF_COUNTS_AS_ITEM) != 0) { gs.players[p].itemcount += 1; }
  remove_mobj(sp_);
  gs.players[p].bonuscount += BONUSADD;
  if (p == gs.g.consoleplayer) { s_start(-1, sound); }
}

// P_DamageMobj (spec 07 §6). locals 0 targ_ 1 inflictor 2 source 3 damage
fn m_damage() {
  let pc = gs.m.pc[gs.m.sp];
  let t = L(0); let inf = L(1); let src = L(2);
  if (pc == 0) {
    if ((gs.mobjs[t].flags & MF_SHOOTABLE) == 0) { ret(0); return; }
    if (gs.mobjs[t].health <= 0) { ret(0); return; }
    if ((gs.mobjs[t].flags & MF_CHARGING) != 0) { gs.mobjs[t].momx = 0; gs.mobjs[t].momy = 0; gs.mobjs[t].momz = 0; }
    let p = gs.mobjs[t].player;
    var damage = L(3);
    if (p >= 0 && gs.g.gameskill == 0) { damage = damage >> 1u; }
    if (inf >= 0 && (gs.mobjs[t].flags & MF_NO_CLIPPING) == 0 &&
        (src < 0 || gs.mobjs[src].player < 0 || gs.players[gs.mobjs[src].player].readyweapon != WP_CHAINSAW)) {
      var ang = point_to_angle2(gs.mobjs[inf].x, gs.mobjs[inf].y, gs.mobjs[t].x, gs.mobjs[t].y);
      var thrust = damage * (FRACUNIT >> 3u) * 100 / mi(gs.mobjs[t].mtype, MI_MASS);
      if (damage < 40 && damage > gs.mobjs[t].health && gs.mobjs[t].z - gs.mobjs[inf].z > 64 * FRACUNIT && (p_random() & 1) != 0) {
        ang += ANG180; thrust *= 4;
      }
      let a = ang_fine(ang);
      gs.mobjs[t].momx += fixmul(thrust, finecosine(a));
      gs.mobjs[t].momy += fixmul(thrust, finesine(a));
    }
    if (p >= 0) {
      if (gs.sectors[gs.mobjs[t].sector].special == 11 && damage >= gs.mobjs[t].health) { damage = gs.mobjs[t].health - 1; }
      if (damage < 1000 && ((gs.players[p].cheats & CF_GODMODE) != 0 || gs.players[p].powers[PW_INVULNERABILITY] != 0)) { ret(0); return; }
      if (gs.players[p].armortype != 0) {
        var saved: i32;
        if (gs.players[p].armortype == 1) { saved = damage / 3; } else { saved = damage / 2; }
        if (gs.players[p].armorpoints <= saved) { saved = gs.players[p].armorpoints; gs.players[p].armortype = 0; }
        gs.players[p].armorpoints -= saved;
        damage -= saved;
      }
      gs.players[p].health -= damage;
      if (gs.players[p].health < 0) { gs.players[p].health = 0; }
      gs.players[p].attacker = src;
      gs.players[p].damagecount += damage;
      if (gs.players[p].damagecount > 100) { gs.players[p].damagecount = 100; }
    }
    gs.mobjs[t].health -= damage;
    if (gs.mobjs[t].health <= 0) { tail(F_KILL); SL(0, src); SL(1, t); return; }
    if (p_random() < mi(gs.mobjs[t].mtype, MI_PAINCHANCE) && (gs.mobjs[t].flags & MF_CHARGING) == 0) {
      gs.mobjs[t].flags |= MF_JUST_HURT;
      call(F_SETSTATE, 1, t, mi(gs.mobjs[t].mtype, MI_PAINSTATE), 0, 0); return;
    }
    gs.m.pc[gs.m.sp] = 1;
  }
  if (gs.m.pc[gs.m.sp] == 1) {
    gs.mobjs[t].reactiontime = 0;
    if ((gs.mobjs[t].threshold == 0 || gs.mobjs[t].mtype == MT_ARCH_VILE) && src >= 0 && src != t && gs.mobjs[src].mtype != MT_ARCH_VILE) {
      gs.mobjs[t].targ = src;
      gs.mobjs[t].threshold = 100;
      let ss = mi(gs.mobjs[t].mtype, MI_SEESTATE);
      if (gs.mobjs[t].state == mi(gs.mobjs[t].mtype, MI_SPAWNSTATE) && ss != 0) {
        call(F_SETSTATE, 2, t, ss, 0, 0); return;
      }
    }
  }
  ret(0);
}

// P_KillMobj (spec 07 §7). locals 0 source 1 targ_
fn m_kill() {
  let pc = gs.m.pc[gs.m.sp];
  let src = L(0); let t = L(1);
  if (pc == 0) {
    gs.mobjs[t].flags &= ~(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING);
    if (gs.mobjs[t].mtype != MT_LOST_SOUL) { gs.mobjs[t].flags &= ~MF_NO_GRAVITY; }
    gs.mobjs[t].flags |= MF_CORPSE | MF_CROSSES_LEDGES;
    gs.mobjs[t].height = gs.mobjs[t].height >> 2u;
    let tp = gs.mobjs[t].player;
    if (src >= 0 && gs.mobjs[src].player >= 0) {
      let sp2 = gs.mobjs[src].player;
      if ((gs.mobjs[t].flags & MF_COUNTS_AS_KILL) != 0) { gs.players[sp2].killcount += 1; }
      if (tp >= 0) { gs.players[sp2].frags[tp] += 1; }
    } else if (gs.g.netgame == 0 && (gs.mobjs[t].flags & MF_COUNTS_AS_KILL) != 0) {
      gs.players[0].killcount += 1;
    }
    if (tp >= 0) {
      if (src < 0) { gs.players[tp].frags[tp] += 1; }
      gs.mobjs[t].flags &= ~MF_SOLID;
      gs.players[tp].playerstate = PST_DEAD;
      if (tp == gs.g.consoleplayer && gs.ui.automapactive != 0) { gs.g.req_amstop = 1; }
      call(F_SETPSP, 1, tp, 0, wi_down(gs.players[tp].readyweapon), 0); return;
    }
    gs.m.pc[gs.m.sp] = 1;
  }
  if (gs.m.pc[gs.m.sp] == 1) {
    let ty = gs.mobjs[t].mtype;
    let xs = mi(ty, MI_XDEATHSTATE);
    if (gs.mobjs[t].health < -mi(ty, MI_SPAWNHEALTH) && xs != 0) { call(F_SETSTATE, 2, t, xs, 0, 0); return; }
    call(F_SETSTATE, 2, t, mi(ty, MI_DEATHSTATE), 0, 0); return;
  }
  gs.mobjs[t].tics -= p_random() & 3;
  if (gs.mobjs[t].tics < 1) { gs.mobjs[t].tics = 1; }
  var item = -1;
  switch (gs.mobjs[t].mtype) {
    case MT_SS_SOLDIER, MT_ZOMBIEMAN: { item = MT_CLIP; }
    case MT_SHOTGUN_GUY: { item = MT_SHOTGUN_PICKUP; }
    case MT_CHAINGUNNER: { item = MT_CHAINGUN_PICKUP; }
    default: {}
  }
  if (item >= 0) {
    let mo = spawn_mobj(gs.mobjs[t].x, gs.mobjs[t].y, ONFLOORZ, item);
    gs.mobjs[mo].flags |= MF_DROPPED;
  }
  ret(0);
}
