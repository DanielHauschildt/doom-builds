// Doors, floors, stairs, ceilings, lifts, lights, switches, teleports (chapter 08)
//!enum K_ 1 DOOR FLOOR CEIL LIFT BROKEN STROBE GLOW FIRE
//!enum GA_ 0 NONE LOADLEVEL NEWGAME LOADGAME SAVEGAME PLAYDEMO COMPLETED VICTORY WORLDDONE SCREENSHOT
fn nb(l: i32, s: i32) -> i32 { if ((g[l + L_FLAGS] & 4) == 0) { return 0; } let f = g[l + L_FS]; return select(f, g[l + L_BS], f == s); }
// 0 lowest floor, 1 highest floor, 2 next floor, 3 lowest ceiling, 4 highest ceiling, 5 darkest light, 6 brightest light
fn around(s: i32, what: i32) -> i32 {
  var v = 0; var lim = g[s + C_FLOOR]; var n = 0;
  switch (what) { case 0: { v = lim; } case 1: { v = -500 * U; } case 2: { v = IMAX; } case 3: { v = IMAX; } case 5: { v = g[s + C_LIGHT]; } default: {} }
  for (var i = 0; i < g[s + C_LN]; i++) {
    let o = nb(g[g[s + C_LB] + i], s); if (o == 0) { continue; } let f = g[o + C_FLOOR]; let c = g[o + C_CEIL]; let l = g[o + C_LIGHT];
    switch (what) {
      case 0: { v = min(v, f); } case 1: { v = max(v, f); }
      case 2: { if (f > lim) { v = min(v, f); n++; if (n == 22) { lim = f; } if (n > 22) { g[G_FATAL] = 6; } } }
      case 3: { v = min(v, c); } case 4: { v = max(v, c); } case 5: { v = min(v, l); } default: { v = max(v, l); }
    }
  }
  if (what == 2 && n == 0) { return g[s + C_FLOOR]; } return v;
}
fn next_tagged(tag: i32, after: i32) -> i32 { for (var i = after + 1; i < g[G_NUMSEC]; i++) { if (g[g[G_SECS] + i * CS + C_TAG] == tag) { return i; } } return -1; }
fn mover(kind: i32, sec: i32) -> i32 { let m = alloc(kind); if (kind <= K_LIFT) { g[sec + C_DATA] = m; } return m; }
fn new_floor(s: i32, ty: i32, crush: i32, dir: i32, goal: i32, speed: i32, sp: i32, fl: i32) {
  let m = mover(K_FLOOR, s); g[m + V_0] = ty; g[m + V_1] = crush; g[m + V_2] = s; g[m + V_3] = dir; g[m + V_4] = sp; g[m + V_5] = fl; g[m + V_6] = goal; g[m + V_7] = speed;
}
fn new_door(s: i32, ty: i32, top: i32, dir: i32, wait: i32, left: i32) {
  let m = mover(K_DOOR, s); g[m + V_0] = ty; g[m + V_1] = s; g[m + V_2] = top; g[m + V_3] = select(2 * U, 8 * U, ty >= 5); g[m + V_4] = dir; g[m + V_5] = wait; g[m + V_6] = left;
}
fn new_strobe(s: i32, dark: i32, sync: bool) {
  let m = mover(K_STROBE, s); let lo = around(s, 5); let hi = g[s + C_LIGHT]; g[m + V_0] = s; g[m + V_2] = select(lo, 0, lo == hi); g[m + V_3] = hi; g[m + V_4] = dark; g[m + V_5] = 5;
  g[s + C_SPECIAL] = 0; if (sync) { g[m + V_1] = 1; } else { g[m + V_1] = (rnd() & 7) + 1; }
}
fn exit_level(secret: bool) {
  g[G_SECRETEXIT] = select(0, 1, secret && !(g[G_EDITION] == 3 && lump(vec2(0x3350414d, 0x31)) < 0)); g[G_ACTION] = GA_COMPLETED;
}
fn shortest_texture(s: i32) -> i32 {
  var v = IMAX; for (var i = 0; i < g[s + C_LN]; i++) { let l = g[g[s + C_LB] + i]; if ((g[l + L_FLAGS] & 4) == 0) { continue; }
    for (var k = 0; k < 2; k++) { let d = g[l + L_SD0 + k]; if (d >= 0) { v = min(v, g[TEXB + g[g[G_SIDES] + d * DS + D_BOT] * 8 + 3] << 16u); } } }
  return v;
}
// Starts what a line does: class, type; tag; the line or 0. Answers whether something started.
fn start(cls: i32, ty: i32, amount: i32, tag: i32, l: i32) -> bool {
  var ok = false; let fs = select(0, g[l + L_FS], l != 0);
  if (cls == 5 && ty >= 3) { for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_CEIL && g[t + V_7] == tag && g[t + V_6] == 0 && g[t + V_9] != 0) { g[t + V_6] = g[t + V_8]; } } }
  if (cls == 7 && ty == 0) { for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_LIFT && g[t + V_9] == tag && g[t + V_6] == 3) { g[t + V_6] = g[t + V_7]; } } }
  if (cls == 6 || cls == 8) {
    for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) {
      if (cls == 6 && g[t] == K_CEIL && g[t + V_7] == tag && g[t + V_6] != 0 && g[t + V_9] != 0) { g[t + V_8] = g[t + V_6]; g[t + V_6] = 0; ok = true; }
      if (cls == 8 && g[t] == K_LIFT && g[t + V_9] == tag && g[t + V_6] != 3) { g[t + V_7] = g[t + V_6]; g[t + V_6] = 3; ok = true; }
    }
    return ok;
  }
  var bright = 0;
  for (var n = next_tagged(tag, -1); n >= 0; n = next_tagged(tag, n)) {
    let s = g[G_SECS] + n * CS; let own = g[s + C_FLOOR]; fuel -= 20;
    if (cls == 9 && ty < 4) {
      if (ty == 0 && bright == 0) { bright = around(s, 6); }
      var v = bright; if (ty == 1) { v = 255; } if (ty == 2) { v = 35; } if (ty == 3) { v = around(s, 5); } g[s + C_LIGHT] = v; ok = true; continue;
    }
    if (g[s + C_DATA] != 0) { continue; }
    ok = true;
    switch (cls) {
      case 9: { new_strobe(s, 35, false); }
      case 1: {
        let top = select(around(s, 3) - 4 * U, g[s + C_CEIL], ty == 1); let close = ty == 1 || ty == 2 || ty == 7;
        new_door(s, ty, top, select(1, -1, close), 150, 0);
        if (close) { snd_sec(s, select(sfx_dorcls, sfx_bdcls, ty == 7)); } else if (top != g[s + C_CEIL]) { snd_sec(s, select(sfx_doropn, sfx_bdopn, ty >= 5)); }
      }
      case 2: {
        var dir = 1; var speed = U; var goal = 0; var crush = 0; var sp = 0; var fl = 0;
        switch (ty) {
          case 0: { dir = -1; goal = around(s, 1); }
          case 1: { dir = -1; goal = around(s, 0); }
          case 2: { dir = -1; speed = 4 * U; goal = around(s, 1); if (goal != own) { goal += 8 * U; } }
          case 3, 9: { goal = min(around(s, 3), g[s + C_CEIL]); if (ty == 9) { goal -= 8 * U; crush = 1; } }
          case 4: { goal = around(s, 2); } case 10: { speed = 4 * U; goal = around(s, 2); }
          case 5: { goal = own + shortest_texture(s); }
          case 7: { goal = own + 24 * U; } case 12: { goal = own + 512 * U; }
          case 8: { goal = own + 24 * U; g[s + C_FPIC] = g[fs + C_FPIC]; g[s + C_SPECIAL] = g[fs + C_SPECIAL]; }
          default: { dir = -1; goal = around(s, 0); fl = g[s + C_FPIC]; var q = s;       // 6: lower and change
            for (var i = 0; i < g[q + C_LN]; i++) {
              let at = g[s + C_LB] + i; if (at >= g[G_LLIST] + g[G_TOTLL]) { break; } let k = g[at]; if ((g[k + L_FLAGS] & 4) == 0) { continue; }
              q = select(g[k + L_FS], g[k + L_BS], g[k + L_FS] == s); if (g[q + C_FLOOR] == goal) { fl = g[q + C_FPIC]; sp = g[q + C_SPECIAL]; break; }
            } }
        }
        new_floor(s, ty, crush, dir, goal, speed, sp, fl);
      }
      case 3: {   // stairs
        let step = select(8, 16, ty == 1) * U; let speed = select(U / 4, 4 * U, ty == 1); var h = own + step; new_floor(s, 0, 10, 1, h, speed, 0, 0);
        var q = s; let flat = g[s + C_FPIC]; var more = true;
        while (more) { more = false;
          for (var i = 0; i < g[q + C_LN]; i++) {
            let k = g[g[q + C_LB] + i]; if ((g[k + L_FLAGS] & 4) == 0 || g[k + L_FS] != q) { continue; } let o = g[k + L_BS]; if (o == 0 || g[o + C_FPIC] != flat) { continue; }
            h += step; if (g[o + C_DATA] != 0) { continue; } q = o; new_floor(q, 0, 10, 1, h, speed, 0, 0); more = true; break;
          } }
        n = g[q + C_NUM];
      }
      case 4: {   // donut
        let ring = nb(g[g[s + C_LB]], s); if (ring == 0) { return true; }
        for (var i = 0; i < g[ring + C_LN]; i++) {
          let k = g[g[ring + C_LB] + i]; let m = g[k + L_BS]; if (m == s) { continue; }
          let goal = select(0, g[m + C_FLOOR], m != 0); let flat = select(22, g[m + C_FPIC], m != 0);
          new_floor(ring, 11, 0, 1, goal, U / 2, 0, flat); new_floor(s, 0, 0, -1, goal, U / 2, 0, 0); break;
        }
      }
      case 5: {
        let m = mover(K_CEIL, s); g[m + V_0] = ty; g[m + V_1] = s; g[m + V_4] = select(U, 2 * U, ty == 4); g[m + V_5] = select(0, 1, ty >= 3); g[m + V_6] = select(-1, 1, ty == 1); g[m + V_7] = g[s + C_TAG];
        if (ty == 0) { g[m + V_2] = own; } else if (ty != 1) { g[m + V_2] = own + 8 * U; } if (ty == 1) { g[m + V_3] = around(s, 4); } if (ty >= 3) { g[m + V_3] = g[s + C_CEIL]; }
        var c = 0; for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_CEIL && g[t + V_9] != 0) { c++; } } g[m + V_9] = select(0, 1, c < 30);
      }
      case 7: {
        let m = mover(K_LIFT, s); g[m + V_0] = s; g[m + V_9] = tag; g[m + V_10] = ty; var speed = 4 * U; var lo = 0; var hi = own; var wait = 105; var ph = 1; var sn = sfx_pstart;
        if (ty == 2) { speed = U / 2; hi = own + amount * U; wait = 0; ph = 0; g[s + C_FPIC] = g[fs + C_FPIC]; sn = sfx_stnmov; }
        else if (ty == 3) { speed = U / 2; hi = around(s, 2); wait = 0; ph = 0; g[s + C_FPIC] = g[fs + C_FPIC]; g[s + C_SPECIAL] = 0; sn = sfx_stnmov; }
        else { lo = around(s, 0); if (ty == 4) { speed = 8 * U; } if (ty == 0) { speed = U; hi = max(own, around(s, 1)); ph = rnd() & 1; } }
        g[m + V_1] = speed; g[m + V_2] = lo; g[m + V_3] = hi; g[m + V_4] = wait; g[m + V_6] = ph; snd_sec(s, sn);
      }
      default: {}
    }
  }
  return ok;
}
// how it is set off (1 cross once 2 cross again 3 use once 4 use again 5 shoot once 6 shoot again), class, type, amount or key (1 blue 2 red 3 yellow)
// as one number: how + class * 10 + type * 1000 + (amount or key) * 100000
const SPECIALS = array<i32, 142>(
  0, 0, 3011, 2011, 11, 3021, 4051, 33, 31, 43,
  1071, 113, 91, 1091, 3202073, 2402073, 1011, 4091, 4023, 21,
  3073, 1073, 3071, 1023, 3025, 3051, 0, 0, 0, 13,
  5021, 0, 0, 0, 0, 2091, 2021, 6021, 1021, 101,
  1051, 53, 2014, 54, 2051, 24, 3016, 3075, 0, 3053,
  2013, 123, 112, 71, 81, 9023, 9021, 61, 7021, 8021,
  1024, 3014, 1074, 14, 3024, 9024, 2402074, 3202074, 3074, 4024,
  2024, 2023, 2052, 3052, 62, 2012, 1012, 4052, 0, 2092,
  92, 1092, 1022, 22, 6022, 0, 3012, 72, 1072, 82,
  12, 3022, 7022, 8022, 9022, 3072, 5022, 102, 2022, 106014,
  1031, 3023, 23, 3013, 3091, 5012, 6012, 7012, 5011, 6011,
  7011, 5013, 6013, 7013, 5014, 6014, 7014, 0, 0, 4021,
  4072, 4071, 4073, 4074, 122, 101, 102, 1033, 4022, 10022,
  10021, 10023, 10024, 106013, 206014, 206013, 306014, 306013, 1094, 2094,
  12023, 5051,);
fn special(n: i32) -> vec4<i32> { if (n < 0 || n > 141) { return vec4(0, 0, 0, 0); } var tab = SPECIALS; let v = tab[n]; return vec4(v % 10, v / 10 % 100, v / 1000 % 100, v / 100000); }
fn change_switch(l: i32, again: bool) {
  if (!again) { g[l + L_SPECIAL] = 0; } let sd = g[G_SIDES] + g[l + L_SD0] * DS;
  for (var i = 0; i < g[G_NUMSW]; i++) { let t = g[SWB + i]; if (t == 0) { continue; } var w = -1;
    if (g[sd + D_TOP] == t) { w = D_TOP; } else if (g[sd + D_MID] == t) { w = D_MID; } else if (g[sd + D_BOT] == t) { w = D_BOT; } if (w < 0) { continue; }
    if (g[BTN + 3] != 0) { snd_sec(g[BTN + 4], sfx_swtchn); } else { snd0(sfx_swtchn); }
    g[sd + w] = g[SWB + (i ^ 1)];
    if (again) { var at = -1; for (var b = 0; b < 16; b++) { let q = BTN + b * 5; if (g[q + 3] != 0 && g[q] == l) { return; } if (g[q + 3] == 0 && at < 0) { at = q; } }
      if (at < 0) { g[G_FATAL] = 7; return; } g[at] = l; g[at + 1] = w; g[at + 2] = t; g[at + 3] = 35; g[at + 4] = g[l + L_FS]; }
    return;
  }
}
fn has_key(p: i32, k: i32) -> bool { let i = select(select(1, 2, k == 2), 0, k == 1); return g[p + P_KEYS + i] != 0 || g[p + P_KEYS + i + 3] != 0; }
fn direct_door(l: i32, mo: i32) {
  let n = g[l + L_SPECIAL]; let p = pl_of(mo); var key = 0;
  if (n == 26 || n == 32) { key = 1; } if (n == 28 || n == 33) { key = 2; } if (n == 27 || n == 34) { key = 3; }
  if (key != 0) { if (p == 0) { return; } if (!has_key(p, key)) { message(p, select(select(TX_NEED_YELLOW_KEY_FOR_DOOR, TX_NEED_RED_KEY_FOR_DOOR, key == 2), TX_NEED_BLUE_KEY_FOR_DOOR, key == 1)); snd0(sfx_oof); return; } }
  let s = g[l + L_BS]; if (s == 0) { g[G_FATAL] = 8; return; } let m = g[s + C_DATA];
  if (m != 0 && (n == 1 || n == 26 || n == 27 || n == 28 || n == 117)) { if (g[m + V_4] == -1) { g[m + V_4] = 1; } else if (p != 0) { g[m + V_4] = -1; } return; }
  snd_sec(s, select(sfx_doropn, sfx_bdopn, n == 117 || n == 118)); var ty = 0; if (n >= 31 && n <= 34) { ty = 3; } if (n == 117) { ty = 5; } if (n == 118) { ty = 6; }
  if (ty == 3 || ty == 6) { g[l + L_SPECIAL] = 0; } new_door(s, ty, around(s, 3) - 4 * U, 1, 150, 0);
}
fn step_spec1(op: i32) {
  switch (op) {
    case OP_START: { R = select(0, 1, start(A, B, C, D, E)); }
    case OP_AFTERUSE: { if (R != 0 || B != 0) { change_switch(A, C != 0); } R = 1; }
    case OP_CROSS: {      // A line B side it came from C object
      let n = g[A + L_SPECIAL]; let t = g[C + M_TYPE];
      if (g[C + M_PLAYER] == 0) {
        if (t == MT_ROCKET || t == MT_PLASMA_SHOT || t == MT_BFG_SHOT || t == MT_IMP_SHOT || t == MT_CACODEMON_SHOT || t == MT_BARON_SHOT) { return; }
        if (n != 4 && n != 10 && n != 88 && n != 39 && n != 97 && n != 125 && n != 126) { return; }
      } else if (n == 125 || n == 126) { return; }
      let i = special(n); if (i.x != 1 && i.x != 2) { return; }
      if (i.x == 1) { g[A + L_SPECIAL] = 0; }
      if (i.y == 10) { push(OP_TELEPORT, A, B, C); } else if (i.y >= 11) { exit_level(i.y == 12); } else { push5(OP_START, i.y, i.z, i.w, g[A + L_TAG], A); }
    }
    case OP_USESPEC: {    // A line B side C object; R 1 if it counts as a success
      let n = g[A + L_SPECIAL]; if (B != 0) { R = select(0, 1, n == 124); return; }
      if (g[C + M_PLAYER] == 0 && ((g[A + L_FLAGS] & 32) != 0 || (n != 1 && (n < 32 || n > 34)))) { R = 0; return; }
      R = 1; if (n == 1 || (n >= 26 && n <= 28) || (n >= 31 && n <= 34) || n == 117 || n == 118) { direct_door(A, C); return; }
      let i = special(n); if (i.x != 3 && i.x != 4) { return; }
      if (i.y == 1 && i.w != 0) { let p = pl_of(C); if (p == 0) { return; } if (!has_key(p, i.w)) { message(p, select(select(TX_NEED_YELLOW_KEY_FOR_SWITCH, TX_NEED_RED_KEY_FOR_SWITCH, i.w == 2), TX_NEED_BLUE_KEY_FOR_SWITCH, i.w == 1)); snd0(sfx_oof); return; } }
      if (i.y >= 11) { change_switch(A, false); exit_level(i.y == 12); return; }
      push(OP_AFTERUSE, A, select(0, 1, i.y == 9), i.x - 3); push5(OP_START, i.y, i.z, i.w, g[A + L_TAG], A);
    }
    case OP_SHOOTSPEC: {  // A line B object
      let n = g[A + L_SPECIAL]; if (g[B + M_PLAYER] == 0 && n != 46) { return; }
      let i = special(n); push(OP_AFTERUSE, A, 1, i.x - 5); push5(OP_START, i.y, i.z, i.w, g[A + L_TAG], A);
    }
    case OP_TELEPORT: {   // A line B side C object
      if (B == 1 || (g[C + M_FLAGS] & MF_MISSILE) != 0) { return; }
      for (var n = next_tagged(g[A + L_TAG], -1); n >= 0; n = next_tagged(g[A + L_TAG], n)) { let s = g[G_SECS] + n * CS;
        for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_MOBJ && g[t + M_TYPE] == MT_TELEPORT_DESTINATION && g[t + M_SEC] == s) {
          push7(OP_TELE2, C, g[t + M_ANG], g[t + M_X], g[t + M_Y], g[C + M_X], g[C + M_Y], g[C + M_Z]); push(OP_TELEMOVE, C, g[t + M_X], g[t + M_Y]); return; } } }
    }
    case OP_TELE2: {      // chapter 08 §9 steps 3 to 7: A object B angle C D place E F H old x y z
      if (R == 0) { return; } let mo = A; let p = pl_of(mo); let z = g[mo + M_FLOORZ]; g[mo + M_Z] = z; g[mo + M_PZ] = z; if (p != 0) { g[p + P_VIEWZ] = z + g[p + P_VH]; g[G_CAMRESET] = 1; }
      let f = spawn(E, F, H, MT_TELEPORT_FOG); snd(f, sfx_telept); let k = spawn(C + 20 * fcos(B), D + 20 * fsin(B), z, MT_TELEPORT_FOG); snd(k, sfx_telept);
      if (p != 0) { g[mo + M_REACT] = 18; } g[mo + M_ANG] = B; g[mo + M_MX] = 0; g[mo + M_MY] = 0; g[mo + M_MZ] = 0;
    }
    // ---- turns
    case OP_DOOR: { let s = g[A + V_1]; let d = g[A + V_4];
      if (d == 0 || d == 2) { let c = g[A + V_6] - 1; g[A + V_6] = c; if (c != 0) { return; } let ty = g[A + V_0];
        if (d == 2) { if (ty == 4) { g[A + V_4] = 1; g[A + V_0] = 0; snd_sec(s, sfx_doropn); } return; }
        if (ty == 0) { g[A + V_4] = -1; snd_sec(s, sfx_dorcls); } else if (ty == 5) { g[A + V_4] = -1; snd_sec(s, sfx_bdcls); } else if (ty == 1) { g[A + V_4] = 1; snd_sec(s, sfx_doropn); } return; }
      push(OP_DOOR2, A, d, 0); push7(OP_PLANE, s, g[A + V_3], select(g[A + V_2], g[s + C_FLOOR], d == -1), 0, 1, d, 0);
    }
    case OP_DOOR2: { let s = g[A + V_1]; let ty = g[A + V_0];
      if (R == 2) {
        if (B == -1) { if (ty == 0 || ty == 2 || ty == 5 || ty == 7) { g[s + C_DATA] = 0; g[A] = 0; if (ty >= 5) { snd_sec(s, sfx_bdcls); } } else if (ty == 1) { g[A + V_4] = 0; g[A + V_6] = 1050; } }
        else { if (ty == 0 || ty == 5) { g[A + V_4] = 0; g[A + V_6] = g[A + V_5]; } else if (ty == 1 || ty == 3 || ty == 6) { g[s + C_DATA] = 0; g[A] = 0; } }
      } else if (R == 1 && B == -1 && ty != 2 && ty != 7) { g[A + V_4] = 1; snd_sec(s, sfx_doropn); }
    }
    case OP_FLOOR: { push(OP_FLOOR2, A, 0, 0); push7(OP_PLANE, g[A + V_2], g[A + V_7], g[A + V_6], g[A + V_1], 0, g[A + V_3], 0); }
    case OP_FLOOR2: { let s = g[A + V_2]; if ((clock & 7) == 0) { snd_sec(s, sfx_stnmov); } if (R != 2) { return; }
      g[s + C_DATA] = 0; let ty = g[A + V_0]; if ((ty == 11 && g[A + V_3] == 1) || (ty == 6 && g[A + V_3] == -1)) { g[s + C_SPECIAL] = g[A + V_4]; g[s + C_FPIC] = g[A + V_5]; }
      g[A] = 0; snd_sec(s, sfx_pstop);
    }
    case OP_CEIL: { let d = g[A + V_6]; if (d == 0) { return; } push(OP_CEIL2, A, d, 0); push7(OP_PLANE, g[A + V_1], g[A + V_4], select(g[A + V_2], g[A + V_3], d == 1), select(g[A + V_5], 0, d == 1), 1, d, 0); }
    case OP_CEIL2: { let s = g[A + V_1]; let ty = g[A + V_0]; if ((clock & 7) == 0 && ty != 5) { snd_sec(s, sfx_stnmov); }
      if (R == 2) {
        if (ty <= 2) { if ((B == 1 && ty == 1) || (B == -1 && ty != 1)) { if (g[A + V_9] != 0) { g[s + C_DATA] = 0; g[A] = 0; } } return; }
        if (ty == 5) { snd_sec(s, sfx_pstop); } if (B == -1 && ty != 4) { g[A + V_4] = U; } g[A + V_6] = -B;
      } else if (R == 1 && B == -1 && (ty == 2 || ty == 3 || ty == 5)) { g[A + V_4] = U / 8; }
    }
    default: {}
  }
}
fn step_spec2(op: i32) {
  switch (op) {
    case OP_LIFT: { let s = g[A + V_0]; let ph = g[A + V_6];
      if (ph == 0) { push(OP_LIFT2, A, 0, 0); push7(OP_PLANE, s, g[A + V_1], g[A + V_3], 0, 0, 1, 0); }
      if (ph == 1) { push(OP_LIFT2, A, 1, 0); push7(OP_PLANE, s, g[A + V_1], g[A + V_2], 0, 0, -1, 0); }
      if (ph == 2) { let c = g[A + V_5] - 1; g[A + V_5] = c; if (c == 0) { g[A + V_6] = select(1, 0, g[s + C_FLOOR] == g[A + V_2]); snd_sec(s, sfx_pstart); } }
    }
    case OP_LIFT2: { let s = g[A + V_0]; let ty = g[A + V_10];
      if (B == 0) { if ((ty == 2 || ty == 3) && (clock & 7) == 0) { snd_sec(s, sfx_stnmov); }
        if (R == 1) { g[A + V_5] = g[A + V_4]; g[A + V_6] = 1; snd_sec(s, sfx_pstart); } else if (R == 2) { g[A + V_5] = g[A + V_4]; g[A + V_6] = 2; snd_sec(s, sfx_pstop); if (ty != 0) { g[s + C_DATA] = 0; g[A] = 0; } }
      } else if (R == 2) { g[A + V_5] = g[A + V_4]; g[A + V_6] = 2; snd_sec(s, sfx_pstop); }
    }
    case OP_SPECIALS: {   // chapter 08 §12
      g[G_TIMER] = select(-1, g[G_TIMELIMIT] * 2100, g[G_DM] != 0 && g[G_TIMELIMIT] > 0);
      for (var i = 0; i < g[G_NUMSEC]; i++) { let s = g[G_SECS] + i * CS;
        switch (g[s + C_SPECIAL]) {
          case 1: { let m = mover(K_BROKEN, s); g[m + V_0] = s; g[m + V_2] = g[s + C_LIGHT]; g[m + V_3] = around(s, 5); g[m + V_4] = 64; g[m + V_5] = 7; g[m + V_1] = (rnd() & 64) + 1; g[s + C_SPECIAL] = 0; }
          case 2: { new_strobe(s, 15, false); } case 3: { new_strobe(s, 35, false); } case 4: { new_strobe(s, 15, false); g[s + C_SPECIAL] = 4; }
          case 8: { let m = mover(K_GLOW, s); g[m + V_0] = s; g[m + V_1] = around(s, 5); g[m + V_2] = g[s + C_LIGHT]; g[m + V_3] = -1; g[s + C_SPECIAL] = 0; }
          case 9: { g[G_TOTSECRET] += 1; }
          case 10: { new_door(s, 0, 0, 0, 0, 1050); g[s + C_SPECIAL] = 0; }
          case 12: { new_strobe(s, 35, true); } case 13: { new_strobe(s, 15, true); }
          case 14: { new_door(s, 4, around(s, 3) - 4 * U, 2, 150, 10500); g[s + C_SPECIAL] = 0; }
          case 17: { let m = mover(K_FIRE, s); g[m + V_0] = s; g[m + V_1] = 4; g[m + V_2] = g[s + C_LIGHT]; g[m + V_3] = around(s, 5) + 16; g[s + C_SPECIAL] = 0; }
          default: {}
        } }
      var n = 0; for (var i = 0; i < g[G_NUMLINES]; i++) { let l = g[G_LINES] + i * LS; if (g[l + L_SPECIAL] == 48 && n < 64) { g[SCRL + n] = l; n++; } } g[G_NSCROLL] = n;
      for (var i = 0; i < 80; i++) { g[BTN + i] = 0; }
    }
    case OP_ENDTIC: {     // after all turns: timer, scrolling walls, switches, items, clock, winning
      if (g[G_TIMER] > 0) { g[G_TIMER] -= 1; if (g[G_TIMER] == 0) { exit_level(false); } }
      g[G_ANIMCLOCK] = clock;
      for (var i = 0; i < g[G_NSCROLL]; i++) { let l = g[SCRL + i]; if (g[l + L_SPECIAL] == 48) { g[g[G_SIDES] + g[l + L_SD0] * DS + D_XO] += U; } }
      for (var i = 0; i < 16; i++) { let q = BTN + i * 5; if (g[q + 3] != 0) { g[q + 3] -= 1; if (g[q + 3] == 0) { g[g[G_SIDES] + g[g[q] + L_SD0] * DS + g[q + 1]] = g[q + 2]; snd_at(q, sfx_swtchn, select(0, g[q + 8], i < 15), 0); g[q] = 0; } } }
      if (g[G_DM] == 2 && g[G_IQH] != g[G_IQT]) { let q = IQ0 + g[G_IQT] * 4;
        if (clock - g[q + 3] >= 1050) { let x = g[q] << 16u; let y = g[q + 1] << 16u; let s = g[subsec_at(x, y)]; let f = spawn(x, y, g[s + C_FLOOR], MT_ITEM_FOG); snd(f, sfx_itmbk);
          let dn = g[q + 2] >> 16u; for (var t = 0; t < 137; t++) { if (ti(t, TI_NUM) == dn) { let m = spawn(x, y, select(ONFLOOR, ONCEIL, (ti(t, TI_FLAGS) & MF_SPAWNCEILING) != 0), t); let an = (g[q + 2] << 16u) >> 16u;
            g[m + M_SPX] = g[q]; g[m + M_SPY] = g[q + 1]; g[m + M_SPANG] = an; g[m + M_SPTYPE] = dn; g[m + M_ANG] = ANG45 * (an / 45); break; } }
          g[G_IQT] = (g[G_IQT] + 1) & 127; } }
      clock += 1; g[G_CLOCK] = clock;
      // variant §1: all monsters have surrendered
      if (g[G_HADMON] != 0 && g[G_ICON] == 0) {
        if (g[G_LEFT] > 0) { g[G_COUNTDOWN] = -1; }
        else if (g[G_COUNTDOWN] < 0) { g[G_COUNTDOWN] = 1050; for (var i = 0; i < 4; i++) { g[plofs(i) + P_HOLD] = 0; } }
        else {
          g[G_COUNTDOWN] -= 1; var done = g[G_COUNTDOWN] == 0;
          for (var i = 0; i < 4; i++) { let p = plofs(i); if (g[p + P_IN] != 0) { if ((g[p + P_CB] & 2) != 0) { g[p + P_HOLD] += 1; } else { g[p + P_HOLD] = 0; } if (g[p + P_HOLD] == 35) { done = true; } } }
          if (done && g[G_ACTION] != GA_COMPLETED) { exit_level(false); }
        }
      }
    }
    default: {}
  }
}
