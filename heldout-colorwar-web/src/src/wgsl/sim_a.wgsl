// The passes of the simulation. This one starts each tic and has the frequent tasks: thinking, moving, looking, lights
@compute @workgroup_size(1) fn main() {
  if (g[G_INIT] != 4 || g[G_LOADREQ] != 0 || g[G_FATAL] != 0 || g[G_QUIT] != 0 || g[G_TICDONE] != 0) { return; }
  fuel = g[G_FUEL]; sp = g[G_SP]; R = g[G_R]; clock = g[G_CLOCK];
  if (sp <= STACK) { if (g[G_RUN] <= 0 || g[U_INDONE] == 0) { return; } g[G_RUN] -= 1; sp = STACK; push(OP_TIC, 0, 0, 0); }
  while (sp > STACK && fuel > 0 && g[G_LOADREQ] == 0 && g[G_FATAL] == 0) {
    if (sp > STACK + 6000) { g[G_FATAL] = 9; sp = STACK; break; }
    let op = g[sp - 8]; if (!((op < OPE_MOVE2) || (op >= OPE_PLAY4 && op < OPE_MON2) || (op >= OPE_SPEC2))) { break; }        // a task for one of the other passes
    sp -= 8; A = g[sp + 1]; B = g[sp + 2]; C = g[sp + 3]; D = g[sp + 4]; E = g[sp + 5]; F = g[sp + 6]; H = g[sp + 7]; fuel -= 3;
    if (op < OPE_MON1) {
      if (op < OPE_MOVE1) {
        step_move1(op);
      } else {
        if (op < OPE_MOVE2) {
          step_move2(op);
        } else {
          step_mon1(op);
        }
      }
    } else {
      if (op < OPE_MON2) {
        step_mon2(op);
      } else {
        if (op < OPE_MAIN1) {
          step_main1(op);
        } else {
          step_main2(op);
        }
      }
    }
  }
  g[G_SP] = sp; g[G_R] = R;
}
