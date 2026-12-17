// The state check (chapter 14, variant section 8): one record of 16 numbers per tic
var<private> h: u32;
fn z() { h = 0x811C9DC5u; }
fn w(v: i32) { let x = u32(v); h = (h ^ (x & 255u)) * 0x01000193u; h = (h ^ ((x >> 8u) & 255u)) * 0x01000193u; h = (h ^ ((x >> 16u) & 255u)) * 0x01000193u; h = (h ^ (x >> 24u)) * 0x01000193u; }
fn num(p: i32) -> i32 { if (p == 0) { return -1; } if (g[p] != K_MOBJ) { return -1; } return g[p + M_NUM]; }
fn psp(q: i32) { w(select(g[q], -1, g[q] == 0)); w(g[q + 1]); w(g[q + 2]); w(g[q + 3]); }
fn run(a: i32, n: i32) { for (var i = 0; i < n; i++) { w(g[a + i]); } }
fn secnum(s: i32) -> i32 { return (s - g[G_SECS]) / CS; }
@compute @workgroup_size(1) fn main() {
  if (g[G_TICDONE] != 2) { return; } g[G_TICDONE] = 3;
  if (g[G_HASHON] == 0) { return; }
  if (g[G_PHASE] != 1) { let o = RING + (g[G_RINGN] & (RINGN - 1)) * 16; g[G_RINGN] += 1; g[o + 1] = 0; g[o + 12] = g[G_RECCMD]; return; }
  let o = RING + (g[G_RINGN] & (RINGN - 1)) * 16; g[G_RINGN] += 1; var all: array<u32, 7>;
  z(); w(g[G_RND]); all[0] = h; var nm = 0;
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] == K_MOBJ) { g[t + M_NUM] = nm; nm++; } }
  z();
  for (var i = 0; i < 4; i++) { let p = PL + i * PLS; w(g[p + P_IN]); if (g[p + P_IN] == 0) { continue; } let mo = g[p + P_MO];
    w(g[p + P_LIFE]); w(num(mo)); w(g[mo + M_X]); w(g[mo + M_Y]); w(g[mo + M_Z]); run(mo + M_ANG, 4); run(p + P_VIEWZ, 4); run(p + P_HEALTH, 3); w(g[p + P_READY]); w(g[p + P_PEND]); run(p + P_AMMO, 8); run(p + P_OWN, 9);
    w(g[p + P_KEYS]); w(g[p + P_KEYS + 1]); w(g[p + P_KEYS + 2]); run(p + P_KEYS + 3, 3); run(p + P_POW, 6); w(g[p + P_PACK]); run(p + P_KILLS, 3); run(p + P_RED, 4); w(g[p + P_REFIRE]); w(g[p + P_ATKDN]); w(g[p + P_USEDN]); w(g[p + P_CHEATS]); w(num(g[p + P_ATTACKER])); psp(p + P_PS); psp(p + P_PS + 4);
  }
  all[1] = h; z(); w(nm);
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { if (g[t] != K_MOBJ) { continue; }
    w(g[t + M_TYPE]); run(t + M_X, 17); w(g[t + M_DIR]); w(g[t + M_COUNT]); w(g[t + M_REACT]); w(g[t + M_THRESH]); w(g[t + M_LOOK]); w(num(g[t + M_TARGET])); w(num(g[t + M_TRACER])); w(g[t + M_PLAYER] - 1); }
  all[2] = h; z();
  for (var i = 0; i < g[G_NUMSEC]; i++) { let s = g[G_SECS] + i * CS; run(s, 7); w(select(0, 1, g[s + C_DATA] != 0)); w(g[s + C_NOISE]); w(num(g[s + C_SNDTGT])); }
  all[3] = h; z();
  for (var i = 0; i < g[G_NUMLINES]; i++) { let l = g[G_LINES] + i * LS; w(g[l + L_SPECIAL]); w(g[l + L_FLAGS] & ~256); }
  for (var i = 0; i < g[G_NUMSIDES]; i++) { run(g[G_SIDES] + i * DS, 5); }
  all[4] = h; z();
  for (var t = g[G_HEAD]; t != 0; t = g[t + M_TNEXT]) { let k = g[t]; if (k == 0 || k == K_MOBJ) { continue; } w(k);
    var n = 7; var sc = 0; switch (k) { case K_DOOR: { sc = 1; } case K_FLOOR: { n = 8; sc = 2; } case K_CEIL: { n = 9; sc = 1; } case K_LIFT: { n = 11; } case K_GLOW, K_FIRE: { n = 4; } default: { n = 6; } }
    for (var i = 0; i < n; i++) { let v = g[t + V_0 + i]; w(select(v, secnum(v), i == sc)); } }
  w(g[G_NSPEC]); all[5] = h; z();
  w(g[G_NIN]); w(g[G_NY]); w(g[G_NT]); w(g[G_COUNTDOWN]);
  for (var i = 0; i < 4; i++) { let p = PL + i * PLS; if (g[p + P_IN] != 0) { w(g[p + P_METER]); w(g[p + P_POINTS]); w(g[p + P_DIVE]); w(g[p + P_PROT]); w(g[p + P_COVERED]); w(g[p + P_GIVEUP]); w(g[p + P_HOLD]); } }
  let n = g[G_SQW] * g[G_SQH]; let sq = g[G_SQ]; let p4 = 1345077009u; let p64 = 1721526529u;   // powers of the prime
  for (var i = 0; i < n; i += 16) { let v = u32(g[sq + (i >> 4u)]); let c = min(16, n - i); if (v == 0u && c == 16) { h *= p64; continue; } for (var k = 0u; k < u32(c); k++) { h = (h ^ ((v >> (k * 2u)) & 3u)) * p4; } }
  all[6] = h; z(); w(g[G_CLOCK]); w(g[G_GAMECLOCK]); w(g[G_EPISODE]); w(g[G_MAP]); for (var i = 0; i < 7; i++) { w(i32(all[i])); }
  g[o] = g[G_GAMECLOCK]; g[o + 1] = g[G_EPISODE]; g[o + 2] = g[G_MAP]; g[o + 3] = g[G_CLOCK]; g[o + 4] = g[G_RND]; for (var i = 1; i < 7; i++) { g[o + 4 + i] = i32(all[i]); } g[o + 11] = i32(h); g[o + 12] = g[G_RECCMD];
  let cp = PL + g[G_CONSOLE] * PLS; g[o + 13] = (g[g[cp + P_MO] + M_X] & -65536) | ((g[g[cp + P_MO] + M_Y] >> 16u) & 0xffff); g[o + 14] = (g[cp + P_HEALTH] & 255) | (g[cp + P_COVERED] << 8u) | (g[cp + P_KILLS] << 16u); g[o + 15] = (g[cp + P_READY] & 15) | (g[cp + P_DIVE] << 4u) | (g[cp + P_METER] << 8u) | (g[cp + P_AMMO] << 16u);
}
