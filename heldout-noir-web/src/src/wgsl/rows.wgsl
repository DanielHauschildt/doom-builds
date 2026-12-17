// ---- floors and ceilings: one row of the view each (09 §6.2) ----
fn pack(a: i32, b: i32) -> u32 { return (u32(a >> 6u) << 16u) | (u32(b >> 6u) & 0xffffu); }
@compute @workgroup_size(8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let y = i32(id.x); if (R.on != 1 || R.view == 0 || y >= R.vh) { return; }
  let slope = fdiv((R.sw / 2) << 16u, abs(((y - R.cy) << 16u) + 32768)); let bx = fdiv(fcos(R.eyea - A90), R.cx << 16u); let by = -fdiv(fsin(R.eyea - A90), R.cx << 16u);
  var cur = 0; var N = 0u; var dN = 0u; var tb = 0; var flat_ = 0; let o = (R.vy0 + y) * 320 + R.vx0;
  for (var x = 0; x < R.vw; x++) {
    let p = R.pid[y * 320 + x];
    if (p == 0) { cur = 0; continue; }
    if (p != cur) {
      cur = p; let q = p - 1; let t = fmul(abs(R.pl[q].h - R.eyez), slope); let A = R.xtoa[x]; let l = fmul(t, fdiv(FU, abs(fcos(A)))); let g = R.eyea + A;
      N = pack(R.eyex + fmul(fcos(g), l), -R.eyey - fmul(fsin(g), l)); dN = pack(fmul(t, bx), fmul(t, by));
      tb = tabl(clamp(lstep(R.pl[q].light), 0, 15), 80 / (i32(min(u32(t) >> 20u, 127u)) + 1)); flat_ = lpos(G.firstflat + G.flattrans[R.pl[q].pic]);
    }
    let c = u32(shade(tb, wb(flat_ + i32(N >> 26u) + i32((N >> 10u) & 63u) * 64))); N += dN;
    if (R.det == 0) { R.fb[o + x] = c; } else { R.fb[o + x * 2] = c; R.fb[o + x * 2 + 1] = c; }
  }
}
