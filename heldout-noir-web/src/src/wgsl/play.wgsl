// ---- chapters 04 to 08: one tic of a level ----
var<private> cm: i32;                       // object whose turn it is
var<private> xmv: i32; var<private> ymv: i32;
var<private> mp: array<i32, 8>;             // plane being moved
var<private> cs: array<i32, 8>;             // squeeze check
var<private> ra: array<i32, 10>;            // blast
var<private> la: array<i32, 10>;            // aim and shot
var<private> sl: array<i32, 10>;            // slide
var<private> tl: array<i32, 8>;             // teleport placement
var<private> lk: array<i32, 4>;             // looking for players
var<private> nin: i32; var<private> tx: i32; var<private> ty: i32; var<private> tdx: i32; var<private> tdy: i32;
var<private> nb: array<i32, 8>;             // neighbor heights
const ONFLOOR: i32 = -0x7fffffff; const ONCEIL: i32 = 0x7fffffff;

fn info(t: i32, f: i32) -> i32 { return T[T_INFO + t * ISZ + f]; }
fn minfo(m: i32, f: i32) -> i32 { return T[T_INFO + G.mo[m].typ * ISZ + f]; }
fn thadd(t: i32) {
  let l = G.thtail; G.thn[t] = 0; G.thp[t] = l;
  if (l != 0) { G.thn[l] = t; } else { G.thhead = t; }
  G.thtail = t;
}
fn thdel(t: i32) {
  let n = G.thn[t]; let p = G.thp[t];
  if (n != 0) { G.thp[n] = p; } else { G.thtail = p; }
  if (p != 0) { G.thn[p] = n; } else { G.thhead = n; }
}
fn cellof(x: i32, y: i32) -> i32 {
  let bx = (x - G.bmapx) >> 23u; let by = (y - G.bmapy) >> 23u;
  if (bx < 0 || by < 0 || bx >= G.bmapw || by >= G.bmaph) { return -1; }
  return by * G.bmapw + bx;
}
fn link(m: i32) {
  let x = G.mo[m].x; let y = G.mo[m].y; let s = ptss(x, y); let se = G.ss[s].sec;
  G.mo[m].subsec = s; G.mo[m].sec = se; let f = G.mo[m].flags;
  if ((f & MF_not_in_sector_list) == 0) {
    let h = G.sec[se].things; G.mo[m].snext = h; G.mo[m].sprev = 0;
    if (h != 0) { G.mo[h].sprev = m; }
    G.sec[se].things = m;
  }
  if ((f & MF_not_in_blockmap) == 0) {
    let c = cellof(x, y); G.mo[m].bprev = 0;
    if (c >= 0) { let h = G.blk[c]; G.mo[m].bnext = h; if (h != 0) { G.mo[h].bprev = m; } G.blk[c] = m; }
    else { G.mo[m].bnext = 0; }
  }
}
fn unlink(m: i32) {
  let f = G.mo[m].flags;
  if ((f & MF_not_in_sector_list) == 0) {
    let n = G.mo[m].snext; let p = G.mo[m].sprev;
    if (n != 0) { G.mo[n].sprev = p; }
    if (p != 0) { G.mo[p].snext = n; } else { G.sec[G.mo[m].sec].things = n; }
  }
  if ((f & MF_not_in_blockmap) == 0) {
    let n = G.mo[m].bnext; let p = G.mo[m].bprev;
    if (n != 0) { G.mo[n].bprev = p; }
    if (p != 0) { G.mo[p].bnext = n; } else { let c = cellof(G.mo[m].x, G.mo[m].y); if (c >= 0) { G.blk[c] = n; } }
  }
}
fn removemo(m: i32) {
  if (G.mo[m].gone != 0) { return; }
  let f = G.mo[m].flags; let t = G.mo[m].typ;
  if ((f & MF_pickup) != 0 && (f & MF_dropped) == 0 && t != MT_invulnerability && t != MT_partial_invisibility) {
    let h = G.itqhead;
    G.itq[h] = MapThing(G.mo[m].spx, G.mo[m].spy, G.mo[m].spang, G.mo[m].sptype, G.mo[m].spopts); G.itqtime[h] = G.leveltime;
    G.itqhead = (h + 1) & 127;
    if (G.itqhead == G.itqtail) { G.itqtail = (G.itqtail + 1) & 127; }
  }
  unlink(m); G.mo[m].gone = 1;
  snd(m, -1); // its sound stops
}
// takes a state without running anything, for states known to have no action
fn putstate(m: i32, s: i32) {
  G.mo[m].st = s; G.mo[m].tics = G.states[s].tics; G.mo[m].sprite = G.states[s].sprite; G.mo[m].frame = G.states[s].frame;
}
fn newmv(kind: i32, s: i32) -> i32 {
  var i = G.mvalloc; var n = 0;
  loop { i = i + 1; if (i >= MAXMV) { i = 1; } if (G.mv[i].gone == 2) { break; } n += 1; if (n > MAXMV) { fail(20, 0); break; } }
  G.mvalloc = i; G.mv[i] = Mover(kind, 0, s, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0);
  thadd(MAXMO + i); return i;
}
// ---- sides and openings (05 §1) ----
fn lineside(x: i32, y: i32, l: i32) -> i32 {
  let dx = G.ln[l].dx; let dy = G.ln[l].dy; let x1 = G.ln[l].x1; let y1 = G.ln[l].y1;
  if (dx == 0) { if (x <= x1) { return i32(dy > 0); } return i32(dy < 0); }
  if (dy == 0) { if (y <= y1) { return i32(dx < 0); } return i32(dx > 0); }
  return i32(fmul(y - y1, dx >> 16u) >= fmul(dy >> 16u, x - x1));
}
fn traceside(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
  if (ldx == 0) { if (x <= lx) { return i32(ldy > 0); } return i32(ldy < 0); }
  if (ldy == 0) { if (y <= ly) { return i32(ldx < 0); } return i32(ldx > 0); }
  let dx = x - lx; let dy = y - ly;
  if ((ldy ^ ldx ^ dx ^ dy) < 0) { return i32((ldy ^ dx) < 0); }
  return i32(fmul(dy >> 8u, ldx >> 8u) >= fmul(ldy >> 8u, dx >> 8u));
}
fn crossfrac(x: i32, y: i32, p: i32, q: i32, u: i32, v: i32, r: i32, s: i32) -> i32 {
  let den = fmul(s >> 8u, p) - fmul(r >> 8u, q);
  if (den == 0) { return 0; }
  return fdiv(fmul((u - x) >> 8u, s) + fmul((y - v) >> 8u, r), den);
}
fn opening(l: i32) {
  let b = G.ln[l].back; if (b < 0) { G.openrange = 0; return; }
  let f = G.ln[l].front; let cf = G.sec[f].ceilh; let cb = G.sec[b].ceilh; let ff = G.sec[f].floorh; let fb = G.sec[b].floorh;
  G.opentop = min(cf, cb); G.openbot = max(ff, fb); G.lowfloor = min(ff, fb);
  G.openrange = G.opentop - G.openbot;
}
fn nexti() -> i32 { // nearest crossing not handed over yet
  var b = 0x7fffffff; var r = -1;
  for (var i = 0; i < nin; i++) { let f = G.incpt[i].frac; if (f < b) { b = f; r = i; } }
  if (r < 0 || b > FU) { return -1; }
  return r;
}
fn addin(frac: i32, isline: i32, id: i32) {
  if (nin < 2048) { G.incpt[nin] = Incpt(frac, isline, id); nin += 1; }
  if (nin > 130) {
    let lo = (frac << 16u) >> 16u; let hi = frac >> 16u;
    switch (nin) {
      case 131: { G.openbot = isline; }
      case 143: { G.bulletslope = isline; }
      case 145: { G.starts[0].ang = lo; G.starts[0].typ = hi; G.starts[0].opts = isline; G.starts[1].x = 0; }
      case 146: { G.starts[1].typ = lo; G.starts[1].opts = hi; G.starts[2].x = isline; G.starts[2].y = 0; }
      case 147: { G.starts[2].opts = lo; G.starts[3].x = hi; G.starts[3].y = isline; G.starts[3].ang = 0; }
      case 148: { G.bmapw = isline; }
      case 149: { G.bmapx = frac; G.bmapy = isline; }
      case 150: { G.bmaph = frac; }
      default: {}
    }
  }
}
// ---- neighbors of a sector (08 §0.2) ----
fn neigh(l: i32, s: i32) -> i32 {
  if ((G.ln[l].flags & 4) == 0) { return -1; }
  if (G.ln[l].front == s) { return G.ln[l].back; }
  return G.ln[l].front;
}
// 0 lowest floor, 1 highest floor, 2 next floor, 3 lowest ceiling, 4 highest ceiling, 5 darkest, 6 brightest light
fn around(s: i32) {
  let own = G.sec[s].floorh; var lim = own; var cnt = 0; var nxt = 0x7fffffff;
  nb[0] = own; nb[1] = -500 * FU; nb[3] = 0x7fffffff; nb[4] = 0; nb[5] = G.sec[s].light; nb[6] = 0;
  for (var i = 0; i < G.sec[s].lcount; i++) {
    let o = neigh(G.seclines[G.sec[s].lstart + i], s); if (o < 0) { continue; }
    let f = G.sec[o].floorh; let c = G.sec[o].ceilh; let li = G.sec[o].light;
    nb[0] = min(nb[0], f); nb[1] = max(nb[1], f); nb[3] = min(nb[3], c); nb[4] = max(nb[4], c);
    nb[5] = min(nb[5], li); nb[6] = max(nb[6], li);
    if (f > lim) { cnt += 1; if (cnt == 22) { lim = f; } if (cnt <= 22) { nxt = min(nxt, f); } }
  }
  nb[2] = select(nxt, own, cnt == 0);
}
fn mkdoor(s: i32, ty: i32) -> i32 {
  let d = newmv(1, s); G.sec[s].mover = MAXMO + d; G.mv[d].typ = ty; G.mv[d].wait = 150; G.mv[d].speed = 2 * FU; return d;
}
// ---- line specials: trigger | kind << 4 | type << 8 ; trigger 1 W1 2 WR 3 S1 4 SR 5 G1 6 GR 7 direct door
const K_DOOR: i32 = 1; const K_FLOOR: i32 = 2; const K_STAIR: i32 = 3; const K_DONUT: i32 = 4; const K_CEIL: i32 = 5; const K_CSTOP: i32 = 6;
const K_LIFT: i32 = 7; const K_LSTOP: i32 = 8; const K_BRIGHT: i32 = 9; const K_LIGHT: i32 = 10; const K_DARK: i32 = 11; const K_STROBE: i32 = 12;
const K_TELE: i32 = 13; const K_EXIT: i32 = 14; const K_SEXIT: i32 = 15;
// the crossing, using and shooting specials by number; a table, because a switch with so many cases nests too deep for some drivers
const LSPEC = array<i32, 142>(
  0, 7, 785, 529, 17, 801, 1105, 51, 49, 67, 369, 227, 145, 65441, 1395, 627, 273, 193, 1059, 33,
  883, 371, 881, 291, 805, 849, 7, 7, 7, 19, 1313, 7, 7, 7, 7, 9121, 545, 1569, 289, 209,
  337, 83, 532, 84, 593, 36, 790, 885, 0, 851, 531, 243, 226, 113, 129, 2339, 2337, 97, 1825, 2081,
  292, 788, 372, 20, 804, 2340, 628, 1396, 884, 1060, 548, 547, 594, 850, 98, 530, 274, 1106, 0, 9122,
  146, 65442, 290, 34, 1570, 0, 786, 114, 370, 130, 18, 802, 1826, 2082, 2338, 882, 1314, 210, 546, 1556,
  305, 803, 35, 787, 177, 1298, 1554, 1810, 1297, 1553, 1809, 1299, 1555, 1811, 1300, 1556, 1812, 7, 7, 1057,
  1138, 1137, 1139, 1140, 242, 209, 210, 307, 1058, 2594, 2593, 2595, 2596, 1555, 1556, 1555, 1556, 1555, 65444, 9124,
  3107, 1361);
fn e3(t: i32, k: i32, y: i32) -> i32 { return t | (k << 4u) | (y << 8u); }
fn lspec(s: i32) -> i32 { if (s <= 0 || s > 141) { return 0; } return LSPEC[s]; }
fn chgswitch(l: i32, again: bool) {
  if (!again) { G.ln[l].special = 0; }
  let s = G.ln[l].side0;
  for (var i = 0; i < G.numswitch * 2; i++) {
    let t = G.switches[i]; var w = -1;
    if (G.sd[s].top == t) { w = 0; } else if (G.sd[s].mid == t) { w = 1; } else if (G.sd[s].bot == t) { w = 2; }
    if (w < 0) { continue; }
    var org = 0; if (G.buttons[0].time != 0) { org = 0x100000 + G.buttons[0].sec; }
    snd(org, SFX_swtchn);
    let o = G.switches[i ^ 1];
    if (w == 0) { G.sd[s].top = o; } else if (w == 1) { G.sd[s].mid = o; } else { G.sd[s].bot = o; }
    if (again) {
      var f = -1;
      for (var k = 0; k < 16; k++) { if (G.buttons[k].time != 0 && G.buttons[k].line == l) { return; } if (f < 0 && G.buttons[k].time == 0) { f = k; } }
      if (f < 0) { fail(21, 0); return; }
      G.buttons[f] = Button(l, w, t, 35, G.ln[l].front);
    }
    return;
  }
}
fn doexit(secret: bool) {
  var s = secret; if (s && G.commercial != 0 && findlump("MAP31") < 0) { s = false; }
  G.secretexit = i32(s); G.action = ACTN_COMPLETED;
}
// ---- pickups (07 §4, §5) ----
fn giveammo(p: i32, a: i32, n: i32) -> bool { // n loads, 0 means half a load
  let have = G.pl[p].ammo[a]; let mx = G.pl[p].maxammo[a];
  if (a > 3 || have == mx) { return false; }
  var clip = array<i32, 4>(10, 4, 20, 1)[a];
  var k = select(clip * n, clip / 2, n == 0);
  if (G.skill == 0 || G.skill == 4) { k = k << 1u; }
  G.pl[p].ammo[a] = min(have + k, mx);
  if (have != 0) { return true; }
  let r = G.pl[p].ready;
  if (a == 0 && r == 0) { G.pl[p].pending = select(1, 3, G.pl[p].owned[3] != 0); }
  if (a == 1 && r <= 1 && G.pl[p].owned[2] != 0) { G.pl[p].pending = 2; }
  if (a == 2 && r <= 1 && G.pl[p].owned[5] != 0) { G.pl[p].pending = 5; }
  if (a == 3 && r == 0 && G.pl[p].owned[4] != 0) { G.pl[p].pending = 4; }
  return true;
}
fn givebody(p: i32, n: i32) -> bool {
  if (G.pl[p].health >= 100) { return false; }
  G.pl[p].health = min(G.pl[p].health + n, 100); G.mo[G.pl[p].mo].health = G.pl[p].health; return true;
}
fn touch(it: i32, who: i32) {
  let d = G.mo[it].z - G.mo[who].z;
  if (d > G.mo[who].height || d < -8 * FU) { return; }
  let p = G.mo[who].player; if (G.mo[who].health <= 0 || p < 0) { return; }
  var sfx = SFX_itemup; var msg = -1; var am = -1; var an = 1; var wp = -1; var key = -1; var ok = true;
  let drop = (G.mo[it].flags & MF_dropped) != 0; var pow = -1; var arm = 0; var heal = 0; var back = false;
  var hit = true; // cut in two: long switches nest too deep for some drivers
  switch (G.mo[it].sprite) {
    case SPR_ARM1: { arm = 1; msg = TX_pickup_green_armor; }
    case SPR_ARM2: { arm = 2; msg = TX_pickup_blue_armor; }
    case SPR_BON1: { G.pl[p].health = min(G.pl[p].health + 1, 200); G.mo[G.pl[p].mo].health = G.pl[p].health; msg = TX_pickup_health_bonus; }
    case SPR_BON2: { G.pl[p].armorpts = min(G.pl[p].armorpts + 1, 200); if (G.pl[p].armortype == 0) { G.pl[p].armortype = 1; } msg = TX_pickup_armor_bonus; }
    case SPR_SOUL: { G.pl[p].health = min(G.pl[p].health + 100, 200); G.mo[G.pl[p].mo].health = G.pl[p].health; msg = TX_pickup_soulsphere; sfx = SFX_getpow; }
    case SPR_MEGA: {
      if (G.commercial == 0) { return; }
      G.pl[p].health = 200; G.mo[G.pl[p].mo].health = 200; if (G.pl[p].armorpts < 200) { G.pl[p].armorpts = 200; G.pl[p].armortype = 2; }
      msg = TX_pickup_megasphere; sfx = SFX_getpow; }
    case SPR_BKEY: { key = 0; msg = TX_pickup_blue_keycard; }
    case SPR_YKEY: { key = 1; msg = TX_pickup_yellow_keycard; }
    case SPR_RKEY: { key = 2; msg = TX_pickup_red_keycard; }
    case SPR_BSKU: { key = 3; msg = TX_pickup_blue_skull_key; }
    case SPR_YSKU: { key = 4; msg = TX_pickup_yellow_skull_key; }
    case SPR_RSKU: { key = 5; msg = TX_pickup_red_skull_key; }
    case SPR_STIM: { heal = 10; msg = TX_pickup_stimpack; }
    case SPR_MEDI: { heal = 25; msg = TX_pickup_medikit; }
    case SPR_PINV: { pow = PW_INVUL; msg = TX_pickup_invulnerability; sfx = SFX_getpow; }
    case SPR_PSTR: { pow = PW_STR; msg = TX_pickup_berserk_pack; sfx = SFX_getpow; }
    case SPR_PINS: { pow = PW_INVIS; msg = TX_pickup_partial_invisibility; sfx = SFX_getpow; }
    case SPR_SUIT: { pow = PW_SUIT; msg = TX_pickup_radiation_suit; sfx = SFX_getpow; }
    case SPR_PMAP: { pow = PW_MAP; msg = TX_pickup_computer_map; sfx = SFX_getpow; }
    case SPR_PVIS: { pow = PW_VISOR; msg = TX_pickup_light_visor; sfx = SFX_getpow; }
    default: { hit = false; }
  }
  if (!hit) { switch (G.mo[it].sprite) {
    case SPR_CLIP: { am = 0; an = select(1, 0, drop); msg = TX_pickup_clip; }
    case SPR_AMMO: { am = 0; an = 5; msg = TX_pickup_box_of_bullets; }
    case SPR_ROCK: { am = 3; msg = TX_pickup_rocket; }
    case SPR_BROK: { am = 3; an = 5; msg = TX_pickup_box_of_rockets; }
    case SPR_CELL: { am = 2; msg = TX_pickup_energy_cell; }
    case SPR_CELP: { am = 2; an = 5; msg = TX_pickup_cell_pack; }
    case SPR_SHEL: { am = 1; msg = TX_pickup_shells; }
    case SPR_SBOX: { am = 1; an = 5; msg = TX_pickup_box_of_shells; }
    case SPR_BPAK: { back = true; msg = TX_pickup_backpack; }
    case SPR_BFUG: { wp = 6; am = 2; msg = TX_pickup_BFG; }
    case SPR_MGUN: { wp = 3; am = 0; msg = TX_pickup_chaingun; }
    case SPR_CSAW: { wp = 7; msg = TX_pickup_chainsaw; }
    case SPR_LAUN: { wp = 4; am = 3; msg = TX_pickup_rocket_launcher; }
    case SPR_PLAS: { wp = 5; am = 2; msg = TX_pickup_plasma_rifle; }
    case SPR_SHOT: { wp = 2; am = 1; msg = TX_pickup_shotgun; }
    case SPR_SGN2: { wp = 8; am = 1; msg = TX_pickup_super_shotgun; }
    default: { fail(22, G.mo[it].sprite); return; }
  } }
  var stays = false;
  if (wp >= 0) {
    sfx = SFX_wpnup; an = select(2, 1, drop && (wp == 2 || wp == 3 || wp == 8));
    if (G.netgame != 0 && G.deathmatch != 2 && !(drop && (wp == 2 || wp == 3 || wp == 8))) {
      if (G.pl[p].owned[wp] != 0) { return; }
      G.pl[p].bonuscount += 6; G.pl[p].owned[wp] = 1; an = select(2, 5, G.deathmatch != 0); stays = true;
    }
  }
  if (back) { if (G.pl[p].backpack == 0) { for (var i = 0; i < 4; i++) { G.pl[p].maxammo[i] *= 2; } G.pl[p].backpack = 1; } am = 0; }
  var gave = false; var i = am;
  if (am >= 0) { loop { gave = giveammo(p, i, an) || gave; i += 1; if (!back || i > 3) { break; } } }
  if (wp >= 0) {
    if (stays) { G.pl[p].pending = wp; if (p == G.consolep) { snd(0, SFX_wpnup); } return; }
    var neww = false;
    if (G.pl[p].owned[wp] == 0) { neww = true; G.pl[p].owned[wp] = 1; G.pl[p].pending = wp; }
    ok = neww || gave;
  } else if (am >= 0 && !back) { ok = gave; }
  if (arm > 0) { if (G.pl[p].armorpts >= arm * 100) { ok = false; } else { G.pl[p].armortype = arm; G.pl[p].armorpts = arm * 100; } }
  if (pow == PW_STR) { heal = 100; }
  if (heal > 0) { let h = givebody(p, heal); if (pow < 0) { ok = h; } }
  if (pow >= 0) {
    if (pow == PW_MAP && G.pl[p].powers[pow] != 0) { ok = false; }
    else { G.pl[p].powers[pow] = array<i32, 6>(1050, 1, 2100, 2100, 1, 4200)[pow]; }
    if (pow == PW_INVIS) { G.mo[G.pl[p].mo].flags |= MF_shadowed; }
    if (pow == PW_STR && G.pl[p].ready != 0) { G.pl[p].pending = 0; }
  }
  if (!ok) { return; }
  if (key >= 0) {
    if (G.pl[p].cards[key] == 0) { G.pl[p].msg = msg; G.pl[p].bonuscount = 6; G.pl[p].cards[key] = 1; }
    if (G.netgame != 0) { return; }
  } else { G.pl[p].msg = msg; }
  if ((G.mo[it].flags & MF_counts_as_item) != 0) { G.pl[p].items += 1; }
  removemo(it); G.pl[p].bonuscount += 6;
  if (p == G.consolep) { snd(0, sfx); }
}
fn facetgt(m: i32) {
  let t = G.mo[m].tgt; if (t == 0) { return; }
  G.mo[m].flags &= ~MF_ambush;
  G.mo[m].angle = ptoa(G.mo[m].x, G.mo[m].y, G.mo[t].x, G.mo[t].y);
  if ((G.mo[t].flags & MF_shadowed) != 0) { G.mo[m].angle += rsub() << 21u; }
}
fn shorten(m: i32) { var t = G.mo[m].tics - (rnd() & 3); if (t < 1) { t = 1; } G.mo[m].tics = t; }
fn mdist(a: i32, b: i32) -> i32 { return adist(G.mo[a].x - G.mo[b].x, G.mo[a].y - G.mo[b].y); }
fn loudorg(m: i32) -> i32 { let t = G.mo[m].typ; return select(m, 0, t == MT_spider_mastermind || t == MT_cyberdemon); }
fn dirx(d: i32) -> i32 { return array<i32, 8>(FU, 47000, 0, -47000, -FU, -47000, 0, 47000)[d & 7]; }
fn pside(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> i32 { // sight side test, 2 on the line
  if (ndx == 0) { if (x == nx) { return 2; } if (x <= nx) { return i32(ndy > 0); } return i32(ndy < 0); }
  if (ndy == 0) { if (x == ny) { return 2; } if (y <= ny) { return i32(ndx < 0); } return i32(ndx > 0); }
  let l = (ndy >> 16u) * ((x - nx) >> 16u); let r = ((y - ny) >> 16u) * (ndx >> 16u);
  if (r < l) { return 0; } if (l == r) { return 2; } return 1;
}
fn sight(t1: i32, t2: i32) -> i32 {
  let s1 = G.mo[t1].sec; let s2 = G.mo[t2].sec; let pn = s1 * G.numsectors + s2; let by = pn >> 3u; var rb = 0;
  if (by < G.rejlen) { rb = wb(G.rejoff + by); }
  else { let k = by - G.rejlen;
    if (k < 4) { rb = ((4 * G.totlines + 24) >> (u32(k) * 8u)) & 255; } else if (k == 8) { rb = 50; } else if (k == 12) { rb = 0x11; } else if (k == 13) { rb = 0x4a; } else if (k == 14) { rb = 0x1d; } }
  if ((rb & (1 << (u32(pn) & 7u))) != 0) { return 0; }
  G.validcount += 1; let vc = G.validcount;
  let zs = G.mo[t1].z + G.mo[t1].height - (G.mo[t1].height >> 2u);
  var ts = G.mo[t2].z + G.mo[t2].height - zs; var bs = G.mo[t2].z - zs;
  let x = G.mo[t1].x; let y = G.mo[t1].y; let x2 = G.mo[t2].x; let y2 = G.mo[t2].y; let dx = x2 - x; let dy = y2 - y;
  var n = 0; let base = sp; var q = base;
  if (G.numnodes > 0) { n = G.numnodes - 1; } else { n = 0x8000; }
  loop {
    while ((n & 0x8000) == 0) {
      let nx = G.nd[n].x; let ny = G.nd[n].y; let ndx = G.nd[n].dx; let ndy = G.nd[n].dy;
      var s = pside(x, y, nx, ny, ndx, ndy); if (s == 2) { s = 0; }
      if (s != pside(x2, y2, nx, ny, ndx, ndy)) { if (q < STKSZ) { stk[q] = G.nd[n].kid[s ^ 1]; q += 1; } }
      n = G.nd[n].kid[s];
    }
    let su = n & 0x7fff; let e = G.ss[su].first + G.ss[su].num;
    for (var i = G.ss[su].first; i < e; i++) {
      let l = G.seg[i].line; if (G.ln[l].valid == vc) { continue; }
      G.ln[l].valid = vc;
      let lx = G.ln[l].x1; let ly = G.ln[l].y1; let ldx = G.ln[l].dx; let ldy = G.ln[l].dy;
      if (pside(lx, ly, x, y, dx, dy) == pside(G.ln[l].x2, G.ln[l].y2, x, y, dx, dy)) { continue; }
      if (pside(x, y, lx, ly, ldx, ldy) == pside(x2, y2, lx, ly, ldx, ldy)) { continue; }
      let b = G.ln[l].back; if (b < 0 || (G.ln[l].flags & 4) == 0) { return 0; }
      let f = G.ln[l].front; let ff = G.sec[f].floorh; let fb = G.sec[b].floorh; let cf = G.sec[f].ceilh; let cb = G.sec[b].ceilh;
      if (ff == fb && cf == cb) { continue; }
      let ot = min(cf, cb); let ob = max(ff, fb); if (ob >= ot) { return 0; }
      let fr = crossfrac(x, y, dx, dy, lx, ly, ldx, ldy);
      if (ff != fb) { bs = max(bs, fdiv(ob - zs, fr)); }
      if (cf != cb) { ts = min(ts, fdiv(ot - zs, fr)); }
      if (ts <= bs) { return 0; }
    }
    if (q == base) { return 1; }
    q -= 1; n = stk[q];
  }
  return 1;
}
fn traverse(x1i: i32, y1i: i32, x2: i32, y2: i32, what: i32) {
  G.validcount += 1; let vc = G.validcount; nin = 0;
  var x1 = x1i; var y1 = y1i;
  if (((x1 - G.bmapx) & 0x7fffff) == 0) { x1 += FU; }
  if (((y1 - G.bmapy) & 0x7fffff) == 0) { y1 += FU; }
  tx = x1; ty = y1; tdx = x2 - x1; tdy = y2 - y1;
  let sx = x1 - G.bmapx; let sy = y1 - G.bmapy; let ex = x2 - G.bmapx; let ey = y2 - G.bmapy;
  let bx2 = ex >> 23u; let by2 = ey >> 23u; var bx = sx >> 23u; var by = sy >> 23u;
  var stx = 0; var sty = 0; var part = FU; var ystep = 256 * FU; var xstep = 256 * FU;
  if (bx2 != bx) { ystep = fdiv(ey - sy, abs(ex - sx)); }
  if (bx2 > bx) { stx = 1; part = FU - ((sx >> 7u) & 0xffff); }
  else if (bx2 < bx) { stx = -1; part = (sx >> 7u) & 0xffff; }
  var yi = (sy >> 7u) + fmul(part, ystep);
  part = FU;
  if (by2 != by) { xstep = fdiv(ex - sx, abs(ey - sy)); }
  if (by2 > by) { sty = 1; part = FU - ((sy >> 7u) & 0xffff); }
  else if (by2 < by) { sty = -1; part = (sy >> 7u) & 0xffff; }
  var xi = (sx >> 7u) + fmul(part, xstep);
  let long = tdx > 16 * FU || tdy > 16 * FU || tdx < -16 * FU || tdy < -16 * FU;
  for (var k = 0; k < 64; k++) {
    if (bx >= 0 && by >= 0 && bx < G.bmapw && by < G.bmaph) {
      let cell = by * G.bmapw + bx;
      if ((what & 1) != 0) {
        var q = G.bmapoff + 2 * wu(G.bmapoff + 8 + 2 * cell);
        loop {
          let l = wu(q); if (l == 0xffff) { break; } q += 2;
          if (G.ln[l].valid == vc) { continue; } G.ln[l].valid = vc;
          var a: i32; var b: i32;
          if (long) { a = traceside(G.ln[l].x1, G.ln[l].y1, tx, ty, tdx, tdy); b = traceside(G.ln[l].x2, G.ln[l].y2, tx, ty, tdx, tdy); }
          else { a = lineside(tx, ty, l); b = lineside(tx + tdx, ty + tdy, l); }
          if (a == b) { continue; }
          let f = crossfrac(tx, ty, tdx, tdy, G.ln[l].x1, G.ln[l].y1, G.ln[l].dx, G.ln[l].dy);
          if (f >= 0) { addin(f, 1, l); }
        }
      }
      if ((what & 2) != 0) {
        var m = G.blk[cell];
        while (m != 0) {
          let r = G.mo[m].radius; let mx = G.mo[m].x; let my = G.mo[m].y; var ya = my - r; var yb = my + r;
          if ((tdx ^ tdy) > 0) { ya = my + r; yb = my - r; }
          if (traceside(mx - r, ya, tx, ty, tdx, tdy) != traceside(mx + r, yb, tx, ty, tdx, tdy)) {
            let f = crossfrac(tx, ty, tdx, tdy, mx - r, ya, 2 * r, yb - ya);
            if (f >= 0) { addin(f, 0, m); }
          }
          m = G.mo[m].bnext;
        }
      }
    }
    if (bx == bx2 && by == by2) { break; }
    if ((yi >> 16u) == by) { yi += ystep; bx += stx; }
    else if ((xi >> 16u) == bx) { xi += xstep; by += sty; }
  }
}
fn enoughammo(p: i32) -> i32 { // 1 enough, else the lower state to enter is in a2
  let r = G.pl[p].ready; let am = G.weapons[r * 6]; var need = 1; if (r == 6) { need = 40; } if (r == 8) { need = 2; }
  if (am > 3 || G.pl[p].ammo[am] >= need) { return 1; }
  var n = 0;
  if (G.pl[p].owned[5] != 0 && G.pl[p].ammo[2] > 0 && G.shareware == 0) { n = 5; }
  else if (G.pl[p].owned[8] != 0 && G.pl[p].ammo[1] > 2 && G.commercial != 0) { n = 8; }
  else if (G.pl[p].owned[3] != 0 && G.pl[p].ammo[0] > 0) { n = 3; }
  else if (G.pl[p].owned[2] != 0 && G.pl[p].ammo[1] > 0) { n = 2; }
  else if (G.pl[p].ammo[0] > 0) { n = 1; }
  else if (G.pl[p].owned[7] != 0) { n = 7; }
  else if (G.pl[p].owned[4] != 0 && G.pl[p].ammo[3] > 0) { n = 4; }
  else if (G.pl[p].owned[6] != 0 && G.pl[p].ammo[2] > 40 && G.shareware == 0) { n = 6; }
  G.pl[p].pending = n; return 0;
}
fn mapangle(a: i32) -> i32 { return (a / 45) * A45; }
fn calcheight(p: i32) {
  let m = G.pl[p].mo; let mx = G.mo[m].momx; let my = G.mo[m].momy;
  let bob = min((fmul(mx, mx) + fmul(my, my)) >> 2u, 16 * FU); G.pl[p].bob = bob;
  if ((G.pl[p].cheats & 4) != 0 || G.onground == 0) { G.pl[p].viewz = G.mo[m].z + G.pl[p].viewheight; return; }
  if (G.pl[p].pst == 0) {
    var vh = G.pl[p].viewheight + G.pl[p].dvh; var d = G.pl[p].dvh;
    if (vh > 41 * FU) { vh = 41 * FU; d = 0; }
    if (vh < 41 * FU / 2) { vh = 41 * FU / 2; if (d <= 0) { d = 1; } }
    if (d != 0) { d += FU / 4; if (d == 0) { d = 1; } }
    G.pl[p].viewheight = vh; G.pl[p].dvh = d;
  }
  let v = G.mo[m].z + G.pl[p].viewheight + fmul(bob / 2, T[T_SINE + ((409 * G.leveltime) & 8191)]);
  G.pl[p].viewz = min(v, G.mo[m].ceilingz - 4 * FU);
}
fn thrust(m: i32, ang: i32, mv: i32) { G.mo[m].momx += fmul(mv, fcos(ang)); G.mo[m].momy += fmul(mv, fsin(ang)); }
fn hasKey(p: i32, c: i32) -> bool { return G.pl[p].cards[c] != 0 || G.pl[p].cards[c + 3] != 0; }
fn bump(t: i32) -> bool { return G.sec[t].mover != 0; }

fn step() {
  switch (pc) {
    // ======== the level's tic ========
    case PC_level: { push(0); pc = PC_players; }
    case PC_players: {
      let p = top(0);
      if (p == 4) { sp -= 1; G.curth = G.thhead; pc = PC_thinkers; break; }
      stk[sp - 1] = p + 1;
      if (G.pl[p].ingame != 0) { a0 = p; call(PC_pthink, PC_players); }
    }
    case PC_thinkers: {
      var t = G.curth; var n = 0; let resp = G.respawnm;
      loop {
        if (t == 0) { pc = PC_updspec; break; }
        if (t < MAXMO) {
          if (G.mo[t].gone != 0) { let x = G.thn[t]; thdel(t); G.mo[t].gone = 2; t = x; continue; }
          let f = G.mo[t].flags;
          if ((G.mo[t].momx | G.mo[t].momy | G.mo[t].momz | (f & MF_charging)) == 0 && G.mo[t].z == G.mo[t].floorz) {
            let k = G.mo[t].tics;
            if (k == -1 && (resp == 0 || (f & MF_counts_as_kill) == 0)) { t = G.thn[t]; continue; }
            if (k > 1) { G.mo[t].tics = k - 1; t = G.thn[t]; continue; }
          }
          cm = t; G.curth = t; pc = PC_mobj; break;
        }
        let v = t - MAXMO;
        if (G.mv[v].gone != 0) { let x = G.thn[t]; thdel(t); G.mv[v].gone = 2; t = x; continue; }
        if (G.mv[v].paused != 0) { t = G.thn[t]; continue; }
        a0 = v; G.curth = t; pc = PC_mover; break;
      }
      G.curth = t;
    }
    case PC_thnext: { G.curth = G.thn[G.curth]; pc = PC_thinkers; }
    case PC_updspec: {
      if (G.timelimit > 0 && G.deathmatch != 0) { G.leveltimer -= 1; if (G.leveltimer == 0) { doexit(false); } }
      for (var i = 0; i < G.nanims; i++) {
        let f = G.anims[i].first; let c = G.anims[i].count;
        for (var k = f; k < f + c; k++) { let pic = f + (((G.leveltime >> 3u) + k) % c); if (G.anims[i].flat_ != 0) { G.flattrans[k] = pic; } else { G.textrans[k] = pic; } }
      }
      for (var i = 0; i < G.nscroll; i++) { let l = G.scroll[i]; if (G.ln[l].special == 48) { G.sd[G.ln[l].side0].xoff += FU; } }
      for (var i = 0; i < 16; i++) {
        if (G.buttons[i].time == 0) { continue; }
        G.buttons[i].time -= 1; if (G.buttons[i].time != 0) { continue; }
        let s = G.ln[G.buttons[i].line].side0; let t = G.buttons[i].tex; let w = G.buttons[i].where_;
        if (w == 0) { G.sd[s].top = t; } else if (w == 1) { G.sd[s].mid = t; } else { G.sd[s].bot = t; }
        snd(0x200000 + i, SFX_swtchn); G.buttons[i] = Button(0, 0, 0, 0, 0);
      }
      pc = PC_lvend;
      if (G.deathmatch == 2 && G.itqhead != G.itqtail && G.leveltime - G.itqtime[G.itqtail] >= 1050) { pc = PC_itemback; }
    }
    case PC_itemback: {
      let q = G.itq[G.itqtail]; let x = q.x << 16u; let y = q.y << 16u;
      a0 = x; a1 = y; a2 = G.sec[ptsec(x, y)].floorh; a3 = MT_item_fog; call(PC_spawn, PC_itemback1);
    }
    case PC_itemback1: {
      snd(rv, SFX_itmbk); let q = G.itq[G.itqtail]; var t = 0;
      while (t < NTYPES && info(t, I_num) != q.typ) { t += 1; }
      if (t == NTYPES) { fail(23, q.typ); break; }
      a0 = q.x << 16u; a1 = q.y << 16u; a3 = t; a2 = select(ONFLOOR, ONCEIL, (info(t, I_flags) & MF_hangs_from_ceiling) != 0);
      call(PC_spawn, PC_itemback2);
    }
    case PC_itemback2: {
      let q = G.itq[G.itqtail]; let m = rv;
      G.mo[m].spx = q.x; G.mo[m].spy = q.y; G.mo[m].spang = q.ang; G.mo[m].sptype = q.typ; G.mo[m].spopts = q.opts; G.mo[m].angle = mapangle(q.ang);
      G.itqtail = (G.itqtail + 1) & 127; pc = PC_lvend;
    }
    case PC_lvend: { G.leveltime += 1; pc = GA_afterlevel; }

    // ======== objects (04) ========
    case PC_spawn: { // x y z type -> object
      var i = G.moalloc; var c = 0;
      loop { i += 1; if (i >= MAXMO - 8) { i = 1; } if (G.mo[i].gone == 2) { break; } c += 1; if (c > MAXMO) { fail(24, 0); break; } }
      G.moalloc = i; let t = a3; let s = info(t, I_spawn);
      var m: Mobj; m.x = a0; m.y = a1; m.typ = t; m.radius = info(t, I_radius); m.height = info(t, I_height); m.flags = info(t, I_flags);
      m.health = info(t, I_health); if (G.skill != 4) { m.reaction = info(t, I_react); }
      m.lastlook = rnd() % 4; m.st = s; m.tics = G.states[s].tics; m.sprite = G.states[s].sprite; m.frame = G.states[s].frame; m.player = -1;
      G.mo[i] = m; link(i); let se = G.mo[i].sec;
      let fz = G.sec[se].floorh; let cz = G.sec[se].ceilh; G.mo[i].floorz = fz; G.mo[i].ceilingz = cz;
      var z = a2; if (z == ONFLOOR) { z = fz; } else if (z == ONCEIL) { z = cz - m.height; }
      G.mo[i].z = z; thadd(i); ret(i);
    }
    case PC_setstate: { // object, state -> whether it still exists
      let m = a0; var s = a1; var n = 0;
      loop {
        if (s == 0) { G.mo[m].st = 0; removemo(m); ret(0); break; }
        putstate(m, s); let act = G.states[s].act;
        if (act != 0) { push(m); push(G.states[s].next); call(act, PC_setstate1); break; }
        if (G.mo[m].tics != 0) { ret(1); break; }
        s = G.states[s].next; n += 1; if (n > 1000) { fail(25, s); break; }
      }
    }
    case PC_setstate1: {
      let n = pop(); let m = pop();
      if (G.mo[m].tics == 0) { a0 = m; a1 = n; pc = PC_setstate; } else { ret(1); }
    }
    case PC_mobj: {
      let m = cm; let mx = G.mo[m].momx; let my = G.mo[m].momy;
      if (mx == 0 && my == 0) {
        if ((G.mo[m].flags & MF_charging) == 0) { pc = PC_mobjz; break; }
        G.mo[m].flags &= ~MF_charging; G.mo[m].momz = 0; a0 = m; a1 = minfo(m, I_spawn); call(PC_setstate, PC_mobjz); break;
      }
      xmv = clamp(mx, -30 * FU, 30 * FU); ymv = clamp(my, -30 * FU, 30 * FU); G.mo[m].momx = xmv; G.mo[m].momy = ymv; pc = PC_xy;
    }
    case PC_xy: {
      a0 = cm;
      if (xmv > 15 * FU || ymv > 15 * FU) { a1 = G.mo[cm].x + xmv / 2; a2 = G.mo[cm].y + ymv / 2; xmv = xmv >> 1u; ymv = ymv >> 1u; }
      else { a1 = G.mo[cm].x + xmv; a2 = G.mo[cm].y + ymv; xmv = 0; ymv = 0; }
      push(xmv); push(ymv); push(cm); call(PC_trymove, PC_xy1);
    }
    case PC_xy1: {
      cm = pop(); ymv = pop(); xmv = pop();
      if (rv == 0) {
        if (G.mo[cm].player >= 0) { push(xmv); push(ymv); push(cm); a0 = cm; call(PC_slide, PC_xy2); break; }
        if ((G.mo[cm].flags & MF_missile) != 0) {
          let l = G.ceilline;
          if (l >= 0 && G.ln[l].back >= 0 && G.sec[G.ln[l].back].ceilpic == G.skyflat) { removemo(cm); pc = PC_thnext; break; }
          push(xmv); push(ymv); push(cm); a0 = cm; call(PC_explode, PC_xy2); break;
        }
        G.mo[cm].momx = 0; G.mo[cm].momy = 0;
      }
      pc = select(PC_friction, PC_xy, (xmv | ymv) != 0);
    }
    case PC_xy2: { cm = pop(); ymv = pop(); xmv = pop(); pc = select(PC_friction, PC_xy, (xmv | ymv) != 0); }
    case PC_friction: {
      let m = cm; pc = PC_mobjz; let p = G.mo[m].player; let f = G.mo[m].flags;
      if (p >= 0 && (G.pl[p].cheats & 4) != 0) { G.mo[m].momx = 0; G.mo[m].momy = 0; break; }
      if ((f & (MF_missile | MF_charging)) != 0 || G.mo[m].z > G.mo[m].floorz) { break; }
      let mx = G.mo[m].momx; let my = G.mo[m].momy;
      if ((f & MF_corpse) != 0 && (mx > FU / 4 || mx < -FU / 4 || my > FU / 4 || my < -FU / 4) && G.mo[m].floorz != G.sec[G.mo[m].sec].floorh) { break; }
      if (mx > -4096 && mx < 4096 && my > -4096 && my < 4096 && (p < 0 || (G.pl[p].fwd == 0 && G.pl[p].side == 0))) {
        if (p >= 0) { let b = G.pl[p].mo; let s = G.mo[b].st; if (s >= S_player_chase_1 && s < S_player_chase_1 + 4) { putstate(b, S_player); } }
        G.mo[m].momx = 0; G.mo[m].momy = 0;
      } else { G.mo[m].momx = fmul(mx, 0xe800); G.mo[m].momy = fmul(my, 0xe800); }
    }
    case PC_mobjz: {
      let m = cm; if (G.mo[m].gone != 0) { pc = PC_thnext; break; }
      pc = PC_mobjt;
      if (G.mo[m].z == G.mo[m].floorz && G.mo[m].momz == 0) { break; }
      let p = G.mo[m].player; let f = G.mo[m].flags; var z = G.mo[m].z; let fz = G.mo[m].floorz; var mz = G.mo[m].momz; let h = G.mo[m].height;
      if (p >= 0 && z < fz) { G.pl[p].viewheight -= fz - z; G.pl[p].dvh = (41 * FU - G.pl[p].viewheight) >> 3u; }
      z += mz;
      let t = G.mo[m].tgt;
      if ((f & MF_floats) != 0 && t != 0 && (f & (MF_charging | MF_adjusting_height)) == 0) {
        let d = mdist(m, t); let g = G.mo[t].z + (h >> 1u) - z;
        if (g < 0 && d < -(g * 3)) { z -= 4 * FU; } else if (g > 0 && d < g * 3) { z += 4 * FU; }
      }
      var boom = false;
      if (z <= fz) {
        if (G.ultimate != 0 && (f & MF_charging) != 0) { mz = -mz; }
        if (mz < 0) { if (p >= 0 && mz < -8 * FU) { G.pl[p].dvh = mz >> 3u; G.mo[m].z = z; snd(m, SFX_oof); } mz = 0; }
        z = fz;
        if (G.ultimate == 0 && (f & MF_charging) != 0) { mz = -mz; }
        if ((f & MF_missile) != 0 && (f & MF_no_clipping) == 0) { boom = true; }
      } else if ((f & MF_no_gravity) == 0) { if (mz == 0) { mz = -2 * FU; } else { mz -= FU; } }
      if (!boom && z + h > G.mo[m].ceilingz) {
        if (mz > 0) { mz = 0; }
        z = G.mo[m].ceilingz - h;
        if ((f & MF_charging) != 0) { mz = -mz; }
        if ((f & MF_missile) != 0 && (f & MF_no_clipping) == 0) { boom = true; }
      }
      G.mo[m].z = z; G.mo[m].momz = mz;
      if (boom) { push(cm); a0 = m; call(PC_explode, PC_mobjt0); }
    }
    case PC_mobjt0: { cm = pop(); pc = PC_mobjt; }
    case PC_mobjt: {
      let m = cm; pc = PC_thnext; if (G.mo[m].gone != 0) { break; }
      let k = G.mo[m].tics;
      if (k != -1) {
        G.mo[m].tics = k - 1;
        if (k == 1) { a0 = m; a1 = G.states[G.mo[m].st].next; call(PC_setstate, PC_thnext); }
        break;
      }
      if ((G.mo[m].flags & MF_counts_as_kill) == 0 || G.respawnm == 0) { break; }
      G.mo[m].movecount += 1;
      if (G.mo[m].movecount < 420 || (G.leveltime & 31) != 0 || rnd() > 4) { break; }
      a0 = m; a1 = G.mo[m].spx << 16u; a2 = G.mo[m].spy << 16u; push(m); call(PC_checkpos, PC_nm1);
    }
    case PC_nm1: {
      let m = top(0); if (rv == 0) { sp -= 1; pc = PC_thnext; break; }
      a0 = G.mo[m].x; a1 = G.mo[m].y; a2 = G.sec[G.mo[m].sec].floorh; a3 = MT_teleport_fog; call(PC_spawn, PC_nm2);
    }
    case PC_nm2: {
      let m = top(0); snd(rv, SFX_telept); a0 = G.mo[m].spx << 16u; a1 = G.mo[m].spy << 16u; a2 = G.sec[ptsec(a0, a1)].floorh; a3 = MT_teleport_fog; call(PC_spawn, PC_nm3);
    }
    case PC_nm3: {
      let m = top(0); snd(rv, SFX_telept); a0 = G.mo[m].spx << 16u; a1 = G.mo[m].spy << 16u; a3 = G.mo[m].typ;
      a2 = select(ONFLOOR, ONCEIL, (minfo(m, I_flags) & MF_hangs_from_ceiling) != 0); call(PC_spawn, PC_nm4);
    }
    case PC_nm4: {
      let m = pop(); let n = rv; pc = PC_thnext;
      G.mo[n].spx = G.mo[m].spx; G.mo[n].spy = G.mo[m].spy; G.mo[n].spang = G.mo[m].spang; G.mo[n].sptype = G.mo[m].sptype; G.mo[n].spopts = G.mo[m].spopts;
      G.mo[n].angle = mapangle(G.mo[m].spang); if ((G.mo[m].spopts & 8) != 0) { G.mo[n].flags |= MF_ambush; }
      G.mo[n].reaction = 18; removemo(m);
    }
    case PC_explode: { G.mo[a0].momx = 0; G.mo[a0].momy = 0; G.mo[a0].momz = 0; push(a0); a1 = minfo(a0, I_death); call(PC_setstate, PC_explode1); }
    case PC_explode1: { let m = pop(); shorten(m); G.mo[m].flags &= ~MF_missile; snd(m, minfo(m, I_deathsnd)); ret(0); }

    // ======== position check and moves (05) ========
    case PC_checkpos: { // object x y -> free?
      let m = a0; let x = a1; let y = a2; let fl = G.mo[m].flags; let r = G.mo[m].radius;
      G.tmthing = m; G.tmflags = fl; G.tmx = x; G.tmy = y; G.tmtop = y + r; G.tmbottom = y - r; G.tmright = x + r; G.tmleft = x - r;
      let se = ptsec(x, y); G.ceilline = -1; G.tmfloorz = G.sec[se].floorh; G.tmdropoffz = G.tmfloorz; G.tmceilingz = G.sec[se].ceilh;
      G.validcount += 1; let vc = G.validcount; G.numspec = 0;
      if ((fl & MF_no_clipping) != 0) { ret(1); break; }
      var xl = (G.tmleft - G.bmapx - 32 * FU) >> 23u; var xh = (G.tmright - G.bmapx + 32 * FU) >> 23u;
      var yl = (G.tmbottom - G.bmapy - 32 * FU) >> 23u; var yh = (G.tmtop - G.bmapy + 32 * FU) >> 23u;
      var res = 0; // 1 blocked, 2 a call was made
      for (var bx = max(xl, 0); bx <= xh && bx < G.bmapw && res == 0; bx++) {
        for (var by = max(yl, 0); by <= yh && by < G.bmaph && res == 0; by++) {
          var t = G.blk[by * G.bmapw + bx];
          while (t != 0) {
            let c = t; let tf = G.mo[c].flags;
            if ((tf & (MF_solid | MF_pickup | MF_shootable)) != 0) {
              let bd = G.mo[c].radius + r;
              if (abs(G.mo[c].x - x) < bd && abs(G.mo[c].y - y) < bd && c != m) {
                if ((fl & MF_charging) != 0) {
                  a3 = ((rnd() % 8) + 1) * minfo(m, I_damage); a0 = c; a1 = m; a2 = m; call(PC_damage, PC_cpskull); res = 2; break;
                }
                if ((fl & MF_missile) != 0) {
                  let mz = G.mo[m].z; let tz = G.mo[c].z; var hit = !(mz > tz + G.mo[c].height || mz + G.mo[m].height < tz);
                  if (hit) {
                    let ow = G.mo[m].tgt; let ot = G.mo[ow].typ; let ct = G.mo[c].typ;
                    if (ow != 0 && (ot == ct || (ot == MT_hell_knight && ct == MT_baron) || (ot == MT_baron && ct == MT_hell_knight))) {
                      if (c == ow) { hit = false; } else if (ct != MT_player) { res = 1; break; }
                    }
                    if (hit) {
                      if ((tf & MF_shootable) == 0) { if ((tf & MF_solid) != 0) { res = 1; break; } }
                      else { a3 = ((rnd() % 8) + 1) * minfo(m, I_damage); a0 = c; a1 = m; a2 = ow; call(PC_damage, PC_ret0); res = 2; break; }
                    }
                  }
                } else if ((tf & MF_pickup) != 0) {
                  if ((fl & MF_picks_up_items) != 0) { touch(c, m); }
                  if ((tf & MF_solid) != 0) { res = 1; break; }
                } else if ((tf & MF_solid) != 0) { res = 1; break; }
              }
            }
            t = G.mo[c].bnext;
          }
        }
      }
      if (res == 2) { break; }
      if (res == 1) { ret(0); break; }
      xl = (G.tmleft - G.bmapx) >> 23u; xh = (G.tmright - G.bmapx) >> 23u; yl = (G.tmbottom - G.bmapy) >> 23u; yh = (G.tmtop - G.bmapy) >> 23u;
      let pl = G.mo[m].player >= 0;
      for (var bx = max(xl, 0); bx <= xh && bx < G.bmapw && res == 0; bx++) {
        for (var by = max(yl, 0); by <= yh && by < G.bmaph && res == 0; by++) {
          var q = G.bmapoff + 2 * wu(G.bmapoff + 8 + 2 * (by * G.bmapw + bx));
          loop {
            let l = wu(q); if (l == 0xffff) { break; } q += 2;
            if (G.ln[l].valid == vc) { continue; } G.ln[l].valid = vc;
            let x1 = G.ln[l].x1; let x2 = G.ln[l].x2; let y1 = G.ln[l].y1; let y2 = G.ln[l].y2;
            if (G.tmright <= min(x1, x2) || G.tmleft >= max(x1, x2) || G.tmtop <= min(y1, y2) || G.tmbottom >= max(y1, y2)) { continue; }
            let dx = G.ln[l].dx; let dy = G.ln[l].dy;
            if (dx != 0 && dy != 0) {
              if ((dx ^ dy) >= 0) { if (lineside(G.tmleft, G.tmtop, l) == lineside(G.tmright, G.tmbottom, l)) { continue; } }
              else if (lineside(G.tmright, G.tmtop, l) == lineside(G.tmleft, G.tmbottom, l)) { continue; }
            }
            let lf = G.ln[l].flags;
            if (G.ln[l].back < 0 || ((fl & MF_missile) == 0 && ((lf & 1) != 0 || (!pl && (lf & 2) != 0)))) { res = 1; break; }
            opening(l);
            if (G.opentop < G.tmceilingz) { G.tmceilingz = G.opentop; G.ceilline = l; }
            if (G.openbot > G.tmfloorz) { G.tmfloorz = G.openbot; }
            if (G.lowfloor < G.tmdropoffz) { G.tmdropoffz = G.lowfloor; }
            if (G.ln[l].special != 0) {
              let n = G.numspec; if (n < 512) { G.spechit[n] = l; G.numspec = n + 1; }
              let v = 0x01C09C98 + 62 * l;
              switch (n) {
                case 8: { G.tmtop = v; } case 9: { G.tmbottom = v; } case 10: { G.tmleft = v; } case 11: { G.tmright = v; }
                case 12: { G.cs_crush = v; } case 13: { G.cs_nofit = 0; } default: {}
              }
            }
          }
        }
      }
      ret(1 - res);
    }
    case PC_ret0: { ret(0); }
    case PC_ret1: { ret(1); }
    case PC_cpskull: {
      let m = G.tmthing; G.mo[m].flags &= ~MF_charging; G.mo[m].momx = 0; G.mo[m].momy = 0; G.mo[m].momz = 0;
      a0 = m; a1 = minfo(m, I_spawn); call(PC_setstate, PC_ret0);
    }
    case PC_trymove: { G.floatok = 0; push(a2); push(a1); push(a0); call(PC_checkpos, PC_tm1); }
    case PC_tm1: {
      let m = top(0); let x = top(1); let y = top(2); let f = G.mo[m].flags; var ok = rv != 0;
      if (ok && (f & MF_no_clipping) == 0) {
        let z = G.mo[m].z; let h = G.mo[m].height;
        if (G.tmceilingz - G.tmfloorz < h) { ok = false; }
        else {
          G.floatok = 1;
          if ((f & MF_teleporting) == 0 && (G.tmceilingz - z < h || G.tmfloorz - z > 24 * FU)) { ok = false; }
          else if ((f & (MF_crosses_ledges | MF_floats)) == 0 && G.tmfloorz - G.tmdropoffz > 24 * FU) { ok = false; }
        }
      }
      if (!ok) { sp -= 3; ret(0); break; }
      unlink(m); let ox = G.mo[m].x; let oy = G.mo[m].y;
      G.mo[m].floorz = G.tmfloorz; G.mo[m].ceilingz = G.tmceilingz; G.mo[m].x = x; G.mo[m].y = y; link(m);
      if ((f & (MF_teleporting | MF_no_clipping)) != 0) { sp -= 3; ret(1); break; }
      push(ox); push(oy); pc = PC_tm2;
    }
    case PC_tm2: { // crossed lines, last to first; stack: y x m ox oy
      let m = top(2); let ox = top(1); let oy = top(0); var done = true;
      while (G.numspec > 0) {
        G.numspec -= 1; let l = G.spechit[G.numspec]; let os = lineside(ox, oy, l);
        if (lineside(G.mo[m].x, G.mo[m].y, l) != os && G.ln[l].special != 0) { a0 = l; a1 = os; a2 = m; call(PC_cross, PC_tm2); done = false; break; }
      }
      if (done) { G.numspec = -1; sp -= 5; ret(1); }
    }
    case PC_slide: { sl[0] = a0; sl[1] = 0; pc = PC_slide1; }
    case PC_slide1: {
      sl[1] += 1; pc = select(PC_slidek, PC_stair, sl[1] == 3); }
    case PC_slidek: {
      let m = sl[0];
      let mx = G.mo[m].momx; let my = G.mo[m].momy; let x = G.mo[m].x; let y = G.mo[m].y; let r = G.mo[m].radius; let z = G.mo[m].z; let h = G.mo[m].height;
      let lx = select(x - r, x + r, mx > 0); let tr = select(x + r, x - r, mx > 0); let ly = select(y - r, y + r, my > 0); let tly = select(y + r, y - r, my > 0);
      if (sl[1] < 10) { sl[2] = FU + 1; sl[3] = -1; }
      var best = sl[2]; var bl = sl[3]; var k = sl[1] / 10; // the three corners: rounds 0, 10, 20 on top of the number of tries
      if (k > 0) {
        loop {
          let i = nexti(); if (i < 0) { break; }
          let fr = G.incpt[i].frac; let l = G.incpt[i].id; G.incpt[i].frac = 0x7fffffff;
          if ((G.ln[l].flags & 4) == 0) { if (lineside(x, y, l) != 0) { continue; } }
          else { opening(l); if (!(G.openrange < h || G.opentop - z < h || G.openbot - z > 24 * FU)) { continue; } }
          if (fr < best) { best = fr; bl = l; }
          break;
        }
        sl[2] = best; sl[3] = bl;
      }
      if (k < 3) {
        a0 = select(lx, tr, k == 1); a1 = select(ly, tly, k == 2); a2 = a0 + mx; a3 = a1 + my; a4 = 1; sl[1] += 10; call(PC_trav, PC_slidek); break;
      }
      sl[1] -= 30;
      if (best == FU + 1) { pc = PC_stair; break; }
      sl[2] = best - 0x800; sl[3] = bl;
      if (sl[2] > 0) { a0 = m; a1 = x + fmul(mx, sl[2]); a2 = y + fmul(my, sl[2]); push(m); push(sl[1]); push(sl[2]); push(bl); call(PC_trymove, PC_slide2); break; }
      rv = 1; push(m); push(sl[1]); push(sl[2]); push(bl); pc = PC_slide2;
    }
    case PC_slide2: {
      sl[3] = pop(); sl[2] = pop(); sl[1] = pop(); sl[0] = pop(); let m = sl[0]; let l = sl[3];
      if (rv == 0) { pc = PC_stair; break; }
      let rem = min(FU - (sl[2] + 0x800), FU); if (rem <= 0) { ret(0); break; }
      var mx = fmul(G.mo[m].momx, rem); var my = fmul(G.mo[m].momy, rem);
      if (G.ln[l].dx != 0 && G.ln[l].dy == 0) { my = 0; } else if (G.ln[l].dx == 0) { mx = 0; }
      else {
        var lan = ptoa(0, 0, G.ln[l].dx, G.ln[l].dy); if (lineside(G.mo[m].x, G.mo[m].y, l) == 1) { lan += i32(0x80000000u); }
        var da = u32(ptoa(0, 0, mx, my) - lan); if (da > 0x80000000u) { da += 0x80000000u; }
        let nl = fmul(adist(mx, my), fcos(i32(da))); mx = fmul(nl, fcos(lan)); my = fmul(nl, fsin(lan));
      }
      G.mo[m].momx = mx; G.mo[m].momy = my; a0 = m; a1 = G.mo[m].x + mx; a2 = G.mo[m].y + my; push(m); push(sl[1]); call(PC_trymove, PC_slide3);
    }
    case PC_slide3: { sl[1] = pop(); sl[0] = pop(); if (rv != 0) { ret(1); } else { pc = PC_slide1; } }
    case PC_stair: { let m = sl[0]; push(m); a0 = m; a1 = G.mo[m].x; a2 = G.mo[m].y + G.mo[m].momy; call(PC_trymove, PC_stair1); }
    case PC_stair1: { let m = pop(); if (rv != 0) { ret(1); break; } a0 = m; a1 = G.mo[m].x + G.mo[m].momx; a2 = G.mo[m].y; pc = PC_trymove; }
    case PC_telemove: { // object x y -> success
      let m = a0; let r = G.mo[m].radius; G.tmthing = m; G.tmflags = G.mo[m].flags; G.tmx = a1; G.tmy = a2;
      G.tmtop = a2 + r; G.tmbottom = a2 - r; G.tmright = a1 + r; G.tmleft = a1 - r; let se = ptsec(a1, a2); G.ceilline = -1;
      G.tmfloorz = G.sec[se].floorh; G.tmdropoffz = G.tmfloorz; G.tmceilingz = G.sec[se].ceilh; G.validcount += 1; G.numspec = 0;
      tl[0] = m; tl[1] = a1; tl[2] = a2; tl[3] = (G.tmleft - G.bmapx - 32 * FU) >> 23u; tl[4] = (G.tmbottom - G.bmapy - 32 * FU) >> 23u; tl[5] = -1; pc = PC_tele1;
    }
    case PC_tele1: {
      let m = tl[0]; let xh = (tl[1] + G.mo[m].radius - G.bmapx + 32 * FU) >> 23u; let yh = (tl[2] + G.mo[m].radius - G.bmapy + 32 * FU) >> 23u;
      let yl = (tl[2] - G.mo[m].radius - G.bmapy - 32 * FU) >> 23u; var st = 0; // 1 fail 2 call
      while (tl[3] <= xh && st == 0) {
        while (tl[4] <= yh && st == 0) {
          if (tl[5] == -1) { tl[5] = 0; if (tl[3] >= 0 && tl[4] >= 0 && tl[3] < G.bmapw && tl[4] < G.bmaph) { tl[5] = G.blk[tl[4] * G.bmapw + tl[3]]; } }
          while (tl[5] != 0) {
            let c = tl[5]; let bd = G.mo[c].radius + G.mo[m].radius;
            if ((G.mo[c].flags & MF_shootable) != 0 && abs(G.mo[c].x - tl[1]) < bd && abs(G.mo[c].y - tl[2]) < bd && c != m) {
              if (G.mo[m].player < 0 && G.map != 30) { st = 1; break; }
              for (var i = 0; i < 6; i++) { push(tl[i]); }
              a0 = c; a1 = m; a2 = m; a3 = 10000; call(PC_damage, PC_tele2); st = 2; break;
            }
            tl[5] = G.mo[c].bnext;
          }
          if (st == 0) { tl[4] += 1; tl[5] = -1; }
        }
        if (st == 0) { tl[3] += 1; tl[4] = yl; }
      }
      if (st == 2) { break; } if (st == 1) { ret(0); break; }
      unlink(m); G.mo[m].floorz = G.tmfloorz; G.mo[m].ceilingz = G.tmceilingz; G.mo[m].x = tl[1]; G.mo[m].y = tl[2]; link(m); ret(1);
    }
    case PC_tele2: { for (var i = 5; i >= 0; i--) { tl[i] = pop(); } tl[5] = G.mo[tl[5]].bnext; pc = PC_tele1; }

    // ======== shots, use, blast (05) ========
    case PC_aim: { // object angle range -> slope
      let m = a0; let rg = a2; let x = G.mo[m].x; let y = G.mo[m].y;
      G.attackrange = rg; G.linetarget = 0;
      a3 = y + (rg >> 16u) * fsin(a1); a2 = x + (rg >> 16u) * fcos(a1); a0 = x; a1 = y; a4 = 3; push(m); call(PC_trav, PC_aim1);
    }
    case PC_trav: { traverse(a0, a1, a2, a3, a4); ret(0); }
    case PC_aim1: {
      let m = pop(); let rg = G.attackrange; let sz = G.mo[m].z + (G.mo[m].height >> 1u) + 8 * FU; var ts = 40960; var bs = -40960; var res = 0;
      loop {
        let i = nexti(); if (i < 0) { break; }
        let d = fmul(rg, G.incpt[i].frac); let id = G.incpt[i].id; let isl = G.incpt[i].isline; G.incpt[i].frac = 0x7fffffff;
        if (isl != 0) {
          if ((G.ln[id].flags & 4) == 0) { break; }
          opening(id); if (G.openbot >= G.opentop) { break; }
          let f = G.ln[id].front; let b = G.ln[id].back;
          if (b < 0 || G.sec[f].floorh != G.sec[b].floorh) { bs = max(bs, fdiv(G.openbot - sz, d)); }
          if (b < 0 || G.sec[f].ceilh != G.sec[b].ceilh) { ts = min(ts, fdiv(G.opentop - sz, d)); }
          if (ts <= bs) { break; }
        } else {
          if (id == m || (G.mo[id].flags & MF_shootable) == 0) { continue; }
          var t = fdiv(G.mo[id].z + G.mo[id].height - sz, d); if (t < bs) { continue; }
          var b = fdiv(G.mo[id].z - sz, d); if (b > ts) { continue; }
          t = min(t, ts); b = max(b, bs); res = (t + b) / 2; G.linetarget = id; break;
        }
      }
      ret(res);
    }
    case PC_shoot: { // object angle range slope damage
      la[0] = a0; la[1] = a2; la[2] = a3; la[3] = a4; la[4] = G.mo[a0].z + (G.mo[a0].height >> 1u) + 8 * FU; G.attackrange = a2;
      let x = G.mo[a0].x; let y = G.mo[a0].y; a3 = y + (a2 >> 16u) * fsin(a1); a2 = x + (a2 >> 16u) * fcos(a1); a0 = x; a1 = y; a4 = 3; la[5] = -1; call(PC_trav, PC_shoot1);
    }
    case PC_shoot1: {
      let m = la[0]; let rg = la[1]; let sz = la[4]; let sp_ = la[2];
      loop {
        var i = la[5]; var again = true;
        if (i < 0) { i = nexti(); again = false; if (i < 0) { ret(0); break; } la[6] = G.incpt[i].frac; G.incpt[i].frac = 0x7fffffff; }
        la[5] = -1;
        let fr0 = la[6]; let d = fmul(rg, fr0); let id = G.incpt[i].id;
        if (G.incpt[i].isline != 0) {
          if (!again && G.ln[id].special != 0) { la[5] = i; for (var k = 0; k < 7; k++) { push(la[k]); } a0 = id; a1 = m; call(PC_shootline, PC_shoot2); break; }
          let f = G.ln[id].front; let b = G.ln[id].back; var hit = (G.ln[id].flags & 4) == 0;
          if (!hit) {
            opening(id);
            if ((b < 0 || G.sec[f].floorh != G.sec[b].floorh) && fdiv(G.openbot - sz, d) > sp_) { hit = true; }
            if (!hit && (b < 0 || G.sec[f].ceilh != G.sec[b].ceilh) && fdiv(G.opentop - sz, d) < sp_) { hit = true; }
          }
          if (!hit) { continue; }
          let fr = fr0 - fdiv(4 * FU, rg); let z = sz + fmul(sp_, fmul(fr, rg));
          if (G.sec[f].ceilpic == G.skyflat) { if (z > G.sec[f].ceilh || (b >= 0 && G.sec[b].ceilpic == G.skyflat)) { ret(0); break; } }
          a0 = tx + fmul(tdx, fr); a1 = ty + fmul(tdy, fr); a2 = z; pc = PC_puff; break;
        }
        if (id == m || (G.mo[id].flags & MF_shootable) == 0) { continue; }
        if (fdiv(G.mo[id].z + G.mo[id].height - sz, d) < sp_ || fdiv(G.mo[id].z - sz, d) > sp_) { continue; }
        let fr = fr0 - fdiv(10 * FU, rg); a0 = tx + fmul(tdx, fr); a1 = ty + fmul(tdy, fr); a2 = sz + fmul(sp_, fmul(fr, rg)); a3 = la[3];
        push(la[3]); push(m); push(id);
        if ((G.mo[id].flags & MF_no_blood) != 0) { call(PC_puff, PC_shoot3); } else { call(PC_blood, PC_shoot3); }
        break;
      }
    }
    case PC_shoot2: { for (var k = 6; k >= 0; k--) { la[k] = pop(); } pc = PC_shoot1; }
    case PC_shoot3: { a0 = pop(); a1 = pop(); a2 = a1; a3 = pop(); if (a3 != 0) { pc = PC_damage; } else { ret(0); } }
    case PC_shootline: { // line object
      let s = G.ln[a0].special; if (G.mo[a1].player < 0 && s != 46) { ret(0); break; }
      let e = lspec(s); let t = e & 15; if (t != 5 && t != 6) { ret(0); break; }
      push(a0); push(i32(t == 6)); a1 = a0; a0 = e; a2 = G.ln[a1].tag; call(PC_ev, PC_shootline1);
    }
    case PC_shootline1: { let ag = pop(); let l = pop(); chgswitch(l, ag != 0); ret(1); }
    case PC_puff: { a2 += rsub() << 10u; a3 = MT_bullet_puff; call(PC_spawn, PC_puff1); }
    case PC_puff1: { let m = rv; G.mo[m].momz = FU; shorten(m); if (G.attackrange == 64 * FU) { putstate(m, S_bullet_puff_3); } ret(m); }
    case PC_blood: { push(a3); a2 += rsub() << 10u; a3 = MT_blood; call(PC_spawn, PC_blood1); }
    case PC_blood1: { let d = pop(); let m = rv; G.mo[m].momz = 2 * FU; shorten(m); if (d <= 12 && d >= 9) { putstate(m, S_blood_2); } else if (d < 9) { putstate(m, S_blood_3); } ret(m); }
    case PC_uselines: { // player
      let m = G.pl[a0].mo; let an = G.mo[m].angle; let x = G.mo[m].x; let y = G.mo[m].y; push(m); a0 = x; a1 = y; a2 = x + 64 * fcos(an); a3 = y + 64 * fsin(an); a4 = 1; call(PC_trav, PC_uselines1);
    }
    case PC_uselines1: {
      let m = pop(); let x = G.mo[m].x; let y = G.mo[m].y;
      loop {
        let i = nexti(); if (i < 0) { ret(0); break; }
        let l = G.incpt[i].id; G.incpt[i].frac = 0x7fffffff;
        if (G.ln[l].special == 0) { opening(l); if (G.openrange <= 0) { snd(m, SFX_noway); ret(0); break; } continue; }
        a0 = m; a1 = l; a2 = lineside(x, y, l); pc = PC_useline; break;
      }
    }
    case PC_blast: { // object, who is to blame, strength
      let d = a2 << 16u; ra[0] = a0; ra[1] = a1; ra[2] = a2; let x = G.mo[a0].x; let y = G.mo[a0].y;
      ra[3] = (x - d - G.bmapx) >> 23u; ra[4] = (x + d - G.bmapx) >> 23u; ra[5] = (y + d - G.bmapy) >> 23u; ra[6] = ra[3]; ra[7] = (y - d - G.bmapy) >> 23u; ra[8] = -1; pc = PC_blast1;
    }
    case PC_blasts: {
      let d = pop(); let c = ra[8]; if (rv == 0) { ra[8] = G.mo[c].bnext; pc = PC_blast1; break; }
      for (var i = 0; i < 9; i++) { push(ra[i]); } a0 = c; a1 = ra[0]; a2 = ra[1]; a3 = ra[2] - d; call(PC_damage, PC_blast2);
    }
    case PC_blast1: {
      let s = ra[0]; var st = 0;
      while (ra[7] <= ra[5] && st == 0) {
        while (ra[6] <= ra[4] && st == 0) {
          if (ra[8] == -1) { ra[8] = 0; if (ra[6] >= 0 && ra[7] >= 0 && ra[6] < G.bmapw && ra[7] < G.bmaph) { ra[8] = G.blk[ra[7] * G.bmapw + ra[6]]; } }
          while (ra[8] != 0) {
            let c = ra[8]; let t = G.mo[c].typ;
            if ((G.mo[c].flags & MF_shootable) != 0 && t != MT_cyberdemon && t != MT_spider_mastermind) {
              let d = max((max(abs(G.mo[c].x - G.mo[s].x), abs(G.mo[c].y - G.mo[s].y)) - G.mo[c].radius) >> 16u, 0);
              if (d < ra[2]) { push(d); a0 = c; a1 = s; call(PC_sight, PC_blasts); st = 1; break; }
            }
            ra[8] = G.mo[c].bnext;
          }
          if (st == 0) { ra[6] += 1; ra[8] = -1; }
        }
        if (st == 0) { ra[7] += 1; ra[6] = ra[3]; }
      }
      if (st == 0) { ret(0); }
    }
    case PC_blast2: { for (var i = 8; i >= 0; i--) { ra[i] = pop(); } ra[8] = G.mo[ra[8]].bnext; pc = PC_blast1; }

    // ======== damage and death (07 §6, §7) ========
    case PC_damage: { // victim cause attacker amount
      let v = a0; let c = a1; let s = a2; var d = a3; let f = G.mo[v].flags; let p = G.mo[v].player;
      if ((f & MF_shootable) == 0 || G.mo[v].health <= 0) { ret(0); break; }
      if ((f & MF_charging) != 0) { G.mo[v].momx = 0; G.mo[v].momy = 0; G.mo[v].momz = 0; }
      if (p >= 0 && G.skill == 0) { d = d >> 1u; }
      if (c != 0 && (f & MF_no_clipping) == 0 && (s == 0 || G.mo[s].player < 0 || G.pl[G.mo[s].player].ready != 7)) {
        var an = ptoa(G.mo[c].x, G.mo[c].y, G.mo[v].x, G.mo[v].y); var th = d * 8192 * 100 / minfo(v, I_mass);
        if (d < 40 && d > G.mo[v].health && G.mo[v].z - G.mo[c].z > 64 * FU) { if ((rnd() & 1) != 0) { an += i32(0x80000000u); th *= 4; } }
        thrust(v, an, th);
      }
      if (p >= 0) {
        if (G.sec[G.mo[v].sec].special == 11 && d >= G.mo[v].health) { d = G.mo[v].health - 1; }
        if (d < 1000 && ((G.pl[p].cheats & 2) != 0 || G.pl[p].powers[PW_INVUL] != 0)) { ret(0); break; }
        if (G.pl[p].armortype != 0) {
          var sv = select(d / 2, d / 3, G.pl[p].armortype == 1);
          if (G.pl[p].armorpts <= sv) { sv = G.pl[p].armorpts; G.pl[p].armortype = 0; }
          G.pl[p].armorpts -= sv; d -= sv;
        }
        G.pl[p].health = max(G.pl[p].health - d, 0); G.pl[p].attacker = s; G.pl[p].damagecount = min(G.pl[p].damagecount + d, 100);
      }
      G.mo[v].health -= d;
      if (G.mo[v].health <= 0) { a0 = s; a1 = v; pc = PC_kill; break; }
      push(s); push(v);
      if (rnd() < minfo(v, I_pain) && (f & MF_charging) == 0) { G.mo[v].flags |= MF_just_hurt; a0 = v; a1 = minfo(v, I_hurt); call(PC_setstate, PC_damage1); }
      else { pc = PC_damage1; }
    }
    case PC_damage1: {
      let v = pop(); let s = pop(); G.mo[v].reaction = 0; let vt = G.mo[v].typ;
      if ((G.mo[v].threshold == 0 || vt == MT_arch_vile) && s != 0 && s != v && G.mo[s].typ != MT_arch_vile) {
        G.mo[v].tgt = s; G.mo[v].threshold = 100;
        if (G.mo[v].st == info(vt, I_spawn) && info(vt, I_see) != 0) { a0 = v; a1 = info(vt, I_see); pc = PC_setstate; break; }
      }
      ret(0);
    }
    case PC_kill: { // attacker victim
      let s = a0; let v = a1; let t = G.mo[v].typ; var f = G.mo[v].flags & ~(MF_shootable | MF_floats | MF_charging);
      if (t != MT_lost_soul) { f &= ~MF_no_gravity; }
      f |= MF_corpse | MF_crosses_ledges; G.mo[v].flags = f; G.mo[v].height = G.mo[v].height >> 2u;
      let p = G.mo[v].player; let ck = (f & MF_counts_as_kill) != 0; let sp1 = G.mo[s].player;
      if (s != 0 && sp1 >= 0) { if (ck) { G.pl[sp1].kills += 1; } if (p >= 0) { G.pl[sp1].frags[p] += 1; } }
      else if (G.netgame == 0 && ck) { G.pl[0].kills += 1; }
      push(v);
      if (p >= 0) {
        if (s == 0) { G.pl[p].frags[p] += 1; }
        G.mo[v].flags &= ~MF_solid; G.pl[p].pst = 1;
        if (p == G.consolep && G.amactive != 0) { G.amactive = 0; G.am_stopped = 1; }
        a0 = p; a1 = 0; a2 = G.weapons[G.pl[p].ready * 6 + 2]; call(PC_setpsp, PC_kill1); break;
      }
      pc = PC_kill1;
    }
    case PC_kill1: {
      let v = top(0); let t = G.mo[v].typ; a0 = v; a1 = info(t, I_death);
      if (G.mo[v].health < -info(t, I_health) && info(t, I_xdeath) != 0) { a1 = info(t, I_xdeath); }
      call(PC_setstate, PC_kill2);
    }
    case PC_kill2: {
      let v = pop(); shorten(v); var it = 0;
      switch (G.mo[v].typ) { case MT_zombieman, MT_SS_soldier: { it = MT_clip; } case MT_shotgun_guy: { it = MT_shotgun_pickup; } case MT_chaingunner: { it = MT_chaingun_pickup; } default: {} }
      if (it == 0) { ret(0); break; }
      a0 = G.mo[v].x; a1 = G.mo[v].y; a2 = ONFLOOR; a3 = it; call(PC_spawn, PC_kill3);
    }
    case PC_kill3: { G.mo[rv].flags |= MF_dropped; ret(0); }

    // ======== missiles (04 §6.2) ========
    case PC_missile: { // shooter target type -> missile
      push(a1); push(a0); a3 = a2; let s = a0; a0 = G.mo[s].x; a1 = G.mo[s].y; a2 = G.mo[s].z + 32 * FU; call(PC_spawn, PC_missile1);
    }
    case PC_missile1: {
      let s = pop(); let d = pop(); let m = rv; let t = G.mo[m].typ; snd(m, info(t, I_seesnd)); G.mo[m].tgt = s;
      var an = ptoa(G.mo[s].x, G.mo[s].y, G.mo[d].x, G.mo[d].y); if ((G.mo[d].flags & MF_shadowed) != 0) { an += rsub() << 20u; }
      let sd = G.mspeed[t]; G.mo[m].angle = an; G.mo[m].momx = fmul(sd, fcos(an)); G.mo[m].momy = fmul(sd, fsin(an));
      let k = max(adist(G.mo[d].x - G.mo[s].x, G.mo[d].y - G.mo[s].y) / sd, 1); G.mo[m].momz = (G.mo[d].z - G.mo[s].z) / k; a0 = m; pc = PC_launch;
    }
    case PC_launch: {
      let m = a0; shorten(m); G.mo[m].x += G.mo[m].momx >> 1u; G.mo[m].y += G.mo[m].momy >> 1u; G.mo[m].z += G.mo[m].momz >> 1u;
      push(m); a1 = G.mo[m].x; a2 = G.mo[m].y; call(PC_trymove, PC_launch1);
    }
    case PC_launch1: { if (rv == 0) { a0 = top(0); call(PC_explode, PC_launch2); } else { pc = PC_launch2; } }
    case PC_launch2: { let m = pop(); ret(m); }
    case PC_bslope: { // player's body -> slope (three aims), angle used in a1
      push(a0); a1 = G.mo[a0].angle; a2 = 1024 * FU; call(PC_aim, PC_bslope1);
    }
    case PC_bslope1: {
      if (G.linetarget != 0) { a1 = G.mo[pop()].angle; ret(rv); break; }
      a0 = top(0); a1 = G.mo[a0].angle + 0x4000000; a2 = 1024 * FU; call(PC_aim, PC_bslope2);
    }
    case PC_bslope2: {
      if (G.linetarget != 0) { a1 = G.mo[pop()].angle + 0x4000000; ret(rv); break; }
      a0 = top(0); a1 = G.mo[a0].angle - 0x4000000; a2 = 1024 * FU; call(PC_aim, PC_bslope3);
    }
    case PC_bslope3: { a1 = G.mo[pop()].angle; if (G.linetarget != 0) { a1 -= 0x4000000; } ret(rv); }
    case PC_pmissile: { push(a1); push(a0); call(PC_bslope, PC_pmissile1); } // body type
    case PC_pmissile1: {
      let s = pop(); let t = pop(); push(rv); push(a1); push(s); a0 = G.mo[s].x; a1 = G.mo[s].y; a2 = G.mo[s].z + 32 * FU; a3 = t; call(PC_spawn, PC_pmissile2);
    }
    case PC_pmissile2: {
      let s = pop(); let an = pop(); let sn = pop(); let m = rv; let t = G.mo[m].typ; let sd = G.mspeed[t]; snd(m, info(t, I_seesnd));
      G.mo[m].tgt = s; G.mo[m].angle = an; G.mo[m].momx = fmul(sd, fcos(an)); G.mo[m].momy = fmul(sd, fsin(an)); G.mo[m].momz = fmul(sd, sn); a0 = m; pc = PC_launch;
    }

    // ======== lines (08 §1) ========
    case PC_cross: { // line side object
      let l = a0; let s = G.ln[l].special; let pl = G.mo[a2].player >= 0;
      if (!pl) {
        let t = G.mo[a2].typ;
        if (t == MT_rocket || t == MT_plasma_shot || t == MT_BFG_shot || t == MT_imp_shot || t == MT_cacodemon_shot || t == MT_baron_shot) { ret(0); break; }
        if (s != 4 && s != 10 && s != 88 && s != 39 && s != 97 && s != 125 && s != 126) { ret(0); break; }
      } else if (s == 125 || s == 126) { ret(0); break; }
      let e = lspec(s); let t = e & 15; if (t != 1 && t != 2) { ret(0); break; }
      push(select(-1, l, t == 1));
      if (((e >> 4u) & 15) == K_TELE) { call(PC_teleport, PC_cross1); } else { a0 = e; a1 = l; a2 = G.ln[l].tag; call(PC_ev, PC_cross1); }
    }
    case PC_cross1: { let l = pop(); if (l >= 0) { G.ln[l].special = 0; } ret(0); }
    case PC_teleport: { // line side object
      let m = a2; if ((G.mo[m].flags & MF_missile) != 0 || a1 == 1) { ret(0); break; }
      let tag = G.ln[a0].tag; var d = 0;
      for (var s = 0; s < G.numsectors && d == 0; s++) {
        if (G.sec[s].tag != tag) { continue; }
        var t = G.thhead;
        while (t != 0) { if (t < MAXMO && G.mo[t].gone == 0 && G.mo[t].typ == MT_teleport_destination && G.mo[t].sec == s) { d = t; break; } t = G.thn[t]; }
      }
      if (d == 0) { ret(0); break; }
      push(G.mo[m].z); push(G.mo[m].y); push(G.mo[m].x); push(d); push(m); a0 = m; a1 = G.mo[d].x; a2 = G.mo[d].y; call(PC_telemove, PC_teleport1);
    }
    case PC_teleport1: {
      if (rv == 0) { sp -= 5; ret(0); break; }
      let m = top(0); G.mo[m].z = G.mo[m].floorz; let p = G.mo[m].player; if (p >= 0) { G.pl[p].viewz = G.mo[m].z + G.pl[p].viewheight; }
      a0 = top(2); a1 = top(3); a2 = top(4); a3 = MT_teleport_fog; call(PC_spawn, PC_teleport2);
    }
    case PC_teleport2: {
      snd(rv, SFX_telept); let d = top(1); let m = top(0); let an = G.mo[d].angle;
      a0 = G.mo[d].x + 20 * fcos(an); a1 = G.mo[d].y + 20 * fsin(an); a2 = G.mo[m].z; a3 = MT_teleport_fog; call(PC_spawn, PC_teleport3);
    }
    case PC_teleport3: {
      snd(rv, SFX_telept); let m = pop(); let d = pop(); sp -= 3; if (G.mo[m].player >= 0) { G.mo[m].reaction = 18; }
      G.mo[m].angle = G.mo[d].angle; G.mo[m].momx = 0; G.mo[m].momy = 0; G.mo[m].momz = 0; ret(1);
    }
    case PC_useline: { // object line side -> success
      let m = a0; let l = a1; let s = G.ln[l].special; let p = G.mo[m].player;
      if (a2 != 0) { ret(i32(s == 124)); break; }
      if (p < 0 && ((G.ln[l].flags & 32) != 0 || !(s == 1 || (s >= 32 && s <= 34)))) { ret(0); break; }
      let e = lspec(s); let t = e & 15; var key = -1; var msg = 0;
      switch (s) {
        case 26, 32: { key = 0; msg = TX_need_blue_key_for_door; } case 27, 34: { key = 1; msg = TX_need_yellow_key_for_door; } case 28, 33: { key = 2; msg = TX_need_red_key_for_door; }
        case 99, 133: { key = 0; msg = TX_need_blue_key_for_switch; } case 136, 137: { key = 1; msg = TX_need_yellow_key_for_switch; } case 134, 135: { key = 2; msg = TX_need_red_key_for_switch; } default: {}
      }
      if (key >= 0) { if (p < 0) { ret(1); break; } if (!hasKey(p, key)) { G.pl[p].msg = msg; snd(0, SFX_oof); ret(1); break; } }
      if (t == 7) {
        let b = G.ln[l].back; if (b < 0) { fail(26, l); break; }
        let mv = G.sec[b].mover; ret(1);
        if (mv != 0 && (s == 1 || (s >= 26 && s <= 28) || s == 117)) {
          let d = mv - MAXMO; let k = G.mv[d].kind; var v = 0;
          if (k == 1) { v = G.mv[d].dir; } else if (k == 4) { v = G.mv[d].wait; } else if (k == 3) { v = G.mv[d].speed; } else { v = G.mv[d].newspecial; }
          if (v == -1) { v = 1; } else { if (p < 0) { break; } v = -1; }
          if (k == 1) { G.mv[d].dir = v; } else if (k == 4) { G.mv[d].wait = v; } else if (k == 3) { G.mv[d].speed = v; } else { G.mv[d].newspecial = v; }
          break;
        }
        let fast = s == 117 || s == 118; snd(0x100000 + b, select(SFX_doropn, SFX_bdopn, fast));
        let one = s >= 31 && s != 117; let d = mkdoor(b, select(select(0, 5, fast), select(3, 6, fast), one)); if (fast) { G.mv[d].speed = 8 * FU; }
        G.mv[d].dir = 1; around(b); G.mv[d].dest = nb[3] - 4 * FU; if (one) { G.ln[l].special = 0; }
        break;
      }
      if (t != 3 && t != 4) { ret(1); break; }
      let k = (e >> 4u) & 15;
      if (k == K_EXIT || k == K_SEXIT) { chgswitch(l, false); doexit(k == K_SEXIT); ret(1); break; }
      push(l); push(i32(t == 4)); a0 = e; a2 = G.ln[l].tag; call(PC_ev, PC_useline1);
    }
    case PC_useline1: { let ag = pop(); let l = pop(); if (rv != 0) { chgswitch(l, ag != 0); } ret(1); }
    case PC_ev: { // effect, line or -1, tag -> whether something started
      let kind = (a0 >> 4u) & 15; let ty = a0 >> 8u; let l = a1; let tag = a2; var r = 0;
      if (kind == K_EXIT || kind == K_SEXIT) { doexit(kind == K_SEXIT); ret(1); break; }
      if (kind == K_CSTOP) { for (var i = 0; i < 30; i++) { let c = G.activeceil[i]; if (c != 0 && G.mv[c].tag == tag && G.mv[c].dir != 0) { G.mv[c].olddir = G.mv[c].dir; G.mv[c].dir = 0; G.mv[c].paused = 1; r = 1; } } ret(r); break; }
      if (kind == K_LSTOP) { for (var i = 0; i < 30; i++) { let c = G.activeplat[i]; if (c != 0 && G.mv[c].tag == tag && G.mv[c].dir != 3) { G.mv[c].olddir = G.mv[c].dir; G.mv[c].dir = 3; G.mv[c].paused = 1; } } ret(0); break; }
      if (kind == K_CEIL && ty >= 3) { for (var i = 0; i < 30; i++) { let c = G.activeceil[i]; if (c != 0 && G.mv[c].tag == tag && G.mv[c].dir == 0) { G.mv[c].dir = G.mv[c].olddir; G.mv[c].paused = 0; } } }
      if (kind == K_LIFT && ty == 0) { for (var i = 0; i < 30; i++) { let c = G.activeplat[i]; if (c != 0 && G.mv[c].tag == tag && G.mv[c].dir == 3) { G.mv[c].dir = G.mv[c].olddir; G.mv[c].paused = 0; } } }
      var bright = 0; var s = -1;
      loop {
        s += 1; if (s >= G.numsectors) { break; }
        if (G.sec[s].tag != tag) { continue; }
        if (kind == K_LIGHT) { G.sec[s].light = ty; r = 1; continue; }
        if (kind == K_BRIGHT) { if (bright == 0) { around(s); bright = nb[6]; } G.sec[s].light = bright; r = 1; continue; }
        if (kind == K_DARK) { around(s); G.sec[s].light = nb[5]; r = 1; continue; }
        if (G.sec[s].mover != 0) { continue; }
        r = 1; let fh = G.sec[s].floorh; let ch = G.sec[s].ceilh; around(s);
        switch (kind) {
          case K_STROBE: { let d = newmv(6, s); G.mv[d].wait = 35; G.mv[d].olddir = 5; G.mv[d].dest = G.sec[s].light; G.mv[d].low = select(nb[5], 0, nb[5] == G.sec[s].light); G.sec[s].special = 0; G.mv[d].count = (rnd() & 7) + 1; }
          case K_DOOR: {
            let d = mkdoor(s, ty); let tp = select(nb[3] - 4 * FU, ch, ty == 1); G.mv[d].dest = tp;
            if (ty >= 5) { G.mv[d].speed = 8 * FU; }
            if (ty == 1 || ty == 2 || ty == 7) { G.mv[d].dir = -1; snd(0x100000 + s, select(SFX_dorcls, SFX_bdcls, ty == 7)); }
            else { G.mv[d].dir = 1; if (tp != ch) { snd(0x100000 + s, select(SFX_doropn, SFX_bdopn, ty >= 5)); } }
          }
          case K_FLOOR: {
            let d = newmv(2, s); G.sec[s].mover = MAXMO + d; G.mv[d].typ = ty; G.mv[d].speed = FU; G.mv[d].dir = 1; var g = 0;
            switch (ty) {
              case 0: { G.mv[d].dir = -1; g = nb[1]; } case 1: { G.mv[d].dir = -1; g = nb[0]; }
              case 2: { G.mv[d].dir = -1; G.mv[d].speed = 4 * FU; g = nb[1]; if (g != fh) { g += 8 * FU; } }
              case 3: { g = min(nb[3], ch); } case 9: { g = min(nb[3], ch) - 8 * FU; G.mv[d].crush = 1; }
              case 4: { g = nb[2]; } case 10: { g = nb[2]; G.mv[d].speed = 4 * FU; }
              case 5: {
                var mn = 0x7fffffff;
                for (var i = 0; i < G.sec[s].lcount; i++) { let k = G.seclines[G.sec[s].lstart + i]; if ((G.ln[k].flags & 4) != 0) {
                  mn = min(mn, G.tex[G.sd[G.ln[k].side0].bot].h << 16u); if (G.ln[k].side1 >= 0) { mn = min(mn, G.tex[G.sd[G.ln[k].side1].bot].h << 16u); } } }
                g = fh + mn;
              }
              case 6: {
                G.mv[d].dir = -1; g = nb[0]; G.mv[d].newpic = G.sec[s].floorpic; var cnt = G.sec[s].lcount;
                for (var i = 0; i < cnt && G.sec[s].lstart + i < G.totlines; i++) {
                  let k = G.seclines[G.sec[s].lstart + i]; if ((G.ln[k].flags & 4) == 0) { continue; }
                  let o = select(G.ln[k].front, G.ln[k].back, G.ln[k].front == s); if (o < 0) { continue; }
                  cnt = G.sec[o].lcount; if (G.sec[o].floorh == g) { G.mv[d].newpic = G.sec[o].floorpic; G.mv[d].newspecial = G.sec[o].special; break; }
                }
              }
              case 7: { g = fh + 24 * FU; }
              case 8: { g = fh + 24 * FU; let f = G.ln[l].front; G.sec[s].floorpic = G.sec[f].floorpic; G.sec[s].special = G.sec[f].special; }
              case 12: { g = fh + 512 * FU; }
              default: {}
            }
            G.mv[d].dest = g;
          }
          case K_CEIL: {
            let d = newmv(3, s); G.sec[s].mover = MAXMO + d; G.mv[d].typ = ty; G.mv[d].tag = G.sec[s].tag; G.mv[d].dir = -1; G.mv[d].speed = FU;
            if (ty == 1) { G.mv[d].dir = 1; G.mv[d].dest = nb[4]; } else { G.mv[d].low = fh; if (ty != 0) { G.mv[d].low += 8 * FU; } }
            if (ty >= 3) { G.mv[d].crush = 1; G.mv[d].dest = ch; } if (ty == 4) { G.mv[d].speed = 2 * FU; }
            for (var i = 0; i < 30; i++) { if (G.activeceil[i] == 0) { G.activeceil[i] = d; G.mv[d].slot = i; break; } }
          }
          case K_LIFT: {
            let d = newmv(4, s); G.sec[s].mover = MAXMO + d; let t = select(ty, 2, ty == 5); G.mv[d].typ = t; G.mv[d].tag = tag;
            if (t == 2 || t == 3) {
              G.mv[d].speed = FU / 2; G.sec[s].floorpic = G.sec[G.ln[l].front].floorpic; G.mv[d].dir = 0; snd(0x100000 + s, SFX_stnmov);
              if (t == 3) { G.mv[d].dest = nb[2]; G.sec[s].special = 0; } else { G.mv[d].dest = fh + select(24, 32, ty == 5) * FU; }
            } else {
              G.mv[d].low = nb[0]; G.mv[d].wait = 105; G.mv[d].dest = fh; G.mv[d].dir = 1; G.mv[d].speed = select(select(4 * FU, 8 * FU, t == 4), FU, t == 0);
              if (t == 0) { G.mv[d].dest = max(nb[1], fh); G.mv[d].dir = rnd() & 1; }
              snd(0x100000 + s, SFX_pstart);
            }
            var ok = false; for (var i = 0; i < 30; i++) { if (G.activeplat[i] == 0) { G.activeplat[i] = d; G.mv[d].slot = i; ok = true; break; } }
            if (!ok) { fail(27, 0); }
          }
          case K_STAIR: {
            let sz = select(8, 16, ty == 1) * FU; let spd = select(FU / 4, 4 * FU, ty == 1); var h = fh + sz; let pic = G.sec[s].floorpic; var cur = s;
            loop {
              let d = newmv(2, cur); G.sec[cur].mover = MAXMO + d; G.mv[d].dir = 1; G.mv[d].speed = spd; G.mv[d].dest = h; G.mv[d].crush = 10; var nx = -1;
              for (var i = 0; i < G.sec[cur].lcount; i++) {
                let k = G.seclines[G.sec[cur].lstart + i]; if ((G.ln[k].flags & 4) == 0 || G.ln[k].front != cur) { continue; }
                let b = G.ln[k].back; if (b < 0 || G.sec[b].floorpic != pic) { continue; }
                h += sz; if (G.sec[b].mover != 0) { continue; }
                nx = b; break;
              }
              if (nx < 0) { break; } cur = nx;
            }
            s = cur;
          }
          case K_DONUT: {
            let ring = neigh(G.seclines[G.sec[s].lstart], s); if (ring < 0 || G.sec[s].lcount == 0) { s = G.numsectors; break; }
            for (var i = 0; i < G.sec[ring].lcount; i++) {
              let b = G.ln[G.seclines[G.sec[ring].lstart + i]].back; if (b == s) { continue; }
              var g = 0; var pic = 22; if (b >= 0) { g = G.sec[b].floorh; pic = G.sec[b].floorpic; }
              let d = newmv(2, ring); G.sec[ring].mover = MAXMO + d; G.mv[d].typ = 11; G.mv[d].dir = 1; G.mv[d].speed = FU / 2; G.mv[d].newpic = pic; G.mv[d].dest = g;
              let q = newmv(2, s); G.sec[s].mover = MAXMO + q; G.mv[q].dir = -1; G.mv[q].speed = FU / 2; G.mv[q].dest = g; break;
            }
          }
          default: {}
        }
      }
      ret(r);
    }

    // ======== movers (08) ========
    case PC_mover: {
      let d = a0; let s = G.mv[d].sec; pc = PC_thnext; let li = G.sec[s].light; let hi = G.mv[d].dest; let lo = G.mv[d].low;
      switch (G.mv[d].kind) {
        case 1: {
          let dir = G.mv[d].dir; let t = G.mv[d].typ;
          if (dir == 0 || dir == 2) {
            G.mv[d].count -= 1; if (G.mv[d].count != 0) { break; }
            if (dir == 2) { if (t == 4) { G.mv[d].typ = 0; G.mv[d].dir = 1; snd(0x100000 + s, SFX_doropn); } break; }
            if (t == 0) { G.mv[d].dir = -1; snd(0x100000 + s, SFX_dorcls); } else if (t == 5) { G.mv[d].dir = -1; snd(0x100000 + s, SFX_bdcls); } else if (t == 1) { G.mv[d].dir = 1; snd(0x100000 + s, SFX_doropn); }
            break;
          }
          push(d); a0 = s; a1 = G.mv[d].speed; a2 = select(hi, G.sec[s].floorh, dir == -1); a3 = 0; a4 = 1; a5 = dir; call(PC_plane, PC_door1);
        }
        case 2: { push(d); a0 = s; a1 = G.mv[d].speed; a2 = hi; a3 = G.mv[d].crush; a4 = 0; a5 = G.mv[d].dir; call(PC_plane, PC_floor1); }
        case 3: { let up = G.mv[d].dir == 1; push(d); a0 = s; a1 = G.mv[d].speed; a2 = select(lo, hi, up); a3 = select(G.mv[d].crush, 0, up); a4 = 1; a5 = G.mv[d].dir; call(PC_plane, PC_ceil1); }
        case 4: {
          let ph = G.mv[d].dir;
          if (ph == 2) { G.mv[d].count -= 1; if (G.mv[d].count == 0) { G.mv[d].dir = select(1, 0, G.sec[s].floorh == lo); snd(0x100000 + s, SFX_pstart); } break; }
          push(d); a0 = s; a1 = G.mv[d].speed; a2 = select(lo, hi, ph == 0); a3 = select(0, G.mv[d].crush, ph == 0); a4 = 0; a5 = select(-1, 1, ph == 0); call(PC_plane, PC_lift1);
        }
        case 5: { G.mv[d].count -= 1; if (G.mv[d].count != 0) { break; } if (li == hi) { G.sec[s].light = lo; G.mv[d].count = (rnd() & G.mv[d].olddir) + 1; } else { G.sec[s].light = hi; G.mv[d].count = (rnd() & G.mv[d].wait) + 1; } }
        case 6: { G.mv[d].count -= 1; if (G.mv[d].count != 0) { break; } if (li == lo) { G.sec[s].light = hi; G.mv[d].count = G.mv[d].olddir; } else { G.sec[s].light = lo; G.mv[d].count = G.mv[d].wait; } }
        case 7: {
          if (G.mv[d].dir == -1) { G.sec[s].light = li - 8; if (li - 8 <= lo) { G.sec[s].light = li; G.mv[d].dir = 1; } }
          else { G.sec[s].light = li + 8; if (li + 8 >= hi) { G.sec[s].light = li; G.mv[d].dir = -1; } }
        }
        case 8: { G.mv[d].count -= 1; if (G.mv[d].count != 0) { break; } let am = (rnd() & 3) * 16; if (li - am < lo) { G.sec[s].light = lo; } else { G.sec[s].light = hi - am; } G.mv[d].count = 4; }
        default: {}
      }
    }
    case PC_door1: {
      let d = pop(); let s = G.mv[d].sec; let t = G.mv[d].typ; pc = PC_thnext;
      if (G.mv[d].dir == -1) {
        if (rv == 2) {
          if (t == 0 || t == 2 || t == 5 || t == 7) { G.sec[s].mover = 0; G.mv[d].gone = 1; if (t >= 5) { snd(0x100000 + s, SFX_bdcls); } }
          else if (t == 1) { G.mv[d].dir = 0; G.mv[d].count = 1050; }
        } else if (rv == 1 && t != 2 && t != 7) { G.mv[d].dir = 1; snd(0x100000 + s, SFX_doropn); }
      } else if (rv == 2) {
        if (t == 0 || t == 5) { G.mv[d].dir = 0; G.mv[d].count = G.mv[d].wait; } else if (t == 1 || t == 3 || t == 6) { G.sec[s].mover = 0; G.mv[d].gone = 1; }
      }
    }
    case PC_floor1: {
      let d = pop(); let s = G.mv[d].sec; let t = G.mv[d].typ; pc = PC_thnext; if ((G.leveltime & 7) == 0) { snd(0x100000 + s, SFX_stnmov); }
      if (rv == 2) {
        G.sec[s].mover = 0; if ((t == 11 && G.mv[d].dir == 1) || (t == 6 && G.mv[d].dir == -1)) { G.sec[s].special = G.mv[d].newspecial; G.sec[s].floorpic = G.mv[d].newpic; }
        G.mv[d].gone = 1; snd(0x100000 + s, SFX_pstop);
      }
    }
    case PC_ceil1: {
      let d = pop(); let s = G.mv[d].sec; let t = G.mv[d].typ; pc = PC_thnext; var end = false;
      if ((G.leveltime & 7) == 0 && t != 5) { snd(0x100000 + s, SFX_stnmov); }
      if (G.mv[d].dir == 1) { if (rv == 2) { if (t == 1) { end = true; } else if (t >= 3) { if (t == 5) { snd(0x100000 + s, SFX_pstop); } G.mv[d].dir = -1; } } }
      else if (rv == 2) {
        if (t == 5) { snd(0x100000 + s, SFX_pstop); } if (t == 3 || t == 5) { G.mv[d].speed = FU; }
        if (t >= 3) { G.mv[d].dir = 1; } else if (t == 0 || t == 2) { end = true; }
      } else if (rv == 1 && (t == 2 || t == 3 || t == 5)) { G.mv[d].speed = FU / 8; }
      if (end && G.mv[d].slot >= 0) { G.activeceil[G.mv[d].slot] = 0; G.sec[s].mover = 0; G.mv[d].gone = 1; }
    }
    case PC_lift1: {
      let d = pop(); let s = G.mv[d].sec; let t = G.mv[d].typ; pc = PC_thnext;
      if (G.mv[d].dir == 0) {
        if ((t == 2 || t == 3) && (G.leveltime & 7) == 0) { snd(0x100000 + s, SFX_stnmov); }
        if (rv == 1) { G.mv[d].count = G.mv[d].wait; G.mv[d].dir = 1; snd(0x100000 + s, SFX_pstart); }
        else if (rv == 2) { G.mv[d].count = G.mv[d].wait; G.mv[d].dir = 2; snd(0x100000 + s, SFX_pstop); if (t != 0) { G.activeplat[G.mv[d].slot] = 0; G.sec[s].mover = 0; G.mv[d].gone = 1; } }
      } else if (rv == 2) { G.mv[d].count = G.mv[d].wait; G.mv[d].dir = 2; snd(0x100000 + s, SFX_pstop); }
    }
    case PC_plane: { // sector speed goal crush ceiling? direction -> 0 moved 1 blocked 2 arrived
      mp[0] = a0; mp[1] = a3; mp[2] = a4; mp[3] = a5; let h = select(G.sec[a0].floorh, G.sec[a0].ceilh, a4 == 1); mp[4] = h;
      var n = h + a5 * a1; mp[5] = 0; if ((a5 < 0 && n < a2) || (a5 > 0 && n > a2)) { n = a2; mp[5] = 1; }
      if (a4 == 1) { G.sec[a0].ceilh = n; } else { G.sec[a0].floorh = n; }
      a1 = a3; call(PC_squeeze, PC_plane1);
    }
    case PC_plane1: {
      if (rv == 0) { ret(mp[5] * 2); break; }
      let ceil = mp[2] == 1;
      if (mp[5] == 0) { if (ceil && mp[3] > 0) { ret(0); break; } if (mp[1] == 1 && (ceil || mp[3] > 0)) { ret(1); break; } }
      if (ceil) { G.sec[mp[0]].ceilh = mp[4]; } else { G.sec[mp[0]].floorh = mp[4]; }
      a0 = mp[0]; a1 = mp[1]; call(PC_squeeze, PC_plane2);
    }
    case PC_plane2: { ret(1 + mp[5]); }
    case PC_squeeze: { cs[0] = a0; G.cs_crush = a1; G.cs_nofit = 0; cs[1] = G.sec[a0].bx0; cs[2] = G.sec[a0].by0; cs[3] = -1; pc = PC_squeeze1; }
    case PC_squeeze1: {
      let s = cs[0]; let x1 = G.sec[s].bx1; let y1 = G.sec[s].by1; var found = 0;
      while (cs[1] <= x1) {
        while (cs[2] <= y1) {
          if (cs[3] == -1) { cs[3] = 0; if (cs[1] >= 0 && cs[2] >= 0 && cs[1] < G.bmapw && cs[2] < G.bmaph) { cs[3] = G.blk[cs[2] * G.bmapw + cs[1]]; } }
          if (cs[3] != 0) { found = cs[3]; break; }
          cs[2] += 1; cs[3] = -1;
        }
        if (found != 0) { break; }
        cs[1] += 1; cs[2] = G.sec[s].by0; cs[3] = -1;
      }
      if (found == 0) { ret(G.cs_nofit); break; }
      for (var i = 0; i < 4; i++) { push(cs[i]); } push(i32(G.mo[found].z == G.mo[found].floorz));
      a0 = found; a1 = G.mo[found].x; a2 = G.mo[found].y; call(PC_checkpos, PC_squeeze2);
    }
    case PC_squeeze2: {
      let onf = pop() != 0; let m = top(0); G.mo[m].floorz = G.tmfloorz; G.mo[m].ceilingz = G.tmceilingz; let h = G.mo[m].height;
      if (onf) { G.mo[m].z = G.mo[m].floorz; } else if (G.mo[m].z + h > G.mo[m].ceilingz) { G.mo[m].z = G.mo[m].ceilingz - h; }
      pc = PC_squeeze4; if (G.mo[m].ceilingz - G.mo[m].floorz >= h) { break; }
      if (G.mo[m].health <= 0) { putstate(m, S_crushed_remains); G.mo[m].flags &= ~MF_solid; G.mo[m].height = 0; G.mo[m].radius = 0; break; }
      if ((G.mo[m].flags & MF_dropped) != 0) { removemo(m); break; }
      if ((G.mo[m].flags & MF_shootable) == 0) { break; }
      G.cs_nofit = 1; if (G.cs_crush == 0 || (G.leveltime & 3) != 0) { break; }
      a0 = m; a1 = 0; a2 = 0; a3 = 10; push(G.cs_crush); push(G.cs_nofit); call(PC_damage, PC_squeeze3);
    }
    case PC_squeeze3: { G.cs_nofit = pop(); G.cs_crush = pop(); let m = top(0); a0 = G.mo[m].x; a1 = G.mo[m].y; a2 = G.mo[m].z + G.mo[m].height / 2; a3 = MT_blood; call(PC_spawn, PC_squeeze3b); }
    case PC_squeeze3b: { G.mo[rv].momx = rsub() << 12u; G.mo[rv].momy = rsub() << 12u; pc = PC_squeeze4; }
    case PC_squeeze4: { for (var i = 3; i >= 0; i--) { cs[i] = pop(); } cs[3] = G.mo[cs[3]].bnext; if (cs[3] == 0) { cs[2] += 1; cs[3] = -1; } pc = PC_squeeze1; }
