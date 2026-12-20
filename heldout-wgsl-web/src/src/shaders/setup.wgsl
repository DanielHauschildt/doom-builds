// setup.wgsl — loading a level (spec 01 §4.2, 03 §2-3, 04 §5, §7, 08 §12). Runs in its own pipeline
// when gs.g.levelload == 1.  GPLv2.

fn lumpw(l: i32) -> i32 { return lump_ofs(l); }


fn mapthing_at(base: i32, i: i32) -> MapThing {
  let o = base + 10 * i;
  return MapThing(ws16(o), ws16(o + 2), ws16(o + 4), ws16(o + 6), ws16(o + 8));
}

// P_SpawnMapThing (spec 04 §5.2)
fn spawn_map_thing(mt: MapThing) {
  if (mt.ttype == 11) {
    if (gs.g.numdmstarts < 10) { gs.g.dmstarts[gs.g.numdmstarts] = mt; gs.g.numdmstarts += 1; }
    return;
  }
  if (mt.ttype <= 0) { return; }
  if (mt.ttype <= 4) {
    gs.g.playerstarts[mt.ttype - 1] = mt; gs.g.havestart[mt.ttype - 1] = 1;
    if (gs.g.deathmatch == 0) { spawn_player(mt); }
    return;
  }
  if (gs.g.netgame == 0 && (mt.options & 16) != 0) { return; }
  var bit: i32;
  if (gs.g.gameskill == 0) { bit = 1; } else if (gs.g.gameskill == 4) { bit = 4; } else { bit = 1 << u32((gs.g.gameskill - 1) & 31); }
  if ((mt.options & bit) == 0) { return; }
  var i = 0;
  for (; i < NUMMOBJTYPES; i++) { if (mi(i, MI_DOOMEDNUM) == mt.ttype) { break; } }
  if (i == NUMMOBJTYPES) { fatal(93, mt.ttype, mt.x); return; }
  if (gs.g.deathmatch != 0 && (mi(i, MI_FLAGS) & MF_NOT_IN_DEATHMATCH) != 0) { return; }
  if (gs.g.nomonsters != 0 && (i == MT_LOST_SOUL || (mi(i, MI_FLAGS) & MF_COUNTS_AS_KILL) != 0)) { return; }
  var z = ONFLOORZ;
  if ((mi(i, MI_FLAGS) & MF_HANGS_FROM_CEILING) != 0) { z = ONCEILINGZ; }
  let mo = spawn_mobj(mt.x << 16u, mt.y << 16u, z, i);
  gs.mobjs[mo].sp_x = mt.x; gs.mobjs[mo].sp_y = mt.y; gs.mobjs[mo].sp_angle = mt.angle; gs.mobjs[mo].sp_type = mt.ttype; gs.mobjs[mo].sp_options = mt.options;
  if (gs.mobjs[mo].tics > 0) { gs.mobjs[mo].tics = 1 + (p_random() % gs.mobjs[mo].tics); }
  if ((gs.mobjs[mo].flags & MF_COUNTS_AS_KILL) != 0) { gs.g.totalkills += 1; }
  if ((gs.mobjs[mo].flags & MF_COUNTS_AS_ITEM) != 0) { gs.g.totalitems += 1; }
  gs.mobjs[mo].angle = ANG45 * u32(mt.angle / 45);
  if ((mt.options & 8) != 0) { gs.mobjs[mo].flags |= MF_AMBUSH; }
}

// deathmatch start while loading (spec 04 §7.3, last paragraph)
fn dm_spawn_at_load(p: i32) {
  if (gs.g.numdmstarts < 4) { fatal(94, gs.g.numdmstarts, 0); return; }
  for (var j = 0; j < 20; j++) {
    let i = p_random() % gs.g.numdmstarts;
    let s = gs.g.dmstarts[i];
    var free = true;
    for (var q = 0; q < p; q++) {
      if (gs.g.playeringame[q] == 0) { continue; }
      let m = gs.players[q].mo;
      if (m >= 0 && gs.mobjs[m].x == (s.x << 16u) && gs.mobjs[m].y == (s.y << 16u)) { free = false; break; }
    }
    if (free) { var mt = s; mt.ttype = p + 1; spawn_player(mt); return; }
  }
  if (gs.g.havestart[p] == 0) { fatal(95, p, 0); return; }
  spawn_player(gs.g.playerstarts[p]);
}

fn load_level() {
  let key = gs.g.gamemap;
  var mkey = key;
  if (!commercial()) { mkey = gs.g.gameepisode * 10 + gs.g.gamemap; }
  let mh = hdr(H_MAPS) + 3 * mkey;
  let ml = tab[mh];
  if (mkey < 0 || mkey >= 64 || ml < 0) { fatal(96, gs.g.gameepisode, gs.g.gamemap); return; }
  let sidetex = tab[mh + 1]; let secflat = tab[mh + 2];
  lvl.mapnum = gs.g.gamemap;

  // G_DoLoadLevel (spec 01 §4.2)
  gs.g.gamestate = GS_LEVEL;
  for (var i = 0; i < 4; i++) {
    if (gs.g.playeringame[i] != 0 && gs.players[i].playerstate == PST_DEAD) { gs.players[i].playerstate = PST_REBORN; }
    for (var k = 0; k < 4; k++) { gs.players[i].frags[k] = 0; }
  }
  // P_SetupLevel (spec 03 §3)
  gs.g.totalkills = 0; gs.g.totalitems = 0; gs.g.totalsecret = 0;
  gs.g.wm_maxfrags = 0; gs.g.wm_partime = 180;
  for (var i = 0; i < 4; i++) { gs.players[i].killcount = 0; gs.players[i].secretcount = 0; gs.players[i].itemcount = 0; gs.players[i].turbo_mark = 0; }
  gs.players[gs.g.consoleplayer].viewz = 1;
  gs.g.req_sndstart = 1;   // S_Start: stop all sounds, start the level music (sound.wgsl)
  thinker_clear_all();
  gs.g.leveltime = 0;

  // vertexes
  let lv = ml + 4;
  let nv = lump_size(lv) / 4; lvl.numverts = nv;
  for (var i = 0; i < nv; i++) { let o = lumpw(lv) + 4 * i; lvl.verts[i] = vec2<i32>(ws16(o) << 16u, ws16(o + 2) << 16u); }
  // sectors
  let lsec = ml + 8;
  let ns = lump_size(lsec) / 26; lvl.numsectors = ns;
  for (var i = 0; i < ns; i++) {
    let o = lumpw(lsec) + 26 * i;
    var s = Sector();
    s.floorh = ws16(o) << 16u; s.ceilh = ws16(o + 2) << 16u;
    s.floorpic = tab[secflat + 2 * i]; s.ceilpic = tab[secflat + 2 * i + 1];
    s.light = ws16(o + 20); s.special = ws16(o + 22); s.tag = ws16(o + 24);
    s.thinglist = -1; s.specialdata = -1; s.soundtarget = -1;
    gs.sectors[i] = s;
  }
  // the made-up sector of two-sided wall pieces without a back side (spec 03 §2.5)
  var d = Sector(); d.floorh = 1675863; d.ceilh = 7341812; d.thinglist = -1; d.specialdata = -1; d.soundtarget = -1;
  gs.sectors[MAXSECTORS - 1] = d;
  // sides
  let lsd = ml + 3;
  let nsd = lump_size(lsd) / 30; lvl.numsides = nsd;
  for (var i = 0; i < nsd; i++) {
    let o = lumpw(lsd) + 30 * i;
    var s = Side();
    s.textureoffset = ws16(o) << 16u; s.rowoffset = ws16(o + 2) << 16u;
    s.toptexture = tab[sidetex + 3 * i]; s.bottomtexture = tab[sidetex + 3 * i + 1]; s.midtexture = tab[sidetex + 3 * i + 2];
    s.sector = ws16(o + 28);
    gs.sides[i] = s;
  }
  // lines
  let lld = ml + 2;
  let nl = lump_size(lld) / 14; lvl.numlines = nl;
  for (var i = 0; i < nl; i++) {
    let o = lumpw(lld) + 14 * i;
    var l = Line();
    l.flags = ws16(o + 4); l.special = ws16(o + 6); l.tag = ws16(o + 8);
    let v1 = wu16(o); let v2 = wu16(o + 2);
    l.v1 = v1; l.v2 = v2;
    l.v1x = lvl.verts[v1].x; l.v1y = lvl.verts[v1].y; l.v2x = lvl.verts[v2].x; l.v2y = lvl.verts[v2].y;
    l.dx = l.v2x - l.v1x; l.dy = l.v2y - l.v1y;
    if (l.dx == 0) { l.slopetype = ST_VERTICAL; }
    else if (l.dy == 0) { l.slopetype = ST_HORIZONTAL; }
    else if (fixdiv(l.dy, l.dx) > 0) { l.slopetype = ST_POSITIVE; }
    else { l.slopetype = ST_NEGATIVE; }
    if (l.v1x < l.v2x) { l.bb_left = l.v1x; l.bb_right = l.v2x; } else { l.bb_left = l.v2x; l.bb_right = l.v1x; }
    if (l.v1y < l.v2y) { l.bb_bottom = l.v1y; l.bb_top = l.v2y; } else { l.bb_bottom = l.v2y; l.bb_top = l.v1y; }
    l.side0 = ws16(o + 10); l.side1 = ws16(o + 12);
    if (l.side0 != -1) { l.front = gs.sides[l.side0].sector; } else { l.front = -1; fatal(97, i, 0); }
    if (l.side1 != -1) { l.back = gs.sides[l.side1].sector; } else { l.back = -1; }
    gs.lines[i] = l;
  }
  // subsectors
  let lss = ml + 6;
  let nss = lump_size(lss) / 4; lvl.numss = nss;
  for (var i = 0; i < nss; i++) { let o = lumpw(lss) + 4 * i; lvl.ss[i] = Subsector(wu16(o), wu16(o + 2), 0, 0); }
  // nodes
  let lnd = ml + 7;
  let nn = lump_size(lnd) / 28; lvl.numnodes = nn;
  for (var i = 0; i < nn; i++) {
    let o = lumpw(lnd) + 28 * i;
    var n = Node();
    n.x = ws16(o) << 16u; n.y = ws16(o + 2) << 16u; n.dx = ws16(o + 4) << 16u; n.dy = ws16(o + 6) << 16u;
    for (var k = 0; k < 8; k++) { n.bbox[k] = ws16(o + 8 + 2 * k) << 16u; }
    n.child0 = wu16(o + 24); n.child1 = wu16(o + 26);
    lvl.nodes[i] = n;
  }
  // segs
  let lsg = ml + 5;
  let nsg = lump_size(lsg) / 12; lvl.numsegs = nsg;
  for (var i = 0; i < nsg; i++) {
    let o = lumpw(lsg) + 12 * i;
    var s = Seg();
    let v1 = wu16(o); let v2 = wu16(o + 2);
    s.v1x = lvl.verts[v1].x; s.v1y = lvl.verts[v1].y; s.v2x = lvl.verts[v2].x; s.v2y = lvl.verts[v2].y;
    s.angle = u32(ws16(o + 4) << 16u);
    s.line = wu16(o + 6);
    s.side = ws16(o + 8);
    s.offset = ws16(o + 10) << 16u;
    var sn = gs.lines[s.line].side0; var on = gs.lines[s.line].side1;
    if (s.side != 0) { sn = gs.lines[s.line].side1; on = gs.lines[s.line].side0; }
    if (sn == -1) { fatal(98, i, 0); }
    s.sidenum = sn;
    s.front = gs.sides[sn].sector;
    if ((gs.lines[s.line].flags & ML_TWOSIDED) != 0) {
      if (on == -1) { s.back = MAXSECTORS - 1; } else { s.back = gs.sides[on].sector; }
    } else { s.back = -1; }
    lvl.segs[i] = s;
  }
  // blockmap
  let lbm = ml + 10;
  let nbm = lump_size(lbm) / 2; lvl.numblockmap = nbm;
  if (nbm > MAXBLOCKMAP) { fatal(99, nbm, 0); return; }
  for (var i = 0; i < nbm; i++) { lvl.blockmap[i] = ws16(lumpw(lbm) + 2 * i); }
  lvl.bmaporgx = lvl.blockmap[0] << 16u; lvl.bmaporgy = lvl.blockmap[1] << 16u;
  lvl.bmapwidth = lvl.blockmap[2]; lvl.bmapheight = lvl.blockmap[3];
  let ncells = lvl.bmapwidth * lvl.bmapheight;
  if (ncells > MAXCELLS) { fatal(100, ncells, 0); return; }
  for (var i = 0; i < ncells; i++) { gs.blocklinks[i] = -1; }

  // P_GroupLines
  for (var i = 0; i < nss; i++) {
    let sg = lvl.ss[i].firstline;
    lvl.ss[i].sector = gs.sides[lvl.segs[sg].sidenum].sector;
  }
  for (var i = 0; i < ns; i++) { gs.sectors[i].linecount = 0; }
  var total = 0;
  for (var i = 0; i < nl; i++) {
    let f = gs.lines[i].front; let b = gs.lines[i].back;
    gs.sectors[f].linecount += 1; total += 1;
    if (b != -1 && b != f) { gs.sectors[b].linecount += 1; total += 1; }
  }
  if (total > MAXLINEBUF) { fatal(101, total, 0); return; }
  lvl.linebufcount = total;
  var off = 0;
  for (var i = 0; i < ns; i++) {
    gs.sectors[i].lineoff = off; off += gs.sectors[i].linecount;
    gs.sectors[i].linecount = 0;
    // bbox: top, bottom, left, right (M_ClearBox)
    gs.sectors[i].bb_top = MININT; gs.sectors[i].bb_right = MININT; gs.sectors[i].bb_bottom = MAXINT; gs.sectors[i].bb_left = MAXINT;
  }
  for (var i = 0; i < nl; i++) {
    let f = gs.lines[i].front; let b = gs.lines[i].back;
    for (var side = 0; side < 2; side++) {
      var s = f; if (side == 1) { s = b; if (b == -1 || b == f) { break; } }
      lvl.linebuf[gs.sectors[s].lineoff + gs.sectors[s].linecount] = i; gs.sectors[s].linecount += 1;
      for (var v = 0; v < 2; v++) {
        var x = gs.lines[i].v1x; var y = gs.lines[i].v1y;
        if (v == 1) { x = gs.lines[i].v2x; y = gs.lines[i].v2y; }
        if (x < gs.sectors[s].bb_left) { gs.sectors[s].bb_left = x; } else if (x > gs.sectors[s].bb_right) { gs.sectors[s].bb_right = x; }
        if (y < gs.sectors[s].bb_bottom) { gs.sectors[s].bb_bottom = y; } else if (y > gs.sectors[s].bb_top) { gs.sectors[s].bb_top = y; }
      }
    }
  }
  for (var i = 0; i < ns; i++) {
    let s = &gs.sectors[i];
    if ((*s).linecount == 0) { (*s).sox = 0; (*s).soy = 0; }
    else { (*s).sox = ((*s).bb_right + (*s).bb_left) / 2; (*s).soy = ((*s).bb_top + (*s).bb_bottom) / 2; }
    let top = (*s).bb_top; let bottom = (*s).bb_bottom; let left = (*s).bb_left; let right = (*s).bb_right;
    var b = (top - lvl.bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT; if (b >= lvl.bmapheight) { b = lvl.bmapheight - 1; }
    (*s).bb_top = b;
    b = (bottom - lvl.bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT; if (b < 0) { b = 0; }
    (*s).bb_bottom = b;
    b = (right - lvl.bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT; if (b >= lvl.bmapwidth) { b = lvl.bmapwidth - 1; }
    (*s).bb_right = b;
    b = (left - lvl.bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT; if (b < 0) { b = 0; }
    (*s).bb_left = b;
  }
  // reject (with the bytes that follow a short table, spec 03 §2.9)
  let lrj = ml + 9;
  let rsize = lump_size(lrj);
  let need = (ns * ns + 7) / 8;
  lvl.rejectbytes = need;
  let nwords = min((max(need, rsize) + 16 + 3) / 4 + 1, MAXREJECTWORDS);
  for (var w = 0; w < nwords; w++) {
    var v = 0u;
    for (var k = 0; k < 4; k++) {
      let bi = w * 4 + k;
      var b = 0;
      if (bi < rsize) { b = wbyte(lumpw(lrj) + bi); }
      else {
        let q = bi - rsize;
        let n4 = 4 * total + 24;
        if (q < 4) { b = (n4 >> u32(8 * q)) & 255; }
        else if (q == 8) { b = 50; }
        else if (q == 12) { b = 0x11; } else if (q == 13) { b = 0x4A; } else if (q == 14) { b = 0x1D; }
      }
      v |= u32(b) << u32(8 * k);
    }
    lvl.reject[w] = v;
  }
  gs.g.bodyqueslot = 0;
  gs.g.numdmstarts = 0;
  // things
  let lth = ml + 1;
  let nth = lump_size(lth) / 10;
  for (var i = 0; i < nth; i++) {
    let mt = mapthing_at(lumpw(lth), i);
    if (!commercial()) {
      let t = mt.ttype;
      if (t == 68 || t == 64 || t == 88 || t == 89 || t == 69 || t == 67 || t == 71 || t == 65 || t == 66 || t == 84) { break; }
    }
    spawn_map_thing(mt);
    if (gs.g.error != 0) { return; }
  }
  if (gs.g.deathmatch != 0) {
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] != 0) { gs.players[i].mo = -1; dm_spawn_at_load(i); }
    }
  } else {
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] != 0 && gs.g.havestart[i] == 0) { fatal(102, i, 0); }
    }
  }
  gs.g.iquehead = 0; gs.g.iquetail = 0;
  // P_SpawnSpecials (spec 08 §12)
  if (gs.g.deathmatch != 0 && gs.g.levelTimer != 0) { gs.g.levelTimeCount = gs.g.levelTimer * 60 * 35; } else { gs.g.levelTimeCount = 0; }
  for (var i = 0; i < ns; i++) {
    let sp = gs.sectors[i].special;
    if (sp == 0) { continue; }
    switch (sp) {
      case 1: { spawn_light_flash(i); }
      case 2: { spawn_strobe_flash(i, 15, false); }
      case 3: { spawn_strobe_flash(i, 35, false); }
      case 4: { spawn_strobe_flash(i, 15, false); gs.sectors[i].special = 4; }
      case 8: { spawn_glowing_light(i); }
      case 9: { gs.g.totalsecret += 1; }
      case 10: {
        let m = mover_alloc(TK_DOOR);
        gs.sectors[i].specialdata = m; gs.sectors[i].special = 0;
        gs.movers[m].sector = i; gs.movers[m].direction = 0; gs.movers[m].mtype = 0;
        gs.movers[m].speed = 2 * FRACUNIT; gs.movers[m].count = 30 * 35;
      }
      case 12: { spawn_strobe_flash(i, 35, true); }
      case 13: { spawn_strobe_flash(i, 15, true); }
      case 14: {
        let m = mover_alloc(TK_DOOR);
        gs.sectors[i].specialdata = m; gs.sectors[i].special = 0;
        gs.movers[m].sector = i; gs.movers[m].direction = 2; gs.movers[m].mtype = 4;
        gs.movers[m].speed = 2 * FRACUNIT;
        gs.movers[m].high = find_lowest_ceiling_surrounding(i) - 4 * FRACUNIT;
        gs.movers[m].wait = 150; gs.movers[m].count = 5 * 60 * 35;
      }
      case 17: { spawn_fire_flicker(i); }
      default: { }
    }
  }
  gs.g.numscroll = 0;
  for (var i = 0; i < nl; i++) {
    if (gs.lines[i].special == 48) {
      if (gs.g.numscroll >= 64) { fatal(103, i, 0); break; }
      gs.g.scrolllines[gs.g.numscroll] = i; gs.g.numscroll += 1;
    }
  }
  for (var i = 0; i < 30; i++) { gs.g.activeceilings[i] = -1; gs.g.activeplats[i] = -1; }
  for (var i = 0; i < 16; i++) { gs.g.buttons[i] = Button(-1, 0, 0, 0, -1); }

  // rest of G_DoLoadLevel
  gs.g.displayplayer = gs.g.consoleplayer;
  gs.g.gameaction = GA_NOTHING;
  for (var i = 0; i < 256; i++) { gs.g.gamekeydown[i] = 0; }
  gs.g.mousex = 0; gs.g.mousey = 0;
  gs.g.mousebuttons[0] = 0; gs.g.mousebuttons[1] = 0; gs.g.mousebuttons[2] = 0;
  gs.g.sendpause = 0; gs.g.sendsave = 0; gs.g.paused = 0;
  gs.g.req_wipe = 1;
}

@compute @workgroup_size(1) fn main() {
  if (gs.g.levelload != 1 || gs.g.error != 0) { return; }
  load_level();
  gs.g.levelload = 2;
  io.error = gs.g.error; io.errarg[0] = gs.g.errarg[0]; io.errarg[1] = gs.g.errarg[1];
}
