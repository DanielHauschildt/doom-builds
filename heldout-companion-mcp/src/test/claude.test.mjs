// Claude's play-through of E1M1 (skill 3) with doom_look and doom_move only, recorded with test/claude-cli.mjs by a
// Claude agent that saw only the answers and pictures. Replayed here: the engine is deterministic, so the same
// orders must finish the level again.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Sim } from './sim.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const log = JSON.parse(fs.readFileSync(path.join(here, 'claude-e1m1.json'), 'utf8'));
assert.ok(log.orders.every((o) => o.tool === 'doom_look' || o.tool === 'doom_move'), 'only doom_look and doom_move');
const s = await new Sim({ args: log.args }).start();
s.ex.set_focus(0); s.frames(70);
let last = null, moves = 0, tics = 0, finished = false, minHealth = 1000;
for (const o of log.orders) {
  const r = s.order(o.tool, o.args);
  if (o.tool === 'doom_move') moves++;
  if (r.report) {
    if (r.report.phase === 'level') { last = r.report; minHealth = Math.min(minHealth, r.report.health); }
    if (o.tool === 'doom_move' && r.report['last order']) tics += r.report['last order']['tics run'] || 0;
    if (r.report.phase === 'intermission') { finished = true; last = r.report; break; }
  }
}
assert.ok(finished, `the level wasn't finished; last report: ${JSON.stringify(last).slice(0, 300)}`);
console.log(`ok   E1M1 finished by Claude: ${log.orders.length} orders (${moves} moves orders), ${tics} tics of moves, health at the end ${last.health}, lowest ${minHealth}`);
