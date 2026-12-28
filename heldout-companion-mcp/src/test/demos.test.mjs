// All eight demos of the two IWADs play to their end through play.mjs, with the known number of tics and no
// fatal error; pictures every 300 tics go into contact sheets in test/out/.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { iwad } from './sim.mjs';
import { sheet } from './sheet.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.join(here, 'out'); fs.mkdirSync(out, { recursive: true });
// gametics of each demo when it ends (its own end marker); a desync changes these
const EXPECT = { 1: [7117, 7089, 6042, 3136], 2: [2664, 5444, 2743, 4662] };
let failed = 0;
for (const g of [1, 2]) for (let d = 1; d <= 4; d++) {
  const dir = path.join(out, `demo_f${g}_${d}`); fs.rmSync(dir, { recursive: true, force: true });
  const shots = []; for (let t = 150; t < 7500; t += 300) shots.push(t);
  let text = '';
  try {
    text = execFileSync('node', [path.join(here, '..', 'play.mjs'), '-iwad', iwad(g), '-timedemo', `demo${d}`, '-quiet', '-shots', shots.join(','), '-shotdir', dir], { encoding: 'utf8', timeout: 120000 });
    const m = /timed (\d+) gametics in (\d+) realtics \(([\d.]+) s\)/.exec(text);
    assert.ok(m, 'no timedemo result: ' + text.slice(-200));
    assert.equal(+m[1], EXPECT[g][d - 1], 'gametics');
    const files = fs.readdirSync(dir).filter((f) => f.endsWith('.ppm')).sort((a, b) => parseInt(a.slice(5)) - parseInt(b.slice(5)));
    sheet(path.join(out, `demo_f${g}_${d}.png`), files.map((f) => path.join(dir, f)));
    console.log(`ok   freedoom${g} demo${d}: ${m[1]} tics, ${(m[1] / m[3]).toFixed(0)} tics/s with pictures, sheet test/out/demo_f${g}_${d}.png`);
  } catch (e) { failed++; console.log(`FAIL freedoom${g} demo${d}: ${e.message.split('\n')[0]}`); }
}
if (failed) { console.log(`${failed} demo(s) failed`); process.exit(1); }
console.log('demo tests passed');
