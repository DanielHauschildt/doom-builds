"use strict";
// Thin host around the WGSL engine: buffers, pipelines, dispatches. No game rules here.
const OWORDS = 64 + 65536 + 4 * 1024 * 1024;
class Engine {
  static async create(wad, say = () => {}) {
    if (!navigator.gpu) throw new Error('This browser has no WebGPU. Please use a current Chrome, Edge, Safari or Firefox.');
    const ad = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
    if (!ad) throw new Error('WebGPU is there, but it offers no graphics adapter on this computer.');
    const e = new Engine(); e.L = LAYOUT;
    // everything below fits the default limits for the Freedoom files; a bigger game file asks for more, if there is more
    const need = Math.max(LAYOUT.G, LAYOUT.R, OWORDS * 4, wad.byteLength + (4 << 20)), lim = {};
    if (need > 134217728) { if (need > ad.limits.maxStorageBufferBindingSize) throw new Error('This game file is too big for this graphics device.'); lim.maxStorageBufferBindingSize = need; }
    if (need > 268435456) lim.maxBufferSize = need;
    const d = e.dev = await ad.requestDevice({ requiredLimits: lim });
    e.errors = []; d.onuncapturederror = v => { e.errors.push(v.error.message); console.error(v.error.message); };
    d.lost.then(i => { e.lost = i.message || 'lost'; });
    const U = GPUBufferUsage, sto = U.STORAGE | U.COPY_DST | U.COPY_SRC, mk = n => d.createBuffer({ size: (n + 3) & ~3, usage: sto });
    const tab = Uint8Array.from(atob(TABLES64), c => c.charCodeAt(0));
    e.wadlen = (wad.byteLength + 3) & ~3; e.extra = 4 << 20; // room behind the game file: 2 MB for a saved game, 2 MB for a recording
    e.g = mk(LAYOUT.G); e.p = mk(LAYOUT.P); e.o = mk(OWORDS * 4); e.r = mk(LAYOUT.R); e.t = mk(tab.length); e.w = mk(e.wadlen + e.extra);
    const w = new Uint8Array(e.wadlen); w.set(wad);
    d.queue.writeBuffer(e.w, 0, w); d.queue.writeBuffer(e.t, 0, tab);
    const bufs = [e.g, e.w, e.t, e.p, e.o, e.r], ro = [0, 1, 1, 1, 0, 0];
    const bgl = d.createBindGroupLayout({ entries: bufs.map((_, i) => ({ binding: i, visibility: GPUShaderStage.COMPUTE, buffer: { type: ro[i] ? 'read-only-storage' : 'storage' } })) });
    e.bind = d.createBindGroup({ layout: bgl, entries: bufs.map((buffer, i) => ({ binding: i, resource: { buffer } })) });
    const layout = d.createPipelineLayout({ bindGroupLayouts: [bgl] });
    e.pipes = {}; e.times = {}; let left = Object.keys(SHADERS).length; say(`Preparing ${left} shaders …`);
    await Promise.all(Object.entries(SHADERS).map(async ([n, code]) => {
      const t0 = performance.now(), module = d.createShaderModule({ code, label: n });
      const info = await module.getCompilationInfo(), bad = info.messages.filter(m => m.type === 'error');
      if (bad.length) throw new Error(`shader ${n}, line ${bad[0].lineNum}: ${bad[0].message}`);
      e.pipes[n] = await d.createComputePipelineAsync({ layout, compute: { module, entryPoint: 'main' }, label: n });
      e.times[n] = Math.round(performance.now() - t0); say(`Preparing ${--left} shaders …`);
    }));
    return e;
  }
  params(p) { this.dev.queue.writeBuffer(this.p, 0, p); }
  record(enc, kernels, n = 1) {
    const c = enc.beginComputePass(); c.setBindGroup(0, this.bind);
    for (let i = 0; i < n; i++) for (const k of kernels) { c.setPipeline(this.pipes[k]); const s = GROUPS[k]; s ? c.dispatchWorkgroups(s[0], s[1] || 1) : c.dispatchWorkgroups(1); }
    c.end();
  }
  run(kernels, n = 1) { const enc = this.dev.createCommandEncoder(); this.record(enc, kernels, n); this.dev.queue.submit([enc.finish()]); }
  async read(buf, off, words) {
    const b = this.dev.createBuffer({ size: words * 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    const enc = this.dev.createCommandEncoder(); enc.copyBufferToBuffer(buf, off * 4, b, 0, words * 4); this.dev.queue.submit([enc.finish()]);
    await b.mapAsync(GPUMapMode.READ); const r = new Uint32Array(b.getMappedRange().slice(0)); b.destroy(); return r;
  }
}
const GROUPS = { texcols: [128], texcomp: [128], cols: [40], mask: [40], uicols: [40], rows: [25], finish: [25], mix: [5] };
const TIC = ['game', 'save', 'load', 'unsave', 'play', 'game', 'hash', 'game'];
const TICSND = ['game', 'save', 'load', 'texcomp', 'unsave', 'play', 'game', 'snd', 'game', 'hash', 'game'];
const PICTURE = ['snd', 'mix', 'front', 'cols', 'rows', 'mask', 'fuzz', 'mask', 'ui', 'uicols', 'finish', 'drawend'];
