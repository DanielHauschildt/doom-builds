// ---- the lumps of a map become arrays (03 §2, §3) ----
fn mapname() -> vec2<u32> {
  let m = u32(G.map);
  if (G.commercial != 0) { return vec2<u32>(0x3050414Du + ((m / 10u) << 24u), 48u + m % 10u); }
  return vec2<u32>(0x304D3045u + (u32(G.episode) << 8u) + (m << 24u), 0u);
}
fn needtex(t: i32) { if (t >= 0 && t < G.numtex && G.tex[t].need == 0) { G.tex[t].need = 1; } }
fn sidetex(a: i32) -> i32 { let t = texfind(name8(a)); if (t < 0) { fail(52, a); return 0; } return t; }
@compute @workgroup_size(1)
fn main() {
  if (G.pc != LOADPC || G.error != 0) { return; }
  let st = G.a[0]; let l = G.maplump;
  switch (st) {
    case 0: {
      for (var p = 0; p < 4; p++) {
        G.pl[p].kills = 0; G.pl[p].items = 0; G.pl[p].secrets = 0;
        let k = G.pl[p].attacker; if (k != 0 && k < MAXMO - 8) { G.mo[MAXMO - 8 + p] = G.mo[k]; G.pl[p].attacker = MAXMO - 8 + p; }
      }
      G.totkills = 0; G.totitems = 0; G.totsecret = 0; G.pl[G.consolep].viewz = 1; G.sqn = 0;
      for (var i = 0; i < 16; i++) { G.chans[i].sfx = 0; }
      for (var i = 0; i < MAXMO; i++) { G.mo[i].gone = 2; }
      for (var i = 0; i < MAXMV; i++) { G.mv[i].gone = 2; }
      G.thhead = 0; G.thtail = 0; G.moalloc = 0; G.mvalloc = 0; G.leveltime = 0; G.bodyq = 0; G.ndmstarts = 0;
      let m = findlump(mapname()); if (m < 0) { fail(50, G.map); return; }
      G.maplump = m; G.thingsoff = lpos(m + 1); G.numthings = llen(m + 1) / 10; G.numlines = llen(m + 2) / 14; G.numsides = llen(m + 3) / 30; G.numverts = llen(m + 4) / 4;
      G.numsegs = llen(m + 5) / 12; G.numssec = llen(m + 6) / 4; G.numnodes = llen(m + 7) / 28; G.numsectors = llen(m + 8) / 26;
      G.rejoff = lpos(m + 9); G.rejlen = llen(m + 9); G.bmapoff = lpos(m + 10);
      G.bmapx = ws(G.bmapoff) << 16u; G.bmapy = ws(G.bmapoff + 2) << 16u; G.bmapw = ws(G.bmapoff + 4); G.bmaph = ws(G.bmapoff + 6);
      if (G.numlines > 32768 || G.numsides > 65536 || G.numsegs > 65536 || G.numsectors >= PHSEC || G.numnodes > 32768 || G.numssec > 32768 || G.bmapw * G.bmaph > BMAPCELLS) { fail(51, 0); return; }
      for (var i = 0; i < G.bmapw * G.bmaph; i++) { G.blk[i] = 0; }
      var q = lpos(m + 8);
      for (var i = 0; i < G.numsectors; i++) {
        let f = findlump(name8(q + 4)); let c = findlump(name8(q + 12)); if (f < 0 || c < 0) { fail(53, i); return; }
        G.sec[i] = Sector(ws(q) << 16u, ws(q + 2) << 16u, f - G.firstflat, c - G.firstflat, ws(q + 20), ws(q + 22), ws(q + 24), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        q += 26;
      }
      G.sec[PHSEC] = Sector(1675863, 7341812, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
      q = lpos(m + 4); for (var i = 0; i < G.numverts; i++) { G.vx[i] = ws(q) << 16u; G.vy[i] = ws(q + 2) << 16u; q += 4; }
    }
    case 1: {
      var q = lpos(l + 3);
      for (var i = 0; i < G.numsides; i++) { G.sd[i] = Side(ws(q) << 16u, ws(q + 2) << 16u, sidetex(q + 4), sidetex(q + 12), sidetex(q + 20), ws(q + 28)); q += 30; }
    }
    case 2: {
      var q = lpos(l + 2); let vc = G.validcount;
      for (var i = 0; i < G.numlines; i++) {
        let a = ws(q); let b = ws(q + 2); let s0 = ws(q + 10); let s1 = ws(q + 12); if (s0 < 0) { fail(54, i); return; }
        var bk = -1; if (s1 != -1) { bk = G.sd[s1].sec; } let x = G.vx[a]; let y = G.vy[a];
        G.ln[i] = Line(x, y, G.vx[b] - x, G.vy[b] - y, G.vx[b], G.vy[b], ws(q + 4), ws(q + 6), ws(q + 8), s0, s1, G.sd[s0].sec, bk, 0, 0, 0); q += 14;
      }
      q = lpos(l + 5);
      for (var i = 0; i < G.numsegs; i++) {
        let a = ws(q); let b = ws(q + 2); let li = ws(q + 6); let sd = ws(q + 8); let s = select(G.ln[li].side1, G.ln[li].side0, sd == 0); if (s < 0) { fail(55, i); return; }
        var bk = -1; if ((G.ln[li].flags & 4) != 0) { let o = select(G.ln[li].side0, G.ln[li].side1, sd == 0); if (o >= 0) { bk = G.sd[o].sec; } else { bk = PHSEC; } }
        G.seg[i] = Seg(G.vx[a], G.vy[a], G.vx[b], G.vy[b], ws(q + 4) << 16u, ws(q + 10) << 16u, li, s, G.sd[s].sec, bk); q += 12;
      }
      q = lpos(l + 6); for (var i = 0; i < G.numssec; i++) { let f = ws(q + 2) & 0xffff; G.ss[i] = Ssec(G.seg[f].front, ws(q), f, 0); q += 4; }
      q = lpos(l + 7);
      for (var i = 0; i < G.numnodes; i++) {
        G.nd[i].x = ws(q) << 16u; G.nd[i].y = ws(q + 2) << 16u; G.nd[i].dx = ws(q + 4) << 16u; G.nd[i].dy = ws(q + 6) << 16u;
        for (var k = 0; k < 8; k++) { G.nd[i].box[k] = ws(q + 8 + k * 2) << 16u; } G.nd[i].kid[0] = wu(q + 24); G.nd[i].kid[1] = wu(q + 26); q += 28;
      }
    }
    case 3: {
      var n = 0;
      for (var i = 0; i < G.numlines; i++) { let f = G.ln[i].front; let b = G.ln[i].back; G.sec[f].lcount += 1; if (b >= 0 && b != f) { G.sec[b].lcount += 1; } }
      for (var i = 0; i < G.numsectors; i++) { G.sec[i].lstart = n; n += G.sec[i].lcount; G.sec[i].lcount = 0; } G.totlines = n;
      for (var i = 0; i < G.numlines; i++) {
        let f = G.ln[i].front; let b = G.ln[i].back; G.seclines[G.sec[f].lstart + G.sec[f].lcount] = i; G.sec[f].lcount += 1;
        if (b >= 0 && b != f) { G.seclines[G.sec[b].lstart + G.sec[b].lcount] = i; G.sec[b].lcount += 1; }
      }
      for (var i = 0; i < G.numsectors; i++) {
        var w = 0x7fffffff; var e = i32(0x80000000u); var s = w; var t = e;
        for (var k = 0; k < G.sec[i].lcount; k++) {
          let li = G.seclines[G.sec[i].lstart + k];
          for (var j = 0; j < 2; j++) {
            let x = select(G.ln[li].x2, G.ln[li].x1, j == 0); let y = select(G.ln[li].y2, G.ln[li].y1, j == 0);
            if (x < w) { w = x; } else if (x > e) { e = x; } if (y < s) { s = y; } else if (y > t) { t = y; }
          }
        }
        if (G.sec[i].lcount == 0) { G.sec[i].sx = 0; G.sec[i].sy = 0; } else { G.sec[i].sx = (w + e) / 2; G.sec[i].sy = (s + t) / 2; }
        G.sec[i].bx1 = min((e - G.bmapx + 32 * FU) >> 23u, G.bmapw - 1); G.sec[i].bx0 = max((w - G.bmapx - 32 * FU) >> 23u, 0);
        G.sec[i].by1 = min((t - G.bmapy + 32 * FU) >> 23u, G.bmaph - 1); G.sec[i].by0 = max((s - G.bmapy - 32 * FU) >> 23u, 0);
      }
    }
    default: {
      if ((P.v[PV_FLAGS] & 2) == 0) { // which textures can be seen here
        for (var i = 0; i < G.numtex; i++) { G.tex[i].need = 0; }
        for (var i = 0; i < G.numsides; i++) { needtex(G.sd[i].top); needtex(G.sd[i].mid); needtex(G.sd[i].bot); }
        for (var i = 0; i < G.numswitch * 2; i++) { if (G.tex[G.switches[i]].need != 0) { needtex(G.switches[i ^ 1]); } }
        for (var i = 0; i < G.nanims; i++) { if (G.anims[i].flat_ != 0) { continue; } var any = false; let f = G.anims[i].first; let e = f + G.anims[i].count; for (var k = f; k < e; k++) { if (G.tex[k].need != 0) { any = true; } } if (any) { for (var k = f; k < e; k++) { needtex(k); } } }
        needtex(G.skytex); var c = 0;
        for (var i = 0; i < G.numtex; i++) { if (G.tex[i].need != 0) { G.tex[i].comp = c; c += G.tex[i].compsize; } }
        if (c > 8388608) { fail(56, c); } G.compused = c; G.pc = COMPPC; G.a[0] = 0; return;
      }
      G.pc = PC_things; return;
    }
  }
  G.a[0] = st + 1;
}
