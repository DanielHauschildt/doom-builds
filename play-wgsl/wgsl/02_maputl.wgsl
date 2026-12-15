// Chapter 05 geometry helpers (pure / leaf functions, inlined by the compiler).

const ML_BLOCKING = 1;
const ML_BLOCKMONSTERS = 2;
const ML_TWOSIDED = 4;
const ML_SECRET = 32;
const ML_SOUNDBLOCK = 64;
const ST_HORIZONTAL = 0;
const ST_VERTICAL = 1;
const ST_POSITIVE = 2;
const ST_NEGATIVE = 3;
const MAXRADIUS = 32 * FRACUNIT;
const NF_SUBSECTOR = 0x8000;

fn b2i(b: bool) -> i32 { return select(0, 1, b); }

fn P_PointOnLineSide(x: i32, y: i32, l: i32) -> i32 {
  let ldx = w.lines[l].dx; let ldy = w.lines[l].dy;
  let lx = w.lines[l].x1; let ly = w.lines[l].y1;
  if (ldx == 0) { return select(b2i(ldy < 0), b2i(ldy > 0), x <= lx); }
  if (ldy == 0) { return select(b2i(ldx > 0), b2i(ldx < 0), y <= ly); }
  let left = fixedmul(ldy >> 16u, x - lx);
  let right = fixedmul(y - ly, ldx >> 16u);
  return b2i(right >= left);
}

fn P_BoxOnLineSide(top: i32, bottom: i32, left: i32, right: i32, l: i32) -> i32 {
  let st = w.lines[l].slopetype;
  var p1 = 0; var p2 = 0;
  if (st == ST_HORIZONTAL) {
    let f = b2i(w.lines[l].dx < 0);
    p1 = b2i(top > w.lines[l].y1) ^ f; p2 = b2i(bottom > w.lines[l].y1) ^ f;
  } else if (st == ST_VERTICAL) {
    let f = b2i(w.lines[l].dy < 0);
    p1 = b2i(right < w.lines[l].x1) ^ f; p2 = b2i(left < w.lines[l].x1) ^ f;
  } else {
    let pos = st == ST_POSITIVE;
    p1 = P_PointOnLineSide(select(right, left, pos), top, l);
    p2 = P_PointOnLineSide(select(left, right, pos), bottom, l);
  }
  return select(-1, p1, p1 == p2);
}

fn P_PointOnDivlineSide(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) { return select(b2i(ldy < 0), b2i(ldy > 0), x <= lx); }
  if (ldy == 0) { return select(b2i(ldx > 0), b2i(ldx < 0), y <= ly); }
  let dx = x - lx; let dy = y - ly;
  if ((ldy ^ ldx ^ dx ^ dy) < 0) { return b2i((ldy ^ dx) < 0); }
  return b2i(fixedmul(dy >> 8u, ldx >> 8u) >= fixedmul(ldy >> 8u, dx >> 8u));
}

fn P_InterceptVector(x2: i32, y2: i32, dx2: i32, dy2: i32, x1: i32, y1: i32, dx1: i32, dy1: i32) -> i32 {
  let den = fixedmul(dy1 >> 8u, dx2) - fixedmul(dx1 >> 8u, dy2);
  if (den == 0) { return 0; }
  let num = fixedmul((x1 - x2) >> 8u, dy1) + fixedmul((y2 - y1) >> 8u, dx1);
  return fixeddiv(num, den);
}

fn P_LineOpening(l: i32) {
  if (w.lines[l].side1 == -1) { g.openrange = 0; return; }
  let f = w.lines[l].fs; let b = w.lines[l].bs;
  let ff = w.sectors[f].floorheight; let bf = w.sectors[b].floorheight;
  let top = min(w.sectors[f].ceilingheight, w.sectors[b].ceilingheight);
  let bot = max(ff, bf);
  g.opentop = top; g.openbottom = bot; g.lowfloor = min(ff, bf);
  g.openrange = top - bot;
}

fn R_PointOnSide(x: i32, y: i32, n: i32) -> i32 {
  let ldx = w.nodes[n].dx; let ldy = w.nodes[n].dy;
  let lx = w.nodes[n].x; let ly = w.nodes[n].y;
  if (ldx == 0) { return select(b2i(ldy < 0), b2i(ldy > 0), x <= lx); }
  if (ldy == 0) { return select(b2i(ldx > 0), b2i(ldx < 0), y <= ly); }
  let dx = x - lx; let dy = y - ly;
  if ((ldy ^ ldx ^ dx ^ dy) < 0) { return b2i((ldy ^ dx) < 0); }
  return b2i(fixedmul(dy, ldx >> 16u) >= fixedmul(ldy >> 16u, dx));
}

fn R_PointInSubsector(x: i32, y: i32) -> i32 {
  var n = g.numnodes - 1;
  if (n < 0) { return 0; }
  loop {
    if ((n & NF_SUBSECTOR) != 0) { break; }
    if (R_PointOnSide(x, y, n) == 0) { n = w.nodes[n].c0; } else { n = w.nodes[n].c1; }
  }
  return n & 0x7fff;
}

fn secof(m: i32) -> i32 { return w.ss[mo[m].ss].sector; }

fn P_UnsetThingPosition(m: i32) {
  let fl = mo[m].flags;
  if ((fl & MF_NOSECTOR) == 0) {
    let n = mo[m].snext; let p = mo[m].sprev;
    if (n != 0) { mo[n].sprev = p; }
    if (p != 0) { mo[p].snext = n; } else { w.sectors[secof(m)].thinglist = n; }
  }
  if ((fl & MF_NOBLOCKMAP) == 0) {
    let n = mo[m].bnext; let p = mo[m].bprev;
    if (n != 0) { mo[n].bprev = p; }
    if (p != 0) { mo[p].bnext = n; }
    else {
      let bx = (mo[m].x - g.bmaporgx) >> 23u; let by = (mo[m].y - g.bmaporgy) >> 23u;
      if (bx >= 0 && bx < g.bmapwidth && by >= 0 && by < g.bmapheight) {
        w.blocklinks[by * g.bmapwidth + bx] = n;
      }
    }
  }
}

fn P_SetThingPositionSS(m: i32, s: i32) {
  let fl = mo[m].flags;
  mo[m].ss = s;
  if ((fl & MF_NOSECTOR) == 0) {
    let sec = w.ss[s].sector;
    let h = w.sectors[sec].thinglist;
    mo[m].sprev = 0; mo[m].snext = h;
    if (h != 0) { mo[h].sprev = m; }
    w.sectors[sec].thinglist = m;
  }
  if ((fl & MF_NOBLOCKMAP) == 0) {
    let bx = (mo[m].x - g.bmaporgx) >> 23u; let by = (mo[m].y - g.bmaporgy) >> 23u;
    if (bx >= 0 && bx < g.bmapwidth && by >= 0 && by < g.bmapheight) {
      let c = by * g.bmapwidth + bx;
      let h = w.blocklinks[c];
      mo[m].bprev = 0; mo[m].bnext = h;
      if (h != 0) { mo[h].bprev = m; }
      w.blocklinks[c] = m;
    } else {
      mo[m].bnext = 0; mo[m].bprev = 0;
    }
  }
}

// ---- thinker list (th[0] is thinkercap) ----
fn P_AddThinker(t: i32, f: i32) {
  let tail = th[0].prev;
  th[tail].next = t;
  th[t].next = 0; th[t].prev = tail; th[t].func = f;
  th[0].prev = t;
}

fn newspecial(kind: i32, sec: i32) -> i32 {
  var c = g.speccur;
  for (var n = 0; n < MAXSPEC; n++) {
    c++;
    if (c >= MAXSPEC) { c = 1; }
    if (th[MAXMOBJ + c].func == FN_FREE) { break; }
  }
  g.speccur = c;
  sp[c] = Special();
  sp[c].kind = kind; sp[c].sector = sec;
  P_AddThinker(MAXMOBJ + c, kind);
  return c;
}

fn fatal(code: i32, arg: i32) {
  if (g.err == 0) { g.err = code; g.errarg = arg; }
}

// ---- sound-start events: consumed by the snd kernel in order ----
fn S_StartSound(origin: i32, sfx: i32) {
  let n = g.sndn;
  if (n < 512) {
    let l = pl[g.consoleplayer].mo;
    g.sndq[n].sfx = sfx; g.sndq[n].origin = origin;
    g.sndq[n].lx = mo[l].x; g.sndq[n].ly = mo[l].y; g.sndq[n].la = mo[l].angle; g.sndq[n].lid = l;
    if (origin >= ORG_BUTTON) {
      let i = origin - ORG_BUTTON;
      var t = 0;
      if (i < 15) { t = g.buttons[i + 1].btimer; }
      g.sndq[n].x = t; g.sndq[n].y = 0;
    } else if (origin >= ORG_SECTOR) {
      let s = origin - ORG_SECTOR;
      g.sndq[n].x = w.sectors[s].sox; g.sndq[n].y = w.sectors[s].soy;
    } else {
      g.sndq[n].x = mo[origin].x; g.sndq[n].y = mo[origin].y;
    }
    g.sndn = n + 1;
  }
}
// control events: sfx -1 = S_StopSound(origin), -2 = S_Start (level start)
fn S_Control(origin: i32, code: i32) {
  let n = g.sndn;
  if (n < 512) { g.sndq[n].sfx = code; g.sndq[n].origin = origin; g.sndn = n + 1; }
}

// P_RemoveMobj: item queue, unlink, stop sound, mark thinker removed
fn P_RemoveMobj(m: i32) {
  let fl = mo[m].flags;
  if ((fl & MF_SPECIAL) != 0 && (fl & MF_DROPPED) == 0 && mo[m].ty != MT_INV && mo[m].ty != MT_INS) {
    let h = g.iquehead;
    g.itemque[h] = MapThing(mo[m].spx, mo[m].spy, mo[m].spang, mo[m].spty, mo[m].spopt);
    g.itemtime[h] = g.leveltime;
    g.iquehead = (h + 1) & 127;
    if (g.iquehead == g.iquetail) { g.iquetail = (g.iquetail + 1) & 127; }
  }
  P_UnsetThingPosition(m);
  S_Control(m, -1);
  th[m].func = FN_REMOVED;
}

// ---- state machine ("VM") -------------------------------------------------
// WGSL has no recursion, and llvmpipe inlines every function. Re-entrant or
// large engine routines are therefore labels (q_*) of one big dispatch loop.
// A frame is FR words: [0] return label, [1..] arguments, then locals.
const FR = 20;
var<private> pc: i32;
var<private> bp: i32;
var<private> rv: i32;

fn L(k: i32) -> i32 { return g.stk[bp + k]; }
fn SL(k: i32, v: i32) { g.stk[bp + k] = v; }
fn call(f: i32, r: i32) {
  bp += FR; g.stk[bp] = r; pc = f;
  if (bp > 8100) { fatal(2, f); }
}
fn call1(f: i32, r: i32, a: i32) { g.stk[bp + FR + 1] = a; call(f, r); }
fn call2(f: i32, r: i32, a: i32, b: i32) { g.stk[bp + FR + 2] = b; call1(f, r, a); }
fn call3(f: i32, r: i32, a: i32, b: i32, c: i32) { g.stk[bp + FR + 3] = c; call2(f, r, a, b); }
fn call4(f: i32, r: i32, a: i32, b: i32, c: i32, d: i32) { g.stk[bp + FR + 4] = d; call3(f, r, a, b, c); }
fn call5(f: i32, r: i32, a: i32, b: i32, c: i32, d: i32, e: i32) { g.stk[bp + FR + 5] = e; call4(f, r, a, b, c, d); }
fn ret(v: i32) { rv = v; pc = g.stk[bp]; bp -= FR; }
