// Server test: runs the Worker module in Node with stand-ins for ASSETS and the Durable Object
// namespace, and calls it as Claude's host and the game page would. Usage: node test/worker.test.mjs [serverdir]
import assert from "node:assert/strict";
import { mkdtempSync, copyFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// The module is copied next to a page with both placeholders, so the substitution can be checked.
const serverDir = resolve(process.argv[2] ?? join(dirname(fileURLToPath(import.meta.url)), "../server"));
const dir = mkdtempSync(join(tmpdir(), "doom-worker-"));
copyFileSync(join(serverDir, "worker.mjs"), join(dir, "worker.mjs"));
writeFileSync(join(dir, "page.mjs"),
  'export const PAGE_HTML = "<p>__WAD_URL__|__MCP_ORIGIN__|__WAD_URL__</p>"; export const PAGE_HASH = "abc123";\n');
const W = await import(pathToFileURL(join(dir, "worker.mjs")).href);
const worker = W.default;

// --- virtual clock ---
let T = 1_800_000_000_000, timers = [], timerId = 0;
W.setClock(() => T);
W.setTimers((fn, ms) => { const id = ++timerId; timers.push({ id, at: T + ms, fn }); return id; },
  (id) => { timers = timers.filter((t) => t.id !== id); });
// glue: lets pending promises run
const flush = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
// glue: moves the clock on, firing due timers in order
async function advance(ms) {
  const end = T + ms;
  for (;;) {
    await flush();
    timers.sort((a, b) => a.at - b.at);
    if (!timers.length || timers[0].at > end) break;
    const t = timers.shift(); T = t.at; t.fn();
  }
  T = end; await flush();
}

// --- stand-ins ---
// glue: in-memory Durable Object storage
function memoryStorage() {
  const m = new Map(); let alarm = null;
  return { map: m, get alarmAt() { return alarm; },
    async get(k) { return m.has(k) ? structuredClone(m.get(k)) : undefined; },
    async put(k, v) { m.set(k, structuredClone(v)); },
    async delete(k) { return m.delete(k); },
    async deleteAll() { m.clear(); },
    async setAlarm(t) { alarm = t; }, async getAlarm() { return alarm; }, async deleteAlarm() { alarm = null; } };
}
const instances = new Map();
const SESSIONS = {
  idFromName: (name) => ({ name }),
  get(id) {
    if (!instances.has(id.name)) { const storage = memoryStorage(); instances.set(id.name, { storage, obj: new W.DoomSession({ storage }, env) }); }
    const inst = instances.get(id.name);
    return { fetch: (url, init) => inst.obj.fetch(new Request(url, init)) };
  },
};
// glue: fires the alarms that are due
async function fireAlarms() {
  for (const inst of instances.values()) {
    const at = inst.storage.alarmAt;
    if (at != null && at <= T) { await inst.storage.deleteAlarm(); await inst.obj.alarm(); }
  }
}
const WAD = new Uint8Array([0x1f, 0x8b, 8, 0, 1, 2, 3, 4]);
const ASSETS = {
  async fetch(req) {
    const p = new URL(req.url).pathname;
    if (p === "/freedoom1.wad.gz") return new Response(WAD, { headers: { "Content-Type": "application/gzip", "Content-Encoding": "gzip" } });
    if (p === "/FREEDOOM-COPYING.txt") return new Response("Copyright Freedoom", { headers: { "Content-Type": "application/x-unknown" } });
    return new Response("nope", { status: 404 });
  },
};
const env = { SECRET: "s3cr3t", ASSETS, SESSIONS };
const ORIGIN = "https://doom.example.workers.dev", BASE = `${ORIGIN}/s3cr3t`;

// --- client helpers ---
// glue
const get = (path, e = env, method = "GET") => worker.fetch(new Request(ORIGIN + path, { method }), e, {});
let rpcId = 0;
// glue: one JSON-RPC request through the Worker
async function rpc(method, params, raw) {
  const r = await worker.fetch(new Request(`${BASE}/mcp`, { method: "POST", body: raw ?? JSON.stringify({ jsonrpc: "2.0", id: ++rpcId, method, params }) }), env, {});
  assert.equal(r.status, 200);
  assert.match(r.headers.get("Content-Type"), /^application\/json/);
  return r.json();
}
// glue: a tool call; returns the result
const call = async (name, args) => { const r = await rpc("tools/call", { name, arguments: args }); assert.ok(r.result, JSON.stringify(r)); return r.result; };
// glue: a page sync; returns structuredContent (or the whole result if refused)
async function sync(session, page, have = [], answers = []) {
  const r = await call("doom_sync", { session, page, have, answers });
  if (r.isError) return r;
  assert.deepEqual(JSON.parse(r.content[0].text), r.structuredContent);
  return r.structuredContent;
}
// glue: a promise's state without waiting
const settled = async (p) => { let done = false; p.then(() => { done = true; }); await flush(); return done; };

// --- test runner ---
const results = [];
let current = "", finished = false;
// glue: a test whose promises can never settle ends the process; say so clearly
process.on("exit", () => { if (!finished) { console.log(`FAIL ${current}: hung (a promise never settled)\nworker test: FAILED`); process.exitCode = 1; } });
// glue
async function test(name, fn) {
  current = name;
  try { await fn(); results.push([true, name]); console.log("ok   " + name); }
  catch (e) { results.push([false, name]); console.log("FAIL " + name + "\n     " + (e.stack || e).toString().split("\n").slice(0, 4).join("\n     ")); }
}
const P1 = "11111111-1111-4111-8111-111111111111", P2 = "22222222-2222-4222-8222-222222222222";
const OK = (text, image) => ({ text, ...(image && { image }), isError: false });

await test("404 everywhere outside /<SECRET>/ and without a secret", async () => {
  for (const [path, e] of [["/", env], ["/mcp", env], ["/s3cr3t", env], ["/s3cr3t/x", env], ["/wrong/mcp", env],
    ["/freedoom1.wad.gz", env], ["/s3cr3t/mcp", { ...env, SECRET: undefined }], ["//mcp", { ...env, SECRET: "" }]]) {
    const r = await get(path, e, path.endsWith("mcp") ? "POST" : "GET");
    assert.equal(r.status, 404, path); assert.equal(await r.text(), "", path);
  }
});
await test("405 for non-POST on /mcp", async () => {
  for (const m of ["GET", "PUT", "DELETE"]) assert.equal((await get("/s3cr3t/mcp", env, m)).status, 405);
});
await test("202 without body for notifications", async () => {
  const r = await worker.fetch(new Request(`${BASE}/mcp`, { method: "POST", body: '{"jsonrpc":"2.0","method":"notifications/initialized"}' }), env, {});
  assert.equal(r.status, 202); assert.equal(await r.text(), "");
});
await test("initialize, ping, unknown method, parse error, batch", async () => {
  const r = (await rpc("initialize", { protocolVersion: "2099-01-01", capabilities: {}, clientInfo: { name: "t", version: "1" } })).result;
  assert.equal(r.protocolVersion, "2099-01-01");
  assert.ok(r.capabilities.tools && r.capabilities.resources);
  assert.deepEqual(r.capabilities.extensions, { "io.modelcontextprotocol/ui": { mimeTypes: ["text/html;profile=mcp-app"] } });
  assert.ok(r.serverInfo.name && r.serverInfo.version);
  assert.deepEqual((await rpc("ping")).result, {});
  assert.equal((await rpc("nope/nope")).error.code, -32601);
  assert.equal((await rpc(null, null, "{not json")).error.code, -32700);
  assert.equal((await rpc(null, null, "[]")).error.code, -32600);
  assert.equal((await rpc("tools/call", { name: "doom_fly", arguments: {} })).error.code, -32602);
});
await test("tools/list: names, schemas, _meta, annotations", async () => {
  const tools = (await rpc("tools/list")).result.tools, by = Object.fromEntries(tools.map((t) => [t.name, t]));
  assert.deepEqual(Object.keys(by).sort(), ["doom_guide", "doom_look", "doom_move", "doom_open", "doom_play", "doom_speed", "doom_stop", "doom_sync"]);
  for (const t of tools) { assert.equal(t.inputSchema.type, "object"); assert.ok(t.description.length > 20 || t.name === "doom_sync"); }
  assert.deepEqual(by.doom_open._meta, { ui: { resourceUri: "ui://doom/abc123.html" } });
  assert.deepEqual(by.doom_sync._meta, { ui: { visibility: ["app"] } });
  assert.equal(by.doom_look.annotations.readOnlyHint, true);
  assert.equal(by.doom_move.annotations.readOnlyHint, false);
  const mv = by.doom_move.inputSchema.properties.moves;
  assert.equal(mv.maxItems, 12); assert.equal(mv.items.properties.tics.maximum, 175); assert.equal(mv.items.properties.turn.minimum, -180);
  assert.deepEqual(by.doom_play.inputSchema.properties.goal.enum, ["go", "clear", "health", "armor", "ammo", "weapon", "finish", "hold"]);
  assert.equal(by.doom_play.inputSchema.properties.tics.minimum, 35);
  assert.ok(by.doom_guide.inputSchema.properties.target.anyOf[1].enum.includes("off"));
  assert.ok(!by.doom_play.inputSchema.properties.target.anyOf[1].enum.includes("off"));
  assert.equal(by.doom_open.inputSchema.properties.skill.maximum, 5);
});
await test("resources: list, templates, read with addresses put in, unknown", async () => {
  assert.equal((await rpc("resources/list")).result.resources[0].uri, "ui://doom/abc123.html");
  assert.deepEqual((await rpc("resources/templates/list")).result.resourceTemplates, []);
  const c = (await rpc("resources/read", { uri: "ui://doom/abc123.html" })).result.contents[0];
  assert.equal(c.mimeType, "text/html;profile=mcp-app");
  assert.equal(c.text, `<p>${BASE}/freedoom1.wad.gz|${ORIGIN}|${BASE}/freedoom1.wad.gz</p>`);
  assert.deepEqual(c._meta.ui, { csp: { connectDomains: [ORIGIN] }, prefersBorder: false, availableDisplayModes: ["inline", "fullscreen"] });
  assert.equal((await rpc("resources/read", { uri: "ui://doom/old.html" })).error.code, -32002);
});
await test("assets: headers and body", async () => {
  const r = await get("/s3cr3t/freedoom1.wad.gz");
  assert.equal(r.status, 200);
  assert.equal(r.headers.get("Access-Control-Allow-Origin"), "*");
  assert.equal(r.headers.get("Content-Type"), "application/octet-stream");
  assert.equal(r.headers.get("Cache-Control"), "no-transform");
  assert.equal(r.headers.get("Content-Encoding"), null);
  assert.deepEqual(new Uint8Array(await r.arrayBuffer()), WAD);
  const t = await get("/s3cr3t/FREEDOOM-COPYING.txt");
  assert.match(t.headers.get("Content-Type"), /^text\/plain/);
  assert.equal(t.headers.get("Access-Control-Allow-Origin"), "*");
  assert.equal(await t.text(), "Copyright Freedoom");
  assert.equal((await get("/s3cr3t/freedoom2.wad.gz")).status, 404);
});

let S;
await test("doom_open: defaults, arguments, refusals", async () => {
  const r = await call("doom_open", {});
  S = r.structuredContent.session;
  assert.match(S, /^[0-9a-f-]{36}$/);
  assert.deepEqual(r.structuredContent, { session: S, episode: 1, map: 1, skill: 3 });
  assert.ok(r.content[0].text.split("\n").includes(`session: ${S} episode: 1 map: 1 skill: 3`));
  assert.deepEqual(r._meta, { ui: { resourceUri: "ui://doom/abc123.html" } });
  const r2 = await call("doom_open", { episode: 2, map: 5, skill: 4 });
  assert.deepEqual([r2.structuredContent.episode, r2.structuredContent.map, r2.structuredContent.skill], [2, 5, 4]);
  for (const bad of [{ episode: 5 }, { map: 0 }, { skill: 2.5 }, { level: 1 }]) assert.equal((await call("doom_open", bad)).isError, true);
});
await test("argument checks give plain sentences", async () => {
  const cases = [
    ["doom_look", {}, /session is missing/], ["doom_look", { session: "abc" }, /UUID/],
    ["doom_look", { session: S, picture: "yes" }, /picture must be true or false/],
    ["doom_move", { session: S, moves: [] }, /moves must be a list of 1 to 12/],
    ["doom_move", { session: S, moves: [{ tics: 0 }] }, /moves\[0\]\.tics must be a whole number from 1 to 175/],
    ["doom_move", { session: S, moves: [{ tics: 5, jump: true }] }, /moves\[0\]\.jump is not known/],
    ["doom_move", { session: S, moves: [{ tics: 5, turn: 200 }] }, /turn must be a number from -180 to 180/],
    ["doom_move", { session: S, moves: [{ tics: 175 }, { tics: 175 }, { tics: 1 }] }, /351 tics.*350/],
    ["doom_play", { session: S, goal: "go", tics: 100 }, /needs a target/],
    ["doom_play", { session: S, goal: "clear", target: 3, tics: 100 }, /only used with the goal "go"/],
    ["doom_play", { session: S, goal: "finish", tics: 10 }, /tics must be a whole number from 35 to 700/],
    ["doom_play", { session: S, goal: "go", target: "off", tics: 100 }, /target must be/],
    ["doom_guide", { session: S, target: "blue door" }, /target must be a whole number .* or one of/],
    ["doom_guide", { session: S, target: 1, outline: [1, 2, 3, 4, 5, 6, 7, 8, 9] }, /outline/],
    ["doom_speed", { session: S, speed: 1.5 }, /speed must be a number from 0 to 1/],
    ["doom_stop", { session: S, now: true }, /now is not known/],
  ];
  for (const [tool, args, re] of cases) {
    const r = await call(tool, args);
    assert.equal(r.isError, true, tool + JSON.stringify(args));
    assert.match(r.content[0].text, re);
    assert.match(r.content[0].text, /call it again/);
  }
  assert.equal(instances.get(S).storage.map.get("meta").next, 0, "refused calls made no order");
});

const seenIds = new Set();
// glue: notes an id and checks it was never used before
const fresh = (id) => { assert.ok(!seenIds.has(id), "id reused: " + id); seenIds.add(id); return id; };

await test("delivery, answer, redelivery, unknown ids ignored, held sync", async () => {
  const look = call("doom_look", { session: S });
  await flush();
  let s = await sync(S, P1);
  assert.equal(s.orders.length, 1);
  const o = s.orders[0];
  assert.deepEqual(o, { id: fresh(o.id), tool: "doom_look", args: { picture: true } });
  s = await sync(S, P1); // delivery lost: not in have, so it comes again
  assert.deepEqual(s.orders, [o]);
  const held = sync(S, P1, [o.id]);
  assert.equal(await settled(held), false, "held while nothing new");
  await advance(1499); assert.equal(await settled(held), false);
  await advance(1); assert.deepEqual((await held).orders, []);
  assert.equal(await settled(look), false, "tool waits for the page");
  s = await sync(S, P1, [], [{ id: "999999", result: OK("bogus") }, { id: o.id, result: OK('{"phase":"level"}', "iVBORw0KGgo=") }]);
  assert.deepEqual(s.orders, []);
  const r = await look;
  assert.deepEqual(r, { content: [{ type: "text", text: '{"phase":"level"}' }, { type: "image", data: "iVBORw0KGgo=", mimeType: "image/png" }], isError: false });
  s = await sync(S, P1, [], [{ id: o.id, result: OK("again") }]); // answered twice: ignored
  assert.deepEqual(s.orders, []);
});
await test("a held sync is woken by an order; args without session; picture:false; hint cut", async () => {
  const held = sync(S, P1);
  await flush();
  const move = call("doom_move", { session: S, moves: [{ tics: 35, forward: true, run: true }, { tics: 10, turn: -45.5 }], speed_after: 0.5 });
  const s = await held;
  assert.equal(s.orders.length, 1);
  assert.deepEqual(s.orders[0], { id: fresh(s.orders[0].id), tool: "doom_move",
    args: { moves: [{ tics: 35, forward: true, run: true }, { tics: 10, turn: -45.5 }], speed_after: 0.5 } });
  // a stop while the move runs: both are out at once
  const stop = call("doom_stop", { session: S });
  await flush();
  const s2 = await sync(S, P1, [s.orders[0].id]);
  assert.deepEqual(s2.orders.map((x) => [x.tool, x.args]), [["doom_stop", {}]]);
  fresh(s2.orders[0].id);
  assert.ok(Number(s2.orders[0].id) > Number(s.orders[0].id));
  await sync(S, P1, [s.orders[0].id], [{ id: s2.orders[0].id, result: OK("stopped", "AAAA") }]);
  assert.deepEqual((await stop).content, [{ type: "text", text: "stopped" }, { type: "image", data: "AAAA", mimeType: "image/png" }]);
  await sync(S, P1, [], [{ id: s.orders[0].id, result: { text: "stopped by companion", isError: false } }]);
  assert.equal((await move).content[0].text, "stopped by companion");

  const look = call("doom_look", { session: S, picture: false });
  await flush();
  const o = (await sync(S, P1)).orders[0];
  assert.deepEqual(o.args, { picture: false }); fresh(o.id);
  await sync(S, P1, [], [{ id: o.id, result: OK("r", "AAAA") }]);
  assert.deepEqual((await look).content, [{ type: "text", text: "r" }]);

  const guide = call("doom_guide", { session: S, target: "exit", hint: "x".repeat(150), outline: [3, 4], outline_attackers: true });
  await flush();
  const g = (await sync(S, P1)).orders[0];
  assert.deepEqual(g.args, { target: "exit", hint: "x".repeat(80), outline: [3, 4], outline_attackers: true }); fresh(g.id);
  await sync(S, P1, [], [{ id: g.id, result: { text: "no route", isError: true } }]);
  assert.deepEqual(await guide, { content: [{ type: "text", text: "no route" }], isError: true });
});
await test("newest page wins, older one is replaced", async () => {
  const look = call("doom_look", { session: S });
  await flush();
  const a = await sync(S, P2);
  assert.equal(a.orders.length, 1); fresh(a.orders[0].id);
  assert.deepEqual(await sync(S, P1, [], [{ id: a.orders[0].id, result: OK("old page") }]), { orders: [], replaced: true });
  assert.equal(await settled(look), false, "answer of the old page not taken");
  await sync(S, P2, [], [{ id: a.orders[0].id, result: OK("new page") }]);
  assert.equal((await look).content[0].text, "new page");
});
await test("order timeout: time of the order plus 10 s", async () => {
  const move = call("doom_move", { session: S, moves: [{ tics: 70, forward: true }] }); // 2 s
  await flush();
  const o = (await sync(S, P2)).orders[0]; fresh(o.id);
  for (let i = 0; i < 7; i++) { const h = sync(S, P2, [o.id]); await advance(1500); await h; }
  assert.equal(await settled(move), false, "still waiting after 10.5 s");
  const h = sync(S, P2, [o.id]); await advance(1500); await h;
  const r = await move;
  assert.equal(r.isError, true); assert.match(r.content[0].text, /didn't answer in time/);
  assert.deepEqual(await sync(S, P2, [], [{ id: o.id, result: OK("late") }]), { orders: [] }, "late answer ignored");
  const h2 = sync(S, P2, [o.id]); await advance(1500);
  assert.deepEqual((await h2).orders, [], "timed-out order isn't delivered again");
});
await test("15 s without a sync: tools answer at once that the game isn't open", async () => {
  await advance(15001);
  const r = await call("doom_look", { session: S });
  assert.equal(r.isError, true); assert.match(r.content[0].text, /isn't open/);
  // counted from doom_open before the first sync
  const n = (await call("doom_open", {})).structuredContent.session;
  await advance(14000);
  const look = call("doom_look", { session: n });
  await flush();
  const o = (await sync(n, P1)).orders[0];
  assert.equal(o.id, "1");
  await sync(n, P1, [], [{ id: o.id, result: OK("fine") }]);
  assert.equal((await look).content[0].text, "fine");
  const m = (await call("doom_open", {})).structuredContent.session;
  await advance(15001);
  assert.match((await call("doom_speed", { session: m, speed: 0.5 })).content[0].text, /isn't open/);
  assert.match((await call("doom_stop", { session: "33333333-3333-4333-8333-333333333333" })).content[0].text, /isn't open/);
});
await test("a sync for an unknown well-formed session makes it again; ids stay new", async () => {
  const u = "44444444-4444-4444-8444-444444444444";
  assert.deepEqual(await sync(u, P1, [], [{ id: "1", result: OK("old answer") }]), { orders: [] });
  const speed = call("doom_speed", { session: u, speed: 0.25 });
  await flush();
  const o = (await sync(u, P1, [])).orders[0];
  assert.deepEqual([o.tool, o.args], ["doom_speed", { speed: 0.25 }]);
  assert.ok(Number(o.id) > 1e9, "a recreated session doesn't start again at 1");
  await sync(u, P1, [], [{ id: o.id, result: OK("speed 25%") }]);
  assert.equal((await speed).content[0].text, "speed 25%");
});
await test("session deleted after 1 hour without contact", async () => {
  const u = (await call("doom_open", {})).structuredContent.session;
  await sync(u, P1, [], [{ id: "x", result: OK("") }]);
  const st = instances.get(u).storage;
  await advance(1800_000); await fireAlarms();
  await sync(u, P1, [], [{ id: "x", result: OK("") }]); // contact at 30 min
  await advance(1800_000); await fireAlarms();
  assert.ok(st.map.has("meta"), "kept: last contact 30 min ago");
  assert.equal(st.alarmAt, T + 1800_000);
  await advance(1800_000); await fireAlarms();
  assert.equal(st.map.size, 0, "deleted");
  assert.match((await call("doom_look", { session: u })).content[0].text, /isn't open/);
});
await test("malformed sync is refused with a plain sentence", async () => {
  const cases = [
    [{ session: S, page: P1, answers: [] }, /have is missing/],
    [{ session: S, page: "page-1", have: [], answers: [] }, /page must be a UUID/],
    [{ session: S, page: P1, have: [8], answers: [] }, /have\[0\] must be a text/],
    [{ session: S, page: P1, have: [], answers: [{ id: "1", result: { image: "x" } }] }, /answers\[0\]\.result\.text is missing/],
    [{ session: S, page: P1, have: [], answers: [{ id: "1", result: { text: "t", isError: "no" } }] }, /isError must be true or false/],
    [{ session: "nope", page: P1, have: [], answers: [] }, /session must be a UUID/],
  ];
  for (const [args, re] of cases) {
    const r = await call("doom_sync", args);
    assert.equal(r.isError, true);
    assert.equal(r.structuredContent, undefined);
    assert.match(r.content[0].text, re);
    assert.match(r.content[0].text, /^The server refused the game's sync: .*mistake in the build/);
  }
});

finished = true;
const failed = results.filter(([ok]) => !ok);
console.log(`\nworker test: ${results.length - failed.length} passed, ${failed.length} failed`);
for (const [, name] of failed) console.log("  failed: " + name);
process.exit(failed.length ? 1 : 0);
