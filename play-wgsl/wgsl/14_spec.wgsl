// Chapter 08: line specials, sector specials, movers, lights, switches, teleporters.
const VD_NORMAL = 0;
const VD_CLOSE30 = 1;
const VD_CLOSE = 2;
const VD_OPEN = 3;
const VD_RAISEIN5 = 4;
const VD_BLAZERAISE = 5;
const VD_BLAZEOPEN = 6;
const VD_BLAZECLOSE = 7;
const FL_LOWER = 0;
const FL_LOWERTOLOWEST = 1;
const FL_TURBOLOWER = 2;
const FL_RAISE = 3;
const FL_RAISETONEAREST = 4;
const FL_RAISETOTEXTURE = 5;
const FL_LOWERANDCHANGE = 6;
const FL_RAISE24 = 7;
const FL_RAISE24CHANGE = 8;
const FL_RAISECRUSH = 9;
const FL_RAISETURBO = 10;
const FL_DONUT = 11;
const FL_RAISE512 = 12;
const CE_LOWERTOFLOOR = 0;
const CE_RAISETOHIGHEST = 1;
const CE_LOWERANDCRUSH = 2;
const CE_CRUSHRAISE = 3;
const CE_FASTCRUSH = 4;
const CE_SILENTCRUSH = 5;
const PL_PERPETUAL = 0;
const PL_DWUS = 1;
const PL_RAISECHANGE = 2;
const PL_NEARESTCHANGE = 3;
const PL_BLAZEDWUS = 4;
const PS_UP = 0;
const PS_DOWN = 1;
const PS_WAITING = 2;
const PS_STASIS = 3;

// event kinds produced by evdef()
const EK_NONE = 0;
const EK_DOOR = 1;
const EK_FLOOR = 2;
const EK_CEIL = 3;
const EK_PLAT = 4;
const EK_STAIRS = 5;
const EK_DONUT = 6;
const EK_LIGHTON = 7;
const EK_STROBE = 8;
const EK_LIGHTOFF = 9;
const EK_STOPPLAT = 10;
const EK_CRUSHSTOP = 11;
const EK_TELEPORT = 12;
const EK_EXIT = 13;
const EK_SECRETEXIT = 14;
const EK_LOCKED = 15;
const EK_VDOOR = 16;

// msg ids (data/messages.txt): locked doors
const MSG_PD_BLUEO = 38;
const MSG_PD_REDO = 39;
const MSG_PD_YELLOWO = 40;
const MSG_PD_BLUEK = 41;
const MSG_PD_REDK = 42;
const MSG_PD_YELLOWK = 43;

// (kind, type, repeatable, plat amount) of a walk or use special
fn evwalk(s: i32) -> vec3<i32> {
  var r = vec3<i32>(EK_NONE, 0, 1);            // single exit: see the nesting note in 02_maputl
  switch s {
    case 2: { r = vec3(EK_DOOR, VD_OPEN, 0); }
    case 3: { r = vec3(EK_DOOR, VD_CLOSE, 0); }
    case 4: { r = vec3(EK_DOOR, VD_NORMAL, 0); }
    case 5: { r = vec3(EK_FLOOR, FL_RAISE, 0); }
    case 6: { r = vec3(EK_CEIL, CE_FASTCRUSH, 0); }
    case 8: { r = vec3(EK_STAIRS, 0, 0); }
    case 10: { r = vec3(EK_PLAT, PL_DWUS, 0); }
    case 12: { r = vec3(EK_LIGHTON, 0, 0); }
    case 13: { r = vec3(EK_LIGHTON, 255, 0); }
    case 16: { r = vec3(EK_DOOR, VD_CLOSE30, 0); }
    case 17: { r = vec3(EK_STROBE, 0, 0); }
    case 19: { r = vec3(EK_FLOOR, FL_LOWER, 0); }
    case 22: { r = vec3(EK_PLAT, PL_NEARESTCHANGE, 0); }
    case 25: { r = vec3(EK_CEIL, CE_CRUSHRAISE, 0); }
    case 30: { r = vec3(EK_FLOOR, FL_RAISETOTEXTURE, 0); }
    case 35: { r = vec3(EK_LIGHTON, 35, 0); }
    case 36: { r = vec3(EK_FLOOR, FL_TURBOLOWER, 0); }
    case 37: { r = vec3(EK_FLOOR, FL_LOWERANDCHANGE, 0); }
    case 38: { r = vec3(EK_FLOOR, FL_LOWERTOLOWEST, 0); }
    case 39: { r = vec3(EK_TELEPORT, 0, 0); }
    case 40: { r = vec3(EK_CEIL, CE_RAISETOHIGHEST, 0); }
    case 44: { r = vec3(EK_CEIL, CE_LOWERANDCRUSH, 0); }
    case 52: { r = vec3(EK_EXIT, 0, 1); }
    case 53: { r = vec3(EK_PLAT, PL_PERPETUAL, 0); }
    case 54: { r = vec3(EK_STOPPLAT, 0, 0); }
    case 56: { r = vec3(EK_FLOOR, FL_RAISECRUSH, 0); }
    case 57: { r = vec3(EK_CRUSHSTOP, 0, 0); }
    case 58: { r = vec3(EK_FLOOR, FL_RAISE24, 0); }
    case 59: { r = vec3(EK_FLOOR, FL_RAISE24CHANGE, 0); }
    case 100: { r = vec3(EK_STAIRS, 1, 0); }
    case 104: { r = vec3(EK_LIGHTOFF, 0, 0); }
    case 108: { r = vec3(EK_DOOR, VD_BLAZERAISE, 0); }
    case 109: { r = vec3(EK_DOOR, VD_BLAZEOPEN, 0); }
    case 110: { r = vec3(EK_DOOR, VD_BLAZECLOSE, 0); }
    case 119: { r = vec3(EK_FLOOR, FL_RAISETONEAREST, 0); }
    case 121: { r = vec3(EK_PLAT, PL_BLAZEDWUS, 0); }
    case 124: { r = vec3(EK_SECRETEXIT, 0, 1); }
    case 125: { r = vec3(EK_TELEPORT, 1, 0); }
    case 130: { r = vec3(EK_FLOOR, FL_RAISETURBO, 0); }
    case 141: { r = vec3(EK_CEIL, CE_SILENTCRUSH, 0); }
    case 72: { r = vec3(EK_CEIL, CE_LOWERANDCRUSH, 1); }
    case 73: { r = vec3(EK_CEIL, CE_CRUSHRAISE, 1); }
    case 74: { r = vec3(EK_CRUSHSTOP, 0, 1); }
    case 75: { r = vec3(EK_DOOR, VD_CLOSE, 1); }
    case 76: { r = vec3(EK_DOOR, VD_CLOSE30, 1); }
    case 77: { r = vec3(EK_CEIL, CE_FASTCRUSH, 1); }
    case 79: { r = vec3(EK_LIGHTON, 35, 1); }
    case 80: { r = vec3(EK_LIGHTON, 0, 1); }
    case 81: { r = vec3(EK_LIGHTON, 255, 1); }
    case 82: { r = vec3(EK_FLOOR, FL_LOWERTOLOWEST, 1); }
    case 83: { r = vec3(EK_FLOOR, FL_LOWER, 1); }
    case 84: { r = vec3(EK_FLOOR, FL_LOWERANDCHANGE, 1); }
    case 86: { r = vec3(EK_DOOR, VD_OPEN, 1); }
    case 87: { r = vec3(EK_PLAT, PL_PERPETUAL, 1); }
    case 88: { r = vec3(EK_PLAT, PL_DWUS, 1); }
    case 89: { r = vec3(EK_STOPPLAT, 0, 1); }
    case 90: { r = vec3(EK_DOOR, VD_NORMAL, 1); }
    case 91: { r = vec3(EK_FLOOR, FL_RAISE, 1); }
    case 92: { r = vec3(EK_FLOOR, FL_RAISE24, 1); }
    case 93: { r = vec3(EK_FLOOR, FL_RAISE24CHANGE, 1); }
    case 94: { r = vec3(EK_FLOOR, FL_RAISECRUSH, 1); }
    case 95: { r = vec3(EK_PLAT, PL_NEARESTCHANGE, 1); }
    case 96: { r = vec3(EK_FLOOR, FL_RAISETOTEXTURE, 1); }
    case 97: { r = vec3(EK_TELEPORT, 0, 1); }
    case 98: { r = vec3(EK_FLOOR, FL_TURBOLOWER, 1); }
    case 105: { r = vec3(EK_DOOR, VD_BLAZERAISE, 1); }
    case 106: { r = vec3(EK_DOOR, VD_BLAZEOPEN, 1); }
    case 107: { r = vec3(EK_DOOR, VD_BLAZECLOSE, 1); }
    case 120: { r = vec3(EK_PLAT, PL_BLAZEDWUS, 1); }
    case 126: { r = vec3(EK_TELEPORT, 1, 1); }
    case 128: { r = vec3(EK_FLOOR, FL_RAISETONEAREST, 1); }
    case 129: { r = vec3(EK_FLOOR, FL_RAISETURBO, 1); }
    default: {}
  }
  return r;
}

fn evuse(s: i32) -> vec3<i32> {
  var r = vec3<i32>(EK_NONE, 0, 1);            // single exit: see the nesting note in 02_maputl
  switch s {
    case 1, 26, 27, 28, 31, 32, 33, 34, 117, 118: { r = vec3(EK_VDOOR, 0, 1); }
    case 7: { r = vec3(EK_STAIRS, 0, 0); }
    case 9: { r = vec3(EK_DONUT, 0, 0); }
    case 11: { r = vec3(EK_EXIT, 0, 0); }
    case 14: { r = vec3(EK_PLAT, PL_RAISECHANGE | (32 << 8u), 0); }
    case 15: { r = vec3(EK_PLAT, PL_RAISECHANGE | (24 << 8u), 0); }
    case 18: { r = vec3(EK_FLOOR, FL_RAISETONEAREST, 0); }
    case 20: { r = vec3(EK_PLAT, PL_NEARESTCHANGE, 0); }
    case 21: { r = vec3(EK_PLAT, PL_DWUS, 0); }
    case 23: { r = vec3(EK_FLOOR, FL_LOWERTOLOWEST, 0); }
    case 29: { r = vec3(EK_DOOR, VD_NORMAL, 0); }
    case 41: { r = vec3(EK_CEIL, CE_LOWERTOFLOOR, 0); }
    case 49: { r = vec3(EK_CEIL, CE_CRUSHRAISE, 0); }
    case 50: { r = vec3(EK_DOOR, VD_CLOSE, 0); }
    case 51: { r = vec3(EK_SECRETEXIT, 0, 0); }
    case 55: { r = vec3(EK_FLOOR, FL_RAISECRUSH, 0); }
    case 71: { r = vec3(EK_FLOOR, FL_TURBOLOWER, 0); }
    case 101: { r = vec3(EK_FLOOR, FL_RAISE, 0); }
    case 102: { r = vec3(EK_FLOOR, FL_LOWER, 0); }
    case 103: { r = vec3(EK_DOOR, VD_OPEN, 0); }
    case 111: { r = vec3(EK_DOOR, VD_BLAZERAISE, 0); }
    case 112: { r = vec3(EK_DOOR, VD_BLAZEOPEN, 0); }
    case 113: { r = vec3(EK_DOOR, VD_BLAZECLOSE, 0); }
    case 122: { r = vec3(EK_PLAT, PL_BLAZEDWUS, 0); }
    case 127: { r = vec3(EK_STAIRS, 1, 0); }
    case 131: { r = vec3(EK_FLOOR, FL_RAISETURBO, 0); }
    case 133, 135, 137: { r = vec3(EK_LOCKED, VD_BLAZEOPEN, 0); }
    case 140: { r = vec3(EK_FLOOR, FL_RAISE512, 0); }
    case 42: { r = vec3(EK_DOOR, VD_CLOSE, 1); }
    case 43: { r = vec3(EK_CEIL, CE_LOWERTOFLOOR, 1); }
    case 45: { r = vec3(EK_FLOOR, FL_LOWER, 1); }
    case 60: { r = vec3(EK_FLOOR, FL_LOWERTOLOWEST, 1); }
    case 61: { r = vec3(EK_DOOR, VD_OPEN, 1); }
    case 62: { r = vec3(EK_PLAT, PL_DWUS, 1); }
    case 63: { r = vec3(EK_DOOR, VD_NORMAL, 1); }
    case 64: { r = vec3(EK_FLOOR, FL_RAISE, 1); }
    case 65: { r = vec3(EK_FLOOR, FL_RAISECRUSH, 1); }
    case 66: { r = vec3(EK_PLAT, PL_RAISECHANGE | (24 << 8u), 1); }
    case 67: { r = vec3(EK_PLAT, PL_RAISECHANGE | (32 << 8u), 1); }
    case 68: { r = vec3(EK_PLAT, PL_NEARESTCHANGE, 1); }
    case 69: { r = vec3(EK_FLOOR, FL_RAISETONEAREST, 1); }
    case 70: { r = vec3(EK_FLOOR, FL_TURBOLOWER, 1); }
    case 114: { r = vec3(EK_DOOR, VD_BLAZERAISE, 1); }
    case 115: { r = vec3(EK_DOOR, VD_BLAZEOPEN, 1); }
    case 116: { r = vec3(EK_DOOR, VD_BLAZECLOSE, 1); }
    case 123: { r = vec3(EK_PLAT, PL_BLAZEDWUS, 1); }
    case 132: { r = vec3(EK_FLOOR, FL_RAISETURBO, 1); }
    case 99, 134, 136: { r = vec3(EK_LOCKED, VD_BLAZEOPEN, 1); }
    case 138: { r = vec3(EK_LIGHTON, 255, 1); }
    case 139: { r = vec3(EK_LIGHTON, 35, 1); }
    default: {}
  }
  return r;
}

// ---- neighbour searches ------------------------------------------------------
struct Sur { lfs: i32, hfs: i32, lcs: i32, hcs: i32, minl: i32, maxl: i32 }

fn nextsector(l: i32, s: i32) -> i32 {
  if ((w.lines[l].flags & ML_TWOSIDED) == 0) { return -1; }
  if (w.lines[l].fs == s) { return w.lines[l].bs; }
  return w.lines[l].fs;
}

fn surround(s: i32) -> Sur {
  var r = Sur(w.sectors[s].floorheight, -500 * FRACUNIT, MAXINT, 0, w.sectors[s].lightlevel, 0);
  let first = w.sectors[s].firstline; let n = w.sectors[s].linecount;
  for (var i = 0; i < n; i++) {
    let o = nextsector(w.seclines[first + i], s);
    if (o == -1) { continue; }
    let f = w.sectors[o].floorheight; let c = w.sectors[o].ceilingheight; let li = w.sectors[o].lightlevel;
    r.lfs = min(r.lfs, f); r.hfs = max(r.hfs, f);
    r.lcs = min(r.lcs, c); r.hcs = max(r.hcs, c);
    r.minl = min(r.minl, li); r.maxl = max(r.maxl, li);
  }
  return r;
}

fn nexthighestfloor(s: i32) -> i32 {
  let cur = w.sectors[s].floorheight;
  var height = cur; var h = 0; var best = MAXINT;
  let first = w.sectors[s].firstline; let n = w.sectors[s].linecount;
  for (var i = 0; i < n; i++) {
    let o = nextsector(w.seclines[first + i], s);
    if (o == -1) { continue; }
    let f = w.sectors[o].floorheight;
    if (f > height) {
      if (h == 21) { height = f; } else if (h == 22) { fatal(7, s); }
      h++;
      best = min(best, f);
    }
  }
  return select(best, cur, h == 0);
}

fn tagsector(tag: i32, start: i32) -> i32 {
  var i = start + 1;
  loop {
    if (i >= g.numsectors) { return -1; }
    if (w.sectors[i].tag == tag) { return i; }
    i++;
  }
  return -1;
}

fn removespecial(i: i32) { w.sectors[sp[i].sector].specialdata = 0; th[MAXMOBJ + i].func = FN_REMOVED; }

fn mover(kind: i32, sec: i32) -> i32 {
  let d = newspecial(kind, sec);
  w.sectors[sec].specialdata = MAXMOBJ + d;
  return d;
}

fn removeceiling(i: i32) {
  for (var k = 0; k < 30; k++) {
    if (g.activeceilings[k] == i) { g.activeceilings[k] = 0; removespecial(i); break; }
  }
}
fn removeplat(i: i32) {
  for (var k = 0; k < 30; k++) {
    if (g.activeplats[k] == i) { g.activeplats[k] = 0; removespecial(i); return; }
  }
  fatal(8, i);
}

// ---- lights -------------------------------------------------------------------
fn lightthinker(i: i32, f: i32) {
  let s = sp[i].sector;
  if (f == FN_GLOW) {
    var l = w.sectors[s].lightlevel;
    if (sp[i].direction == -1) {
      l -= 8;
      if (l <= sp[i].minlight) { l += 8; sp[i].direction = 1; }
    } else {
      l += 8;
      if (l >= sp[i].maxlight) { l -= 8; sp[i].direction = -1; }
    }
    w.sectors[s].lightlevel = l;
    return;
  }
  let c = sp[i].count - 1;
  sp[i].count = c;
  if (c != 0) { return; }
  let l = w.sectors[s].lightlevel;
  if (f == FN_STROBE) {
    if (l == sp[i].minlight) { w.sectors[s].lightlevel = sp[i].maxlight; sp[i].count = sp[i].brighttime; }
    else { w.sectors[s].lightlevel = sp[i].minlight; sp[i].count = sp[i].darktime; }
  } else {
    let r = P_Random();
    if (f == FN_FLICKER) {
      let a = (r & 3) * 16;
      w.sectors[s].lightlevel = select(sp[i].maxlight - a, sp[i].minlight, l - a < sp[i].minlight);
      sp[i].count = 4;
    } else if (l == sp[i].maxlight) { w.sectors[s].lightlevel = sp[i].minlight; sp[i].count = (r & sp[i].mintime) + 1; }
    else { w.sectors[s].lightlevel = sp[i].maxlight; sp[i].count = (r & sp[i].maxtime) + 1; }
  }
}

fn spawnstrobe(s: i32, dark: i32, insync: bool) {
  let i = newspecial(FN_STROBE, s);
  let l = w.sectors[s].lightlevel;
  sp[i].darktime = dark; sp[i].brighttime = 5; sp[i].maxlight = l;
  let m = surround(s).minl;
  sp[i].minlight = select(m, 0, m == l);
  w.sectors[s].special = 0;
  var c = 1;
  if (!insync) { c = (P_Random() & 7) + 1; }
  sp[i].count = c;
}

fn P_SpawnSpecials() {
  g.leveltimer = b2i(g.opt_timer > 0 && g.deathmatch != 0);
  g.leveltimecount = g.opt_timer * 60 * 35;
  for (var s = 0; s < g.numsectors; s++) {
    let t = w.sectors[s].special;
    if (t == 0) { continue; }
    let l = w.sectors[s].lightlevel;
    if (t == 1) {
      let i = newspecial(FN_FLASH, s);
      w.sectors[s].special = 0;
      sp[i].maxlight = l; sp[i].minlight = surround(s).minl; sp[i].maxtime = 64; sp[i].mintime = 7;
      sp[i].count = (P_Random() & 64) + 1;
    } else if (t == 2 || t == 3 || t == 4 || t == 12 || t == 13) {
      spawnstrobe(s, select(15, 35, t == 3 || t == 12), t >= 12);
      if (t == 4) { w.sectors[s].special = 4; }
    } else if (t == 8) {
      let i = newspecial(FN_GLOW, s);
      sp[i].minlight = surround(s).minl; sp[i].maxlight = l; sp[i].direction = -1;
      w.sectors[s].special = 0;
    } else if (t == 9) { g.totalsecret++; }
    else if (t == 10) {
      let i = mover(FN_DOOR, s);
      w.sectors[s].special = 0;
      sp[i].ty = VD_NORMAL; sp[i].speed = 2 * FRACUNIT; sp[i].topcountdown = 30 * 35;
    } else if (t == 14) {
      let i = mover(FN_DOOR, s);
      w.sectors[s].special = 0;
      sp[i].direction = 2; sp[i].ty = VD_RAISEIN5; sp[i].speed = 2 * FRACUNIT;
      sp[i].topheight = surround(s).lcs - 4 * FRACUNIT; sp[i].topwait = 150; sp[i].topcountdown = 5 * 60 * 35;
    } else if (t == 17) {
      let i = newspecial(FN_FLICKER, s);
      w.sectors[s].special = 0;
      sp[i].maxlight = l; sp[i].minlight = surround(s).minl + 16; sp[i].count = 4;
    }
  }
  g.numlinespecials = 0;
  for (var i = 0; i < g.numlines; i++) {
    if (w.lines[i].special == 48) {
      if (g.numlinespecials >= 64) { fatal(9, i); break; }
      g.linespecials[g.numlinespecials] = i; g.numlinespecials++;
    }
  }
  for (var i = 0; i < 30; i++) { g.activeceilings[i] = 0; g.activeplats[i] = 0; }
  for (var i = 0; i < 16; i++) { g.buttons[i] = Button(); }
}

fn P_UpdateSpecials() {
  if (g.leveltimer != 0) { g.leveltimecount--; if (g.leveltimecount == 0) { G_ExitLevel(); } }
  // texture/flat animation (render only)
  if (g.opt_nodraw == 0) {
    for (var a = 0; a < T.numanims; a++) {
      let base = T.anims[a].base; let n = T.anims[a].num; let t = g.leveltime / T.anims[a].speed; let istex = T.anims[a].istex != 0;
      for (var i = base; i < base + n; i++) {
        let p = base + (t + i) % n;
        if (istex) { T.textrans[i] = p; } else { T.flattrans[i] = p; }
      }
    }
  }
  for (var i = 0; i < g.numlinespecials; i++) {
    let l = g.linespecials[i];
    if (w.lines[l].special == 48) { w.sides[w.lines[l].side0].textureoffset += FRACUNIT; }
  }
  for (var i = 0; i < 16; i++) {
    if (g.buttons[i].btimer != 0) {
      g.buttons[i].btimer--;
      if (g.buttons[i].btimer == 0) {
        let s = w.lines[g.buttons[i].line].side0; let t = g.buttons[i].btexture; let wh = g.buttons[i].where_;
        if (wh == 0) { w.sides[s].toptexture = t; } else if (wh == 1) { w.sides[s].midtexture = t; } else { w.sides[s].bottomtexture = t; }
        S_StartSound(ORG_BUTTON + i, sfx_swtchn);
        g.buttons[i] = Button();
      }
    }
  }
}

fn P_ChangeSwitchTexture(l: i32, again: i32) {
  if (again == 0) { w.lines[l].special = 0; }
  let s = w.lines[l].side0;
  let top = w.sides[s].toptexture; let mid = w.sides[s].midtexture; let bot = w.sides[s].bottomtexture;
  let snd = select(sfx_swtchn, sfx_swtchx, w.lines[l].special == 11);
  var wh = -1; var i = 0;
  loop {
    if (i >= T.numswitches * 2) { break; }
    let t = T.switches[i];
    if (t == top) { wh = 0; break; }
    if (t == mid) { wh = 1; break; }
    if (t == bot) { wh = 2; break; }
    i++;
  }
  if (wh < 0) { return; }
  var org = 0;
  if (g.buttons[0].btimer != 0) { org = ORG_SECTOR + g.buttons[0].sector; }
  S_StartSound(org, snd);
  let nt = T.switches[i ^ 1];
  if (wh == 0) { w.sides[s].toptexture = nt; } else if (wh == 1) { w.sides[s].midtexture = nt; } else { w.sides[s].bottomtexture = nt; }
  if (again != 0) {
    var slot = -1;
    for (var k = 15; k >= 0; k--) {
      if (g.buttons[k].btimer != 0) { if (g.buttons[k].line == l) { return; } } else { slot = k; }
    }
    if (slot == -1) { fatal(10, l); return; }
    g.buttons[slot] = Button(l, wh, T.switches[i], 35, w.lines[l].fs);
  }
}

// ---- tagged events --------------------------------------------------------------
fn EV_DoDoor(tag: i32, ty: i32) -> i32 {
  var r = 0; var s = -1;
  loop {
    s = tagsector(tag, s);
    if (s < 0) { break; }
    if (w.sectors[s].specialdata != 0) { continue; }
    r = 1;
    let d = mover(FN_DOOR, s);
    sp[d].ty = ty; sp[d].topwait = 150;
    let blaze = ty == VD_BLAZECLOSE || ty == VD_BLAZERAISE || ty == VD_BLAZEOPEN;
    let closing = ty == VD_BLAZECLOSE || ty == VD_CLOSE || ty == VD_CLOSE30;
    let ch = w.sectors[s].ceilingheight;
    var top = ch;
    if (ty != VD_CLOSE30) { top = surround(s).lcs - 4 * FRACUNIT; }
    sp[d].topheight = top;
    sp[d].speed = select(2 * FRACUNIT, 8 * FRACUNIT, blaze);
    sp[d].direction = select(1, -1, closing);
    if (closing || top != ch) {
      S_StartSound(ORG_SECTOR + s, select(select(sfx_doropn, sfx_dorcls, closing), select(sfx_bdopn, sfx_bdcls, closing), blaze));
    }
  }
  return r;
}

fn EV_DoFloor(line: i32, tag: i32, ty: i32) -> i32 {
  var r = 0; var s = -1;
  loop {
    s = tagsector(tag, s);
    if (s < 0) { break; }
    if (w.sectors[s].specialdata != 0) { continue; }
    r = 1;
    let d = mover(FN_FLOOR, s);
    let q = surround(s);
    let fh = w.sectors[s].floorheight;
    var dir = 1; var speed = FRACUNIT; var dest = fh;
    sp[d].ty = ty;
    switch ty {
      case FL_LOWER: { dir = -1; dest = q.hfs; }
      case FL_LOWERTOLOWEST: { dir = -1; dest = q.lfs; }
      case FL_TURBOLOWER: { dir = -1; speed = 4 * FRACUNIT; dest = q.hfs; if (dest != fh) { dest += 8 * FRACUNIT; } }
      case FL_RAISE: { dest = min(q.lcs, w.sectors[s].ceilingheight); }
      case FL_RAISECRUSH: { sp[d].crush = 1; dest = min(q.lcs, w.sectors[s].ceilingheight) - 8 * FRACUNIT; }
      case FL_RAISETURBO: { speed = 4 * FRACUNIT; dest = nexthighestfloor(s); }
      case FL_RAISETONEAREST: { dest = nexthighestfloor(s); }
      case FL_RAISE24: { dest = fh + 24 * FRACUNIT; }
      case FL_RAISE512: { dest = fh + 512 * FRACUNIT; }
      case FL_RAISE24CHANGE: {
        dest = fh + 24 * FRACUNIT;
        if (line >= 0) {
          let f = w.lines[line].fs;
          w.sectors[s].floorpic = w.sectors[f].floorpic; w.sectors[s].special = w.sectors[f].special;
        }
      }
      case FL_RAISETOTEXTURE: {
        var ms = MAXINT;
        let first = w.sectors[s].firstline;
        for (var i = 0; i < w.sectors[s].linecount; i++) {
          let l = w.seclines[first + i];
          if ((w.lines[l].flags & ML_TWOSIDED) == 0) { continue; }
          let a = w.sides[w.lines[l].side0].bottomtexture;
          if (a >= 0) { ms = min(ms, T.tex[a].height << 16u); }
          if (w.lines[l].side1 >= 0) {
            let b = w.sides[w.lines[l].side1].bottomtexture;
            if (b >= 0) { ms = min(ms, T.tex[b].height << 16u); }
          }
        }
        dest = fh + ms;
      }
      case FL_LOWERANDCHANGE: {
        dir = -1; dest = q.lfs;
        var tx = w.sectors[s].floorpic; var ns = 0;
        var cur = s; var i = 0;
        let first = w.sectors[s].firstline;
        loop {
          if (i >= w.sectors[cur].linecount || first + i >= g.totallines) { break; }
          let l = w.seclines[first + i];
          if ((w.lines[l].flags & ML_TWOSIDED) != 0) {
            let a = w.sides[w.lines[l].side0].sector;
            if (a == s) { cur = w.sides[max(w.lines[l].side1, 0)].sector; } else { cur = a; }
            if (w.sectors[cur].floorheight == dest) { tx = w.sectors[cur].floorpic; ns = w.sectors[cur].special; break; }
          }
          i++;
        }
        sp[d].texture = tx; sp[d].newspecial = ns;
      }
      default: {}
    }
    sp[d].direction = dir; sp[d].speed = speed; sp[d].dest = dest;
  }
  return r;
}

fn EV_DoCeiling(tag: i32, ty: i32) -> i32 {
  var r = 0; var s = -1;
  if (ty >= CE_CRUSHRAISE) {             // P_ActivateInStasisCeiling
    for (var k = 0; k < 30; k++) {
      let c = g.activeceilings[k];
      if (c != 0) {
        if (sp[c].tag == tag && sp[c].direction == 0) { sp[c].direction = sp[c].olddirection; th[MAXMOBJ + c].func = FN_CEILING; }
      }
    }
  }
  loop {
    s = tagsector(tag, s);
    if (s < 0) { break; }
    if (w.sectors[s].specialdata != 0) { continue; }
    r = 1;
    let c = mover(FN_CEILING, s);
    let fh = w.sectors[s].floorheight;
    sp[c].speed = FRACUNIT; sp[c].direction = -1;
    if (ty >= CE_CRUSHRAISE) {
      sp[c].crush = 1; sp[c].topheight = w.sectors[s].ceilingheight; sp[c].bottomheight = fh + 8 * FRACUNIT;
      if (ty == CE_FASTCRUSH) { sp[c].speed = 2 * FRACUNIT; }
    } else if (ty == CE_LOWERANDCRUSH) { sp[c].bottomheight = fh + 8 * FRACUNIT; }
    else if (ty == CE_LOWERTOFLOOR) { sp[c].bottomheight = fh; }
    else { sp[c].topheight = surround(s).hcs; sp[c].direction = 1; }
    sp[c].tag = w.sectors[s].tag; sp[c].ty = ty;
    for (var k = 0; k < 30; k++) { if (g.activeceilings[k] == 0) { g.activeceilings[k] = c; break; } }
  }
  return r;
}

fn EV_DoPlat(line: i32, tag: i32, tyamt: i32) -> i32 {
  let ty = tyamt & 255; let amt = tyamt >> 8u;
  var r = 0; var s = -1;
  if (ty == PL_PERPETUAL) {
    for (var k = 0; k < 30; k++) {
      let c = g.activeplats[k];
      if (c != 0) {
        if (sp[c].tag == tag && sp[c].status == PS_STASIS) { sp[c].status = sp[c].oldstatus; th[MAXMOBJ + c].func = FN_PLAT; }
      }
    }
  }
  loop {
    s = tagsector(tag, s);
    if (s < 0) { break; }
    if (w.sectors[s].specialdata != 0) { continue; }
    r = 1;
    let c = mover(FN_PLAT, s);
    let fh = w.sectors[s].floorheight;
    sp[c].ty = ty; sp[c].tag = tag;
    var snd = sfx_pstart;
    if (ty == PL_NEARESTCHANGE || ty == PL_RAISECHANGE) {
      snd = sfx_stnmov;
      sp[c].speed = FRACUNIT / 2;
      w.sectors[s].floorpic = w.sectors[w.sides[w.lines[line].side0].sector].floorpic;
      if (ty == PL_NEARESTCHANGE) { sp[c].high = nexthighestfloor(s); w.sectors[s].special = 0; }
      else { sp[c].high = fh + amt * FRACUNIT; }
    } else {
      let q = surround(s);
      sp[c].low = min(q.lfs, fh); sp[c].high = fh; sp[c].wait = 105; sp[c].status = PS_DOWN;
      if (ty == PL_DWUS) { sp[c].speed = 4 * FRACUNIT; }
      else if (ty == PL_BLAZEDWUS) { sp[c].speed = 8 * FRACUNIT; }
      else { sp[c].speed = FRACUNIT; sp[c].high = max(q.hfs, fh); sp[c].status = P_Random() & 1; }
    }
    S_StartSound(ORG_SECTOR + s, snd);
    var slot = -1;
    for (var k = 29; k >= 0; k--) { if (g.activeplats[k] == 0) { slot = k; } }
    if (slot < 0) { fatal(11, s); } else { g.activeplats[slot] = c; }
  }
  return r;
}

fn EV_BuildStairs(tag: i32, ty: i32) -> i32 {
  var r = 0; var s = -1;
  let speed = select(FRACUNIT / 4, 4 * FRACUNIT, ty == 1);
  let size = select(8 * FRACUNIT, 16 * FRACUNIT, ty == 1);
  loop {
    s = tagsector(tag, s);
    if (s < 0) { break; }
    if (w.sectors[s].specialdata != 0) { continue; }
    r = 1;
    var height = w.sectors[s].floorheight + size;
    let pic = w.sectors[s].floorpic;
    loop {
      let d = mover(FN_FLOOR, s);
      sp[d].crush = 10; sp[d].direction = 1; sp[d].speed = speed; sp[d].dest = height;
      var ok = false;
      let first = w.sectors[s].firstline; let n = w.sectors[s].linecount;
      for (var i = 0; i < n; i++) {
        let l = w.seclines[first + i];
        if ((w.lines[l].flags & ML_TWOSIDED) == 0 || w.lines[l].fs != s) { continue; }
        let t = w.lines[l].bs;
        if (t == -1) { continue; }
        if (w.sectors[t].floorpic != pic) { continue; }
        height += size;
        if (w.sectors[t].specialdata != 0) { continue; }
        s = t; ok = true;
        break;
      }
      if (!ok) { break; }
    }
  }
  return r;
}

fn EV_DoDonut(tag: i32) -> i32 {
  var r = 0; var s = -1;
  loop {
    s = tagsector(tag, s);
    if (s < 0) { break; }
    if (w.sectors[s].specialdata != 0) { continue; }
    r = 1;
    let s2 = nextsector(w.seclines[w.sectors[s].firstline], s);
    if (s2 == -1) { continue; }
    let first = w.sectors[s2].firstline;
    for (var i = 0; i < w.sectors[s2].linecount; i++) {
      let s3 = w.lines[w.seclines[first + i]].bs;
      if (s3 == s) { continue; }
      if (s3 == -1) { break; }
      let a = mover(FN_FLOOR, s2);
      sp[a].ty = FL_DONUT; sp[a].direction = 1; sp[a].speed = FRACUNIT / 2;
      sp[a].texture = w.sectors[s3].floorpic; sp[a].dest = w.sectors[s3].floorheight;
      let b = mover(FN_FLOOR, s);
      sp[b].ty = FL_LOWER; sp[b].direction = -1; sp[b].speed = FRACUNIT / 2; sp[b].dest = w.sectors[s3].floorheight;
      break;
    }
  }
  return r;
}

fn EV_Lights(tag: i32, kind: i32, b0: i32) {
  var bright = b0;
  for (var s = 0; s < g.numsectors; s++) {
    if (w.sectors[s].tag != tag) { continue; }
    if (kind == EK_STROBE) { if (w.sectors[s].specialdata == 0) { spawnstrobe(s, 35, false); } continue; }
    let q = surround(s);
    if (kind == EK_LIGHTOFF) { w.sectors[s].lightlevel = q.minl; }
    else {
      if (bright == 0) { bright = q.maxl; }
      w.sectors[s].lightlevel = bright;
    }
  }
}

fn EV_Stop(tag: i32, kind: i32) {
  for (var k = 0; k < 30; k++) {
    if (kind == EK_STOPPLAT) {
      let c = g.activeplats[k];
      if (c != 0) {
        if (sp[c].status != PS_STASIS && sp[c].tag == tag) {
          sp[c].oldstatus = sp[c].status; sp[c].status = PS_STASIS; th[MAXMOBJ + c].func = FN_STASIS;
        }
      }
    } else {
      let c = g.activeceilings[k];
      if (c != 0) {
        if (sp[c].tag == tag && sp[c].direction != 0) {
          sp[c].olddirection = sp[c].direction; sp[c].direction = 0; th[MAXMOBJ + c].func = FN_STASIS;
        }
      }
    }
  }
}

// key color of a locked special: 0 none, 1 blue, 2 yellow, 3 red
fn keyneed(s: i32) -> i32 {
  switch s {
    case 26, 32, 99, 133: { return 1; }
    case 27, 34, 136, 137: { return 2; }
    case 28, 33, 134, 135: { return 3; }
    default: { return 0; }
  }
}
fn haskey(p: i32, k: i32) -> bool { return (pl[p].cards[k - 1] | pl[p].cards[k + 2]) != 0; }   // blue 0/3, yellow 1/4, red 2/5

fn EV_VerticalDoor(l: i32, m: i32) {
  let p = mo[m].player - 1;
  let spc = w.lines[l].special;
  let k = keyneed(spc);
  if (k != 0) {
    if (p < 0) { return; }
    if (!haskey(p, k)) {
      setmsg(p, select(select(MSG_PD_REDK, MSG_PD_YELLOWK, k == 2), MSG_PD_BLUEK, k == 1));
      S_StartSound(0, sfx_oof);
      return;
    }
  }
  let s = w.sides[w.lines[l].side1].sector;
  let sd = w.sectors[s].specialdata;
  if (sd != 0 && (spc == 1 || (spc >= 26 && spc <= 28) || spc == 117)) {
    let d = sd - MAXMOBJ; let kind = sp[d].kind;
    if (kind == FN_DOOR) {
      if (sp[d].direction == -1) { sp[d].direction = 1; } else if (p >= 0) { sp[d].direction = -1; }
    } else if (p >= 0) {                  // aliased field (Quirk 14)
      if (kind == FN_CEILING) { sp[d].speed = -1; } else if (kind == FN_FLOOR) { sp[d].newspecial = -1; } else { sp[d].wait = -1; }
    }
    return;
  }
  let blaze = spc == 117 || spc == 118;
  S_StartSound(ORG_SECTOR + s, select(sfx_doropn, sfx_bdopn, blaze));
  let d = mover(FN_DOOR, s);
  sp[d].direction = 1; sp[d].speed = select(2 * FRACUNIT, 8 * FRACUNIT, blaze); sp[d].topwait = 150;
  if (spc == 117) { sp[d].ty = VD_BLAZERAISE; }
  else if (spc == 118) { sp[d].ty = VD_BLAZEOPEN; w.lines[l].special = 0; }
  else if (spc >= 31 && spc <= 34) { sp[d].ty = VD_OPEN; w.lines[l].special = 0; }
  else { sp[d].ty = VD_NORMAL; }
  sp[d].topheight = surround(s).lcs - 4 * FRACUNIT;
}

fn vm_spec() {
  switch pc {
    // ---------------------------------------------------------------- T_MovePlane(sector, speed, dest, crush, isceiling, dir); 7 lastpos, 8 result
    case q_MovePlane: {
      let s = L(1); let sp_ = L(2); let dest = L(3); let up = L(6) == 1; let ceil = L(5) != 0;
      let h = select(w.sectors[s].floorheight, w.sectors[s].ceilingheight, ceil);
      var n = select(h - sp_, h + sp_, up);
      let fin = select((n < dest), (n > dest), up);
      if (fin) { n = dest; }
      SL(7, h); SL(8, b2i(fin));
      if (ceil) { w.sectors[s].ceilingheight = n; } else { w.sectors[s].floorheight = n; }
      call2(q_ChangeSector, q_MPl1, s, L(4));
    }
    case q_MPl1: {
      let s = L(1); let fin = L(8) != 0; let ceil = L(5) != 0; let up = L(6) == 1;
      if (rv == 0) { ret(select(0, 2, fin)); }
      else if (!fin && ceil && up) { ret(0); }
      else if (!fin && ceil != up && L(4) == 1) { ret(1); }
      else {
        if (ceil) { w.sectors[s].ceilingheight = L(7); } else { w.sectors[s].floorheight = L(7); }
        call2(q_ChangeSector, q_MPl2, s, L(4));
      }
    }
    case q_MPl2: { ret(select(1, 2, L(8) != 0)); }

    // ---------------------------------------------------------------- thinkers: 1 = special index
    case q_MoverThinker: {
      let i = L(1); let s = sp[i].sector; let k = sp[i].kind;
      let org = ORG_SECTOR + s;
      var dest = 0; var crush = sp[i].crush; var isc = 1; var dir = sp[i].direction; var go = false;
      var snd = 0;
      if (k == FN_DOOR) {
        crush = 0;
        if (dir == 1) { dest = sp[i].topheight; go = true; }
        else if (dir == -1) { dest = w.sectors[s].floorheight; go = true; }
        else {
          sp[i].topcountdown--;
          if (sp[i].topcountdown == 0) {
            let t = sp[i].ty;
            if (dir == 0) {
              if (t == VD_BLAZERAISE) { sp[i].direction = -1; snd = sfx_bdcls; }
              else if (t == VD_NORMAL) { sp[i].direction = -1; snd = sfx_dorcls; }
              else if (t == VD_CLOSE30) { sp[i].direction = 1; snd = sfx_doropn; }
            } else if (t == VD_RAISEIN5) { sp[i].direction = 1; sp[i].ty = VD_NORMAL; snd = sfx_doropn; }
          }
        }
      } else if (k == FN_FLOOR) { dest = sp[i].dest; isc = 0; go = true; }
      else if (k == FN_CEILING) {
        if (dir == 1) { dest = sp[i].topheight; crush = 0; go = true; }
        else if (dir == -1) { dest = sp[i].bottomheight; go = true; }
      } else {
        isc = 0;
        let st = sp[i].status;
        if (st == PS_UP) { dir = 1; dest = sp[i].high; go = true; }
        else if (st == PS_DOWN) { dir = -1; dest = sp[i].low; crush = 0; go = true; }
        else if (st == PS_WAITING) {
          sp[i].count--;
          if (sp[i].count == 0) {
            sp[i].status = select(PS_DOWN, PS_UP, w.sectors[s].floorheight == sp[i].low);
            snd = sfx_pstart;
          }
        }
      }
      if (snd != 0) { S_StartSound(org, snd); }
      if (go) {
        SL(2, dir);
        g.stk[bp + FR + 6] = dir;
        call5(q_MovePlane, q_Mover1, s, sp[i].speed, dest, crush, isc);
      } else { ret(0); }
    }
    case q_Mover1: {
      let i = L(1); let s = sp[i].sector; let k = sp[i].kind; let dir = L(2); let t = sp[i].ty;
      let res = rv; let org = ORG_SECTOR + s;
      let beat = (g.leveltime & 7) == 0;
      var s1 = 0; var s2 = 0;             // up to two sounds, in order
      if (k == FN_DOOR) {
        if (dir == -1) {
          if (res == 2) {
            if (t == VD_BLAZERAISE || t == VD_BLAZECLOSE) { removespecial(i); s1 = sfx_bdcls; }
            else if (t == VD_NORMAL || t == VD_CLOSE) { removespecial(i); }
            else if (t == VD_CLOSE30) { sp[i].direction = 0; sp[i].topcountdown = 35 * 30; }
          } else if (res == 1 && t != VD_BLAZECLOSE && t != VD_CLOSE) { sp[i].direction = 1; s1 = sfx_doropn; }
        } else if (res == 2) {
          if (t == VD_BLAZERAISE || t == VD_NORMAL) { sp[i].direction = 0; sp[i].topcountdown = sp[i].topwait; }
          else if (t == VD_CLOSE30 || t == VD_BLAZEOPEN || t == VD_OPEN) { removespecial(i); }
        }
      } else if (k == FN_FLOOR) {
        if (beat) { s1 = sfx_stnmov; }
        if (res == 2) {
          if ((dir == 1 && t == FL_DONUT) || (dir == -1 && t == FL_LOWERANDCHANGE)) {
            w.sectors[s].special = sp[i].newspecial; w.sectors[s].floorpic = sp[i].texture;
          }
          removespecial(i);
          s2 = sfx_pstop;
        }
      } else if (k == FN_CEILING) {
        if (beat && t != CE_SILENTCRUSH) { s1 = sfx_stnmov; }
        if (res == 2) {
          if (t == CE_SILENTCRUSH) { s2 = sfx_pstop; }
          if (dir == 1) {
            if (t == CE_RAISETOHIGHEST) { removeceiling(i); } else if (t >= CE_CRUSHRAISE) { sp[i].direction = -1; }
          } else {
            if (t == CE_SILENTCRUSH || t == CE_CRUSHRAISE) { sp[i].speed = FRACUNIT; }
            if (t >= CE_CRUSHRAISE) { sp[i].direction = 1; } else if (t != CE_RAISETOHIGHEST) { removeceiling(i); }
          }
        } else if (res == 1 && dir == -1 && (t == CE_SILENTCRUSH || t == CE_CRUSHRAISE || t == CE_LOWERANDCRUSH)) {
          sp[i].speed = FRACUNIT / 8;
        }
      } else {
        if (dir == 1) {
          if ((t == PL_RAISECHANGE || t == PL_NEARESTCHANGE) && beat) { s1 = sfx_stnmov; }
          if (res == 1 && sp[i].crush == 0) { sp[i].count = sp[i].wait; sp[i].status = PS_DOWN; s2 = sfx_pstart; }
          else if (res == 2) {
            sp[i].count = sp[i].wait; sp[i].status = PS_WAITING; s2 = sfx_pstop;
            if (t != PL_PERPETUAL) { removeplat(i); }
          }
        } else if (res == 2) { sp[i].count = sp[i].wait; sp[i].status = PS_WAITING; s2 = sfx_pstop; }
      }
      if (s1 != 0) { S_StartSound(org, s1); }
      if (s2 != 0) { S_StartSound(org, s2); }
      ret(0);
    }

    // ---------------------------------------------------------------- event dispatcher: EV(line, kind, type, thing, side, tag) -> bool
    case q_EvDoor: { let ty = L(3); let tg = L(2); SL(2, EK_DOOR); SL(6, tg); pc = q_Ev; }     // (line -1, tag, type)
    case q_EvFloor: { let ty = L(3); let tg = L(2); SL(2, EK_FLOOR); SL(6, tg); pc = q_Ev; }
    case q_Ev: {
      let l = L(1); let k = L(2); let ty = L(3); let m = L(4); let tag = L(6);
      if (k == EK_TELEPORT) { pc = q_Teleport; }
      else {
        var r = 1;
        switch k {
          case EK_DOOR, EK_LOCKED: {
            var ok = true;
            if (k == EK_LOCKED) {
              let p = mo[m].player - 1;
              ok = p >= 0;
              if (ok) {
                let c = keyneed(w.lines[l].special);
                ok = haskey(p, c);
                if (!ok) {
                  setmsg(p, select(select(MSG_PD_REDO, MSG_PD_YELLOWO, c == 2), MSG_PD_BLUEO, c == 1));
                  S_StartSound(0, sfx_oof);
                }
              }
            }
            if (ok) { r = EV_DoDoor(tag, ty); } else { r = 0; }
          }
          case EK_FLOOR: { r = EV_DoFloor(l, tag, ty); }
          case EK_CEIL: { r = EV_DoCeiling(tag, ty); }
          case EK_PLAT: { r = EV_DoPlat(l, tag, ty); }
          case EK_STAIRS: { r = EV_BuildStairs(tag, ty); }
          case EK_DONUT: { r = EV_DoDonut(tag); }
          case EK_LIGHTON, EK_LIGHTOFF, EK_STROBE: { EV_Lights(tag, k, ty); }
          case EK_STOPPLAT, EK_CRUSHSTOP: { EV_Stop(tag, k); }
          case EK_EXIT: { G_ExitLevel(); }
          case EK_SECRETEXIT: { G_SecretExitLevel(); }
          default: {}
        }
        ret(r);
      }
    }

    // ---------------------------------------------------------------- P_CrossSpecialLine(line, side, thing)
    case q_CrossLine: {
      let l = L(1); let m = L(3); let s = w.lines[l].special; let ty = mo[m].ty;
      var ok = true;
      if (mo[m].player == 0) {
        if (ty == MT_ROCKET || ty == MT_PLASMA || ty == MT_BFG || ty == MT_TROOPSHOT || ty == MT_HEADSHOT || ty == MT_BRUISERSHOT) { ok = false; }
        if (!(s == 39 || s == 97 || s == 125 || s == 126 || s == 4 || s == 10 || s == 88)) { ok = false; }
      } else if (s == 125 || s == 126) { ok = false; }
      if (!ok) { ret(0); }
      else {
        let e = evwalk(s);
        if (e.x == EK_NONE) { ret(0); }
        else {
          SL(4, e.z); SL(5, b2i(s == 40));
          callev(q_Cross1, l, e.x, e.y, m, L(2));
        }
      }
    }
    case q_Cross1: {
      let l = L(1);
      if (L(5) != 0) { SL(5, 0); callev(q_Cross1, l, EK_FLOOR, FL_LOWERTOLOWEST, L(3), L(2)); }
      else { if (L(4) == 0) { w.lines[l].special = 0; } ret(0); }
    }

    // ---------------------------------------------------------------- P_ShootSpecialLine(thing, line)
    case q_ShootLine: {
      let m = L(1); let l = L(2); let s = w.lines[l].special;
      if (mo[m].player == 0 && s != 46) { ret(0); }
      else if (s == 24) { callev(q_Shoot1, l, EK_FLOOR, FL_RAISE, m, 0); }
      else if (s == 46) { callev(q_Shoot1, l, EK_DOOR, VD_OPEN, m, 0); }
      else if (s == 47) { callev(q_Shoot1, l, EK_PLAT, PL_NEARESTCHANGE, m, 0); }
      else { ret(0); }
    }
    case q_Shoot1: { let l = L(2); SL(1, l); SL(2, b2i(w.lines[l].special == 46)); pc = q_ChSwitch; }
    case q_ChSwitch: { P_ChangeSwitchTexture(L(1), L(2)); ret(1); }

    // ---------------------------------------------------------------- P_UseSpecialLine(thing, line, side) -> bool
    case q_UseLine: {
      let m = L(1); let l = L(2); let s = w.lines[l].special;
      var ok = L(3) == 0 || s == 124;
      if (mo[m].player == 0) {
        if ((w.lines[l].flags & ML_SECRET) != 0 || !(s == 1 || (s >= 32 && s <= 34))) { ok = false; }
      }
      if (!ok) { ret(0); }
      else {
        let e = evuse(s);
        if (e.x == EK_NONE) { ret(1); }
        else if (e.x == EK_VDOOR) { EV_VerticalDoor(l, m); ret(1); }
        else {
          SL(4, e.z);
          callev(q_Use_1, l, e.x, e.y, m, 0);
        }
      }
    }
    case q_Use_1: { if (rv == 0) { ret(1); } else { SL(1, L(2)); SL(2, L(4)); pc = q_ChSwitch; } }

    // ---------------------------------------------------------------- EV_Teleport; frame as q_Ev: 1 line, 4 thing, 5 side, 6 tag; 7 dest, 8..10 old pos
    case q_Teleport: {
      let m = L(4); let tag = L(6);
      if ((mo[m].flags & MF_MISSILE) != 0 || L(5) == 1) { ret(0); }
      else {
        var found = 0; var s = -1;
        loop {
          s = tagsector(tag, s);
          if (s < 0 || found != 0) { break; }
          var t = th[0].next;
          loop {
            if (t == 0) { break; }
            if (th[t].func == FN_MOBJ) { if (mo[t].ty == MT_TELEPORTMAN) { if (secof(t) == s) { found = t; break; } } }
            t = th[t].next;
          }
        }
        if (found == 0) { ret(0); }
        else {
          SL(7, found); SL(8, mo[m].x); SL(9, mo[m].y); SL(10, mo[m].z);
          call3(q_TeleportMove, q_Tele1, m, mo[found].x, mo[found].y);
        }
      }
    }
    case q_Tele1: {
      let m = L(4);
      if (rv == 0) { ret(0); }
      else {
        mo[m].z = mo[m].floorz;
        let p = mo[m].player - 1;
        if (p >= 0) { pl[p].viewz = mo[m].z + pl[p].viewheight; }
        call4(q_SpawnMobj, q_Tele2, L(8), L(9), L(10), MT_TFOG);
      }
    }
    case q_Tele2: {
      let d = L(7); let a = mo[d].angle;
      S_StartSound(rv, sfx_telept);
      call4(q_SpawnMobj, q_Tele3, mo[d].x + 20 * fcos(a), mo[d].y + 20 * fsin(a), mo[L(4)].z, MT_TFOG);
    }
    case q_Tele3: {
      let m = L(4);
      S_StartSound(rv, sfx_telept);
      if (mo[m].player != 0) { mo[m].reactiontime = 18; }
      mo[m].angle = mo[L(7)].angle;
      mo[m].momx = 0; mo[m].momy = 0; mo[m].momz = 0;
      ret(1);
    }

    // ---------------------------------------------------------------- P_PlayerInSpecialSector(player)
    case q_PlayerSpecialSector: {
      let p = L(1); let m = pl[p].mo; let s = secof(m); let t = w.sectors[s].special;
      var d = 0;
      if (mo[m].z != w.sectors[s].floorheight) { ret(0); }
      else {
        let suit = pl[p].powers[PW_IRONFEET] != 0; let beat = (g.leveltime & 31) == 0;
        switch t {
          case 5: { if (!suit) { d = 10; } }
          case 7: { if (!suit) { d = 5; } }
          case 4, 16: {
            if (!suit) { d = 20; } else if (P_Random() < 5) { d = 20; }
          }
          case 9: { pl[p].secretcount++; w.sectors[s].special = 0; }
          case 11: { pl[p].cheats &= ~CF_GODMODE; d = 20; }
          default: { fatal(12, t); }
        }
        SL(2, t);
        rv = 0;
        if (d != 0 && beat) { call4(q_Damage, q_PSS1, m, 0, 0, d); } else { pc = q_PSS1; }
      }
    }
    case q_PSS1: { if (L(2) == 11 && pl[L(1)].health <= 10) { G_ExitLevel(); } ret(0); }
    default: {}
  }
}

fn callev(r: i32, line: i32, kind: i32, ty: i32, thing: i32, side: i32) {
  g.stk[bp + FR + 6] = w.lines[line].tag;
  call5(q_Ev, r, line, kind, ty, thing, side);
}
