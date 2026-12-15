// Chapter 07: psprites, weapons, items, damage and death.
const WEAPONBOTTOM = 128 * FRACUNIT;
const WEAPONTOP = 32 * FRACUNIT;
const AM_NOAMMO = 5;

// P_SetPsprite(player, position, state); P_PspAct(player, position, action)
fn vm_weapon() {
  switch pc {
    case q_SetPsp: {
      let p = L(1); let i = L(2);
      var st = L(3);
      loop {
        if (st == 0) { pl[p].psp[i].state = -1; ret(0); break; }
        pl[p].psp[i].state = st;
        pl[p].psp[i].tics = T.states[st].tics;
        if (T.states[st].misc1 != 0) {
          pl[p].psp[i].sx = T.states[st].misc1 << 16u;
          pl[p].psp[i].sy = T.states[st].misc2 << 16u;
        }
        let act = T.states[st].action;
        if (act != 0) { call3(q_PspAct, q_SPsp1, p, i, act); break; }
        st = T.states[st].next;
        if (pl[p].psp[i].tics != 0) { ret(0); break; }
      }
    }
    case q_SPsp1: {
      let p = L(1); let i = L(2);
      let st = pl[p].psp[i].state;
      if (st == -1 || pl[p].psp[i].tics != 0) { ret(0); }
      else { SL(3, T.states[st].next); pc = q_SetPsp; }
    }
    case q_MovePsprites: { SL(2, -1); pc = q_MP1; }
    case q_MP1: {
      let p = L(1); let i = L(2) + 1;
      SL(2, i);
      if (i == 2) {
        pl[p].psp[1].sx = pl[p].psp[0].sx; pl[p].psp[1].sy = pl[p].psp[0].sy;
        ret(0);
      } else {
        let st = pl[p].psp[i].state;
        if (st != -1 && pl[p].psp[i].tics != -1) {
          let t = pl[p].psp[i].tics - 1;
          pl[p].psp[i].tics = t;
          if (t == 0) { call3(q_SetPsp, q_MP1, p, i, T.states[st].next); }
        }
      }
    }
    case q_BringUp: {
      let p = L(1);
      var w_ = pl[p].pendingweapon;
      if (w_ == WP_NOCHANGE) { w_ = pl[p].readyweapon; }
      if (w_ == 7) { S_StartSound(pl[p].mo, sfx_sawup); }
      pl[p].pendingweapon = WP_NOCHANGE;
      pl[p].psp[0].sy = WEAPONBOTTOM;
      SL(2, 0); SL(3, T.weapons[w_].up); pc = q_SetPsp;
    }
    case q_CheckAmmo: {
      let p = L(1); let r = pl[p].readyweapon; let am = T.weapons[r].ammo;
      var cnt = 1;
      if (r == 6) { cnt = 40; } else if (r == 8) { cnt = 2; }
      if (am == AM_NOAMMO || pl[p].ammo[am & 3] >= cnt) { ret(1); }
      else {
        let sw = g.gamemode == GM_SHAREWARE;
        let clip = pl[p].ammo[0]; let shell = pl[p].ammo[1]; let cell = pl[p].ammo[2]; let misl = pl[p].ammo[3];
        var n = 0;
        if (pl[p].weaponowned[5] != 0 && cell > 0 && !sw) { n = 5; }
        else if (pl[p].weaponowned[8] != 0 && shell > 2 && g.gamemode == GM_COMMERCIAL) { n = 8; }
        else if (pl[p].weaponowned[3] != 0 && clip > 0) { n = 3; }
        else if (pl[p].weaponowned[2] != 0 && shell > 0) { n = 2; }
        else if (clip > 0) { n = 1; }
        else if (pl[p].weaponowned[7] != 0) { n = 7; }
        else if (pl[p].weaponowned[4] != 0 && misl > 0) { n = 4; }
        else if (pl[p].weaponowned[6] != 0 && cell > 40 && !sw) { n = 6; }
        pl[p].pendingweapon = n;
        call3(q_SetPsp, q_Ret0, p, 0, T.weapons[r].down);
      }
    }
    case q_FireWeapon: { call1(q_CheckAmmo, q_FW1, L(1)); }
    case q_FW1: { if (rv == 0) { ret(0); } else { call2(q_SetState, q_FW2, pl[L(1)].mo, S_PLAY_ATK1); } }
    case q_FW2: { let p = L(1); call3(q_SetPsp, q_FW3, p, 0, T.weapons[pl[p].readyweapon].atk); }
    case q_FW3: { P_NoiseAlert(pl[L(1)].mo); ret(0); }

    // ---------------------------------------------------------------- psprite actions: 1 player, 2 position, 3 action
    case q_PspAct: {
      let p = L(1); let m = pl[p].mo; let r = pl[p].readyweapon;
      switch L(3) {
        case ACT_A_WeaponReady: {
          if (mo[m].state == S_PLAY_ATK1 || mo[m].state == S_PLAY_ATK2) { call2(q_SetState, q_WR1, m, S_PLAY); }
          else { pc = q_WR1; }
        }
        case ACT_A_ReFire: { pc = q_ReFire; }
        case ACT_A_CheckReload: { pc = q_CheckAmmo; }
        case ACT_A_Lower: {
          let i = L(2);
          let sy = pl[p].psp[i].sy + 6 * FRACUNIT;
          pl[p].psp[i].sy = sy;
          if (sy < WEAPONBOTTOM) { ret(0); }
          else if (pl[p].playerstate == PST_DEAD) { pl[p].psp[i].sy = WEAPONBOTTOM; ret(0); }
          else if (pl[p].health == 0) { SL(2, 0); SL(3, 0); pc = q_SetPsp; }
          else { pl[p].readyweapon = pl[p].pendingweapon; pc = q_BringUp; }
        }
        case ACT_A_Raise: {
          let i = L(2);
          let sy = pl[p].psp[i].sy - 6 * FRACUNIT;
          pl[p].psp[i].sy = sy;
          if (sy > WEAPONTOP) { ret(0); }
          else { pl[p].psp[i].sy = WEAPONTOP; SL(2, 0); SL(3, T.weapons[r].ready); pc = q_SetPsp; }
        }
        case ACT_A_GunFlash: { call2(q_SetState, q_GF1, m, S_PLAY_ATK2); }
        case ACT_A_Light0: { pl[p].extralight = 0; ret(0); }
        case ACT_A_Light1: { pl[p].extralight = 1; ret(0); }
        case ACT_A_Light2: { pl[p].extralight = 2; ret(0); }
        case ACT_A_Punch: {
          var d = (P_Random() % 10 + 1) << 1u;
          if (pl[p].powers[PW_STRENGTH] != 0) { d *= 10; }
          SL(4, d); SL(5, MELEERANGE); pc = q_Melee;
        }
        case ACT_A_Saw: { SL(4, 2 * (P_Random() % 10 + 1)); SL(5, MELEERANGE + 1); pc = q_Melee; }
        case ACT_A_FireMissile: {
          useammo(p, r, 1); call2(q_PlayerMissile, q_Ret0, m, MT_ROCKET);
        }
        case ACT_A_FireBFG: { useammo(p, r, 40); call2(q_PlayerMissile, q_Ret0, m, MT_BFG); }
        case ACT_A_FirePlasma: {
          useammo(p, r, 1);
          call3(q_SetPsp, q_FP1, p, 1, T.weapons[r].flash + (P_Random() & 1));
        }
        // bullets: local 4 = pellets left, 5 = mode (0 pistol/chaingun, 1 shotgun, 2 ssg), 6 = flash state
        case ACT_A_FirePistol: { S_StartSound(m, sfx_pistol); SL(4, 1); SL(5, 0); SL(6, T.weapons[r].flash); call2(q_SetState, q_Gun1, m, S_PLAY_ATK2); }
        case ACT_A_FireShotgun: { S_StartSound(m, sfx_shotgn); SL(4, 7); SL(5, 1); SL(6, T.weapons[r].flash); call2(q_SetState, q_Gun1, m, S_PLAY_ATK2); }
        case ACT_A_FireShotgun2: { S_StartSound(m, sfx_dshtgn); SL(4, 20); SL(5, 2); SL(6, T.weapons[r].flash); call2(q_SetState, q_Gun1, m, S_PLAY_ATK2); }
        case ACT_A_FireCGun: {
          S_StartSound(m, sfx_pistol);
          if (pl[p].ammo[T.weapons[r].ammo & 3] == 0) { ret(0); }
          else {
            SL(4, 1); SL(5, 0); SL(6, T.weapons[r].flash + pl[p].psp[L(2)].state - S_CHAIN1);
            call2(q_SetState, q_Gun1, m, S_PLAY_ATK2);
          }
        }
        case ACT_A_BFGsound: { S_StartSound(m, sfx_bfg); ret(0); }
        case ACT_A_OpenShotgun2: { S_StartSound(m, sfx_dbopn); ret(0); }
        case ACT_A_LoadShotgun2: { S_StartSound(m, sfx_dbload); ret(0); }
        case ACT_A_CloseShotgun2: { S_StartSound(m, sfx_dbcls); pc = q_ReFire; }
        default: { ret(0); }
      }
    }
    case q_WR1: {
      let p = L(1); let i = L(2); let r = pl[p].readyweapon;
      if (r == 7 && pl[p].psp[i].state == S_SAW) { S_StartSound(pl[p].mo, sfx_sawidl); }
      var fire = false;
      if (pl[p].pendingweapon != WP_NOCHANGE || pl[p].health == 0) { SL(2, 0); SL(3, T.weapons[r].down); pc = q_SetPsp; }
      else {
        if ((pl[p].buttons & 1) != 0) {
          if (pl[p].attackdown == 0 || (r != 4 && r != 6)) { pl[p].attackdown = 1; fire = true; }
        } else { pl[p].attackdown = 0; }
        if (fire) { pc = q_FireWeapon; }
        else {
          let a = (128 * g.leveltime) & 8191;
          pl[p].psp[i].sx = FRACUNIT + fixedmul(pl[p].bob, T.finesine[a + 2048]);
          pl[p].psp[i].sy = WEAPONTOP + fixedmul(pl[p].bob, T.finesine[a & 4095]);
          ret(0);
        }
      }
    }
    case q_ReFire: {
      let p = L(1);
      if ((pl[p].buttons & 1) != 0 && pl[p].pendingweapon == WP_NOCHANGE && pl[p].health != 0) { pl[p].refire++; pc = q_FireWeapon; }
      else { pl[p].refire = 0; pc = q_CheckAmmo; }
    }
    case q_GF1: { let p = L(1); SL(2, 1); SL(3, T.weapons[pl[p].readyweapon].flash); pc = q_SetPsp; }
    case q_FP1: { call2(q_PlayerMissile, q_Ret0, pl[L(1)].mo, MT_PLASMA); }
    // fist and chainsaw: 4 damage, 5 range, 6 angle
    case q_Melee: {
      let m = pl[L(1)].mo;
      let a = i32(mo[m].angle) + (P_SubRandom() << 18u);
      SL(6, a);
      call3(q_Aim, q_Mel1, m, a, L(5));
    }
    case q_Mel1: { call5(q_LineAttack, q_Mel2, pl[L(1)].mo, L(6), L(5), rv, L(4)); }
    case q_Mel2: {
      let m = pl[L(1)].mo; let t = g.linetarget; let saw = L(3) == ACT_A_Saw;
      if (t == 0) { if (saw) { S_StartSound(m, sfx_sawful); } }
      else {
        S_StartSound(m, select(sfx_punch, sfx_sawhit, saw));
        let a = p2a(mo[m].x, mo[m].y, mo[t].x, mo[t].y);
        if (!saw) { mo[m].angle = a; }
        else {
          let A20 = ANG90 / 20u; let A21 = ANG90 / 21u;
          let d = a - mo[m].angle;
          if (d > ANG180) {
            if (d < (~A20 + 1u)) { mo[m].angle = a + A21; } else { mo[m].angle -= A20; }
          } else {
            if (d > A20) { mo[m].angle = a - A21; } else { mo[m].angle += A20; }
          }
          mo[m].flags |= MF_JUSTATTACKED;
        }
      }
      ret(0);
    }
    case q_Gun1: {
      let p = L(1);
      useammo(p, pl[p].readyweapon, select(1, 2, L(5) == 2));
      call3(q_SetPsp, q_Gun2, p, 1, L(6));
    }
    case q_Gun2: { SL(7, 0); SL(8, i32(mo[pl[L(1)].mo].angle)); pc = q_Slope; }
    case q_Slope: { call3(q_Aim, q_Slope1, pl[L(1)].mo, L(8), 16 * 64 * FRACUNIT); }
    case q_Slope1: {
      let k = L(7);
      g.bulletslope = rv;
      if (g.linetarget == 0 && k < 2) {
        SL(7, k + 1); SL(8, L(8) + select(1 << 26u, -(2 << 26u), k == 1)); pc = q_Slope;
      } else { pc = q_Gun3; }
    }
    case q_Gun3: {
      let p = L(1); let m = pl[p].mo; let n = L(4); let mode = L(5);
      if (n == 0) { ret(0); }
      else {
        SL(4, n - 1);
        let d = 5 * (P_Random() % 3 + 1);
        var a = i32(mo[m].angle);
        var s = g.bulletslope;
        if (mode != 0 || pl[p].refire != 0) {
          a += P_SubRandom() << select(18u, 19u, mode == 2);
          if (mode == 2) { s += P_SubRandom() << 5u; }
        }
        call5(q_LineAttack, q_Gun3, m, a, MISSILERANGE, s, d);
      }
    }

    // ---------------------------------------------------------------- P_KillMobj(source, target)
    case q_Kill: {
      let s = L(1); let t = L(2);
      let fl0 = mo[t].flags;
      var fl = fl0 & ~(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
      if (mo[t].ty != MT_SKULL) { fl &= ~MF_NOGRAVITY; }
      fl |= MF_CORPSE | MF_DROPOFF;
      mo[t].height = mo[t].height >> 2u;
      let sp_ = select(0, mo[s].player, s != 0); let tp = mo[t].player;
      if (sp_ != 0) {
        if ((fl & MF_COUNTKILL) != 0) { pl[sp_ - 1].killcount++; }
        if (tp != 0) { pl[sp_ - 1].frags[tp - 1]++; }
      } else if (g.netgame == 0 && (fl & MF_COUNTKILL) != 0) { pl[0].killcount++; }
      if (tp != 0) {
        if (s == 0) { pl[tp - 1].frags[tp - 1]++; }
        fl &= ~MF_SOLID;
        pl[tp - 1].playerstate = PST_DEAD;
      }
      mo[t].flags = fl;
      if (tp != 0) { call3(q_SetPsp, q_Kill1, tp - 1, 0, T.weapons[pl[tp - 1].readyweapon].down); } else { pc = q_Kill1; }
    }
    case q_Kill1: {
      let t = L(2); let ty = mo[t].ty;
      if (mo[t].player == g.consoleplayer + 1) { g.automapactive = 0; }
      var st = T.info[ty].deathstate;
      if (mo[t].health < -T.info[ty].spawnhealth && T.info[ty].xdeathstate != 0) { st = T.info[ty].xdeathstate; }
      call2(q_SetState, q_Kill2, t, st);
    }
    case q_Kill2: {
      let t = L(2);
      tics_jitter(t);
      var it = -1;
      switch mo[t].ty {
        case MT_WOLFSS, MT_POSSESSED: { it = MT_CLIP; }
        case MT_SHOTGUY: { it = MT_SHOTGUN; }
        case MT_CHAINGUY: { it = MT_CHAINGUN; }
        default: {}
      }
      if (it == -1) { ret(0); } else { call4(q_SpawnMobj, q_Kill3, mo[t].x, mo[t].y, ONFLOORZ, it); }
    }
    case q_Kill3: { mo[rv].flags |= MF_DROPPED; ret(0); }

    // ---------------------------------------------------------------- P_DamageMobj(target, inflictor, source, damage)
    case q_Damage: {
      let t = L(1); let inf = L(2); let s = L(3);
      var d = L(4);
      let fl = mo[t].flags;
      if ((fl & MF_SHOOTABLE) == 0 || mo[t].health <= 0) { ret(0); }
      else {
        if ((fl & MF_SKULLFLY) != 0) { mo[t].momx = 0; mo[t].momy = 0; mo[t].momz = 0; }
        let p = mo[t].player - 1;
        if (p >= 0 && g.gameskill == 0) { d = d >> 1u; }
        var thrusts = inf != 0 && (fl & MF_NOCLIP) == 0;
        if (thrusts && s != 0) {
          if (mo[s].player != 0) { if (pl[mo[s].player - 1].readyweapon == 7) { thrusts = false; } }
        }
        if (thrusts) {
          var ang = p2a(mo[inf].x, mo[inf].y, mo[t].x, mo[t].y);
          var thrust = d * 8192 * 100 / T.info[mo[t].ty].mass;
          if (d < 40 && d > mo[t].health && mo[t].z - mo[inf].z > 64 * FRACUNIT) {
            if ((P_Random() & 1) != 0) { ang += ANG180; thrust *= 4; }
          }
          mo[t].momx += fixedmul(thrust, fcos(ang)); mo[t].momy += fixedmul(thrust, fsin(ang));
        }
        var immune = false;
        if (p >= 0) {
          if (w.sectors[secof(t)].special == 11 && d >= mo[t].health) { d = mo[t].health - 1; }
          if (d < 1000 && ((pl[p].cheats & CF_GODMODE) != 0 || pl[p].powers[PW_INVULN] != 0)) { immune = true; }
          else {
            if (pl[p].armortype != 0) {
              var saved = select(d / 2, d / 3, pl[p].armortype == 1);
              if (pl[p].armorpoints <= saved) { saved = pl[p].armorpoints; pl[p].armortype = 0; }
              pl[p].armorpoints -= saved;
              d -= saved;
            }
            pl[p].health = max(pl[p].health - d, 0);
            pl[p].attacker = s;
            pl[p].damagecount = min(pl[p].damagecount + d, 100);
          }
        }
        if (immune) { ret(0); }
        else {
          mo[t].health -= d;
          if (mo[t].health <= 0) { SL(1, s); SL(2, t); pc = q_Kill; }
          else {
            let hurt = P_Random() < T.info[mo[t].ty].painchance;
            if (hurt && (mo[t].flags & MF_SKULLFLY) == 0) {
              mo[t].flags |= MF_JUSTHIT;
              call2(q_SetState, q_Dmg1, t, T.info[mo[t].ty].painstate);
            } else { pc = q_Dmg1; }
          }
        }
      }
    }
    case q_Dmg1: {
      let t = L(1); let s = L(3); let ty = mo[t].ty;
      mo[t].reactiontime = 0;
      if ((mo[t].threshold == 0 || ty == MT_VILE) && s != 0 && s != t && mo[s].ty != MT_VILE) {
        mo[t].tgt = s; mo[t].threshold = 100;
        if (mo[t].state == T.info[ty].spawnstate && T.info[ty].seestate != 0) {
          SL(2, T.info[ty].seestate); pc = q_SetState;
        } else { ret(0); }
      } else { ret(0); }
    }

    // ---------------------------------------------------------------- P_TouchSpecialThing(special, toucher)
    case q_Touch: { P_TouchSpecialThing(L(1), L(2)); ret(0); }
    default: {}
  }
}

fn useammo(p: i32, weapon: i32, n: i32) { pl[p].ammo[T.weapons[weapon].ammo & 3] -= n; }

fn P_NoiseAlert(m: i32) {
  // depth-first flood with an explicit stack of (sector, line index, soundblocks)
  g.validcount++;
  let vc = g.validcount;
  var n = 0;
  w.rs[0] = secof(m); w.rs[1] = -1; w.rs[2] = 0;
  loop {
    if (n < 0) { break; }
    let s = w.rs[n]; let i = w.rs[n + 1]; let sb = w.rs[n + 2];
    if (i == -1) {
      if (w.sectors[s].validcount == vc && w.sectors[s].soundtraversed <= sb + 1) { n -= 3; continue; }
      w.sectors[s].validcount = vc; w.sectors[s].soundtraversed = sb + 1; w.sectors[s].soundtarget = m;
      w.rs[n + 1] = 0;
      continue;
    }
    if (i >= w.sectors[s].linecount) { n -= 3; continue; }
    w.rs[n + 1] = i + 1;
    let l = w.seclines[w.sectors[s].firstline + i];
    let fl = w.lines[l].flags;
    if ((fl & ML_TWOSIDED) == 0) { continue; }
    P_LineOpening(l);
    if (g.openrange <= 0) { continue; }
    var o = w.sides[w.lines[l].side0].sector;
    if (o == s) { o = w.sides[w.lines[l].side1].sector; }
    var nb = sb;
    if ((fl & ML_SOUNDBLOCK) != 0) { if (sb != 0) { continue; } nb = 1; }
    n += 3;
    if (n > 8180) { fatal(5, n); break; }
    w.rs[n] = o; w.rs[n + 1] = -1; w.rs[n + 2] = nb;
  }
}

// message ids: 1-based line numbers of data/messages.txt
fn setmsg(p: i32, id: i32) { pl[p].msg = id; pl[p].msgseq++; }

fn P_TouchSpecialThing(s: i32, m: i32) {
  let dz = mo[s].z - mo[m].z;
  if (dz > mo[m].height || dz < -8 * FRACUNIT || mo[m].health <= 0) { return; }
  let p = mo[m].player - 1;
  if (p < 0) { return; }
  let dropped = mo[s].flags & MF_DROPPED;
  // classify first so that each "give" routine is expanded only once
  var snd = sfx_itemup;
  var msg = 0;
  var ok = true;
  var armor = 0; var card = -1; var body = 0; var power = -1;
  var ammo = -1; var num = 0; var weapon = -1; var wdrop = false; var nammo = 1;
  switch mo[s].sprite {
    case SPR_ARM1: { armor = 1; msg = 1; }
    case SPR_ARM2: { armor = 2; msg = 2; }
    case SPR_BON1: { pl[p].health = min(pl[p].health + 1, 200); mo[m].health = pl[p].health; msg = 3; }
    case SPR_BON2: {
      pl[p].armorpoints = min(pl[p].armorpoints + 1, 200);
      if (pl[p].armortype == 0) { pl[p].armortype = 1; }
      msg = 4;
    }
    case SPR_SOUL: { pl[p].health = min(pl[p].health + 100, 200); mo[m].health = pl[p].health; msg = 8; snd = sfx_getpow; }
    case SPR_MEGA: {
      if (g.gamemode != GM_COMMERCIAL) { return; }
      pl[p].health = 200; mo[m].health = 200;
      if (pl[p].armorpoints < 200) { pl[p].armortype = 2; pl[p].armorpoints = 200; }
      msg = 21; snd = sfx_getpow;
    }
    case SPR_BKEY: { card = 0; msg = 9; }
    case SPR_YKEY: { card = 1; msg = 10; }
    case SPR_RKEY: { card = 2; msg = 11; }
    case SPR_BSKU: { card = 3; msg = 12; }
    case SPR_YSKU: { card = 4; msg = 13; }
    case SPR_RSKU: { card = 5; msg = 14; }
    case SPR_STIM: { body = 10; msg = 5; }
    case SPR_MEDI: { body = 25; msg = 7; }
    case SPR_PINV: { power = PW_INVULN; msg = 15; }
    case SPR_PSTR: { power = PW_STRENGTH; msg = 16; body = 100; }
    case SPR_PINS: { power = PW_INVIS; msg = 17; }
    case SPR_SUIT: { power = PW_IRONFEET; msg = 18; }
    case SPR_PMAP: { power = PW_ALLMAP; msg = 19; }
    case SPR_PVIS: { power = PW_INFRARED; msg = 20; }
    case SPR_CLIP: { ammo = 0; num = select(1, 0, dropped != 0); msg = 22; }
    case SPR_AMMO: { ammo = 0; num = 5; msg = 23; }
    case SPR_ROCK: { ammo = 3; num = 1; msg = 24; }
    case SPR_BROK: { ammo = 3; num = 5; msg = 25; }
    case SPR_CELL: { ammo = 2; num = 1; msg = 26; }
    case SPR_CELP: { ammo = 2; num = 5; msg = 27; }
    case SPR_SHEL: { ammo = 1; num = 1; msg = 28; }
    case SPR_SBOX: { ammo = 1; num = 5; msg = 29; }
    case SPR_BPAK: {
      if (pl[p].backpack == 0) {
        for (var i = 0; i < 4; i++) { pl[p].maxammo[i] *= 2; }
        pl[p].backpack = 1;
      }
      ammo = 0; num = 1; nammo = 4; msg = 30;
    }
    case SPR_BFUG: { weapon = 6; msg = 31; }
    case SPR_MGUN: { weapon = 3; msg = 32; wdrop = dropped != 0; }
    case SPR_CSAW: { weapon = 7; msg = 33; }
    case SPR_LAUN: { weapon = 4; msg = 34; }
    case SPR_PLAS: { weapon = 5; msg = 35; }
    case SPR_SHOT: { weapon = 2; msg = 36; wdrop = dropped != 0; }
    case SPR_SGN2: { weapon = 8; msg = 37; wdrop = dropped != 0; }
    default: { fatal(6, mo[s].sprite); return; }
  }
  if (armor != 0) {
    ok = pl[p].armorpoints < armor * 100;
    if (ok) { pl[p].armortype = armor; pl[p].armorpoints = armor * 100; }
  }
  if (card >= 0) {
    if (pl[p].cards[card] == 0) { setmsg(p, msg); pl[p].bonuscount = 6; pl[p].cards[card] = 1; }
    msg = 0;
    if (g.netgame != 0) { return; }
  }
  if (body != 0) {
    ok = pl[p].health < 100;
    if (ok) { pl[p].health = min(pl[p].health + body, 100); mo[m].health = pl[p].health; }
    if (msg == 7 && pl[p].health < 25) { msg = 6; }
  }
  if (power >= 0) {
    snd = sfx_getpow; ok = true;
    switch power {
      case PW_INVULN: { pl[p].powers[power] = 1050; }
      case PW_INVIS: { pl[p].powers[power] = 2100; mo[m].flags |= MF_SHADOW; }
      case PW_INFRARED: { pl[p].powers[power] = 4200; }
      case PW_IRONFEET: { pl[p].powers[power] = 2100; }
      case PW_STRENGTH: { pl[p].powers[power] = 1; if (pl[p].readyweapon != 0) { pl[p].pendingweapon = 0; } }
      default: { ok = pl[p].powers[power] == 0; pl[p].powers[power] = 1; }
    }
  }
  var stays = false; var gavew = false; var newpend = -1;
  if (weapon >= 0) {
    snd = sfx_wpnup;
    ammo = T.weapons[weapon].ammo;
    if (ammo == AM_NOAMMO) { ammo = -1; }
    let owned = pl[p].weaponowned[weapon] != 0;
    stays = g.netgame != 0 && g.deathmatch != 2 && !wdrop;
    if (stays) {
      if (owned) { return; }
      pl[p].bonuscount += 6;
      num = select(2, 5, g.deathmatch != 0);
    } else { num = select(2, 1, wdrop); }
    if (stays) { pl[p].weaponowned[weapon] = 1; newpend = weapon; }
    else { gavew = !owned; }
  }
  if (ammo >= 0) {
    var gave = false;
    for (var k = 0; k < nammo; k++) {
      let a = (ammo + k) & 3;
      let old = pl[p].ammo[a];
      if (old == pl[p].maxammo[a]) { continue; }
      var c = 10;
      if (a == 1) { c = 4; } else if (a == 2) { c = 20; } else if (a == 3) { c = 1; }
      var n = num * c;
      if (num == 0) { n = c / 2; }
      if (g.gameskill == 0 || g.gameskill == 4) { n = n << 1u; }
      pl[p].ammo[a] = min(old + n, pl[p].maxammo[a]);
      gave = true;
      if (old == 0) {
        let r = pl[p].readyweapon;
        if (a == 0) { if (r == 0) { pl[p].pendingweapon = select(1, 3, pl[p].weaponowned[3] != 0); } }
        else if (a == 1) { if (r <= 1 && pl[p].weaponowned[2] != 0) { pl[p].pendingweapon = 2; } }
        else if (a == 2) { if (r <= 1 && pl[p].weaponowned[5] != 0) { pl[p].pendingweapon = 5; } }
        else { if (r == 0 && pl[p].weaponowned[4] != 0) { pl[p].pendingweapon = 4; } }
      }
    }
    if (nammo == 1) { ok = gave; }
  } else if (weapon >= 0) { ok = false; }
  if (weapon >= 0) {
    if (stays) {
      pl[p].pendingweapon = newpend;
      if (p == g.consoleplayer) { S_StartSound(0, sfx_wpnup); }
      return;
    }
    if (gavew) { pl[p].weaponowned[weapon] = 1; pl[p].pendingweapon = weapon; ok = true; }
  }
  if (!ok) { return; }
  if (msg != 0) { setmsg(p, msg); }
  if ((mo[s].flags & MF_COUNTITEM) != 0) { pl[p].itemcount++; }
  P_RemoveMobj(s);
  pl[p].bonuscount += 6;
  if (p == g.consoleplayer) { S_StartSound(0, snd); }
}
