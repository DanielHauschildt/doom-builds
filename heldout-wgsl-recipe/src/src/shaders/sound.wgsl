// sound.wgsl — sound effects (chapter 11): starting sounds (with their display draws), channels, updating,
// mixing to 11025 Hz stereo, and the music state (no music synthesis).
// State in U[SB ..]: channels, a table of sound lumps, music and clock.

const SB: i32 = 786432;
const SB_CH: i32 = 786432;          // 32 channels x 12 words
const SB_SFX: i32 = 786432 + 384;   // 128 sounds x 4 words: data byte offset, samples played (c - 32), rate, lump (-1 none)
const SB_MISC: i32 = 786432 + 900;  // music, looping, paused, last_ms, mus_valid
const MAXCH: i32 = 32;
// channel fields
const CH_SFX: i32 = 0;      // 0 = free
const CH_ORG: i32 = 1;      // origin id (-1 nowhere)
const CH_OX: i32 = 2;       // position of a fixed source (switch timer)
const CH_OY: i32 = 3;
const CH_VOL: i32 = 4;
const CH_SEP: i32 = 5;
const CH_POS: i32 = 6;      // position in samples, 16.16
const CH_LEN: i32 = 7;      // samples to play
const CH_STEP: i32 = 8;     // 16.16 step per output sample
const CH_DATA: i32 = 9;     // byte offset of the first played sample
const CH_PRI: i32 = 10;
const CH_DONE: i32 = 11;    // reached its end (freed by the next update)

fn chf(c: i32, f: i32) -> i32 { return U[SB_CH + c * 12 + f]; }
fn chs(c: i32, f: i32, v: i32) { U[SB_CH + c * 12 + f] = v; }
fn sfx_w(s: i32, f: i32) -> i32 { return D[T_SFX + s * 6 + f]; }
fn snd_numch() -> i32 { return clamp(G.cfg_channels, 1, MAXCH); }
fn snd_volume() -> i32 { return G.cfg_sfx_vol * 8; }

// "DS"/"D_" + up to 6 characters of a table name
fn prefixed_lump(prefix: u32, w0: u32, w1: u32) -> i32 {
  let n0 = prefix | ((w0 & 0xffffu) << 16u);
  let n1 = (w0 >> 16u) | ((w1 & 0xffffu) << 16u);
  return W_CheckNumForName(n0, n1);
}

fn S_Init() {
  for (var c = 0; c < MAXCH; c++) { for (var f = 0; f < 12; f++) { chs(c, f, 0); } }
  // sound lumps (chapter 11 §6.1, rule 14)
  for (var s = 1; s < NUMSFX && s < 128; s++) {
    var src = s;
    if (sfx_w(s, 3) >= 0) { src = sfx_w(s, 3); }
    let l = prefixed_lump(0x5344u, bitcast<u32>(sfx_w(src, 0)), bitcast<u32>(sfx_w(src, 1)));   // "DS"
    let b = SB_SFX + s * 4;
    U[b] = 0; U[b + 1] = 0; U[b + 2] = 11025; U[b + 3] = l;
    if (l < 0) { continue; }
    let p = lump_pos(l); let len = lump_len(l);
    if (len < 8) { continue; }
    let fmt = i32(wad_u16(p)); let rate = i32(wad_u16(p + 2u)); let c = wad_s32(p + 4u);
    if (fmt != 3 || c > len - 8 || c <= 48) { continue; }
    U[b] = i32(p) + 8 + 16; U[b + 1] = c - 32; U[b + 2] = max(rate, 1);
  }
  U[SB_MISC] = 0; U[SB_MISC + 1] = 0; U[SB_MISC + 2] = 0; U[SB_MISC + 3] = io.realtime_ms;
}

fn S_StopChannel(c: i32) { chs(c, CH_SFX, 0); chs(c, CH_DONE, 0); }

// volume and direction of a source at (sx, sy) for a listener (chapter 11 §2.2, §2.3); x: volume (<= 0 not audible), y: sep
fn snd_adjust(lx: i32, ly: i32, la: u32, sx: i32, sy: i32) -> vec2<i32> {
  let V = snd_volume();
  var dist = AproxDistance(lx - sx, ly - sy);
  let clip = 1200 * FRACUNIT;
  if (G.gamemap != 8 && dist > clip) { return vec2<i32>(0, 128); }
  var ang = PointToAngle2(lx, ly, sx, sy);
  if (ang > la) { ang = ang - la; } else { ang = ang + (0xffffffffu - la); }
  let sep = 128 - ((96 * finesine(fineidx(ang))) >> 16u);
  var vol = V;
  if (dist >= 200 * FRACUNIT) {
    if (G.gamemap == 8) {
      if (dist > clip) { dist = clip; }
      vol = 15 + ((V - 15) * ((clip - dist) >> 16u)) / 1000;
    } else {
      vol = (V * ((clip - dist) >> 16u)) / 1000;
    }
  }
  return vec2<i32>(vol, sep);
}

// position of a channel's source now
fn snd_org_pos(c: i32) -> vec2<i32> {
  let o = chf(c, CH_ORG);
  if (o >= 0 && o < MAXMOBJ) { return vec2<i32>(mo[o].x, mo[o].y); }
  if (o >= ORG_SECTOR && o < ORG_SECTOR + MAXSECTORS) { let s = o - ORG_SECTOR; return vec2<i32>(sectors[s].soundorg_x, sectors[s].soundorg_y); }
  return vec2<i32>(chf(c, CH_OX), chf(c, CH_OY));
}

// starting a sound (chapter 11 §3); called from one place
fn snd_start(q: vec4<i32>, l: vec4<i32>) {
  let sfx = q.x >> 8u;
  let org = q.y;
  if (sfx < 1 || sfx > 109) { fatal_error_code(1101); return; }
  let V = snd_volume();
  var vol = V;
  let link = sfx_w(sfx, 3);
  if (link >= 0) {
    vol = vol + sfx_w(sfx, 5);
    if (vol < 1) { return; }
    if (vol > V) { vol = V; }
  }
  var sep = 128;
  let listener = l.w;
  if (org != -1 && org != listener && listener >= 0) {
    let a = snd_adjust(l.x, l.y, bitcast<u32>(l.z), q.z, q.w);
    if (q.z == l.x && q.w == l.y) { sep = 128; } else { sep = a.y; }
    vol = a.x;
    if (vol <= 0) { return; }
  }
  // the display draw (pitch is never varied)
  if (sfx != SFX_ITEMUP && sfx != SFX_TINK) { M_Random_raw(); }
  let n = snd_numch();
  // one source, one sound
  for (var c = 0; c < n; c++) {
    if (chf(c, CH_SFX) != 0 && chf(c, CH_ORG) == org) { S_StopChannel(c); break; }
  }
  let pri = sfx_w(sfx, 2);
  var ch = -1;
  for (var c = 0; c < n; c++) { if (chf(c, CH_SFX) == 0) { ch = c; break; } }
  if (ch == -1) {
    for (var c = 0; c < n; c++) { if (chf(c, CH_PRI) >= pri) { ch = c; break; } }
    if (ch == -1) { return; }
    S_StopChannel(ch);
  }
  let b = SB_SFX + sfx * 4;
  if (U[b + 3] < 0 && G.nodrawers == 0) { fatal_error_code(1102); return; }
  chs(ch, CH_SFX, sfx); chs(ch, CH_ORG, org); chs(ch, CH_OX, q.z); chs(ch, CH_OY, q.w);
  chs(ch, CH_VOL, vol); chs(ch, CH_SEP, sep); chs(ch, CH_PRI, pri);
  chs(ch, CH_POS, 0); chs(ch, CH_LEN, U[b + 1]); chs(ch, CH_DATA, U[b]);
  chs(ch, CH_STEP, (U[b + 2] << 16u) / 11025);
  chs(ch, CH_DONE, select(0, 1, U[b + 1] <= 0));
}

fn S_FlushQueue() {
  let n = min(G.snd_n, 512);
  G.snd_n = 0;
  for (var i = 0; i < n; i++) {
    let q = G.snd_q[i];
    if ((q.x & 255) == SR_STOP) {
      for (var c = 0; c < MAXCH; c++) { if (chf(c, CH_SFX) != 0 && chf(c, CH_ORG) == q.y) { S_StopChannel(c); break; } }
      continue;
    }
    snd_start(q, G.snd_l[i]);
    if (G.fatal != 0) { return; }
  }
}

// once per picture (chapter 11 §4)
fn S_UpdateSounds(listener: i32) {
  if (G.wipe_active != 0) { return; }
  for (var c = 0; c < MAXCH; c++) {
    if (chf(c, CH_SFX) == 0) { continue; }
    if (chf(c, CH_DONE) != 0) { S_StopChannel(c); continue; }
    let o = chf(c, CH_ORG);
    if (o == -1 || o == listener || listener < 0) { continue; }
    let p = snd_org_pos(c);
    let a = snd_adjust(mo[listener].x, mo[listener].y, mo[listener].angle, p.x, p.y);
    if (a.x <= 0) { S_StopChannel(c); continue; }
    chs(c, CH_VOL, a.x); chs(c, CH_SEP, a.y);
  }
}

// mixing (chapter 11 §6.2) into io.audio, interleaved stereo i16 at 11025 Hz
fn S_MixFrame() {
  io.audio_n = 0;
  io.audio_rate = 11025;
  let now = io.realtime_ms;
  var frames = (now - U[SB_MISC + 3]) * 11025 / 1000;
  if (frames < 0) { frames = 0; }
  U[SB_MISC + 3] = U[SB_MISC + 3] + frames * 1000 / 11025;
  frames = min(frames, 4096);
  let out = G.nodrawers == 0;
  let n = min(snd_numch(), 16);
  for (var k = 0; k < frames; k++) {
    var left = 0; var right = 0;
    for (var c = 0; c < n; c++) {
      if (chf(c, CH_SFX) == 0 || chf(c, CH_DONE) != 0) { continue; }
      let pos = chf(c, CH_POS);
      let si = pos >> 16u;
      if (si >= chf(c, CH_LEN)) { chs(c, CH_DONE, 1); continue; }
      if (out) {
        let smp = (i32(wad_byte(u32(chf(c, CH_DATA) + si))) - 128) * 256;
        let vol = chf(c, CH_VOL); let sep = chf(c, CH_SEP);
        left = left + smp * ((254 - sep) * vol / 127) / 255;
        right = right + smp * (sep * vol / 127) / 255;
      }
      chs(c, CH_POS, pos + chf(c, CH_STEP));
    }
    if (out) {
      io.audio[k * 2] = clamp(left, -32768, 32767);
      io.audio[k * 2 + 1] = clamp(right, -32768, 32767);
    }
  }
  if (out) { io.audio_n = frames * 2; }
}

// ---------------------------------------------------------------- music state (chapter 11 §5); nothing is synthesized
fn S_ChangeMusic(m: i32, looping: i32) {
  if (m == U[SB_MISC]) { return; }
  if (m < 1 || m > 67) { fatal_error_code(1103); return; }
  let l = prefixed_lump(0x5f44u, bitcast<u32>(D[T_MUS + m * 2]), bitcast<u32>(D[T_MUS + m * 2 + 1]));   // "D_"
  if (l < 0) { fatal_error_code(1104); return; }
  U[SB_MISC] = m; U[SB_MISC + 1] = looping; U[SB_MISC + 2] = 0;
  io.music_cmd = 1; io.music_arg = m;
}
fn S_StartMusic(m: i32) { S_ChangeMusic(m, 0); }
fn S_PauseSound() { U[SB_MISC + 2] = 1; }
fn S_ResumeSound() { U[SB_MISC + 2] = 0; }

// level start: all sounds stop, the level's music (chapter 11 §4, §5.2)
fn S_Start() {
  for (var c = 0; c < MAXCH; c++) { S_StopChannel(c); }
  U[SB_MISC + 2] = 0;
  var m = 0;
  if (G.gamemode == GM_COMMERCIAL) { m = MUS_RUNNIN + G.gamemap - 1; }
  else if (G.gameepisode < 4) { m = MUS_E1M1 + (G.gameepisode - 1) * 9 + G.gamemap - 1; }
  else {
    let e4 = array<i32, 9>(MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9);
    m = e4[clamp(G.gamemap - 1, 0, 8)];
  }
  S_ChangeMusic(m, 1);
}
