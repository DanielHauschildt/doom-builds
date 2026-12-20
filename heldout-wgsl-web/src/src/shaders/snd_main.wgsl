// snd_main.wgsl — the "sound" pipeline: decide waiting sounds, update channels, size of this picture's audio. GPLv2.
@compute @workgroup_size(1) fn main() {
  snd_flush();
  snd_update(gs.snd.mixn);
  let n = clamp(io.audio_req, 0, 2048);
  gs.snd.mixn = n;
  io.audio_n = n;
}
