// Drives a headless Chrome over its DevTools pipe (no ports). Used for the tests of the page only.
import { spawn } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
export class Chrome {
  constructor(extra = []) {
    const dir = mkdtempSync('/tmp/chrome-');
    this.p = spawn('google-chrome', ['--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-unsafe-swiftshader', '--use-webgpu-adapter=swiftshader',
      '--allow-file-access-from-files', `--user-data-dir=${dir}`, '--remote-debugging-pipe', '--window-size=1280,860', '--autoplay-policy=no-user-gesture-required', ...extra], { stdio: ['ignore', 'ignore', process.env.CHROME_LOG ? 'inherit' : 'ignore', 'pipe', 'pipe'] });
    this.id = 0; this.wait = new Map(); this.log = []; let buf = Buffer.alloc(0);
    this.p.stdio[4].on('data', d => {
      buf = Buffer.concat([buf, d]); let i;
      while ((i = buf.indexOf(0)) >= 0) { const m = JSON.parse(buf.subarray(0, i)); buf = buf.subarray(i + 1); this.got(m); }
    });
  }
  got(m) {
    if (m.id) { const w = this.wait.get(m.id); this.wait.delete(m.id); m.error ? w[1](new Error(JSON.stringify(m.error))) : w[0](m.result); return; }
    if (m.method === 'Runtime.consoleAPICalled') this.log.push(m.params.args.map(a => a.value ?? a.description).join(' '));
    if (m.method === 'Runtime.exceptionThrown') this.log.push('EXCEPTION ' + (m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text));
  }
  raw(method, params = {}, sessionId) { const id = ++this.id; this.p.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + '\0'); return new Promise((a, b) => this.wait.set(id, [a, b])); }
  send(method, params) { return this.raw(method, params, this.s); }
  async open(url) {
    const { targetId } = await this.raw('Target.createTarget', { url: 'about:blank' });
    this.s = (await this.raw('Target.attachToTarget', { targetId, flatten: true })).sessionId;
    await this.send('Runtime.enable'); await this.send('Page.enable'); await this.send('Page.navigate', { url });
  }
  async eval(expression) { const r = await this.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r.result.value; }
  async until(expr, ms = 120000) { const t = Date.now(); for (;;) { const v = await this.eval(expr).catch(() => 0); if (v) return v; if (Date.now() - t > ms) throw new Error('timeout: ' + expr + '\n' + this.log.join('\n')); await new Promise(r => setTimeout(r, 150)); } }
  async shot(file) { const r = await this.send('Page.captureScreenshot', { format: 'png' }); writeFileSync(file, Buffer.from(r.data, 'base64')); }
  async key(code, key, vk, hold = 60) { const k = { code, key, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk }; await this.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...k }); await new Promise(r => setTimeout(r, hold)); await this.send('Input.dispatchKeyEvent', { type: 'keyUp', ...k }); }
  close() { this.p.kill('SIGKILL'); }
}
