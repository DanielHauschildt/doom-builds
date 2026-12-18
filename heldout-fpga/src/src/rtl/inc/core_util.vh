// ===========================================================================
// core_util.vh : arithmetic, geometry, lumps, thinker list (case items)
// ===========================================================================
C_RETURN: `RET
S_HALT: begin
`ifndef SYNTHESIS
  if (fatal_code != 8'hFF) $display("HALT: fatal code %h at gametic %0d (return stack top %h)", fatal_code, gametic, cstk[csp-8'd1]);
  $finish;
`endif
  st <= S_HALT;
end

// ---- fixed-point division (02 3) ----
F_FIXDIV: begin
  if (SGE(SHR(ABS(a0), 5'd14), ABS(a1))) begin
    r0 <= ((a0 ^ a1) & 32'h80000000) ? 32'h80000000 : 32'h7FFFFFFF; `RET;
  end else if (a1 == 32'd0) `FATAL(8'h01)
  else begin div_n <= {{16{a0[31]}}, a0, 16'd0}; div_d <= a1; div_signed <= 1'b1; div_start <= 1'b1; st <= C_UTIL + 1; end
end
C_UTIL + 1: if (!div_start && !div_busy) begin r0 <= div_q[31:0]; r1 <= div_r; `RET; end
F_IDIV: begin
  if (a1 == 32'd0) begin r0 <= 0; r1 <= 0; `RET; end
  else begin div_n <= {{32{a0[31]}}, a0}; div_d <= a1; div_signed <= 1'b1; div_start <= 1'b1; st <= C_UTIL + 1; end
end
F_UDIV: begin
  if (a1 == 32'd0) begin r0 <= 32'hFFFFFFFF; r1 <= 0; `RET; end
  else begin div_n <= {32'd0, a0}; div_d <= a1; div_signed <= 1'b0; div_start <= 1'b1; st <= C_UTIL + 1; end
end
F_TEXTADDR: `RD(T_TXTPTR + {a0[24:0], 2'b00}, C_UTIL + 2)
C_UTIL + 2: begin r0 <= mrd; `RET; end
F_PLAYERMSG: `RD(T_TXTPTR + {a1[24:0], 2'b00}, C_UTIL + 3)
C_UTIL + 3: `WR32(a0 + PL_MESSAGE, mrd, C_RETURN)

// ---- angle from one point to another (02 5) ----
F_POINTTOANGLE: begin
  u_dx <= a2 - a0; u_dy <= a3 - a1; st <= C_P2A + 1;
end
C_P2A + 1: begin
  if (u_dx == 0 && u_dy == 0) begin r0 <= 0; `RET; end
  else begin
    // octant: {xneg, yneg, xbig}
    u_oct <= {u_dx[31], u_dy[31], SGT(u_dx[31] ? -u_dx : u_dx, u_dy[31] ? -u_dy : u_dy)};
    if (SGT(u_dx[31] ? -u_dx : u_dx, u_dy[31] ? -u_dy : u_dy)) begin
      u_num <= u_dy[31] ? -u_dy : u_dy; u_den <= u_dx[31] ? -u_dx : u_dx;
    end else begin
      u_num <= u_dx[31] ? -u_dx : u_dx; u_den <= u_dy[31] ? -u_dy : u_dy;
    end
    st <= C_P2A + 2;
  end
end
C_P2A + 2: begin
  if (u_den < 32'd512) begin r0 <= 32'd2048; st <= C_P2A + 3; end
  else begin a0 <= {u_num[28:0], 3'b000}; a1 <= {8'd0, u_den[31:8]}; `CALL(F_UDIV, C_P2A + 3) end
end
C_P2A + 3: `RD(T_ATAN + {(r0 > 32'd2048 ? 32'd2048 : r0), 2'b00}, C_P2A + 4)
C_P2A + 4: begin
  case (u_oct)
    3'b001: r0 <= mrd;                       // x>=0 y>=0 x larger
    3'b000: r0 <= ANG90 - 32'd1 - mrd;
    3'b011: r0 <= -mrd;                      // x>=0 y<0 x larger
    3'b010: r0 <= ANG270 + mrd;
    3'b101: r0 <= ANG180 - 32'd1 - mrd;      // x<0 y>=0 x larger
    3'b100: r0 <= ANG90 + mrd;
    3'b111: r0 <= ANG180 + mrd;              // x<0 y<0 x larger
    default: r0 <= ANG270 - 32'd1 - mrd;     // 3'b110
  endcase
  `RET;
end

// ---- subsector of a point (05 1.3) ----
F_POINTINSUBSEC: begin
  pis_x <= a0; pis_y <= a1;
  if (numnodes == 0) begin r0 <= subsectors; `RET; end
  else begin pis_n <= numnodes - 32'd1; st <= C_PIS + 1; end
end
C_PIS + 1: begin
  if (pis_n[15]) begin r0 <= subsectors + {pis_n[14:0], 4'd0}; `RET; end
  else begin pis_nd <= nodes + {pis_n[15:0], 6'd0}; `RD(nodes + {pis_n[15:0], 6'd0} + ND_X, C_PIS + 2) end
end
C_PIS + 2: begin pis_nx <= mrd; `RD(pis_nd + ND_Y, C_PIS + 3) end
C_PIS + 3: begin pis_ny <= mrd; `RD(pis_nd + ND_DX, C_PIS + 4) end
C_PIS + 4: begin pis_ndx <= mrd; `RD(pis_nd + ND_DY, C_PIS + 5) end
C_PIS + 5: begin
  // mrd = node dy
  if (pis_ndx == 0) begin
    if (SLE(pis_x, pis_nx)) `RD(pis_nd + (SGT(mrd, 0) ? ND_CHILD1 : ND_CHILD0), C_PIS + 7)
    else `RD(pis_nd + (SLT(mrd, 0) ? ND_CHILD1 : ND_CHILD0), C_PIS + 7)
  end else if (mrd == 0) begin
    if (SLE(pis_y, pis_ny)) `RD(pis_nd + (SLT(pis_ndx, 0) ? ND_CHILD1 : ND_CHILD0), C_PIS + 7)
    else `RD(pis_nd + (SGT(pis_ndx, 0) ? ND_CHILD1 : ND_CHILD0), C_PIS + 7)
  end else if ((mrd ^ pis_ndx ^ (pis_x - pis_nx) ^ (pis_y - pis_ny)) & 32'h80000000) begin
    `RD(pis_nd + (((mrd ^ (pis_x - pis_nx)) & 32'h80000000) ? ND_CHILD1 : ND_CHILD0), C_PIS + 7)
  end else begin
    mul_a <= SHR(mrd, 16); mul_b <= pis_x - pis_nx;            // left
    mul2_a <= pis_y - pis_ny; mul2_b <= SHR(pis_ndx, 16);      // right
    st <= C_PIS + 6;
  end
end
C_PIS + 6: `RD(pis_nd + (SLT(fmul2, fmul) ? ND_CHILD0 : ND_CHILD1), C_PIS + 7)
C_PIS + 7: begin pis_n <= {16'd0, mrd[15:0]}; st <= C_PIS + 1; end

// ---- link an object into sector and cell lists (05 2) ----
F_SETTHINGPOS: begin stp_mo <= a0; `RD(a0 + MO_X, C_STP + 1) end
C_STP + 1: begin stp_x <= mrd; `RD(stp_mo + MO_Y, C_STP + 2) end
C_STP + 2: begin stp_y <= mrd; `RD(stp_mo + MO_FLAGS, C_STP + 3) end
C_STP + 3: begin stp_flags <= mrd; a0 <= stp_x; a1 <= stp_y; `CALL(F_POINTINSUBSEC, C_STP + 4) end
C_STP + 4: begin stp_ss <= r0; `WR32(stp_mo + MO_SUBSEC, r0, C_STP + 5) end
C_STP + 5: if (!(stp_flags & MF_NOSECTOR)) `RD(stp_ss + SS_SECTOR, C_STP + 6) else st <= C_STP + 10;
C_STP + 6: begin stp_sec <= mrd; `WR32(stp_mo + MO_SPREV, 0, C_STP + 7) end
C_STP + 7: `RD(stp_sec + SEC_THINGLIST, C_STP + 8)
C_STP + 8: begin stp_head <= mrd; `WR32(stp_mo + MO_SNEXT, mrd, C_STP + 9) end
C_STP + 9: if (stp_head != 0) `WR32(stp_head + MO_SPREV, stp_mo, C_STP + 20) else st <= C_STP + 20;
C_STP + 20: `WR32(stp_sec + SEC_THINGLIST, stp_mo, C_STP + 10)
C_STP + 10: begin
  if (!(stp_flags & MF_NOBLOCKMAP)) begin
    stp_bx <= SHR(stp_x - bmaporgx, 23); stp_by <= SHR(stp_y - bmaporgy, 23);
    mul_a <= SHR(stp_y - bmaporgy, 23); mul_b <= bmapwidth; st <= C_STP + 11;
  end else `RET
end
C_STP + 11: begin
  if (!stp_bx[31] && SLT(stp_bx, bmapwidth) && !stp_by[31] && SLT(stp_by, bmapheight)) begin
    stp_sec <= blocklinks + {mul_p[24:0] + stp_bx[24:0], 2'b00};   // address of the cell's list head
    `WR32(stp_mo + MO_BPREV, 0, C_STP + 12)
  end else `WR32(stp_mo + MO_BNEXT, 0, C_STP + 16)
end
C_STP + 12: `RD(stp_sec, C_STP + 13)
C_STP + 13: begin stp_head <= mrd; `WR32(stp_mo + MO_BNEXT, mrd, C_STP + 14) end
C_STP + 14: if (stp_head != 0) `WR32(stp_head + MO_BPREV, stp_mo, C_STP + 15) else st <= C_STP + 15;
C_STP + 15: `WR32(stp_sec, stp_mo, C_RETURN)
C_STP + 16: `WR32(stp_mo + MO_BPREV, 0, C_RETURN)

// ---- unlink (05 2) ----
F_UNSETTHINGPOS: begin stp_mo <= a0; `RD(a0 + MO_FLAGS, C_USTP + 1) end
C_USTP + 1: begin stp_flags <= mrd; if (!(mrd & MF_NOSECTOR)) `RD(stp_mo + MO_SNEXT, C_USTP + 2) else st <= C_USTP + 10; end
C_USTP + 2: begin stp_head <= mrd; `RD(stp_mo + MO_SPREV, C_USTP + 3) end
C_USTP + 3: begin stp_sec <= mrd;  // sprev
  if (stp_head != 0) `WR32(stp_head + MO_SPREV, mrd, C_USTP + 4) else st <= C_USTP + 4; end
C_USTP + 4: if (stp_sec != 0) `WR32(stp_sec + MO_SNEXT, stp_head, C_USTP + 10) else `RD(stp_mo + MO_SUBSEC, C_USTP + 5)
C_USTP + 5: `RD(mrd + SS_SECTOR, C_USTP + 6)
C_USTP + 6: `WR32(mrd + SEC_THINGLIST, stp_head, C_USTP + 10)
C_USTP + 10: if (!(stp_flags & MF_NOBLOCKMAP)) `RD(stp_mo + MO_BNEXT, C_USTP + 11) else `RET
C_USTP + 11: begin stp_head <= mrd; `RD(stp_mo + MO_BPREV, C_USTP + 12) end
C_USTP + 12: begin stp_sec <= mrd;
  if (stp_head != 0) `WR32(stp_head + MO_BPREV, mrd, C_USTP + 13) else st <= C_USTP + 13; end
C_USTP + 13: if (stp_sec != 0) `WR32(stp_sec + MO_BNEXT, stp_head, C_RETURN) else `RD(stp_mo + MO_X, C_USTP + 14)
C_USTP + 14: begin stp_x <= mrd; `RD(stp_mo + MO_Y, C_USTP + 15) end
C_USTP + 15: begin
  stp_bx <= SHR(stp_x - bmaporgx, 23); stp_by <= SHR(mrd - bmaporgy, 23);
  mul_a <= SHR(mrd - bmaporgy, 23); mul_b <= bmapwidth; st <= C_USTP + 16;
end
C_USTP + 16: begin
  if (!stp_bx[31] && SLT(stp_bx, bmapwidth) && !stp_by[31] && SLT(stp_by, bmapheight))
    `WR32(blocklinks + {mul_p[24:0] + stp_bx[24:0], 2'b00}, stp_head, C_RETURN)
  else `RET
end

// ---- lumps (03 1.3) ----
F_LUMPNUM: begin ln_t <= NORMNAME(a0, a1); ln_i <= numlumps - 32'd1; st <= C_LUMP + 1; end
C_LUMP + 1: if (ln_i[31]) begin r0 <= 32'hFFFFFFFF; `RET; end else `RD(wad_dir + {ln_i[22:0], 4'd8}, C_LUMP + 2)
C_LUMP + 2: begin ln_w0 <= mrd; `RD(wad_dir + {ln_i[22:0], 4'd12}, C_LUMP + 3) end
C_LUMP + 3: begin
  if (NORMNAME(ln_w0, mrd) == ln_t) begin r0 <= ln_i; `RET; end
  else begin ln_i <= ln_i - 32'd1; st <= C_LUMP + 1; end
end
F_LUMPPTR: `RD(wad_dir + {a0[22:0], 4'd0}, C_LUMP + 4)
C_LUMP + 4: begin r0 <= WAD_BASE + mrd[26:0]; `RD(wad_dir + {a0[22:0], 4'd4}, C_LUMP + 5) end
C_LUMP + 5: begin r1 <= mrd; `RET; end

// ---- thinkers (04 1) ----
F_NEWTHINKER: begin
  if (pool_bump != POOL_END) begin nt_slot <= pool_bump; pool_bump <= pool_bump + 27'd256; nt_i <= 0; st <= C_THK + 2; end
  else if (fq_head != fq_tail) begin `RD(FREEQ + {fq_head, 2'b00}, C_THK + 1) fq_head <= fq_head + 16'd1; end
  else `FATAL(8'h02)
end
C_THK + 1: begin nt_slot <= mrd; nt_i <= 0; st <= C_THK + 2; end
C_THK + 2: begin
  if (nt_i == 7'd64) begin r0 <= nt_slot; `RET; end
  else begin `WR32(nt_slot + {nt_i, 2'b00}, 0, C_THK + 2) nt_i <= nt_i + 7'd1; end
end
F_ADDTHINKER: begin at_th <= a0; at_kind <= a1; `WR32(a0 + TH_FUNC, a1, C_THK + 3) end
C_THK + 3: `WR32(at_th + TH_NEXT, THINKERCAP, C_THK + 4)
C_THK + 4: `RD(THINKERCAP + TH_PREV, C_THK + 5)
C_THK + 5: begin at_last <= mrd; `WR32(at_th + TH_PREV, mrd, C_THK + 6) end
C_THK + 6: `WR32(at_last + TH_NEXT, at_th, C_THK + 7)
C_THK + 7: `WR32(THINKERCAP + TH_PREV, at_th, C_RETURN)
F_REMOVETHINKER: `WR32(a0 + TH_FUNC, TK_REMOVED, C_RETURN)

// ---- present a picture: palette (with gamma) and scanout ----
F_PRESENT: begin
  if (!pal_valid || loaded_palette != cur_palette || loaded_gamma != usegamma) begin
    loaded_palette <= cur_palette; loaded_gamma <= usegamma; pal_valid <= 1'b1; pr_i <= 0;
    pr_src <= lump_playpal + cur_palette * 27'd768; st <= C_PRES + 1;
  end else st <= C_PRES + 10;
end
C_PRES + 1: if (pr_i == 32'd256) st <= C_PRES + 10; else `RD(pr_src, C_PRES + 2)
C_PRES + 2: begin pr_r <= mrd[7:0]; pr_g <= mrd[15:8]; pr_b <= mrd[23:16]; `RD(T_GAMMA + {usegamma, 8'd0} + mrd[7:0], C_PRES + 3) end
C_PRES + 3: begin pr_r <= mrd[7:0]; `RD(T_GAMMA + {usegamma, 8'd0} + pr_g[7:0], C_PRES + 4) end
C_PRES + 4: begin pr_g <= mrd[7:0]; `RD(T_GAMMA + {usegamma, 8'd0} + pr_b[7:0], C_PRES + 5) end
C_PRES + 5: begin
  pal_we <= 1'b1; pal_idx <= pr_i[7:0]; pal_rgb <= {pr_r[7:0], pr_g[7:0], mrd[7:0]};
  pr_i <= pr_i + 1; pr_src <= pr_src + 27'd3; st <= C_PRES + 1;
end
C_PRES + 10: if (!vid_busy) begin vid_start <= 1'b1; st <= C_PRES + 11; end
C_PRES + 11: st <= C_PRES + 12;
C_PRES + 12: if (!vid_busy) `RET
