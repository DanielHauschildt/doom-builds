// Companion rules through the engine alone (simulated clock, like the page): the world stands still between
// orders, a key ends a takeover mid-move, a 350-tic order ends in time when the page is woken once per second,
// each tool answers focused and unfocused.
import assert from 'node:assert/strict';
import { Sim } from './sim.mjs';

let failed = 0;
async function test(name, fn) {
  try { await fn(); console.log(`ok   ${name}`); } catch (e) { failed++; console.log(`FAIL ${name}\n     ${e.stack.split('\n').slice(0, 3).join('\n     ')}`); }
}
const ended = (r) => r.report && r.report['last order'] && r.report['last order'].ended;

await test('the world stands still between orders (no focus)', async () => {
  const s = await new Sim().start();
  s.ex.set_focus(0); s.frames(70); // a hold begins once the level has been seen (after the melt)
  const g0 = s.gametic; s.frames(300);
  assert.equal(s.gametic, g0, 'world ran without an order');
  const r = s.order('doom_move', { moves: [{ tics: 20, forward: true }] });
  assert.ok(!r.isError, r.text);
  const g1 = s.gametic; assert.ok(g1 - g0 >= 20 && g1 - g0 <= 22, `move ran ${g1 - g0} tics`);
  s.frames(300);
  assert.equal(s.gametic, g1, 'world ran on after the order');
});

await test('a key ends a takeover mid-move', async () => {
  const s = await new Sim().start();
  s.marshal('doom_play', { goal: 'go', target: 'exit', tics: 350 });
  assert.equal(s.ex.order_begin(), 1);
  const g0 = s.gametic; s.frames(40);
  s.ex.post_event(0, 0xad, 0, 0); // key down: up arrow
  let n = 0, done = 0; while (!(done = s.ex.order_done()) && n++ < 10) s.frames(1);
  s.ex.post_event(1, 0xad, 0, 0);
  assert.ok(done, 'order did not end on the key');
  const r = s.parse(s.text(s.ex.answer_run_ptr(), s.ex.answer_run_len.value));
  assert.match(String(ended(r)), /player took over/);
  assert.ok(s.gametic - g0 < 60, `ran ${s.gametic - g0} tics`);
});

await test('a 350-tic order ends in time when woken once per second', async () => {
  const s = await new Sim().start();
  s.ex.set_focus(0);
  s.marshal('doom_play', { goal: 'go', target: 'exit', tics: 350 });
  assert.equal(s.ex.order_begin(), 1);
  const g0 = s.gametic; let wakes = 0, done = 0;
  while (!(done = s.ex.order_done()) && wakes < 30) { s.now += 1000; s.ex.frame(s.now); wakes++; }
  assert.ok(done, 'no answer after 30 wakes');
  assert.ok(wakes <= 15, `took ${wakes} s; the order's time is 10 s, the server waits 20 s`);
  assert.equal(s.gametic - g0, 350);
});

for (const focus of [0, 1]) {
  await test(`every tool answers (${focus ? 'focused' : 'unfocused'})`, async () => {
    const s = await new Sim().start();
    s.ex.set_focus(focus);
    const look = s.order('doom_look', {});
    assert.equal(look.report.phase, 'level');
    assert.equal(s.order('doom_look', { picture: false }).report.phase, 'level');
    const g = s.order('doom_guide', { target: 'exit', hint: 'this way', outline: [1, 2] });
    assert.ok(!g.isError && g.report.guide, g.text);
    assert.ok(!s.order('doom_guide', { target: 'off' }).isError);
    assert.ok(/Nothing to stop/.test(s.order('doom_stop').text));
    const m = s.order('doom_move', { moves: [{ tics: 10, forward: true, run: true }, { tics: 5, turn: 45 }, { tics: 3, fire: true }], speed_after: 0.5 });
    assert.ok(!m.isError && m.report['last order'], m.text);
    const sp = s.order('doom_speed', { speed: 1 });
    assert.ok(!sp.isError, sp.text);
    const p = s.order('doom_play', { goal: 'clear', tics: 70 });
    assert.ok(!p.isError && ended(p), p.text);
    for (const goal of ['health', 'armor', 'ammo', 'weapon', 'hold', 'finish']) {
      const q = s.order('doom_play', { goal, tics: 35 });
      assert.ok(!q.isError, `${goal}: ${q.text}`);
    }
    const bad = s.order('doom_guide', { target: 99999 });
    assert.ok(bad.isError, 'an unknown target number was accepted');
  });
}

await test('report wording: a move answers with what happened', async () => {
  const s = await new Sim().start();
  const r = s.order('doom_move', { moves: [{ tics: 35, forward: true, run: true }] });
  const lo = r.report['last order'];
  assert.equal(lo.kind, 'moves');
  assert.ok('moved units' in lo || 'tics run' in lo, JSON.stringify(lo));
});

if (failed) { console.log(`${failed} companion test(s) failed`); process.exit(1); }
console.log('companion tests passed');
