// Moving, touching, sliding, aiming, shots, blasts, squeezing (chapters 04 and 05)
const NOCREDIT = 1;
fn sky_ceiling(s: i32) -> bool { return g[s + C_CPIC] == g[G_SKYFLAT]; }
// splat where something explodes: radius and side by type (variant §3.1, §4.2)
fn explosion_paint(mo: i32) {
  let o = g[mo + M_TARGET]; let p = select(0, pl_of(o), o != 0); var r = 0; var side = 2; var pts = 0;
  switch (g[mo + M_TYPE]) {
    case MT_ROCKET: { r = 128; if (p != 0) { side = 1; pts = p; } else if (o == 0) { r = 0; } }
    case MT_PLASMA_SHOT: { r = 40; side = 1; pts = p; }
    case MT_BFG_SHOT: { r = 192; side = 1; }
    case MT_IMP_SHOT, MT_CACODEMON_SHOT: { r = 32; }
    case MT_BARON_SHOT, MT_REVENANT_MISSILE: { r = 40; }
    case MT_ARACHNOTRON_SHOT: { r = 24; }
    case MT_MANCUBUS_SHOT: { r = 56; }
    default: {}
  }
  if (r == 0) { return; }
  push5(OP_SPLAT, g[mo + M_X], g[mo + M_Y], r, side, pts);
  let l = g[G_HITLINE]; if (l != 0) { wallmark(l, g[mo + M_X], g[mo + M_Y], g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u), r, side); }
}
fn puff(x: i32, y: i32, z: i32) {
  let zz = z + (subr() << 10u); let t = spawn(x, y, zz, MT_BULLET_PUFF); g[t + M_MZ] = U; shorten(t, 3); if (g[G_RANGE] == 64 * U) { setst(t, 95); }
}
fn blood(x: i32, y: i32, z: i32, dmg: i32, side: i32) {
  let zz = z + (subr() << 10u); let t = spawn(x, y, zz, MT_BLOOD); g[t + M_MZ] = 2 * U; shorten(t, 3); g[t + M_SPOPT] = side;
  if (dmg <= 12 && dmg >= 9) { setst(t, 91); } else if (dmg < 9) { setst(t, 92); }
}
fn vertical(mo: i32) {
  var z = g[mo + M_Z]; let fl = g[mo + M_FLAGS]; let p = pl_of(mo); var fz = g[mo + M_FLOORZ]; var mz = g[mo + M_MZ]; let tg = g[mo + M_TARGET];
  if (p != 0 && z < fz) { g[p + P_VH] -= fz - z; g[p + P_DVH] = (41 * U - g[p + P_VH]) >> 3u; }
  z += mz;
  if ((fl & MF_FLOAT) != 0 && tg != 0 && (fl & (MF_SKULLFLY | MF_INFLOAT)) == 0) {
    let d = adist(g[mo + M_X] - g[tg + M_X], g[mo + M_Y] - g[tg + M_Y]); let gap = g[tg + M_Z] + (g[mo + M_HEIGHT] >> 1u) - z;
    if (gap < 0 && d < -(gap * 3)) { z -= 4 * U; } else if (gap > 0 && d < gap * 3) { z += 4 * U; }
  }
  var boom = false;
  if (z <= fz) {
    let ult = g[G_EDITION] == 2;
    if (ult && (fl & MF_SKULLFLY) != 0) { mz = -mz; }
    if (mz < 0) { if (p != 0 && mz < -8 * U) { g[p + P_DVH] = mz >> 3u; g[mo + M_Z] = z; snd(mo, sfx_oof); } mz = 0; }
    z = fz;
    if (!ult && (fl & MF_SKULLFLY) != 0) { mz = -mz; }
    if ((fl & MF_MISSILE) != 0 && (fl & MF_NOCLIP) == 0) { boom = true; }
  } else if ((fl & MF_NOGRAVITY) == 0) { if (mz == 0) { mz = -2 * U; } else { mz -= U; } }
  if (!boom && z + g[mo + M_HEIGHT] > g[mo + M_CEILZ]) {
    if (mz > 0) { mz = 0; }
    z = g[mo + M_CEILZ] - g[mo + M_HEIGHT];
    if ((fl & MF_SKULLFLY) != 0) { mz = -mz; }
    if ((fl & MF_MISSILE) != 0 && (fl & MF_NOCLIP) == 0) { boom = true; }
  }
  g[mo + M_Z] = z; g[mo + M_MZ] = mz;
  if (boom) { g[G_HITLINE] = 0; push(OP_EXPLODE, mo, 0, 0); }
}
// step 3 and 4 of the position check; answers 0 blocked 1 free
fn check_lines(mo: i32, x: i32, y: i32) -> i32 {
  let r = g[mo + M_RADIUS]; var top = y + r; var bot = y - r; var left = x - r; var right = x + r; let vc = g[G_VALID] + 1; g[G_VALID] = vc;
  let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY]; let pl = g[mo + M_PLAYER]; let mis = (g[mo + M_FLAGS] & MF_MISSILE) != 0;
  let c0 = (left - ox) >> 23u; let c1 = (right - ox) >> 23u; let r0 = (bot - oy) >> 23u; let r1 = (top - oy) >> 23u;
  for (var c = c0; c <= c1; c++) { for (var q = r0; q <= r1; q++) {
    if (c < 0 || q < 0 || c >= w || q >= h) { continue; }
    var p = g[G_BMAP] + g[g[G_BMAP] + 4 + q * w + c];
    for (; g[p] != -1; p++) {
      let l = g[G_LINES] + g[p] * LS; fuel--; if (g[l + L_VALID] == vc) { continue; } g[l + L_VALID] = vc;
      if (right <= g[l + L_LEFT] || left >= g[l + L_RIGHT] || top <= g[l + L_BOT] || bot >= g[l + L_TOP]) { continue; }
      let sl = g[l + L_SLOPE];
      if (sl == 2) { if (line_side(left, top, l) == line_side(right, bot, l)) { continue; } }
      else if (sl == 3) { if (line_side(right, top, l) == line_side(left, bot, l)) { continue; } }
      else if (sl == 0) { let a = top > g[l + 1]; let b = bot > g[l + 1]; if (a == b) { continue; } }
      else { let a = left < g[l]; let b = right < g[l]; if (a == b) { continue; } }
      if (g[l + L_BS] == 0) { g[G_HITLINE] = l; return 0; }
      if (!mis) { let fl = g[l + L_FLAGS]; if ((fl & 1) != 0 || (pl == 0 && (fl & 2) != 0)) { return 0; } }
      opening(l); g[G_HITLINE] = l;
      if (g[G_OPTOP] < g[G_TMCEIL]) { g[G_TMCEIL] = g[G_OPTOP]; g[G_CEILLINE] = l; }
      g[G_TMFLOOR] = max(g[G_TMFLOOR], g[G_OPBOT]); g[G_TMDROP] = min(g[G_TMDROP], g[G_OPLOW]);
      if (g[l + L_SPECIAL] != 0) {
        let n = g[G_NSPEC]; if (n < 500) { g[SPECHIT + n] = l; g[G_NSPEC] = n + 1; }
        if (n >= 8) { let v = 0x1c09c98 + g[l + L_NUM] * 62; if (n == 8) { top = v; } if (n == 9) { bot = v; } if (n == 10) { left = v; } if (n == 11) { right = v; }
          if (n == 12) { g[G_CRUSH] = 1; } if (n == 13) { g[G_NOFIT] = 0; } }
      }
    }
  } }
  return 1;
}
fn place_check(mo: i32, x: i32, y: i32) {     // step 1
  g[G_TMTHING] = mo; let s = g[subsec_at(x, y)]; g[G_CEILLINE] = 0; let f = g[s + C_FLOOR]; g[G_TMFLOOR] = f; g[G_TMDROP] = f; g[G_TMCEIL] = g[s + C_CEIL]; g[G_NSPEC] = 0;
}
fn step_move1(op: i32) {
  switch (op) {
    case OP_SETR: { R = A; }
    case OP_REMOVE: { remove(A); }
    case OP_SPLAT: { splat(A, B, C, D, E); }
    case OP_STATE: {      // chapter 04 §2
      let mo = A; var s = B;
      for (var i = 0; i < 1000; i++) {
        if (s == 0) { remove(mo); return; }
        setst(mo, s); let act = stf(s, 3);
        if (act != 0) { push(OP_STATE2, mo, s, 0); push(act, mo, 0, 0); return; }
        if (g[mo + M_TICS] != 0) { return; }
        s = stf(s, 4);
      }
      g[G_FATAL] = 5;
    }
    case OP_STATE2: { if (g[A + M_TICS] == 0) { push(OP_STATE, A, stf(B, 4), 0); } }
    // ---- an object's turn
    case OP_XY: {
      let mo = A; var mx = g[mo + M_MX]; var my = g[mo + M_MY];
      if (mx == 0 && my == 0) { g[mo + M_FLAGS] &= ~MF_SKULLFLY; g[mo + M_MZ] = 0; push(OP_STATE, mo, ti(g[mo + M_TYPE], TI_SPAWN), 0); return; }
      mx = clamp(mx, -30 * U, 30 * U); my = clamp(my, -30 * U, 30 * U); g[mo + M_MX] = mx; g[mo + M_MY] = my;
      let p = g[mo + M_PLAYER]; push(OP_XYEND, mo, p, 0);
      if (mx > 15 * U || my > 15 * U || (p != 0 && (mx < -15 * U || my < -15 * U))) { push(OP_XYSTEP, mo, mx >> 1u, my >> 1u); mx /= 2; my /= 2; }
      push(OP_XYSTEP, mo, mx, my);
    }
    case OP_XYSTEP: { if (g[A] == 0) { return; } push(OP_XYSTEP2, A, 0, 0); push(OP_TRYMOVE, A, g[A + M_X] + B, g[A + M_Y] + C); }
    case OP_XYSTEP2: {
      if (R != 0) { return; }
      let mo = A;
      if (g[mo + M_PLAYER] != 0) { push(OP_SLIDE, mo, 0, 0); return; }
      if ((g[mo + M_FLAGS] & MF_MISSILE) != 0) {
        let l = g[G_CEILLINE]; if (l != 0 && g[l + L_BS] != 0 && sky_ceiling(g[l + L_BS])) { remove(mo); return; }
        push(OP_EXPLODE, mo, 0, 0); return;
      }
      g[mo + M_MX] = 0; g[mo + M_MY] = 0;
    }
    case OP_XYEND: {
      let mo = A; if (g[mo] == 0) { return; } let fl = g[mo + M_FLAGS];
      if ((fl & (MF_MISSILE | MF_SKULLFLY)) != 0 || g[mo + M_Z] > g[mo + M_FLOORZ]) { return; }
      let mx = g[mo + M_MX]; let my = g[mo + M_MY]; let q = U / 4;
      if ((fl & MF_CORPSE) != 0 && (mx > q || mx < -q || my > q || my < -q) && g[mo + M_FLOORZ] != g[g[mo + M_SEC] + C_FLOOR]) { return; }
      let p = select(0, plofs(B - 1), B != 0);
      if (mx > -0x1000 && mx < 0x1000 && my > -0x1000 && my < 0x1000 && (p == 0 || (g[p + P_CF] == 0 && g[p + P_CS] == 0))) {
        if (p != 0) { let b = g[p + P_MO]; let s = g[b + M_STATE]; if (s >= 150 && s <= 153) { setst(b, 149); } }
        g[mo + M_MX] = 0; g[mo + M_MY] = 0;
      } else { g[mo + M_MX] = mul(mx, 0xe800); g[mo + M_MY] = mul(my, 0xe800); }
    }
    case OP_MOBJZ: {
      let mo = A; if (g[mo] == 0) { return; }
      push(OP_MOBJANIM, mo, 0, 0);
      if (g[mo + M_Z] != g[mo + M_FLOORZ] || g[mo + M_MZ] != 0) { push(OP_VERT, mo, 0, 0); }
      if ((g[mo + M_FLAGS] & MF_MISSILE) != 0) {     // paint under a flying shot
        let t = g[mo + M_TYPE]; let o = g[mo + M_TARGET];
        if (t == MT_PLASMA_SHOT) { push5(OP_SPLAT, g[mo + M_X], g[mo + M_Y], 16, 1, select(0, pl_of(o), o != 0)); }
        if (t == MT_BFG_SHOT) { push5(OP_SPLAT, g[mo + M_X], g[mo + M_Y], 48, 1, 0); }
      }
    }
    case OP_VERT: { vertical(A); }
    case OP_MOBJANIM: {
      let mo = A; if (g[mo] == 0) { return; }
      if (g[mo + M_TICS] != -1) { let t = g[mo + M_TICS] - 1; g[mo + M_TICS] = t; if (t == 0) { push(OP_STATE, mo, stf(g[mo + M_STATE], 4), 0); } return; }
      if ((g[mo + M_FLAGS] & MF_COUNTKILL) == 0 || (g[mo + M_FLAGS] & MF_SURR) != 0 || g[G_RESPAWN] == 0) { return; }
      g[mo + M_COUNT] += 1; if (g[mo + M_COUNT] < 420 || (clock & 31) != 0) { return; } if (rnd() > 4) { return; }
      push(OP_COMEBACK, mo, 0, 0); push(OP_CHECKPOS, mo, g[mo + M_SPX] << 16u, g[mo + M_SPY] << 16u);
    }
    case OP_COMEBACK: {   // chapter 04 §8.1
      if (R == 0) { return; }
      let mo = A; let x = g[mo + M_SPX] << 16u; let y = g[mo + M_SPY] << 16u;
      let f1 = spawn(g[mo + M_X], g[mo + M_Y], g[g[mo + M_SEC] + C_FLOOR], MT_TELEPORT_FOG); snd(f1, sfx_telept);
      let s = g[subsec_at(x, y)]; let f2 = spawn(x, y, g[s + C_FLOOR], MT_TELEPORT_FOG); snd(f2, sfx_telept);
      let t = g[mo + M_TYPE]; let n = spawn(x, y, select(ONFLOOR, ONCEIL, (ti(t, TI_FLAGS) & MF_SPAWNCEILING) != 0), t);
      for (var i = M_SPX; i <= M_SPOPT; i++) { g[n + i] = g[mo + i]; }
      g[n + M_ANG] = ANG45 * (g[mo + M_SPANG] / 45); if ((g[mo + M_SPOPT] & 8) != 0) { g[n + M_FLAGS] |= MF_AMBUSH; }
      g[n + M_REACT] = 18; remove(mo);
    }
    default: {}
  }
}
fn step_move2(op: i32) {
  switch (op) {
    case OP_EXPLODE: {    // chapter 04 §6.1
      let mo = A; g[mo + M_MX] = 0; g[mo + M_MY] = 0; g[mo + M_MZ] = 0;
      push(OP_EXPLODE2, mo, 0, 0); push(OP_STATE, mo, ti(g[mo + M_TYPE], TI_DEATH), 0); explosion_paint(mo);
    }
    case OP_EXPLODE2: { shorten(A, 3); g[A + M_FLAGS] &= ~MF_MISSILE; snd(A, ti(g[A + M_TYPE], TI_DEATHSND)); }
    // ---- moving
    case OP_TRYMOVE: { g[G_FLOATOK] = 0; push(OP_TRYMOVE2, A, B, C); push(OP_CHECKPOS, A, B, C); }
    case OP_TRYMOVE2: {
      if (R == 0) { return; }
      let mo = A; let fl = g[mo + M_FLAGS]; let tf = g[G_TMFLOOR]; let tc = g[G_TMCEIL]; R = 0;
      if ((fl & MF_NOCLIP) == 0) {
        let z = g[mo + M_Z]; let h = g[mo + M_HEIGHT];
        if (tc - tf < h) { return; } g[G_FLOATOK] = 1;
        if ((fl & MF_TELEPORT) == 0 && (tc - z < h || tf - z > 24 * U)) { return; }
        if ((fl & (MF_DROPOFF | MF_FLOAT)) == 0 && tf - g[G_TMDROP] > 24 * U) { return; }
      }
      let ox = g[mo + M_X]; let oy = g[mo + M_Y]; unlink(mo); g[mo + M_FLOORZ] = tf; g[mo + M_CEILZ] = tc; g[mo + M_X] = B; g[mo + M_Y] = C; linkmo(mo); R = 1;
      if ((fl & (MF_TELEPORT | MF_NOCLIP)) == 0) { if (g[G_NSPEC] > 0) { push(OP_XSPEC, mo, ox, oy); } else { g[G_NSPEC] = -1; } }
    }
    case OP_XSPEC: {      // touched lines, last to first
      for (var i = 0; i < 500; i++) {
        var n = g[G_NSPEC]; if (n <= 0) { g[G_NSPEC] = -1; R = 1; return; }
        n--; g[G_NSPEC] = n; let l = g[SPECHIT + n]; let os = line_side(B, C, l);
        if (line_side(g[A + M_X], g[A + M_Y], l) != os && g[l + L_SPECIAL] != 0) { push(OP_XSPEC, A, B, C); push(OP_CROSS, l, os, A); return; }
      }
    }
    case OP_CHECKPOS: {   // chapter 05 §3: A object, B C place
      let mo = A; let x = B; let y = C; let fl = g[mo + M_FLAGS]; place_check(mo, x, y); g[G_HITLINE] = 0;
      if ((fl & MF_NOCLIP) != 0) { R = 1; return; }
      let r = g[mo + M_RADIUS]; let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY];
      let c0 = (x - r - ox - 32 * U) >> 23u; let c1 = (x + r - ox + 32 * U) >> 23u; let r0 = (y - r - oy - 32 * U) >> 23u; let r1 = (y + r - oy + 32 * U) >> 23u;
      for (var c = c0; c <= c1; c++) { for (var q = r0; q <= r1; q++) {
        if (c < 0 || q < 0 || c >= w || q >= h) { continue; }
        var t = g[g[G_BLINKS] + q * w + c];
        for (; t != 0; t = g[t + M_BNEXT]) {
          fuel--; let tf = g[t + M_FLAGS]; if ((tf & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE)) == 0) { continue; }
          let bd = g[t + M_RADIUS] + r; if (abs(g[t + M_X] - x) >= bd || abs(g[t + M_Y] - y) >= bd || t == mo) { continue; }
          if ((fl & MF_SKULLFLY) != 0) {
            let dmg = (rnd() % 8 + 1) * ti(g[mo + M_TYPE], TI_DAMAGE);
            push(OP_SKULLEND, 0, 0, 0); push5(OP_DAMAGE, t, mo, mo, dmg, 0); push5(OP_SPLAT, g[t + M_X], g[t + M_Y], 32, 2, 0); return;
          }
          if ((fl & MF_MISSILE) != 0) {
            let z = g[mo + M_Z]; let tz = g[t + M_Z]; if (z > tz + g[t + M_HEIGHT] || z + g[mo + M_HEIGHT] < tz) { continue; }
            let o = g[mo + M_TARGET];
            if (o != 0) { let a = g[o + M_TYPE]; let b = g[t + M_TYPE];
              if (a == b || (a == MT_BARON && b == MT_HELL_KNIGHT) || (a == MT_HELL_KNIGHT && b == MT_BARON)) { if (t == o) { continue; } if (b != MT_PLAYER) { R = 0; return; } } }
            if ((tf & MF_SHOOTABLE) == 0) { if ((tf & MF_SOLID) != 0) { R = 0; return; } continue; }
            let dmg = (rnd() % 8 + 1) * ti(g[mo + M_TYPE], TI_DAMAGE);
            push(OP_SETR, 0, 0, 0); push5(OP_DAMAGE, t, mo, o, dmg, select(0, NOCREDIT, g[mo + M_TYPE] == MT_BFG_SHOT)); return;
          }
          if ((tf & MF_SPECIAL) != 0) { if ((fl & MF_PICKUP) != 0) { touch_item(t, mo); } if ((tf & MF_SOLID) != 0) { R = 0; return; } continue; }
          if ((tf & MF_SOLID) != 0) {
            if (g[t + M_PLAYER] != 0 && g[mo + M_PLAYER] != 0 && abs(g[t + M_X] - g[mo + M_X]) < bd && abs(g[t + M_Y] - g[mo + M_Y]) < bd) { continue; }
            R = 0; return;
          }
        }
      } }
      R = check_lines(mo, x, y);
    }
    case OP_SKULLEND: {   // the object of the last position check stops (chapter 05 §3.2)
      let t = g[G_TMTHING]; g[t + M_FLAGS] &= ~MF_SKULLFLY; g[t + M_MX] = 0; g[t + M_MY] = 0; g[t + M_MZ] = 0; push(OP_SETR, 0, 0, 0); push(OP_STATE, t, ti(g[t + M_TYPE], TI_SPAWN), 0);
    }
    // ---- teleport placement: A object B C place, D cell column E row F the object handled last
    case OP_TELEMOVE: { place_check(A, B, C); push7(OP_TELESCAN, A, B, C, IMIN, 0, 0, 0); }
    case OP_TELESCAN: {
      let mo = A; let r = g[mo + M_RADIUS]; let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY];
      let c0 = (B - r - ox - 32 * U) >> 23u; let c1 = (B + r - ox + 32 * U) >> 23u; let r0 = (C - r - oy - 32 * U) >> 23u; let r1 = (C + r - oy + 32 * U) >> 23u;
      var c = D; var q = E; var t = F; if (c == IMIN) { c = c0; q = r0; }
      for (; c <= c1; c++) { for (; q <= r1; q++) {
        if (c < 0 || q < 0 || c >= w || q >= h) { t = 0; continue; }
        if (t == 0) { t = g[g[G_BLINKS] + q * w + c]; } else { t = g[t + M_BNEXT]; }
        for (; t != 0; t = g[t + M_BNEXT]) {
          if ((g[t + M_FLAGS] & MF_SHOOTABLE) == 0 || t == mo) { continue; }
          let bd = g[t + M_RADIUS] + r; if (abs(g[t + M_X] - B) >= bd || abs(g[t + M_Y] - C) >= bd) { continue; }
          if (g[mo + M_PLAYER] == 0 && g[G_MAP] != 30) { R = 0; return; }
          push7(OP_TELESCAN, A, B, C, c, q, t, H); push5(OP_DAMAGE, t, mo, mo, 10000, H); return;
        }
        t = 0;
      } q = r0; }
      let s = g[subsec_at(B, C)]; unlink(mo); g[mo + M_FLOORZ] = g[s + C_FLOOR]; g[mo + M_CEILZ] = g[s + C_CEIL]; g[mo + M_X] = B; g[mo + M_Y] = C; linkmo(mo); R = 1;
      g[mo + M_PX] = B; g[mo + M_PY] = C;
    }
    // ---- sliding
    case OP_SLIDE: {      // A object, B tries made
      let mo = A; if (B == 2) { push(OP_STAIR, mo, 0, 0); return; }
      let x = g[mo + M_X]; let y = g[mo + M_Y]; let r = g[mo + M_RADIUS]; let mx = g[mo + M_MX]; let my = g[mo + M_MY];
      let lx = x + select(-r, r, mx > 0); let tx = x - select(-r, r, mx > 0); let ly = y + select(-r, r, my > 0); let ty = y - select(-r, r, my > 0);
      var best = U + 1; var line = 0;
      for (var k = 0; k < 3; k++) {
        let sx = select(lx, tx, k == 1); let sy = select(ly, ty, k == 2); trace(sx, sy, sx + mx, sy + my, false);
        while (next_crossing(U)) {
          let l = iwhat; let fr = ifrac;
          if ((g[l + L_FLAGS] & 4) == 0) { if (line_side(x, y, l) == 1) { continue; } }
          else { opening(l); let h = g[mo + M_HEIGHT]; let z = g[mo + M_Z]; if (!(g[G_OPRANGE] < h || g[G_OPTOP] - z < h || g[G_OPBOT] - z > 24 * U)) { continue; } }
          if (fr < best) { best = fr; line = l; }
          break;
        }
      }
      if (best == U + 1) { push(OP_STAIR, mo, 0, 0); return; }
      push5(OP_SLIDE2, mo, B + 1, best, line, 0); let f = best - 0x800; R = 1;
      if (f > 0) { push(OP_TRYMOVE, mo, x + mul(mx, f), y + mul(my, f)); }
    }
    case OP_SLIDE2: {
      let mo = A; if (R == 0) { push(OP_STAIR, mo, 0, 0); return; }
      let rem = min(U, U - C); if (rem <= 0) { return; }
      var tx = mul(g[mo + M_MX], rem); var ty = mul(g[mo + M_MY], rem); let l = D; let sl = g[l + L_SLOPE];
      if (sl == 0) { ty = 0; } else if (sl == 1) { tx = 0; } else {
        var la = r2a(g[l + L_DX], g[l + L_DY]); if (line_side(g[mo + M_X], g[mo + M_Y], l) == 1) { la += ANG180; }
        var da = r2a(tx, ty) - la; if (u32(da) > 0x80000000u) { da += ANG180; }
        let n = mul(adist(tx, ty), fcos(da)); tx = mul(n, fcos(la)); ty = mul(n, fsin(la));
      }
      g[mo + M_MX] = tx; g[mo + M_MY] = ty; push(OP_SLIDE3, mo, B, 0); push(OP_TRYMOVE, mo, g[mo + M_X] + tx, g[mo + M_Y] + ty);
    }
    case OP_SLIDE3: { if (R == 0) { push(OP_SLIDE, A, B, 0); } }
    case OP_STAIR: { push(OP_STAIR2, A, 0, 0); push(OP_TRYMOVE, A, g[A + M_X], g[A + M_Y] + g[A + M_MY]); }
    default: {}
  }
}
fn step_move3(op: i32) {
  switch (op) {
    case OP_STAIR2: { if (R == 0) { push(OP_TRYMOVE, A, g[A + M_X] + g[A + M_MX], g[A + M_Y]); } }
    // ---- aiming: A shooter B angle C range D tries (3: also 5.6 degrees to both sides). R is the slope, G_AIMANG the angle
    case OP_AIM: {
      let mo = A; var an = B; g[G_LTARGET] = 0; var slope = 0;
      for (var k = 0; k < D; k++) {
        if (k == 1) { an = B + 0x4000000; } if (k == 2) { an = B - 0x4000000; }
        let x = g[mo + M_X]; let y = g[mo + M_Y]; let ru = C >> 16u; trace(x, y, x + ru * fcos(an), y + ru * fsin(an), true);
        let sz = g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u) + 8 * U; var top = 40960; var bot = -40960; g[G_RANGE] = C; slope = 0;
        while (next_crossing(U)) {
          let w = iwhat; let dist = mul(C, ifrac);
          if (ikind == 1) {
            if ((g[w + L_FLAGS] & 4) == 0) { break; } opening(w); if (g[G_OPBOT] >= g[G_OPTOP]) { break; }
            let f = g[w + L_FS]; let b = g[w + L_BS];
            if (b == 0 || g[f + C_FLOOR] != g[b + C_FLOOR]) { bot = max(bot, div(g[G_OPBOT] - sz, dist)); }
            if (b == 0 || g[f + C_CEIL] != g[b + C_CEIL]) { top = min(top, div(g[G_OPTOP] - sz, dist)); }
            if (top <= bot) { break; } continue;
          }
          if (w == mo || (g[w + M_FLAGS] & MF_SHOOTABLE) == 0) { continue; }
          let tt = div(g[w + M_Z] + g[w + M_HEIGHT] - sz, dist); if (tt < bot) { continue; } let tb = div(g[w + M_Z] - sz, dist); if (tb > top) { continue; }
          slope = (min(tt, top) + max(tb, bot)) / 2; g[G_LTARGET] = w; break;
        }
        if (g[G_LTARGET] != 0) { break; }
      }
      R = slope; g[G_AIMANG] = an;
    }
    // ---- a shot: A shooter B angle C range D slope E damage F paint: radius + 256 * side + 1024 drips
    case OP_SHOOT: {
      g[G_SHMO] = A; g[G_SHAN] = B; g[G_SHRANGE] = C; g[G_SHSLOPE] = D; g[G_SHDMG] = E; g[G_SHPAINT] = F; g[G_RANGE] = C;
      let x = g[A + M_X]; let y = g[A + M_Y]; let ru = C >> 16u; trace(x, y, x + ru * fcos(B), y + ru * fsin(B), true); push(OP_SHOOT2, 0, 0, 0);
    }
    case OP_SHOOT2: {     // A: the line just handled by its special, with B its fraction
      let mo = g[G_SHMO]; let range = g[G_SHRANGE]; let slope = g[G_SHSLOPE]; let paint = g[G_SHPAINT]; let dmg = g[G_SHDMG];
      let sz = g[mo + M_Z] + (g[mo + M_HEIGHT] >> 1u) + 8 * U; var l = A; var hit = 0; var fr = 0; let side = (paint >> 8u) & 3; let rad = paint & 255; let pts = pl_of(mo);
      for (var i = 0; i < 1400; i++) {
        if (l == 0) {
          if (!next_crossing(U)) { break; }
          if (ikind == 0) {
            let w = iwhat; if (w == mo || (g[w + M_FLAGS] & MF_SHOOTABLE) == 0) { continue; }
            let d = mul(range, ifrac); if (div(g[w + M_Z] + g[w + M_HEIGHT] - sz, d) < slope || div(g[w + M_Z] - sz, d) > slope) { continue; }
            hit = w; fr = ifrac - div(10 * U, range); break;
          }
          l = iwhat; let sp = g[l + L_SPECIAL];
          if (sp == 24 || sp == 46 || sp == 47) { push(OP_SHOOT2, l, ifrac, 0); push(OP_SHOOTSPEC, l, mo, 0); return; }
        } else { ifrac = B; }
        let d = mul(range, ifrac); var stop = (g[l + L_FLAGS] & 4) == 0;
        if (!stop) { opening(l); let f = g[l + L_FS]; let b = g[l + L_BS];
          if ((b == 0 || g[f + C_FLOOR] != g[b + C_FLOOR]) && div(g[G_OPBOT] - sz, d) > slope) { stop = true; }
          if ((b == 0 || g[f + C_CEIL] != g[b + C_CEIL]) && div(g[G_OPTOP] - sz, d) < slope) { stop = true; } }
        if (stop) { hit = l; fr = ifrac - div(4 * U, range); break; }
        l = 0;
      }
      let x = g[G_TRX] + mul(g[G_TRDX], fr); let y = g[G_TRY] + mul(g[G_TRDY], fr); let dist = mul(fr, range); let z = sz + mul(slope, dist);
      if ((paint & 1024) != 0) { for (var k = 1; k <= 4; k++) { let d = k * 64 * U; if (hit == 0 || d <= dist) {
        let an = g[G_SHAN]; splat(g[mo + M_X] + mul(d, fcos(an)), g[mo + M_Y] + mul(d, fsin(an)), 16, 1, pts); } } }
      if (hit == 0) { return; }
      if (l != 0) { if (rad != 0) { push5(OP_SPLAT, x, y, rad, side, select(0, pts, side == 1)); }
        let f = g[l + L_FS]; let b = g[l + L_BS]; let sky = sky_ceiling(f) && (z > g[f + C_CEIL] || (b != 0 && sky_ceiling(b)));
        if (!sky) { puff(x, y, z); if (rad != 0) { wallmark(l, x, y, z, rad, side); } } return;
      }
      if ((g[hit + M_FLAGS] & MF_NOBLOOD) != 0) { puff(x, y, z); } else { blood(x, y, z, dmg, select(1, 2, g[hit + M_PLAYER] != 0)); }
      if (dmg != 0) { push5(OP_DAMAGE, hit, mo, mo, dmg, 0); }
      if (rad != 0) { push5(OP_SPLAT, x, y, rad, side, select(0, pts, side == 1)); }
    }
    // ---- a blast: A place B to blame C strength D flags E row F column H object handled last
    case OP_BLAST: {
      let mo = A; let x = g[mo + M_X]; let y = g[mo + M_Y]; let dd = C * U; let w = g[G_BMW]; let h = g[G_BMH]; let ox = g[G_BMX]; let oy = g[G_BMY];
      let c0 = (x - dd - ox) >> 23u; let c1 = (x + dd - ox) >> 23u; let r0 = (y - dd - oy) >> 23u; let r1 = (y + dd - oy) >> 23u; var q = E; var c = F; var t = H; if (q == IMIN) { q = r0; c = c0; }
      for (; q <= r1; q++) { for (; c <= c1; c++) {
        if (c < 0 || q < 0 || c >= w || q >= h) { t = 0; continue; }
        if (t == 0) { t = g[g[G_BLINKS] + q * w + c]; } else { t = g[t + M_BNEXT]; }
        for (; t != 0; t = g[t + M_BNEXT]) {
          fuel--; if ((g[t + M_FLAGS] & MF_SHOOTABLE) == 0 || g[t + M_TYPE] == MT_CYBERDEMON || g[t + M_TYPE] == MT_SPIDER_MASTERMIND) { continue; }
          let d = max(0, (max(abs(g[t + M_X] - x), abs(g[t + M_Y] - y)) - g[t + M_RADIUS]) >> 16u); if (d >= C) { continue; }
          if (sight(t, mo)) { push7(OP_BLAST, A, B, C, D, q, c, t); push5(OP_DAMAGE, t, mo, B, C - d, D); return; }
        }
        t = 0;
      } c = c0; }
    }
    // ---- squeeze check: A sector B crushing C column D row E object handled last
    case OP_SQUEEZE: { g[G_NOFIT] = 0; g[G_CRUSH] = B; push5(OP_SQUEEZE1, A, 0, g[A + C_BX0], g[A + C_BY0], 0); }
    case OP_SQUEEZE1: {
      var c = C; var q = D; var t = E; let w = g[G_BMW];
      for (; c <= g[A + C_BX1]; c++) { for (; q <= g[A + C_BY1]; q++) {
        if (c >= 0 && q >= 0 && c < w && q < g[G_BMH]) {
          if (t == 0) { t = g[g[G_BLINKS] + q * w + c]; } else { t = g[t + M_BNEXT]; }
          if (t != 0) { push5(OP_SQUEEZE1, A, 0, c, q, t); push(OP_SQUEEZE2, t, select(0, 1, g[t + M_Z] == g[t + M_FLOORZ]), 0); push(OP_CHECKPOS, t, g[t + M_X], g[t + M_Y]); return; }
        }
        t = 0;
      } q = g[A + C_BY0]; }
    }
    case OP_SQUEEZE2: {   // A object B stood on the floor
      let t = A; let tf = g[G_TMFLOOR]; let tc = g[G_TMCEIL]; g[t + M_FLOORZ] = tf; g[t + M_CEILZ] = tc; let h = g[t + M_HEIGHT];
      if (B != 0) { g[t + M_Z] = tf; } else if (g[t + M_Z] + h > tc) { g[t + M_Z] = tc - h; }
      if ((g[t + M_FLAGS] & MF_SURR) != 0 || tc - tf >= h) { return; }
      if (g[t + M_HEALTH] <= 0) { setst(t, 895); g[t + M_FLAGS] &= ~MF_SOLID; g[t + M_HEIGHT] = 0; g[t + M_RADIUS] = 0; return; }
      if ((g[t + M_FLAGS] & MF_DROPPED) != 0) { remove(t); return; }
      if ((g[t + M_FLAGS] & MF_SHOOTABLE) == 0) { return; }
      g[G_NOFIT] = 1;
      if (g[G_CRUSH] != 0 && (clock & 3) == 0) { push(OP_CRUSHBLOOD, t, 0, 0); push5(OP_DAMAGE, t, 0, 0, 10, 0); }
    }
    case OP_CRUSHBLOOD: { let b = spawn(g[A + M_X], g[A + M_Y], g[A + M_Z] + g[A + M_HEIGHT] / 2, MT_BLOOD); g[b + M_SPOPT] = select(1, 2, g[A + M_PLAYER] != 0); g[b + M_MX] = subr() << 12u; g[b + M_MY] = subr() << 12u; }
    // ---- moving a plane: A sector B speed C goal D crushing E 0 floor 1 ceiling F direction. R: 0 moved 1 blocked 2 arrived
    case OP_PLANE: {
      let q = A + C_FLOOR + E; let old = g[q]; let last = select(old + B > C, old - B < C, F < 0);
      if (last) { g[q] = C; push5(OP_PLANE2, A, old, q, D, 9); } else { g[q] = old + select(B, -B, F < 0); push5(OP_PLANE2, A, old, q, D, E * 2 + select(0, 1, F < 0)); }
      push(OP_SQUEEZE, A, D, 0);
    }
    case OP_PLANE2: {     // E: 9 last step, 0 floor up, 1 floor down, 2 ceiling up, 3 ceiling down
      if (g[G_NOFIT] == 0) { R = select(0, 2, E == 9); return; }
      if (E == 2) { R = 0; return; }
      if ((E == 0 || E == 3) && D == 1) { R = 1; return; }
      g[C] = B; push(OP_SETR, select(1, 2, E == 9), 0, 0); push(OP_SQUEEZE, A, D, 0);
    }
    default: {}
  }
}
