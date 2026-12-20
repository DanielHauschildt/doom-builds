// sim_spec.wgsl — line specials, doors, floors, stairs, ceilings, lifts, lights, teleports, switches,
// animations and scrolling walls (spec 08). GPLv2.

const FLOORSPEED: i32 = 65536;
const CEILSPEED: i32 = 65536;
const VDOORSPEED: i32 = 131072;
const VDOORWAIT: i32 = 150;
const PLATSPEED: i32 = 65536;
// MovePlane results
const RES_OK: i32 = 0;
const RES_CRUSHED: i32 = 1;
const RES_PASTDEST: i32 = 2;
const F_SPECIAL: i32 = 44;

fn secsnd(s: i32, sfx: i32) { s_start(SO_SECTOR + s, sfx); }
fn mover_end(m: i32) { gs.sectors[gs.movers[m].sector].specialdata = -1; mover_remove(m); }
fn texheight(t: i32) -> i32 { return tab[hdr(H_TEXTURES) + 8 * t + 1] << 16u; }
fn line_front_sector(l: i32) -> i32 { return gs.sides[gs.lines[l].side0].sector; }

// sector iteration by tag (P_FindSectorFromLineTag)
fn next_tagged(tag: i32, start: i32) -> i32 { return find_sector_from_tag(tag, start); }

// ---------------------------------------------------------------- doors (spec 08 §5)
fn ev_do_door(line: i32, tag: i32, ty: i32) -> bool {
  var rtn = false;
  var s = -1;
  for (var k = 0; k < MAXSECTORS; k++) {
    s = next_tagged(tag, s);
    if (s < 0) { break; }
    if (gs.sectors[s].specialdata >= 0) { continue; }
    rtn = true;
    let d = mover_alloc(TK_DOOR);
    gs.sectors[s].specialdata = d;
    gs.movers[d].sector = s; gs.movers[d].mtype = ty; gs.movers[d].wait = VDOORWAIT; gs.movers[d].speed = VDOORSPEED;
    switch (ty) {
      case 7: {
        gs.movers[d].high = find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
        gs.movers[d].direction = -1; gs.movers[d].speed = VDOORSPEED * 4; secsnd(s, SFX_BDCLS);
      }
      case 2: { gs.movers[d].high = find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT; gs.movers[d].direction = -1; secsnd(s, SFX_DORCLS); }
      case 1: { gs.movers[d].high = gs.sectors[s].ceilh; gs.movers[d].direction = -1; secsnd(s, SFX_DORCLS); }
      case 5, 6: {
        gs.movers[d].direction = 1; gs.movers[d].high = find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
        gs.movers[d].speed = VDOORSPEED * 4;
        if (gs.movers[d].high != gs.sectors[s].ceilh) { secsnd(s, SFX_BDOPN); }
      }
      case 0, 3: {
        gs.movers[d].direction = 1; gs.movers[d].high = find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
        if (gs.movers[d].high != gs.sectors[s].ceilh) { secsnd(s, SFX_DOROPN); }
      }
      default: {}
    }
  }
  return rtn;
}
fn has_key(p: i32, a: i32, b: i32) -> bool { return gs.players[p].cards[a] != 0 || gs.players[p].cards[b] != 0; }
fn ev_do_locked_door(line: i32, ty: i32, thing: i32) -> bool {
  let p = gs.mobjs[thing].player;
  if (p < 0) { return false; }
  switch (gs.lines[line].special) {
    case 99, 133: { if (!has_key(p, 0, 3)) { gs.players[p].message = TXTP_PD_BLUEO; s_start(-1, SFX_OOF); return false; } }
    case 134, 135: { if (!has_key(p, 2, 5)) { gs.players[p].message = TXTP_PD_REDO; s_start(-1, SFX_OOF); return false; } }
    case 136, 137: { if (!has_key(p, 1, 4)) { gs.players[p].message = TXTP_PD_YELLOWO; s_start(-1, SFX_OOF); return false; } }
    default: {}
  }
  return ev_do_door(line, gs.lines[line].tag, ty);
}
// the value that sits where a door keeps its direction (spec 08 §5.4)
fn dirfield_get(m: i32) -> i32 {
  switch (gs.movers[m].kind) {
    case TK_DOOR: { return gs.movers[m].direction; }
    case TK_PLAT: { return gs.movers[m].wait; }
    case TK_CEILING: { return gs.movers[m].speed; }
    case TK_FLOOR: { return gs.movers[m].newspecial; }
    default: { return gs.movers[m].direction; }
  }
}
fn dirfield_set(m: i32, v: i32) {
  switch (gs.movers[m].kind) {
    case TK_DOOR: { gs.movers[m].direction = v; }
    case TK_PLAT: { gs.movers[m].wait = v; }
    case TK_CEILING: { gs.movers[m].speed = v; }
    case TK_FLOOR: { gs.movers[m].newspecial = v; }
    default: { gs.movers[m].direction = v; }
  }
}
fn ev_vertical_door(line: i32, thing: i32) {
  let p = gs.mobjs[thing].player;
  let sp_ = gs.lines[line].special;
  switch (sp_) {
    case 26, 32: { if (p < 0) { return; } if (!has_key(p, 0, 3)) { gs.players[p].message = TXTP_PD_BLUEK; s_start(-1, SFX_OOF); return; } }
    case 27, 34: { if (p < 0) { return; } if (!has_key(p, 1, 4)) { gs.players[p].message = TXTP_PD_YELLOWK; s_start(-1, SFX_OOF); return; } }
    case 28, 33: { if (p < 0) { return; } if (!has_key(p, 2, 5)) { gs.players[p].message = TXTP_PD_REDK; s_start(-1, SFX_OOF); return; } }
    default: {}
  }
  if (gs.lines[line].side1 == -1) { fatal(250, line, 0); return; }
  let s = gs.sides[gs.lines[line].side1].sector;
  let sd = gs.sectors[s].specialdata;
  if (sd >= 0) {
    if (sp_ == 1 || sp_ == 26 || sp_ == 27 || sp_ == 28 || sp_ == 117) {
      if (dirfield_get(sd) == -1) { dirfield_set(sd, 1); }
      else {
        if (p < 0) { return; }
        dirfield_set(sd, -1);
      }
      return;
    }
  }
  if (sp_ == 117 || sp_ == 118) { secsnd(s, SFX_BDOPN); } else { secsnd(s, SFX_DOROPN); }
  let d = mover_alloc(TK_DOOR);
  gs.sectors[s].specialdata = d;
  gs.movers[d].sector = s; gs.movers[d].direction = 1; gs.movers[d].speed = VDOORSPEED; gs.movers[d].wait = VDOORWAIT;
  switch (sp_) {
    case 1, 26, 27, 28: { gs.movers[d].mtype = 0; }
    case 31, 32, 33, 34: { gs.movers[d].mtype = 3; gs.lines[line].special = 0; }
    case 117: { gs.movers[d].mtype = 5; gs.movers[d].speed = VDOORSPEED * 4; }
    case 118: { gs.movers[d].mtype = 6; gs.lines[line].special = 0; gs.movers[d].speed = VDOORSPEED * 4; }
    default: {}
  }
  gs.movers[d].high = find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
}
fn spawn_door_close_in_30(s: i32) {
  let d = mover_alloc(TK_DOOR);
  gs.sectors[s].specialdata = d; gs.sectors[s].special = 0;
  gs.movers[d].sector = s; gs.movers[d].direction = 0; gs.movers[d].mtype = 0; gs.movers[d].speed = VDOORSPEED;
  gs.movers[d].count = 30 * 35;
}
fn spawn_door_raise_in_5(s: i32) {
  let d = mover_alloc(TK_DOOR);
  gs.sectors[s].specialdata = d; gs.sectors[s].special = 0;
  gs.movers[d].sector = s; gs.movers[d].direction = 2; gs.movers[d].mtype = 4; gs.movers[d].speed = VDOORSPEED;
  gs.movers[d].high = find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
  gs.movers[d].wait = VDOORWAIT; gs.movers[d].count = 5 * 60 * 35;
}

// ---------------------------------------------------------------- floors (spec 08 §6)
fn ev_do_floor(line: i32, tag: i32, ty: i32) -> bool {
  var rtn = false;
  var secnum = -1;
  for (var k = 0; k < MAXSECTORS; k++) {
    secnum = next_tagged(tag, secnum);
    if (secnum < 0) { break; }
    var sec = secnum;
    if (gs.sectors[sec].specialdata >= 0) { continue; }
    rtn = true;
    let f = mover_alloc(TK_FLOOR);
    gs.sectors[sec].specialdata = f;
    gs.movers[f].mtype = ty; gs.movers[f].crush = 0; gs.movers[f].sector = sec;
    let fh = gs.sectors[sec].floorh;
    switch (ty) {
      case 0: { gs.movers[f].direction = -1; gs.movers[f].speed = FLOORSPEED; gs.movers[f].low = find_highest_floor_surrounding(sec); }
      case 1: { gs.movers[f].direction = -1; gs.movers[f].speed = FLOORSPEED; gs.movers[f].low = find_lowest_floor_surrounding(sec); }
      case 2: {
        gs.movers[f].direction = -1; gs.movers[f].speed = FLOORSPEED * 4;
        var d = find_highest_floor_surrounding(sec);
        if (d != fh) { d += 8 * FRACUNIT; }
        gs.movers[f].low = d;
      }
      case 3, 9: {
        if (ty == 9) { gs.movers[f].crush = 1; }
        gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED;
        var d = find_lowest_ceiling_surrounding(sec);
        if (d > gs.sectors[sec].ceilh) { d = gs.sectors[sec].ceilh; }
        if (ty == 9) { d -= 8 * FRACUNIT; }
        gs.movers[f].low = d;
      }
      case 10: { gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED * 4; gs.movers[f].low = find_next_highest_floor(sec, fh); }
      case 4: { gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED; gs.movers[f].low = find_next_highest_floor(sec, fh); }
      case 7: { gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED; gs.movers[f].low = fh + 24 * FRACUNIT; }
      case 12: { gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED; gs.movers[f].low = fh + 512 * FRACUNIT; }
      case 8: {
        gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED; gs.movers[f].low = fh + 24 * FRACUNIT;
        let fs = line_front_sector(line);
        gs.sectors[sec].floorpic = gs.sectors[fs].floorpic;
        gs.sectors[sec].special = gs.sectors[fs].special;
      }
      case 5: {
        var minsize = MAXINT;
        gs.movers[f].direction = 1; gs.movers[f].speed = FLOORSPEED;
        for (var i = 0; i < gs.sectors[sec].linecount; i++) {
          let l = sec_line(sec, i);
          if ((gs.lines[l].flags & ML_TWOSIDED) != 0) {
            let b0 = gs.sides[gs.lines[l].side0].bottomtexture;
            if (texheight(max(b0, 0)) < minsize) { minsize = texheight(max(b0, 0)); }
            if (gs.lines[l].side1 >= 0) {
              let b1 = gs.sides[gs.lines[l].side1].bottomtexture;
              if (texheight(max(b1, 0)) < minsize) { minsize = texheight(max(b1, 0)); }
            }
          }
        }
        gs.movers[f].low = fh + minsize;
      }
      case 6: {
        gs.movers[f].direction = -1; gs.movers[f].speed = FLOORSPEED;
        gs.movers[f].low = find_lowest_floor_surrounding(sec);
        gs.movers[f].texture = gs.sectors[sec].floorpic;
        // the search with the changing line count (spec 08 §6.2)
        let base = gs.sectors[secnum].lineoff;
        var cnt = gs.sectors[sec].linecount;
        for (var i = 0; i < MAXLINEBUF; i++) {
          if (i >= cnt) { break; }
          if (base + i >= lvl.linebufcount) { break; }
          let l = lvl.linebuf[base + i];
          if ((gs.lines[l].flags & ML_TWOSIDED) == 0) { continue; }
          var other: i32;
          if (gs.sides[gs.lines[l].side0].sector == secnum) {
            if (gs.lines[l].side1 < 0) { continue; }
            other = gs.sides[gs.lines[l].side1].sector;
          } else { other = gs.sides[gs.lines[l].side0].sector; }
          sec = other; cnt = gs.sectors[sec].linecount;
          if (gs.sectors[sec].floorh == gs.movers[f].low) {
            gs.movers[f].texture = gs.sectors[sec].floorpic;
            gs.movers[f].newspecial = gs.sectors[sec].special;
            break;
          }
        }
      }
      default: {}
    }
  }
  return rtn;
}
fn ev_build_stairs(tag: i32, ty: i32) -> bool {
  var rtn = false;
  var secnum = -1;
  for (var k = 0; k < MAXSECTORS * 4; k++) {
    secnum = next_tagged(tag, secnum);
    if (secnum < 0) { break; }
    var sec = secnum;
    if (gs.sectors[sec].specialdata >= 0) { continue; }
    rtn = true;
    var speed: i32; var stairsize: i32;
    if (ty == 0) { speed = FLOORSPEED / 4; stairsize = 8 * FRACUNIT; } else { speed = FLOORSPEED * 4; stairsize = 16 * FRACUNIT; }
    var f = mover_alloc(TK_FLOOR);
    gs.sectors[sec].specialdata = f;
    gs.movers[f].direction = 1; gs.movers[f].sector = sec; gs.movers[f].speed = speed; gs.movers[f].crush = 10; gs.movers[f].mtype = 0;
    var height = gs.sectors[sec].floorh + stairsize;
    gs.movers[f].low = height;
    let texture = gs.sectors[sec].floorpic;
    for (var guard = 0; guard < MAXSECTORS; guard++) {
      var ok = false;
      for (var i = 0; i < gs.sectors[sec].linecount; i++) {
        let l = sec_line(sec, i);
        if ((gs.lines[l].flags & ML_TWOSIDED) == 0) { continue; }
        if (gs.lines[l].front != secnum) { continue; }
        let ts = gs.lines[l].back;
        if (ts < 0) { continue; }
        if (gs.sectors[ts].floorpic != texture) { continue; }
        height += stairsize;
        if (gs.sectors[ts].specialdata >= 0) { continue; }
        sec = ts; secnum = ts;
        f = mover_alloc(TK_FLOOR);
        gs.sectors[sec].specialdata = f;
        gs.movers[f].direction = 1; gs.movers[f].sector = sec; gs.movers[f].speed = speed; gs.movers[f].low = height;
        gs.movers[f].crush = 10; gs.movers[f].mtype = 0;
        ok = true;
        break;
      }
      if (!ok) { break; }
    }
  }
  return rtn;
}
fn ev_do_donut(tag: i32) -> bool {
  var rtn = false;
  var secnum = -1;
  for (var k = 0; k < MAXSECTORS; k++) {
    secnum = next_tagged(tag, secnum);
    if (secnum < 0) { break; }
    let s1 = secnum;
    if (gs.sectors[s1].specialdata >= 0) { continue; }
    rtn = true;
    if (gs.sectors[s1].linecount <= 0) { break; }
    let s2 = next_sector(sec_line(s1, 0), s1);
    if (s2 < 0) { break; }
    for (var i = 0; i < gs.sectors[s2].linecount; i++) {
      let l = sec_line(s2, i);
      if (gs.lines[l].back == s1) { continue; }
      let s3 = gs.lines[l].back;
      var goal = 0; var flat = 22;
      if (s3 >= 0) { goal = gs.sectors[s3].floorh; flat = gs.sectors[s3].floorpic; }
      var f = mover_alloc(TK_FLOOR);
      gs.sectors[s2].specialdata = f;
      gs.movers[f].mtype = 11; gs.movers[f].crush = 0; gs.movers[f].direction = 1; gs.movers[f].sector = s2;
      gs.movers[f].speed = FLOORSPEED / 2; gs.movers[f].texture = flat; gs.movers[f].newspecial = 0; gs.movers[f].low = goal;
      f = mover_alloc(TK_FLOOR);
      gs.sectors[s1].specialdata = f;
      gs.movers[f].mtype = 0; gs.movers[f].crush = 0; gs.movers[f].direction = -1; gs.movers[f].sector = s1;
      gs.movers[f].speed = FLOORSPEED / 2; gs.movers[f].low = goal;
      break;
    }
  }
  return rtn;
}

// ---------------------------------------------------------------- ceilings (spec 08 §7)
fn add_active_ceiling(c: i32) {
  for (var i = 0; i < 30; i++) { if (gs.g.activeceilings[i] == -1) { gs.g.activeceilings[i] = c; return; } }
}
fn remove_active_ceiling(c: i32) {
  for (var i = 0; i < 30; i++) {
    if (gs.g.activeceilings[i] == c) { mover_end(c); gs.g.activeceilings[i] = -1; return; }
  }
}
fn activate_in_stasis_ceiling(tag: i32) {
  for (var i = 0; i < 30; i++) {
    let c = gs.g.activeceilings[i];
    if (c >= 0 && gs.movers[c].tag == tag && gs.movers[c].direction == 0) {
      gs.movers[c].direction = gs.movers[c].olddirection; gs.movers[c].status = 0;
    }
  }
}
fn ev_ceiling_crush_stop(tag: i32) -> bool {
  var rtn = false;
  for (var i = 0; i < 30; i++) {
    let c = gs.g.activeceilings[i];
    if (c >= 0 && gs.movers[c].tag == tag && gs.movers[c].direction != 0) {
      gs.movers[c].olddirection = gs.movers[c].direction;
      gs.movers[c].status = 3; gs.movers[c].direction = 0;
      rtn = true;
    }
  }
  return rtn;
}
fn ev_do_ceiling(tag: i32, ty: i32) -> bool {
  var rtn = false;
  if (ty == 3 || ty == 4 || ty == 5) { activate_in_stasis_ceiling(tag); }
  var s = -1;
  for (var k = 0; k < MAXSECTORS; k++) {
    s = next_tagged(tag, s);
    if (s < 0) { break; }
    if (gs.sectors[s].specialdata >= 0) { continue; }
    rtn = true;
    let c = mover_alloc(TK_CEILING);
    gs.sectors[s].specialdata = c;
    gs.movers[c].sector = s; gs.movers[c].crush = 0;
    switch (ty) {
      case 4: {
        gs.movers[c].crush = 1; gs.movers[c].high = gs.sectors[s].ceilh;
        gs.movers[c].low = gs.sectors[s].floorh + 8 * FRACUNIT;
        gs.movers[c].direction = -1; gs.movers[c].speed = CEILSPEED * 2;
      }
      case 3, 5, 2, 0: {
        if (ty == 3 || ty == 5) { gs.movers[c].crush = 1; gs.movers[c].high = gs.sectors[s].ceilh; }
        gs.movers[c].low = gs.sectors[s].floorh;
        if (ty != 0) { gs.movers[c].low += 8 * FRACUNIT; }
        gs.movers[c].direction = -1; gs.movers[c].speed = CEILSPEED;
      }
      case 1: { gs.movers[c].high = find_highest_ceiling_surrounding(s); gs.movers[c].direction = 1; gs.movers[c].speed = CEILSPEED; }
      default: {}
    }
    gs.movers[c].tag = gs.sectors[s].tag; gs.movers[c].mtype = ty;
    add_active_ceiling(c);
  }
  return rtn;
}

// ---------------------------------------------------------------- lifts (spec 08 §8)
fn add_active_plat(pl: i32) {
  for (var i = 0; i < 30; i++) { if (gs.g.activeplats[i] == -1) { gs.g.activeplats[i] = pl; return; } }
  fatal(251, 0, 0);
}
fn remove_active_plat(pl: i32) {
  for (var i = 0; i < 30; i++) {
    if (gs.g.activeplats[i] == pl) { mover_end(pl); gs.g.activeplats[i] = -1; return; }
  }
  fatal(252, 0, 0);
}
fn activate_in_stasis_plat(tag: i32) {
  for (var i = 0; i < 30; i++) {
    let p = gs.g.activeplats[i];
    if (p >= 0 && gs.movers[p].tag == tag && gs.movers[p].status == 3) { gs.movers[p].status = gs.movers[p].olddirection; }
  }
}
fn ev_stop_plat(tag: i32) {
  for (var i = 0; i < 30; i++) {
    let p = gs.g.activeplats[i];
    if (p >= 0 && gs.movers[p].status != 3 && gs.movers[p].tag == tag) {
      gs.movers[p].olddirection = gs.movers[p].status; gs.movers[p].status = 3;
    }
  }
}
fn ev_do_plat(line: i32, ty: i32, amount: i32) -> bool {
  var rtn = false;
  let tag = gs.lines[line].tag;
  if (ty == 0) { activate_in_stasis_plat(tag); }
  var s = -1;
  for (var k = 0; k < MAXSECTORS; k++) {
    s = next_tagged(tag, s);
    if (s < 0) { break; }
    if (gs.sectors[s].specialdata >= 0) { continue; }
    rtn = true;
    let p = mover_alloc(TK_PLAT);
    gs.movers[p].mtype = ty; gs.movers[p].sector = s;
    gs.sectors[s].specialdata = p;
    gs.movers[p].crush = 0; gs.movers[p].tag = tag;
    let fh = gs.sectors[s].floorh;
    switch (ty) {
      case 3: {
        gs.movers[p].speed = PLATSPEED / 2;
        gs.sectors[s].floorpic = gs.sectors[line_front_sector(line)].floorpic;
        gs.movers[p].high = find_next_highest_floor(s, fh);
        gs.movers[p].wait = 0; gs.movers[p].status = 0;
        gs.sectors[s].special = 0;
        secsnd(s, SFX_STNMOV);
      }
      case 2: {
        gs.movers[p].speed = PLATSPEED / 2;
        gs.sectors[s].floorpic = gs.sectors[line_front_sector(line)].floorpic;
        gs.movers[p].high = fh + amount * FRACUNIT;
        gs.movers[p].wait = 0; gs.movers[p].status = 0;
        secsnd(s, SFX_STNMOV);
      }
      case 1, 4: {
        gs.movers[p].speed = select(PLATSPEED * 8, PLATSPEED * 4, ty == 1);
        var low = find_lowest_floor_surrounding(s);
        if (low > fh) { low = fh; }
        gs.movers[p].low = low; gs.movers[p].high = fh;
        gs.movers[p].wait = 35 * 3; gs.movers[p].status = 1;
        secsnd(s, SFX_PSTART);
      }
      case 0: {
        gs.movers[p].speed = PLATSPEED;
        var low = find_lowest_floor_surrounding(s);
        if (low > fh) { low = fh; }
        gs.movers[p].low = low;
        var high = find_highest_floor_surrounding(s);
        if (high < fh) { high = fh; }
        gs.movers[p].high = high;
        gs.movers[p].wait = 35 * 3;
        gs.movers[p].status = p_random() & 1;
        secsnd(s, SFX_PSTART);
      }
      default: {}
    }
    add_active_plat(p);
  }
  return rtn;
}

// ---------------------------------------------------------------- lights (spec 08 §4)
fn ev_start_light_strobing(tag: i32) {
  var s = -1;
  for (var k = 0; k < MAXSECTORS; k++) {
    s = next_tagged(tag, s);
    if (s < 0) { break; }
    if (gs.sectors[s].specialdata >= 0) { continue; }
    spawn_strobe_flash(s, 35, false);
  }
}
fn ev_turn_tag_lights_off(tag: i32) {
  for (var j = 0; j < lvl.numsectors; j++) {
    if (gs.sectors[j].tag != tag) { continue; }
    var mn = gs.sectors[j].light;
    for (var i = 0; i < gs.sectors[j].linecount; i++) {
      let t = next_sector(sec_line(j, i), j);
      if (t < 0) { continue; }
      if (gs.sectors[t].light < mn) { mn = gs.sectors[t].light; }
    }
    gs.sectors[j].light = mn;
  }
}
fn ev_light_turn_on(tag: i32, bright0: i32) {
  var bright = bright0;
  for (var j = 0; j < lvl.numsectors; j++) {
    if (gs.sectors[j].tag != tag) { continue; }
    if (bright == 0) {
      for (var i = 0; i < gs.sectors[j].linecount; i++) {
        let t = next_sector(sec_line(j, i), j);
        if (t < 0) { continue; }
        if (gs.sectors[t].light > bright) { bright = gs.sectors[t].light; }
      }
    }
    gs.sectors[j].light = bright;
  }
}
fn light_thinker(m: i32) {
  let mv = &gs.movers[m];
  let s = (*mv).sector;
  switch ((*mv).kind) {
    case TK_FIRE: {
      (*mv).count -= 1;
      if ((*mv).count != 0) { return; }
      let amount = (p_random() & 3) * 16;
      if (gs.sectors[s].light - amount < (*mv).minlight) { gs.sectors[s].light = (*mv).minlight; }
      else { gs.sectors[s].light = (*mv).maxlight - amount; }
      (*mv).count = 4;
    }
    case TK_FLASH: {
      (*mv).count -= 1;
      if ((*mv).count != 0) { return; }
      if (gs.sectors[s].light == (*mv).maxlight) { gs.sectors[s].light = (*mv).minlight; (*mv).count = (p_random() & (*mv).mintime) + 1; }
      else { gs.sectors[s].light = (*mv).maxlight; (*mv).count = (p_random() & (*mv).maxtime) + 1; }
    }
    case TK_STROBE: {
      (*mv).count -= 1;
      if ((*mv).count != 0) { return; }
      if (gs.sectors[s].light == (*mv).minlight) { gs.sectors[s].light = (*mv).maxlight; (*mv).count = (*mv).brighttime; }
      else { gs.sectors[s].light = (*mv).minlight; (*mv).count = (*mv).darktime; }
    }
    case TK_GLOW: {
      if ((*mv).direction == -1) {
        gs.sectors[s].light -= 8;
        if (gs.sectors[s].light <= (*mv).minlight) { gs.sectors[s].light += 8; (*mv).direction = 1; }
      } else if ((*mv).direction == 1) {
        gs.sectors[s].light += 8;
        if (gs.sectors[s].light >= (*mv).maxlight) { gs.sectors[s].light -= 8; (*mv).direction = -1; }
      }
    }
    default: {}
  }
}

// ---------------------------------------------------------------- switches (spec 08 §10)
fn start_button(line: i32, w: i32, texture: i32, time: i32) {
  for (var i = 0; i < 16; i++) { if (gs.g.buttons[i].btimer != 0 && gs.g.buttons[i].line == line) { return; } }
  for (var i = 0; i < 16; i++) {
    if (gs.g.buttons[i].btimer == 0) {
      gs.g.buttons[i] = Button(line, w, texture, time, line_front_sector(line));
      return;
    }
  }
  fatal(253, 0, 0);
}
fn change_switch_texture(line: i32, useagain: bool) {
  if (!useagain) { gs.lines[line].special = 0; }
  let sd = gs.lines[line].side0;
  let top = gs.sides[sd].toptexture; let mid = gs.sides[sd].midtexture; let bot = gs.sides[sd].bottomtexture;
  var origin = -1;
  if (gs.g.buttons[0].btimer != 0) { origin = SO_SECTOR + gs.g.buttons[0].sector; }
  let n = tab[hdr(H_SWITCHES)];
  for (var i = 0; i < n * 2; i++) {
    let t = tab[hdr(H_SWITCHES) + 1 + i];
    let other = tab[hdr(H_SWITCHES) + 1 + (i ^ 1)];
    if (t == top) {
      s_start(origin, SFX_SWTCHN);
      gs.sides[sd].toptexture = other;
      if (useagain) { start_button(line, 0, t, 35); }
      return;
    } else if (t == mid) {
      s_start(origin, SFX_SWTCHN);
      gs.sides[sd].midtexture = other;
      if (useagain) { start_button(line, 1, t, 35); }
      return;
    } else if (t == bot) {
      s_start(origin, SFX_SWTCHN);
      gs.sides[sd].bottomtexture = other;
      if (useagain) { start_button(line, 2, t, 35); }
      return;
    }
  }
}

// ---------------------------------------------------------------- crossing, using, shooting (spec 08 §1, §2)
// Each special is coded as an effect (ACT_*) with an argument; the effects are carried out in one place.
const ACT_DOOR: i32 = 1; const ACT_FLOOR: i32 = 2; const ACT_CEIL: i32 = 3; const ACT_PLAT: i32 = 4; const ACT_STAIRS: i32 = 5;
const ACT_DONUT: i32 = 6; const ACT_LIGHT: i32 = 7; const ACT_LIGHTOFF: i32 = 8; const ACT_STROBE: i32 = 9; const ACT_CEILSTOP: i32 = 10;
const ACT_PLATSTOP: i32 = 11; const ACT_EXIT: i32 = 12; const ACT_SECRETEXIT: i32 = 13; const ACT_CEILFLOOR: i32 = 14; const ACT_LOCKED: i32 = 15;
const ACT_VDOOR: i32 = 16; const ACT_TELEPORT: i32 = 17;
const ONCE: i32 = 65536;

fn cross_code(sp_: i32) -> i32 {
  switch (sp_) {
    case 2: { return ACT_DOOR | (3 << 8u) | ONCE; }
    case 3: { return ACT_DOOR | (2 << 8u) | ONCE; }
    case 4: { return ACT_DOOR | (0 << 8u) | ONCE; }
    case 5: { return ACT_FLOOR | (3 << 8u) | ONCE; }
    case 6: { return ACT_CEIL | (4 << 8u) | ONCE; }
    case 8: { return ACT_STAIRS | (0 << 8u) | ONCE; }
    case 10: { return ACT_PLAT | (1 << 8u) | ONCE; }
    case 12: { return ACT_LIGHT | (0 << 8u) | ONCE; }
    case 13: { return ACT_LIGHT | (255 << 8u) | ONCE; }
    case 16: { return ACT_DOOR | (1 << 8u) | ONCE; }
    case 17: { return ACT_STROBE | (0 << 8u) | ONCE; }
    case 19: { return ACT_FLOOR | (0 << 8u) | ONCE; }
    case 22: { return ACT_PLAT | (3 << 8u) | ONCE; }
    case 25: { return ACT_CEIL | (3 << 8u) | ONCE; }
    case 30: { return ACT_FLOOR | (5 << 8u) | ONCE; }
    case 35: { return ACT_LIGHT | (35 << 8u) | ONCE; }
    case 36: { return ACT_FLOOR | (2 << 8u) | ONCE; }
    case 37: { return ACT_FLOOR | (6 << 8u) | ONCE; }
    case 38: { return ACT_FLOOR | (1 << 8u) | ONCE; }
    case 39: { return ACT_TELEPORT | (0 << 8u); }
    case 40: { return ACT_CEILFLOOR | (0 << 8u) | ONCE; }
    case 44: { return ACT_CEIL | (2 << 8u) | ONCE; }
    case 52: { return ACT_EXIT | (0 << 8u); }
    case 53: { return ACT_PLAT | (0 << 8u) | ONCE; }
    case 54: { return ACT_PLATSTOP | (0 << 8u) | ONCE; }
    case 56: { return ACT_FLOOR | (9 << 8u) | ONCE; }
    case 57: { return ACT_CEILSTOP | (0 << 8u) | ONCE; }
    case 58: { return ACT_FLOOR | (7 << 8u) | ONCE; }
    case 59: { return ACT_FLOOR | (8 << 8u) | ONCE; }
    case 104: { return ACT_LIGHTOFF | (0 << 8u) | ONCE; }
    case 108: { return ACT_DOOR | (5 << 8u) | ONCE; }
    case 109: { return ACT_DOOR | (6 << 8u) | ONCE; }
    case 100: { return ACT_STAIRS | (1 << 8u) | ONCE; }
    case 110: { return ACT_DOOR | (7 << 8u) | ONCE; }
    case 119: { return ACT_FLOOR | (4 << 8u) | ONCE; }
    case 121: { return ACT_PLAT | (4 << 8u) | ONCE; }
    case 124: { return ACT_SECRETEXIT | (0 << 8u); }
    case 125: { return ACT_TELEPORT | (0 << 8u); }
    case 130: { return ACT_FLOOR | (10 << 8u) | ONCE; }
    case 141: { return ACT_CEIL | (5 << 8u) | ONCE; }
    case 72: { return ACT_CEIL | (2 << 8u); }
    case 73: { return ACT_CEIL | (3 << 8u); }
    case 74: { return ACT_CEILSTOP | (0 << 8u); }
    case 75: { return ACT_DOOR | (2 << 8u); }
    case 76: { return ACT_DOOR | (1 << 8u); }
    case 77: { return ACT_CEIL | (4 << 8u); }
    case 79: { return ACT_LIGHT | (35 << 8u); }
    case 80: { return ACT_LIGHT | (0 << 8u); }
    case 81: { return ACT_LIGHT | (255 << 8u); }
    case 82: { return ACT_FLOOR | (1 << 8u); }
    case 83: { return ACT_FLOOR | (0 << 8u); }
    case 84: { return ACT_FLOOR | (6 << 8u); }
    case 86: { return ACT_DOOR | (3 << 8u); }
    case 87: { return ACT_PLAT | (0 << 8u); }
    case 88: { return ACT_PLAT | (1 << 8u); }
    case 89: { return ACT_PLATSTOP | (0 << 8u); }
    case 90: { return ACT_DOOR | (0 << 8u); }
    case 91: { return ACT_FLOOR | (3 << 8u); }
    case 92: { return ACT_FLOOR | (7 << 8u); }
    case 93: { return ACT_FLOOR | (8 << 8u); }
    case 94: { return ACT_FLOOR | (9 << 8u); }
    case 95: { return ACT_PLAT | (3 << 8u); }
    case 96: { return ACT_FLOOR | (5 << 8u); }
    case 97: { return ACT_TELEPORT | (0 << 8u); }
    case 98: { return ACT_FLOOR | (2 << 8u); }
    case 105: { return ACT_DOOR | (5 << 8u); }
    case 106: { return ACT_DOOR | (6 << 8u); }
    case 107: { return ACT_DOOR | (7 << 8u); }
    case 120: { return ACT_PLAT | (4 << 8u); }
    case 126: { return ACT_TELEPORT | (0 << 8u); }
    case 128: { return ACT_FLOOR | (4 << 8u); }
    case 129: { return ACT_FLOOR | (10 << 8u); }
    default: { return 0; }
  }
}

fn use_code(sp_: i32) -> i32 {
  switch (sp_) {
    case 1, 26, 27, 28, 31, 32, 33, 34, 117, 118: { return ACT_VDOOR | (0 << 8u); }
    case 7: { return ACT_STAIRS | (0 << 8u) | ONCE; }
    case 9: { return ACT_DONUT | (0 << 8u) | ONCE; }
    case 11: { return ACT_EXIT | (0 << 8u) | ONCE; }
    case 14: { return ACT_PLAT | (66 << 8u) | ONCE; }
    case 15: { return ACT_PLAT | (50 << 8u) | ONCE; }
    case 18: { return ACT_FLOOR | (4 << 8u) | ONCE; }
    case 20: { return ACT_PLAT | (3 << 8u) | ONCE; }
    case 21: { return ACT_PLAT | (1 << 8u) | ONCE; }
    case 23: { return ACT_FLOOR | (1 << 8u) | ONCE; }
    case 29: { return ACT_DOOR | (0 << 8u) | ONCE; }
    case 41: { return ACT_CEIL | (0 << 8u) | ONCE; }
    case 71: { return ACT_FLOOR | (2 << 8u) | ONCE; }
    case 49: { return ACT_CEIL | (3 << 8u) | ONCE; }
    case 50: { return ACT_DOOR | (2 << 8u) | ONCE; }
    case 51: { return ACT_SECRETEXIT | (0 << 8u) | ONCE; }
    case 55: { return ACT_FLOOR | (9 << 8u) | ONCE; }
    case 101: { return ACT_FLOOR | (3 << 8u) | ONCE; }
    case 102: { return ACT_FLOOR | (0 << 8u) | ONCE; }
    case 103: { return ACT_DOOR | (3 << 8u) | ONCE; }
    case 111: { return ACT_DOOR | (5 << 8u) | ONCE; }
    case 112: { return ACT_DOOR | (6 << 8u) | ONCE; }
    case 113: { return ACT_DOOR | (7 << 8u) | ONCE; }
    case 122: { return ACT_PLAT | (4 << 8u) | ONCE; }
    case 127: { return ACT_STAIRS | (1 << 8u) | ONCE; }
    case 131: { return ACT_FLOOR | (10 << 8u) | ONCE; }
    case 133, 135, 137: { return ACT_LOCKED | (6 << 8u) | ONCE; }
    case 140: { return ACT_FLOOR | (12 << 8u) | ONCE; }
    case 42: { return ACT_DOOR | (2 << 8u); }
    case 43: { return ACT_CEIL | (0 << 8u); }
    case 45: { return ACT_FLOOR | (0 << 8u); }
    case 60: { return ACT_FLOOR | (1 << 8u); }
    case 61: { return ACT_DOOR | (3 << 8u); }
    case 62: { return ACT_PLAT | (17 << 8u); }
    case 63: { return ACT_DOOR | (0 << 8u); }
    case 64: { return ACT_FLOOR | (3 << 8u); }
    case 66: { return ACT_PLAT | (50 << 8u); }
    case 67: { return ACT_PLAT | (66 << 8u); }
    case 65: { return ACT_FLOOR | (9 << 8u); }
    case 68: { return ACT_PLAT | (3 << 8u); }
    case 69: { return ACT_FLOOR | (4 << 8u); }
    case 70: { return ACT_FLOOR | (2 << 8u); }
    case 114: { return ACT_DOOR | (5 << 8u); }
    case 115: { return ACT_DOOR | (6 << 8u); }
    case 116: { return ACT_DOOR | (7 << 8u); }
    case 123: { return ACT_PLAT | (4 << 8u); }
    case 132: { return ACT_FLOOR | (10 << 8u); }
    case 99, 134, 136: { return ACT_LOCKED | (6 << 8u); }
    case 138: { return ACT_LIGHT | (255 << 8u); }
    case 139: { return ACT_LIGHT | (35 << 8u); }
    default: { return 0; }
  }
}

// the effect; returns whether it started (switches change only then)
fn line_effect(code: i32, line: i32, tag: i32, thing: i32) -> bool {
  // special 40 is a ceiling, then a floor: two steps with one call site each
  var res = false;
  for (var step = 0; step < 2; step++) {
    var act = code & 255; var arg = (code >> 8u) & 255;
    if (act == ACT_CEILFLOOR) { arg = 1; if (step == 0) { act = ACT_CEIL; } else { act = ACT_FLOOR; } }
    else if (step == 1) { break; }
    switch (act) {
      case 1: { res = ev_do_door(line, tag, arg); }
      case 2: { res = ev_do_floor(line, tag, arg); }
      case 3: { res = ev_do_ceiling(tag, arg); }
      case 4: { res = ev_do_plat(line, arg & 15, (arg >> 4u) * 8); }
      case 5: { res = ev_build_stairs(tag, arg); }
      case 6: { res = ev_do_donut(tag); }
      case 7: { ev_light_turn_on(tag, arg); res = true; }
      case 8: { ev_turn_tag_lights_off(tag); res = true; }
      case 9: { ev_start_light_strobing(tag); res = true; }
      case 10: { res = ev_ceiling_crush_stop(tag); }
      case 11: { ev_stop_plat(tag); res = true; }
      case 12: { g_exit_level(); res = true; }
      case 13: { g_secret_exit_level(); res = true; }
      case 15: { res = ev_do_locked_door(line, arg, thing); }
      case 16: { ev_vertical_door(line, thing); res = true; }
      default: {}
    }
  }
  return res;
}

// which effect a crossing has: -1 none, else the code (spec 08 §1.1)
fn cross_filter(line: i32, thing: i32) -> i32 {
  let sp_ = gs.lines[line].special;
  if (gs.mobjs[thing].player < 0) {
    switch (gs.mobjs[thing].mtype) {
      case MT_ROCKET, MT_PLASMA_SHOT, MT_BFG_SHOT, MT_IMP_SHOT, MT_CACODEMON_SHOT, MT_BARON_SHOT: { return -1; }
      default: {}
    }
    switch (sp_) {
      case 39, 97, 125, 126, 4, 10, 88: {}
      default: { return -1; }
    }
  } else if (sp_ == 125 || sp_ == 126) { return -1; }
  return cross_code(sp_);
}
// using (spec 08 §1.2): -1 the use fails, else the code (0 = success without effect)
fn use_filter(thing: i32, line: i32, side: i32) -> i32 {
  let sp_ = gs.lines[line].special;
  if (side != 0) { return select(-1, 0, sp_ == 124); }
  if (gs.mobjs[thing].player < 0) {
    if ((gs.lines[line].flags & ML_SECRET) != 0) { return -1; }
    switch (sp_) {
      case 1, 32, 33, 34: {}
      default: { return -1; }
    }
  }
  return use_code(sp_);
}
// shooting (spec 08 §1.3)
fn shoot_filter(thing: i32, line: i32) -> i32 {
  let sp_ = gs.lines[line].special;
  if (thing < 0) { return -1; }
  if (gs.mobjs[thing].player < 0 && sp_ != 46) { return -1; }
  switch (sp_) {
    case 24: { return ACT_FLOOR | (3 << 8u) | ONCE; }
    case 46: { return ACT_DOOR | (3 << 8u); }
    case 47: { return ACT_PLAT | (3 << 8u) | ONCE; }
    default: { return -1; }
  }
}

// the machine function for all three. locals 0 line 1 side 2 thing 3 mode (0 cross, 1 use, 2 shoot)
fn m_special() {
  let line = L(0); let side = L(1); let thing = L(2); let mode = L(3);
  if (mode == 3) { line_effect(side, -1, line, thing); ret(0); return; }   // boss deaths: tag in 0, code in 1
  var code: i32;
  if (mode == 0) { code = cross_filter(line, thing); }
  else if (mode == 1) { code = use_filter(thing, line, side); }
  else { code = shoot_filter(thing, line); }
  if (code < 0) { ret(0); return; }
  if (mode == 0 && (code & 255) == ACT_TELEPORT) { tail(F_TELEPORT); return; }
  let started = line_effect(code, line, gs.lines[line].tag, thing);
  var sw = false;
  if (mode == 0) { if ((code & ONCE) != 0) { gs.lines[line].special = 0; } }
  else if (mode == 1) { sw = code != 0 && started && (code & 255) != ACT_VDOOR; }
  else { sw = true; }
  if (sw) { change_switch_texture(line, (code & ONCE) == 0); }
  ret(1);
}

// ---------------------------------------------------------------- teleport (spec 08 §9). locals 0 line 1 side 2 thing 3 dest 4 oldx 5 oldy 6 oldz
fn m_teleport() {
  let pc = gs.m.pc[gs.m.sp];
  let line = L(0); let thing = L(2);
  if (pc == 0) {
    let sp_ = gs.lines[line].special;
    // once-only lines are used up whatever happens
    if (sp_ == 39 || sp_ == 125) { gs.lines[line].special = 0; }
    if ((gs.mobjs[thing].flags & MF_MISSILE) != 0) { ret(0); return; }
    if (L(1) == 1) { ret(0); return; }
    let tag = gs.lines[line].tag;
    for (var i = 0; i < lvl.numsectors; i++) {
      if (gs.sectors[i].tag != tag) { continue; }
      var t = gs.thinker_next[0];
      for (var k = 0; k < NUMTHINKERNODES && t != 0; k++) {
        if (gs.thinker_kind[t] == TK_MOBJ) {
          let m = t - 1;
          if (gs.mobjs[m].mtype == MT_TELEPORT_DESTINATION && gs.mobjs[m].sector == i) {
            SL(3, m);
            SL(4, gs.mobjs[thing].x); SL(5, gs.mobjs[thing].y); SL(6, gs.mobjs[thing].z);
            call(F_TELEMOVE, 1, thing, gs.mobjs[m].x, gs.mobjs[m].y, 0); return;
          }
        }
        t = gs.thinker_next[t];
      }
    }
    ret(0); return;
  }
  if (gs.m.rv == 0) { ret(0); return; }
  let m = L(3);
  gs.mobjs[thing].z = gs.mobjs[thing].floorz;
  let p = gs.mobjs[thing].player;
  if (p >= 0) { gs.players[p].viewz = gs.mobjs[thing].z + gs.players[p].viewheight; }
  var fog = spawn_mobj(L(4), L(5), L(6), MT_TELEPORT_FOG);
  s_start(fog, SFX_TELEPT);
  let an = ang_fine(gs.mobjs[m].angle);
  fog = spawn_mobj(gs.mobjs[m].x + 20 * finecosine(an), gs.mobjs[m].y + 20 * finesine(an), gs.mobjs[thing].z, MT_TELEPORT_FOG);
  s_start(fog, SFX_TELEPT);
  if (p >= 0) { gs.mobjs[thing].reactiontime = 18; }
  gs.mobjs[thing].angle = gs.mobjs[m].angle;
  gs.mobjs[thing].momx = 0; gs.mobjs[thing].momy = 0; gs.mobjs[thing].momz = 0;
  ret(1);
}

// ---------------------------------------------------------------- moving planes (spec 08 §5.1)
// locals 0 sector 1 speed 2 dest 3 crush 4 floorOrCeiling 5 direction 6 lastpos 7 stage
fn plane_h(s: i32, which: i32) -> i32 { if (which == 0) { return gs.sectors[s].floorh; } return gs.sectors[s].ceilh; }
fn plane_set(s: i32, which: i32, v: i32) { if (which == 0) { gs.sectors[s].floorh = v; } else { gs.sectors[s].ceilh = v; } }
fn m_moveplane() {
  let pc = gs.m.pc[gs.m.sp];
  let s = L(0); let speed = L(1); let dest = L(2); let crush = L(3); let which = L(4); let dir = L(5);
  switch (pc) {
    case 0: {
      let h = plane_h(s, which);
      SL(6, h);
      var past: bool;
      if (dir == -1) { past = h - speed < dest; } else { past = h + speed > dest; }
      if (past) { plane_set(s, which, dest); SL(7, 1); }
      else { plane_set(s, which, select(h + speed, h - speed, dir == -1)); SL(7, 0); }
      call(F_CHANGESECTOR, 1, s, crush, 0, 0); return;
    }
    case 1: {
      let flag = gs.m.rv != 0;
      if (L(7) == 1) {
        if (flag) { plane_set(s, which, L(6)); call(F_CHANGESECTOR, 2, s, crush, 0, 0); return; }
        ret(RES_PASTDEST); return;
      }
      if (!flag) { ret(RES_OK); return; }
      // normal step blocked
      if (which == 1 && dir == 1) { ret(RES_OK); return; }   // ceiling going up: stays
      if ((which == 0 && dir == 1) || (which == 1 && dir == -1)) {
        if (crush == 1) { ret(RES_CRUSHED); return; }
      }
      plane_set(s, which, L(6));
      call(F_CHANGESECTOR, 3, s, crush, 0, 0); return;
    }
    case 2: { ret(RES_PASTDEST); return; }
    case 3: { ret(RES_CRUSHED); return; }
    default: { ret(RES_OK); return; }
  }
}

fn moveplane(resume: i32, s: i32, speed: i32, dest: i32, crush: i32, which: i32, dir: i32) {
  call(F_MOVEPLANE, resume, s, speed, dest, crush); SL(4, which); SL(5, dir);
}

// T_VerticalDoor (spec 08 §5.3). locals 0 mover
fn m_t_door() {
  let pc = gs.m.pc[gs.m.sp];
  let d = L(0);
  let s = gs.movers[d].sector;
  let ty = gs.movers[d].mtype;
  if (pc == 0) {
    switch (gs.movers[d].direction) {
      case 0: {
        gs.movers[d].count -= 1;
        if (gs.movers[d].count == 0) {
          switch (ty) {
            case 5: { gs.movers[d].direction = -1; secsnd(s, SFX_BDCLS); }
            case 0: { gs.movers[d].direction = -1; secsnd(s, SFX_DORCLS); }
            case 1: { gs.movers[d].direction = 1; secsnd(s, SFX_DOROPN); }
            default: {}
          }
        }
      }
      case 2: {
        gs.movers[d].count -= 1;
        if (gs.movers[d].count == 0) {
          if (ty == 4) { gs.movers[d].direction = 1; gs.movers[d].mtype = 0; secsnd(s, SFX_DOROPN); }
        }
      }
      case -1: { moveplane(1, s, gs.movers[d].speed, gs.sectors[s].floorh, 0, 1, -1); return; }
      case 1: { moveplane(2, s, gs.movers[d].speed, gs.movers[d].high, 0, 1, 1); return; }
      default: {}
    }
    ret(0); return;
  }
  let res = gs.m.rv;
  if (pc == 1) {
    if (res == RES_PASTDEST) {
      switch (ty) {
        case 5, 7: { mover_end(d); secsnd(s, SFX_BDCLS); }
        case 0, 2: { mover_end(d); }
        case 1: { gs.movers[d].direction = 0; gs.movers[d].count = 35 * 30; }
        default: {}
      }
    } else if (res == RES_CRUSHED) {
      switch (ty) {
        case 7, 2: {}
        default: { gs.movers[d].direction = 1; secsnd(s, SFX_DOROPN); }
      }
    }
  } else if (pc == 2) {
    if (res == RES_PASTDEST) {
      switch (ty) {
        case 5, 0: { gs.movers[d].direction = 0; gs.movers[d].count = gs.movers[d].wait; }
        case 1, 6, 3: { mover_end(d); }
        default: {}
      }
    }
  }
  ret(0);
}
// T_MoveFloor (spec 08 §6.1). locals 0 mover
fn m_t_floor() {
  let f = L(0);
  let s = gs.movers[f].sector;
  if (gs.m.pc[gs.m.sp] == 0) { moveplane(1, s, gs.movers[f].speed, gs.movers[f].low, gs.movers[f].crush, 0, gs.movers[f].direction); return; }
  let res = gs.m.rv;
  if ((gs.g.leveltime & 7) == 0) { secsnd(s, SFX_STNMOV); }
  if (res == RES_PASTDEST) {
    gs.sectors[s].specialdata = -1;
    let ty = gs.movers[f].mtype;
    if (gs.movers[f].direction == 1) {
      if (ty == 11) { gs.sectors[s].special = gs.movers[f].newspecial; gs.sectors[s].floorpic = gs.movers[f].texture; }
    } else if (gs.movers[f].direction == -1) {
      if (ty == 6) { gs.sectors[s].special = gs.movers[f].newspecial; gs.sectors[s].floorpic = gs.movers[f].texture; }
    }
    mover_remove(f);
    secsnd(s, SFX_PSTOP);
  }
  ret(0);
}
// T_MoveCeiling (spec 08 §7.2). locals 0 mover
fn m_t_ceil() {
  let c = L(0);
  let s = gs.movers[c].sector;
  let ty = gs.movers[c].mtype;
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    if (gs.movers[c].direction == 1) { moveplane(1, s, gs.movers[c].speed, gs.movers[c].high, 0, 1, 1); return; }
    if (gs.movers[c].direction == -1) { moveplane(2, s, gs.movers[c].speed, gs.movers[c].low, gs.movers[c].crush, 1, -1); return; }
    ret(0); return;
  }
  let res = gs.m.rv;
  if ((gs.g.leveltime & 7) == 0 && ty != 5) { secsnd(s, SFX_STNMOV); }
  if (pc == 1) {
    if (res == RES_PASTDEST) {
      switch (ty) {
        case 1: { remove_active_ceiling(c); }
        case 5: { secsnd(s, SFX_PSTOP); gs.movers[c].direction = -1; }
        case 4, 3: { gs.movers[c].direction = -1; }
        default: {}
      }
    }
  } else {
    if (res == RES_PASTDEST) {
      switch (ty) {
        case 5: { secsnd(s, SFX_PSTOP); gs.movers[c].speed = CEILSPEED; gs.movers[c].direction = 1; }
        case 3: { gs.movers[c].speed = CEILSPEED; gs.movers[c].direction = 1; }
        case 4: { gs.movers[c].direction = 1; }
        case 2, 0: { remove_active_ceiling(c); }
        default: {}
      }
    } else if (res == RES_CRUSHED) {
      switch (ty) {
        case 5, 3, 2: { gs.movers[c].speed = CEILSPEED / 8; }
        default: {}
      }
    }
  }
  ret(0);
}
// T_PlatRaise (spec 08 §8.2). locals 0 mover
fn m_t_plat() {
  let p = L(0);
  let s = gs.movers[p].sector;
  let ty = gs.movers[p].mtype;
  let pc = gs.m.pc[gs.m.sp];
  if (pc == 0) {
    switch (gs.movers[p].status) {
      case 0: { moveplane(1, s, gs.movers[p].speed, gs.movers[p].high, gs.movers[p].crush, 0, 1); return; }
      case 1: { moveplane(2, s, gs.movers[p].speed, gs.movers[p].low, 0, 0, -1); return; }
      case 2: {
        gs.movers[p].count -= 1;
        if (gs.movers[p].count == 0) {
          if (gs.sectors[s].floorh == gs.movers[p].low) { gs.movers[p].status = 0; } else { gs.movers[p].status = 1; }
          secsnd(s, SFX_PSTART);
        }
      }
      default: {}
    }
    ret(0); return;
  }
  let res = gs.m.rv;
  if (pc == 1) {
    if (ty == 2 || ty == 3) { if ((gs.g.leveltime & 7) == 0) { secsnd(s, SFX_STNMOV); } }
    if (res == RES_CRUSHED && gs.movers[p].crush == 0) {
      gs.movers[p].count = gs.movers[p].wait; gs.movers[p].status = 1; secsnd(s, SFX_PSTART);
    } else if (res == RES_PASTDEST) {
      gs.movers[p].count = gs.movers[p].wait; gs.movers[p].status = 2; secsnd(s, SFX_PSTOP);
      if (ty == 1 || ty == 4 || ty == 2 || ty == 3) { remove_active_plat(p); }
    }
  } else {
    if (res == RES_PASTDEST) { gs.movers[p].count = gs.movers[p].wait; gs.movers[p].status = 2; secsnd(s, SFX_PSTOP); }
  }
  ret(0);
}

// ---------------------------------------------------------------- end of tic (spec 08 §10, §11)
fn update_specials() {
  if (gs.g.levelTimer != 0) {
    gs.g.levelTimeCount -= 1;
    if (gs.g.levelTimeCount == 0) { g_exit_level(); }
  }
  let na = tab[hdr(H_ANIMS)];
  for (var k = 0; k < na; k++) {
    let o = hdr(H_ANIMS) + 1 + 4 * k;
    let istex = tab[o]; let last = tab[o + 1]; let base = tab[o + 2]; let speed = tab[o + 3];
    let num = last - base + 1;
    if (num <= 0 || speed <= 0) { continue; }
    for (var i = base; i < base + num; i++) {
      let pic = base + ((gs.g.leveltime / speed + i) % num);
      if (istex != 0) { if (i < MAXTEXTURES) { gs.texturetranslation[i] = pic; } }
      else { if (i < MAXFLATS) { gs.flattranslation[i] = pic; } }
    }
  }
  for (var i = 0; i < min(gs.g.numscroll, 64); i++) {
    let l = gs.g.scrolllines[i];
    if (gs.lines[l].special == 48) { gs.sides[gs.lines[l].side0].textureoffset += FRACUNIT; }
  }
  for (var i = 0; i < 16; i++) {
    if (gs.g.buttons[i].btimer != 0) {
      gs.g.buttons[i].btimer -= 1;
      if (gs.g.buttons[i].btimer == 0) {
        let sd = gs.lines[gs.g.buttons[i].line].side0;
        switch (gs.g.buttons[i].where_) {
          case 0: { gs.sides[sd].toptexture = gs.g.buttons[i].btexture; }
          case 1: { gs.sides[sd].midtexture = gs.g.buttons[i].btexture; }
          case 2: { gs.sides[sd].bottomtexture = gs.g.buttons[i].btexture; }
          default: {}
        }
        s_start(SO_BUTTON + i, SFX_SWTCHN);
        gs.g.buttons[i] = Button(0, 0, 0, 0, 0);
      }
    }
  }
}
