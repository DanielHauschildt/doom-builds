// Freedoom companion server: Cloudflare Worker + one Durable Object per game session.
// JavaScript here is glue only: it checks arguments and passes orders and answers on.
import { PAGE_HTML, PAGE_HASH } from "./page.mjs";

// Tool descriptions, the only thing Claude knows about the game. Kept together for easy editing.
const DESCRIPTIONS = {
  doom_open:
    "Shows the game Freedoom (a free DOOM) in the chat and starts a new game on the given level. Call it when the user wants to play. " +
    "episode 1-4, map 1-9, skill 1-5 (1 easiest, 3 normal, 5 nightmare); defaults 1, 1, 3. It returns the session that every other doom_ tool needs. " +
    "The user plays with keyboard and mouse. You play only when the user asks you to (\"play for me\", \"get me through this\"); otherwise look, explain and guide.",
  doom_look:
    "Returns the report of the game as compact JSON and the picture as the player sees it (picture:false leaves the picture out). It never changes the game. " +
    "Distances are in map units (the player is 32 wide, 56 tall; walking covers about 8 units per tic, running about 16). " +
    "'degrees to turn' is how far the player must turn to face something, positive to the left. 'room to move' says how far the player could go in eight directions and what stops it. " +
    "Things and places have numbers that stay the same during the level; use them as targets. " +
    "Anything marked 'not seen yet' hasn't been seen by the player: don't tell the user about it without a word of warning, it may spoil the surprise.",
  doom_guide:
    "Shows the player the way: a light trail on the floor and the automap toward a target, an optional hint text (at most 80 characters, shown like a game message) and outlines around up to 8 things. " +
    "target is the number of a thing or place from the report, or one of the words \"red key\", \"blue key\", \"yellow key\", \"health\", \"armor\", \"ammo\", \"weapon\", \"monster\", \"secret\", \"exit\", \"secret exit\" (the nearest along the route), or \"off\" to end the guide. " +
    "outline_attackers outlines the monsters that are after the player. It doesn't move the player and needs no permission. Answers with the report, without picture.",
  doom_move:
    "Plays for the player with exact controls: a list of 1 to 12 moves that run one after another, each for its number of tics (a tic is 1/35 second; at most 350 tics in all). " +
    "Each move may hold forward, backward, strafe_left, strafe_right, turn_left, turn_right, run, fire, use, choose a weapon 1-7 in its first tic, or turn by an exact number of degrees (positive = left, at most 20 degrees per tic, spread over the move). " +
    "To face a thing exactly, turn by its 'degrees to turn' from the report. Measured: n tics forward go about 8n units walking and 16n running (counting the short slide afterwards), strafing about 8n walking and 13n running (less in short moves, which need about 10 tics to reach full speed); turn_left or turn_right turns about 3 degrees per tic, 4.5 with run; use reaches 64 units; press use once and wait about 1 second: a door's 'state' in the report then says opening, and using it again while it opens closes it again. A move with nothing set waits. " +
    "After the order the world stands still (or runs at speed_after, 0 to 1), so you can think as long as you need. Then you get the report and the picture. " +
    "Use moves for precise steps, fights and switches; use doom_play for longer ways. Play only when the user asked for it. If the report says the player took over, stop and let the user play. You may go on order after order until the user's wish is done.",
  doom_play:
    "Lets the autopilot play toward a goal for up to tics tics (35 to 700, a tic is 1/35 second): \"go\" to a target (a number from the report or a word as in doom_guide), \"clear\" the area of monsters, get \"health\", \"armor\", \"ammo\" or a \"weapon\", \"finish\" the level, or \"hold\" the place. " +
    "It fights monsters that attack, opens doors and uses switches on the way. It ends when the goal is reached, the time is up, there is no route or no progress; the report says how it ended. Give the same goal again to go on. " +
    "After the order the world stands still (or runs at speed_after, 0 to 1). Play only when the user asked for it, and stop when the player has taken over. Answers with the report and the picture.",
  doom_speed:
    "Sets how fast the world runs during your takeover, from 0 (stands still) to 1 (normal). A speed below 1 begins a takeover if you have permission. Refused while moves or a goal run. Answers with the report, without picture.",
  doom_stop:
    "Ends a running order (which then answers by itself) and your takeover; the world then stands still until the player presses a key. Without a takeover it changes nothing and says so. Answers with the report, without picture.",
  doom_sync: "Only for the game page: delivers answers and collects orders.",
};

// --- clock and timers, replaceable by tests ---
let now = () => Date.now();
let setTimer = (fn, ms) => setTimeout(fn, ms);
let clearTimer = (t) => clearTimeout(t);
// glue: tests replace the clock
export function setClock(fn) { now = fn; }
// glue: tests replace the timers
export function setTimers(set, clear) { setTimer = set; clearTimer = clear; }

const HOLD_MS = 1500, NOT_OPEN_MS = 15000, ANSWER_SLACK_MS = 10000, SESSION_LIFE_MS = 3600000;
const PAGE_URI = `ui://doom/${PAGE_HASH}.html`;
const PAGE_MIME = "text/html;profile=mcp-app";
const UUID = "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$";
const NOT_OPEN = "The game isn't open: its page hasn't been in touch for 15 seconds. Ask the user to show the game in the chat, or call doom_open to start a new one.";
const NO_ANSWER = "The game didn't answer in time; it may be closed or busy. Call doom_look to see how things stand.";
const GONE = "This game session has ended. Call doom_open to start a new game.";

// --- schemas ---
const SESSION = { type: "string", pattern: UUID, description: "The session that doom_open returned." };
const WORDS = ["red key", "blue key", "yellow key", "health", "armor", "ammo", "weapon", "monster", "secret", "exit", "secret exit"];
const target = (words) => ({ anyOf: [
  { type: "integer", minimum: 0, maximum: 999999, description: "The number of a thing or place from the report." },
  { type: "string", enum: words, description: "The nearest fitting one along the route." }] });
const int = (minimum, maximum, description) => ({ type: "integer", minimum, maximum, ...(description && { description }) });
const num = (minimum, maximum, description) => ({ type: "number", minimum, maximum, ...(description && { description }) });
const bool = (description) => ({ type: "boolean", ...(description && { description }) });
const obj = (properties, required = []) => ({ type: "object", properties, required, additionalProperties: false });
const SPEED_AFTER = num(0, 1, "World speed after the order, 0 (stands still, the default) to 1.");
const MOVE = obj({
  tics: int(1, 175, "How long this move lasts, in tics (1/35 s)."),
  forward: bool(), backward: bool(), strafe_left: bool(), strafe_right: bool(),
  turn_left: bool(), turn_right: bool(), run: bool(), fire: bool(), use: bool(),
  turn: num(-180, 180, "Turn by this many degrees over the move, positive = left, at most 20 per tic."),
  weapon: int(1, 7, "Choose this weapon in the first tic."),
}, ["tics"]);

const SCHEMAS = {
  doom_open: obj({ episode: int(1, 4), map: int(1, 9), skill: int(1, 5, "1 easiest, 3 normal, 5 nightmare.") }),
  doom_look: obj({ session: SESSION, picture: { type: "boolean", default: true, description: "Include the picture (default true)." } }, ["session"]),
  doom_guide: obj({
    session: SESSION, target: target([...WORDS, "off"]),
    hint: { type: "string", maxLength: 200, description: "Short text for the player, at most 80 characters (longer is cut)." },
    outline: { type: "array", maxItems: 8, items: int(0, 999999), description: "Numbers of things to outline, at most 8." },
    outline_attackers: bool("Outline the monsters that are after the player."),
  }, ["session", "target"]),
  doom_move: obj({ session: SESSION, moves: { type: "array", minItems: 1, maxItems: 12, items: MOVE }, speed_after: SPEED_AFTER }, ["session", "moves"]),
  doom_play: obj({
    session: SESSION, goal: { type: "string", enum: ["go", "clear", "health", "armor", "ammo", "weapon", "finish", "hold"] },
    target: target(WORDS), tics: int(35, 700, "Longest time for the goal, in tics (1/35 s)."), speed_after: SPEED_AFTER,
  }, ["session", "goal", "tics"]),
  doom_speed: obj({ session: SESSION, speed: num(0, 1, "0 stands still, 1 is normal.") }, ["session", "speed"]),
  doom_stop: obj({ session: SESSION }, ["session"]),
  doom_sync: obj({
    session: SESSION, page: { type: "string", pattern: UUID },
    have: { type: "array", maxItems: 100, items: { type: "string", maxLength: 40 } },
    answers: { type: "array", maxItems: 100, items: obj({
      id: { type: "string", maxLength: 40 },
      result: obj({ text: { type: "string", maxLength: 100000 }, image: { type: "string", maxLength: 8000000 }, isError: { type: "boolean" } }, ["text"]),
    }, ["id", "result"]) },
  }, ["session", "page", "have", "answers"]),
};
const TITLES = { doom_open: "Play Freedoom", doom_look: "Look at the game", doom_guide: "Guide the player", doom_move: "Play moves",
  doom_play: "Play toward a goal", doom_speed: "Set world speed", doom_stop: "Stop playing", doom_sync: "Game page sync" };
const TOOLS = Object.keys(SCHEMAS).map((name) => ({
  name, title: TITLES[name], description: DESCRIPTIONS[name], inputSchema: SCHEMAS[name],
  annotations: name === "doom_look" ? { readOnlyHint: true, openWorldHint: false }
    : { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  ...(name === "doom_open" && { _meta: { ui: { resourceUri: PAGE_URI } } }),
  ...(name === "doom_sync" && { _meta: { ui: { visibility: ["app"] } } }),
}));

// glue: says in words what a schema allows
function describe(s) {
  if (s.anyOf) return s.anyOf.map(describe).join(" or ");
  const range = s.minimum !== undefined ? ` from ${s.minimum} to ${s.maximum}` : "";
  if (s.type === "integer") return `a whole number${range}`;
  if (s.type === "number") return `a number${range}`;
  if (s.type === "boolean") return "true or false";
  if (s.type === "string" && s.enum) return "one of " + s.enum.map((w) => JSON.stringify(w)).join(", ");
  if (s.type === "string" && s.pattern) return "a UUID like the session that doom_open returned";
  if (s.type === "string") return s.maxLength ? `a text of at most ${s.maxLength} characters` : "a text";
  if (s.type === "array") return `a list of ${s.minItems ?? 0} to ${s.maxItems} items`;
  return "an object";
}

// glue: checks a value against a schema above; returns a sentence or null
function check(s, v, path) {
  if (s.anyOf) return s.anyOf.some((a) => !check(a, v, path)) ? null : `${path} must be ${describe(s)}`;
  const bad = `${path} must be ${describe(s)}`;
  switch (s.type) {
    case "integer": return Number.isInteger(v) && v >= s.minimum && v <= s.maximum ? null : bad;
    case "number": return typeof v === "number" && Number.isFinite(v) && v >= s.minimum && v <= s.maximum ? null : bad;
    case "boolean": return typeof v === "boolean" ? null : bad;
    case "string":
      if (typeof v !== "string" || (s.enum && !s.enum.includes(v)) || (s.pattern && !new RegExp(s.pattern).test(v))) return bad;
      return s.maxLength !== undefined && v.length > s.maxLength ? bad : null;
    case "array":
      if (!Array.isArray(v) || v.length < (s.minItems ?? 0) || v.length > s.maxItems) return bad;
      for (let i = 0; i < v.length; i++) { const e = check(s.items, v[i], `${path}[${i}]`); if (e) return e; }
      return null;
    case "object": {
      if (!v || typeof v !== "object" || Array.isArray(v)) return `${path || "the arguments"} must be an object`;
      const pre = path ? path + "." : "";
      for (const k of Object.keys(v)) if (!(k in s.properties)) return `${pre}${k} is not known here (allowed: ${Object.keys(s.properties).join(", ")})`;
      for (const k of s.required) if (v[k] === undefined) return `${pre}${k} is missing; it must be ${describe(s.properties[k])}`;
      for (const k of Object.keys(v)) { const e = check(s.properties[k], v[k], pre + k); if (e) return e; }
      return null;
    }
  }
  return bad;
}

// glue: tool-specific checks after the schema; returns {args, wait} for the order or {error}
function prepare(name, a) {
  const { session, ...args } = a;
  let tics = 0;
  if (name === "doom_look" && args.picture === undefined) args.picture = true;
  if (name === "doom_guide" && args.hint !== undefined) args.hint = args.hint.slice(0, 80);
  if (name === "doom_move") {
    tics = args.moves.reduce((n, m) => n + m.tics, 0);
    if (tics > 350) return { error: `the moves last ${tics} tics, but one order may last at most 350 tics (10 seconds); split it into several orders` };
  }
  if (name === "doom_play") {
    if (args.goal === "go" && args.target === undefined) return { error: "the goal \"go\" needs a target: a number from the report or a word such as \"exit\"" };
    if (args.goal !== "go" && args.target !== undefined) return { error: `a target is only used with the goal "go", not with "${args.goal}"; leave it out or use "go"` };
    tics = args.tics;
  }
  return { args, wait: Math.ceil(tics * 1000 / 35) + ANSWER_SLACK_MS };
}

// --- HTTP and JSON-RPC ---
// glue: an empty answer with a status
const empty = (status) => new Response(null, { status });
// glue: a JSON answer
const json = (body) => new Response(JSON.stringify(body), { headers: { "Content-Type": "application/json" } });
// glue: a JSON-RPC error to throw
const rpcError = (code, message) => Object.assign(new Error(message), { rpc: code });
// glue: a tool result in words
const textResult = (text, isError = false) => ({ content: [{ type: "text", text }], isError });

const ASSET_TYPES = {
  "freedoom1.wad.gz": { "Content-Type": "application/octet-stream", "Cache-Control": "no-transform" },
  "FREEDOOM-COPYING.txt": { "Content-Type": "text/plain; charset=utf-8" },
  "LICENSE-GPLv2.txt": { "Content-Type": "text/plain; charset=utf-8" },
  "KESTREL-NOTICE.txt": { "Content-Type": "text/plain; charset=utf-8" },
};

// glue: serves a static asset with the headers the page needs
async function asset(request, env, origin, name) {
  if (request.method !== "GET" && request.method !== "HEAD") return empty(405);
  const r = await env.ASSETS.fetch(new Request(`${origin}/${name}`));
  if (!r.ok) return empty(404);
  const headers = new Headers({ "Access-Control-Allow-Origin": "*", ...ASSET_TYPES[name] });
  const length = r.headers.get("Content-Length");
  if (length && !r.headers.get("Content-Encoding")) headers.set("Content-Length", length);
  return new Response(request.method === "HEAD" ? null : r.body, { status: 200, headers });
}

// glue: one JSON-RPC message per POST
async function mcp(request, ctx) {
  const body = await request.text();
  const fail = (id, code, message) => json({ jsonrpc: "2.0", id, error: { code, message } });
  if (body.length > 16e6) return fail(null, -32600, "Message too large");
  let msg;
  try { msg = JSON.parse(body); } catch { return fail(null, -32700, "Parse error"); }
  if (!msg || typeof msg !== "object" || Array.isArray(msg)) return fail(null, -32600, "Invalid request: send one JSON-RPC object per POST");
  if (!("id" in msg) || (msg.method === undefined && ("result" in msg || "error" in msg))) return empty(202);
  if (msg.jsonrpc !== "2.0" || typeof msg.method !== "string") return fail(msg.id ?? null, -32600, "Invalid request");
  const method = Object.hasOwn(METHODS, msg.method) && METHODS[msg.method];
  if (!method) return fail(msg.id, -32601, `Method not found: ${msg.method}`.slice(0, 120));
  try {
    return json({ jsonrpc: "2.0", id: msg.id, result: await method(msg.params ?? {}, ctx) });
  } catch (e) {
    if (e.rpc) return fail(msg.id, e.rpc, e.message);
    throw e;
  }
}

const METHODS = {
  // glue: MCP handshake
  initialize: (p) => ({
    protocolVersion: typeof p.protocolVersion === "string" ? p.protocolVersion : "2025-06-18",
    capabilities: { tools: { listChanged: false }, resources: { listChanged: false },
      extensions: { "io.modelcontextprotocol/ui": { mimeTypes: [PAGE_MIME] } } },
    serverInfo: { name: "doom-companion", title: "Freedoom companion", version: PAGE_HASH },
  }),
  // glue
  ping: () => ({}),
  // glue
  "tools/list": () => ({ tools: TOOLS }),
  // glue
  "resources/list": () => ({ resources: [{ uri: PAGE_URI, name: "doom", title: "Freedoom", mimeType: PAGE_MIME }] }),
  // glue
  "resources/templates/list": () => ({ resourceTemplates: [] }),
  // glue: the page, with the addresses of this server put in
  "resources/read": (p, { origin, secret }) => {
    if (p.uri !== PAGE_URI) throw rpcError(-32002, "Resource not found");
    const text = PAGE_HTML.replaceAll("__WAD_URL__", `${origin}/${secret}/freedoom1.wad.gz`).replaceAll("__MCP_ORIGIN__", origin);
    return { contents: [{ uri: PAGE_URI, mimeType: PAGE_MIME, text,
      _meta: { ui: { csp: { connectDomains: [origin] }, prefersBorder: false, availableDisplayModes: ["inline", "fullscreen"] } } }] };
  },
  "tools/call": callTool,
};

// glue: sends one request to the session's Durable Object
async function toSession(env, session, op, body) {
  const stub = env.SESSIONS.get(env.SESSIONS.idFromName(session.toLowerCase()));
  const r = await stub.fetch(`https://session/${op}`, { method: "POST", body: JSON.stringify(body) });
  if (!r.ok) throw new Error("session object failed");
  return r.json();
}

// glue: checks a tool call, passes it to the session and shapes the answer
async function callTool(p, { env }) {
  const name = p && p.name;
  if (typeof name !== "string" || !Object.hasOwn(SCHEMAS, name)) throw rpcError(-32602, "Unknown tool");
  const a = p.arguments ?? {};
  let error = check(SCHEMAS[name], a, "");
  const order = error ? null : prepare(name, a);
  error ??= order.error;
  if (error && name === "doom_sync") return textResult(`The server refused the game's sync: ${error}. This is a mistake in the build of this app.`, true);
  if (error) return textResult(`${name} was not carried out: ${error}. Correct the arguments and call it again.`, true);
  if (name === "doom_open") return openGame(env, a);
  if (name === "doom_sync") {
    const r = await toSession(env, a.session, "sync", { page: a.page.toLowerCase(), have: a.have, answers: a.answers });
    return { content: [{ type: "text", text: JSON.stringify(r) }], structuredContent: r };
  }
  const r = await toSession(env, a.session, "call", { tool: name, args: order.args, wait: order.wait });
  const content = [{ type: "text", text: r.text }];
  if (typeof r.image === "string" && r.image && !(name === "doom_look" && order.args.picture === false))
    content.push({ type: "image", data: r.image, mimeType: "image/png" });
  return { content, isError: !!r.isError };
}

// glue: doom_open makes a new session
async function openGame(env, a) {
  const s = { session: crypto.randomUUID(), episode: a.episode ?? 1, map: a.map ?? 1, skill: a.skill ?? 3 };
  await toSession(env, s.session, "open", {});
  const text = `session: ${s.session} episode: ${s.episode} map: ${s.map} skill: ${s.skill}\n` +
    "The game is shown in the chat. Call doom_look with this session to see it; play only when the user asks you to.";
  return { content: [{ type: "text", text }], structuredContent: s, _meta: { ui: { resourceUri: PAGE_URI } } };
}

export default {
  // glue: everything lives under /<SECRET>/
  async fetch(request, env) {
    try {
      const url = new URL(request.url), secret = env.SECRET;
      if (!secret || !url.pathname.startsWith(`/${secret}/`)) return empty(404);
      const rest = url.pathname.slice(secret.length + 2);
      if (rest === "mcp") return request.method === "POST" ? await mcp(request, { env, origin: url.origin, secret }) : empty(405);
      if (Object.hasOwn(ASSET_TYPES, rest)) return await asset(request, env, url.origin, rest);
      return empty(404);
    } catch (e) {
      console.error("worker error:", (e && e.name) || "unknown"); // no content is logged
      return empty(500);
    }
  },
};

// --- one Durable Object per game session ---
export class DoomSession {
  // glue
  constructor(ctx, env) {
    this.storage = ctx.storage;
    this.meta = undefined;      // {next, page, pages, seen, contact} in storage under "meta"
    this.orders = new Map();    // id -> {id, tool, args, done}; lives while Claude's call waits
    this.waiters = new Set();   // held syncs
    this.alarmSet = false;
  }

  // glue: routes the worker's requests
  async fetch(request) {
    try {
      const op = new URL(request.url).pathname.slice(1), body = await request.json();
      if (op === "open") return json(await this.open());
      if (op === "call") return json(await this.call(body));
      if (op === "sync") return json(await this.sync(body));
      return empty(404);
    } catch (e) {
      console.error("session error:", (e && e.name) || "unknown");
      return empty(500);
    }
  }

  // glue: loads the session record once
  async load() {
    if (this.meta === undefined) this.meta = (await this.storage.get("meta")) ?? null;
    return this.meta;
  }

  // glue: stores the record and keeps the 1-hour alarm set
  async save() {
    await this.storage.put("meta", this.meta);
    if (!this.alarmSet) {
      if ((await this.storage.getAlarm()) == null) await this.storage.setAlarm(this.meta.contact + SESSION_LIFE_MS);
      this.alarmSet = true;
    }
  }

  // glue: a new session from doom_open; the 15 s count starts now
  async open() {
    const t = now();
    this.meta = { next: 0, page: null, pages: [], seen: t, contact: t };
    await this.save();
    return {};
  }

  // glue: the orders the page doesn't have yet
  pending(have) {
    return [...this.orders.values()].filter((o) => !have.includes(o.id)).map(({ id, tool, args }) => ({ id, tool, args }));
  }

  // glue: holds a sync until an order comes or the time is up
  hold(ms) {
    return new Promise((resolve) => {
      const wake = () => { clearTimer(timer); this.waiters.delete(wake); resolve(); };
      const timer = setTimer(wake, ms);
      this.waiters.add(wake);
    });
  }

  // glue: the page delivers answers and collects orders
  async sync({ page, have, answers }) {
    let m = await this.load();
    const t = now();
    // A page can stay open for days: an unknown session is made again. Ids start high so none repeats.
    if (!m) m = this.meta = { next: t, page: null, pages: [], seen: t, contact: t };
    m.seen = m.contact = t;
    if (m.page !== page) {
      if (m.pages.includes(page)) return { orders: [], replaced: true };
      m.page = page;
      m.pages = [...m.pages, page].slice(-16);
    }
    await this.save();
    for (const a of answers) {
      const o = this.orders.get(a.id);
      if (o) { this.orders.delete(a.id); o.done(a.result); }
    }
    let orders = this.pending(have);
    if (!orders.length && !answers.length) {
      await this.hold(HOLD_MS);
      if (!this.meta) return { orders: [] };
      if (this.meta.page !== page) return { orders: [], replaced: true };
      this.meta.seen = now();
      orders = this.pending(have);
    }
    return { orders };
  }

  // glue: one of Claude's tools waits here for the page's answer
  async call({ tool, args, wait }) {
    const m = await this.load();
    if (!m) return { text: NOT_OPEN, isError: true };
    const t = now();
    if (!this.waiters.size && t - m.seen > NOT_OPEN_MS) return { text: NOT_OPEN, isError: true };
    m.contact = t;
    const id = String(++m.next);
    await this.save();
    return new Promise((resolve) => {
      const timer = setTimer(() => { this.orders.delete(id); resolve({ text: NO_ANSWER, isError: true }); }, wait);
      this.orders.set(id, { id, tool, args, done: (r) => { clearTimer(timer); resolve(r); } });
      for (const w of [...this.waiters]) w();
    });
  }

  // glue: deletes the session after 1 hour without contact
  async alarm() {
    this.alarmSet = false;
    const m = await this.load();
    if (!m) return;
    if (now() - m.contact < SESSION_LIFE_MS) {
      await this.storage.setAlarm(m.contact + SESSION_LIFE_MS);
      this.alarmSet = true;
      return;
    }
    for (const o of this.orders.values()) o.done({ text: GONE, isError: true });
    this.orders.clear();
    await this.storage.deleteAll();
    this.meta = null;
  }
}
