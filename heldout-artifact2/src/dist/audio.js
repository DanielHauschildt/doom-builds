// Hellforge audio glue: plays what the wasm sound module queues (see src/wat/80_sound.wat header).
// No game logic here. window.HFAudio = { attach(exports), unlock(), pump() }.
(function () {
  'use strict';
  const SFXQ = 0x4B0000, MUSQ = 0x4C0000, LATENCY = 0.08, MAXVOICES = 40;
  let ex = null, ctx = null, sfxOut = null, musOut = null, musGain = null;
  const sfxCache = new Map();          // lump -> AudioBuffer
  const chans = [];                    // sfx channel -> {src, gl, gr}
  let noiseBuf = null;

  // ---------- sound effects ----------
  function sfxBuffer(u8, ptr, n, rate, lump) {
    const key = lump + ':' + ptr;
    let b = sfxCache.get(key);
    if (b) return b;
    b = ctx.createBuffer(1, n, rate);
    const d = b.getChannelData(0);
    for (let i = 0; i < n; i++) d[i] = (u8[ptr + i] - 128) / 128;
    sfxCache.set(key, b);
    return b;
  }
  function stopChan(c) {
    const ch = chans[c];
    if (!ch) return;
    chans[c] = null;
    try { ch.src.stop(); } catch (e) { /* already ended */ }
    ch.src.disconnect();
  }
  function setGains(ch, vol, sep, t) {
    const l = Math.floor((254 - sep) * vol / 127) / 255, r = Math.floor(sep * vol / 127) / 255;
    ch.gl.gain.setValueAtTime(l, t);
    ch.gr.gain.setValueAtTime(r, t);
  }
  function pumpSfx(dv, u8) {
    const n = dv.getInt32(SFXQ, true);
    if (!ctx) return;
    const t = ctx.currentTime;
    for (let i = 0; i < n && i < 2047; i++) {
      const a = SFXQ + 16 + i * 32, op = dv.getInt32(a, true), c = dv.getInt32(a + 4, true);
      if (c < 0 || c > 15) continue;
      if (op === 1) {
        stopChan(c);
        const ptr = dv.getInt32(a + 8, true), cnt = dv.getInt32(a + 12, true), rate = dv.getInt32(a + 16, true);
        if (cnt <= 0 || rate < 3000 || ptr + cnt > u8.length) continue;
        const src = ctx.createBufferSource();
        src.buffer = sfxBuffer(u8, ptr, cnt, rate, dv.getInt32(a + 28, true));
        const split = ctx.createChannelMerger(2), gl = ctx.createGain(), gr = ctx.createGain();
        src.connect(gl); src.connect(gr);
        gl.connect(split, 0, 0); gr.connect(split, 0, 1);
        split.connect(sfxOut);
        const ch = { src, gl, gr };
        setGains(ch, dv.getInt32(a + 20, true), dv.getInt32(a + 24, true), t);
        src.onended = () => { if (chans[c] === ch) chans[c] = null; split.disconnect(); };
        chans[c] = ch;
        src.start(t);
      } else if (op === 2) {
        if (chans[c]) setGains(chans[c], dv.getInt32(a + 20, true), dv.getInt32(a + 24, true), t);
      } else if (op === 3) {
        stopChan(c);
      }
    }
  }

  // ---------- music synthesizer ----------
  const chst = [];
  function resetChannels() {
    for (let i = 0; i < 16; i++) chst[i] = { prog: 0, vol: 100, expr: 127, pan: 64, bend: 0, sustain: false };
  }
  resetChannels();
  const voices = [];   // {ch, note, nodes, gain, out, t0, sustained, released, oscs, base}

  // timbre per General MIDI family (program >> 3)
  const FAM = [
    { w: 'triangle', w2: 'sine', a: 0.005, d: 0.9, s: 0.25, r: 0.25, f: 4000, g: 0.55 },   // piano
    { w: 'sine', w2: 'triangle', a: 0.002, d: 0.4, s: 0.1, r: 0.3, f: 6000, g: 0.5 },      // chromatic perc
    { w: 'square', w2: 'sine', a: 0.01, d: 0.1, s: 0.8, r: 0.08, f: 2200, g: 0.25 },       // organ
    { w: 'sawtooth', w2: 'triangle', a: 0.003, d: 0.6, s: 0.2, r: 0.2, f: 2600, g: 0.35 }, // guitar
    { w: 'triangle', w2: 'square', a: 0.005, d: 0.4, s: 0.6, r: 0.1, f: 900, g: 0.8 },     // bass
    { w: 'sawtooth', w2: 'sawtooth', a: 0.08, d: 0.3, s: 0.8, r: 0.3, f: 2400, g: 0.25 },  // strings
    { w: 'sawtooth', w2: 'triangle', a: 0.06, d: 0.3, s: 0.8, r: 0.35, f: 2000, g: 0.28 }, // ensemble
    { w: 'sawtooth', w2: 'square', a: 0.03, d: 0.2, s: 0.75, r: 0.15, f: 1800, g: 0.3 },   // brass
    { w: 'square', w2: 'triangle', a: 0.03, d: 0.2, s: 0.7, r: 0.12, f: 1600, g: 0.25 },   // reed
    { w: 'sine', w2: 'triangle', a: 0.04, d: 0.2, s: 0.8, r: 0.15, f: 5000, g: 0.45 },     // pipe
    { w: 'square', w2: 'sawtooth', a: 0.005, d: 0.2, s: 0.7, r: 0.1, f: 3000, g: 0.22 },   // synth lead
    { w: 'sawtooth', w2: 'triangle', a: 0.25, d: 0.5, s: 0.7, r: 0.6, f: 1500, g: 0.25 },  // synth pad
    { w: 'sawtooth', w2: 'square', a: 0.05, d: 0.5, s: 0.5, r: 0.4, f: 2500, g: 0.25 },    // synth fx
    { w: 'triangle', w2: 'sawtooth', a: 0.005, d: 0.5, s: 0.3, r: 0.2, f: 3000, g: 0.45 }, // ethnic
    { w: 'triangle', w2: 'sine', a: 0.002, d: 0.2, s: 0.0, r: 0.1, f: 3000, g: 0.5 },      // percussive
    { w: 'sawtooth', w2: 'square', a: 0.02, d: 0.3, s: 0.5, r: 0.2, f: 2000, g: 0.25 },    // sound fx
  ];
  const midiHz = (n) => 440 * Math.pow(2, (n - 69) / 12);

  function chanLevel(c) { const s = chst[c]; return (s.vol / 127) * (s.expr / 127); }
  function killVoice(v, t) {
    if (v.dead) return;
    v.dead = true;
    v.gain.gain.cancelScheduledValues(t);
    v.gain.gain.setTargetAtTime(0, t, 0.01);
    for (const o of v.oscs) { try { o.stop(t + 0.08); } catch (e) { /* ignore */ } }
    setTimeout(() => { try { v.out.disconnect(); } catch (e) { /* ignore */ } }, 400);
  }
  function releaseVoice(v, t) {
    if (v.released || v.dead) return;
    v.released = true;
    const r = v.r;
    v.gain.gain.cancelScheduledValues(t);
    v.gain.gain.setValueAtTime(Math.max(v.gain.gain.value, 0.0001), t);
    v.gain.gain.setTargetAtTime(0, t, r / 3);
    for (const o of v.oscs) { try { o.stop(t + r * 2 + 0.05); } catch (e) { /* ignore */ } }
    v.dead = true;
    setTimeout(() => { try { v.out.disconnect(); } catch (e) { /* ignore */ } }, (t - ctx.currentTime + r * 2 + 0.3) * 1000);
  }
  function pruneVoices(t) {
    for (let i = voices.length - 1; i >= 0; i--) if (voices[i].dead) voices.splice(i, 1);
    while (voices.length >= MAXVOICES) killVoice(voices.shift(), t);
  }
  function panNode(c) {
    const p = ctx.createStereoPanner ? ctx.createStereoPanner() : ctx.createGain();
    if (p.pan) p.pan.value = (chst[c].pan - 64) / 64 * 0.6;
    return p;
  }

  function noteOnMelodic(c, note, vel, t) {
    const s = chst[c], f = FAM[(s.prog >> 3) & 15], hz = midiHz(note);
    const out = panNode(c), gain = ctx.createGain(), filt = ctx.createBiquadFilter();
    filt.type = 'lowpass';
    filt.frequency.value = Math.min(16000, f.f + hz * 2);
    const o1 = ctx.createOscillator(), o2 = ctx.createOscillator(), g2 = ctx.createGain();
    o1.type = f.w; o2.type = f.w2;
    o1.frequency.value = hz; o2.frequency.value = hz * 2;
    o2.detune.value = 4; g2.gain.value = 0.3;
    const bendCents = s.bend * 200;
    o1.detune.value = bendCents; o2.detune.value = bendCents + 4;
    o1.connect(filt); o2.connect(g2); g2.connect(filt); filt.connect(gain); gain.connect(out); out.connect(musOut);
    const peak = f.g * (vel / 127) * chanLevel(c) * 0.5;
    gain.gain.setValueAtTime(0, t);
    gain.gain.linearRampToValueAtTime(peak, t + f.a);
    gain.gain.setTargetAtTime(peak * f.s, t + f.a, f.d / 3);
    o1.start(t); o2.start(t);
    voices.push({ ch: c, note, gain, out, oscs: [o1, o2], r: f.r, base: 0, perc: false });
  }

  function noise() {
    if (noiseBuf) return noiseBuf;
    noiseBuf = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
    const d = noiseBuf.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    return noiseBuf;
  }
  function drum(note, vel, t) {
    const lvl = (vel / 127) * chanLevel(9) * 0.6;
    const gain = ctx.createGain(); gain.connect(musOut);
    const oscs = [];
    const tone = (f0, f1, dur, amp) => {
      const o = ctx.createOscillator(), g = ctx.createGain();
      o.type = 'sine';
      o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur);
      g.gain.setValueAtTime(amp, t); g.gain.exponentialRampToValueAtTime(0.001, t + dur);
      o.connect(g); g.connect(gain); o.start(t); o.stop(t + dur + 0.02); oscs.push(o);
    };
    const hiss = (type, freq, q, dur, amp) => {
      const n = ctx.createBufferSource(), fl = ctx.createBiquadFilter(), g = ctx.createGain();
      n.buffer = noise(); fl.type = type; fl.frequency.value = freq; fl.Q.value = q;
      g.gain.setValueAtTime(amp, t); g.gain.exponentialRampToValueAtTime(0.001, t + dur);
      n.connect(fl); fl.connect(g); g.connect(gain);
      n.start(t, Math.random() * 0.5); n.stop(t + dur + 0.02); oscs.push(n);
    };
    if (note === 35 || note === 36) tone(150, 45, 0.25, 1.0);
    else if (note === 38 || note === 40) { tone(220, 120, 0.08, 0.5); hiss('bandpass', 1800, 0.8, 0.18, 0.8); }
    else if (note === 37 || note === 39) hiss('bandpass', 2500, 1.5, 0.08, 0.7);
    else if (note === 42 || note === 44) hiss('highpass', 8000, 0.7, 0.05, 0.5);
    else if (note === 46) hiss('highpass', 7000, 0.7, 0.25, 0.45);
    else if ([41, 43, 45, 47, 48, 50].includes(note)) { const f = 80 + (note - 41) * 14; tone(f * 1.6, f, 0.3, 0.8); }
    else if ([49, 52, 55, 57].includes(note)) hiss('highpass', 5000, 0.5, 1.2, 0.45);
    else if (note === 51 || note === 53 || note === 59) hiss('bandpass', 6000, 2, 0.5, 0.35);
    else hiss('bandpass', 400 + (note % 24) * 180, 1.2, 0.12, 0.6);
    gain.gain.value = lvl;
    setTimeout(() => { try { gain.disconnect(); } catch (e) { /* ignore */ } }, (t - ctx.currentTime + 1.5) * 1000);
  }

  function noteOff(c, note, t) {
    for (const v of voices) {
      if (v.ch === c && v.note === note && !v.released && !v.dead) {
        if (chst[c].sustain) v.sustained = true; else releaseVoice(v, t);
      }
    }
  }
  function allOff(c, t, hard) {
    for (const v of voices) if (c < 0 || v.ch === c) (hard ? killVoice : releaseVoice)(v, t);
  }
  function midiEvent(st, d1, d2, t) {
    const c = st & 15, hi = st & 0xF0;
    if (st === 0xFF) { allOff(-1, t, true); resetChannels(); return; }
    if (hi === 0x90 && d2 > 0) {
      if (c === 9) { drum(d1, d2, t); return; }
      noteOff(c, d1, t);
      pruneVoices(t);
      noteOnMelodic(c, d1, d2, t);
    } else if (hi === 0x80 || hi === 0x90) {
      if (c !== 9) noteOff(c, d1, t);
    } else if (hi === 0xC0) {
      chst[c].prog = d1;
    } else if (hi === 0xE0) {
      const b = (((d2 << 7) | d1) - 8192) / 8192;
      chst[c].bend = b;
      for (const v of voices) if (v.ch === c && !v.dead) for (const o of v.oscs) if (o.detune) o.detune.setValueAtTime(b * 200, t);
    } else if (hi === 0xB0) {
      const s = chst[c];
      switch (d1) {
        case 7: s.vol = d2; break;
        case 11: s.expr = d2; break;
        case 10: s.pan = d2; break;
        case 64:
          s.sustain = d2 >= 64;
          if (!s.sustain) for (const v of voices) if (v.ch === c && v.sustained) releaseVoice(v, t);
          break;
        case 120: allOff(c, t, true); break;
        case 123: allOff(c, t, false); break;
        case 121: s.vol = 100; s.expr = 127; s.pan = 64; s.bend = 0; s.sustain = false; break;
        default: break;
      }
    }
  }

  let lastPaused = 0, lastVol = -1;
  function pumpMusic(dv) {
    const n = dv.getInt32(MUSQ, true);
    if (!ctx) return;
    const now = dv.getInt32(MUSQ + 4, true), vol = dv.getInt32(MUSQ + 8, true), paused = dv.getInt32(MUSQ + 12, true);
    const t0 = ctx.currentTime;
    if (vol !== lastVol || paused !== lastPaused) {
      musGain.gain.setTargetAtTime(paused ? 0 : (vol / 127) * 0.6, t0, 0.03);
      lastVol = vol; lastPaused = paused;
    }
    for (let i = 0; i < n && i < 8190; i++) {
      const a = MUSQ + 16 + i * 8;
      const ms = dv.getInt32(a + 4, true);
      const t = Math.max(t0, t0 + LATENCY + (ms - now) / 1000);
      midiEvent(dv.getUint8(a), dv.getUint8(a + 1), dv.getUint8(a + 2), t);
    }
  }

  window.HFAudio = {
    attach(exports) { ex = exports; },
    unlock() {
      try {
        if (!ctx) {
          const AC = window.AudioContext || window.webkitAudioContext;
          if (!AC) return;
          ctx = new AC();
          const comp = ctx.createDynamicsCompressor();
          comp.connect(ctx.destination);
          sfxOut = ctx.createGain(); sfxOut.gain.value = 1; sfxOut.connect(comp);
          musGain = ctx.createGain(); musGain.gain.value = 0; musGain.connect(comp);
          musOut = ctx.createGain(); musOut.connect(musGain);
          lastVol = -1;
        }
        if (ctx.state === 'suspended') ctx.resume();
      } catch (e) { ctx = null; }
    },
    pump() {
      if (!ex) return;
      const buf = ex.memory.buffer, dv = new DataView(buf), u8 = new Uint8Array(buf);
      try { pumpSfx(dv, u8); pumpMusic(dv); } finally {
        dv.setInt32(SFXQ, 0, true);
        dv.setInt32(MUSQ, 0, true);
      }
    },
  };
})();
