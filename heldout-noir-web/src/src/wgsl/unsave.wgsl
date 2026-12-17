// ---- the bytes of a saved game replace the fresh level (12 §6, steps 6 to 10) ----
var<private> q: i32; var<private> at0: i32;
fn r1() -> i32 { q += 1; return wb(q - 1); }
fn r2() -> i32 { q += 2; return ws(q - 2); }
fn r4() -> i32 { q += 4; return wi(q - 4); }
fn align() { q = at0 + ((q - at0 + 3) & ~3); }
fn add(t: i32) { let l = G.thtail; G.thn[t] = 0; G.thp[t] = l; if (l != 0) { G.thn[l] = t; } else { G.thhead = t; } G.thtail = t; }
fn side(s: i32) { if (s < 0) { return; } G.sd[s].xoff = r2() << 16u; G.sd[s].yoff = r2() << 16u; G.sd[s].top = r2(); G.sd[s].bot = r2(); G.sd[s].mid = r2(); usetex(G.sd[s].top); usetex(G.sd[s].bot); usetex(G.sd[s].mid); }
fn usetex(t: i32) { if (t < 0 || t >= G.numtex) { fail(82, t); } }
@compute @workgroup_size(1)
fn main() {
  if (G.pc != UNSAVEPC || G.error != 0) { return; }
  at0 = P.v[PV_SAVEOFF]; q = at0 + 50;
  // the objects of the fresh level go, as at an ordinary removal
  for (var t = G.thhead; t != 0; t = G.thn[t]) {
    if (t >= MAXMO) { continue; } let m = G.mo[t]; if (m.gone != 0) { continue; }
    if ((m.flags & MF_pickup) != 0 && (m.flags & MF_dropped) == 0 && m.typ != MT_invulnerability && m.typ != MT_partial_invisibility) {
      let h = G.itqhead; G.itq[h] = MapThing(m.spx, m.spy, m.spang, m.sptype, m.spopts); G.itqtime[h] = G.leveltime;
      G.itqhead = (h + 1) & 127; if (G.itqhead == G.itqtail) { G.itqtail = (G.itqtail + 1) & 127; }
    }
  }
  G.thhead = 0; G.thtail = 0; G.moalloc = 0; G.mvalloc = 0; G.bodyq = 0; G.sqn = 0;
  for (var i = 0; i < MAXMO; i++) { G.mo[i].gone = 2; } for (var i = 0; i < MAXMV; i++) { G.mv[i].gone = 2; }
  for (var i = 0; i < G.bmapw * G.bmaph; i++) { G.blk[i] = 0; } for (var i = 0; i < 30; i++) { G.activeceil[i] = 0; G.activeplat[i] = 0; }
  for (var p = 0; p < 4; p++) {
    if (G.pl[p].ingame == 0) { continue; } align(); q += 4; G.pl[p].pst = r4(); G.pl[p].fwd = (r1() << 24u) >> 24u; G.pl[p].side = (r1() << 24u) >> 24u; G.pl[p].turn = r2(); q += 3; G.pl[p].buttons = r1();
    G.pl[p].viewz = r4(); G.pl[p].viewheight = r4(); G.pl[p].dvh = r4(); G.pl[p].bob = r4(); G.pl[p].health = r4(); G.pl[p].armorpts = r4(); G.pl[p].armortype = r4();
    for (var i = 0; i < 6; i++) { G.pl[p].powers[i] = r4(); } for (var i = 0; i < 6; i++) { G.pl[p].cards[i] = r4(); } G.pl[p].backpack = r4(); for (var i = 0; i < 4; i++) { G.pl[p].frags[i] = r4(); }
    G.pl[p].ready = r4(); G.pl[p].pending = r4(); for (var i = 0; i < 9; i++) { G.pl[p].owned[i] = r4(); } for (var i = 0; i < 4; i++) { G.pl[p].ammo[i] = r4(); } for (var i = 0; i < 4; i++) { G.pl[p].maxammo[i] = r4(); }
    G.pl[p].attackdown = r4(); G.pl[p].usedown = r4(); G.pl[p].cheats = r4(); G.pl[p].refire = r4(); G.pl[p].kills = r4(); G.pl[p].items = r4(); G.pl[p].secrets = r4(); q += 4;
    G.pl[p].damagecount = r4(); G.pl[p].bonuscount = r4(); q += 4; G.pl[p].extralight = r4(); G.pl[p].fixedcm = r4(); G.pl[p].colormap = r4();
    for (var i = 0; i < 2; i++) { G.pl[p].psp[i].st = r4(); G.pl[p].psp[i].tics = r4(); G.pl[p].psp[i].sx = r4(); G.pl[p].psp[i].sy = r4(); } G.pl[p].didsecret = r4();
    G.pl[p].mo = 0; G.pl[p].attacker = 0; G.pl[p].msg = -1;
  }
  for (var i = 0; i < G.numsectors; i++) {
    G.sec[i].floorh = r2() << 16u; G.sec[i].ceilh = r2() << 16u; G.sec[i].floorpic = r2(); G.sec[i].ceilpic = r2(); G.sec[i].light = r2(); G.sec[i].special = r2(); G.sec[i].tag = r2();
    G.sec[i].mover = 0; G.sec[i].heard = 0; G.sec[i].noise = 0; G.sec[i].things = 0;
  }
  for (var i = 0; i < G.numlines; i++) { G.ln[i].flags = r2(); G.ln[i].special = r2(); G.ln[i].tag = r2(); side(G.ln[i].side0); side(G.ln[i].side1); }
  let fin = at0 + P.v[PV_SAVELEN];
  for (var m = 1; ; m++) {
    let k = r1(); if (k == 0) { break; } if (k != 1 || q >= fin || m >= MAXMO - 8) { fail(81, k); break; } align();
    var o: Mobj; q += 12; o.x = r4(); o.y = r4(); o.z = r4(); q += 8; o.angle = r4(); o.sprite = r4(); o.frame = r4(); q += 20; o.radius = r4(); o.height = r4(); o.momx = r4(); o.momy = r4(); o.momz = r4(); q += 4;
    o.typ = r4(); q += 4; o.tics = r4(); o.st = r4(); o.flags = r4(); o.health = r4(); o.movedir = r4(); o.movecount = r4(); q += 4; o.reaction = r4(); o.threshold = r4(); o.player = r4() - 1; o.lastlook = r4();
    o.spx = r2(); o.spy = r2(); o.spang = r2(); o.sptype = r2(); o.spopts = r2(); q += 4;
    if (o.typ < 0 || o.typ >= NTYPES || o.st < 0 || o.st >= NSTATES || o.player > 3) { fail(83, m); break; }
    if (o.player >= 0) { G.pl[o.player].mo = m; }
    o.subsec = ptss(o.x, o.y); let s = G.ss[o.subsec].sec; o.sec = s; o.floorz = G.sec[s].floorh; o.ceilingz = G.sec[s].ceilh;
    if ((o.flags & MF_not_in_sector_list) == 0) { let h = G.sec[s].things; o.snext = h; if (h != 0) { G.mo[h].sprev = m; } G.sec[s].things = m; }
    if ((o.flags & MF_not_in_blockmap) == 0) {
      let bx = (o.x - G.bmapx) >> 23u; let by = (o.y - G.bmapy) >> 23u;
      if (bx >= 0 && by >= 0 && bx < G.bmapw && by < G.bmaph) { let c = by * G.bmapw + bx; let h = G.blk[c]; o.bnext = h; if (h != 0) { G.mo[h].bprev = m; } G.blk[c] = m; }
    }
    G.mo[m] = o; add(m); G.moalloc = m;
  }
  var nc = 0; var np = 0;
  for (var i = 1; G.error == 0; i++) {
    let k = r1(); if (k == 7) { break; } if (k > 7 || q >= fin || i >= MAXMV) { fail(81, k); break; } align();
    var m = Mover(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0); q += 8; let run = r4();
    switch (k) {
      case 0: { m.kind = 3; m.typ = r4(); m.sec = r4(); m.low = r4(); m.dest = r4(); m.speed = r4(); m.crush = r4(); m.dir = r4(); m.tag = r4(); m.olddir = r4(); m.paused = i32(run == 0); if (nc < 30) { m.slot = nc; G.activeceil[nc] = i; nc += 1; } }
      case 1: { m.kind = 1; m.typ = r4(); m.sec = r4(); m.dest = r4(); m.speed = r4(); m.dir = r4(); m.wait = r4(); m.count = r4(); }
      case 2: { m.kind = 2; m.typ = r4(); m.crush = r4(); m.sec = r4(); m.dir = r4(); m.newspecial = r4(); m.newpic = r2(); m.dest = r4(); m.speed = r4(); }
      case 3: { m.kind = 4; m.sec = r4(); m.speed = r4(); m.low = r4(); m.dest = r4(); m.wait = r4(); m.count = r4(); m.dir = r4(); m.olddir = r4(); m.crush = r4(); m.tag = r4(); m.typ = r4(); m.paused = i32(run == 0); if (np < 30) { m.slot = np; G.activeplat[np] = i; np += 1; } else { fail(84, 0); } }
      case 4: { m.kind = 5; m.sec = r4(); m.count = r4(); m.dest = r4(); m.low = r4(); m.wait = r4(); m.olddir = r4(); }
      case 5: { m.kind = 6; m.sec = r4(); m.count = r4(); m.low = r4(); m.dest = r4(); m.wait = r4(); m.olddir = r4(); }
      default: { m.kind = 7; m.sec = r4(); m.low = r4(); m.dest = r4(); m.dir = r4(); }
    }
    if (m.sec < 0 || m.sec >= G.numsectors) { fail(83, m.sec); break; }
    if (m.kind <= 4) { G.sec[m.sec].mover = MAXMO + i; }
    G.mv[i] = m; add(MAXMO + i); G.mvalloc = i;
  }
  if (r1() != 0x1D) { fail(81, 0x1D); }
  G.st_first = 1; O[2] = u32(G.error); O[3] = u32(G.errarg);
  G.pc = G.stk[G.sp - 1]; G.sp -= 1;
}
