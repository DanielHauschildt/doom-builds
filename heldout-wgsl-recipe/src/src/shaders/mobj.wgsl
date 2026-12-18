// mobj.wgsl — objects: geometry helpers, linking, creation, removal, thinker list, sound requests.

const ONFLOORZ: i32 = -2147483648;
const ONCEILINGZ: i32 = 2147483647;
const NF_SUBSECTOR: i32 = 0x8000;
const MAPBLOCKSHIFT: u32 = 23u;   // FRACBITS + 7
const MAXRADIUS: i32 = 2097152;   // 32 units
const GRAVITY: i32 = 65536;
const MAXMOVE: i32 = 1966080;     // 30 units
const FRICTION: i32 = 0xe800;
const STOPSPEED: i32 = 0x1000;
const VIEWHEIGHT: i32 = 2686976;  // 41 units
const MELEERANGE: i32 = 4194304;  // 64 units
const MISSILERANGE: i32 = 134217728; // 2048 units
const USERANGE: i32 = 4194304;
const FLOATSPEED: i32 = 262144;

// ---------------------------------------------------------------- geometry
fn sector_of(m: i32) -> i32 { return subsectors[mo[m].subsector].sector; }

fn R_PointOnSide(x: i32, y: i32, n: i32) -> i32 {
  let nd = nodes[n];
  if (nd.dx == 0) { if (x <= nd.x) { return select(0, 1, nd.dy > 0); } return select(0, 1, nd.dy < 0); }
  if (nd.dy == 0) { if (y <= nd.y) { return select(0, 1, nd.dx < 0); } return select(0, 1, nd.dx > 0); }
  let dx = x - nd.x; let dy = y - nd.y;
  if (((nd.dy ^ nd.dx ^ dx ^ dy) & MININT) != 0) {
    if (((nd.dy ^ dx) & MININT) != 0) { return 1; }
    return 0;
  }
  let left = FixedMul(nd.dy >> 16u, dx);
  let right = FixedMul(dy, nd.dx >> 16u);
  if (right < left) { return 0; }
  return 1;
}
fn R_PointInSubsector(x: i32, y: i32) -> i32 {
  if (G.numnodes == 0) { return 0; }
  var n = G.numnodes - 1;
  while ((n & NF_SUBSECTOR) == 0) { if (wd(40038)) { break; }
    n = nodes[n].children[R_PointOnSide(x, y, n)];
  }
  return n & ~NF_SUBSECTOR;
}
fn P_PointOnLineSide(x: i32, y: i32, l: i32) -> i32 {
  let ln = lines[l]; let v = vertexes[ln.v1];
  if (ln.dx == 0) { if (x <= v.x) { return select(0, 1, ln.dy > 0); } return select(0, 1, ln.dy < 0); }
  if (ln.dy == 0) { if (y <= v.y) { return select(0, 1, ln.dx < 0); } return select(0, 1, ln.dx > 0); }
  let dx = x - v.x; let dy = y - v.y;
  let left = FixedMul(ln.dy >> 16u, dx);
  let right = FixedMul(dy, ln.dx >> 16u);
  if (right < left) { return 0; }
  return 1;
}
fn P_BoxOnLineSide(top: i32, bottom: i32, left: i32, right: i32, l: i32) -> i32 {
  let ln = lines[l]; let v = vertexes[ln.v1];
  var p1 = 0; var p2 = 0;
  switch (ln.slopetype) {
    case 0: { // horizontal
      p1 = select(0, 1, top > v.y); p2 = select(0, 1, bottom > v.y);
      if (ln.dx < 0) { p1 = p1 ^ 1; p2 = p2 ^ 1; }
    }
    case 1: { // vertical
      p1 = select(0, 1, right < v.x); p2 = select(0, 1, left < v.x);
      if (ln.dy < 0) { p1 = p1 ^ 1; p2 = p2 ^ 1; }
    }
    case 2: { p1 = P_PointOnLineSide(left, top, l); p2 = P_PointOnLineSide(right, bottom, l); }
    default: { p1 = P_PointOnLineSide(right, top, l); p2 = P_PointOnLineSide(left, bottom, l); }
  }
  if (p1 == p2) { return p1; }
  return -1;
}
// divline side test (chapter 05 §1.2)
fn P_PointOnDivlineSide(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) { if (x <= lx) { return select(0, 1, ldy > 0); } return select(0, 1, ldy < 0); }
  if (ldy == 0) { if (y <= ly) { return select(0, 1, ldx < 0); } return select(0, 1, ldx > 0); }
  let dx = x - lx; let dy = y - ly;
  if (((ldy ^ ldx ^ dx ^ dy) & MININT) != 0) {
    if (((ldy ^ dx) & MININT) != 0) { return 1; }
    return 0;
  }
  let left = FixedMul(ldy >> 8u, dx >> 8u);
  let right = FixedMul(dy >> 8u, ldx >> 8u);
  if (right < left) { return 0; }
  return 1;
}
// crossing fraction of the trace (x,y,dx,dy) with the divline (u,v,r,s)  chapter 05 §1.4
fn P_InterceptVector(x: i32, y: i32, dx: i32, dy: i32, u: i32, v: i32, r: i32, s: i32) -> i32 {
  let den = FixedMul(s >> 8u, dx) - FixedMul(r >> 8u, dy);
  if (den == 0) { return 0; }
  let num = FixedMul((u - x) >> 8u, s) + FixedMul((y - v) >> 8u, r);
  return FixedDiv(num, den);
}
fn P_LineOpening(l: i32) {
  let ln = lines[l];
  if (ln.side1 == -1) { G.openrange = 0; return; }
  let f = sectors[ln.frontsector]; let b = sectors[ln.backsector];
  if (f.ceilingheight < b.ceilingheight) { G.opentop = f.ceilingheight; } else { G.opentop = b.ceilingheight; }
  if (f.floorheight > b.floorheight) { G.openbottom = f.floorheight; G.lowfloor = b.floorheight; }
  else { G.openbottom = b.floorheight; G.lowfloor = f.floorheight; }
  G.openrange = G.opentop - G.openbottom;
}

// ---------------------------------------------------------------- linking
fn blockcell_of(x: i32, y: i32) -> i32 {
  let bx = (x - G.bmaporgx) >> MAPBLOCKSHIFT;
  let by = (y - G.bmaporgy) >> MAPBLOCKSHIFT;
  if (bx >= 0 && bx < G.bmapwidth && by >= 0 && by < G.bmapheight) { return by * G.bmapwidth + bx; }
  return -1;
}
fn P_SetThingPosition(t: i32) {
  let ss = R_PointInSubsector(mo[t].x, mo[t].y);
  mo[t].subsector = ss;
  let fl = mo[t].flags;
  if ((fl & MF_NOT_IN_SECTOR_LIST) == 0) {
    let sec = subsectors[ss].sector;
    mo[t].sprev = -1;
    let h = sectors[sec].thinglist;
    mo[t].snext = h;
    if (h != -1) { mo[h].sprev = t; }
    sectors[sec].thinglist = t;
  }
  if ((fl & MF_NOT_IN_BLOCKMAP) == 0) {
    let c = blockcell_of(mo[t].x, mo[t].y);
    if (c >= 0) {
      mo[t].bprev = -1;
      let h = MA[MA_BLOCKLINKS + c];
      mo[t].bnext = h;
      if (h != -1) { mo[h].bprev = t; }
      MA[MA_BLOCKLINKS + c] = t;
    } else { mo[t].bnext = -1; mo[t].bprev = -1; }
  }
}
fn P_UnsetThingPosition(t: i32) {
  let fl = mo[t].flags;
  if ((fl & MF_NOT_IN_SECTOR_LIST) == 0) {
    let sn = mo[t].snext; let spv = mo[t].sprev;
    if (sn != -1) { mo[sn].sprev = spv; }
    if (spv != -1) { mo[spv].snext = sn; }
    else { sectors[subsectors[mo[t].subsector].sector].thinglist = sn; }
  }
  if ((fl & MF_NOT_IN_BLOCKMAP) == 0) {
    let bn = mo[t].bnext; let bp = mo[t].bprev;
    if (bn != -1) { mo[bn].bprev = bp; }
    if (bp != -1) { mo[bp].bnext = bn; }
    else {
      let c = blockcell_of(mo[t].x, mo[t].y);
      if (c >= 0) { MA[MA_BLOCKLINKS + c] = bn; }
    }
  }
}

// ---------------------------------------------------------------- thinker list (objects: id < MAXMOBJ, movers: MAXMOBJ + n)
fn th_next(id: i32) -> i32 { if (id < MAXMOBJ) { return mo[id].tnext; } return mv[id - MAXMOBJ].tnext; }
fn th_prev(id: i32) -> i32 { if (id < MAXMOBJ) { return mo[id].tprev; } return mv[id - MAXMOBJ].tprev; }
fn th_set_next(id: i32, v: i32) { if (id < MAXMOBJ) { mo[id].tnext = v; } else { mv[id - MAXMOBJ].tnext = v; } }
fn th_set_prev(id: i32, v: i32) { if (id < MAXMOBJ) { mo[id].tprev = v; } else { mv[id - MAXMOBJ].tprev = v; } }
fn P_AddThinker(id: i32) {
  th_set_next(id, -1);
  th_set_prev(id, G.th_tail);
  if (G.th_tail != -1) { th_set_next(G.th_tail, id); } else { G.th_head = id; }
  G.th_tail = id;
}
fn th_unlink(id: i32) {
  let n = th_next(id); let p = th_prev(id);
  if (p != -1) { th_set_next(p, n); } else { G.th_head = n; }
  if (n != -1) { th_set_prev(n, p); } else { G.th_tail = p; }
  if (id >= MAXMOBJ) { mv[id - MAXMOBJ].kind = TK_NONE; mv[id - MAXMOBJ].pad = G.mover_free; G.mover_free = id - MAXMOBJ; }
  else { mo[id].removed = 2; }
}
fn P_InitThinkers() {
  G.th_head = -1; G.th_tail = -1; G.nummobj = 0; G.mobj_scan = 0; G.mover_free = -1; G.nummover = 0;
}
fn new_mover(kind: i32) -> i32 {
  var i = G.mover_free;
  if (i != -1) { G.mover_free = mv[i].pad; }
  else { i = G.nummover; if (i >= MAXMOVER) { fatal_error_code(9002); return 0; } G.nummover = i + 1; }
  var m: Mover;
  m.kind = kind; m.removed = 0;
  mv[i] = m;
  P_AddThinker(MAXMOBJ + i);
  return i;
}
fn remove_mover(i: i32) { mv[i].removed = 1; }

// ---------------------------------------------------------------- sound requests (handled in order by the sound module)
const SR_START: i32 = 1;
const SR_STOP: i32 = 2;
const ORG_SECTOR: i32 = 65536;     // origin id of a sector's sound point: ORG_SECTOR + sector
const ORG_BUTTON: i32 = 70000;     // origin id of a returning switch place
fn snd_push(kind: i32, sfx: i32, org: i32, x: i32, y: i32) {
  let n = G.snd_n;
  if (n >= 512) { return; }
  G.snd_q[n] = vec4<i32>(kind | (sfx << 8u), org, x, y);
  let lp = G.players[G.consoleplayer].mo;
  if (lp >= 0) { G.snd_l[n] = vec4<i32>(mo[lp].x, mo[lp].y, bitcast<i32>(mo[lp].angle), lp); }
  else { G.snd_l[n] = vec4<i32>(0, 0, 0, -1); }
  G.snd_n = n + 1;
}
fn S_StartSound(m: i32, sfx: i32) {
  if (sfx <= 0) { return; }
  if (m < 0) { snd_push(SR_START, sfx, -1, 0, 0); return; }
  snd_push(SR_START, sfx, m, mo[m].x, mo[m].y);
}
fn S_StartSectorSound(sec: i32, sfx: i32) {
  snd_push(SR_START, sfx, ORG_SECTOR + sec, sectors[sec].soundorg_x, sectors[sec].soundorg_y);
}
fn S_StopSound(m: i32) { snd_push(SR_STOP, 0, m, 0, 0); }

// ---------------------------------------------------------------- creation and removal
fn alloc_mobj() -> i32 {
  if (G.nummobj < MAXMOBJ) { let i = G.nummobj; G.nummobj = i + 1; return i; }
  // pool exhausted: reuse the oldest removed slot
  for (var k = 0; k < MAXMOBJ; k++) {
    let i = (G.mobj_scan + k) % MAXMOBJ;
    if (mo[i].removed == 2) { G.mobj_scan = (i + 1) % MAXMOBJ; return i; }
  }
  fatal_error_code(9003);
  return 0;
}
fn P_SpawnMobj(x: i32, y: i32, z: i32, t: i32) -> i32 {
  let m = alloc_mobj();
  var o: Mobj;
  o.mtype = t; o.x = x; o.y = y;
  o.radius = info(t, MI_RADIUS); o.height = info(t, MI_HEIGHT);
  o.flags = info(t, MI_FLAGS); o.health = info(t, MI_SPAWNHEALTH);
  if (G.gameskill != 4) { o.reactiontime = info(t, MI_REACTIONTIME); }
  o.targ = -1; o.tracer = -1; o.player = -1;
  o.snext = -1; o.sprev = -1; o.bnext = -1; o.bprev = -1;
  o.movedir = 0;
  mo[m] = o;
  mo[m].lastlook = P_Random() % 4;
  let st = info(t, MI_SPAWNSTATE);
  mo[m].state = st; mo[m].tics = st_tics(st); mo[m].sprite = st_sprite(st); mo[m].frame = st_frame(st);
  P_SetThingPosition(m);
  let sec = sector_of(m);
  mo[m].floorz = sectors[sec].floorheight;
  mo[m].ceilingz = sectors[sec].ceilingheight;
  if (z == ONFLOORZ) { mo[m].z = mo[m].floorz; }
  else if (z == ONCEILINGZ) { mo[m].z = mo[m].ceilingz - info(t, MI_HEIGHT); }
  else { mo[m].z = z; }
  P_AddThinker(m);
  return m;
}
fn P_RemoveMobj(m: i32) {
  let fl = mo[m].flags;
  if ((fl & MF_PICKUP) != 0 && (fl & MF_DROPPED) == 0 && mo[m].mtype != MT_INVULNERABILITY && mo[m].mtype != MT_PARTIAL_INVISIBILITY) {
    let h = G.iquehead;
    G.itemrespawnque[h * 5] = mo[m].sp_x; G.itemrespawnque[h * 5 + 1] = mo[m].sp_y; G.itemrespawnque[h * 5 + 2] = mo[m].sp_angle;
    G.itemrespawnque[h * 5 + 3] = mo[m].sp_type; G.itemrespawnque[h * 5 + 4] = mo[m].sp_options;
    G.itemrespawntime[h] = G.leveltime;
    G.iquehead = (h + 1) & 127;
    if (G.iquehead == G.iquetail) { G.iquetail = (G.iquetail + 1) & 127; }
  }
  P_UnsetThingPosition(m);
  S_StopSound(m);
  mo[m].removed = 1;
}
// leaf state change for states known to have no action (puffs, blood, explosions)
fn set_state_noaction(m: i32, s_in: i32) -> bool {
  var s = s_in;
  for (var guard = 0; guard < 1000; guard++) {
    if (s == 0) { mo[m].state = 0; P_RemoveMobj(m); return false; }
    mo[m].state = s; mo[m].tics = st_tics(s); mo[m].sprite = st_sprite(s); mo[m].frame = st_frame(s);
    if (mo[m].tics != 0) { return true; }
    s = st_next(s);
  }
  return true;
}
fn P_SpawnPuff(x: i32, y: i32, z_in: i32) {
  let z = z_in + (P_SubRandom() << 10u);
  let th = P_SpawnMobj(x, y, z, MT_BULLET_PUFF);
  mo[th].momz = FRACUNIT;
  mo[th].tics = mo[th].tics - (P_Random() & 3);
  if (mo[th].tics < 1) { mo[th].tics = 1; }
  if (G.attackrange == MELEERANGE) { set_state_noaction(th, S_BULLET_PUFF_3); }
}
fn P_SpawnBlood(x: i32, y: i32, z_in: i32, damage: i32) {
  let z = z_in + (P_SubRandom() << 10u);
  let th = P_SpawnMobj(x, y, z, MT_BLOOD);
  mo[th].momz = FRACUNIT * 2;
  mo[th].tics = mo[th].tics - (P_Random() & 3);
  if (mo[th].tics < 1) { mo[th].tics = 1; }
  if (damage <= 12 && damage >= 9) { set_state_noaction(th, S_BLOOD_2); }
  else if (damage < 9) { set_state_noaction(th, S_BLOOD_3); }
}
fn ang_of_deg(deg: i32) -> u32 { return bitcast<u32>(ANG45) * u32(deg / 45); }
