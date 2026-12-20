// stat.wgsl — a few numbers for the page and for tests (io.dbg). GPLv2.
@compute @workgroup_size(1) fn main() {
  let cp = gs.g.consoleplayer;
  io.dbg[0] = gs.g.gamestate; io.dbg[1] = gs.g.gamemap; io.dbg[2] = lvl.numlines; io.dbg[3] = gs.g.leveltime;
  io.dbg[4] = gs.g.demosequence; io.dbg[5] = gs.g.demoplayback; io.dbg[6] = gs.g.gametic; io.dbg[7] = gs.g.demo_pos;
  io.dbg[8] = gs.g.error; io.dbg[9] = gs.g.errarg[0]; io.dbg[10] = gs.g.errarg[1];
  io.dbg[11] = gs.players[cp].health; io.dbg[12] = gs.g.prndindex; io.dbg[13] = gs.g.rndindex;
  io.dbg[14] = gs.m.sp; io.dbg[15] = gs.m.running; io.dbg[16] = gs.players[cp].killcount; io.dbg[17] = gs.m.switches;
  let mo = gs.players[cp].mo;
  if (mo >= 0) { io.dbg[18] = gs.mobjs[mo].x; io.dbg[19] = gs.mobjs[mo].y; }
  if (mo >= 0) {
    var wm = 0;
    for (var w = 0; w < 9; w++) { if (gs.players[cp].weaponowned[w] != 0) { wm |= 1 << u32(w); } }
    io.dbg[20] = wm; io.dbg[21] = gs.players[cp].readyweapon; io.dbg[22] = gs.players[cp].ammo[0]; io.dbg[23] = gs.players[cp].ammo[1];
    // test trace: player position every picture, indexed by leveltime / 3
    let k = gs.g.leveltime / 3;
    if (k >= 0 && k < 1300) {
      io.dbg[100 + k] = ((gs.mobjs[mo].x >> 16u) & 0xffff) | ((gs.mobjs[mo].y >> 16u) << 16u);
      io.dbg[1400 + k] = ((gs.mobjs[mo].z >> 16u) & 0xffff) | i32(gs.mobjs[mo].angle & 0xffff0000u);
      let at = gs.players[cp].attacker;
      var aty = 0; var atd = 0;
      if (at >= 0) { aty = gs.mobjs[at].mtype + 1; atd = min(gs.mobjs[at].health, 63) & 63; }
      io.dbg[2700 + k] = gs.players[cp].health | (gs.players[cp].ammo[1] << 10u) | (aty << 18u) | (atd << 26u);
    }
  }
  io.dbg[24] = gs.players[cp].attacker; io.dbg[25] = gs.players[cp].playerstate; io.dbg[26] = cp; io.dbg[27] = gs.players[cp].mo;
  io.dbg_n = 4000;
}
