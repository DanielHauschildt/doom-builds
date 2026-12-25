// Monsters (chapter 06, variant section 4)
fn face(m: i32) { let t = g[m + M_TARGET]; if (t == 0) { return; } g[m + M_FLAGS] &= ~MF_AMBUSH; g[m + M_ANG] = r2a(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]); if ((g[t + M_FLAGS] & MF_SHADOW) != 0) { g[m + M_ANG] += subr() << 21u; } }
fn dist_to(m: i32, t: i32) -> i32 { return adist(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]); }
fn near(m: i32) -> bool { let t = g[m + M_TARGET]; return dist_to(m, t) < 44 * U + ti(g[t + M_TYPE], TI_RADIUS); }
fn turn_to(m: i32, an: i32) { let s = ti(g[m + M_TYPE], TI_SPEED); g[m + M_ANG] = an; g[m + M_MX] = mul(s, fcos(an)); g[m + M_MY] = mul(s, fsin(an)); }
fn fastm() -> bool { return g[G_SKILL] == 4 || g[G_FAST] != 0; }
fn charge(m: i32) {
  let t = g[m + M_TARGET]; if (t == 0) { return; } g[m + M_FLAGS] |= MF_SKULLFLY; snd(m, ti(g[m + M_TYPE], TI_ATKSND)); face(m);
  let an = g[m + M_ANG]; g[m + M_MX] = mul(20 * U, fcos(an)); g[m + M_MY] = mul(20 * U, fsin(an)); let n = max(1, dist_to(m, t) / (20 * U)); g[m + M_MZ] = (g[t + M_Z] + (g[t + M_HEIGHT] >> 1u) - g[m + M_Z]) / n;
}
fn step_mon1(op: i32) {
  switch (op) {
    case OP_SEE: { R = select(0, 1, cansee(A, B)); }
    // looking for a player: A monster B all around C looked at so far D the last slot + 1
    case OP_LOOKPL: {
      let m = A; let stop = select(D - 1, (g[m + M_LOOK] - 1) & 3, D == 0); var c = C;
      for (var i = 0; i < 20; i++) {
        let k = g[m + M_LOOK]; let p = plofs(k);
        if (g[p + P_IN] != 0) {
          if (c == 2 || k == stop) { R = 0; return; } c++;
          if (g[p + P_HEALTH] > 0) { push5(OP_LOOKPL2, m, B, c, stop + 1, 0); push(OP_SEE, m, g[p + P_MO], 0); return; }
        }
        g[m + M_LOOK] = (k + 1) & 3;
      }
      R = 0;
    }
    case OP_LOOKPL2: {
      let m = A; let t = g[plofs(g[m + M_LOOK]) + P_MO]; var ok = R != 0;
      if (ok && B == 0) { let d = u32(r2a(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]) - g[m + M_ANG]); if (d > 0x40000000u && d < 0xC0000000u && dist_to(m, t) > 64 * U) { ok = false; } }
      if (ok) { g[m + M_TARGET] = t; R = 1; } else { g[m + M_LOOK] = (g[m + M_LOOK] + 1) & 3; push5(OP_LOOKPL, m, B, C, D, 0); }
    }
    case A_LOOK_FOR_A_TARGET: {
      let m = A; g[m + M_THRESH] = 0; let t = g[g[m + M_SEC] + C_SNDTGT];
      if (t != 0 && (g[t + M_FLAGS] & MF_SHOOTABLE) != 0) { g[m + M_TARGET] = t; if ((g[m + M_FLAGS] & MF_AMBUSH) == 0) { R = 1; push(OP_LOOK3, m, 0, 0); return; } push(OP_LOOK2, m, 0, 0); push(OP_SEE, m, t, 0); return; }
      push(OP_LOOK3, m, 0, 0); push(OP_LOOKPL, m, 0, 0);
    }
    case OP_LOOK2: { push(OP_LOOK3, A, 0, 0); if (R == 0) { push(OP_LOOKPL, A, 0, 0); } }
    case OP_LOOK3: {
      if (R == 0) { return; } let t = g[A + M_TYPE]; var s = ti(t, TI_SEESND);
      if (s == sfx_posit1 || s == sfx_posit2 || s == sfx_posit3) { s = sfx_posit1 + rnd() % 3; } else if (s == sfx_bgsit1 || s == sfx_bgsit2) { s = sfx_bgsit1 + rnd() % 2; }
      if (s != 0) { if (t == MT_SPIDER_MASTERMIND || t == MT_CYBERDEMON) { snd0(s); } else { snd(A, s); } } push(OP_STATE, A, ti(t, TI_SEE), 0);
    }
    // ---- chasing
    case A_CHASE, A_ARCH_VILE_CHASE, A_CHASE_WITH_HOOF_STEP, A_CHASE_WITH_METAL_STEP, A_CHASE_WITH_ARACHNOTRON_STEP: {
      let m = A; if (op == A_CHASE_WITH_HOOF_STEP) { snd(m, sfx_hoof); } if (op == A_CHASE_WITH_METAL_STEP) { snd(m, sfx_metal); } if (op == A_CHASE_WITH_ARACHNOTRON_STEP) { snd(m, sfx_bspwlk); }
      if (g[m + M_REACT] != 0) { g[m + M_REACT] -= 1; } let t = g[m + M_TARGET];
      if (g[m + M_THRESH] != 0) { if (t == 0 || g[t + M_HEALTH] <= 0) { g[m + M_THRESH] = 0; } else { g[m + M_THRESH] -= 1; } }
      if (g[m + M_DIR] < 8) { let a = g[m + M_ANG] & (-0x20000000); let d = a - (g[m + M_DIR] << 29u); g[m + M_ANG] = a + select(select(0, ANG45, d < 0), -ANG45, d > 0); }
      if (t == 0 || (g[t + M_FLAGS] & MF_SHOOTABLE) == 0) { push(OP_CHLOST, m, 0, 0); push(OP_LOOKPL, m, 1, 0); return; }
      if ((g[m + M_FLAGS] & MF_JUSTATTACKED) != 0) { g[m + M_FLAGS] &= ~MF_JUSTATTACKED; if (!fastm()) { push(OP_NEWDIR, m, 0, 0); } return; }
      R = 0; push(OP_CHMELEE, m, 0, 0); if (ti(g[m + M_TYPE], TI_MELEE) != 0 && near(m)) { push(OP_SEE, m, t, 0); }
    }
    case OP_CHLOST: { if (R == 0) { push(OP_STATE, A, ti(g[A + M_TYPE], TI_SPAWN), 0); } }
    case OP_CHMELEE: {
      let m = A; let ty = g[m + M_TYPE]; if (R != 0) { snd(m, ti(ty, TI_ATKSND)); push(OP_STATE, m, ti(ty, TI_MELEE), 0); return; }
      R = 0; push(OP_CHSHOOT, m, 0, 0); if (ti(ty, TI_MISSILE) != 0 && (fastm() || g[m + M_COUNT] == 0)) { push(OP_DECIDE, m, 0, 0); push(OP_SEE, m, g[m + M_TARGET], 0); }
    }
    case OP_DECIDE: {     // chapter 06 section 3.2
      let m = A; if (R == 0) { return; } if ((g[m + M_FLAGS] & MF_JUSTHIT) != 0) { g[m + M_FLAGS] &= ~MF_JUSTHIT; return; }
      R = 0; if (g[m + M_REACT] != 0) { return; } let ty = g[m + M_TYPE]; var d = dist_to(m, g[m + M_TARGET]) - 64 * U; if (ti(ty, TI_MELEE) == 0) { d -= 128 * U; } d = d >> 16u;
      if (ty == MT_ARCH_VILE && d > 896) { return; } if (ty == MT_REVENANT) { if (d < 196) { return; } d = d >> 1u; }
      if (ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL) { d = d >> 1u; } d = min(d, 200); if (ty == MT_CYBERDEMON) { d = min(d, 160); }
      if (rnd() >= d) { R = 1; }
    }
    case OP_CHSHOOT: {
      let m = A; if (R != 0) { push(OP_JUSTATT, m, 0, 0); push(OP_STATE, m, ti(g[m + M_TYPE], TI_MISSILE), 0); return; }
      if (g[G_NET] != 0 && g[m + M_THRESH] == 0) { push(OP_CHNET, m, 0, 0); push(OP_SEE, m, g[m + M_TARGET], 0); } else { push(OP_CHWALK, m, 0, 0); }
    }
    case OP_JUSTATT: { g[A + M_FLAGS] |= MF_JUSTATTACKED; }
    case OP_CHNET: { push(OP_CHNET2, A, R, 0); if (R == 0) { push(OP_LOOKPL, A, 1, 0); } }
    default: {}
  }
}
fn step_mon2(op: i32) {
  switch (op) {
    case OP_CHNET2: { if (B != 0 || R == 0) { push(OP_CHWALK, A, 0, 0); } }
    case OP_CHWALK: { push(OP_CHNOISE, A, 0, 0); g[A + M_COUNT] -= 1; if (g[A + M_COUNT] < 0) { push(OP_NEWDIR, A, 0, 0); } else { push(OP_CHWALK2, A, 0, 0); push(OP_PMOVE, A, 0, 0); } }
    case OP_CHWALK2: { if (R == 0) { push(OP_NEWDIR, A, 0, 0); } }
    case OP_CHNOISE: { let s = ti(g[A + M_TYPE], TI_ACTSND); if (s != 0) { if (rnd() < 3) { snd(A, s); } } }
    // ---- walking
    case OP_PMOVE: {
      let m = A; let d = g[m + M_DIR]; R = 0; if (d == 8) { return; } if (d < 0 || d > 8) { g[G_FATAL] = 13; return; }
      var s = ti(g[m + M_TYPE], TI_SPEED); if ((g[m + M_FLAGS] & MF_FLOAT) == 0 && sq_at(g[m + M_X], g[m + M_Y]) == 1) { s = max(1, s >> 1u); }
      var dx = 0; var dy = 0; if (d == 0) { dx = U; } if (d == 4) { dx = -U; } if (d == 2) { dy = U; } if (d == 6) { dy = -U; } if (d == 1 || d == 7) { dx = 47000; } if (d == 3 || d == 5) { dx = -47000; } if (d == 1 || d == 3) { dy = 47000; } if (d == 5 || d == 7) { dy = -47000; }
      push(OP_PMOVE2, m, 0, 0); push(OP_TRYMOVE, m, g[m + M_X] + s * dx, g[m + M_Y] + s * dy);
    }
    case OP_PMOVE2: {
      let m = A; let fl = g[m + M_FLAGS]; if (R != 0) { g[m + M_FLAGS] = fl & ~MF_INFLOAT; if ((fl & MF_FLOAT) == 0) { g[m + M_Z] = g[m + M_FLOORZ]; } R = 1; return; }
      if ((fl & MF_FLOAT) != 0 && g[G_FLOATOK] != 0) { g[m + M_Z] += select(-4 * U, 4 * U, g[m + M_Z] < g[G_TMFLOOR]); g[m + M_FLAGS] |= MF_INFLOAT; R = 1; return; }
      if (g[G_NSPEC] == 0) { R = 0; return; } g[m + M_DIR] = 8; R = 0; push(OP_PMUSE, m, 0, 1);
    }
    case OP_PMUSE: { let good = B | select(R, 0, C != 0); let n = g[G_NSPEC] - 1; g[G_NSPEC] = n; if (n < 0) { R = good; return; } push(OP_PMUSE, A, good, 0); push(OP_USESPEC, g[SPECHIT + n], 0, A); }
    case OP_TRYWALK: { g[A + M_DIR] = B; push(OP_TRYWALK2, A, 0, 0); push(OP_PMOVE, A, 0, 0); }
    case OP_TRYWALK2: { if (R != 0) { g[A + M_COUNT] = rnd() & 15; R = 1; } }
    case OP_NEWDIR: {     // A monster B stage C old D back E, F first and second wish H place in the round
      let m = A; var st = B; var old = C; var back = D; var d1 = E; var d2 = F; var k = H; if (st > 0 && R != 0) { return; }
      let t = g[m + M_TARGET]; if (t == 0) { g[G_FATAL] = 10; return; } let dx = g[t + M_X] - g[m + M_X]; let dy = g[t + M_Y] - g[m + M_Y]; var go = -1;
      loop {
        switch (st) {
          case 0: { old = g[m + M_DIR]; back = select(8, (old + 4) & 7, old != 8); d1 = select(select(8, 4, dx < -10 * U), 0, dx > 10 * U); d2 = select(select(8, 2, dy > 10 * U), 6, dy < -10 * U);
            if (d1 != 8 && d2 != 8) { let g1 = select(select(1, 7, dy < 0), select(3, 5, dy < 0), dx < 0); if (g1 != back) { go = g1; } } st = 1; }
          case 1: { if (rnd() > 200 || abs(dy) > abs(dx)) { let s = d1; d1 = d2; d2 = s; } if (d1 == back) { d1 = 8; } if (d2 == back) { d2 = 8; } if (d1 != 8) { go = d1; } st = 2; }
          case 2: { if (d2 != 8) { go = d2; } st = 3; }
          case 3: { if (old != 8) { go = old; } st = 4; }
          case 4: { st = select(6, 5, (rnd() & 1) != 0); k = select(7, 0, st == 5); }
          case 5: { if (k > 7) { st = 7; } else { if (k != back) { go = k; } k++; } }
          case 6: { if (k < 0) { st = 7; } else { if (k != back) { go = k; } k--; } }
          case 7: { if (back != 8) { go = back; } st = 8; }
          default: { g[m + M_DIR] = 8; return; }
        }
        if (go >= 0) { push7(OP_NEWDIR, m, st, old, back, d1, d2, k); push(OP_TRYWALK, m, go, 0); return; }
      }
    }
    // ---- attacks
    case A_FACE_TARGET: { face(A); }
    case A_ZOMBIEMAN_SHOT, A_SHOTGUN_GUY_SHOT, A_CHAINGUNNER_SHOT: {
      if (g[A + M_TARGET] == 0) { return; } face(A); snd(A, select(sfx_shotgn, sfx_pistol, op == A_ZOMBIEMAN_SHOT));
      push5(OP_MBULLETS, A, select(1, 3, op == A_SHOTGUN_GUY_SHOT), g[A + M_ANG], 0, 1); push5(OP_AIM, A, g[A + M_ANG], 2048 * U, 1, 0);
    }
    case OP_MBULLETS: { let sl = select(D, R, E != 0); if (B == 0) { return; } push5(OP_MBULLETS, A, B - 1, C, sl, 0); let an = C + (subr() << 20u); let d = (rnd() % 5 + 1) * 3; push7(OP_SHOOT, A, an, 2048 * U, sl, d, 24 | 512, 0); }
    default: {}
  }
}
fn step_mon3(op: i32) {
  switch (op) {
    case A_CHAINGUNNER_KEEPS_FIRING, A_MASTERMIND_KEEPS_FIRING: {
      face(A); if (rnd() < select(10, 40, op == A_CHAINGUNNER_KEEPS_FIRING)) { return; } let t = g[A + M_TARGET]; R = 0; push(OP_KEEP, A, 0, 0); if (t != 0 && g[t + M_HEALTH] > 0) { push(OP_SEE, A, t, 0); }
    }
    case OP_KEEP: { if (R == 0) { push(OP_STATE, A, ti(g[A + M_TYPE], TI_SEE), 0); } }
    case A_IMP_ATTACK, A_DEMON_BITE, A_CACODEMON_ATTACK, A_BARON_ATTACK, A_REVENANT_PUNCH: {
      if (g[A + M_TARGET] == 0) { return; } if (op != A_BARON_ATTACK) { face(A); } R = 0; push(OP_CLAW, A, op, 0); if (near(A)) { push(OP_SEE, A, g[A + M_TARGET], 0); }
    }
    case OP_CLAW: {
      let t = g[A + M_TARGET]; if (R == 0) { var mt = 0; if (B == A_IMP_ATTACK) { mt = MT_IMP_SHOT; } if (B == A_CACODEMON_ATTACK) { mt = MT_CACODEMON_SHOT; } if (B == A_BARON_ATTACK) { mt = MT_BARON_SHOT; } if (mt != 0) { push(OP_MISSILE, A, mt, 0); } return; }
      var d = 0; switch (B) { case A_IMP_ATTACK: { snd(A, sfx_claw); d = (rnd() % 8 + 1) * 3; } case A_DEMON_BITE: { d = (rnd() % 10 + 1) * 4; } case A_CACODEMON_ATTACK: { d = (rnd() % 6 + 1) * 10; }
        case A_BARON_ATTACK: { snd(A, sfx_claw); d = (rnd() % 8 + 1) * 10; } default: { d = (rnd() % 10 + 1) * 6; snd(A, sfx_skepch); } }
      push5(OP_DAMAGE, t, A, A, d, 0); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 32, 2, 0);
    }
    case A_CYBERDEMON_ROCKET: { if (g[A + M_TARGET] != 0) { face(A); push(OP_MISSILE, A, MT_ROCKET, 0); } }
    case A_ARACHNOTRON_SHOT: { if (g[A + M_TARGET] != 0) { face(A); push(OP_MISSILE, A, MT_ARACHNOTRON_SHOT, 0); } }
    case OP_MISSILE: {    // A monster B type C how much higher D target, if not the monster's own
      let t = select(select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0), D, D != 0); let z = g[A + M_Z] + C; let m = spawn(g[A + M_X], g[A + M_Y], z + 32 * U, B); g[G_MISS] = m; snd(m, ti(B, TI_SEESND)); g[m + M_TARGET] = A;
      var an = r2a(g[t + M_X] - g[A + M_X], g[t + M_Y] - g[A + M_Y]); if ((g[t + M_FLAGS] & MF_SHADOW) != 0) { an += subr() << 20u; } turn_to(m, an);
      g[m + M_MZ] = (g[t + M_Z] - z) / max(1, dist_to(A, t) / max(1, ti(B, TI_SPEED))); push(OP_MISSCHK, m, 0, 0);
    }
    case A_REVENANT_SWING: { if (g[A + M_TARGET] != 0) { face(A); snd(A, sfx_skeswg); } }
    case A_REVENANT_LAUNCH: { if (g[A + M_TARGET] != 0) { face(A); push(OP_HOMESET, g[A + M_TARGET], 0, 0); push(OP_MISSILE, A, MT_REVENANT_MISSILE, 16 * U); } }
    case OP_HOMESET: { let m = g[G_MISS]; g[m + M_X] += g[m + M_MX]; g[m + M_Y] += g[m + M_MY]; g[m + M_TRACER] = A; }
    case A_HOMING: {
      let m = A; if ((g[G_GAMECLOCK] & 3) != 0) { return; } puff(g[m + M_X], g[m + M_Y], g[m + M_Z]);
      let s = spawn(g[m + M_X] - g[m + M_MX], g[m + M_Y] - g[m + M_MY], g[m + M_Z], MT_SMOKE); g[s + M_MZ] = U; shorten(s, 3); let t = g[m + M_TRACER]; if (t == 0) { return; } if (g[t + M_HEALTH] <= 0) { return; }
      let to = r2a(g[t + M_X] - g[m + M_X], g[t + M_Y] - g[m + M_Y]); var an = g[m + M_ANG];
      if (to != an) { if (u32(to - an) > 0x80000000u) { an -= 0x0C000000; if (u32(to - an) < 0x80000000u) { an = to; } } else { an += 0x0C000000; if (u32(to - an) > 0x80000000u) { an = to; } } } turn_to(m, an);
      let n = max(1, dist_to(m, t) / ti(g[m + M_TYPE], TI_SPEED)); let cl = (g[t + M_Z] + 40 * U - g[m + M_Z]) / n; g[m + M_MZ] += select(U / 8, -U / 8, cl < g[m + M_MZ]);
    }
    case A_MANCUBUS_READY: { face(A); snd(A, sfx_manatk); }
    case A_MANCUBUS_VOLLEY_1, A_MANCUBUS_VOLLEY_2, A_MANCUBUS_VOLLEY_3: {
      face(A); let w = 0x08000000; var a = w; var b = w; var c = 0; if (op == A_MANCUBUS_VOLLEY_2) { a = -w; b = -2 * w; } if (op == A_MANCUBUS_VOLLEY_3) { a = 0; b = w / 2; c = -w / 2; }
      g[A + M_ANG] += a; push(OP_TURNMISS, b, 0, 0); push(OP_MISSILE, A, MT_MANCUBUS_SHOT, 0); if (c != 0) { push(OP_TURNMISS, c, 0, 0); } push(OP_MISSILE, A, MT_MANCUBUS_SHOT, 0);
    }
    default: {}
  }
}
fn step_mon4(op: i32) {
  switch (op) {
    case OP_TURNMISS: { let m = g[G_MISS]; turn_to(m, g[m + M_ANG] + A); }
    case A_ARCH_VILE_START: { snd(A, sfx_vilatk); }
    case A_ARCH_VILE_MARK: { let t = g[A + M_TARGET]; if (t == 0) { return; } face(A); let f = spawn(g[t + M_X], g[t + M_X], g[t + M_Z], MT_ARCH_VILE_FIRE); g[A + M_TRACER] = f; g[f + M_TARGET] = A; g[f + M_TRACER] = t; push(A_FIRE_FOLLOWS, f, 0, 0); }
    case A_FIRE_FOLLOWS, A_FIRE_FOLLOWS_WITH_CRACKLE, A_FIRE_STARTS: {
      if (op == A_FIRE_FOLLOWS_WITH_CRACKLE) { snd(A, sfx_flame); } if (op == A_FIRE_STARTS) { snd(A, sfx_flamst); }
      let t = g[A + M_TRACER]; if (t == 0) { return; } push(OP_FIREMOVE, A, t, 0); push(OP_SEE, select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0), t, 0);
    }
    case OP_FIREMOVE: { if (R == 0) { return; } unlink(A); g[A + M_X] = g[B + M_X] + 24 * fcos(g[B + M_ANG]); g[A + M_Y] = g[B + M_Y] + 24 * fsin(g[B + M_ANG]); g[A + M_Z] = g[B + M_Z]; linkmo(A); }
    case A_ARCH_VILE_BLAST: { let t = g[A + M_TARGET]; if (t == 0) { return; } face(A); push(OP_VILE2, A, t, 0); push(OP_SEE, A, t, 0); }
    case OP_VILE2: { if (R == 0) { return; } snd(A, sfx_barexp); push(OP_VILE3, A, B, 0); push5(OP_DAMAGE, B, A, A, 20, 0); push5(OP_SPLAT, g[B + M_X], g[B + M_Y], 96, 2, 0); }
    case OP_VILE3: {
      if ((g[A + M_FLAGS] & MF_SURR) != 0) { return; } g[B + M_MZ] = 1000 * U / ti(g[B + M_TYPE], TI_MASS); let f = g[A + M_TRACER]; if (f == 0) { return; }
      let an = g[A + M_ANG]; g[f + M_X] = g[B + M_X] - 24 * fcos(an); g[f + M_Y] = g[B + M_Y] - 24 * fsin(an); push7(OP_BLAST, f, A, 70, 0, IMIN, 0, 0);
    }
    case A_LOST_SOUL_CHARGE: { charge(A); }
    case A_PAIN_ELEMENTAL_ATTACK: {
      if (g[A + M_TARGET] == 0) { return; } face(A); var n = 0; for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && g[o + M_TYPE] == MT_LOST_SOUL) { n++; } } if (n > 20) { return; }
      let st = 4 * U + 3 * (ti(MT_PAIN_ELEMENTAL, TI_RADIUS) + ti(MT_LOST_SOUL, TI_RADIUS)) / 2; let an = g[A + M_ANG]; let s = spawn(g[A + M_X] + mul(st, fcos(an)), g[A + M_Y] + mul(st, fsin(an)), g[A + M_Z] + 8 * U, MT_LOST_SOUL);
      push(OP_SPIT2, A, s, 0); push(OP_TRYMOVE, s, g[s + M_X], g[s + M_Y]);
    }
    case OP_SPIT2: { if (R == 0) { push5(OP_DAMAGE, B, A, A, 10000, 0); } else { g[B + M_TARGET] = g[A + M_TARGET]; charge(B); } }
    case A_PAIN_SOUND: { snd(A, ti(g[A + M_TYPE], TI_PAINSND)); }
    case A_BECOME_PASSABLE: { g[A + M_FLAGS] &= ~MF_SOLID; }
    default: {}
  }
}
fn step_mon5(op: i32) {
  switch (op) {
    case A_DEATH_CRY: { if (!is_monster(A)) { snd(A, ti(g[A + M_TYPE], TI_DEATHSND)); } }
    case A_EXPLODE: {
      let o = g[A + M_TARGET]; push7(OP_BLAST, A, o, 128, 0, IMIN, 0, 0);
      if (g[A + M_TYPE] == MT_BARREL) { let p = select(0, pl_of(o), o != 0); push5(OP_SPLAT, g[A + M_X], g[A + M_Y], 128, select(2, 1, p != 0), p); }
    }
    // ---- the Icon of Sin
    case A_ICON_WAKES: { var n = 0; for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && g[o + M_TYPE] == MT_CUBE_TARGET && n < 32) { g[ICONT + n] = o; n++; } } g[G_NICON] = n; g[G_ICONAT] = 0; snd0(sfx_bossit); }
    case A_ICON_PAIN: { snd0(sfx_bospn); }
    case A_ICON_DEATH_EXPLOSIONS: { push(OP_ICLOOP, A, g[A + M_X] - 196 * U, 0); }
    case OP_ICLOOP: { if (B >= g[A + M_X] + 320 * U) { snd0(sfx_bosdth); return; } push(OP_ICLOOP, A, B + 8 * U, 0); push(OP_ICEXP, B, g[A + M_Y] - 320 * U, 0); }
    case OP_ICEXP: { let m = spawn(A, B, 128 + rnd() * 2 * U, MT_ROCKET); g[m + M_MZ] = rnd() * 512; push(OP_SHORT7, m, 0, 0); push(OP_STATE, m, 799, 0); }
    case OP_SHORT7: { shorten(A, 7); }
    case A_ICON_EXPLOSION_AGAIN: { push(OP_ICEXP, g[A + M_X] + subr() * 2048, g[A + M_Y], 0); }
    case A_ICON_ENDS_LEVEL: { exit_level(false); }
    case A_SPIT_CUBE: {
      g[G_ICFLIP] ^= 1; if (g[G_SKILL] <= 1 && g[G_ICFLIP] == 0) { return; } if (g[G_NICON] == 0) { return; }
      let t = g[ICONT + g[G_ICONAT]]; g[G_ICONAT] = (g[G_ICONAT] + 1) % g[G_NICON]; push(OP_CUBESET, A, t, 0); push5(OP_MISSILE, A, MT_SPAWN_CUBE, 0, t, 0);
    }
    case OP_CUBESET: { let m = g[G_MISS]; g[m + M_TARGET] = B; let my = g[m + M_MY]; let tc = stf(g[m + M_STATE], 2); if (my != 0 && tc != 0) { g[m + M_REACT] = (g[B + M_Y] - g[A + M_Y]) / my / tc; } snd0(sfx_bospit); }
    case A_CUBE_FLIES, A_CUBE_FLIES_WITH_SOUND: {
      if (op == A_CUBE_FLIES_WITH_SOUND) { snd(A, sfx_boscub); } g[A + M_REACT] -= 1; if (g[A + M_REACT] != 0) { return; }
      let t = select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0); let x = g[t + M_X]; let y = g[t + M_Y]; let z = g[t + M_Z]; let f = spawn(x, y, z, MT_SPAWN_FIRE); snd(f, sfx_telept); let r = rnd(); var k = MT_BARON;
      if (r < 50) { k = MT_IMP; } else if (r < 90) { k = MT_DEMON; } else if (r < 120) { k = MT_SPECTRE; } else if (r < 130) { k = MT_PAIN_ELEMENTAL; } else if (r < 160) { k = MT_CACODEMON; } else if (r < 162) { k = MT_ARCH_VILE; } else if (r < 172) { k = MT_REVENANT; } else if (r < 192) { k = MT_ARACHNOTRON; } else if (r < 222) { k = MT_MANCUBUS; } else if (r < 246) { k = MT_HELL_KNIGHT; }
      let m = spawn(x, y, z, k); push(OP_REMOVE, A, 0, 0); push(OP_TELEMOVE, m, x, y); push(OP_CUBE2, m, 0, 0); push(OP_LOOKPL, m, 1, 0);
    }
    default: {}
  }
}
fn step_mon6(op: i32) {
  switch (op) {
    case OP_CUBE2: { if (R != 0) { push(OP_STATE, A, ti(g[A + M_TYPE], TI_SEE), 0); } }
    default: {}
  }
}
