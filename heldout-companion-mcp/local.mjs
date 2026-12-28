#!/usr/bin/env node
// Runs the companion app on your own computer, without Cloudflare and without packages.
//
//   node local.mjs           builds the game if needed, then serves MCP over HTTP on this computer
//   node local.mjs --stdio   the same server for Claude Desktop, which starts it by itself
//   node local.mjs --build   builds again
//
// This file isn't part of the agent's build: src/ is unchanged. It only stands in for what Cloudflare
// provides (HTTP, one object per game, static files). PORT changes the port.
import http from "node:http";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gzipSync, inflateRawSync } from "node:zlib";

const HERE = dirname(fileURLToPath(import.meta.url)), SRC = join(HERE, "src"), DIST = join(SRC, "dist");
const WAD = join(SRC, "build", "freedoom1.wad.gz");
const WAD_ZIP = "https://github.com/freedoom/freedoom/releases/download/v0.13.0/freedoom-0.13.0.zip";
const WAD_SHA256 = "7323bcc168c5a45ff10749b339960e98314740a734c30d4b9f3337001f9e703d";
const PORT = Number(process.env.PORT || 8666), ORIGIN = `http://127.0.0.1:${PORT}`, KEY = "doom";
const STDIO = process.argv.includes("--stdio");
const say = (text) => console.error(text); // stdout belongs to MCP in --stdio mode

function stop(text) { say(text); process.exit(1); }

// --- setup: build the game, fetch Freedoom ---
function build() {
  const missing = ["python3", "wat2wasm", "wasm-validate"].filter((c) => spawnSync(c, ["--version"]).error);
  if (missing.length) stop(`Missing: ${missing.join(", ")}. Install Python 3 and wabt (macOS: brew install wabt, Debian/Ubuntu: apt install wabt).`);
  say("Building the game…");
  const r = spawnSync("sh", [join(SRC, "build.sh")], { stdio: ["ignore", "ignore", "inherit"] });
  if (r.status !== 0) stop("The build failed.");
}

// One file out of a zip archive.
function unzip(zip, name) {
  let p = zip.lastIndexOf(Buffer.from("PK\x05\x06", "latin1"));
  if (p < 0) throw new Error("not a zip file");
  const count = zip.readUInt16LE(p + 10);
  p = zip.readUInt32LE(p + 16);
  for (let i = 0; i < count; i++) {
    const method = zip.readUInt16LE(p + 10), size = zip.readUInt32LE(p + 20), n = zip.readUInt16LE(p + 28);
    if (zip.toString("utf8", p + 46, p + 46 + n).endsWith("/" + name)) {
      const at = zip.readUInt32LE(p + 42), from = at + 30 + zip.readUInt16LE(at + 26) + zip.readUInt16LE(at + 28);
      const data = zip.subarray(from, from + size);
      return method === 0 ? data : inflateRawSync(data);
    }
    p += 46 + n + zip.readUInt16LE(p + 30) + zip.readUInt16LE(p + 32);
  }
  throw new Error(`${name} is not in the zip file`);
}

async function fetchWad() {
  say("Downloading Freedoom 0.13 (24 MB, once)…");
  const r = await fetch(WAD_ZIP);
  if (!r.ok) stop(`Freedoom could not be downloaded (${r.status}).`);
  const wad = unzip(Buffer.from(await r.arrayBuffer()), "freedoom1.wad");
  if (createHash("sha256").update(wad).digest("hex") !== WAD_SHA256) stop("The downloaded game file is not the expected one.");
  mkdirSync(dirname(WAD), { recursive: true });
  writeFileSync(WAD + ".part", gzipSync(wad, { level: 9 }));
  renameSync(WAD + ".part", WAD);
}

const built = existsSync(join(DIST, "worker.mjs")) && existsSync(join(DIST, "page.mjs"));
if (STDIO && !(built && existsSync(WAD))) stop(`Not set up yet. Run this once in a terminal: node "${join(HERE, "local.mjs")}"`);
if (!built || process.argv.includes("--build")) build();
if (!existsSync(WAD)) await fetchWad();

// --- stand-ins for Cloudflare ---
const { default: worker, DoomSession } = await import(pathToFileURL(join(DIST, "worker.mjs")).href);
const wadBytes = readFileSync(WAD);

function storage(alarm) {
  const m = new Map(); let at = null, timer;
  return {
    async get(k) { return m.has(k) ? structuredClone(m.get(k)) : undefined; },
    async put(k, v) { m.set(k, structuredClone(v)); },
    async deleteAll() { m.clear(); },
    async getAlarm() { return at; },
    async setAlarm(t) { at = t; clearTimeout(timer); timer = setTimeout(() => { at = null; alarm(); }, Math.max(0, t - Date.now())); timer.unref(); },
  };
}
const games = new Map();
const env = {
  SECRET: KEY,
  ASSETS: {
    async fetch(request) {
      const name = new URL(request.url).pathname.slice(1);
      if (name === "freedoom1.wad.gz") return new Response(wadBytes, { headers: { "Content-Length": String(wadBytes.length) } });
      const file = join(DIST, "assets", name);
      return /^[\w.-]+$/.test(name) && existsSync(file) ? new Response(readFileSync(file)) : new Response(null, { status: 404 });
    },
  },
  SESSIONS: {
    idFromName: (name) => name,
    get(name) {
      if (!games.has(name)) {
        const game = new DoomSession({ storage: storage(async () => { await game.alarm(); if (!game.meta) games.delete(name); }) }, env);
        games.set(name, game);
      }
      return { fetch: (url, init) => games.get(name).fetch(new Request(url, init)) };
    },
  },
};

// --- the game file through MCP ---
// The page loads the game file from this server. Where the app blocks addresses on this computer,
// it gets the file in pieces from one more tool, which only the page can see.
const PIECE = 512 * 1024;
const FILE_TOOL = {
  name: "doom_file", title: "Game file", description: "Only for the game page: a piece of the game file.",
  inputSchema: { type: "object", properties: { offset: { type: "integer", minimum: 0 } }, required: ["offset"], additionalProperties: false },
  annotations: { readOnlyHint: true, openWorldHint: false }, _meta: { ui: { visibility: ["app"] } },
};
const LOADER = `<script>(() => {
  const file = ${JSON.stringify(`${ORIGIN}/${KEY}/freedoom1.wad.gz`)}, real = window.fetch.bind(window);
  let n = 0;
  const piece = (offset) => new Promise((res, rej) => {
    const id = "file-" + ++n, end = (f, v) => { clearTimeout(t); removeEventListener("message", on); f(v); };
    const on = (e) => {
      if (e.source !== parent || !e.data || e.data.id !== id) return;
      const r = e.data.result;
      r && !r.isError ? end(res, Uint8Array.from(atob(r.content[0].text), (c) => c.charCodeAt(0))) : end(rej, new Error("no file"));
    };
    const t = setTimeout(() => end(rej, new Error("no answer")), 20000);
    addEventListener("message", on);
    parent.postMessage({ jsonrpc: "2.0", id, method: "tools/call", params: { name: "doom_file", arguments: { offset } } }, "*");
  });
  window.fetch = async (url, init) => {
    if (url !== file) return real(url, init);
    const stop = new AbortController(), t = setTimeout(() => stop.abort(), 4000);
    try { const r = await real(url, { signal: stop.signal }); if (r.ok) return r; } catch (e) {} finally { clearTimeout(t); }
    let at = 0;
    const first = await piece(0);
    return new Response(new ReadableStream({ async pull(c) {
      const p = at ? await piece(at) : first;
      at += p.length;
      if (p.length) c.enqueue(p);
      if (at >= ${wadBytes.length}) c.close();
    } }), { headers: { "Content-Length": "${wadBytes.length}" } });
  };
})();</script>`;

// One MCP message in, one answer out (null for notifications).
async function answer(text) {
  let msg; try { msg = JSON.parse(text); } catch {}
  if (msg?.method === "tools/call" && msg.params?.name === FILE_TOOL.name && msg.id !== undefined) {
    const at = msg.params.arguments?.offset, good = Number.isInteger(at) && at >= 0;
    const result = good ? { content: [{ type: "text", text: wadBytes.toString("base64", at, at + PIECE) }] }
      : { content: [{ type: "text", text: "offset must be a whole number from 0" }], isError: true };
    return { jsonrpc: "2.0", id: msg.id, result };
  }
  const r = await worker.fetch(new Request(`${ORIGIN}/${KEY}/mcp`, { method: "POST", body: text }), env);
  if (r.status === 202) return null;
  if (!r.ok) return { jsonrpc: "2.0", id: msg?.id ?? null, error: { code: -32603, message: "Internal error" } };
  const out = await r.json();
  if (msg?.method === "tools/list" && out.result) out.result.tools = [...out.result.tools, FILE_TOOL];
  if (msg?.method === "resources/read" && out.result) for (const c of out.result.contents) c.text = c.text.replace("<script", () => LOADER + "<script");
  return out;
}

// --- HTTP, only on this computer ---
const LOCAL = /^(127\.0\.0\.1|localhost)(:\d+)?$/;
const server = http.createServer(async (req, res) => {
  try {
    // Web pages from elsewhere must not reach the game.
    const from = req.headers.origin;
    if (!LOCAL.test(req.headers.host ?? "") || (req.method === "POST" && /^https?:/.test(from ?? "") && !LOCAL.test(new URL(from).host))) return void res.writeHead(403).end();
    const path = new URL(req.url, ORIGIN).pathname;
    if (req.method === "POST" && path === `/${KEY}/mcp`) {
      const parts = []; let size = 0;
      for await (const p of req) { size += p.length; if (size > 16e6) return void res.writeHead(413).end(); parts.push(p); }
      const out = await answer(Buffer.concat(parts).toString());
      return void (out ? res.writeHead(200, { "Content-Type": "application/json" }).end(JSON.stringify(out)) : res.writeHead(202).end());
    }
    const r = await worker.fetch(new Request(ORIGIN + path, { method: req.method }), env);
    res.writeHead(r.status, Object.fromEntries(r.headers));
    res.end(Buffer.from(await r.arrayBuffer()));
  } catch (e) {
    say(`request failed: ${e.message}`);
    if (!res.headersSent) res.writeHead(500);
    res.end();
  }
});
server.on("error", (e) => {
  if (!STDIO) stop(e.code === "EADDRINUSE" ? `Port ${PORT} is in use. Try: PORT=8667 node local.mjs` : e.message);
  say(`No HTTP server (${e.code}); the page gets the game file through MCP.`);
});
server.listen(PORT, "127.0.0.1", () => {
  if (STDIO) return;
  const config = { mcpServers: { doom: { command: process.execPath, args: [join(HERE, "local.mjs"), "--stdio"] } } };
  say(`\nMCP over HTTP: ${ORIGIN}/${KEY}/mcp   (Ctrl+C stops it)\n\nFor Claude Desktop, put this in claude_desktop_config.json; it then starts the server by itself:\n`);
  console.log(JSON.stringify(config, null, 2));
});

// --- stdio: one JSON message per line ---
if (STDIO) {
  const open = new Set();
  const lines = createInterface({ input: process.stdin });
  lines.on("line", (line) => {
    if (!line.trim()) return;
    const p = answer(line).then((out) => { if (out) process.stdout.write(JSON.stringify(out) + "\n"); }, (e) => say(`message failed: ${e.message}`));
    open.add(p); p.finally(() => open.delete(p));
  });
  lines.on("close", async () => { await Promise.allSettled(open); process.exit(0); });
}
