// ===========================================================================
// p05_sight.vh : sight (05 13). Viewer a0, seen a1 -> r0
// ===========================================================================
F_CHECKSIGHT: begin p5_s1mo <= a0[26:0]; p5_s2mo <= a1[26:0]; `RD(a0 + MO_SUBSEC, P5_SG + 1) end
P5_SG + 1: `RD(mrd + SS_SECTOR, P5_SG + 2)
P5_SG + 2: `RD(mrd + SEC_INDEX, P5_SG + 3)
P5_SG + 3: begin p5_sec1 <= mrd; `RD(p5_s2mo + MO_SUBSEC, P5_SG + 4) end
P5_SG + 4: `RD(mrd + SS_SECTOR, P5_SG + 5)
P5_SG + 5: `RD(mrd + SEC_INDEX, P5_SG + 6)
P5_SG + 6: begin mul_a <= p5_sec1; mul_b <= numsectors; p5_t <= mrd; st <= P5_SG + 7; end
P5_SG + 7: begin
  p5_b0 = mul_p[31:0] + p5_t;          // bit number
  p5_b1 = SHR(p5_b0, 3);               // byte number
  p5_pnum <= p5_b0;
  if (p5_b1 < rejectlen) `RD(rejectmatrix + p5_b1[26:0], P5_SG + 8)
  else begin p5_rbyte <= P5_REJPAD(p5_b1 - rejectlen, totallines); st <= P5_SG + 9; end
end
P5_SG + 8: begin p5_rbyte <= mrd[7:0]; st <= P5_SG + 9; end
P5_SG + 9: begin
  if (p5_rbyte[p5_pnum[2:0]]) begin r0 <= 0; `RET; end
  else begin validcount <= validcount + 1; `RD(p5_s1mo + MO_Z, P5_SG + 10) end
end
P5_SG + 10: begin p5_t <= mrd; `RD(p5_s1mo + MO_HEIGHT, P5_SG + 11) end
P5_SG + 11: begin p5_szs <= p5_t + mrd - SHR(mrd, 2); `RD(p5_s2mo + MO_Z, P5_SG + 12) end
P5_SG + 12: begin p5_t <= mrd; `RD(p5_s2mo + MO_HEIGHT, P5_SG + 13) end
P5_SG + 13: begin p5_stop <= p5_t + mrd - p5_szs; p5_sbot <= p5_t - p5_szs; `RD(p5_s1mo + MO_X, P5_SG + 14) end
P5_SG + 14: begin p5_ssx <= mrd; `RD(p5_s1mo + MO_Y, P5_SG + 15) end
P5_SG + 15: begin p5_ssy <= mrd; `RD(p5_s2mo + MO_X, P5_SG + 16) end
P5_SG + 16: begin p5_t2x <= mrd; p5_sdx <= mrd - p5_ssx; `RD(p5_s2mo + MO_Y, P5_SG + 17) end
P5_SG + 17: begin
  p5_t2y <= mrd; p5_sdy <= mrd - p5_ssy;
  if (numnodes == 0) begin p5_ssn <= 0; `CALL(P5_CSS, P5_SG + 18) end
  else begin p5_bsp <= numnodes - 32'd1; `CALL(P5_CN, P5_SG + 18) end
end
P5_SG + 18: begin
  r0 <= {31'd0, p5_sres};
`ifdef TRACE_P05_SIGHT
  $display("P05 sight tic %0d %h -> %h : %0d", gametic, p5_s1mo, p5_s2mo, p5_sres);
`endif
  `RET;
end

// ---- node p5_bsp (recursive; the hardware return stack and the data stack hold the recursion) ----
P5_CN: begin
  if (p5_bsp[15]) begin p5_ssn <= {17'd0, p5_bsp[14:0]}; st <= P5_CSS; end
  else begin p5_nd <= nodes + {p5_bsp[15:0], 6'd0}; `RD(nodes + {p5_bsp[15:0], 6'd0} + ND_X, P5_CN + 1) end
end
P5_CN + 1: begin p5_lx <= mrd; `RD(p5_nd + ND_Y, P5_CN + 2) end
P5_CN + 2: begin p5_ly <= mrd; `RD(p5_nd + ND_DX, P5_CN + 3) end
P5_CN + 3: begin p5_ldx <= mrd; `RD(p5_nd + ND_DY, P5_CN + 4) end
P5_CN + 4: begin p5_ldy <= mrd; p5_px <= p5_ssx; p5_py <= p5_ssy; `CALL(P5_DLS, P5_CN + 5) end
P5_CN + 5: begin
  p5_cside <= (p5_side == 2'd1);
  `RD(p5_nd + ((p5_side == 2'd1) ? ND_CHILD1 : ND_CHILD0), P5_CN + 6)
end
P5_CN + 6: begin `PUSH({5'd0, p5_nd}) st <= P5_CN + 7; end
P5_CN + 7: begin `PUSH({31'd0, p5_cside}) p5_bsp <= {16'd0, mrd[15:0]}; `CALL(P5_CN, P5_CN + 8) end
P5_CN + 8: begin p5_cside <= `TOP; `DROP; st <= P5_CN + 9; end
P5_CN + 9: begin p5_nd <= `TOP; `DROP; if (!p5_sres) `RET else st <= P5_CN + 10; end
P5_CN + 10: `RD(p5_nd + ND_X, P5_CN + 11)
P5_CN + 11: begin p5_lx <= mrd; `RD(p5_nd + ND_Y, P5_CN + 12) end
P5_CN + 12: begin p5_ly <= mrd; `RD(p5_nd + ND_DX, P5_CN + 13) end
P5_CN + 13: begin p5_ldx <= mrd; `RD(p5_nd + ND_DY, P5_CN + 14) end
P5_CN + 14: begin p5_ldy <= mrd; p5_px <= p5_t2x; p5_py <= p5_t2y; `CALL(P5_DLS, P5_CN + 15) end
P5_CN + 15: begin
  if (p5_side == {1'b0, p5_cside}) begin p5_sres <= 1'b1; `RET; end
  else `RD(p5_nd + (p5_cside ? ND_CHILD0 : ND_CHILD1), P5_CN + 16)
end
P5_CN + 16: begin p5_bsp <= {16'd0, mrd[15:0]}; st <= P5_CN; end

// ---- subsector p5_ssn ----
P5_CSS: `RD(subsectors + {p5_ssn[22:0], 4'd0} + SS_NUMLINES, P5_SG2 + 1)
P5_SG2 + 1: begin p5_scount <= mrd; `RD(subsectors + {p5_ssn[22:0], 4'd0} + SS_FIRSTLINE, P5_SG2 + 2) end
P5_SG2 + 2: begin p5_sseg <= segs + {mrd[20:0], 6'd0}; st <= P5_SG2 + 3; end
P5_SG2 + 3: begin
  if (p5_scount == 0) begin p5_sres <= 1'b1; `RET; end
  else `RD(p5_sseg + SG_LINE, P5_SG2 + 4)
end
P5_SG2 + 4: begin p5_sln <= mrd[26:0]; `RD(mrd + LN_VALID, P5_SG2 + 5) end
P5_SG2 + 5: if (mrd == validcount) st <= P5_SG2 + 40; else `WR32(p5_sln + LN_VALID, validcount, P5_SG2 + 6)
P5_SG2 + 6: `RD(p5_sln + LN_V1X, P5_SG2 + 7)
P5_SG2 + 7: begin p5_v1x <= mrd; `RD(p5_sln + LN_V1Y, P5_SG2 + 8) end
P5_SG2 + 8: begin p5_v1y <= mrd; `RD(p5_sln + LN_DX, P5_SG2 + 9) end
P5_SG2 + 9: begin p5_vdx <= mrd; `RD(p5_sln + LN_DY, P5_SG2 + 10) end
P5_SG2 + 10: begin
  p5_vdy <= mrd; p5_px <= p5_v1x; p5_py <= p5_v1y;
  p5_lx <= p5_ssx; p5_ly <= p5_ssy; p5_ldx <= p5_sdx; p5_ldy <= p5_sdy;
  `CALL(P5_DLS, P5_SG2 + 11)
end
P5_SG2 + 11: begin p5_s1 <= p5_side; p5_px <= p5_v1x + p5_vdx; p5_py <= p5_v1y + p5_vdy; `CALL(P5_DLS, P5_SG2 + 12) end
P5_SG2 + 12: begin
  if (p5_side == p5_s1) st <= P5_SG2 + 40;
  else begin
    p5_lx <= p5_v1x; p5_ly <= p5_v1y; p5_ldx <= p5_vdx; p5_ldy <= p5_vdy; p5_px <= p5_ssx; p5_py <= p5_ssy;
    `CALL(P5_DLS, P5_SG2 + 13)
  end
end
P5_SG2 + 13: begin p5_s1 <= p5_side; p5_px <= p5_t2x; p5_py <= p5_t2y; `CALL(P5_DLS, P5_SG2 + 14) end
P5_SG2 + 14: if (p5_side == p5_s1) st <= P5_SG2 + 40; else `RD(p5_sln + LN_FLAGS, P5_SG2 + 15)
P5_SG2 + 15: if (!(mrd & ML_TWOSIDED)) begin p5_sres <= 1'b0; `RET; end else `RD(p5_sln + LN_BACKSEC, P5_SG2 + 16)
P5_SG2 + 16: if (mrd == 0) begin p5_sres <= 1'b0; `RET; end else `RD(p5_sseg + SG_FRONT, P5_SG2 + 17)
P5_SG2 + 17: begin p5_fs <= mrd[26:0]; `RD(p5_sseg + SG_BACK, P5_SG2 + 18) end
P5_SG2 + 18: begin p5_bs <= mrd[26:0]; `RD(p5_fs + SEC_FLOORH, P5_SG2 + 19) end
P5_SG2 + 19: begin p5_ff <= mrd; `RD(p5_fs + SEC_CEILH, P5_SG2 + 20) end
P5_SG2 + 20: begin p5_fc <= mrd; `RD(p5_bs + SEC_FLOORH, P5_SG2 + 21) end
P5_SG2 + 21: begin p5_bf <= mrd; `RD(p5_bs + SEC_CEILH, P5_SG2 + 22) end
P5_SG2 + 22: begin
  p5_bc <= mrd;
  if (p5_ff == p5_bf && p5_fc == mrd) st <= P5_SG2 + 40;
  else begin
    p5_sot <= SLT(p5_fc, mrd) ? p5_fc : mrd;
    p5_sob <= SGT(p5_ff, p5_bf) ? p5_ff : p5_bf;
    st <= P5_SG2 + 23;
  end
end
P5_SG2 + 23: begin
  if (SGE(p5_sob, p5_sot)) begin p5_sres <= 1'b0; `RET; end
  else begin
    p5_ax <= p5_ssx; p5_ay <= p5_ssy; p5_adx <= p5_sdx; p5_ady <= p5_sdy;
    p5_lx <= p5_v1x; p5_ly <= p5_v1y; p5_ldx <= p5_vdx; p5_ldy <= p5_vdy;
    `CALL(P5_IVEC, P5_SG2 + 24)
  end
end
P5_SG2 + 24: begin
  p5_sfrac <= r0;
  if (p5_ff != p5_bf) begin a0 <= p5_sob - p5_szs; a1 <= r0; `CALL(F_FIXDIV, P5_SG2 + 25) end
  else st <= P5_SG2 + 26;
end
P5_SG2 + 25: begin if (SGT(r0, p5_sbot)) p5_sbot <= r0; st <= P5_SG2 + 26; end
P5_SG2 + 26: begin
  if (p5_fc != p5_bc) begin a0 <= p5_sot - p5_szs; a1 <= p5_sfrac; `CALL(F_FIXDIV, P5_SG2 + 27) end
  else st <= P5_SG2 + 28;
end
P5_SG2 + 27: begin if (SLT(r0, p5_stop)) p5_stop <= r0; st <= P5_SG2 + 28; end
P5_SG2 + 28: if (SLE(p5_stop, p5_sbot)) begin p5_sres <= 1'b0; `RET; end else st <= P5_SG2 + 40;
P5_SG2 + 40: begin p5_scount <= p5_scount - 1; p5_sseg <= p5_sseg + 27'd64; st <= P5_SG2 + 3; end
