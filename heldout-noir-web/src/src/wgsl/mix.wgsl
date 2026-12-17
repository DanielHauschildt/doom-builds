// ---- adds the channels up: 11025 samples a second, two sides of 16 bits (11 §6) ----
@compute @workgroup_size(63)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = i32(id.x); if (G.pc != DRAWPC || i >= R.mixn) { return; } var l = 0; var r = 0;
  for (var c = 0; c < 8; c++) {
    if (G.chans[c].sfx == 0) { continue; } let p = (G.chans[c].pos + i * G.chans[c].rate) >> 12u; if (p >= G.chans[c].len) { continue; }
    let s = (wb(G.chans[c].data + p) - 128) * 256; let v = G.chans[c].vol; let d = G.chans[c].sep; l += s * ((254 - d) * v / 127) / 255; r += s * (d * v / 127) / 255;
  }
  let w = u32(clamp(l, -32768, 32767) & 0xffff) | (u32(clamp(r, -32768, 32767)) << 16u);
  if ((P.v[PV_FLAGS] & 4) == 0) { O[OFR + i] = w; } else if ((G.phase == 0 || (P.v[PV_FLAGS] & 32) != 0) && P.v[PV_FRAMEBYTES] != 0) { O[OFR + G.frames * FREC + 16257 + i] = w; }
}
