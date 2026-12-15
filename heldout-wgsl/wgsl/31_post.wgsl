// After the game tic: sound starts (chapter 11), status-bar and message tickers (chapter 10),
// channel update and mixing. Order of the M_Random calls: sounds of the tic, ST_Ticker, wipe.
const SFXVOL = 64;             // menu volume 8, internal scale 0..127
const NUMCHAN = 3;
const CLIPDIST = 1200 * FRACUNIT;

fn stopvoice(serial: i32) {
  for (var i = 0; i < 8; i++) { if (R.voice[i].serial == serial) { R.voice[i].serial = 0; } }
}
fn stopchannel(c: i32) {
  if (R.chan[c].sfx != 0) { stopvoice(R.chan[c].serial); R.chan[c].sfx = 0; R.chan[c].origin = 0; }
}

// S_AdjustSoundParams -> vec2(volume, separation); volume 0 = inaudible
fn adjust(lx: i32, ly: i32, la: u32, x: i32, y: i32) -> vec2<i32> {
  var d = aproxdist(lx - x, ly - y);
  let m8 = g.gamemap == 8;
  var a = p2a(lx, ly, x, y);
  if (a > la) { a -= la; } else { a += 0xFFFFFFFFu - la; }
  let sep = 128 - (fixedmul(96 * FRACUNIT, fsin(a)) >> 16u);
  var vol = 0;
  if (d < 200 * FRACUNIT) { vol = SFXVOL; }
  else if (m8) { vol = 15 + (SFXVOL - 15) * ((CLIPDIST - min(d, CLIPDIST)) >> 16u) / 1000; }
  else if (d <= CLIPDIST) { vol = SFXVOL * ((CLIPDIST - d) >> 16u) / 1000; }
  return vec2(max(vol, 0), sep);
}
fn lvol(v: i32, sep: i32) -> i32 { let s = sep + 1; return clamp(v - ((v * s * s) >> 16u), 0, 127); }
fn rvol(v: i32, sep: i32) -> i32 { let s = sep + 1 - 257; return clamp(v - ((v * s * s) >> 16u), 0, 127); }

fn sounds() {
  for (var i = 0; i < g.sndn; i++) {
    let id = g.sndq[i].sfx; let org = g.sndq[i].origin;
    if (id == -3) { ui_start(); continue; }                                   // ST_Start, HU_Start
    if (id == -2) { for (var c = 0; c < NUMCHAN; c++) { stopchannel(c); } continue; }   // S_Start
    var vol = SFXVOL; var sep = 128;
    if (id > 0) {
      if (org != 0 && org != g.sndq[i].lid) {
        let r = adjust(g.sndq[i].lx, g.sndq[i].ly, g.sndq[i].la, g.sndq[i].x, g.sndq[i].y);
        vol = r.x; sep = r.y;
        if (g.sndq[i].x == g.sndq[i].lx && g.sndq[i].y == g.sndq[i].ly) { sep = 128; }
        if (vol == 0) { continue; }
      }
      if (id != sfx_itemup && id != sfx_tink) { g.rndindex = (g.rndindex + 1) & 255; }   // pitch M_Random; v1.9 does not shift pitch
    }
    // S_StopSound(origin)
    for (var c = 0; c < NUMCHAN; c++) { if (R.chan[c].sfx != 0 && R.chan[c].origin == org) { stopchannel(c); break; } }
    if (id <= 0) { continue; }
    // S_getChannel
    var cn = 0; let pri = T.sfx[id].priority;
    loop { if (cn == NUMCHAN) { break; } if (R.chan[cn].sfx == 0) { break; } cn++; }
    if (cn == NUMCHAN) {
      cn = 0;
      loop { if (cn == NUMCHAN) { break; } if (T.sfx[R.chan[cn].sfx].priority >= pri) { break; } cn++; }
      if (cn == NUMCHAN) { continue; }
      stopchannel(cn);
    }
    R.voiceseq++;
    R.chan[cn] = SndChannel(id, org, g.sndq[i].x, g.sndq[i].y, R.voiceseq);
    // I_StartSound: DMX lump header check, 16 pad bytes at both ends skipped
    let o = T.sfx[id].lump_ofs; let len = T.sfx[id].lump_len;
    if (o < 0 || len < 8) { continue; }
    let cnt = wad32(o + 4);
    if (wad16(o) != 3 || cnt > len - 8 || cnt <= 48) { continue; }
    if ((id >= sfx_sawup && id <= sfx_sawhit) || id == sfx_stnmov || id == sfx_pistol) {
      for (var v = 0; v < 8; v++) { if (R.voice[v].serial != 0 && R.voice[v].sfx == id) { R.voice[v].serial = 0; break; } }
    }
    var slot = 0; var oldest = g.gametic; var on = 0;
    loop {
      if (slot == 8) { break; }
      if (R.voice[slot].serial == 0) { break; }
      if (R.voice[slot].start < oldest) { on = slot; oldest = R.voice[slot].start; }
      slot++;
    }
    if (slot == 8) { slot = on; }
    R.voice[slot] = Voice(R.voiceseq, id, o + 24, o + 8 + cnt - 16, 0, i32((u32(wad16(o + 2)) << 16u) / 11025u), lvol(vol, sep), rvol(vol, sep), g.gametic);
  }
}

// S_UpdateSounds: re-pan every playing positional sound, free finished channels
fn updatesounds() {
  let l = pl[g.consoleplayer].mo;
  for (var c = 0; c < NUMCHAN; c++) {
    if (R.chan[c].sfx == 0) { continue; }
    var v = 0;
    loop { if (v == 8) { break; } if (R.voice[v].serial == R.chan[c].serial) { break; } v++; }
    if (v == 8) { R.chan[c].sfx = 0; R.chan[c].origin = 0; continue; }
    let org = R.chan[c].origin;
    if (org == 0 || org == l || g.gamestate != 0) { continue; }
    var x = R.chan[c].ox; var y = R.chan[c].oy;
    if (org < ORG_SECTOR) { x = mo[org].x; y = mo[org].y; }
    let r = adjust(mo[l].x, mo[l].y, mo[l].angle, x, y);
    if (r.x == 0) { stopchannel(c); } else { R.voice[v].lvol = lvol(r.x, r.y); R.voice[v].rvol = rvol(r.x, r.y); }
  }
}

fn mix() {
  let o = AUDOUT + g.nframes * 315;
  for (var k = 0; k < 315; k++) {
    var l = 0; var r = 0;
    for (var v = 0; v < 8; v++) {
      if (R.voice[v].serial == 0) { continue; }
      let s = (wad8(R.voice[v].pos) - 128) * 256;
      l += R.voice[v].lvol * s / 127; r += R.voice[v].rvol * s / 127;
      let f = R.voice[v].frac + R.voice[v].step;
      let p = R.voice[v].pos + (f >> 16u);
      R.voice[v].frac = f & 0xffff; R.voice[v].pos = p;
      if (p >= R.voice[v].end) { R.voice[v].serial = 0; }
    }
    out[o + k] = (u32(clamp(l, -32768, 32767)) & 0xffffu) | (u32(clamp(r, -32768, 32767)) << 16u);
  }
}

// ---- status bar state -----------------------------------------------------------------
fn ui_start() {                // ST_initData + HU_Start
  let p = g.consoleplayer;
  R.st_first = 1; R.st_face = 0; R.st_palette = -1; R.st_oldhealth = -1;
  for (var i = 0; i < 9; i++) { R.st_oldweap[i] = pl[p].weaponowned[i]; }
  R.msgon = 0; R.msg = 0;
  R.o_face = -1;               // ST_createWidgets: nothing to erase yet
  for (var i = 0; i < 6; i++) { R.o_arms[i] = -1; }
  for (var i = 0; i < 3; i++) { R.o_key[i] = -1; }
}
fn painoffset(h: i32) -> i32 { return 8 * (((100 - min(h, 100)) * 5) / 101); }

fn facewidget() {
  let p = g.consoleplayer; let m = pl[p].mo; let pain = painoffset(pl[p].health);
  if (R.st_priority < 10 && pl[p].health == 0) { R.st_priority = 9; R.st_face = 41; R.st_facecount = 1; }
  if (R.st_priority < 9 && pl[p].bonuscount != 0) {
    var grin = false;
    for (var i = 0; i < 9; i++) {
      if (R.st_oldweap[i] != pl[p].weaponowned[i]) { grin = true; R.st_oldweap[i] = pl[p].weaponowned[i]; }
    }
    if (grin) { R.st_priority = 8; R.st_facecount = 70; R.st_face = pain + 6; }
  }
  let ouch = pl[p].health - R.st_oldhealth > 20;
  let at = pl[p].attacker;
  if (R.st_priority < 8 && pl[p].damagecount != 0 && at > 0 && at != m) {
    R.st_priority = 7; R.st_facecount = 35;
    if (ouch) { R.st_face = pain + 5; }
    else {
      let b = p2a(mo[m].x, mo[m].y, mo[at].x, mo[at].y);
      var d = 0u; var i = false;
      if (b > mo[m].angle) { d = b - mo[m].angle; i = d > ANG180; } else { d = mo[m].angle - b; i = d <= ANG180; }
      R.st_face = pain + select(select(4, 3, i), 7, d < ANG45);
    }
  }
  if (R.st_priority < 7 && pl[p].damagecount != 0) {
    R.st_facecount = 35;
    if (ouch) { R.st_priority = 7; R.st_face = pain + 5; } else { R.st_priority = 6; R.st_face = pain + 7; }
  }
  if (R.st_priority < 6) {
    if (pl[p].attackdown != 0) {
      if (R.st_lastattack == -1) { R.st_lastattack = 70; }
      else {
        R.st_lastattack--;
        if (R.st_lastattack == 0) { R.st_priority = 5; R.st_face = pain + 7; R.st_facecount = 1; R.st_lastattack = 1; }
      }
    } else { R.st_lastattack = -1; }
  }
  if (R.st_priority < 5 && ((pl[p].cheats & 2) != 0 || pl[p].powers[0] != 0)) { R.st_priority = 4; R.st_face = 40; R.st_facecount = 1; }
  if (R.st_facecount == 0) { R.st_face = pain + R.st_rnd % 3; R.st_facecount = 17; R.st_priority = 0; }
  R.st_facecount--;
}

@compute @workgroup_size(1)
fn post_main() {
  if (g.done != 0 || g.err != 0) { return; }
  sounds();
  if (g.gamestate == 0) {
    let p = g.consoleplayer;
    R.st_rnd = M_Random();
    facewidget();
    R.st_oldhealth = pl[p].health;
    // HU_Ticker
    if (R.msgcount != 0) { R.msgcount--; if (R.msgcount == 0) { R.msgon = 0; } }
    if (pl[p].msg != 0) { R.msg = pl[p].msg; pl[p].msg = 0; R.msgon = 1; R.msgcount = 140; }
  }
  updatesounds();
  if (g.framevalid != 0) {
    if (R.wstate != g.gamestate || R.wlevel != g.levelnum || g.wipeforce != 0) {
      R.wstate = g.gamestate; R.wlevel = g.levelnum; g.wipeforce = 0;
      g.rndindex = (g.rndindex + 320) & 255;               // wipe_initMelt; only the finished melt is shown
      R.borderfull = 1; R.st_first = 1;
    }
    if (g.opt_audio != 0) { mix(); }
  }
}
