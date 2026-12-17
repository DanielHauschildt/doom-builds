// ---- the finished picture: color numbers and palette for the native program, colors for the page; one row each ----
@compute @workgroup_size(8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let y = i32(id.x); if (R.on == 0 || y >= 200) { return; }
  if ((P.v[PV_FLAGS] & 4) != 0) {
    if ((G.phase != 0 && (P.v[PV_FLAGS] & 32) == 0) || P.v[PV_FRAMEBYTES] == 0) { return; } let o = OFR + G.frames * FREC; if (o + FREC > i32(arrayLength(&O))) { return; }
    for (var i = 0; i < 80; i++) { let k = y * 320 + i * 4; O[o + 1 + y * 80 + i] = R.fb[k] | (R.fb[k + 1] << 8u) | (R.fb[k + 2] << 16u) | (R.fb[k + 3] << 24u); }
    if (y == 0) { O[o] = u32(G.gametic - 1); for (var i = 0; i < 256; i++) { O[o + 16001 + i] = R.pal[i]; } }
  } else if (R.on == 2 || R.melt == 0) { for (var i = 0; i < 320; i++) { R.rgba[y * 320 + i] = R.pal[R.fb[y * 320 + i] & 255u] | 0xff000000u; } }
}
