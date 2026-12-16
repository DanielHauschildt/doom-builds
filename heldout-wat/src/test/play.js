// scripted interactive session: play.js iwad script outdir ; script tokens: key names, +key/-key, number = run tics, @name = dump frame
const fs = require('fs'), path = require('path'), root = path.join(__dirname, '..');
let X; const env = { error(p, n, a) { throw Error('I_Error ' + Buffer.from(new Uint8Array(X.memory.buffer, p, n)) + ' ' + a); }, log() {} };
X = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(root, 'doom.wasm'))), { env }).exports;
const put = b => { const p = X.alloc(b.length); new Uint8Array(X.memory.buffer, p, b.length).set(b); return p; };
const f = process.argv[2], w = fs.readFileSync(f), nm = put(Buffer.from(path.basename(f) + '\0'.repeat(17)));
X.add_file(put(w), w.length, nm); X.init(nm); X.starttitle();
const K = { right: 0xae, left: 0xac, up: 0xad, down: 0xaf, esc: 27, enter: 13, tab: 9, shift: 182, ctrl: 157, alt: 184, space: 32, bksp: 127, pause: 255, f1: 187, f5: 191, f11: 215 };
const code = s => K[s] || s.charCodeAt(0);
const run = n => { while (n--) { X.tic(); X.display(); X.mix(315); } };
for (const t of process.argv[3].split(/\s+/)) {
  if (/^\d\d+$|^=\d+$/.test(t)) run(+t.replace('=', ''));
  else if (t[0] === '@') fs.writeFileSync(path.join(process.argv[4], t.slice(1) + '.bin'), Buffer.concat([new Uint8Array(X.memory.buffer, X.screen.value, 64000), new Uint8Array(X.memory.buffer, X.framepal(), 768)]));
  else if (t[0] === '+' ) X.key(1, code(t.slice(1)));
  else if (t[0] === '-' && t.length > 1) X.key(0, code(t.slice(1)));
  else if (t.startsWith('"')) for (const c of t.slice(1)) { X.key(1, code(c)); X.key(0, code(c)); run(1); }
  else { X.key(1, code(t)); X.key(0, code(t)); run(1); }
}
