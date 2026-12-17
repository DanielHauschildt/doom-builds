// ---- once at the start: lumps, edition, tables, patch, textures, sprites ----
var<private> ln: i32; var<private> dp: i32; var<private> de: i32;
fn white(c: i32) -> bool { return c == 32 || (c >= 9 && c <= 13); }
fn rawch() -> i32 { // next byte of the patch; -1 at its end
  loop {
    if (dp >= de) { return -1; }
    let c = wb(dp); dp += 1;
    if (c == 0 || (c == 13 && dp < de && wb(dp) == 10)) { continue; }
    return c;
  }
  return -1;
}
fn readline(text: bool) -> bool {
  ln = 0; if (dp >= de) { return false; }
  var skip = true;
  loop {
    var c = rawch(); if (c < 0 || c == 10) { break; }
    if (skip && white(c)) { continue; }
    skip = false;
    if (c == 92 && text) { c = rawch(); if (c < 0) { break; } if (c == 10) { skip = true; continue; } if (c == 110) { c = 10; } }
    if (ln < 5999) { G.nstk[ln] = c; ln += 1; }
  }
  return true;
}
fn low(c: i32) -> i32 { return select(c, c + 32, c >= 65 && c <= 90); }
fn eqs(a: i32, n: i32, s: vec2<i32>, nocase: bool) -> bool {
  if (n != s.y) { return false; }
  for (var i = 0; i < n; i++) { var x = G.nstk[a + i]; var y = tch(s.x + i); if (nocase) { x = low(x); y = low(y); } if (x != y) { return false; } }
  return true;
}
fn num(a: i32, e: i32) -> i32 {
  var i = a; var neg = false; if (i < e && (G.nstk[i] == 45 || G.nstk[i] == 43)) { neg = G.nstk[i] == 45; i += 1; }
  var v = 0; while (i < e && G.nstk[i] >= 48 && G.nstk[i] <= 57) { v = v * 10 + G.nstk[i] - 48; i += 1; }
  return select(v, -v, neg);
}
fn setcheat(i: i32, s: vec2<i32>, par: i32) {
  G.cheats[i] = Cheat(s.y, 0, par, 0, 0, s.y);
  for (var k = 0; k < s.y; k++) { G.cheatseq[i * 20 + k] = tch(s.x + k); }
}
fn cheatname(e: i32) -> i32 {
  let n = array<vec2<i32>, 17>($"god mode", $"ammo", $"ammo & keys", $"change music", $"no clipping 1", $"invincibility", $"berserk", $"invisibility", $"radiation suit",
    $"auto-map", $"lite-amp goggles", $"behold menu", $"chainsaw", $"player position", $"level warp", $"map cheat", $"no clipping 2");
  for (var i = 0; i < 17; i++) { if (eqs(0, e, n[i], true)) { if (i == 16) { return select(-1, 4, G.commercial != 0); } if (i == 4 && G.commercial != 0) { return -1; } return i; } }
  return -1;
}
fn strtext(e: i32, v: i32, ve: i32) {
  if (e == 10 && eqs(0, e, $"BGCASTCALL", false)) { setbg(10, v, ve); return; }
  if (e == 8 && G.nstk[0] == 66 && G.nstk[1] == 71 && G.nstk[2] == 70) {
    let n = array<vec2<i32>, 10>($"BGFLATE1", $"BGFLATE2", $"BGFLATE3", $"BGFLATE4", $"BGFLAT06", $"BGFLAT11", $"BGFLAT20", $"BGFLAT30", $"BGFLAT15", $"BGFLAT31");
    for (var i = 0; i < 10; i++) { if (eqs(0, e, n[i], false)) { setbg(i, v, ve); } }
    return;
  }
  for (var t = 0; t < NTX; t++) {
    let q = T_TXT + t * 4; if (T[q + 3] != e || e == 0) { continue; }
    if (!eqs(0, e, vec2<i32>(T[q + 2], e), false)) { continue; }
    if (t == TX_empty_slot || t == TX_startup_CD_ROM) { return; }
    if (t == TX_ask_quicksave || t == TX_ask_quickload) {
      var k = 0; for (var i = v; i < ve; i++) { if (G.nstk[i] == 37) { i += 1; if (i >= ve) { return; } if (G.nstk[i] == 37) { continue; } if (G.nstk[i] != 115 || k > 0) { return; } k += 1; } }
    }
    let h = G.heapused; for (var i = v; i < ve; i++) { G.heap[h + i - v] = G.nstk[i]; } G.heapused = h + ve - v;
    let o = T[q]; let l = T[q + 1];
    for (var u = 0; u < NTX; u++) { // every text with the same wording
      let w = T_TXT + u * 4; if (T[w + 1] != l) { continue; }
      var same = true; for (var i = 0; i < l; i++) { if (tch(T[w] + i) != tch(o + i)) { same = false; break; } }
      if (same && u != TX_empty_slot && u != TX_startup_CD_ROM) { G.txo[u] = h; G.txl[u] = ve - v; }
    }
    return;
  }
}
fn setbg(i: i32, v: i32, ve: i32) {
  var a = 0u; var b = 0u;
  for (var k = 0; k < 8 && v + k < ve; k++) { if (k < 4) { a |= u32(G.nstk[v + k]) << (u32(k) * 8u); } else { b |= u32(G.nstk[v + k]) << (u32(k - 4) * 8u); } }
  let n = cut8(up4(a), up4(b)); G.bgname[i * 2] = i32(n.x); G.bgname[i * 2 + 1] = i32(n.y);
}
fn patchtext() {
  let l = findlump("DEHACKED"); if (l < 0) { return; }
  dp = lpos(l); de = dp + llen(l); var blk = 0; var allow = false; var st = -1; // block: 0 none 1 frame 2 texts 3 cheats 4 skipped
  if (!readline(false)) { return; }
  if (!eqs(0, ln, $"Patch File for DeHackEd v3.0", false) && !eqs(0, ln, $"Patch File for DeHackEd v2.3", false)) { return; }
  loop {
    if (!readline(blk == 2)) { break; }
    if (ln == 0) { blk = 0; continue; }
    if (G.nstk[0] == 35) { for (var i = 0; i + 24 <= ln; i++) { if (eqs(i, 24, $"*allow-extended-strings*", false)) { allow = true; } } continue; }
    if (blk == 0) {
      var e = 0; while (e < ln && !white(G.nstk[e])) { e += 1; }
      let kw = array<vec2<i32>, 10>($"frame", $"[strings]", $"cheat", $"thing", $"weapon", $"ammo", $"misc", $"sound", $"text", $"pointer"); var w = -1;
      for (var i = 0; i < 10; i++) { if (eqs(0, e, kw[i], true)) { w = i; } }
      if (w == 0) {
        blk = 1; st = -1; var i = e; while (i < ln && white(G.nstk[i])) { i += 1; }
        if (G.nstk[0] == 70 && G.nstk[1] == 114 && G.nstk[2] == 97 && G.nstk[3] == 109 && G.nstk[4] == 101 && i < ln) { st = num(i, ln); if (st < 0 || st >= NSTATES) { st = -1; } }
      } else if (w == 1) { if (allow) { blk = 2; } } else if (w == 2) { blk = 3; } else if (w > 2) { blk = 4; }
      continue;
    }
    var q = 0; while (q < ln && G.nstk[q] != 61) { q += 1; } if (q == ln || blk == 4) { continue; }
    var e = q; while (e > 0 && white(G.nstk[e - 1])) { e -= 1; }
    var v = q + 1; while (v < ln && white(G.nstk[v])) { v += 1; } var ve = ln; while (ve > v && white(G.nstk[ve - 1])) { ve -= 1; }
    if (blk == 1 && st >= 0) {
      let x = num(v, ve); var f = -1;
      let fw = array<vec2<i32>, 7>($"sprite number", $"sprite subnumber", $"duration", $"next frame", $"unknown 1", $"unknown 2", $"codep frame");
      for (var i = 0; i < 7; i++) { if (eqs(0, e, fw[i], true)) { f = i; } }
      if (st == 966) { // the last state stands for the fist
        switch (f) { case 2: { G.weapons[0] = x; } case 6: { G.weapons[1] = x; } case 3: { G.weapons[2] = x; } case 4: { G.weapons[3] = x; } case 5: { G.weapons[4] = x; } default: { return; } }
        continue;
      }
      switch (f) { case 0: { G.states[st].sprite = x; } case 1: { G.states[st].frame = x; } case 2: { G.states[st].tics = x; } case 3: { G.states[st].next = x; } case 4: { G.states[st].xoff = x; } case 5: { G.states[st].yoff = x; } default: {} }
    } else if (blk == 2) { strtext(e, v, ve); }
    else if (blk == 3 && (P.v[PV_GAMEFLAGS] & 64) == 0) {
      let c = cheatname(e); if (c < 0) { continue; }
      let ol = G.cheats[c].off; var n = 0;
      while (v + n < ve && n < ol && G.nstk[v + n] != 255) { G.cheatseq[c * 20 + n] = G.nstk[v + n]; n += 1; }
      G.cheats[c].len = n; if (G.cheats[c].params > 0 && n < ol) { G.cheats[c].len = -1; }
    }
  }
}
@compute @workgroup_size(1)
fn main() {
  let stage = G.inited;
  if (stage == 0) {
    let n = i32(W[1]); G.numlumps = n; if (n > 16384) { fail(1, n); return; }
    for (var i = 0; i < 16384; i++) { G.lhash[i] = 0; }
    for (var l = 0; l < n; l++) { let h = nhash(lname(l)); G.lnext[l] = G.lhash[h]; G.lhash[h] = l + 1; }
    var game = P.v[PV_WADNAME];
    if (game == 0) { for (var l = 0; l < n; l++) { let m = lname(l); let a = "MAP01"; let b = "E1M1"; if (m.x == a.x && m.y == a.y) { game = 2; break; } if (m.x == b.x && m.y == b.y) { game = 1; break; } } }
    if (game == 0) { fail(2, 0); return; }
    if (game == 2) { G.commercial = 1; G.episodes = 1; }
    else if (findlump("E4M1") > 0) { G.ultimate = 1; G.episodes = 4; }
    else if (findlump("E3M1") > 0) { G.episodes = 3; } else { G.shareware = 1; G.episodes = 1; }
    G.playpal = lpos(findlump("PLAYPAL")); G.colormap = lpos(findlump("COLORMAP"));
    for (var i = 0; i < NSTATES; i++) { let q = T_STATES + i * 8; G.states[i] = State(T[q], T[q + 1], T[q + 2], T[q + 3], T[q + 4], T[q + 5], T[q + 6], 0); }
    for (var i = 0; i < 54; i++) { G.weapons[i] = T[T_WEAP + i]; }
    for (var i = 0; i < NTYPES; i++) { G.mspeed[i] = T[T_INFO + i * ISZ + I_speed]; }
    var h = 0;
    for (var i = 0; i < NTX; i++) { let o = T[T_TXT + i * 4]; let l = T[T_TXT + i * 4 + 1]; G.txo[i] = h; G.txl[i] = l; for (var k = 0; k < l; k++) { G.heap[h + k] = tch(o + k); } h += l; }
    G.heapused = h;
    G.dcf[0] = 100; G.dcf[1] = 50;
    let noclip = select($"idspispopd", $"idclip", G.commercial != 0);
    setcheat(0, $"iddqd", 0); setcheat(1, $"idfa", 0); setcheat(2, $"idkfa", 0); setcheat(3, $"idmus", 2); setcheat(4, noclip, 0);
    setcheat(5, $"idbeholdv", 0); setcheat(6, $"idbeholds", 0); setcheat(7, $"idbeholdi", 0); setcheat(8, $"idbeholdr", 0); setcheat(9, $"idbeholda", 0); setcheat(10, $"idbeholdl", 0);
    setcheat(11, $"idbehold", 0); setcheat(12, $"idchoppers", 0); setcheat(13, $"idmypos", 0); setcheat(14, $"idclev", 2); setcheat(15, $"iddt", 0);
    defaultbg();
    if ((P.v[PV_FLAGS] & 8) == 0 && findlump("FREEDOOM") >= 0) { patchtext(); }
  } else if (stage == 1) { // texture directory
    let pn = lpos(findlump("PNAMES")); let np = wi(pn); if (np > 16384) { fail(3, np); return; }
    for (var i = 0; i < np; i++) { G.pnlump[i] = findlump(name8(pn + 4 + i * 8)); }
    var t = 0; var cols = 0;
    for (var k = 0; k < 2; k++) {
      let l = findlump(select("TEXTURE2", "TEXTURE1", k == 0)); if (l < 0) { if (k == 0) { fail(4, 0); } continue; }
      let b = lpos(l); let n = wi(b);
      for (var i = 0; i < n; i++) {
        let d = b + wi(b + 4 + i * 4); let nm = name8(d); let w = ws(d + 12);
        var m = 1; while (m * 2 <= w) { m *= 2; }
        if (t >= 8192) { fail(5, t); return; }
        G.tex[t] = Tex(w, ws(d + 14), m - 1, cols, 0, 0, i32(nm.x), i32(nm.y), d, 0, 0); cols += w; t += 1;
      }
    }
    if (cols > 1048576) { fail(6, cols); }
    G.numtex = t; G.texcolused = cols;
    for (var i = t - 1; i >= 0; i--) { let h = nhash(vec2<u32>(u32(G.tex[i].n0), u32(G.tex[i].n1))) & 4095; G.tnext[i] = G.thash[h]; G.thash[h] = i + 1; G.textrans[i] = i; }
    G.firstflat = findlump("F_START") + 1; G.numflats = findlump("F_END") - G.firstflat; for (var i = 0; i < min(G.numflats, 8192); i++) { G.flattrans[i] = i; }
    G.skyflat = findlump("F_SKY1") - G.firstflat;
    for (var i = 0; i < NANIM; i++) {
      let q = T_ANIM + i * 6; let a = vec2<u32>(u32(T[q + 1]), u32(T[q + 2])); let b = vec2<u32>(u32(T[q + 3]), u32(T[q + 4])); var f = 0; var e = 0;
      if (T[q] != 0) { let x = findlump(a); if (x < 0) { continue; } f = x - G.firstflat; e = findlump(b) - G.firstflat; } else { f = texfind(a); if (f < 0) { continue; } e = texfind(b); }
      if (e <= f) { fail(7, i); } G.anims[G.nanims] = Anim(T[q], f, e - f + 1, 0); G.nanims += 1;
    }
    let lim = select(select(2, 1, G.shareware != 0), 3, G.commercial != 0);
    for (var i = 0; i < NSW; i++) {
      let q = T_SWITCH + i * 5; if (T[q] > lim) { continue; }
      let a = texfind(vec2<u32>(u32(T[q + 1]), u32(T[q + 2]))); let b = texfind(vec2<u32>(u32(T[q + 3]), u32(T[q + 4]))); if (a < 0 || b < 0) { fail(8, i); }
      G.switches[G.numswitch * 2] = a; G.switches[G.numswitch * 2 + 1] = b; G.numswitch += 1;
    }
  } else if (stage == 2) { // sprites
    let s0 = findlump("S_START") + 1; let s1 = findlump("S_END"); G.firstspr = s0; G.lastspr = s1;
    for (var pass_ = 0; pass_ < 2; pass_++) {
      for (var l = s0; l < s1; l++) {
        let nm = lname(l); var sp = -1; for (var i = 0; i < NSPR; i++) { if (u32(T[T_SPR + i]) == nm.x) { sp = i; break; } } if (sp < 0) { continue; }
        for (var k = 0u; k < 2u; k++) {
          let f = i32((nm.y >> (k * 16u)) & 255u); if (k == 1u && f == 0) { break; } let fr = f - 65; let r = i32((nm.y >> (k * 16u + 8u)) & 255u) - 48;
          if (fr < 0 || fr > 28 || r < 0 || r > 8) { fail(9, l); return; }
          if (pass_ == 0) { G.sprdefs[sp].num = max(G.sprdefs[sp].num, fr + 1); continue; }
          let x = G.sprdefs[sp].first + fr; if (x >= 2048) { fail(10, x); return; }
          if (r == 0) { if (G.sprframes[x].rot != 0) { fail(11, l); } G.sprframes[x].rot = 1; for (var i = 0; i < 8; i++) { G.sprframes[x].lump[i] = l; } if (k == 1u) { G.sprframes[x].flip = 255; } }
          else { if (G.sprframes[x].rot == 1) { fail(11, l); } G.sprframes[x].rot = 2; if (G.sprframes[x].lump[r - 1] != 0) { fail(12, l); } G.sprframes[x].lump[r - 1] = l; if (k == 1u) { G.sprframes[x].flip |= 1 << u32(r - 1); } }
        }
      }
      if (pass_ == 0) { var f = 0; for (var i = 0; i < NSPR; i++) { G.sprdefs[i].first = f; f += G.sprdefs[i].num; } G.nsprframes = f; }
    }
    for (var i = 0; i < G.nsprframes; i++) { if (G.sprframes[i].rot == 0) { fail(13, i); } for (var k = 0; k < 8; k++) { if (G.sprframes[i].lump[k] == 0) { fail(13, i); } } }
    let b = cut8(0x46435453u, 0x304E4Eu); // STCFNxxx
    for (var i = 0; i < 63; i++) { let c = u32(i + 33); let l = findlump(vec2<u32>(b.x, 0x4Eu | ((48u + c / 100u) << 8u) | ((48u + (c / 10u) % 10u) << 16u) | ((48u + c % 10u) << 24u))); G.fontl[i] = l; if (l >= 0) { G.fontw[i] = ws(lpos(l)); } }
    G.pc = 1;
  }
  G.inited = stage + 1;
}
fn defaultbg() {
  let n = array<vec2<u32>, 11>("FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3", "SLIME16", "RROCK14", "RROCK07", "RROCK17", "RROCK13", "RROCK19", "BOSSBACK");
  for (var i = 0; i < 11; i++) { G.bgname[i * 2] = i32(n[i].x); G.bgname[i * 2 + 1] = i32(n[i].y); }
}
