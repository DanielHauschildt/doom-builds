// snd_mix.wgsl — the "mix" pipeline: one thread per output sample pair (spec 11 §6.2). GPLv2.
@compute @workgroup_size(128) fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let t = i32(gid.x);
  if (t >= gs.snd.mixn) { return; }
  var l = 0; var r = 0;
  for (var c = 0; c < 8; c++) {
    if (c >= gs.snd.numchannels || gs.snd.ch_sfx[c] == 0) { continue; }
    let p = gs.snd.ch_pos[c] + t * gs.snd.ch_rate[c];
    if (p >= gs.snd.ch_len[c]) { continue; }
    let s = wbyte(gs.snd.ch_start[c] + (p >> 16u)) - 128;
    let vol = gs.snd.ch_vol[c]; let sep = gs.snd.ch_sep[c];
    let lv = (254 - sep) * vol / 127; let rv_ = sep * vol / 127;
    l += s * 256 * lv / 255; r += s * 256 * rv_ / 255;
  }
  io.audio[2 * t] = clamp(l, -32768, 32767);
  io.audio[2 * t + 1] = clamp(r, -32768, 32767);
}
