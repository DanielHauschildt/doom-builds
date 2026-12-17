// ---- a saved game as bytes (12 §5); the host stores them and answers with PV_SAVEACK ----
var<private> n: i32;
var<private> qv: array<i32, 96>; var<private> qk: array<i32, 96>; var<private> k: i32; // values waiting, and their sizes; 0 aligns
fn b1(v: i32) { qv[k] = v; qk[k] = 1; k += 1; }
fn b2(v: i32) { qv[k] = v; qk[k] = 2; k += 1; }
fn b4(v: i32) { qv[k] = v; qk[k] = 4; k += 1; }
fn zero(c: i32) { for (var i = 0; i < c; i += 4) { b4(0); } }
fn align() { qk[k] = 0; k += 1; }
fn flush() {
  for (var i = 0; i < k; i++) {
    var v = u32(qv[i]); var c = qk[i]; if (c == 0) { c = (-n) & 3; v = 0u; }
    for (; c > 0; c--) {
      let a = SAVEAT + (n >> 2u); let s = u32(n & 3) * 8u; if (s == 0u) { O[a] = 0u; }
      if (n < 0x2C000) { O[a] |= (v & 255u) << s; } v = v >> 8u; n += 1;
    }
  }
  k = 0;
}
fn side(s: i32) { if (s < 0) { return; } b2(G.sd[s].xoff >> 16u); b2(G.sd[s].yoff >> 16u); b2(G.sd[s].top); b2(G.sd[s].bot); b2(G.sd[s].mid); }
@compute @workgroup_size(1)
fn main() {
  if (G.pc != SAVEPC || G.error != 0) { return; }
  n = 0; let slot = G.savebusy;
  var end = false; let t = $"NET GAME"; let v = $"version 109";
  for (var i = 0; i < 24; i++) {
    var c = 0; if (G.saved != 0) { c = G.savestr[(G.saved - 1) * 24 + i]; } else if (i < t.y) { c = i32(T[T_CHARS + ((t.x + i) >> 2u)] >> (u32((t.x + i) & 3) * 8u)) & 255; }
    if (c == 0) { end = true; } if (end) { c = 0; } b1(c);
  }
  G.saved = 0;
  for (var i = 0; i < 16; i++) { if (i < v.y) { b1(i32(T[T_CHARS + ((v.x + i) >> 2u)] >> (u32((v.x + i) & 3) * 8u)) & 255); } else { b1(0); } }
  b1(G.skill); b1(G.episode); b1(G.map); for (var p = 0; p < 4; p++) { b1(G.pl[p].ingame); }
  b1(G.leveltime >> 16u); b1(G.leveltime >> 8u); b1(G.leveltime);
  for (var p = 0; p < 4; p++) {
    flush(); if (G.pl[p].ingame == 0) { continue; } align(); b4(0); b4(G.pl[p].pst); b1(G.pl[p].fwd); b1(G.pl[p].side); b2(G.pl[p].turn); b2(0); b1(0); b1(G.pl[p].buttons);
    b4(G.pl[p].viewz); b4(G.pl[p].viewheight); b4(G.pl[p].dvh); b4(G.pl[p].bob); b4(G.pl[p].health); b4(G.pl[p].armorpts); b4(G.pl[p].armortype);
    for (var i = 0; i < 6; i++) { b4(G.pl[p].powers[i]); } for (var i = 0; i < 6; i++) { b4(G.pl[p].cards[i]); } b4(G.pl[p].backpack); for (var i = 0; i < 4; i++) { b4(G.pl[p].frags[i]); }
    b4(G.pl[p].ready); b4(G.pl[p].pending); for (var i = 0; i < 9; i++) { b4(G.pl[p].owned[i]); } for (var i = 0; i < 4; i++) { b4(G.pl[p].ammo[i]); } for (var i = 0; i < 4; i++) { b4(G.pl[p].maxammo[i]); }
    b4(G.pl[p].attackdown); b4(G.pl[p].usedown); b4(G.pl[p].cheats); b4(G.pl[p].refire); b4(G.pl[p].kills); b4(G.pl[p].items); b4(G.pl[p].secrets); b4(0);
    b4(G.pl[p].damagecount); b4(G.pl[p].bonuscount); b4(0); b4(G.pl[p].extralight); b4(G.pl[p].fixedcm); b4(p);
    for (var i = 0; i < 2; i++) { b4(G.pl[p].psp[i].st); b4(G.pl[p].psp[i].tics); b4(G.pl[p].psp[i].sx); b4(G.pl[p].psp[i].sy); } b4(G.pl[p].didsecret);
  }
  for (var i = 0; i < G.numsectors; i++) { flush(); b2(G.sec[i].floorh >> 16u); b2(G.sec[i].ceilh >> 16u); b2(G.sec[i].floorpic); b2(G.sec[i].ceilpic); b2(G.sec[i].light); b2(G.sec[i].special); b2(G.sec[i].tag); }
  for (var i = 0; i < G.numlines; i++) { flush(); b2(G.ln[i].flags); b2(G.ln[i].special); b2(G.ln[i].tag); side(G.ln[i].side0); side(G.ln[i].side1); }
  for (var t = G.thhead; t != 0; t = G.thn[t]) {
    if (t >= MAXMO) { continue; } if (G.mo[t].gone != 0) { continue; }
    let m = G.mo[t]; flush(); b1(1); align(); zero(12); b4(m.x); b4(m.y); b4(m.z); zero(8); b4(m.angle); b4(m.sprite); b4(m.frame); zero(20);
    b4(m.radius); b4(m.height); b4(m.momx); b4(m.momy); b4(m.momz); b4(0); b4(m.typ); b4(0); b4(m.tics); b4(m.st); b4(m.flags); b4(m.health); b4(m.movedir); b4(m.movecount); b4(0);
    b4(m.reaction); b4(m.threshold); b4(m.player + 1); b4(m.lastlook); b2(m.spx); b2(m.spy); b2(m.spang); b2(m.sptype); b2(m.spopts); b4(0);
  }
  b1(0);
  for (var t = G.thhead; t != 0; t = G.thn[t]) {
    if (t < MAXMO) { continue; } let m = G.mv[t - MAXMO]; if (m.gone != 0 || m.kind == 8 || (m.kind == 4 && m.paused != 0)) { continue; }
    flush(); switch (m.kind) { case 1: { b1(1); } case 2: { b1(2); } case 3: { b1(0); } default: { b1(m.kind - 1); } }
    align(); zero(8); b4(i32(m.paused == 0));
    switch (m.kind) {
      case 1: { b4(m.typ); b4(m.sec); b4(m.dest); b4(m.speed); b4(m.dir); b4(m.wait); b4(m.count); }
      case 2: { b4(m.typ); b4(m.crush); b4(m.sec); b4(m.dir); b4(m.newspecial); b2(m.newpic); b4(m.dest); b4(m.speed); }
      case 3: { b4(m.typ); b4(m.sec); b4(m.low); b4(m.dest); b4(m.speed); b4(m.crush); b4(m.dir); b4(m.tag); b4(m.olddir); }
      case 4: { b4(m.sec); b4(m.speed); b4(m.low); b4(m.dest); b4(m.wait); b4(m.count); b4(m.dir); b4(m.olddir); b4(m.crush); b4(m.tag); b4(m.typ); }
      case 5: { b4(m.sec); b4(m.count); b4(m.dest); b4(m.low); b4(m.wait); b4(m.olddir); }
      case 6: { b4(m.sec); b4(m.count); b4(m.low); b4(m.dest); b4(m.wait); b4(m.olddir); }
      default: { b4(m.sec); b4(m.low); b4(m.dest); b4(m.dir); }
    }
  }
  b1(7); b1(0x1D); flush();
  if (n > 0x2C000) { fail(80, n); O[2] = 80u; return; } // "Savegame buffer overrun"
  O[13] = u32(n); O[14] = u32(slot); O[12] += 1u; G.pc = G.stk[G.sp - 1]; G.sp -= 1;
}
