// ===========================================================================
// p05_move.vh : side tests, openings, cell iterators, position check, moves,
//               teleport placement, sliding, blasts, squeeze check (05 1-6, 11, 12, 14.1)
// ===========================================================================

// ---------------------------------------------------------------- side tests
// 05 1.1: point (p5_px,p5_py), line (p5_lx,p5_ly,p5_ldx,p5_ldy) -> p5_side 0 front / 1 back
P5_POLS: begin
  if (p5_ldx == 0) begin p5_side <= SLE(p5_px, p5_lx) ? {1'b0, SGT(p5_ldy, 0)} : {1'b0, SLT(p5_ldy, 0)}; `RET; end
  else if (p5_ldy == 0) begin p5_side <= SLE(p5_py, p5_ly) ? {1'b0, SLT(p5_ldx, 0)} : {1'b0, SGT(p5_ldx, 0)}; `RET; end
  else begin
    mul_a <= SHR(p5_ldy, 16); mul_b <= p5_px - p5_lx; mul2_a <= p5_py - p5_ly; mul2_b <= SHR(p5_ldx, 16);
    st <= P5_U + 1;
  end
end
P5_U + 1: begin p5_side <= SLT(fmul2, fmul) ? 2'd0 : 2'd1; `RET; end
// 05 1.2: side of a trace / divline
P5_PODS: begin
  p5_b0 = p5_px - p5_lx; p5_b1 = p5_py - p5_ly;
  if (p5_ldx == 0) begin p5_side <= SLE(p5_px, p5_lx) ? {1'b0, SGT(p5_ldy, 0)} : {1'b0, SLT(p5_ldy, 0)}; `RET; end
  else if (p5_ldy == 0) begin p5_side <= SLE(p5_py, p5_ly) ? {1'b0, SLT(p5_ldx, 0)} : {1'b0, SGT(p5_ldx, 0)}; `RET; end
  else if ((p5_ldy ^ p5_ldx ^ p5_b0 ^ p5_b1) & 32'h80000000) begin
    p5_side <= ((p5_ldy ^ p5_b0) & 32'h80000000) ? 2'd1 : 2'd0; `RET;
  end else begin
    mul_a <= SHR(p5_ldy, 8); mul_b <= SHR(p5_b0, 8); mul2_a <= SHR(p5_b1, 8); mul2_b <= SHR(p5_ldx, 8);
    st <= P5_U + 1;
  end
end
// 05 13.3: sight side test -> 0 front, 1 back, 2 on the line
P5_DLS: begin
  if (p5_ldx == 0) begin
    if (p5_px == p5_lx) p5_side <= 2'd2;
    else p5_side <= SLE(p5_px, p5_lx) ? {1'b0, SGT(p5_ldy, 0)} : {1'b0, SLT(p5_ldy, 0)};
    `RET;
  end else if (p5_ldy == 0) begin
    if (p5_px == p5_ly) p5_side <= 2'd2;      // x compared with y: original mistake
    else p5_side <= SLE(p5_py, p5_ly) ? {1'b0, SLT(p5_ldx, 0)} : {1'b0, SGT(p5_ldx, 0)};
    `RET;
  end else begin
    mul_a <= SHR(p5_ldy, 16); mul_b <= SHR(p5_px - p5_lx, 16); mul2_a <= SHR(p5_py - p5_ly, 16); mul2_b <= SHR(p5_ldx, 16);
    st <= P5_U + 5;
  end
end
P5_U + 5: begin
  if (SLT(mul2_p[31:0], mul_p[31:0])) p5_side <= 2'd0;
  else if (mul2_p[31:0] == mul_p[31:0]) p5_side <= 2'd2;
  else p5_side <= 2'd1;
  `RET;
end
// 05 1.4: crossing fraction. trace = (p5_ax,p5_ay,p5_adx,p5_ady), other line = (p5_lx,p5_ly,p5_ldx,p5_ldy)
P5_IVEC: begin mul_a <= SHR(p5_ldy, 8); mul_b <= p5_adx; mul2_a <= SHR(p5_ldx, 8); mul2_b <= p5_ady; st <= P5_U + 9; end
P5_U + 9: begin
  p5_den <= fmul - fmul2;
  mul_a <= SHR(p5_lx - p5_ax, 8); mul_b <= p5_ldy; mul2_a <= SHR(p5_ay - p5_ly, 8); mul2_b <= p5_ldx;
  st <= P5_U + 10;
end
P5_U + 10: begin
  if (p5_den == 0) begin r0 <= 0; `RET; end
  else begin a0 <= fmul + fmul2; a1 <= p5_den; `CALL(F_FIXDIV, C_RETURN) end
end
// 05 1.5: opening of line p5_oln. Also p5_odf / p5_odc: floors / ceilings differ (1 if no back side)
P5_OPEN: `RD(p5_oln + LN_SIDE1, P5_U + 13)
P5_U + 13: begin
  if (mrd == 32'hFFFFFFFF) begin openrange <= 0; p5_odf <= 1'b1; p5_odc <= 1'b1; `RET; end
  else `RD(p5_oln + LN_FRONTSEC, P5_U + 14)
end
P5_U + 14: begin p5_ofs <= mrd; `RD(p5_oln + LN_BACKSEC, P5_U + 15) end
P5_U + 15: begin p5_obs <= mrd; `RD(p5_ofs + SEC_CEILH, P5_U + 16) end
P5_U + 16: begin p5_oc <= mrd; `RD(p5_obs + SEC_CEILH, P5_U + 17) end
P5_U + 17: begin
  opentop <= SLT(p5_oc, mrd) ? p5_oc : mrd; p5_odc <= (p5_oc != mrd);
  `RD(p5_ofs + SEC_FLOORH, P5_U + 18)
end
P5_U + 18: begin p5_of <= mrd; `RD(p5_obs + SEC_FLOORH, P5_U + 19) end
P5_U + 19: begin
  if (SGT(p5_of, mrd)) begin openbottom <= p5_of; lowfloor <= mrd; end
  else begin openbottom <= mrd; lowfloor <= p5_of; end
  p5_odf <= (p5_of != mrd);
  st <= P5_U + 20;
end
P5_U + 20: begin openrange <= opentop - openbottom; `RET; end
// load first point and lengths of line p5_ln
P5_GEO: `RD(p5_ln + LN_V1X, P5_U + 25)
P5_U + 25: begin p5_gx <= mrd; p5_lx <= mrd; `RD(p5_ln + LN_V1Y, P5_U + 26) end
P5_U + 26: begin p5_gy <= mrd; p5_ly <= mrd; `RD(p5_ln + LN_DX, P5_U + 27) end
P5_U + 27: begin p5_gdx <= mrd; p5_ldx <= mrd; `RD(p5_ln + LN_DY, P5_U + 28) end
P5_U + 28: begin p5_gdy <= mrd; p5_ldy <= mrd; `RET; end

// ---------------------------------------------------------------- small exports
F_LINEOPENING: begin p5_oln <= a0; st <= P5_OPEN; end
F_POINTONLINESIDE: begin p5_px <= a0; p5_py <= a1; p5_ln <= a2; `CALL(P5_GEO, P5_U + 30) end
P5_U + 30: `CALL(P5_POLS, P5_U + 31)
P5_U + 31: begin r0 <= {30'd0, p5_side}; `RET; end
// box (top,bottom,left,right at a0) against line a1 -> 0, 1 or -1
F_BOXONLINESIDE: begin p5_ln <= a1; `RD(a0 + BOXTOP, P5_U + 32) p5_t <= a0; end
P5_U + 32: begin p5_bt <= mrd; `RD(p5_t + BOXBOTTOM, P5_U + 33) end
P5_U + 33: begin p5_bb <= mrd; `RD(p5_t + BOXLEFT, P5_U + 34) end
P5_U + 34: begin p5_bl <= mrd; `RD(p5_t + BOXRIGHT, P5_U + 35) end
P5_U + 35: begin p5_br <= mrd; `CALL(P5_GEO, P5_U + 36) end
P5_U + 36: `RD(p5_ln + LN_SLOPE, P5_U + 37)
P5_U + 37: begin
  p5_slope <= mrd;
  case (mrd[1:0])
    2'd0: begin p5_p1 <= {1'b0, SGT(p5_bt, p5_ly) ^ SLT(p5_ldx, 0)}; p5_side <= {1'b0, SGT(p5_bb, p5_ly) ^ SLT(p5_ldx, 0)}; st <= P5_U + 40; end
    2'd1: begin p5_p1 <= {1'b0, SLT(p5_br, p5_lx) ^ SLT(p5_ldy, 0)}; p5_side <= {1'b0, SLT(p5_bl, p5_lx) ^ SLT(p5_ldy, 0)}; st <= P5_U + 40; end
    2'd2: begin p5_px <= p5_bl; p5_py <= p5_bt; `CALL(P5_POLS, P5_U + 38) end
    default: begin p5_px <= p5_br; p5_py <= p5_bt; `CALL(P5_POLS, P5_U + 38) end
  endcase
end
P5_U + 38: begin
  p5_p1 <= p5_side;
  if (p5_slope[1:0] == 2'd2) begin p5_px <= p5_br; p5_py <= p5_bb; end else begin p5_px <= p5_bl; p5_py <= p5_bb; end
  `CALL(P5_POLS, P5_U + 40)
end
P5_U + 40: begin r0 <= (p5_p1 == p5_side) ? {30'd0, p5_side} : 32'hFFFFFFFF; `RET; end

// ---------------------------------------------------------------- lines of a cell (05 2)
// p5_bx, p5_by, p5_lcb (1 = touch lines of a position check, 2 = crossings of a trace) -> r0 = 0 if stopped
// The callbacks never call anything that comes back here, so nothing is saved.
P5_BLI: begin
  if (p5_bx[31] || p5_by[31] || SGE(p5_bx, bmapwidth) || SGE(p5_by, bmapheight)) begin r0 <= 1; `RET; end
  else begin mul_a <= p5_by; mul_b <= bmapwidth; st <= P5_BLI + 1; end
end
P5_BLI + 1: `RD(bmap_lump + 27'd8 + {mul_p[25:0] + p5_bx[25:0], 1'b0}, P5_BLI + 2)
P5_BLI + 2: begin p5_lp <= bmap_lump + {mrd[15:0], 1'b0}; `RD(bmap_lump + {mrd[15:0], 1'b0}, P5_BLI + 3) end
P5_BLI + 3: begin
  if (mrd[15:0] == 16'hFFFF) begin r0 <= 1; `RET; end
  else begin p5_ln <= lines + {mrd[15:0], 7'd0}; `RD(lines + {mrd[15:0], 7'd0} + LN_VALID, P5_BLI + 4) end
end
P5_BLI + 4: begin
  if (mrd == validcount) begin p5_lp <= p5_lp + 27'd2; `RD(p5_lp + 27'd2, P5_BLI + 3) end
  else `WR32(p5_ln + LN_VALID, validcount, P5_BLI + 5)
end
P5_BLI + 5: if (p5_lcb == 2'd1) `CALL(P5_CL, P5_BLI + 6) else `CALL(P5_ADDL, P5_BLI + 6)
P5_BLI + 6: begin
  if (r0 == 0) `RET
  else begin p5_lp <= p5_lp + 27'd2; `RD(p5_lp + 27'd2, P5_BLI + 3) end
end

// ---------------------------------------------------------------- objects of a cell (05 2)
// p5_bx, p5_by, p5_cb -> r0 = 0 if a callback stopped it. The next object is looked up after the callback.
F_BLOCKTHINGSITER: begin p5_bx <= a0; p5_by <= a1; p5_cb <= a2[7:0]; st <= P5_BTI; end
P5_BTI: begin
  if (p5_bx[31] || p5_by[31] || SGE(p5_bx, bmapwidth) || SGE(p5_by, bmapheight)) begin r0 <= 1; `RET; end
  else begin mul_a <= p5_by; mul_b <= bmapwidth; st <= P5_BTI + 1; end
end
P5_BTI + 1: `RD(blocklinks + {mul_p[24:0] + p5_bx[24:0], 2'b00}, P5_BTI + 2)
P5_BTI + 2: begin p5_mo <= mrd[26:0]; st <= P5_BTI + 3; end
P5_BTI + 3: begin
  if (p5_mo == 0) begin r0 <= 1; `RET; end
  else if (p5_cb == CB_ADDTHING) begin a0 <= {5'd0, p5_mo}; `CALL(P5_ADDT, P5_BTI + 7) end   // never comes back here
  else begin `PUSH({5'd0, p5_mo}) st <= P5_BTI + 4; end
end
P5_BTI + 4: begin
  `PUSH({24'd0, p5_cb}) a0 <= {5'd0, p5_mo};
  case (p5_cb)
    CB_VILECHECK:  `CALL(F_PIT_VILECHECK, P5_BTI + 5)
    CB_CHECKTHING: `CALL(P5_CT, P5_BTI + 5)
    CB_STOMP:      `CALL(P5_TP + 40, P5_BTI + 5)
    CB_RADIUS:     `CALL(P5_RA + 20, P5_BTI + 5)
    CB_CHANGESEC:  `CALL(P5_CS + 20, P5_BTI + 5)
    default:       `FATAL(8'h52)
  endcase
end
P5_BTI + 5: begin p5_cb <= `TOP; `DROP; st <= P5_BTI + 6; end
P5_BTI + 6: begin p5_mo <= `TOP; `DROP; if (r0 == 0) `RET else st <= P5_BTI + 7; end
P5_BTI + 7: `RD(p5_mo + MO_BNEXT, P5_BTI + 2)

// ---------------------------------------------------------------- position check (05 3)
F_CHECKPOSITION: begin tmthing <= a0[26:0]; tmx <= a1; tmy <= a2; `RD(a0 + MO_FLAGS, P5_CP + 1) end
P5_CP + 1: begin tmflags <= mrd; `RD(tmthing + MO_RADIUS, P5_CP + 2) end
P5_CP + 2: begin
  tmbbox_top <= tmy + mrd; tmbbox_bot <= tmy - mrd; tmbbox_right <= tmx + mrd; tmbbox_left <= tmx - mrd;
  a0 <= tmx; a1 <= tmy; `CALL(F_POINTINSUBSEC, P5_CP + 3)
end
P5_CP + 3: `RD(r0 + SS_SECTOR, P5_CP + 4)
P5_CP + 4: begin p5_t <= mrd; `RD(mrd + SEC_FLOORH, P5_CP + 5) end
P5_CP + 5: begin tmfloorz <= mrd; tmdropoffz <= mrd; `RD(p5_t + SEC_CEILH, P5_CP + 6) end
P5_CP + 6: begin
  tmceilingz <= mrd; ceilingline <= 0; validcount <= validcount + 1; numspechit <= 0;
  if (tmflags & MF_NOCLIP) begin r0 <= 1; `RET; end
  else begin
    p5_cxl <= SHR(tmbbox_left - bmaporgx - 32'h200000, 23);  p5_cx <= SHR(tmbbox_left - bmaporgx - 32'h200000, 23);
    p5_cxh <= SHR(tmbbox_right - bmaporgx + 32'h200000, 23);
    p5_cyl <= SHR(tmbbox_bot - bmaporgy - 32'h200000, 23);   p5_cy <= SHR(tmbbox_bot - bmaporgy - 32'h200000, 23);
    p5_cyh <= SHR(tmbbox_top - bmaporgy + 32'h200000, 23);
    st <= P5_CP + 7;
  end
end
// objects: columns low to high, rows low to high within
P5_CP + 7: begin
  if (SGT(p5_cx, p5_cxh)) st <= P5_CP + 20;
  else if (SGT(p5_cy, p5_cyh)) begin p5_cx <= p5_cx + 1; p5_cy <= p5_cyl; end
  else begin `PUSH(p5_cx) st <= P5_CP + 8; end
end
P5_CP + 8:  begin `PUSH(p5_cy)  st <= P5_CP + 9; end
P5_CP + 9:  begin `PUSH(p5_cxh) st <= P5_CP + 10; end
P5_CP + 10: begin `PUSH(p5_cyl) st <= P5_CP + 11; end
P5_CP + 11: begin `PUSH(p5_cyh) p5_bx <= p5_cx; p5_by <= p5_cy; p5_cb <= CB_CHECKTHING; `CALL(P5_BTI, P5_CP + 12) end
P5_CP + 12: begin p5_cyh <= `TOP; `DROP; st <= P5_CP + 13; end
P5_CP + 13: begin p5_cyl <= `TOP; `DROP; st <= P5_CP + 14; end
P5_CP + 14: begin p5_cxh <= `TOP; `DROP; st <= P5_CP + 15; end
P5_CP + 15: begin p5_cy  <= `TOP; `DROP; st <= P5_CP + 16; end
P5_CP + 16: begin p5_cx  <= `TOP; `DROP; if (r0 == 0) `RET else st <= P5_CP + 17; end
P5_CP + 17: begin p5_cy <= p5_cy + 1; st <= P5_CP + 7; end
// lines
P5_CP + 20: begin
  p5_cxl <= SHR(tmbbox_left - bmaporgx, 23);  p5_cx <= SHR(tmbbox_left - bmaporgx, 23);
  p5_cxh <= SHR(tmbbox_right - bmaporgx, 23);
  p5_cyl <= SHR(tmbbox_bot - bmaporgy, 23);   p5_cy <= SHR(tmbbox_bot - bmaporgy, 23);
  p5_cyh <= SHR(tmbbox_top - bmaporgy, 23);
  st <= P5_CP + 21;
end
P5_CP + 21: begin
  if (SGT(p5_cx, p5_cxh)) begin r0 <= 1; `RET; end
  else if (SGT(p5_cy, p5_cyh)) begin p5_cx <= p5_cx + 1; p5_cy <= p5_cyl; end
  else begin p5_bx <= p5_cx; p5_by <= p5_cy; p5_lcb <= 2'd1; `CALL(P5_BLI, P5_CP + 22) end
end
P5_CP + 22: begin if (r0 == 0) `RET else begin p5_cy <= p5_cy + 1; st <= P5_CP + 21; end end

// ---- touching another object (05 3.2), a0 = object ----
P5_CT: begin p5_th <= a0[26:0]; `RD(a0 + MO_FLAGS, P5_CT + 1) end
P5_CT + 1: begin
  p5_thf <= mrd;
  if (!(mrd & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE))) begin r0 <= 1; `RET; end
  else `RD(p5_th + MO_RADIUS, P5_CT + 2)
end
P5_CT + 2: begin p5_t <= mrd; `RD(tmthing + MO_RADIUS, P5_CT + 3) end
P5_CT + 3: begin p5_bd <= p5_t + mrd; `RD(p5_th + MO_X, P5_CT + 4) end
P5_CT + 4: if (SGE(ABS(mrd - tmx), p5_bd)) begin r0 <= 1; `RET; end else `RD(p5_th + MO_Y, P5_CT + 5)
P5_CT + 5: begin
  if (SGE(ABS(mrd - tmy), p5_bd) || p5_th == tmthing) begin r0 <= 1; `RET; end
  else `RD(tmthing + MO_FLAGS, P5_CT + 6)
end
P5_CT + 6: begin
  if (mrd & MF_SKULLFLY) begin `PRANDOM(p5_rnd) `RD(tmthing + MO_TYPE, P5_CT + 10) end
  else if (mrd & MF_MISSILE) `RD(tmthing + MO_Z, P5_CT + 20)
  else st <= P5_CT + 40;
end
// charging lost soul
P5_CT + 10: `RD(A_INFO(mrd) + MI_DAMAGE, P5_CT + 11)
P5_CT + 11: begin mul_a <= {29'd0, p5_rnd[2:0]} + 32'd1; mul_b <= mrd; st <= P5_CT + 12; end
P5_CT + 12: begin a0 <= {5'd0, p5_th}; a1 <= {5'd0, tmthing}; a2 <= {5'd0, tmthing}; a3 <= mul_p[31:0]; `CALL(F_DAMAGEMOBJ, P5_CT + 13) end
P5_CT + 13: `RD(tmthing + MO_FLAGS, P5_CT + 14)        // tmthing may now be another object (05 0.2)
P5_CT + 14: `WR32(tmthing + MO_FLAGS, mrd & ~MF_SKULLFLY, P5_CT + 15)
P5_CT + 15: `WR32(tmthing + MO_MOMX, 0, P5_CT + 16)
P5_CT + 16: `WR32(tmthing + MO_MOMY, 0, P5_CT + 17)
P5_CT + 17: `WR32(tmthing + MO_MOMZ, 0, P5_CT + 18)
P5_CT + 18: `RD(tmthing + MO_TYPE, P5_CT + 19)
P5_CT + 19: `RD(A_INFO(mrd) + MI_SPAWNSTATE, P5_CT + 30)
P5_CT + 30: begin a0 <= {5'd0, tmthing}; a1 <= mrd; `CALL(F_SETMOBJSTATE, P5_CT + 31) end
P5_CT + 31: begin r0 <= 0; `RET; end
// missile
P5_CT + 20: begin p5_mz <= mrd; `RD(p5_th + MO_Z, P5_CT + 21) end
P5_CT + 21: begin p5_tz <= mrd; `RD(p5_th + MO_HEIGHT, P5_CT + 22) end
P5_CT + 22: if (SGT(p5_mz, p5_tz + mrd)) begin r0 <= 1; `RET; end else `RD(tmthing + MO_HEIGHT, P5_CT + 23)
P5_CT + 23: if (SLT(p5_mz + mrd, p5_tz)) begin r0 <= 1; `RET; end else `RD(tmthing + MO_TARGET, P5_CT + 24)
P5_CT + 24: begin p5_tgt <= mrd[26:0]; if (mrd != 0) `RD(mrd + MO_TYPE, P5_CT + 25) else st <= P5_CT + 32; end
P5_CT + 25: begin p5_ttype <= mrd; `RD(p5_th + MO_TYPE, P5_CT + 26) end
P5_CT + 26: begin
  if (p5_ttype == mrd || (p5_ttype == MT_HELL_KNIGHT && mrd == MT_BARON) || (p5_ttype == MT_BARON && mrd == MT_HELL_KNIGHT)) begin
    if (p5_th == p5_tgt) begin r0 <= 1; `RET; end
    else if (mrd != MT_PLAYER) begin r0 <= 0; `RET; end
    else st <= P5_CT + 32;
  end else st <= P5_CT + 32;
end
P5_CT + 32: begin
  if (!(p5_thf & MF_SHOOTABLE)) begin r0 <= (p5_thf & MF_SOLID) ? 32'd0 : 32'd1; `RET; end
  else begin `PRANDOM(p5_rnd) `RD(tmthing + MO_TYPE, P5_CT + 33) end
end
P5_CT + 33: `RD(A_INFO(mrd) + MI_DAMAGE, P5_CT + 34)
P5_CT + 34: begin mul_a <= {29'd0, p5_rnd[2:0]} + 32'd1; mul_b <= mrd; st <= P5_CT + 35; end
P5_CT + 35: begin a0 <= {5'd0, p5_th}; a1 <= {5'd0, tmthing}; a2 <= {5'd0, p5_tgt}; a3 <= mul_p[31:0]; `CALL(F_DAMAGEMOBJ, P5_CT + 31) end
// pickup / anything else
P5_CT + 40: begin
  if (p5_thf & MF_SPECIAL) begin
    if (tmflags & MF_PICKUP) begin
      `PUSH(p5_thf & MF_SOLID) a0 <= {5'd0, p5_th}; a1 <= {5'd0, tmthing}; `CALL(F_TOUCHSPECIAL, P5_CT + 41)
    end else begin r0 <= (p5_thf & MF_SOLID) ? 32'd0 : 32'd1; `RET; end
  end else begin r0 <= (p5_thf & MF_SOLID) ? 32'd0 : 32'd1; `RET; end
end
P5_CT + 41: begin r0 <= (`TOP != 0) ? 32'd0 : 32'd1; `DROP; `RET; end

// ---- touching a line (05 3.3), p5_ln ----
P5_CL: `RD(p5_ln + LN_BBOX + BOXLEFT, P5_CL + 1)
P5_CL + 1: if (SLE(tmbbox_right, mrd)) begin r0 <= 1; `RET; end else `RD(p5_ln + LN_BBOX + BOXRIGHT, P5_CL + 2)
P5_CL + 2: if (SGE(tmbbox_left, mrd)) begin r0 <= 1; `RET; end else `RD(p5_ln + LN_BBOX + BOXBOTTOM, P5_CL + 3)
P5_CL + 3: if (SLE(tmbbox_top, mrd)) begin r0 <= 1; `RET; end else `RD(p5_ln + LN_BBOX + BOXTOP, P5_CL + 4)
P5_CL + 4: if (SGE(tmbbox_bot, mrd)) begin r0 <= 1; `RET; end else `RD(p5_ln + LN_SLOPE, P5_CL + 5)
// horizontal and vertical lines are always crossed once the boxes overlap
P5_CL + 5: begin p5_slope <= mrd; if (mrd[1] == 1'b0) st <= P5_CL + 10; else `CALL(P5_GEO, P5_CL + 6) end
P5_CL + 6: begin
  if (p5_slope[1:0] == 2'd2) begin p5_px <= tmbbox_left; p5_py <= tmbbox_top; end
  else begin p5_px <= tmbbox_right; p5_py <= tmbbox_top; end
  `CALL(P5_POLS, P5_CL + 7)
end
P5_CL + 7: begin
  p5_p1 <= p5_side;
  if (p5_slope[1:0] == 2'd2) begin p5_px <= tmbbox_right; p5_py <= tmbbox_bot; end
  else begin p5_px <= tmbbox_left; p5_py <= tmbbox_bot; end
  `CALL(P5_POLS, P5_CL + 8)
end
P5_CL + 8: if (p5_side == p5_p1) begin r0 <= 1; `RET; end else st <= P5_CL + 10;
P5_CL + 10: `RD(p5_ln + LN_BACKSEC, P5_CL + 11)
P5_CL + 11: if (mrd == 0) begin r0 <= 0; `RET; end else `RD(tmthing + MO_FLAGS, P5_CL + 12)
P5_CL + 12: if (!(mrd & MF_MISSILE)) `RD(p5_ln + LN_FLAGS, P5_CL + 13) else st <= P5_CL + 15;
P5_CL + 13: begin
  if (mrd & ML_BLOCKING) begin r0 <= 0; `RET; end
  else if (mrd & ML_BLOCKMONSTERS) `RD(tmthing + MO_PLAYER, P5_CL + 14)
  else st <= P5_CL + 15;
end
P5_CL + 14: if (mrd == 0) begin r0 <= 0; `RET; end else st <= P5_CL + 15;
P5_CL + 15: begin p5_oln <= p5_ln; `CALL(P5_OPEN, P5_CL + 16) end
P5_CL + 16: begin
  if (SLT(opentop, tmceilingz)) begin tmceilingz <= opentop; ceilingline <= p5_ln; end
  if (SGT(openbottom, tmfloorz)) tmfloorz <= openbottom;
  if (SLT(lowfloor, tmdropoffz)) tmdropoffz <= lowfloor;
  `RD(p5_ln + LN_SPECIAL, P5_CL + 17)
end
P5_CL + 17: begin
  if (mrd == 0) begin r0 <= 1; `RET; end
  else if (numspechit[31] || numspechit >= 32'd512) `FATAL(8'h51)
  else begin
    // 14.1: from the 9th on the value 0x01C09C98 + 62 * line number lands on other values
    p5_b0 = {5'd0, (p5_ln - lines) >> 7};
    p5_b1 = 32'h01C09C98 + (p5_b0 << 6) - (p5_b0 << 1);
    case (numspechit + 32'd1)
      32'd9:  tmbbox_top <= p5_b1;
      32'd10: tmbbox_bot <= p5_b1;
      32'd11: tmbbox_left <= p5_b1;
      32'd12: tmbbox_right <= p5_b1;
      32'd13: crushchange <= p5_b1;
      32'd14: nofit <= 1'b0;
      default: ;
    endcase
`ifdef TRACE_P05
    if (numspechit >= 32'd8) $display("P05 spechit overflow #%0d line %0d tic %0d", numspechit + 1, p5_b0, gametic);
`endif
    numspechit <= numspechit + 32'd1;
    r0 <= 1;
    `WR32(SPECHIT + {numspechit[8:0], 2'b00}, {5'd0, p5_ln}, C_RETURN)
  end
end

// ---------------------------------------------------------------- moving (05 4)
F_TRYMOVE: begin floatok <= 1'b0; p5_tmo <= a0[26:0]; p5_tx <= a1; p5_ty <= a2; `PUSH(a0) st <= P5_TM + 1; end
P5_TM + 1: begin `PUSH(p5_tx) st <= P5_TM + 2; end
P5_TM + 2: begin `PUSH(p5_ty) a0 <= {5'd0, p5_tmo}; a1 <= p5_tx; a2 <= p5_ty; `CALL(F_CHECKPOSITION, P5_TM + 3) end
P5_TM + 3: begin p5_ty <= `TOP; `DROP; st <= P5_TM + 4; end
P5_TM + 4: begin p5_tx <= `TOP; `DROP; st <= P5_TM + 5; end
P5_TM + 5: begin p5_tmo <= `TOP; `DROP; if (r0 == 0) `RET else st <= P5_TM + 9; end
P5_TM + 9: `RD(p5_tmo + MO_FLAGS, P5_TM + 6)
P5_TM + 6: begin p5_tflags <= mrd; if (mrd & MF_NOCLIP) st <= P5_TM + 20; else `RD(p5_tmo + MO_HEIGHT, P5_TM + 7) end
P5_TM + 7: begin
  p5_th2 <= mrd;
  if (SLT(tmceilingz - tmfloorz, mrd)) begin r0 <= 0; `RET; end
  else begin floatok <= 1'b1; `RD(p5_tmo + MO_Z, P5_TM + 8) end
end
P5_TM + 8: begin
  if (!(p5_tflags & MF_TELEPORT) && SLT(tmceilingz - mrd, p5_th2)) begin r0 <= 0; `RET; end
  else if (!(p5_tflags & MF_TELEPORT) && SGT(tmfloorz - mrd, 32'h180000)) begin r0 <= 0; `RET; end
  else if (!(p5_tflags & (MF_DROPOFF | MF_FLOAT)) && SGT(tmfloorz - tmdropoffz, 32'h180000)) begin r0 <= 0; `RET; end
  else st <= P5_TM + 20;
end
P5_TM + 20: begin a0 <= {5'd0, p5_tmo}; `CALL(F_UNSETTHINGPOS, P5_TM + 21) end
P5_TM + 21: `RD(p5_tmo + MO_X, P5_TM + 22)
P5_TM + 22: begin p5_oldx <= mrd; `RD(p5_tmo + MO_Y, P5_TM + 23) end
P5_TM + 23: begin p5_oldy <= mrd; `WR32(p5_tmo + MO_FLOORZ, tmfloorz, P5_TM + 24) end
P5_TM + 24: `WR32(p5_tmo + MO_CEILZ, tmceilingz, P5_TM + 25)
P5_TM + 25: `WR32(p5_tmo + MO_X, p5_tx, P5_TM + 26)
P5_TM + 26: `WR32(p5_tmo + MO_Y, p5_ty, P5_TM + 27)
P5_TM + 27: begin a0 <= {5'd0, p5_tmo}; `CALL(F_SETTHINGPOS, P5_TM + 28) end
P5_TM + 28: if (p5_tflags & (MF_TELEPORT | MF_NOCLIP)) begin r0 <= 1; `RET; end else st <= P5_TM + 30;
// crossing lines (05 4.3): while (numspechit--)
P5_TM + 30: begin
  numspechit <= numspechit - 32'd1;
  if (numspechit == 0 || numspechit[31]) begin r0 <= 1; `RET; end
  else `RD(SPECHIT + {numspechit[8:0] - 9'd1, 2'b00}, P5_TM + 31)
end
P5_TM + 31: begin p5_ln <= mrd[26:0]; p5_cln <= mrd[26:0]; `CALL(P5_GEO, P5_TM + 32) end
P5_TM + 32: `RD(p5_tmo + MO_X, P5_TM + 33)
P5_TM + 33: begin p5_px <= mrd; `RD(p5_tmo + MO_Y, P5_TM + 34) end
P5_TM + 34: begin p5_py <= mrd; `CALL(P5_POLS, P5_TM + 35) end
P5_TM + 35: begin p5_s1 <= p5_side; p5_px <= p5_oldx; p5_py <= p5_oldy; `CALL(P5_POLS, P5_TM + 36) end
P5_TM + 36: if (p5_side != p5_s1) `RD(p5_cln + LN_SPECIAL, P5_TM + 37) else st <= P5_TM + 30;
P5_TM + 37: if (mrd != 0) begin `PUSH({5'd0, p5_tmo}) st <= P5_TM + 38; end else st <= P5_TM + 30;
P5_TM + 38: begin `PUSH(p5_oldx) st <= P5_TM + 39; end
P5_TM + 39: begin
  `PUSH(p5_oldy) a0 <= {5'd0, p5_cln}; a1 <= {30'd0, p5_side}; a2 <= {5'd0, p5_tmo};
  `CALL(F_CROSSSPECIAL, P5_TM + 40)
end
P5_TM + 40: begin p5_oldy <= `TOP; `DROP; st <= P5_TM + 41; end
P5_TM + 41: begin p5_oldx <= `TOP; `DROP; st <= P5_TM + 42; end
P5_TM + 42: begin p5_tmo <= `TOP; `DROP; st <= P5_TM + 30; end

// ---------------------------------------------------------------- teleport placement (05 5)
F_TELEPORTMOVE: begin
  tmthing <= a0[26:0]; tmx <= a1; tmy <= a2; p5_pmo <= a0[26:0]; p5_ptx <= a1; p5_pty <= a2;
  `RD(a0 + MO_FLAGS, P5_TP + 1)
end
P5_TP + 1: begin tmflags <= mrd; `RD(tmthing + MO_RADIUS, P5_TP + 2) end
P5_TP + 2: begin
  tmbbox_top <= tmy + mrd; tmbbox_bot <= tmy - mrd; tmbbox_right <= tmx + mrd; tmbbox_left <= tmx - mrd;
  a0 <= tmx; a1 <= tmy; `CALL(F_POINTINSUBSEC, P5_TP + 3)
end
P5_TP + 3: `RD(r0 + SS_SECTOR, P5_TP + 4)
P5_TP + 4: begin p5_t <= mrd; `RD(mrd + SEC_FLOORH, P5_TP + 5) end
P5_TP + 5: begin tmfloorz <= mrd; tmdropoffz <= mrd; `RD(p5_t + SEC_CEILH, P5_TP + 6) end
P5_TP + 6: begin
  tmceilingz <= mrd; ceilingline <= 0; validcount <= validcount + 1; numspechit <= 0;
  p5_cxl <= SHR(tmbbox_left - bmaporgx - 32'h200000, 23);  p5_cx <= SHR(tmbbox_left - bmaporgx - 32'h200000, 23);
  p5_cxh <= SHR(tmbbox_right - bmaporgx + 32'h200000, 23);
  p5_cyl <= SHR(tmbbox_bot - bmaporgy - 32'h200000, 23);   p5_cy <= SHR(tmbbox_bot - bmaporgy - 32'h200000, 23);
  p5_cyh <= SHR(tmbbox_top - bmaporgy + 32'h200000, 23);
  `PUSH({5'd0, p5_pmo}) st <= P5_TP + 7;
end
P5_TP + 7: begin `PUSH(p5_ptx) st <= P5_TP + 8; end
P5_TP + 8: begin `PUSH(p5_pty) st <= P5_TP + 10; end
P5_TP + 10: begin
  if (SGT(p5_cx, p5_cxh)) st <= P5_TP + 30;
  else if (SGT(p5_cy, p5_cyh)) begin p5_cx <= p5_cx + 1; p5_cy <= p5_cyl; end
  else begin `PUSH(p5_cx) st <= P5_TP + 11; end
end
P5_TP + 11: begin `PUSH(p5_cy)  st <= P5_TP + 12; end
P5_TP + 12: begin `PUSH(p5_cxh) st <= P5_TP + 13; end
P5_TP + 13: begin `PUSH(p5_cyl) st <= P5_TP + 14; end
P5_TP + 14: begin `PUSH(p5_cyh) p5_bx <= p5_cx; p5_by <= p5_cy; p5_cb <= CB_STOMP; `CALL(P5_BTI, P5_TP + 15) end
P5_TP + 15: begin p5_cyh <= `TOP; `DROP; st <= P5_TP + 16; end
P5_TP + 16: begin p5_cyl <= `TOP; `DROP; st <= P5_TP + 17; end
P5_TP + 17: begin p5_cxh <= `TOP; `DROP; st <= P5_TP + 18; end
P5_TP + 18: begin p5_cy  <= `TOP; `DROP; st <= P5_TP + 19; end
P5_TP + 19: begin
  p5_cx <= `TOP; `DROP;
  if (r0 == 0) st <= P5_TP + 25; else st <= P5_TP + 20;
end
P5_TP + 20: begin p5_cy <= p5_cy + 1; st <= P5_TP + 10; end
P5_TP + 25: begin dsp <= dsp - 10'd3; r0 <= 0; `RET; end
P5_TP + 30: begin p5_pty <= `TOP; `DROP; st <= P5_TP + 31; end
P5_TP + 31: begin p5_ptx <= `TOP; `DROP; st <= P5_TP + 32; end
P5_TP + 32: begin p5_pmo <= `TOP; `DROP; st <= P5_TP + 33; end
P5_TP + 33: begin a0 <= {5'd0, p5_pmo}; `CALL(F_UNSETTHINGPOS, P5_TP + 34) end
P5_TP + 34: `WR32(p5_pmo + MO_FLOORZ, tmfloorz, P5_TP + 35)
P5_TP + 35: `WR32(p5_pmo + MO_CEILZ, tmceilingz, P5_TP + 36)
P5_TP + 36: `WR32(p5_pmo + MO_X, p5_ptx, P5_TP + 37)
P5_TP + 37: `WR32(p5_pmo + MO_Y, p5_pty, P5_TP + 38)
P5_TP + 38: begin a0 <= {5'd0, p5_pmo}; r0 <= 1; `CALL(F_SETTHINGPOS, P5_TP + 39) end
P5_TP + 39: begin r0 <= 1; `RET; end
// stomp callback: a0 = object
P5_TP + 40: begin p5_th <= a0[26:0]; `RD(a0 + MO_FLAGS, P5_TP + 41) end
P5_TP + 41: if (!(mrd & MF_SHOOTABLE)) begin r0 <= 1; `RET; end else `RD(p5_th + MO_RADIUS, P5_TP + 42)
P5_TP + 42: begin p5_t <= mrd; `RD(tmthing + MO_RADIUS, P5_TP + 43) end
P5_TP + 43: begin p5_bd <= p5_t + mrd; `RD(p5_th + MO_X, P5_TP + 44) end
P5_TP + 44: if (SGE(ABS(mrd - tmx), p5_bd)) begin r0 <= 1; `RET; end else `RD(p5_th + MO_Y, P5_TP + 45)
P5_TP + 45: begin
  if (SGE(ABS(mrd - tmy), p5_bd) || p5_th == tmthing) begin r0 <= 1; `RET; end
  else `RD(tmthing + MO_PLAYER, P5_TP + 46)
end
P5_TP + 46: begin
  if (mrd == 0 && gamemap != 32'd30) begin r0 <= 0; `RET; end
  else begin a0 <= {5'd0, p5_th}; a1 <= {5'd0, tmthing}; a2 <= {5'd0, tmthing}; a3 <= 32'd10000; `CALL(F_DAMAGEMOBJ, P5_TP + 47) end
end
P5_TP + 47: begin r0 <= 1; `RET; end

// ---------------------------------------------------------------- sliding (05 6)
F_SLIDEMOVE: begin slidemo <= a0[26:0]; p5_smo <= a0[26:0]; p5_hit <= 0; st <= P5_SL + 1; end
P5_SL + 1: begin
  p5_hit <= p5_hit + 1;
  if (p5_hit + 1 == 32'd3) st <= P5_SL + 40;
  else `RD(p5_smo + MO_MOMX, P5_SL + 2)
end
P5_SL + 2: begin p5_momx <= mrd; `RD(p5_smo + MO_MOMY, P5_SL + 3) end
P5_SL + 3: begin p5_momy <= mrd; `RD(p5_smo + MO_X, P5_SL + 4) end
P5_SL + 4: begin p5_mx <= mrd; `RD(p5_smo + MO_Y, P5_SL + 5) end
P5_SL + 5: begin p5_my <= mrd; `RD(p5_smo + MO_RADIUS, P5_SL + 6) end
P5_SL + 6: begin
  if (SGT(p5_momx, 0)) begin p5_leadx <= p5_mx + mrd; p5_trailx <= p5_mx - mrd; end
  else begin p5_leadx <= p5_mx - mrd; p5_trailx <= p5_mx + mrd; end
  if (SGT(p5_momy, 0)) begin p5_leady <= p5_my + mrd; p5_traily <= p5_my - mrd; end
  else begin p5_leady <= p5_my - mrd; p5_traily <= p5_my + mrd; end
  p5_bsf <= 32'h10001;
  st <= P5_SL + 7;
end
P5_SL + 7: begin
  p5_x1 <= p5_leadx; p5_y1 <= p5_leady; p5_x2 <= p5_leadx + p5_momx; p5_y2 <= p5_leady + p5_momy;
  p5_ptf <= 2'b01; p5_trav <= TR_SLIDE; `CALL(P5_PT, P5_SL + 8)
end
P5_SL + 8: begin
  p5_x1 <= p5_trailx; p5_y1 <= p5_leady; p5_x2 <= p5_trailx + p5_momx; p5_y2 <= p5_leady + p5_momy;
  p5_ptf <= 2'b01; p5_trav <= TR_SLIDE; `CALL(P5_PT, P5_SL + 9)
end
P5_SL + 9: begin
  p5_x1 <= p5_leadx; p5_y1 <= p5_traily; p5_x2 <= p5_leadx + p5_momx; p5_y2 <= p5_traily + p5_momy;
  p5_ptf <= 2'b01; p5_trav <= TR_SLIDE; `CALL(P5_PT, P5_SL + 10)
end
P5_SL + 10: begin
  if (p5_bsf == 32'h10001) st <= P5_SL + 40;
  else begin p5_bsf <= p5_bsf - 32'h800; st <= P5_SL + 11; end
end
P5_SL + 11: begin
  if (SGT(p5_bsf, 0)) begin mul_a <= p5_momx; mul_b <= p5_bsf; mul2_a <= p5_momy; mul2_b <= p5_bsf; st <= P5_SL + 12; end
  else st <= P5_SL + 20;
end
P5_SL + 12: begin a0 <= {5'd0, p5_smo}; a1 <= p5_mx + fmul; a2 <= p5_my + fmul2; `PUSH({5'd0, p5_smo}) st <= P5_SL + 13; end
P5_SL + 13: begin `PUSH(p5_hit) `CALL(F_TRYMOVE, P5_SL + 14) end
P5_SL + 14: begin p5_hit <= `TOP; `DROP; st <= P5_SL + 15; end
P5_SL + 15: begin p5_smo <= `TOP; `DROP; if (r0 == 0) st <= P5_SL + 40; else st <= P5_SL + 20; end
P5_SL + 20: begin p5_bsf <= 32'h10000 - (p5_bsf + 32'h800); st <= P5_SL + 21; end
P5_SL + 21: begin if (SGT(p5_bsf, 32'h10000)) p5_bsf <= 32'h10000; st <= P5_SL + 22; end
P5_SL + 22: if (SLE(p5_bsf, 0)) `RET else `RD(p5_smo + MO_MOMX, P5_SL + 23)
P5_SL + 23: begin mul_a <= mrd; mul_b <= p5_bsf; `RD(p5_smo + MO_MOMY, P5_SL + 24) end
P5_SL + 24: begin mul2_a <= mrd; mul2_b <= p5_bsf; st <= P5_SL + 25; end
P5_SL + 25: begin tmxmove <= fmul; tmymove <= fmul2; st <= P5_SL + 26; end
// hit slide line
P5_SL + 26: `RD(p5_bsl + LN_SLOPE, P5_SL + 27)
P5_SL + 27: begin
  if (mrd == ST_HORIZONTAL) begin tmymove <= 0; st <= P5_SL + 35; end
  else if (mrd == ST_VERTICAL) begin tmxmove <= 0; st <= P5_SL + 35; end
  else begin p5_ln <= p5_bsl; `CALL(P5_GEO, P5_SL + 28) end
end
P5_SL + 28: `RD(p5_smo + MO_X, P5_SL + 29)
P5_SL + 29: begin p5_px <= mrd; `RD(p5_smo + MO_Y, P5_SL + 30) end
P5_SL + 30: begin p5_py <= mrd; `CALL(P5_POLS, P5_SL + 31) end
P5_SL + 31: begin p5_hside <= p5_side[0]; a0 <= 0; a1 <= 0; a2 <= p5_gdx; a3 <= p5_gdy; `CALL(F_POINTTOANGLE, P5_SL + 32) end
P5_SL + 32: begin
  p5_lineang <= r0 + (p5_hside ? ANG180 : 32'd0);
  a0 <= 0; a1 <= 0; a2 <= tmxmove; a3 <= tmymove; `CALL(F_POINTTOANGLE, P5_SL + 33)
end
P5_SL + 33: begin
  p5_b0 = r0 - p5_lineang;
  if (p5_b0 > ANG180) p5_b0 = p5_b0 + ANG180;
  `RD(A_COS(p5_b0 >> 19), P5_SL + 34)
end
P5_SL + 34: begin mul_a <= APROXDIST(tmxmove, tmymove); mul_b <= mrd; st <= P5_SL + 36; end
P5_SL + 36: begin p5_newlen <= fmul; `RD(A_COS(p5_lineang >> 19), P5_SL + 37) end
P5_SL + 37: begin mul_a <= p5_newlen; mul_b <= mrd; `RD(A_SINE(p5_lineang >> 19), P5_SL + 38) end
P5_SL + 38: begin mul2_a <= p5_newlen; mul2_b <= mrd; st <= P5_SL + 39; end
P5_SL + 39: begin tmxmove <= fmul; tmymove <= fmul2; st <= P5_SL + 35; end
P5_SL + 35: `WR32(p5_smo + MO_MOMX, tmxmove, P5_SL + 41)
P5_SL + 41: `WR32(p5_smo + MO_MOMY, tmymove, P5_SL + 42)
P5_SL + 42: `RD(p5_smo + MO_X, P5_SL + 43)
P5_SL + 43: begin a1 <= mrd + tmxmove; `RD(p5_smo + MO_Y, P5_SL + 44) end
P5_SL + 44: begin a2 <= mrd + tmymove; a0 <= {5'd0, p5_smo}; `PUSH({5'd0, p5_smo}) st <= P5_SL + 45; end
P5_SL + 45: begin `PUSH(p5_hit) `CALL(F_TRYMOVE, P5_SL + 46) end
P5_SL + 46: begin p5_hit <= `TOP; `DROP; st <= P5_SL + 47; end
P5_SL + 47: begin p5_smo <= `TOP; `DROP; if (r0 == 0) st <= P5_SL + 1; else `RET end
// stairstep
P5_SL + 40: `RD(p5_smo + MO_MOMY, P5_SL + 48)
P5_SL + 48: begin p5_t <= mrd; `RD(p5_smo + MO_X, P5_SL + 49) end
P5_SL + 49: begin a1 <= mrd; `RD(p5_smo + MO_Y, P5_SL + 50) end
P5_SL + 50: begin a2 <= mrd + p5_t; a0 <= {5'd0, p5_smo}; `PUSH({5'd0, p5_smo}) `CALL(F_TRYMOVE, P5_SL + 51) end
P5_SL + 51: begin p5_smo <= `TOP; `DROP; if (r0 != 0) `RET else st <= P5_SL + 55; end
P5_SL + 55: `RD(p5_smo + MO_MOMX, P5_SL + 52)
P5_SL + 52: begin p5_t <= mrd; `RD(p5_smo + MO_X, P5_SL + 53) end
P5_SL + 53: begin a1 <= mrd + p5_t; `RD(p5_smo + MO_Y, P5_SL + 54) end
P5_SL + 54: begin a2 <= mrd; a0 <= {5'd0, p5_smo}; `CALL(F_TRYMOVE, C_RETURN) end

// slide traverser (PTR_SlideTraverse): crossing p5_inf / p5_inp (always a line)
P5_SL2: begin p5_li <= p5_inp; `RD(p5_inp + LN_FLAGS, P5_SL2 + 1) end
P5_SL2 + 1: begin
  if (!(mrd & ML_TWOSIDED)) begin p5_ln <= p5_li; `CALL(P5_GEO, P5_SL2 + 2) end
  else begin p5_oln <= p5_li; `CALL(P5_OPEN, P5_SL2 + 10) end
end
P5_SL2 + 2: `RD(slidemo + MO_X, P5_SL2 + 3)
P5_SL2 + 3: begin p5_px <= mrd; `RD(slidemo + MO_Y, P5_SL2 + 4) end
P5_SL2 + 4: begin p5_py <= mrd; `CALL(P5_POLS, P5_SL2 + 5) end
P5_SL2 + 5: if (p5_side != 0) begin r0 <= 1; `RET; end else st <= P5_SL2 + 20;
P5_SL2 + 10: `RD(slidemo + MO_HEIGHT, P5_SL2 + 11)
P5_SL2 + 11: begin p5_hgt <= mrd; if (SLT(openrange, mrd)) st <= P5_SL2 + 20; else `RD(slidemo + MO_Z, P5_SL2 + 12) end
P5_SL2 + 12: begin
  if (SLT(opentop - mrd, p5_hgt)) st <= P5_SL2 + 20;
  else if (SGT(openbottom - mrd, 32'h180000)) st <= P5_SL2 + 20;
  else begin r0 <= 1; `RET; end
end
P5_SL2 + 20: begin
  if (SLT(p5_inf, p5_bsf)) begin p5_ssf <= p5_bsf; p5_ssl <= p5_bsl; p5_bsf <= p5_inf; p5_bsl <= p5_li; end
  r0 <= 0; `RET;
end

// ---------------------------------------------------------------- blasts (05 11)
F_RADIUSATTACK: begin bombspot <= a0[26:0]; bombsource <= a1[26:0]; bombdamage <= a2; `RD(a0 + MO_X, P5_RA + 1) end
P5_RA + 1: begin p5_sx <= mrd; `RD(bombspot + MO_Y, P5_RA + 2) end
P5_RA + 2: begin
  p5_b0 = {bombdamage[15:0], 16'd0};
  p5_cyh <= SHR(mrd + p5_b0 - bmaporgy, 23);
  p5_cyl <= SHR(mrd - p5_b0 - bmaporgy, 23);   p5_cy <= SHR(mrd - p5_b0 - bmaporgy, 23);
  p5_cxh <= SHR(p5_sx + p5_b0 - bmaporgx, 23);
  p5_cxl <= SHR(p5_sx - p5_b0 - bmaporgx, 23); p5_cx <= SHR(p5_sx - p5_b0 - bmaporgx, 23);
  st <= P5_RA + 3;
end
// rows low to high, columns low to high within
P5_RA + 3: begin
  if (SGT(p5_cy, p5_cyh)) `RET
  else if (SGT(p5_cx, p5_cxh)) begin p5_cy <= p5_cy + 1; p5_cx <= p5_cxl; end
  else begin `PUSH(p5_cx) st <= P5_RA + 4; end
end
P5_RA + 4: begin `PUSH(p5_cy)  st <= P5_RA + 5; end
P5_RA + 5: begin `PUSH(p5_cxl) st <= P5_RA + 6; end
P5_RA + 6: begin `PUSH(p5_cxh) st <= P5_RA + 7; end
P5_RA + 7: begin `PUSH(p5_cyh) p5_bx <= p5_cx; p5_by <= p5_cy; p5_cb <= CB_RADIUS; `CALL(P5_BTI, P5_RA + 8) end
P5_RA + 8:  begin p5_cyh <= `TOP; `DROP; st <= P5_RA + 9; end
P5_RA + 9:  begin p5_cxh <= `TOP; `DROP; st <= P5_RA + 10; end
P5_RA + 10: begin p5_cxl <= `TOP; `DROP; st <= P5_RA + 11; end
P5_RA + 11: begin p5_cy  <= `TOP; `DROP; st <= P5_RA + 12; end
P5_RA + 12: begin p5_cx  <= `TOP; `DROP; st <= P5_RA + 13; end
P5_RA + 13: begin p5_cx <= p5_cx + 1; st <= P5_RA + 3; end
// callback: a0 = object
P5_RA + 20: begin p5_th <= a0[26:0]; `RD(a0 + MO_FLAGS, P5_RA + 21) end
P5_RA + 21: if (!(mrd & MF_SHOOTABLE)) begin r0 <= 1; `RET; end else `RD(p5_th + MO_TYPE, P5_RA + 22)
P5_RA + 22: if (mrd == MT_CYBERDEMON || mrd == MT_SPIDER_MASTERMIND) begin r0 <= 1; `RET; end else `RD(p5_th + MO_X, P5_RA + 23)
P5_RA + 23: begin p5_t <= mrd; `RD(bombspot + MO_X, P5_RA + 24) end
P5_RA + 24: begin p5_bd <= ABS(p5_t - mrd); `RD(p5_th + MO_Y, P5_RA + 25) end
P5_RA + 25: begin p5_t <= mrd; `RD(bombspot + MO_Y, P5_RA + 26) end
P5_RA + 26: begin
  p5_b0 = ABS(p5_t - mrd);
  p5_bd <= SGT(p5_bd, p5_b0) ? p5_bd : p5_b0;
  `RD(p5_th + MO_RADIUS, P5_RA + 27)
end
P5_RA + 27: begin
  p5_b0 = SHR(p5_bd - mrd, 16);
  if (p5_b0[31]) p5_b0 = 0;
  if (SGE(p5_b0, bombdamage)) begin r0 <= 1; `RET; end
  else begin p5_rdist <= p5_b0; `PUSH({5'd0, p5_th}) st <= P5_RA + 28; end
end
P5_RA + 28: begin `PUSH(p5_rdist) a0 <= {5'd0, p5_th}; a1 <= {5'd0, bombspot}; `CALL(F_CHECKSIGHT, P5_RA + 29) end
P5_RA + 29: begin p5_rdist <= `TOP; `DROP; st <= P5_RA + 30; end
P5_RA + 30: begin p5_th <= `TOP; `DROP; if (r0 == 0) begin r0 <= 1; `RET; end else st <= P5_RA + 31; end
P5_RA + 31: begin
  a0 <= {5'd0, p5_th}; a1 <= {5'd0, bombspot}; a2 <= {5'd0, bombsource}; a3 <= bombdamage - p5_rdist;
  `CALL(F_DAMAGEMOBJ, P5_RA + 32)
end
P5_RA + 32: begin r0 <= 1; `RET; end

// ---------------------------------------------------------------- squeeze check (05 12)
F_CHANGESECTOR: begin nofit <= 1'b0; crushchange <= a1; p5_sec <= a0[26:0]; `RD(a0 + SEC_BBOX + BOXLEFT, P5_CS + 1) end
P5_CS + 1: begin p5_cxl <= mrd; p5_cx <= mrd; `RD(p5_sec + SEC_BBOX + BOXRIGHT, P5_CS + 2) end
P5_CS + 2: begin p5_cxh <= mrd; `RD(p5_sec + SEC_BBOX + BOXBOTTOM, P5_CS + 3) end
P5_CS + 3: begin p5_cyl <= mrd; p5_cy <= mrd; `RD(p5_sec + SEC_BBOX + BOXTOP, P5_CS + 4) end
P5_CS + 4: begin p5_cyh <= mrd; st <= P5_CS + 5; end
P5_CS + 5: begin
  if (SGT(p5_cx, p5_cxh)) begin r0 <= {31'd0, nofit}; `RET; end
  else if (SGT(p5_cy, p5_cyh)) begin p5_cx <= p5_cx + 1; p5_cy <= p5_cyl; end
  else begin `PUSH(p5_cx) st <= P5_CS + 6; end
end
P5_CS + 6: begin `PUSH(p5_cy)  st <= P5_CS + 7; end
P5_CS + 7: begin `PUSH(p5_cxh) st <= P5_CS + 8; end
P5_CS + 8: begin `PUSH(p5_cyl) st <= P5_CS + 9; end
P5_CS + 9: begin `PUSH(p5_cyh) p5_bx <= p5_cx; p5_by <= p5_cy; p5_cb <= CB_CHANGESEC; `CALL(P5_BTI, P5_CS + 10) end
P5_CS + 10: begin p5_cyh <= `TOP; `DROP; st <= P5_CS + 11; end
P5_CS + 11: begin p5_cyl <= `TOP; `DROP; st <= P5_CS + 12; end
P5_CS + 12: begin p5_cxh <= `TOP; `DROP; st <= P5_CS + 13; end
P5_CS + 13: begin p5_cy  <= `TOP; `DROP; st <= P5_CS + 14; end
P5_CS + 14: begin p5_cx  <= `TOP; `DROP; st <= P5_CS + 15; end
P5_CS + 15: begin p5_cy <= p5_cy + 1; st <= P5_CS + 5; end
// callback: a0 = object
P5_CS + 20: begin p5_th <= a0[26:0]; `RD(a0 + MO_Z, P5_CS + 21) end
P5_CS + 21: begin p5_t <= mrd; `RD(p5_th + MO_FLOORZ, P5_CS + 22) end
P5_CS + 22: begin p5_onfloor <= (p5_t == mrd); `RD(p5_th + MO_X, P5_CS + 23) end
P5_CS + 23: begin a1 <= mrd; `RD(p5_th + MO_Y, P5_CS + 24) end
P5_CS + 24: begin a2 <= mrd; a0 <= {5'd0, p5_th}; `PUSH({5'd0, p5_th}) st <= P5_CS + 25; end
P5_CS + 25: begin `PUSH({31'd0, p5_onfloor}) `CALL(F_CHECKPOSITION, P5_CS + 26) end
P5_CS + 26: begin p5_onfloor <= `TOP; `DROP; st <= P5_CS + 27; end
P5_CS + 27: begin p5_th <= `TOP; `DROP; st <= P5_CS + 28; end
P5_CS + 28: `WR32(p5_th + MO_FLOORZ, tmfloorz, P5_CS + 29)
P5_CS + 29: `WR32(p5_th + MO_CEILZ, tmceilingz, P5_CS + 30)
P5_CS + 30: `RD(p5_th + MO_HEIGHT, P5_CS + 31)
P5_CS + 31: begin p5_hgt <= mrd; if (p5_onfloor) `WR32(p5_th + MO_Z, tmfloorz, P5_CS + 33) else `RD(p5_th + MO_Z, P5_CS + 32) end
P5_CS + 32: if (SGT(mrd + p5_hgt, tmceilingz)) `WR32(p5_th + MO_Z, tmceilingz - p5_hgt, P5_CS + 33) else st <= P5_CS + 33;
P5_CS + 33: if (SGE(tmceilingz - tmfloorz, p5_hgt)) begin r0 <= 1; `RET; end else `RD(p5_th + MO_HEALTH, P5_CS + 34)
P5_CS + 34: begin
  if (SLE(mrd, 0)) begin a0 <= {5'd0, p5_th}; a1 <= S_CRUSHED_REMAINS; `PUSH({5'd0, p5_th}) `CALL(F_SETMOBJSTATE, P5_CS + 35) end
  else `RD(p5_th + MO_FLAGS, P5_CS + 40)
end
P5_CS + 35: begin p5_th <= `TOP; `DROP; st <= P5_CS + 36; end
P5_CS + 36: `RD(p5_th + MO_FLAGS, P5_CS + 37)
P5_CS + 37: `WR32(p5_th + MO_FLAGS, mrd & ~MF_SOLID, P5_CS + 38)
P5_CS + 38: `WR32(p5_th + MO_HEIGHT, 0, P5_CS + 39)
P5_CS + 39: begin r0 <= 1; `WR32(p5_th + MO_RADIUS, 0, C_RETURN) end
P5_CS + 40: begin
  if (mrd & MF_DROPPED) begin a0 <= {5'd0, p5_th}; `CALL(F_REMOVEMOBJ, P5_CS + 41) end
  else if (!(mrd & MF_SHOOTABLE)) begin r0 <= 1; `RET; end
  else begin
    nofit <= 1'b1;
    if (crushchange != 0 && leveltime[1:0] == 2'd0) begin
      a0 <= {5'd0, p5_th}; a1 <= 0; a2 <= 0; a3 <= 32'd10; `PUSH({5'd0, p5_th}) `CALL(F_DAMAGEMOBJ, P5_CS + 42)
    end else begin r0 <= 1; `RET; end
  end
end
P5_CS + 41: begin r0 <= 1; `RET; end
P5_CS + 42: begin p5_th <= `TOP; `DROP; st <= P5_CS + 43; end
P5_CS + 43: `RD(p5_th + MO_X, P5_CS + 44)
P5_CS + 44: begin a0 <= mrd; `RD(p5_th + MO_Y, P5_CS + 45) end
P5_CS + 45: begin a1 <= mrd; `RD(p5_th + MO_Z, P5_CS + 46) end
P5_CS + 46: begin p5_t <= mrd; `RD(p5_th + MO_HEIGHT, P5_CS + 47) end
P5_CS + 47: begin a2 <= p5_t + TDIV2(mrd); a3 <= MT_BLOOD; `CALL(F_SPAWNMOBJ, P5_CS + 48) end
P5_CS + 48: begin p5_bmo <= r0[26:0]; `PRANDOM(p5_rnd) st <= P5_CS + 49; end
P5_CS + 49: begin `PRANDOM(p5_rnd2) st <= P5_CS + 50; end
P5_CS + 50: `WR32(p5_bmo + MO_MOMX, (p5_rnd - p5_rnd2) << 12, P5_CS + 51)
P5_CS + 51: begin `PRANDOM(p5_rnd) st <= P5_CS + 52; end
P5_CS + 52: begin `PRANDOM(p5_rnd2) st <= P5_CS + 53; end
P5_CS + 53: begin r0 <= 1; `WR32(p5_bmo + MO_MOMY, (p5_rnd - p5_rnd2) << 12, C_RETURN) end
