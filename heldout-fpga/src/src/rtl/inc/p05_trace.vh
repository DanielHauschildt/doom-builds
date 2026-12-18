// ===========================================================================
// p05_trace.vh : traces (05 7), aiming (8), shots (9), using (10), crossings overflow (14.2)
// ===========================================================================

// ---------------------------------------------------------------- path traverse (05 7)
// p5_x1,p5_y1 -> p5_x2,p5_y2; p5_ptf bit0 lines, bit1 objects; p5_trav = traverser -> r0
P5_PT: begin
  validcount <= validcount + 1; p5_nint <= 0;
  if (((p5_x1 - bmaporgx) & 32'h7FFFFF) == 0) p5_x1 <= p5_x1 + FRACUNIT;
  if (((p5_y1 - bmaporgy) & 32'h7FFFFF) == 0) p5_y1 <= p5_y1 + FRACUNIT;
  st <= P5_PT + 1;
end
P5_PT + 1: begin
  p5_trx <= p5_x1; p5_try <= p5_y1; p5_trdx <= p5_x2 - p5_x1; p5_trdy <= p5_y2 - p5_y1;
  p5_x1 <= p5_x1 - bmaporgx; p5_y1 <= p5_y1 - bmaporgy; p5_x2 <= p5_x2 - bmaporgx; p5_y2 <= p5_y2 - bmaporgy;
  st <= P5_PT + 2;
end
P5_PT + 2: begin
  p5_xt1 <= SHR(p5_x1, 23); p5_yt1 <= SHR(p5_y1, 23); p5_xt2 <= SHR(p5_x2, 23); p5_yt2 <= SHR(p5_y2, 23);
  st <= P5_PT + 3;
end
P5_PT + 3: begin
  if (SGT(p5_xt2, p5_xt1)) begin
    p5_mxs <= 32'd1; p5_partial <= FRACUNIT - (SHR(p5_x1, 7) & 32'hFFFF);
    a0 <= p5_y2 - p5_y1; a1 <= ABS(p5_x2 - p5_x1); `CALL(F_FIXDIV, P5_PT + 4)
  end else if (SLT(p5_xt2, p5_xt1)) begin
    p5_mxs <= 32'hFFFFFFFF; p5_partial <= SHR(p5_x1, 7) & 32'hFFFF;
    a0 <= p5_y2 - p5_y1; a1 <= ABS(p5_x2 - p5_x1); `CALL(F_FIXDIV, P5_PT + 4)
  end else begin
    p5_mxs <= 0; p5_partial <= FRACUNIT; r0 <= 32'h1000000; st <= P5_PT + 4;
  end
end
P5_PT + 4: begin p5_ystep <= r0; mul_a <= p5_partial; mul_b <= r0; st <= P5_PT + 5; end
P5_PT + 5: begin
  p5_yint <= SHR(p5_y1, 7) + fmul;
  if (SGT(p5_yt2, p5_yt1)) begin
    p5_mys <= 32'd1; p5_partial <= FRACUNIT - (SHR(p5_y1, 7) & 32'hFFFF);
    a0 <= p5_x2 - p5_x1; a1 <= ABS(p5_y2 - p5_y1); `CALL(F_FIXDIV, P5_PT + 6)
  end else if (SLT(p5_yt2, p5_yt1)) begin
    p5_mys <= 32'hFFFFFFFF; p5_partial <= SHR(p5_y1, 7) & 32'hFFFF;
    a0 <= p5_x2 - p5_x1; a1 <= ABS(p5_y2 - p5_y1); `CALL(F_FIXDIV, P5_PT + 6)
  end else begin
    p5_mys <= 0; p5_partial <= FRACUNIT; r0 <= 32'h1000000; st <= P5_PT + 6;
  end
end
P5_PT + 6: begin p5_xstep <= r0; mul_a <= p5_partial; mul_b <= r0; st <= P5_PT + 7; end
P5_PT + 7: begin
  p5_xint <= SHR(p5_x1, 7) + fmul; p5_mapx <= p5_xt1; p5_mapy <= p5_yt1; p5_pcount <= 0;
  st <= P5_PT + 8;
end
P5_PT + 8: begin
  if (p5_pcount == 32'd64) st <= P5_TV;
  else if (p5_ptf[0]) begin p5_bx <= p5_mapx; p5_by <= p5_mapy; p5_lcb <= 2'd2; `CALL(P5_BLI, P5_PT + 9) end
  else st <= P5_PT + 9;
end
P5_PT + 9: begin
  if (p5_ptf[1]) begin p5_bx <= p5_mapx; p5_by <= p5_mapy; p5_cb <= CB_ADDTHING; `CALL(P5_BTI, P5_PT + 10) end
  else st <= P5_PT + 10;
end
P5_PT + 10: begin
  if (p5_mapx == p5_xt2 && p5_mapy == p5_yt2) st <= P5_TV;
  else begin
    if (SHR(p5_yint, 16) == p5_mapy) begin p5_yint <= p5_yint + p5_ystep; p5_mapx <= p5_mapx + p5_mxs; end
    else if (SHR(p5_xint, 16) == p5_mapx) begin p5_xint <= p5_xint + p5_xstep; p5_mapy <= p5_mapy + p5_mys; end
    p5_pcount <= p5_pcount + 1;
    st <= P5_PT + 8;
  end
end

// ---------------------------------------------------------------- crossings (05 7.2)
// line p5_ln (from the cell iterator)
P5_ADDL: `CALL(P5_GEO, P5_AD + 1)
P5_AD + 1: begin
  if (SGT(p5_trdx, 32'h100000) || SGT(p5_trdy, 32'h100000) || SLT(p5_trdx, 32'hFFF00000) || SLT(p5_trdy, 32'hFFF00000)) begin
    p5_lx <= p5_trx; p5_ly <= p5_try; p5_ldx <= p5_trdx; p5_ldy <= p5_trdy; p5_px <= p5_gx; p5_py <= p5_gy;
    `CALL(P5_PODS, P5_AD + 2)
  end else begin
    p5_px <= p5_trx; p5_py <= p5_try;      // p5_l* hold the line
    `CALL(P5_POLS, P5_AD + 3)
  end
end
P5_AD + 2: begin p5_s1 <= p5_side; p5_px <= p5_gx + p5_gdx; p5_py <= p5_gy + p5_gdy; `CALL(P5_PODS, P5_AD + 4) end
P5_AD + 3: begin p5_s1 <= p5_side; p5_px <= p5_trx + p5_trdx; p5_py <= p5_try + p5_trdy; `CALL(P5_POLS, P5_AD + 4) end
P5_AD + 4: begin
  if (p5_side == p5_s1) begin r0 <= 1; `RET; end
  else begin
    p5_ax <= p5_trx; p5_ay <= p5_try; p5_adx <= p5_trdx; p5_ady <= p5_trdy;
    p5_lx <= p5_gx; p5_ly <= p5_gy; p5_ldx <= p5_gdx; p5_ldy <= p5_gdy;
    `CALL(P5_IVEC, P5_AD + 5)
  end
end
P5_AD + 5: begin
  if (r0[31]) begin r0 <= 1; `RET; end
  else begin p5_ifr <= r0; p5_ikind <= 32'd1; p5_iptr <= p5_ln; st <= P5_ADDI; end
end
// object a0
P5_ADDT: begin p5_th <= a0[26:0]; `RD(a0 + MO_X, P5_AD + 17) end
P5_AD + 17: begin p5_qx <= mrd; `RD(p5_th + MO_Y, P5_AD + 18) end
P5_AD + 18: begin p5_qy <= mrd; `RD(p5_th + MO_RADIUS, P5_AD + 19) end
P5_AD + 19: begin
  p5_b0 = p5_qx - mrd;                                             // x1
  p5_b1 = SGT(p5_trdx ^ p5_trdy, 0) ? p5_qy + mrd : p5_qy - mrd;    // y1 (trace positive: top left)
  p5_b2 = {mrd[30:0], 1'b0};                                       // x2 - x1
  p5_b3 = SGT(p5_trdx ^ p5_trdy, 0) ? -{mrd[30:0], 1'b0} : {mrd[30:0], 1'b0};
  p5_gx <= p5_b0; p5_gy <= p5_b1; p5_gdx <= p5_b2; p5_gdy <= p5_b3;
  p5_px <= p5_b0; p5_py <= p5_b1;
  p5_lx <= p5_trx; p5_ly <= p5_try; p5_ldx <= p5_trdx; p5_ldy <= p5_trdy;
  `CALL(P5_PODS, P5_AD + 20)
end
P5_AD + 20: begin p5_s1 <= p5_side; p5_px <= p5_gx + p5_gdx; p5_py <= p5_gy + p5_gdy; `CALL(P5_PODS, P5_AD + 21) end
P5_AD + 21: begin
  if (p5_side == p5_s1) begin r0 <= 1; `RET; end
  else begin
    p5_ax <= p5_trx; p5_ay <= p5_try; p5_adx <= p5_trdx; p5_ady <= p5_trdy;
    p5_lx <= p5_gx; p5_ly <= p5_gy; p5_ldx <= p5_gdx; p5_ldy <= p5_gdy;
    `CALL(P5_IVEC, P5_AD + 22)
  end
end
P5_AD + 22: begin
  if (r0[31]) begin r0 <= 1; `RET; end
  else begin p5_ifr <= r0; p5_ikind <= 32'd0; p5_iptr <= p5_th; st <= P5_ADDI; end
end
// store crossing number p5_nint (0-based); 14.2: the 131st.. 150th change other values
P5_ADDI: begin
  if (p5_nint >= P5_MAXINT) `FATAL(8'h50)
  else `WR32(INTERCEPTS + {p5_nint[22:0], 4'd0}, p5_ifr, P5_AD + 33)
end
P5_AD + 33: `WR32(INTERCEPTS + {p5_nint[22:0], 4'd4}, p5_ikind, P5_AD + 34)
P5_AD + 34: `WR32(INTERCEPTS + {p5_nint[22:0], 4'd8}, {5'd0, p5_iptr}, P5_AD + 35)
P5_AD + 35: begin
  p5_nint <= p5_nint + 1;
  r0 <= 1;
  case (p5_nint + 32'd1)
    32'd131: openbottom <= p5_ikind;
`ifdef P07_BULLETSLOPE
    32'd143: bulletslope <= p5_ikind;
`endif
    32'd148: bmapwidth <= p5_ikind;
    32'd149: begin bmaporgx <= p5_ifr; bmaporgy <= p5_ikind; end
    32'd150: bmapheight <= p5_ifr;
    default: ;
  endcase
`ifdef TRACE_P05
  if (p5_nint >= 32'd130 && p5_nint < 32'd150) $display("P05 crossings overflow #%0d frac %h kind %0d tic %0d", p5_nint + 1, p5_ifr, p5_ikind, gametic);
`endif
  if (p5_nint == 32'd144) st <= P5_OV + 0;
  else if (p5_nint == 32'd145) st <= P5_OV + 4;
  else if (p5_nint == 32'd146) st <= P5_OV + 8;
  else `RET
end
// player starts (PSTARTS: 16 bytes per player, x@0 y@2 angle@4 type@6 options@8)
P5_OV + 0: `WR16(PSTARTS + 27'd4,  p5_ifr[15:0],  P5_OV + 1)     // 145th: player 0 angle = low
P5_OV + 1: `WR16(PSTARTS + 27'd6,  p5_ifr[31:16], P5_OV + 2)     //        type = high
P5_OV + 2: `WR16(PSTARTS + 27'd8,  p5_ikind,      P5_OV + 3)     //        options = kind
P5_OV + 3: `WR16(PSTARTS + 27'd16, 32'd0,         C_RETURN)      //        player 1 x = 0
P5_OV + 4: `WR16(PSTARTS + 27'd22, p5_ifr[15:0],  P5_OV + 5)     // 146th: player 1 type = low
P5_OV + 5: `WR16(PSTARTS + 27'd24, p5_ifr[31:16], P5_OV + 6)     //        options = high
P5_OV + 6: `WR16(PSTARTS + 27'd32, p5_ikind,      P5_OV + 7)     //        player 2 x = kind
P5_OV + 7: `WR16(PSTARTS + 27'd34, 32'd0,         C_RETURN)      //        y = 0
P5_OV + 8: `WR16(PSTARTS + 27'd40, p5_ifr[15:0],  P5_OV + 9)     // 147th: player 2 options = low
P5_OV + 9: `WR16(PSTARTS + 27'd48, p5_ifr[31:16], P5_OV + 10)    //        player 3 x = high
P5_OV + 10: `WR16(PSTARTS + 27'd50, p5_ikind,     P5_OV + 11)    //        y = kind
P5_OV + 11: `WR16(PSTARTS + 27'd52, 32'd0,        C_RETURN)      //        angle = 0

// ---------------------------------------------------------------- handing over the crossings (05 7.3)
P5_TV: begin p5_tvcnt <= p5_nint; st <= P5_TV + 1; end
P5_TV + 1: begin
  if (p5_tvcnt == 0) begin r0 <= 1; `RET; end
  else begin
    p5_tvcnt <= p5_tvcnt - 1; p5_tvdist <= 32'h7FFFFFFF; p5_tvi <= 0;
    if (p5_nint == 0) st <= P5_TV + 4; else `RD(INTERCEPTS, P5_TV + 3)
  end
end
P5_TV + 3: begin
  if (SLT(mrd, p5_tvdist)) begin p5_tvdist <= mrd; p5_tvin <= p5_tvi; end
  p5_tvi <= p5_tvi + 1;
  if (p5_tvi + 1 >= p5_nint) st <= P5_TV + 4;
  else `RD(INTERCEPTS + {p5_tvi[22:0] + 23'd1, 4'd0}, P5_TV + 3)
end
P5_TV + 4: begin
  if (SGT(p5_tvdist, FRACUNIT)) begin r0 <= 1; `RET; end
  else `RD(INTERCEPTS + {p5_tvin[22:0], 4'd4}, P5_TV + 5)
end
P5_TV + 5: begin p5_ink <= mrd; `RD(INTERCEPTS + {p5_tvin[22:0], 4'd8}, P5_TV + 6) end
P5_TV + 6: begin p5_inp <= mrd[26:0]; p5_inf <= p5_tvdist; `PUSH(p5_tvcnt) st <= P5_TV + 7; end
P5_TV + 7: begin `PUSH(p5_tvin) st <= P5_TV + 8; end
P5_TV + 8: begin
  `PUSH({29'd0, p5_trav})
  case (p5_trav)
    TR_SLIDE: `CALL(P5_SL2, P5_TV + 9)
    TR_AIM:   `CALL(P5_AIM + 20, P5_TV + 9)
    TR_SHOOT: `CALL(P5_SH, P5_TV + 9)
    default:  `CALL(P5_USE + 20, P5_TV + 9)
  endcase
end
P5_TV + 9:  begin p5_trav <= `TOP; `DROP; st <= P5_TV + 10; end
P5_TV + 10: begin p5_tvin <= `TOP; `DROP; st <= P5_TV + 11; end
P5_TV + 11: begin
  p5_tvcnt <= `TOP; `DROP;
  if (r0 == 0) `RET
  else `WR32(INTERCEPTS + {p5_tvin[22:0], 4'd0}, 32'h7FFFFFFF, P5_TV + 1)
end

// ---------------------------------------------------------------- aiming (05 8)
F_AIMLINEATTACK: begin
  shootthing <= a0[26:0]; p5_ang <= a1; attackrange <= a2; linetarget <= 0;
  topslope <= 32'd40960; bottomslope <= -32'd40960;
  p5_trav <= TR_AIM;
  `RD(A_COS(a1 >> 19), P5_AIM + 1)
end
P5_AIM + 1: begin mul_a <= SHR(attackrange, 16); mul_b <= mrd; `RD(A_SINE(p5_ang >> 19), P5_AIM + 2) end
P5_AIM + 2: begin mul2_a <= SHR(attackrange, 16); mul2_b <= mrd; st <= P5_AIM + 3; end
P5_AIM + 3: begin
  p5_dx2 <= mul_p[31:0]; p5_dy2 <= mul2_p[31:0];
  if (shootthing == 0) begin p5_sx <= 0; p5_sy <= 0; shootz <= 32'h80000; st <= P5_AIM + 8; end   // no shooter: all 0
  else `RD(shootthing + MO_X, P5_AIM + 4)
end
P5_AIM + 4: begin p5_sx <= mrd; `RD(shootthing + MO_Y, P5_AIM + 5) end
P5_AIM + 5: begin p5_sy <= mrd; `RD(shootthing + MO_Z, P5_AIM + 6) end
P5_AIM + 6: begin p5_t <= mrd; `RD(shootthing + MO_HEIGHT, P5_AIM + 7) end
P5_AIM + 7: begin shootz <= p5_t + SHR(mrd, 1) + 32'h80000; st <= P5_AIM + 8; end
P5_AIM + 8: begin
  p5_x1 <= p5_sx; p5_y1 <= p5_sy; p5_x2 <= p5_sx + p5_dx2; p5_y2 <= p5_sy + p5_dy2; p5_ptf <= 2'b11;
  `CALL(P5_PT, P5_AIM + 9)
end
P5_AIM + 9: begin
  if (p5_trav == TR_AIM) r0 <= (linetarget != 0) ? aimslope : 32'd0;
`ifdef TRACE_P05
  if (p5_trav == TR_AIM) $display("P05 aim tic %0d from %h: target %h slope %h", gametic, shootthing, linetarget, (linetarget != 0) ? aimslope : 32'd0);
  else $display("P05 shot tic %0d from %h slope %h dmg %0d", gametic, shootthing, aimslope, la_damage);
`endif
  `RET;
end
// aim traverser
P5_AIM + 20: begin
  if (p5_ink != 0) begin p5_li <= p5_inp; `RD(p5_inp + LN_FLAGS, P5_AIM + 21) end
  else begin p5_th <= p5_inp; st <= P5_AIM + 40; end
end
P5_AIM + 21: if (!(mrd & ML_TWOSIDED)) begin r0 <= 0; `RET; end else begin p5_oln <= p5_li; `CALL(P5_OPEN, P5_AIM + 22) end
P5_AIM + 22: begin
  if (SGE(openbottom, opentop)) begin r0 <= 0; `RET; end
  else begin mul_a <= attackrange; mul_b <= p5_inf; st <= P5_AIM + 23; end
end
P5_AIM + 23: begin
  p5_dist <= fmul;
  if (p5_odf) begin a0 <= openbottom - shootz; a1 <= fmul; `CALL(F_FIXDIV, P5_AIM + 24) end
  else st <= P5_AIM + 25;
end
P5_AIM + 24: begin if (SGT(r0, bottomslope)) bottomslope <= r0; st <= P5_AIM + 25; end
P5_AIM + 25: begin
  if (p5_odc) begin a0 <= opentop - shootz; a1 <= p5_dist; `CALL(F_FIXDIV, P5_AIM + 26) end
  else st <= P5_AIM + 27;
end
P5_AIM + 26: begin if (SLT(r0, topslope)) topslope <= r0; st <= P5_AIM + 27; end
P5_AIM + 27: begin r0 <= SLE(topslope, bottomslope) ? 32'd0 : 32'd1; `RET; end
P5_AIM + 40: begin
  if (p5_th == shootthing) begin r0 <= 1; `RET; end
  else `RD(p5_th + MO_FLAGS, P5_AIM + 41)
end
P5_AIM + 41: begin
  if (!(mrd & MF_SHOOTABLE)) begin r0 <= 1; `RET; end
  else begin mul_a <= attackrange; mul_b <= p5_inf; `RD(p5_th + MO_Z, P5_AIM + 42) end
end
P5_AIM + 42: begin p5_dist <= fmul; p5_tz <= mrd; `RD(p5_th + MO_HEIGHT, P5_AIM + 43) end
P5_AIM + 43: begin a0 <= p5_tz + mrd - shootz; a1 <= p5_dist; `CALL(F_FIXDIV, P5_AIM + 44) end
P5_AIM + 44: begin
  p5_tts <= r0;
  if (SLT(r0, bottomslope)) begin r0 <= 1; `RET; end
  else begin a0 <= p5_tz - shootz; a1 <= p5_dist; `CALL(F_FIXDIV, P5_AIM + 45) end
end
P5_AIM + 45: begin
  if (SGT(r0, topslope)) begin r0 <= 1; `RET; end
  else begin
    p5_b0 = SGT(p5_tts, topslope) ? topslope : p5_tts;
    p5_b1 = SLT(r0, bottomslope) ? bottomslope : r0;
    aimslope <= TDIV2(p5_b0 + p5_b1);
    linetarget <= p5_th;
    r0 <= 0; `RET;
  end
end

// ---------------------------------------------------------------- shots (05 9)
F_LINEATTACK: begin
  shootthing <= a0[26:0]; p5_ang <= a1; attackrange <= a2; aimslope <= a3; la_damage <= a4;
  p5_trav <= TR_SHOOT;
  `RD(A_COS(a1 >> 19), P5_AIM + 1)
end
// shoot traverser
P5_SH: begin
  if (p5_ink != 0) begin p5_li <= p5_inp; `RD(p5_inp + LN_SPECIAL, P5_SH + 1) end
  else begin p5_th <= p5_inp; st <= P5_SH2; end
end
P5_SH + 1: begin
  if (mrd != 0) begin `PUSH({5'd0, p5_li}) st <= P5_SH + 10; end
  else `RD(p5_li + LN_FLAGS, P5_SH + 4)
end
P5_SH + 10: begin `PUSH(p5_inf) a0 <= {5'd0, shootthing}; a1 <= {5'd0, p5_li}; `CALL(F_SHOOTSPECIAL, P5_SH + 11) end
P5_SH + 11: begin p5_inf <= `TOP; `DROP; st <= P5_SH + 12; end
P5_SH + 12: begin p5_li <= `TOP; `DROP; st <= P5_SH + 3; end
P5_SH + 3: `RD(p5_li + LN_FLAGS, P5_SH + 4)
P5_SH + 4: if (!(mrd & ML_TWOSIDED)) st <= P5_SH + 20; else begin p5_oln <= p5_li; `CALL(P5_OPEN, P5_SH + 5) end
P5_SH + 5: begin mul_a <= attackrange; mul_b <= p5_inf; st <= P5_SH + 6; end
P5_SH + 6: begin
  p5_dist <= fmul;
  if (p5_odf) begin a0 <= openbottom - shootz; a1 <= fmul; `CALL(F_FIXDIV, P5_SH + 7) end
  else st <= P5_SH + 8;
end
P5_SH + 7: if (SGT(r0, aimslope)) st <= P5_SH + 20; else st <= P5_SH + 8;
P5_SH + 8: begin
  if (p5_odc) begin a0 <= opentop - shootz; a1 <= p5_dist; `CALL(F_FIXDIV, P5_SH + 9) end
  else begin r0 <= 1; `RET; end
end
P5_SH + 9: if (SLT(r0, aimslope)) st <= P5_SH + 20; else begin r0 <= 1; `RET; end
// the line is hit
P5_SH + 20: begin a0 <= 32'h40000; a1 <= attackrange; `CALL(F_FIXDIV, P5_SH + 21) end
P5_SH + 21: begin p5_hf <= p5_inf - r0; `CALL(P5_SH + 40, P5_SH + 25) end
P5_SH + 25: `RD(p5_li + LN_FRONTSEC, P5_SH + 26)
P5_SH + 26: begin p5_t <= mrd; `RD(mrd + SEC_CEILPIC, P5_SH + 27) end
P5_SH + 27: if (mrd == skyflatnum) `RD(p5_t + SEC_CEILH, P5_SH + 28) else st <= P5_SH + 31;
P5_SH + 28: if (SGT(p5_hz, mrd)) begin r0 <= 0; `RET; end else `RD(p5_li + LN_BACKSEC, P5_SH + 29)
P5_SH + 29: if (mrd != 0) `RD(mrd + SEC_CEILPIC, P5_SH + 30) else st <= P5_SH + 31;
P5_SH + 30: if (mrd == skyflatnum) begin r0 <= 0; `RET; end else st <= P5_SH + 31;
P5_SH + 31: begin a0 <= p5_hx; a1 <= p5_hy; a2 <= p5_hz; `CALL(F_SPAWNPUFF, P5_SH + 32) end
P5_SH + 32: begin r0 <= 0; `RET; end
// hit point from fraction p5_hf -> p5_hx, p5_hy, p5_hz
P5_SH + 40: begin mul_a <= p5_trdx; mul_b <= p5_hf; mul2_a <= p5_trdy; mul2_b <= p5_hf; st <= P5_SH + 41; end
P5_SH + 41: begin p5_hx <= p5_trx + fmul; p5_hy <= p5_try + fmul2; mul_a <= p5_hf; mul_b <= attackrange; st <= P5_SH + 42; end
P5_SH + 42: begin mul_a <= aimslope; mul_b <= fmul; st <= P5_SH + 43; end
P5_SH + 43: begin p5_hz <= shootz + fmul; `RET; end
// an object
P5_SH2: begin
  if (p5_th == shootthing) begin r0 <= 1; `RET; end
  else `RD(p5_th + MO_FLAGS, P5_SH2 + 1)
end
P5_SH2 + 1: begin
  if (!(mrd & MF_SHOOTABLE)) begin r0 <= 1; `RET; end
  else begin mul_a <= attackrange; mul_b <= p5_inf; `RD(p5_th + MO_Z, P5_SH2 + 2) end
end
P5_SH2 + 2: begin p5_dist <= fmul; p5_tz <= mrd; `RD(p5_th + MO_HEIGHT, P5_SH2 + 3) end
P5_SH2 + 3: begin a0 <= p5_tz + mrd - shootz; a1 <= p5_dist; `CALL(F_FIXDIV, P5_SH2 + 4) end
P5_SH2 + 4: begin
  if (SLT(r0, aimslope)) begin r0 <= 1; `RET; end
  else begin a0 <= p5_tz - shootz; a1 <= p5_dist; `CALL(F_FIXDIV, P5_SH2 + 5) end
end
P5_SH2 + 5: begin
  if (SGT(r0, aimslope)) begin r0 <= 1; `RET; end
  else begin a0 <= 32'hA0000; a1 <= attackrange; `CALL(F_FIXDIV, P5_SH2 + 6) end
end
P5_SH2 + 6: begin p5_hf <= p5_inf - r0; `CALL(P5_SH + 40, P5_SH2 + 8) end
P5_SH2 + 8: `RD(p5_th + MO_FLAGS, P5_SH2 + 9)
P5_SH2 + 9: begin
  `PUSH({5'd0, p5_th}) a0 <= p5_hx; a1 <= p5_hy; a2 <= p5_hz;
  if (mrd & MF_NOBLOOD) `CALL(F_SPAWNPUFF, P5_SH2 + 10)
  else begin a3 <= la_damage; `CALL(F_SPAWNBLOOD, P5_SH2 + 10) end
end
P5_SH2 + 10: begin p5_th <= `TOP; `DROP; st <= P5_SH2 + 11; end
P5_SH2 + 11: begin
  if (la_damage != 0) begin
    a0 <= {5'd0, p5_th}; a1 <= {5'd0, shootthing}; a2 <= {5'd0, shootthing}; a3 <= la_damage;
    `CALL(F_DAMAGEMOBJ, P5_SH + 32)
  end else begin r0 <= 0; `RET; end
end

// ---------------------------------------------------------------- using (05 10)
F_USELINES: `RD(a0 + PL_MO, P5_USE + 1)
P5_USE + 1: begin usething <= mrd[26:0]; `RD(mrd + MO_ANGLE, P5_USE + 2) end
P5_USE + 2: begin p5_ang <= mrd; `RD(A_COS(mrd >> 19), P5_USE + 3) end
P5_USE + 3: begin mul_a <= 32'd64; mul_b <= mrd; `RD(A_SINE(p5_ang >> 19), P5_USE + 4) end
P5_USE + 4: begin mul2_a <= 32'd64; mul2_b <= mrd; `RD(usething + MO_X, P5_USE + 5) end
P5_USE + 5: begin p5_x1 <= mrd; p5_x2 <= mrd + mul_p[31:0]; `RD(usething + MO_Y, P5_USE + 6) end
P5_USE + 6: begin
  p5_y1 <= mrd; p5_y2 <= mrd + mul2_p[31:0]; p5_ptf <= 2'b01; p5_trav <= TR_USE;
  `CALL(P5_PT, C_RETURN)
end
// use traverser
P5_USE + 20: begin p5_li <= p5_inp; `RD(p5_inp + LN_SPECIAL, P5_USE + 21) end
P5_USE + 21: begin
  if (mrd == 0) begin p5_oln <= p5_li; `CALL(P5_OPEN, P5_USE + 22) end
  else begin p5_ln <= p5_li; `CALL(P5_GEO, P5_USE + 25) end
end
P5_USE + 22: begin
  if (SLE(openrange, 0)) begin a0 <= {5'd0, usething}; a1 <= SFX_NOWAY; `CALL(F_S_STARTSOUND, P5_USE + 23) end
  else begin r0 <= 1; `RET; end
end
P5_USE + 23: begin r0 <= 0; `RET; end
P5_USE + 25: `RD(usething + MO_X, P5_USE + 26)
P5_USE + 26: begin p5_px <= mrd; `RD(usething + MO_Y, P5_USE + 27) end
P5_USE + 27: begin p5_py <= mrd; `CALL(P5_POLS, P5_USE + 28) end
P5_USE + 28: begin
`ifdef TRACE_P05
  $display("P05 use tic %0d line %0d side %0d", gametic, (p5_li - lines) >> 7, p5_side);
`endif
  a0 <= {5'd0, usething}; a1 <= {5'd0, p5_li}; a2 <= {30'd0, p5_side}; `CALL(F_USESPECIAL, P5_USE + 23)
end
