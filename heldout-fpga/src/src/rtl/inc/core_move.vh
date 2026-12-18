// ===========================================================================
// core_move.vh : sideways and vertical movement, monsters coming back (04 4, 8.1)
// ===========================================================================

// ---- sideways movement (04 4.1): a0 ----
C_XYM: begin xy_mo <= a0; `RD(a0 + MO_MOMX, C_XYM + 1) end
C_XYM + 1: begin xy_momx <= mrd; `RD(xy_mo + MO_MOMY, C_XYM + 2) end
C_XYM + 2: begin xy_momy <= mrd; `RD(xy_mo + MO_FLAGS, C_XYM + 3) end
C_XYM + 3: begin
  xy_flags <= mrd;
  if (xy_momx == 0 && xy_momy == 0) begin
    if (mrd & MF_SKULLFLY) `WR32(xy_mo + MO_FLAGS, mrd & ~MF_SKULLFLY, C_XYM + 4)
    else `RET
  end else `RD(xy_mo + MO_PLAYER, C_XYM + 10)
end
C_XYM + 4: `WR32(xy_mo + MO_MOMX, 0, C_XYM + 5)
C_XYM + 5: `WR32(xy_mo + MO_MOMY, 0, C_XYM + 6)
C_XYM + 6: `WR32(xy_mo + MO_MOMZ, 0, C_XYM + 7)
C_XYM + 7: `RD(xy_mo + MO_TYPE, C_XYM + 8)
C_XYM + 8: `RD(A_INFO(mrd) + MI_SPAWNSTATE, C_XYM + 9)
C_XYM + 9: begin a0 <= xy_mo; a1 <= mrd; `CALL(F_SETMOBJSTATE, C_RETURN) end
C_XYM + 10: begin
  xy_pl <= mrd;
  // limit to +-30 units
  xy_momx <= SGT(xy_momx, 32'h1E0000) ? 32'h1E0000 : SLT(xy_momx, -32'h1E0000) ? -32'h1E0000 : xy_momx;
  xy_momy <= SGT(xy_momy, 32'h1E0000) ? 32'h1E0000 : SLT(xy_momy, -32'h1E0000) ? -32'h1E0000 : xy_momy;
  st <= C_XYM + 11;
end
C_XYM + 11: `WR32(xy_mo + MO_MOMX, xy_momx, C_XYM + 12)
C_XYM + 12: begin `WR32(xy_mo + MO_MOMY, xy_momy, C_XYM + 13) xy_xmove <= xy_momx; xy_ymove <= xy_momy; end
// step loop
C_XYM + 13: `RD(xy_mo + MO_X, C_XYM + 14)
C_XYM + 14: begin xy_x <= mrd; `RD(xy_mo + MO_Y, C_XYM + 15) end
C_XYM + 15: begin
  if (SGT(xy_xmove, 32'hF0000) || SGT(xy_ymove, 32'hF0000)) begin
    xy_tx <= xy_x + TDIV2(xy_xmove); xy_ty <= mrd + TDIV2(xy_ymove);
    xy_xmove <= SHR(xy_xmove, 1); xy_ymove <= SHR(xy_ymove, 1);
  end else begin
    xy_tx <= xy_x + xy_xmove; xy_ty <= mrd + xy_ymove; xy_xmove <= 0; xy_ymove <= 0;
  end
  st <= C_XYM + 16;
end
C_XYM + 16: begin a0 <= xy_mo; a1 <= xy_tx; a2 <= xy_ty; `CALL(F_TRYMOVE, C_XYM + 17) end
C_XYM + 17: if (r0 != 0) st <= C_XYM + 25; else `RD(xy_mo + MO_PLAYER, C_XYM + 18)
C_XYM + 18: if (mrd != 0) begin a0 <= xy_mo; `CALL(F_SLIDEMOVE, C_XYM + 25) end else `RD(xy_mo + MO_FLAGS, C_XYM + 19)
C_XYM + 19: begin
  if (mrd & MF_MISSILE) begin
    if (ceilingline != 0) `RD(ceilingline + LN_BACKSEC, C_XYM + 20) else st <= C_XYM + 23;
  end else `WR32(xy_mo + MO_MOMX, 0, C_XYM + 24)
end
C_XYM + 20: if (mrd != 0) `RD(mrd + SEC_CEILPIC, C_XYM + 21) else st <= C_XYM + 23;
C_XYM + 21: if (mrd == skyflatnum) begin a0 <= xy_mo; `CALL(F_REMOVEMOBJ, C_RETURN) end else st <= C_XYM + 23;
C_XYM + 23: begin a0 <= xy_mo; `CALL(F_EXPLODEMISSILE, C_XYM + 25) end
C_XYM + 24: `WR32(xy_mo + MO_MOMY, 0, C_XYM + 25)
C_XYM + 25: if (xy_xmove != 0 || xy_ymove != 0) st <= C_XYM + 13; else st <= C_XYM + 30;
// slowing down
C_XYM + 30: if (xy_pl != 0) `RD(xy_pl + PL_CHEATS, C_XYM + 31) else st <= C_XYM + 33;
C_XYM + 31: if (mrd & CF_NOMOMENTUM) `WR32(xy_mo + MO_MOMX, 0, C_XYM + 32) else st <= C_XYM + 33;
C_XYM + 32: `WR32(xy_mo + MO_MOMY, 0, C_RETURN)
C_XYM + 33: `RD(xy_mo + MO_FLAGS, C_XYM + 34)
C_XYM + 34: begin xy_flags <= mrd; if (mrd & (MF_MISSILE | MF_SKULLFLY)) `RET else `RD(xy_mo + MO_Z, C_XYM + 35) end
C_XYM + 35: begin xy_x <= mrd; `RD(xy_mo + MO_FLOORZ, C_XYM + 36) end
C_XYM + 36: begin xy_y <= mrd; if (SGT(xy_x, mrd)) `RET else `RD(xy_mo + MO_MOMX, C_XYM + 37) end
C_XYM + 37: begin xy_momx <= mrd; `RD(xy_mo + MO_MOMY, C_XYM + 38) end
C_XYM + 38: begin
  xy_momy <= mrd;
  if ((xy_flags & MF_CORPSE) && (SGT(xy_momx, 32'h4000) || SLT(xy_momx, -32'h4000) || SGT(mrd, 32'h4000) || SLT(mrd, -32'h4000)))
    `RD(xy_mo + MO_SUBSEC, C_XYM + 39)
  else st <= C_XYM + 41;
end
C_XYM + 39: `RD(mrd + SS_SECTOR, C_XYM + 40)
C_XYM + 40: `RD(mrd + SEC_FLOORH, C_XYM + 50)
C_XYM + 50: if (mrd != xy_y) `RET else st <= C_XYM + 41;
C_XYM + 41: begin
  if (SGT(xy_momx, -32'h1000) && SLT(xy_momx, 32'h1000) && SGT(xy_momy, -32'h1000) && SLT(xy_momy, 32'h1000)) begin
    if (xy_pl != 0) `RD(xy_pl + PL_CMD_FWD, C_XYM + 42) else st <= C_XYM + 46;
  end else st <= C_XYM + 48;
end
C_XYM + 42: if (mrd[15:0] != 0) st <= C_XYM + 48; else `RD(xy_pl + PL_MO, C_XYM + 43)
C_XYM + 43: begin xy_plmo <= mrd; `RD(mrd + MO_STATE, C_XYM + 44) end
C_XYM + 44: if (mrd >= S_PLAYER_CHASE_1 && mrd <= S_PLAYER_CHASE_1 + 3) begin a0 <= xy_plmo; a1 <= S_PLAYER; `CALL(F_SETMOBJSTATE, C_XYM + 46) end
            else st <= C_XYM + 46;
C_XYM + 46: `WR32(xy_mo + MO_MOMX, 0, C_XYM + 47)
C_XYM + 47: `WR32(xy_mo + MO_MOMY, 0, C_RETURN)
C_XYM + 48: begin mul_a <= xy_momx; mul_b <= 32'hE800; mul2_a <= xy_momy; mul2_b <= 32'hE800; st <= C_XYM + 49; end
C_XYM + 49: `WR32(xy_mo + MO_MOMX, fmul, C_XYM + 51)
C_XYM + 51: `WR32(xy_mo + MO_MOMY, fmul2, C_RETURN)

// ---- vertical movement (04 4.2): a0 ----
C_ZM: begin zm_mo <= a0; `RD(a0 + MO_PLAYER, C_ZM + 1) end
C_ZM + 1: begin zm_pl <= mrd; `RD(zm_mo + MO_Z, C_ZM + 2) end
C_ZM + 2: begin zm_z <= mrd; `RD(zm_mo + MO_FLOORZ, C_ZM + 3) end
C_ZM + 3: begin zm_floorz <= mrd; `RD(zm_mo + MO_CEILZ, C_ZM + 4) end
C_ZM + 4: begin zm_ceilz <= mrd; `RD(zm_mo + MO_HEIGHT, C_ZM + 5) end
C_ZM + 5: begin zm_height <= mrd; `RD(zm_mo + MO_FLAGS, C_ZM + 6) end
C_ZM + 6: begin zm_flags <= mrd; `RD(zm_mo + MO_MOMZ, C_ZM + 7) end
C_ZM + 7: begin zm_momz <= mrd;
  if (zm_pl != 0 && SLT(zm_z, zm_floorz)) `RD(zm_pl + PL_VIEWHEIGHT, C_ZM + 8) else st <= C_ZM + 11; end
C_ZM + 8: begin ch_vh <= mrd - (zm_floorz - zm_z); `WR32(zm_pl + PL_VIEWHEIGHT, mrd - (zm_floorz - zm_z), C_ZM + 9) end
C_ZM + 9: `WR32(zm_pl + PL_DELTAVIEWHEIGHT, SHR(32'h290000 - ch_vh, 3), C_ZM + 11)
C_ZM + 11: begin
  zm_z <= zm_z + zm_momz;
  if ((zm_flags & MF_FLOAT) != 0) `RD(zm_mo + MO_TARGET, C_ZM + 12) else st <= C_ZM + 20;
end
C_ZM + 12: begin zm_tgt <= mrd;
  if (mrd != 0 && !(zm_flags & MF_SKULLFLY) && !(zm_flags & MF_INFLOAT)) `RD(mrd + MO_X, C_ZM + 13) else st <= C_ZM + 20; end
C_ZM + 13: begin zm_dist <= mrd; `RD(zm_mo + MO_X, C_ZM + 14) end
C_ZM + 14: begin zm_dist <= mrd - zm_dist; `RD(zm_tgt + MO_Y, C_ZM + 15) end   // own x - target x
C_ZM + 15: begin zm_tz <= mrd; `RD(zm_mo + MO_Y, C_ZM + 16) end
C_ZM + 16: begin zm_dist <= APROXDIST(zm_dist, mrd - zm_tz); `RD(zm_tgt + MO_Z, C_ZM + 17) end
C_ZM + 17: begin
  zm_dl = mrd + SHR(zm_height, 1) - zm_z;    // delta (blocking temp)
  if (SLT(zm_dl, 0) && SLT(zm_dist, -(zm_dl * 3))) zm_z <= zm_z - 32'h40000;
  else if (SGT(zm_dl, 0) && SLT(zm_dist, zm_dl * 3)) zm_z <= zm_z + 32'h40000;
  st <= C_ZM + 20;
end
C_ZM + 20: begin
  if (SLE(zm_z, zm_floorz)) begin
    // on or below the floor
    if ((zm_flags & MF_SKULLFLY) && ver_ultimate) zm_momz <= -zm_momz;
    st <= C_ZM + 21;
  end else begin
    if (!(zm_flags & MF_NOGRAVITY)) zm_momz <= (zm_momz == 0) ? -32'h20000 : zm_momz - 32'h10000;
    st <= C_ZM + 30;
  end
end
C_ZM + 21: begin
  if (SLT(zm_momz, 0)) begin
    if (zm_pl != 0 && SLT(zm_momz, -32'h80000)) `WR32(zm_pl + PL_DELTAVIEWHEIGHT, SHR(zm_momz, 3), C_ZM + 22)
    else begin zm_momz <= 0; st <= C_ZM + 23; end
  end else st <= C_ZM + 23;
end
C_ZM + 22: begin zm_momz <= 0; a0 <= zm_mo; a1 <= SFX_OOF; `CALL(F_S_STARTSOUND, C_ZM + 23) end
C_ZM + 23: begin
  zm_z <= zm_floorz;
  if ((zm_flags & MF_SKULLFLY) && !ver_ultimate) zm_momz <= -zm_momz;
  if ((zm_flags & MF_MISSILE) && !(zm_flags & MF_NOCLIP)) st <= C_ZM + 24;
  else st <= C_ZM + 30;
end
C_ZM + 24: `WR32(zm_mo + MO_Z, zm_z, C_ZM + 25)
C_ZM + 25: `WR32(zm_mo + MO_MOMZ, zm_momz, C_ZM + 26)
C_ZM + 26: begin a0 <= zm_mo; `CALL(F_EXPLODEMISSILE, C_RETURN) end
C_ZM + 30: begin
  if (SGT(zm_z + zm_height, zm_ceilz)) begin
    if (SGT(zm_momz, 0)) zm_momz <= 0;
    zm_z <= zm_ceilz - zm_height;
    st <= C_ZM + 31;
  end else st <= C_ZM + 35;
end
C_ZM + 31: begin
  if (zm_flags & MF_SKULLFLY) zm_momz <= -zm_momz;
  if ((zm_flags & MF_MISSILE) && !(zm_flags & MF_NOCLIP)) st <= C_ZM + 24;
  else st <= C_ZM + 35;
end
C_ZM + 35: `WR32(zm_mo + MO_Z, zm_z, C_ZM + 36)
C_ZM + 36: `WR32(zm_mo + MO_MOMZ, zm_momz, C_RETURN)

// ---- coming back to life (04 8.1 steps 5-10): a0 ----
C_NRESP: begin nr_mo <= a0; `RD(a0 + MO_SPAWN_X, C_NRESP + 1) end
C_NRESP + 1: begin nr_sx <= SX16(mrd[15:0]); nr_x <= {mrd[15:0], 16'd0}; nr_y <= {mrd[31:16], 16'd0}; nr_sy <= SX16(mrd[31:16]);
  `RD(nr_mo + MO_SPAWN_ANGLE, C_NRESP + 2) end
C_NRESP + 2: begin nr_ang <= SX16(mrd[15:0]); `RD(nr_mo + MO_SPAWN_OPTIONS, C_NRESP + 3) end
C_NRESP + 3: begin nr_opt <= SX16(mrd[15:0]); a0 <= nr_mo; a1 <= nr_x; a2 <= nr_y; `CALL(F_CHECKPOSITION, C_NRESP + 4) end
C_NRESP + 4: if (r0 == 0) `RET else `RD(nr_mo + MO_X, C_NRESP + 5)
C_NRESP + 5: begin a0 <= mrd; `RD(nr_mo + MO_Y, C_NRESP + 6) end
C_NRESP + 6: begin a1 <= mrd; `CALL(F_POINTINSUBSEC, C_NRESP + 7) end
C_NRESP + 7: `RD(r0 + SS_SECTOR, C_NRESP + 8)
C_NRESP + 8: `RD(mrd + SEC_FLOORH, C_NRESP + 9)
C_NRESP + 9: begin a2 <= mrd; `RD(nr_mo + MO_X, C_NRESP + 10) end
C_NRESP + 10: begin a0 <= mrd; `RD(nr_mo + MO_Y, C_NRESP + 11) end
C_NRESP + 11: begin a1 <= mrd; a3 <= MT_TELEPORT_FOG; `CALL(F_SPAWNMOBJ, C_NRESP + 12) end
C_NRESP + 12: begin a0 <= r0; a1 <= SFX_TELEPT; `CALL(F_S_STARTSOUND, C_NRESP + 13) end
C_NRESP + 13: begin a0 <= nr_x; a1 <= nr_y; `CALL(F_POINTINSUBSEC, C_NRESP + 14) end
C_NRESP + 14: `RD(r0 + SS_SECTOR, C_NRESP + 15)
C_NRESP + 15: `RD(mrd + SEC_FLOORH, C_NRESP + 16)
C_NRESP + 16: begin a0 <= nr_x; a1 <= nr_y; a2 <= mrd; a3 <= MT_TELEPORT_FOG; `CALL(F_SPAWNMOBJ, C_NRESP + 17) end
C_NRESP + 17: begin a0 <= r0; a1 <= SFX_TELEPT; `CALL(F_S_STARTSOUND, C_NRESP + 18) end
C_NRESP + 18: `RD(nr_mo + MO_TYPE, C_NRESP + 19)
C_NRESP + 19: begin nr_type <= mrd; `RD(A_INFO(mrd) + MI_FLAGS, C_NRESP + 20) end
C_NRESP + 20: begin a0 <= nr_x; a1 <= nr_y; a2 <= (mrd & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ; a3 <= nr_type; `CALL(F_SPAWNMOBJ, C_NRESP + 21) end
C_NRESP + 21: begin nr_new <= r0; `RD(nr_mo + MO_SPAWN_X, C_NRESP + 22) end
C_NRESP + 22: `WR32(nr_new + MO_SPAWN_X, mrd, C_NRESP + 23)
C_NRESP + 23: `RD(nr_mo + MO_SPAWN_X + 4, C_NRESP + 24)
C_NRESP + 24: `WR32(nr_new + MO_SPAWN_X + 4, mrd, C_NRESP + 25)
C_NRESP + 25: `RD(nr_mo + MO_SPAWN_X + 8, C_NRESP + 26)
C_NRESP + 26: begin `WR16(nr_new + MO_SPAWN_X + 8, mrd, C_NRESP + 27) a0 <= nr_ang; a1 <= 32'd45; end
C_NRESP + 27: `CALL(F_IDIV, C_NRESP + 28)
C_NRESP + 28: `WR32(nr_new + MO_ANGLE, {r0[2:0], 29'd0}, C_NRESP + 29)
C_NRESP + 29: if (nr_opt & 32'd8) `RD(nr_new + MO_FLAGS, C_NRESP + 30) else st <= C_NRESP + 31;
C_NRESP + 30: `WR32(nr_new + MO_FLAGS, mrd | MF_AMBUSH, C_NRESP + 31)
C_NRESP + 31: `WR32(nr_new + MO_REACTION, 32'd18, C_NRESP + 32)
C_NRESP + 32: begin a0 <= nr_mo; `CALL(F_REMOVEMOBJ, C_RETURN) end
