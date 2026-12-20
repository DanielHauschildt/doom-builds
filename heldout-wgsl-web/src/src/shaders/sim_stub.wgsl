// sim_stub.wgsl — temporary level ticker. GPLv2.
fn p_ticker() {
  if (gs.g.paused != 0) { return; }
  gs.g.leveltime += 1;
}
fn net_reborns() { gs.g.reborn_req = 0; }
