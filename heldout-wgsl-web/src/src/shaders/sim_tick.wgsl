// sim_tick.wgsl — one tic of a level (P_Ticker, spec 04 §1) and rebirth in a network game (spec 04 §7.2, §7.3). GPLv2.

const F_REBORN: i32 = 43;

// locals: 0 = player index or current thinker node
fn m_ticker() {
  var pc = gs.m.pc[gs.m.sp];
  for (var g = 0; g < 2 * NUMTHINKERNODES + 16; g++) {
    switch (pc) {
      case 0: {
        if (gs.g.paused != 0) { ret(0); return; }
        if (gs.g.netgame == 0 && gs.ui.menuactive != 0 && gs.g.demoplayback == 0
            && gs.players[gs.g.consoleplayer].viewz != 1) { ret(0); return; }
        SL(0, 0); pc = 1;
      }
      case 1: {   // players
        let i = L(0);
        if (i >= MAXPLAYERS) { SL(0, gs.thinker_next[0]); pc = 3; continue; }
        SL(0, i + 1);
        if (gs.g.playeringame[i] != 0) { call(F_PLAYERTHINK, 1, i, 0, 0, 0); return; }
      }
      case 2: {   // after a thinker's turn
        SL(0, gs.thinker_next[L(0)]); pc = 3;
      }
      case 3: {   // thinkers in order of creation
        let node = L(0);
        if (node == 0) { pc = 4; continue; }
        let k = gs.thinker_kind[node];
        if (k < 0) {
          // removed: unlink and free (the "next" link stays readable)
          let nx = gs.thinker_next[node]; let pv = gs.thinker_prev[node];
          gs.thinker_prev[nx] = pv; gs.thinker_next[pv] = nx;
          gs.thinker_kind[node] = TK_NONE;
          if (node <= MAXMOBJS) { mobj_release(node - 1); } else { mover_release(node - 1 - MAXMOBJS); }
          SL(0, nx); continue;
        }
        if (k == TK_MOBJ) { call(F_MOBJTHINK, 2, node - 1, 0, 0, 0); return; }
        let m = node - 1 - MAXMOBJS;
        switch (k) {
          case TK_DOOR: { call(F_T_DOOR, 2, m, 0, 0, 0); return; }
          case TK_FLOOR: { call(F_T_FLOOR, 2, m, 0, 0, 0); return; }
          case TK_CEILING: { call(F_T_CEIL, 2, m, 0, 0, 0); return; }
          case TK_PLAT: { call(F_T_PLAT, 2, m, 0, 0, 0); return; }
          default: { light_thinker(m); }
        }
        SL(0, gs.thinker_next[node]);
      }
      case 4: {
        update_specials();
        respawn_specials();
        gs.g.leveltime += 1;
        ret(0); return;
      }
      default: { ret(0); return; }
    }
  }
  fatal(210, 0, 0);
}


// ---------------------------------------------------------------- rebirth in a network game
// fog shift by direction of the start, raw (spec 04 §7.2)
fn fog_shift(a: i32) -> vec2<i32> {
  switch ((a / 45) & 7) {
    case 0: { return vec2<i32>(1310700, 500); }
    case 1: { return vec2<i32>(926460, 927160); }
    case 2: { return vec2<i32>(-500, 1310700); }
    case 3: { return vec2<i32>(-927160, 926460); }
    case 4: { return vec2<i32>(500, 876761216); }
    case 5: { return vec2<i32>(1311720, -1309700); }
    case 6: { return vec2<i32>(500, 500); }
    default: { return vec2<i32>(927160, 1311720); }
  }
}
fn start_of(kind: i32, i: i32) -> MapThing {
  if (kind == 0) { return gs.g.playerstarts[i]; }
  return gs.g.dmstarts[i];
}
// after a successful position check: queue the old body, fog
fn spot_found(p: i32, mt: MapThing) {
  let old = gs.players[p].mo;
  if (gs.g.bodyqueslot >= 32) { remove_mobj(gs.g.bodyque[gs.g.bodyqueslot % 32]); }
  gs.g.bodyque[gs.g.bodyqueslot % 32] = old;
  gs.g.bodyqueslot += 1;
  let x = mt.x << 16u; let y = mt.y << 16u;
  let sh = fog_shift(mt.angle);
  let fog = spawn_mobj(x + sh.x, y + sh.y, gs.sectors[sector_at(x, y)].floorh, MT_TELEPORT_FOG);
  if (gs.players[gs.g.consoleplayer].viewz != 1) { s_start(fog, SFX_TELEPT); }
}
// locals: 0 player, 1 mode (0 coop own, 1 coop others, 2 deathmatch), 2 counter, 3 start kind, 4 start index
fn m_reborn() {
  var pc = gs.m.pc[gs.m.sp];
  let p = L(0);
  for (var g = 0; g < 64; g++) {
    switch (pc) {
      case 0: {
        gs.mobjs[gs.players[p].mo].player = -1;
        if (gs.g.deathmatch != 0) {
          if (gs.g.numdmstarts < 4) { fatal(220, 0, 0); ret(0); return; }
          SL(1, 2); SL(2, 0);
        } else { SL(1, 0); SL(2, -1); }
        pc = 1;
      }
      case 1: {   // next candidate
        var kind = 0; var idx = 0;
        if (L(1) == 2) {
          if (L(2) >= 20) {
            if (gs.g.havestart[p] != 0) { spawn_player(gs.g.playerstarts[p]); }
            ret(0); return;
          }
          SL(2, L(2) + 1);
          kind = 1; idx = p_random() % gs.g.numdmstarts;
        } else {
          let c = L(2);
          if (c >= MAXPLAYERS) {
            var mt = gs.g.playerstarts[p]; mt.ttype = p + 1;
            spawn_player(mt); ret(0); return;
          }
          SL(2, c + 1);
          if (c < 0) { idx = p; } else { idx = c; }
        }
        SL(3, kind); SL(4, idx);
        let mt = start_of(kind, idx);
        let mo = gs.players[p].mo;
        call(F_CHECKPOS, 2, mo, mt.x << 16u, mt.y << 16u, 0); return;
      }
      case 2: {
        if (gs.m.rv == 0) { pc = 1; continue; }
        var mt = start_of(L(3), L(4));
        spot_found(p, mt);
        mt.ttype = p + 1;
        spawn_player(mt);
        ret(0); return;
      }
      default: { ret(0); return; }
    }
  }
  fatal(221, 0, 0);
}

// the body of a tic after its part A (spec 01 §3.4): network rebirths, commands and the level tic. locals 0 player
fn m_ticbody() {
  if (gs.m.pc[gs.m.sp] == 0) {
    for (var it = L(0); it < 4; it++) {
      if ((gs.g.reborn_req & (1 << u32(it))) != 0 && gs.g.playeringame[it] != 0) {
        gs.players[it].playerstate = PST_REBORN;
        SL(0, it + 1);
        call(F_REBORN, 0, it, 0, 0, 0); return;
      }
    }
    gs.g.reborn_req = 0;
    run_ticker = false;
    tic_part_b();
    if (run_ticker) { call(F_TICKER, 1, 0, 0, 0, 0); return; }
  }
  snd_flush();
  ret(0);
}
