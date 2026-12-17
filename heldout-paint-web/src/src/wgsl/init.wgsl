// Once at the start: WAD directory, textures, sprites, animations, switches, the patch in the DEHACKED lump.
fn n8(p: i32) -> vec2<i32> { return name8(wi(p), wi(p + 4)); }
fn lumpc(a: i32, b: i32) -> i32 { return lump(vec2(a, b)); }
fn add_textures(l: i32) {
  let p = lpos(l); let n = wi(p);
  for (var i = 0; i < n; i++) {
    let q = p + wi(p + 4 + 4 * i); let k = g[G_NUMTEX]; let t = TEXB + k * 8;
    let nm = n8(q); let w = ws(q + 12); let h = ws(q + 14);
    g[t] = nm.x; g[t + 1] = nm.y; g[t + 2] = w; g[t + 3] = h; g[t + 4] = ws(q + 20); g[t + 5] = q; g[t + 6] = g[G_ATLAS];
    var m = 1; while (m * 2 <= w) { m *= 2; }
    g[t + 7] = m - 1; g[G_ATLAS] += w * h;
    var s = hash8(nm) & 4095; var dup = false;
    while (g[THASH + s] != 0) { let o = g[THASH + s] - 1; if (g[TEXB + o * 8] == nm.x && g[TEXB + o * 8 + 1] == nm.y) { dup = true; break; } s = (s + 1) & 4095; }
    if (!dup) { g[THASH + s] = k + 1; }
    g[G_NUMTEX] = k + 1;
  }
}
// ---- patch
var<private> dp: i32; var<private> de: i32; var<private> ln: i32;   // place, end, length of the line in LEVSCR
fn lc(i: i32) -> i32 { if (i < ln) { return g[LEVSCR + i]; } return 0; }
fn isws(c: i32) -> bool { return c == 32 || (c >= 9 && c <= 13); }
fn readline(text: bool) {
  ln = 0; var skip = false;
  while (dp < de) {
    let c = wb(dp); dp++;
    if (c == 10) { break; }
    if (c == 0 || (c == 13 && dp < de && wb(dp) == 10)) { continue; }
    if (skip && isws(c)) { continue; }
    skip = false;
    if (text && c == 92) {
      var d = 0; if (dp < de) { d = wb(dp); dp++; }
      if (d == 13 && dp < de && wb(dp) == 10) { d = 10; dp++; }
      if (d == 10) { skip = true; continue; }
      g[LEVSCR + ln] = select(d, 10, d == 110); ln++; continue;
    }
    if (ln < 8000) { g[LEVSCR + ln] = c; ln++; }
  }
}
// compares the part a..b of the line with a word given as up to four packed numbers of 4 small letters
fn iseq(a: i32, b: i32, w: vec4<i32>) -> bool {
  for (var i = 0; i < 17; i++) {
    var c = 0; if (a + i < b) { c = lc(a + i); if (c >= 65 && c <= 90) { c += 32; } }
    var d = 0; if (i < 16) { d = (w[i / 4] >> (u32(i & 3) * 8u)) & 255; }
    if (c != d) { return false; } if (d == 0) { return true; }
  }
  return true;
}
fn num(a: i32) -> i32 {
  var i = a; var s = 1; var v = 0; while (isws(lc(i))) { i++; }
  if (lc(i) == 45) { s = -1; i++; } else if (lc(i) == 43) { i++; }
  while (lc(i) >= 48 && lc(i) <= 57) { v = v * 10 + lc(i) - 48; i++; }
  return v * s;
}
fn textb(p: i32) -> i32 { return (g[T_TEXTB + (p >> 2u)] >> (u32(p & 3) * 8u)) & 255; }
fn patch_text(a: i32, b: i32, va: i32, vb: i32) {
  for (var t = 0; t < NTEXT; t++) {
    let r = T_TEXT + t * 5; if (g[r + 3] != b - a || b == a) { continue; }
    var ok = true; for (var i = 0; i < b - a; i++) { if (textb(g[r + 2] + i) != lc(a + i)) { ok = false; break; } }
    if (!ok) { continue; }
    let o = g[G_TEXTTOP]; g[G_TEXTTOP] = o + vb - va;
    if (g[G_TEXTTOP] > TEXTBYTES + T_TEXTMAX) { return; }
    for (var i = 0; i < vb - va; i++) { let p = o + i; let s = u32(p & 3) * 8u; let w = T_TEXTB + (p >> 2u); g[w] = (g[w] & ~(255 << s)) | (lc(va + i) << s); }
    for (var u = 0; u < NTEXT; u++) { if (g[T_TEXT + u * 5 + 4] == g[r + 4]) { g[T_TEXT + u * 5] = o; g[T_TEXT + u * 5 + 1] = vb - va; } }
    return;
  }
}
fn patch_cheat(a: i32, b: i32, va: i32, vb: i32) {   // codes: 16 places of 12 letters each, see input.wgsl
  var k = -1;
  if (iseq(a, b, vec4(0x6e616863, 0x6d206567, 0x63697375, 0))) { k = 3; }        // change music
  if (iseq(a, b, vec4(0x69616863, 0x7761736e, 0, 0))) { k = 12; }                 // chainsaw
  if (iseq(a, b, vec4(0x20646f67, 0x65646f6d, 0, 0))) { k = 0; }                  // god mode
  if (iseq(a, b, vec4(0x6f6d6d61, 0x6b202620, 0x00737965, 0))) { k = 2; }         // ammo & keys
  if (iseq(a, b, vec4(0x6f6d6d61, 0, 0, 0))) { k = 1; }
  if (iseq(a, b, vec4(0x63206f6e, 0x7070696c, 0x20676e69, 0x00000031))) { k = 4; } // no clipping 1
  if (iseq(a, b, vec4(0x63206f6e, 0x7070696c, 0x20676e69, 0x00000032))) { k = 14; }
  if (k >= 0) {
    let c = g_cheats() + k * 12; let len = g[c + 11]; var n = 0;
    for (var i = 0; i < 11; i++) { if (i < len && va + i < vb && lc(va + i) != 255) { if (n == i) { g[c + i] = lc(va + i); n++; } } else { g[c + i] = 0; } }
  }
}
fn g_cheats() -> i32 { return G_CHEATCODE; }
fn apply_patch() {
  let l = lumpc(0x41484544, 0x44454b43);
  if (l < 0 || lumpc(0x45455246, 0x4d4f4f44) < 0 || g[G_NODEH] != 0) { return; }
  dp = lpos(l); de = dp + lsize(l); g[G_TEXTTOP] = TEXTBYTES;
  readline(false);
  if (!(ln >= 24 && lc(0) == 80 && lc(11) == 102)) { return; }                    // "Patch File for DeHackEd v"
  var block = 0; var num0 = -1; var ext = false;
  while (dp < de) {
    readline(block == 2);
    var a = 0; while (a < ln && isws(lc(a))) { a++; }
    if (lc(a) == 35) { for (var i = a; i < ln; i++) { if (lc(i) == 42 && lc(i + 1) == 97 && lc(i + 2) == 108 && lc(i + 7) == 101) { ext = true; } } continue; }
    if (a >= ln) { block = 0; continue; }
    var e = -1; for (var i = a; i < ln; i++) { if (lc(i) == 61) { e = i; break; } }
    if (block == 0) {
      var w = a; while (w < ln && !isws(lc(w))) { w++; }
      if (iseq(a, w, vec4(0x6d617266, 0x65, 0, 0))) { block = 1; num0 = num(w); if (lc(a) != 70 || lc(a + 1) != 114 || num0 < 0 || num0 > 966) { num0 = -1; } if (w >= ln) { num0 = -1; } }
      else if (iseq(a, w, vec4(0x7274735b, 0x73676e69, 0x5d, 0))) { if (ext) { block = 2; } }
      else if (iseq(a, w, vec4(0x61656863, 0x74, 0, 0))) { block = 3; }
      else if (iseq(a, w, vec4(0x6e696874, 0x67, 0, 0)) || iseq(a, w, vec4(0x70616577, 0x6e6f, 0, 0)) || iseq(a, w, vec4(0x6f6d6d61, 0, 0, 0)) || iseq(a, w, vec4(0x6373696d, 0, 0, 0))
        || iseq(a, w, vec4(0x6e756f73, 0x64, 0, 0)) || iseq(a, w, vec4(0x74786574, 0, 0, 0)) || iseq(a, w, vec4(0x6e696f70, 0x726574, 0, 0))) { block = 4; }
      continue;
    }
    if (e < 0) { continue; }
    var b = e; while (b > a && isws(lc(b - 1))) { b--; }
    var va = e + 1; while (va < ln && isws(lc(va))) { va++; }
    var vb = ln; while (vb > va && isws(lc(vb - 1))) { vb--; }
    if (block == 1 && num0 >= 0 && num0 < 966) {
      let s = T_STATES + num0 * 8; let v = num(va);
      if (iseq(a, b, vec4(0x69727073, 0x6e206574, 0x65626d75, 0x72))) { g[s] = v; }
      if (iseq(a, b, vec4(0x69727073, 0x73206574, 0x756e6275, 0x7265626d))) { g[s + 1] = v; }
      if (iseq(a, b, vec4(0x61727564, 0x6e6f6974, 0, 0))) { g[s + 2] = v; }
      if (iseq(a, b, vec4(0x7478656e, 0x61726620, 0x656d, 0))) { g[s + 4] = v; }
      if (iseq(a, b, vec4(0x6e6b6e75, 0x206e776f, 0x31, 0))) { g[s + 5] = v; }
      if (iseq(a, b, vec4(0x6e6b6e75, 0x206e776f, 0x32, 0))) { g[s + 6] = v; }
    }
    if (block == 2) { patch_text(a, b, va, vb); }
    if (block == 3) { patch_cheat(a, b, va, vb); }
  }
}
fn setcheat(k: i32, a: vec3<i32>, n: i32) { for (var i = 0; i < 11; i++) { g[G_CHEATCODE + k * 12 + i] = (a[i / 4] >> (u32(i & 3) * 8u)) & 255; } g[G_CHEATCODE + k * 12 + 11] = n; }
//!enum G_ 16 CHEATCODE*192 CHEATPOS*20 STATUS WARPE WARPM GSKILL
@compute @workgroup_size(1) fn main() {
  let stage = g[G_INIT];
  if (stage == 0) {
    let n = min(wi(4), MAXLUMP); let o = wi(8); g[G_NUMLUMPS] = n;
    for (var i = 0; i < n; i++) {
      let p = o + i * 16; let nm = n8(p + 8); let d = DIRB + i * 4;
      g[d] = nm.x; g[d + 1] = nm.y; g[d + 2] = wi(p); g[d + 3] = wi(p + 4);
      var h = hash8(nm) & 16383;                 // the last lump with a name wins
      while (g[LHASH + h] != 0) { let k = g[LHASH + h] - 1; if (g[DIRB + k * 4] == nm.x && g[DIRB + k * 4 + 1] == nm.y) { break; } h = (h + 1) & 16383; }
      g[LHASH + h] = i + 1;
    }
    g[G_INIT] = 1; return;
  }
  if (stage == 1) {
    // edition: 0 shareware 1 registered 2 retail 3 Doom II; by the first of MAP01 and E1M1
    let m1 = lumpc(0x3050414d, 0x31); let e1 = lumpc(0x314d3145, 0);
    g[G_EDITION] = select(select(0, 1, lumpc(0x314d3345, 0) > 0), 2, lumpc(0x314d3445, 0) > 0);
    if (m1 >= 0 && (e1 < 0 || m1 < e1)) { g[G_EDITION] = 3; }
    if (m1 < 0 && e1 < 0) { g[G_FATAL] = 1; }
    g[G_FLAT0] = lumpc(0x54535f46, 0x545241) + 1; g[G_SPR0] = lumpc(0x54535f53, 0x545241) + 1; g[G_SPR1] = lumpc(0x4e455f53, 0x44);
    g[G_SKYFLAT] = lumpc(0x4b535f46, 0x3159) - g[G_FLAT0];
    let pn = lpos(lumpc(0x4d414e50, 0x5345)); let np = wi(pn);
    for (var i = 0; i < np; i++) { g[PNB + i] = lump(n8(pn + 4 + i * 8)); }
    add_textures(lumpc(0x54584554, 0x31455255)); let t2 = lumpc(0x54584554, 0x32455255); if (t2 >= 0) { add_textures(t2); }
    for (var i = 0; i < NANIM; i++) {
      let a = T_ANIM + i * 5; let o = ANIMB + i * 3; let f = vec2(g[a + 1], g[a + 2]); let l = vec2(g[a + 3], g[a + 4]);
      var p0 = 0; var p1 = 0;
      if (g[a] == 1) { p0 = lump(f); p1 = lump(l); if (p0 < 0) { g[o + 2] = 0; continue; } p0 -= g[G_FLAT0]; p1 -= g[G_FLAT0]; }
      else { p0 = texnum(f); p1 = texnum(l); if (p0 == 0 || p1 == 0) { g[o + 2] = 0; continue; } }
      g[o] = g[a]; g[o + 1] = p0; g[o + 2] = p1 - p0 + 1;
    }
    var ns = 0; let lvl = select(select(1, 2, g[G_EDITION] > 0), 3, g[G_EDITION] == 3);
    for (var i = 0; i < NSWITCH; i++) { let a = T_SWITCH + i * 5; if (g[a + 4] <= lvl) { g[SWB + ns] = texnum(vec2(g[a], g[a + 1])); g[SWB + ns + 1] = texnum(vec2(g[a + 2], g[a + 3])); ns += 2; } }
    g[G_NUMSW] = ns; g[G_INIT] = 2; g[G_LI] = 0; return;
  }
  if (stage == 2) {          // sprites
    var fr: array<i32, 270>;
    for (var n = 0; n < 12; n++) {
      let s = g[G_LI]; if (s >= 138) { g[G_INIT] = 3; return; }
      for (var i = 0; i < 270; i++) { fr[i] = -1; }
      var mx = -1; let nm = g[T_SPRNAME + s];
      for (var l = g[G_SPR0]; l < g[G_SPR1]; l++) {
        if (g[DIRB + l * 4] != nm) { continue; }
        let v = g[DIRB + l * 4 + 1];
        for (var k = 0u; k < 2u; k++) {
          let f = ((v >> (k * 16u)) & 255) - 65; let r = ((v >> (k * 16u + 8u)) & 255) - 48;
          if (f < 0 || f > 28 || r < 0 || r > 8) { break; }
          mx = max(mx, f); let val = l | (i32(k) << 16u);
          if (r == 0) { fr[f * 9] = 0; for (var j = 1; j < 9; j++) { fr[f * 9 + j] = val; } } else { fr[f * 9] = 1; fr[f * 9 + r] = val; }
        }
      }
      g[SPRB + s * 2] = g[G_SPRN]; g[SPRB + s * 2 + 1] = mx + 1;
      for (var i = 0; i < (mx + 1) * 9; i++) { g[SPRF + g[G_SPRN] * 9 + i] = fr[i]; }
      g[G_SPRN] += mx + 1; g[G_LI] = s + 1;
    }
    return;
  }
  if (stage == 3) {
    setcheat(0, vec3(0x71646469, 0x64, 0), 5); setcheat(1, vec3(0x61666469, 0, 0), 4); setcheat(2, vec3(0x666b6469, 0x61, 0), 5);
    setcheat(3, vec3(0x756d6469, 0x73, 0), 5); setcheat(4, vec3(0x70736469, 0x6f707369, 0x64), 10);
    setcheat(5, vec3(0x65626469, 0x646c6f68, 0x76), 9); setcheat(6, vec3(0x65626469, 0x646c6f68, 0x73), 9); setcheat(7, vec3(0x65626469, 0x646c6f68, 0x69), 9);
    setcheat(8, vec3(0x65626469, 0x646c6f68, 0x72), 9); setcheat(9, vec3(0x65626469, 0x646c6f68, 0x61), 9); setcheat(10, vec3(0x65626469, 0x646c6f68, 0x6c), 9);
    setcheat(11, vec3(0x65626469, 0x646c6f68, 0), 8); setcheat(12, vec3(0x68636469, 0x6570706f, 0x7372), 10); setcheat(13, vec3(0x796d6469, 0x736f70, 0), 7);
    setcheat(14, vec3(0x6c636469, 0x7069, 0), 6); setcheat(15, vec3(0x6c636469, 0x7665, 0), 6);
    apply_patch();
    g[G_INIT] = 4;
  }
}
