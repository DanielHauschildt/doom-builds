// ---- objects, walls with holes and the weapon, one screen column each (09 §8.3 to §12) ----
// First pass: only counts the rows that each shadow covers, because its pattern goes on from column to column. Second pass: draws.
var<private> x: i32; var<private> o: i32; var<private> count: bool; var<private> done: array<u32, 8>; var<private> fz: i32;
const FZ = array<i32, 2>(18996661, 24054999); // the pattern of 50 steps: 1 the row below, 0 the row above
fn lim(c: i32, upper: bool) -> i32 { if (upper) { return (c << 16u) >> 16u; } return c >> 16u; }
// strips of one column: place of its head, T, S, v, limits, light table, player color; table -1: shadow
fn strips(p0: i32, end: i32, T_: i32, S: i32, v: i32, cu: i32, cl: i32, table: i32, trans: i32) {
  var p = p0; let e0 = (R.cy << 16u) - fmul(T_, S);
  for (var guard = 0; guard < 256; guard++) {
    if (p >= end) { return; } let t = px(p); if (t == 255) { return; } let n = px(p + 1);
    let e = e0 + S * t; var a = (e + 65535) >> 16u; var z = (e + S * n - 1) >> 16u; a = max(a, cu + 1); z = min(z, cl - 1);
    if (a <= z) {
      if (table >= 0) {
        if (!count) {
          let tm = T_ - (t << 16u); var f = tm + (a - R.cy) * v; if (a < 0 || z >= 200) { fail(67, a); return; }
          for (var y = a; y <= z; y++) {
            var k = f >> 16u; if (trans == 0) { k &= 127; } var c = px(p + 3 + k);
            if (trans != 0 && c >= 0x70 && c < 0x80) { c = array<i32, 4>(0x70, 0x60, 0x40, 0x20)[trans] + (c & 15); }
            R.fb[o + y * 320] = u32(shade(table, c)); f += v;
          }
        }
      } else {
        if (a == 0) { a = 1; } if (z == R.vh - 1) { z = R.vh - 2; }
        if (a <= z) {
          if (!count) { for (var y = a; y <= z; y++) { let k = fz % 50; let d = select(-320, 320, ((FZ[k / 25] >> u32(k % 25)) & 1) != 0); R.fb[o + y * 320] = u32(shade(6, i32(R.fb[o + y * 320 + d]))); fz += 1; } }
          else { fz += z - a + 1; }
        }
      }
    }
    p += n + 4;
  }
}
fn hole(d: i32) { // the middle texture of stretch d in this column
  if ((done[d >> 5u] & (1u << u32(d & 31))) != 0u || count) { return; } done[d >> 5u] |= 1u << u32(d & 31);
  let sg = R.ds[d].seg; let sd = G.seg[sg].side; let f = G.seg[sg].front; let b = G.seg[sg].back; let t = G.textrans[R.ds[d].midtex];
  let tc = ((R.ds[d].offs - fmul(T[T_TAN + i32(u32(R.ds[d].center + R.xtoa[x]) >> 19u)], R.ds[d].dist))) >> 16u; let tc16 = (tc << 16u) >> 16u; if (tc16 == 32767) { return; }
  let S = R.ds[d].s1 + (x - R.ds[d].x1) * R.ds[d].step; let cl = R.clips[R.ds[d].clip + x - R.ds[d].x1];
  var T_ = 0; if ((G.ln[G.seg[sg].line].flags & 16) != 0) { T_ = max(G.sec[f].floorh, G.sec[b].floorh) + (G.tex[t].h << 16u); } else { T_ = min(G.sec[f].ceilh, G.sec[b].ceilh); }
  T_ += G.sd[sd].yoff - R.eyez;
  let a = tcol(t, tc16); var end = 0x7fffffff; if (a < 0) { if ((a & 0x7fffffff) == G.tex[t].comp) { return; } end = i32(0x80000000u) | (G.tex[t].comp + G.tex[t].used); }
  strips(a - 3, end, T_, S, trowstep(S), lim(cl, true), lim(cl, false), wtable(R.ds[d].q, S), 0);
}
@compute @workgroup_size(8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let sx = i32(id.x); if (R.on != 1 || R.view == 0 || sx < R.vx0 || sx >= R.vx0 + R.sw) { return; }
  count = R.fzpass == 0; if (count && (R.nfuzz == 0 || ((sx - R.vx0) & R.det) != 0)) { return; }
  x = (sx - R.vx0) >> u32(R.det); o = R.vy0 * 320 + sx;
  let nv = R.nvis;
  for (var i = 0; i <= nv + R.npsp; i++) {
    if (i == nv) { for (var d = R.nds - 1; d >= 0; d--) { if (R.ds[d].midtex != 0 && x >= R.ds[d].x1 && x <= R.ds[d].x2) { hole(d); } } } // what no object stood before
    if (i == nv + R.npsp) { break; }
    let k = R.order[i]; let sh = R.vis[k].table < 0;
    if (sh) { fz = 0; if (count) { R.fuzz[R.vis[k].p0 * 320 + x] = 0; } else { fz = R.fuzz[R.vis[k].p0 * 320 + x]; } }
    if (x < R.vis[k].x1 || x > R.vis[k].x2 || (count && !sh)) { continue; }
    var cu = -2; var cl = -2;
    if (i < nv) {
      let vs = R.vis[k].scale;
      for (var d = R.nds - 1; d >= 0; d--) {
        if (x < R.ds[d].x1 || x > R.ds[d].x2) { continue; }
        var sil = R.ds[d].sil; if (sil == 0 && R.ds[d].midtex == 0) { continue; }
        let hi = max(R.ds[d].s1, R.ds[d].s2); let lo = min(R.ds[d].s1, R.ds[d].s2);
        var behind = hi < vs;
        if (!behind && lo < vs) { let s = R.ds[d].seg; behind = nodeside(R.vis[k].gx, R.vis[k].gy, G.seg[s].x1, G.seg[s].y1, G.seg[s].x2 - G.seg[s].x1, G.seg[s].y2 - G.seg[s].y1) == 0; }
        if (behind) { if (R.ds[d].midtex != 0) { hole(d); } continue; }
        if (R.vis[k].gz >= R.ds[d].bsil) { sil &= ~1; } if (R.vis[k].gzt <= R.ds[d].tsil) { sil &= ~2; }
        let c = R.clips[R.ds[d].clip + x - R.ds[d].x1];
        if ((sil & 1) != 0 && cl == -2) { cl = lim(c, false); } if ((sil & 2) != 0 && cu == -2) { cu = lim(c, true); }
      }
    }
    if (cu == -2) { cu = -1; } if (cl == -2) { cl = R.vh; }
    let pa = R.vis[k].lump; let col = (R.vis[k].start + (x - R.vis[k].x1) * R.vis[k].xstep) >> 16u;
    if (col < 0 || col >= ws(pa)) { fail(68, col); return; }
    strips(pa + wi(pa + 8 + col * 4), 0x7fffffff, R.vis[k].tmid, R.vis[k].scale, R.vis[k].vstep, cu, cl, R.vis[k].table, R.vis[k].trans);
    if (sh && count) { R.fuzz[R.vis[k].p0 * 320 + x] = fz; }
  }
}
