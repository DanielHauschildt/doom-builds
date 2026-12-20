// sound.wgsl — starting, stopping and updating sound effects (spec 11 §1-4, §6). GPLv2.
// The rules queue their sounds (s_start / s_stop in sim_core.wgsl); snd_flush() decides them in order,
// with the display draws of §3. The "sound" pipeline updates the channels once per picture, the "mix"
// pipeline turns them into 11025 Hz stereo samples for Web Audio.

const SND_CLIP: i32 = 78643200;   // 1200 units
const SND_CLOSE: i32 = 13107200;  // 200 units

fn sfx_info(sfx: i32, k: i32) -> i32 { return tab[T_SOUNDS + 8 * sfx + k]; }  // 0 prio 1 link 2 pitch 3 volchange 4 ofs 5 size

// volume and direction of a source seen from a listener (§2.2, §2.3); vol <= 0 = not audible
fn snd_adjust(lx: i32, ly: i32, la: u32, sx: i32, sy: i32) -> vec2<i32> {
  let adx = iabs(lx - sx); let ady = iabs(ly - sy);
  var dist = adx + ady - (min(adx, ady) >> 1u);
  let v = gs.snd.sfxvolume * 8;
  let m8 = gs.g.gamemap == 8;
  if (!m8 && dist > SND_CLIP) { return vec2<i32>(0, 128); }
  var angle = point_to_angle2(lx, ly, sx, sy);
  if (angle > la) { angle = angle - la; } else { angle = angle + (0xffffffffu - la); }
  let sep = 128 - (fixmul(96 * FRACUNIT, finesine(i32(angle >> 19u))) >> 16u);
  var vol: i32;
  if (dist < SND_CLOSE) { vol = v; }
  else if (m8) {
    if (dist > SND_CLIP) { dist = SND_CLIP; }
    vol = 15 + ((v - 15) * ((SND_CLIP - dist) >> 16u)) / 1000;
  } else { vol = (v * ((SND_CLIP - dist) >> 16u)) / 1000; }
  return vec2<i32>(vol, sep);
}
fn snd_stop_channel(c: i32) { gs.snd.ch_sfx[c] = 0; }
fn snd_stop_origin(o: i32) {
  for (var c = 0; c < gs.snd.numchannels; c++) {
    if (gs.snd.ch_sfx[c] != 0 && gs.snd.ch_origin[c] == o) { snd_stop_channel(c); return; }
  }
}
fn snd_start_one(e: vec4<i32>, lis: vec4<i32>) {
  let sfx = e.x & 0xffff; let origin = e.y;
  if (sfx < 1 || sfx > 109) { fatal(400, sfx, 0); return; }
  let v = gs.snd.sfxvolume * 8;
  var vol = v; var sep = 128;
  let link = sfx_info(sfx, 1);
  if (link != 0) {
    vol += sfx_info(sfx, 3);
    if (vol < 1) { return; }
    if (vol > v) { vol = v; }
  }
  if (origin >= 0 && origin != lis.x) {
    let r = snd_adjust(lis.y, lis.z, u32(lis.w), e.z, e.w);
    if (r.x <= 0) { return; }
    vol = r.x; sep = r.y;
    if (e.z == lis.y && e.w == lis.z) { sep = 128; }
  }
  if (sfx != SFX_ITEMUP && sfx != SFX_TINK) { m_random(); }
  snd_stop_origin(origin);
  let n = gs.snd.numchannels;
  let prio = sfx_info(sfx, 0);
  var c = 0;
  for (; c < n; c++) { if (gs.snd.ch_sfx[c] == 0) { break; } }
  if (c == n) {
    for (c = 0; c < n; c++) { if (gs.snd.ch_prio[c] >= prio) { break; } }
    if (c == n) { return; }
    snd_stop_channel(c);
  }
  // lump (of the linked sound if any): format 3, rate, count; first and last 16 samples not played
  var s = sfx; if (link != 0) { s = link; }
  let ofs = sfx_info(s, 4); let size = sfx_info(s, 5);
  var len = 0; var rate = 11025;
  if (ofs >= 0 && size >= 8 && wu16(ofs) == 3) {
    let cnt = ws32(ofs + 4);
    rate = wu16(ofs + 2);
    if (cnt <= size - 8 && cnt > 48) { len = cnt - 32; }
  }
  gs.snd.ch_sfx[c] = sfx; gs.snd.ch_origin[c] = origin; gs.snd.ch_prio[c] = prio;
  gs.snd.ch_vol[c] = vol; gs.snd.ch_sep[c] = sep;
  gs.snd.ch_start[c] = ofs + 24; gs.snd.ch_len[c] = len << 16u; gs.snd.ch_pos[c] = 0;
  gs.snd.ch_rate[c] = (max(rate, 1) << 16u) / 11025;
}
// decide the queued sounds in order (spec 11 §3)
fn snd_flush() {
  let n = min(gs.snd.qn, SNDQ_MAX);
  for (var i = 0; i < n; i++) {
    let e = gs.snd.q[i];
    let kind = e.x >> 16u;
    if (kind == SQ_START) { snd_start_one(e, gs.snd.ql[i]); }
    else if (kind == SQ_STOP) { snd_stop_origin(e.y); }
  }
  gs.snd.qn = 0;
}
// once per picture (spec 11 §4)
fn snd_update(advance: i32) {
  let lm = gs.players[gs.g.consoleplayer].mo;
  for (var c = 0; c < gs.snd.numchannels; c++) {
    if (gs.snd.ch_sfx[c] == 0) { continue; }
    gs.snd.ch_pos[c] += advance * gs.snd.ch_rate[c];
    if (gs.snd.ch_pos[c] >= gs.snd.ch_len[c]) { snd_stop_channel(c); continue; }
    if (gs.ui.wipe != 0) { continue; }
    let o = gs.snd.ch_origin[c];
    if (o < 0 || o == lm || lm < 0) { continue; }
    let p = origin_pos(o);
    let r = snd_adjust(gs.mobjs[lm].x, gs.mobjs[lm].y, gs.mobjs[lm].angle, p.x, p.y);
    if (r.x <= 0) { snd_stop_channel(c); continue; }
    gs.snd.ch_vol[c] = r.x; gs.snd.ch_sep[c] = r.y;
  }
}
