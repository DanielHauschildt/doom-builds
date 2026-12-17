// ---- after a picture: back to the game, or on with the melt ----
@compute @workgroup_size(1)
fn main() {
  if (R.on == 0) { return; }
  if ((P.v[PV_FLAGS] & 4) != 0) { if ((G.phase == 0 || (P.v[PV_FLAGS] & 32) != 0) && P.v[PV_FRAMEBYTES] != 0) { G.frames += 1; O[9] = u32(G.frames); } }
  else if (R.on == 1 && R.melt != 0) { G.wiping = 1; R.seq = -1; R.on = 0; return; }
  else if (R.on == 2 && R.wmoved != 0) { R.on = 0; return; }
  G.wiping = 0; R.on = 0; G.pc = G.stk[G.sp - 1]; G.sp -= 1;
}
