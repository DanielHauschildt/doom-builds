// Chapter 06: monster AI and mobj action functions.
const DI_NODIR = 8;
const FATSPREAD = 0x08000000u;
const TRACEANGLE = 0x0C000000u;
const SKULLSPEED = 20 * FRACUNIT;

const XSPEED = array<i32, 8>(65536, 47000, 0, -47000, -65536, -47000, 0, 47000);
const YSPEED = array<i32, 8>(0, 47000, 65536, 47000, 0, -47000, -65536, -47000);
fn xspeed(d: i32) -> i32 { var t = XSPEED; return t[d & 7]; }
fn yspeed(d: i32) -> i32 { var t = YSPEED; return t[d & 7]; }
fn opposite(d: i32) -> i32 { return select((d + 4) & 7, DI_NODIR, d == DI_NODIR); }

// P_LookForPlayers is a label because it calls P_CheckSight.

fn vm_enemy1() {
  switch pc {
    // ---------------------------------------------------------------- action dispatch (mobj, action)
    case q_Action: {
      let m = L(1);
      switch L(2) {
        case ACT_A_Look: { pc = q_A_Look; }
        case ACT_A_Chase: { pc = q_A_Chase; }
        case ACT_A_Hoof: { S_StartSound(m, sfx_hoof); pc = q_A_Chase; }
        case ACT_A_Metal: { S_StartSound(m, sfx_metal); pc = q_A_Chase; }
        case ACT_A_BabyMetal: { S_StartSound(m, sfx_bspwlk); pc = q_A_Chase; }
        case ACT_A_FaceTarget: { A_FaceTarget(m); ret(0); }
        case ACT_A_Pain: { let s = T.info[mo[m].ty].painsound; if (s != 0) { S_StartSound(m, s); } ret(0); }
        case ACT_A_Fall: { mo[m].flags &= ~MF_SOLID; ret(0); }
        case ACT_A_XScream: { S_StartSound(m, sfx_slop); ret(0); }
        case ACT_A_Scream: {
          var s = T.info[mo[m].ty].deathsound;
          if (s != 0) {
            if (s >= sfx_podth1 && s <= sfx_podth3) { s = sfx_podth1 + P_Random() % 3; }
            else if (s == sfx_bgdth1 || s == sfx_bgdth2) { s = sfx_bgdth1 + P_Random() % 2; }
            S_StartSound(select(m, 0, mo[m].ty == MT_SPIDER || mo[m].ty == MT_CYBORG), s);
          }
          ret(0);
        }
        case ACT_A_PlayerScream: {
          S_StartSound(m, select(sfx_pldeth, sfx_pdiehi, g.gamemode == GM_COMMERCIAL && mo[m].health < -50));
          ret(0);
        }
        case ACT_A_Explode: { call3(q_Radius, q_Ret0, m, mo[m].tgt, 128); }
        case ACT_A_PosAttack, ACT_A_CPosAttack: { pc = q_A_Hitscan; }
        case ACT_A_SPosAttack: { pc = q_A_SPos; }
        case ACT_A_CPosRefire: { SL(3, 40); pc = q_A_Refire; }
        case ACT_A_SpidRefire: { SL(3, 10); pc = q_A_Refire; }
        case ACT_A_BspiAttack: { SL(3, MT_ARACHPLAZ); pc = q_A_FaceMissile; }
        case ACT_A_CyberAttack: { SL(3, MT_ROCKET); pc = q_A_FaceMissile; }
        case ACT_A_TroopAttack, ACT_A_SargAttack, ACT_A_HeadAttack, ACT_A_BruisAttack, ACT_A_SkelFist: { pc = q_A_Melee; }
        case ACT_A_SkelMissile: { pc = q_A_SkelMissile; }
        case ACT_A_SkelWhoosh: { if (mo[m].tgt != 0) { A_FaceTarget(m); S_StartSound(m, sfx_skeswg); } ret(0); }
        case ACT_A_Tracer: { pc = q_A_Tracer; }
        case ACT_A_VileChase: { pc = q_A_VileChase; }
        case ACT_A_VileStart: { S_StartSound(m, sfx_vilatk); ret(0); }
        case ACT_A_VileTarget: { pc = q_A_VileTarget; }
        case ACT_A_VileAttack: { pc = q_A_VileAttack; }
        case ACT_A_StartFire: { S_StartSound(m, sfx_flamst); pc = q_A_Fire; }
        case ACT_A_FireCrackle: { S_StartSound(m, sfx_flame); pc = q_A_Fire; }
        case ACT_A_Fire: { pc = q_A_Fire; }
        case ACT_A_FatRaise: { A_FaceTarget(m); S_StartSound(m, sfx_manatk); ret(0); }
        case ACT_A_FatAttack1, ACT_A_FatAttack2, ACT_A_FatAttack3: { pc = q_A_Fat; }
        case ACT_A_SkullAttack: { A_SkullAttack(m); ret(0); }
        case ACT_A_PainAttack: {
          if (mo[m].tgt == 0) { ret(0); }
          else { A_FaceTarget(m); call2(q_PainShoot, q_Ret0, m, i32(mo[m].angle)); }
        }
        case ACT_A_PainDie: { mo[m].flags &= ~MF_SOLID; SL(3, 1); pc = q_A_PainDie; }
        case ACT_A_KeenDie: { pc = q_A_KeenDie; }
        case ACT_A_BossDeath: { pc = q_A_BossDeath; }
        case ACT_A_BrainAwake: {
          var n = 0;
          var t = th[0].next;
          loop {
            if (t == 0) { break; }
            if (th[t].func == FN_MOBJ) { if (mo[t].ty == MT_BOSSTARGET && n < 64) { g.braintargets[n] = t; n++; } }
            t = th[t].next;
          }
          g.numbraintargets = n; g.braintargeton = 0;
          S_StartSound(0, sfx_bossit); ret(0);
        }
        case ACT_A_BrainPain: { S_StartSound(0, sfx_bospn); ret(0); }
        case ACT_A_BrainScream: { SL(3, mo[m].x - 196 * FRACUNIT); pc = q_A_BrainScream; }
        case ACT_A_BrainExplode: {
          let x = mo[m].x + P_SubRandom() * 2048;
          SL(4, 1);
          let z = 128 + P_Random() * 2 * FRACUNIT;
          call4(q_SpawnMobj, q_BrainRocket, x, mo[m].y, z, MT_ROCKET);
        }
        case ACT_A_BrainDie: { G_ExitLevel(); ret(0); }
        case ACT_A_BrainSpit: { pc = q_A_BrainSpit; }
        case ACT_A_SpawnSound: { S_StartSound(m, sfx_boscub); pc = q_A_SpawnFly; }
        case ACT_A_SpawnFly: { pc = q_A_SpawnFly; }
        case ACT_A_BFGSpray: { SL(3, 0); pc = q_A_BFGSpray; }
        default: { ret(0); }
      }
    }

    // ---------------------------------------------------------------- P_LookForPlayers(actor, allaround); locals 3 c, 4 stop
    case q_LookPlayers: { SL(3, 0); SL(4, (mo[L(1)].lastlook - 1) & 3); pc = q_LP_Loop; }
    case q_LP_Loop: {
      let m = L(1);
      loop {
        let k = mo[m].lastlook;
        if (g.playeringame[k] != 0) {
          let c = L(3); SL(3, c + 1);
          if (c == 2 || k == L(4)) { ret(0); break; }
          if (pl[k].health > 0) { call2(q_Sight, q_LP_Seen, m, pl[k].mo); break; }
        }
        mo[m].lastlook = (k + 1) & 3;
      }
    }
    case q_LP_Seen: {
      let m = L(1); let t = pl[mo[m].lastlook].mo;
      var ok = rv != 0;
      if (ok && L(2) == 0) {
        let an = p2a(mo[m].x, mo[m].y, mo[t].x, mo[t].y) - mo[m].angle;
        if (an > ANG90 && an < ANG270) {
          if (aproxdist(mo[t].x - mo[m].x, mo[t].y - mo[m].y) > MELEERANGE) { ok = false; }
        }
      }
      if (ok) { mo[m].tgt = t; ret(1); }
      else { mo[m].lastlook = (mo[m].lastlook + 1) & 3; pc = q_LP_Loop; }
    }

    // ---------------------------------------------------------------- A_Look
    case q_A_Look: {
      let m = L(1);
      mo[m].threshold = 0;
      let t = w.sectors[secof(m)].soundtarget;
      if (t != 0 && (mo[t].flags & MF_SHOOTABLE) != 0) {
        mo[m].tgt = t;
        if ((mo[m].flags & MF_AMBUSH) != 0) { call2(q_Sight, q_Look1, m, t); } else { pc = q_SeeYou; }
      } else { call2(q_LookPlayers, q_Look2, m, 0); }
    }
    case q_Look1: { if (rv != 0) { pc = q_SeeYou; } else { call2(q_LookPlayers, q_Look2, L(1), 0); } }
    case q_Look2: { if (rv != 0) { pc = q_SeeYou; } else { ret(0); } }
    case q_SeeYou: {
      let m = L(1); let ty = mo[m].ty;
      var s = T.info[ty].seesound;
      if (s != 0) {
        if (s >= sfx_posit1 && s <= sfx_posit3) { s = sfx_posit1 + P_Random() % 3; }
        else if (s == sfx_bgsit1 || s == sfx_bgsit2) { s = sfx_bgsit1 + P_Random() % 2; }
        S_StartSound(select(m, 0, ty == MT_SPIDER || ty == MT_CYBORG), s);
      }
      SL(2, T.info[ty].seestate); pc = q_SetState;
    }

    // ---------------------------------------------------------------- P_CheckMeleeRange(actor)
    case q_MeleeRange: {
      let m = L(1); let t = mo[m].tgt;
      if (t == 0) { ret(0); }
      else if (aproxdist(mo[t].x - mo[m].x, mo[t].y - mo[m].y) >= MELEERANGE - 20 * FRACUNIT + T.info[mo[t].ty].radius) { ret(0); }
      else { SL(2, t); pc = q_Sight; }
    }
    // ---------------------------------------------------------------- P_CheckMissileRange(actor)
    case q_MissileRange: { call2(q_Sight, q_MR1, L(1), mo[L(1)].tgt); }
    case q_MR1: {
      let m = L(1); let t = mo[m].tgt; let ty = mo[m].ty;
      if (rv == 0) { ret(0); }
      else if ((mo[m].flags & MF_JUSTHIT) != 0) { mo[m].flags &= ~MF_JUSTHIT; ret(1); }
      else if (mo[m].reactiontime != 0) { ret(0); }
      else {
        var d = aproxdist(mo[m].x - mo[t].x, mo[m].y - mo[t].y) - 64 * FRACUNIT;
        if (T.info[ty].meleestate == 0) { d -= 128 * FRACUNIT; }
        d = d >> 16u;
        if ((ty == MT_VILE && d > 14 * 64) || (ty == MT_UNDEAD && d < 196)) { ret(0); }
        else {
          if (ty == MT_UNDEAD || ty == MT_CYBORG || ty == MT_SPIDER || ty == MT_SKULL) { d = d >> 1u; }
          if (d > 200) { d = 200; }
          if (ty == MT_CYBORG && d > 160) { d = 160; }
          if (P_Random() < d) { ret(0); } else { ret(1); }
        }
      }
    }

    // ---------------------------------------------------------------- P_Move(actor) -> bool; local 2 good
    case q_Move: {
      let m = L(1); let d = mo[m].movedir;
      if (d == DI_NODIR) { ret(0); }
      else {
        let s = T.info[mo[m].ty].speed;
        call3(q_TryMove, q_Move1, m, mo[m].x + s * xspeed(d), mo[m].y + s * yspeed(d));
      }
    }
    case q_Move1: {
      let m = L(1);
      if (rv != 0) {
        mo[m].flags &= ~MF_INFLOAT;
        if ((mo[m].flags & MF_FLOAT) == 0) { mo[m].z = mo[m].floorz; }
        ret(1);
      } else if ((mo[m].flags & MF_FLOAT) != 0 && g.floatok != 0) {
        mo[m].z += select(-4 * FRACUNIT, 4 * FRACUNIT, mo[m].z < g.tmfloorz);
        mo[m].flags |= MF_INFLOAT;
        ret(1);
      } else if (g.numspechit == 0) { ret(0); }
      else { mo[m].movedir = DI_NODIR; SL(2, 0); rv = 0; pc = q_Move2; }
    }
    case q_Move2: {
      if (rv != 0) { SL(2, 1); }
      let old = g.numspechit;
      g.numspechit = old - 1;
      if (old == 0) { ret(L(2)); } else { call3(q_UseLine, q_Move2, L(1), g.spechit[old - 1], 0); }
    }
    // P_TryWalk(actor)
    case q_TryWalk: { call1(q_Move, q_TW1, L(1)); }
    case q_TW1: { if (rv == 0) { ret(0); } else { mo[L(1)].movecount = P_Random() & 15; ret(1); } }

    // ---------------------------------------------------------------- P_NewChaseDir(actor)
    // locals 2 olddir, 3 turnaround, 4 d1, 5 d2, 6 dx, 7 dy, 8 tdir, 9 step
    case q_NewChaseDir: {
      let m = L(1); let t = mo[m].tgt;
      let od = mo[m].movedir; let ta = opposite(od);
      SL(2, od); SL(3, ta);
      let dx = mo[t].x - mo[m].x; let dy = mo[t].y - mo[m].y;
      SL(6, dx); SL(7, dy);
      var d1 = DI_NODIR; var d2 = DI_NODIR;
      if (dx > 10 * FRACUNIT) { d1 = 0; } else if (dx < -10 * FRACUNIT) { d1 = 4; }
      if (dy < -10 * FRACUNIT) { d2 = 6; } else if (dy > 10 * FRACUNIT) { d2 = 2; }
      SL(4, d1); SL(5, d2);
      rv = 0; pc = q_NC1;
      if (d1 != DI_NODIR && d2 != DI_NODIR) {
        let nd = select(select(3, 1, dx > 0), select(5, 7, dx > 0), dy < 0);
        mo[m].movedir = nd;
        if (nd != ta) { call1(q_TryWalk, q_NC1, m); }
      }
    }
    case q_NC1: {
      let m = L(1);
      if (rv != 0) { ret(0); }
      else {
        var d1 = L(4); var d2 = L(5); let ta = L(3);
        if (P_Random() > 200 || abs(L(7)) > abs(L(6))) { let t = d1; d1 = d2; d2 = t; }
        if (d1 == ta) { d1 = DI_NODIR; }
        if (d2 == ta) { d2 = DI_NODIR; }
        SL(5, d2);
        pc = q_NC2; rv = 0;
        if (d1 != DI_NODIR) { mo[m].movedir = d1; call1(q_TryWalk, q_NC2, m); }
      }
    }
    case q_NC2: {
      let m = L(1);
      if (rv != 0) { ret(0); }
      else { pc = q_NC3; if (L(5) != DI_NODIR) { mo[m].movedir = L(5); call1(q_TryWalk, q_NC3, m); } }
    }
    case q_NC3: {
      let m = L(1);
      if (rv != 0) { ret(0); }
      else { pc = q_NC4; if (L(2) != DI_NODIR) { mo[m].movedir = L(2); call1(q_TryWalk, q_NC4, m); } }
    }
    case q_NC4: {
      if (rv != 0) { ret(0); }
      else {
        if ((P_Random() & 1) != 0) { SL(8, -1); SL(9, 1); } else { SL(8, 8); SL(9, -1); }
        pc = q_NC5; rv = 0;
      }
    }
    case q_NC5: {
      let m = L(1);
      if (rv != 0) { ret(0); }
      else {
        var d = L(8) + L(9);
        if (d == L(3)) { d += L(9); }
        SL(8, d);
        if (d < 0 || d > 7) {
          if (L(3) != DI_NODIR) { mo[m].movedir = L(3); call1(q_TryWalk, q_NC6, m); }
          else { mo[m].movedir = DI_NODIR; ret(0); }
        } else { mo[m].movedir = d; call1(q_TryWalk, q_NC5, m); }
      }
    }
    case q_NC6: { if (rv == 0) { mo[L(1)].movedir = DI_NODIR; } ret(0); }

    // ---------------------------------------------------------------- A_Chase
    case q_A_Chase: {
      let m = L(1); let ty = mo[m].ty;
      if (mo[m].reactiontime != 0) { mo[m].reactiontime--; }
      let t = mo[m].tgt;
      if (mo[m].threshold != 0) {
        if (t == 0 || mo[t].health <= 0) { mo[m].threshold = 0; } else { mo[m].threshold--; }
      }
      if (mo[m].movedir < 8) {
        let a = mo[m].angle & 0xE0000000u;
        let d = i32(a - (u32(mo[m].movedir) << 29u));
        mo[m].angle = a;
        if (d > 0) { mo[m].angle = a - ANG45; } else if (d < 0) { mo[m].angle = a + ANG45; }
      }
      if (t == 0 || (mo[t].flags & MF_SHOOTABLE) == 0) { call2(q_LookPlayers, q_Ch_Look, m, 1); }
      else if ((mo[m].flags & MF_JUSTATTACKED) != 0) {
        mo[m].flags &= ~MF_JUSTATTACKED;
        if (g.gameskill != 4 && g.fastparm == 0) { pc = q_NewChaseDir; } else { ret(0); }
      } else if (T.info[ty].meleestate != 0) { call1(q_MeleeRange, q_Ch_Melee, m); }
      else { pc = q_Ch_Missile; }
    }
    case q_Ch_Look: {
      if (rv != 0) { ret(0); } else { SL(2, T.info[mo[L(1)].ty].spawnstate); pc = q_SetState; }
    }
    case q_Ch_Melee: {
      let m = L(1); let ty = mo[m].ty;
      if (rv != 0) {
        if (T.info[ty].attacksound != 0) { S_StartSound(m, T.info[ty].attacksound); }
        SL(2, T.info[ty].meleestate); pc = q_SetState;
      } else { pc = q_Ch_Missile; }
    }
    case q_Ch_Missile: {
      let m = L(1);
      pc = q_Ch_NoMissile;
      if (T.info[mo[m].ty].missilestate != 0) {
        if (!(g.gameskill < 4 && g.fastparm == 0 && mo[m].movecount != 0)) { call1(q_MissileRange, q_Ch_Missile2, m); }
      }
    }
    case q_Ch_Missile2: {
      let m = L(1);
      if (rv != 0) { call2(q_SetState, q_Ch_Missile3, m, T.info[mo[m].ty].missilestate); } else { pc = q_Ch_NoMissile; }
    }
    case q_Ch_Missile3: { mo[L(1)].flags |= MF_JUSTATTACKED; ret(0); }
    case q_Ch_NoMissile: {
      let m = L(1);
      if (g.netgame != 0 && mo[m].threshold == 0) { call2(q_Sight, q_Ch_Net1, m, mo[m].tgt); } else { pc = q_Ch_Walk; }
    }
    case q_Ch_Net1: { if (rv == 0) { call2(q_LookPlayers, q_Ch_Net2, L(1), 1); } else { pc = q_Ch_Walk; } }
    case q_Ch_Net2: { if (rv != 0) { ret(0); } else { pc = q_Ch_Walk; } }
    case q_Ch_Walk: {
      let m = L(1);
      mo[m].movecount--;
      if (mo[m].movecount < 0) { call1(q_NewChaseDir, q_Ch_Sound, m); } else { call1(q_Move, q_Ch_Walk2, m); }
    }
    case q_Ch_Walk2: { if (rv == 0) { call1(q_NewChaseDir, q_Ch_Sound, L(1)); } else { pc = q_Ch_Sound; } }
    case q_Ch_Sound: {
      let m = L(1); let s = T.info[mo[m].ty].activesound;
      if (s != 0) { if (P_Random() < 3) { S_StartSound(m, s); } }
      ret(0);
    }
    default: {}
  }
}

fn A_FaceTarget(m: i32) {
  let t = mo[m].tgt;
  if (t != 0) {
    mo[m].flags &= ~MF_AMBUSH;
    var a = p2a(mo[m].x, mo[m].y, mo[t].x, mo[t].y);
    if ((mo[t].flags & MF_SHADOW) != 0) { a += u32(P_SubRandom() << 21u); }
    mo[m].angle = a;
  }
}

fn A_SkullAttack(m: i32) {
  let t = mo[m].tgt;
  if (t != 0) {
    mo[m].flags |= MF_SKULLFLY;
    S_StartSound(m, T.info[mo[m].ty].attacksound);
    A_FaceTarget(m);
    let a = mo[m].angle;
    mo[m].momx = fixedmul(SKULLSPEED, fcos(a)); mo[m].momy = fixedmul(SKULLSPEED, fsin(a));
    let d = max(aproxdist(mo[t].x - mo[m].x, mo[t].y - mo[m].y) / SKULLSPEED, 1);
    mo[m].momz = (mo[t].z + (mo[t].height >> 1u) - mo[m].z) / d;
  }
}

fn G_ExitLevel() { g.secretexit = 0; g.gameaction = GA_COMPLETED; }
fn G_SecretExitLevel() {
  g.secretexit = b2i(g.gamemode != GM_COMMERCIAL || T.has_map31 != 0);
  g.gameaction = GA_COMPLETED;
}

fn remom(m: i32, a: u32) {
  let an = mo[m].angle + a;
  mo[m].angle = an;
  let s = T.info[mo[m].ty].speed;
  mo[m].momx = fixedmul(s, fcos(an)); mo[m].momy = fixedmul(s, fsin(an));
}

fn vm_enemy2() {
  switch pc {
    // ---------------------------------------------------------------- A_PosAttack / A_CPosAttack; locals 3 angle, 4 slope, 5 count
    case q_A_Hitscan: {
      let m = L(1);
      if (mo[m].tgt == 0) { ret(0); }
      else {
        let cpos = L(2) == ACT_A_CPosAttack;
        if (cpos) { S_StartSound(m, sfx_shotgn); }
        A_FaceTarget(m);
        SL(3, i32(mo[m].angle)); SL(5, 1);
        call3(q_Aim, select(q_HS_Pistol, q_HS_Aimed, cpos), m, i32(mo[m].angle), MISSILERANGE);
      }
    }
    case q_HS_Pistol: { S_StartSound(L(1), sfx_pistol); pc = q_HS_Aimed; }
    case q_A_SPos: {
      let m = L(1);
      if (mo[m].tgt == 0) { ret(0); }
      else {
        S_StartSound(m, sfx_shotgn);
        A_FaceTarget(m);
        SL(3, i32(mo[m].angle)); SL(5, 3);
        call3(q_Aim, q_HS_Aimed, m, i32(mo[m].angle), MISSILERANGE);
      }
    }
    case q_HS_Aimed: { SL(4, rv); pc = q_HS_Shot; }
    case q_HS_Shot: {
      let n = L(5);
      if (n == 0) { ret(0); }
      else {
        SL(5, n - 1);
        let a = L(3) + (P_SubRandom() << 20u);
        let d = (P_Random() % 5 + 1) * 3;
        call5(q_LineAttack, q_HS_Shot, L(1), a, MISSILERANGE, L(4), d);
      }
    }
    // ---------------------------------------------------------------- A_CPosRefire / A_SpidRefire (local 3 = threshold)
    case q_A_Refire: {
      let m = L(1);
      A_FaceTarget(m);
      if (P_Random() < L(3)) { ret(0); }
      else {
        let t = mo[m].tgt;
        if (t == 0 || mo[t].health <= 0) { rv = 0; pc = q_Refire1; } else { call2(q_Sight, q_Refire1, m, t); }
      }
    }
    case q_Refire1: {
      if (rv != 0) { ret(0); } else { SL(2, T.info[mo[L(1)].ty].seestate); pc = q_SetState; }
    }
    // ---------------------------------------------------------------- missile-only attacks (local 3 = type)
    case q_A_FaceMissile: {
      let m = L(1);
      if (mo[m].tgt == 0) { ret(0); }
      else { A_FaceTarget(m); call3(q_SpawnMissile, q_Ret0, m, mo[m].tgt, L(3)); }
    }
    // ---------------------------------------------------------------- melee attacks, optionally falling back to a missile
    case q_A_Melee: {
      let m = L(1);
      if (mo[m].tgt == 0) { ret(0); }
      else {
        if (L(2) != ACT_A_BruisAttack) { A_FaceTarget(m); }
        call1(q_MeleeRange, q_Melee1, m);
      }
    }
    case q_Melee1: {
      let m = L(1); let a = L(2);
      if (rv != 0) {
        var d = 0;
        if (a == ACT_A_TroopAttack) { S_StartSound(m, sfx_claw); d = (P_Random() % 8 + 1) * 3; }
        else if (a == ACT_A_SargAttack) { d = (P_Random() % 10 + 1) * 4; }
        else if (a == ACT_A_HeadAttack) { d = (P_Random() % 6 + 1) * 10; }
        else if (a == ACT_A_BruisAttack) { S_StartSound(m, sfx_claw); d = (P_Random() % 8 + 1) * 10; }
        else { d = (P_Random() % 10 + 1) * 6; S_StartSound(m, sfx_skepch); }
        call4(q_Damage, q_Ret0, mo[m].tgt, m, m, d);
      } else {
        var ty = -1;
        if (a == ACT_A_TroopAttack) { ty = MT_TROOPSHOT; }
        else if (a == ACT_A_HeadAttack) { ty = MT_HEADSHOT; }
        else if (a == ACT_A_BruisAttack) { ty = MT_BRUISERSHOT; }
        if (ty == -1) { ret(0); } else { call3(q_SpawnMissile, q_Ret0, m, mo[m].tgt, ty); }
      }
    }
    // ---------------------------------------------------------------- revenant
    case q_A_SkelMissile: {
      let m = L(1);
      if (mo[m].tgt == 0) { ret(0); }
      else {
        A_FaceTarget(m);
        mo[m].z += 16 * FRACUNIT;
        call3(q_SpawnMissile, q_SkM1, m, mo[m].tgt, MT_TRACER);
      }
    }
    case q_SkM1: {
      let m = L(1); let n = rv;
      mo[m].z -= 16 * FRACUNIT;
      mo[n].x += mo[n].momx; mo[n].y += mo[n].momy;
      mo[n].tracer = mo[m].tgt;
      ret(0);
    }
    case q_A_Tracer: {
      let m = L(1);
      if ((g.gametic & 3) != 0) { ret(0); }
      else { call3(q_Puff, q_Tr1, mo[m].x, mo[m].y, mo[m].z); }
    }
    case q_Tr1: {
      let m = L(1);
      call4(q_SpawnMobj, q_Tr2, mo[m].x - mo[m].momx, mo[m].y - mo[m].momy, mo[m].z, MT_SMOKE);
    }
    case q_Tr2: {
      let m = L(1); let s = rv;
      mo[s].momz = FRACUNIT;
      tics_jitter(s);
      let d = mo[m].tracer;
      if (d != 0 && mo[d].health > 0) {
        let exact = p2a(mo[m].x, mo[m].y, mo[d].x, mo[d].y);
        var a = mo[m].angle;
        if (exact != a) {
          if (exact - a > 0x80000000u) {
            a -= TRACEANGLE;
            if (exact - a < 0x80000000u) { a = exact; }
          } else {
            a += TRACEANGLE;
            if (exact - a > 0x80000000u) { a = exact; }
          }
        }
        mo[m].angle = a;
        let sp_ = T.info[mo[m].ty].speed;
        mo[m].momx = fixedmul(sp_, fcos(a)); mo[m].momy = fixedmul(sp_, fsin(a));
        let dist = max(aproxdist(mo[d].x - mo[m].x, mo[d].y - mo[m].y) / sp_, 1);
        let slope = (mo[d].z + 40 * FRACUNIT - mo[m].z) / dist;
        mo[m].momz += select(FRACUNIT / 8, -FRACUNIT / 8, slope < mo[m].momz);
      }
      ret(0);
    }
    // ---------------------------------------------------------------- arch-vile; locals 4 bx, 5 by, 6 cur, 7 xh, 8 yl, 9 yh
    case q_A_VileChase: {
      let m = L(1); let d = mo[m].movedir;
      if (d == DI_NODIR) { pc = q_A_Chase; }
      else {
        let s = T.info[mo[m].ty].speed;
        g.vilex = mo[m].x + s * xspeed(d); g.viley = mo[m].y + s * yspeed(d);
        let xl = (g.vilex - g.bmaporgx - 2 * MAXRADIUS) >> 23u;
        let yl = (g.viley - g.bmaporgy - 2 * MAXRADIUS) >> 23u;
        SL(4, xl); SL(5, yl); SL(8, yl);
        SL(7, (g.vilex - g.bmaporgx + 2 * MAXRADIUS) >> 23u);
        SL(9, (g.viley - g.bmaporgy + 2 * MAXRADIUS) >> 23u);
        SL(6, blockhead(xl, yl));
        pc = q_VC_Loop;
      }
    }
    case q_VC_Loop: {
      var bx = L(4); var by = L(5); var c = L(6);
      loop {
        if (c == 0) {
          by++;
          if (by > L(9)) { by = L(8); bx++; }
          if (bx > L(7)) { pc = q_A_Chase; break; }
          c = blockhead(bx, by);
        } else {
          let ty = mo[c].ty;
          if ((mo[c].flags & MF_CORPSE) != 0 && mo[c].tics == -1 && T.info[ty].raisestate != 0) {
            let md = T.info[ty].radius + T.info[MT_VILE].radius;
            if (abs(mo[c].x - g.vilex) <= md && abs(mo[c].y - g.viley) <= md) {
              mo[c].momx = 0; mo[c].momy = 0;
              mo[c].height = mo[c].height << 2u;
              SL(4, bx); SL(5, by); SL(6, c);
              call3(q_CheckPos, q_VC1, c, mo[c].x, mo[c].y);
              break;
            }
          }
          c = mo[c].bnext;
        }
      }
    }
    case q_VC1: {
      let m = L(1); let c = L(6);
      mo[c].height = mo[c].height >> 2u;
      if (rv == 0) { SL(6, mo[c].bnext); pc = q_VC_Loop; }
      else {
        let t = mo[m].tgt;
        mo[m].tgt = c;
        A_FaceTarget(m);
        mo[m].tgt = t;
        call2(q_SetState, q_VC2, m, S_VILE_HEAL1);
      }
    }
    case q_VC2: {
      let c = L(6);
      S_StartSound(c, sfx_slop);
      call2(q_SetState, q_VC3, c, T.info[mo[c].ty].raisestate);
    }
    case q_VC3: {
      let c = L(6); let ty = mo[c].ty;
      mo[c].height = mo[c].height << 2u;
      mo[c].flags = T.info[ty].flags; mo[c].health = T.info[ty].spawnhealth;
      mo[c].tgt = 0;
      ret(0);
    }
    case q_A_VileTarget: {
      let m = L(1); let t = mo[m].tgt;
      if (t == 0) { ret(0); }
      else { A_FaceTarget(m); call4(q_SpawnMobj, q_VT1, mo[t].x, mo[t].x, mo[t].z, MT_FIRE); }
    }
    case q_VT1: {
      let m = L(1); let f = rv;
      mo[m].tracer = f; mo[f].tgt = m; mo[f].tracer = mo[m].tgt;
      SL(1, f); pc = q_A_Fire;
    }
    case q_A_Fire: {
      let m = L(1);
      if (mo[m].tracer == 0) { ret(0); } else { call2(q_Sight, q_Fire1, mo[m].tgt, mo[m].tracer); }
    }
    case q_Fire1: {
      let m = L(1); let d = mo[m].tracer;
      if (rv != 0) {
        P_UnsetThingPosition(m);
        let a = mo[d].angle;
        mo[m].x = mo[d].x + fixedmul(24 * FRACUNIT, fcos(a));
        mo[m].y = mo[d].y + fixedmul(24 * FRACUNIT, fsin(a));
        mo[m].z = mo[d].z;
        P_SetThingPositionSS(m, R_PointInSubsector(mo[m].x, mo[m].y));
      }
      ret(0);
    }
    case q_A_VileAttack: {
      let m = L(1);
      if (mo[m].tgt == 0) { ret(0); }
      else { A_FaceTarget(m); call2(q_Sight, q_VA1, m, mo[m].tgt); }
    }
    case q_VA1: {
      let m = L(1);
      if (rv == 0) { ret(0); }
      else { S_StartSound(m, sfx_barexp); call4(q_Damage, q_VA2, mo[m].tgt, m, m, 20); }
    }
    case q_VA2: {
      let m = L(1); let t = mo[m].tgt; let a = mo[m].angle; let f = mo[m].tracer;
      mo[t].momz = 1000 * FRACUNIT / T.info[mo[t].ty].mass;
      if (f == 0) { ret(0); }
      else {
        mo[f].x = mo[t].x - fixedmul(24 * FRACUNIT, fcos(a));
        mo[f].y = mo[t].y - fixedmul(24 * FRACUNIT, fsin(a));
        call3(q_Radius, q_Ret0, f, m, 70);
      }
    }
    // ---------------------------------------------------------------- mancubus
    case q_A_Fat: {
      let m = L(1); let a = L(2);
      A_FaceTarget(m);
      if (a == ACT_A_FatAttack1) { mo[m].angle += FATSPREAD; }
      else if (a == ACT_A_FatAttack2) { mo[m].angle -= FATSPREAD; }
      call3(q_SpawnMissile, q_Fat1, m, mo[m].tgt, MT_FATSHOT);
    }
    case q_Fat1: {
      let m = L(1);
      if (L(2) == ACT_A_FatAttack3) { remom(rv, ~(FATSPREAD / 2u) + 1u); }
      call3(q_SpawnMissile, q_Fat2, m, mo[m].tgt, MT_FATSHOT);
    }
    case q_Fat2: {
      let a = L(2);
      var d = FATSPREAD;
      if (a == ACT_A_FatAttack2) { d = ~(FATSPREAD * 2u) + 1u; } else if (a == ACT_A_FatAttack3) { d = FATSPREAD / 2u; }
      remom(rv, d);
      ret(0);
    }
    // ---------------------------------------------------------------- pain elemental: A_PainShootSkull(actor, angle)
    case q_A_PainDie: {
      let k = L(3);
      if (k > 3) { ret(0); }
      else { SL(3, k + 1); call2(q_PainShoot, q_A_PainDie, L(1), i32(mo[L(1)].angle + ANG90 * u32(k))); }
    }
    case q_PainShoot: {
      let m = L(1); let a = u32(L(2));
      var n = 0;
      var t = th[0].next;
      loop {
        if (t == 0) { break; }
        if (th[t].func == FN_MOBJ) { if (mo[t].ty == MT_SKULL) { n++; } }
        t = th[t].next;
      }
      if (n > 20) { ret(0); }
      else {
        let pre = 4 * FRACUNIT + 3 * (T.info[mo[m].ty].radius + T.info[MT_SKULL].radius) / 2;
        call4(q_SpawnMobj, q_PS1, mo[m].x + fixedmul(pre, fcos(a)), mo[m].y + fixedmul(pre, fsin(a)), mo[m].z + 8 * FRACUNIT, MT_SKULL);
      }
    }
    case q_PS1: { let n = rv; SL(3, n); call3(q_TryMove, q_PS2, n, mo[n].x, mo[n].y); }
    case q_PS2: {
      let m = L(1); let n = L(3);
      if (rv == 0) { call4(q_Damage, q_Ret0, n, m, m, 10000); }
      else { mo[n].tgt = mo[m].tgt; A_SkullAttack(n); ret(0); }
    }
    // ---------------------------------------------------------------- boss deaths
    case q_A_KeenDie: {
      let m = L(1);
      mo[m].flags &= ~MF_SOLID;
      if (others_alive(m)) { ret(0); } else { call3(q_EvDoor, q_Ret0, -1, 666, VD_OPEN); }
    }
    case q_A_BossDeath: {
      let m = L(1); let ty = mo[m].ty; let e = g.gameepisode; let map = g.gamemap;
      var ok = false;
      if (g.gamemode == GM_COMMERCIAL) { ok = map == 7 && (ty == MT_FATSO || ty == MT_BABY); }
      else if (g.gameversion < EXE_ULTIMATE) { ok = map == 8 && !(ty == MT_BRUISER && e != 1); }
      else if (e == 1) { ok = map == 8 && ty == MT_BRUISER; }
      else if (e == 2) { ok = map == 8 && ty == MT_CYBORG; }
      else if (e == 3) { ok = map == 8 && ty == MT_SPIDER; }
      else if (e == 4) { ok = (map == 6 && ty == MT_CYBORG) || (map == 8 && ty == MT_SPIDER); }
      else { ok = map == 8; }
      if (ok) {
        var alive = false;
        for (var i = 0; i < 4; i++) { if (g.playeringame[i] != 0 && pl[i].health > 0) { alive = true; } }
        ok = alive && !others_alive(m);
      }
      if (!ok) { ret(0); }
      else if (g.gamemode == GM_COMMERCIAL) {
        if (ty == MT_FATSO) { call3(q_EvFloor, q_Ret0, -1, 666, FL_LOWERTOLOWEST); }
        else { call3(q_EvFloor, q_Ret0, -1, 667, FL_RAISETOTEXTURE); }
      }
      else if (e == 1 || (e == 4 && map == 8)) { call3(q_EvFloor, q_Ret0, -1, 666, FL_LOWERTOLOWEST); }
      else if (e == 4 && map == 6) { call3(q_EvDoor, q_Ret0, -1, 666, VD_BLAZEOPEN); }
      else { G_ExitLevel(); ret(0); }
    }
    // ---------------------------------------------------------------- icon of sin; local 3 x, 4 single
    case q_A_BrainScream: {
      let m = L(1); let x = L(3);
      if (x < mo[m].x + 320 * FRACUNIT) {
        SL(4, 0); SL(3, x + 8 * FRACUNIT);
        let z = 128 + P_Random() * 2 * FRACUNIT;
        call4(q_SpawnMobj, q_BrainRocket, x, mo[m].y - 320 * FRACUNIT, z, MT_ROCKET);
      } else { S_StartSound(0, sfx_bosdth); ret(0); }
    }
    case q_BrainRocket: {
      let t = rv; SL(5, t);
      mo[t].momz = P_Random() * 512;
      call2(q_SetState, q_BrainRocket2, t, S_BRAINEXPLODE1);
    }
    case q_BrainRocket2: {
      let t = L(5);
      mo[t].tics = max(mo[t].tics - (P_Random() & 7), 1);
      if (L(4) != 0) { ret(0); } else { pc = q_A_BrainScream; }
    }
    case q_A_BrainSpit: {
      g.brain_easy ^= 1;
      if ((g.gameskill <= 1 && g.brain_easy == 0) || g.numbraintargets == 0) { ret(0); }
      else {
        let t = g.braintargets[g.braintargeton];
        g.braintargeton = (g.braintargeton + 1) % g.numbraintargets;
        SL(3, t);
        call3(q_SpawnMissile, q_BSpit1, L(1), t, MT_SPAWNSHOT);
      }
    }
    case q_BSpit1: {
      let m = L(1); let n = rv; let t = L(3);
      mo[n].tgt = t;
      if (mo[n].momy != 0) { mo[n].reactiontime = ((mo[t].y - mo[m].y) / mo[n].momy) / T.states[mo[n].state].tics; }
      S_StartSound(0, sfx_bospit);
      ret(0);
    }
    case q_A_SpawnFly: {
      let m = L(1);
      mo[m].reactiontime--;
      if (mo[m].reactiontime != 0) { ret(0); }
      else { let t = mo[m].tgt; call4(q_SpawnMobj, q_SF1, mo[t].x, mo[t].y, mo[t].z, MT_SPAWNFIRE); }
    }
    case q_SF1: {
      let t = mo[L(1)].tgt;
      S_StartSound(rv, sfx_telept);
      let r = P_Random();
      var ty = MT_BRUISER;
      if (r < 50) { ty = MT_TROOP; } else if (r < 90) { ty = MT_SERGEANT; } else if (r < 120) { ty = MT_SHADOWS; }
      else if (r < 130) { ty = MT_PAIN; } else if (r < 160) { ty = MT_HEAD; } else if (r < 162) { ty = MT_VILE; }
      else if (r < 172) { ty = MT_UNDEAD; } else if (r < 192) { ty = MT_BABY; } else if (r < 222) { ty = MT_FATSO; }
      else if (r < 246) { ty = MT_KNIGHT; }
      call4(q_SpawnMobj, q_SF2, mo[t].x, mo[t].y, mo[t].z, ty);
    }
    case q_SF2: { SL(3, rv); call2(q_LookPlayers, q_SF3, rv, 1); }
    case q_SF3: {
      let n = L(3);
      if (rv != 0) { call2(q_SetState, q_SF4, n, T.info[mo[n].ty].seestate); } else { pc = q_SF4; }
    }
    case q_SF4: { let n = L(3); call3(q_TeleportMove, q_SF5, n, mo[n].x, mo[n].y); }
    case q_SF5: { P_RemoveMobj(L(1)); ret(0); }

    // ---------------------------------------------------------------- A_BFGSpray(mo); locals 3 i, 4 linetarget, 5 damage
    case q_A_BFGSpray: {
      let m = L(1); let i = L(3);
      if (i >= 40) { ret(0); }
      else {
        SL(3, i + 1);
        call3(q_Aim, q_Spray1, mo[m].tgt, i32(mo[m].angle - ANG90 / 2u + (ANG90 / 40u) * u32(i)), 16 * 64 * FRACUNIT);
      }
    }
    case q_Spray1: {
      let t = g.linetarget;
      if (t == 0) { pc = q_A_BFGSpray; }
      else { SL(4, t); call4(q_SpawnMobj, q_Spray2, mo[t].x, mo[t].y, mo[t].z + (mo[t].height >> 2u), MT_EXTRABFG); }
    }
    case q_Spray2: {
      var d = 0;
      for (var j = 0; j < 15; j++) { d += (P_Random() & 7) + 1; }
      let s = mo[L(1)].tgt;
      call4(q_Damage, q_A_BFGSpray, L(4), s, s, d);
    }
    default: {}
  }
}

// any other living mobj of the same type?
fn others_alive(m: i32) -> bool {
  var t = th[0].next;
  var found = false;
  loop {
    if (t == 0 || found) { break; }
    if (th[t].func == FN_MOBJ && t != m) { found = mo[t].ty == mo[m].ty && mo[t].health > 0; }
    t = th[t].next;
  }
  return found;
}
