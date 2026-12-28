#!/usr/bin/env node
// glue: play through the companion tools from a shell, one order per call, as Claude does over MCP.
//   node test/claude-cli.mjs <log.json> <tool> '<json args>'   gives an order; prints the answer, writes <log>.png
//   node test/claude-cli.mjs <log.json> replay                 replays the log and prints the last answer
// The log holds all orders so far; each call replays them (the engine is deterministic), then gives the new one.
// Between orders the world stands still (no focus), exactly as in the page.
import fs from 'node:fs';
import { Sim } from './sim.mjs';
import { writePng } from './sheet.mjs';

const [logFile, toolName, argText] = process.argv.slice(2);
if (!logFile || !toolName) { console.error('usage: claude-cli.mjs <log.json> <tool> <json args> | replay'); process.exit(2); }
const log = fs.existsSync(logFile) ? JSON.parse(fs.readFileSync(logFile, 'utf8')) : { args: ['-warp', '1', '1', '-skill', '3'], orders: [] };
const s = await new Sim({ args: log.args }).start();
s.ex.set_focus(0);
s.frames(70);
let last = null;
for (const o of log.orders) last = s.order(o.tool, o.args);
if (toolName !== 'replay') {
  const args = argText ? JSON.parse(argText) : {};
  last = s.order(toolName, args);
  log.orders.push({ tool: toolName, args });
  fs.writeFileSync(logFile, JSON.stringify(log, null, 1));
}
if (last) {
  console.log(last.isError ? 'ERROR: ' + last.text : last.text);
  const rgba = new Uint8Array(s.mem.buffer, s.ex.rgba_ptr(), 320 * 200 * 4);
  const rgb = Buffer.alloc(320 * 240 * 3);
  for (let y = 0; y < 240; y++) { const sy = Math.floor(y * 200 / 240); for (let x = 0; x < 320; x++) { const a = (sy * 320 + x) * 4, b = (y * 320 + x) * 3; rgb[b] = rgba[a]; rgb[b + 1] = rgba[a + 1]; rgb[b + 2] = rgba[a + 2]; } }
  writePng(logFile.replace(/\.json$/, '') + '.png', 320, 240, rgb);
}
console.error(`[orders ${log.orders.length}, gametic ${s.gametic}]`);
