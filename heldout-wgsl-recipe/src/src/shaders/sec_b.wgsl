// sec_b.wgsl — section B: sectors and specials (chapter 08).
// Movers live in mv[] (common.wgsl Mover). sectors[s].specialdata = attached mover index + 1, 0 = none.
// Field use per kind:
//   door:    mtype, sector, speed, direction, topheight, topwait (wait), topcountdown (remaining wait)
//   floor:   mtype, sector, speed, direction, crush, topheight (goal), newspecial, texture
//   ceiling: mtype, sector, speed, direction, olddirection, crush, topheight, bottomheight, tag
//   plat:    mtype, sector, speed, crush, low, high, topwait (wait), count, status, oldstatus, tag
//   lights:  sector, count, minlight, maxlight, darktime, brighttime, direction (glow)
// All line effects (crossing, using, shooting) run through one leaf, P_LineSpecial, called once from
// the machine procedure L_LINESPECIAL, so the large effect code exists once in the compiled shader.

const L_MOVERTHINK: i32 = 400;     // ar: mover index
const L_MT_DOOR: i32 = 401;
const L_MT_FLOOR: i32 = 402;
const L_MT_CEIL: i32 = 403;
const L_MT_PLAT: i32 = 404;
const L_LINESPECIAL: i32 = 410;    // ar: line, thing, side, mode (0 cross, 1 use, 2 shoot) -> rv
const L_SHOOTSPECIALS: i32 = 411;  // no args: runs the lines queued by P_ShootSpecialLine
const L_SHOOTSPECIALS_1: i32 = 412;
const L_INSPECIAL: i32 = 450;      // ar: player
const L_INSPECIAL_1: i32 = 451;

// spec type numbers (chapter 08 §5.2, §6.2, §7.1, §8.1)
const FL_LOWERFLOORTOLOWEST: i32 = 1;
const FL_RAISETOTEXTURE: i32 = 5;
const DR_OPEN: i32 = 3;
const DR_BLAZEOPEN: i32 = 6;

const MS_ARRIVED: i32 = 2;
const MS_BLOCKED: i32 = 1;

// ---------------------------------------------------------------- small helpers
fn sec_line(sec: i32, i: i32) -> i32 { return MA[MA_LINEBUF + sectors[sec].lines + i]; }
fn get_next_sector(l: i32, sec: i32) -> i32 {
  if ((lines[l].flags & ML_TWOSIDED) == 0) { return -1; }
  if (lines[l].frontsector == sec) { return lines[l].backsector; }
  return lines[l].frontsector;
}
fn find_sector_from_tag(tag: i32, start: i32) -> i32 {
  for (var i = start + 1; i < G.numsectors; i++) { if (sectors[i].tag == tag) { return i; } }
  return -1;
}
fn find_lowest_floor(sec: i32) -> i32 {
  var f = sectors[sec].floorheight;
  for (var i = 0; i < sectors[sec].linecount; i++) {
    let o = get_next_sector(sec_line(sec, i), sec);
    if (o == -1) { continue; }
    if (sectors[o].floorheight < f) { f = sectors[o].floorheight; }
  }
  return f;
}
fn find_highest_floor(sec: i32) -> i32 {
  var f = -500 * FRACUNIT;
  for (var i = 0; i < sectors[sec].linecount; i++) {
    let o = get_next_sector(sec_line(sec, i), sec);
    if (o == -1) { continue; }
    if (sectors[o].floorheight > f) { f = sectors[o].floorheight; }
  }
  return f;
}
// chapter 08 §0.2 next floor with the 22nd/23rd entry rule (ch13 rule 9)
fn find_next_highest_floor(sec: i32, cur: i32) -> i32 {
  var limit = cur;
  var n = 0;
  var best = 0;
  for (var i = 0; i < sectors[sec].linecount; i++) {
    let o = get_next_sector(sec_line(sec, i), sec);
    if (o == -1) { continue; }
    let h = sectors[o].floorheight;
    if (h > limit) {
      n = n + 1;
      if (n == 1 || h < best) { best = h; }
      if (n == 22) { limit = h; }
      if (n >= 23) { fatal_error_code(8002); return cur; }
    }
  }
  if (n == 0) { if (G.gameversion == EXE_1_2) { return 0; } return cur; }
  return best;
}
fn find_lowest_ceiling(sec: i32) -> i32 {
  var c = MAXINT;
  for (var i = 0; i < sectors[sec].linecount; i++) {
    let o = get_next_sector(sec_line(sec, i), sec);
    if (o == -1) { continue; }
    if (sectors[o].ceilingheight < c) { c = sectors[o].ceilingheight; }
  }
  return c;
}
fn find_highest_ceiling(sec: i32) -> i32 {
  var c = 0;
  for (var i = 0; i < sectors[sec].linecount; i++) {
    let o = get_next_sector(sec_line(sec, i), sec);
    if (o == -1) { continue; }
    if (sectors[o].ceilingheight > c) { c = sectors[o].ceilingheight; }
  }
  return c;
}
fn find_min_light(sec: i32, maxl: i32) -> i32 {
  var m = maxl;
  for (var i = 0; i < sectors[sec].linecount; i++) {
    let o = get_next_sector(sec_line(sec, i), sec);
    if (o == -1) { continue; }
    if (sectors[o].lightlevel < m) { m = sectors[o].lightlevel; }
  }
  return m;
}
fn attach(sec: i32, m: i32) { sectors[sec].specialdata = m + 1; }
fn mover_end(m: i32) { sectors[mv[m].sector].specialdata = 0; remove_mover(m); }
fn new_sector_mover(kind: i32, sec: i32) -> i32 {
  let m = new_mover(kind);
  mv[m].sector = sec;
  return m;
}

// ---------------------------------------------------------------- lights (§4)
fn spawn_light_flash(sec: i32) {
  sectors[sec].special = 0;
  let m = new_sector_mover(TK_FLASH, sec);
  mv[m].maxlight = sectors[sec].lightlevel;
  mv[m].minlight = find_min_light(sec, sectors[sec].lightlevel);
  mv[m].brighttime = 64; mv[m].darktime = 7;
  mv[m].count = (P_Random() & 64) + 1;
}
fn spawn_strobe(sec: i32, darktime: i32, insync: bool) {
  let m = new_sector_mover(TK_STROBE, sec);
  mv[m].darktime = darktime; mv[m].brighttime = 5;
  mv[m].maxlight = sectors[sec].lightlevel;
  mv[m].minlight = find_min_light(sec, sectors[sec].lightlevel);
  if (mv[m].minlight == mv[m].maxlight) { mv[m].minlight = 0; }
  sectors[sec].special = 0;
  if (!insync) { mv[m].count = (P_Random() & 7) + 1; } else { mv[m].count = 1; }
}
fn spawn_glow(sec: i32) {
  let m = new_sector_mover(TK_GLOW, sec);
  mv[m].minlight = find_min_light(sec, sectors[sec].lightlevel);
  mv[m].maxlight = sectors[sec].lightlevel;
  mv[m].direction = -1;
  sectors[sec].special = 0;
}
fn spawn_fire(sec: i32) {
  sectors[sec].special = 0;
  let m = new_sector_mover(TK_FIRE, sec);
  mv[m].maxlight = sectors[sec].lightlevel;
  mv[m].minlight = find_min_light(sec, sectors[sec].lightlevel) + 16;
  mv[m].count = 4;
}
fn light_think(m: i32) {
  let sec = mv[m].sector;
  let k = mv[m].kind;
  if (k == TK_GLOW) {
    if (mv[m].direction == -1) {
      sectors[sec].lightlevel = sectors[sec].lightlevel - 8;
      if (sectors[sec].lightlevel <= mv[m].minlight) { sectors[sec].lightlevel = sectors[sec].lightlevel + 8; mv[m].direction = 1; }
    } else if (mv[m].direction == 1) {
      sectors[sec].lightlevel = sectors[sec].lightlevel + 8;
      if (sectors[sec].lightlevel >= mv[m].maxlight) { sectors[sec].lightlevel = sectors[sec].lightlevel - 8; mv[m].direction = -1; }
    }
    return;
  }
  mv[m].count = mv[m].count - 1;
  if (mv[m].count != 0) { return; }
  if (k == TK_FLASH) {
    if (sectors[sec].lightlevel == mv[m].maxlight) {
      sectors[sec].lightlevel = mv[m].minlight; mv[m].count = (P_Random() & mv[m].darktime) + 1;
    } else {
      sectors[sec].lightlevel = mv[m].maxlight; mv[m].count = (P_Random() & mv[m].brighttime) + 1;
    }
  } else if (k == TK_STROBE) {
    if (sectors[sec].lightlevel == mv[m].minlight) { sectors[sec].lightlevel = mv[m].maxlight; mv[m].count = mv[m].brighttime; }
    else { sectors[sec].lightlevel = mv[m].minlight; mv[m].count = mv[m].darktime; }
  } else if (k == TK_FIRE) {
    let amount = (P_Random() & 3) * 16;
    if (sectors[sec].lightlevel - amount < mv[m].minlight) { sectors[sec].lightlevel = mv[m].minlight; }
    else { sectors[sec].lightlevel = mv[m].maxlight - amount; }
    mv[m].count = 4;
  }
}
// line light rules (§4.5): kind 0 brightest neighbor / fixed value, 1 darkest neighbor, 2 slow strobe
fn ev_light(tag: i32, kind: i32, value: i32) -> i32 {
  if (kind == 2) {
    var s = -1;
    loop { if (wd(60182)) { break; }
      s = find_sector_from_tag(tag, s);
      if (s < 0) { break; }
      if (sectors[s].specialdata != 0) { continue; }
      spawn_strobe(s, 35, false);
    }
    return 1;
  }
  var bright = value;
  for (var s = 0; s < G.numsectors; s++) {
    if (sectors[s].tag != tag) { continue; }
    if (kind == 0) {
      if (bright == 0) {
        for (var j = 0; j < sectors[s].linecount; j++) {
          let o = get_next_sector(sec_line(s, j), s);
          if (o == -1) { continue; }
          if (sectors[o].lightlevel > bright) { bright = sectors[o].lightlevel; }
        }
      }
      sectors[s].lightlevel = bright;
    } else {
      var mn = sectors[s].lightlevel;
      for (var j = 0; j < sectors[s].linecount; j++) {
        let o = get_next_sector(sec_line(s, j), s);
        if (o == -1) { continue; }
        if (sectors[o].lightlevel < mn) { mn = sectors[o].lightlevel; }
      }
      sectors[s].lightlevel = mn;
    }
  }
  return 1;
}

// ---------------------------------------------------------------- doors (§5)
fn door_speed(t: i32) -> i32 { if (t >= 5) { return 8 * FRACUNIT; } return 2 * FRACUNIT; }
fn EV_DoDoor(tag: i32, dtype: i32) -> i32 {
  var rtn = 0;
  var s = -1;
  loop { if (wd(60220)) { break; }
    s = find_sector_from_tag(tag, s);
    if (s < 0) { break; }
    if (sectors[s].specialdata != 0) { continue; }
    rtn = 1;
    let m = new_sector_mover(TK_DOOR, s);
    attach(s, m);
    mv[m].mtype = dtype; mv[m].topwait = 150; mv[m].speed = door_speed(dtype);
    if (dtype == 1) { mv[m].topheight = sectors[s].ceilingheight; }
    else { mv[m].topheight = find_lowest_ceiling(s) - 4 * FRACUNIT; }
    if (dtype == 1 || dtype == 2 || dtype == 7) {
      mv[m].direction = -1;
      if (dtype == 7) { S_StartSectorSound(s, SFX_BDCLS); } else { S_StartSectorSound(s, SFX_DORCLS); }
    } else {
      mv[m].direction = 1;
      if (mv[m].topheight != sectors[s].ceilingheight) {
        if (dtype == 5 || dtype == 6) { S_StartSectorSound(s, SFX_BDOPN); } else { S_StartSectorSound(s, SFX_DOROPN); }
      }
    }
  }
  return rtn;
}
fn EV_DoDoor_tag(tag: i32, dtype: i32) -> i32 { return EV_DoDoor(tag, dtype); }
fn has_key(p: i32, color: i32) -> bool {
  // color 0 blue, 1 yellow, 2 red; cards: blue card, yellow card, red card, blue skull, yellow skull, red skull
  return G.players[p].cards[color] != 0 || G.players[p].cards[color + 3] != 0;
}
fn key_message(color: i32, door: bool) -> i32 {
  if (color == 0) { return select(TXT_NEED_BLUE_KEY_FOR_SWITCH, TXT_NEED_BLUE_KEY_FOR_DOOR, door); }
  if (color == 1) { return select(TXT_NEED_YELLOW_KEY_FOR_SWITCH, TXT_NEED_YELLOW_KEY_FOR_DOOR, door); }
  return select(TXT_NEED_RED_KEY_FOR_SWITCH, TXT_NEED_RED_KEY_FOR_DOOR, door);
}
// key check for the user (returns true if allowed)
fn check_key(thing: i32, color: i32, door: bool) -> bool {
  let p = mo[thing].player;
  if (p == -1) { return false; }
  if (!has_key(p, color)) {
    G.players[p].message = key_message(color, door);
    S_StartSound(-1, SFX_OOF);
    return false;
  }
  return true;
}
// direct door (§5.4)
fn EV_VerticalDoor(line: i32, thing: i32) {
  let sp = lines[line].special;
  var color = -1;
  if (sp == 26 || sp == 32) { color = 0; }
  if (sp == 27 || sp == 34) { color = 1; }
  if (sp == 28 || sp == 33) { color = 2; }
  if (color >= 0 && !check_key(thing, color, true)) { return; }
  if (lines[line].side1 == -1) { fatal_error_code(8006); return; }
  let s = sides[lines[line].side1].sector;
  let sd = sectors[s].specialdata;
  if (sd != 0 && (sp == 1 || sp == 26 || sp == 27 || sp == 28 || sp == 117)) {
    let m = sd - 1;
    let isplayer = mo[thing].player != -1;
    let k = mv[m].kind;
    var v: i32;
    if (k == TK_DOOR) { v = mv[m].direction; }
    else if (k == TK_PLAT) { v = mv[m].topwait; }
    else if (k == TK_CEILING) { v = mv[m].speed; }
    else { v = mv[m].newspecial; }
    if (v == -1) { v = 1; }
    else { if (!isplayer) { return; } v = -1; }
    if (k == TK_DOOR) { mv[m].direction = v; }
    else if (k == TK_PLAT) { mv[m].topwait = v; }
    else if (k == TK_CEILING) { mv[m].speed = v; }
    else { mv[m].newspecial = v; }
    return;
  }
  if (sp == 117 || sp == 118) { S_StartSectorSound(s, SFX_BDOPN); } else { S_StartSectorSound(s, SFX_DOROPN); }
  let m = new_sector_mover(TK_DOOR, s);
  attach(s, m);
  mv[m].direction = 1; mv[m].speed = 2 * FRACUNIT; mv[m].topwait = 150;
  if (sp == 31 || sp == 32 || sp == 33 || sp == 34) { mv[m].mtype = 3; lines[line].special = 0; }
  else if (sp == 117) { mv[m].mtype = 5; mv[m].speed = 8 * FRACUNIT; }
  else if (sp == 118) { mv[m].mtype = 6; mv[m].speed = 8 * FRACUNIT; lines[line].special = 0; }
  else { mv[m].mtype = 0; }
  mv[m].topheight = find_lowest_ceiling(s) - 4 * FRACUNIT;
}
// doors at level start (§5.5)
fn spawn_door_close30(s: i32) {
  let m = new_sector_mover(TK_DOOR, s);
  attach(s, m);
  sectors[s].special = 0;
  mv[m].direction = 0; mv[m].mtype = 0; mv[m].speed = 2 * FRACUNIT; mv[m].topcountdown = 30 * 35;
}
fn spawn_door_raise5(s: i32) {
  let m = new_sector_mover(TK_DOOR, s);
  attach(s, m);
  sectors[s].special = 0;
  mv[m].direction = 2; mv[m].mtype = 4; mv[m].speed = 2 * FRACUNIT;
  mv[m].topheight = find_lowest_ceiling(s) - 4 * FRACUNIT;
  mv[m].topwait = 150; mv[m].topcountdown = 5 * 60 * 35;
}
// door after its plane move; dir = direction before the move, res = plane result
fn door_after(m: i32, dir: i32, res: i32) {
  let s = mv[m].sector; let t = mv[m].mtype;
  if (dir == -1) {
    if (res == MS_ARRIVED) {
      if (t == 5 || t == 7) { mover_end(m); S_StartSectorSound(s, SFX_BDCLS); }
      else if (t == 0 || t == 2) { mover_end(m); }
      else if (t == 1) { mv[m].direction = 0; mv[m].topcountdown = 35 * 30; }
    } else if (res == MS_BLOCKED) {
      if (t != 7 && t != 2) { mv[m].direction = 1; S_StartSectorSound(s, SFX_DOROPN); }
    }
  } else {
    if (res == MS_ARRIVED) {
      if (t == 5 || t == 0) { mv[m].direction = 0; mv[m].topcountdown = mv[m].topwait; }
      else if (t == 1 || t == 6 || t == 3) { mover_end(m); }
    }
  }
}
fn door_wait(m: i32) {
  let s = mv[m].sector;
  mv[m].topcountdown = mv[m].topcountdown - 1;
  if (mv[m].topcountdown != 0) { return; }
  let t = mv[m].mtype;
  if (mv[m].direction == 0) {
    if (t == 5) { mv[m].direction = -1; S_StartSectorSound(s, SFX_BDCLS); }
    else if (t == 0) { mv[m].direction = -1; S_StartSectorSound(s, SFX_DORCLS); }
    else if (t == 1) { mv[m].direction = 1; S_StartSectorSound(s, SFX_DOROPN); }
  } else {
    if (t == 4) { mv[m].direction = 1; mv[m].mtype = 0; S_StartSectorSound(s, SFX_DOROPN); }
  }
}

// ---------------------------------------------------------------- floors (§6)
fn floor_new(s: i32, ftype: i32, dir: i32, speed: i32, dest: i32) -> i32 {
  let m = new_sector_mover(TK_FLOOR, s);
  attach(s, m);
  mv[m].mtype = ftype; mv[m].direction = dir; mv[m].speed = speed; mv[m].topheight = dest;
  return m;
}
fn EV_DoFloor(line: i32, tag: i32, ftype: i32) -> i32 {
  var rtn = 0;
  var s = -1;
  loop { if (wd(60358)) { break; }
    s = find_sector_from_tag(tag, s);
    if (s < 0) { break; }
    if (sectors[s].specialdata != 0) { continue; }
    rtn = 1;
    let fh = sectors[s].floorheight;
    var dir = 1; var speed = FRACUNIT; var dest = fh;
    switch (ftype) {
      case 0: { dir = -1; dest = find_highest_floor(s); }
      case 1, 6: { dir = -1; dest = find_lowest_floor(s); }
      case 2: {
        dir = -1; speed = 4 * FRACUNIT; dest = find_highest_floor(s);
        if (dest != fh || G.gameversion == EXE_1_2) { dest = dest + 8 * FRACUNIT; }
      }
      case 3, 9: {
        dest = find_lowest_ceiling(s);
        if (dest > sectors[s].ceilingheight) { dest = sectors[s].ceilingheight; }
        if (ftype == 9) { dest = dest - 8 * FRACUNIT; }
      }
      case 4: { dest = find_next_highest_floor(s, fh); }
      case 10: { speed = 4 * FRACUNIT; dest = find_next_highest_floor(s, fh); }
      case 7, 8: { dest = fh + 24 * FRACUNIT; }
      case 12: { dest = fh + 512 * FRACUNIT; }
      case 5: {
        var minsize = MAXINT;
        for (var i = 0; i < sectors[s].linecount; i++) {
          let l = sec_line(s, i);
          if ((lines[l].flags & ML_TWOSIDED) == 0) { continue; }
          if (lines[l].side0 != -1) { let h = texture_height(sides[lines[l].side0].bottomtexture); if (h < minsize) { minsize = h; } }
          if (lines[l].side1 != -1) { let h = texture_height(sides[lines[l].side1].bottomtexture); if (h < minsize) { minsize = h; } }
        }
        dest = fh + minsize;
      }
      default: { }
    }
    let m = floor_new(s, ftype, dir, speed, dest);
    if (ftype == 9) { mv[m].crush = 1; }
    if (ftype == 8 && line >= 0) {
      let fs = lines[line].frontsector;
      sectors[s].floorpic = sectors[fs].floorpic;
      sectors[s].special = sectors[fs].special;
    }
    if (ftype == 6) {
      // §6.2 lower to lowest and change; the line count bound changes with the sector looked at (ch13 rule 32)
      mv[m].texture = sectors[s].floorpic;
      var bound = sectors[s].linecount;
      let base = sectors[s].lines;
      for (var i = 0; i < bound; i++) {
        if (base + i >= G.linebuf_total) { break; }
        let l = MA[MA_LINEBUF + base + i];
        if ((lines[l].flags & ML_TWOSIDED) == 0) { continue; }
        var o: i32;
        if (lines[l].side0 != -1 && sides[lines[l].side0].sector == s) {
          if (lines[l].side1 == -1) { continue; }
          o = sides[lines[l].side1].sector;
        } else {
          o = sides[lines[l].side0].sector;
        }
        bound = sectors[o].linecount;
        if (sectors[o].floorheight == dest || G.gameversion == EXE_1_2) {
          mv[m].texture = sectors[o].floorpic;
          mv[m].newspecial = sectors[o].special;
          break;
        }
      }
    }
  }
  return rtn;
}
fn EV_DoFloor_tag(tag: i32, ftype: i32) -> i32 { return EV_DoFloor(-1, tag, ftype); }
// stairs (§6.3): kind 0 slow, 1 fast
fn EV_BuildStairs(tag: i32, kind: i32) -> i32 {
  var rtn = 0;
  var s = -1;
  var speed = FRACUNIT / 4; var stairsize = 8 * FRACUNIT;
  if (kind == 1) { speed = 4 * FRACUNIT; stairsize = 16 * FRACUNIT; }
  loop { if (wd(60434)) { break; }
    s = find_sector_from_tag(tag, s);
    if (s < 0) { break; }
    if (sectors[s].specialdata != 0) { continue; }
    rtn = 1;
    var height = sectors[s].floorheight + stairsize;
    var m = floor_new(s, 0, 1, speed, height);
    mv[m].crush = 10;
    let texture = sectors[s].floorpic;
    var ok = true;
    for (var guard = 0; guard < 65536 && ok; guard++) {
      ok = false;
      for (var i = 0; i < sectors[s].linecount; i++) {
        let l = sec_line(s, i);
        if ((lines[l].flags & ML_TWOSIDED) == 0) { continue; }
        if (lines[l].frontsector != s) { continue; }
        let t = lines[l].backsector;
        if (t == -1) { continue; }
        if (sectors[t].floorpic != texture) { continue; }
        height = height + stairsize;
        if (sectors[t].specialdata != 0) { continue; }
        s = t;
        m = floor_new(s, 0, 1, speed, height);
        mv[m].crush = 10;
        ok = true;
        break;
      }
    }
  }
  return rtn;
}
// donut (§6.4)
fn EV_DoDonut(tag: i32) -> i32 {
  var rtn = 0;
  var s1 = -1;
  loop { if (wd(60469)) { break; }
    s1 = find_sector_from_tag(tag, s1);
    if (s1 < 0) { break; }
    if (sectors[s1].specialdata != 0) { continue; }
    rtn = 1;
    let s2 = get_next_sector(sec_line(s1, 0), s1);
    if (s2 == -1) { break; }
    for (var i = 0; i < sectors[s2].linecount; i++) {
      let l = sec_line(s2, i);
      let s3 = lines[l].backsector;
      if (s3 == s1) { continue; }
      var dest = 0; var pic = 22;
      if (s3 != -1) { dest = sectors[s3].floorheight; pic = sectors[s3].floorpic; }
      let r = floor_new(s2, 11, 1, FRACUNIT / 2, dest);
      mv[r].texture = pic;
      floor_new(s1, 0, -1, FRACUNIT / 2, dest);
      break;
    }
  }
  return rtn;
}
fn floor_after(m: i32, res: i32) {
  let s = mv[m].sector;
  if ((G.leveltime & 7) == 0) { S_StartSectorSound(s, SFX_STNMOV); }
  if (res == MS_ARRIVED) {
    let t = mv[m].mtype;
    if ((mv[m].direction == 1 && t == 11) || (mv[m].direction == -1 && t == 6)) {
      sectors[s].special = mv[m].newspecial;
      sectors[s].floorpic = mv[m].texture;
    }
    mover_end(m);
    S_StartSectorSound(s, SFX_PSTOP);
  }
}

// ---------------------------------------------------------------- ceilings (§7)
fn add_active_ceiling(m: i32) {
  for (var i = 0; i < 30; i++) { if (G.activeceilings[i] == 0) { G.activeceilings[i] = m + 1; return; } }
}
fn remove_active_ceiling(m: i32) {
  for (var i = 0; i < 30; i++) {
    if (G.activeceilings[i] == m + 1) { mover_end(m); G.activeceilings[i] = 0; return; }
  }
}
// pause (stop = true) or resume the listed ceilings with the tag
fn ceilings_pause(tag: i32, stop: bool) -> i32 {
  var rtn = 0;
  for (var i = 0; i < 30; i++) {
    let c = G.activeceilings[i];
    if (c == 0) { continue; }
    let m = c - 1;
    if (mv[m].tag != tag) { continue; }
    if (stop) {
      if (mv[m].direction != 0) { mv[m].olddirection = mv[m].direction; mv[m].direction = 0; rtn = 1; }
    } else {
      if (mv[m].direction == 0) { mv[m].direction = mv[m].olddirection; }
    }
  }
  return rtn;
}
fn EV_DoCeiling(tag: i32, ctype: i32) -> i32 {
  if (ctype >= 3) { ceilings_pause(tag, false); }
  var rtn = 0;
  var s = -1;
  loop { if (wd(60533)) { break; }
    s = find_sector_from_tag(tag, s);
    if (s < 0) { break; }
    if (sectors[s].specialdata != 0) { continue; }
    rtn = 1;
    let m = new_sector_mover(TK_CEILING, s);
    attach(s, m);
    mv[m].mtype = ctype; mv[m].speed = FRACUNIT; mv[m].direction = -1;
    if (ctype >= 3) { mv[m].crush = 1; mv[m].topheight = sectors[s].ceilingheight; }
    if (ctype == 4) { mv[m].speed = 2 * FRACUNIT; }
    if (ctype == 0) { mv[m].bottomheight = sectors[s].floorheight; }
    else if (ctype != 1) { mv[m].bottomheight = sectors[s].floorheight + 8 * FRACUNIT; }
    if (ctype == 1) { mv[m].topheight = find_highest_ceiling(s); mv[m].direction = 1; }
    mv[m].tag = sectors[s].tag;
    add_active_ceiling(m);
  }
  return rtn;
}
fn ceiling_after(m: i32, dir: i32, res: i32) {
  let s = mv[m].sector; let t = mv[m].mtype;
  if ((G.leveltime & 7) == 0 && t != 5) { S_StartSectorSound(s, SFX_STNMOV); }
  if (dir == 1) {
    if (res == MS_ARRIVED) {
      if (t == 1) { remove_active_ceiling(m); }
      else if (t == 5) { S_StartSectorSound(s, SFX_PSTOP); mv[m].direction = -1; }
      else if (t == 3 || t == 4) { mv[m].direction = -1; }
    }
  } else {
    if (res == MS_ARRIVED) {
      if (t == 5) { S_StartSectorSound(s, SFX_PSTOP); }
      if (t == 5 || t == 3) { mv[m].speed = FRACUNIT; }
      if (t == 5 || t == 3 || t == 4) { mv[m].direction = 1; }
      if (t == 0 || t == 2) { remove_active_ceiling(m); }
    } else if (res == MS_BLOCKED) {
      if (t == 5 || t == 3 || t == 2) { mv[m].speed = FRACUNIT / 8; }
    }
  }
}

// ---------------------------------------------------------------- lifts (§8)
const PL_UP: i32 = 0;
const PL_DOWN: i32 = 1;
const PL_WAIT: i32 = 2;
const PL_STASIS: i32 = 3;
fn plats_stop(tag: i32) {
  for (var i = 0; i < 30; i++) {
    let c = G.activeplats[i];
    if (c == 0) { continue; }
    let m = c - 1;
    if (mv[m].status != PL_STASIS && mv[m].tag == tag) { mv[m].oldstatus = mv[m].status; mv[m].status = PL_STASIS; }
  }
}
fn plats_resume(tag: i32) {
  for (var i = 0; i < 30; i++) {
    let c = G.activeplats[i];
    if (c == 0) { continue; }
    let m = c - 1;
    if (mv[m].tag == tag && mv[m].status == PL_STASIS) { mv[m].status = mv[m].oldstatus; }
  }
}
fn remove_active_plat(m: i32) {
  for (var i = 0; i < 30; i++) {
    if (G.activeplats[i] == m + 1) { mover_end(m); G.activeplats[i] = 0; return; }
  }
  fatal_error_code(8009);
}
// type: 0 perpetual, 1 down-wait-up, 2 raise by amount and change, 3 raise to next and change, 4 fast down-wait-up
fn EV_DoPlat(line: i32, tag: i32, ptype: i32, amount: i32) -> i32 {
  if (ptype == 0) { plats_resume(tag); }
  var rtn = 0;
  var s = -1;
  loop { if (wd(60604)) { break; }
    s = find_sector_from_tag(tag, s);
    if (s < 0) { break; }
    if (sectors[s].specialdata != 0) { continue; }
    rtn = 1;
    let m = new_sector_mover(TK_PLAT, s);
    attach(s, m);
    mv[m].mtype = ptype; mv[m].tag = tag;
    let fh = sectors[s].floorheight;
    if (ptype == 2 || ptype == 3) {
      mv[m].speed = FRACUNIT / 2;
      if (line >= 0) { sectors[s].floorpic = sectors[sides[lines[line].side0].sector].floorpic; }
      if (ptype == 3) { mv[m].high = find_next_highest_floor(s, fh); sectors[s].special = 0; }
      else { mv[m].high = fh + amount * FRACUNIT; }
      mv[m].topwait = 0; mv[m].status = PL_UP;
      S_StartSectorSound(s, SFX_STNMOV);
    } else if (ptype == 1 || ptype == 4) {
      mv[m].speed = select(4 * FRACUNIT, 8 * FRACUNIT, ptype == 4);
      var low = find_lowest_floor(s);
      if (low > fh) { low = fh; }
      mv[m].low = low; mv[m].high = fh;
      mv[m].topwait = 105; mv[m].status = PL_DOWN;
      S_StartSectorSound(s, SFX_PSTART);
    } else {
      mv[m].speed = FRACUNIT;
      var low = find_lowest_floor(s);
      if (low > fh) { low = fh; }
      mv[m].low = low;
      var high = find_highest_floor(s);
      if (high < fh) { high = fh; }
      mv[m].high = high;
      mv[m].topwait = 105;
      mv[m].status = P_Random() & 1;
      S_StartSectorSound(s, SFX_PSTART);
    }
    var placed = false;
    for (var i = 0; i < 30; i++) { if (G.activeplats[i] == 0) { G.activeplats[i] = m + 1; placed = true; break; } }
    if (!placed) { fatal_error_code(8003); }
  }
  return rtn;
}
fn plat_after(m: i32, st: i32, res: i32) {
  let s = mv[m].sector; let t = mv[m].mtype;
  if (st == PL_UP) {
    if ((t == 2 || t == 3) && (G.leveltime & 7) == 0) { S_StartSectorSound(s, SFX_STNMOV); }
    if (res == MS_BLOCKED && mv[m].crush == 0) {
      mv[m].count = mv[m].topwait; mv[m].status = PL_DOWN; S_StartSectorSound(s, SFX_PSTART);
    } else if (res == MS_ARRIVED) {
      mv[m].count = mv[m].topwait; mv[m].status = PL_WAIT; S_StartSectorSound(s, SFX_PSTOP);
      if (t == 1 || t == 4 || t == 2 || (t == 3 && G.gameversion != EXE_1_2)) { remove_active_plat(m); }
    }
  } else {
    if (res == MS_ARRIVED) { mv[m].count = mv[m].topwait; mv[m].status = PL_WAIT; S_StartSectorSound(s, SFX_PSTOP); }
  }
}
fn plat_wait(m: i32) {
  mv[m].count = mv[m].count - 1;
  if (mv[m].count != 0) { return; }
  let s = mv[m].sector;
  if (sectors[s].floorheight == mv[m].low) { mv[m].status = PL_UP; } else { mv[m].status = PL_DOWN; }
  S_StartSectorSound(s, SFX_PSTART);
}

// ---------------------------------------------------------------- switches (§10)
fn P_InitSwitchList() {
  var episode = 1;
  if (G.gamemode == GM_REGISTERED || G.gamemode == GM_RETAIL) { episode = 2; }
  else if (G.gamemode == GM_COMMERCIAL) { episode = 3; }
  var n = 0;
  for (var i = 0; i < NUMSWITCHES; i++) {
    let b = T_SWITCH + i * 5;
    if (D[b + 4] <= episode) {
      G.switchlist[n] = R_TextureNumForName(bitcast<u32>(D[b]), bitcast<u32>(D[b + 1]));
      G.switchlist[n + 1] = R_TextureNumForName(bitcast<u32>(D[b + 2]), bitcast<u32>(D[b + 3]));
      n = n + 2;
    }
  }
  G.numswitches = n / 2;
}
fn start_button(line: i32, where_: i32, tex: i32, time: i32) {
  for (var i = 0; i < 16; i++) { if (G.buttonlist[i].w != 0 && G.buttonlist[i].x == line) { return; } }
  for (var i = 0; i < 16; i++) {
    if (G.buttonlist[i].w == 0) {
      G.buttonlist[i] = vec4<i32>(line, where_, tex, time);
      G.button_sorg[i] = lines[line].frontsector;
      return;
    }
  }
  fatal_error_code(8004);
}
fn P_ChangeSwitchTexture(line: i32, useagain: bool) {
  if (!useagain) { lines[line].special = 0; }
  let sd = lines[line].side0;
  let tt = sides[sd].toptexture; let mt = sides[sd].midtexture; let bt = sides[sd].bottomtexture;
  for (var i = 0; i < G.numswitches * 2; i++) {
    let sw = G.switchlist[i];
    var where_ = -1;
    if (sw == tt) { where_ = 0; } else if (sw == mt) { where_ = 1; } else if (sw == bt) { where_ = 2; }
    if (where_ < 0) { continue; }
    // sound from the sector stored in the first returning place (ch13 rule 29 / §10)
    if (G.buttonlist[0].w != 0) { S_StartSectorSound(G.button_sorg[0], SFX_SWTCHN); }
    else { S_StartSound(-1, SFX_SWTCHN); }
    let other = G.switchlist[i ^ 1];
    if (where_ == 0) { sides[sd].toptexture = other; }
    else if (where_ == 1) { sides[sd].midtexture = other; }
    else { sides[sd].bottomtexture = other; }
    if (useagain) { start_button(line, where_, sw, 35); }
    return;
  }
}

// ---------------------------------------------------------------- line specials (§1, §2)
// action code: category | type << 8 | repeat << 16 | extra << 20
const AC_DOOR: i32 = 1;
const AC_LOCKDOOR: i32 = 2;   // extra: key color
const AC_VDOOR: i32 = 3;
const AC_FLOOR: i32 = 4;
const AC_STAIRS: i32 = 5;
const AC_DONUT: i32 = 6;
const AC_CEIL: i32 = 7;
const AC_CEILSTOP: i32 = 8;
const AC_PLAT: i32 = 9;       // extra: amount
const AC_PLATSTOP: i32 = 10;
const AC_LIGHT: i32 = 11;     // type: light value (0 = brightest neighbor)
const AC_LIGHTDARK: i32 = 12;
const AC_STROBE: i32 = 13;
const AC_EXIT: i32 = 14;
const AC_SECRETEXIT: i32 = 15;
const AC_TELEPORT: i32 = 16;
fn ac(cat: i32, t: i32, rep: i32) -> i32 { return cat | (t << 8u) | (rep << 16u); }
fn cross_action(sp: i32) -> i32 {
  switch (sp) {
    case 4: { return ac(AC_DOOR, 0, 0); } case 90: { return ac(AC_DOOR, 0, 1); }
    case 16: { return ac(AC_DOOR, 1, 0); } case 76: { return ac(AC_DOOR, 1, 1); }
    case 3: { return ac(AC_DOOR, 2, 0); } case 75: { return ac(AC_DOOR, 2, 1); }
    case 2: { return ac(AC_DOOR, 3, 0); } case 86: { return ac(AC_DOOR, 3, 1); }
    case 108: { return ac(AC_DOOR, 5, 0); } case 105: { return ac(AC_DOOR, 5, 1); }
    case 109: { return ac(AC_DOOR, 6, 0); } case 106: { return ac(AC_DOOR, 6, 1); }
    case 110: { return ac(AC_DOOR, 7, 0); } case 107: { return ac(AC_DOOR, 7, 1); }
    case 19: { return ac(AC_FLOOR, 0, 0); } case 83: { return ac(AC_FLOOR, 0, 1); }
    case 38: { return ac(AC_FLOOR, 1, 0); } case 82: { return ac(AC_FLOOR, 1, 1); }
    case 36: { return ac(AC_FLOOR, 2, 0); } case 98: { return ac(AC_FLOOR, 2, 1); }
    case 5: { return ac(AC_FLOOR, 3, 0); } case 91: { return ac(AC_FLOOR, 3, 1); }
    case 56: { return ac(AC_FLOOR, 9, 0); } case 94: { return ac(AC_FLOOR, 9, 1); }
    case 119: { return ac(AC_FLOOR, 4, 0); } case 128: { return ac(AC_FLOOR, 4, 1); }
    case 130: { return ac(AC_FLOOR, 10, 0); } case 129: { return ac(AC_FLOOR, 10, 1); }
    case 58: { return ac(AC_FLOOR, 7, 0); } case 92: { return ac(AC_FLOOR, 7, 1); }
    case 59: { return ac(AC_FLOOR, 8, 0); } case 93: { return ac(AC_FLOOR, 8, 1); }
    case 30: { return ac(AC_FLOOR, 5, 0); } case 96: { return ac(AC_FLOOR, 5, 1); }
    case 37: { return ac(AC_FLOOR, 6, 0); } case 84: { return ac(AC_FLOOR, 6, 1); }
    case 8: { return ac(AC_STAIRS, 0, 0); } case 100: { return ac(AC_STAIRS, 1, 0); }
    case 40: { return ac(AC_CEIL, 1, 0); }
    case 44: { return ac(AC_CEIL, 2, 0); } case 72: { return ac(AC_CEIL, 2, 1); }
    case 25: { return ac(AC_CEIL, 3, 0); } case 73: { return ac(AC_CEIL, 3, 1); }
    case 6: { return ac(AC_CEIL, 4, 0); } case 77: { return ac(AC_CEIL, 4, 1); }
    case 141: { return ac(AC_CEIL, 5, 0); }
    case 57: { return ac(AC_CEILSTOP, 0, 0); } case 74: { return ac(AC_CEILSTOP, 0, 1); }
    case 10: { return ac(AC_PLAT, 1, 0); } case 88: { return ac(AC_PLAT, 1, 1); }
    case 121: { return ac(AC_PLAT, 4, 0); } case 120: { return ac(AC_PLAT, 4, 1); }
    case 53: { return ac(AC_PLAT, 0, 0); } case 87: { return ac(AC_PLAT, 0, 1); }
    case 22: { return ac(AC_PLAT, 3, 0); } case 95: { return ac(AC_PLAT, 3, 1); }
    case 54: { return ac(AC_PLATSTOP, 0, 0); } case 89: { return ac(AC_PLATSTOP, 0, 1); }
    case 12: { return ac(AC_LIGHT, 0, 0); } case 80: { return ac(AC_LIGHT, 0, 1); }
    case 13: { return ac(AC_LIGHT, 255, 0); } case 81: { return ac(AC_LIGHT, 255, 1); }
    case 35: { return ac(AC_LIGHT, 35, 0); } case 79: { return ac(AC_LIGHT, 35, 1); }
    case 104: { return ac(AC_LIGHTDARK, 0, 0); }
    case 17: { return ac(AC_STROBE, 0, 0); }
    case 52: { return ac(AC_EXIT, 0, 1); }
    case 124: { return ac(AC_SECRETEXIT, 0, 1); }
    case 39, 125: { return ac(AC_TELEPORT, 0, 0); }
    case 97, 126: { return ac(AC_TELEPORT, 0, 1); }
    default: { return 0; }
  }
}
fn use_action(sp: i32) -> i32 {
  switch (sp) {
    case 1, 26, 27, 28, 31, 32, 33, 34, 117, 118: { return ac(AC_VDOOR, 0, 1); }
    case 29: { return ac(AC_DOOR, 0, 0); } case 63: { return ac(AC_DOOR, 0, 1); }
    case 50: { return ac(AC_DOOR, 2, 0); } case 42: { return ac(AC_DOOR, 2, 1); }
    case 103: { return ac(AC_DOOR, 3, 0); } case 61: { return ac(AC_DOOR, 3, 1); }
    case 111: { return ac(AC_DOOR, 5, 0); } case 114: { return ac(AC_DOOR, 5, 1); }
    case 112: { return ac(AC_DOOR, 6, 0); } case 115: { return ac(AC_DOOR, 6, 1); }
    case 113: { return ac(AC_DOOR, 7, 0); } case 116: { return ac(AC_DOOR, 7, 1); }
    case 133: { return ac(AC_LOCKDOOR, 6, 0) | (0 << 20u); } case 99: { return ac(AC_LOCKDOOR, 6, 1) | (0 << 20u); }
    case 135: { return ac(AC_LOCKDOOR, 6, 0) | (2 << 20u); } case 134: { return ac(AC_LOCKDOOR, 6, 1) | (2 << 20u); }
    case 137: { return ac(AC_LOCKDOOR, 6, 0) | (1 << 20u); } case 136: { return ac(AC_LOCKDOOR, 6, 1) | (1 << 20u); }
    case 102: { return ac(AC_FLOOR, 0, 0); } case 45: { return ac(AC_FLOOR, 0, 1); }
    case 23: { return ac(AC_FLOOR, 1, 0); } case 60: { return ac(AC_FLOOR, 1, 1); }
    case 71: { return ac(AC_FLOOR, 2, 0); } case 70: { return ac(AC_FLOOR, 2, 1); }
    case 101: { return ac(AC_FLOOR, 3, 0); } case 64: { return ac(AC_FLOOR, 3, 1); }
    case 55: { return ac(AC_FLOOR, 9, 0); } case 65: { return ac(AC_FLOOR, 9, 1); }
    case 18: { return ac(AC_FLOOR, 4, 0); } case 69: { return ac(AC_FLOOR, 4, 1); }
    case 131: { return ac(AC_FLOOR, 10, 0); } case 132: { return ac(AC_FLOOR, 10, 1); }
    case 140: { return ac(AC_FLOOR, 12, 0); }
    case 7: { return ac(AC_STAIRS, 0, 0); } case 127: { return ac(AC_STAIRS, 1, 0); }
    case 9: { return ac(AC_DONUT, 0, 0); }
    case 41: { return ac(AC_CEIL, 0, 0); } case 43: { return ac(AC_CEIL, 0, 1); }
    case 49: { return ac(AC_CEIL, 3, 0); }
    case 21: { return ac(AC_PLAT, 1, 0); } case 62: { return ac(AC_PLAT, 1, 1); }
    case 122: { return ac(AC_PLAT, 4, 0); } case 123: { return ac(AC_PLAT, 4, 1); }
    case 20: { return ac(AC_PLAT, 3, 0); } case 68: { return ac(AC_PLAT, 3, 1); }
    case 15: { return ac(AC_PLAT, 2, 0) | (24 << 20u); } case 66: { return ac(AC_PLAT, 2, 1) | (24 << 20u); }
    case 14: { return ac(AC_PLAT, 2, 0) | (32 << 20u); } case 67: { return ac(AC_PLAT, 2, 1) | (32 << 20u); }
    case 138: { return ac(AC_LIGHT, 255, 1); } case 139: { return ac(AC_LIGHT, 35, 1); }
    case 11: { return ac(AC_EXIT, 0, 0); } case 51: { return ac(AC_SECRETEXIT, 0, 0); }
    default: { return 0; }
  }
}
fn shoot_action(sp: i32) -> i32 {
  switch (sp) {
    case 24: { return ac(AC_FLOOR, 3, 0); }
    case 46: { return ac(AC_DOOR, 3, 1); }
    case 47: { return ac(AC_PLAT, 3, 0); }
    default: { return 0; }
  }
}
fn is_blocked_missile(t: i32) -> bool {
  return t == MT_ROCKET || t == MT_PLASMA_SHOT || t == MT_BFG_SHOT || t == MT_IMP_SHOT || t == MT_CACODEMON_SHOT || t == MT_BARON_SHOT;
}
// the one place where line effects happen. mode 0 cross (returns 1 if a teleport must follow),
// 1 use (returns 1 for success), 2 shoot (returns 0)
fn P_LineSpecial(line: i32, thing: i32, side: i32, mode: i32) -> i32 {
  let sp = lines[line].special;
  let tag = lines[line].tag;
  let isplayer = mo[thing].player != -1;
  var code = 0;
  var result = 0;
  if (mode == 0) {
    if (G.gameversion == EXE_1_2 && sp > 98 && sp != 104) { return 0; }
    if (!isplayer) {
      if (G.gameversion != EXE_1_2 && is_blocked_missile(mo[thing].mtype)) { return 0; }
      if (!(sp == 39 || sp == 97 || sp == 125 || sp == 126 || sp == 4 || sp == 10 || sp == 88)) { return 0; }
    } else if (sp == 125 || sp == 126) { return 0; }
    code = cross_action(sp);
  } else if (mode == 1) {
    if (side != 0 && sp != 124) { return 0; }
    if (!isplayer) {
      if ((lines[line].flags & ML_SECRET) != 0) { return 0; }
      if (!(sp == 1 || sp == 32 || sp == 33 || sp == 34)) { return 0; }
    }
    result = 1;
    if (side != 0) { return 1; }
    code = use_action(sp);
  } else {
    if (!isplayer && sp != 46) { return 0; }
    code = shoot_action(sp);
  }
  if (code == 0) { return result; }
  let cat = code & 255; let typ = (code >> 8u) & 255; let rep = (code >> 16u) & 15; let extra = code >> 20u;
  var started = 0;
  switch (cat) {
    case AC_DOOR, AC_LOCKDOOR: {
      if (cat == AC_LOCKDOOR && !check_key(thing, extra, false)) { started = 0; }
      else { started = EV_DoDoor(tag, typ); }
    }
    case AC_VDOOR: { EV_VerticalDoor(line, thing); }
    case AC_FLOOR: { started = EV_DoFloor(line, tag, typ); }
    case AC_STAIRS: { started = EV_BuildStairs(tag, typ); }
    case AC_DONUT: { started = EV_DoDonut(tag); }
    case AC_CEIL: { started = EV_DoCeiling(tag, typ); }
    case AC_CEILSTOP: { started = ceilings_pause(tag, true); }
    case AC_PLAT: { started = EV_DoPlat(line, tag, typ, extra); }
    case AC_PLATSTOP: { plats_stop(tag); started = 1; }
    case AC_LIGHT: { started = ev_light(tag, 0, typ); }
    case AC_LIGHTDARK: { started = ev_light(tag, 1, 0); }
    case AC_STROBE: { started = ev_light(tag, 2, 0); }
    case AC_EXIT, AC_SECRETEXIT: { started = 1; }
    case AC_TELEPORT: { result = 1; }
    default: { }
  }
  if (mode == 0) {
    if (rep == 0) { lines[line].special = 0; }
  } else if (cat != AC_VDOOR) {
    // switches change only if something started; exits, 138, 139 and shot lines always change
    if (started != 0 || mode == 2 || cat == AC_EXIT || cat == AC_SECRETEXIT || cat == AC_LIGHT) {
      P_ChangeSwitchTexture(line, rep != 0);
    }
  }
  if (cat == AC_EXIT) { G_ExitLevel(); }
  if (cat == AC_SECRETEXIT) { G_SecretExitLevel(); }
  return result;
}
// shot lines are queued during the traversal and run before the damage (P_LineAttack)
fn P_ShootSpecialLine(thing: i32, line: i32) {
  let sp = lines[line].special;
  if (sp != 24 && sp != 46 && sp != 47) { return; }
  let n = G.shootspec_n;
  if (n < 32) { G.shootspec[n] = line; G.shootspec_n = n + 1; }
}

// ---------------------------------------------------------------- per-tic specials (§11) and level start (§12)
fn P_InitPicAnims() {
  var n = 0;
  for (var i = 0; i < NUMANIMDEFS; i++) {
    let b = T_ANIM + i * 6;
    let istex = D[b];
    let s0 = bitcast<u32>(D[b + 1]); let s1 = bitcast<u32>(D[b + 2]);
    let e0 = bitcast<u32>(D[b + 3]); let e1 = bitcast<u32>(D[b + 4]);
    var basepic: i32; var picnum: i32;
    if (istex != 0) {
      if (R_CheckTextureNumForName(s0, s1) == -1) { continue; }
      picnum = R_TextureNumForName(e0, e1);
      basepic = R_TextureNumForName(s0, s1);
    } else {
      if (W_CheckNumForName(s0, s1) == -1) { continue; }
      picnum = R_FlatNumForName(e0, e1);
      basepic = R_FlatNumForName(s0, s1);
    }
    let numpics = picnum - basepic + 1;
    if (numpics < 2) { fatal_error_code(8007); return; }
    if (n >= 32) { break; }
    G.anims[n] = vec4<i32>(istex, picnum, basepic, numpics);
    G.anim_speed[n] = D[b + 5];
    n = n + 1;
  }
  G.numanims = n;
  G.anim_valid = 0;
}
fn P_UpdateSpecials() {
  if (G.levelTimer != 0) {
    G.levelTimeCount = G.levelTimeCount - 1;
    if (G.levelTimeCount == 0) { G_ExitLevel(); }
  }
  for (var k = 0; k < G.numanims; k++) { G.anim_t[k] = G.leveltime / G.anim_speed[k]; }
  G.anim_valid = 1;
  for (var i = 0; i < G.numlinespecials; i++) {
    let l = G.linespeciallist[i];
    if (lines[l].special == 48) { sides[lines[l].side0].textureoffset = sides[lines[l].side0].textureoffset + FRACUNIT; }
  }
  for (var i = 0; i < 16; i++) {
    let b = G.buttonlist[i];
    if (b.w == 0) { continue; }
    let t = b.w - 1;
    G.buttonlist[i].w = t;
    if (t != 0) { continue; }
    let sd = lines[b.x].side0;
    if (b.y == 0) { sides[sd].toptexture = b.z; }
    else if (b.y == 1) { sides[sd].midtexture = b.z; }
    else { sides[sd].bottomtexture = b.z; }
    // the return sound's position is read from the button record itself (ch13 rule 29)
    var x = 0;
    if (i < 15) { x = G.buttonlist[i + 1].w; }
    snd_push(SR_START, SFX_SWTCHN, ORG_BUTTON + i, x, 0);
    G.buttonlist[i] = vec4<i32>(0, 0, 0, 0);
    G.button_sorg[i] = 0;
  }
}
// picture shown for texture t / flat f this tic (used by the renderer)
fn anim_pic(istex: i32, pic: i32) -> i32 {
  if (G.anim_valid == 0) { return pic; }
  for (var k = 0; k < G.numanims; k++) {
    let a = G.anims[k];
    if (a.x == istex && pic >= a.z && pic < a.z + a.w) { return a.z + (G.anim_t[k] + pic) % a.w; }
  }
  return pic;
}
fn P_SpawnSpecials() {
  G.levelTimer = 0;
  let timelimit = io.args[11];
  if (G.deathmatch != 0 && timelimit > 0) { G.levelTimer = 1; G.levelTimeCount = timelimit * 60 * 35; }
  for (var s = 0; s < G.numsectors; s++) {
    let sp = sectors[s].special;
    if (sp == 0) { continue; }
    switch (sp) {
      case 1: { spawn_light_flash(s); }
      case 2: { spawn_strobe(s, 15, false); }
      case 3: { spawn_strobe(s, 35, false); }
      case 4: { spawn_strobe(s, 15, false); sectors[s].special = 4; }
      case 8: { spawn_glow(s); }
      case 9: { G.totalsecret = G.totalsecret + 1; }
      case 10: { spawn_door_close30(s); }
      case 12: { spawn_strobe(s, 35, true); }
      case 13: { spawn_strobe(s, 15, true); }
      case 14: { spawn_door_raise5(s); }
      case 17: { if (G.gameversion != EXE_1_2) { spawn_fire(s); } }
      default: { }
    }
  }
  G.numlinespecials = 0;
  for (var l = 0; l < G.numlines; l++) {
    if (lines[l].special == 48) {
      if (G.numlinespecials >= 64) { fatal_error_code(8005); break; }
      G.linespeciallist[G.numlinespecials] = l;
      G.numlinespecials = G.numlinespecials + 1;
    }
  }
  for (var i = 0; i < 30; i++) { G.activeceilings[i] = 0; G.activeplats[i] = 0; }
  for (var i = 0; i < 16; i++) { G.buttonlist[i] = vec4<i32>(0, 0, 0, 0); G.button_sorg[i] = 0; }
  G.shootspec_n = 0;
}

// ---------------------------------------------------------------- machine procedures
fn p_moverthink() {
  enter(2);
  let m = ar[0];
  SL(0, m);
  if (mv[m].removed != 0) { mret(0); return; }
  let k = mv[m].kind;
  let s = mv[m].sector;
  if (k == TK_DOOR) {
    let d = mv[m].direction;
    SL(1, d);
    if (d == -1) { a6(s, mv[m].speed, sectors[s].floorheight, 0, 1, -1); mcall(L_MOVEPLANE, L_MT_DOOR); return; }
    if (d == 1) { a6(s, mv[m].speed, mv[m].topheight, 0, 1, 1); mcall(L_MOVEPLANE, L_MT_DOOR); return; }
    if (d == 0 || d == 2) { door_wait(m); }
    mret(0); return;
  }
  if (k == TK_FLOOR) {
    a6(s, mv[m].speed, mv[m].topheight, mv[m].crush, 0, mv[m].direction); mcall(L_MOVEPLANE, L_MT_FLOOR); return;
  }
  if (k == TK_CEILING) {
    let d = mv[m].direction;
    SL(1, d);
    if (d == 1) { a6(s, mv[m].speed, mv[m].topheight, 0, 1, 1); mcall(L_MOVEPLANE, L_MT_CEIL); return; }
    if (d == -1) { a6(s, mv[m].speed, mv[m].bottomheight, mv[m].crush, 1, -1); mcall(L_MOVEPLANE, L_MT_CEIL); return; }
    mret(0); return;
  }
  if (k == TK_PLAT) {
    let st = mv[m].status;
    SL(1, st);
    if (st == PL_UP) { a6(s, mv[m].speed, mv[m].high, mv[m].crush, 0, 1); mcall(L_MOVEPLANE, L_MT_PLAT); return; }
    if (st == PL_DOWN) { a6(s, mv[m].speed, mv[m].low, 0, 0, -1); mcall(L_MOVEPLANE, L_MT_PLAT); return; }
    if (st == PL_WAIT) { plat_wait(m); }
    mret(0); return;
  }
  if (k >= TK_FLASH) { light_think(m); }
  mret(0);
}
fn p_mt_door() { door_after(L(0), L(1), rv); mret(0); }
fn p_mt_floor() { floor_after(L(0), rv); mret(0); }
fn p_mt_ceil() { ceiling_after(L(0), L(1), rv); mret(0); }
fn p_mt_plat() { plat_after(L(0), L(1), rv); mret(0); }
fn p_linespecial() { mret(P_LineSpecial(ar[0], ar[1], ar[2], ar[3])); }
fn p_shootspecials() {
  enter(1); SL(0, 0);
  pc = L_SHOOTSPECIALS_1;
}
fn p_shootspecials_1() {
  let i = L(0);
  if (i >= G.shootspec_n) { G.shootspec_n = 0; mret(0); return; }
  SL(0, i + 1);
  // the return label re-enters this segment's loop
  a4(G.shootspec[i], G.shootthing, 0, 2);
  mcall(L_LINESPECIAL, L_SHOOTSPECIALS_1);
}
// P_PlayerInSpecialSector (§3.2)
fn p_inspecial() {
  enter(1);
  let p = ar[0];
  SL(0, p);
  let m = G.players[p].mo;
  let s = sector_of(m);
  let sp = sectors[s].special;
  if (sp == 0 || mo[m].z != sectors[s].floorheight) { mret(0); return; }
  let tick = (G.leveltime & 31) == 0;
  switch (sp) {
    case 5, 7: {
      if (G.players[p].powers[pw_ironfeet] == 0 && tick) {
        a4(m, -1, -1, select(5, 10, sp == 5)); mcall(L_DAMAGE, L_RET0); return;
      }
    }
    case 4, 16: {
      var hurt = G.players[p].powers[pw_ironfeet] == 0;
      if (!hurt) { hurt = P_Random() < 5; }
      if (hurt && tick) { a4(m, -1, -1, 20); mcall(L_DAMAGE, L_RET0); return; }
    }
    case 9: {
      G.players[p].secretcount = G.players[p].secretcount + 1;
      sectors[s].special = 0;
    }
    case 11: {
      G.players[p].cheats = G.players[p].cheats & ~CF_GODMODE;
      if (tick) { a4(m, -1, -1, 20); mcall(L_DAMAGE, L_INSPECIAL_1); return; }
      pc = L_INSPECIAL_1; return;
    }
    default: { fatal_error_code(8001); }
  }
  mret(0);
}
fn p_inspecial_1() {
  if (G.players[L(0)].health <= 10) { G_ExitLevel(); }
  mret(0);
}

fn dispatch_b(p: i32) {
  switch (p) {
    case L_MOVERTHINK: { p_moverthink(); }
    case L_MT_DOOR: { p_mt_door(); }
    case L_MT_FLOOR: { p_mt_floor(); }
    case L_MT_CEIL: { p_mt_ceil(); }
    case L_MT_PLAT: { p_mt_plat(); }
    case L_LINESPECIAL: { p_linespecial(); }
    case L_SHOOTSPECIALS: { p_shootspecials(); }
    case L_SHOOTSPECIALS_1: { p_shootspecials_1(); }
    case L_INSPECIAL: { p_inspecial(); }
    case L_INSPECIAL_1: { p_inspecial_1(); }
    default: { fatal_error_code(9000); }
  }
}
