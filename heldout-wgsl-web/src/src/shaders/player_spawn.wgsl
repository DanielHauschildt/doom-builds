// player_spawn.wgsl — creating a player's body (spec 04 §7.1, §7.4), shared by setup and simulation. GPLv2.
fn clear_player_for_reborn(p: i32) {
  // G_PlayerReborn: everything 0 except frags, kills, items, secrets (spec 04 §7.4)
  let frags = gs.players[p].frags;
  let k = gs.players[p].killcount; let it = gs.players[p].itemcount; let sc = gs.players[p].secretcount;
  gs.players[p] = Player();
  gs.players[p].frags = frags; gs.players[p].killcount = k; gs.players[p].itemcount = it; gs.players[p].secretcount = sc;
  gs.players[p].mo = -1; gs.players[p].attacker = -1; gs.players[p].message = -1;
  gs.players[p].psp[0].state = -1; gs.players[p].psp[1].state = -1;
  gs.players[p].usedown = 1; gs.players[p].attackdown = 1;
  gs.players[p].playerstate = PST_LIVE;
  gs.players[p].health = 100;
  gs.players[p].readyweapon = WP_PISTOL; gs.players[p].pendingweapon = WP_PISTOL;
  gs.players[p].weaponowned[WP_FIST] = 1; gs.players[p].weaponowned[WP_PISTOL] = 1;
  gs.players[p].ammo[0] = 50;
  gs.players[p].maxammo[0] = 200; gs.players[p].maxammo[1] = 50; gs.players[p].maxammo[2] = 300; gs.players[p].maxammo[3] = 50;
}

// P_BringUpWeapon for a freshly created body; the raise state's action is "raise weapon" (y -= 6, stays above 32)
fn bring_up_weapon_leaf(p: i32) {
  if (gs.players[p].pendingweapon == WP_NOCHANGE) { gs.players[p].pendingweapon = gs.players[p].readyweapon; }
  if (gs.players[p].pendingweapon == WP_CHAINSAW) { s_start(gs.players[p].mo, SFX_SAWUP); }
  let ns = wi_up(gs.players[p].pendingweapon);
  gs.players[p].pendingweapon = WP_NOCHANGE;
  gs.players[p].psp[0].sy = 128 * FRACUNIT;
  // P_SetPsprite(ps_weapon, ns) limited to the raise action
  var st = ns;
  for (var guard = 0; guard < 64; guard++) {
    if (st == 0) { gs.players[p].psp[0].state = -1; break; }
    gs.players[p].psp[0].state = st; gs.players[p].psp[0].tics = st_tics(st);
    if (st_xoff(st) != 0) { gs.players[p].psp[0].sx = st_xoff(st) << 16u; gs.players[p].psp[0].sy = st_yoff(st) << 16u; }
    if (st_action(st) == A_RAISE_WEAPON) {
      gs.players[p].psp[0].sy -= 6 * FRACUNIT;
      if (gs.players[p].psp[0].sy <= 32 * FRACUNIT) { gs.players[p].psp[0].sy = 32 * FRACUNIT; }
    }
    if (gs.players[p].psp[0].tics != 0) { break; }
    st = st_next(gs.players[p].psp[0].state);
  }
}

// P_SpawnPlayer (spec 04 §7.1); returns the body or -1
fn spawn_player(mt: MapThing) -> i32 {
  let p = mt.ttype - 1;
  if (gs.g.playeringame[p] == 0) { return -1; }
  if (gs.players[p].playerstate == PST_REBORN) { clear_player_for_reborn(p); }
  let mo = spawn_mobj(mt.x << 16u, mt.y << 16u, ONFLOORZ, MT_PLAYER);
  if (mt.ttype > 1) { gs.mobjs[mo].flags |= (mt.ttype - 1) << 26u; }
  gs.mobjs[mo].angle = ANG45 * u32(mt.angle / 45);
  gs.mobjs[mo].player = p;
  gs.mobjs[mo].health = gs.players[p].health;
  gs.players[p].mo = mo;
  gs.players[p].playerstate = PST_LIVE;
  gs.players[p].refire = 0; gs.players[p].message = -1; gs.players[p].damagecount = 0; gs.players[p].bonuscount = 0;
  gs.players[p].extralight = 0; gs.players[p].fixedcolormap = 0;
  gs.players[p].viewheight = 41 * FRACUNIT;
  gs.players[p].psp[0].state = -1; gs.players[p].psp[1].state = -1;
  gs.players[p].pendingweapon = gs.players[p].readyweapon;
  bring_up_weapon_leaf(p);
  if (gs.g.deathmatch != 0) { for (var i = 0; i < 6; i++) { gs.players[p].cards[i] = 1; } }
  if (p == gs.g.consoleplayer) { gs.g.req_ststart = 1; gs.g.req_hustart = 1; }
  return mo;
}
