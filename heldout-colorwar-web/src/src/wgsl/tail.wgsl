// the last step of a round: the game clock goes on once everything of the tic is done
@compute @workgroup_size(1) fn main() { if (g[G_TICDONE] == 3) { g[G_TICDONE] = 0; g[U_INDONE] = 0; g[G_GAMECLOCK] += 1; } }
