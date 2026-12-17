// ---- shared by the kernels that draw ----
fn tabl(q: i32, sub: i32) -> i32 { if (R.fixedt != 0) { return R.fixedt; } return clamp(60 - 4 * q - sub, 0, 31); }
fn lstep(light: i32) -> i32 { return (light >> 4u) + R.extra - 2; } // the variant takes 2 away
fn wtable(q: i32, scale: i32) -> i32 { return tabl(clamp(q, 0, 15), 160 * min(i32(u32(scale) >> 12u), 47) / R.sw); }
fn shade(t: i32, c: i32) -> i32 { return wb(G.colormap + t * 256 + c); }
fn fb0(a: i32) -> i32 { if (a < 0 || a >= P.v[PV_WADLEN]) { return 0; } return wb(a); }
fn cb(a: i32) -> i32 { return i32((G.comp[a >> 2u] >> (u32(a & 3) * 8u)) & 255u); }
fn tcol(t: i32, c: i32) -> i32 { // place of a texture column: in the game file, or with bit 31 among the put-together ones
  let a = G.texcol[G.tex[t].cols + (c & G.tex[t].mask)];
  if (a >= 0) { return a; } if (a == -1) { return i32(0x80000000u) | G.tex[t].comp; } return a + G.tex[t].comp;
}
fn px(a: i32) -> i32 { if (a >= 0) { return fb0(a); } return cb(a & 0x7fffffff); }
fn trowstep(s: i32) -> i32 { return i32(0xffffffffu / u32(s)); }
