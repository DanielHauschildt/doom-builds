// Second pass of the simulation: shots, players, weapons
@compute @workgroup_size(1) fn main() {
  if (g[G_INIT] != 4 || g[G_LOADREQ] != 0 || g[G_FATAL] != 0 || g[G_QUIT] != 0 || g[G_TICDONE] != 0) { return; }
  fuel = g[G_FUEL]; sp = g[G_SP]; R = g[G_R]; clock = g[G_CLOCK];
  while (sp > STACK && fuel > 0 && g[G_LOADREQ] == 0 && g[G_FATAL] == 0) {
    if (sp > STACK + 6000) { g[G_FATAL] = 9; sp = STACK; break; }
    let op = g[sp - 8]; if (!((op >= OPE_MOVE2 && op < OPE_PLAY4))) { break; }        // a task for one of the other passes
    sp -= 8; A = g[sp + 1]; B = g[sp + 2]; C = g[sp + 3]; D = g[sp + 4]; E = g[sp + 5]; F = g[sp + 6]; H = g[sp + 7]; fuel -= 3;
    if (op < OPE_PLAY1) {
      if (op < OPE_MOVE3) {
        step_move3(op);
      } else {
        step_play1(op);
      }
    } else {
      if (op < OPE_PLAY2) {
        step_play2(op);
      } else {
        if (op < OPE_PLAY3) {
          step_play3(op);
        } else {
          step_play4(op);
        }
      }
    }
  }
  g[G_SP] = sp; g[G_R] = R;
}
