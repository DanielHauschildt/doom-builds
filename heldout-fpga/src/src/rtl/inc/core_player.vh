// ===========================================================================
// core_player.vh : a player's tic (04 9)
// ===========================================================================
// C_PTHINK: a0 = player address
C_PTHINK: begin pt_pl <= a0; `RD(a0 + PL_MO, C_PTHINK + 1) end
C_PTHINK + 1: begin pt_mo <= mrd; `RD(pt_pl + PL_CHEATS, C_PTHINK + 2) end
C_PTHINK + 2: begin pt_tmp <= mrd; `RD(pt_mo + MO_FLAGS, C_PTHINK + 3) end
C_PTHINK + 3: begin
  pt_flags <= (pt_tmp & CF_NOCLIP) ? (mrd | MF_NOCLIP) : (mrd & ~MF_NOCLIP);
  `WR32(pt_mo + MO_FLAGS, (pt_tmp & CF_NOCLIP) ? (mrd | MF_NOCLIP) : (mrd & ~MF_NOCLIP), C_PTHINK + 4)
end
C_PTHINK + 4: if (pt_flags & MF_JUSTATTACKED) `WR32(pt_pl + PL_CMD_FWD, 32'd100, C_PTHINK + 5) else st <= C_PTHINK + 7;
C_PTHINK + 5: `WR32(pt_pl + PL_CMD_FWD, {16'd0, 8'd0, 8'd100}, C_PTHINK + 6) // forward 100, side 0, turn 0
C_PTHINK + 6: begin pt_flags <= pt_flags & ~MF_JUSTATTACKED; `WR32(pt_mo + MO_FLAGS, pt_flags & ~MF_JUSTATTACKED, C_PTHINK + 7) end
C_PTHINK + 7: `RD(pt_pl + PL_PLAYERSTATE, C_PTHINK + 8)
C_PTHINK + 8: if (mrd == PST_DEAD) st <= C_DEATH; else `RD(pt_mo + MO_REACTION, C_PTHINK + 9)
C_PTHINK + 9: if (mrd != 0) `WR32(pt_mo + MO_REACTION, mrd - 1, C_PTHINK + 20) else `RD(pt_pl + PL_CMD_FWD, C_PTHINK + 10)
// walking (04 9.3)
C_PTHINK + 10: begin pt_cmd <= mrd; `RD(pt_mo + MO_ANGLE, C_PTHINK + 11) end
C_PTHINK + 11: begin pt_angle <= mrd + {pt_cmd[31:16], 16'd0}; `WR32(pt_mo + MO_ANGLE, mrd + {pt_cmd[31:16], 16'd0}, C_PTHINK + 12) end
C_PTHINK + 12: `RD(pt_mo + MO_Z, C_PTHINK + 13)
C_PTHINK + 13: begin pt_tmp <= mrd; `RD(pt_mo + MO_FLOORZ, C_PTHINK + 14) end
C_PTHINK + 14: begin
  onground <= SLE(pt_tmp, mrd) ? 32'd1 : 32'd0;
  if (SLE(pt_tmp, mrd) && pt_cmd[7:0] != 0) `RD(A_COS(pt_angle >> 19), C_PTHINK + 15)
  else st <= C_PTHINK + 40;
end
C_PTHINK + 15: begin mul_a <= SX8(pt_cmd[7:0]) << 11; mul_b <= mrd; `RD(A_SINE(pt_angle >> 19), C_PTHINK + 16) end
C_PTHINK + 16: begin mul2_a <= SX8(pt_cmd[7:0]) << 11; mul2_b <= mrd; `RD(pt_mo + MO_MOMX, C_PTHINK + 17) end
C_PTHINK + 17: `WR32(pt_mo + MO_MOMX, mrd + fmul, C_PTHINK + 18)
C_PTHINK + 18: `RD(pt_mo + MO_MOMY, C_PTHINK + 19)
C_PTHINK + 19: `WR32(pt_mo + MO_MOMY, mrd + fmul2, C_PTHINK + 40)
C_PTHINK + 40: if (onground != 0 && pt_cmd[15:8] != 0) `RD(A_COS((pt_angle - ANG90) >> 19), C_PTHINK + 41) else st <= C_PTHINK + 46;
C_PTHINK + 41: begin mul_a <= SX8(pt_cmd[15:8]) << 11; mul_b <= mrd; `RD(A_SINE((pt_angle - ANG90) >> 19), C_PTHINK + 42) end
C_PTHINK + 42: begin mul2_a <= SX8(pt_cmd[15:8]) << 11; mul2_b <= mrd; `RD(pt_mo + MO_MOMX, C_PTHINK + 43) end
C_PTHINK + 43: `WR32(pt_mo + MO_MOMX, mrd + fmul, C_PTHINK + 44)
C_PTHINK + 44: `RD(pt_mo + MO_MOMY, C_PTHINK + 45)
C_PTHINK + 45: `WR32(pt_mo + MO_MOMY, mrd + fmul2, C_PTHINK + 46)
C_PTHINK + 46: if (pt_cmd[15:0] != 0) `RD(pt_mo + MO_STATE, C_PTHINK + 47) else st <= C_PTHINK + 20;
C_PTHINK + 47: if (mrd == S_PLAYER) begin a0 <= pt_mo; a1 <= S_PLAYER_CHASE_1; `CALL(F_SETMOBJSTATE, C_PTHINK + 20) end else st <= C_PTHINK + 20;
// eye height
C_PTHINK + 20: begin a0 <= pt_pl; `CALL(C_CALCH, C_PTHINK + 21) end
C_PTHINK + 21: `RD(pt_mo + MO_SUBSEC, C_PTHINK + 22)
C_PTHINK + 22: `RD(mrd + SS_SECTOR, C_PTHINK + 23)
C_PTHINK + 23: `RD(mrd + SEC_SPECIAL, C_PTHINK + 24)
C_PTHINK + 24: if (mrd[15:0] != 0) begin a0 <= pt_pl; `CALL(F_PLAYERINSPECIAL, C_PTHINK + 25) end else st <= C_PTHINK + 25;
C_PTHINK + 25: `RD(pt_pl + PL_CMD_BUTTONS, C_PTHINK + 26)
C_PTHINK + 26: begin
  pt_buttons <= {24'd0, mrd[7:0]};
  if (mrd[7]) begin pt_buttons <= 0; `WR8(pt_pl + PL_CMD_BUTTONS, 0, C_PTHINK + 27) end
  else st <= C_PTHINK + 27;
end
// choosing a weapon (04 9.5)
C_PTHINK + 27: if (pt_buttons & BT_CHANGE) begin pt_w <= {29'd0, pt_buttons[5:3]}; `RD(pt_pl + PL_WEAPONOWNED + 4*7, C_PTHINK + 28) end else st <= C_PTHINK + 50;
C_PTHINK + 28: begin pt_tmp <= mrd; `RD(pt_pl + PL_READYWEAPON, C_PTHINK + 29) end
C_PTHINK + 29: begin pt_angle <= mrd; `RD(pt_pl + PL_POWERS + 4*pw_strength, C_PTHINK + 30) end
C_PTHINK + 30: begin
  if (pt_w == 0 && pt_tmp != 0 && !(pt_angle == 32'd7 && mrd != 0)) pt_w <= 32'd7;
  `RD(pt_pl + PL_WEAPONOWNED + 4*8, C_PTHINK + 31)
end
C_PTHINK + 31: begin
  if (gamemode == GM_COMMERCIAL && pt_w == 2 && mrd != 0 && pt_angle != 32'd8) pt_w <= 32'd8;
  st <= C_PTHINK + 32;
end
C_PTHINK + 32: `RD(pt_pl + PL_WEAPONOWNED + {pt_w[29:0], 2'b00}, C_PTHINK + 33)
C_PTHINK + 33: begin
  if (mrd != 0 && pt_w != pt_angle && ((pt_w != 5 && pt_w != 6) || gamemode != GM_SHAREWARE))
    `WR32(pt_pl + PL_PENDINGWEAPON, pt_w, C_PTHINK + 50)
  else st <= C_PTHINK + 50;
end
// use (04 9.2 step 9)
C_PTHINK + 50: begin
  if (pt_buttons & BT_USE) `RD(pt_pl + PL_USEDOWN, C_PTHINK + 51)
  else `WR32(pt_pl + PL_USEDOWN, 0, C_PTHINK + 53)
end
C_PTHINK + 51: if (mrd == 0) begin a0 <= pt_pl; `CALL(F_USELINES, C_PTHINK + 52) end else st <= C_PTHINK + 53;
C_PTHINK + 52: `WR32(pt_pl + PL_USEDOWN, 1, C_PTHINK + 53)
C_PTHINK + 53: begin a0 <= pt_pl; `CALL(F_MOVEPSPRITES, C_PTH2) end
// powers and flashes (04 9.7)
C_PTH2: `RD(pt_pl + PL_POWERS + 4*pw_strength, C_PTH2 + 1)
C_PTH2 + 1: if (mrd != 0) `WR32(pt_pl + PL_POWERS + 4*pw_strength, mrd + 1, C_PTH2 + 2) else st <= C_PTH2 + 2;
C_PTH2 + 2: `RD(pt_pl + PL_POWERS + 4*pw_invulnerability, C_PTH2 + 3)
C_PTH2 + 3: if (mrd != 0) `WR32(pt_pl + PL_POWERS + 4*pw_invulnerability, mrd - 1, C_PTH2 + 4) else st <= C_PTH2 + 4;
C_PTH2 + 4: `RD(pt_pl + PL_POWERS + 4*pw_invisibility, C_PTH2 + 5)
C_PTH2 + 5: begin
  pt_tmp <= mrd - 1;
  if (mrd != 0) `WR32(pt_pl + PL_POWERS + 4*pw_invisibility, mrd - 1, C_PTH2 + 6) else st <= C_PTH2 + 8;
end
C_PTH2 + 6: if (pt_tmp == 0) `RD(pt_mo + MO_FLAGS, C_PTH2 + 7) else st <= C_PTH2 + 8;
C_PTH2 + 7: `WR32(pt_mo + MO_FLAGS, mrd & ~MF_SHADOW, C_PTH2 + 8)
C_PTH2 + 8: `RD(pt_pl + PL_POWERS + 4*pw_infrared, C_PTH2 + 9)
C_PTH2 + 9: if (mrd != 0) `WR32(pt_pl + PL_POWERS + 4*pw_infrared, mrd - 1, C_PTH2 + 10) else st <= C_PTH2 + 10;
C_PTH2 + 10: `RD(pt_pl + PL_POWERS + 4*pw_ironfeet, C_PTH2 + 11)
C_PTH2 + 11: if (mrd != 0) `WR32(pt_pl + PL_POWERS + 4*pw_ironfeet, mrd - 1, C_PTH2 + 12) else st <= C_PTH2 + 12;
C_PTH2 + 12: `RD(pt_pl + PL_DAMAGECOUNT, C_PTH2 + 13)
C_PTH2 + 13: if (mrd != 0) `WR32(pt_pl + PL_DAMAGECOUNT, mrd - 1, C_PTH2 + 14) else st <= C_PTH2 + 14;
C_PTH2 + 14: `RD(pt_pl + PL_BONUSCOUNT, C_PTH2 + 15)
C_PTH2 + 15: if (mrd != 0) `WR32(pt_pl + PL_BONUSCOUNT, mrd - 1, C_PTH2 + 16) else st <= C_PTH2 + 16;
C_PTH2 + 16: `RD(pt_pl + PL_POWERS + 4*pw_invulnerability, C_PTH2 + 17)
C_PTH2 + 17: begin
  if (mrd != 0) `WR32(pt_pl + PL_FIXEDCOLORMAP, (SGT(mrd, 128) || mrd[3]) ? 32'd32 : 32'd0, C_RETURN)
  else `RD(pt_pl + PL_POWERS + 4*pw_infrared, C_PTH2 + 18)
end
C_PTH2 + 18: begin
  if (mrd != 0) `WR32(pt_pl + PL_FIXEDCOLORMAP, (SGT(mrd, 128) || mrd[3]) ? 32'd1 : 32'd0, C_RETURN)
  else `WR32(pt_pl + PL_FIXEDCOLORMAP, 0, C_RETURN)
end

// ---- eye height and bob (04 9.4): a0 = player (uses pt_* of the caller: pt_mo must be the body) ----
C_CALCH: `RD(pt_mo + MO_MOMX, C_CALCH + 1)
C_CALCH + 1: begin mul_a <= mrd; mul_b <= mrd; `RD(pt_mo + MO_MOMY, C_CALCH + 2) end
C_CALCH + 2: begin mul2_a <= mrd; mul2_b <= mrd; st <= C_CALCH + 3; end
C_CALCH + 3: begin
  ch_bob = SHR(fmul + fmul2, 2);
  if (SGT(ch_bob, 32'h100000)) ch_bob = 32'h100000;
  `WR32(pt_pl + PL_BOB, ch_bob, C_CALCH + 4)
end
C_CALCH + 4: `RD(pt_pl + PL_CHEATS, C_CALCH + 5)
C_CALCH + 5: begin pt_tmp <= mrd; `RD(pt_mo + MO_Z, C_CALCH + 6) end
C_CALCH + 6: begin ch_z <= mrd; `RD(pt_mo + MO_CEILZ, C_CALCH + 7) end
C_CALCH + 7: begin ch_ceil <= mrd; `RD(pt_pl + PL_VIEWHEIGHT, C_CALCH + 8) end
C_CALCH + 8: begin
  ch_vh <= mrd;
  if ((pt_tmp & CF_NOMOMENTUM) || onground == 0) `WR32(pt_pl + PL_VIEWZ, ch_z + mrd, C_RETURN)
  else `RD(A_SINE((32'd409 * leveltime) & 32'd8191), C_CALCH + 9)
end
C_CALCH + 9: begin mul_a <= TDIV2(ch_bob); mul_b <= mrd; `RD(pt_pl + PL_DELTAVIEWHEIGHT, C_CALCH + 10) end
C_CALCH + 10: begin ch_sin <= fmul; ch_dvh <= mrd; `RD(pt_pl + PL_PLAYERSTATE, C_CALCH + 11) end
C_CALCH + 11: begin
  if (mrd == PST_LIVE) begin
    cht_vh = ch_vh; cht_dvh = ch_dvh;
    cht_vh = cht_vh + cht_dvh;
    if (SGT(cht_vh, 32'h290000)) begin cht_vh = 32'h290000; cht_dvh = 0; end
    if (SLT(cht_vh, 32'h148000)) begin cht_vh = 32'h148000; if (SLE(cht_dvh, 0)) cht_dvh = 1; end
    if (cht_dvh != 0) begin cht_dvh = cht_dvh + 32'h4000; if (cht_dvh == 0) cht_dvh = 1; end
    `WR32(pt_pl + PL_VIEWHEIGHT, cht_vh, C_CALCH + 12)
  end else st <= C_CALCH + 13;
end
C_CALCH + 12: begin ch_vh <= cht_vh; `WR32(pt_pl + PL_DELTAVIEWHEIGHT, cht_dvh, C_CALCH + 13) end
C_CALCH + 13: begin
  if (SGT(ch_z + ch_vh + ch_sin, ch_ceil - 32'h40000)) `WR32(pt_pl + PL_VIEWZ, ch_ceil - 32'h40000, C_RETURN)
  else `WR32(pt_pl + PL_VIEWZ, ch_z + ch_vh + ch_sin, C_RETURN)
end

// ---- dead (04 9.6) ----
C_DEATH: begin a0 <= pt_pl; `CALL(F_MOVEPSPRITES, C_DEATH + 1) end
C_DEATH + 1: `RD(pt_pl + PL_VIEWHEIGHT, C_DEATH + 2)
C_DEATH + 2: begin
  cht_vh = mrd;
  if (SGT(cht_vh, 32'h60000)) cht_vh = cht_vh - 32'h10000;
  if (SLT(cht_vh, 32'h60000)) cht_vh = 32'h60000;
  `WR32(pt_pl + PL_VIEWHEIGHT, cht_vh, C_DEATH + 3)
end
C_DEATH + 3: `WR32(pt_pl + PL_DELTAVIEWHEIGHT, 0, C_DEATH + 4)
C_DEATH + 4: `RD(pt_mo + MO_Z, C_DEATH + 5)
C_DEATH + 5: begin pt_tmp <= mrd; `RD(pt_mo + MO_FLOORZ, C_DEATH + 6) end
C_DEATH + 6: begin onground <= SLE(pt_tmp, mrd) ? 32'd1 : 32'd0; a0 <= pt_pl; `CALL(C_CALCH, C_DEATH + 7) end
C_DEATH + 7: `RD(pt_pl + PL_ATTACKER, C_DEATH + 8)
C_DEATH + 8: begin
  pt_tmp <= mrd;
  if (mrd != 0 && mrd != pt_mo) `RD(pt_mo + MO_X, C_DEATH + 9) else st <= C_DEATH + 20;
end
C_DEATH + 9: begin a0 <= mrd; `RD(pt_mo + MO_Y, C_DEATH + 10) end
C_DEATH + 10: begin a1 <= mrd; `RD(pt_tmp + MO_X, C_DEATH + 11) end
C_DEATH + 11: begin a2 <= mrd; `RD(pt_tmp + MO_Y, C_DEATH + 12) end
C_DEATH + 12: begin a3 <= mrd; `CALL(F_POINTTOANGLE, C_DEATH + 13) end
C_DEATH + 13: `RD(pt_mo + MO_ANGLE, C_DEATH + 14)
C_DEATH + 14: begin
  pt_angle <= r0 - mrd;   // delta
  if ((r0 - mrd) < 32'h038E38E3 || (r0 - mrd) > (32'd0 - 32'h038E38E3)) `WR32(pt_mo + MO_ANGLE, r0, C_DEATH + 20)
  else if ((r0 - mrd) < ANG180) `WR32(pt_mo + MO_ANGLE, mrd + 32'h038E38E3, C_DEATH + 22)
  else `WR32(pt_mo + MO_ANGLE, mrd - 32'h038E38E3, C_DEATH + 22)
end
C_DEATH + 20: `RD(pt_pl + PL_DAMAGECOUNT, C_DEATH + 21)
C_DEATH + 21: if (mrd != 0) `WR32(pt_pl + PL_DAMAGECOUNT, mrd - 1, C_DEATH + 22) else st <= C_DEATH + 22;
C_DEATH + 22: `RD(pt_pl + PL_CMD_BUTTONS, C_DEATH + 23)
C_DEATH + 23: if (mrd[1]) `WR32(pt_pl + PL_PLAYERSTATE, PST_REBORN, C_RETURN) else `RET
