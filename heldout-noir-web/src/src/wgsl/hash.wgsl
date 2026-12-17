// ---- the state check (14) ----
var<private> hh: u32; var<private> dump: bool; var<private> dn: i32; var<private> ntic: i32;
const DUMPAT: i32 = OHDR + 65536; // words of the state itself go here when asked for
fn h(v: i32) {
  let u = u32(v); var x = hh;
  x = (x ^ (u & 255u)) * 0x01000193u; x = (x ^ ((u >> 8u) & 255u)) * 0x01000193u; x = (x ^ ((u >> 16u) & 255u)) * 0x01000193u; x = (x ^ (u >> 24u)) * 0x01000193u; hh = x;
  if (dump) { if (DUMPAT + dn < i32(arrayLength(&O))) { O[DUMPAT + dn] = u; } dn += 1; }
}
fn ref_(m: i32) -> i32 { if (m == 0) { return -1; } if (G.mo[m].gone != 0) { return -1; } return G.mo[m].num; }
fn sect(i: i32) -> u32 { let r = hh; hh = 0x811C9DC5u; if (dump && i >= 0) { O[32 + i] = u32(dn); } return r; }
@compute @workgroup_size(1)
fn main() {
  if (G.pc != HASHPC) { return; }
  G.pc = G.stk[G.sp - 1]; G.sp -= 1;
  if (G.hashcount >= P.v[PV_OUTCAP]) { fail(60, G.hashcount); return; }
  ntic = G.gametic - 1; dump = P.v[PV_DUMPTIC] == ntic; dn = 0; if (dump) { O[40] = 1u; O[41] = u32(G.numsectors); O[42] = u32(G.numlines); O[43] = u32(G.numsides); }
  var n = 0; var t = G.thhead; while (t != 0) { if (t < MAXMO) { if (G.mo[t].gone == 0) { G.mo[t].num = n; n += 1; } } t = G.thn[t]; }
  var d = sect(0); h(G.rnd); let hr = sect(1);
  for (var p = 0; p < 4; p++) {
    h(G.pl[p].ingame); if (G.pl[p].ingame == 0) { continue; }
    let m = G.pl[p].mo; h(G.pl[p].pst); h(ref_(m)); h(G.mo[m].x); h(G.mo[m].y); h(G.mo[m].z); h(G.mo[m].angle); h(G.mo[m].momx); h(G.mo[m].momy); h(G.mo[m].momz);
    h(G.pl[p].viewz); h(G.pl[p].viewheight); h(G.pl[p].dvh); h(G.pl[p].bob); h(G.pl[p].health); h(G.pl[p].armorpts); h(G.pl[p].armortype); h(G.pl[p].ready); h(G.pl[p].pending);
    for (var i = 0; i < 4; i++) { h(G.pl[p].ammo[i]); } for (var i = 0; i < 4; i++) { h(G.pl[p].maxammo[i]); } for (var i = 0; i < 9; i++) { h(G.pl[p].owned[i]); }
    for (var i = 0; i < 6; i++) { h(G.pl[p].cards[i]); } for (var i = 0; i < 6; i++) { h(G.pl[p].powers[i]); }
    h(G.pl[p].backpack); h(G.pl[p].kills); h(G.pl[p].items); h(G.pl[p].secrets); h(G.pl[p].damagecount); h(G.pl[p].bonuscount); h(G.pl[p].extralight); h(G.pl[p].fixedcm);
    h(G.pl[p].refire); h(G.pl[p].attackdown); h(G.pl[p].usedown); h(G.pl[p].cheats); h(ref_(G.pl[p].attacker));
    for (var i = 0; i < 2; i++) { h(select(G.pl[p].psp[i].st, -1, G.pl[p].psp[i].st == 0)); h(G.pl[p].psp[i].tics); h(G.pl[p].psp[i].sx); h(G.pl[p].psp[i].sy); }
  }
  let hp = sect(2); h(n); t = G.thhead;
  while (t != 0) {
    if (t < MAXMO) { if (G.mo[t].gone == 0) {
      let m = G.mo[t];
      h(m.typ); h(m.x); h(m.y); h(m.z); h(m.angle); h(m.momx); h(m.momy); h(m.momz); h(m.floorz); h(m.ceilingz); h(m.radius); h(m.height); h(m.health); h(m.st); h(m.tics); h(m.sprite); h(m.frame); h(m.flags);
      h(m.movedir); h(m.movecount); h(m.reaction); h(m.threshold); h(m.lastlook); h(ref_(m.tgt)); h(ref_(m.tracer)); h(m.player);
    } }
    t = G.thn[t];
  }
  let hm = sect(3);
  for (var i = 0; i < G.numsectors; i++) { let s = G.sec[i]; h(s.floorh); h(s.ceilh); h(s.light); h(s.special); h(s.tag); h(s.floorpic); h(s.ceilpic); h(i32(s.mover != 0)); h(s.noise); h(ref_(s.heard)); }
  let hs = sect(4);
  for (var i = 0; i < G.numlines; i++) { h(G.ln[i].special); h(G.ln[i].flags & ~256); }
  for (var i = 0; i < G.numsides; i++) { let s = G.sd[i]; h(s.xoff); h(s.yoff); h(s.top); h(s.bot); h(s.mid); }
  let hl = sect(5); t = G.thhead;
  while (t != 0) {
    if (t >= MAXMO) { let m = G.mv[t - MAXMO]; if (m.gone == 0) {
      h(m.kind);
      switch (m.kind) {
        case 1: { h(m.typ); h(m.sec); h(m.dest); h(m.speed); h(m.dir); h(m.wait); h(m.count); }
        case 2: { h(m.typ); h(m.crush); h(m.sec); h(m.dir); h(m.newspecial); h(m.newpic); h(m.dest); h(m.speed); }
        case 3: { h(m.typ); h(m.sec); h(m.low); h(m.dest); h(m.speed); h(m.crush); h(m.dir); h(m.tag); h(m.olddir); }
        case 4: { h(m.sec); h(m.speed); h(m.low); h(m.dest); h(m.wait); h(m.count); h(m.dir); h(m.olddir); h(m.crush); h(m.tag); h(m.typ); }
        case 5: { h(m.sec); h(m.count); h(m.dest); h(m.low); h(m.wait); h(m.olddir); }
        case 6: { h(m.sec); h(m.count); h(m.low); h(m.dest); h(m.wait); h(m.olddir); }
        case 7: { h(m.sec); h(m.low); h(m.dest); h(m.dir); }
        default: { h(m.sec); h(m.count); h(m.dest); h(m.low); }
      }
    } }
    t = G.thn[t];
  }
  h(G.numspec); let ht = sect(6);
  h(G.leveltime); h(ntic); h(G.episode); h(G.map); h(i32(hr)); h(i32(hp)); h(i32(hm)); h(i32(hs)); h(i32(hl)); h(i32(ht)); let ha = sect(7);
  let o = OHDR + G.hashcount * 12; G.hashcount += 1;
  O[o] = u32(ntic); O[o + 1] = u32(G.episode); O[o + 2] = u32(G.map); O[o + 3] = u32(G.leveltime); O[o + 4] = u32(G.rnd);
  O[o + 5] = hp; O[o + 6] = hm; O[o + 7] = hs; O[o + 8] = hl; O[o + 9] = ht; O[o + 10] = ha; O[o + 11] = 0u;
}
