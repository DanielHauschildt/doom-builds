// Drive headless Chrome over a DevTools pipe (no network needed).
// node tools/cdp_shot.mjs url out.png [w h mobile(0/1) waitSec] [keys "sec:Key,sec:Key"]
import { spawn } from 'child_process'; import fs from 'fs';
const [url, out, w = 960, h = 720, mobile = 0, wait = 8, keys = ''] = process.argv.slice(2);
const ch = spawn('google-chrome', ['--headless=new', '--no-sandbox', '--disable-gpu', '--allow-file-access-from-files',
  '--autoplay-policy=no-user-gesture-required', '--remote-debugging-pipe', 'about:blank'], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
const wr = ch.stdio[3], rd = ch.stdio[4]; let id = 0, buf = ''; const pend = new Map();
rd.on('data', d => { buf += d.toString(); let i; while ((i = buf.indexOf('\0')) >= 0) { const m = JSON.parse(buf.slice(0, i)); buf = buf.slice(i + 1);
  if (m.id && pend.has(m.id)) { pend.get(m.id)(m); pend.delete(m.id); } else if (m.method === 'Runtime.consoleAPICalled') console.log('console:', m.params.args.map(a => a.value ?? a.description).join(' '));
  else if (m.method === 'Runtime.exceptionThrown') console.log('exception:', JSON.stringify(m.params.exceptionDetails).slice(0, 400)); } });
let sid;
const send = (method, params = {}) => new Promise(r => { const m = { id: ++id, method, params }; if (sid) m.sessionId = sid; pend.set(m.id, r); wr.write(JSON.stringify(m) + '\0'); });
const sleep = s => new Promise(r => setTimeout(r, s * 1000));
const t = await send('Target.createTarget', { url: 'about:blank' });
sid = (await send('Target.attachToTarget', { targetId: t.result.targetId, flatten: true })).result.sessionId;
await send('Runtime.enable'); await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', { width: +w, height: +h, deviceScaleFactor: 1, mobile: !!+mobile });
if (+mobile) await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
await send('Page.navigate', { url });
const ev = keys ? keys.split(',').map(s => s.split(':')) : []; let el = 0;
for (const [ts, k] of ev) { await sleep(+ts - el); el = +ts;
  const code = k.length === 1 ? 'Key' + k.toUpperCase() : k; const vk = { Escape: 27, Enter: 13, ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39, Control: 17, ' ': 32 }[k] || k.toUpperCase().charCodeAt(0);
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code: k === ' ' ? 'Space' : code, windowsVirtualKeyCode: vk });
  await sleep(0.15); await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code: k === ' ' ? 'Space' : code, windowsVirtualKeyCode: vk }); }
await sleep(+wait - el);
const r = await send('Page.captureScreenshot', { format: 'png' });
fs.writeFileSync(out, Buffer.from(r.result.data, 'base64')); console.log('wrote', out);
ch.kill();
