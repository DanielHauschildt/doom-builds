// Page + every-tool test. Usage: node test/page.test.mjs [distdir]
// Real Chrome (headless, DevTools over fd 3/4) shows the real page from dist/ inside a sandboxed iframe of a
// stand-in host. The real Worker module of dist/ (in Node, with stand-ins for ASSETS and the Durable Object
// namespace only) answers the page's doom_sync calls and WAD request, and Claude's tool calls. Runs twice:
// once with focus emulation and a click on the picture, once without focus from the start.
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync, existsSync, rmSync } from "node:fs";
import { tmpdir, homedir } from "node:os";
import { join, dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gzipSync } from "node:zlib";

const T0 = Date.now();
const log = (...a) => console.log(`[${((Date.now() - T0) / 1000).toFixed(1).padStart(5)}s]`, ...a);
const distDir = resolve(process.argv[2] ?? join(dirname(fileURLToPath(import.meta.url)), "../dist"));
const tmp = mkdtempSync(join(tmpdir(), "doom-page-"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const chromes = [];
function killAll() { for (const c of chromes) { try { process.kill(-c.pid, "SIGKILL"); } catch {} try { c.kill("SIGKILL"); } catch {} } }
const watchdog = setTimeout(() => { console.error("FAIL: test took longer than 280 s"); killAll(); process.exit(1); }, 280000);
process.on("exit", killAll);

// ---------------------------------------------------------------- the Worker module of dist/ with stand-ins
const W = await import(pathToFileURL(join(distDir, "worker.mjs")).href);
const worker = W.default;
const ORIGIN = "https://doom-test.example.workers.dev", SECRET = "s3cr3tK3y", BASE = `${ORIGIN}/${SECRET}`;
const WAD_URL = `${BASE}/freedoom1.wad.gz`;

const iwad = [process.env.IWAD1, join(homedir(), "spec/iwads/freedoom1.wad")].find((p) => p && existsSync(p));
assert.ok(iwad, "no IWAD: set IWAD1 or put freedoom1.wad into ~/spec/iwads/");
const wadGz = gzipSync(readFileSync(iwad), { level: 6 });
log(`IWAD ${iwad} -> ${wadGz.length} bytes gzipped`);

function memoryStorage() {
  const m = new Map(); let alarm = null;
  return { async get(k) { return m.has(k) ? structuredClone(m.get(k)) : undefined; }, async put(k, v) { m.set(k, structuredClone(v)); },
    async delete(k) { return m.delete(k); }, async deleteAll() { m.clear(); },
    async setAlarm(t) { alarm = t; }, async getAlarm() { return alarm; }, async deleteAlarm() { alarm = null; } };
}
function makeEnv() {
  const instances = new Map();
  const env = {
    SECRET,
    ASSETS: { async fetch(req) {
      const p = new URL(req.url).pathname;
      if (p === "/freedoom1.wad.gz") return new Response(wadGz, { headers: { "Content-Type": "application/gzip", "Content-Length": String(wadGz.length) } });
      const f = join(distDir, "assets", p.slice(1));
      if (/^\/[\w.-]+$/.test(p) && existsSync(f)) return new Response(readFileSync(f), { headers: { "Content-Type": "application/x-unknown" } });
      return new Response("nope", { status: 404 });
    } },
    SESSIONS: {
      idFromName: (name) => ({ name }),
      get(id) {
        if (!instances.has(id.name)) { const storage = memoryStorage(); instances.set(id.name, new W.DoomSession({ storage }, env)); }
        const obj = instances.get(id.name);
        return { fetch: (url, init) => obj.fetch(new Request(url, init)) };
      },
    },
  };
  return env;
}

// ---------------------------------------------------------------- Claude's side: MCP through the Worker
let rpcId = 0;
const mcpRaw = (env, method, params) => worker.fetch(new Request(`${BASE}/mcp`, { method: "POST",
  body: JSON.stringify({ jsonrpc: "2.0", id: ++rpcId, method, params }) }), env, {});
async function rpc(env, method, params) {
  const r = await mcpRaw(env, method, params);
  assert.equal(r.status, 200); return r.json();
}
async function tool(env, name, args) {
  const j = await rpc(env, "tools/call", { name, arguments: args });
  assert.ok(j.result, `${name}: ${JSON.stringify(j).slice(0, 300)}`);
  return j.result;
}
const textOf = (r) => r.content.filter((c) => c.type === "text").map((c) => c.text).join("\n");
const imageOf = (r) => r.content.find((c) => c.type === "image");
function reportOf(r) {
  const t = textOf(r);
  try { return JSON.parse(t); } catch {}
  const m = t.match(/\{[\s\S]*\}/);
  if (m) try { return JSON.parse(m[0]); } catch {}
  return null;
}
function checkPng(img, what) {
  assert.ok(img && img.mimeType === "image/png", `${what}: no PNG image part`);
  const b = Buffer.from(img.data, "base64");
  assert.equal(b.subarray(1, 4).toString(), "PNG", `${what}: not a PNG`);
  assert.ok(b.length > 3000, `${what}: PNG suspiciously small (${b.length})`);
  return { w: b.readUInt32BE(16), h: b.readUInt32BE(20), bytes: b.length };
}

// ---------------------------------------------------------------- Chrome over the DevTools pipe
class Cdp {
  constructor(proc) {
    this.id = 0; this.waiting = new Map(); this.handlers = []; this.buf = Buffer.alloc(0);
    this.out = proc.stdio[3]; proc.stdio[4].on("data", (d) => {
      this.buf = Buffer.concat([this.buf, d]);
      for (let i; (i = this.buf.indexOf(0)) >= 0;) {
        const msg = JSON.parse(this.buf.subarray(0, i).toString("utf8")); this.buf = this.buf.subarray(i + 1);
        if (msg.id !== undefined && this.waiting.has(msg.id)) { const w = this.waiting.get(msg.id); this.waiting.delete(msg.id); msg.error ? w.rej(new Error(`${w.method}: ${msg.error.message}`)) : w.res(msg.result); }
        else for (const h of this.handlers) h(msg);
      }
    });
  }
  send(method, params = {}, sessionId) {
    const id = ++this.id;
    const p = new Promise((res, rej) => this.waiting.set(id, { res, rej, method }));
    this.out.write(JSON.stringify({ id, method, params, ...(sessionId && { sessionId }) }) + "\0");
    return p;
  }
  on(h) { this.handlers.push(h); }
}

// ---------------------------------------------------------------- the stand-in host (Claude's app)
const CSP = `default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'unsafe-inline'; img-src data:; connect-src ${ORIGIN}`;
function hostHtml(pageHtml) {
  const withCsp = pageHtml.replace("<head>", `<head><meta http-equiv="Content-Security-Policy" content="${CSP}">`);
  assert.notEqual(withCsp, pageHtml, "page has no <head>");
  const lit = JSON.stringify(withCsp).replace(/</g, "\\u003c").replace(/\u2028/g, "\\u2028").replace(/\u2029/g, "\\u2029");
  return `<!doctype html><html><head><meta charset="utf-8"><style>body{margin:0;background:#f5f4ef}#f{width:100%;border:0;display:block;height:300px}</style></head>
<body><iframe id="f" sandbox="allow-scripts allow-popups" srcdoc="&lt;!doctype html&gt;&lt;p&gt;loading"></iframe>
<script>
const PAGE = ${lit};
const f = document.getElementById("f");
const H = window.__host = { log: [], waiters: new Map(), ready: false, size: null, mode: "inline" };
const toPage = (m) => f.contentWindow.postMessage(m, "*");
window.startPage = () => { f.srcdoc = PAGE; return true; };
window.toolResult = (r) => { toPage({ jsonrpc: "2.0", method: "ui/notifications/tool-result", params: r }); return true; };
window.contextChanged = (c) => { toPage({ jsonrpc: "2.0", method: "ui/notifications/host-context-changed", params: c }); return true; };
window.reply = (rid, resp) => { const w = H.waiters.get(rid); H.waiters.delete(rid); if (w) toPage({ jsonrpc: "2.0", id: w, ...(resp.error ? { error: resp.error } : { result: resp.result }) }); return !!w; };
window.addEventListener("message", (e) => {
  if (e.source !== f.contentWindow) return;
  const m = e.data; if (!m || m.jsonrpc !== "2.0") return;
  const ok = (result) => toPage({ jsonrpc: "2.0", id: m.id, result });
  switch (m.method) {
    case "ui/initialize": H.log.push({ init: m.params });
      return ok({ protocolVersion: "2026-01-26", hostInfo: { name: "stand-in-host", version: "1" }, hostCapabilities: { serverTools: {}, message: {}, openLinks: {} },
        hostContext: { displayMode: "inline", availableDisplayModes: ["inline", "fullscreen"], theme: "light", containerDimensions: { maxWidth: 800 }, locale: "en-US" } });
    case "ui/notifications/initialized": H.ready = true; return;
    case "ui/notifications/size-changed": H.size = m.params; if (m.params && m.params.height) f.style.height = Math.ceil(m.params.height) + "px"; return;
    case "tools/call": { const rid = Math.random().toString(36).slice(2); H.waiters.set(rid, m.id); return window.hostCall(JSON.stringify({ rid, params: m.params })); }
    case "ui/message": H.log.push({ message: m.params }); return ok({});
    case "ui/open-link": H.log.push({ link: m.params }); return ok({});
    case "ui/request-display-mode": H.mode = m.params.mode; H.log.push({ mode: m.params }); return ok({ mode: m.params.mode });
    default: if (m.id !== undefined) return ok({});
  }
});
</script></body></html>`;
}

// ---------------------------------------------------------------- one run
async function run(label, focused, claudeLog = null) {
  log(`=== run: ${label}`);
  const env = makeEnv();
  const stats = { syncs: 0, syncErrors: 0, wadRequests: 0 };
  const dir = mkdtempSync(join(tmp, "run-"));

  // Claude: handshake, tool list, page
  const init = await rpc(env, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "test", version: "1" } });
  assert.equal(init.result.protocolVersion, "2025-06-18");
  assert.ok(init.result.capabilities.extensions["io.modelcontextprotocol/ui"].mimeTypes.includes("text/html;profile=mcp-app"));
  const names = (await rpc(env, "tools/list", {})).result.tools.map((t) => t.name);
  for (const n of ["doom_open", "doom_look", "doom_guide", "doom_move", "doom_play", "doom_speed", "doom_stop", "doom_sync"]) assert.ok(names.includes(n), `tool ${n} missing`);
  const listed = (await rpc(env, "resources/list", {})).result.resources[0];
  const res = (await rpc(env, "resources/read", { uri: listed.uri })).result.contents[0];
  assert.equal(res.mimeType, "text/html;profile=mcp-app");
  assert.deepEqual(res._meta.ui.csp.connectDomains, [ORIGIN]);
  assert.ok(res.text.includes(WAD_URL) && !res.text.includes("__WAD_URL__"), "WAD url not substituted");
  log(`initialize, tools/list (${names.length} tools), resources/read (${res.text.length} bytes) ok`);

  writeFileSync(join(dir, "host.html"), hostHtml(res.text));
  const proc = spawn("google-chrome", ["--headless=new", "--no-sandbox", `--user-data-dir=${join(dir, "profile")}`, "--remote-debugging-pipe",
    "--autoplay-policy=no-user-gesture-required", "--window-size=1000,900", "--no-first-run", "--disable-gpu",
    pathToFileURL(join(dir, "host.html")).href], { stdio: ["ignore", "pipe", "pipe", "pipe", "pipe"], detached: true });
  chromes.push(proc);
  let chromeErr = ""; proc.stderr.on("data", (d) => { chromeErr += d; });
  proc.on("exit", (c) => { if (!closing) log("chrome exited early", c); });
  let closing = false;
  const cdp = new Cdp(proc);
  const consoleLines = [];
  try {
    // attach to the page target
    let target;
    for (let i = 0; i < 100 && !target; i++) {
      target = (await cdp.send("Target.getTargets")).targetInfos.find((t) => t.type === "page");
      if (!target) await sleep(100);
    }
    assert.ok(target, "no page target");
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: true });
    const sessions = new Set([sessionId]);
    let frameSid = null;
    const drop = { delivery: false, answer: false, dropped: [] };
    const evalFrame = async (expr) => {
      const r = await cdp.send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true }, frameSid);
      if (r.exceptionDetails) throw new Error("evaluate in frame: " + JSON.stringify(r.exceptionDetails).slice(0, 300));
      return r.result.value;
    };
    const send = (m, p) => cdp.send(m, p, sessionId);
    const evalJs = async (expr) => {
      const r = await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true });
      if (r.exceptionDetails) throw new Error("evaluate: " + JSON.stringify(r.exceptionDetails).slice(0, 300));
      return r.result.value;
    };
    cdp.on(async (msg) => {
      if (process.env.CDP_DEBUG && !/^Runtime.consoleAPI/.test(msg.method || "")) log("cdp", msg.sessionId ? "(s)" : "", msg.method, JSON.stringify(msg.params || "").slice(0, 150));
      if (msg.method === "Target.attachedToTarget" && msg.sessionId === sessionId) {
        // a sandboxed frame without allow-same-origin may live in its own process: intercept its requests too
        const sid = msg.params.sessionId; sessions.add(sid); frameSid = sid;
        log(`attached to ${msg.params.targetInfo.type} ${msg.params.targetInfo.url.slice(0, 40)} waiting=${msg.params.waitingForDebugger}`);
        await cdp.send("Runtime.enable", {}, sid); await cdp.send("Log.enable", {}, sid);
        await cdp.send("Fetch.enable", { patterns: [{ urlPattern: WAD_URL }] }, sid);
        await cdp.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true }, sid);
        await cdp.send("Runtime.runIfWaitingForDebugger", {}, sid);
        return;
      }
      if (!sessions.has(msg.sessionId)) return;
      if (msg.method === "Runtime.consoleAPICalled") consoleLines.push(msg.params.args.map((a) => a.value ?? a.description).join(" "));
      if (msg.method === "Runtime.exceptionThrown") consoleLines.push("EXCEPTION " + (msg.params.exceptionDetails.exception?.description || msg.params.exceptionDetails.text));
      if (msg.method === "Log.entryAdded") consoleLines.push(`${msg.params.entry.level}: ${msg.params.entry.text} ${msg.params.entry.url || ""} @${((Date.now() - T0) / 1000).toFixed(1)}s ${msg.sessionId === sessionId ? "top" : "frame"}`);
      if (msg.method === "Fetch.requestPaused") {
        const { requestId, request } = msg.params;
        stats.wadRequests++;
        const r = await worker.fetch(new Request(request.url, { method: request.method }), env, {});
        const body = Buffer.from(await r.arrayBuffer());
        const responseHeaders = [...r.headers].map(([name, value]) => ({ name, value }));
        await cdp.send("Fetch.fulfillRequest", { requestId, responseCode: r.status, responseHeaders, body: body.toString("base64") }, msg.sessionId);
        log(`WAD request ${request.url} -> ${r.status}, ${body.length} bytes`);
      }
      if (msg.method === "Runtime.bindingCalled" && msg.params.name === "hostCall") {
        const { rid, params } = JSON.parse(msg.params.payload);
        stats.syncs++;
        let resp;
        try {
          const ans = params.arguments && params.arguments.answers;
          if (drop.answer && ans && ans.length) {
            // an answer lost on its way to the server: the page must send it again
            drop.answer = false; drop.dropped.push("answer");
            throw new Error("connection lost (test)");
          }
          const r = await mcpRaw(env, "tools/call", params);
          resp = await r.json();
          const orders = resp.result && resp.result.structuredContent && resp.result.structuredContent.orders;
          if (drop.delivery && orders && orders.length) {
            // a delivery lost on its way to the page: the server must deliver the order again
            drop.delivery = false; drop.dropped.push("delivery");
            throw new Error("connection lost (test)");
          }
          if (resp.result && resp.result.isError) { stats.syncErrors++; log("sync refused:", JSON.stringify(resp.result).slice(0, 300)); }
        } catch (e) { resp = { error: { code: -32603, message: String(e) } }; }
        await evalJs(`window.reply(${JSON.stringify(rid)}, ${JSON.stringify(resp)})`).catch((e) => log("reply failed", e.message));
      }
    });
    await send("Runtime.enable"); await send("Log.enable"); await send("Page.enable");
    await send("Emulation.setDeviceMetricsOverride", { width: 1000, height: 900, deviceScaleFactor: 1, mobile: false });
    if (focused) { await send("Emulation.setFocusEmulationEnabled", { enabled: true }); await send("Page.bringToFront"); }
    await send("Runtime.addBinding", { name: "hostCall" });
    await send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true });
    await send("Fetch.enable", { patterns: [{ urlPattern: WAD_URL }] });
    await evalJs("typeof window.startPage"); // host is loaded
    // the sandboxed frame lives in its own process: wait until we are attached to it, so that its first request is seen
    for (let i = 0; i < 100 && sessions.size < 2; i++) await sleep(50);
    assert.ok(sessions.size >= 2, "never attached to the sandboxed frame");
    assert.equal(await evalJs("window.startPage()"), true);

    // Claude: doom_open, shown by the host
    const opened = await tool(env, "doom_open", {});
    assert.ok(!opened.isError);
    assert.deepEqual(Object.keys(opened.structuredContent).sort(), ["episode", "map", "session", "skill"]);
    assert.deepEqual([opened.structuredContent.episode, opened.structuredContent.map, opened.structuredContent.skill], [1, 1, 3]);
    assert.match(textOf(opened), /session: [0-9a-f-]{36} episode: 1 map: 1 skill: 3/);
    assert.match(opened._meta.ui.resourceUri, /^ui:\/\/doom\/[0-9a-f]+\.html$/);
    const session = opened.structuredContent.session;
    // the host must have answered ui/initialize before the notification
    for (let i = 0; i < 100 && !(await evalJs("window.__host.ready")); i++) await sleep(100);
    assert.ok(await evalJs("window.__host.ready"), "page never sent ui/notifications/initialized");
    await evalJs(`window.toolResult(${JSON.stringify(opened)})`);
    log(`doom_open ok, session ${session}`);

    // Claude: first look; retry while the page says the game is still loading
    let look, tries = 0;
    for (; tries < 40; tries++) {
      look = await tool(env, "doom_look", { session });
      if (!look.isError) break;
      const t = textOf(look);
      if (!/still loading|isn't open/.test(t)) assert.fail("doom_look failed: " + t);
      await sleep(500);
    }
    assert.ok(!look.isError, "doom_look never succeeded: " + textOf(look));
    log(`first doom_look ok after ${tries} retries`);
    if (claudeLog) {
      // ---- Claude's play-through of E1M1, recorded with test/claude-cli.mjs, given again through Worker and page
      const t0 = reportOf(look)["level tic"];
      let last = null, n = 0;
      for (const o of claudeLog.orders.slice(1)) {
        const r = await tool(env, o.tool, { session, ...o.args });
        assert.ok(!r.isError, `${o.tool} #${n}: ${textOf(r)}`);
        last = reportOf(r); n++;
        if (last.phase === "intermission") break;
      }
      assert.equal(last.phase, "intermission", `level tic at the start ${t0}; the level wasn't finished: ${JSON.stringify(last).slice(0, 300)}`);
      log(`Claude's E1M1 play-through through Worker and page: finished after ${n + 1} orders, ${last["last order"]["tics run"]} tics in the last one, health ${last.health}`);
      return "";
    }
    // a screenshot of the page before any click
    await sleep(300);
    const shot = Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64");
    const shotPath = join(dir, "before-click.png");
    writeFileSync(shotPath, shot);
    assert.ok(shot.length > 20000, `screenshot looks blank (${shot.length} bytes)`);
    log(`screenshot before any click: ${shotPath} (${shot.length} bytes)`);

    if (focused) {
      // a real click on the picture gives the page's picture element the focus
      const rect = await evalJs(`(() => { const r = document.getElementById("f").getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; })()`);
      const x = rect.x + rect.w / 2, y = rect.y + Math.min(rect.h, 600) / 3;
      for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
      log("clicked the picture (page focused)");
      await sleep(300);
    }

    if (!focused) {
      // ---- the same key reports give the same pictures here as in play.mjs
      const g0 = await evalFrame("ex.gametic.value");
      const K = [[1, 0, 0xad], [25, 0, 0xb6], [40, 1, 0xad], [41, 0, 0xac], [52, 1, 0xac], [53, 0, 0x9d], [56, 1, 0x9d], [60, 1, 0xb6], [61, 0, 0xad], [90, 1, 0xad]];
      const keys = K.map(([t, ty, k]) => [g0 + t, ty, k, 0, 0]);
      const shotsAt = [g0 + 20, g0 + 55, g0 + 100];
      const pics = await evalFrame(`(() => {
        const keys = ${JSON.stringify(keys)}, shots = ${JSON.stringify(shotsAt)}, out = {};
        let ki = 0;
        while (ex.gametic.value < ${g0 + 100}) {
          const g = ex.gametic.value;
          while (ki < keys.length && keys[ki][0] <= g) { const k = keys[ki++]; ex.post_event(k[1], k[2], k[3], k[4]); }
          ex.single_tic(performance.now());
          const ng = ex.gametic.value;
          if (shots.includes(ng)) {
            const px = new Uint8Array(mem.buffer, ex.rgba_ptr(), 320 * 200 * 4), rgb = new Uint8Array(320 * 200 * 3);
            for (let i = 0, j = 0; i < 64000; i++) { rgb[j++] = px[i * 4]; rgb[j++] = px[i * 4 + 1]; rgb[j++] = px[i * 4 + 2]; }
            let b = ""; for (let i = 0; i < rgb.length; i += 8192) b += String.fromCharCode.apply(null, rgb.subarray(i, i + 8192));
            out[ng] = btoa(b);
          }
        }
        blit();
        return out;
      })()`);
      const kf = join(dir, "keys.json"); writeFileSync(kf, JSON.stringify(keys));
      const sd = join(dir, "play-shots");
      execFileSync("node", [join(dirname(fileURLToPath(import.meta.url)), "..", "play.mjs"), "-iwad", iwad, "-warp", "1", "1", "-skill", "3", "-keys", kf, "-tics", String(g0 + 100), "-shots", shotsAt.join(","), "-shotdir", sd, "-quiet"], { timeout: 60000 });
      for (const t of shotsAt) {
        const a = Buffer.from(pics[t] || "", "base64"), d = readFileSync(join(sd, `shot_${t}.ppm`));
        const b = d.subarray(d.length - 192000);
        let diff = 0; for (let i = 0; i < b.length; i++) if (a[i] !== b[i]) diff++;
        assert.equal(diff, 0, `picture at tic ${t}: ${diff} bytes differ from play.mjs`);
      }
      log(`same key reports: pictures at tics ${shotsAt.join(", ")} equal in the page and in play.mjs`);
      look = await tool(env, "doom_look", { session });
    }

    // ---- every tool
    const R = {};
    const r0 = reportOf(look);
    assert.ok(r0 && r0.phase === "level", "look: report is not JSON with phase level: " + textOf(look).slice(0, 300));
    checkPng(imageOf(look), "doom_look");
    assert.ok(textOf(look).length <= 6000, "report longer than 6000 characters");
    for (const k of ["health", "takeover", "permission"]) assert.ok(k in r0 || JSON.stringify(r0).toLowerCase().includes(k), `report lacks ${k}`);
    log(`doom_look: ${textOf(look).length} chars, phase ${r0.phase}, keys: ${Object.keys(r0).join(",")}`);

    const lookNo = await tool(env, "doom_look", { session, picture: false });
    assert.ok(!lookNo.isError && !imageOf(lookNo) && reportOf(lookNo)?.phase === "level", "doom_look picture:false");
    // the world is held while the page has no focus; with focus it runs on by itself (level tic differs)
    const strip = (t) => t.replace(/"level tic":\d+,/, "").replace(/"last order":\{[^}]*\},?/, "");
    if (focused) assert.equal(strip(textOf(lookNo)).slice(0, 300), strip(textOf(look)).slice(0, 300));
    else assert.equal(textOf(lookNo), textOf(look), "the world moved while the page had no focus");
    log("doom_look picture:false ok (same report, no image)");

    const guide = await tool(env, "doom_guide", { session, target: "exit", hint: "Go to the exit" });
    assert.ok(!guide.isError && !imageOf(guide), "doom_guide: " + textOf(guide));
    assert.equal(reportOf(guide)?.phase, "level");
    log("doom_guide exit ok: " + textOf(guide).slice(0, 160).replace(/\s+/g, " "));
    const guideOff = await tool(env, "doom_guide", { session, target: "off" });
    assert.ok(!guideOff.isError && !imageOf(guideOff));

    const stop0 = await tool(env, "doom_stop", { session });
    assert.ok(!stop0.isError && !imageOf(stop0) && (reportOf(stop0)?.phase === "level" || /nothing to stop/i.test(textOf(stop0))), "doom_stop without takeover: " + textOf(stop0));
    log("doom_stop without takeover: " + textOf(stop0).slice(0, 160).replace(/\s+/g, " "));

    const mv = await tool(env, "doom_move", { session, moves: [{ tics: 12, forward: true, run: true }, { tics: 6, turn: 40 }, { tics: 10, strafe_left: true }] });
    assert.ok(!mv.isError, "doom_move: " + textOf(mv));
    const rm = reportOf(mv); assert.equal(rm?.phase, "level");
    const pm = checkPng(imageOf(mv), "doom_move");
    assert.notEqual(textOf(mv), textOf(look), "doom_move left the report unchanged");
    assert.notEqual(imageOf(mv).data, imageOf(look).data, "doom_move left the picture unchanged");
    log(`doom_move ok, picture ${pm.w}x${pm.h} ${pm.bytes} bytes; ${textOf(mv).slice(0, 200).replace(/\s+/g, " ")}`);

    drop.delivery = true; drop.answer = true;
    const mv2 = await tool(env, "doom_move", { session, moves: [{ tics: 20, forward: true }], speed_after: 0 });
    assert.ok(!mv2.isError && imageOf(mv2), "doom_move 2: " + textOf(mv2));
    assert.deepEqual(drop.dropped.sort(), ["answer", "delivery"], "the test didn't lose a delivery and an answer");
    assert.equal(reportOf(mv2)["last order"]["tics run"], 20, "the order ran twice or not fully");
    log("an order whose delivery and answer were lost once still ended well");
    // the world stands still between orders
    if (!focused) {
      const t0 = reportOf(mv2)["level tic"]; await sleep(1500);
      const again = reportOf(await tool(env, "doom_look", { session, picture: false }));
      assert.equal(again["level tic"], t0, "the world ran between orders");
      log("the world stood still for 1.5 s between orders");
    }

    const sp = await tool(env, "doom_speed", { session, speed: 0.5 });
    assert.ok(!imageOf(sp), "doom_speed has a picture");
    log(`doom_speed 0.5: isError=${sp.isError} ${textOf(sp).slice(0, 200).replace(/\s+/g, " ")}`);
    const sp1 = await tool(env, "doom_speed", { session, speed: 1 });
    assert.ok(!sp1.isError && reportOf(sp1)?.phase === "level", "doom_speed 1: " + textOf(sp1));

    const pl = await tool(env, "doom_play", { session, goal: "go", target: "exit", tics: 105 });
    assert.ok(!pl.isError, "doom_play go: " + textOf(pl));
    assert.equal(reportOf(pl)?.phase, "level"); checkPng(imageOf(pl), "doom_play go");
    log("doom_play go exit 105: " + textOf(pl).slice(0, 220).replace(/\s+/g, " "));
    const pl2 = await tool(env, "doom_play", { session, goal: "finish", tics: 105 });
    assert.ok(!pl2.isError, "doom_play finish: " + textOf(pl2));
    assert.ok(["level", "intermission"].includes(reportOf(pl2)?.phase) || reportOf(pl2), "doom_play finish report");
    checkPng(imageOf(pl2), "doom_play finish");
    assert.notEqual(textOf(pl2), textOf(pl), "autopilot changed nothing between two orders");
    log("doom_play finish 105: " + textOf(pl2).slice(0, 220).replace(/\s+/g, " "));

    if (focused) {
      // ---- a key of the player ends a takeover mid-move
      const pending = tool(env, "doom_play", { session, goal: "go", target: "exit", tics: 350 });
      await sleep(2000);
      for (const type of ["keyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key: "ArrowUp", code: "ArrowUp", windowsVirtualKeyCode: 38 });
      const kt = await pending; const lo = reportOf(kt)["last order"];
      assert.match(String(lo.ended), /player took over/, "a key didn't end the takeover: " + JSON.stringify(lo));
      assert.ok(lo["tics run"] < 300, "the order ran " + lo["tics run"] + " tics");
      log(`a key ended the takeover after ${lo["tics run"]} tics: ${lo.ended}`);
    }
    const stop1 = await tool(env, "doom_stop", { session });
    assert.ok(!stop1.isError && !imageOf(stop1), "doom_stop after play: " + textOf(stop1));
    log("doom_stop after takeover: " + textOf(stop1).slice(0, 160).replace(/\s+/g, " "));
    const look2 = await tool(env, "doom_look", { session });
    assert.ok(!look2.isError && imageOf(look2));

    if (!focused) {
      // ---- a 350-tic order ends in time when the page is woken only once per second
      await evalFrame("requestAnimationFrame = () => 0; for (let i = 1; i < 10000; i++) clearInterval(i); setInterval(step, 1000); setInterval(pollOrders, 1000); true");
      const t1 = Date.now();
      const slow = await tool(env, "doom_play", { session, goal: "go", target: "exit", tics: 350 });
      const secs = (Date.now() - t1) / 1000;
      assert.ok(!slow.isError, "350-tic order at 1 Hz: " + textOf(slow));
      const lo = reportOf(slow)["last order"];
      assert.ok(lo["tics run"] === 350 || lo.ended !== "time is up", JSON.stringify(lo));
      assert.ok(secs < 20, `took ${secs} s`);
      log(`350-tic order with one wake per second answered after ${secs.toFixed(1)} s: ${lo.ended}, ${lo["tics run"]} tics`);
    }

    // errors that must come from the server and the page
    const bad = await tool(env, "doom_move", { session, moves: [{ tics: 400 }] });
    assert.ok(bad.isError, "invalid move accepted");
    const ghost = await tool(env, "doom_look", { session: "00000000-0000-4000-8000-000000000000" });
    assert.ok(ghost.isError, "look on an unknown session did not fail");

    // host-side messages seen from the page
    const hostLog = await evalJs("JSON.stringify({ log: window.__host.log, size: window.__host.size })");
    const hl = JSON.parse(hostLog);
    const initMsg = hl.log.find((x) => x.init)?.init;
    assert.equal(initMsg?.protocolVersion, "2026-01-26");
    assert.ok(initMsg.appInfo?.name && initMsg.appCapabilities?.availableDisplayModes, "ui/initialize params incomplete");
    assert.ok(hl.size && hl.size.height > 100, "no size-changed from the page");
    assert.ok(stats.syncs >= 5 && stats.syncErrors === 0, `syncs ${stats.syncs}, refused ${stats.syncErrors}`);
    assert.equal(stats.wadRequests, 1, "WAD requested " + stats.wadRequests + " times");
    const bad2 = consoleLines.filter((l) => /^(EXCEPTION|error)/.test(l) && !/Failed to load resource|Blocked pointer lock/.test(l));
    if (bad2.length) log("page console problems:\n  " + bad2.join("\n  "));
    assert.equal(bad2.length, 0, "page raised errors");
    log(`${label}: passed (${stats.syncs} syncs, page size ${hl.size.width}x${hl.size.height})`);
    return shotPath;
  } catch (e) {
    log(`${label}: FAILED; stats ${JSON.stringify(stats)}`);
    if (consoleLines.length) console.log("page console:\n  " + consoleLines.slice(-20).join("\n  "));
    if (chromeErr) console.log("chrome stderr (tail):\n  " + chromeErr.slice(-600));
    throw e;
  } finally {
    closing = true;
    try { process.kill(-proc.pid, "SIGKILL"); } catch {}
  }
}

let exitCode = 0;
try {
  const a = await run("page focused (focus emulation + click on the picture)", true);
  const b = await run("page without focus from the start", false);
  const claudeLog = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "claude-e1m1.json"), "utf8"));
  await run("Claude's play-through of E1M1, given again through Worker and page", false, claudeLog);
  log("PASS. screenshots:", a, b);
} catch (e) {
  console.error("FAIL:", e && e.stack || e);
  exitCode = 1;
}
clearTimeout(watchdog);
killAll();
try { if (exitCode === 0) { /* keep screenshots */ } } catch {}
process.exit(exitCode);
