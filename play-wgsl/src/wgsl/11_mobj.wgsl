// Chapter 04: thinkers, mobjs, players.
const MAXMOVE = 30 * FRACUNIT;
const STOPSPEED = 0x1000;
const FRICTION = 0xE800;
const VIEWHEIGHT = 41 * FRACUNIT;
const MELEERANGE = 64 * FRACUNIT;
const MISSILERANGE = 2048 * FRACUNIT;
const ANG5 = 0x038E38E3u;
const EXE_ULTIMATE = 7;
const GM_SHAREWARE = 0;
const GM_REGISTERED = 1;
const GM_COMMERCIAL = 2;
const GM_RETAIL = 3;
const PST_LIVE = 0;
const PST_DEAD = 1;
const PST_REBORN = 2;
const PW_INVULN = 0;
const PW_STRENGTH = 1;
const PW_INVIS = 2;
const PW_IRONFEET = 3;
const PW_ALLMAP = 4;
const PW_INFRARED = 5;
const WP_NOCHANGE = 10;
const CF_NOCLIP = 1;
const CF_GODMODE = 2;
const CF_NOMOMENTUM = 4;

fn tics_jitter(m: i32) {               // tics -= P_Random()&3, at least 1
  mo[m].tics = max(mo[m].tics - (P_Random() & 3), 1);
}

fn mapangle(a: i32) -> u32 { return ANG45 * u32(a / 45); }

fn vm_mobj() {
  switch pc {
    // ---------------------------------------------------------------- P_SetMobjState(mobj, state) -> bool; local 3 = current st
    case q_SetState: {
      let m = L(1);
      var st = L(2);
      loop {
        if (st == 0) {
          mo[m].state = 0;
          P_RemoveMobj(m);
          ret(0);
          break;
        }
        mo[m].state = st;
        mo[m].tics = T.states[st].tics;
        mo[m].sprite = T.states[st].sprite;
        mo[m].frame = T.states[st].frame;
        let act = T.states[st].action;
        if (act != 0) {
          SL(3, st);
          call2(q_Action, q_SS1, m, act);
          break;
        }
        st = T.states[st].next;
        if (mo[m].tics != 0) { ret(1); break; }
      }
    }
    case q_SS1: {
      if (mo[L(1)].tics == 0) { SL(2, T.states[L(3)].next); pc = q_SetState; } else { ret(1); }
    }

    // ---------------------------------------------------------------- P_SpawnMobj(x, y, z, type) -> mobj
    case q_SpawnMobj: {
      var c = g.mobjcur;
      for (var n = 0; n < MAXMOBJ; n++) {
        c++;
        if (c >= MAXMOBJ) { c = 1; }
        if (th[c].func == FN_FREE) { break; }
      }
      g.mobjcur = c;
      let ty = L(4);
      mo[c] = Mobj();
      mo[c].ty = ty; mo[c].x = L(1); mo[c].y = L(2);
      mo[c].radius = T.info[ty].radius; mo[c].height = T.info[ty].height;
      mo[c].flags = T.info[ty].flags; mo[c].health = T.info[ty].spawnhealth;
      if (g.gameskill != 4) { mo[c].reactiontime = T.info[ty].reactiontime; }
      mo[c].lastlook = P_Random() % 4;
      let st = T.info[ty].spawnstate;
      mo[c].state = st; mo[c].tics = T.states[st].tics;
      mo[c].sprite = T.states[st].sprite; mo[c].frame = T.states[st].frame;
      let s = R_PointInSubsector(L(1), L(2));
      P_SetThingPositionSS(c, s);
      let sec = w.ss[s].sector;
      mo[c].floorz = w.sectors[sec].floorheight; mo[c].ceilingz = w.sectors[sec].ceilingheight;
      let z = L(3);
      if (z == ONFLOORZ) { mo[c].z = mo[c].floorz; }
      else if (z == ONCEILINGZ) { mo[c].z = mo[c].ceilingz - T.info[ty].height; }
      else { mo[c].z = z; }
      P_AddThinker(c, FN_MOBJ);
      ret(c);
    }

    // ---------------------------------------------------------------- P_ExplodeMissile(mo)
    case q_Explode: {
      let m = L(1);
      mo[m].momx = 0; mo[m].momy = 0; mo[m].momz = 0;
      call2(q_SetState, q_Expl1, m, T.info[mo[m].ty].deathstate);
    }
    case q_Expl1: {
      let m = L(1);
      tics_jitter(m);
      mo[m].flags &= ~MF_MISSILE;
      let s = T.info[mo[m].ty].deathsound;
      if (s != 0) { S_StartSound(m, s); }
      ret(0);
    }

    // ---------------------------------------------------------------- P_RunThinkers
    case q_RunThinkers: { g.curth = th[0].next; pc = q_RT_Loop; }
    case q_RT_Next: { g.curth = th[g.curth].next; pc = q_RT_Loop; }
    case q_RT_Loop: {
      var c = g.curth;
      loop {
        if (c == 0) { ret(0); break; }
        let f = th[c].func;
        let nx = th[c].next;
        if (f == FN_MOBJ) {
          // fast path: nothing moving, state not expiring
          if ((mo[c].momx | mo[c].momy | mo[c].momz) == 0 && (mo[c].flags & MF_SKULLFLY) == 0 && mo[c].z == mo[c].floorz) {
            let t = mo[c].tics;
            if (t != -1) {
              mo[c].tics = t - 1;
              if (t == 1) {
                g.curth = c;
                call2(q_SetState, q_RT_Next, c, T.states[mo[c].state].next);
                break;
              }
            } else if (g.respawnmonsters != 0 && (mo[c].flags & MF_COUNTKILL) != 0) {
              g.curth = c;
              call1(q_MobjTics, q_RT_Next, c);
              break;
            }
          } else {
            g.curth = c;
            call1(q_MobjThinker, q_RT_Next, c);
            break;
          }
        } else if (f == FN_REMOVED) {
          let pv = th[c].prev;
          th[nx].prev = pv; th[pv].next = nx;
          th[c].func = FN_FREE;
        } else if (f >= FN_FLASH && f <= FN_FLICKER) {
          lightthinker(c - MAXMOBJ, f);
        } else if (f != FN_STASIS) {
          g.curth = c;
          call1(q_MoverThinker, q_RT_Next, c - MAXMOBJ);
          break;
        }
        // read next again: a light thinker never changes the list, removed keeps nx
        c = nx;
      }
    }

    // ---------------------------------------------------------------- P_MobjThinker(mobj)
    case q_MobjThinker: {
      let m = L(1);
      if (mo[m].momx != 0 || mo[m].momy != 0 || (mo[m].flags & MF_SKULLFLY) != 0) { call1(q_XYMove, q_MT1, m); }
      else { pc = q_MT2; }
    }
    case q_MT1: { if (th[L(1)].func == FN_REMOVED) { ret(0); } else { pc = q_MT2; } }
    case q_MT2: {
      let m = L(1);
      if (mo[m].z != mo[m].floorz || mo[m].momz != 0) { call1(q_ZMove, q_MT3, m); } else { pc = q_MobjTics; }
    }
    case q_MT3: { if (th[L(1)].func == FN_REMOVED) { ret(0); } else { pc = q_MobjTics; } }
    case q_MobjTics: {
      let m = L(1);
      if (mo[m].tics != -1) {
        mo[m].tics--;
        if (mo[m].tics == 0) { SL(2, T.states[mo[m].state].next); pc = q_SetState; } else { ret(0); }
      } else if ((mo[m].flags & MF_COUNTKILL) == 0 || g.respawnmonsters == 0) { ret(0); }
      else {
        mo[m].movecount++;
        if (mo[m].movecount < 12 * 35 || (g.leveltime & 31) != 0) { ret(0); }
        else if (P_Random() > 4) { ret(0); }
        else { pc = q_NightRespawn; }
      }
    }

    // ---------------------------------------------------------------- P_NightmareRespawn(mobj)
    case q_NightRespawn: { let m = L(1); call3(q_CheckPos, q_NR1, m, mo[m].spx << 16u, mo[m].spy << 16u); }
    case q_NR1: {
      let m = L(1);
      if (rv == 0) { ret(0); }
      else { call4(q_SpawnMobj, q_NR2, mo[m].x, mo[m].y, w.sectors[secof(m)].floorheight, MT_TFOG); }
    }
    case q_NR2: {
      let m = L(1);
      S_StartSound(rv, sfx_telept);
      let x = mo[m].spx << 16u; let y = mo[m].spy << 16u;
      call4(q_SpawnMobj, q_NR3, x, y, w.sectors[w.ss[R_PointInSubsector(x, y)].sector].floorheight, MT_TFOG);
    }
    case q_NR3: {
      let m = L(1);
      S_StartSound(rv, sfx_telept);
      call4(q_SpawnMobj, q_NR4, mo[m].spx << 16u, mo[m].spy << 16u,
        select(ONFLOORZ, ONCEILINGZ, (T.info[mo[m].ty].flags & MF_SPAWNCEILING) != 0), mo[m].ty);
    }
    case q_NR4: {
      let m = L(1); let n = rv;
      mo[n].spx = mo[m].spx; mo[n].spy = mo[m].spy; mo[n].spang = mo[m].spang;
      mo[n].spty = mo[m].spty; mo[n].spopt = mo[m].spopt;
      mo[n].angle = mapangle(mo[m].spang);
      if ((mo[m].spopt & 8) != 0) { mo[n].flags |= MF_AMBUSH; }
      mo[n].reactiontime = 18;
      P_RemoveMobj(m);
      ret(0);
    }

    // ---------------------------------------------------------------- P_XYMovement(mo); locals 2 xmove, 3 ymove
    case q_XYMove: {
      let m = L(1);
      if (mo[m].momx == 0 && mo[m].momy == 0) {
        if ((mo[m].flags & MF_SKULLFLY) != 0) {
          mo[m].flags &= ~MF_SKULLFLY;
          mo[m].momz = 0;
          call2(q_SetState, q_Ret0, m, T.info[mo[m].ty].spawnstate);
        } else { ret(0); }
      } else {
        mo[m].momx = clamp(mo[m].momx, -MAXMOVE, MAXMOVE);
        mo[m].momy = clamp(mo[m].momy, -MAXMOVE, MAXMOVE);
        SL(2, mo[m].momx); SL(3, mo[m].momy);
        pc = q_XY_Loop;
      }
    }
    case q_XY_Loop: {
      let m = L(1);
      var xm = L(2); var ym = L(3);
      var px = 0; var py = 0;
      if (xm > MAXMOVE / 2 || ym > MAXMOVE / 2) {
        px = mo[m].x + xm / 2; py = mo[m].y + ym / 2;
        xm = xm >> 1u; ym = ym >> 1u;
      } else {
        px = mo[m].x + xm; py = mo[m].y + ym;
        xm = 0; ym = 0;
      }
      SL(2, xm); SL(3, ym);
      call3(q_TryMove, q_XY1, m, px, py);
    }
    case q_XY1: {
      let m = L(1);
      if (rv != 0) { pc = q_XY2; }
      else if (mo[m].player != 0) { call1(q_Slide, q_XY2, m); }
      else if ((mo[m].flags & MF_MISSILE) != 0) {
        let cl = g.ceilingline;
        var sky = false;
        if (cl != -1) {
          let b = w.lines[cl].bs;
          if (b != -1) { sky = w.sectors[b].ceilingpic == T.skyflat; }
        }
        if (sky) { P_RemoveMobj(m); ret(0); }
        else { call1(q_Explode, q_XY2, m); }
      } else { mo[m].momx = 0; mo[m].momy = 0; pc = q_XY2; }
    }
    case q_XY2: {
      let m = L(1);
      if (L(2) != 0 || L(3) != 0) { pc = q_XY_Loop; }
      else {
        let p = mo[m].player - 1;
        let fl = mo[m].flags;
        let mx = mo[m].momx; let my = mo[m].momy;
        if (p >= 0 && (pl[max(p, 0)].cheats & CF_NOMOMENTUM) != 0) { mo[m].momx = 0; mo[m].momy = 0; ret(0); }
        else if ((fl & (MF_MISSILE | MF_SKULLFLY)) != 0 || mo[m].z > mo[m].floorz) { ret(0); }
        else if ((fl & MF_CORPSE) != 0 && (mx > FRACUNIT / 4 || mx < -FRACUNIT / 4 || my > FRACUNIT / 4 || my < -FRACUNIT / 4)
                 && mo[m].floorz != w.sectors[secof(m)].floorheight) { ret(0); }
        else if (mx > -STOPSPEED && mx < STOPSPEED && my > -STOPSPEED && my < STOPSPEED
                 && (p < 0 || (pl[max(p, 0)].fwd == 0 && pl[max(p, 0)].side == 0))) {
          var anim = false;
          if (p >= 0) {
            let st = mo[pl[p].mo].state;
            if (st >= S_PLAY_RUN1 && st < S_PLAY_RUN1 + 4) { anim = true; }
          }
          if (anim) { call2(q_SetState, q_XY3, pl[p].mo, S_PLAY); } else { pc = q_XY3; }
        } else {
          mo[m].momx = fixedmul(mx, FRICTION); mo[m].momy = fixedmul(my, FRICTION);
          ret(0);
        }
      }
    }
    case q_XY3: { let m = L(1); mo[m].momx = 0; mo[m].momy = 0; ret(0); }

    // ---------------------------------------------------------------- P_ZMovement(mo)
    case q_ZMove: {
      let m = L(1);
      let p = mo[m].player - 1;
      if (p >= 0 && mo[m].z < mo[m].floorz) {
        pl[p].viewheight -= mo[m].floorz - mo[m].z;
        pl[p].deltaviewheight = (VIEWHEIGHT - pl[p].viewheight) >> 3u;
      }
      var z = mo[m].z + mo[m].momz;
      let fl = mo[m].flags;
      if ((fl & MF_FLOAT) != 0 && mo[m].tgt != 0 && (fl & (MF_SKULLFLY | MF_INFLOAT)) == 0) {
        let t = mo[m].tgt;
        let dist = aproxdist(mo[m].x - mo[t].x, mo[m].y - mo[t].y);
        let delta = mo[t].z + (mo[m].height >> 1u) - z;
        if (delta < 0 && dist < -(delta * 3)) { z -= 4 * FRACUNIT; }
        else if (delta > 0 && dist < delta * 3) { z += 4 * FRACUNIT; }
      }
      mo[m].z = z;
      var boom = false;
      if (z <= mo[m].floorz) {
        let skull = (fl & MF_SKULLFLY) != 0; let ult = g.gameversion >= EXE_ULTIMATE;
        if (skull && ult) { mo[m].momz = -mo[m].momz; }
        if (mo[m].momz < 0) {
          if (p >= 0 && mo[m].momz < -8 * FRACUNIT) {
            pl[p].deltaviewheight = mo[m].momz >> 3u;
            S_StartSound(m, sfx_oof);
          }
          mo[m].momz = 0;
        }
        mo[m].z = mo[m].floorz;
        if (skull && !ult) { mo[m].momz = -mo[m].momz; }
        boom = (fl & MF_MISSILE) != 0 && (fl & MF_NOCLIP) == 0;
      } else if ((fl & MF_NOGRAVITY) == 0) {
        if (mo[m].momz == 0) { mo[m].momz = -2 * FRACUNIT; } else { mo[m].momz -= FRACUNIT; }
      }
      if (!boom && mo[m].z + mo[m].height > mo[m].ceilingz) {
        if (mo[m].momz > 0) { mo[m].momz = 0; }
        mo[m].z = mo[m].ceilingz - mo[m].height;
        if ((fl & MF_SKULLFLY) != 0) { mo[m].momz = -mo[m].momz; }
        boom = (fl & MF_MISSILE) != 0 && (fl & MF_NOCLIP) == 0;
      }
      if (boom) { pc = q_Explode; } else { ret(0); }
    }

    // ---------------------------------------------------------------- P_SpawnPuff(x, y, z), P_SpawnBlood(x, y, z, damage)
    case q_Puff: { let z = L(3) + (P_SubRandom() << 10u); call4(q_SpawnMobj, q_Puff1, L(1), L(2), z, MT_PUFF); }
    case q_Puff1: {
      let m = rv;
      mo[m].momz = FRACUNIT;
      tics_jitter(m);
      if (g.attackrange == MELEERANGE) { call2(q_SetState, q_Ret0, m, S_PUFF3); } else { ret(0); }
    }
    case q_Blood: { let z = L(3) + (P_SubRandom() << 10u); call4(q_SpawnMobj, q_Blood1, L(1), L(2), z, MT_BLOOD); }
    case q_Blood1: {
      let m = rv; let d = L(4);
      mo[m].momz = 2 * FRACUNIT;
      tics_jitter(m);
      if (d >= 9 && d <= 12) { call2(q_SetState, q_Ret0, m, S_BLOOD2); }
      else if (d < 9) { call2(q_SetState, q_Ret0, m, S_BLOOD3); }
      else { ret(0); }
    }

    // ---------------------------------------------------------------- P_SpawnMissile(source, dest, type) -> mobj
    case q_SpawnMissile: {
      let s = L(1);
      call4(q_SpawnMobj, q_SM1, mo[s].x, mo[s].y, mo[s].z + 32 * FRACUNIT, L(3));
    }
    case q_SM1: {
      let s = L(1); let d = L(2); let m = rv; let ty = L(3);
      if (T.info[ty].seesound != 0) { S_StartSound(m, T.info[ty].seesound); }
      mo[m].tgt = s;
      var an = p2a(mo[s].x, mo[s].y, mo[d].x, mo[d].y);
      if ((mo[d].flags & MF_SHADOW) != 0) { an += u32(P_SubRandom() << 20u); }
      mo[m].angle = an;
      let sp_ = T.info[ty].speed;
      mo[m].momx = fixedmul(sp_, fcos(an)); mo[m].momy = fixedmul(sp_, fsin(an));
      let dist = max(aproxdist(mo[d].x - mo[s].x, mo[d].y - mo[s].y) / sp_, 1);
      mo[m].momz = (mo[d].z - mo[s].z) / dist;
      SL(4, m);
      call1(q_CheckMissile, q_RetL4, m);
    }
    case q_RetL4: { ret(L(4)); }
    case q_CheckMissile: {
      let m = L(1);
      tics_jitter(m);
      mo[m].x += mo[m].momx >> 1u; mo[m].y += mo[m].momy >> 1u; mo[m].z += mo[m].momz >> 1u;
      call3(q_TryMove, q_CM1, m, mo[m].x, mo[m].y);
    }
    case q_CM1: { if (rv == 0) { pc = q_Explode; } else { ret(0); } }

    // ---------------------------------------------------------------- P_SpawnPlayerMissile(source, type); locals 3 an, 4 th, 5 try
    case q_PlayerMissile: {
      let s = L(1);
      SL(3, i32(mo[s].angle)); SL(5, 0);
      call3(q_Aim, q_PM1, s, i32(mo[s].angle), 16 * 64 * FRACUNIT);
    }
    case q_PM1: {
      let s = L(1); let k = L(5);
      if (g.linetarget == 0 && k < 2) {
        SL(5, k + 1);
        let an = L(3) + select(1 << 26u, -(2 << 26u), k == 1);
        SL(3, an);
        call3(q_Aim, q_PM1, s, an, 16 * 64 * FRACUNIT);
      } else {
        if (g.linetarget == 0) { SL(3, i32(mo[s].angle)); SL(6, 0); } else { SL(6, rv); }
        call4(q_SpawnMobj, q_PM2, mo[s].x, mo[s].y, mo[s].z + 32 * FRACUNIT, L(2));
      }
    }
    case q_PM2: {
      let m = rv; let ty = L(2); let an = u32(L(3));
      if (T.info[ty].seesound != 0) { S_StartSound(m, T.info[ty].seesound); }
      mo[m].tgt = L(1); mo[m].angle = an;
      let sp_ = T.info[ty].speed;
      mo[m].momx = fixedmul(sp_, fcos(an)); mo[m].momy = fixedmul(sp_, fsin(an)); mo[m].momz = fixedmul(sp_, L(6));
      SL(1, m); pc = q_CheckMissile;
    }

    // ---------------------------------------------------------------- P_PlayerThink(player index)
    case q_PlayerThink: {
      let p = L(1); let m = pl[p].mo;
      if ((pl[p].cheats & CF_NOCLIP) != 0) { mo[m].flags |= MF_NOCLIP; } else { mo[m].flags &= ~MF_NOCLIP; }
      if ((mo[m].flags & MF_JUSTATTACKED) != 0) {
        pl[p].turn = 0; pl[p].fwd = 0xC800 / 512; pl[p].side = 0;
        mo[m].flags &= ~MF_JUSTATTACKED;
      }
      if (pl[p].playerstate == PST_DEAD) { call1(q_MovePsprites, q_DeathThink, p); }
      else if (mo[m].reactiontime != 0) { mo[m].reactiontime--; pc = q_PT1; }
      else {                             // P_MovePlayer
        mo[m].angle += u32(pl[p].turn << 16u);
        g.onground = b2i(mo[m].z <= mo[m].floorz);
        let f = pl[p].fwd; let s = pl[p].side; let a = mo[m].angle;
        if (g.onground != 0) {
          if (f != 0) { mo[m].momx += fixedmul(f * 2048, fcos(a)); mo[m].momy += fixedmul(f * 2048, fsin(a)); }
          if (s != 0) { mo[m].momx += fixedmul(s * 2048, fcos(a - ANG90)); mo[m].momy += fixedmul(s * 2048, fsin(a - ANG90)); }
        }
        if ((f != 0 || s != 0) && mo[m].state == S_PLAY) { call2(q_SetState, q_PT1, m, S_PLAY_RUN1); } else { pc = q_PT1; }
      }
    }
    case q_PT1: {
      let p = L(1);
      P_CalcHeight(p);
      let m = pl[p].mo;
      if (w.sectors[secof(m)].special != 0) { call1(q_PlayerSpecialSector, q_PT2, p); } else { pc = q_PT2; }
    }
    case q_PT2: {
      let p = L(1);
      if ((pl[p].buttons & 128) != 0) { pl[p].buttons = 0; }
      let b = pl[p].buttons;
      if ((b & 4) != 0) {
        var nw = (b & 0x38) >> 3u;
        if (nw == 0 && pl[p].weaponowned[7] != 0 && !(pl[p].readyweapon == 7 && pl[p].powers[PW_STRENGTH] != 0)) { nw = 7; }
        if (g.gamemode == GM_COMMERCIAL && nw == 2 && pl[p].weaponowned[8] != 0 && pl[p].readyweapon != 8) { nw = 8; }
        if (pl[p].weaponowned[nw] != 0 && nw != pl[p].readyweapon) {
          if ((nw != 5 && nw != 6) || g.gamemode != GM_SHAREWARE) { pl[p].pendingweapon = nw; }
        }
      }
      if ((b & 2) != 0) {
        if (pl[p].usedown == 0) { call1(q_UseLines, q_PT3, p); } else { pc = q_PT4; }
      } else { pl[p].usedown = 0; pc = q_PT4; }
    }
    case q_PT3: { pl[L(1)].usedown = 1; pc = q_PT4; }
    case q_PT4: { call1(q_MovePsprites, q_PT5, L(1)); }
    case q_PT5: {
      let p = L(1);
      if (pl[p].powers[PW_STRENGTH] != 0) { pl[p].powers[PW_STRENGTH]++; }
      if (pl[p].powers[PW_INVULN] != 0) { pl[p].powers[PW_INVULN]--; }
      if (pl[p].powers[PW_INVIS] != 0) {
        pl[p].powers[PW_INVIS]--;
        if (pl[p].powers[PW_INVIS] == 0) { mo[pl[p].mo].flags &= ~MF_SHADOW; }
      }
      if (pl[p].powers[PW_INFRARED] != 0) { pl[p].powers[PW_INFRARED]--; }
      if (pl[p].powers[PW_IRONFEET] != 0) { pl[p].powers[PW_IRONFEET]--; }
      if (pl[p].damagecount != 0) { pl[p].damagecount--; }
      if (pl[p].bonuscount != 0) { pl[p].bonuscount--; }
      let iv = pl[p].powers[PW_INVULN]; let ir = pl[p].powers[PW_INFRARED];
      var cm = 0;
      if (iv != 0) { if (iv > 128 || (iv & 8) != 0) { cm = 32; } }
      else if (ir != 0) { if (ir > 128 || (ir & 8) != 0) { cm = 1; } }
      pl[p].fixedcolormap = cm;
      ret(0);
    }
    case q_DeathThink: {                 // rest of P_DeathThink, after P_MovePsprites
      let p = L(1); let m = pl[p].mo;
      if (pl[p].viewheight > 6 * FRACUNIT) { pl[p].viewheight -= FRACUNIT; }
      if (pl[p].viewheight < 6 * FRACUNIT) { pl[p].viewheight = 6 * FRACUNIT; }
      pl[p].deltaviewheight = 0;
      g.onground = b2i(mo[m].z <= mo[m].floorz);
      P_CalcHeight(p);
      let at = pl[p].attacker;
      if (at != 0 && at != m) {
        let an = p2a(mo[m].x, mo[m].y, mo[at].x, mo[at].y);
        let d = an - mo[m].angle;
        if (d < ANG5 || d > (~ANG5 + 1u)) {
          mo[m].angle = an;
          if (pl[p].damagecount != 0) { pl[p].damagecount--; }
        } else if (d < ANG180) { mo[m].angle += ANG5; } else { mo[m].angle -= ANG5; }
      } else if (pl[p].damagecount != 0) { pl[p].damagecount--; }
      if ((pl[p].buttons & 2) != 0) { pl[p].playerstate = PST_REBORN; }
      ret(0);
    }

    // ---------------------------------------------------------------- P_SpawnMapThing(x, y, angle, type, options)
    case q_SpawnMapThing: {
      let ty = L(4); let opt = L(5);
      if (ty == 11) {
        if (g.numdmstarts < 10) {
          g.dmstarts[g.numdmstarts] = MapThing(L(1), L(2), L(3), ty, opt);
          g.numdmstarts++;
        }
        ret(0);
      } else if (ty <= 4) {
        if (ty >= 1) { g.playerstarts[ty - 1] = MapThing(L(1), L(2), L(3), ty, opt); }
        if (g.deathmatch == 0 && ty >= 1) { pc = q_SpawnPlayer; } else { ret(0); }
      } else {
        var bit = 4;
        if (g.gameskill == 0) { bit = 1; } else if (g.gameskill < 4) { bit = 1 << u32(g.gameskill - 1); }
        if ((g.netgame == 0 && (opt & 16) != 0) || (opt & bit) == 0) { ret(0); }
        else {
          var i = 0;
          loop { if (i >= NUMMOBJTYPES) { break; } if (T.info[i].doomednum == ty) { break; } i++; }
          if (i == NUMMOBJTYPES) { fatal(3, ty); ret(0); }
          else {
            let fl = T.info[i].flags;
            if ((g.deathmatch != 0 && (fl & MF_NOTDMATCH) != 0)
                || (g.nomonsters != 0 && (i == MT_SKULL || (fl & MF_COUNTKILL) != 0))) { ret(0); }
            else { call4(q_SpawnMobj, q_SMT1, L(1) << 16u, L(2) << 16u, select(ONFLOORZ, ONCEILINGZ, (fl & MF_SPAWNCEILING) != 0), i); }
          }
        }
      }
    }
    case q_SMT1: {
      let m = rv;
      mo[m].spx = L(1); mo[m].spy = L(2); mo[m].spang = L(3); mo[m].spty = L(4); mo[m].spopt = L(5);
      if (mo[m].tics > 0) { mo[m].tics = 1 + P_Random() % mo[m].tics; }
      if ((mo[m].flags & MF_COUNTKILL) != 0) { g.totalkills++; }
      if ((mo[m].flags & MF_COUNTITEM) != 0) { g.totalitems++; }
      mo[m].angle = mapangle(L(3));
      if ((L(5) & 8) != 0) { mo[m].flags |= MF_AMBUSH; }
      ret(0);
    }

    // ---------------------------------------------------------------- P_SpawnPlayer(x, y, angle, type, options)
    case q_SpawnPlayer: {
      let p = L(4) - 1;
      if (g.playeringame[p] == 0) { ret(0); }
      else {
        if (pl[p].playerstate == PST_REBORN) { G_PlayerReborn(p); }
        call4(q_SpawnMobj, q_SP1, L(1) << 16u, L(2) << 16u, ONFLOORZ, MT_PLAYER);
      }
    }
    case q_SP1: {
      let p = L(4) - 1; let m = rv;
      if (p > 0) { mo[m].flags |= p << 26u; }
      mo[m].angle = mapangle(L(3));
      mo[m].player = p + 1; mo[m].health = pl[p].health;
      pl[p].mo = m; pl[p].playerstate = PST_LIVE; pl[p].refire = 0; pl[p].msg = 0;
      pl[p].damagecount = 0; pl[p].bonuscount = 0; pl[p].extralight = 0; pl[p].fixedcolormap = 0;
      pl[p].viewheight = VIEWHEIGHT;
      // P_SetupPsprites
      pl[p].psp[0].state = -1; pl[p].psp[1].state = -1;
      pl[p].pendingweapon = pl[p].readyweapon;
      call1(q_BringUp, q_SP2, p);
    }
    case q_SP2: {
      let p = L(4) - 1;
      if (g.deathmatch != 0) { for (var i = 0; i < 6; i++) { pl[p].cards[i] = 1; } }
      if (p == g.consoleplayer) { S_Control(0, -3); }    // ST_Start, HU_Start
      ret(0);
    }

    // ---------------------------------------------------------------- G_CheckSpot(playernum, x, y, angle) -> bool
    case q_CheckSpot: {
      let p = L(1); let m = pl[p].mo;
      let x = L(2) << 16u; let y = L(3) << 16u;
      if (m == 0) {
        var ok = 1;
        for (var i = 0; i < p; i++) {
          if (g.playeringame[i] != 0 && mo[pl[i].mo].x == x && mo[pl[i].mo].y == y) { ok = 0; }
        }
        ret(ok);
      } else { call3(q_CheckPos, q_CkSp1, m, x, y); }
    }
    case q_CkSp1: {
      if (rv == 0) { ret(0); }
      else {
        let q = g.bodyqueslot & 31;
        if (g.bodyqueslot >= 32) { P_RemoveMobj(g.bodyque[q]); }
        g.bodyque[q] = pl[L(1)].mo;
        g.bodyqueslot++;
        let x = L(2) << 16u; let y = L(3) << 16u; let an = mapangle(L(4));
        call4(q_SpawnMobj, q_CkSp2, x + 20 * fcos(an), y + 20 * fsin(an),
          w.sectors[w.ss[R_PointInSubsector(x, y)].sector].floorheight, MT_TFOG);
      }
    }
    case q_CkSp2: {
      if (pl[g.consoleplayer].viewz != 1) { S_StartSound(rv, sfx_telept); }
      ret(1);
    }
    // ---------------------------------------------------------------- G_DeathMatchSpawnPlayer(playernum); locals 2 count, 3 i
    case q_DMSpawn: {
      if (g.numdmstarts < 4) { fatal(4, g.numdmstarts); }
      SL(2, 0); pc = q_DMS1;
    }
    case q_DMS1: {
      if (L(2) >= 20) {
        let p = L(1);
        let s = g.playerstarts[p];
        SL(1, s.x); SL(2, s.y); SL(3, s.angle); SL(4, s.ty); pc = q_SpawnPlayer;
      } else {
        SL(2, L(2) + 1);
        let i = P_Random() % max(g.numdmstarts, 1);
        SL(3, i);
        call4(q_CheckSpot, q_DMS2, L(1), g.dmstarts[i].x, g.dmstarts[i].y, g.dmstarts[i].angle);
      }
    }
    case q_DMS2: {
      if (rv == 0) { pc = q_DMS1; }
      else {
        let i = L(3);
        g.dmstarts[i].ty = L(1) + 1;
        let s = g.dmstarts[i];
        SL(1, s.x); SL(2, s.y); SL(3, s.angle); SL(4, s.ty); pc = q_SpawnPlayer;
      }
    }
    // ---------------------------------------------------------------- G_DoReborn(playernum); local 2 i
    case q_DoReborn: {
      let p = L(1);
      if (g.netgame == 0) { g.gameaction = GA_LOADLEVEL; ret(0); }
      else {
        mo[pl[p].mo].player = 0;
        if (g.deathmatch != 0) { pc = q_DMSpawn; }
        else {
          SL(2, -1);
          call4(q_CheckSpot, q_DR1, p, g.playerstarts[p].x, g.playerstarts[p].y, g.playerstarts[p].angle);
        }
      }
    }
    case q_DR1: {
      let p = L(1); let i = L(2);
      if (rv != 0 || i == 3) {
        var k = p;
        if (rv != 0 && i >= 0) { k = i; }
        let s = g.playerstarts[k];
        // playerstarts[k].type is set to p+1 for the spawn and restored to k+1 (for i >= 0)
        if (i >= 0 && rv != 0) { g.playerstarts[k].ty = k + 1; }
        SL(1, s.x); SL(2, s.y); SL(3, s.angle);
        SL(4, select(s.ty, p + 1, i >= 0 && rv != 0));
        pc = q_SpawnPlayer;
      } else {
        SL(2, i + 1);
        call4(q_CheckSpot, q_DR1, p, g.playerstarts[i + 1].x, g.playerstarts[i + 1].y, g.playerstarts[i + 1].angle);
      }
    }
    // ---------------------------------------------------------------- P_RespawnSpecials
    case q_RespawnSpecials: {
      let t = g.iquetail;
      if (g.deathmatch != 2 || g.iquehead == t || g.leveltime - g.itemtime[t] < 30 * 35) { ret(0); }
      else {
        let x = g.itemque[t].x << 16u; let y = g.itemque[t].y << 16u;
        call4(q_SpawnMobj, q_RS1, x, y, w.sectors[w.ss[R_PointInSubsector(x, y)].sector].floorheight, MT_IFOG);
      }
    }
    case q_RS1: {
      S_StartSound(rv, sfx_itmbk);
      let t = g.iquetail;
      var i = 0;
      loop { if (i >= NUMMOBJTYPES - 1) { break; } if (T.info[i].doomednum == g.itemque[t].ty) { break; } i++; }
      call4(q_SpawnMobj, q_RS2, g.itemque[t].x << 16u, g.itemque[t].y << 16u,
        select(ONFLOORZ, ONCEILINGZ, (T.info[i].flags & MF_SPAWNCEILING) != 0), i);
    }
    case q_RS2: {
      let t = g.iquetail; let m = rv;
      mo[m].spx = g.itemque[t].x; mo[m].spy = g.itemque[t].y; mo[m].spang = g.itemque[t].angle;
      mo[m].spty = g.itemque[t].ty; mo[m].spopt = g.itemque[t].options;
      mo[m].angle = mapangle(mo[m].spang);
      g.iquetail = (t + 1) & 127;
      ret(0);
    }
    default: {}
  }
}

fn P_CalcHeight(p: i32) {
  let m = pl[p].mo;
  let b = min((fixedmul(mo[m].momx, mo[m].momx) + fixedmul(mo[m].momy, mo[m].momy)) >> 2u, 0x100000);
  pl[p].bob = b;
  if ((pl[p].cheats & CF_NOMOMENTUM) != 0 || g.onground == 0) {
    pl[p].viewz = mo[m].z + pl[p].viewheight;
    return;
  }
  let bob = fixedmul(b / 2, T.finesine[(409 * g.leveltime) & 8191]);
  if (pl[p].playerstate == PST_LIVE) {
    pl[p].viewheight += pl[p].deltaviewheight;
    if (pl[p].viewheight > VIEWHEIGHT) { pl[p].viewheight = VIEWHEIGHT; pl[p].deltaviewheight = 0; }
    if (pl[p].viewheight < VIEWHEIGHT / 2) {
      pl[p].viewheight = VIEWHEIGHT / 2;
      if (pl[p].deltaviewheight <= 0) { pl[p].deltaviewheight = 1; }
    }
    if (pl[p].deltaviewheight != 0) {
      pl[p].deltaviewheight += FRACUNIT / 4;
      if (pl[p].deltaviewheight == 0) { pl[p].deltaviewheight = 1; }
    }
  }
  pl[p].viewz = min(mo[m].z + pl[p].viewheight + bob, mo[m].ceilingz - 4 * FRACUNIT);
}

fn G_PlayerReborn(p: i32) {
  let fr = pl[p].frags; let k = pl[p].killcount; let i = pl[p].itemcount; let s = pl[p].secretcount;
  let c0 = pl[p].fwd; let c1 = pl[p].side;
  pl[p] = Player();
  pl[p].frags = fr; pl[p].killcount = k; pl[p].itemcount = i; pl[p].secretcount = s;
  pl[p].usedown = 1; pl[p].attackdown = 1;
  pl[p].playerstate = PST_LIVE; pl[p].health = 100;
  pl[p].readyweapon = 1; pl[p].pendingweapon = 1;
  pl[p].weaponowned[0] = 1; pl[p].weaponowned[1] = 1;
  pl[p].ammo[0] = 50;
  pl[p].maxammo[0] = 200; pl[p].maxammo[1] = 50; pl[p].maxammo[2] = 300; pl[p].maxammo[3] = 50;
}
