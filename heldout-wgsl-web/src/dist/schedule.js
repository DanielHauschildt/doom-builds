// Dispatch schedule: [pipeline, parameter slot (mode + 16*k), workgroups x, workgroups y].
// Pipelines missing from the build are skipped. Order of one frame (spec 01 §3.5):
// time steps/commands -> up to 3 tics (A: pending changes, setup: level load, B: commands + level, C: UI tickers + clock)
// -> sound -> picture (UI before the 3D view, 3D view, UI after it, melt).
(function () {
  const s = [['events', 0, 1]];
  // the simulation machine is spread over 7 pipelines (simm0..6); each round lets every group run until the
  // function on top of the stack belongs to another group (src/shaders/sim_machine.wgsl)
  const ROUNDS = 8;   // a tic that needs more continues in the next slot or picture
  for (let k = 0; k < 3; k++) {
    s.push(['sim', 1 + 16 * k, 1], ['setup', 0, 1], ['sim', 2 + 16 * k, 1]);
    for (let r = 0; r < ROUNDS; r++) for (let g = 0; g < 7; g++) s.push(['simm' + g, 0, 1]);
    s.push(['uitic', 3 + 16 * k, 1]);
  }
  s.push(['sound', 0, 1], ['mix', 1, 16]);
  for (const e of (window.UI_SCHEDULE_PRE || [])) s.push(e);
  for (const e of (window.R_SCHEDULE || [])) s.push(e);
  for (const e of (window.UI_SCHEDULE_POST || [])) s.push(e);
  if (!window.UI_SCHEDULE_POST) s.push(['probe', 0, 1]);
  s.push(['stat', 0, 1]);
  window.ENGINE_SCHEDULE = s;
})();
