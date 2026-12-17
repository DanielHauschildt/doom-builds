// The player: turns, weapons, items, damage, surrender, being covered (chapters 04 and 07, variant sections 1 to 6)
fn wpn(w: i32, f: i32) -> i32 { return g[T_WEAPONS + w * 8 + f]; }    // 0 ammo 1 raise 2 lower 3 ready 4 fire 5 flash
fn cost(w: i32) -> i32 { switch (w) { case 1, 3, 5: { return 2; } case 2: { return 12; } case 4: { return 20; } case 7: { return 1; } case 8: { return 24; } default: { return 0; } } }
fn enough(p: i32) -> bool { return g[p + P_AMMO] >= cost(g[p + P_READY]); }
fn owned(p: i32, w: i32) -> bool { return g[p + P_OWN + w] != 0 && (w != 6 || g[p + P_METER] >= 100); }
fn pick(p: i32) -> i32 {
  if (owned(p, 5) && g[G_EDITION] != 0) { return 5; } if (owned(p, 8) && g[G_EDITION] == 3) { return 8; }
  if (owned(p, 3)) { return 3; } if (owned(p, 2)) { return 2; } if (owned(p, 1)) { return 1; } if (owned(p, 7)) { return 7; } if (owned(p, 4)) { return 4; } return 0;
}
fn tank(p: i32, n: i32) -> bool { if (g[p + P_AMMO] == g[p + P_MAXA]) { return false; } g[p + P_AMMO] = min(g[p + P_AMMO] + n, g[p + P_MAXA]); return true; }
fn heal(p: i32, n: i32, top: i32) -> bool { if (top == 100 && g[p + P_HEALTH] >= 100) { return false; } g[p + P_HEALTH] = min(g[p + P_HEALTH] + n, top); g[g[p + P_MO] + M_HEALTH] = g[p + P_HEALTH]; return true; }
fn armor(p: i32, c: i32) -> bool { if (g[p + P_ARMOR] >= 100 * c) { return false; } g[p + P_ATYPE] = c; g[p + P_ARMOR] = 100 * c; return true; }
fn touch_item(it: i32, mo: i32) {
  let dz = g[it + M_Z] - g[mo + M_Z]; if (dz > g[mo + M_HEIGHT] || dz < -8 * U || g[mo + M_HEALTH] <= 0) { return; }
  let p = pl_of(mo); if (p == 0) { return; }
  var ok = true; var m = 0; var s = sfx_itemup; var wp = -1; var key = -1; let drop = (g[it + M_FLAGS] & MF_DROPPED) != 0; let net = g[G_NET] != 0;
  let small = select(20, 10, drop);
  let spr = g[it + M_SPRITE];
  if (spr < SPR_STIM) { switch (spr) {
    case SPR_ARM1: { ok = armor(p, 1); m = TX_PICKUP_GREEN_ARMOR; }
    case SPR_ARM2: { ok = armor(p, 2); m = TX_PICKUP_BLUE_ARMOR; }
    case SPR_BON1: { ok = heal(p, 1, 200); m = TX_PICKUP_HEALTH_BONUS; }
    case SPR_BON2: { g[p + P_ARMOR] = min(200, g[p + P_ARMOR] + 1); if (g[p + P_ATYPE] == 0) { g[p + P_ATYPE] = 1; } m = TX_PICKUP_ARMOR_BONUS; }
    case SPR_SOUL: { ok = heal(p, 100, 200); m = TX_PICKUP_SOULSPHERE; s = sfx_getpow; }
    case SPR_MEGA: { if (g[G_EDITION] != 3) { return; } ok = heal(p, 200, 200); armor(p, 2); m = TX_PICKUP_MEGASPHERE; s = sfx_getpow; }
    case SPR_BKEY: { key = 0; m = TX_PICKUP_BLUE_KEYCARD; }
    case SPR_YKEY: { key = 1; m = TX_PICKUP_YELLOW_KEYCARD; }
    case SPR_RKEY: { key = 2; m = TX_PICKUP_RED_KEYCARD; }
    case SPR_BSKU: { key = 3; m = TX_PICKUP_BLUE_SKULL_KEY; }
    case SPR_YSKU: { key = 4; m = TX_PICKUP_YELLOW_SKULL_KEY; }
    case SPR_RSKU: { key = 5; m = TX_PICKUP_RED_SKULL_KEY; }
    default: { g[G_FATAL] = 11; return; } } }
  else if (spr < SPR_CLIP) { switch (spr) {
    case SPR_STIM: { ok = heal(p, 10, 100); m = TX_PICKUP_STIMPACK; }
    case SPR_MEDI: { ok = heal(p, 25, 100); m = select(TX_PICKUP_MEDIKIT, TX_PICKUP_MEDIKIT_WHEN_BADLY_HURT, g[p + P_HEALTH] < 25); }
    case SPR_PINV: { g[p + P_POW] = 1050; m = TX_PICKUP_INVULNERABILITY; s = sfx_getpow; }
    case SPR_PSTR: { heal(p, 100, 100); g[p + P_POW + 1] = 1; if (g[p + P_READY] != 0) { g[p + P_PEND] = 0; } m = TX_PICKUP_BERSERK_PACK; s = sfx_getpow; }
    case SPR_PINS: { g[p + P_POW + 2] = 2100; g[g[p + P_MO] + M_FLAGS] |= MF_SHADOW; m = TX_PICKUP_PARTIAL_INVISIBILITY; s = sfx_getpow; }
    case SPR_SUIT: { g[p + P_POW + 3] = 2100; m = TX_PICKUP_RADIATION_SUIT; s = sfx_getpow; }
    case SPR_PMAP: { if (g[p + P_POW + 4] != 0) { ok = false; } else { g[p + P_POW + 4] = 1; } m = TX_PICKUP_COMPUTER_MAP; s = sfx_getpow; }
    case SPR_PVIS: { g[p + P_POW + 5] = 4200; m = TX_PICKUP_LIGHT_VISOR; s = sfx_getpow; }
    default: { g[G_FATAL] = 11; return; } } }
  else if (spr < SPR_BPAK) { switch (spr) {
    case SPR_CLIP: { ok = tank(p, small); m = TX_PICKUP_CLIP; }
    case SPR_AMMO: { ok = tank(p, 80); m = TX_PICKUP_BOX_OF_BULLETS; }
    case SPR_ROCK: { ok = tank(p, small); m = TX_PICKUP_ROCKET; }
    case SPR_BROK: { ok = tank(p, 80); m = TX_PICKUP_BOX_OF_ROCKETS; }
    case SPR_CELL: { ok = tank(p, small); m = TX_PICKUP_ENERGY_CELL; }
    case SPR_CELP: { ok = tank(p, 80); m = TX_PICKUP_CELL_PACK; }
    case SPR_SHEL: { ok = tank(p, small); m = TX_PICKUP_SHELLS; }
    case SPR_SBOX: { ok = tank(p, 80); m = TX_PICKUP_BOX_OF_SHELLS; }
    default: { g[G_FATAL] = 11; return; } } }
  else { switch (spr) {
    case SPR_BPAK: { if (g[p + P_PACK] == 0) { for (var i = 0; i < 4; i++) { g[p + P_MAXA + i] *= 2; } g[p + P_PACK] = 1; } g[p + P_AMMO] = g[p + P_MAXA]; m = TX_PICKUP_BACKPACK; }
    case SPR_BFUG: { if (g[G_EDITION] == 0 || g[p + P_METER] >= 100) { return; } g[p + P_METER] = 100; m = TX_PICKUP_BFG; s = sfx_wpnup; }
    case SPR_MGUN: { wp = 3; m = TX_PICKUP_CHAINGUN; }
    case SPR_CSAW: { wp = 7; m = TX_PICKUP_CHAINSAW; }
    case SPR_LAUN: { wp = 4; m = TX_PICKUP_ROCKET_LAUNCHER; }
    case SPR_PLAS: { wp = 5; m = TX_PICKUP_PLASMA_RIFLE; }
    case SPR_SHOT: { wp = 2; m = TX_PICKUP_SHOTGUN; }
    case SPR_SGN2: { wp = 8; m = TX_PICKUP_SUPER_SHOTGUN; }
    default: { g[G_FATAL] = 11; return; }
  } }
  let local = p == plofs(g[G_CONSOLE]);
  if (wp >= 0) {
    s = sfx_wpnup; let have = g[p + P_OWN + wp] != 0;
    if (net && g[G_DM] != 2 && !drop) { if (!have) { g[p + P_BONUS] += 6; g[p + P_OWN + wp] = 1; tank(p, 40); g[p + P_PEND] = wp; if (local) { snd0(s); } } return; }
    ok = tank(p, select(40, 20, drop)); if (!have) { g[p + P_OWN + wp] = 1; g[p + P_PEND] = wp; ok = true; }
  }
  if (key >= 0) { if (g[p + P_KEYS + key] == 0) { message(p, m); g[p + P_BONUS] = 6; g[p + P_KEYS + key] = 1; } if (net) { return; } }
  else { if (!ok) { return; } message(p, m); }
  if ((g[it + M_FLAGS] & MF_COUNTITEM) != 0) { g[p + P_ITEMS] += 1; }
  remove(it);
  g[p + P_BONUS] += 6; if (local) { snd0(s); }
}
// the place 40 units in front of a player, or the own one behind a wall
fn front(mo: i32) -> vec2<i32> {
  let x = g[mo + M_X]; let y = g[mo + M_Y]; let tx = x + 40 * fcos(g[mo + M_ANG]); let ty = y + 40 * fsin(g[mo + M_ANG]);
  let n = gather(min(x, tx), min(y, ty), max(x, tx), max(y, ty));
  for (var i = 0; i < n; i++) { if (crosses(g[SCRATCH + i], x, y, tx, ty)) { return vec2(x, y); } }
  return vec2(tx, ty);
}
fn reborn(p: i32) {
  var keep: array<i32, 16>; for (var i = 0; i < 4; i++) { keep[i] = g[p + P_FRAGS + i]; }
  keep[4] = g[p + P_KILLS]; keep[5] = g[p + P_ITEMS]; keep[6] = g[p + P_SECRETS]; keep[7] = g[p + P_IN]; keep[8] = g[p + P_SX]; keep[9] = g[p + P_SY]; keep[10] = g[p + P_SA]; keep[11] = g[p + P_SVALID]; keep[12] = g[p + P_MO];
  for (var i = 0; i < PLS; i++) { g[p + i] = 0; }
  for (var i = 0; i < 4; i++) { g[p + P_FRAGS + i] = keep[i]; }
  g[p + P_KILLS] = keep[4]; g[p + P_ITEMS] = keep[5]; g[p + P_SECRETS] = keep[6]; g[p + P_IN] = keep[7]; g[p + P_SX] = keep[8]; g[p + P_SY] = keep[9]; g[p + P_SA] = keep[10]; g[p + P_SVALID] = keep[11]; g[p + P_MO] = keep[12];
  g[p + P_ATKDN] = 1; g[p + P_USEDN] = 1; g[p + P_HEALTH] = 100; g[p + P_READY] = 1; g[p + P_PEND] = 1; g[p + P_OWN] = 1; g[p + P_OWN + 1] = 1; g[p + P_OWN + 6] = select(0, 1, g[G_EDITION] != 0);
  g[p + P_AMMO] = 200; g[p + P_MAXA] = 200; g[p + P_MAXA + 1] = 50; g[p + P_MAXA + 2] = 300; g[p + P_MAXA + 3] = 50;
}
fn level_special(tag: i32, cls: i32, ty: i32) { push5(OP_START, cls, ty, 0, tag, 0); }
// the last boss of a level and the last Keen (chapter 06 section 7.1), at the moment of the surrender
fn boss(mo: i32) {
  let t = g[mo + M_TYPE]; let d2 = g[G_EDITION] == 3; let e = g[G_EPISODE]; let m = g[G_MAP]; var what = 0;
  if (t == MT_COMMANDER_KEEN) { what = 5; }
  else if (d2) { if (m == 7) { if (t == MT_MANCUBUS) { what = 1; } if (t == MT_ARACHNOTRON) { what = 2; } } }
  else if (t == MT_MANCUBUS || t == MT_BARON || t == MT_SPIDER_MASTERMIND || t == MT_ARACHNOTRON || t == MT_CYBERDEMON) {
    if (e == 4 && m == 6) { if (t == MT_CYBERDEMON) { what = 4; } }
    else if (m == 8) {
      if (e == 1) { if (t == MT_BARON) { what = 1; } } else if (e == 2) { if (t == MT_CYBERDEMON) { what = 3; } } else if (e == 3) { if (t == MT_SPIDER_MASTERMIND) { what = 3; } }
      else if (e == 4) { if (t == MT_SPIDER_MASTERMIND) { what = 1; } } else { what = 3; }
    }
  }
  if (what == 0) { return; }
  if (what != 5) { var ok = false; for (var i = 0; i < 4; i++) { if (g[plofs(i) + P_IN] != 0 && g[plofs(i) + P_HEALTH] > 0) { ok = true; } } if (!ok) { return; } }
  for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && o != mo && g[o + M_TYPE] == t && g[o + M_HEALTH] > 0) { return; } }
  switch (what) { case 1: { level_special(666, 2, 1); } case 2: { level_special(667, 2, 5); } case 3: { exit_level(false); } case 4: { level_special(666, 1, 6); } default: { level_special(666, 1, 3); } }
}
fn step_play1(op: i32) {
  switch (op) {
    // ---- damage: A victim B cause C attacker D amount E flags
    case OP_DAMAGE: {
      let t = A; let p = pl_of(t); if (p != 0 && g[p + P_MO] != t) { return; }
      let fl = g[t + M_FLAGS]; if ((fl & MF_SHOOTABLE) == 0 || g[t + M_HEALTH] <= 0) { return; }
      if ((fl & MF_SKULLFLY) != 0) { g[t + M_MX] = 0; g[t + M_MY] = 0; g[t + M_MZ] = 0; }
      var d = D; if (p != 0 && g[G_SKILL] == 0) { d = d >> 1u; }
      let cp = select(0, pl_of(C), C != 0);
      if (B != 0 && (fl & MF_NOCLIP) == 0 && !(cp != 0 && g[cp + P_READY] == 7)) {
        var f = d * 8192 * 100 / ti(g[t + M_TYPE], TI_MASS); var an = r2a(g[t + M_X] - g[B + M_X], g[t + M_Y] - g[B + M_Y]);
        if (d < 40 && d > g[t + M_HEALTH] && g[t + M_Z] - g[B + M_Z] > 64 * U) { if ((rnd() & 1) != 0) { an += ANG180; f *= 4; } }
        g[t + M_MX] += mul(f, fcos(an)); g[t + M_MY] += mul(f, fsin(an));
      }
      if (p != 0) {
        if (g[g[t + M_SEC] + C_SPECIAL] == 11 && d >= g[t + M_HEALTH]) { d = g[t + M_HEALTH] - 1; }
        if (g[p + P_PROT] != 0 || (d < 1000 && ((g[p + P_CHEATS] & 2) != 0 || g[p + P_POW] != 0))) { return; }
        if (g[p + P_ATYPE] != 0) { var s = select(d / 2, d / 3, g[p + P_ATYPE] == 1); if (g[p + P_ARMOR] <= s) { s = g[p + P_ARMOR]; g[p + P_ATYPE] = 0; } g[p + P_ARMOR] -= s; d -= s; }
        g[p + P_HEALTH] = max(0, g[p + P_HEALTH] - d); g[p + P_ATTACKER] = C; g[p + P_RED] = min(100, g[p + P_RED] + d);
        if (g[p + P_HEALTH] == 0) {
          let me = (p - PL) / PLS; if (cp != 0) { g[cp + P_FRAGS + me] += 1; } else if (C == 0) { g[p + P_FRAGS + me] += 1; }
          push(OP_COVERED, t, p, 0); return;
        }
      }
      g[t + M_HEALTH] -= d;
      if (g[t + M_HEALTH] <= 0) { if (is_monster(t)) { push(OP_SURR, t, C, E); } else { push(OP_KILL, t, C, 0); } return; }
      push(OP_DAMAGE2, t, C, 0);
      if (rnd() < ti(g[t + M_TYPE], TI_PCHANCE) && (fl & MF_SKULLFLY) == 0) { g[t + M_FLAGS] |= MF_JUSTHIT; push(OP_STATE, t, ti(g[t + M_TYPE], TI_PAIN), 0); }
    }
    case OP_DAMAGE2: {
      let t = A; let ty = g[t + M_TYPE]; g[t + M_REACT] = 0;
      if ((g[t + M_THRESH] == 0 || ty == MT_ARCH_VILE) && B != 0 && B != t && g[B + M_TYPE] != MT_ARCH_VILE) {
        g[t + M_TARGET] = B; g[t + M_THRESH] = 100;
        if (g[t + M_STATE] == ti(ty, TI_SPAWN) && ti(ty, TI_SEE) != 0) { push(OP_STATE, t, ti(ty, TI_SEE), 0); }
      }
    }
    case OP_SURR: {       // A monster B attacker C flags
      let t = A; let ty = g[t + M_TYPE]; let p = select(0, pl_of(B), B != 0);
      if ((g[t + M_FLAGS] & MF_SURR) == 0) { g[G_LEFT] -= 1; }
      g[t + M_HEALTH] = 0; g[t + M_FLAGS] = (g[t + M_FLAGS] & ~(MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_NOGRAVITY | MF_SHADOW)) | MF_DROPOFF | MF_SURR;
      g[t + M_MX] = 0; g[t + M_MY] = 0; g[t + M_TARGET] = 0;
      if ((g[t + M_FLAGS] & MF_COUNTKILL) != 0) { if (p != 0) { g[p + P_KILLS] += 1; } else if (g[G_NET] == 0) { g[PL + P_KILLS] += 1; } }
      setst(t, ti(ty, TI_PAIN)); g[t + M_TICS] = -1; snd(t, ti(ty, TI_PAINSND)); push(OP_SURR2, t, 0, 0);
      if (p != 0) { push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 64, 1, select(p, 0, (C & NOCREDIT) != 0)); }
    }
    case OP_SURR2: {
      var d = 0; switch (g[A + M_TYPE]) { case MT_ZOMBIEMAN, MT_SS_SOLDIER: { d = MT_CLIP; } case MT_SHOTGUN_GUY: { d = MT_SHOTGUN_PICKUP; } case MT_CHAINGUNNER: { d = MT_CHAINGUN_PICKUP; } default: {} }
      if (d != 0) { let m = spawn(g[A + M_X], g[A + M_Y], ONFLOOR, d); g[m + M_FLAGS] |= MF_DROPPED; }
      boss(A);
    }
    case OP_KILL: {       // barrels and the Icon die as in the original
      let t = A; let ty = g[t + M_TYPE]; g[t + M_FLAGS] = (g[t + M_FLAGS] & ~(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_NOGRAVITY)) | MF_CORPSE | MF_DROPOFF; g[t + M_HEIGHT] = g[t + M_HEIGHT] >> 2u;
      push(OP_KILL2, t, 0, 0); push(OP_STATE, t, select(ti(ty, TI_DEATH), ti(ty, TI_XDEATH), g[t + M_HEALTH] < -ti(ty, TI_HEALTH) && ti(ty, TI_XDEATH) != 0), 0);
    }
    case OP_KILL2: { shorten(A, 3); }
    case OP_COVERED: {    // variant section 6: A body B player
      let t = A; let p = B; g[p + P_PROT] = 105; g[p + P_HEALTH] = 100; g[p + P_AMMO] = g[p + P_MAXA]; g[t + M_HEALTH] = 100; g[t + M_TARGET] = 0; g[p + P_BLUE] = 35;
      push(OP_COVERED4, t, p, 0); push7(OP_COVERED3, g[G_TMTHING], g[G_TMFLOOR], g[G_TMCEIL], g[G_TMDROP], g[G_CEILLINE], g[G_NSPEC], 0);
      push(OP_COVERED2, t, p, 0); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 96, 2, 0);
    }
    case OP_COVERED2: {   // C tries made so far in deathmatch, D the start tried
      var x = g[B + P_SX]; var y = g[B + P_SY]; var a = g[B + P_SA];
      if (g[G_DM] != 0 && g[G_NDMS] > 0) {
        if (C > 0 && (R != 0 || C == 20)) { x = g[DMST + D * 3]; y = g[DMST + D * 3 + 1]; a = g[DMST + D * 3 + 2]; }
        else { let k = rnd() % g[G_NDMS]; push5(OP_COVERED2, A, B, C + 1, k, 0); push(OP_CHECKPOS, A, g[DMST + k * 3] << 16u, g[DMST + k * 3 + 1] << 16u); return; }
      }
      x = x << 16u; y = y << 16u; push7(OP_TELE2, A, ANG45 * (a / 45), x, y, g[A + M_X], g[A + M_Y], g[A + M_Z]); push(OP_TELEMOVE, A, x, y);
    }
    case OP_COVERED3: { g[G_TMTHING] = A; g[G_TMFLOOR] = B; g[G_TMCEIL] = C; g[G_TMDROP] = D; g[G_CEILLINE] = E; g[G_NSPEC] = F; }
    case OP_COVERED4: { g[B + P_COVERED] += 1; push5(OP_SPLAT, g[A + M_X], g[A + M_Y], 64, 1, 0); }
    // ---- weapon pictures: A player B 0 weapon 4 flash C state
    case OP_SETPSP: {
      let q = A + P_PS + B; var s = C;
      for (var i = 0; i < 1000; i++) {
        g[q] = s; if (s == 0) { return; } g[q + 1] = stf(s, 2); if (stf(s, 5) != 0) { g[q + 2] = stf(s, 5) << 16u; g[q + 3] = stf(s, 6) << 16u; }
        let a = stf(s, 3); if (a != 0) { push(OP_SETPSP2, A, B, 0); push(a, A, B, 0); return; }
        if (g[q + 1] != 0) { return; } s = stf(s, 4);
      }
      g[G_FATAL] = 5;
    }
    case OP_SETPSP2: { let q = A + P_PS + B; if (g[q] != 0 && g[q + 1] == 0) { push(OP_SETPSP, A, B, stf(g[q], 4)); } }
    case OP_PSPR: { let q = A + P_PS + B; if (g[q] != 0 && g[q + 1] != -1) { let t = g[q + 1] - 1; g[q + 1] = t; if (t == 0) { push(OP_SETPSP, A, B, stf(g[q], 4)); } } }
    default: {}
  }
}
fn step_play2(op: i32) {
  switch (op) {
    case OP_PSPREND: { g[A + P_PS + 6] = g[A + P_PS + 2]; g[A + P_PS + 7] = g[A + P_PS + 3]; }
    case OP_BRINGUP: { let p = A; if (g[p + P_PEND] == 10) { g[p + P_PEND] = g[p + P_READY]; } let w = g[p + P_PEND]; if (w == 7) { snd(g[p + P_MO], sfx_sawup); } g[p + P_PEND] = 10; g[p + P_PS + 3] = 128 * U; push(OP_SETPSP, p, 0, wpn(w, 1)); }
    case OP_FIRE: { setst(g[A + P_MO], 154); push(OP_NOISE, g[A + P_MO], 0, 0); push(OP_SETPSP, A, 0, wpn(g[A + P_READY], 4)); }
    case OP_NOISE: {      // chapter 06 section 1
      let vc = g[G_VALID] + 1; g[G_VALID] = vc; var n = 1; let s0 = g[A + M_SEC]; g[SCRATCH] = s0; g[s0 + C_VALID] = vc; g[s0 + C_NOISE] = 1; g[s0 + C_SNDTGT] = A;
      while (n > 0) { n--; let s = g[SCRATCH + n]; let v = g[s + C_NOISE];
        for (var i = 0; i < g[s + C_LN]; i++) { fuel--;
          let l = g[g[s + C_LB] + i]; let o = nb(l, s); if (o == 0) { continue; } if (min(g[s + C_CEIL], g[o + C_CEIL]) <= max(g[s + C_FLOOR], g[o + C_FLOOR])) { continue; }
          var w = v; if ((g[l + L_FLAGS] & 64) != 0) { if (v == 2) { continue; } w = 2; }
          if (g[o + C_VALID] == vc && g[o + C_NOISE] <= w) { continue; } g[o + C_VALID] = vc; g[o + C_NOISE] = w; g[o + C_SNDTGT] = A; if (n < 2040) { g[SCRATCH + n] = o; n++; }
        } }
    }
    case A_LIGHT_OFF: { g[A + P_XLIGHT] = 0; }
 case A_LIGHT_1: { g[A + P_XLIGHT] = 1; }
 case A_LIGHT_2: { g[A + P_XLIGHT] = 2; }
    case A_WEAPON_READY: {
      let p = A; let mo = g[p + P_MO]; let q = p + P_PS + B; let w = g[p + P_READY];
      if (g[mo + M_STATE] == 154 || g[mo + M_STATE] == 155) { setst(mo, 149); }
      if (w == 7 && g[q] == 67) { snd(mo, sfx_sawidl); }
      if (w == 6 && g[p + P_METER] < 100 && g[p + P_PEND] == 10) { g[p + P_PEND] = pick(p); }
      if (g[p + P_PEND] != 10 || g[p + P_HEALTH] == 0) { push(OP_SETPSP, p, 0, wpn(w, 2)); return; }
      if ((g[p + P_CB] & 1) != 0 && g[p + P_DIVE] == 0) {
        if (g[p + P_ATKDN] == 0 || (w != 4 && w != 6)) {
          if (enough(p)) { g[p + P_ATKDN] = 1; push(OP_FIRE, p, 0, 0); return; }
          if (g[p + P_ATKDN] == 0) { g[p + P_ATKDN] = 1; snd(mo, sfx_noway); }
        }
      } else { g[p + P_ATKDN] = 0; }
      let a = (128 * clock) & 8191; g[q + 2] = U + mul(g[p + P_BOB], g[T_SINE + 2048 + a]); g[q + 3] = 32 * U + mul(g[p + P_BOB], g[T_SINE + (a & 4095)]);
    }
    case A_RAISE_WEAPON: { let q = A + P_PS + B; g[q + 3] -= 6 * U; if (g[q + 3] > 32 * U) { return; } g[q + 3] = 32 * U; push(OP_SETPSP, A, 0, wpn(g[A + P_READY], 3)); }
    case A_LOWER_WEAPON: { let q = A + P_PS + B; g[q + 3] += 6 * U; if (g[q + 3] < 128 * U) { return; } if (g[A + P_HEALTH] == 0) { g[q] = 0; return; } g[A + P_READY] = g[A + P_PEND]; push(OP_BRINGUP, A, 0, 0); }
    case A_REFIRE, A_CLOSE_SUPER_SHOTGUN: {
      if (op == A_CLOSE_SUPER_SHOTGUN) { snd(g[A + P_MO], sfx_dbcls); }
      if ((g[A + P_CB] & 1) != 0 && g[A + P_DIVE] == 0 && g[A + P_PEND] == 10 && g[A + P_HEALTH] != 0 && enough(A)) { g[A + P_REFIRE] += 1; push(OP_FIRE, A, 0, 0); } else { g[A + P_REFIRE] = 0; }
    }
    case A_CHECK_RELOAD: {}
    case A_GUN_FLASH: { setst(g[A + P_MO], 155); push(OP_SETPSP, A, 4, wpn(g[A + P_READY], 5)); }
    default: {}
  }
}
fn step_play3(op: i32) {
  switch (op) {
    case A_OPEN_SUPER_SHOTGUN: { snd(g[A + P_MO], sfx_dbopn); }
 case A_LOAD_SUPER_SHOTGUN: { snd(g[A + P_MO], sfx_dbload); }
    case A_BFG_CHARGE_SOUND: { snd(g[A + P_MO], sfx_bfg); }
    case A_FIRE_PISTOL, A_FIRE_SHOTGUN, A_FIRE_SUPER_SHOTGUN, A_FIRE_CHAINGUN: {
      let p = A; let mo = g[p + P_MO]; let w = g[p + P_READY]; if (op == A_FIRE_CHAINGUN && !enough(p)) { return; }
      var s = sfx_pistol; var n = 1; var k = select(1, 0, g[p + P_REFIRE] == 0); var fs = wpn(w, 5);
      if (op == A_FIRE_SHOTGUN) { s = sfx_shotgn; n = 7; k = 2; } if (op == A_FIRE_SUPER_SHOTGUN) { s = sfx_dshtgn; n = 20; k = 3; } if (op == A_FIRE_CHAINGUN) { fs += g[p + P_PS + B] - 52; }
      snd(mo, s); setst(mo, 155); g[p + P_AMMO] = max(0, g[p + P_AMMO] - cost(w));
      push(OP_PBULLETS, mo, n, k); push(OP_SETSLOPE, 0, 0, 0); push5(OP_AIM, mo, g[mo + M_ANG], 1024 * U, 3, 0); push(OP_SETPSP, p, 4, fs);
    }
    case OP_SETSLOPE: { g[G_BSLOPE] = R; }
    case OP_PBULLETS: {   // A shooter B bullets left C 0 accurate 1 inaccurate 2 pellet 3 super shotgun
      if (B == 0) { return; } push(OP_PBULLETS, A, B - 1, C);
      let d = 5 * (rnd() % 3 + 1); var an = g[A + M_ANG]; var sl = g[G_BSLOPE];
      if (C == 1 || C == 2) { an += subr() << 18u; } if (C == 3) { an += subr() << 19u; sl += subr() << 5u; }
      push7(OP_SHOOT, A, an, 2048 * U, sl, d, select(32, 24, C >= 2) | 256 | 1024, 0);
    }
    case A_PUNCH, A_SAW: {
      let p = A; let mo = g[p + P_MO]; let saw = op == A_SAW; if (saw) { if (!enough(p)) { return; } g[p + P_AMMO] -= 1; }
      var d = (rnd() % 10 + 1) * 2; if (!saw && g[p + P_POW + 1] != 0) { d *= 10; }
      let an = g[mo + M_ANG] + (subr() << 18u); let range = 64 * U + select(0, 1, saw);
      push5(OP_BLOW, mo, an, range, d, select(0, 1, saw)); push5(OP_AIM, mo, an, range, 1, 0);
    }
    case OP_BLOW: { let at = front(A); push(OP_BLOW2, A, g[G_LTARGET], E); push7(OP_SHOOT, A, B, C, R, D, 0, 0); push5(OP_SPLAT, at.x, at.y, select(24, 48, E != 0), 1, pl_of(A)); }
    case OP_BLOW2: {      // A body B what the aim found C saw
      if (B == 0) { if (C != 0) { snd(A, sfx_sawful); } return; }
      let to = r2a(g[B + M_X] - g[A + M_X], g[B + M_Y] - g[A + M_Y]); if (C == 0) { snd(A, sfx_punch); g[A + M_ANG] = to; return; }
      snd(A, sfx_sawhit); let d = u32(to - g[A + M_ANG]);
      if (d > 0x80000000u) { if (d < 0xFCCCCCCDu) { g[A + M_ANG] = to + 0x030C30C3; } else { g[A + M_ANG] -= 0x03333333; } } else { if (d > 0x03333333u) { g[A + M_ANG] = to - 0x030C30C3; } else { g[A + M_ANG] += 0x03333333; } }
      g[A + M_FLAGS] |= MF_JUSTATTACKED;
    }
    case A_FIRE_ROCKET: { g[A + P_AMMO] = max(0, g[A + P_AMMO] - 20); push(OP_PMISSILE, g[A + P_MO], MT_ROCKET, 0); }
    case A_FIRE_PLASMA: { g[A + P_AMMO] = max(0, g[A + P_AMMO] - 2); push(OP_PMISSILE, g[A + P_MO], MT_PLASMA_SHOT, 0); push(OP_SETPSP, A, 4, wpn(g[A + P_READY], 5) + (rnd() & 1)); }
    case A_FIRE_BFG: { g[A + P_METER] = 0; g[A + P_POINTS] = 0; push(OP_AFTERBFG, A, 0, 0); push(OP_PMISSILE, g[A + P_MO], MT_BFG_SHOT, 0); }
    case OP_AFTERBFG: { g[A + P_PEND] = pick(A); }
    default: {}
  }
}
fn step_play4(op: i32) {
  switch (op) {
    case OP_PMISSILE: { push(OP_PMISSILE2, A, B, 0); push5(OP_AIM, A, g[A + M_ANG], 1024 * U, 3, 0); }
    case OP_PMISSILE2: {
      var an = g[G_AIMANG]; var sl = R; if (g[G_LTARGET] == 0) { an = g[A + M_ANG]; sl = 0; }
      let m = spawn(g[A + M_X], g[A + M_Y], g[A + M_Z] + 32 * U, B); snd(m, ti(B, TI_SEESND)); g[m + M_TARGET] = A; g[m + M_ANG] = an; let sp = ti(B, TI_SPEED);
      g[m + M_MX] = mul(sp, fcos(an)); g[m + M_MY] = mul(sp, fsin(an)); g[m + M_MZ] = mul(sp, sl); push(OP_MISSCHK, m, 0, 0);
    }
    case OP_MISSCHK: {
      shorten(A, 3); let x = g[A + M_X] + (g[A + M_MX] >> 1u); let y = g[A + M_Y] + (g[A + M_MY] >> 1u); g[A + M_X] = x; g[A + M_Y] = y; g[A + M_Z] += g[A + M_MZ] >> 1u;
      push(OP_MISSCHK2, A, 0, 0); push(OP_TRYMOVE, A, x, y);
    }
    case OP_MISSCHK2: { if (R == 0) { push(OP_EXPLODE, A, 0, 0); } }
    case A_BFG_RAYS: {    // A shot B ray
      if (B == 40) { return; } push(A_BFG_RAYS, A, B + 1, 0); let s = select(NULLMO, g[A + M_TARGET], g[A + M_TARGET] != 0);
      push(OP_RAY, s, 0, 0); push5(OP_AIM, s, g[A + M_ANG] - ANG45 + B * 0x01999999, 1024 * U, 1, 0);
    }
    case OP_RAY: {
      let t = g[G_LTARGET]; if (t == 0) { return; } spawn(g[t + M_X], g[t + M_Y], g[t + M_Z] + (g[t + M_HEIGHT] >> 2u), MT_BFG_HIT);
      var d = 0; for (var i = 0; i < 15; i++) { d += (rnd() & 7) + 1; } let s = select(A, 0, A == NULLMO);
      push5(OP_DAMAGE, t, s, s, d, NOCREDIT); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 96, 1, 0);
    }
    // ---- a player's tic (chapter 04 section 9, variant section 5)
    case OP_PLAYER: {
      let p = A; let mo = g[p + P_MO]; if (g[p + P_IN] == 0) { return; }
      if ((g[p + P_CHEATS] & 1) != 0) { g[mo + M_FLAGS] |= MF_NOCLIP; } else { g[mo + M_FLAGS] &= ~MF_NOCLIP; }
      if ((g[mo + M_FLAGS] & MF_JUSTATTACKED) != 0) { g[p + P_CT] = 0; g[p + P_CF] = 100; g[p + P_CS] = 0; g[mo + M_FLAGS] &= ~MF_JUSTATTACKED; }
      let cb = g[p + P_CB]; let x = g[mo + M_X]; let y = g[mo + M_Y]; let z = g[mo + M_Z];
      if (g[G_NET] == 0 && (cb & 194) == 66) { g[p + P_GIVEUP] += 1; if (g[p + P_GIVEUP] == 70) { g[p + P_LIFE] = 2; } } else { g[p + P_GIVEUP] = 0; }
      if (g[p + P_PROT] != 0) { g[p + P_PROT] -= 1; }
      var sq = 0; if (z <= g[mo + M_FLOORZ]) { sq = sq_at(x, y); } let dive = sq == 1 && (cb & 192) == 64; g[p + P_DIVE] = select(0, 1, dive); g[p + P_SQ] = sq; let suit = g[p + P_POW + 3] != 0;
      if (sq == 2 && !suit && (clock & 15) == 0 && g[p + P_HEALTH] > 50) { g[p + P_HEALTH] -= 1; g[mo + M_HEALTH] -= 1; }
      if (dive && (clock & 7) == 0 && g[p + P_HEALTH] < 100) { g[p + P_HEALTH] += 1; g[mo + M_HEALTH] += 1; }
      var a = g[p + P_AMMO]; let ma = g[p + P_MAXA]; if ((clock & 15) == 0) { a = min(ma, a + 1); } if (dive) { a = min(ma, a + 2); } g[p + P_AMMO] = a;
      if (g[mo + M_REACT] != 0) { g[mo + M_REACT] -= 1; } else {
        let an = g[mo + M_ANG] + (g[p + P_CT] << 16u); g[mo + M_ANG] = an; g[G_ONGROUND] = select(0, 1, z <= g[mo + M_FLOORZ]); let cf = g[p + P_CF]; let cs = g[p + P_CS];
        if (g[G_ONGROUND] != 0) {
          var k = 4; if (sq == 1) { k = select(5, 7, dive); } if (sq == 2 && !suit) { k = 2; }
          let pf = (cf * 2048 * k) >> 2u; let ps = (cs * 2048 * k) >> 2u; let a2 = an - ANG90;
          if (cf != 0) { g[mo + M_MX] += mul(pf, fcos(an)); g[mo + M_MY] += mul(pf, fsin(an)); } if (cs != 0) { g[mo + M_MX] += mul(ps, fcos(a2)); g[mo + M_MY] += mul(ps, fsin(a2)); }
        }
        if ((cf != 0 || cs != 0) && g[mo + M_STATE] == 149) { setst(mo, 150); }
      }
      let mx = g[mo + M_MX]; let my = g[mo + M_MY]; let bob = min(16 * U, (mul(mx, mx) + mul(my, my)) >> 2u); g[p + P_BOB] = bob;
      if (g[G_ONGROUND] == 0 || (g[p + P_CHEATS] & 4) != 0) { g[p + P_VIEWZ] = z + g[p + P_VH]; }
      else {
        var vh = g[p + P_VH] + g[p + P_DVH]; var dv = g[p + P_DVH]; if (vh > 41 * U) { vh = 41 * U; dv = 0; } if (vh < 41 * U / 2) { vh = 41 * U / 2; if (dv <= 0) { dv = 1; } }
        if (dv != 0) { dv += U / 4; if (dv == 0) { dv = 1; } } g[p + P_VH] = vh; g[p + P_DVH] = dv;
        g[p + P_VIEWZ] = min(z + vh + mul(bob / 2, g[T_SINE + ((409 * clock) & 8191)]), g[mo + M_CEILZ] - 4 * U);
      }
      push(OP_PLAYER2, p, mo, 0); let s = g[mo + M_SEC]; let sp = g[s + C_SPECIAL];
      if (sp != 0 && z == g[s + C_FLOOR]) {
        let t32 = (clock & 31) == 0;
        switch (sp) {
          case 5: { if (!suit && t32) { push5(OP_DAMAGE, mo, 0, 0, 10, 0); } } case 7: { if (!suit && t32) { push5(OP_DAMAGE, mo, 0, 0, 5, 0); } }
          case 4, 16: { var hurt = !suit; if (suit) { hurt = rnd() < 5; } if (hurt && t32) { push5(OP_DAMAGE, mo, 0, 0, 20, 0); } }
          case 9: { g[p + P_SECRETS] += 1; g[s + C_SPECIAL] = 0; }
          case 11: { g[p + P_CHEATS] &= ~2; push(OP_SPEC11, p, 0, 0); if (t32) { push5(OP_DAMAGE, mo, 0, 0, 20, 0); } }
          default: { g[G_FATAL] = 12; }
        }
      }
    }
    case OP_SPEC11: { if (g[A + P_HEALTH] <= 10) { exit_level(false); } }
    case OP_PLAYER2: {
      let p = A; let mo = B; if ((g[p + P_CB] & 128) != 0) { g[p + P_CB] = 0; } let cb = g[p + P_CB];
      if ((cb & 4) != 0) {
        var w = (cb >> 3u) & 7; if (w == 0 && g[p + P_OWN + 7] != 0 && !(g[p + P_READY] == 7 && g[p + P_POW + 1] != 0)) { w = 7; }
        if (w == 2 && g[G_EDITION] == 3 && g[p + P_OWN + 8] != 0 && g[p + P_READY] != 8) { w = 8; }
        if (owned(p, w) && g[p + P_READY] != w && !(g[G_EDITION] == 0 && (w == 5 || w == 6))) { g[p + P_PEND] = w; }
      }
      push(OP_POWERS, p, mo, 0); push(OP_PSPREND, p, 0, 0); push(OP_PSPR, p, 4, 0); push(OP_PSPR, p, 0, 0);
      if ((cb & 2) != 0) { if (g[p + P_USEDN] == 0) { g[p + P_USEDN] = 1; push(OP_USE, mo, 0, 0); } } else { g[p + P_USEDN] = 0; }
    }
    case OP_USE: {
      let x = g[A + M_X]; let y = g[A + M_Y]; trace(x, y, x + 64 * fcos(g[A + M_ANG]), y + 64 * fsin(g[A + M_ANG]), false);
      while (next_crossing(U)) { let l = iwhat;
        if (g[l + L_SPECIAL] == 0) { opening(l); if (g[G_OPRANGE] <= 0) { snd(A, sfx_noway); return; } continue; }
        push(OP_USESPEC, l, line_side(x, y, l), A); return; }
    }
    case OP_POWERS: {
      let p = A; let w = p + P_POW; if (g[w + 1] != 0) { g[w + 1] += 1; } if (g[w] != 0) { g[w] -= 1; } if (g[w + 2] != 0) { g[w + 2] -= 1; if (g[w + 2] == 0) { g[B + M_FLAGS] &= ~MF_SHADOW; } }
      if (g[w + 5] != 0) { g[w + 5] -= 1; } if (g[w + 3] != 0) { g[w + 3] -= 1; } if (g[p + P_RED] != 0) { g[p + P_RED] -= 1; } if (g[p + P_BONUS] != 0) { g[p + P_BONUS] -= 1; } if (g[p + P_BLUE] != 0) { g[p + P_BLUE] -= 1; }
      var f = 0; if (g[w] != 0) { if (g[w] > 128 || (g[w] & 8) != 0) { f = 32; } } else if (g[w + 5] != 0) { if (g[w + 5] > 128 || (g[w + 5] & 8) != 0) { f = 1; } } g[p + P_FIXCM] = f;
      // for the eye only: how far the view has sunk while diving
      g[p + P_DIVET] = clamp(g[p + P_DIVET] + select(-1, 1, g[p + P_DIVE] != 0), 0, 8);
    }
    case OP_SPAWNPL: {    // A number B C place in units D angle in degrees
      let p = plofs(A); if (g[p + P_IN] == 0) { return; } if (g[p + P_LIFE] == 2) { reborn(p); }
      let mo = spawn(B << 16u, C << 16u, ONFLOOR, MT_PLAYER); g[mo + M_FLAGS] |= A << 26u; g[mo + M_ANG] = ANG45 * (D / 45); g[mo + M_PLAYER] = A + 1; g[mo + M_HEALTH] = g[p + P_HEALTH]; g[p + P_MO] = mo;
      g[p + P_LIFE] = 0; g[p + P_REFIRE] = 0; g[p + P_RED] = 0; g[p + P_BONUS] = 0; g[p + P_XLIGHT] = 0; g[p + P_FIXCM] = 0; g[p + P_MSG] = 0; g[p + P_VH] = 41 * U;
      g[p + P_PS] = 0; g[p + P_PS + 4] = 0; g[p + P_PEND] = g[p + P_READY]; if (g[G_DM] != 0) { for (var i = 0; i < 6; i++) { g[p + P_KEYS + i] = 1; } } push(OP_BRINGUP, p, 0, 0);
    }
    default: {}
  }
}
