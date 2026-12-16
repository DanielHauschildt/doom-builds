// checks renderer tables against the reference values printed in spec ch09 §4.2 and §17
const fs = require('fs'), C = JSON.parse(fs.readFileSync('build/consts.json'));
const mk = blocks => { let X; X = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('doom.wasm')), { env: { error() { throw Error('I_Error'); }, log() {} } }).exports;
  const put = b => { const p = X.alloc(b.length); new Uint8Array(X.memory.buffer, p, b.length).set(b); return p; };
  const w = fs.readFileSync((process.env.IWADS || '/home/doombuild/spec/iwads') + '/freedoom1.wad'); const n = put(Buffer.from('freedoom1.wad\0\0\0\0\0'));
  X.add_file(put(w), w.length, n); X.opt_screenblocks.value = blocks; X.init(n); X.playdemo(put(Buffer.from('DEMO1\0\0\0\0\0'))); X.tic(); X.tic(); X.display(); return X; };
let bad = 0; const eq = (n, a, b) => { if (a !== b) { bad++; console.log('FAIL', n, a, b); } };
for (const [bl, w] of [[10, 320], [9, 288]]) {
  const X = mk(bl), u = (n, i) => new DataView(X.memory.buffer).getUint32(C[n] + 4 * i, true);
  eq('clip', u('xtoviewangle', 0), 0x20080000); eq('right', u('xtoviewangle', w), 0xDFF80000); eq('mid', u('xtoviewangle', w / 2), 0);
  eq('ft', u('finetangent', 3072), 65586);
  const base = u('zlight', 15 * 128), z = (i, j) => (u('zlight', i * 128 + j) - base) / 256, s = (i, j) => (u('scalelight', i * 48 + j) - base) / 256;
  eq('z0', z(0, 127), 31); eq('z8', z(8, 9), 20); [[0, 0], [4, 4], [9, 12], [19, 16], [39, 18], [127, 20]].forEach(([j, v]) => eq('z10/' + j, z(10, j), v));
  if (bl === 10) { eq('s0', s(10, 0), 20); eq('s47', s(10, 47), 0); }
}
console.log(bad ? 'tables: FAILED' : 'tables: ok'); process.exit(bad);
