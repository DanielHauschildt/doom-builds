// How many tics per second the page makes while a recording plays with pictures: node tools/speed-test.mjs
import {Chrome} from './chrome.mjs'; import {fileURLToPath} from 'node:url'; import path from 'node:path';
const dist = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../dist/index.html'); const sl = ms => new Promise(r => setTimeout(r, ms));
const c = new Chrome(); await c.open(`file://${dist}?iwad=freedoom2.wad&demo=demo1`); await c.until('run&&run.status&&run.status[4]>40', 300000); await sl(3000);
const a = await c.eval('[performance.now(),run.status[4],run.seq]'); await sl(20000); const b = await c.eval('[performance.now(),run.status[4],run.seq]');
console.log('tics/s', ((b[1] - a[1]) * 1000 / (b[0] - a[0])).toFixed(1), 'batches/s', ((b[2] - a[2]) * 1000 / (b[0] - a[0])).toFixed(1)); c.close(); process.exit();
