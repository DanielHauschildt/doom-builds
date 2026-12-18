// ===========================================================================
// core_mobj.vh : objects: create, remove, states, missiles, puffs, blood, turn (chapter 04)
// ===========================================================================

// ---- create (04 3.1): a0 x, a1 y, a2 z, a3 type -> r0 ----
F_SPAWNMOBJ: begin sp_x <= a0; sp_y <= a1; sp_z <= a2; sp_type <= a3; sp_info <= A_INFO(a3); `CALL(F_NEWTHINKER, C_SPAWN + 1) end
C_SPAWN + 1: begin sp_mo <= r0; `WR32(r0 + MO_TYPE, sp_type, C_SPAWN + 2) end
C_SPAWN + 2: `WR32(sp_mo + MO_X, sp_x, C_SPAWN + 3)
C_SPAWN + 3: `WR32(sp_mo + MO_Y, sp_y, C_SPAWN + 4)
C_SPAWN + 4: `RD(sp_info + MI_RADIUS, C_SPAWN + 5)
C_SPAWN + 5: `WR32(sp_mo + MO_RADIUS, mrd, C_SPAWN + 6)
C_SPAWN + 6: `RD(sp_info + MI_HEIGHT, C_SPAWN + 7)
C_SPAWN + 7: begin sp_height <= mrd; `WR32(sp_mo + MO_HEIGHT, mrd, C_SPAWN + 8) end
C_SPAWN + 8: `RD(sp_info + MI_FLAGS, C_SPAWN + 9)
C_SPAWN + 9: begin sp_flags <= mrd; `WR32(sp_mo + MO_FLAGS, mrd, C_SPAWN + 10) end
C_SPAWN + 10: `RD(sp_info + MI_SPAWNHEALTH, C_SPAWN + 11)
C_SPAWN + 11: `WR32(sp_mo + MO_HEALTH, mrd, C_SPAWN + 12)
C_SPAWN + 12: `RD(sp_info + MI_REACTIONTIME, C_SPAWN + 13)
C_SPAWN + 13: if (gameskill != 32'd4) `WR32(sp_mo + MO_REACTION, mrd, C_SPAWN + 14) else st <= C_SPAWN + 14;
C_SPAWN + 14: begin `PRANDOM(r1) st <= C_SPAWN + 15; end
C_SPAWN + 15: `WR32(sp_mo + MO_LASTLOOK, {30'd0, r1[1:0]}, C_SPAWN + 16)
C_SPAWN + 16: `RD(sp_info + MI_SPAWNSTATE, C_SPAWN + 17)
C_SPAWN + 17: begin sp_state <= mrd; `WR32(sp_mo + MO_STATE, mrd, C_SPAWN + 18) end
C_SPAWN + 18: `RD(A_STATE(sp_state) + ST_TICS, C_SPAWN + 19)
C_SPAWN + 19: `WR32(sp_mo + MO_TICS, mrd, C_SPAWN + 20)
C_SPAWN + 20: `RD(A_STATE(sp_state) + ST_SPRITE, C_SPAWN + 21)
C_SPAWN + 21: `WR32(sp_mo + MO_SPRITE, mrd, C_SPAWN + 22)
C_SPAWN + 22: `RD(A_STATE(sp_state) + ST_FRAME, C_SPAWN + 23)
C_SPAWN + 23: `WR32(sp_mo + MO_FRAME, mrd, C_SPAWN + 24)
C_SPAWN + 24: begin a0 <= sp_mo; `CALL(F_SETTHINGPOS, C_SPAWN + 25) end
C_SPAWN + 25: `RD(sp_mo + MO_SUBSEC, C_SPAWN + 26)
C_SPAWN + 26: `RD(mrd + SS_SECTOR, C_SPAWN + 27)
C_SPAWN + 27: begin stp_sec <= mrd; `RD(mrd + SEC_FLOORH, C_SPAWN + 28) end
C_SPAWN + 28: begin
  if (sp_z == ONFLOORZ) sp_z <= mrd;
  `WR32(sp_mo + MO_FLOORZ, mrd, C_SPAWN + 29)
end
C_SPAWN + 29: `RD(stp_sec + SEC_CEILH, C_SPAWN + 30)
C_SPAWN + 30: begin
  if (sp_z == ONCEILINGZ) sp_z <= mrd - sp_height;
  `WR32(sp_mo + MO_CEILZ, mrd, C_SPAWN + 31)
end
C_SPAWN + 31: `WR32(sp_mo + MO_Z, sp_z, C_SPAWN + 32)
C_SPAWN + 32: begin a0 <= sp_mo; a1 <= TK_MOBJ; `CALL(F_ADDTHINKER, C_SPAWN + 33) end
C_SPAWN + 33: begin r0 <= sp_mo; `RET; end

// ---- remove (04 3.2): a0 ----
F_REMOVEMOBJ: begin rm_mo <= a0; `RD(a0 + MO_FLAGS, C_REMOVE + 1) end
C_REMOVE + 1: begin rm_flags <= mrd; `RD(rm_mo + MO_TYPE, C_REMOVE + 2) end
C_REMOVE + 2: begin
  rm_type <= mrd;
  if ((rm_flags & MF_SPECIAL) && !(rm_flags & MF_DROPPED) && mrd != MT_INVULNERABILITY && mrd != MT_PARTIAL_INVISIBILITY)
    `RD(rm_mo + MO_SPAWN_X, C_REMOVE + 3)
  else st <= C_REMOVE + 10;
end
// copy the 10-byte map entry and the level clock into the queue
C_REMOVE + 3: `WR32(ITEMQUE + {iquehead[6:0], 4'd0}, mrd, C_REMOVE + 4)
C_REMOVE + 4: `RD(rm_mo + MO_SPAWN_X + 4, C_REMOVE + 5)
C_REMOVE + 5: `WR32(ITEMQUE + {iquehead[6:0], 4'd4}, mrd, C_REMOVE + 6)
C_REMOVE + 6: `RD(rm_mo + MO_SPAWN_X + 8, C_REMOVE + 7)
C_REMOVE + 7: `WR16(ITEMQUE + {iquehead[6:0], 4'd8}, mrd, C_REMOVE + 8)
C_REMOVE + 8: begin
  `WR32(ITEMQUE + {iquehead[6:0], 4'd12}, leveltime, C_REMOVE + 10)
  iquehead <= (iquehead + 1) & 32'd127;
  if (((iquehead + 1) & 32'd127) == iquetail) iquetail <= (iquetail + 1) & 32'd127;
end
C_REMOVE + 10: begin a0 <= rm_mo; `CALL(F_UNSETTHINGPOS, C_REMOVE + 11) end
C_REMOVE + 11: begin a0 <= rm_mo; `CALL(F_S_STOPSOUND, C_REMOVE + 12) end
C_REMOVE + 12: begin a0 <= rm_mo; `CALL(F_REMOVETHINKER, C_RETURN) end

// ---- enter a state (04 2): a0 object, a1 state -> r0 ----
F_SETMOBJSTATE: begin ss_mo <= a0; ss_state <= a1; st <= C_SETST + 1; end
C_SETST + 1: begin
  if (ss_state == 0) begin
    `WR32(ss_mo + MO_STATE, 0, C_SETST + 2)
  end else `WR32(ss_mo + MO_STATE, ss_state, C_SETST + 3)
end
C_SETST + 2: begin a0 <= ss_mo; `CALL(F_REMOVEMOBJ, C_SETST + 20) end
C_SETST + 20: begin r0 <= 0; `RET; end
C_SETST + 3: `RD(A_STATE(ss_state) + ST_TICS, C_SETST + 4)
C_SETST + 4: `WR32(ss_mo + MO_TICS, mrd, C_SETST + 5)
C_SETST + 5: `RD(A_STATE(ss_state) + ST_SPRITE, C_SETST + 6)
C_SETST + 6: `WR32(ss_mo + MO_SPRITE, mrd, C_SETST + 7)
C_SETST + 7: `RD(A_STATE(ss_state) + ST_FRAME, C_SETST + 8)
C_SETST + 8: `WR32(ss_mo + MO_FRAME, mrd, C_SETST + 9)
C_SETST + 9: `RD(A_STATE(ss_state) + ST_NEXT, C_SETST + 10)
C_SETST + 10: begin ss_next <= mrd; `RD(A_STATE(ss_state) + ST_ACTION, C_SETST + 11) end
C_SETST + 11: begin
  ss_act <= mrd;
  if (mrd == 0) st <= C_SETST + 15;
  else begin `PUSH({5'd0, ss_mo}) st <= C_SETST + 12; end
end
C_SETST + 12: begin `PUSH(ss_next) st <= C_SETST + 13; end
C_SETST + 13: begin
  a0 <= ss_mo; a1 <= ss_act;
  if (ss_act[7:0] == ACT_BFG_RAYS) `CALL(F_A_BFGSPRAY, C_SETST + 14)
  else `CALL(F_MOBJACTION, C_SETST + 14)
end
C_SETST + 14: begin ss_next <= `TOP; `DROP; st <= C_SETST + 16; end
C_SETST + 16: begin ss_mo <= `TOP; `DROP; st <= C_SETST + 15; end
C_SETST + 15: `RD(ss_mo + MO_TICS, C_SETST + 17)
C_SETST + 17: begin
  if (mrd == 0) begin ss_state <= ss_next; st <= C_SETST + 1; end
  else begin r0 <= 1; `RET; end
end

// ---- puff (04 6.3) a0,a1,a2 / blood (04 6.4) a0,a1,a2,a3 ----
F_SPAWNPUFF: begin pf_x <= a0; pf_y <= a1; pf_z <= a2; pf_kind <= 0; `PRANDOM(pf_r1) st <= C_PUFF + 1; end
F_SPAWNBLOOD: begin pf_x <= a0; pf_y <= a1; pf_z <= a2; pf_dmg <= a3; pf_kind <= 1; `PRANDOM(pf_r1) st <= C_PUFF + 1; end
C_PUFF + 1: begin `PRANDOM(r1) st <= C_PUFF + 2; end
C_PUFF + 2: begin
  a0 <= pf_x; a1 <= pf_y; a2 <= pf_z + ((pf_r1 - r1) << 10); a3 <= pf_kind[0] ? MT_BLOOD : MT_BULLET_PUFF;
  `CALL(F_SPAWNMOBJ, C_PUFF + 3)
end
C_PUFF + 3: begin pf_mo <= r0; `WR32(r0 + MO_MOMZ, pf_kind[0] ? 32'h20000 : 32'h10000, C_PUFF + 4) end
C_PUFF + 4: begin `PRANDOM(pf_r1) `RD(pf_mo + MO_TICS, C_PUFF + 5) end
C_PUFF + 5: `WR32(pf_mo + MO_TICS, SLT(mrd - {30'd0, pf_r1[1:0]}, 1) ? 32'd1 : mrd - {30'd0, pf_r1[1:0]}, C_PUFF + 6)
C_PUFF + 6: begin
  a0 <= pf_mo;
  if (pf_kind[0] == 1'b0) begin
    if (attackrange == 32'h400000) begin a1 <= S_BULLET_PUFF_3; `CALL(F_SETMOBJSTATE, C_RETURN) end
    else `RET
  end else begin
    if (SLE(pf_dmg, 12) && SGE(pf_dmg, 9)) begin a1 <= S_BLOOD_2; `CALL(F_SETMOBJSTATE, C_RETURN) end
    else if (SLT(pf_dmg, 9)) begin a1 <= S_BLOOD_3; `CALL(F_SETMOBJSTATE, C_RETURN) end
    else `RET
  end
end

// ---- missile launched by a monster (04 6.2): a0 source, a1 dest, a2 type -> r0 ----
F_SPAWNMISSILE: begin ms_src <= a0; ms_dst <= a1; ms_type <= a2; `RD(a0 + MO_X, C_MISS + 1) end
C_MISS + 1: begin a0 <= mrd; `RD(ms_src + MO_Y, C_MISS + 2) end
C_MISS + 2: begin a1 <= mrd; `RD(ms_src + MO_Z, C_MISS + 3) end
C_MISS + 3: begin a2 <= mrd + 32'h200000; a3 <= ms_type; `CALL(F_SPAWNMOBJ, C_MISS + 4) end
C_MISS + 4: begin ms_th <= r0; `RD(A_INFO(ms_type) + MI_SEESOUND, C_MISS + 5) end
C_MISS + 5: if (mrd != 0) begin a0 <= ms_th; a1 <= mrd; `CALL(F_S_STARTSOUND, C_MISS + 6) end else st <= C_MISS + 6;
C_MISS + 6: `WR32(ms_th + MO_TARGET, ms_src, C_MISS + 7)
C_MISS + 7: `RD(ms_src + MO_X, C_MISS + 8)
C_MISS + 8: begin a0 <= mrd; `RD(ms_src + MO_Y, C_MISS + 9) end
C_MISS + 9: begin a1 <= mrd; `RD(ms_dst + MO_X, C_MISS + 10) end
C_MISS + 10: begin a2 <= mrd; `RD(ms_dst + MO_Y, C_MISS + 11) end
C_MISS + 11: begin a3 <= mrd; `CALL(F_POINTTOANGLE, C_MISS + 12) end
C_MISS + 12: begin ms_an <= r0; `RD(ms_dst + MO_FLAGS, C_MISS + 13) end
C_MISS + 13: if (mrd & MF_SHADOW) begin `PRANDOM(ms_r1) st <= C_MISS + 14; end else st <= C_MISS + 16;
C_MISS + 14: begin `PRANDOM(r1) st <= C_MISS + 15; end
C_MISS + 15: begin ms_an <= ms_an + ((ms_r1 - r1) << 20); st <= C_MISS + 16; end
C_MISS + 16: `WR32(ms_th + MO_ANGLE, ms_an, C_MISS + 17)
C_MISS + 17: `RD(A_INFO(ms_type) + MI_SPEED, C_MISS + 18)
C_MISS + 18: begin ms_speed <= mrd; `RD(A_COS(ms_an >> 19), C_MISS + 19) end
C_MISS + 19: begin mul_a <= ms_speed; mul_b <= mrd; `RD(A_SINE(ms_an >> 19), C_MISS + 20) end
C_MISS + 20: begin mul2_a <= ms_speed; mul2_b <= mrd; st <= C_MISS + 21; end
C_MISS + 21: `WR32(ms_th + MO_MOMX, fmul, C_MISS + 22)
C_MISS + 22: `WR32(ms_th + MO_MOMY, fmul2, C_MISS + 23)
C_MISS + 23: `RD(ms_dst + MO_X, C_MISS + 24)
C_MISS + 24: begin ms_dist <= mrd; `RD(ms_src + MO_X, C_MISS + 25) end
C_MISS + 25: begin ms_dist <= ms_dist - mrd; `RD(ms_dst + MO_Y, C_MISS + 26) end
C_MISS + 26: begin ms_r1 <= mrd; `RD(ms_src + MO_Y, C_MISS + 27) end
C_MISS + 27: begin a0 <= APROXDIST(ms_dist, ms_r1 - mrd); a1 <= ms_speed; `CALL(F_IDIV, C_MISS + 28) end
C_MISS + 28: begin ms_dist <= SLT(r0, 1) ? 32'd1 : r0; `RD(ms_dst + MO_Z, C_MISS + 29) end
C_MISS + 29: begin ms_r1 <= mrd; `RD(ms_src + MO_Z, C_MISS + 30) end
C_MISS + 30: begin a0 <= ms_r1 - mrd; a1 <= ms_dist; `CALL(F_IDIV, C_MISS + 31) end
C_MISS + 31: `WR32(ms_th + MO_MOMZ, r0, C_MISS + 32)
C_MISS + 32: begin a0 <= ms_th; st <= C_MISS + 40; end
// launch check (04 6.2): a0 = missile; returns r0 = missile
C_MISS + 40: begin ms_th <= a0; `PRANDOM(ms_r1) `RD(a0 + MO_TICS, C_MISS + 41) end
C_MISS + 41: `WR32(ms_th + MO_TICS, SLT(mrd - {30'd0, ms_r1[1:0]}, 1) ? 32'd1 : mrd - {30'd0, ms_r1[1:0]}, C_MISS + 42)
C_MISS + 42: `RD(ms_th + MO_MOMX, C_MISS + 43)
C_MISS + 43: begin ms_r1 <= SHR(mrd, 1); `RD(ms_th + MO_X, C_MISS + 44) end
C_MISS + 44: begin a1 <= mrd + ms_r1; `WR32(ms_th + MO_X, mrd + ms_r1, C_MISS + 45) end
C_MISS + 45: `RD(ms_th + MO_MOMY, C_MISS + 46)
C_MISS + 46: begin ms_r1 <= SHR(mrd, 1); `RD(ms_th + MO_Y, C_MISS + 47) end
C_MISS + 47: begin a2 <= mrd + ms_r1; `WR32(ms_th + MO_Y, mrd + ms_r1, C_MISS + 48) end
C_MISS + 48: `RD(ms_th + MO_MOMZ, C_MISS + 49)
C_MISS + 49: begin ms_r1 <= SHR(mrd, 1); `RD(ms_th + MO_Z, C_MISS + 50) end
C_MISS + 50: `WR32(ms_th + MO_Z, mrd + ms_r1, C_MISS + 51)
C_MISS + 51: begin a0 <= ms_th; `PUSH({5'd0, ms_th}) `CALL(F_TRYMOVE, C_MISS + 52) end
C_MISS + 52: begin ms_th <= `TOP; `DROP; if (r0 == 0) begin a0 <= `TOP; `CALL(F_EXPLODEMISSILE, C_MISS + 53) end else st <= C_MISS + 53; end
C_MISS + 53: begin r0 <= ms_th; `RET; end

// ---- missile launched by a player (04 6.2): a0 source, a1 type ----
F_SPAWNPMISSILE: begin ms_src <= a0; ms_type <= a1; `RD(a0 + MO_ANGLE, C_PMISS + 1) end
C_PMISS + 1: begin ms_an <= mrd; a0 <= ms_src; a1 <= mrd; a2 <= 32'h4000000; `CALL(F_AIMLINEATTACK, C_PMISS + 2) end
C_PMISS + 2: begin
  ms_slope <= r0;
  if (linetarget == 0) begin ms_an <= ms_an + 32'h4000000; a0 <= ms_src; a1 <= ms_an + 32'h4000000; a2 <= 32'h4000000; `CALL(F_AIMLINEATTACK, C_PMISS + 3) end
  else st <= C_PMISS + 6;
end
C_PMISS + 3: begin
  ms_slope <= r0;
  if (linetarget == 0) begin ms_an <= ms_an - 32'h8000000; a0 <= ms_src; a1 <= ms_an - 32'h8000000; a2 <= 32'h4000000; `CALL(F_AIMLINEATTACK, C_PMISS + 4) end
  else st <= C_PMISS + 6;
end
C_PMISS + 4: begin ms_slope <= r0; if (linetarget == 0) `RD(ms_src + MO_ANGLE, C_PMISS + 5) else st <= C_PMISS + 6; end
C_PMISS + 5: begin ms_an <= mrd; ms_slope <= 0; st <= C_PMISS + 6; end
C_PMISS + 6: `RD(ms_src + MO_X, C_PMISS + 7)
C_PMISS + 7: begin a0 <= mrd; `RD(ms_src + MO_Y, C_PMISS + 8) end
C_PMISS + 8: begin a1 <= mrd; `RD(ms_src + MO_Z, C_PMISS + 9) end
C_PMISS + 9: begin a2 <= mrd + 32'h200000; a3 <= ms_type; `CALL(F_SPAWNMOBJ, C_PMISS + 10) end
C_PMISS + 10: begin ms_th <= r0; `RD(A_INFO(ms_type) + MI_SEESOUND, C_PMISS + 11) end
C_PMISS + 11: if (mrd != 0) begin a0 <= ms_th; a1 <= mrd; `CALL(F_S_STARTSOUND, C_PMISS + 12) end else st <= C_PMISS + 12;
C_PMISS + 12: `WR32(ms_th + MO_TARGET, ms_src, C_PMISS + 13)
C_PMISS + 13: `WR32(ms_th + MO_ANGLE, ms_an, C_PMISS + 14)
C_PMISS + 14: `RD(A_INFO(ms_type) + MI_SPEED, C_PMISS + 15)
C_PMISS + 15: begin ms_speed <= mrd; `RD(A_COS(ms_an >> 19), C_PMISS + 16) end
C_PMISS + 16: begin mul_a <= ms_speed; mul_b <= mrd; `RD(A_SINE(ms_an >> 19), C_PMISS + 17) end
C_PMISS + 17: begin mul2_a <= ms_speed; mul2_b <= mrd; st <= C_PMISS + 18; end
C_PMISS + 18: begin `WR32(ms_th + MO_MOMX, fmul, C_PMISS + 19) mul_a <= ms_speed; mul_b <= ms_slope; end
C_PMISS + 19: begin `WR32(ms_th + MO_MOMY, fmul2, C_PMISS + 20) end
C_PMISS + 20: `WR32(ms_th + MO_MOMZ, fmul, C_PMISS + 21)
C_PMISS + 21: begin a0 <= ms_th; st <= C_MISS + 40; end

// ---- a missile explodes (04 6.1): a0 ----
F_EXPLODEMISSILE: begin ex_mo <= a0; `WR32(a0 + MO_MOMX, 0, C_EXPL + 1) end
C_EXPL + 1: `WR32(ex_mo + MO_MOMY, 0, C_EXPL + 2)
C_EXPL + 2: `WR32(ex_mo + MO_MOMZ, 0, C_EXPL + 3)
C_EXPL + 3: `RD(ex_mo + MO_TYPE, C_EXPL + 4)
C_EXPL + 4: `RD(A_INFO(mrd) + MI_DEATHSTATE, C_EXPL + 5)
C_EXPL + 5: begin `PUSH({5'd0, ex_mo}) a0 <= ex_mo; a1 <= mrd; `CALL(F_SETMOBJSTATE, C_EXPL + 6) end
C_EXPL + 6: begin ex_mo <= `TOP; `DROP; `PRANDOM(r1) st <= C_EXPL + 7; end
C_EXPL + 7: `RD(ex_mo + MO_TICS, C_EXPL + 8)
C_EXPL + 8: `WR32(ex_mo + MO_TICS, SLT(mrd - {30'd0, r1[1:0]}, 1) ? 32'd1 : mrd - {30'd0, r1[1:0]}, C_EXPL + 9)
C_EXPL + 9: `RD(ex_mo + MO_FLAGS, C_EXPL + 10)
C_EXPL + 10: `WR32(ex_mo + MO_FLAGS, mrd & ~MF_MISSILE, C_EXPL + 11)
C_EXPL + 11: `RD(ex_mo + MO_TYPE, C_EXPL + 12)
C_EXPL + 12: `RD(A_INFO(mrd) + MI_DEATHSOUND, C_EXPL + 13)
C_EXPL + 13: if (mrd != 0) begin a0 <= ex_mo; a1 <= mrd; `CALL(F_S_STARTSOUND, C_RETURN) end else `RET

// ---- an object's turn (04 4): a0 ----
F_MOBJTHINKER: begin mt_mo <= a0; `RD(a0 + MO_MOMX, C_MTHINK + 1) end
C_MTHINK + 1: if (mrd != 0) st <= C_MTHINK + 4; else `RD(mt_mo + MO_MOMY, C_MTHINK + 2)
C_MTHINK + 2: if (mrd != 0) st <= C_MTHINK + 4; else `RD(mt_mo + MO_FLAGS, C_MTHINK + 3)
C_MTHINK + 3: if (mrd & MF_SKULLFLY) st <= C_MTHINK + 4; else st <= C_MTHINK + 6;
C_MTHINK + 4: begin a0 <= mt_mo; `CALL(C_XYM, C_MTHINK + 5) end
C_MTHINK + 5: `RD(mt_mo + TH_FUNC, C_MTHINK + 22)
C_MTHINK + 22: if (mrd == TK_REMOVED) `RET else st <= C_MTHINK + 6;
C_MTHINK + 6: `RD(mt_mo + MO_Z, C_MTHINK + 7)
C_MTHINK + 7: begin mt_tics <= mrd; `RD(mt_mo + MO_FLOORZ, C_MTHINK + 8) end
C_MTHINK + 8: if (mrd != mt_tics) st <= C_MTHINK + 10; else `RD(mt_mo + MO_MOMZ, C_MTHINK + 9)
C_MTHINK + 9: if (mrd != 0) st <= C_MTHINK + 10; else st <= C_MTHINK + 12;
C_MTHINK + 10: begin a0 <= mt_mo; `CALL(C_ZM, C_MTHINK + 11) end
C_MTHINK + 11: `RD(mt_mo + TH_FUNC, C_MTHINK + 23)
C_MTHINK + 23: if (mrd == TK_REMOVED) `RET else st <= C_MTHINK + 12;
C_MTHINK + 12: `RD(mt_mo + MO_TICS, C_MTHINK + 13)
C_MTHINK + 13: begin
  if (mrd != 32'hFFFFFFFF) begin
    `WR32(mt_mo + MO_TICS, mrd - 1, C_MTHINK + 14)
    mt_tics <= mrd - 1;
  end else st <= C_MTHINK + 16;
end
C_MTHINK + 14: if (mt_tics == 0) `RD(mt_mo + MO_STATE, C_MTHINK + 15) else `RET
C_MTHINK + 15: `RD(A_STATE(mrd) + ST_NEXT, C_MTHINK + 24)
C_MTHINK + 24: begin a0 <= mt_mo; a1 <= mrd; `CALL(F_SETMOBJSTATE, C_RETURN) end
// coming back to life (04 8.1)
C_MTHINK + 16: `RD(mt_mo + MO_FLAGS, C_MTHINK + 17)
C_MTHINK + 17: if (!(mrd & MF_COUNTKILL) || !respawnmonsters) `RET else `RD(mt_mo + MO_MOVECOUNT, C_MTHINK + 18)
C_MTHINK + 18: begin mt_tics <= mrd + 1; `WR32(mt_mo + MO_MOVECOUNT, mrd + 1, C_MTHINK + 19) end
C_MTHINK + 19: begin
  if (SLT(mt_tics, 420)) `RET
  else if (leveltime[4:0] != 0) `RET
  else begin `PRANDOM(r1) st <= C_MTHINK + 20; end
end
C_MTHINK + 20: if (r1 > 4) `RET else begin a0 <= mt_mo; `CALL(C_NRESP, C_RETURN) end
