'use strict';
// The WebGPU side of the page: buffers, pipelines, rounds of dispatches, reading back. No rule of the game is in here; see wgsl/.
// simb and simc have the rarer tasks; sima then goes on, so that most tics need only one round
const TIC = ['input', 'load', 'sima', 'simb', 'simc', 'sima', 'uitic', 'hash', 'mix', 'tail'];
// the drawing steps with their places in the indirect buffer (see gate.wgsl)
const DRAW = [['keep', 0], ['vis', 1], ['known', 2], ['prep', 3], ['world', 4], ['lines', 5], ['sprites', 6], ['hud', 7], ['seen', 11], ['amap', 8], ['ui', 9], ['final', 10]];
const FATALS = { 1: 'this file has no MAP01 and no E1M1', 2: 'the map is not in the game file', 3: 'a line without a front side', 4: 'too many objects', 5: 'endless chain of states', 6: 'too many neighbors of a sector', 10: 'a monster without a target wants to walk', 11: 'unknown item', 12: 'unknown sector special', 20: "the recording isn't of version 109", 21: 'unknown thing in the map', 23: 'a player has no start in this map' };
const AUDW = 64 * 315, HEAD = 1024, BACKW = HEAD + AUDW + L.RINGN * 16, PIXW = 640 * 400;
const hex = (v, n) => (v >>> 0).toString(16).padStart(n, '0');

function findLump(w, name) {
  const dv = new DataView(w.buffer, w.byteOffset, w.byteLength), n = dv.getInt32(4, true), d = dv.getInt32(8, true), want = name.toUpperCase();
  for (let i = n - 1; i >= 0; i--) {
    const p = d + i * 16; let s = ''; for (let k = 0; k < 8 && w[p + 8 + k]; k++) s += String.fromCharCode(w[p + 8 + k]);
    if (s.toUpperCase() === want) return [dv.getInt32(p, true), dv.getInt32(p + 4, true)];
  }
  return null;
}

class Host {
  static async adapter() {
    if (!navigator.gpu) throw new Error(isSecureContext === false ? 'WebGPU is only available on pages loaded by https (or from this computer). Please open the page by https.' : 'This browser has no WebGPU. Please use a current Chrome, Edge, Safari or Firefox, with hardware acceleration turned on.');
    const ad = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
    if (!ad) throw new Error('The browser knows WebGPU, but found no graphics card it can use. Please check that hardware acceleration is turned on and that the graphics driver is up to date.');
    return ad;
  }
  // wad: bytes of the game file, with the bytes of a recording behind it if there is one
  async start(wad, progress) {
    const t0 = performance.now(); this.times = {};
    const ad = await Host.adapter(); const dev = this.dev = await ad.requestDevice();   // the default limits are enough
    this.lost = null; dev.lost.then(i => { this.lost = 'The connection to the graphics card was lost: ' + (i.message || i.reason); });
    this.errors = []; dev.onuncapturederror = e => { this.errors.push(e.error.message); console.error(e.error.message); };
    const S = GPUBufferUsage.STORAGE, D = GPUBufferUsage.COPY_DST, C = GPUBufferUsage.COPY_SRC;
    const buf = (size, usage) => dev.createBuffer({ size, usage });
    this.state = buf(L.STATEINTS * 4, S | D | C); const wb = buf((wad.length + 3) & ~3, S | D); this.ind = buf(256, S | D | GPUBufferUsage.INDIRECT);
    this.pic = buf(L.PICWORDS * 4, S | D | C); const atlas = buf(L.ATLASWORDS * 4, S | D);
    const even = wad.length & ~3; dev.queue.writeBuffer(wb, 0, wad, 0, even); if (even < wad.length) { const r = new Uint8Array(4); r.set(wad.subarray(even)); dev.queue.writeBuffer(wb, even, r); }
    dev.queue.writeBuffer(this.state, 16384 * 4, Uint8Array.from(atob(TABLES64), c => c.charCodeAt(0)));
    const ent = (binding, type) => ({ binding, visibility: GPUShaderStage.COMPUTE, buffer: { type } });
    const l0 = dev.createBindGroupLayout({ entries: [ent(0, 'storage'), ent(1, 'read-only-storage'), ent(2, 'storage'), ent(3, 'storage')] }), l1 = dev.createBindGroupLayout({ entries: [ent(0, 'storage')] });
    const group = (layout, b) => dev.createBindGroup({ layout, entries: b.map((buffer, binding) => ({ binding, resource: { buffer } })) });
    this.bind = group(l0, [this.state, wb, this.pic, atlas]); this.args = group(l1, [this.ind]);
    const p0 = dev.createPipelineLayout({ bindGroupLayouts: [l0] }), p1 = dev.createPipelineLayout({ bindGroupLayouts: [l0, l1] });
    this.p = {}; let done = 0; const names = Object.keys(WGSL);
    await Promise.all(names.map(async n => {
      const module = dev.createShaderModule({ label: n, code: WGSL[n] });
      try { this.p[n] = await dev.createComputePipelineAsync({ label: n, layout: n === 'gate' ? p1 : p0, compute: { module, entryPoint: 'main' } }); }
      catch (e) { const i = await module.getCompilationInfo(); throw new Error('shader ' + n + ': ' + (i.messages.filter(m => m.type === 'error').map(m => m.lineNum + ': ' + m.message).join('; ') || e.message)); }
      this.times[n] = Math.round(performance.now() - t0); progress(++done / names.length);
    }));
    this.free = []; this.inflight = 0;
    this.once('init', 1, 20);
    for (let i = 0; i < 40; i++) { this.poke(L.U_ATBASE, i * 256); if (i === 0) this.once('atlas', 1, 1); this.once('atlas', 256, 1); }
    await dev.queue.onSubmittedWorkDone();
  }
  once(n, groups, times) {
    const e = this.dev.createCommandEncoder(), c = e.beginComputePass(); c.setBindGroup(0, this.bind); c.setPipeline(this.p[n]);
    for (let i = 0; i < times; i++) c.dispatchWorkgroups(groups); c.end(); this.dev.queue.submit([e.finish()]);
  }
  poke(at, v) { this.dev.queue.writeBuffer(this.state, at * 4, new Int32Array([v])); }
  write(at, a) { this.dev.queue.writeBuffer(this.state, at * 4, a); }
  // n rounds of the game, one picture, and the head of the state, the sound ring and the check lines read back
  frame(n, draw, canvas) {
    const e = this.dev.createCommandEncoder(); const c = e.beginComputePass(); c.setBindGroup(0, this.bind);
    for (let k = 0; k < n; k++) for (const t of TIC) { c.setPipeline(this.p[t]); c.dispatchWorkgroups(t === 'mix' ? 5 : 1); }
    if (draw) { c.setBindGroup(1, this.args); c.setPipeline(this.p.gate); c.dispatchWorkgroups(1); for (const [d, at] of DRAW) { c.setPipeline(this.p[d]); c.dispatchWorkgroupsIndirect(this.ind, at * 12); } }
    c.end();
    const flat = canvas && !canvas.getCurrentTexture;     // a 2D canvas: the picture comes back with the rest
    if (canvas && !flat) e.copyBufferToTexture({ buffer: this.pic, offset: L.OUTP * 4, bytesPerRow: 2560 }, { texture: canvas.getCurrentTexture() }, [640, 400]);
    const size = (BACKW + (flat ? PIXW : 0)) * 4, pool = flat ? (this.freeP = this.freeP || []) : this.free;
    const b = pool.pop() || this.dev.createBuffer({ size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    if (flat) e.copyBufferToBuffer(this.pic, L.OUTP * 4, b, BACKW * 4, PIXW * 4);
    e.copyBufferToBuffer(this.state, 0, b, 0, HEAD * 4); e.copyBufferToBuffer(this.pic, L.AUDR * 4, b, HEAD * 4, AUDW * 4); e.copyBufferToBuffer(this.state, L.RING * 4, b, (HEAD + AUDW) * 4, L.RINGN * 64);
    this.dev.queue.submit([e.finish()]); this.inflight++;
    return b.mapAsync(GPUMapMode.READ).then(() => { const v = new Int32Array(b.getMappedRange().slice(0)); b.unmap(); pool.push(b); this.inflight--; return { g: v.subarray(0, HEAD), audio: v.subarray(HEAD, HEAD + AUDW), ring: v.subarray(HEAD + AUDW, BACKW), pix: flat ? new Uint8ClampedArray(v.buffer, BACKW * 4, PIXW * 4) : null }; });
  }
  async read(at, n) {
    const b = this.dev.createBuffer({ size: n * 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }), e = this.dev.createCommandEncoder();
    e.copyBufferToBuffer(this.state, at * 4, b, 0, n * 4); this.dev.queue.submit([e.finish()]); await b.mapAsync(GPUMapMode.READ);
    const v = new Int32Array(b.getMappedRange().slice(0)); b.destroy(); return v;
  }
}
// the check line of chapter 14 from its numbers
function checkLine(r) { return r[0] + ' E' + r[1] + 'M' + r[2] + ' ' + r[3] + ' R=' + hex(r[4], 2) + ['P', 'M', 'S', 'L', 'T', 'K', 'ALL'].map((n, i) => ' ' + n + '=' + hex(r[5 + i], 8)).join(''); }
