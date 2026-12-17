// ---- the part of a picture that goes step by step: which walls, surfaces and objects are seen (09 §3, §5, §6.1, §8, §11) ----
var<private> U: array<i32, 320>; var<private> L: array<i32, 320>; var<private> shutc: array<i32, 322>; // rows still free; closed columns, shifted by one
var<private> cpl: i32; var<private> fpl: i32; var<private> sx1: i32; var<private> sx2: i32; var<private> b0: i32;

fn setup() {
  let b = G.vsize; R.det = G.detail; R.sw = select(320, 32 * b, b < 10); R.vh = select(select(168, 200, b == 11), (168 * b / 10) & ~7, b < 10);
  R.vw = R.sw >> u32(R.det); R.vx0 = (320 - R.sw) / 2; R.vy0 = select((168 - R.vh) / 2, 0, b >= 10); R.cx = R.vw / 2; R.cy = R.vh / 2;
  let f = fdiv(R.cx << 16u, T[T_TAN + 3072]);
  for (var i = 0; i < 4096; i++) {
    let t = T[T_TAN + i]; var x = 0;
    if (t > 131072) { x = 0; } else if (t < -131072) { x = R.vw; } else { x = clamp(((R.cx << 16u) - fmul(t, f) + 65535) >> 16u, 0, R.vw); }
    R.atox[i] = x;
  }
  var i = 0; for (var x = R.vw; x >= 0; x--) { while (R.atox[i] > x) { i += 1; } R.xtoa[x] = (i << 19u) - A90; }
}
// columns between two angles; false if nothing can be seen
fn span(b: i32, e: i32) -> bool {
  let E = R.xtoa[0]; let sp_ = u32(b - e); var l = b - R.eyea; var r = e - R.eyea;
  var t = u32(l + E); let e2 = u32(2 * E);
  if (t > e2) { if (t - e2 >= sp_) { return false; } l = E; }
  t = u32(E - r); if (t > e2) { if (t - e2 >= sp_) { return false; } r = -E; }
  sx1 = R.atox[u32(l + A90) >> 19u]; sx2 = R.atox[u32(r + A90) >> 19u]; return sx1 != sx2;
}
fn boxseen(n: i32, k: i32) -> bool {
  let o = k * 4; let t = G.nd[n].box[o]; let b = G.nd[n].box[o + 1]; let l = G.nd[n].box[o + 2]; let r = G.nd[n].box[o + 3]; let x = R.eyex; let y = R.eyey;
  let we = select(select(2, 1, x < r), 0, x <= l); let ns = select(select(2, 1, y > b), 0, y >= t);
  if (we == 1 && ns == 1) { return true; }
  // left end and right end: bit 0 east, bit 1 north
  let c = array<i32, 9>(3 | (0 << 2u), 3 | (2 << 2u), 1 | (2 << 2u), 2 | (0 << 2u), 0, 1 | (3 << 2u), 2 | (1 << 2u), 0 | (1 << 2u), 0 | (3 << 2u))[ns * 3 + we];
  let a = ptoa(x, y, select(l, r, (c & 1) != 0), select(b, t, (c & 2) != 0)); let e = ptoa(x, y, select(l, r, (c & 4) != 0), select(b, t, (c & 8) != 0));
  if (a - e < 0) { return true; }
  if (!span(a, e)) { return false; }
  for (var i = sx1; i < sx2; i++) { if (shutc[i + 1] == 0) { return true; } }
  return false;
}
fn newplane(h: i32, pic: i32, light: i32) -> i32 {
  let n = R.npl; if (n >= 128) { fail(60, 0); return 0; }
  R.npl = n + 1; R.pl[n] = Plane(h, pic, light, 320, -1); for (var i = 0; i < R.vw; i++) { R.plrow[n * 320 + i] = -1; } return n;
}
fn findplane(h0: i32, pic: i32, l0: i32) -> i32 {
  var h = h0; var l = l0; if (pic == G.skyflat) { h = 0; l = 0; }
  for (var i = 0; i < R.npl; i++) { if (R.pl[i].h == h && R.pl[i].pic == pic && R.pl[i].light == l) { return i; } }
  return newplane(h, pic, l);
}
fn checkplane(p: i32, a: i32, b: i32) -> i32 {
  var used = false; for (var x = a; x <= b; x++) { if (R.plrow[p * 320 + x] != -1) { used = true; break; } }
  if (!used) { return p; } return newplane(R.pl[p].h, R.pl[p].pic, R.pl[p].light);
}
fn s16(v: i32) -> i32 { return (v << 16u) >> 16u; }
fn wall(x: i32, a: i32, z: i32, tex: i32, tc: i32, mid: i32, v: i32, table: i32) {
  if (a > z) { return; } if (a < 0 || z >= 200) { fail(61, x); return; }
  let n = R.nwc; if (n >= MAXWC) { return; } R.nwc = n + 1;
  R.wc[n] = Wcol(a | (z << 16u), (u32(tex) << 16u) | u32(tc & G.tex[tex].mask), v, mid, table, -1);
  if (R.wchead[x] < 0) { R.wchead[x] = n; } else { R.wc[R.wctail[x]].next = n; } R.wctail[x] = n;
}
fn pdist(x: i32, y: i32) -> i32 {
  let dx = abs(x - R.eyex); let dy = abs(y - R.eyey); let g = max(dx, dy); let s = min(dx, dy); if (g == 0) { return 0; }
  return fdiv(g, T[T_SINE + i32(u32(T[T_ATAN + (fdiv(s, g) >> 5u)] + A90) >> 19u)]);
}
fn truescale(x: i32, n: i32, D: i32) -> i32 {
  let g = A90 + R.eyea + R.xtoa[x] - n; let p = fmul(R.cx << 16u, fsin(g)) << u32(R.det); let w = fmul(D, fsin(A90 + R.xtoa[x]));
  if (w > (p >> 16u)) { return clamp(fdiv(p, w), 256, 64 * FU); } return 64 * FU;
}
fn stretch(sg: i32, x1: i32, x2: i32) {
  if (R.nds >= 256) { return; }
  let d = R.nds; R.nds = d + 1; let ln = G.seg[sg].line; let sd = G.seg[sg].side; G.ln[ln].flags |= 256; let fl = G.ln[ln].flags;
  let n = G.seg[sg].angle + A90; let df = n - b0; var s = df; if (s < 0) { s = -s; } if (u32(s) > u32(A90)) { s = A90; }
  let r = pdist(G.seg[sg].x1, G.seg[sg].y1); let D = fmul(r, fsin(A90 - s));
  let S1 = truescale(x1, n, D); var S2 = S1; var e = 0; if (x2 > x1) { S2 = truescale(x2, n, D); e = (S2 - S1) / (x2 - x1); }
  let f = G.seg[sg].front; let b = G.seg[sg].back; let fc = G.sec[f].ceilh; let ff = G.sec[f].floorh; let eye = R.eyez;
  var top = fc - eye; let bot = ff - eye; var bc = 0; var bf = 0; let yo = G.sd[sd].yoff; let cy = R.cy;
  var endc = true; var endf = true; var mid = 0; var up = 0; var lo = 0; var hole = 0; var mm = 0; var um = 0; var lm = 0;
  var sil = 3; var bsil = 0x7fffffff; var tsil = i32(0x80000000u); var fixedl = 3; var hi = 0; var low = 0;
  if (b < 0) {
    mid = G.sd[sd].mid; if ((fl & 16) != 0) { mm = ff + (G.tex[mid].h << 16u) - eye; } else { mm = top; } mm += yo;
  } else {
    sil = 0; fixedl = 0; bsil = 0; tsil = 0; bc = G.sec[b].ceilh; bf = G.sec[b].floorh;
    if (ff > bf) { sil = 1; bsil = ff; } else if (bf > eye) { sil = 1; bsil = 0x7fffffff; }
    if (fc < bc) { sil |= 2; tsil = fc; } else if (bc < eye) { sil |= 2; tsil = i32(0x80000000u); }
    if (bc <= ff) { fixedl |= 1; bsil = 0x7fffffff; sil |= 1; }
    if (bf >= fc) { fixedl |= 2; tsil = i32(0x80000000u); sil |= 2; }
    hi = bc - eye; low = bf - eye;
    if (G.sec[f].ceilpic == G.skyflat && G.sec[b].ceilpic == G.skyflat) { top = hi; }
    let lt = G.sec[f].light != G.sec[b].light;
    endf = low != bot || G.sec[f].floorpic != G.sec[b].floorpic || lt; endc = hi != top || G.sec[f].ceilpic != G.sec[b].ceilpic || lt;
    if (bc <= ff || bf >= fc) { endc = true; endf = true; }
    if (hi < top) { up = G.sd[sd].top; if ((fl & 8) != 0) { um = top; } else { um = bc + (G.tex[up].h << 16u) - eye; } um += yo; }
    if (low > bot) { lo = G.sd[sd].bot; if ((fl & 16) != 0) { lm = top; } else { lm = low; } lm += yo; }
    hole = G.sd[sd].mid;
    if (hole != 0) { if ((sil & 1) == 0) { sil |= 1; bsil = 0x7fffffff; } if ((sil & 2) == 0) { sil |= 2; tsil = i32(0x80000000u); } }
  }
  if (ff >= eye) { endf = false; } if (fc <= eye && G.sec[f].ceilpic != G.skyflat) { endc = false; }
  var o = fmul(r, fsin(s)); if (df >= 0) { o = -o; } o += G.sd[sd].xoff + G.seg[sg].offset;
  let center = A90 + R.eyea - n;
  var q = lstep(G.sec[f].light); if (G.seg[sg].y1 == G.seg[sg].y2) { q -= 1; } else if (G.seg[sg].x1 == G.seg[sg].x2) { q += 1; }
  let w = x2 - x1 + 1; let cl = R.nclip; R.nclip += w;
  R.nremem += w * (i32(hole != 0) + i32((sil & 2) != 0 && (fixedl & 2) == 0) + i32((sil & 1) != 0 && (fixedl & 1) == 0));
  R.ds[d] = Dseg(x1, x2, S1, S2, e, sil, bsil, tsil, sg, cl, hole, center, D, o, q, fixedl);
  if (endc) { if (cpl >= 0) { cpl = checkplane(cpl, x1, x2); } else { endc = false; } }
  if (endf) { if (fpl >= 0) { fpl = checkplane(fpl, x1, x2); } else { endf = false; } }
  let tmid = G.textrans[mid]; let tup = G.textrans[up]; let tlo = G.textrans[lo];
  // edges in 4096ths of a row
  let kt = top >> 4u; let kb = bot >> 4u; let kh = hi >> 4u; let kl = low >> 4u; let c0 = (cy << 16u) >> 4u;
  var rt = c0 - fmul(kt, S1); let dt = -fmul(e, kt); var rb = c0 - fmul(kb, S1); let db = -fmul(e, kb);
  var rh = c0 - fmul(kh, S1); let dh = -fmul(e, kh); var rl = c0 - fmul(kl, S1); let dl = -fmul(e, kl); var sc = S1;
  for (var x = x1; x <= x2; x++) {
    var a = max((rt + 4095) >> 12u, U[x] + 1);
    if (endc) { let y = min(a - 1, L[x] - 1); if (U[x] + 1 <= y) { R.plrow[cpl * 320 + x] = (U[x] + 1) | (y << 16u); R.pl[cpl].x1 = min(R.pl[cpl].x1, x); R.pl[cpl].x2 = max(R.pl[cpl].x2, x); } }
    let z = min(rb >> 12u, L[x] - 1);
    if (endf) { let y = max(z + 1, U[x] + 1); if (y <= L[x] - 1) { R.plrow[fpl * 320 + x] = y | ((L[x] - 1) << 16u); R.pl[fpl].x1 = min(R.pl[fpl].x1, x); R.pl[fpl].x2 = max(R.pl[fpl].x2, x); } }
    if ((mid | up | lo) != 0) {
      let tc = (o - fmul(T[T_TAN + i32(u32(center + R.xtoa[x]) >> 19u)], D)) >> 16u; let v = trowstep(sc); let tb = wtable(q, sc);
      if (mid != 0) { wall(x, a, z, tmid, tc, mm, v, tb); }
      if (up != 0) { let y = min(rh >> 12u, L[x] - 1); if (y >= a) { wall(x, a, y, tup, tc, um, v, tb); U[x] = s16(y); } else { U[x] = s16(a - 1); } }
      else if (b >= 0 && endc) { U[x] = s16(a - 1); }
      if (lo != 0) { let y = max((rl + 4095) >> 12u, U[x] + 1); if (y <= z) { wall(x, y, z, tlo, tc, lm, v, tb); L[x] = s16(y); } else { L[x] = s16(z + 1); } }
      else if (b >= 0 && endf) { L[x] = s16(z + 1); }
    } else if (b >= 0) { if (endc) { U[x] = s16(a - 1); } if (endf) { L[x] = s16(z + 1); } }
    var lu = U[x]; var ll = L[x]; if ((fixedl & 1) != 0) { ll = -1; } if ((fixedl & 2) != 0) { lu = R.vh; }
    R.clips[cl + x - x1] = (lu & 0xffff) | (ll << 16u);
    rt += dt; rb += db; rh += dh; rl += dl; sc += e;
  }
}
fn piece(sg: i32) {
  let a = ptoa(R.eyex, R.eyey, G.seg[sg].x1, G.seg[sg].y1); let e = ptoa(R.eyex, R.eyey, G.seg[sg].x2, G.seg[sg].y2);
  if (a - e < 0) { return; } if (!span(a, e)) { return; } b0 = a;
  let f = G.seg[sg].front; let b = G.seg[sg].back; var solid = b < 0;
  if (!solid) {
    let fc = G.sec[f].ceilh; let ff = G.sec[f].floorh; let bc = G.sec[b].ceilh; let bf = G.sec[b].floorh;
    solid = bc <= ff || bf >= fc;
    if (!solid && bc == fc && bf == ff && G.sec[f].ceilpic == G.sec[b].ceilpic && G.sec[f].floorpic == G.sec[b].floorpic && G.sec[f].light == G.sec[b].light && G.sd[G.seg[sg].side].mid == 0) { return; }
  }
  let x1 = sx1; let x2 = sx2; var x = x1;
  loop {
    while (x < x2 && shutc[x + 1] != 0) { x += 1; } if (x >= x2) { break; }
    let s = x; while (x < x2 && shutc[x + 1] == 0) { x += 1; } stretch(sg, s, x - 1);
  }
  if (solid) {
    var n = 0; for (var i = x1; i <= x2 + 1; i++) { if (shutc[i] != 0 && (i == x1 || shutc[i - 1] == 0)) { n += 1; } }
    if (n == 0) { R.areas += 1; } else if (n > 1) { R.areas += 2 - n; }
    for (var i = x1; i < x2; i++) { shutc[i + 1] = 1; }
  }
}
fn things(s: i32) {
  let q = clamp(lstep(G.sec[s].light), 0, 15); let C = fcos(R.eyea); let Z = fsin(R.eyea); let cf = R.cx << 16u;
  var m = G.sec[s].things;
  while (m != 0) {
    let t = m; m = G.mo[t].snext; let ox = G.mo[t].x - R.eyex; let oy = G.mo[t].y - R.eyey;
    let dep = fmul(ox, C) + fmul(oy, Z); if (dep < 4 * FU) { continue; }
    let sd = fmul(ox, Z) - fmul(oy, C); if (abs(sd) > (dep << 2u)) { continue; }
    let sp_ = G.mo[t].sprite; let fr = G.mo[t].frame & 0x7fff; if (sp_ < 0 || sp_ >= NSPR || fr >= G.sprdefs[sp_].num) { fail(62, t); return; }
    let k = G.sprdefs[sp_].first + fr; var v = 0;
    if (G.sprframes[k].rot == 2) { v = i32(u32(ptoa(R.eyex, R.eyey, G.mo[t].x, G.mo[t].y) - G.mo[t].angle + i32(0x90000000u)) >> 29u); }
    let lump = G.sprframes[k].lump[v]; let flip = ((G.sprframes[k].flip >> u32(v)) & 1) != 0; let pa = lpos(lump); let w = ws(pa);
    let a = fdiv(cf, dep); var tx = sd - (ws(pa + 4) << 16u);
    let x1 = (cf + fmul(tx, a)) >> 16u; if (x1 > R.vw) { continue; }
    tx += w << 16u; let x2 = ((cf + fmul(tx, a)) >> 16u) - 1; if (x2 < 0) { continue; }
    if (R.nvis >= MAXVS) { continue; }
    let n = R.nvis; R.nvis = n + 1; let i = fdiv(FU, a); let S = a << u32(R.det); let fl = G.mo[t].flags; let gzt = G.mo[t].z + (ws(pa + 6) << 16u);
    var st = select(0, (w << 16u) - 1, flip); let xs = select(i, -i, flip); let lx = max(x1, 0); if (lx > x1) { st += xs * (lx - x1); }
    var tb = 0; if ((fl & MF_shadowed) != 0) { tb = -1; } else if (R.fixedt != 0) { tb = R.fixedt; } else if ((G.mo[t].frame & 0x8000) == 0) { tb = wtable(q, S); }
    R.vis[n] = Vis(lx, min(x2, R.vw - 1), S, xs, st, gzt - R.eyez, pa, tb, (fl >> 26u) & 3, G.mo[t].x, G.mo[t].y, G.mo[t].z, gzt, i >> u32(R.det), 0, 0);
  }
}
fn subsector(n: i32) {
  let s = G.ss[n].sec; fpl = -1; cpl = -1; let fh = G.sec[s].floorh; let ch = G.sec[s].ceilh;
  if (fh < R.eyez) { fpl = findplane(fh, G.sec[s].floorpic, G.sec[s].light); }
  if (ch > R.eyez || G.sec[s].ceilpic == G.skyflat) { cpl = findplane(ch, G.sec[s].ceilpic, G.sec[s].light); }
  if (R.secdone[s] != R.stamp) { R.secdone[s] = R.stamp; things(s); }
  for (var i = 0; i < G.ss[n].num; i++) { piece(G.ss[n].first + i); }
  if (R.areas > 32) { fail(63, R.areas); }
}
fn weapon(p: i32) {
  let body = G.pl[p].mo; let q = clamp(lstep(G.sec[G.mo[body].sec].light), 0, 15); let inv = G.pl[p].powers[PW_INVIS];
  for (var k = 0; k < 2; k++) {
    let s = G.pl[p].psp[k].st; if (s <= 0) { continue; }
    let sp_ = G.states[s].sprite; let fr = G.states[s].frame & 0x7fff; if (sp_ < 0 || sp_ >= NSPR || fr >= G.sprdefs[sp_].num) { fail(64, s); return; }
    let f = G.sprdefs[sp_].first + fr; let pa = lpos(G.sprframes[f].lump[0]); let flip = (G.sprframes[f].flip & 1) != 0; let w = ws(pa);
    let a = FU * R.vw / 320; let i = FU * 320 / R.vw; let cf = R.cx << 16u;
    var tx = G.pl[p].psp[k].sx - 160 * FU - (ws(pa + 4) << 16u); let x1 = (cf + fmul(tx, a)) >> 16u; if (x1 > R.vw) { continue; }
    tx += w << 16u; let x2 = ((cf + fmul(tx, a)) >> 16u) - 1; if (x2 < 0) { continue; }
    var st = select(0, (w << 16u) - 1, flip); let xs = select(i, -i, flip); let lx = max(x1, 0); if (lx > x1) { st += xs * (lx - x1); }
    var tb = 0; if (inv > 128 || (inv & 8) != 0) { tb = -1; } else if (R.fixedt != 0) { tb = R.fixedt; } else if ((G.states[s].frame & 0x8000) == 0) { tb = tabl(q, 160 * 47 / R.sw); }
    R.vis[R.nvis + R.npsp] = Vis(lx, min(x2, R.vw - 1), a << u32(R.det), xs, st, 100 * FU + FU / 2 - G.pl[p].psp[k].sy + (ws(pa + 6) << 16u), pa, tb, 0, 0, 0, 0, 0, i >> u32(R.det), 0, 0);
    R.npsp += 1;
  }
}
fn scene() {
  let p = G.displayp; let body = G.pl[p].mo; R.eyex = G.mo[body].x; R.eyey = G.mo[body].y; R.eyez = G.pl[p].viewz; R.eyea = G.mo[body].angle;
  R.extra = G.pl[p].extralight; R.fixedt = G.pl[p].fixedcm; R.stamp += 1; R.nds = 0; R.nvis = 0; R.npsp = 0; R.npl = 0; R.nwc = 0; R.nclip = 0; R.nremem = 0; R.areas = 2; R.nfuzz = 0;
  R.skytex = G.textrans[G.skytex];
  for (var i = 0; i < 320; i++) { U[i] = -1; L[i] = R.vh; shutc[i + 1] = i32(i >= R.vw); R.wchead[i] = -1; } shutc[0] = 1; shutc[321] = 1;
  if (G.numnodes == 0) { subsector(0); }
  else {
    var sp_ = 0; var n = G.numnodes - 1; var go = true;
    loop {
      if (go) { // down to the near side
        while ((n & 0x8000) == 0) {
          let k = nodeside(R.eyex, R.eyey, G.nd[n].x, G.nd[n].y, G.nd[n].dx, G.nd[n].dy);
          if (sp_ >= 1024) { fail(65, 0); return; } R.walk[sp_] = n * 2 + (k ^ 1); sp_ += 1; n = G.nd[n].kid[k];
        }
        subsector(n & 0x7fff); if (G.error != 0) { return; }
      }
      if (sp_ == 0) { break; } sp_ -= 1; let w = R.walk[sp_];
      go = boxseen(w >> 1u, w & 1); if (go) { n = G.nd[w >> 1u].kid[w & 1]; }
    }
  }
  if (R.nremem > 20480) { fail(66, R.nremem); return; }
  // objects from far to near
  for (var i = 0; i < R.nvis; i++) { var j = i; let s = R.vis[i].scale; while (j > 0 && R.vis[R.order[j - 1]].scale > s) { R.order[j] = R.order[j - 1]; j -= 1; } R.order[j] = i; }
  weapon(p); for (var i = 0; i < R.npsp; i++) { R.order[R.nvis + i] = R.nvis + i; }
  for (var i = 0; i < R.nvis + R.npsp; i++) { if (R.vis[R.order[i]].table < 0) { R.vis[R.order[i]].p0 = R.nfuzz; R.nfuzz += 1; } }
}
// one step of the melt; whether any band moved
fn meltstep() -> bool {
  var any = false;
  for (var i = 0; i < 160; i++) {
    let f = R.wy[i]; if (f < 0) { R.wy[i] = f + 1; any = true; } else if (f < 200) { R.wy[i] = min(200, f + select(8, f + 1, f < 16)); any = true; }
  }
  return any;
}
@compute @workgroup_size(1)
fn main() {
  R.on = 0; if (G.pc != DRAWPC || G.error != 0) { return; }
  let ph = G.phase; R.drawn = 0;
  if (G.wiping != 0) { // only the page gets here: one refresh of a running melt
    var n = 1; if (R.seq != P.v[PV_SEQ]) { n = max(1, P.v[PV_CLOCK]); } else if (R.seq == P.v[PV_SEQ]) { return; }
    R.seq = P.v[PV_SEQ]; R.on = 2; R.wmoved = 0; for (var i = 0; i < n; i++) { if (meltstep()) { R.wmoved = 1; } } return;
  }
  R.on = 1; R.seq = P.v[PV_SEQ];
  if (G.needsize != 0) { G.needsize = 0; G.vsize = G.setvsize; G.detail = G.setdetail; G.borderdraw = 3; G.oldphase = -1; }
  let key = G.vsize * 2 + G.detail + 100; if (R.key != key) { R.key = key; setup(); }
  R.melt = i32(ph != G.lastvphase || G.wipe != 0); G.wipe = 0; R.fzpass = 0;
  R.view = i32(ph == 0 && G.amactive == 0 && G.gametic != 0);
  if (R.view != 0) { scene(); }
}
