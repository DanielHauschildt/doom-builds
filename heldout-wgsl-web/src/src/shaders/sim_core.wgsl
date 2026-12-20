// sim_core.wgsl — leaf helpers shared by the simulation and level setup (spec 02, 03, 04 §3, 05 §1-2).
// GPLv2.

const ONFLOORZ: i32 = -2147483648;
const ONCEILINGZ: i32 = 2147483647;
const MAPBLOCKSHIFT: u32 = 23u;
const BOXTOP: i32 = 0; const BOXBOTTOM: i32 = 1; const BOXLEFT: i32 = 2; const BOXRIGHT: i32 = 3;

// game random (spec 02 §9)
fn p_random() -> i32 { gs.g.prndindex = (gs.g.prndindex + 1) & 255; return tab[T_RND + gs.g.prndindex]; }

fn tantoangle(i: i32) -> u32 { return u32(tab[T_ATAN + i]); }
fn slope_div(num: u32, den: u32) -> i32 {
  if (den < 512u) { return 2048; }
  let ans = (num << 3u) / (den >> 8u);
  if (ans <= 2048u) { return i32(ans); }
  return 2048;
}
// R_PointToAngle2 (spec 02 §5)
fn point_to_angle2(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
  var x = x2 - x1; var y = y2 - y1;
  if (x == 0 && y == 0) { return 0u; }
  if (x >= 0) {
    if (y >= 0) {
      if (x > y) { return tantoangle(slope_div(u32(y), u32(x))); }
      return ANG90 - 1u - tantoangle(slope_div(u32(x), u32(y)));
    }
    y = -y;
    if (x > y) { return 0u - tantoangle(slope_div(u32(y), u32(x))); }
    return ANG270 + tantoangle(slope_div(u32(x), u32(y)));
  }
  x = -x;
  if (y >= 0) {
    if (x > y) { return ANG180 - 1u - tantoangle(slope_div(u32(y), u32(x))); }
    return ANG90 + tantoangle(slope_div(u32(x), u32(y)));
  }
  y = -y;
  if (x > y) { return ANG180 + tantoangle(slope_div(u32(y), u32(x))); }
  return ANG270 - 1u - tantoangle(slope_div(u32(x), u32(y)));
}
// P_AproxDistance (spec 02 §6)
fn aprox_dist(dx0: i32, dy0: i32) -> i32 {
  let dx = iabs(dx0); let dy = iabs(dy0);
  if (dx < dy) { return dx + dy - (dx >> 1u); }
  return dx + dy - (dy >> 1u);
}

// ---- side tests (spec 05 §1)
fn point_on_line_side(x: i32, y: i32, l: i32) -> i32 {
  let ln = &gs.lines[l];
  if ((*ln).dx == 0) { if (x <= (*ln).v1x) { return select(0, 1, (*ln).dy > 0); } return select(0, 1, (*ln).dy < 0); }
  if ((*ln).dy == 0) { if (y <= (*ln).v1y) { return select(0, 1, (*ln).dx < 0); } return select(0, 1, (*ln).dx > 0); }
  let dx = x - (*ln).v1x; let dy = y - (*ln).v1y;
  let left = fixmul((*ln).dy >> 16u, dx);
  let right = fixmul(dy, (*ln).dx >> 16u);
  if (right < left) { return 0; }
  return 1;
}
fn point_on_divline_side(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) { if (x <= lx) { return select(0, 1, ldy > 0); } return select(0, 1, ldy < 0); }
  if (ldy == 0) { if (y <= ly) { return select(0, 1, ldx < 0); } return select(0, 1, ldx > 0); }
  let dx = x - lx; let dy = y - ly;
  if (((ldy ^ ldx ^ dx ^ dy) & MININT) != 0) {
    if (((ldy ^ dx) & MININT) != 0) { return 1; }
    return 0;
  }
  let left = fixmul(ldy >> 8u, dx >> 8u);
  let right = fixmul(dy >> 8u, ldx >> 8u);
  if (right < left) { return 0; }
  return 1;
}
// R_PointOnSide for splits (spec 05 §1.3)
fn point_on_node_side(x: i32, y: i32, n: i32) -> i32 {
  let nd = &lvl.nodes[n];
  let ndx = (*nd).dx; let ndy = (*nd).dy;
  if (ndx == 0) { if (x <= (*nd).x) { return select(0, 1, ndy > 0); } return select(0, 1, ndy < 0); }
  if (ndy == 0) { if (y <= (*nd).y) { return select(0, 1, ndx < 0); } return select(0, 1, ndx > 0); }
  let dx = x - (*nd).x; let dy = y - (*nd).y;
  if (((ndy ^ ndx ^ dx ^ dy) & MININT) != 0) {
    if (((ndy ^ dx) & MININT) != 0) { return 1; }
    return 0;
  }
  let left = fixmul(ndy >> 16u, dx);
  let right = fixmul(dy, ndx >> 16u);
  if (right < left) { return 0; }
  return 1;
}
fn point_in_subsector(x: i32, y: i32) -> i32 {
  if (lvl.numnodes == 0) { return 0; }
  var n = lvl.numnodes - 1;
  for (var guard = 0; guard < 4096; guard++) {
    let side = point_on_node_side(x, y, n);
    var c: i32;
    if (side == 0) { c = lvl.nodes[n].child0; } else { c = lvl.nodes[n].child1; }
    if ((c & 0x8000) != 0) { return c & 0x7fff; }
    n = c;
  }
  return 0;
}
fn sector_at(x: i32, y: i32) -> i32 { return lvl.ss[point_in_subsector(x, y)].sector; }

// P_BoxOnLineSide with gs.g.tmbbox
fn box_on_line_side(top: i32, bottom: i32, left: i32, right: i32, l: i32) -> i32 {
  let ln = &gs.lines[l];
  var p1: i32; var p2: i32;
  switch ((*ln).slopetype) {
    case 0: { // horizontal
      p1 = select(0, 1, top > (*ln).v1y); p2 = select(0, 1, bottom > (*ln).v1y);
      if ((*ln).dx < 0) { p1 ^= 1; p2 ^= 1; }
    }
    case 1: {
      p1 = select(0, 1, right < (*ln).v1x); p2 = select(0, 1, left < (*ln).v1x);
      if ((*ln).dy < 0) { p1 ^= 1; p2 ^= 1; }
    }
    case 2: { p1 = point_on_line_side(left, top, l); p2 = point_on_line_side(right, bottom, l); }
    default: { p1 = point_on_line_side(right, top, l); p2 = point_on_line_side(left, bottom, l); }
  }
  if (p1 == p2) { return p1; }
  return -1;
}
// P_LineOpening (spec 05 §1.5)
fn line_opening(l: i32) {
  if (gs.lines[l].side1 == -1) { gs.g.openrange = 0; return; }
  let f = gs.lines[l].front; let b = gs.lines[l].back;
  let fc = gs.sectors[f].ceilh; let bc = gs.sectors[b].ceilh;
  let ff = gs.sectors[f].floorh; let bf = gs.sectors[b].floorh;
  if (fc < bc) { gs.g.opentop = fc; } else { gs.g.opentop = bc; }
  if (ff > bf) { gs.g.openbottom = ff; gs.g.lowfloor = bf; } else { gs.g.openbottom = bf; gs.g.lowfloor = ff; }
  gs.g.openrange = gs.g.opentop - gs.g.openbottom;
}
// P_InterceptVector (spec 05 §1.4): trace (x,y,dx,dy) vs line (lx,ly,ldx,ldy)
fn intercept_vector(x: i32, y: i32, dx: i32, dy: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  let den = fixmul(ldy >> 8u, dx) - fixmul(ldx >> 8u, dy);
  if (den == 0) { return 0; }
  let num = fixmul((lx - x) >> 8u, ldy) + fixmul((y - ly) >> 8u, ldx);
  return fixdiv(num, den);
}

// ---- blockmap
fn cell_of(x: i32, y: i32) -> i32 {
  let bx = (x - lvl.bmaporgx) >> MAPBLOCKSHIFT; let by = (y - lvl.bmaporgy) >> MAPBLOCKSHIFT;
  if (bx < 0 || by < 0 || bx >= lvl.bmapwidth || by >= lvl.bmapheight) { return -1; }
  return by * lvl.bmapwidth + bx;
}
fn block_list_start(bx: i32, by: i32) -> i32 { return lvl.blockmap[4 + by * lvl.bmapwidth + bx]; }

// ---- object links (spec 05 §2)
fn set_thing_position(t: i32) {
  let ss = point_in_subsector(gs.mobjs[t].x, gs.mobjs[t].y);
  gs.mobjs[t].ss = ss;
  let sec = lvl.ss[ss].sector;
  gs.mobjs[t].sector = sec;
  let fl = gs.mobjs[t].flags;
  if ((fl & MF_NOT_IN_SECTOR_LIST) == 0) {
    gs.mobjs[t].sprev = -1;
    let h = gs.sectors[sec].thinglist;
    gs.mobjs[t].snext = h;
    if (h != -1) { gs.mobjs[h].sprev = t; }
    gs.sectors[sec].thinglist = t;
  }
  if ((fl & MF_NOT_IN_BLOCKMAP) == 0) {
    let c = cell_of(gs.mobjs[t].x, gs.mobjs[t].y);
    if (c >= 0) {
      gs.mobjs[t].bprev = -1;
      let h = gs.blocklinks[c];
      gs.mobjs[t].bnext = h;
      if (h != -1) { gs.mobjs[h].bprev = t; }
      gs.blocklinks[c] = t;
    } else { gs.mobjs[t].bnext = -1; gs.mobjs[t].bprev = -1; }
  }
}
fn unset_thing_position(t: i32) {
  let fl = gs.mobjs[t].flags;
  if ((fl & MF_NOT_IN_SECTOR_LIST) == 0) {
    let n = gs.mobjs[t].snext; let p = gs.mobjs[t].sprev;
    if (n != -1) { gs.mobjs[n].sprev = p; }
    if (p != -1) { gs.mobjs[p].snext = n; } else { gs.sectors[lvl.ss[gs.mobjs[t].ss].sector].thinglist = n; }
  }
  if ((fl & MF_NOT_IN_BLOCKMAP) == 0) {
    let n = gs.mobjs[t].bnext; let p = gs.mobjs[t].bprev;
    if (n != -1) { gs.mobjs[n].bprev = p; }
    if (p != -1) { gs.mobjs[p].bnext = n; }
    else {
      let c = cell_of(gs.mobjs[t].x, gs.mobjs[t].y);
      if (c >= 0) { gs.blocklinks[c] = n; }
    }
  }
}

// ---- thinker list (node 0 is the head)
fn thinker_add(node: i32, kind: i32) {
  let last = gs.thinker_prev[0];
  gs.thinker_next[last] = node; gs.thinker_prev[node] = last;
  gs.thinker_next[node] = 0; gs.thinker_prev[0] = node;
  gs.thinker_kind[node] = kind;
}
// deferred removal: the thinker loop unlinks it when it gets there (spec 04 §1.2)
fn thinker_remove(node: i32) { gs.thinker_kind[node] = -iabs(gs.thinker_kind[node]) - 100; }
fn thinker_clear_all() {
  gs.thinker_next[0] = 0; gs.thinker_prev[0] = 0;
  for (var i = 0; i < MAXMOBJS; i++) { gs.mobj_free[i] = i; gs.mobjs[i].inlevel = 0; }
  gs.mobj_free_head = 0; gs.mobj_free_tail = 0; gs.mobj_free_count = MAXMOBJS;
  for (var i = 0; i < MAXMOVERS; i++) { gs.mover_free[i] = MAXMOVERS - 1 - i; gs.movers[i].inlevel = 0; }
  gs.mover_free_count = MAXMOVERS;
}
fn mobj_alloc() -> i32 {
  if (gs.mobj_free_count <= 0) { fatal(90, 0, 0); return 0; }
  let m = gs.mobj_free[gs.mobj_free_head];
  gs.mobj_free_head = (gs.mobj_free_head + 1) % MAXMOBJS; gs.mobj_free_count -= 1;
  return m;
}
fn mobj_release(m: i32) {
  gs.mobj_free[gs.mobj_free_tail] = m; gs.mobj_free_tail = (gs.mobj_free_tail + 1) % MAXMOBJS; gs.mobj_free_count += 1;
}
fn mover_alloc(kind: i32) -> i32 {
  if (gs.mover_free_count <= 0) { fatal(91, 0, 0); return 0; }
  gs.mover_free_count -= 1;
  let m = gs.mover_free[gs.mover_free_count];
  // all values 0 at creation (spec 08 §0.4)
  gs.movers[m] = Mover();
  gs.movers[m].kind = kind; gs.movers[m].inlevel = 1;
  thinker_add(1 + MAXMOBJS + m, kind);
  return m;
}
fn mover_release(m: i32) { gs.movers[m].inlevel = 0; gs.mover_free[gs.mover_free_count] = m; gs.mover_free_count += 1; }
fn mover_remove(m: i32) { thinker_remove(1 + MAXMOBJS + m); }

// P_SpawnMobj (spec 04 §3.1); one draw
fn spawn_mobj(x: i32, y: i32, z: i32, mtype: i32) -> i32 {
  let m = mobj_alloc();
  gs.mobjs[m] = Mobj();
  let mo = &gs.mobjs[m];
  (*mo).mtype = mtype; (*mo).x = x; (*mo).y = y;
  (*mo).radius = mi(mtype, MI_RADIUS); (*mo).height = mi(mtype, MI_HEIGHT);
  (*mo).flags = mi(mtype, MI_FLAGS); (*mo).health = mi(mtype, MI_SPAWNHEALTH);
  if (gs.g.gameskill != 4) { (*mo).reactiontime = mi(mtype, MI_REACTIONTIME); }
  (*mo).lastlook = p_random() % 4;
  let st = mi(mtype, MI_SPAWNSTATE);
  (*mo).state = st; (*mo).tics = st_tics(st); (*mo).sprite = st_sprite(st); (*mo).frame = st_frame(st);
  (*mo).targ = -1; (*mo).tracer = -1; (*mo).player = -1;
  (*mo).snext = -1; (*mo).sprev = -1; (*mo).bnext = -1; (*mo).bprev = -1;
  (*mo).inlevel = 1;
  set_thing_position(m);
  let sec = gs.mobjs[m].sector;
  gs.mobjs[m].floorz = gs.sectors[sec].floorh;
  gs.mobjs[m].ceilingz = gs.sectors[sec].ceilh;
  if (z == ONFLOORZ) { gs.mobjs[m].z = gs.mobjs[m].floorz; }
  else if (z == ONCEILINGZ) { gs.mobjs[m].z = gs.mobjs[m].ceilingz - mi(mtype, MI_HEIGHT); }
  else { gs.mobjs[m].z = z; }
  thinker_add(1 + m, TK_MOBJ);
  return m;
}

// ---- sound event queue (processed in order by snd_flush, sound.wgsl)
const SO_SECTOR: i32 = 100000;
const SO_BUTTON: i32 = 200000;
const SQ_START: i32 = 1;
const SQ_STOP: i32 = 2;
const SNDQ_MAX: i32 = 256;
fn origin_pos(o: i32) -> vec2<i32> {
  if (o < 0) { return vec2<i32>(0, 0); }
  if (o < SO_SECTOR) { return vec2<i32>(gs.mobjs[o].x, gs.mobjs[o].y); }
  if (o < SO_BUTTON) { return vec2<i32>(gs.sectors[o - SO_SECTOR].sox, gs.sectors[o - SO_SECTOR].soy); }
  let i = o - SO_BUTTON;
  if (i < 15) { return vec2<i32>(gs.g.buttons[i + 1].btimer, 0); }
  return vec2<i32>(0, 0);
}
fn snd_queue(kind: i32, sfx: i32, origin: i32) {
  let n = gs.snd.qn;
  if (n >= SNDQ_MAX) { return; }
  let p = origin_pos(origin);
  gs.snd.q[n] = vec4<i32>((kind << 16) | sfx, origin, p.x, p.y);
  let lm = gs.players[gs.g.consoleplayer].mo;
  if (lm >= 0) { gs.snd.ql[n] = vec4<i32>(lm, gs.mobjs[lm].x, gs.mobjs[lm].y, i32(gs.mobjs[lm].angle)); }
  else { gs.snd.ql[n] = vec4<i32>(-1, 0, 0, 0); }
  gs.snd.qn = n + 1;
}
fn s_start(origin: i32, sfx: i32) { if (sfx > 0) { snd_queue(SQ_START, sfx, origin); } }
fn s_stop(origin: i32) { snd_queue(SQ_STOP, 0, origin); }
