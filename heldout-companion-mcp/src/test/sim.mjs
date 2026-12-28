// Test host: runs the engine with a simulated clock through frame(), like the page does, and gives orders as the
// MCP tools would. Used by the companion tests (the "Claude" play-through and the autopilot runs).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
export const WORDS = ['red key', 'blue key', 'yellow key', 'health', 'armor', 'ammo', 'weapon', 'monster', 'secret', 'exit', 'secret exit'];
const GOALS = ['go', 'clear', 'health', 'armor', 'ammo', 'weapon', 'finish', 'hold'];
const TOOLS = { doom_look: 1, doom_guide: 2, doom_move: 3, doom_play: 4, doom_speed: 5, doom_stop: 6 };

export function iwad(n) {
  const env = process.env[`IWAD${n}`];
  return env || path.join(process.env.HOME, 'spec', 'iwads', `freedoom${n}.wad`);
}

export class Sim {
  constructor({ wad = iwad(1), args = ['-warp', '1', '1', '-skill', '3'], wasm = path.join(here, '..', 'build', 'engine.wasm') } = {}) {
    this.wadPath = wad; this.args = args; this.wasmPath = wasm; this.now = 1000; this.dead = null;
  }
  async start() {
    const dec = new TextDecoder('latin1');
    const env = {
      log: () => {}, fatal: (p, n) => { this.dead = dec.decode(new Uint8Array(this.mem.buffer, p, n)); },
      screenshot: () => {}, timedemo: () => {}, write_demo: () => {}, save_write: () => {}, save_read: () => -1, config_write: () => {},
    };
    const m = await WebAssembly.instantiate(fs.readFileSync(this.wasmPath), { env });
    this.ex = m.instance.exports; this.mem = this.ex.memory;
    const wad = fs.readFileSync(this.wadPath);
    const p = this.ex.wad_alloc(wad.length);
    new Uint8Array(this.mem.buffer, p, wad.length).set(wad);
    this.ex.wad_add(p, wad.length, 1, 0);
    const enc = new TextEncoder();
    let ab = this.ex.args_buf(), len = 0;
    for (const w of ['kestrel', ...this.args]) {
      const b = enc.encode(w); new Uint8Array(this.mem.buffer, ab + len, b.length).set(b); len += b.length;
      new Uint8Array(this.mem.buffer)[ab + len] = 0; len++;
    }
    this.guard(() => this.ex.start(len));
    this.ex.set_focus(1);
    this.frames(10);
    return this;
  }
  guard(f) {
    try { return f(); } catch (e) {
      if (this.ex.quit_flag.value) { this.dead = this.dead || 'quit'; return 'quit'; }
      if (this.ex.fatal_flag.value) { this.dead = this.dead || 'fatal'; return 'fatal'; }
      throw e;
    }
  }
  frames(n = 1) { for (let i = 0; i < n && !this.dead; i++) { this.now += 1000 / 35; this.guard(() => this.ex.frame(this.now)); } }
  i32(a) { return new DataView(this.mem.buffer).getInt32(a, true); }
  get gametic() { return this.ex.gametic.value; }
  marshal(tool, a = {}) {
    const ex = this.ex, mem = this.mem;
    const o = new Int32Array(mem.buffer, ex.order_buf(), 64);
    o.fill(0); new Uint8Array(mem.buffer, ex.order_buf() + 64, 256).fill(0);
    o[0] = TOOLS[tool];
    const milli = (v) => (v === undefined || v === null ? -1 : Math.round(Math.max(0, Math.min(1, v)) * 1e6));
    const putTarget = (t) => { if (typeof t === 'number') { o[2] = 1; o[3] = t; } else if (WORDS.includes(t)) o[2] = 2 + WORDS.indexOf(t); };
    if (tool === 'doom_look') o[1] = a.picture === false ? 0 : 1;
    if (tool === 'doom_guide') {
      if (a.target === 'off' || a.target === undefined) o[1] = 1; else putTarget(a.target);
      o[4] = a.outline_attackers ? 1 : 0;
      const ol = (a.outline || []).slice(0, 8); o[5] = ol.length; ol.forEach((n, i) => { o[6 + i] = n; });
      const h = new TextEncoder().encode(String(a.hint || '')).slice(0, 255); new Uint8Array(mem.buffer, ex.order_buf() + 64, h.length).set(h);
    }
    if (tool === 'doom_move') {
      const mv = a.moves || []; o[1] = mv.length; o[2] = milli(a.speed_after);
      const names = ['forward', 'backward', 'strafe_left', 'strafe_right', 'turn_left', 'turn_right', 'run', 'fire', 'use'];
      mv.slice(0, 12).forEach((m, i) => {
        let c = 0; names.forEach((nm, b) => { if (m[nm]) c |= 1 << b; });
        if (typeof m.turn === 'number') c |= 512;
        o[4 + i * 4] = m.tics | 0; o[5 + i * 4] = c; o[6 + i * 4] = Math.round((m.turn || 0) * 1000); o[7 + i * 4] = m.weapon | 0;
      });
    }
    if (tool === 'doom_play') { o[1] = GOALS.indexOf(a.goal) + 1; putTarget(a.target); o[4] = a.tics | 0; o[5] = milli(a.speed_after); }
    if (tool === 'doom_speed') o[1] = milli(a.speed);
  }
  text(p, n) { return new TextDecoder('latin1').decode(new Uint8Array(this.mem.buffer, p, n)); }
  // gives an order and runs the game until its answer is there; returns {text, isError, report}
  order(tool, args = {}, maxFrames = 2000) {
    this.marshal(tool, args);
    const r = this.guard(() => this.ex.order_begin());
    if (this.dead) return { text: this.dead, isError: true };
    if (r !== 1) {
      const text = this.text(this.ex.answer_now_ptr(), this.ex.answer_now_len.value);
      return this.parse(text, !!this.ex.answer_now_err.value);
    }
    for (let i = 0; i < maxFrames && !this.dead; i++) {
      this.frames(1);
      if (this.ex.order_done()) return this.parse(this.text(this.ex.answer_run_ptr(), this.ex.answer_run_len.value), false);
    }
    return { text: this.dead || 'no answer', isError: true };
  }
  parse(text, isError) { let report = null; try { report = JSON.parse(text); } catch (e) { /* plain sentence */ } return { text, isError, report }; }
  look() { return this.order('doom_look', { picture: false }).report; }
  shot(file) {
    const rgba = new Uint8Array(this.mem.buffer, this.ex.rgba_ptr(), 320 * 200 * 4);
    const out = Buffer.alloc(320 * 200 * 3);
    for (let i = 0, j = 0; i < 64000; i++) { out[j++] = rgba[i * 4]; out[j++] = rgba[i * 4 + 1]; out[j++] = rgba[i * 4 + 2]; }
    fs.writeFileSync(file, Buffer.concat([Buffer.from('P6\n320 200\n255\n'), out]));
  }
}
