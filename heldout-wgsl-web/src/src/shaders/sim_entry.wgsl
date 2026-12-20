// sim_entry.wgsl — entry point of the "sim" pipeline (tic parts A and B). GPLv2.
const F_TICBODY: i32 = 52;
@compute @workgroup_size(1) fn main() {
  if (gs.g.error != 0) { return; }
  if (prm.mode == 1) {
    // a tic may still be running from the last slot or picture: it finishes first
    if (gs.m.tphase != 0 || gs.m.tdone >= gs.g.ntics) { return; }
    tic_part_a();
    gs.m.tphase = 1;
  } else if (prm.mode == 2) {
    if (gs.g.levelload == 2) { gs.g.levelload = 0; }
    if (gs.m.tphase != 1 || gs.g.levelload != 0) { return; }
    gs.m.tphase = 2;
    // start the machine with the body of the tic; the group pipelines run it (sim_machine.wgsl)
    gs.m.sp = 0; gs.m.f[0] = F_TICBODY; gs.m.pc[0] = 0;
    for (var i = 0; i < 16; i++) { gs.m.l[i] = 0; }
    gs.m.running = 1;
  }
  io.error = gs.g.error; io.errarg[0] = gs.g.errarg[0]; io.errarg[1] = gs.g.errarg[1];
}
