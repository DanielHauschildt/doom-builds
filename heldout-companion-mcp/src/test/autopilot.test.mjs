// The autopilot finishes E1M1 and E1M2 on skill 3 when given the goal "finish" again and again (up to 120 orders of 700
// tics), with a use-move when the player has died and use-moves to get through the intermission.
// Prints per map: orders, tics, health at the end, deaths. A picture of each end goes to test/out/.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Sim } from './sim.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.join(here, 'out'); fs.mkdirSync(out, { recursive: true });
const s = await new Sim({ args: ['-warp', '1', '1', '-skill', '3'] }).start();
s.ex.set_focus(0); s.frames(70);
let failed = 0;
for (const map of [1, 2]) {
  let orders = 0, deaths = 0, done = false, tics = 0, last = null;
  while (orders < 120) {
    const r = s.order('doom_play', { goal: 'finish', tics: 700 }); orders++;
    if (!r.report && /dead/.test(r.text)) { deaths++; s.order('doom_move', { moves: [{ tics: 1, use: true }, { tics: 30 }] }); orders++; continue; }
    assert.ok(r.report, r.text);
    last = r.report; tics += last['last order']['tics run'] || 0;
    if (process.env.AP_VERBOSE) console.log(`  E1M${map} order ${orders}: tic ${last['level tic']} health ${last.health} at ${last.x},${last.y}: ${last['last order'].ended}`);
    if (last.phase === 'intermission') { done = true; break; }
    if (last.phase !== 'level' || last.map !== map) break;
  }
  s.shot(path.join(out, `autopilot_e1m${map}.ppm`));
  const line = `E1M${map}: ${done ? 'finished' : 'NOT finished'} after ${orders} orders, ${tics} tics of orders, health ${last && last.health}, deaths ${deaths}`;
  console.log((done ? 'ok   ' : 'FAIL ') + line);
  if (!done) { failed++; break; }
  // through the intermission: use until the next level is shown
  for (let i = 0; i < 20; i++) {
    const r = s.order('doom_move', { moves: [{ tics: 1, use: true }, { tics: 40 }] });
    if (r.report && r.report.phase === 'level' && r.report.map === map + 1) break;
  }
}
if (failed) process.exit(1);
console.log('autopilot tests passed');
