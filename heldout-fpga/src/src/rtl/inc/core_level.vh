// ===========================================================================
// core_level.vh : loading a map (03 2, 03 3), placing things (04 5), player bodies (04 7)
// ===========================================================================
// level allocator: ld_* registers. C_LOAD: maplump is the map marker lump number.

// ---- 03 3 / 01 4.2: start a level -----------------------------------------
C_DLOAD: begin
  // 01 4.2 step 1, 2
  gamestate <= GS_LEVEL; wipegamestate <= 32'hFFFFFFFF; gt_i <= 0; loadlevel_in_progress <= 1'b1;
  st <= C_DLOAD + 1;
end
C_DLOAD + 1: begin
  if (gt_i == 4) begin gt_i <= 0; st <= C_DLOAD + 4; end
  else if (playeringame[gt_i[1:0]]) `RD(A_PLAYER(gt_i[1:0]) + PL_PLAYERSTATE, C_DLOAD + 2)
  else st <= C_DLOAD + 3;
end
C_DLOAD + 2: if (mrd == PST_DEAD) `WR32(A_PLAYER(gt_i[1:0]) + PL_PLAYERSTATE, PST_REBORN, C_DLOAD + 3) else st <= C_DLOAD + 3;
C_DLOAD + 3: begin `WR32(A_PLAYER(gt_i[1:0]) + PL_FRAGS + {gt_i[1:0], 2'b00}, 0, C_DLOAD + 30) end
C_DLOAD + 30: begin
  // all 16 frag counters: clear player gt_i's four
  `WR32(A_PLAYER(gt_i[1:0]) + PL_FRAGS, 0, C_DLOAD + 31)
end
C_DLOAD + 31: `WR32(A_PLAYER(gt_i[1:0]) + PL_FRAGS + 4, 0, C_DLOAD + 32)
C_DLOAD + 32: `WR32(A_PLAYER(gt_i[1:0]) + PL_FRAGS + 8, 0, C_DLOAD + 33)
C_DLOAD + 33: begin `WR32(A_PLAYER(gt_i[1:0]) + PL_FRAGS + 12, 0, C_DLOAD + 1) gt_i <= gt_i + 1; end
// 03 3 step 1: totals
C_DLOAD + 4: begin
  totalkills <= 0; totalitems <= 0; totalsecret <= 0;
  `WR32(WMINFO + WMI_MAXFRAGS, 0, C_DLOAD + 5)
end
C_DLOAD + 5: `WR32(WMINFO + WMI_PARTIME, 32'd180, C_DLOAD + 6)
C_DLOAD + 6: begin
  if (gt_i == 4) st <= C_DLOAD + 10;
  else `WR32(A_PLAYER(gt_i[1:0]) + PL_KILLCOUNT, 0, C_DLOAD + 7)
end
C_DLOAD + 7: `WR32(A_PLAYER(gt_i[1:0]) + PL_ITEMCOUNT, 0, C_DLOAD + 8)
C_DLOAD + 8: begin `WR32(A_PLAYER(gt_i[1:0]) + PL_SECRETCOUNT, 0, C_DLOAD + 6) gt_i <= gt_i + 1; end
// step 2: eye height mark; step 3: sounds and music
C_DLOAD + 10: `WR32(A_PLAYER(consoleplayer) + PL_VIEWZ, 32'd1, C_DLOAD + 11)
C_DLOAD + 11: `CALL(F_S_START, C_DLOAD + 12)
// step 4: all objects and movers gone: reset allocators and the thinker list
C_DLOAD + 12: begin
  pool_bump <= POOL_BASE; fq_head <= 0; fq_tail <= 0; level_alloc <= LEVEL_BASE;
  `WR32(THINKERCAP + TH_PREV, THINKERCAP, C_DLOAD + 13)
end
C_DLOAD + 13: `WR32(THINKERCAP + TH_NEXT, THINKERCAP, C_DLOAD + 14)
// step 5: find the map
C_DLOAD + 14: begin
  if (gamemode == GM_COMMERCIAL) begin
    a0 <= {8'h30 + gamemap[7:0] / 8'd10, 8'h50, 8'h41, 8'h4D};
    a1 <= {24'd0, 8'h30 + gamemap[7:0] % 8'd10};
  end else begin
    a0 <= {8'h30 + gamemap[7:0], 8'h4D, 8'h30 + gameepisode[7:0], 8'h45};
    a1 <= 0;
  end
  st <= C_DLOAD + 15;
end
C_DLOAD + 15: `CALL(F_LUMPNUM, C_DLOAD + 16)
C_DLOAD + 16: begin
  if (r0[31]) `FATAL(8'h10)
  else begin maplump <= r0; leveltime <= 0; st <= C_LOAD; end
end

// ---- 03 2: the map lumps. Order as the original: blockmap, vertexes, sectors, sides, lines, subsectors, nodes, segs, reject
C_LOAD: begin a0 <= maplump + 10; `CALL(F_LUMPPTR, C_LOAD + 1) end
C_LOAD + 1: begin bmap_lump <= r0; bmap_len <= r1; `RD(r0, C_LOAD + 2) end
C_LOAD + 2: begin bmaporgx <= {mrd[15:0], 16'd0}; bmaporgy <= {mrd[31:16], 16'd0}; `RD(bmap_lump + 4, C_LOAD + 3) end
C_LOAD + 3: begin
  bmapwidth <= SX16(mrd[15:0]); bmapheight <= SX16(mrd[31:16]);
  mul_a <= SX16(mrd[15:0]); mul_b <= SX16(mrd[31:16]);
  blocklinks <= level_alloc; ld_i <= 0; st <= C_LOAD + 4;
end
C_LOAD + 4: begin ld_n <= mul_p[31:0]; level_alloc <= level_alloc + {mul_p[24:0], 2'b00} + 27'd64; st <= C_LOAD + 5; end
C_LOAD + 5: if (ld_i == ld_n) st <= C_LOAD + 6; else begin `WR32(blocklinks + {ld_i[24:0], 2'b00}, 0, C_LOAD + 5) ld_i <= ld_i + 1; end
// vertexes
C_LOAD + 6: begin a0 <= maplump + 4; `CALL(F_LUMPPTR, C_LOAD + 7) end
C_LOAD + 7: begin ld_src <= r0; numvertexes <= {2'b00, r1[31:2]}; ld_n <= {2'b00, r1[31:2]}; vertexes <= level_alloc; ld_dst <= level_alloc;
  level_alloc <= level_alloc + {r1[26:2], 3'b000} + 27'd64; ld_i <= 0; st <= C_LOAD + 8; end
C_LOAD + 8: if (ld_i == ld_n) st <= C_LOAD2; else `RD(ld_src, C_LOAD + 9)
C_LOAD + 9: begin ld_w0 <= mrd; `WR32(ld_dst + VX_X, {mrd[15:0], 16'd0}, C_LOAD + 10) end
C_LOAD + 10: begin `WR32(ld_dst + VX_Y, {ld_w0[31:16], 16'd0}, C_LOAD + 8) ld_i <= ld_i + 1; ld_src <= ld_src + 4; ld_dst <= ld_dst + 8; end

// sectors
C_LOAD2: begin a0 <= maplump + 8; `CALL(F_LUMPPTR, C_LOAD2 + 1) end
C_LOAD2 + 1: begin a0 <= r1; a1 <= 26; ld_src <= r0; `CALL(F_UDIV, C_LOAD2 + 2) end
C_LOAD2 + 2: begin numsectors <= r0; ld_n <= r0; sectors <= level_alloc; ld_dst <= level_alloc; level_alloc <= level_alloc + {r0[19:0], 7'd0} + 27'd128;
  ld_i <= 0; st <= C_LOAD2 + 3; end
C_LOAD2 + 3: begin
  if (ld_i == ld_n) begin dummysector <= level_alloc; ld_dst <= level_alloc; level_alloc <= level_alloc + 27'd128; ld_t0 <= 0; st <= C_LOAD2 + 30; end
  else begin ld_t0 <= 0; st <= C_LOAD2 + 4; end
end
C_LOAD2 + 4: begin // clear the 128-byte record
  if (ld_t0 == 32) st <= C_LOAD2 + 5;
  else begin `WR32(ld_dst + {ld_t0[4:0], 2'b00}, 0, C_LOAD2 + 4) ld_t0 <= ld_t0 + 1; end
end
C_LOAD2 + 5: `RD(ld_src, C_LOAD2 + 6)
C_LOAD2 + 6: begin ld_w0 <= mrd; `WR32(ld_dst + SEC_FLOORH, {mrd[15:0], 16'd0}, C_LOAD2 + 7) end
C_LOAD2 + 7: `WR32(ld_dst + SEC_CEILH, {ld_w0[31:16], 16'd0}, C_LOAD2 + 8)
C_LOAD2 + 8: `RD(ld_src + 4, C_LOAD2 + 9)
C_LOAD2 + 9: begin a0 <= mrd; `RD(ld_src + 8, C_LOAD2 + 10) end
C_LOAD2 + 10: begin a1 <= mrd; `CALL(F_R_FLATNUM, C_LOAD2 + 11) end
C_LOAD2 + 11: if (r0 == 32'h80000000) `FATAL(8'h11) else `WR32(ld_dst + SEC_FLOORPIC, r0, C_LOAD2 + 12)
C_LOAD2 + 12: `RD(ld_src + 12, C_LOAD2 + 13)
C_LOAD2 + 13: begin a0 <= mrd; `RD(ld_src + 16, C_LOAD2 + 14) end
C_LOAD2 + 14: begin a1 <= mrd; `CALL(F_R_FLATNUM, C_LOAD2 + 15) end
C_LOAD2 + 15: if (r0 == 32'h80000000) `FATAL(8'h11) else `WR32(ld_dst + SEC_CEILPIC, r0, C_LOAD2 + 16)
C_LOAD2 + 16: `RD(ld_src + 20, C_LOAD2 + 17)
C_LOAD2 + 17: begin ld_w0 <= mrd; `WR32(ld_dst + SEC_LIGHT, SX16(mrd[15:0]), C_LOAD2 + 18) end
C_LOAD2 + 18: `WR32(ld_dst + SEC_SPECIAL, SX16(ld_w0[31:16]), C_LOAD2 + 19)
C_LOAD2 + 19: `RD(ld_src + 24, C_LOAD2 + 20)
C_LOAD2 + 20: `WR32(ld_dst + SEC_TAG, SX16(mrd[15:0]), C_LOAD2 + 21)
C_LOAD2 + 21: begin `WR32(ld_dst + SEC_INDEX, ld_i, C_LOAD2 + 3) ld_i <= ld_i + 1; ld_src <= ld_src + 26; ld_dst <= ld_dst + 128; end
// the made-up sector (03 2.5)
C_LOAD2 + 30: begin
  if (ld_t0 == 32) `WR32(dummysector + SEC_FLOORH, 32'd1675863, C_LOAD2 + 31)
  else begin `WR32(ld_dst + {ld_t0[4:0], 2'b00}, 0, C_LOAD2 + 30) ld_t0 <= ld_t0 + 1; end
end
C_LOAD2 + 31: `WR32(dummysector + SEC_CEILH, 32'd7341812, C_LOAD2 + 32)
C_LOAD2 + 32: `WR32(dummysector + SEC_INDEX, 32'hFFFFFFFF, C_LOAD3)

// sides
C_LOAD3: begin a0 <= maplump + 3; `CALL(F_LUMPPTR, C_LOAD3 + 1) end
C_LOAD3 + 1: begin a0 <= r1; a1 <= 30; ld_src <= r0; `CALL(F_UDIV, C_LOAD3 + 2) end
C_LOAD3 + 2: begin numsides <= r0; ld_n <= r0; sides <= level_alloc; ld_dst <= level_alloc; level_alloc <= level_alloc + {r0[21:0], 5'd0} + 27'd64;
  ld_i <= 0; st <= C_LOAD3 + 3; end
C_LOAD3 + 3: if (ld_i == ld_n) st <= C_LOAD3 + 30; else `RD(ld_src, C_LOAD3 + 4)
C_LOAD3 + 4: begin ld_w0 <= mrd; `WR32(ld_dst + SD_TEXOFS, {mrd[15:0], 16'd0}, C_LOAD3 + 5) end
C_LOAD3 + 5: `WR32(ld_dst + SD_ROWOFS, {ld_w0[31:16], 16'd0}, C_LOAD3 + 6)
C_LOAD3 + 6: `RD(ld_src + 4, C_LOAD3 + 7)
C_LOAD3 + 7: begin a0 <= mrd; `RD(ld_src + 8, C_LOAD3 + 8) end
C_LOAD3 + 8: begin a1 <= mrd; `CALL(F_R_TEXTURENUM, C_LOAD3 + 9) end
C_LOAD3 + 9: if (r0[31]) `FATAL(8'h12) else `WR32(ld_dst + SD_TOP, r0, C_LOAD3 + 10)
C_LOAD3 + 10: `RD(ld_src + 12, C_LOAD3 + 11)
C_LOAD3 + 11: begin a0 <= mrd; `RD(ld_src + 16, C_LOAD3 + 12) end
C_LOAD3 + 12: begin a1 <= mrd; `CALL(F_R_TEXTURENUM, C_LOAD3 + 13) end
C_LOAD3 + 13: if (r0[31]) `FATAL(8'h12) else `WR32(ld_dst + SD_BOTTOM, r0, C_LOAD3 + 14)
C_LOAD3 + 14: `RD(ld_src + 20, C_LOAD3 + 15)
C_LOAD3 + 15: begin a0 <= mrd; `RD(ld_src + 24, C_LOAD3 + 16) end
C_LOAD3 + 16: begin a1 <= mrd; `CALL(F_R_TEXTURENUM, C_LOAD3 + 17) end
C_LOAD3 + 17: if (r0[31]) `FATAL(8'h12) else `WR32(ld_dst + SD_MID, r0, C_LOAD3 + 18)
C_LOAD3 + 18: `RD(ld_src + 28, C_LOAD3 + 19)
C_LOAD3 + 19: `WR32(ld_dst + SD_SECTOR, sectors + {SX16(mrd[15:0]), 7'd0}, C_LOAD3 + 20)
C_LOAD3 + 20: begin `WR32(ld_dst + SD_INDEX, ld_i, C_LOAD3 + 3) ld_i <= ld_i + 1; ld_src <= ld_src + 30; ld_dst <= ld_dst + 32; end

// lines
C_LOAD3 + 30: begin a0 <= maplump + 2; `CALL(F_LUMPPTR, C_LOAD3 + 31) end
C_LOAD3 + 31: begin a0 <= r1; a1 <= 14; ld_src <= r0; `CALL(F_UDIV, C_LOAD3 + 32) end
C_LOAD3 + 32: begin numlines <= r0; ld_n <= r0; lines <= level_alloc; ld_dst <= level_alloc; level_alloc <= level_alloc + {r0[19:0], 7'd0} + 27'd128;
  ld_i <= 0; st <= C_LOAD4; end
C_LOAD4: if (ld_i == ld_n) st <= C_LOAD4 + 50; else begin ld_t0 <= 0; st <= C_LOAD4 + 1; end
C_LOAD4 + 1: begin // clear record
  if (ld_t0 == 32) `RD(ld_src, C_LOAD4 + 2)
  else begin `WR32(ld_dst + {ld_t0[4:0], 2'b00}, 0, C_LOAD4 + 1) ld_t0 <= ld_t0 + 1; end
end
C_LOAD4 + 2: begin ld_w0 <= mrd; ld_p <= vertexes + {SX16(mrd[15:0]), 3'b000}; ld_q <= vertexes + {SX16(mrd[31:16]), 3'b000};
  `WR32(ld_dst + LN_V1, vertexes + {SX16(mrd[15:0]), 3'b000}, C_LOAD4 + 3) end
C_LOAD4 + 3: `WR32(ld_dst + LN_V2, ld_q, C_LOAD4 + 4)
C_LOAD4 + 4: `RD(ld_p + VX_X, C_LOAD4 + 5)
C_LOAD4 + 5: begin ld_t0 <= mrd; `RD(ld_p + VX_Y, C_LOAD4 + 6) end
C_LOAD4 + 6: begin ld_t1 <= mrd; `RD(ld_q + VX_X, C_LOAD4 + 7) end
C_LOAD4 + 7: begin ld_t2 <= mrd; `RD(ld_q + VX_Y, C_LOAD4 + 8) end
C_LOAD4 + 8: begin ld_t3 <= mrd; `WR32(ld_dst + LN_V1X, ld_t0, C_LOAD4 + 9) end
C_LOAD4 + 9: `WR32(ld_dst + LN_V1Y, ld_t1, C_LOAD4 + 10)
C_LOAD4 + 10: `WR32(ld_dst + LN_V2X, ld_t2, C_LOAD4 + 11)
C_LOAD4 + 11: `WR32(ld_dst + LN_V2Y, ld_t3, C_LOAD4 + 12)
C_LOAD4 + 12: `WR32(ld_dst + LN_DX, ld_t2 - ld_t0, C_LOAD4 + 13)
C_LOAD4 + 13: `WR32(ld_dst + LN_DY, ld_t3 - ld_t1, C_LOAD4 + 14)
C_LOAD4 + 14: begin
  if (ld_t2 == ld_t0) `WR32(ld_dst + LN_SLOPE, ST_VERTICAL, C_LOAD4 + 16)
  else if (ld_t3 == ld_t1) `WR32(ld_dst + LN_SLOPE, ST_HORIZONTAL, C_LOAD4 + 16)
  else begin a0 <= ld_t3 - ld_t1; a1 <= ld_t2 - ld_t0; `CALL(F_FIXDIV, C_LOAD4 + 15) end
end
C_LOAD4 + 15: `WR32(ld_dst + LN_SLOPE, SGT(r0, 0) ? ST_POSITIVE : ST_NEGATIVE, C_LOAD4 + 16)
C_LOAD4 + 16: `WR32(ld_dst + LN_BBOX + BOXLEFT, SLT(ld_t0, ld_t2) ? ld_t0 : ld_t2, C_LOAD4 + 17)
C_LOAD4 + 17: `WR32(ld_dst + LN_BBOX + BOXRIGHT, SLT(ld_t0, ld_t2) ? ld_t2 : ld_t0, C_LOAD4 + 18)
C_LOAD4 + 18: `WR32(ld_dst + LN_BBOX + BOXBOTTOM, SLT(ld_t1, ld_t3) ? ld_t1 : ld_t3, C_LOAD4 + 19)
C_LOAD4 + 19: `WR32(ld_dst + LN_BBOX + BOXTOP, SLT(ld_t1, ld_t3) ? ld_t3 : ld_t1, C_LOAD4 + 20)
C_LOAD4 + 20: `RD(ld_src + 4, C_LOAD4 + 21)
C_LOAD4 + 21: begin ld_w0 <= mrd; `WR32(ld_dst + LN_FLAGS, SX16(mrd[15:0]), C_LOAD4 + 22) end
C_LOAD4 + 22: `WR32(ld_dst + LN_SPECIAL, SX16(ld_w0[31:16]), C_LOAD4 + 23)
C_LOAD4 + 23: `RD(ld_src + 8, C_LOAD4 + 24)
C_LOAD4 + 24: begin ld_w0 <= mrd; `WR32(ld_dst + LN_TAG, SX16(mrd[15:0]), C_LOAD4 + 25) end
C_LOAD4 + 25: begin ld_t0 <= SX16(ld_w0[31:16]); `WR32(ld_dst + LN_SIDE0, SX16(ld_w0[31:16]), C_LOAD4 + 26) end
C_LOAD4 + 26: `RD(ld_src + 12, C_LOAD4 + 27)
C_LOAD4 + 27: begin ld_t1 <= SX16(mrd[15:0]); `WR32(ld_dst + LN_SIDE1, SX16(mrd[15:0]), C_LOAD4 + 28) end
C_LOAD4 + 28: if (ld_t0 == 32'hFFFFFFFF) `FATAL(8'h13) else `RD(sides + {ld_t0[21:0], 5'd0} + SD_SECTOR, C_LOAD4 + 29)
C_LOAD4 + 29: `WR32(ld_dst + LN_FRONTSEC, mrd, C_LOAD4 + 30)
C_LOAD4 + 30: if (ld_t1 == 32'hFFFFFFFF) st <= C_LOAD4 + 32; else `RD(sides + {ld_t1[21:0], 5'd0} + SD_SECTOR, C_LOAD4 + 31)
C_LOAD4 + 31: `WR32(ld_dst + LN_BACKSEC, mrd, C_LOAD4 + 32)
C_LOAD4 + 32: begin `WR32(ld_dst + LN_INDEX, ld_i, C_LOAD4) ld_i <= ld_i + 1; ld_src <= ld_src + 14; ld_dst <= ld_dst + 128; end
// subsectors
C_LOAD4 + 50: begin a0 <= maplump + 6; `CALL(F_LUMPPTR, C_LOAD4 + 51) end
C_LOAD4 + 51: begin ld_src <= r0; numsubsectors <= {2'b00, r1[31:2]}; ld_n <= {2'b00, r1[31:2]}; subsectors <= level_alloc; ld_dst <= level_alloc;
  level_alloc <= level_alloc + {r1[26:2], 4'd0} + 27'd64; ld_i <= 0; st <= C_LOAD4 + 52; end
C_LOAD4 + 52: if (ld_i == ld_n) st <= C_LOAD4 + 56; else `RD(ld_src, C_LOAD4 + 53)
C_LOAD4 + 53: begin ld_w0 <= mrd; `WR32(ld_dst + SS_NUMLINES, SX16(mrd[15:0]), C_LOAD4 + 54) end
C_LOAD4 + 54: `WR32(ld_dst + SS_FIRSTLINE, SX16(ld_w0[31:16]), C_LOAD4 + 55)
C_LOAD4 + 55: begin `WR32(ld_dst + SS_SECTOR, 0, C_LOAD4 + 52) ld_i <= ld_i + 1; ld_src <= ld_src + 4; ld_dst <= ld_dst + 16; end
// nodes
C_LOAD4 + 56: begin a0 <= maplump + 7; `CALL(F_LUMPPTR, C_LOAD4 + 57) end
C_LOAD4 + 57: begin a0 <= r1; a1 <= 28; ld_src <= r0; `CALL(F_UDIV, C_LOAD4 + 58) end
C_LOAD4 + 58: begin numnodes <= r0; ld_n <= r0; nodes <= level_alloc; ld_dst <= level_alloc; level_alloc <= level_alloc + {r0[20:0], 6'd0} + 27'd64;
  ld_i <= 0; st <= C_LOAD4 + 59; end
C_LOAD4 + 59: if (ld_i == ld_n) st <= C_GROUP; else begin ld_t0 <= 0; st <= C_LOAD4 + 60; end
// 12 signed 16-bit values -> fixed (x,y,dx,dy, 8 box values), then 2 children
C_LOAD4 + 60: begin
  if (ld_t0 == 12) `RD(ld_src + 24, C_LOAD4 + 62)
  else `RD(ld_src + {ld_t0[25:0], 1'b0}, C_LOAD4 + 61)
end
C_LOAD4 + 61: begin `WR32(ld_dst + {ld_t0[24:0], 2'b00}, {mrd[15:0], 16'd0}, C_LOAD4 + 60) ld_t0 <= ld_t0 + 1; end
C_LOAD4 + 62: begin ld_w0 <= mrd; `WR32(ld_dst + ND_CHILD0, {16'd0, mrd[15:0]}, C_LOAD4 + 63) end
C_LOAD4 + 63: begin `WR32(ld_dst + ND_CHILD1, {16'd0, ld_w0[31:16]}, C_LOAD4 + 59) ld_i <= ld_i + 1; ld_src <= ld_src + 28; ld_dst <= ld_dst + 64; end

// segs, then grouping (03 2.5, 2.8)
C_GROUP: begin a0 <= maplump + 5; `CALL(F_LUMPPTR, C_GROUP + 1) end
C_GROUP + 1: begin a0 <= r1; a1 <= 12; ld_src <= r0; `CALL(F_UDIV, C_GROUP + 2) end
C_GROUP + 2: begin numsegs <= r0; ld_n <= r0; segs <= level_alloc; ld_dst <= level_alloc; level_alloc <= level_alloc + {r0[20:0], 6'd0} + 27'd64;
  ld_i <= 0; st <= C_GROUP + 3; end
C_GROUP + 3: if (ld_i == ld_n) st <= C_GROUP + 30; else `RD(ld_src, C_GROUP + 4)
C_GROUP + 4: begin ld_p <= vertexes + {SX16(mrd[15:0]), 3'b000}; ld_q <= vertexes + {SX16(mrd[31:16]), 3'b000};
  `WR32(ld_dst + SG_V1, vertexes + {SX16(mrd[15:0]), 3'b000}, C_GROUP + 5) end
C_GROUP + 5: `WR32(ld_dst + SG_V2, ld_q, C_GROUP + 6)
C_GROUP + 6: `RD(ld_p + VX_X, C_GROUP + 7)
C_GROUP + 7: `WR32(ld_dst + SG_V1X, mrd, C_GROUP + 8)
C_GROUP + 8: `RD(ld_p + VX_Y, C_GROUP + 9)
C_GROUP + 9: `WR32(ld_dst + SG_V1Y, mrd, C_GROUP + 10)
C_GROUP + 10: `RD(ld_q + VX_X, C_GROUP + 11)
C_GROUP + 11: `WR32(ld_dst + SG_V2X, mrd, C_GROUP + 12)
C_GROUP + 12: `RD(ld_q + VX_Y, C_GROUP + 13)
C_GROUP + 13: `WR32(ld_dst + SG_V2Y, mrd, C_GROUP + 14)
C_GROUP + 14: `RD(ld_src + 4, C_GROUP + 15)
C_GROUP + 15: begin ld_w0 <= mrd; `WR32(ld_dst + SG_ANGLE, {mrd[15:0], 16'd0}, C_GROUP + 16) end
C_GROUP + 16: begin ld_p <= lines + {SX16(ld_w0[31:16]), 7'd0}; `WR32(ld_dst + SG_LINE, lines + {SX16(ld_w0[31:16]), 7'd0}, C_GROUP + 17) end
C_GROUP + 17: `RD(ld_src + 8, C_GROUP + 18)
C_GROUP + 18: begin ld_w1 <= SX16(mrd[15:0]); `WR32(ld_dst + SG_OFFSET, {mrd[31:16], 16'd0}, C_GROUP + 19) end
C_GROUP + 19: `RD(ld_p + (ld_w1[0] ? LN_SIDE1 : LN_SIDE0), C_GROUP + 20)
C_GROUP + 20: begin
  if (mrd == 32'hFFFFFFFF) `FATAL(8'h14)
  else begin ld_q <= sides + {mrd[21:0], 5'd0}; `WR32(ld_dst + SG_SIDE, sides + {mrd[21:0], 5'd0}, C_GROUP + 21) end
end
C_GROUP + 21: `RD(ld_q + SD_SECTOR, C_GROUP + 22)
C_GROUP + 22: `WR32(ld_dst + SG_FRONT, mrd, C_GROUP + 23)
C_GROUP + 23: `RD(ld_p + LN_FLAGS, C_GROUP + 24)
C_GROUP + 24: if (mrd & ML_TWOSIDED) `RD(ld_p + (ld_w1[0] ? LN_SIDE0 : LN_SIDE1), C_GROUP + 25) else `WR32(ld_dst + SG_BACK, 0, C_GROUP + 28)
C_GROUP + 25: if (mrd == 32'hFFFFFFFF) `WR32(ld_dst + SG_BACK, dummysector, C_GROUP + 28) else `RD(sides + {mrd[21:0], 5'd0} + SD_SECTOR, C_GROUP + 26)
C_GROUP + 26: `WR32(ld_dst + SG_BACK, mrd, C_GROUP + 28)
C_GROUP + 28: begin ld_i <= ld_i + 1; ld_src <= ld_src + 12; ld_dst <= ld_dst + 64; st <= C_GROUP + 3; end
// reject
C_GROUP + 30: begin a0 <= maplump + 9; `CALL(F_LUMPPTR, C_GROUP + 31) end
C_GROUP + 31: begin rejectmatrix <= r0; rejectlen <= r1; ld_i <= 0; st <= C_GROUP + 32; end
// subsector sectors: front sector of the side of its first seg
C_GROUP + 32: if (ld_i == numsubsectors) begin ld_i <= 0; totallines <= 0; st <= C_GROUP + 36; end
              else `RD(subsectors + {ld_i[22:0], 4'd0} + SS_FIRSTLINE, C_GROUP + 33)
C_GROUP + 33: `RD(segs + {mrd[20:0], 6'd0} + SG_SIDE, C_GROUP + 34)
C_GROUP + 34: `RD(mrd + SD_SECTOR, C_GROUP + 35)
C_GROUP + 35: begin `WR32(subsectors + {ld_i[22:0], 4'd0} + SS_SECTOR, mrd, C_GROUP + 32) ld_i <= ld_i + 1; end
// count lines per sector
C_GROUP + 36: if (ld_i == numlines) begin ld_i <= 0; ld_t3 <= 0; linebuffer <= level_alloc; st <= C_GROUP + 44; end
              else `RD(lines + {ld_i[19:0], 7'd0} + LN_FRONTSEC, C_GROUP + 37)
C_GROUP + 37: begin ld_p <= mrd; `RD(mrd + SEC_LINECOUNT, C_GROUP + 38) end
C_GROUP + 38: begin totallines <= totallines + 1; `WR32(ld_p + SEC_LINECOUNT, mrd + 1, C_GROUP + 39) end
C_GROUP + 39: `RD(lines + {ld_i[19:0], 7'd0} + LN_BACKSEC, C_GROUP + 40)
C_GROUP + 40: begin ld_q <= mrd; if (mrd != 0 && mrd != ld_p) `RD(mrd + SEC_LINECOUNT, C_GROUP + 41) else begin ld_i <= ld_i + 1; st <= C_GROUP + 36; end end
C_GROUP + 41: begin totallines <= totallines + 1; `WR32(ld_q + SEC_LINECOUNT, mrd + 1, C_GROUP + 36) ld_i <= ld_i + 1; end
// start of each sector's list (sector order), counts reset for filling
C_GROUP + 44: if (ld_i == numsectors) begin level_alloc <= level_alloc + {ld_t3[24:0], 2'b00} + 27'd64; ld_i <= 0; st <= C_GROUP + 47; end
              else `RD(sectors + {ld_i[19:0], 7'd0} + SEC_LINECOUNT, C_GROUP + 45)
C_GROUP + 45: begin ld_t3 <= ld_t3 + mrd; `WR32(sectors + {ld_i[19:0], 7'd0} + SEC_LINES, linebuffer + {ld_t3[24:0], 2'b00}, C_GROUP + 46) end
C_GROUP + 46: begin `WR32(sectors + {ld_i[19:0], 7'd0} + SEC_LINECOUNT, 0, C_GROUP + 44) ld_i <= ld_i + 1; end
// fill: lines in line order
C_GROUP + 47: if (ld_i == numlines) begin ld_i <= 0; st <= C_SPEC; end
              else `RD(lines + {ld_i[19:0], 7'd0} + LN_FRONTSEC, C_GROUP + 48)
C_GROUP + 48: begin ld_p <= mrd; `RD(mrd + SEC_LINES, C_GROUP + 49) end
C_GROUP + 49: begin ld_src <= mrd; `RD(ld_p + SEC_LINECOUNT, C_GROUP + 50) end
C_GROUP + 50: begin ld_t0 <= mrd; `WR32(ld_src + {mrd[24:0], 2'b00}, lines + {ld_i[19:0], 7'd0}, C_GROUP + 51) end
C_GROUP + 51: `WR32(ld_p + SEC_LINECOUNT, ld_t0 + 1, C_GROUP + 52)
C_GROUP + 52: `RD(lines + {ld_i[19:0], 7'd0} + LN_BACKSEC, C_GROUP + 53)
C_GROUP + 53: begin ld_q <= mrd; if (mrd != 0 && mrd != ld_p) `RD(mrd + SEC_LINES, C_GROUP + 54) else begin ld_i <= ld_i + 1; st <= C_GROUP + 47; end end
C_GROUP + 54: begin ld_src <= mrd; `RD(ld_q + SEC_LINECOUNT, C_GROUP + 55) end
C_GROUP + 55: begin ld_t0 <= mrd; `WR32(ld_src + {mrd[24:0], 2'b00}, lines + {ld_i[19:0], 7'd0}, C_GROUP + 56) end
C_GROUP + 56: begin `WR32(ld_q + SEC_LINECOUNT, ld_t0 + 1, C_GROUP + 47) ld_i <= ld_i + 1; end

// boxes, centers, block ranges (03 2.8)
C_SPEC: if (ld_i == numsectors) st <= C_THINGS;
        else begin ld_p <= sectors + {ld_i[19:0], 7'd0}; `RD(sectors + {ld_i[19:0], 7'd0} + SEC_LINES, C_SPEC + 1) end
C_SPEC + 1: begin ld_src <= mrd; `RD(ld_p + SEC_LINECOUNT, C_SPEC + 2) end
C_SPEC + 2: begin ld_n <= mrd; ld_t0 <= 0;
  gl_left <= 32'h7FFFFFFF; gl_bottom <= 32'h7FFFFFFF; gl_right <= 32'h80000000; gl_top <= 32'h80000000; st <= C_SPEC + 3; end
C_SPEC + 3: if (ld_t0 == ld_n) st <= C_SPEC + 10; else `RD(ld_src + {ld_t0[24:0], 2'b00}, C_SPEC + 4)
C_SPEC + 4: begin ld_q <= mrd; `RD(mrd + LN_V1X, C_SPEC + 5) end
C_SPEC + 5: begin if (SLT(mrd, gl_left)) gl_left <= mrd; else if (SGT(mrd, gl_right)) gl_right <= mrd; `RD(ld_q + LN_V1Y, C_SPEC + 6) end
C_SPEC + 6: begin if (SLT(mrd, gl_bottom)) gl_bottom <= mrd; else if (SGT(mrd, gl_top)) gl_top <= mrd; `RD(ld_q + LN_V2X, C_SPEC + 7) end
C_SPEC + 7: begin if (SLT(mrd, gl_left)) gl_left <= mrd; else if (SGT(mrd, gl_right)) gl_right <= mrd; `RD(ld_q + LN_V2Y, C_SPEC + 8) end
C_SPEC + 8: begin if (SLT(mrd, gl_bottom)) gl_bottom <= mrd; else if (SGT(mrd, gl_top)) gl_top <= mrd; ld_t0 <= ld_t0 + 1; st <= C_SPEC + 3; end
C_SPEC + 10: begin
  if (ld_n == 0) `WR32(ld_p + SEC_SOUNDORG, 0, C_SPEC + 11)    // a sector without lines: center (0,0)
  else `WR32(ld_p + SEC_SOUNDORG, TDIV2(gl_right + gl_left), C_SPEC + 11)
end
C_SPEC + 11: `WR32(ld_p + SEC_SOUNDORG + 4, (ld_n == 0) ? 32'd0 : TDIV2(gl_top + gl_bottom), C_SPEC + 12)
C_SPEC + 12: begin
  ldt_b = SHR(gl_top - bmaporgy + 32'h200000, 23);
  `WR32(ld_p + SEC_BBOX + BOXTOP, SGE(ldt_b, bmapheight) ? bmapheight - 1 : ldt_b, C_SPEC + 13)
end
C_SPEC + 13: begin
  ldt_b = SHR(gl_bottom - bmaporgy - 32'h200000, 23);
  `WR32(ld_p + SEC_BBOX + BOXBOTTOM, SLT(ldt_b, 0) ? 32'd0 : ldt_b, C_SPEC + 14)
end
C_SPEC + 14: begin
  ldt_b = SHR(gl_right - bmaporgx + 32'h200000, 23);
  `WR32(ld_p + SEC_BBOX + BOXRIGHT, SGE(ldt_b, bmapwidth) ? bmapwidth - 1 : ldt_b, C_SPEC + 15)
end
C_SPEC + 15: begin
  ldt_b = SHR(gl_left - bmaporgx - 32'h200000, 23);
  `WR32(ld_p + SEC_BBOX + BOXLEFT, SLT(ldt_b, 0) ? 32'd0 : ldt_b, C_SPEC)
  ld_i <= ld_i + 1;
end

// ---- 03 3 steps 6-10: things, deathmatch starts, item queue, specials ----
C_THINGS: begin bodyqueslot <= 0; dm_count <= 0; a0 <= maplump + 1; `CALL(F_LUMPPTR, C_THINGS + 1) end
C_THINGS + 1: begin a0 <= r1; a1 <= 10; ld_src <= r0; `CALL(F_UDIV, C_THINGS + 2) end
C_THINGS + 2: begin ld_n <= r0; ld_i <= 0; st <= C_THINGS + 3; end
C_THINGS + 3: if (ld_i == ld_n) st <= C_THINGS + 10; else `RD(ld_src, C_THINGS + 4)
C_THINGS + 4: begin smt_x <= SX16(mrd[15:0]); smt_y <= SX16(mrd[31:16]); `RD(ld_src + 4, C_THINGS + 5) end
C_THINGS + 5: begin smt_ang <= SX16(mrd[15:0]); smt_type <= SX16(mrd[31:16]); `RD(ld_src + 8, C_THINGS + 6) end
C_THINGS + 6: begin
  smt_opt <= SX16(mrd[15:0]); smt_src <= ld_src;
  // 04 5.1: outside Doom II, these numbers end the placing
  if (gamemode != GM_COMMERCIAL && (smt_type == 68 || smt_type == 64 || smt_type == 88 || smt_type == 89 || smt_type == 69 ||
      smt_type == 67 || smt_type == 71 || smt_type == 65 || smt_type == 66 || smt_type == 84)) st <= C_THINGS + 10;
  else `CALL(F_SPAWNMAPTHING, C_THINGS + 7)
end
C_THINGS + 7: begin ld_i <= ld_i + 1; ld_src <= ld_src + 10; st <= C_THINGS + 3; end
C_THINGS + 10: begin
  if (deathmatch != 0) `FATAL(8'h20)     // deathmatch starts are not implemented
  else begin iquehead <= 0; iquetail <= 0; `CALL(F_SPAWNSPECIALS, C_THINGS + 11) end
end
C_THINGS + 11: `CALL(F_R_SETUPLEVEL, C_THINGS + 12)
// 01 4.2 steps 4, 5
C_THINGS + 12: begin
  displayplayer <= consoleplayer; gameaction <= GA_NOTHING; gamekeydown <= 0; turnheld <= 0;
  sendpause <= 1'b0; paused <= 1'b0; turbomark <= 0; loadlevel_in_progress <= 1'b0;
  `CALL(F_UI_LEVELSTART, C_RETURN)
end

// ---- one map thing (04 5.2): smt_x, smt_y, smt_ang, smt_type, smt_opt, smt_src (address of the 10-byte entry) ----
F_SPAWNMAPTHING: begin
  if (smt_type == 11) begin
    if (dm_count < 10) begin `WR32(DMSTARTS + {dm_count[3:0], 4'd0}, {smt_y[15:0], smt_x[15:0]}, C_SMT + 1) end
    else `RET
  end else if (SLE(smt_type, 0)) `RET
  else if (SLE(smt_type, 4)) begin
    ld_t0 <= smt_type - 1;
    `WR32(PSTARTS + {smt_type[1:0] - 2'd1, 4'd0}, {smt_y[15:0], smt_x[15:0]}, C_SMT + 4)
  end
  else if (!netgame && (smt_opt & 32'd16)) `RET
  else if (!(smt_opt & ((gameskill == 0) ? 32'd1 : (gameskill == 4) ? 32'd4 : (32'd1 << (gameskill - 1))))) `RET
  else begin smt_i <= 0; st <= C_SMT + 10; end
end
C_SMT + 1: `WR32(DMSTARTS + {dm_count[3:0], 4'd4}, {smt_type[15:0], smt_ang[15:0]}, C_SMT + 2)
C_SMT + 2: begin `WR16(DMSTARTS + {dm_count[3:0], 4'd8}, smt_opt, C_RETURN) dm_count <= dm_count + 1; end
C_SMT + 4: `WR32(PSTARTS + {ld_t0[1:0], 4'd4}, {smt_type[15:0], smt_ang[15:0]}, C_SMT + 5)
C_SMT + 5: `WR16(PSTARTS + {ld_t0[1:0], 4'd8}, smt_opt, C_SMT + 6)
C_SMT + 6: if (deathmatch == 0) begin a0 <= PSTARTS + {ld_t0[1:0], 4'd0}; `CALL(F_SPAWNPLAYER, C_RETURN) end else `RET
// find the type
C_SMT + 10: if (smt_i == NUM_TYPES) `FATAL(8'h21) else `RD(A_INFO(smt_i) + MI_DOOMEDNUM, C_SMT + 11)
C_SMT + 11: if (mrd == smt_type) `RD(A_INFO(smt_i) + MI_FLAGS, C_SMT + 12) else begin smt_i <= smt_i + 1; st <= C_SMT + 10; end
C_SMT + 12: begin
  smt_flags <= mrd;
  if (deathmatch != 0 && (mrd & MF_NOTDMATCH)) `RET
  else if (nomonsters && (smt_i == MT_LOST_SOUL || (mrd & MF_COUNTKILL))) `RET
  else begin a0 <= {smt_x[15:0], 16'd0}; a1 <= {smt_y[15:0], 16'd0}; a2 <= (mrd & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ; a3 <= smt_i;
    `CALL(F_SPAWNMOBJ, C_SMT + 13) end
end
C_SMT + 13: begin smt_mo <= r0; `RD(smt_src, C_SMT + 14) end
C_SMT + 14: `WR32(smt_mo + MO_SPAWN_X, mrd, C_SMT + 15)
C_SMT + 15: `RD(smt_src + 4, C_SMT + 16)
C_SMT + 16: `WR32(smt_mo + MO_SPAWN_X + 4, mrd, C_SMT + 17)
C_SMT + 17: `RD(smt_src + 8, C_SMT + 18)
C_SMT + 18: `WR16(smt_mo + MO_SPAWN_X + 8, mrd, C_SMT + 19)
C_SMT + 19: `RD(smt_mo + MO_TICS, C_SMT + 20)
C_SMT + 20: if (SGT(mrd, 0)) begin ld_t1 <= mrd; `PRANDOM(r1) st <= C_SMT + 21; end else st <= C_SMT + 23;
C_SMT + 21: begin a0 <= r1; a1 <= ld_t1; `CALL(F_IDIV, C_SMT + 22) end
C_SMT + 22: `WR32(smt_mo + MO_TICS, 32'd1 + r1, C_SMT + 23)
C_SMT + 23: begin
  if (smt_flags & MF_COUNTKILL) totalkills <= totalkills + 1;
  if (smt_flags & MF_COUNTITEM) totalitems <= totalitems + 1;
  a0 <= smt_ang; a1 <= 32'd45; `CALL(F_IDIV, C_SMT + 24)
end
C_SMT + 24: `WR32(smt_mo + MO_ANGLE, {r0[2:0], 29'd0}, C_SMT + 25)
C_SMT + 25: if (smt_opt & 32'd8) `RD(smt_mo + MO_FLAGS, C_SMT + 26) else `RET
C_SMT + 26: `WR32(smt_mo + MO_FLAGS, mrd | MF_AMBUSH, C_RETURN)

// ---- a player's body at a start (04 7.1): a0 = address of the 16-byte start record ----
F_SPAWNPLAYER: begin spl_th <= a0; `RD(a0 + 4, C_SPL + 1) end
C_SPL + 1: begin
  spl_num <= SX16(mrd[31:16]) - 1;
  if (!playeringame[mrd[17:16] - 2'd1]) `RET
  else begin spl_pl <= A_PLAYER(mrd[17:16] - 2'd1); `RD(A_PLAYER(mrd[17:16] - 2'd1) + PL_PLAYERSTATE, C_SPL + 2) end
end
C_SPL + 2: if (mrd == PST_REBORN) begin a0 <= spl_pl; `CALL(F_PLAYERREBORN, C_SPL + 3) end else st <= C_SPL + 3;
C_SPL + 3: `RD(spl_th, C_SPL + 4)
C_SPL + 4: begin a0 <= {mrd[15:0], 16'd0}; a1 <= {mrd[31:16], 16'd0}; a2 <= ONFLOORZ; a3 <= MT_PLAYER; `CALL(F_SPAWNMOBJ, C_SPL + 5) end
C_SPL + 5: begin spl_mo <= r0; `RD(r0 + MO_FLAGS, C_SPL + 6) end
C_SPL + 6: `WR32(spl_mo + MO_FLAGS, mrd + {spl_num[1:0], 26'd0}, C_SPL + 7)
C_SPL + 7: `RD(spl_th + 4, C_SPL + 8)
C_SPL + 8: begin a0 <= SX16(mrd[15:0]); a1 <= 32'd45; `CALL(F_IDIV, C_SPL + 9) end
C_SPL + 9: `WR32(spl_mo + MO_ANGLE, {r0[2:0], 29'd0}, C_SPL + 10)
C_SPL + 10: `WR32(spl_mo + MO_PLAYER, spl_pl, C_SPL + 11)
C_SPL + 11: `RD(spl_pl + PL_HEALTH, C_SPL + 12)
C_SPL + 12: `WR32(spl_mo + MO_HEALTH, mrd, C_SPL + 13)
C_SPL + 13: `WR32(spl_pl + PL_MO, spl_mo, C_SPL + 14)
C_SPL + 14: `WR32(spl_pl + PL_PLAYERSTATE, PST_LIVE, C_SPL + 15)
C_SPL + 15: `WR32(spl_pl + PL_REFIRE, 0, C_SPL + 16)
C_SPL + 16: `WR32(spl_pl + PL_MESSAGE, 0, C_SPL + 17)
C_SPL + 17: `WR32(spl_pl + PL_DAMAGECOUNT, 0, C_SPL + 18)
C_SPL + 18: `WR32(spl_pl + PL_BONUSCOUNT, 0, C_SPL + 19)
C_SPL + 19: `WR32(spl_pl + PL_EXTRALIGHT, 0, C_SPL + 20)
C_SPL + 20: `WR32(spl_pl + PL_FIXEDCOLORMAP, 0, C_SPL + 21)
C_SPL + 21: `WR32(spl_pl + PL_VIEWHEIGHT, 32'h290000, C_SPL + 22)
C_SPL + 22: begin a0 <= spl_pl; `CALL(F_SETUPPSPRITES, C_SPL + 23) end
C_SPL + 23: begin
  if (deathmatch != 0) begin ld_t2 <= 0; st <= C_SPL + 24; end
  else st <= C_SPL + 25;
end
C_SPL + 24: if (ld_t2 == 6) st <= C_SPL + 25; else begin `WR32(spl_pl + PL_CARDS + {ld_t2[2:0], 2'b00}, 1, C_SPL + 24) ld_t2 <= ld_t2 + 1; end
C_SPL + 25: if (spl_num[1:0] == consoleplayer && !loadlevel_in_progress) `CALL(F_UI_LEVELSTART, C_RETURN)
            else `RET

// ---- starting values (04 7.4): a0 = player ----
F_PLAYERREBORN: begin spl_pl <= a0; `RD(a0 + PL_KILLCOUNT, C_REBORN + 1) end
C_REBORN + 1: begin ld_t0 <= mrd; `RD(spl_pl + PL_ITEMCOUNT, C_REBORN + 2) end
C_REBORN + 2: begin ld_t1 <= mrd; `RD(spl_pl + PL_SECRETCOUNT, C_REBORN + 3) end
C_REBORN + 3: begin ld_t2 <= mrd; ld_t3 <= 0; st <= C_REBORN + 4; end
// keep frags (96..111) and the player number; clear the rest of 0..511
C_REBORN + 4: begin
  if (ld_t3 == 128) st <= C_REBORN + 5;
  else begin
    if ((ld_t3 >= 24 && ld_t3 < 28) || ld_t3 == (PL_NUM / 4)) st <= C_REBORN + 4;
    else `WR32(spl_pl + {ld_t3[7:0], 2'b00}, 0, C_REBORN + 4)
    ld_t3 <= ld_t3 + 1;
  end
end
C_REBORN + 5: `WR32(spl_pl + PL_KILLCOUNT, ld_t0, C_REBORN + 6)
C_REBORN + 6: `WR32(spl_pl + PL_ITEMCOUNT, ld_t1, C_REBORN + 7)
C_REBORN + 7: `WR32(spl_pl + PL_SECRETCOUNT, ld_t2, C_REBORN + 8)
C_REBORN + 8: `WR32(spl_pl + PL_USEDOWN, 1, C_REBORN + 9)
C_REBORN + 9: `WR32(spl_pl + PL_ATTACKDOWN, 1, C_REBORN + 10)
C_REBORN + 10: `WR32(spl_pl + PL_PLAYERSTATE, PST_LIVE, C_REBORN + 11)
C_REBORN + 11: `WR32(spl_pl + PL_HEALTH, 32'd100, C_REBORN + 12)
C_REBORN + 12: `WR32(spl_pl + PL_READYWEAPON, 1, C_REBORN + 13)
C_REBORN + 13: `WR32(spl_pl + PL_PENDINGWEAPON, 1, C_REBORN + 14)
C_REBORN + 14: `WR32(spl_pl + PL_WEAPONOWNED + 0, 1, C_REBORN + 15)
C_REBORN + 15: `WR32(spl_pl + PL_WEAPONOWNED + 4, 1, C_REBORN + 16)
C_REBORN + 16: `WR32(spl_pl + PL_AMMO + 0, 32'd50, C_REBORN + 17)
C_REBORN + 17: `WR32(spl_pl + PL_MAXAMMO + 0, 32'd200, C_REBORN + 18)
C_REBORN + 18: `WR32(spl_pl + PL_MAXAMMO + 4, 32'd50, C_REBORN + 19)
C_REBORN + 19: `WR32(spl_pl + PL_MAXAMMO + 8, 32'd300, C_REBORN + 20)
C_REBORN + 20: `WR32(spl_pl + PL_MAXAMMO + 12, 32'd50, C_RETURN)
