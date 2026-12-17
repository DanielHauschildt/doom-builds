// The order of a tic, the start of games and levels, recordings (chapters 01, 04 and 12)
fn fast_rules(nm: bool) {
  let was = g[G_PREVSKILL] == 4;
  if (g[G_FAST] != 0 || (nm && !was)) { for (var s = 477; s <= 489; s++) { let q = T_STATES + s * 8 + 2; g[q] = g[q] >> 1u; } shot_speed(20, 20); }
  else if (was && !nm) { for (var s = 477; s <= 489; s++) { let q = T_STATES + s * 8 + 2; g[q] *= 2; } shot_speed(15, 10); }
}
fn shot_speed(a: i32, b: i32) { g[T_THINGS + MT_BARON_SHOT * TIS + TI_SPEED] = a * U; g[T_THINGS + MT_CACODEMON_SHOT * TIS + TI_SPEED] = b * U; g[T_THINGS + MT_IMP_SHOT * TIS + TI_SPEED] = b * U; }
fn sky_texture() { var n = 0; if (g[G_EDITION] == 3) { n = select(select(1, 2, g[G_MAP] >= 12), 3, g[G_MAP] >= 21); } else { n = select(1, g[G_EPISODE], g[G_EPISODE] >= 1 && g[G_EPISODE] <= 4); } g[G_SKYTEX] = texnum(vec2(0x30594b53 + (n << 24u), 0)); }
fn next_map() {
  let m = g[G_MAP]; let sec = g[G_SECRETEXIT] != 0; g[G_LASTMAP] = m; if (g[G_NEXTMAP] == 0) { g[G_NEXTMAP] = 1; }
  if (g[G_EDITION] == 3) {
    if (sec) { if (m == 15) { g[G_NEXTMAP] = 31; } if (m == 31) { g[G_NEXTMAP] = 32; } } else { g[G_NEXTMAP] = select(m + 1, 16, m == 31 || m == 32); }
  } else if (sec) { g[G_NEXTMAP] = 9; }
  else if (m == 9) { switch (g[G_EPISODE]) { case 1: { g[G_NEXTMAP] = 4; } case 2: { g[G_NEXTMAP] = 6; } case 3: { g[G_NEXTMAP] = 7; } case 4: { g[G_NEXTMAP] = 3; } default: {} } }
  else { g[G_NEXTMAP] = m + 1; }
}
fn demo_end() {
  g[G_DEMO] = 0; if (g[G_DEMOONCE] != 0) { g[G_QUIT] = 1; sp = STACK; return; }
  g[G_NET] = 0; g[G_DM] = 0; g[G_NOMON] = 0; g[G_RESPOPT] = 0; g[G_FAST] = 0; for (var i = 1; i < 4; i++) { g[plofs(i) + P_IN] = 0; } g[G_CONSOLE] = 0; g[G_TITLENEXT] = 1;
}
fn step_main1(op: i32) {
  switch (op) {
    case OP_TIC: {
      push(OP_TICEND, 0, 0, 0); push(OP_PHASE, 0, 0, 0); push(OP_COMMANDS, 0, 0, 0); push(OP_ACTION, 0, 0, 0); g[G_SNDN] = 0;
      for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] != 0 && g[p + P_LIFE] == 2 && g[G_PHASE] == 1) { g[G_ACTION] = GA_LOADLEVEL; } }
    }
    case OP_ACTION: {
      let a = g[G_ACTION]; if (a == GA_NONE) { return; } g[G_ACTION] = GA_NONE; push(OP_ACTION, 0, 0, 0);
      switch (a) {
        case GA_LOADLEVEL: { push(OP_LEVEL, 0, 0, 0); }
        case GA_NEWGAME: {
          g[G_DEMO] = 0; g[G_NET] = 0; g[G_DM] = 0; for (var i = 1; i < 4; i++) { g[plofs(i) + P_IN] = 0; } g[PL + P_IN] = 1; g[G_CONSOLE] = 0; if (g[G_KEEPOPT] == 0) { g[G_RESPOPT] = 0; g[G_FAST] = 0; g[G_NOMON] = 0; } g[G_KEEPOPT] = 0;
          push(OP_INITGAME, g[G_NSKILL], g[G_NEPI], g[G_NMAP]);
        }
        case GA_PLAYDEMO: {
          let d = g[G_DEMOPOS]; if (wb(d) != 109) { g[G_FATAL] = 20; return; }
          g[G_DM] = wb(d + 4); g[G_RESPOPT] = wb(d + 5); g[G_FAST] = wb(d + 6); g[G_NOMON] = wb(d + 7); g[G_CONSOLE] = wb(d + 8) & 3; for (var i = 0; i < 4; i++) { g[plofs(i) + P_IN] = select(0, 1, wb(d + 9 + i) != 0); }
          g[G_NET] = select(0, 1, wb(d + 10) != 0 || g[G_SOLONET] != 0); g[G_DP] = d + 13; g[G_USERGAME] = 0; push(OP_SETDEMO, 1, 0, 0); push(OP_INITGAME, wb(d + 1), wb(d + 2), wb(d + 3));
        }
        case GA_COMPLETED: {
          for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] == 0) { continue; } for (var k = 0; k < 12; k++) { g[p + P_KEYS + k] = 0; } g[g[p + P_MO] + M_FLAGS] &= ~MF_SHADOW; g[p + P_XLIGHT] = 0; g[p + P_FIXCM] = 0; g[p + P_RED] = 0; g[p + P_BONUS] = 0; }
          g[G_AMAP] = 0; if (g[G_EDITION] != 3) { if (g[G_MAP] == 8) { g[G_ACTION] = GA_VICTORY; return; } if (g[G_MAP] == 9) { for (var i = 0; i < 4; i++) { g[plofs(i) + P_DIDSEC] = 1; } } }
          next_map(); g[G_PHASE] = 2; g[G_WISTART] = 1;
        }
        case GA_VICTORY: { g[G_PHASE] = 3; g[G_FINSTART] = 1; }
        case GA_WORLDDONE: { g[G_MAP] = g[G_NEXTMAP]; push(OP_LEVEL, 0, 0, 0); }
        default: {}
      }
    }
    case OP_SETDEMO: { g[G_DEMO] = A; }
    case OP_INITGAME: {   // A skill B episode C map
      g[G_PAUSED] = 0; g[G_PREVSKILL] = g[G_SKILL]; g[G_SKILL] = min(A, 4); var e = B; if (g[G_EDITION] == 2) { if (e == 0) { e = 4; } } else if (g[G_EDITION] < 2) { e = clamp(e, 1, 3); if (g[G_EDITION] == 0) { e = 1; } } else if (e < 1) { e = 1; }
      var m = max(C, 1); if (g[G_EDITION] != 3) { m = min(m, 9); } g[G_EPISODE] = e; g[G_MAP] = m; g[G_RND] = 0; g[G_RND2] = 0; g[G_RESPAWN] = select(0, 1, g[G_SKILL] == 4 || g[G_RESPOPT] != 0);
      fast_rules(g[G_SKILL] == 4); for (var i = 0; i < 4; i++) { g[plofs(i) + P_LIFE] = 2; } g[G_DEMO] = 0; g[G_AMAP] = 0; g[G_USERGAME] = 1; sky_texture(); push(OP_LEVEL, 0, 0, 0);
    }
    case OP_LEVEL: {
      g[G_PHASE] = 1; g[G_WIPE] = 1; g[G_PAUSED] = 0; clock = 0; g[G_CLOCK] = 0; g[G_TOTKILL] = 0; g[G_TOTITEM] = 0; g[G_TOTSECRET] = 0; g[G_NDMS] = 0; g[G_IQH] = 0; g[G_IQT] = 0; g[G_LEFT] = 0; g[G_COUNTDOWN] = -1; g[G_HADMON] = 0; g[G_ICON] = 0; g[G_WMN] = 0; g[G_LTARGET] = 0; g[G_TMTHING] = 0; g[G_LEVTIC] = 0;
      for (var i = 0; i < 4; i++) { let p = plofs(i); for (var k = 0; k < 4; k++) { g[p + P_FRAGS + k] = 0; } g[p + P_KILLS] = 0; g[p + P_ITEMS] = 0; g[p + P_SECRETS] = 0; g[p + P_ATTACKER] = 0; g[p + P_MO] = NULLMO; g[p + P_DIVE] = 0; g[p + P_PROT] = 0; g[p + P_GIVEUP] = 0; g[p + P_HOLD] = 0; g[p + P_BLUE] = 0; g[p + P_DIVET] = 0; g[p + P_SQ] = 0; }
      g[plofs(g[G_CONSOLE]) + P_VIEWZ] = 1; g[G_VIEWPL] = g[G_CONSOLE]; g[G_SNDN] = 0; g[G_SNDRESET] = 1; free_pool(); g[G_LOADREQ] = 1; g[G_LSTAGE] = 0; g[G_LI] = 0; push(OP_THINGS, 0, 0, 0);
    }
    case OP_THINGS: {
      for (var i = A; i < g[G_NUMTHINGS]; i++) {
        if (fuel < 0) { push(OP_THINGS, i, 0, 0); return; }
        let q = g[G_THINGPOS] + i * 10; let x = ws(q); let y = ws(q + 2); let a = ws(q + 4); let n = ws(q + 6); let o = ws(q + 8);
        if (g[G_EDITION] != 3 && ((n >= 64 && n <= 69) || n == 71 || n == 84 || n == 88 || n == 89)) { break; }
        if (n == 11) { let k = g[G_NDMS]; if (k < 10) { g[DMST + k * 3] = x; g[DMST + k * 3 + 1] = y; g[DMST + k * 3 + 2] = a; g[G_NDMS] = k + 1; } continue; } if (n <= 0) { continue; }
        if (n <= 4) { let p = plofs(n - 1); g[p + P_SX] = x; g[p + P_SY] = y; g[p + P_SA] = a; g[p + P_SVALID] = 1; if (g[G_DM] == 0) { push(OP_THINGS, i + 1, 0, 0); push5(OP_SPAWNPL, n - 1, x, y, a, 0); return; } continue; }
        if ((o & 16) != 0 && g[G_NET] == 0) { continue; } let sk = g[G_SKILL]; let bit = select(select(1 << u32(sk - 1), 4, sk == 4), 1, sk == 0); if ((o & bit) == 0) { continue; }
        var t = -1; for (var k = 0; k < 137; k++) { if (ti(k, TI_NUM) == n) { t = k; break; } } if (t < 0) { g[G_FATAL] = 21; return; } fuel -= 100;
        let f = ti(t, TI_FLAGS); if (g[G_DM] != 0 && (f & MF_NOTDM) != 0) { continue; } if (g[G_NOMON] != 0 && (t == MT_LOST_SOUL || (f & MF_COUNTKILL) != 0)) { continue; }
        let m = spawn(x << 16u, y << 16u, select(ONFLOOR, ONCEIL, (f & MF_SPAWNCEILING) != 0), t); g[m + M_SPX] = x; g[m + M_SPY] = y; g[m + M_SPANG] = a; g[m + M_SPTYPE] = n; g[m + M_SPOPT] = o;
        if (g[m + M_TICS] > 0) { g[m + M_TICS] = 1 + rnd() % g[m + M_TICS]; } if ((f & MF_COUNTKILL) != 0) { g[G_TOTKILL] += 1; } if ((f & MF_COUNTITEM) != 0) { g[G_TOTITEM] += 1; } g[m + M_ANG] = ANG45 * (a / 45); if ((o & 8) != 0) { g[m + M_FLAGS] |= MF_AMBUSH; }
        if (t == MT_ICON_OF_SIN) { g[G_ICON] = 1; }
      }
      push(OP_LEVELEND, 0, 0, 0); push(OP_SPECIALS, 0, 0, 0); push(OP_DMPLAYERS, 0, 0, 0);
    }
    case OP_DMPLAYERS: {  // A player
      if (A == 4 || g[G_DM] == 0) { return; } push(OP_DMPLAYERS, A + 1, 0, 0); let p = plofs(A); if (g[p + P_IN] == 0) { return; } let n = g[G_NDMS]; if (n < 4) { g[G_FATAL] = 22; return; }
      for (var i = 0; i < 20; i++) { let q = DMST + (rnd() % n) * 3; var ok = true; for (var j = 0; j < A; j++) { let o = plofs(j); if (g[o + P_IN] != 0 && g[g[o + P_MO] + M_X] == g[q] << 16u && g[g[o + P_MO] + M_Y] == g[q + 1] << 16u) { ok = false; } } if (ok) { push5(OP_SPAWNPL, A, g[q], g[q + 1], g[q + 2], 0); return; } }
      push5(OP_SPAWNPL, A, g[p + P_SX], g[p + P_SY], g[p + P_SA], 0);
    }
    case OP_LEVELEND: { g[G_HADMON] = select(0, 1, g[G_LEFT] > 0); g[G_IQH] = 0; g[G_IQT] = 0; for (var i = 0; i < 4; i++) { if (g[plofs(i) + P_IN] != 0 && g[plofs(i) + P_MO] == NULLMO) { g[G_FATAL] = 23; } } }
    case OP_COMMANDS: {
      for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] == 0) { continue; }
        if (g[G_DEMO] != 0) { let d = g[G_DP]; if (d >= g[G_DE] || wb(d) == 128) { demo_end(); if (g[G_QUIT] != 0) { return; } if (g[p + P_IN] == 0) { continue; } }
          else { g[p + P_CF] = (wb(d) << 24u) >> 24u; g[p + P_CS] = (wb(d + 1) << 24u) >> 24u; g[p + P_CT] = (wb(d + 2) << 24u) >> 16u; g[p + P_CB] = wb(d + 3); g[G_DP] = d + 4; continue; } }
        if (i == g[G_CONSOLE]) { g[p + P_CF] = g[G_CMDF]; g[p + P_CS] = g[G_CMDS]; g[p + P_CT] = g[G_CMDT]; g[p + P_CB] = g[G_CMDB]; g[G_CMDB] = 0; }
      }
      g[G_RECCMD] = (g[PL + P_CF] & 255) | ((g[PL + P_CS] & 255) << 8u) | (((g[PL + P_CT] >> 8u) & 255) << 16u) | (g[PL + P_CB] << 24u);
      for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] != 0 && (g[p + P_CB] & 128) != 0) { if ((g[p + P_CB] & 3) == 1) { g[G_PAUSED] ^= 1; } if ((g[p + P_CB] & 3) == 2 && g[G_DEMO] == 0) { g[G_SAVEREQ] = ((g[p + P_CB] >> 2u) & 7) + 1; } } }
    }
    case OP_PHASE: {
      if (g[G_PHASE] != 1) { return; } if (g[G_PAUSED] != 0) { return; } if (g[G_MENU] != 0 && g[G_NET] == 0 && g[G_DEMO] == 0 && g[plofs(g[G_CONSOLE]) + P_VIEWZ] != 1) { return; }
      if (g[G_NFREE] < 1500) { collect(); } push(OP_ENDTIC, 0, 0, 0); push(OP_THINKERS, 0, 0, 0); for (var i = 3; i >= 0; i--) { push(OP_PLAYER, plofs(i), 0, 0); }
    }
    case OP_THINKERS: { push(OP_THINK, g[G_HEAD], 0, 0); }
    case OP_THINK: {      // A next in the order, or with B the one that has just had its turn
      var t = A; if (B != 0) { t = g[A + M_TNEXT]; if (g[A] == 0) { unlist(A); } }
      let nm = g[G_RESPAWN] != 0;
      for (; t != 0;) {
        fuel--; let k = g[t]; if (k == 0) { let n = g[t + M_TNEXT]; unlist(t); t = n; continue; }
        if (k == K_MOBJ) {
          if ((g[t + M_MX] | g[t + M_MY] | g[t + M_MZ]) == 0 && (g[t + M_FLAGS] & MF_SKULLFLY) == 0 && g[t + M_Z] == g[t + M_FLOORZ]) {
            let c = g[t + M_TICS]; if (c == -1 && !nm) { t = g[t + M_TNEXT]; continue; } if (c > 1) { g[t + M_TICS] = c - 1; t = g[t + M_TNEXT]; continue; }
          }
          push(OP_THINK, t, 1, 0); push(OP_MOBJZ, t, 0, 0); if (g[t + M_MX] != 0 || g[t + M_MY] != 0 || (g[t + M_FLAGS] & MF_SKULLFLY) != 0) { push(OP_XY, t, 0, 0); } return;
        }
        push(OP_THINK, t, 1, 0);
        switch (k) { case K_DOOR: { push(OP_DOOR, t, 0, 0); } case K_FLOOR: { push(OP_FLOOR, t, 0, 0); } case K_CEIL: { push(OP_CEIL, t, 0, 0); } case K_LIFT: { push(OP_LIFT, t, 0, 0); } default: { push(OP_LIGHT, t, 0, 0); } } return;
      }
    }
    case OP_TICEND: { g[G_TICDONE] = 1; g[G_LEVTIC] += 1; }
    default: {}
  }
}
fn step_main2(op: i32) {
  switch (op) {
    case OP_LIGHT: { let k = g[A]; let s = g[A + V_0]; let li = g[s + C_LIGHT];
      if (k == K_GLOW) { let d = g[A + V_3]; let v = li + 8 * d; g[s + C_LIGHT] = v; if (d == -1) { if (v <= g[A + V_1]) { g[s + C_LIGHT] = v + 8; g[A + V_3] = 1; } } else if (v >= g[A + V_2]) { g[s + C_LIGHT] = v - 8; g[A + V_3] = -1; } return; }
      let c = g[A + V_1] - 1; g[A + V_1] = c; if (c != 0) { return; }
      if (k == K_BROKEN) { if (li == g[A + V_2]) { g[s + C_LIGHT] = g[A + V_3]; g[A + V_1] = (rnd() & g[A + V_5]) + 1; } else { g[s + C_LIGHT] = g[A + V_2]; g[A + V_1] = (rnd() & g[A + V_4]) + 1; } }
      else if (k == K_STROBE) { if (li == g[A + V_2]) { g[s + C_LIGHT] = g[A + V_3]; g[A + V_1] = g[A + V_5]; } else { g[s + C_LIGHT] = g[A + V_2]; g[A + V_1] = g[A + V_4]; } }
      else { let a = (rnd() & 3) * 16; if (li - a < g[A + V_3]) { g[s + C_LIGHT] = g[A + V_3]; } else { g[s + C_LIGHT] = g[A + V_2] - a; } g[A + V_1] = 4; }
    }
    default: {}
  }
}
