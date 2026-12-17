// State hashes of recordings in the page (headless Chrome): node tools/hash-test.mjs <outdir> 1:1 2:3 ...  -> <outdir>/c<wad><demo>
import {Chrome} from './chrome.mjs'; import {fileURLToPath} from 'node:url'; import path from 'node:path'; import fs from 'node:fs';
const dist = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../dist/index.html'), [out, ...list] = process.argv.slice(2);
await Promise.all(list.map(async x => { const [w, d] = x.split(':'), c = new Chrome(), t = Date.now();
  await c.open(`file://${dist}?iwad=freedoom${w}.wad&demo=demo${d}&hash`); await c.until('run&&(run.finished||run.over)', 3000000);
  fs.writeFileSync(`${out}/c${w}${d}`, await c.eval('run.hashes.join("\\n")+"\\n"')); console.log(w, d, await c.eval('$("msg").textContent'), (Date.now() - t) / 1000 | 0, 's'); c.close(); }));
process.exit();
