// Checks of the page: no WebGPU message, warp/skill from the address, mouse with pointer lock
import {Chrome} from './chrome.mjs'; import {fileURLToPath} from 'node:url'; import path from 'node:path';
const dist = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../dist/index.html'), out = process.argv[2] || '/tmp'; const sl = ms => new Promise(r => setTimeout(r, ms));
{ const c = new Chrome(); await c.open('about:blank'); await c.send('Page.addScriptToEvaluateOnNewDocument', { source: 'Object.defineProperty(Navigator.prototype,"gpu",{get:()=>undefined})' });
  await c.send('Page.navigate', { url: `file://${dist}` }); await sl(2000); console.log('no webgpu:', await c.eval('$("msg").textContent')); c.close(); }
const c = new Chrome(); await c.open(`file://${dist}?iwad=freedoom1.wad&warp=1%203&skill=4`); await c.until('run&&run.status&&$("box").hidden', 300000); await sl(2500);
await c.key('Tab', 'Tab', 9); await sl(1500); await c.shot(`${out}/warp.png`); await c.key('Tab', 'Tab', 9);
const r = await c.eval('JSON.stringify(cv.getBoundingClientRect())'), b = JSON.parse(r), x = b.x + b.width / 2, y = b.y + b.height / 2;
const m = (type, extra = {}) => c.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1, ...extra });
await m('mousePressed'); await m('mouseReleased'); await sl(500); console.log('pointer lock:', await c.eval('document.pointerLockElement===cv'));
await c.shot(`${out}/before-turn.png`);
for (let i = 1; i <= 20; i++) { await c.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x + i * 15, y, button: 'none' }); await sl(30); }
await c.eval('run.mx+=0'); await sl(1500); await c.shot(`${out}/after-turn.png`);
await m('mousePressed'); await sl(400); await m('mouseReleased'); await sl(600); await c.shot(`${out}/mouse-fire.png`);
console.log('events used', await c.eval('run.evdone'), 'errors', await c.eval('JSON.stringify(E.errors)'), c.log.join('|').slice(0, 500)); c.close(); process.exit();
