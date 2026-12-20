// Browser host for the WGSL DOOM engine. All game logic, rendering and mixing run in the compute
// shaders; this file only loads buffers, feeds one input command per tic and shows the result.
const $ = id => document.getElementById(id), status = t => { $("status").textContent = t; };
const VIDOUT = 2048 * 4, AUDOUT = 4000000 * 4, FRAME = 192000, SND = 1260;
let dev, eng, running = false, playing = false, timer = 0;

async function device() {
  if (dev) return dev;
  if (!navigator.gpu) throw Error("This browser has no WebGPU. Use a recent Chrome or Edge, or Safari 26 or newer.");
  const ad = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
  if (!ad) throw Error("WebGPU is on, but no graphics device was found.");
  if (ad.limits.maxStorageBuffersPerShaderStage < 10) throw Error(`This device allows only ${ad.limits.maxStorageBuffersPerShaderStage} storage buffers per shader; the game needs 10.`);
  dev = await ad.requestDevice({ requiredLimits: { maxStorageBuffersPerShaderStage: 10 } });
  dev.lost.then(i => { stop(); dev = eng = null; status("Graphics device lost: " + i.message); });
  return dev;
}
async function get(url, label) {
  const r = await fetch(url); if (!r.ok) throw Error(`${url}: ${r.status}`);
  const total = +r.headers.get("content-length"), rd = r.body.getReader(), parts = []; let n = 0;
  for (;;) { const { done, value } = await rd.read(); if (done) break; parts.push(value); n += value.length; if (label && total) status(`${label} ${Math.round(100 * n / total)}%`); }
  const out = new Uint8Array(n); let o = 0; for (const p of parts) { out.set(p, o); o += p.length; } return out;
}
async function load(game, hash) {
  if (eng?.game === game && eng.hash === hash) return eng;
  await device();
  const meta = await (await fetch(`${game}/meta.json`)).json();
  const wad = await get(`${game}/wad.bin`, "Loading game data"), tables = await get(`${game}/tables.bin`);
  status("Compiling shaders. The first time can take a minute.");
  const U = GPUBufferUsage, usage = U.STORAGE | U.COPY_SRC | U.COPY_DST;
  eng?.bufs.forEach(b => b.destroy());
  const bufs = meta.sizes.map(s => dev.createBuffer({ size: Math.ceil(s / 4) * 4, usage }));
  const pad = d => d.length % 4 ? (() => { const x = new Uint8Array(Math.ceil(d.length / 4) * 4); x.set(d); return x; })() : d;
  const bgl = dev.createBindGroupLayout({ entries: bufs.map((_, i) => ({ binding: i, visibility: GPUShaderStage.COMPUTE, buffer: { type: i === 7 ? "read-only-storage" : "storage" } })) });
  const layout = dev.createPipelineLayout({ bindGroupLayouts: [bgl] });
  const bg = dev.createBindGroup({ layout: bgl, entries: bufs.map((b, i) => ({ binding: i, resource: { buffer: b } })) });
  const mods = {};
  for (const n of ["sim", "post", "render", "ui", "hash"]) {
    const m = mods[n] = dev.createShaderModule({ code: new TextDecoder().decode(await get(`${game}/${n}.wgsl`)) });
    const e = (await m.getCompilationInfo()).messages.filter(x => x.type === "error");
    if (e.length) throw Error(`${n}.wgsl line ${e[0].lineNum}: ${e[0].message}`);
  }
  const pipe = async (m, entryPoint, n) => ({ n, p: await dev.createComputePipelineAsync({ layout, compute: { module: mods[m], entryPoint } }) });
  const [init, ...passes] = await Promise.all([pipe("render", "r_init", 1), pipe("sim", "sim_main", 1),
    ...(hash ? [pipe("hash", "hash_enum", 1), pipe("hash", "hash_main", 5), pipe("hash", "hash_fin", 1)] : []), pipe("post", "post_main", 1),
    pipe("render", "r_bsp", 1), pipe("render", "r_colsA", 40), pipe("render", "r_spans", 25), pipe("render", "r_colsB", 40),
    pipe("ui", "ui_main", 1), pipe("ui", "r_pack", 250), pipe("hash", "tic_end", 1)]);
  const free = Array.from({ length: 4 }, () => dev.createBuffer({ size: 256 + FRAME + SND + 128, usage: U.MAP_READ | U.COPY_DST }));
  return eng = { game, hash, meta, bufs, bg, init, passes, free, wad: pad(wad), tables: pad(tables) };
}
const poke = (name, v) => dev.queue.writeBuffer(eng.bufs[0], eng.meta.ofs[name] * 4, new Int32Array(v));
function dispatch(e, list) { const c = e.beginComputePass(); c.setBindGroup(0, eng.bg); for (const { p, n } of list) { c.setPipeline(p); c.dispatchWorkgroups(n); } c.end(); }
function reset({ demo, skill = 2, ep = 1, map = 1 }) {
  const e = dev.createCommandEncoder(); eng.bufs.forEach((b, i) => { if (i !== 5 && i !== 7) e.clearBuffer(b); }); dev.queue.submit([e.finish()]);
  dev.queue.writeBuffer(eng.bufs[5], 0, eng.tables); dev.queue.writeBuffer(eng.bufs[7], 0, eng.wad);
  const d = demo ? eng.meta.demos[demo - 1] : [0, 0];
  poke("gamemode", [eng.meta.gamemode, eng.meta.gameversion, ...d, 0, demo ? 9 : 10, 0, 0, demo ? 0 : 1, skill, ep, map, 0, 0, 0, 0]);
  poke("gameaction", [demo ? 3 : 2]); poke("opt_audio", [1, 1]);
  const e2 = dev.createCommandEncoder(); dispatch(e2, [eng.init]); dev.queue.submit([e2.finish()]);
}
// One tic: submit all passes, then read head, hash line, frame and sound back.
async function tic(cmd) {
  const E = eng, rb = E.free.pop(); if (!rb) return null;
  poke("nhash", [0, 0]); poke("in_fwd", cmd);
  const e = dev.createCommandEncoder(); dispatch(e, E.passes);
  e.copyBufferToBuffer(E.bufs[0], 0, rb, 0, 256); e.copyBufferToBuffer(E.bufs[8], VIDOUT, rb, 256, FRAME);
  e.copyBufferToBuffer(E.bufs[8], AUDOUT, rb, 256 + FRAME, SND); e.copyBufferToBuffer(E.bufs[8], 64, rb, 256 + FRAME + SND, 64);
  dev.queue.submit([e.finish()]);
  await rb.mapAsync(GPUMapMode.READ);
  const b = rb.getMappedRange().slice(0); rb.unmap(); E.free.push(rb);
  const h = new Int32Array(b, 0, 64), o = E.meta.ofs;
  return { b, hash: new Uint32Array(b, 256 + FRAME + SND, 16), err: h[o.err], errarg: h[o.errarg], done: h[o.done], state: h[o.gamestate], frame: h[o.nframes] > 0, tic: h[o.gametic] };
}

const cx = $("c").getContext("2d"), img = cx.createImageData(320, 200);
function show(r) {
  const s = new Uint8Array(r.b, 256, FRAME), d = img.data;
  for (let i = 0, j = 0; i < FRAME; i += 3, j += 4) { d[j] = s[i]; d[j + 1] = s[i + 1]; d[j + 2] = s[i + 2]; d[j + 3] = 255; }
  cx.putImageData(img, 0, 0);
}
// ---- sound: 315 stereo samples per tic at 11025 Hz, resampled in a worklet
let ac, node;
async function sound() {
  if (ac) return ac.resume();
  ac = new AudioContext();
  const src = `registerProcessor("q",class extends AudioWorkletProcessor{constructor(){super();this.q=[];this.p=0;this.on=false;this.port.onmessage=e=>{this.q.push(e.data);if(this.q.length>8)this.q.splice(0,this.q.length-4)}}
process(_,o){const[l,r]=o[0],s=11025/sampleRate;if(!this.on&&this.q.length>=3)this.on=true;for(let i=0;i<l.length&&this.on;i++){if(!this.q.length){this.on=false;break}const k=this.p|0;l[i]=this.q[0][k*2]/32768;r[i]=this.q[0][k*2+1]/32768;this.p+=s;if(this.p>=315){this.p-=315;this.q.shift()}}return true}})`;
  await ac.audioWorklet.addModule("data:text/javascript," + encodeURIComponent(src)); // a blob URL is refused when the page is opened as a file
  node = new AudioWorkletNode(ac, "q", { outputChannelCount: [2] }); node.connect(ac.destination);
}
// ---- input
const key = {}, pad = { x: 0, y: 0 }; let mouse = 0, fire = false, use = false, weapon = 0, turnheld = 0, pausekey = false;
function command() {
  const run = key.ShiftLeft || key.ShiftRight ? 1 : 0, L = key.ArrowLeft, R = key.ArrowRight;
  let f = 0, s = 0, t = 0, b = 0;
  turnheld = L || R ? turnheld + 1 : 0;
  const sp = turnheld < 6 ? 320 : [640, 1280][run];
  if (L) t += sp; if (R) t -= sp;
  if (key.KeyW || key.ArrowUp) f += [25, 50][run]; if (key.KeyS || key.ArrowDown) f -= [25, 50][run];
  if (key.KeyD) s += [24, 40][run]; if (key.KeyA) s -= [24, 40][run];
  f += Math.round(pad.y * 50); s += Math.round(pad.x * 40); f = Math.max(-50, Math.min(50, f)); s = Math.max(-50, Math.min(50, s));
  t -= Math.round(mouse); mouse = 0; t = (t << 16) >> 16;
  if (fire || key.ControlLeft || key.ControlRight) b |= 1;
  if (use || key.KeyE || key.Space) b |= 2;
  if (weapon) { b |= 4 | (weapon - 1) << 3; weapon = 0; }
  return [f, s, t, b];
}
addEventListener("keydown", e => { if (!playing) return; if (!e.metaKey) e.preventDefault(); if (e.repeat) return; key[e.code] = true;
  if (/^Digit[1-7]$/.test(e.code)) weapon = +e.code[5]; if (e.code === "KeyP" || e.code === "Escape") pause(); });
addEventListener("keyup", e => { key[e.code] = false; });
addEventListener("blur", () => { for (const k in key) key[k] = false; fire = use = false; });
$("c").addEventListener("mousedown", e => { if (!playing || document.body.classList.contains("t")) return; if (document.pointerLockElement) { if (e.button === 0) fire = true; } else $("c").requestPointerLock?.(); });
addEventListener("mouseup", () => { if (!document.body.classList.contains("t")) fire = false; });
addEventListener("mousemove", e => { if (document.pointerLockElement) mouse += e.movementX * 24; });
document.addEventListener("pointerlockchange", () => { if (!document.pointerLockElement && playing && !document.body.classList.contains("t")) pause(); });
addEventListener("touchstart", () => document.body.classList.add("t"), { once: true });
const drag = (el, move, end) => { let id = null, x, y; el.addEventListener("pointerdown", e => { id = e.pointerId; x = e.clientX; y = e.clientY; el.setPointerCapture(id); });
  el.addEventListener("pointermove", e => { if (e.pointerId === id) { const r = move(e.clientX - x, e.clientY - y); if (r) { x = e.clientX; y = e.clientY; } } });
  for (const n of ["pointerup", "pointercancel"]) el.addEventListener(n, e => { if (e.pointerId === id) { id = null; end(); } }); };
const cl = v => Math.max(-1, Math.min(1, v));
drag($("pad"), (dx, dy) => { pad.x = Math.abs(dx) < 12 ? 0 : cl(dx / 60); pad.y = Math.abs(dy) < 12 ? 0 : cl(-dy / 60); }, () => { pad.x = pad.y = 0; });
drag($("look"), dx => { mouse += dx * 70; return true; }, () => {});
const hold = (id, f) => { $(id).addEventListener("pointerdown", e => { e.preventDefault(); f(true); }); for (const n of ["pointerup", "pointercancel", "pointerleave"]) $(id).addEventListener(n, () => f(false)); };
hold("fire", v => fire = v); hold("use", v => use = v);
let gun = 2; $("wpn").addEventListener("click", () => { gun = gun % 7 + 1; weapon = gun; }); $("esc").addEventListener("click", () => pause());

// ---- loop
function pause() { if (!playing) return; playing = false; $("menu").hidden = false; $("start").textContent = "Continue"; status("Paused. Changing the map or skill starts a new game."); document.exitPointerLock?.(); }
function stop() { running = playing = false; $("menu").hidden = false; $("start").textContent = "Play"; }
let next = 0, shown = -1;
function loop(now) {
  if (!playing) return;
  requestAnimationFrame(loop);
  if (now - next > 200) next = now;
  while (next <= now && eng.free.length) {
    next += 1000 / 35;
    tic(command()).then(r => {
      if (!r || !running) return;
      if (r.err) { stop(); status(`The engine stopped with error ${r.err} (${r.errarg}).`); return; }
      if (r.tic < shown) return; shown = r.tic;
      $("note").textContent = r.state === 1 ? "Level complete. Press Use or Fire to continue." : r.state === 2 ? "Episode complete. Open the menu to pick another map." : "";
      if (r.frame) { show(r); node?.port.postMessage(new Int16Array(r.b.slice(256 + FRAME, 256 + FRAME + SND))); }
    }).catch(e => { stop(); status(e.message); });
  }
}
function maps() { const two = $("game").value === "freedoom2", m = $("map"); m.replaceChildren();
  for (let e = 1; e <= (two ? 1 : 4); e++) for (let i = 1; i <= (two ? 32 : 9); i++) m.add(new Option(two ? `MAP${String(i).padStart(2, "0")}` : `E${e}M${i}`, `${e},${i}`)); }
for (const id of ["game", "map", "skill"]) $(id).addEventListener("change", () => { if (id === "game") maps(); running = false; $("start").textContent = "Play"; status(""); });
maps();
$("start").addEventListener("click", async () => {
  $("start").disabled = true;
  try {
    await sound().catch(() => {});
    if (!running) { await load($("game").value, false); const [ep, map] = $("map").value.split(",").map(Number); reset({ skill: +$("skill").value, ep, map }); shown = -1; running = true; }
    status(""); $("menu").hidden = true; $("stage").classList.add("on"); playing = true; next = performance.now(); mouse = 0;
    if (!document.body.classList.contains("t")) $("c").requestPointerLock?.()?.catch?.(() => {});
    requestAnimationFrame(loop);
  } catch (e) { stop(); status(e.message); }
  $("start").disabled = false;
});
// ?embed: inside the article. The selection is hidden, so "Play" starts the first level at normal skill.
if (new URLSearchParams(location.search).has("embed")) {
  document.body.classList.add("e"); $("start").textContent = "Play the first level"; status("Loads 33 MB, then prepares the shaders for your graphics card. That can take a minute.");
  if (!navigator.gpu) { $("start").hidden = true; status("This game needs WebGPU, and this browser doesn't have it. Use a recent Chrome or Edge, or Safari 26 or newer."); }
  if (location.protocol === "file:") { $("start").hidden = true; status("The game only runs on the website, not in this offline copy."); }
  new IntersectionObserver(([x]) => { if (!x.isIntersecting) pause(); }).observe($("stage")); // scrolled away: pause
}
// Test hook: plays a built-in demo and returns its hash lines.
window.testDemo = async (game, demo, max) => { await load(game, true); reset({ demo }); const out = [];
  while (out.length < max) { const r = await tic([0, 0, 0, 0]); if (r.err) throw Error("engine error " + r.err); if (r.done) break; const l = r.hash, x = v => v.toString(16).padStart(8, "0");
    out.push(`${l[0]} E${l[1]}M${l[2]} ${l[3]} R=${l[4].toString(16).padStart(2, "0")} P=${x(l[6])} M=${x(l[7])} S=${x(l[8])} L=${x(l[9])} T=${x(l[10])} ALL=${x(l[11])}`); if (r.frame) show(r); }
  return out; };
