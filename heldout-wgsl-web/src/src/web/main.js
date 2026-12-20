// main.js — glue only: load files, decode lumps into flat arrays, pass input in, dispatch shaders,
// show the picture, play the mixed samples. All engine logic lives in the WGSL shaders.
// GPLv2.
'use strict';
(() => {
const $ = (id) => document.getElementById(id);
const status = (s) => { const e = $('status'); if (e) e.textContent = s; };
const params = new URLSearchParams(location.search);

// ------------------------------------------------------------------ WAD decoding
function parseWad(buf) {
  const dv = new DataView(buf), u8 = new Uint8Array(buf);
  const id = String.fromCharCode(...u8.slice(0, 4));
  if (id !== 'IWAD' && id !== 'PWAD') throw new Error('not a WAD file');
  const n = dv.getInt32(4, true), dir = dv.getInt32(8, true);
  const lumps = [];
  for (let i = 0; i < n; i++) {
    const o = dir + 16 * i; let name = '';
    for (let k = 0; k < 8; k++) { const c = u8[o + 8 + k]; if (!c) break; name += String.fromCharCode(c); }
    lumps.push({ name: name.toUpperCase(), ofs: dv.getInt32(o, true), size: dv.getInt32(o + 4, true) });
  }
  const byName = new Map(); lumps.forEach((l, i) => byName.set(l.name, i)); // last one wins
  return { u8, dv, lumps, num: (s) => { const v = byName.get(s.toUpperCase().slice(0, 8)); return v === undefined ? -1 : v; } };
}
const name8 = (u8, o) => { let s = ''; for (let k = 0; k < 8; k++) { const c = u8[o + k]; if (!c) break; s += String.fromCharCode(c); } return s.toUpperCase(); };

// DEHACKED (spec 15)
function parseDeh(text, glue, st, weaponsAt, statesAt) {
  const out = { texts: new Map(), cheats: new Map(), bg: new Map() };
  let lines = text.replace(/\0/g, '').split('\n').map(l => l.replace(/\r$/, ''));
  if (!/^Patch File for DeHackEd v(3\.0|2\.3)$/.test(lines[0])) return out;
  // backslash joining and escapes are applied before looking at lines
  const joined = [];
  for (let i = 1; i < lines.length; i++) {
    let l = lines[i];
    while (/\\$/.test(l) && !/\\\\$/.test(l) && i + 1 < lines.length) { l = l.slice(0, -1) + lines[++i].replace(/^\s+/, ''); }
    joined.push(l);
  }
  const unesc = (s) => s.replace(/\\(.)/g, (m, c) => c === 'n' ? '\n' : c);
  let block = null, allowExt = false, frame = -1;
  const ival = (v) => { const m = /^[+-]?\d+/.exec(v); return m ? parseInt(m[0], 10) : 0; };
  for (let raw of joined) {
    const l = raw.replace(/^\s+/, '');
    if (l.startsWith('#')) { if (l.includes('*allow-extended-strings*')) allowExt = true; continue; }
    if (l === '') { block = null; continue; }
    if (!block) {
      const w = l.split(/\s+/)[0];
      if (w === 'Frame' || w.toLowerCase() === 'frame') { block = 'frame'; const m = /^Frame\s+(\d+)\s*$/.exec(l); frame = (m && w === 'Frame' && +m[1] <= 966) ? +m[1] : -1; }
      else if (w.toUpperCase() === '[STRINGS]' && allowExt) block = 'strings';
      else if (w.toLowerCase() === 'cheat') block = 'cheat';
      else if (['thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer'].includes(w.toLowerCase())) block = 'skip';
      continue;
    }
    const eq = l.indexOf('='); if (eq < 0) continue;
    const k = l.slice(0, eq).trim(), v = l.slice(eq + 1).trim();
    if (block === 'frame' && frame >= 0) {
      const kl = k.toLowerCase(), x = ival(v);
      if (frame === 966) { // patches the fist instead (spec 15 §3)
        const w = weaponsAt; const f = { 'duration': 0, 'codep frame': 1, 'next frame': 2, 'unknown 1': 3, 'unknown 2': 4 }[kl];
        if (f === undefined) { block = 'skip'; continue; } st[w + f] = x; continue;
      }
      const b = statesAt + frame * 8;
      if (kl === 'sprite number') st[b] = x; else if (kl === 'sprite subnumber') st[b + 1] = x; else if (kl === 'duration') st[b + 2] = x;
      else if (kl === 'next frame') st[b + 4] = x; else if (kl === 'unknown 1') st[b + 5] = x; else if (kl === 'unknown 2') st[b + 6] = x;
    } else if (block === 'strings') out.texts.set(k, unesc(v));
    else if (block === 'cheat') out.cheats.set(k.toLowerCase(), v);
  }
  return out;
}

const CHEATS = [ // order used by the shaders (H_CHEATS)
  ['change music', 'idmus'], ['chainsaw', 'idchoppers'], ['god mode', 'iddqd'], ['ammo & keys', 'idkfa'], ['ammo', 'idfa'],
  ['no clipping 1', 'idspispopd'], ['no clipping 2', 'idclip'], ['invincibility', 'idbeholdv'], ['berserk', 'idbeholds'],
  ['invisibility', 'idbeholdi'], ['radiation suit', 'idbeholdr'], ['auto-map', 'idbeholda'], ['lite-amp goggles', 'idbeholdl'],
  ['behold menu', 'idbehold'], ['level warp', 'idclev'], ['player position', 'idmypos'], ['map cheat', 'iddt']];

function buildTables(wadBuf, glue, tables) {
  const W = parseWad(wadBuf); const { u8, dv, lumps } = W;
  const T = Array.from(new Int32Array(tables));
  const hdr = (i, v) => { T[i] = v; };
  const alloc = (arr) => { const o = T.length; for (const v of arr) T.push(v | 0); return o; };
  const isFreedoom = W.num('FREEDOOM') >= 0;
  const commercial = W.num('MAP01') >= 0;
  const gamemode = commercial ? 3 : W.num('E4M1') >= 0 ? 2 : W.num('E3M1') >= 0 ? 1 : 0;
  // dehacked
  let deh = { texts: new Map(), cheats: new Map(), bg: new Map() };
  const dl = W.num('DEHACKED');
  if (isFreedoom && dl >= 0 && !params.has('nodeh')) deh = parseDeh(new TextDecoder('latin1').decode(u8.slice(lumps[dl].ofs, lumps[dl].ofs + lumps[dl].size)), glue, T, glue.weaponsAt, glue.statesAt);
  // texts
  const texts = glue.texts.map(([t, p]) => t);
  const replaced = new Map(); // original wording -> new
  glue.texts.forEach(([t, p], i) => { if (p && deh.texts.has(p)) { texts[i] = deh.texts.get(p); replaced.set(t, texts[i]); } });
  glue.texts.forEach(([t, p], i) => { if (replaced.has(t)) texts[i] = replaced.get(t); });
  // keep English for these (spec 15 §4)
  glue.texts.forEach(([t, p], i) => { if (p === 'EMPTYSTRING' || (p && /^HUSTR_CHATMACRO/.test(p))) texts[i] = t; });
  const textHdr = [];
  const textPool = [];
  for (const s of texts) { textHdr.push(0, s.length); }
  const textHdrOfs = alloc(textHdr);
  texts.forEach((s, i) => { T[textHdrOfs + 2 * i] = T.length; for (let k = 0; k < s.length; k++) T.push(s.charCodeAt(k) & 255); });
  hdr(8, textHdrOfs);
  // lumps
  const lt = []; for (const l of lumps) lt.push(l.ofs, l.size);
  hdr(5, alloc(lt)); hdr(6, lumps.length);
  // names
  // finale backgrounds can be renamed by a patch (spec 10 §6.1, §6.3)
  const BGN = { FLOOR4_8: 'BGFLATE1', SFLR6_1: 'BGFLATE2', MFLR8_4: 'BGFLATE3', MFLR8_3: 'BGFLATE4', SLIME16: 'BGFLAT06', RROCK14: 'BGFLAT11',
    RROCK07: 'BGFLAT20', RROCK17: 'BGFLAT30', RROCK13: 'BGFLAT15', RROCK19: 'BGFLAT31', BOSSBACK: 'BGCASTCALL' };
  hdr(7, alloc(glue.names.map(n => W.num((BGN[n] && deh.texts.get(BGN[n])) || n))));
  // flats
  const fstart = W.num('F_START'), fend = W.num('F_END');
  const firstflat = fstart + 1, numflats = fend - fstart - 1;
  hdr(2, numflats); hdr(3, alloc(Array.from({ length: numflats }, (_, i) => lumps[firstflat + i].ofs)));
  const flatNum = (n) => { const l = W.num(n); if (l < 0) throw new Error('R_FlatNumForName: ' + n + ' not found'); return l - firstflat; };
  hdr(12, flatNum('F_SKY1'));
  // ---- textures (spec 03 §4.2) -> pool appended after the wad bytes
  const pnl = W.num('PNAMES'); const npn = dv.getInt32(lumps[pnl].ofs, true);
  const pnames = []; for (let i = 0; i < npn; i++) pnames.push(W.num(name8(u8, lumps[pnl].ofs + 4 + 8 * i)));
  const texdefs = [];
  for (const tn of ['TEXTURE1', 'TEXTURE2']) {
    const tl = W.num(tn); if (tl < 0) continue; const base = lumps[tl].ofs; const cnt = dv.getInt32(base, true);
    for (let i = 0; i < cnt; i++) {
      const off = dv.getInt32(base + 4 + 4 * i, true); if (off > lumps[tl].size) throw new Error('R_InitTextures: bad texture directory');
      const o = base + off; const t = { name: name8(u8, o), width: dv.getInt16(o + 12, true), height: dv.getInt16(o + 14, true), patches: [] };
      const np = dv.getInt16(o + 20, true);
      for (let p = 0; p < np; p++) { const po = o + 22 + 10 * p; t.patches.push({ x: dv.getInt16(po, true), y: dv.getInt16(po + 2, true), lump: pnames[dv.getInt16(po + 4, true)] }); }
      texdefs.push(t);
    }
  }
  const comp = []; let poolLen = (u8.length + 7) & ~7; // composite bytes appended to the wad
  const pool = [];
  const texHdr = [];
  const colTables = [];
  for (const t of texdefs) {
    const w = t.width, h = t.height;
    const pcount = new Uint8Array(Math.max(w, 1)), clump = new Int32Array(Math.max(w, 1)).fill(-2), cofs = new Int32Array(Math.max(w, 1));
    for (const p of t.patches) {
      if (p.lump < 0) throw new Error('R_InitTextures: missing patch in texture ' + t.name);
      const po = lumps[p.lump].ofs; const pw = dv.getInt16(po, true);
      let x1 = p.x, x2 = x1 + pw; let x = x1 < 0 ? 0 : x1; if (x2 > w) x2 = w;
      for (; x < x2; x++) { pcount[x]++; clump[x] = p.lump; cofs[x] = (dv.getInt32(po + 8 + 4 * (x - x1), true) + 3) & 0xffff; }
    }
    let csize = 0; const compcol = new Int32Array(Math.max(w, 1)).fill(-1);
    for (let x = 0; x < w; x++) {
      if (!pcount[x]) { console.log('R_GenerateLookup: column without a patch (' + t.name + ')'); break; }
      if (pcount[x] > 1) { clump[x] = -1; cofs[x] = csize & 0xffff; compcol[x] = csize; if (csize > 0x10000 - h) throw new Error('R_GenerateLookup: texture ' + t.name + ' is >64k'); csize += h; }
    }
    const n8 = (csize + 7) & ~7; const block = new Uint8Array(n8 + 64);
    const bdv = new DataView(block.buffer); bdv.setInt32(n8, n8 + 40, true); bdv.setInt32(n8 + 16, 1, true); bdv.setInt32(n8 + 20, 0x1D4A11, true);
    for (const p of t.patches) {
      const po = lumps[p.lump].ofs; const pw = dv.getInt16(po, true);
      let x1 = p.x, x2 = x1 + pw; let x = x1 < 0 ? 0 : x1; if (x2 > w) x2 = w;
      for (; x < x2; x++) {
        if (clump[x] >= 0) continue;
        let c = po + dv.getInt32(po + 8 + 4 * (x - x1), true);
        for (let guard = 0; u8[c] !== 0xff && guard < 256; guard++) {
          const len = u8[c + 1]; let pos = p.y + u8[c]; let count = len;
          if (pos < 0) { count += pos; pos = 0; }
          if (pos + count > h) count = h - pos;
          if (count > 0) block.set(u8.subarray(c + 3, c + 3 + count), cofs[x] + pos);
          c += len + 4;
        }
      }
    }
    const compstart = poolLen; pool.push(block); poolLen += block.length;
    const ct = [];
    for (let x = 0; x < w; x++) {
      let addr, iscomp = 0;
      if (clump[x] === -1) { addr = compstart + cofs[x]; iscomp = 1; }
      else if (clump[x] >= 0) addr = lumps[clump[x]].ofs + cofs[x];
      else { addr = compstart; iscomp = 1; } // column without patch: undefined, use first composite column
      ct.push(addr, iscomp);
    }
    let mask = 1; while (mask * 2 <= w) mask *= 2;
    const nm = (t.name + '\0\0\0\0\0\0\0\0'); const n0 = nm.charCodeAt(0) | nm.charCodeAt(1) << 8 | nm.charCodeAt(2) << 16 | nm.charCodeAt(3) << 24;
    const n1 = nm.charCodeAt(4) | nm.charCodeAt(5) << 8 | nm.charCodeAt(6) << 16 | nm.charCodeAt(7) << 24;
    texHdr.push(w, h, mask - 1, 0, compstart, compstart + csize, n0 & 0x7f7f7f7f, n1 & 0x7f7f7f7f);
    colTables.push(ct);
  }
  const texHdrOfs = alloc(texHdr);
  colTables.forEach((ct, i) => { T[texHdrOfs + 8 * i + 3] = alloc(ct); });
  hdr(0, texdefs.length); hdr(1, texHdrOfs);
  const texNum = (n) => { n = n.toUpperCase(); if (n[0] === '-') return 0; const i = texdefs.findIndex(t => t.name === n); return i; };
  // ---- sprites (spec 03 §4.5)
  const sstart = W.num('S_START'), send = W.num('S_END');
  const firstspr = sstart + 1, numspr = send - sstart - 1;
  hdr(17, firstspr); hdr(18, numspr); hdr(19, alloc(Array.from({ length: Math.max(numspr, 0) }, (_, i) => lumps[firstspr + i].ofs)));
  const sprHdr = new Array(glue.sprites.length * 2).fill(0); const sprHdrOfs = alloc(sprHdr);
  glue.sprites.forEach((sn, si) => {
    const frames = []; let maxframe = -1;
    const install = (lump, frame, rot, flip) => {
      if (frame >= 29 || rot > 8) throw new Error('R_InstallSpriteLump: bad frame characters in lump ' + lumps[lump + firstspr].name);
      if (frame > maxframe) maxframe = frame;
      const f = frames[frame] || (frames[frame] = { rotate: -1, lump: new Array(8).fill(-1), flip: new Array(8).fill(0) });
      if (rot === 0) {
        if (f.rotate === 0) throw new Error('R_InitSprites: sprite ' + sn + ' frame has multiple rot=0 lump');
        if (f.rotate === 1) throw new Error('R_InitSprites: sprite ' + sn + ' frame has rotations and a rot=0 lump');
        f.rotate = 0; for (let r = 0; r < 8; r++) { f.lump[r] = lump; f.flip[r] = flip ? 1 : 0; } return;
      }
      if (f.rotate === 0) throw new Error('R_InitSprites: sprite ' + sn + ' frame has rotations and a rot=0 lump');
      f.rotate = 1; rot--;
      if (f.lump[rot] !== -1) throw new Error('R_InitSprites: sprite ' + sn + ' has two lumps mapped to it');
      f.lump[rot] = lump; f.flip[rot] = flip ? 1 : 0;
    };
    for (let l = 0; l < numspr; l++) {
      const nm = lumps[firstspr + l].name;
      if (nm.slice(0, 4) !== sn.toUpperCase()) continue;
      install(l, nm.charCodeAt(4) - 65, nm.charCodeAt(5) - 48, false);
      if (nm.length > 6) install(l, nm.charCodeAt(6) - 65, nm.charCodeAt(7) - 48, true);
    }
    const fr = [];
    for (let f = 0; f <= maxframe; f++) {
      const x = frames[f];
      if (!x || x.rotate === -1) throw new Error('R_InitSprites: No patches found for ' + sn + ' frame ' + String.fromCharCode(f + 65));
      if (x.rotate === 1 && x.lump.some(v => v === -1)) throw new Error('R_InitSprites: Sprite ' + sn + ' frame ' + String.fromCharCode(f + 65) + ' is missing rotations');
      fr.push(x.rotate, ...x.lump, ...x.flip);
    }
    T[sprHdrOfs + 2 * si] = maxframe + 1; T[sprHdrOfs + 2 * si + 1] = alloc(fr);
  });
  hdr(4, sprHdrOfs);
  // ---- sounds
  glue.sounds.forEach((nm, i) => {
    if (i === 0) return; const link = T[glue.soundsAt + 8 * i + 1];
    const l = W.num('DS' + (link ? glue.sounds[link] : nm));
    T[glue.soundsAt + 8 * i + 4] = l >= 0 ? lumps[l].ofs : -1; T[glue.soundsAt + 8 * i + 5] = l >= 0 ? lumps[l].size : 0;
  });
  // ---- maps: side textures and sector flats resolved by name (decoding)
  const mapsHdr = new Array(64 * 3).fill(-1); const mapsOfs = alloc(mapsHdr);
  for (let key = 0; key < 64; key++) {
    const nm = commercial ? (key >= 1 && key <= 40 ? 'MAP' + String(key).padStart(2, '0') : null) : (key >= 11 && key % 10 ? 'E' + Math.floor(key / 10) + 'M' + (key % 10) : null);
    if (!nm) continue; const ml = W.num(nm); if (ml < 0) continue;
    const sd = lumps[ml + 3], se = lumps[ml + 8];
    const st = [];
    for (let o = sd.ofs; o + 30 <= sd.ofs + sd.size; o += 30) for (const k of [4, 12, 20]) {
      const n = name8(u8, o + k); const t = texNum(n);
      if (t < 0) throw new Error('R_TextureNumForName: ' + n + ' not found');
      st.push(t);
    }
    const sf = [];
    for (let o = se.ofs; o + 26 <= se.ofs + se.size; o += 26) sf.push(flatNum(name8(u8, o + 4)), flatNum(name8(u8, o + 12)));
    T[mapsOfs + 3 * key] = ml; T[mapsOfs + 3 * key + 1] = alloc(st); T[mapsOfs + 3 * key + 2] = alloc(sf);
  }
  hdr(9, mapsOfs);
  // ---- switches & animations (spec 08 §10, §11)
  const episodeLimit = gamemode === 0 ? 1 : gamemode === 3 ? 3 : 2;
  const sw = [];
  for (const s of glue.switches) if (s.game <= episodeLimit) {
    const a = texNum(s.off), b = texNum(s.on);
    if (a < 0 || b < 0) throw new Error('R_TextureNumForName: ' + (a < 0 ? s.off : s.on) + ' not found');
    sw.push(a, b);
  }
  hdr(10, alloc([sw.length / 2, ...sw]));
  const an = [];
  for (const a of glue.anims) {
    if (a.kind === 'flat') { if (W.num(a.first) < 0) continue; an.push(0, flatNum(a.last), flatNum(a.first), a['tics per picture']); }
    else { if (texNum(a.first) < 0) continue; const l = texNum(a.last); if (l < 0) throw new Error('R_TextureNumForName: ' + a.last + ' not found'); an.push(1, l, texNum(a.first), a['tics per picture']); }
    if (an[an.length - 3] - an[an.length - 2] + 1 < 2) throw new Error('P_InitPicAnims: bad cycle from ' + a.first + ' to ' + a.last);
  }
  hdr(11, alloc([an.length / 4, ...an]));
  hdr(13, lumps[W.num('COLORMAP')].ofs); hdr(14, lumps[W.num('PLAYPAL')].ofs);
  const dm = []; for (let i = 1; i <= 4; i++) { const l = W.num('DEMO' + i); dm.push(l >= 0 ? lumps[l].ofs : -1, l >= 0 ? lumps[l].size : 0); }
  hdr(15, alloc(dm)); hdr(16, commercial ? 1 : 0); hdr(20, gamemode);
  // cheats
  const ch = [];
  for (const [nm, code] of CHEATS) {
    let c = code; if (deh.cheats.has(nm)) { c = deh.cheats.get(nm).slice(0, code.length); const k = c.indexOf('\xff'); if (k >= 0) c = c.slice(0, k); }
    const row = new Array(16).fill(0); row[0] = c.length; for (let i = 0; i < c.length && i < 15; i++) row[1 + i] = c.charCodeAt(i); ch.push(...row);
  }
  hdr(21, alloc(ch));
  hdr(23, alloc(['SKY1', 'SKY2', 'SKY3', 'SKY4'].map(texNum)));
  // pool = wad bytes + composite textures
  const full = new Uint8Array((poolLen + 3) & ~3);
  full.set(u8, 0); let p = (u8.length + 7) & ~7; for (const b of pool) { full.set(b, p); p += b.length; }
  return { tab: new Int32Array(T), pool: full, commercial, gamemode, numTextures: texdefs.length };
}

// ------------------------------------------------------------------ keys (original engine key codes)
const KEYS = {
  ArrowRight: 0xae, ArrowLeft: 0xac, ArrowUp: 0xad, ArrowDown: 0xaf, Escape: 27, Enter: 13, NumpadEnter: 13, Tab: 9,
  F1: 0xbb, F2: 0xbc, F3: 0xbd, F4: 0xbe, F5: 0xbf, F6: 0xc0, F7: 0xc1, F8: 0xc2, F9: 0xc3, F10: 0xc4, F11: 0xd7, F12: 0xd8,
  Backspace: 127, Pause: 0xff, Equal: 0x3d, Minus: 0x2d, NumpadAdd: 0x3d, NumpadSubtract: 0x2d,
  ShiftLeft: 0xb6, ShiftRight: 0xb6, ControlLeft: 0x9d, ControlRight: 0x9d, AltLeft: 0xb8, AltRight: 0xb8,
  Space: 32, Comma: 44, Period: 46, Slash: 47, Semicolon: 59, Quote: 39, Backquote: 96, BracketLeft: 91, BracketRight: 93, Backslash: 92,
};
function keyCode(e) {
  if (KEYS[e.code] !== undefined) return KEYS[e.code];
  if (/^Key[A-Z]$/.test(e.code)) return e.code.charCodeAt(3) + 32;
  if (/^Digit[0-9]$/.test(e.code)) return e.code.charCodeAt(5);
  return -1;
}

// ------------------------------------------------------------------ main
let started = false;
async function start() {
  if (started) return; started = true;
  $('startbtn').disabled = true;
  if (!navigator.gpu) { status('Sorry, this browser has no WebGPU, which the game needs.'); return; }
  let adapter; try { adapter = await navigator.gpu.requestAdapter(); } catch (e) { }
  if (!adapter) { status('Sorry, this browser has no WebGPU, which the game needs.'); return; }
  const need = { maxStorageBuffersPerShaderStage: 8, maxStorageBufferBindingSize: 64 << 20 };
  for (const [k, v] of Object.entries(need)) if (adapter.limits[k] < v) { status(`Sorry, your graphics adapter offers ${k} = ${adapter.limits[k]}, the game needs ${v}.`); return; }
  const device = await adapter.requestDevice({ requiredLimits: { maxStorageBufferBindingSize: Math.min(adapter.limits.maxStorageBufferBindingSize, 128 << 20), maxBufferSize: Math.min(adapter.limits.maxBufferSize, 256 << 20) } });
  device.lost.then((i) => { console.log('DEVICE LOST', i.reason, i.message); status('The graphics device was lost: ' + i.message); });
  device.addEventListener('uncapturederror', (e) => { console.error('WebGPU error', e.error.message); });
  // audio context must be created in the click
  let actx = null; try { actx = new AudioContext({ sampleRate: 44100 }); } catch (e) { }

  status('Loading game files…');
  const fetchBin = async (u) => { const r = await fetch(u); if (!r.ok) throw new Error('cannot load ' + u); return r.arrayBuffer(); };
  const [glue, tablesBuf, manifest, wadBuf] = await Promise.all([
    fetch('glue.json').then(r => r.json()), fetchBin('tables.bin'), fetch('pipelines.json').then(r => r.json()),
    fetchBin(params.get('iwad') || 'freedoom2.wad')]);
  let T; try { T = buildTables(wadBuf, glue, tablesBuf); } catch (e) { status('Error: ' + e.message); throw e; }

  // ---- buffers
  const SB = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST | GPUBufferUsage.COPY_SRC;
  const mk = (size) => device.createBuffer({ size: (size + 255) & ~255, usage: SB });
  const B = {
    wad: mk(T.pool.byteLength), tab: mk(T.tab.byteLength), gs: mk(16 << 20), lvl: mk(4 << 20),
    scr: mk(1 << 20), rs: mk(24 << 20), io: mk(1 << 16),
    prm: device.createBuffer({ size: 256 * 64, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST }),
  };
  device.queue.writeBuffer(B.wad, 0, T.pool);
  device.queue.writeBuffer(B.tab, 0, T.tab);
  const prm = new Int32Array(64 * 64); for (let s = 0; s < 64; s++) { prm[s * 64] = s & 15; prm[s * 64 + 1] = s >> 4; }
  device.queue.writeBuffer(B.prm, 0, prm);
  const ent = (b, i, type) => ({ binding: i, visibility: GPUShaderStage.COMPUTE, buffer: { type } });
  const bgl = device.createBindGroupLayout({ entries: [ent(0, 0, 'read-only-storage'), ent(0, 1, 'storage'), ent(0, 2, 'storage'), ent(0, 3, 'storage'), ent(0, 4, 'storage'), ent(0, 5, 'storage'), ent(0, 6, 'storage'),
    { binding: 7, visibility: GPUShaderStage.COMPUTE, buffer: { type: 'uniform', hasDynamicOffset: true, minBindingSize: 16 } }] });
  const bg = device.createBindGroup({ layout: bgl, entries: [B.wad, B.tab, B.gs, B.lvl, B.scr, B.rs, B.io].map((b, i) => ({ binding: i, resource: { buffer: b } })).concat([{ binding: 7, resource: { buffer: B.prm, size: 16 } }]) });
  const layout = device.createPipelineLayout({ bindGroupLayouts: [bgl] });

  // ---- compile pipelines with progress
  const names = Object.keys(manifest).filter(n => n !== 'present');
  let done = 0; status(`Compiling shaders 0/${names.length + 1}…`);
  const pipes = {};
  const t0 = performance.now();
  await Promise.all(names.map(async (n) => {
    const code = await fetch(manifest[n]).then(r => r.text());
    const module = device.createShaderModule({ code, label: n });
    const info = await module.getCompilationInfo();
    for (const m of info.messages) if (m.type === 'error') console.error(n + ':' + m.lineNum + ':' + m.linePos + ' ' + m.message);
    pipes[n] = await device.createComputePipelineAsync({ layout, compute: { module, entryPoint: 'main' }, label: n });
    console.log('compiled ' + n + ' ' + Math.round(performance.now() - t0) + ' ms');
    status(`Compiling shaders ${++done}/${names.length + 1}…`);
  }));
  // present pipeline (palette lookup into the canvas)
  const canvas = $('screen');
  const ctx = canvas.getContext('webgpu'); const fmt = navigator.gpu.getPreferredCanvasFormat();
  ctx.configure({ device, format: fmt, alphaMode: 'opaque' });
  const pmod = device.createShaderModule({ code: await fetch(manifest.present).then(r => r.text()), label: 'present' });
  const rent = (i) => ({ binding: i, visibility: GPUShaderStage.FRAGMENT, buffer: { type: 'read-only-storage' } });
  const pbgl = device.createBindGroupLayout({ entries: [rent(0), rent(1), rent(2)] });
  const present = await device.createRenderPipelineAsync({ layout: device.createPipelineLayout({ bindGroupLayouts: [pbgl] }),
    vertex: { module: pmod, entryPoint: 'vs' }, fragment: { module: pmod, entryPoint: 'fs', targets: [{ format: fmt }] }, primitive: { topology: 'triangle-list' } });
  const pbg = device.createBindGroup({ layout: pbgl, entries: [B.wad, B.tab, B.scr].map((b, i) => ({ binding: i, resource: { buffer: b } })) });
  status(''); console.log('compiled in', ((performance.now() - t0) / 1000).toFixed(1), 's');

  // ---- schedule: [pipeline, param slot (mode + 16*k), workgroups]
  const SCHED = JSON.parse(JSON.stringify(window.ENGINE_SCHEDULE || []));
  // test option nodraw: only the game (no 3D view, no UI drawing) for fast checks of recordings
  const drawn = new Set([...(window.R_SCHEDULE || []), ...(window.UI_SCHEDULE_PRE || []), ...(window.UI_SCHEDULE_POST || [])].map(e => e[0]));
  const sched = SCHED.filter(s => pipes[s[0]] && !(params.has('nodraw') && drawn.has(s[0])));

  // ---- io (JS -> GPU) area
  const IO_MAXEV = 128, IO_IN_WORDS = 4 + 16 + 4 * IO_MAXEV;
  const IO_OUT = IO_IN_WORDS * 4, IO_OUT_SIZE = (4 + 4 + 4 + 4 + 4096 + 4096) * 4;
  const ioIn = new Int32Array(IO_IN_WORDS);
  // startup options (spec 01 §1.2), from the page URL
  const args = [params.get('skill') ? +params.get('skill') : -1, params.get('warp') ? +params.get('warp') : -1,
    params.get('playdemo') ? +params.get('playdemo') : 0, params.has('timedemo') ? 1 : 0, params.has('nomonsters') ? 1 : 0,
    params.has('fast') ? 1 : 0, params.has('respawn') ? 1 : 0, params.has('test') ? +params.get('test') || 1 : 0];
  for (let i = 0; i < args.length; i++) ioIn[5 + i] = args[i]; ioIn[4] = args.length;
  const events = [];
  const readbacks = [0, 1, 2].map(() => device.createBuffer({ size: IO_OUT_SIZE, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }));
  const rbFree = [true, true, true];

  // ---- input (keys only reach the game while the canvas has focus)
  const held = new Set();
  canvas.tabIndex = 0;
  canvas.addEventListener('keydown', (e) => {
    const k = keyCode(e); if (k < 0) return;
    if (e.code !== 'Escape' && e.code !== 'F11' && e.code !== 'F5') e.preventDefault();
    if (!e.repeat) { events.push([0, k, 0, 0]); held.add(k); }
  });
  canvas.addEventListener('keyup', (e) => { const k = keyCode(e); if (k < 0) return; e.preventDefault(); events.push([1, k, 0, 0]); held.delete(k); });
  canvas.addEventListener('blur', () => { for (const k of held) events.push([1, k, 0, 0]); held.clear(); });
  canvas.addEventListener('mousedown', () => canvas.focus());
  canvas.focus();

  // ---- audio: samples mixed on the GPU (11025 Hz stereo) are queued into Web Audio
  let audioTime = 0;
  function playAudio(samples, n) {
    if (!actx || n <= 0) return;
    const buf = actx.createBuffer(2, n, 11025); const l = buf.getChannelData(0), r = buf.getChannelData(1);
    for (let i = 0; i < n; i++) { l[i] = samples[2 * i] / 32768; r[i] = samples[2 * i + 1] / 32768; }
    const src = actx.createBufferSource(); src.buffer = buf; src.connect(actx.destination);
    const now = actx.currentTime; if (audioTime < now + 0.02) audioTime = now + 0.05;
    if (audioTime > now + 0.3) return; // too far ahead: drop
    src.start(audioTime); audioTime += n / 11025;
  }

  // ---- frame loop
  const timeStart = performance.now(); let hiddenSince = 0, hiddenTotal = 0, stopped = false;
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) { hiddenSince = performance.now(); if (actx) actx.suspend(); }
    else { hiddenTotal += performance.now() - hiddenSince; if (actx) actx.resume(); }
  });
  const testMode = params.has('test') || params.has('timedemo');
  let frames = 0, lastAudioT = performance.now(); window.__stats = { frames: 0 };
  function frame() {
    if (stopped) return;
    requestAnimationFrame(frame);
    if (document.hidden) return;
    const slot = rbFree.indexOf(true); if (slot < 0) return; // GPU busy: wait
    const now = performance.now();
    const realtics = testMode ? frames * 3 : Math.floor((now - timeStart - hiddenTotal) * 35 / 1000);
    ioIn[0] = realtics; ioIn[1] = Math.min(events.length, IO_MAXEV);
    for (let i = 0; i < ioIn[1]; i++) ioIn.set(events[i], 20 + 4 * i);
    events.splice(0, ioIn[1]);
    const want = Math.min(2048, Math.max(0, Math.round((now - lastAudioT) * 11.025))); lastAudioT = now;
    ioIn[2] = want; ioIn[3] = 0;
    device.queue.writeBuffer(B.io, 0, ioIn);
    const enc = device.createCommandEncoder();
    const pass = enc.beginComputePass();
    for (const [p, s, wg, wy] of sched) { pass.setPipeline(pipes[p]); pass.setBindGroup(0, bg, [s * 256]); pass.dispatchWorkgroups(wg, wy || 1); }
    pass.end();
    const rp = enc.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', clearValue: [0, 0, 0, 1], storeOp: 'store' }] });
    rp.setPipeline(present); rp.setBindGroup(0, pbg);
    // 4:3 picture, as large as fits
    const cw = canvas.width, ch = canvas.height; let w = cw, h = Math.floor(cw * 3 / 4); if (h > ch) { h = ch; w = Math.floor(ch * 4 / 3); }
    rp.setViewport((cw - w) / 2, (ch - h) / 2, w, h, 0, 1); rp.draw(3); rp.end();
    enc.copyBufferToBuffer(B.io, IO_OUT, readbacks[slot], 0, IO_OUT_SIZE);
    device.queue.submit([enc.finish()]);
    rbFree[slot] = false; frames++;
    readbacks[slot].mapAsync(GPUMapMode.READ).then(() => {
      const o = new Int32Array(readbacks[slot].getMappedRange().slice(0));
      readbacks[slot].unmap(); rbFree[slot] = true;
      // out layout: out_flags, quit, error, ntics, errarg[4], music, music_loop, audio_n, gametic, dbg_n, pad[3], audio[4096], dbg[4096]
      window.__stats = { frames, gametic: o[11], flags: o[0], error: o[2], dbg: o.subarray(4112, 4112 + Math.min(o[12], 4096)) };
      if (o[12] > 0 && window.__onDebug) window.__onDebug(o.subarray(4112, 4112 + o[12]), o);
      playAudio(o.subarray(16, 16 + 4096), o[10]);
      if (o[2]) { stopped = true; status(`Engine error ${o[2]} (${o[4]}, ${o[5]}, ${o[6]}, ${o[7]})`); window.__done = 1; }
      if (o[1]) { stopped = true; status('Thanks for playing.'); window.__done = 1; }
    });
  }
  function resize() { const r = canvas.getBoundingClientRect(); canvas.width = Math.max(1, Math.floor(r.width * devicePixelRatio)); canvas.height = Math.max(1, Math.floor(r.height * devicePixelRatio)); }
  window.addEventListener('resize', resize); resize();
  $('start').style.display = 'none'; canvas.style.display = 'block'; resize(); canvas.focus();
  window.__engine = { device, B, T, pipes };
  // test helper: read back the picture and convert it to a PNG data URL (debugging only)
  window.__snap = async () => {
    const rb = device.createBuffer({ size: 64000 * 4 + 4096, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    const e = device.createCommandEncoder(); e.copyBufferToBuffer(B.scr, 0, rb, 0, 64000 * 4); e.copyBufferToBuffer(B.scr, 64000 * 12 + 10240 * 4, rb, 64000 * 4, 16);
    device.queue.submit([e.finish()]); await rb.mapAsync(GPUMapMode.READ);
    const px = new Uint32Array(rb.getMappedRange().slice(0)); rb.unmap();
    const pal = T.tab[T.tab[14 + 0] === undefined ? 0 : 0]; // palette from wad bytes
    const pofs = T.tab[14] + px[64000] * 768; const c = document.createElement('canvas'); c.width = 320; c.height = 200;
    const g = c.getContext('2d'); const im = g.createImageData(320, 200);
    for (let i = 0; i < 64000; i++) { const k = pofs + (px[i] & 255) * 3; im.data[4 * i] = T.pool[k]; im.data[4 * i + 1] = T.pool[k + 1]; im.data[4 * i + 2] = T.pool[k + 2]; im.data[4 * i + 3] = 255; }
    g.putImageData(im, 0, 0); return c.toDataURL('image/png');
  };
  requestAnimationFrame(frame);
}
window.addEventListener('DOMContentLoaded', () => {
  $('startbtn').addEventListener('click', () => start().catch(e => { status('Error: ' + e.message); console.error(e); }));
  if (params.has('autostart')) start().catch(e => { status('Error: ' + e.message); console.error(e); window.__done = 1; });
});
})();
