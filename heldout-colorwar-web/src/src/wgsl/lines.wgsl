// Views 2 and 3: lines of the map, foot lines and the aiming line over the floors (views sections 4 to 6)
fn key_colour(s: i32) -> i32 { switch (s) { case 26, 32, 99, 133: { return 200; } case 27, 34, 136, 137: { return 231; } case 28, 33, 134, 135: { return 176; } default: { return 70; } } }
fn segdist(a: vec2<f32>, b: vec2<f32>) -> f32 { let d = b - a; let t = clamp(-dot(a, d) / max(dot(d, d), 1e-6), 0.0, 1.0); return length(a + d * t); }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let x = i32(id.x); let bx = cf(16); let by = cf(17); let zm = cf(15); let top = g[G_VIEW] == 3; let sc = 0.75 * zm; let ca = cf(3); let sa = cf(4);
  let aa = (i32(floor(atan2(sa, ca) * 1303.7972938)) + 8192) & 8191; let reach = min(1024.0, bitcast<f32>(pic[VISB + aa * 2 + 1]));
  let alive = g[pofs2(g[G_VIEWPL]) + P_HEALTH] > 0;
  for (var r = 0; r < 336; r++) {
    let q = r * 640 + x; let o = pic[VWB + q]; var e = 0.0; var n = 0.0;
    if (top) { e = (f32(x) + 0.5 - 320.0) / sc; n = (168.0 - f32(r) - 0.5) / sc; }
    else { if ((o & 1024u) == 0u) { continue; } let k = (f32(x) + 0.5 - 320.0) / (0.625 * zm); let s = bitcast<f32>(pic[DEP + q]); e = (s + k) * 0.5; n = (s - k) * 0.5; }
    var best = -1; var rank = 9;
    let px = e + bx; let py = n + by; let m = 2.6 / sc; let ox = px - fx(g[G_BMX]); let oy = py - fx(g[G_BMY]); let c0 = i32(floor((ox - m) / 128.0)); let c1 = i32(floor((ox + m) / 128.0)); let r0 = i32(floor((oy - m) / 128.0)); let r1 = i32(floor((oy + m) / 128.0));
    for (var cr = r0; cr <= r1; cr++) { for (var cc = c0; cc <= c1; cc++) { if (cc < 0 || cr < 0 || cc >= g[G_BMW] || cr >= g[G_BMH]) { continue; }
      var p = g[G_BMAP] + g[g[G_BMAP] + 4 + cr * g[G_BMW] + cc];
      for (var i = 0; i < 400; i++) { let nn = g[p]; p++; if (nn == -1) { break; } let l = g[G_LINES] + nn * LS; let a = vec2(fx(g[l]) - px, fx(g[l + 1]) - py); let b = vec2(fx(g[l + 2]) - px, fx(g[l + 3]) - py); let F = g[l + L_FS]; let K = g[l + L_BS]; let shut = blocks_view(l);
        if (top) {
          let d = segdist(a, b) * sc; if (d > 1.6) { continue; } var c = 0; var w = 0.0; var rk = 0;
          if (K == 0 || (g[l + L_FLAGS] & 32) != 0) { c = 88; w = 1.5; } else if (shut) { c = key_colour(g[l + L_SPECIAL]); w = 1.5; rk = 1; } else { let h = abs(g[F + C_FLOOR] - g[K + C_FLOOR]); if (h > 24 * U) { c = 96; w = 1.0; rk = 2; } else if (h > 0) { c = 104; w = 0.5; rk = 3; } else { continue; } }
          if (d > w || rk >= rank) { continue; }
          // seen or known next to the line, on either side
          let dd = b - a; let t = clamp(-dot(a, dd) / max(dot(dd, dd), 1e-6), 0.0, 1.0); let near = vec2(e, n) + a + dd * t; let nm = vec2(dd.y, -dd.x) / max(length(dd), 1e-3); var st = 0;
          if (seen_from_body(near.x + nm.x, near.y + nm.y)) { st = 2; } else if (K != 0 && seen_from_body(near.x - nm.x, near.y - nm.y)) { st = 2; } else if (known(near.x + nm.x + bx, near.y + nm.y + by, F)) { st = 1; } else if (K != 0) { if (known(near.x - nm.x + bx, near.y - nm.y + by, K)) { st = 1; } }
          if (st == 0) { continue; } rank = rk; best = lightmap(select(12, 0, st == 2), c);
        } else {
          if (!shut && !((g[l + L_FLAGS] & 1) != 0 && g[g[G_SIDES] + g[l + L_SD0] * DS + D_MID] != 0)) { continue; }
          let dd = b - a; let right = dd.x * -a.y - dd.y * -a.x <= 0.0; let nm = select(vec2(-dd.y, dd.x), vec2(dd.y, -dd.x), right); if (nm.x + nm.y < -1e-3 * length(dd)) { continue; }   // faces the camera
          let sa2 = vec2((a.x - a.y) * 0.625, (a.x + a.y) * 0.3125) * zm; let sb = vec2((b.x - b.y) * 0.625, (b.x + b.y) * 0.3125) * zm; if (segdist(sa2, sb) < 2.0) { best = lightmap(select(12, 0, (o & 512u) != 0u), 105); rank = 0; }
        }
      } } }
    if (alive && (o & 512u) != 0u) { let al = e * ca + n * sa; let b = abs(e * sa - n * ca); if (al > 8.0 && al < reach) { let pl = select(length(vec2((ca - sa) * 0.625, (ca + sa) * 0.3125)), 0.75, top) * zm; let pb = select(abs(ca - sa) * 0.0 + 0.44, 0.75, top) * zm; if (b * pb < 0.8 && fract(al * pl / 8.0) < 0.15) { best = 183; } } }
    if (best >= 0) { pic[VWB + q] = (o & ~255u) | u32(best) | 512u; }
  }
}
fn pofs2(i: i32) -> i32 { return PL + i * PLS; }
