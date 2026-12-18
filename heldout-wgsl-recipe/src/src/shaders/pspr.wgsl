// pspr.wgsl — the player's tic (chapter 04 §9) and weapons (chapter 07 §1-3).

const WEAPONBOTTOM: i32 = 8388608;   // 128 pixels
const WEAPONTOP: i32 = 2097152;      // 32 pixels
const LOWERSPEED: i32 = 393216;      // 6
const RAISESPEED: i32 = 393216;
const MAXBOB: i32 = 1048576;         // 16 units
const ANG5: u32 = 0x038E38E3u;

fn wammo(p: i32) -> i32 { return weap(G.players[p].readyweapon, WI_AMMO); }
fn use_ammo(p: i32, n: i32) {
  let a = wammo(p);
  if (a >= 0 && a < 4) { G.players[p].ammo[a] = G.players[p].ammo[a] - n; }
}

// ---------------------------------------------------------------- eye height (chapter 04 §9.4)
fn P_CalcHeight(p: i32) {
  let m = G.players[p].mo;
  var bob = FixedMul(mo[m].momx, mo[m].momx) + FixedMul(mo[m].momy, mo[m].momy);
  bob = bob >> 2u;
  if (bob > MAXBOB) { bob = MAXBOB; }
  G.players[p].bob = bob;
  if ((G.players[p].cheats & CF_NOMOMENTUM) != 0 || G.onground == 0) {
    G.players[p].viewz = mo[m].z + G.players[p].viewheight;
    return;
  }
  let angle = (409 * G.leveltime) & FINEMASK;
  let b = FixedMul(G.players[p].bob / 2, finesine(angle));
  if (G.players[p].playerstate == PST_LIVE) {
    var vh = G.players[p].viewheight + G.players[p].deltaviewheight;
    var dvh = G.players[p].deltaviewheight;
    if (vh > VIEWHEIGHT) { vh = VIEWHEIGHT; dvh = 0; }
    if (vh < VIEWHEIGHT / 2) { vh = VIEWHEIGHT / 2; if (dvh <= 0) { dvh = 1; } }
    if (dvh != 0) { dvh = dvh + FRACUNIT / 4; if (dvh == 0) { dvh = 1; } }
    G.players[p].viewheight = vh; G.players[p].deltaviewheight = dvh;
  }
  var vz = mo[m].z + G.players[p].viewheight + b;
  if (vz > mo[m].ceilingz - 4 * FRACUNIT) { vz = mo[m].ceilingz - 4 * FRACUNIT; }
  G.players[p].viewz = vz;
}

// ---------------------------------------------------------------- P_PlayerThink
const L_PT_1: i32 = 201;
const L_PT_2: i32 = 202;
const L_PT_3: i32 = 203;
const L_PT_DEAD: i32 = 204;
fn p_playerthink() {
  enter(1); let p = ar[0]; SL(0, p);
  let m = G.players[p].mo;
  if ((G.players[p].cheats & CF_NOCLIP) != 0) { mo[m].flags = mo[m].flags | MF_NO_CLIPPING; }
  else { mo[m].flags = mo[m].flags & ~MF_NO_CLIPPING; }
  if ((mo[m].flags & MF_JUST_ATTACKED) != 0) {
    G.players[p].cmd_angleturn = 0; G.players[p].cmd_forward = 100; G.players[p].cmd_side = 0;
    mo[m].flags = mo[m].flags & ~MF_JUST_ATTACKED;
  }
  if (G.players[p].playerstate == PST_DEAD) { a1(p); mcall(L_MOVEPSPR, L_PT_DEAD); return; }
  if (mo[m].reactiontime != 0) { mo[m].reactiontime = mo[m].reactiontime - 1; pc = L_PT_1; return; }
  // walking (§9.3)
  mo[m].angle = mo[m].angle + bitcast<u32>(G.players[p].cmd_angleturn << 16u);
  G.onground = select(0, 1, mo[m].z <= mo[m].floorz);
  let fwd = G.players[p].cmd_forward; let side = G.players[p].cmd_side;
  if (fwd != 0 && G.onground != 0) {
    let an = fineidx(mo[m].angle); let mv = fwd * 2048;
    mo[m].momx = mo[m].momx + FixedMul(mv, finecosine(an));
    mo[m].momy = mo[m].momy + FixedMul(mv, finesine(an));
  }
  if (side != 0 && G.onground != 0) {
    let an = fineidx(mo[m].angle - ANG90); let mv = side * 2048;
    mo[m].momx = mo[m].momx + FixedMul(mv, finecosine(an));
    mo[m].momy = mo[m].momy + FixedMul(mv, finesine(an));
  }
  if ((fwd != 0 || side != 0) && mo[m].state == S_PLAYER) { a2(m, S_PLAYER_CHASE_1); mcall(L_SETSTATE, L_PT_1); return; }
  pc = L_PT_1;
}
fn p_pt_1() {
  let p = L(0);
  P_CalcHeight(p);
  let m = G.players[p].mo;
  if (sectors[sector_of(m)].special != 0) { a1(p); mcall(L_INSPECIAL, L_PT_2); return; }
  pc = L_PT_2;
}
fn p_pt_2() {
  let p = L(0);
  if ((G.players[p].cmd_buttons & BT_SPECIAL) != 0) { G.players[p].cmd_buttons = 0; }
  let b = G.players[p].cmd_buttons;
  if ((b & BT_CHANGE) != 0) {
    var nw = (b & BT_WEAPONMASK) >> BT_WEAPONSHIFT;
    let rw = G.players[p].readyweapon;
    if (nw == wp_fist && G.players[p].weaponowned[wp_chainsaw] != 0 && !(rw == wp_chainsaw && G.players[p].powers[pw_strength] != 0)) { nw = wp_chainsaw; }
    if (G.gamemode == GM_COMMERCIAL && nw == wp_shotgun && G.players[p].weaponowned[wp_supershotgun] != 0 && rw != wp_supershotgun) { nw = wp_supershotgun; }
    if (G.players[p].weaponowned[nw] != 0 && nw != rw) {
      if ((nw != wp_plasma && nw != wp_bfg) || G.gamemode != GM_SHAREWARE) { G.players[p].pendingweapon = nw; }
    }
  }
  if ((b & BT_USE) != 0) {
    if (G.players[p].usedown == 0) {
      P_UseLines(p); G.players[p].usedown = 1;
      if (G.use_line >= 0) { a4(G.use_line, G.players[p].mo, G.use_side, 1); mcall(L_LINESPECIAL, L_PT_USE); return; }
    }
  } else { G.players[p].usedown = 0; }
  pc = L_PT_USE;
}
const L_PT_USE: i32 = 205;
fn p_pt_use() { let p = L(0); a1(p); mcall(L_MOVEPSPR, L_PT_3); }
fn power_showing(t: i32) -> bool { return t > 4 * 32 || (t & 8) != 0; }
fn p_pt_3() {
  let p = L(0);
  let m = G.players[p].mo;
  if (G.players[p].powers[pw_strength] != 0) { G.players[p].powers[pw_strength] = G.players[p].powers[pw_strength] + 1; }
  if (G.players[p].powers[pw_invulnerability] != 0) { G.players[p].powers[pw_invulnerability] = G.players[p].powers[pw_invulnerability] - 1; }
  if (G.players[p].powers[pw_invisibility] != 0) {
    G.players[p].powers[pw_invisibility] = G.players[p].powers[pw_invisibility] - 1;
    if (G.players[p].powers[pw_invisibility] == 0) { mo[m].flags = mo[m].flags & ~MF_SHADOWED; }
  }
  if (G.players[p].powers[pw_infrared] != 0) { G.players[p].powers[pw_infrared] = G.players[p].powers[pw_infrared] - 1; }
  if (G.players[p].powers[pw_ironfeet] != 0) { G.players[p].powers[pw_ironfeet] = G.players[p].powers[pw_ironfeet] - 1; }
  if (G.players[p].damagecount != 0) { G.players[p].damagecount = G.players[p].damagecount - 1; }
  if (G.players[p].bonuscount != 0) { G.players[p].bonuscount = G.players[p].bonuscount - 1; }
  let inv = G.players[p].powers[pw_invulnerability];
  let ir = G.players[p].powers[pw_infrared];
  if (inv != 0) { G.players[p].fixedcolormap = select(0, 32, power_showing(inv)); }
  else if (ir != 0) { G.players[p].fixedcolormap = select(0, 1, power_showing(ir)); }
  else { G.players[p].fixedcolormap = 0; }
  mret(0);
}
fn p_pt_dead() {
  let p = L(0);
  let m = G.players[p].mo;
  if (G.players[p].viewheight > 6 * FRACUNIT) { G.players[p].viewheight = G.players[p].viewheight - FRACUNIT; }
  if (G.players[p].viewheight < 6 * FRACUNIT) { G.players[p].viewheight = 6 * FRACUNIT; }
  G.players[p].deltaviewheight = 0;
  G.onground = select(0, 1, mo[m].z <= mo[m].floorz);
  P_CalcHeight(p);
  let att = G.players[p].attacker;
  if (att != -1 && att != m) {
    let angle = PointToAngle2(mo[m].x, mo[m].y, mo[att].x, mo[att].y);
    let delta = angle - mo[m].angle;
    if (delta < ANG5 || delta > 0xFC71C71Du) {
      mo[m].angle = angle;
      if (G.players[p].damagecount != 0) { G.players[p].damagecount = G.players[p].damagecount - 1; }
    } else if (delta < ANG180) { mo[m].angle = mo[m].angle + ANG5; }
    else { mo[m].angle = mo[m].angle - ANG5; }
  } else if (G.players[p].damagecount != 0) { G.players[p].damagecount = G.players[p].damagecount - 1; }
  if ((G.players[p].cmd_buttons & BT_USE) != 0) { G.players[p].playerstate = PST_REBORN; }
  mret(0);
}

// ---------------------------------------------------------------- psprites (chapter 07 §1)
const L_SETPSPR_LOOP: i32 = 301;
const L_SETPSPR_2: i32 = 302;
fn p_setpspr() { enter(3); SL(0, ar[0]); SL(1, ar[1]); SL(2, ar[2]); pc = L_SETPSPR_LOOP; }
fn p_setpspr_loop() {
  let p = L(0); let pos = L(1); let st = L(2);
  if (st == 0) { G.players[p].psp[pos].state = 0; mret(0); return; }
  G.players[p].psp[pos].state = st;
  G.players[p].psp[pos].tics = st_tics(st);
  if (st_misc1(st) != 0) {
    G.players[p].psp[pos].sx = st_misc1(st) << 16u;
    G.players[p].psp[pos].sy = st_misc2(st) << 16u;
  }
  let act = st_action(st);
  if (act != 0 && is_weapon_action(act)) { a2(p, pos); mcall(L_PACT + act, L_SETPSPR_2); return; }
  pc = L_SETPSPR_2;
}
fn p_setpspr_2() {
  let p = L(0); let pos = L(1);
  let cur = G.players[p].psp[pos].state;
  if (cur == 0) { mret(0); return; }
  if (G.players[p].psp[pos].tics != 0) { mret(0); return; }
  SL(2, st_next(cur));
  pc = L_SETPSPR_LOOP;
}

const L_MOVEPSPR: i32 = 305;
const L_MOVEPSPR_LOOP: i32 = 306;
fn p_movepspr() { enter(2); SL(0, ar[0]); SL(1, 0); pc = L_MOVEPSPR_LOOP; }
fn p_movepspr_loop() {
  let p = L(0);
  for (var guard = 0; guard < 4; guard++) {
    let i = L(1);
    if (i >= 2) {
      G.players[p].psp[1].sx = G.players[p].psp[0].sx;
      G.players[p].psp[1].sy = G.players[p].psp[0].sy;
      mret(0); return;
    }
    SL(1, i + 1);
    let st = G.players[p].psp[i].state;
    if (st != 0 && G.players[p].psp[i].tics != -1) {
      G.players[p].psp[i].tics = G.players[p].psp[i].tics - 1;
      if (G.players[p].psp[i].tics == 0) { a3(p, i, st_next(st)); mcall(L_SETPSPR, L_MOVEPSPR_LOOP); return; }
    }
  }
  mret(0);
}

// bringing up a weapon: the part before entering the raise state; returns the state
fn bringup_prep(p: i32) -> i32 {
  if (G.players[p].pendingweapon == wp_nochange) { G.players[p].pendingweapon = G.players[p].readyweapon; }
  if (G.players[p].pendingweapon == wp_chainsaw) { S_StartSound(G.players[p].mo, SFX_SAWUP); }
  let ns = weap(G.players[p].pendingweapon, WI_UP);
  G.players[p].pendingweapon = wp_nochange;
  G.players[p].psp[0].sy = WEAPONBOTTOM;
  return ns;
}
// leaf version for a player entering a level: the raise state's action only moves the picture
fn P_SetupPsprites(p: i32) {
  G.players[p].psp[0].state = 0; G.players[p].psp[1].state = 0;
  G.players[p].pendingweapon = G.players[p].readyweapon;
  var st = bringup_prep(p);
  for (var guard = 0; guard < 64; guard++) {
    if (st == 0) { G.players[p].psp[0].state = 0; return; }
    G.players[p].psp[0].state = st;
    G.players[p].psp[0].tics = st_tics(st);
    if (st_misc1(st) != 0) { G.players[p].psp[0].sx = st_misc1(st) << 16u; G.players[p].psp[0].sy = st_misc2(st) << 16u; }
    if (st_action(st) == ACT_RAISE_WEAPON) {
      G.players[p].psp[0].sy = G.players[p].psp[0].sy - RAISESPEED;
      if (G.players[p].psp[0].sy <= WEAPONTOP) { G.players[p].psp[0].sy = WEAPONTOP; st = weap(G.players[p].readyweapon, WI_READY); continue; }
    }
    if (G.players[p].psp[0].tics != 0) { return; }
    st = st_next(G.players[p].psp[0].state);
  }
}

// ---------------------------------------------------------------- firing, ammo
const L_FIREWEAPON: i32 = 240;
const L_FIREWEAPON_1: i32 = 241;
const L_FIREWEAPON_2: i32 = 242;
const L_FIREWEAPON_3: i32 = 243;
fn p_fireweapon() { enter(1); SL(0, ar[0]); a1(ar[0]); mcall(L_CHECKAMMO, L_FIREWEAPON_1); }
fn p_fireweapon_1() {
  if (rv == 0) { mret(0); return; }
  a2(G.players[L(0)].mo, S_PLAYER_ATTACK_1); mcall(L_SETSTATE, L_FIREWEAPON_2);
}
fn p_fireweapon_2() { let p = L(0); a3(p, 0, weap(G.players[p].readyweapon, WI_ATK)); mcall(L_SETPSPR, L_FIREWEAPON_3); }
fn p_fireweapon_3() { let m = G.players[L(0)].mo; P_NoiseAlert(m, m); mret(0); }

const L_CHECKAMMO: i32 = 245;
const L_CHECKAMMO_1: i32 = 246;
fn p_checkammo() {
  let p = ar[0];
  let rw = G.players[p].readyweapon;
  let am = weap(rw, WI_AMMO);
  var count = 1;
  if (rw == wp_bfg) { count = 40; } else if (rw == wp_supershotgun) { count = 2; }
  if (am == am_noammo || (am >= 0 && am < 4 && G.players[p].ammo[am] >= count)) { mret(1); return; }
  let sw = G.gamemode == GM_SHAREWARE;
  var nw = wp_fist;
  if (G.players[p].weaponowned[wp_plasma] != 0 && G.players[p].ammo[2] != 0 && !sw) { nw = wp_plasma; }
  else if (G.players[p].weaponowned[wp_supershotgun] != 0 && G.players[p].ammo[1] > 2 && G.gamemode == GM_COMMERCIAL) { nw = wp_supershotgun; }
  else if (G.players[p].weaponowned[wp_chaingun] != 0 && G.players[p].ammo[0] != 0) { nw = wp_chaingun; }
  else if (G.players[p].weaponowned[wp_shotgun] != 0 && G.players[p].ammo[1] != 0) { nw = wp_shotgun; }
  else if (G.players[p].ammo[0] != 0) { nw = wp_pistol; }
  else if (G.players[p].weaponowned[wp_chainsaw] != 0) { nw = wp_chainsaw; }
  else if (G.players[p].weaponowned[wp_missile] != 0 && G.players[p].ammo[3] != 0) { nw = wp_missile; }
  else if (G.players[p].weaponowned[wp_bfg] != 0 && G.players[p].ammo[2] > 40 && !sw) { nw = wp_bfg; }
  G.players[p].pendingweapon = nw;
  a3(p, 0, weap(rw, WI_DOWN)); mcall(L_SETPSPR, L_CHECKAMMO_1);
}
fn p_checkammo_1() { mret(0); }

// ---------------------------------------------------------------- weapon actions (ar: player, position)
const L_WREADY_1: i32 = 310;
fn pact_weapon_ready() {
  enter(2); let p = ar[0]; SL(0, p); SL(1, ar[1]);
  let m = G.players[p].mo;
  if (mo[m].state == S_PLAYER_ATTACK_1 || mo[m].state == S_PLAYER_ATTACK_2) { a2(m, S_PLAYER); mcall(L_SETSTATE, L_WREADY_1); return; }
  pc = L_WREADY_1;
}
fn p_wready_1() {
  let p = L(0); let pos = L(1);
  let rw = G.players[p].readyweapon;
  if (rw == wp_chainsaw && G.players[p].psp[pos].state == S_CHAINSAW_READY) { S_StartSound(G.players[p].mo, SFX_SAWIDL); }
  if (G.players[p].pendingweapon != wp_nochange || G.players[p].health == 0) { a3(p, 0, weap(rw, WI_DOWN)); pc = L_SETPSPR; return; }
  if ((G.players[p].cmd_buttons & BT_ATTACK) != 0) {
    if (G.players[p].attackdown == 0 || (rw != wp_missile && rw != wp_bfg)) {
      G.players[p].attackdown = 1;
      a1(p); pc = L_FIREWEAPON; return;
    }
  } else { G.players[p].attackdown = 0; }
  var angle = (128 * G.leveltime) & FINEMASK;
  G.players[p].psp[pos].sx = FRACUNIT + FixedMul(G.players[p].bob, finecosine(angle));
  angle = angle & 4095;
  G.players[p].psp[pos].sy = WEAPONTOP + FixedMul(G.players[p].bob, finesine(angle));
  mret(0);
}
fn pact_refire() {
  let p = ar[0];
  if ((G.players[p].cmd_buttons & BT_ATTACK) != 0 && G.players[p].pendingweapon == wp_nochange && G.players[p].health != 0) {
    G.players[p].refire = G.players[p].refire + 1;
    a1(p); pc = L_FIREWEAPON; return;
  }
  G.players[p].refire = 0;
  a1(p); pc = L_CHECKAMMO;
}
fn pact_check_reload() { a1(ar[0]); pc = L_CHECKAMMO; }
fn pact_close_ssg() { S_StartSound(G.players[ar[0]].mo, SFX_DBCLS); pact_refire(); }
fn pact_lower() {
  let p = ar[0]; let pos = ar[1];
  G.players[p].psp[pos].sy = G.players[p].psp[pos].sy + LOWERSPEED;
  if (G.players[p].psp[pos].sy < WEAPONBOTTOM) { mret(0); return; }
  if (G.players[p].playerstate == PST_DEAD) { G.players[p].psp[pos].sy = WEAPONBOTTOM; mret(0); return; }
  if (G.players[p].health == 0) { a3(p, 0, 0); pc = L_SETPSPR; return; }
  G.players[p].readyweapon = G.players[p].pendingweapon;
  let ns = bringup_prep(p);
  a3(p, 0, ns); pc = L_SETPSPR;
}
fn pact_raise() {
  io.dbg[43] = pc; io.dbg[44] = io.dbg[44] + 1;
  let p = ar[0]; let pos = ar[1];
  G.players[p].psp[pos].sy = G.players[p].psp[pos].sy - RAISESPEED;
  if (G.players[p].psp[pos].sy > WEAPONTOP) { mret(0); return; }
  G.players[p].psp[pos].sy = WEAPONTOP;
  a3(p, 0, weap(G.players[p].readyweapon, WI_READY)); pc = L_SETPSPR;
}
const L_GUNFLASH_1: i32 = 312;
fn pact_gun_flash() { enter(1); let p = ar[0]; SL(0, p); a2(G.players[p].mo, S_PLAYER_ATTACK_2); mcall(L_SETSTATE, L_GUNFLASH_1); }
fn p_gunflash_1() { let p = L(0); a3(p, 1, weap(G.players[p].readyweapon, WI_FLASH)); pc = L_SETPSPR; }
fn pact_simple() {
  let p = ar[0];
  let m = G.players[p].mo;
  let act = st_action(G.players[p].psp[ar[1]].state);
  switch (act) {
    case ACT_LIGHT_OFF: { G.players[p].extralight = 0; }
    case ACT_LIGHT_1: { G.players[p].extralight = 1; }
    case ACT_LIGHT_2: { G.players[p].extralight = 2; }
    case ACT_OPEN_SUPER_SHOTGUN: { S_StartSound(m, SFX_DBOPN); }
    case ACT_LOAD_SUPER_SHOTGUN: { S_StartSound(m, SFX_DBLOAD); }
    case ACT_BFG_CHARGE_SOUND: { S_StartSound(m, SFX_BFG); }
    default: { }
  }
  mret(0);
}

fn P_BulletSlope(m: i32) { G.bulletslope = aim_spread(m, mo[m].angle); }

// guns: frame 0 player, 1 kind (0 pistol, 1 shotgun, 2 super shotgun, 3 chaingun), 2 flash state, 3 bullets left
const L_PGUN: i32 = 290;
const L_PGUN_1: i32 = 291;
const L_PGUN_2: i32 = 292;
const L_PGUN_LOOP: i32 = 293;
fn p_pgun() {
  enter(4);
  let p = ar[0]; let pos = ar[1]; let kind = ar[2];
  SL(0, p); SL(1, kind);
  let m = G.players[p].mo;
  var snd = SFX_PISTOL;
  if (kind == 1) { snd = SFX_SHOTGN; } else if (kind == 2) { snd = SFX_DSHTGN; }
  S_StartSound(m, snd);
  if (kind == 3) {
    let a = wammo(p);
    if (a >= 0 && a < 4 && G.players[p].ammo[a] == 0) { mret(0); return; }
  }
  var fl = weap(G.players[p].readyweapon, WI_FLASH);
  if (kind == 3) { fl = fl + G.players[p].psp[pos].state - S_CHAINGUN_FIRE_1; }
  SL(2, fl);
  a2(m, S_PLAYER_ATTACK_2); mcall(L_SETSTATE, L_PGUN_1);
}
fn p_pgun_1() {
  let p = L(0);
  use_ammo(p, select(1, 2, L(1) == 2));
  a3(p, 1, L(2)); mcall(L_SETPSPR, L_PGUN_2);
}
fn p_pgun_2() {
  let p = L(0); let kind = L(1);
  P_BulletSlope(G.players[p].mo);
  var n = 1;
  if (kind == 1) { n = 7; } else if (kind == 2) { n = 20; }
  SL(3, n);
  pc = L_PGUN_LOOP;
}
fn p_pgun_loop() {
  let p = L(0); let kind = L(1); let n = L(3);
  if (n <= 0) { mret(0); return; }
  SL(3, n - 1);
  let m = G.players[p].mo;
  let dmg = 5 * (P_Random() % 3 + 1);
  var an = mo[m].angle;
  var slope = G.bulletslope;
  if (kind == 2) {
    an = an + bitcast<u32>(P_SubRandom() << 19u);
    slope = slope + (P_SubRandom() << 5u);
  } else if (kind == 1 || G.players[p].refire != 0) {
    an = an + bitcast<u32>(P_SubRandom() << 18u);
  }
  a5(m, bitcast<i32>(an), MISSILERANGE, slope, dmg); mcall(L_LINEATTACK, L_PGUN_LOOP);
}
fn pact_fire_pistol() { ar[2] = 0; pc = L_PGUN; }
fn pact_fire_shotgun() { ar[2] = 1; pc = L_PGUN; }
fn pact_fire_ssg() { ar[2] = 2; pc = L_PGUN; }
fn pact_fire_chaingun() { ar[2] = 3; pc = L_PGUN; }

// fist and chainsaw: frame 0 player, 1 kind (0 fist, 1 saw)
const L_PMELEE: i32 = 295;
const L_PMELEE_1: i32 = 296;
fn p_pmelee() {
  enter(2);
  let p = ar[0]; let kind = ar[2];
  SL(0, p); SL(1, kind);
  let m = G.players[p].mo;
  var dmg = (P_Random() % 10 + 1) << 1u;
  if (kind == 0 && G.players[p].powers[pw_strength] != 0) { dmg = dmg * 10; }
  let an = mo[m].angle + bitcast<u32>(P_SubRandom() << 18u);
  var range = MELEERANGE;
  if (kind == 1) { range = MELEERANGE + 1; }
  let slope = P_AimLineAttack(m, an, range);
  a5(m, bitcast<i32>(an), range, slope, dmg); mcall(L_LINEATTACK, L_PMELEE_1);
}
fn p_pmelee_1() {
  let p = L(0); let kind = L(1);
  let m = G.players[p].mo;
  let lt = G.linetarget;
  if (kind == 0) {
    if (lt != -1) {
      S_StartSound(m, SFX_PUNCH);
      mo[m].angle = PointToAngle2(mo[m].x, mo[m].y, mo[lt].x, mo[lt].y);
    }
    mret(0); return;
  }
  if (lt == -1) { S_StartSound(m, SFX_SAWFUL); mret(0); return; }
  S_StartSound(m, SFX_SAWHIT);
  let angle = PointToAngle2(mo[m].x, mo[m].y, mo[lt].x, mo[lt].y);
  let d = angle - mo[m].angle;
  if (d > ANG180) {
    if (d < 0xFCCCCCCDu) { mo[m].angle = angle + 0x030C30C3u; } else { mo[m].angle = mo[m].angle - 0x03333333u; }
  } else {
    if (d > 0x03333333u) { mo[m].angle = angle - 0x030C30C3u; } else { mo[m].angle = mo[m].angle + 0x03333333u; }
  }
  mo[m].flags = mo[m].flags | MF_JUST_ATTACKED;
  mret(0);
}
fn pact_punch() { ar[2] = 0; pc = L_PMELEE; }
fn pact_saw() { ar[2] = 1; pc = L_PMELEE; }

// rocket, plasma, BFG
const L_PPLASMA_1: i32 = 299;
fn pact_fire_rocket() { let p = ar[0]; use_ammo(p, 1); a2(G.players[p].mo, MT_ROCKET); pc = L_SPAWNPMISSILE; }
fn pact_fire_bfg() { let p = ar[0]; use_ammo(p, 40); a2(G.players[p].mo, MT_BFG_SHOT); pc = L_SPAWNPMISSILE; }
fn pact_fire_plasma() {
  io.dbg[40] = pc; io.dbg[41] = curd; io.dbg[42] = io.dbg[42] + 1;
  enter(1); let p = ar[0]; SL(0, p);
  use_ammo(p, 1);
  a3(p, 1, weap(G.players[p].readyweapon, WI_FLASH) + (P_Random() & 1)); mcall(L_SETPSPR, L_PPLASMA_1);
}
fn p_pplasma_1() { a2(G.players[L(0)].mo, MT_PLASMA_SHOT); pc = L_SPAWNPMISSILE; }
