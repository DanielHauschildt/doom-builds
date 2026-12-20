// Build script: concatenates WGSL files per pipeline, substitutes named constants,
// and turns spec data/*.json into arrays (dist/tables.bin + constant headers).
// Usage: node src/build.mjs [path/to/spec/data]
// GPLv2 (derived from a description of id Software's GPL DOOM source).
import fs from 'node:fs';
import path from 'node:path';
const here = path.dirname(new URL(import.meta.url).pathname);
const dataDir = process.argv[2] || path.join(here, 'data');
const out = path.join(here, '..', 'dist');
fs.mkdirSync(out, { recursive: true });
const J = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), 'utf8')).data;

const states = J('states.json'), things = J('things.json'), weapons = J('weapons.json');
const sounds = J('sounds.json'), music = J('music.json'), sprites = J('sprites.json');
const texts = J('texts.json'), gamma = J('gamma.json'), rnd = J('random.json');
const sine = J('sine.json'), tangent = J('tangent.json'), atan = J('arctangent.json');
const flags = J('flags.json'), anims = J('animations.json'), switches = J('switches.json');

const ident = (s) => s.toUpperCase().replace(/[^A-Z0-9]+/g, '_').replace(/^_|_$/g, '');
const consts = [];
const C = (name, v) => consts.push(`const ${name}: i32 = ${v | 0};`);

// ---- actions
const actionNames = [...new Set(states.map(s => s.action).filter(Boolean))].sort();
actionNames.forEach((a, i) => C('A_' + ident(a), i + 1));
const actionId = (a) => a ? actionNames.indexOf(a) + 1 : 0;
// ---- states / types / sounds / music / flags / texts
const seen = new Set();
for (const s of states) { let n = 'S_' + ident(s.label); if (seen.has(n)) n += '_' + s.state; seen.add(n); C(n, s.state); }
for (const t of things) C('MT_' + ident(t.label), t.type);
for (const s of sounds) C('SFX_' + ident(s.name), s.sound);
for (const m of music) C('MUS_' + ident(m.name), m.music);
for (const [k, v] of Object.entries(flags)) C('MF_' + ident(k), v);
const textKeys = Object.keys(texts);
textKeys.forEach((k, i) => C('TXT_' + ident(k), i));
{ const pseen = new Set(); textKeys.forEach((k, i) => { const pn = texts[k]['patch name']; if (pn && !pseen.has(pn)) { pseen.add(pn); C('TXTP_' + ident(pn), i); } }); }
C('NUMSTATES', states.length); C('NUMMOBJTYPES', things.length); C('NUMSFX', sounds.length);
sprites.forEach((s, i) => C('SPR_' + s, i));
C('NUMMUSIC', music.length); C('NUMSPRITES', sprites.length); C('NUMTEXTS', textKeys.length);

// ---- tables.bin layout (Int32)
const tab = [];
const at = {};
function put(name, arr) { at[name] = tab.length; C('T_' + name, tab.length); for (const v of arr) tab.push(v | 0); }
put('HDR', new Array(64).fill(0));          // runtime offsets filled by JS (H_* constants)
put('TAN', tangent);                         // tangent directly followed by sine (spec 02 §4)
put('SINE', sine);
put('ATAN', atan);
put('RND', rnd);
put('GAMMA', gamma.flat());
// states: sprite, frame (+0x8000 if bright), tics, action, next, xoff, yoff, pad
const ST = []; for (const s of states) ST.push(s['sprite number'], s.frame | (s['full bright'] ? 0x8000 : 0), s.duration, actionId(s.action), s.next, s['x offset'] | 0, s['y offset'] | 0, 0);
put('STATES', ST); C('STATE_SZ', 8);
// mobjinfo (24 ints)
const sndId = (n) => n ? sounds.findIndex(s => s.name === n) : 0;
const stOf = (o) => o ? o.state : 0;
const MI = [];
for (const t of things) MI.push(t['thing number'] ?? -1, stOf(t['first state']), t.health, stOf(t['see state']), sndId(t['see sound']), t['reaction time'],
  sndId(t['attack sound']), stOf(t['pain state']), t['pain chance'], sndId(t['pain sound']), stOf(t['melee state']), stOf(t['missile state']),
  stOf(t['death state']), stOf(t['gib state']), sndId(t['death sound']), t.speed, t.radius, t.height, t.mass, t.damage, sndId(t['active sound']),
  t.flags, stOf(t['raise state']), 0);
put('MOBJINFO', MI); C('MI_SZ', 24);
// weapons: ammo, upstate, downstate, readystate, atkstate, flashstate, pad, pad
const WI = []; for (const w of weapons) WI.push(w['ammo number'], stOf(w['raise state']), stOf(w['lower state']), stOf(w['ready state']), stOf(w['fire state']), stOf(w['flash state']), 0, 0);
put('WEAPONS', WI); C('WI_SZ', 8);
// sounds: priority, link, pitch, volume change, lump byte offset (runtime), lump size (runtime), pad, pad
const SI = []; for (const s of sounds) SI.push(s.priority, s['plays instead'] ? sndId(s['plays instead']) : 0, s.pitch, s['volume change'], -1, 0, 0, 0);
put('SOUNDS', SI); C('SI_SZ', 8);
fs.writeFileSync(path.join(out, 'tables.bin'), Buffer.from(new Int32Array(tab).buffer));
C('T_STATIC_END', tab.length);

// ---- lump names used by the engine (src/shaders/names.txt) -> G_* constants
const names = fs.readFileSync(path.join(here, 'shaders', 'names.txt'), 'utf8').split(/\s+/).filter(Boolean).map(s => s.toUpperCase());
names.forEach((n, i) => C('G_' + ident(n), i));
C('NUM_GNAMES', names.length);

// ---- data the JS glue needs
const glue = {
  sprites, textKeys, texts: textKeys.map(k => [texts[k].text, texts[k]['patch name']]),
  sounds: sounds.map(s => s.name), music: music.map(m => m.name), anims, switches, names,
  stateCount: states.length, statesAt: at.STATES, weaponsAt: at.WEAPONS, soundsAt: at.SOUNDS, staticEnd: tab.length,
};
fs.writeFileSync(path.join(out, 'glue.json'), JSON.stringify(glue));

// ---- pipelines
const pipes = {};
for (const f of fs.readdirSync(path.join(here, 'shaders')).filter(f => /^pipelines.*\.json$/.test(f)).sort())
  Object.assign(pipes, JSON.parse(fs.readFileSync(path.join(here, 'shaders', f), 'utf8')));
const header = '// generated constants\n' + consts.join('\n') + '\n';
const manifest = {};
for (const [name, files] of Object.entries(pipes)) {
  let src = header;
  for (const f of files) src += `\n// ---- ${f}\n` + fs.readFileSync(path.join(here, 'shaders', f), 'utf8');
  fs.writeFileSync(path.join(out, name + '.wgsl'), src);
  manifest[name] = name + '.wgsl';
}
fs.writeFileSync(path.join(out, 'pipelines.json'), JSON.stringify(manifest));
for (const f of fs.readdirSync(path.join(here, 'web'))) fs.copyFileSync(path.join(here, 'web', f), path.join(out, f));
console.log('built', Object.keys(manifest).length, 'pipelines,', tab.length, 'table ints,', consts.length, 'constants');
