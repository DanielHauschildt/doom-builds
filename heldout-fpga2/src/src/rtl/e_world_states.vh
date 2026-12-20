// e_world_states.vh -- states of the world area: p_setup.c, p_mobj.c, p_tick.c, p_maputl.c,
// p_map.c, p_sight.c and the thinker-list parts of core.c (ch 03, 04, 05).
// Every non-leaf function: entry pushes a frame, WB_<F>+1 pops it, WB_<F>+2 restores and returns.
// Argument registers are copied to locals in the entry state (the copy and the push of the
// caller's locals happen in the same clock), so recursion restores everything that is read
// after a call.  State numbers: see e_world.vh (generated block).

// =====================================================================================
// small leaf helpers
// =====================================================================================
            // ---- read w_wr_n words starting at the word of byte address w_wr_ba into w_wrec (leaf) ----
            WB_WREC+0: begin w_wr_i <= 0; w_wr_off <= w_wr_ba[1:0]; st <= WB_WREC+1; end
            WB_WREC+1: if (w_wr_i == w_wr_n) `RET_LEAF; else `MRD((w_wr_ba >> 2) + w_wr_i, WB_WREC+2)
            WB_WREC+2: begin w_wrec[{w_wr_i[3:0], 5'd0} +: 32] <= mrd; w_wr_i <= w_wr_i + 1; st <= WB_WREC+1; end

            // ---- 03 §2.10 P_BlockmapEntry: signed 16-bit entry of the BLOCKMAP lump (leaf) ----
            S_P_BLOCKMAPENTRY: begin w_bme_b <= blockmap_ba + (P_BlockmapEntry_index << 1); st <= WB_BME+0; end
            WB_BME+0: `MRD(w_bme_b >> 2, WB_BME+1)
            WB_BME+1: if (w_bme_b[1:0] == 2'd3) begin w_bme_w <= mrd; `MRD((w_bme_b >> 2) + 1, WB_BME+2) end
                      else begin rv0 <= sext16(mrd >> {w_bme_b[1:0], 3'b000}); `RET_LEAF; end
            WB_BME+2: begin rv0 <= sext16({16'd0, mrd[7:0], w_bme_w[31:24]}); `RET_LEAF; end

            // ---- 03 §2.9 P_RejectByte with the short-table rule (leaf) ----
            S_P_REJECTBYTE: begin
                w_rj_ba <= reject_ba + P_RejectByte_byteindex;
                w_rj_k  <= P_RejectByte_byteindex - reject_len;
                if (slt(P_RejectByte_byteindex, reject_len)) `MRD((reject_ba + P_RejectByte_byteindex) >> 2, WB_RJ+0)
                else st <= WB_RJ+1;
            end
            WB_RJ+0: begin rv0 <= (mrd >> {w_rj_ba[1:0], 3'b000}) & 32'hFF; `RET_LEAF; end
            WB_RJ+1: begin
                case (asr(w_rj_k, 2))
                    32'd0: rv0 <= ((linelist_total << 2) + 32'd24 >> {w_rj_k[1:0], 3'b000}) & 32'hFF;
                    32'd1: rv0 <= 0;
                    32'd2: rv0 <= (32'd50 >> {w_rj_k[1:0], 3'b000}) & 32'hFF;
                    32'd3: rv0 <= (32'h001D4A11 >> {w_rj_k[1:0], 3'b000}) & 32'hFF;
                    default: rv0 <= 0;
                endcase
                `RET_LEAF;
            end

            // ---- type with a thing number, or -1 (04 §5.2 step 6) (leaf) ----
            WB_TF+0: begin w_tf_i <= 0; st <= WB_TF+1; end
            WB_TF+1: if (w_tf_i == NUMMOBJTYPES) begin rv0 <= 32'hFFFFFFFF; `RET_LEAF; end
                     else `MINFO(w_tf_i, MI_THING_NUMBER, WB_TF+2)
            WB_TF+2: if (mi_q == w_tf_num) begin rv0 <= w_tf_i; `RET_LEAF; end
                     else begin w_tf_i <= w_tf_i + 1; st <= WB_TF+1; end

            // ---- p_mobj.c shorten_duration(w_sho_mo): tics -= P_Random()&3, at least 1 (leaf) ----
            WB_SHO+0: `MRD(w_sho_mo + MO_TICS, WB_SHO+1)
            WB_SHO+1: begin `P_RANDOM_STEP; w_sho_v <= mrd - (`P_RANDOM_NEXT & 8'd3);
                            `MWR(w_sho_mo + MO_TICS, mrd - (`P_RANDOM_NEXT & 8'd3), WB_SHO+2) end
            WB_SHO+2: if (slt(w_sho_v, 1)) `MWR(w_sho_mo + MO_TICS, 32'd1, call_ret) else `RET_LEAF;

            // ---- core.c P_InitThinkers (leaf; tail call into S_ZERO) / P_RemoveThinker (leaf) ----
            S_P_INITTHINKERS: `MWR(THCAP + TH_PREV, THCAP, WB_IT+0)
            WB_IT+0: `MWR(THCAP + TH_NEXT, THCAP, WB_IT+1)
            WB_IT+1: begin pool_next <= 1; z_a <= POOL_BASE; z_n <= POOL_SLOTS << SLOT_SHIFT; st <= S_ZERO; end
            S_P_REMOVETHINKER: `MWR(P_RemoveThinker_th + TH_KIND, TK_REMOVED, call_ret)

// =====================================================================================
// ch05 §1 side tests, crossing fraction, opening
// =====================================================================================
            // ---- 05 §1.3 R_PointInSubsector, side test R_PointOnSide (leaf) ----
            S_R_POINTINSUBSECTOR: begin
                if (numnodes == 0) begin rv0 <= SSECS_BASE; `RET_LEAF; end
                else begin w_pis_n <= numnodes - 1; st <= WB_PIS+0; end
            end
            WB_PIS+0: if (w_pis_n[15]) begin rv0 <= SSECS_BASE + ((w_pis_n & 32'h7FFF) << SSEC_SHIFT); `RET_LEAF; end
                      else begin w_pis_node <= NODES_BASE + (w_pis_n << NODE_SHIFT); `MRD(NODES_BASE + (w_pis_n << NODE_SHIFT) + ND_X, WB_PIS+1) end
            WB_PIS+1: begin w_pis_nx <= mrd; `MRD(w_pis_node + ND_Y, WB_PIS+2) end
            WB_PIS+2: begin w_pis_ny <= mrd; `MRD(w_pis_node + ND_DX, WB_PIS+3) end
            WB_PIS+3: begin w_pis_ndx <= mrd; `MRD(w_pis_node + ND_DY, WB_PIS+4) end
            WB_PIS+4: begin w_pis_ndy <= mrd; st <= WB_PIS+5; end
            WB_PIS+5: begin
                if (w_pis_ndx == 0) begin
                    w_pis_side <= sle(R_PointInSubsector_x, w_pis_nx) ? sgt(w_pis_ndy, 0) : slt(w_pis_ndy, 0); st <= WB_PIS+8;
                end else if (w_pis_ndy == 0) begin
                    w_pis_side <= sle(R_PointInSubsector_y, w_pis_ny) ? slt(w_pis_ndx, 0) : sgt(w_pis_ndx, 0); st <= WB_PIS+8;
                end else if (msb(w_pis_ndy ^ w_pis_ndx ^ (R_PointInSubsector_x - w_pis_nx) ^ (R_PointInSubsector_y - w_pis_ny))) begin
                    w_pis_side <= msb(w_pis_ndy ^ (R_PointInSubsector_x - w_pis_nx)); st <= WB_PIS+8;
                end else begin
                    mul_a <= asr(w_pis_ndy, 16); mul_b <= R_PointInSubsector_x - w_pis_nx; st <= WB_PIS+6;
                end
            end
            WB_PIS+6: begin w_pis_t <= `FIXMUL; mul_a <= R_PointInSubsector_y - w_pis_ny; mul_b <= asr(w_pis_ndx, 16); st <= WB_PIS+7; end
            WB_PIS+7: begin w_pis_side <= slt(`FIXMUL, w_pis_t) ? 32'd0 : 32'd1; st <= WB_PIS+8; end
            WB_PIS+8: `MRD(w_pis_node + ND_CHILD0 + w_pis_side, WB_PIS+9)
            WB_PIS+9: begin w_pis_n <= mrd; st <= WB_PIS+0; end

            // ---- 05 §1.1 P_PointOnLineSide (leaf) ----
            S_P_POINTONLINESIDE: `MRD(P_PointOnLineSide_line + LN_V1X, WB_POLS+0)
            WB_POLS+0: begin w_pol_lx <= mrd; `MRD(P_PointOnLineSide_line + LN_V1Y, WB_POLS+1) end
            WB_POLS+1: begin w_pol_ly <= mrd; `MRD(P_PointOnLineSide_line + LN_DX, WB_POLS+2) end
            WB_POLS+2: begin w_pol_ldx <= mrd; `MRD(P_PointOnLineSide_line + LN_DY, WB_POLS+3) end
            WB_POLS+3: begin w_pol_ldy <= mrd; st <= WB_POLS+4; end
            WB_POLS+4: begin
                if (w_pol_ldx == 0) begin rv0 <= sle(P_PointOnLineSide_x, w_pol_lx) ? sgt(w_pol_ldy, 0) : slt(w_pol_ldy, 0); `RET_LEAF; end
                else if (w_pol_ldy == 0) begin rv0 <= sle(P_PointOnLineSide_y, w_pol_ly) ? slt(w_pol_ldx, 0) : sgt(w_pol_ldx, 0); `RET_LEAF; end
                else begin mul_a <= asr(w_pol_ldy, 16); mul_b <= P_PointOnLineSide_x - w_pol_lx; st <= WB_POLS+5; end
            end
            WB_POLS+5: begin w_pol_t <= `FIXMUL; mul_a <= P_PointOnLineSide_y - w_pol_ly; mul_b <= asr(w_pol_ldx, 16); st <= WB_POLS+6; end
            WB_POLS+6: begin rv0 <= slt(`FIXMUL, w_pol_t) ? 32'd0 : 32'd1; `RET_LEAF; end

            // ---- 05 §1.2 P_PointOnDivlineSide(w_pd_x, w_pd_y, {w_pd_lx, w_pd_ly, w_pd_ldx, w_pd_ldy}) (leaf) ----
            WB_PODS+0: begin
                if (w_pd_ldx == 0) begin rv0 <= sle(w_pd_x, w_pd_lx) ? sgt(w_pd_ldy, 0) : slt(w_pd_ldy, 0); `RET_LEAF; end
                else if (w_pd_ldy == 0) begin rv0 <= sle(w_pd_y, w_pd_ly) ? slt(w_pd_ldx, 0) : sgt(w_pd_ldx, 0); `RET_LEAF; end
                else if (msb(w_pd_ldy ^ w_pd_ldx ^ (w_pd_x - w_pd_lx) ^ (w_pd_y - w_pd_ly))) begin       // step 1
                    rv0 <= msb(w_pd_ldy ^ (w_pd_x - w_pd_lx)); `RET_LEAF;
                end else begin mul_a <= asr(w_pd_ldy, 8); mul_b <= asr(w_pd_x - w_pd_lx, 8); st <= WB_PODS+1; end
            end
            WB_PODS+1: begin w_pd_t <= `FIXMUL; mul_a <= asr(w_pd_y - w_pd_ly, 8); mul_b <= asr(w_pd_ldx, 8); st <= WB_PODS+2; end
            WB_PODS+2: begin rv0 <= slt(`FIXMUL, w_pd_t) ? 32'd0 : 32'd1; `RET_LEAF; end

            // ---- 05 §13.3 sight side test P_DivlineSide -> 0 front, 1 back, 2 on (leaf) ----
            WB_DS+0: begin
                if (w_ds_ldx == 0) begin
                    rv0 <= (w_ds_x == w_ds_lx) ? 32'd2 : (sle(w_ds_x, w_ds_lx) ? sgt(w_ds_ldy, 0) : slt(w_ds_ldy, 0)); `RET_LEAF;
                end else if (w_ds_ldy == 0) begin
                    rv0 <= (w_ds_x == w_ds_ly) ? 32'd2 : (sle(w_ds_y, w_ds_ly) ? slt(w_ds_ldx, 0) : sgt(w_ds_ldx, 0)); `RET_LEAF;   // x vs y kept
                end else begin mul_a <= asr(w_ds_ldy, 16); mul_b <= asr(w_ds_x - w_ds_lx, 16); st <= WB_DS+1; end
            end
            WB_DS+1: begin w_ds_t <= mul_p[31:0]; mul_a <= asr(w_ds_y - w_ds_ly, 16); mul_b <= asr(w_ds_ldx, 16); st <= WB_DS+2; end
            WB_DS+2: begin rv0 <= slt(mul_p[31:0], w_ds_t) ? 32'd0 : ((mul_p[31:0] == w_ds_t) ? 32'd2 : 32'd1); `RET_LEAF; end

            // ---- 05 §1.4 P_InterceptVector(v2 = iv_*2, v1 = iv_*1), FixedDiv inline (leaf) ----
            WB_IVEC+0: begin mul_a <= asr(w_iv_dy1, 8); mul_b <= w_iv_dx2; st <= WB_IVEC+1; end
            WB_IVEC+1: begin w_iv_t <= `FIXMUL; mul_a <= asr(w_iv_dx1, 8); mul_b <= w_iv_dy2; st <= WB_IVEC+2; end
            WB_IVEC+2: begin w_iv_den <= w_iv_t - `FIXMUL; st <= WB_IVEC+3; end
            WB_IVEC+3: if (w_iv_den == 0) begin rv0 <= 0; `RET_LEAF; end
                       else begin mul_a <= asr(w_iv_x1 - w_iv_x2, 8); mul_b <= w_iv_dy1; st <= WB_IVEC+4; end
            WB_IVEC+4: begin w_iv_t <= `FIXMUL; mul_a <= asr(w_iv_y2 - w_iv_y1, 8); mul_b <= w_iv_dx1; st <= WB_IVEC+5; end
            WB_IVEC+5: begin w_iv_num <= w_iv_t + `FIXMUL; st <= WB_IVEC+6; end
            WB_IVEC+6: if (fdiv_big(w_iv_num, w_iv_den)) begin rv0 <= fdiv_sat(w_iv_num, w_iv_den); `RET_LEAF; end
                       else `DIVS({{16{w_iv_num[31]}}, w_iv_num, 16'd0}, w_iv_den, WB_IVEC+7)
            WB_IVEC+7: begin rv0 <= div_q[31:0]; `RET_LEAF; end

            // ---- 05 §1.5 P_LineOpening (leaf): no back side -> only openrange = 0 ----
            S_P_LINEOPENING: `MRD(P_LineOpening_line + LN_SIDENUM1, WB_LO+0)
            WB_LO+0: if (mrd == 32'hFFFFFFFF) begin openrange <= 0; `RET_LEAF; end
                     else `MRD(P_LineOpening_line + LN_FRONTSEC, WB_LO+1)
            WB_LO+1: begin w_lo_f <= mrd; `MRD(P_LineOpening_line + LN_BACKSEC, WB_LO+2) end
            WB_LO+2: begin w_lo_b <= mrd; `MRD(w_lo_f + SEC_CEILH, WB_LO+3) end
            WB_LO+3: begin w_lo_fc <= mrd; `MRD(w_lo_b + SEC_CEILH, WB_LO+4) end
            WB_LO+4: begin w_lo_bc <= mrd; `MRD(w_lo_f + SEC_FLOORH, WB_LO+5) end
            WB_LO+5: begin w_lo_ff <= mrd; `MRD(w_lo_b + SEC_FLOORH, WB_LO+6) end
            WB_LO+6: begin
                opentop <= smin(w_lo_fc, w_lo_bc);
                if (sgt(w_lo_ff, mrd)) begin openbottom <= w_lo_ff; lowfloor <= mrd; end
                else begin openbottom <= mrd; lowfloor <= w_lo_ff; end
                openrange <= smin(w_lo_fc, w_lo_bc) - (sgt(w_lo_ff, mrd) ? w_lo_ff : mrd);
                `RET_LEAF;
            end

// =====================================================================================
// ch05 §2 blocks and object lists
// =====================================================================================
            // ---- P_UnsetThingPosition (leaf) ----
            S_P_UNSETTHINGPOSITION: `MRD(P_UnsetThingPosition_mo + MO_FLAGS, WB_UTP+0)
            WB_UTP+0: begin w_ut_fl <= mrd;
                if (mrd & MF_NOT_IN_SECTOR_LIST) st <= WB_UTP+6;
                else `MRD(P_UnsetThingPosition_mo + MO_SNEXT, WB_UTP+1)
            end
            WB_UTP+1: begin w_ut_n <= mrd; `MRD(P_UnsetThingPosition_mo + MO_SPREV, WB_UTP+2) end
            WB_UTP+2: begin w_ut_p <= mrd; if (w_ut_n != 0) `MWR(w_ut_n + MO_SPREV, mrd, WB_UTP+3) else st <= WB_UTP+3; end
            WB_UTP+3: if (w_ut_p != 0) `MWR(w_ut_p + MO_SNEXT, w_ut_n, WB_UTP+6)
                      else `MRD(P_UnsetThingPosition_mo + MO_SUBSEC, WB_UTP+4)
            WB_UTP+4: `MRD(mrd + SS_SECTOR, WB_UTP+5)
            WB_UTP+5: `MWR(mrd + SEC_THINGLIST, w_ut_n, WB_UTP+6)
            WB_UTP+6: if (w_ut_fl & MF_NOT_IN_BLOCKMAP) `RET_LEAF;
                      else `MRD(P_UnsetThingPosition_mo + MO_BNEXT, WB_UTP+7)
            WB_UTP+7: begin w_ut_n <= mrd; `MRD(P_UnsetThingPosition_mo + MO_BPREV, WB_UTP+8) end
            WB_UTP+8: begin w_ut_p <= mrd; if (w_ut_n != 0) `MWR(w_ut_n + MO_BPREV, mrd, WB_UTP+9) else st <= WB_UTP+9; end
            WB_UTP+9: if (w_ut_p != 0) `MWR(w_ut_p + MO_BNEXT, w_ut_n, call_ret)
                      else `MRD(P_UnsetThingPosition_mo + MO_X, WB_UTP+10)
            WB_UTP+10: begin w_ut_bx <= asr(mrd - bmaporgx, 23); `MRD(P_UnsetThingPosition_mo + MO_Y, WB_UTP+11) end
            WB_UTP+11: begin w_ut_by <= asr(mrd - bmaporgy, 23); st <= WB_UTP+12; end
            WB_UTP+12: if (!cellok(w_ut_bx, w_ut_by)) `RET_LEAF;
                       else begin mul_a <= w_ut_by; mul_b <= bmapwidth; st <= WB_UTP+13; end
            WB_UTP+13: if (mul_p + w_ut_bx >= 64'd262144) `RET_LEAF;       // TODO(world-rtl) only after 05 §14.2 overflow
                       else `MWR(BLOCKLINKS_BASE + mul_p[31:0] + w_ut_bx, w_ut_n, call_ret)

            // ---- P_SetThingPosition: link at the front of the sector and cell lists ----
            S_P_SETTHINGPOSITION: begin `PUSHF({w_stp_mo, {14{32'd0}}}); w_stp_mo <= P_SetThingPosition_mo;
                                        `MRD(P_SetThingPosition_mo + MO_X, WB_STP+0) end
            WB_STP+0: begin w_stp_x <= mrd; `MRD(w_stp_mo + MO_Y, WB_STP+3) end
            WB_STP+3: `WD_PIS(w_stp_x, mrd, WB_STP+4)
            WB_STP+4: begin w_stp_ss <= rv0; `MRD(rv0 + SS_SECTOR, WB_STP+5) end
            WB_STP+5: begin w_stp_sec <= mrd; `MRD(w_stp_mo + MO_FLAGS, WB_STP+6) end
            WB_STP+6: begin w_stp_fl <= mrd; `MWR(w_stp_mo + MO_SUBSEC, w_stp_ss, WB_STP+7) end
            WB_STP+7: `MWR(w_stp_mo + MO_SECTOR, w_stp_sec, WB_STP+8)
            WB_STP+8: if (w_stp_fl & MF_NOT_IN_SECTOR_LIST) st <= WB_STP+13; else `MRD(w_stp_sec + SEC_THINGLIST, WB_STP+9)
            WB_STP+9: begin w_stp_h <= mrd; `MWR(w_stp_mo + MO_SPREV, 32'd0, WB_STP+10) end
            WB_STP+10: `MWR(w_stp_mo + MO_SNEXT, w_stp_h, WB_STP+11)
            WB_STP+11: if (w_stp_h != 0) `MWR(w_stp_h + MO_SPREV, w_stp_mo, WB_STP+12) else st <= WB_STP+12;
            WB_STP+12: `MWR(w_stp_sec + SEC_THINGLIST, w_stp_mo, WB_STP+13)
            WB_STP+13: if (w_stp_fl & MF_NOT_IN_BLOCKMAP) st <= WB_STP+1; else `MRD(w_stp_mo + MO_X, WB_STP+14)
            WB_STP+14: begin w_stp_bx <= asr(mrd - bmaporgx, 23); `MRD(w_stp_mo + MO_Y, WB_STP+15) end
            WB_STP+15: begin w_stp_by <= asr(mrd - bmaporgy, 23); st <= WB_STP+16; end
            WB_STP+16: if (!cellok(w_stp_bx, w_stp_by)) st <= WB_STP+22;
                       else begin mul_a <= w_stp_by; mul_b <= bmapwidth; st <= WB_STP+17; end
            WB_STP+17: if (mul_p + w_stp_bx >= 64'd262144) st <= WB_STP+22;   // TODO(world-rtl) only after 05 §14.2 overflow
                       else begin w_stp_c <= BLOCKLINKS_BASE + mul_p[31:0] + w_stp_bx; `MRD(BLOCKLINKS_BASE + mul_p[31:0] + w_stp_bx, WB_STP+18) end
            WB_STP+18: begin w_stp_h <= mrd; `MWR(w_stp_mo + MO_BPREV, 32'd0, WB_STP+19) end
            WB_STP+19: `MWR(w_stp_mo + MO_BNEXT, w_stp_h, WB_STP+20)
            WB_STP+20: if (w_stp_h != 0) `MWR(w_stp_h + MO_BPREV, w_stp_mo, WB_STP+21) else st <= WB_STP+21;
            WB_STP+21: `MWR(w_stp_c, w_stp_mo, WB_STP+1)
            WB_STP+22: `MWR(w_stp_mo + MO_BNEXT, 32'd0, WB_STP+23)                 // outside the grid: in no cell
            WB_STP+23: `MWR(w_stp_mo + MO_BPREV, 32'd0, WB_STP+1)
            WB_STP+1: `POPF(WB_STP+2)
            WB_STP+2: begin w_stp_mo <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 05 §2 P_BlockLinesIterator(x, y, cb): cb 1 PIT_CheckLine, 2 PIT_AddLineIntercepts ----
            WB_BLI+0: begin `PUSHF(480'd0); w_bl_x <= P_BlockLinesIterator_x; w_bl_y <= P_BlockLinesIterator_y; w_bl_cb <= P_BlockLinesIterator_cb;
                if (!cellok(P_BlockLinesIterator_x, P_BlockLinesIterator_y)) `WD_RV(WB_BLI, 1)
                else begin mul_a <= P_BlockLinesIterator_y; mul_b <= bmapwidth; st <= WB_BLI+3; end
            end
            WB_BLI+3: begin P_BlockmapEntry_index <= 32'd4 + mul_p[31:0] + w_bl_x; `CALL(S_P_BLOCKMAPENTRY, WB_BLI+4) end
            WB_BLI+4: begin w_bl_i <= rv0; st <= WB_BLI+5; end
            WB_BLI+5: begin P_BlockmapEntry_index <= w_bl_i; `CALL(S_P_BLOCKMAPENTRY, WB_BLI+6) end
            WB_BLI+6: if (rv0 == 32'hFFFFFFFF) `WD_RV(WB_BLI, 1)
                      else begin w_bl_line <= LINES_BASE + (rv0 << LINE_SHIFT); `MRD(LINES_BASE + (rv0 << LINE_SHIFT) + LN_VALID, WB_BLI+7) end
            WB_BLI+7: if (mrd == validcount) begin w_bl_i <= w_bl_i + 1; st <= WB_BLI+5; end
                      else `MWR(w_bl_line + LN_VALID, validcount, WB_BLI+8)
            WB_BLI+8: case (w_bl_cb)
                32'd1: begin PIT_CheckLine_ld <= w_bl_line; `CALL(WB_PCL, WB_BLI+9) end
                32'd2: begin PIT_AddLineIntercepts_line <= w_bl_line; `CALL(WB_ALI, WB_BLI+9) end
                default: `WD_FATAL(8'h76)
            endcase
            WB_BLI+9: if (rv0 == 0) st <= WB_BLI+1; else begin w_bl_i <= w_bl_i + 1; st <= WB_BLI+5; end
            WB_BLI+1: `POPF(WB_BLI+2)
            WB_BLI+2: st <= `FRAME_RET;

            // ---- 05 §2 P_BlockThingsIterator(x, y, cb): next object read after the callback ----
            // cb ids: see e_world.vh
            S_P_BLOCKTHINGSITERATOR: begin `PUSHF({w_bt_mo, w_bt_cb, {13{32'd0}}});
                w_bt_cb <= P_BlockThingsIterator_cb; w_bt_x <= P_BlockThingsIterator_x; w_bt_y <= P_BlockThingsIterator_y; st <= WB_BTI+0; end
            WB_BTI+0: if (!cellok(w_bt_x, w_bt_y)) `WD_RV(WB_BTI, 1)
                      else begin mul_a <= w_bt_y; mul_b <= bmapwidth; st <= WB_BTI+3; end
            WB_BTI+3: if (mul_p + w_bt_x >= 64'd262144) `WD_RV(WB_BTI, 1)          // TODO(world-rtl) only after 05 §14.2 overflow
                      else `MRD(BLOCKLINKS_BASE + mul_p[31:0] + w_bt_x, WB_BTI+4)
            WB_BTI+4: begin w_bt_mo <= mrd; st <= WB_BTI+5; end
            WB_BTI+5: if (w_bt_mo == 0) `WD_RV(WB_BTI, 1)
                      else case (w_bt_cb)
                32'd1: begin PIT_VileCheck_thing <= w_bt_mo; `CALL(S_PIT_VILECHECK, WB_BTI+6) end
                32'd2: begin PIT_CheckThing_thing <= w_bt_mo; `CALL(WB_PCT, WB_BTI+6) end
                32'd3: begin PIT_StompThing_thing <= w_bt_mo; `CALL(WB_PST, WB_BTI+6) end
                32'd4: begin PIT_RadiusAttack_thing <= w_bt_mo; `CALL(WB_PRA, WB_BTI+6) end
                32'd5: begin PIT_ChangeSector_thing <= w_bt_mo; `CALL(WB_PCS, WB_BTI+6) end
                32'd6: begin PIT_AddThingIntercepts_mo <= w_bt_mo; `CALL(WB_ATI, WB_BTI+6) end
                default: `WD_FATAL(8'h76)
            endcase
            WB_BTI+6: if (rv0 == 0) st <= WB_BTI+1; else `MRD(w_bt_mo + MO_BNEXT, WB_BTI+4)
            WB_BTI+1: `POPF(WB_BTI+2)
            WB_BTI+2: begin {w_bt_mo, w_bt_cb} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// ch05 §7 traces
// =====================================================================================
            // ---- add_intercept(w_aic_frac, w_aic_isaline, w_aic_ptr) with the 05 §14.2 overflow (leaf) ----
            WB_AIC+0: if (!slt(intercept_n, 4096)) `WD_FATAL(8'h72)             // TODO(world-rtl) XM capacity
                      else begin w_aic_ic <= INTERCEPT_BASE + (intercept_n << 2); `MWR(INTERCEPT_BASE + (intercept_n << 2) + IC_FRAC, w_aic_frac, WB_AIC+1) end
            WB_AIC+1: `MWR(w_aic_ic + IC_ISALINE, w_aic_isaline, WB_AIC+2)
            WB_AIC+2: `MWR(w_aic_ic + IC_PTR, w_aic_ptr, WB_AIC+3)
            WB_AIC+3: `MWR(w_aic_ic + 3, 32'd0, WB_AIC+4)
            WB_AIC+4: begin intercept_n <= intercept_n + 1; w_aic_n <= intercept_n + 1; st <= WB_AIC+5; end
            WB_AIC+5: case (w_aic_n)
                32'd131: begin openbottom <= w_aic_isaline; `RET_LEAF; end
                32'd143: begin bulletslope <= w_aic_isaline; `RET_LEAF; end
                32'd145: `MWR(PSTARTS_BASE + ST_ANGLE, sext16(w_aic_frac), WB_AIC+6)
                32'd146: `MWR(PSTARTS_BASE + 8 + ST_TYPE, sext16(w_aic_frac), WB_AIC+9)
                32'd147: `MWR(PSTARTS_BASE + 16 + ST_OPTIONS, sext16(w_aic_frac), WB_AIC+12)
                32'd148: begin bmapwidth <= w_aic_isaline; `RET_LEAF; end
                32'd149: begin bmaporgx <= w_aic_frac; bmaporgy <= w_aic_isaline; `RET_LEAF; end
                32'd150: begin bmapheight <= w_aic_frac; `RET_LEAF; end
                default: `RET_LEAF;
            endcase
            WB_AIC+6:  `MWR(PSTARTS_BASE + ST_TYPE, sext16(w_aic_frac >> 16), WB_AIC+7)
            WB_AIC+7:  `MWR(PSTARTS_BASE + ST_OPTIONS, w_aic_isaline, WB_AIC+8)
            WB_AIC+8:  `MWR(PSTARTS_BASE + 8 + ST_X, 32'd0, call_ret)
            WB_AIC+9:  `MWR(PSTARTS_BASE + 8 + ST_OPTIONS, sext16(w_aic_frac >> 16), WB_AIC+10)
            WB_AIC+10: `MWR(PSTARTS_BASE + 16 + ST_X, w_aic_isaline, WB_AIC+11)
            WB_AIC+11: `MWR(PSTARTS_BASE + 16 + ST_Y, 32'd0, call_ret)
            WB_AIC+12: `MWR(PSTARTS_BASE + 24 + ST_X, sext16(w_aic_frac >> 16), WB_AIC+13)
            WB_AIC+13: `MWR(PSTARTS_BASE + 24 + ST_Y, w_aic_isaline, WB_AIC+14)
            WB_AIC+14: `MWR(PSTARTS_BASE + 24 + ST_ANGLE, 32'd0, call_ret)

            // ---- 05 §7.2 PIT_AddLineIntercepts(line) -> 1 ----
            WB_ALI+0: begin `PUSHF(480'd0); w_ali_line <= PIT_AddLineIntercepts_line; `MRD(PIT_AddLineIntercepts_line + LN_V1X, WB_ALI+3) end
            WB_ALI+3: begin w_ali_v1x <= mrd; `MRD(w_ali_line + LN_V1Y, WB_ALI+4) end
            WB_ALI+4: begin w_ali_v1y <= mrd; `MRD(w_ali_line + LN_V2X, WB_ALI+5) end
            WB_ALI+5: begin w_ali_v2x <= mrd; `MRD(w_ali_line + LN_V2Y, WB_ALI+6) end
            WB_ALI+6: begin w_ali_v2y <= mrd; `MRD(w_ali_line + LN_DX, WB_ALI+7) end
            WB_ALI+7: begin w_ali_ldx <= mrd; `MRD(w_ali_line + LN_DY, WB_ALI+8) end
            WB_ALI+8: begin w_ali_ldy <= mrd; st <= WB_ALI+9; end
            WB_ALI+9: if (sgt(trace_dx, W_16F) || sgt(trace_dy, W_16F) || slt(trace_dx, W_N16F) || slt(trace_dy, W_N16F))
                          `WD_PODS(w_ali_v1x, w_ali_v1y, trace_x, trace_y, trace_dx, trace_dy, WB_ALI+10)       // long trace
                      else `WD_POLS(trace_x, trace_y, w_ali_line, WB_ALI+12)                                  // short: mistake kept
            WB_ALI+10: begin w_ali_s1 <= rv0; `WD_PODS(w_ali_v2x, w_ali_v2y, trace_x, trace_y, trace_dx, trace_dy, WB_ALI+11) end
            WB_ALI+11: if (w_ali_s1 == rv0) `WD_RV(WB_ALI, 1) else st <= WB_ALI+14;
            WB_ALI+12: begin w_ali_s1 <= rv0; `WD_POLS(trace_x + trace_dx, trace_y + trace_dy, w_ali_line, WB_ALI+11) end
            WB_ALI+14: `WD_IVEC(trace_x, trace_y, trace_dx, trace_dy, w_ali_v1x, w_ali_v1y, w_ali_ldx, w_ali_ldy, WB_ALI+15)
            WB_ALI+15: if (slt(rv0, 0)) `WD_RV(WB_ALI, 1)
                       else begin w_aic_frac <= rv0; w_aic_isaline <= 1; w_aic_ptr <= w_ali_line; `CALL(WB_AIC, WB_ALI+16) end
            WB_ALI+16: `WD_RV(WB_ALI, 1)
            WB_ALI+1: `POPF(WB_ALI+2)
            WB_ALI+2: st <= `FRAME_RET;

            // ---- 05 §7.2 PIT_AddThingIntercepts(mo) -> 1 ----
            WB_ATI+0: begin `PUSHF(480'd0); w_ati_mo <= PIT_AddThingIntercepts_mo; `MRD(PIT_AddThingIntercepts_mo + MO_X, WB_ATI+3) end
            WB_ATI+3: begin w_ati_x <= mrd; `MRD(w_ati_mo + MO_Y, WB_ATI+4) end
            WB_ATI+4: begin w_ati_y <= mrd; `MRD(w_ati_mo + MO_RADIUS, WB_ATI+5) end
            WB_ATI+5: begin
                w_ati_x1 <= w_ati_x - mrd; w_ati_x2 <= w_ati_x + mrd;
                if (sgt(trace_dx ^ trace_dy, 0)) begin w_ati_y1 <= w_ati_y + mrd; w_ati_y2 <= w_ati_y - mrd; end   // tracepositive
                else begin w_ati_y1 <= w_ati_y - mrd; w_ati_y2 <= w_ati_y + mrd; end
                st <= WB_ATI+6;
            end
            WB_ATI+6: `WD_PODS(w_ati_x1, w_ati_y1, trace_x, trace_y, trace_dx, trace_dy, WB_ATI+7)
            WB_ATI+7: begin w_ati_s1 <= rv0; `WD_PODS(w_ati_x2, w_ati_y2, trace_x, trace_y, trace_dx, trace_dy, WB_ATI+8) end
            WB_ATI+8: if (w_ati_s1 == rv0) `WD_RV(WB_ATI, 1)
                      else `WD_IVEC(trace_x, trace_y, trace_dx, trace_dy, w_ati_x1, w_ati_y1, w_ati_x2 - w_ati_x1, w_ati_y2 - w_ati_y1, WB_ATI+9)
            WB_ATI+9: if (slt(rv0, 0)) `WD_RV(WB_ATI, 1)
                      else begin w_aic_frac <= rv0; w_aic_isaline <= 0; w_aic_ptr <= w_ati_mo; `CALL(WB_AIC, WB_ATI+10) end
            WB_ATI+10: `WD_RV(WB_ATI, 1)
            WB_ATI+1: `POPF(WB_ATI+2)
            WB_ATI+2: st <= `FRAME_RET;

            // ---- 05 §7.3 P_TraverseIntercepts(cb, maxfrac = FRACUNIT); cb 1 slide, 2 aim, 3 shoot, 4 use ----
            WB_TI+0: begin `PUSHF({w_ti_count, w_ti_in, w_ti_cb, {12{32'd0}}});
                w_ti_cb <= P_TraverseIntercepts_cb; w_ti_count <= intercept_n; w_ti_in <= 0; st <= WB_TI+3; end
            WB_TI+3: if (w_ti_count == 0) `WD_RV(WB_TI, 1)
                     else begin w_ti_count <= w_ti_count - 1; w_ti_dist <= 32'h7FFFFFFF; w_ti_i <= 0; st <= WB_TI+4; end
            WB_TI+4: if (!slt(w_ti_i, intercept_n)) st <= WB_TI+6;
                     else `MRD(INTERCEPT_BASE + (w_ti_i << 2) + IC_FRAC, WB_TI+5)
            WB_TI+5: begin
                if (slt(mrd, w_ti_dist)) begin w_ti_dist <= mrd; w_ti_in <= INTERCEPT_BASE + (w_ti_i << 2); end
                w_ti_i <= w_ti_i + 1; st <= WB_TI+4;
            end
            WB_TI+6: if (sgt(w_ti_dist, 32'h00010000)) `WD_RV(WB_TI, 1)
                     else case (w_ti_cb)
                32'd1: begin PTR_SlideTraverse_in <= w_ti_in; `CALL(WB_PSL, WB_TI+7) end
                32'd2: begin PTR_AimTraverse_in <= w_ti_in; `CALL(WB_PAI, WB_TI+7) end
                32'd3: begin PTR_ShootTraverse_in <= w_ti_in; `CALL(WB_PSH, WB_TI+7) end
                32'd4: begin PTR_UseTraverse_in <= w_ti_in; `CALL(WB_PU, WB_TI+7) end
                default: `WD_FATAL(8'h76)
            endcase
            WB_TI+7: if (rv0 == 0) st <= WB_TI+1; else `MWR(w_ti_in + IC_FRAC, 32'h7FFFFFFF, WB_TI+3)
            WB_TI+1: `POPF(WB_TI+2)
            WB_TI+2: begin {w_ti_count, w_ti_in, w_ti_cb} <= `FRAME >> 384; st <= `FRAME_RET; end

            // ---- 05 §7.1 P_PathTraverse(x1, y1, x2, y2, flags, trav) ----
            // (only the final P_TraverseIntercepts can re-enter; nothing is read after it)
            WB_PT+0: begin `PUSHF(480'd0);
                validcount <= validcount + 1; intercept_n <= 0;
                w_pt_x1 <= P_PathTraverse_x1 + ((((P_PathTraverse_x1 - bmaporgx) & 32'h007FFFFF) == 0) ? 32'h10000 : 32'd0);
                w_pt_y1 <= P_PathTraverse_y1 + ((((P_PathTraverse_y1 - bmaporgy) & 32'h007FFFFF) == 0) ? 32'h10000 : 32'd0);
                w_pt_x2 <= P_PathTraverse_x2; w_pt_y2 <= P_PathTraverse_y2;
                w_pt_flags <= P_PathTraverse_flags; w_pt_trav <= P_PathTraverse_trav; st <= WB_PT+3;
            end
            WB_PT+3: begin
                trace_x <= w_pt_x1; trace_y <= w_pt_y1; trace_dx <= w_pt_x2 - w_pt_x1; trace_dy <= w_pt_y2 - w_pt_y1;
                w_pt_x1 <= w_pt_x1 - bmaporgx; w_pt_y1 <= w_pt_y1 - bmaporgy; w_pt_x2 <= w_pt_x2 - bmaporgx; w_pt_y2 <= w_pt_y2 - bmaporgy;
                st <= WB_PT+4;
            end
            WB_PT+4: begin w_pt_xt1 <= asr(w_pt_x1, 23); w_pt_yt1 <= asr(w_pt_y1, 23); w_pt_xt2 <= asr(w_pt_x2, 23); w_pt_yt2 <= asr(w_pt_y2, 23); st <= WB_PT+5; end
            WB_PT+5: begin                                          // row guide
                if (sgt(w_pt_xt2, w_pt_xt1)) begin
                    w_pt_mxs <= 1; w_pt_part <= 32'h10000 - (asr(w_pt_x1, 7) & 32'hFFFF);
                    `WD_FDIV(w_pt_y2 - w_pt_y1, fsize(w_pt_x2 - w_pt_x1), WB_PT+6)
                end else if (slt(w_pt_xt2, w_pt_xt1)) begin
                    w_pt_mxs <= 32'hFFFFFFFF; w_pt_part <= asr(w_pt_x1, 7) & 32'hFFFF;
                    `WD_FDIV(w_pt_y2 - w_pt_y1, fsize(w_pt_x2 - w_pt_x1), WB_PT+6)
                end else begin w_pt_mxs <= 0; w_pt_part <= 32'h10000; w_pt_ystep <= 32'h01000000; st <= WB_PT+7; end
            end
            WB_PT+6: begin w_pt_ystep <= rv0; st <= WB_PT+7; end
            WB_PT+7: begin mul_a <= w_pt_part; mul_b <= w_pt_ystep; st <= WB_PT+8; end
            WB_PT+8: begin w_pt_yint <= asr(w_pt_y1, 7) + `FIXMUL;   // column guide
                if (sgt(w_pt_yt2, w_pt_yt1)) begin
                    w_pt_mys <= 1; w_pt_part <= 32'h10000 - (asr(w_pt_y1, 7) & 32'hFFFF);
                    `WD_FDIV(w_pt_x2 - w_pt_x1, fsize(w_pt_y2 - w_pt_y1), WB_PT+9)
                end else if (slt(w_pt_yt2, w_pt_yt1)) begin
                    w_pt_mys <= 32'hFFFFFFFF; w_pt_part <= asr(w_pt_y1, 7) & 32'hFFFF;
                    `WD_FDIV(w_pt_x2 - w_pt_x1, fsize(w_pt_y2 - w_pt_y1), WB_PT+9)
                end else begin w_pt_mys <= 0; w_pt_part <= 32'h10000; w_pt_xstep <= 32'h01000000; st <= WB_PT+10; end
            end
            WB_PT+9: begin w_pt_xstep <= rv0; st <= WB_PT+10; end
            WB_PT+10: begin mul_a <= w_pt_part; mul_b <= w_pt_xstep; st <= WB_PT+11; end
            WB_PT+11: begin w_pt_xint <= asr(w_pt_x1, 7) + `FIXMUL; w_pt_mx <= w_pt_xt1; w_pt_my <= w_pt_yt1; w_pt_count <= 0; st <= WB_PT+12; end
            WB_PT+12: if (w_pt_count == 64) st <= WB_PT+20;
                      else if (w_pt_flags & 1) `WD_BLI(w_pt_mx, w_pt_my, 2, WB_PT+13)
                      else st <= WB_PT+14;
            WB_PT+13: if (rv0 == 0) st <= WB_PT+1; else st <= WB_PT+14;
            WB_PT+14: if (w_pt_flags & 2) `WD_BTI(w_pt_mx, w_pt_my, 6, WB_PT+15) else st <= WB_PT+16;
            WB_PT+15: if (rv0 == 0) st <= WB_PT+1; else st <= WB_PT+16;
            WB_PT+16: if (w_pt_mx == w_pt_xt2 && w_pt_my == w_pt_yt2) st <= WB_PT+20;
                      else begin
                          if (asr(w_pt_yint, 16) == w_pt_my) begin w_pt_yint <= w_pt_yint + w_pt_ystep; w_pt_mx <= w_pt_mx + w_pt_mxs; end
                          else if (asr(w_pt_xint, 16) == w_pt_mx) begin w_pt_xint <= w_pt_xint + w_pt_xstep; w_pt_my <= w_pt_my + w_pt_mys; end
                          w_pt_count <= w_pt_count + 1; st <= WB_PT+12;
                      end
            WB_PT+20: begin P_TraverseIntercepts_cb <= w_pt_trav; `CALL(WB_TI, WB_PT+1) end
            WB_PT+1: `POPF(WB_PT+2)
            WB_PT+2: st <= `FRAME_RET;

// =====================================================================================
// ch05 §3 position check, §4 moving, §5 teleport placement
// =====================================================================================
            // ---- 05 §3.2 PIT_CheckThing(thing) ----
            WB_PCT+0: begin `PUSHF({w_ct_thing, w_ct_tflags, {13{32'd0}}}); w_ct_thing <= PIT_CheckThing_thing;
                            `MRD(PIT_CheckThing_thing + MO_FLAGS, WB_PCT+3) end
            WB_PCT+3: begin w_ct_tflags <= mrd;
                if ((mrd & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE)) == 0) `WD_RV(WB_PCT, 1)
                else `MRD(w_ct_thing + MO_RADIUS, WB_PCT+4)
            end
            WB_PCT+4: begin w_ct_bd <= mrd; `MRD(tmthing + MO_RADIUS, WB_PCT+5) end
            WB_PCT+5: begin w_ct_bd <= w_ct_bd + mrd; `MRD(w_ct_thing + MO_X, WB_PCT+6) end
            WB_PCT+6: if (sge(fsize(mrd - tmx), w_ct_bd)) `WD_RV(WB_PCT, 1) else `MRD(w_ct_thing + MO_Y, WB_PCT+7)
            WB_PCT+7: if (sge(fsize(mrd - tmy), w_ct_bd)) `WD_RV(WB_PCT, 1)
                      else if (w_ct_thing == tmthing) `WD_RV(WB_PCT, 1)
                      else `MRD(tmthing + MO_FLAGS, WB_PCT+8)
            WB_PCT+8: if (mrd & MF_CHARGING) `MRD(tmthing + MO_TYPE, WB_PCT+10)              // charging lost soul
                      else if (mrd & MF_MISSILE) `MRD(tmthing + MO_Z, WB_PCT+20)               // missile
                      else if (w_ct_tflags & MF_PICKUP) begin                                   // pickup
                          if (tmflags & MF_PICKS_UP_ITEMS) begin
                              P_TouchSpecialThing_special <= w_ct_thing; P_TouchSpecialThing_toucher <= tmthing;
                              `CALL(S_P_TOUCHSPECIALTHING, WB_PCT+40)
                          end else st <= WB_PCT+40;
                      end else `WD_RV(WB_PCT, (w_ct_tflags & MF_SOLID) ? 32'd0 : 32'd1)
            WB_PCT+40: `WD_RV(WB_PCT, (w_ct_tflags & MF_SOLID) ? 32'd0 : 32'd1)
            WB_PCT+10: `MINFO(mrd, MI_DAMAGE, WB_PCT+11)
            WB_PCT+11: begin `P_RANDOM_STEP; mul_a <= (`P_RANDOM_NEXT & 8'd7) + 32'd1; mul_b <= mi_q; st <= WB_PCT+12; end
            WB_PCT+12: `WD_DAMAGE(w_ct_thing, tmthing, tmthing, mul_p[31:0], WB_PCT+13)
            WB_PCT+13: `MRD(tmthing + MO_FLAGS, WB_PCT+14)      // tmthing may be another object now: kept
            WB_PCT+14: `MWR(tmthing + MO_FLAGS, mrd & ~MF_CHARGING, WB_PCT+15)
            WB_PCT+15: `MWR(tmthing + MO_MOMX, 32'd0, WB_PCT+16)
            WB_PCT+16: `MWR(tmthing + MO_MOMY, 32'd0, WB_PCT+17)
            WB_PCT+17: `MWR(tmthing + MO_MOMZ, 32'd0, WB_PCT+18)
            WB_PCT+18: `MRD(tmthing + MO_TYPE, WB_PCT+19)
            WB_PCT+19: `MINFO(mrd, MI_FIRST_STATE, WB_PCT+30)
            WB_PCT+30: `WD_SETST(tmthing, mi_q, WB_PCT+31)
            WB_PCT+31: `WD_RV(WB_PCT, 0)
            WB_PCT+20: begin w_ct_tz <= mrd; `MRD(w_ct_thing + MO_Z, WB_PCT+21) end
            WB_PCT+21: begin w_ct_thz <= mrd; `MRD(w_ct_thing + MO_HEIGHT, WB_PCT+22) end
            WB_PCT+22: if (sgt(w_ct_tz, w_ct_thz + mrd)) `WD_RV(WB_PCT, 1) else `MRD(tmthing + MO_HEIGHT, WB_PCT+23)   // overhead
            WB_PCT+23: if (slt(w_ct_tz + mrd, w_ct_thz)) `WD_RV(WB_PCT, 1) else `MRD(tmthing + MO_TARGET, WB_PCT+24)   // underneath
            WB_PCT+24: begin w_ct_src <= mrd; if (mrd != 0) `MRD(mrd + MO_TYPE, WB_PCT+25) else st <= WB_PCT+28; end
            WB_PCT+25: begin w_ct_st <= mrd; `MRD(w_ct_thing + MO_TYPE, WB_PCT+26) end
            WB_PCT+26: if (w_ct_st == mrd || (w_ct_st == MT_HELL_KNIGHT && mrd == MT_BARON) || (w_ct_st == MT_BARON && mrd == MT_HELL_KNIGHT)) begin
                           if (w_ct_thing == w_ct_src) `WD_RV(WB_PCT, 1)
                           else if (mrd != MT_PLAYER) `WD_RV(WB_PCT, 0)
                           else st <= WB_PCT+28;
                       end else st <= WB_PCT+28;
            WB_PCT+28: if (!(w_ct_tflags & MF_SHOOTABLE)) `WD_RV(WB_PCT, (w_ct_tflags & MF_SOLID) ? 32'd0 : 32'd1)
                       else `MRD(tmthing + MO_TYPE, WB_PCT+29)
            WB_PCT+29: `MINFO(mrd, MI_DAMAGE, WB_PCT+32)
            WB_PCT+32: begin `P_RANDOM_STEP; mul_a <= (`P_RANDOM_NEXT & 8'd7) + 32'd1; mul_b <= mi_q; st <= WB_PCT+33; end
            WB_PCT+33: `MRD(tmthing + MO_TARGET, WB_PCT+34)
            WB_PCT+34: `WD_DAMAGE(w_ct_thing, tmthing, mrd, mul_p[31:0], WB_PCT+31)
            WB_PCT+1: `POPF(WB_PCT+2)
            WB_PCT+2: begin {w_ct_thing, w_ct_tflags} <= `FRAME >> 416; st <= `FRAME_RET; end

            // ---- 05 §3.3 PIT_CheckLine(ld), with P_BoxOnLineSide(tmbbox) and the 05 §14.1 overflow ----
            WB_PCL+0: begin `PUSHF(480'd0); w_cl_ld <= PIT_CheckLine_ld; `MRD(PIT_CheckLine_ld + LN_BBOX_L, WB_PCL+3) end
            WB_PCL+3: begin w_cl_l <= mrd; `MRD(w_cl_ld + LN_BBOX_R, WB_PCL+4) end
            WB_PCL+4: begin w_cl_r <= mrd; `MRD(w_cl_ld + LN_BBOX_B, WB_PCL+5) end
            WB_PCL+5: begin w_cl_b <= mrd; `MRD(w_cl_ld + LN_BBOX_T, WB_PCL+6) end
            WB_PCL+6: if (sle(tmbbox[3], w_cl_l) || sge(tmbbox[2], w_cl_r) || sle(tmbbox[0], w_cl_b) || sge(tmbbox[1], mrd)) `WD_RV(WB_PCL, 1)
                      else `MRD(w_cl_ld + LN_SLOPE, WB_PCL+7)
            WB_PCL+7: begin w_cl_slope <= mrd; `MRD(w_cl_ld + LN_V1X, WB_PCL+8) end
            WB_PCL+8: begin w_cl_v1x <= mrd; `MRD(w_cl_ld + LN_V1Y, WB_PCL+9) end
            WB_PCL+9: begin w_cl_v1y <= mrd; `MRD(w_cl_ld + LN_DX, WB_PCL+10) end
            WB_PCL+10: begin w_cl_ldx <= mrd; `MRD(w_cl_ld + LN_DY, WB_PCL+11) end
            WB_PCL+11: begin w_cl_ldy <= mrd; st <= WB_PCL+12; end
            WB_PCL+12: case (w_cl_slope)
                32'd0: begin w_cl_p1 <= sgt(tmbbox[0], w_cl_v1y) ^ msb(w_cl_ldx); w_cl_p2 <= sgt(tmbbox[1], w_cl_v1y) ^ msb(w_cl_ldx); st <= WB_PCL+16; end
                32'd1: begin w_cl_p1 <= slt(tmbbox[3], w_cl_v1x) ^ msb(w_cl_ldy); w_cl_p2 <= slt(tmbbox[2], w_cl_v1x) ^ msb(w_cl_ldy); st <= WB_PCL+16; end
                32'd2: `WD_POLS(tmbbox[2], tmbbox[0], w_cl_ld, WB_PCL+13)      // rising: top left
                32'd3: `WD_POLS(tmbbox[3], tmbbox[0], w_cl_ld, WB_PCL+13)      // falling: top right
                default: begin w_cl_p1 <= 0; w_cl_p2 <= 0; st <= WB_PCL+16; end
            endcase
            WB_PCL+13: begin w_cl_p1 <= rv0;
                if (w_cl_slope == 2) `WD_POLS(tmbbox[3], tmbbox[1], w_cl_ld, WB_PCL+14)   // bottom right
                else `WD_POLS(tmbbox[2], tmbbox[1], w_cl_ld, WB_PCL+14)                 // bottom left
            end
            WB_PCL+14: begin w_cl_p2 <= rv0; st <= WB_PCL+16; end
            WB_PCL+16: if (w_cl_p1 == w_cl_p2) `WD_RV(WB_PCL, 1) else `MRD(w_cl_ld + LN_SIDENUM1, WB_PCL+17)
            WB_PCL+17: if (mrd == 32'hFFFFFFFF) `WD_RV(WB_PCL, 0) else `MRD(tmthing + MO_FLAGS, WB_PCL+18)    // 1.
            WB_PCL+18: if (mrd & MF_MISSILE) st <= WB_PCL+22; else `MRD(w_cl_ld + LN_FLAGS, WB_PCL+19)            // 2.
            WB_PCL+19: if (mrd & 1) `WD_RV(WB_PCL, 0) else begin w_cl_lf <= mrd; `MRD(tmthing + MO_PLAYER, WB_PCL+20) end
            WB_PCL+20: if (mrd == 0 && (w_cl_lf & 2)) `WD_RV(WB_PCL, 0) else st <= WB_PCL+22;
            WB_PCL+22: `WD_LOPEN(w_cl_ld, WB_PCL+23)                                                              // 3.
            WB_PCL+23: begin
                if (slt(opentop, tmceilingz)) begin tmceilingz <= opentop; ceilingline <= w_cl_ld; end
                if (sgt(openbottom, tmfloorz)) tmfloorz <= openbottom;
                if (slt(lowfloor, tmdropoff)) tmdropoff <= lowfloor;
                `MRD(w_cl_ld + LN_SPECIAL, WB_PCL+24)
            end
            WB_PCL+24: if (mrd == 0) `WD_RV(WB_PCL, 1)                                                          // 4.
                       else if (slt(numspechit, 0) || sge(numspechit, 64)) `WD_FATAL(8'h73)                    // TODO(world-rtl) XM capacity
                       else `MWR(SPECHIT_BASE + numspechit, w_cl_ld, WB_PCL+25)
            WB_PCL+25: begin numspechit <= numspechit + 1;
                if (sgt(numspechit + 1, 8)) `MRD(w_cl_ld + LN_INDEX, WB_PCL+26) else `WD_RV(WB_PCL, 1)
            end
            WB_PCL+26: begin                                        // 05 §14.1 (numspechit already counted)
                case (numspechit)
                    32'd9:  tmbbox[0] <= 32'h01C09C98 + (mrd << 6) - (mrd << 1);
                    32'd10: tmbbox[1] <= 32'h01C09C98 + (mrd << 6) - (mrd << 1);
                    32'd11: tmbbox[2] <= 32'h01C09C98 + (mrd << 6) - (mrd << 1);
                    32'd12: tmbbox[3] <= 32'h01C09C98 + (mrd << 6) - (mrd << 1);
                    32'd13: if (in_changesector != 0) crushchange <= 1;
                    32'd14: if (in_changesector != 0) nofit <= 0;
                    default: ;
                endcase
                `WD_RV(WB_PCL, 1)
            end
            WB_PCL+1: `POPF(WB_PCL+2)
            WB_PCL+2: st <= `FRAME_RET;

            // ---- 05 §3.1 P_CheckPosition(mo, x, y) ----
            S_P_CHECKPOSITION: begin `PUSHF({w_cp_xl, w_cp_xh, w_cp_yl, w_cp_yh, w_cp_bx, w_cp_by, {9{32'd0}}});
                tmthing <= P_CheckPosition_mo; tmx <= P_CheckPosition_x; tmy <= P_CheckPosition_y;
                w_cp_mo <= P_CheckPosition_mo; w_cp_x <= P_CheckPosition_x; w_cp_y <= P_CheckPosition_y;
                `MRD(P_CheckPosition_mo + MO_FLAGS, WB_CP+0)
            end
            WB_CP+0: begin tmflags <= mrd; `MRD(w_cp_mo + MO_RADIUS, WB_CP+3) end
            WB_CP+3: begin
                tmbbox[0] <= w_cp_y + mrd; tmbbox[1] <= w_cp_y - mrd; tmbbox[3] <= w_cp_x + mrd; tmbbox[2] <= w_cp_x - mrd;
                `WD_PIS(w_cp_x, w_cp_y, WB_CP+4)
            end
            WB_CP+4: `MRD(rv0 + SS_SECTOR, WB_CP+5)
            WB_CP+5: begin w_cp_sec <= mrd; ceilingline <= 0; `MRD(mrd + SEC_FLOORH, WB_CP+6) end
            WB_CP+6: begin tmfloorz <= mrd; tmdropoff <= mrd; `MRD(w_cp_sec + SEC_CEILH, WB_CP+7) end
            WB_CP+7: begin tmceilingz <= mrd; validcount <= validcount + 1; numspechit <= 0;
                if (tmflags & MF_NO_CLIPPING) `WD_RV(WB_CP, 1)                                  // step 2
                else begin                                                                      // step 3
                    w_cp_xl <= asr(tmbbox[2] - bmaporgx - W_MAXRADIUS, 23); w_cp_xh <= asr(tmbbox[3] - bmaporgx + W_MAXRADIUS, 23);
                    w_cp_yl <= asr(tmbbox[1] - bmaporgy - W_MAXRADIUS, 23); w_cp_yh <= asr(tmbbox[0] - bmaporgy + W_MAXRADIUS, 23);
                    w_cp_bx <= asr(tmbbox[2] - bmaporgx - W_MAXRADIUS, 23); st <= WB_CP+8;
                end
            end
            WB_CP+8: if (sgt(w_cp_bx, w_cp_xh)) st <= WB_CP+12; else begin w_cp_by <= w_cp_yl; st <= WB_CP+9; end
            WB_CP+9: if (sgt(w_cp_by, w_cp_yh)) begin w_cp_bx <= w_cp_bx + 1; st <= WB_CP+8; end
                     else `WD_BTI(w_cp_bx, w_cp_by, 2, WB_CP+10)
            WB_CP+10: if (rv0 == 0) st <= WB_CP+1; else begin w_cp_by <= w_cp_by + 1; st <= WB_CP+9; end
            WB_CP+12: begin                                                                     // step 4 (global tmbbox now)
                w_cp_xl <= asr(tmbbox[2] - bmaporgx, 23); w_cp_xh <= asr(tmbbox[3] - bmaporgx, 23);
                w_cp_yl <= asr(tmbbox[1] - bmaporgy, 23); w_cp_yh <= asr(tmbbox[0] - bmaporgy, 23);
                w_cp_bx <= asr(tmbbox[2] - bmaporgx, 23); st <= WB_CP+13;
            end
            WB_CP+13: if (sgt(w_cp_bx, w_cp_xh)) `WD_RV(WB_CP, 1) else begin w_cp_by <= w_cp_yl; st <= WB_CP+14; end
            WB_CP+14: if (sgt(w_cp_by, w_cp_yh)) begin w_cp_bx <= w_cp_bx + 1; st <= WB_CP+13; end
                      else `WD_BLI(w_cp_bx, w_cp_by, 1, WB_CP+15)
            WB_CP+15: if (rv0 == 0) st <= WB_CP+1; else begin w_cp_by <= w_cp_by + 1; st <= WB_CP+14; end
            WB_CP+1: `POPF(WB_CP+2)
            WB_CP+2: begin {w_cp_xl, w_cp_xh, w_cp_yl, w_cp_yh, w_cp_bx, w_cp_by} <= `FRAME >> 288; st <= `FRAME_RET; end

            // ---- 05 §4 P_TryMove(mo, x, y) ----
            S_P_TRYMOVE: begin `PUSHF({w_tm_mo, w_tm_x, w_tm_y, w_tm_oldx, w_tm_oldy, {10{32'd0}}});
                w_tm_mo <= P_TryMove_mo; w_tm_x <= P_TryMove_x; w_tm_y <= P_TryMove_y; floatok <= 0;          // 4.1 step 1
                `WD_CHKPOS(P_TryMove_mo, P_TryMove_x, P_TryMove_y, WB_TM+0)                            // step 2
            end
            WB_TM+0: if (rv0 == 0) `WD_RV(WB_TM, 0) else `MRD(w_tm_mo + MO_FLAGS, WB_TM+3)
            WB_TM+3: begin w_tm_fl <= mrd; if (mrd & MF_NO_CLIPPING) st <= WB_TM+8; else `MRD(w_tm_mo + MO_HEIGHT, WB_TM+4) end
            WB_TM+4: begin w_tm_h <= mrd; `MRD(w_tm_mo + MO_Z, WB_TM+5) end
            WB_TM+5: if (slt(tmceilingz - tmfloorz, w_tm_h)) `WD_RV(WB_TM, 0)                                  // step 4
                     else begin
                         floatok <= 1;                                                                     // step 5
                         if (!(w_tm_fl & MF_TELEPORTING) && slt(tmceilingz - mrd, w_tm_h)) `WD_RV(WB_TM, 0)     // step 6
                         else if (!(w_tm_fl & MF_TELEPORTING) && sgt(tmfloorz - mrd, W_24F)) `WD_RV(WB_TM, 0) // step 7
                         else if (!(w_tm_fl & (MF_CROSSES_LEDGES | MF_FLOATS)) && sgt(tmfloorz - tmdropoff, W_24F)) `WD_RV(WB_TM, 0)
                         else st <= WB_TM+8;
                     end
            WB_TM+8: `WD_UNSET(w_tm_mo, WB_TM+9)                                                               // 4.2
            WB_TM+9: `MRD(w_tm_mo + MO_X, WB_TM+10)
            WB_TM+10: begin w_tm_oldx <= mrd; `MRD(w_tm_mo + MO_Y, WB_TM+11) end
            WB_TM+11: begin w_tm_oldy <= mrd; `MWR(w_tm_mo + MO_FLOORZ, tmfloorz, WB_TM+12) end
            WB_TM+12: `MWR(w_tm_mo + MO_CEILZ, tmceilingz, WB_TM+13)
            WB_TM+13: `MWR(w_tm_mo + MO_X, w_tm_x, WB_TM+14)
            WB_TM+14: `MWR(w_tm_mo + MO_Y, w_tm_y, WB_TM+15)
            WB_TM+15: `WD_SET(w_tm_mo, WB_TM+16)
            WB_TM+16: `MRD(w_tm_mo + MO_FLAGS, WB_TM+17)
            WB_TM+17: if (mrd & (MF_TELEPORTING | MF_NO_CLIPPING)) `WD_RV(WB_TM, 1) else st <= WB_TM+18;
            WB_TM+18: begin numspechit <= numspechit - 1;                                                   // 4.3
                if (numspechit == 0) `WD_RV(WB_TM, 1)
                else if (slt(numspechit, 0)) `WD_FATAL(8'h74)
                else `MRD(SPECHIT_BASE + numspechit - 1, WB_TM+19)
            end
            WB_TM+19: begin w_tm_ld <= mrd; `MRD(w_tm_mo + MO_X, WB_TM+20) end
            WB_TM+20: begin w_tm_px <= mrd; `MRD(w_tm_mo + MO_Y, WB_TM+21) end
            WB_TM+21: `WD_POLS(w_tm_px, mrd, w_tm_ld, WB_TM+22)
            WB_TM+22: begin w_tm_side <= rv0; `WD_POLS(w_tm_oldx, w_tm_oldy, w_tm_ld, WB_TM+23) end
            WB_TM+23: begin w_tm_oside <= rv0; `MRD(w_tm_ld + LN_SPECIAL, WB_TM+24) end
            WB_TM+24: if (w_tm_side != w_tm_oside && mrd != 0) begin
                          P_CrossSpecialLine_line <= w_tm_ld; P_CrossSpecialLine_side <= w_tm_oside; P_CrossSpecialLine_thing <= w_tm_mo;
                          `CALL(S_P_CROSSSPECIALLINE, WB_TM+18)
                      end else st <= WB_TM+18;
            WB_TM+1: `POPF(WB_TM+2)
            WB_TM+2: begin {w_tm_mo, w_tm_x, w_tm_y, w_tm_oldx, w_tm_oldy} <= `FRAME >> 320; st <= `FRAME_RET; end

            // ---- 05 §5 PIT_StompThing(thing) ----
            WB_PST+0: begin `PUSHF(480'd0); w_sx_th <= PIT_StompThing_thing; `MRD(PIT_StompThing_thing + MO_FLAGS, WB_PST+3) end
            WB_PST+3: if (!(mrd & MF_SHOOTABLE)) `WD_RV(WB_PST, 1) else `MRD(w_sx_th + MO_RADIUS, WB_PST+4)
            WB_PST+4: begin w_sx_bd <= mrd; `MRD(tmthing + MO_RADIUS, WB_PST+5) end
            WB_PST+5: begin w_sx_bd <= w_sx_bd + mrd; `MRD(w_sx_th + MO_X, WB_PST+6) end
            WB_PST+6: if (sge(fsize(mrd - tmx), w_sx_bd)) `WD_RV(WB_PST, 1) else `MRD(w_sx_th + MO_Y, WB_PST+7)
            WB_PST+7: if (sge(fsize(mrd - tmy), w_sx_bd)) `WD_RV(WB_PST, 1)
                      else if (w_sx_th == tmthing) `WD_RV(WB_PST, 1)
                      else `MRD(tmthing + MO_PLAYER, WB_PST+8)
            WB_PST+8: if (mrd == 0 && gamemap != 30) `WD_RV(WB_PST, 0)
                      else `WD_DAMAGE(w_sx_th, tmthing, tmthing, 32'd10000, WB_PST+9)
            WB_PST+9: `WD_RV(WB_PST, 1)
            WB_PST+1: `POPF(WB_PST+2)
            WB_PST+2: st <= `FRAME_RET;

            // ---- 05 §5 P_TeleportMove(mo, x, y) ----
            S_P_TELEPORTMOVE: begin `PUSHF({w_tp_mo, w_tp_x, w_tp_y, w_tp_xl, w_tp_xh, w_tp_yl, w_tp_yh, w_tp_bx, w_tp_by, {6{32'd0}}});
                tmthing <= P_TeleportMove_mo; tmx <= P_TeleportMove_x; tmy <= P_TeleportMove_y;
                w_tp_mo <= P_TeleportMove_mo; w_tp_x <= P_TeleportMove_x; w_tp_y <= P_TeleportMove_y;
                `MRD(P_TeleportMove_mo + MO_FLAGS, WB_TP+0)
            end
            WB_TP+0: begin tmflags <= mrd; `MRD(w_tp_mo + MO_RADIUS, WB_TP+3) end
            WB_TP+3: begin
                tmbbox[0] <= w_tp_y + mrd; tmbbox[1] <= w_tp_y - mrd; tmbbox[3] <= w_tp_x + mrd; tmbbox[2] <= w_tp_x - mrd;
                `WD_PIS(w_tp_x, w_tp_y, WB_TP+4)
            end
            WB_TP+4: `MRD(rv0 + SS_SECTOR, WB_TP+5)
            WB_TP+5: begin w_tp_sec <= mrd; ceilingline <= 0; `MRD(mrd + SEC_FLOORH, WB_TP+6) end
            WB_TP+6: begin tmfloorz <= mrd; tmdropoff <= mrd; `MRD(w_tp_sec + SEC_CEILH, WB_TP+7) end
            WB_TP+7: begin tmceilingz <= mrd; validcount <= validcount + 1; numspechit <= 0;
                w_tp_xl <= asr(tmbbox[2] - bmaporgx - W_MAXRADIUS, 23); w_tp_xh <= asr(tmbbox[3] - bmaporgx + W_MAXRADIUS, 23);
                w_tp_yl <= asr(tmbbox[1] - bmaporgy - W_MAXRADIUS, 23); w_tp_yh <= asr(tmbbox[0] - bmaporgy + W_MAXRADIUS, 23);
                w_tp_bx <= asr(tmbbox[2] - bmaporgx - W_MAXRADIUS, 23); st <= WB_TP+8;
            end
            WB_TP+8: if (sgt(w_tp_bx, w_tp_xh)) st <= WB_TP+12; else begin w_tp_by <= w_tp_yl; st <= WB_TP+9; end
            WB_TP+9: if (sgt(w_tp_by, w_tp_yh)) begin w_tp_bx <= w_tp_bx + 1; st <= WB_TP+8; end
                     else `WD_BTI(w_tp_bx, w_tp_by, 3, WB_TP+10)
            WB_TP+10: if (rv0 == 0) st <= WB_TP+1; else begin w_tp_by <= w_tp_by + 1; st <= WB_TP+9; end
            WB_TP+12: `WD_UNSET(w_tp_mo, WB_TP+13)
            WB_TP+13: `MWR(w_tp_mo + MO_FLOORZ, tmfloorz, WB_TP+14)
            WB_TP+14: `MWR(w_tp_mo + MO_CEILZ, tmceilingz, WB_TP+15)
            WB_TP+15: `MWR(w_tp_mo + MO_X, w_tp_x, WB_TP+16)
            WB_TP+16: `MWR(w_tp_mo + MO_Y, w_tp_y, WB_TP+17)
            WB_TP+17: `WD_SET(w_tp_mo, WB_TP+18)
            WB_TP+18: `WD_RV(WB_TP, 1)
            WB_TP+1: `POPF(WB_TP+2)
            WB_TP+2: begin {w_tp_mo, w_tp_x, w_tp_y, w_tp_xl, w_tp_xh, w_tp_yl, w_tp_yh, w_tp_bx, w_tp_by} <= `FRAME >> 192; st <= `FRAME_RET; end

// =====================================================================================
// ch05 §6 sliding
// =====================================================================================
            // ---- PTR_SlideTraverse(in) ----
            WB_PSL+0: begin `PUSHF(480'd0); w_ps_in <= PTR_SlideTraverse_in; `MRD(PTR_SlideTraverse_in + IC_ISALINE, WB_PSL+3) end
            WB_PSL+3: if (mrd == 0) `WD_FATAL(8'h75) else `MRD(w_ps_in + IC_PTR, WB_PSL+4)
            WB_PSL+4: begin w_ps_li <= mrd; `MRD(mrd + LN_FLAGS, WB_PSL+5) end
            WB_PSL+5: if (!(mrd & 4)) `MRD(slidemo + MO_X, WB_PSL+6) else `WD_LOPEN(w_ps_li, WB_PSL+9)
            WB_PSL+6: begin w_ps_x <= mrd; `MRD(slidemo + MO_Y, WB_PSL+7) end
            WB_PSL+7: `WD_POLS(w_ps_x, mrd, w_ps_li, WB_PSL+8)
            WB_PSL+8: if (rv0 != 0) `WD_RV(WB_PSL, 1) else st <= WB_PSL+20;       // seen from the back: ignored
            WB_PSL+9: `MRD(slidemo + MO_HEIGHT, WB_PSL+10)
            WB_PSL+10: begin w_ps_h <= mrd; if (slt(openrange, mrd)) st <= WB_PSL+20; else `MRD(slidemo + MO_Z, WB_PSL+11) end
            WB_PSL+11: if (slt(opentop - mrd, w_ps_h)) st <= WB_PSL+20;
                       else if (sgt(openbottom - mrd, W_24F)) st <= WB_PSL+20;
                       else `WD_RV(WB_PSL, 1)
            WB_PSL+20: `MRD(w_ps_in + IC_FRAC, WB_PSL+21)                         // isblocking
            WB_PSL+21: begin
                if (slt(mrd, bestslidefrac)) begin bestslidefrac <= mrd; bestslideline <= w_ps_li; end
                `WD_RV(WB_PSL, 0)
            end
            WB_PSL+1: `POPF(WB_PSL+2)
            WB_PSL+2: st <= `FRAME_RET;

            // ---- 05 §6 P_SlideMove(mo), with P_HitSlideLine and stairstep ----
            S_P_SLIDEMOVE: begin `PUSHF({w_sl_mo, w_sl_hit, {13{32'd0}}});
                w_sl_mo <= P_SlideMove_mo; w_sl_hit <= 0; slidemo <= P_SlideMove_mo; st <= WB_SL+0; end
            WB_SL+0: begin w_sl_hit <= w_sl_hit + 1;
                if (w_sl_hit + 1 == 3) st <= WB_SL+50; else `MRD(w_sl_mo + MO_RADIUS, WB_SL+3)
            end
            WB_SL+3: begin w_sl_r <= mrd; `MRD(w_sl_mo + MO_X, WB_SL+4) end
            WB_SL+4: begin w_sl_xx <= mrd; `MRD(w_sl_mo + MO_Y, WB_SL+5) end
            WB_SL+5: begin w_sl_yy <= mrd; `MRD(w_sl_mo + MO_MOMX, WB_SL+6) end
            WB_SL+6: begin w_sl_mx <= mrd; `MRD(w_sl_mo + MO_MOMY, WB_SL+7) end
            WB_SL+7: begin w_sl_my <= mrd;                                         // step 1
                if (sgt(w_sl_mx, 0)) begin w_sl_lx <= w_sl_xx + w_sl_r; w_sl_tx <= w_sl_xx - w_sl_r; end
                else begin w_sl_lx <= w_sl_xx - w_sl_r; w_sl_tx <= w_sl_xx + w_sl_r; end
                if (sgt(mrd, 0)) begin w_sl_ly <= w_sl_yy + w_sl_r; w_sl_ty <= w_sl_yy - w_sl_r; end
                else begin w_sl_ly <= w_sl_yy - w_sl_r; w_sl_ty <= w_sl_yy + w_sl_r; end
                bestslidefrac <= 32'h00010001; st <= WB_SL+8;
            end
            WB_SL+8:  `WD_PT(w_sl_lx, w_sl_ly, w_sl_lx + w_sl_mx, w_sl_ly + w_sl_my, 1, 1, WB_SL+9)
            WB_SL+9:  `WD_PT(w_sl_tx, w_sl_ly, w_sl_tx + w_sl_mx, w_sl_ly + w_sl_my, 1, 1, WB_SL+10)
            WB_SL+10: `WD_PT(w_sl_lx, w_sl_ty, w_sl_lx + w_sl_mx, w_sl_ty + w_sl_my, 1, 1, WB_SL+11)
            WB_SL+11: if (bestslidefrac == 32'h00010001) st <= WB_SL+50;            // step 2
                      else begin                                                      // step 3
                          bestslidefrac <= bestslidefrac - 32'h800;
                          if (sgt(bestslidefrac - 32'h800, 0)) st <= WB_SL+12; else st <= WB_SL+20;
                      end
            WB_SL+12: begin mul_a <= w_sl_mx; mul_b <= bestslidefrac; st <= WB_SL+13; end
            WB_SL+13: begin w_sl_nx <= `FIXMUL; mul_a <= w_sl_my; st <= WB_SL+14; end
            WB_SL+14: begin w_sl_ny <= `FIXMUL; `MRD(w_sl_mo + MO_X, WB_SL+15) end
            WB_SL+15: begin w_sl_px <= mrd + w_sl_nx; `MRD(w_sl_mo + MO_Y, WB_SL+16) end
            WB_SL+16: `WD_TRY(w_sl_mo, w_sl_px, mrd + w_sl_ny, WB_SL+17)
            WB_SL+17: if (rv0 == 0) st <= WB_SL+50; else st <= WB_SL+20;
            WB_SL+20: begin bestslidefrac <= 32'h10000 - (bestslidefrac + 32'h800); st <= WB_SL+21; end   // step 4
            WB_SL+21: if (sgt(bestslidefrac, 32'h10000)) begin bestslidefrac <= 32'h10000; st <= WB_SL+23; end
                      else if (sle(bestslidefrac, 0)) st <= WB_SL+1;
                      else st <= WB_SL+23;
            WB_SL+23: `MRD(w_sl_mo + MO_MOMX, WB_SL+24)                                // step 5
            WB_SL+24: begin mul_a <= mrd; mul_b <= bestslidefrac; `MRD(w_sl_mo + MO_MOMY, WB_SL+25) end
            WB_SL+25: begin tmxmove <= `FIXMUL; mul_a <= mrd; st <= WB_SL+26; end
            WB_SL+26: begin tmymove <= `FIXMUL; `MRD(bestslideline + LN_SLOPE, WB_SL+27) end
            // P_HitSlideLine(bestslideline)
            WB_SL+27: if (mrd == 0) begin tmymove <= 0; st <= WB_SL+40; end
                      else if (mrd == 1) begin tmxmove <= 0; st <= WB_SL+40; end
                      else `MRD(slidemo + MO_X, WB_SL+28)
            WB_SL+28: begin w_hs_x <= mrd; `MRD(slidemo + MO_Y, WB_SL+29) end
            WB_SL+29: `WD_POLS(w_hs_x, mrd, bestslideline, WB_SL+30)
            WB_SL+30: begin w_hs_side <= rv0; `MRD(bestslideline + LN_DX, WB_SL+31) end
            WB_SL+31: begin w_hs_dx <= mrd; `MRD(bestslideline + LN_DY, WB_SL+32) end
            WB_SL+32: begin pa_x1 <= 0; pa_y1 <= 0; pa_x2 <= w_hs_dx; pa_y2 <= mrd; `CALL(S_PTOA, WB_SL+33) end
            WB_SL+33: begin w_hs_la <= rv0 + ((w_hs_side == 1) ? 32'h80000000 : 32'd0);
                pa_x1 <= 0; pa_y1 <= 0; pa_x2 <= tmxmove; pa_y2 <= tmymove; `CALL(S_PTOA, WB_SL+34) end
            WB_SL+34: begin
                w_hs_da <= ((rv0 - w_hs_la) > 32'h80000000) ? (rv0 - w_hs_la + 32'h80000000) : (rv0 - w_hs_la);
                w_hs_len <= aprox_dist(tmxmove, tmymove); st <= WB_SL+35;
            end
            WB_SL+35: `TRIG_COS(w_hs_da >> 19, WB_SL+36)
            WB_SL+36: begin mul_a <= w_hs_len; mul_b <= trig_q; st <= WB_SL+37; end
            WB_SL+37: begin w_hs_nl <= `FIXMUL; `TRIG_COS(w_hs_la >> 19, WB_SL+38) end
            WB_SL+38: begin mul_a <= w_hs_nl; mul_b <= trig_q; st <= WB_SL+39; end
            WB_SL+39: begin tmxmove <= `FIXMUL; `TRIG_SIN(w_hs_la >> 19, WB_SL+41) end
            WB_SL+41: begin mul_b <= trig_q; st <= WB_SL+42; end
            WB_SL+42: begin tmymove <= `FIXMUL; st <= WB_SL+40; end
            WB_SL+40: `MWR(w_sl_mo + MO_MOMX, tmxmove, WB_SL+43)                         // step 6
            WB_SL+43: `MWR(w_sl_mo + MO_MOMY, tmymove, WB_SL+44)
            WB_SL+44: `MRD(w_sl_mo + MO_X, WB_SL+45)
            WB_SL+45: begin w_sl_px <= mrd + tmxmove; `MRD(w_sl_mo + MO_Y, WB_SL+46) end
            WB_SL+46: `WD_TRY(w_sl_mo, w_sl_px, mrd + tmymove, WB_SL+47)
            WB_SL+47: if (rv0 != 0) st <= WB_SL+1; else st <= WB_SL+0;                 // step 7: retry
            // stairstep: y only, then x only
            WB_SL+50: `MRD(w_sl_mo + MO_X, WB_SL+51)
            WB_SL+51: begin w_sl_px <= mrd; `MRD(w_sl_mo + MO_Y, WB_SL+52) end
            WB_SL+52: begin w_sl_py <= mrd; `MRD(w_sl_mo + MO_MOMY, WB_SL+53) end
            WB_SL+53: `WD_TRY(w_sl_mo, w_sl_px, w_sl_py + mrd, WB_SL+54)
            WB_SL+54: if (rv0 != 0) st <= WB_SL+1; else `MRD(w_sl_mo + MO_X, WB_SL+55)
            WB_SL+55: begin w_sl_px <= mrd; `MRD(w_sl_mo + MO_MOMX, WB_SL+56) end
            WB_SL+56: begin w_sl_px <= w_sl_px + mrd; `MRD(w_sl_mo + MO_Y, WB_SL+57) end
            WB_SL+57: `WD_TRY(w_sl_mo, w_sl_px, mrd, WB_SL+1)
            WB_SL+1: `POPF(WB_SL+2)
            WB_SL+2: begin {w_sl_mo, w_sl_hit} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// ch05 §8 aiming, §9 shots, §10 using
// =====================================================================================
            // ---- PTR_AimTraverse(in) ----
            WB_PAI+0: begin `PUSHF(480'd0); w_ai_in <= PTR_AimTraverse_in; `MRD(PTR_AimTraverse_in + IC_ISALINE, WB_PAI+3) end
            WB_PAI+3: if (mrd != 0) `MRD(w_ai_in + IC_PTR, WB_PAI+4) else `MRD(w_ai_in + IC_PTR, WB_PAI+30)
            WB_PAI+4: begin w_ai_li <= mrd; `MRD(mrd + LN_FLAGS, WB_PAI+5) end
            WB_PAI+5: if (!(mrd & 4)) `WD_RV(WB_PAI, 0) else `WD_LOPEN(w_ai_li, WB_PAI+6)
            WB_PAI+6: if (sge(openbottom, opentop)) `WD_RV(WB_PAI, 0) else `MRD(w_ai_in + IC_FRAC, WB_PAI+7)
            WB_PAI+7: begin mul_a <= attackrange; mul_b <= mrd; st <= WB_PAI+8; end
            WB_PAI+8: begin w_ai_dist <= `FIXMUL; `MRD(w_ai_li + LN_FRONTSEC, WB_PAI+9) end
            WB_PAI+9: begin w_ai_f <= mrd; `MRD(w_ai_li + LN_BACKSEC, WB_PAI+10) end
            WB_PAI+10: begin w_ai_b <= mrd; if (mrd == 0) st <= WB_PAI+13; else `MRD(w_ai_f + SEC_FLOORH, WB_PAI+11) end
            WB_PAI+11: begin w_ai_t <= mrd; `MRD(w_ai_b + SEC_FLOORH, WB_PAI+12) end
            WB_PAI+12: if (w_ai_t != mrd) st <= WB_PAI+13; else st <= WB_PAI+15;
            WB_PAI+13: `WD_FDIV(openbottom - shootz, w_ai_dist, WB_PAI+14)
            WB_PAI+14: begin if (sgt(rv0, aim_bottomslope)) aim_bottomslope <= rv0; st <= WB_PAI+15; end
            WB_PAI+15: if (w_ai_b == 0) st <= WB_PAI+18; else `MRD(w_ai_f + SEC_CEILH, WB_PAI+16)
            WB_PAI+16: begin w_ai_t <= mrd; `MRD(w_ai_b + SEC_CEILH, WB_PAI+17) end
            WB_PAI+17: if (w_ai_t != mrd) st <= WB_PAI+18; else st <= WB_PAI+20;
            WB_PAI+18: `WD_FDIV(opentop - shootz, w_ai_dist, WB_PAI+19)
            WB_PAI+19: begin if (slt(rv0, aim_topslope)) aim_topslope <= rv0; st <= WB_PAI+20; end
            WB_PAI+20: `WD_RV(WB_PAI, sle(aim_topslope, aim_bottomslope) ? 32'd0 : 32'd1)
            WB_PAI+30: begin w_ai_th <= mrd; if (mrd == shootthing) `WD_RV(WB_PAI, 1) else `MRD(mrd + MO_FLAGS, WB_PAI+31) end
            WB_PAI+31: if (!(mrd & MF_SHOOTABLE)) `WD_RV(WB_PAI, 1) else `MRD(w_ai_in + IC_FRAC, WB_PAI+32)
            WB_PAI+32: begin mul_a <= attackrange; mul_b <= mrd; st <= WB_PAI+33; end
            WB_PAI+33: begin w_ai_dist <= `FIXMUL; `MRD(w_ai_th + MO_Z, WB_PAI+34) end
            WB_PAI+34: begin w_ai_z <= mrd; `MRD(w_ai_th + MO_HEIGHT, WB_PAI+35) end
            WB_PAI+35: `WD_FDIV(w_ai_z + mrd - shootz, w_ai_dist, WB_PAI+36)
            WB_PAI+36: begin w_ai_tts <= rv0;
                if (slt(rv0, aim_bottomslope)) `WD_RV(WB_PAI, 1) else `WD_FDIV(w_ai_z - shootz, w_ai_dist, WB_PAI+37)
            end
            WB_PAI+37: if (sgt(rv0, aim_topslope)) `WD_RV(WB_PAI, 1)
                       else begin
                           aimslope <= sdiv2((sgt(w_ai_tts, aim_topslope) ? aim_topslope : w_ai_tts) + (slt(rv0, aim_bottomslope) ? aim_bottomslope : rv0));
                           linetarget <= w_ai_th; `WD_RV(WB_PAI, 0)
                       end
            WB_PAI+1: `POPF(WB_PAI+2)
            WB_PAI+2: st <= `FRAME_RET;

            // ---- 05 §8 P_AimLineAttack(t1, angle, distance) -> slope ----
            S_P_AIMLINEATTACK: begin `PUSHF(480'd0);
                w_al_t1 <= P_AimLineAttack_t1; w_al_ang <= P_AimLineAttack_angle >> 19; w_al_dist <= P_AimLineAttack_distance;
                shootthing <= P_AimLineAttack_t1; w_al_mode <= 0; st <= WB_AL+0;
            end
            // shooter origin (shared with P_LineAttack, w_al_mode 1); "no shooter" = height 0 at 0,0,0
            WB_AL+0: if (w_al_t1 == 0) begin w_al_x <= 0; w_al_y <= 0; w_al_z <= 0; w_al_h <= 0; st <= WB_AL+7; end
                     else `MRD(w_al_t1 + MO_X, WB_AL+3)
            WB_AL+3: begin w_al_x <= mrd; `MRD(w_al_t1 + MO_Y, WB_AL+4) end
            WB_AL+4: begin w_al_y <= mrd; `MRD(w_al_t1 + MO_Z, WB_AL+5) end
            WB_AL+5: begin w_al_z <= mrd; `MRD(w_al_t1 + MO_HEIGHT, WB_AL+6) end
            WB_AL+6: begin w_al_h <= mrd; st <= WB_AL+7; end
            WB_AL+7: begin shootz <= w_al_z + asr(w_al_h, 1) + 32'h80000; `TRIG_COS(w_al_ang, WB_AL+8) end
            WB_AL+8: begin mul_a <= asr(w_al_dist, 16); mul_b <= trig_q; `TRIG_SIN(w_al_ang, WB_AL+9) end
            WB_AL+9: begin w_al_x2 <= w_al_x + mul_p[31:0]; mul_b <= trig_q; st <= WB_AL+10; end
            WB_AL+10: begin
                attackrange <= w_al_dist;
                if (w_al_mode == 0) begin
                    aim_topslope <= 32'd40960; aim_bottomslope <= 32'hFFFF6000; linetarget <= 0;
                    `WD_PT(w_al_x, w_al_y, w_al_x2, w_al_y + mul_p[31:0], 3, 2, WB_AL+11)
                end else begin
                    aimslope <= P_LineAttack_slope;
                    `WD_PT(w_al_x, w_al_y, w_al_x2, w_al_y + mul_p[31:0], 3, 3, WB_AL+12)
                end
            end
            WB_AL+11: `WD_RV(WB_AL, (linetarget != 0) ? aimslope : 32'd0)
            WB_AL+12: st <= WB_AL+1;
            WB_AL+1: `POPF(WB_AL+2)
            WB_AL+2: st <= `FRAME_RET;

            // ---- 05 §9 P_LineAttack(t1, angle, distance, slope, damage) ----
            S_P_LINEATTACK: begin `PUSHF(480'd0);
                w_al_t1 <= P_LineAttack_t1; w_al_ang <= P_LineAttack_angle >> 19; w_al_dist <= P_LineAttack_distance;
                shootthing <= P_LineAttack_t1; la_damage <= P_LineAttack_damage; w_al_mode <= 1; st <= WB_AL+0;
            end

            // ---- PTR_ShootTraverse(in) ----
            WB_PSH+0: begin `PUSHF({w_sh_in, w_sh_li, w_sh_th, {12{32'd0}}}); w_sh_in <= PTR_ShootTraverse_in;
                            `MRD(PTR_ShootTraverse_in + IC_ISALINE, WB_PSH+3) end
            WB_PSH+3: if (mrd != 0) `MRD(w_sh_in + IC_PTR, WB_PSH+4) else `MRD(w_sh_in + IC_PTR, WB_PSH+50)
            WB_PSH+4: begin w_sh_li <= mrd; `MRD(mrd + LN_SPECIAL, WB_PSH+5) end
            WB_PSH+5: if (mrd != 0) begin P_ShootSpecialLine_thing <= shootthing; P_ShootSpecialLine_line <= w_sh_li;
                                          `CALL(S_P_SHOOTSPECIALLINE, WB_PSH+6) end
                      else st <= WB_PSH+6;
            WB_PSH+6: `MRD(w_sh_li + LN_FLAGS, WB_PSH+7)
            WB_PSH+7: if (!(mrd & 4)) st <= WB_PSH+30; else `WD_LOPEN(w_sh_li, WB_PSH+8)
            WB_PSH+8: `MRD(w_sh_in + IC_FRAC, WB_PSH+9)
            WB_PSH+9: begin mul_a <= attackrange; mul_b <= mrd; st <= WB_PSH+10; end
            WB_PSH+10: begin w_sh_dist <= `FIXMUL; `MRD(w_sh_li + LN_FRONTSEC, WB_PSH+11) end
            WB_PSH+11: begin w_sh_f <= mrd; `MRD(w_sh_li + LN_BACKSEC, WB_PSH+12) end
            WB_PSH+12: begin w_sh_b <= mrd; if (mrd == 0) st <= WB_PSH+15; else `MRD(w_sh_f + SEC_FLOORH, WB_PSH+13) end
            WB_PSH+13: begin w_sh_t <= mrd; `MRD(w_sh_b + SEC_FLOORH, WB_PSH+14) end
            WB_PSH+14: if (w_sh_t != mrd) st <= WB_PSH+15; else st <= WB_PSH+17;
            WB_PSH+15: `WD_FDIV(openbottom - shootz, w_sh_dist, WB_PSH+16)
            WB_PSH+16: if (sgt(rv0, aimslope)) st <= WB_PSH+30; else st <= WB_PSH+17;
            WB_PSH+17: if (w_sh_b == 0) st <= WB_PSH+20; else `MRD(w_sh_f + SEC_CEILH, WB_PSH+18)
            WB_PSH+18: begin w_sh_t <= mrd; `MRD(w_sh_b + SEC_CEILH, WB_PSH+19) end
            WB_PSH+19: if (w_sh_t != mrd) st <= WB_PSH+20; else st <= WB_PSH+22;
            WB_PSH+20: `WD_FDIV(opentop - shootz, w_sh_dist, WB_PSH+21)
            WB_PSH+21: if (slt(rv0, aimslope)) st <= WB_PSH+30; else st <= WB_PSH+22;
            WB_PSH+22: `WD_RV(WB_PSH, 1)                                                  // flies on
            WB_PSH+30: `WD_FDIV(32'h40000, attackrange, WB_PSH+31)                         // hitline
            WB_PSH+31: begin w_sh_t <= rv0; `MRD(w_sh_in + IC_FRAC, WB_PSH+32) end
            WB_PSH+32: begin w_sh_frac <= mrd - w_sh_t; w_sh_isline <= 1; st <= WB_PSH+70; end
            WB_PSH+35: `MRD(w_sh_li + LN_FRONTSEC, WB_PSH+36)
            WB_PSH+36: begin w_sh_f <= mrd; `MRD(mrd + SEC_CEILPIC, WB_PSH+37) end
            WB_PSH+37: if (mrd == skyflatnum) `MRD(w_sh_f + SEC_CEILH, WB_PSH+38) else st <= WB_PSH+40;
            WB_PSH+38: if (sgt(w_sh_z, mrd)) `WD_RV(WB_PSH, 0) else `MRD(w_sh_li + LN_BACKSEC, WB_PSH+39)   // above the sky
            WB_PSH+39: if (mrd != 0) `MRD(mrd + SEC_CEILPIC, WB_PSH+41) else st <= WB_PSH+40;
            WB_PSH+41: if (mrd == skyflatnum) `WD_RV(WB_PSH, 0) else st <= WB_PSH+40;
            WB_PSH+40: `WD_PUFF(w_sh_x, w_sh_y, w_sh_z, WB_PSH+42)
            WB_PSH+42: `WD_RV(WB_PSH, 0)
            WB_PSH+50: begin w_sh_th <= mrd; if (mrd == shootthing) `WD_RV(WB_PSH, 1) else `MRD(mrd + MO_FLAGS, WB_PSH+51) end
            WB_PSH+51: if (!(mrd & MF_SHOOTABLE)) `WD_RV(WB_PSH, 1) else `MRD(w_sh_in + IC_FRAC, WB_PSH+52)
            WB_PSH+52: begin mul_a <= attackrange; mul_b <= mrd; st <= WB_PSH+53; end
            WB_PSH+53: begin w_sh_dist <= `FIXMUL; `MRD(w_sh_th + MO_Z, WB_PSH+54) end
            WB_PSH+54: begin w_sh_t <= mrd; `MRD(w_sh_th + MO_HEIGHT, WB_PSH+55) end
            WB_PSH+55: `WD_FDIV(w_sh_t + mrd - shootz, w_sh_dist, WB_PSH+56)
            WB_PSH+56: if (slt(rv0, aimslope)) `WD_RV(WB_PSH, 1) else `WD_FDIV(w_sh_t - shootz, w_sh_dist, WB_PSH+57)
            WB_PSH+57: if (sgt(rv0, aimslope)) `WD_RV(WB_PSH, 1) else `WD_FDIV(32'hA0000, attackrange, WB_PSH+58)
            WB_PSH+58: begin w_sh_t <= rv0; `MRD(w_sh_in + IC_FRAC, WB_PSH+59) end
            WB_PSH+59: begin w_sh_frac <= mrd - w_sh_t; w_sh_isline <= 0; st <= WB_PSH+70; end
            WB_PSH+60: `MRD(w_sh_th + MO_FLAGS, WB_PSH+61)
            WB_PSH+61: if (mrd & MF_NO_BLOOD) `WD_PUFF(w_sh_x, w_sh_y, w_sh_z, WB_PSH+62)
                       else begin P_SpawnBlood_x <= w_sh_x; P_SpawnBlood_y <= w_sh_y; P_SpawnBlood_z <= w_sh_z; P_SpawnBlood_damage <= la_damage;
                                  `CALL(S_P_SPAWNBLOOD, WB_PSH+62) end
            WB_PSH+62: if (la_damage != 0) `WD_DAMAGE(w_sh_th, shootthing, shootthing, la_damage, WB_PSH+42) else st <= WB_PSH+42;
            // position at fraction w_sh_frac: x, y, z = shootz + aimslope * (frac * range)
            WB_PSH+70: begin mul_a <= trace_dx; mul_b <= w_sh_frac; st <= WB_PSH+71; end
            WB_PSH+71: begin w_sh_x <= trace_x + `FIXMUL; mul_a <= trace_dy; st <= WB_PSH+72; end
            WB_PSH+72: begin w_sh_y <= trace_y + `FIXMUL; mul_a <= w_sh_frac; mul_b <= attackrange; st <= WB_PSH+73; end
            WB_PSH+73: begin mul_a <= aimslope; mul_b <= `FIXMUL; st <= WB_PSH+74; end
            WB_PSH+74: begin w_sh_z <= shootz + `FIXMUL; st <= w_sh_isline ? WB_PSH+35 : WB_PSH+60; end
            WB_PSH+1: `POPF(WB_PSH+2)
            WB_PSH+2: begin {w_sh_in, w_sh_li, w_sh_th} <= `FRAME >> 384; st <= `FRAME_RET; end

            // ---- PTR_UseTraverse(in) ----
            WB_PU+0: begin `PUSHF(480'd0); `MRD(PTR_UseTraverse_in + IC_PTR, WB_PU+3) end
            WB_PU+3: begin w_us_li <= mrd; `MRD(mrd + LN_SPECIAL, WB_PU+4) end
            WB_PU+4: if (mrd == 0) `WD_LOPEN(w_us_li, WB_PU+5) else `MRD(usething + MO_X, WB_PU+7)
            WB_PU+5: if (sle(openrange, 0)) `WD_SOUND(usething, SFX_NOWAY, WB_PU+6) else `WD_RV(WB_PU, 1)
            WB_PU+6: `WD_RV(WB_PU, 0)
            WB_PU+7: begin w_us_x <= mrd; `MRD(usething + MO_Y, WB_PU+8) end
            WB_PU+8: `WD_POLS(w_us_x, mrd, w_us_li, WB_PU+9)
            WB_PU+9: begin P_UseSpecialLine_thing <= usething; P_UseSpecialLine_line <= w_us_li; P_UseSpecialLine_side <= (rv0 == 1) ? 32'd1 : 32'd0;
                           `CALL(S_P_USESPECIALLINE, WB_PU+6) end
            WB_PU+1: `POPF(WB_PU+2)
            WB_PU+2: st <= `FRAME_RET;

            // ---- 05 §10 P_UseLines(player) ----
            S_P_USELINES: begin `PUSHF(480'd0); `MRD(P_UseLines_player + P_MO, WB_UL+0) end
            WB_UL+0: begin usething <= mrd; `MRD(mrd + MO_ANGLE, WB_UL+3) end
            WB_UL+3: begin w_ul_ang <= mrd >> 19; `MRD(usething + MO_X, WB_UL+4) end
            WB_UL+4: begin w_ul_x <= mrd; `MRD(usething + MO_Y, WB_UL+5) end
            WB_UL+5: begin w_ul_y <= mrd; `TRIG_COS(w_ul_ang, WB_UL+6) end
            WB_UL+6: begin w_ul_x2 <= w_ul_x + (trig_q << 6); `TRIG_SIN(w_ul_ang, WB_UL+7) end
            WB_UL+7: `WD_PT(w_ul_x, w_ul_y, w_ul_x2, w_ul_y + (trig_q << 6), 1, 4, WB_UL+1)
            WB_UL+1: `POPF(WB_UL+2)
            WB_UL+2: st <= `FRAME_RET;

// =====================================================================================
// ch05 §11 blasts, §12 moving floors and ceilings
// =====================================================================================
            // ---- PIT_RadiusAttack(thing) ----
            WB_PRA+0: begin `PUSHF({w_pr_th, w_pr_dist, {13{32'd0}}}); w_pr_th <= PIT_RadiusAttack_thing;
                            `MRD(PIT_RadiusAttack_thing + MO_FLAGS, WB_PRA+3) end
            WB_PRA+3: if (!(mrd & MF_SHOOTABLE)) `WD_RV(WB_PRA, 1) else `MRD(w_pr_th + MO_TYPE, WB_PRA+4)
            WB_PRA+4: if (mrd == MT_CYBERDEMON || mrd == MT_SPIDER_MASTERMIND) `WD_RV(WB_PRA, 1) else `MRD(w_pr_th + MO_X, WB_PRA+5)
            WB_PRA+5: begin w_pr_dx <= mrd; `MRD(bombspot + MO_X, WB_PRA+6) end
            WB_PRA+6: begin w_pr_dx <= fsize(w_pr_dx - mrd); `MRD(w_pr_th + MO_Y, WB_PRA+7) end
            WB_PRA+7: begin w_pr_dy <= mrd; `MRD(bombspot + MO_Y, WB_PRA+8) end
            WB_PRA+8: begin w_pr_dy <= fsize(w_pr_dy - mrd); `MRD(w_pr_th + MO_RADIUS, WB_PRA+9) end
            WB_PRA+9: begin
                w_pr_dist <= slt(asr(smax(w_pr_dx, w_pr_dy) - mrd, 16), 0) ? 32'd0 : asr(smax(w_pr_dx, w_pr_dy) - mrd, 16);
                st <= WB_PRA+10;
            end
            WB_PRA+10: if (sge(w_pr_dist, bombdamage)) `WD_RV(WB_PRA, 1)
                       else begin P_CheckSight_t1 <= w_pr_th; P_CheckSight_t2 <= bombspot; `CALL(S_P_CHECKSIGHT, WB_PRA+11) end
            WB_PRA+11: if (rv0 != 0) `WD_DAMAGE(w_pr_th, bombspot, bombsource, bombdamage - w_pr_dist, WB_PRA+12)
                       else st <= WB_PRA+12;
            WB_PRA+12: `WD_RV(WB_PRA, 1)
            WB_PRA+1: `POPF(WB_PRA+2)
            WB_PRA+2: begin {w_pr_th, w_pr_dist} <= `FRAME >> 416; st <= `FRAME_RET; end

            // ---- 05 §11 P_RadiusAttack(spot, source, damage): rows outer, columns inner ----
            S_P_RADIUSATTACK: begin `PUSHF({w_ra_xl, w_ra_xh, w_ra_yl, w_ra_yh, w_ra_x, w_ra_y, {9{32'd0}}});
                w_ra_spot <= P_RadiusAttack_spot; w_ra_src <= P_RadiusAttack_source; w_ra_dmg <= P_RadiusAttack_damage;
                `MRD(P_RadiusAttack_spot + MO_Y, WB_RA+0)
            end
            WB_RA+0: begin
                w_ra_yh <= asr(mrd + (w_ra_dmg << 16) - bmaporgy, 23); w_ra_yl <= asr(mrd - (w_ra_dmg << 16) - bmaporgy, 23);
                `MRD(w_ra_spot + MO_X, WB_RA+3)
            end
            WB_RA+3: begin
                w_ra_xh <= asr(mrd + (w_ra_dmg << 16) - bmaporgx, 23); w_ra_xl <= asr(mrd - (w_ra_dmg << 16) - bmaporgx, 23);
                bombspot <= w_ra_spot; bombsource <= w_ra_src; bombdamage <= w_ra_dmg; w_ra_y <= w_ra_yl; st <= WB_RA+4;
            end
            WB_RA+4: if (sgt(w_ra_y, w_ra_yh)) st <= WB_RA+1; else begin w_ra_x <= w_ra_xl; st <= WB_RA+5; end
            WB_RA+5: if (sgt(w_ra_x, w_ra_xh)) begin w_ra_y <= w_ra_y + 1; st <= WB_RA+4; end
                     else `WD_BTI(w_ra_x, w_ra_y, 4, WB_RA+6)
            WB_RA+6: begin w_ra_x <= w_ra_x + 1; st <= WB_RA+5; end
            WB_RA+1: `POPF(WB_RA+2)
            WB_RA+2: begin {w_ra_xl, w_ra_xh, w_ra_yl, w_ra_yh, w_ra_x, w_ra_y} <= `FRAME >> 288; st <= `FRAME_RET; end

            // ---- 05 §12 P_ThingHeightClip(thing) steps 1..3 -> fits ----
            S_P_THINGHEIGHTCLIP: begin `PUSHF({w_hc_th, w_hc_onfloor, {13{32'd0}}}); w_hc_th <= P_ThingHeightClip_thing;
                                       `MRD(P_ThingHeightClip_thing + MO_Z, WB_HC+0) end
            WB_HC+0: begin w_hc_z <= mrd; `MRD(w_hc_th + MO_FLOORZ, WB_HC+3) end
            WB_HC+3: begin w_hc_onfloor <= (w_hc_z == mrd); `MRD(w_hc_th + MO_X, WB_HC+4) end
            WB_HC+4: begin w_hc_x <= mrd; `MRD(w_hc_th + MO_Y, WB_HC+5) end
            WB_HC+5: `WD_CHKPOS(w_hc_th, w_hc_x, mrd, WB_HC+6)                     // result ignored
            WB_HC+6: `MWR(w_hc_th + MO_FLOORZ, tmfloorz, WB_HC+7)
            WB_HC+7: `MWR(w_hc_th + MO_CEILZ, tmceilingz, WB_HC+8)
            WB_HC+8: if (w_hc_onfloor != 0) `MWR(w_hc_th + MO_Z, tmfloorz, WB_HC+12) else `MRD(w_hc_th + MO_Z, WB_HC+9)
            WB_HC+9: begin w_hc_z <= mrd; `MRD(w_hc_th + MO_HEIGHT, WB_HC+10) end
            WB_HC+10: begin w_hc_h <= mrd; `MRD(w_hc_th + MO_CEILZ, WB_HC+11) end
            WB_HC+11: if (sgt(w_hc_z + w_hc_h, mrd)) `MWR(w_hc_th + MO_Z, mrd - w_hc_h, WB_HC+12) else st <= WB_HC+12;
            WB_HC+12: `MRD(w_hc_th + MO_CEILZ, WB_HC+13)
            WB_HC+13: begin w_hc_c <= mrd; `MRD(w_hc_th + MO_FLOORZ, WB_HC+14) end
            WB_HC+14: begin w_hc_c <= w_hc_c - mrd; `MRD(w_hc_th + MO_HEIGHT, WB_HC+15) end
            WB_HC+15: `WD_RV(WB_HC, slt(w_hc_c, mrd) ? 32'd0 : 32'd1)
            WB_HC+1: `POPF(WB_HC+2)
            WB_HC+2: begin {w_hc_th, w_hc_onfloor} <= `FRAME >> 416; st <= `FRAME_RET; end

            // ---- 05 §12 PIT_ChangeSector(thing) ----
            WB_PCS+0: begin `PUSHF({w_pc_th, w_pc_mo, {13{32'd0}}}); w_pc_th <= PIT_ChangeSector_thing;
                            P_ThingHeightClip_thing <= PIT_ChangeSector_thing; `CALL(S_P_THINGHEIGHTCLIP, WB_PCS+3) end
            WB_PCS+3: if (rv0 != 0) `WD_RV(WB_PCS, 1) else `MRD(w_pc_th + MO_HEALTH, WB_PCS+4)               // step 3
            WB_PCS+4: if (sle(mrd, 0)) `WD_SETST(w_pc_th, W_S_CRUSHED, WB_PCS+5)                              // step 4
                      else `MRD(w_pc_th + MO_FLAGS, WB_PCS+10)
            WB_PCS+5: `MRD(w_pc_th + MO_FLAGS, WB_PCS+6)
            WB_PCS+6: `MWR(w_pc_th + MO_FLAGS, mrd & ~MF_SOLID, WB_PCS+7)
            WB_PCS+7: `MWR(w_pc_th + MO_HEIGHT, 32'd0, WB_PCS+8)
            WB_PCS+8: `MWR(w_pc_th + MO_RADIUS, 32'd0, WB_PCS+9)
            WB_PCS+9: `WD_RV(WB_PCS, 1)
            WB_PCS+10: if (mrd & MF_DROPPED) `WD_REMOVE(w_pc_th, WB_PCS+9)                                    // step 5
                       else if (!(mrd & MF_SHOOTABLE)) st <= WB_PCS+9;                                      // step 6
                       else begin
                           nofit <= 1;                                                                      // step 7
                           if (crushchange != 0 && leveltime[1:0] == 2'd0) `WD_DAMAGE(w_pc_th, 32'd0, 32'd0, 32'd10, WB_PCS+11)
                           else st <= WB_PCS+9;
                       end
            WB_PCS+11: `MRD(w_pc_th + MO_X, WB_PCS+12)
            WB_PCS+12: begin w_pc_x <= mrd; `MRD(w_pc_th + MO_Y, WB_PCS+13) end
            WB_PCS+13: begin w_pc_y <= mrd; `MRD(w_pc_th + MO_Z, WB_PCS+14) end
            WB_PCS+14: begin w_pc_z <= mrd; `MRD(w_pc_th + MO_HEIGHT, WB_PCS+15) end
            WB_PCS+15: `WD_SPAWN(w_pc_x, w_pc_y, w_pc_z + sdiv2(mrd), MT_BLOOD, WB_PCS+16)
            WB_PCS+16: begin w_pc_mo <= rv0; `P_RANDOM_STEP; w_pc_a <= `P_RANDOM_NEXT; st <= WB_PCS+17; end
            WB_PCS+17: begin `P_RANDOM_STEP; `MWR(w_pc_mo + MO_MOMX, (w_pc_a - `P_RANDOM_NEXT) << 12, WB_PCS+18) end
            WB_PCS+18: begin `P_RANDOM_STEP; w_pc_a <= `P_RANDOM_NEXT; st <= WB_PCS+19; end
            WB_PCS+19: begin `P_RANDOM_STEP; `MWR(w_pc_mo + MO_MOMY, (w_pc_a - `P_RANDOM_NEXT) << 12, WB_PCS+9) end
            WB_PCS+1: `POPF(WB_PCS+2)
            WB_PCS+2: begin {w_pc_th, w_pc_mo} <= `FRAME >> 416; st <= `FRAME_RET; end

            // ---- 05 §12 P_ChangeSector(sector, crunch) -> nofit; columns outer, rows inner ----
            S_P_CHANGESECTOR: begin `PUSHF({w_pcs_saved, w_pcs_x, w_pcs_y, w_pcs_xh, w_pcs_yl, w_pcs_yh, {9{32'd0}}});
                w_pcs_saved <= in_changesector; nofit <= 0; crushchange <= P_ChangeSector_crunch; in_changesector <= 1;
                w_pcs_sec <= P_ChangeSector_sector; `MRD(P_ChangeSector_sector + SEC_BBOX_L, WB_CS+0)
            end
            WB_CS+0: begin w_pcs_x <= mrd; `MRD(w_pcs_sec + SEC_BBOX_R, WB_CS+3) end
            WB_CS+3: begin w_pcs_xh <= mrd; `MRD(w_pcs_sec + SEC_BBOX_B, WB_CS+4) end
            WB_CS+4: begin w_pcs_yl <= mrd; `MRD(w_pcs_sec + SEC_BBOX_T, WB_CS+5) end
            WB_CS+5: begin w_pcs_yh <= mrd; st <= WB_CS+6; end
            WB_CS+6: if (sgt(w_pcs_x, w_pcs_xh)) begin in_changesector <= w_pcs_saved; `WD_RV(WB_CS, nofit) end
                     else begin w_pcs_y <= w_pcs_yl; st <= WB_CS+7; end
            WB_CS+7: if (sgt(w_pcs_y, w_pcs_yh)) begin w_pcs_x <= w_pcs_x + 1; st <= WB_CS+6; end
                     else `WD_BTI(w_pcs_x, w_pcs_y, 5, WB_CS+8)
            WB_CS+8: begin w_pcs_y <= w_pcs_y + 1; st <= WB_CS+7; end
            WB_CS+1: `POPF(WB_CS+2)
            WB_CS+2: begin {w_pcs_saved, w_pcs_x, w_pcs_y, w_pcs_xh, w_pcs_yl, w_pcs_yh} <= `FRAME >> 288; st <= `FRAME_RET; end

// =====================================================================================
// ch05 §13 sight
// =====================================================================================
            // ---- 05 §13.2 P_CrossSubsector(num) -> 0 blocked ----
            WB_CSS+0: begin `PUSHF(480'd0); `MRD(SSECS_BASE + (P_CrossSubsector_num << SSEC_SHIFT) + SS_NUMLINES, WB_CSS+3) end
            WB_CSS+3: begin w_cs_count <= mrd; `MRD(SSECS_BASE + (P_CrossSubsector_num << SSEC_SHIFT) + SS_FIRSTLINE, WB_CSS+4) end
            WB_CSS+4: begin w_cs_seg <= SEGS_BASE + (mrd << SEG_SHIFT); st <= WB_CSS+5; end
            WB_CSS+5: if (w_cs_count == 0) `WD_RV(WB_CSS, 1) else `MRD(w_cs_seg + SG_LINE, WB_CSS+6)
            WB_CSS+6: begin w_cs_line <= mrd; `MRD(mrd + LN_VALID, WB_CSS+7) end
            WB_CSS+7: if (mrd == validcount) st <= WB_CSS+40; else `MWR(w_cs_line + LN_VALID, validcount, WB_CSS+8)
            WB_CSS+8: `MRD(w_cs_line + LN_V1X, WB_CSS+9)
            WB_CSS+9: begin w_cs_v1x <= mrd; `MRD(w_cs_line + LN_V1Y, WB_CSS+10) end
            WB_CSS+10: begin w_cs_v1y <= mrd; `MRD(w_cs_line + LN_V2X, WB_CSS+11) end
            WB_CSS+11: begin w_cs_v2x <= mrd; `MRD(w_cs_line + LN_V2Y, WB_CSS+12) end
            WB_CSS+12: begin w_cs_v2y <= mrd; `WD_DS(w_cs_v1x, w_cs_v1y, strace_x, strace_y, strace_dx, strace_dy, WB_CSS+13) end   // step 1
            WB_CSS+13: begin w_cs_s1 <= rv0; `WD_DS(w_cs_v2x, w_cs_v2y, strace_x, strace_y, strace_dx, strace_dy, WB_CSS+14) end
            WB_CSS+14: if (w_cs_s1 == rv0) st <= WB_CSS+40;
                       else `WD_DS(strace_x, strace_y, w_cs_v1x, w_cs_v1y, w_cs_v2x - w_cs_v1x, w_cs_v2y - w_cs_v1y, WB_CSS+15)
            WB_CSS+15: begin w_cs_s1 <= rv0; `WD_DS(t2x, t2y, w_cs_v1x, w_cs_v1y, w_cs_v2x - w_cs_v1x, w_cs_v2y - w_cs_v1y, WB_CSS+16) end
            WB_CSS+16: if (w_cs_s1 == rv0) st <= WB_CSS+40; else `MRD(w_cs_line + LN_SIDENUM1, WB_CSS+17)
            WB_CSS+17: if (mrd == 32'hFFFFFFFF) `WD_RV(WB_CSS, 0) else `MRD(w_cs_line + LN_FLAGS, WB_CSS+18)     // step 2
            WB_CSS+18: if (!(mrd & 4)) `WD_RV(WB_CSS, 0) else `MRD(w_cs_seg + SG_FRONTSEC, WB_CSS+19)
            WB_CSS+19: begin w_cs_f <= mrd; `MRD(w_cs_seg + SG_BACKSEC, WB_CSS+20) end
            WB_CSS+20: begin w_cs_b <= mrd; `MRD(w_cs_f + SEC_FLOORH, WB_CSS+21) end
            WB_CSS+21: begin w_cs_ff <= mrd; `MRD(w_cs_b + SEC_FLOORH, WB_CSS+22) end
            WB_CSS+22: begin w_cs_bf <= mrd; `MRD(w_cs_f + SEC_CEILH, WB_CSS+23) end
            WB_CSS+23: begin w_cs_fc <= mrd; `MRD(w_cs_b + SEC_CEILH, WB_CSS+24) end
            WB_CSS+24: begin w_cs_bc <= mrd; st <= WB_CSS+25; end
            WB_CSS+25: if (w_cs_ff == w_cs_bf && w_cs_fc == w_cs_bc) st <= WB_CSS+40;                                 // step 3
                       else if (sge(smax(w_cs_ff, w_cs_bf), smin(w_cs_fc, w_cs_bc))) `WD_RV(WB_CSS, 0)                 // step 4
                       else `WD_IVEC(strace_x, strace_y, strace_dx, strace_dy, w_cs_v1x, w_cs_v1y, w_cs_v2x - w_cs_v1x, w_cs_v2y - w_cs_v1y, WB_CSS+26)
            WB_CSS+26: begin w_cs_frac <= rv0;                                                                    // step 5
                if (w_cs_ff != w_cs_bf) `WD_FDIV(smax(w_cs_ff, w_cs_bf) - sightzstart, rv0, WB_CSS+27) else st <= WB_CSS+28;
            end
            WB_CSS+27: begin if (sgt(rv0, s_bottomslope)) s_bottomslope <= rv0; st <= WB_CSS+28; end
            WB_CSS+28: if (w_cs_fc != w_cs_bc) `WD_FDIV(smin(w_cs_fc, w_cs_bc) - sightzstart, w_cs_frac, WB_CSS+29) else st <= WB_CSS+30;
            WB_CSS+29: begin if (slt(rv0, s_topslope)) s_topslope <= rv0; st <= WB_CSS+30; end
            WB_CSS+30: if (sle(s_topslope, s_bottomslope)) `WD_RV(WB_CSS, 0) else st <= WB_CSS+40;
            WB_CSS+40: begin w_cs_seg <= w_cs_seg + (1 << SEG_SHIFT); w_cs_count <= w_cs_count - 1; st <= WB_CSS+5; end
            WB_CSS+1: `POPF(WB_CSS+2)
            WB_CSS+2: st <= `FRAME_RET;

            // ---- 05 §13.2 P_CrossBSPNode(bspnum) (recursive) -> 0 blocked ----
            WB_BSP+0: begin `PUSHF({w_bn_node, w_bn_side, w_bn_lx, w_bn_ly, w_bn_ldx, w_bn_ldy, {9{32'd0}}});
                w_bn_num <= P_CrossBSPNode_bspnum; st <= WB_BSP+3; end
            WB_BSP+3: if (w_bn_num[15]) begin
                          P_CrossSubsector_num <= (w_bn_num == 32'hFFFFFFFF) ? 32'd0 : (w_bn_num & 32'h7FFF);
                          `CALL(WB_CSS, WB_BSP+1)
                      end else begin w_bn_node <= NODES_BASE + (w_bn_num << NODE_SHIFT); `MRD(NODES_BASE + (w_bn_num << NODE_SHIFT) + ND_X, WB_BSP+4) end
            WB_BSP+4: begin w_bn_lx <= mrd; `MRD(w_bn_node + ND_Y, WB_BSP+5) end
            WB_BSP+5: begin w_bn_ly <= mrd; `MRD(w_bn_node + ND_DX, WB_BSP+6) end
            WB_BSP+6: begin w_bn_ldx <= mrd; `MRD(w_bn_node + ND_DY, WB_BSP+7) end
            WB_BSP+7: begin w_bn_ldy <= mrd; `WD_DS(strace_x, strace_y, w_bn_lx, w_bn_ly, w_bn_ldx, mrd, WB_BSP+8) end
            WB_BSP+8: begin w_bn_side <= (rv0 == 2) ? 32'd0 : rv0; `MRD(w_bn_node + ND_CHILD0 + ((rv0 == 2) ? 32'd0 : rv0), WB_BSP+9) end
            WB_BSP+9: begin P_CrossBSPNode_bspnum <= mrd; `CALL(WB_BSP, WB_BSP+10) end
            WB_BSP+10: if (rv0 == 0) `WD_RV(WB_BSP, 0) else `WD_DS(t2x, t2y, w_bn_lx, w_bn_ly, w_bn_ldx, w_bn_ldy, WB_BSP+11)
            WB_BSP+11: if (w_bn_side == rv0) `WD_RV(WB_BSP, 1) else `MRD(w_bn_node + ND_CHILD0 + (w_bn_side ^ 1), WB_BSP+12)
            WB_BSP+12: begin P_CrossBSPNode_bspnum <= mrd; `CALL(WB_BSP, WB_BSP+1) end
            WB_BSP+1: `POPF(WB_BSP+2)
            WB_BSP+2: begin {w_bn_node, w_bn_side, w_bn_lx, w_bn_ly, w_bn_ldx, w_bn_ldy} <= `FRAME >> 288; st <= `FRAME_RET; end

            // ---- 05 §13 P_CheckSight(t1, t2) ----
            S_P_CHECKSIGHT: begin `PUSHF(480'd0); w_si_t1 <= P_CheckSight_t1; w_si_t2 <= P_CheckSight_t2;
                                  `MRD(P_CheckSight_t1 + MO_SUBSEC, WB_SI+0) end
            WB_SI+0: `MRD(mrd + SS_SECTOR, WB_SI+3)
            WB_SI+3: `MRD(mrd + SEC_INDEX, WB_SI+4)
            WB_SI+4: begin w_si_s1 <= mrd; `MRD(w_si_t2 + MO_SUBSEC, WB_SI+5) end
            WB_SI+5: `MRD(mrd + SS_SECTOR, WB_SI+6)
            WB_SI+6: `MRD(mrd + SEC_INDEX, WB_SI+7)
            WB_SI+7: begin mul_a <= w_si_s1; mul_b <= numsectors; w_si_s2 <= mrd; st <= WB_SI+8; end
            WB_SI+8: begin w_si_pnum <= mul_p[31:0] + w_si_s2; st <= WB_SI+9; end
            WB_SI+9: begin P_RejectByte_byteindex <= asr(w_si_pnum, 3); `CALL(S_P_REJECTBYTE, WB_SI+10) end   // 13.1
            WB_SI+10: if (rv0[w_si_pnum[2:0]]) `WD_RV(WB_SI, 0)
                      else begin validcount <= validcount + 1; `MRD(w_si_t1 + MO_HEIGHT, WB_SI+11) end       // 13.2
            WB_SI+11: begin w_si_h <= mrd; `MRD(w_si_t1 + MO_Z, WB_SI+12) end
            WB_SI+12: begin sightzstart <= mrd + w_si_h - asr(w_si_h, 2); `MRD(w_si_t2 + MO_Z, WB_SI+13) end
            WB_SI+13: begin w_si_z2 <= mrd; `MRD(w_si_t2 + MO_HEIGHT, WB_SI+14) end
            WB_SI+14: begin s_topslope <= w_si_z2 + mrd - sightzstart; s_bottomslope <= w_si_z2 - sightzstart; `MRD(w_si_t1 + MO_X, WB_SI+15) end
            WB_SI+15: begin strace_x <= mrd; `MRD(w_si_t1 + MO_Y, WB_SI+16) end
            WB_SI+16: begin strace_y <= mrd; `MRD(w_si_t2 + MO_X, WB_SI+17) end
            WB_SI+17: begin t2x <= mrd; strace_dx <= mrd - strace_x; `MRD(w_si_t2 + MO_Y, WB_SI+18) end
            WB_SI+18: begin t2y <= mrd; strace_dy <= mrd - strace_y; P_CrossBSPNode_bspnum <= numnodes - 1; `CALL(WB_BSP, WB_SI+1) end
            WB_SI+1: `POPF(WB_SI+2)
            WB_SI+2: st <= `FRAME_RET;

// =====================================================================================
// ch04 objects (p_mobj.c)
// =====================================================================================
            // ---- 04 §2 P_SetMobjState(mo, state) -> 0 if removed ----
            S_P_SETMOBJSTATE: begin `PUSHF({w_sms_mo, w_sms_state, w_sms_chain, {12{32'd0}}});
                w_sms_mo <= P_SetMobjState_mo; w_sms_state <= P_SetMobjState_state; w_sms_chain <= 0; st <= WB_SMS+0; end
            WB_SMS+0: if (w_sms_state == 0) `MWR(w_sms_mo + MO_STATE, 32'd0, WB_SMS+10)                     // step 1
                      else if (slt(w_sms_state, 0) || sge(w_sms_state, NUMSTATES)) `WD_FATAL(8'h6F)
                      else if (sgt(w_sms_chain + 1, 100000)) `WD_FATAL(8'h70)
                      else begin w_sms_chain <= w_sms_chain + 1; `STATE(w_sms_state, WB_SMS+3) end
            WB_SMS+3: `MWR(w_sms_mo + MO_STATE, w_sms_state, WB_SMS+4)                                       // step 2
            WB_SMS+4: `MWR(w_sms_mo + MO_TICS, `STT_TICS, WB_SMS+5)
            WB_SMS+5: `MWR(w_sms_mo + MO_SPRITE, `STT_SPRITE, WB_SMS+6)
            WB_SMS+6: `MWR(w_sms_mo + MO_FRAME, `STT_FRAME, WB_SMS+7)
            WB_SMS+7: if (`STT_ACTION != 0) begin P_CallAction_action <= `STT_ACTION; P_CallAction_mo <= w_sms_mo;  // step 3
                                                  `CALL(S_P_CALLACTION, WB_SMS+8) end
                      else st <= WB_SMS+8;
            WB_SMS+8: `STATE(w_sms_state, WB_SMS+9)
            WB_SMS+9: begin w_sms_state <= `STT_NEXT; `MRD(w_sms_mo + MO_TICS, WB_SMS+11) end                // step 4
            WB_SMS+11: if (mrd == 0) st <= WB_SMS+0; else `WD_RV(WB_SMS, 1)
            WB_SMS+10: `WD_REMOVE(w_sms_mo, WB_SMS+12)
            WB_SMS+12: `WD_RV(WB_SMS, 0)
            WB_SMS+1: `POPF(WB_SMS+2)
            WB_SMS+2: begin {w_sms_mo, w_sms_state, w_sms_chain} <= `FRAME >> 384; st <= `FRAME_RET; end

            // ---- 04 §3.1 P_SpawnMobj(x, y, z, type) -> mo ----
            S_P_SPAWNMOBJ: begin `PUSHF({w_spm_mo, w_spm_x, w_spm_y, w_spm_z, w_spm_type, {10{32'd0}}});
                w_spm_x <= P_SpawnMobj_x; w_spm_y <= P_SpawnMobj_y; w_spm_z <= P_SpawnMobj_z; w_spm_type <= P_SpawnMobj_type;
                `CALL(S_THALLOC, WB_SPM+0)
            end
            WB_SPM+0: begin w_spm_mo <= rv0; `MWR(rv0 + TH_KIND, TK_MOBJ, WB_SPM+3) end
            WB_SPM+3: `MWR(w_spm_mo + MO_TYPE, w_spm_type, WB_SPM+4)
            WB_SPM+4: `MWR(w_spm_mo + MO_X, w_spm_x, WB_SPM+5)
            WB_SPM+5: `MWR(w_spm_mo + MO_Y, w_spm_y, WB_SPM+6)
            WB_SPM+6: `MINFO(w_spm_type, MI_RADIUS, WB_SPM+7)                                              // step 1
            WB_SPM+7: `MWR(w_spm_mo + MO_RADIUS, mi_q, WB_SPM+8)
            WB_SPM+8: `MINFO(w_spm_type, MI_HEIGHT, WB_SPM+9)
            WB_SPM+9: `MWR(w_spm_mo + MO_HEIGHT, mi_q, WB_SPM+10)
            WB_SPM+10: `MINFO(w_spm_type, MI_FLAGS, WB_SPM+11)
            WB_SPM+11: `MWR(w_spm_mo + MO_FLAGS, mi_q, WB_SPM+12)
            WB_SPM+12: `MINFO(w_spm_type, MI_HEALTH, WB_SPM+13)
            WB_SPM+13: `MWR(w_spm_mo + MO_HEALTH, mi_q, WB_SPM+14)
            WB_SPM+14: if (gameskill != 4) `MINFO(w_spm_type, MI_REACTION_TIME, WB_SPM+15) else st <= WB_SPM+16;  // step 2
            WB_SPM+15: `MWR(w_spm_mo + MO_REACTION, mi_q, WB_SPM+16)
            WB_SPM+16: begin `P_RANDOM_STEP; `MWR(w_spm_mo + MO_LASTLOOK, `P_RANDOM_NEXT & 8'd3, WB_SPM+17) end  // step 3
            WB_SPM+17: `MINFO(w_spm_type, MI_FIRST_STATE, WB_SPM+18)                                       // step 4
            WB_SPM+18: begin w_spm_st <= mi_q; `STATE(mi_q, WB_SPM+19) end
            WB_SPM+19: `MWR(w_spm_mo + MO_STATE, w_spm_st, WB_SPM+20)
            WB_SPM+20: `MWR(w_spm_mo + MO_TICS, `STT_TICS, WB_SPM+21)
            WB_SPM+21: `MWR(w_spm_mo + MO_SPRITE, `STT_SPRITE, WB_SPM+22)
            WB_SPM+22: `MWR(w_spm_mo + MO_FRAME, `STT_FRAME, WB_SPM+23)
            WB_SPM+23: `WD_SET(w_spm_mo, WB_SPM+24)                                                        // step 5
            WB_SPM+24: `MRD(w_spm_mo + MO_SECTOR, WB_SPM+25)
            WB_SPM+25: begin w_spm_sec <= mrd; `MRD(mrd + SEC_FLOORH, WB_SPM+26) end
            WB_SPM+26: begin w_spm_fz <= mrd; `MWR(w_spm_mo + MO_FLOORZ, mrd, WB_SPM+27) end
            WB_SPM+27: `MRD(w_spm_sec + SEC_CEILH, WB_SPM+28)
            WB_SPM+28: begin w_spm_cz <= mrd; `MWR(w_spm_mo + MO_CEILZ, mrd, WB_SPM+29) end
            WB_SPM+29: if (w_spm_z == W_ONFLOORZ) `MWR(w_spm_mo + MO_Z, w_spm_fz, WB_SPM+31)                    // step 6
                       else if (w_spm_z == W_ONCEILINGZ) `MINFO(w_spm_type, MI_HEIGHT, WB_SPM+30)
                       else `MWR(w_spm_mo + MO_Z, w_spm_z, WB_SPM+31)
            WB_SPM+30: `MWR(w_spm_mo + MO_Z, w_spm_cz - mi_q, WB_SPM+31)
            WB_SPM+31: begin at_th <= w_spm_mo; `CALL(S_ADDTH, WB_SPM+32) end
            WB_SPM+32: `WD_RV(WB_SPM, w_spm_mo)
            WB_SPM+1: `POPF(WB_SPM+2)
            WB_SPM+2: begin {w_spm_mo, w_spm_x, w_spm_y, w_spm_z, w_spm_type} <= `FRAME >> 320; st <= `FRAME_RET; end

            // ---- 04 §3.2 P_RemoveMobj(mo) ----
            S_P_REMOVEMOBJ: begin `PUSHF({w_rm_mo, {14{32'd0}}}); w_rm_mo <= P_RemoveMobj_mo; `MRD(P_RemoveMobj_mo + MO_FLAGS, WB_RM+0) end
            WB_RM+0: begin w_rm_fl <= mrd; `MRD(w_rm_mo + MO_TYPE, WB_RM+3) end
            WB_RM+3: if ((w_rm_fl & MF_PICKUP) && !(w_rm_fl & MF_DROPPED) && mrd != MT_INVULNERABILITY && mrd != MT_PARTIAL_INVISIBILITY) begin
                         w_rm_q <= ITEMQUE_BASE + (iquehead << 3); `MRD(w_rm_mo + MO_SP_X, WB_RM+4)             // step 1
                     end else st <= WB_RM+20;
            WB_RM+4:  `MWR(w_rm_q + ST_X, mrd, WB_RM+5)
            WB_RM+5:  `MRD(w_rm_mo + MO_SP_Y, WB_RM+6)
            WB_RM+6:  `MWR(w_rm_q + ST_Y, mrd, WB_RM+7)
            WB_RM+7:  `MRD(w_rm_mo + MO_SP_ANGLE, WB_RM+8)
            WB_RM+8:  `MWR(w_rm_q + ST_ANGLE, mrd, WB_RM+9)
            WB_RM+9:  `MRD(w_rm_mo + MO_SP_TYPE, WB_RM+10)
            WB_RM+10: `MWR(w_rm_q + ST_TYPE, mrd, WB_RM+11)
            WB_RM+11: `MRD(w_rm_mo + MO_SP_OPTIONS, WB_RM+12)
            WB_RM+12: `MWR(w_rm_q + ST_OPTIONS, mrd, WB_RM+13)
            WB_RM+13: `MWR(w_rm_q + ST_VALID, leveltime, WB_RM+14)
            WB_RM+14: begin
                iquehead <= (iquehead + 1) & 32'd127;
                if (((iquehead + 1) & 32'd127) == iquetail) iquetail <= (iquetail + 1) & 32'd127;      // oldest dropped
                st <= WB_RM+20;
            end
            WB_RM+20: `WD_UNSET(w_rm_mo, WB_RM+21)                                                          // step 2
            WB_RM+21: begin S_StopSound_origin <= w_rm_mo; `CALL(S_S_STOPSOUND, WB_RM+22) end              // step 3
            WB_RM+22: `MWR(w_rm_mo + TH_KIND, TK_REMOVED, WB_RM+1)                                          // step 4
            WB_RM+1: `POPF(WB_RM+2)
            WB_RM+2: begin w_rm_mo <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 04 §6.1 P_ExplodeMissile(mo) ----
            S_P_EXPLODEMISSILE: begin `PUSHF({w_em_mo, {14{32'd0}}}); w_em_mo <= P_ExplodeMissile_mo; `MWR(P_ExplodeMissile_mo + MO_MOMX, 32'd0, WB_EM+0) end
            WB_EM+0: `MWR(w_em_mo + MO_MOMY, 32'd0, WB_EM+3)
            WB_EM+3: `MWR(w_em_mo + MO_MOMZ, 32'd0, WB_EM+4)
            WB_EM+4: `MRD(w_em_mo + MO_TYPE, WB_EM+5)
            WB_EM+5: `MINFO(mrd, MI_DEATH_STATE, WB_EM+6)
            WB_EM+6: `WD_SETST(w_em_mo, mi_q, WB_EM+7)
            WB_EM+7: begin w_sho_mo <= w_em_mo; `CALL(WB_SHO, WB_EM+8) end
            WB_EM+8: `MRD(w_em_mo + MO_FLAGS, WB_EM+9)
            WB_EM+9: `MWR(w_em_mo + MO_FLAGS, mrd & ~MF_MISSILE, WB_EM+10)
            WB_EM+10: `MRD(w_em_mo + MO_TYPE, WB_EM+11)
            WB_EM+11: `MINFO(mrd, MI_DEATH_SOUND, WB_EM+12)
            WB_EM+12: if (mi_q != 0) `WD_SOUND(w_em_mo, mi_q, WB_EM+1) else st <= WB_EM+1;
            WB_EM+1: `POPF(WB_EM+2)
            WB_EM+2: begin w_em_mo <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 04 §6.2 P_CheckMissileSpawn(th) ----
            S_P_CHECKMISSILESPAWN: begin `PUSHF({w_cms_th, {14{32'd0}}}); w_cms_th <= P_CheckMissileSpawn_th;
                                         w_sho_mo <= P_CheckMissileSpawn_th; `CALL(WB_SHO, WB_CMS+0) end
            WB_CMS+0: `MRD(w_cms_th + MO_X, WB_CMS+3)
            WB_CMS+3: begin w_cms_t <= mrd; `MRD(w_cms_th + MO_MOMX, WB_CMS+4) end
            WB_CMS+4: begin w_cms_x <= w_cms_t + asr(mrd, 1); `MWR(w_cms_th + MO_X, w_cms_t + asr(mrd, 1), WB_CMS+5) end
            WB_CMS+5: `MRD(w_cms_th + MO_Y, WB_CMS+6)
            WB_CMS+6: begin w_cms_t <= mrd; `MRD(w_cms_th + MO_MOMY, WB_CMS+7) end
            WB_CMS+7: begin w_cms_y <= w_cms_t + asr(mrd, 1); `MWR(w_cms_th + MO_Y, w_cms_t + asr(mrd, 1), WB_CMS+8) end
            WB_CMS+8: `MRD(w_cms_th + MO_Z, WB_CMS+9)
            WB_CMS+9: begin w_cms_t <= mrd; `MRD(w_cms_th + MO_MOMZ, WB_CMS+10) end
            WB_CMS+10: `MWR(w_cms_th + MO_Z, w_cms_t + asr(mrd, 1), WB_CMS+11)
            WB_CMS+11: `WD_TRY(w_cms_th, w_cms_x, w_cms_y, WB_CMS+12)
            WB_CMS+12: if (rv0 == 0) `WD_EXPLODE(w_cms_th, WB_CMS+1) else st <= WB_CMS+1;
            WB_CMS+1: `POPF(WB_CMS+2)
            WB_CMS+2: begin w_cms_th <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 04 §6.2 P_SpawnMissile(source, dest, type) -> th; dest 0 = unshadowed object at 0,0,0 ----
            S_P_SPAWNMISSILE: begin `PUSHF({w_smi_src, w_smi_dest, w_smi_type, w_smi_th, w_smi_dx, w_smi_dy, w_smi_dz, w_smi_an, w_smi_sp, {6{32'd0}}});
                w_smi_src <= P_SpawnMissile_source; w_smi_dest <= P_SpawnMissile_dest; w_smi_type <= P_SpawnMissile_type;
                `MRD(P_SpawnMissile_source + MO_X, WB_SMI+0)
            end
            WB_SMI+0: begin w_smi_t1 <= mrd; `MRD(w_smi_src + MO_Y, WB_SMI+3) end
            WB_SMI+3: begin w_smi_t2 <= mrd; `MRD(w_smi_src + MO_Z, WB_SMI+4) end
            WB_SMI+4: `WD_SPAWN(w_smi_t1, w_smi_t2, mrd + W_32F, w_smi_type, WB_SMI+5)
            WB_SMI+5: begin w_smi_th <= rv0; `MINFO(w_smi_type, MI_SEE_SOUND, WB_SMI+6) end
            WB_SMI+6: if (mi_q != 0) `WD_SOUND(w_smi_th, mi_q, WB_SMI+7) else st <= WB_SMI+7;
            WB_SMI+7: `MWR(w_smi_th + MO_TARGET, w_smi_src, WB_SMI+8)
            WB_SMI+8: if (w_smi_dest == 0) begin w_smi_dx <= 0; w_smi_dy <= 0; w_smi_dz <= 0; st <= WB_SMI+12; end
                      else `MRD(w_smi_dest + MO_X, WB_SMI+9)
            WB_SMI+9: begin w_smi_dx <= mrd; `MRD(w_smi_dest + MO_Y, WB_SMI+10) end
            WB_SMI+10: begin w_smi_dy <= mrd; `MRD(w_smi_dest + MO_Z, WB_SMI+11) end
            WB_SMI+11: begin w_smi_dz <= mrd; st <= WB_SMI+12; end
            WB_SMI+12: `MRD(w_smi_src + MO_X, WB_SMI+13)
            WB_SMI+13: begin w_smi_t1 <= mrd; `MRD(w_smi_src + MO_Y, WB_SMI+14) end
            WB_SMI+14: begin pa_x1 <= w_smi_t1; pa_y1 <= mrd; pa_x2 <= w_smi_dx; pa_y2 <= w_smi_dy; `CALL(S_PTOA, WB_SMI+15) end
            WB_SMI+15: begin w_smi_an <= rv0; if (w_smi_dest == 0) st <= WB_SMI+19; else `MRD(w_smi_dest + MO_FLAGS, WB_SMI+16) end
            WB_SMI+16: if (mrd & MF_SHADOWED) begin `P_RANDOM_STEP; w_smi_a <= `P_RANDOM_NEXT; st <= WB_SMI+17; end
                       else st <= WB_SMI+19;
            WB_SMI+17: begin `P_RANDOM_STEP; w_smi_an <= w_smi_an + ((w_smi_a - `P_RANDOM_NEXT) << 20); st <= WB_SMI+19; end   // spread 20
            WB_SMI+19: `MWR(w_smi_th + MO_ANGLE, w_smi_an, WB_SMI+20)
            WB_SMI+20: `MINFO(w_smi_type, MI_SPEED, WB_SMI+21)
            WB_SMI+21: begin w_smi_sp <= mi_q; `TRIG_COS(w_smi_an >> 19, WB_SMI+22) end
            WB_SMI+22: begin mul_a <= w_smi_sp; mul_b <= trig_q; `TRIG_SIN(w_smi_an >> 19, WB_SMI+23) end
            WB_SMI+23: begin w_smi_t1 <= `FIXMUL; mul_b <= trig_q; st <= WB_SMI+24; end
            WB_SMI+24: begin w_smi_t2 <= `FIXMUL; `MWR(w_smi_th + MO_MOMX, w_smi_t1, WB_SMI+25) end
            WB_SMI+25: `MWR(w_smi_th + MO_MOMY, w_smi_t2, WB_SMI+26)
            WB_SMI+26: `MRD(w_smi_src + MO_X, WB_SMI+27)
            WB_SMI+27: begin w_smi_t1 <= mrd; `MRD(w_smi_src + MO_Y, WB_SMI+28) end
            WB_SMI+28: begin w_smi_dist <= aprox_dist(w_smi_dx - w_smi_t1, w_smi_dy - mrd);
                if (w_smi_sp == 0) `WD_FATAL(8'h71) else st <= WB_SMI+29;
            end
            WB_SMI+29: `DIVS(sx64(w_smi_dist), w_smi_sp, WB_SMI+30)
            WB_SMI+30: begin w_smi_dist <= slt(div_q[31:0], 1) ? 32'd1 : div_q[31:0]; `MRD(w_smi_src + MO_Z, WB_SMI+31) end
            WB_SMI+31: `DIVS(sx64(w_smi_dz - mrd), w_smi_dist, WB_SMI+32)
            WB_SMI+32: `MWR(w_smi_th + MO_MOMZ, div_q[31:0], WB_SMI+33)
            WB_SMI+33: begin P_CheckMissileSpawn_th <= w_smi_th; `CALL(S_P_CHECKMISSILESPAWN, WB_SMI+34) end
            WB_SMI+34: `WD_RV(WB_SMI, w_smi_th)
            WB_SMI+1: `POPF(WB_SMI+2)
            WB_SMI+2: begin {w_smi_src, w_smi_dest, w_smi_type, w_smi_th, w_smi_dx, w_smi_dy, w_smi_dz, w_smi_an, w_smi_sp} <= `FRAME >> 192; st <= `FRAME_RET; end

            // ---- 04 §6.2 P_SpawnPlayerMissile(source, type) ----
            S_P_SPAWNPLAYERMISSILE: begin `PUSHF({w_spp_src, w_spp_type, w_spp_an, w_spp_slope, w_spp_th, w_spp_sp, {9{32'd0}}});
                w_spp_src <= P_SpawnPlayerMissile_source; w_spp_type <= P_SpawnPlayerMissile_type;
                `MRD(P_SpawnPlayerMissile_source + MO_ANGLE, WB_SPP+0)
            end
            WB_SPP+0: begin w_spp_an <= mrd; `WD_AIM(w_spp_src, mrd, W_1024F, WB_SPP+3) end
            WB_SPP+3: begin w_spp_slope <= rv0;
                if (linetarget == 0) begin w_spp_an <= w_spp_an + 32'h04000000; `WD_AIM(w_spp_src, w_spp_an + 32'h04000000, W_1024F, WB_SPP+4) end
                else st <= WB_SPP+8;
            end
            WB_SPP+4: begin w_spp_slope <= rv0;
                if (linetarget == 0) begin w_spp_an <= w_spp_an - 32'h08000000; `WD_AIM(w_spp_src, w_spp_an - 32'h08000000, W_1024F, WB_SPP+5) end
                else st <= WB_SPP+8;
            end
            WB_SPP+5: begin w_spp_slope <= rv0; if (linetarget == 0) `MRD(w_spp_src + MO_ANGLE, WB_SPP+6) else st <= WB_SPP+8; end
            WB_SPP+6: begin w_spp_an <= mrd; w_spp_slope <= 0; st <= WB_SPP+8; end
            WB_SPP+8: `MRD(w_spp_src + MO_X, WB_SPP+9)
            WB_SPP+9: begin w_spp_t1 <= mrd; `MRD(w_spp_src + MO_Y, WB_SPP+10) end
            WB_SPP+10: begin w_spp_t2 <= mrd; `MRD(w_spp_src + MO_Z, WB_SPP+11) end
            WB_SPP+11: `WD_SPAWN(w_spp_t1, w_spp_t2, mrd + W_32F, w_spp_type, WB_SPP+12)
            WB_SPP+12: begin w_spp_th <= rv0; `MINFO(w_spp_type, MI_SEE_SOUND, WB_SPP+13) end
            WB_SPP+13: if (mi_q != 0) `WD_SOUND(w_spp_th, mi_q, WB_SPP+14) else st <= WB_SPP+14;
            WB_SPP+14: `MWR(w_spp_th + MO_TARGET, w_spp_src, WB_SPP+15)
            WB_SPP+15: `MWR(w_spp_th + MO_ANGLE, w_spp_an, WB_SPP+16)
            WB_SPP+16: `MINFO(w_spp_type, MI_SPEED, WB_SPP+17)
            WB_SPP+17: begin w_spp_sp <= mi_q; `TRIG_COS(w_spp_an >> 19, WB_SPP+18) end
            WB_SPP+18: begin mul_a <= w_spp_sp; mul_b <= trig_q; `TRIG_SIN(w_spp_an >> 19, WB_SPP+19) end
            WB_SPP+19: begin w_spp_t1 <= `FIXMUL; mul_b <= trig_q; st <= WB_SPP+20; end
            WB_SPP+20: begin w_spp_t2 <= `FIXMUL; mul_b <= w_spp_slope; st <= WB_SPP+21; end
            WB_SPP+21: begin w_spp_t3 <= `FIXMUL; `MWR(w_spp_th + MO_MOMX, w_spp_t1, WB_SPP+22) end
            WB_SPP+22: `MWR(w_spp_th + MO_MOMY, w_spp_t2, WB_SPP+23)
            WB_SPP+23: `MWR(w_spp_th + MO_MOMZ, w_spp_t3, WB_SPP+24)
            WB_SPP+24: begin P_CheckMissileSpawn_th <= w_spp_th; `CALL(S_P_CHECKMISSILESPAWN, WB_SPP+1) end
            WB_SPP+1: `POPF(WB_SPP+2)
            WB_SPP+2: begin {w_spp_src, w_spp_type, w_spp_an, w_spp_slope, w_spp_th, w_spp_sp} <= `FRAME >> 288; st <= `FRAME_RET; end

            // ---- 04 §6.3 P_SpawnPuff(x, y, z) ----
            S_P_SPAWNPUFF: begin `PUSHF({w_pf_th, {14{32'd0}}});
                w_pf_x <= P_SpawnPuff_x; w_pf_y <= P_SpawnPuff_y; w_pf_z <= P_SpawnPuff_z; `P_RANDOM_STEP; w_pf_a <= `P_RANDOM_NEXT; st <= WB_PF+0; end
            WB_PF+0: begin `P_RANDOM_STEP; `WD_SPAWN(w_pf_x, w_pf_y, w_pf_z + ((w_pf_a - `P_RANDOM_NEXT) << 10), MT_BULLET_PUFF, WB_PF+3) end
            WB_PF+3: begin w_pf_th <= rv0; `MWR(rv0 + MO_MOMZ, 32'h10000, WB_PF+4) end
            WB_PF+4: begin w_sho_mo <= w_pf_th; `CALL(WB_SHO, WB_PF+5) end
            WB_PF+5: if (attackrange == W_64F) `WD_SETST(w_pf_th, W_S_PUFF3, WB_PF+1) else st <= WB_PF+1;   // fist: no spark
            WB_PF+1: `POPF(WB_PF+2)
            WB_PF+2: begin w_pf_th <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 04 §6.4 P_SpawnBlood(x, y, z, damage) ----
            S_P_SPAWNBLOOD: begin `PUSHF({w_bd_th, w_bd_dmg, {13{32'd0}}});
                w_pf_x <= P_SpawnBlood_x; w_pf_y <= P_SpawnBlood_y; w_pf_z <= P_SpawnBlood_z; w_bd_dmg <= P_SpawnBlood_damage;
                `P_RANDOM_STEP; w_pf_a <= `P_RANDOM_NEXT; st <= WB_BD+0; end
            WB_BD+0: begin `P_RANDOM_STEP; `WD_SPAWN(w_pf_x, w_pf_y, w_pf_z + ((w_pf_a - `P_RANDOM_NEXT) << 10), MT_BLOOD, WB_BD+3) end
            WB_BD+3: begin w_bd_th <= rv0; `MWR(rv0 + MO_MOMZ, 32'h20000, WB_BD+4) end
            WB_BD+4: begin w_sho_mo <= w_bd_th; `CALL(WB_SHO, WB_BD+5) end
            WB_BD+5: if (sle(w_bd_dmg, 12) && sge(w_bd_dmg, 9)) `WD_SETST(w_bd_th, W_S_BLOOD2, WB_BD+1)
                     else if (slt(w_bd_dmg, 9)) `WD_SETST(w_bd_th, W_S_BLOOD3, WB_BD+1)
                     else st <= WB_BD+1;
            WB_BD+1: `POPF(WB_BD+2)
            WB_BD+2: begin {w_bd_th, w_bd_dmg} <= `FRAME >> 416; st <= `FRAME_RET; end

            // ---- 04 §4.1 P_XYMovement(mo) ----
            WB_XY+0: begin `PUSHF({w_xy_mo, w_xy_pl, w_xy_xm, w_xy_ym, {11{32'd0}}}); w_xy_mo <= P_XYMovement_mo; `MRD(P_XYMovement_mo + MO_MOMX, WB_XY+3) end
            WB_XY+3: begin w_xy_mx <= mrd; `MRD(w_xy_mo + MO_MOMY, WB_XY+4) end
            WB_XY+4: if (w_xy_mx == 0 && mrd == 0) `MRD(w_xy_mo + MO_FLAGS, WB_XY+5)                       // end of a charge
                     else `MRD(w_xy_mo + MO_PLAYER, WB_XY+12)
            WB_XY+5: if (mrd & MF_CHARGING) `MWR(w_xy_mo + MO_FLAGS, mrd & ~MF_CHARGING, WB_XY+6) else st <= WB_XY+1;
            WB_XY+6: `MWR(w_xy_mo + MO_MOMX, 32'd0, WB_XY+7)
            WB_XY+7: `MWR(w_xy_mo + MO_MOMY, 32'd0, WB_XY+8)
            WB_XY+8: `MWR(w_xy_mo + MO_MOMZ, 32'd0, WB_XY+9)
            WB_XY+9: `MRD(w_xy_mo + MO_TYPE, WB_XY+10)
            WB_XY+10: `MINFO(mrd, MI_FIRST_STATE, WB_XY+11)
            WB_XY+11: `WD_SETST(w_xy_mo, mi_q, WB_XY+1)
            WB_XY+12: begin w_xy_pl <= mrd;                                                                // limit (stored)
                if (sgt(w_xy_mx, W_MAXMOVE)) begin w_xy_mx <= W_MAXMOVE; `MWR(w_xy_mo + MO_MOMX, W_MAXMOVE, WB_XY+13) end
                else if (slt(w_xy_mx, W_NMAXMOVE)) begin w_xy_mx <= W_NMAXMOVE; `MWR(w_xy_mo + MO_MOMX, W_NMAXMOVE, WB_XY+13) end
                else st <= WB_XY+13;
            end
            WB_XY+13: `MRD(w_xy_mo + MO_MOMY, WB_XY+14)
            WB_XY+14: if (sgt(mrd, W_MAXMOVE)) begin w_xy_ym <= W_MAXMOVE; `MWR(w_xy_mo + MO_MOMY, W_MAXMOVE, WB_XY+15) end
                      else if (slt(mrd, W_NMAXMOVE)) begin w_xy_ym <= W_NMAXMOVE; `MWR(w_xy_mo + MO_MOMY, W_NMAXMOVE, WB_XY+15) end
                      else begin w_xy_ym <= mrd; st <= WB_XY+15; end
            WB_XY+15: begin w_xy_xm <= w_xy_mx; st <= WB_XY+16; end
            WB_XY+16: `MRD(w_xy_mo + MO_X, WB_XY+17)                                                      // do {
            WB_XY+17: begin w_xy_px <= mrd; `MRD(w_xy_mo + MO_Y, WB_XY+18) end
            WB_XY+18: begin
                if (sgt(w_xy_xm, W_15F) || sgt(w_xy_ym, W_15F)) begin                                       // only positive count
                    w_xy_px <= w_xy_px + sdiv2(w_xy_xm); w_xy_py <= mrd + sdiv2(w_xy_ym);
                    w_xy_xm <= asr(w_xy_xm, 1); w_xy_ym <= asr(w_xy_ym, 1);
                end else begin
                    w_xy_px <= w_xy_px + w_xy_xm; w_xy_py <= mrd + w_xy_ym; w_xy_xm <= 0; w_xy_ym <= 0;
                end
                st <= WB_XY+19;
            end
            WB_XY+19: `WD_TRY(w_xy_mo, w_xy_px, w_xy_py, WB_XY+20)
            WB_XY+20: if (rv0 != 0) st <= WB_XY+30; else `MRD(w_xy_mo + MO_PLAYER, WB_XY+21)
            WB_XY+21: if (mrd != 0) begin P_SlideMove_mo <= w_xy_mo; `CALL(S_P_SLIDEMOVE, WB_XY+30) end
                      else `MRD(w_xy_mo + MO_FLAGS, WB_XY+22)
            WB_XY+22: if (mrd & MF_MISSILE) begin
                          if (ceilingline != 0) `MRD(ceilingline + LN_BACKSEC, WB_XY+23) else st <= WB_XY+26;
                      end else `MWR(w_xy_mo + MO_MOMX, 32'd0, WB_XY+25)
            WB_XY+23: if (mrd != 0) `MRD(mrd + SEC_CEILPIC, WB_XY+24) else st <= WB_XY+26;
            WB_XY+24: if (mrd == skyflatnum) `WD_REMOVE(w_xy_mo, WB_XY+1) else st <= WB_XY+26;            // sky wall: vanishes
            WB_XY+25: `MWR(w_xy_mo + MO_MOMY, 32'd0, WB_XY+30)
            WB_XY+26: `WD_EXPLODE(w_xy_mo, WB_XY+30)
            WB_XY+30: if (w_xy_xm != 0 || w_xy_ym != 0) st <= WB_XY+16; else st <= WB_XY+31;                 // } while
            WB_XY+31: if (w_xy_pl != 0) `MRD(w_xy_pl + P_CHEATS, WB_XY+32) else `MRD(w_xy_mo + MO_FLAGS, WB_XY+34)   // slowing down
            WB_XY+32: if (mrd & 4) `MWR(w_xy_mo + MO_MOMX, 32'd0, WB_XY+33) else `MRD(w_xy_mo + MO_FLAGS, WB_XY+34)
            WB_XY+33: `MWR(w_xy_mo + MO_MOMY, 32'd0, WB_XY+1)
            WB_XY+34: begin w_xy_fl <= mrd; if (mrd & (MF_MISSILE | MF_CHARGING)) st <= WB_XY+1; else `MRD(w_xy_mo + MO_Z, WB_XY+35) end
            WB_XY+35: begin w_xy_t <= mrd; `MRD(w_xy_mo + MO_FLOORZ, WB_XY+36) end
            WB_XY+36: begin w_xy_fz <= mrd;
                if (sgt(w_xy_t, mrd)) st <= WB_XY+1;
                else if (w_xy_fl & MF_CORPSE) `MRD(w_xy_mo + MO_MOMX, WB_XY+37)
                else st <= WB_XY+42;
            end
            WB_XY+37: begin w_xy_mx <= mrd; `MRD(w_xy_mo + MO_MOMY, WB_XY+38) end
            WB_XY+38: if (sgt(w_xy_mx, 32'h4000) || slt(w_xy_mx, 32'hFFFFC000) || sgt(mrd, 32'h4000) || slt(mrd, 32'hFFFFC000))
                          `MRD(w_xy_mo + MO_SUBSEC, WB_XY+39)
                      else st <= WB_XY+42;
            WB_XY+39: `MRD(mrd + SS_SECTOR, WB_XY+40)
            WB_XY+40: `MRD(mrd + SEC_FLOORH, WB_XY+41)
            WB_XY+41: if (w_xy_fz != mrd) st <= WB_XY+1; else st <= WB_XY+42;
            WB_XY+42: `MRD(w_xy_mo + MO_MOMX, WB_XY+43)
            WB_XY+43: begin w_xy_mx <= mrd; `MRD(w_xy_mo + MO_MOMY, WB_XY+44) end
            WB_XY+44: begin w_xy_my <= mrd;
                if (sgt(w_xy_mx, W_NSTOP) && slt(w_xy_mx, W_STOP) && sgt(mrd, W_NSTOP) && slt(mrd, W_STOP)) begin
                    if (w_xy_pl == 0) st <= WB_XY+50; else `MRD(w_xy_pl + P_CMD_FWD, WB_XY+45);
                end else st <= WB_XY+55;
            end
            WB_XY+45: if (mrd != 0) st <= WB_XY+55; else `MRD(w_xy_pl + P_CMD_SIDE, WB_XY+46)
            WB_XY+46: if (mrd != 0) st <= WB_XY+55; else `MRD(w_xy_pl + P_MO, WB_XY+47)
            WB_XY+47: begin w_xy_body <= mrd; `MRD(mrd + MO_STATE, WB_XY+48) end
            WB_XY+48: if ((mrd - 32'd150) < 32'd4) `WD_SETST(w_xy_body, W_S_PLAY, WB_XY+50) else st <= WB_XY+50;
            WB_XY+50: `MWR(w_xy_mo + MO_MOMX, 32'd0, WB_XY+51)
            WB_XY+51: `MWR(w_xy_mo + MO_MOMY, 32'd0, WB_XY+1)
            WB_XY+55: begin mul_a <= w_xy_mx; mul_b <= 32'hE800; st <= WB_XY+56; end
            WB_XY+56: `MWR(w_xy_mo + MO_MOMX, `FIXMUL, WB_XY+57)
            WB_XY+57: begin mul_a <= w_xy_my; st <= WB_XY+58; end
            WB_XY+58: `MWR(w_xy_mo + MO_MOMY, `FIXMUL, WB_XY+1)
            WB_XY+1: `POPF(WB_XY+2)
            WB_XY+2: begin {w_xy_mo, w_xy_pl, w_xy_xm, w_xy_ym} <= `FRAME >> 352; st <= `FRAME_RET; end

            // ---- 04 §4.2 P_ZMovement(mo) ----
            WB_ZM+0: begin `PUSHF({w_zm_mo, w_zm_pl, {13{32'd0}}}); w_zm_mo <= P_ZMovement_mo; `MRD(P_ZMovement_mo + MO_PLAYER, WB_ZM+3) end
            WB_ZM+3: begin w_zm_pl <= mrd; `MRD(w_zm_mo + MO_Z, WB_ZM+4) end
            WB_ZM+4: begin w_zm_z <= mrd; `MRD(w_zm_mo + MO_FLOORZ, WB_ZM+5) end
            WB_ZM+5: begin w_zm_fz <= mrd; if (w_zm_pl != 0 && slt(w_zm_z, mrd)) `MRD(w_zm_pl + P_VIEWHEIGHT, WB_ZM+6) else st <= WB_ZM+9; end   // step 1
            WB_ZM+6: begin w_zm_t <= mrd - (w_zm_fz - w_zm_z); `MWR(w_zm_pl + P_VIEWHEIGHT, mrd - (w_zm_fz - w_zm_z), WB_ZM+7) end
            WB_ZM+7: `MWR(w_zm_pl + P_DELTAVH, asr(W_VIEWHEIGHT - w_zm_t, 3), WB_ZM+9)
            WB_ZM+9: `MRD(w_zm_mo + MO_Z, WB_ZM+10)                                                          // step 2
            WB_ZM+10: begin w_zm_z <= mrd; `MRD(w_zm_mo + MO_MOMZ, WB_ZM+11) end
            WB_ZM+11: `MWR(w_zm_mo + MO_Z, w_zm_z + mrd, WB_ZM+12)
            WB_ZM+12: `MRD(w_zm_mo + MO_TARGET, WB_ZM+13)                                                    // step 3
            WB_ZM+13: begin w_zm_tg <= mrd; `MRD(w_zm_mo + MO_FLAGS, WB_ZM+14) end
            WB_ZM+14: if ((mrd & MF_FLOATS) && w_zm_tg != 0 && !(mrd & MF_CHARGING) && !(mrd & MF_ADJUSTING_HEIGHT)) `MRD(w_zm_mo + MO_X, WB_ZM+15)
                      else st <= WB_ZM+30;
            WB_ZM+15: begin w_zm_t <= mrd; `MRD(w_zm_tg + MO_X, WB_ZM+16) end
            WB_ZM+16: begin w_zm_dx <= w_zm_t - mrd; `MRD(w_zm_mo + MO_Y, WB_ZM+17) end
            WB_ZM+17: begin w_zm_t <= mrd; `MRD(w_zm_tg + MO_Y, WB_ZM+18) end
            WB_ZM+18: begin w_zm_dist <= aprox_dist(w_zm_dx, w_zm_t - mrd); `MRD(w_zm_tg + MO_Z, WB_ZM+19) end
            WB_ZM+19: begin w_zm_t <= mrd; `MRD(w_zm_mo + MO_HEIGHT, WB_ZM+20) end                              // own height: kept
            WB_ZM+20: begin w_zm_t <= w_zm_t + asr(mrd, 1); `MRD(w_zm_mo + MO_Z, WB_ZM+21) end
            WB_ZM+21: begin w_zm_delta <= w_zm_t - mrd; w_zm_z <= mrd; st <= WB_ZM+22; end
            WB_ZM+22: if (slt(w_zm_delta, 0) && slt(w_zm_dist, 32'd0 - ((w_zm_delta << 1) + w_zm_delta))) `MWR(w_zm_mo + MO_Z, w_zm_z - W_FLOATSPEED, WB_ZM+30)
                      else if (sgt(w_zm_delta, 0) && slt(w_zm_dist, (w_zm_delta << 1) + w_zm_delta)) `MWR(w_zm_mo + MO_Z, w_zm_z + W_FLOATSPEED, WB_ZM+30)
                      else st <= WB_ZM+30;
            WB_ZM+30: `MRD(w_zm_mo + MO_Z, WB_ZM+31)                                                         // step 4
            WB_ZM+31: begin w_zm_z <= mrd; `MRD(w_zm_mo + MO_FLOORZ, WB_ZM+32) end
            WB_ZM+32: begin w_zm_fz <= mrd;
                if (sle(w_zm_z, mrd)) st <= (is_ultimate != 0) ? WB_ZM+80 : WB_ZM+33;                         // 4.1 Ultimate
                else `MRD(w_zm_mo + MO_FLAGS, WB_ZM+50)
            end
            WB_ZM+33: `MRD(w_zm_mo + MO_MOMZ, WB_ZM+34)                                                      // 4.2
            WB_ZM+34: if (slt(mrd, 0)) begin
                          if (w_zm_pl != 0 && slt(mrd, W_N8F)) `MWR(w_zm_pl + P_DELTAVH, asr(mrd, 3), WB_ZM+35)
                          else st <= WB_ZM+36;
                      end else st <= WB_ZM+37;
            WB_ZM+35: `WD_SOUND(w_zm_mo, SFX_OOF, WB_ZM+36)
            WB_ZM+36: `MWR(w_zm_mo + MO_MOMZ, 32'd0, WB_ZM+37)
            WB_ZM+37: `MWR(w_zm_mo + MO_Z, w_zm_fz, WB_ZM+38)                                                   // 4.3
            WB_ZM+38: st <= (is_ultimate == 0) ? WB_ZM+83 : WB_ZM+39;                                       // 4.4 Doom II 1.9
            WB_ZM+39: `MRD(w_zm_mo + MO_FLAGS, WB_ZM+40)                                                     // 4.5
            WB_ZM+40: if ((mrd & MF_MISSILE) && !(mrd & MF_NO_CLIPPING)) `WD_EXPLODE(w_zm_mo, WB_ZM+1) else st <= WB_ZM+70;
            WB_ZM+50: if (!(mrd & MF_NO_GRAVITY)) `MRD(w_zm_mo + MO_MOMZ, WB_ZM+51) else st <= WB_ZM+70;       // step 5
            WB_ZM+51: if (mrd == 0) `MWR(w_zm_mo + MO_MOMZ, W_N2F, WB_ZM+70) else `MWR(w_zm_mo + MO_MOMZ, mrd - 32'h10000, WB_ZM+70)
            WB_ZM+70: `MRD(w_zm_mo + MO_Z, WB_ZM+71)                                                         // step 6
            WB_ZM+71: begin w_zm_z <= mrd; `MRD(w_zm_mo + MO_HEIGHT, WB_ZM+72) end
            WB_ZM+72: begin w_zm_h <= mrd; `MRD(w_zm_mo + MO_CEILZ, WB_ZM+73) end
            WB_ZM+73: begin w_zm_cz <= mrd; if (sgt(w_zm_z + w_zm_h, mrd)) `MRD(w_zm_mo + MO_MOMZ, WB_ZM+74) else st <= WB_ZM+1; end
            WB_ZM+74: if (sgt(mrd, 0)) `MWR(w_zm_mo + MO_MOMZ, 32'd0, WB_ZM+75) else st <= WB_ZM+75;
            WB_ZM+75: `MWR(w_zm_mo + MO_Z, w_zm_cz - w_zm_h, WB_ZM+86)
            WB_ZM+77: `MRD(w_zm_mo + MO_FLAGS, WB_ZM+78)
            WB_ZM+78: if ((mrd & MF_MISSILE) && !(mrd & MF_NO_CLIPPING)) `WD_EXPLODE(w_zm_mo, WB_ZM+1) else st <= WB_ZM+1;
            // charging_reverse, three copies: 4.1 (-> +33), 4.4 (-> +39), step 6 (-> +77)
            WB_ZM+80: `MRD(w_zm_mo + MO_FLAGS, WB_ZM+81)
            WB_ZM+81: if (mrd & MF_CHARGING) `MRD(w_zm_mo + MO_MOMZ, WB_ZM+82) else st <= WB_ZM+33;
            WB_ZM+82: `MWR(w_zm_mo + MO_MOMZ, 32'd0 - mrd, WB_ZM+33)
            WB_ZM+83: `MRD(w_zm_mo + MO_FLAGS, WB_ZM+84)
            WB_ZM+84: if (mrd & MF_CHARGING) `MRD(w_zm_mo + MO_MOMZ, WB_ZM+85) else st <= WB_ZM+39;
            WB_ZM+85: `MWR(w_zm_mo + MO_MOMZ, 32'd0 - mrd, WB_ZM+39)
            WB_ZM+86: `MRD(w_zm_mo + MO_FLAGS, WB_ZM+87)
            WB_ZM+87: if (mrd & MF_CHARGING) `MRD(w_zm_mo + MO_MOMZ, WB_ZM+88) else st <= WB_ZM+77;
            WB_ZM+88: `MWR(w_zm_mo + MO_MOMZ, 32'd0 - mrd, WB_ZM+77)
            WB_ZM+1: `POPF(WB_ZM+2)
            WB_ZM+2: begin {w_zm_mo, w_zm_pl} <= `FRAME >> 416; st <= `FRAME_RET; end

            // ---- 04 §8.1 P_NightmareRespawn(mobj), steps 5..10 ----
            WB_NR+0: begin `PUSHF({w_nr_mobj, w_nr_x, w_nr_y, w_nr_mo, {11{32'd0}}}); w_nr_mobj <= P_NightmareRespawn_mobj;
                           `MRD(P_NightmareRespawn_mobj + MO_SP_X, WB_NR+3) end
            WB_NR+3: begin w_nr_x <= mrd << 16; `MRD(w_nr_mobj + MO_SP_Y, WB_NR+4) end
            WB_NR+4: begin w_nr_y <= mrd << 16; `WD_CHKPOS(w_nr_mobj, w_nr_x, mrd << 16, WB_NR+5) end          // step 5
            WB_NR+5: if (rv0 == 0) st <= WB_NR+1; else `MRD(w_nr_mobj + MO_X, WB_NR+6)
            WB_NR+6: begin w_nr_t1 <= mrd; `MRD(w_nr_mobj + MO_Y, WB_NR+7) end                               // step 6
            WB_NR+7: begin w_nr_t2 <= mrd; `WD_PIS(w_nr_t1, mrd, WB_NR+8) end
            WB_NR+8: `MRD(rv0 + SS_SECTOR, WB_NR+9)
            WB_NR+9: `MRD(mrd + SEC_FLOORH, WB_NR+10)
            WB_NR+10: `WD_SPAWN(w_nr_t1, w_nr_t2, mrd, MT_TELEPORT_FOG, WB_NR+11)
            WB_NR+11: `WD_SOUND(rv0, SFX_TELEPT, WB_NR+12)
            WB_NR+12: `WD_PIS(w_nr_x, w_nr_y, WB_NR+13)                                                        // step 7
            WB_NR+13: `MRD(rv0 + SS_SECTOR, WB_NR+14)
            WB_NR+14: `MRD(mrd + SEC_FLOORH, WB_NR+15)
            WB_NR+15: `WD_SPAWN(w_nr_x, w_nr_y, mrd, MT_TELEPORT_FOG, WB_NR+16)
            WB_NR+16: `WD_SOUND(rv0, SFX_TELEPT, WB_NR+17)
            WB_NR+17: `MRD(w_nr_mobj + MO_TYPE, WB_NR+18)                                                    // step 8
            WB_NR+18: begin w_nr_type <= mrd; `MINFO(mrd, MI_FLAGS, WB_NR+19) end
            WB_NR+19: `WD_SPAWN(w_nr_x, w_nr_y, (mi_q & MF_HANGS_FROM_CEILING) ? W_ONCEILINGZ : W_ONFLOORZ, w_nr_type, WB_NR+20)
            WB_NR+20: begin w_nr_mo <= rv0; `MRD(w_nr_mobj + MO_SP_X, WB_NR+21) end
            WB_NR+21: `MWR(w_nr_mo + MO_SP_X, mrd, WB_NR+22)
            WB_NR+22: `MRD(w_nr_mobj + MO_SP_Y, WB_NR+23)
            WB_NR+23: `MWR(w_nr_mo + MO_SP_Y, mrd, WB_NR+24)
            WB_NR+24: `MRD(w_nr_mobj + MO_SP_ANGLE, WB_NR+25)
            WB_NR+25: `MWR(w_nr_mo + MO_SP_ANGLE, mrd, WB_NR+26)
            WB_NR+26: `MRD(w_nr_mobj + MO_SP_TYPE, WB_NR+27)
            WB_NR+27: `MWR(w_nr_mo + MO_SP_TYPE, mrd, WB_NR+28)
            WB_NR+28: `MRD(w_nr_mobj + MO_SP_OPTIONS, WB_NR+29)
            WB_NR+29: `MWR(w_nr_mo + MO_SP_OPTIONS, mrd, WB_NR+30)
            WB_NR+30: `MRD(w_nr_mobj + MO_SP_ANGLE, WB_NR+31)
            WB_NR+31: `DIVS(sx64(mrd), 32'd45, WB_NR+32)
            WB_NR+32: `MWR(w_nr_mo + MO_ANGLE, div_q[31:0] << 29, WB_NR+33)
            WB_NR+33: `MRD(w_nr_mobj + MO_SP_OPTIONS, WB_NR+34)
            WB_NR+34: if (mrd & 8) `MRD(w_nr_mo + MO_FLAGS, WB_NR+35) else st <= WB_NR+36;
            WB_NR+35: `MWR(w_nr_mo + MO_FLAGS, mrd | MF_AMBUSH, WB_NR+36)
            WB_NR+36: `MWR(w_nr_mo + MO_REACTION, 32'd18, WB_NR+37)                                         // step 9
            WB_NR+37: `WD_REMOVE(w_nr_mobj, WB_NR+1)                                                         // step 10
            WB_NR+1: `POPF(WB_NR+2)
            WB_NR+2: begin {w_nr_mobj, w_nr_x, w_nr_y, w_nr_mo} <= `FRAME >> 352; st <= `FRAME_RET; end

            // ---- 04 §4 P_MobjThinker(mo) ----
            S_P_MOBJTHINKER: begin `PUSHF({w_mt_mo, {14{32'd0}}}); w_mt_mo <= P_MobjThinker_mo; `MRD(P_MobjThinker_mo + MO_MOMX, WB_MT+0) end
            WB_MT+0: begin w_mt_t <= mrd; `MRD(w_mt_mo + MO_MOMY, WB_MT+3) end
            WB_MT+3: begin w_mt_t <= w_mt_t | mrd; `MRD(w_mt_mo + MO_FLAGS, WB_MT+4) end
            WB_MT+4: if (w_mt_t != 0 || (mrd & MF_CHARGING)) begin P_XYMovement_mo <= w_mt_mo; `CALL(WB_XY, WB_MT+5) end   // step 1
                     else st <= WB_MT+7;
            WB_MT+5: `MRD(w_mt_mo + TH_KIND, WB_MT+6)
            WB_MT+6: if (mrd == TK_REMOVED) st <= WB_MT+1; else st <= WB_MT+7;
            WB_MT+7: `MRD(w_mt_mo + MO_Z, WB_MT+8)                                                            // step 2
            WB_MT+8: begin w_mt_t <= mrd; `MRD(w_mt_mo + MO_FLOORZ, WB_MT+9) end
            WB_MT+9: begin w_mt_t2 <= mrd; `MRD(w_mt_mo + MO_MOMZ, WB_MT+10) end
            WB_MT+10: if (w_mt_t != w_mt_t2 || mrd != 0) begin P_ZMovement_mo <= w_mt_mo; `CALL(WB_ZM, WB_MT+11) end
                      else st <= WB_MT+13;
            WB_MT+11: `MRD(w_mt_mo + TH_KIND, WB_MT+12)
            WB_MT+12: if (mrd == TK_REMOVED) st <= WB_MT+1; else st <= WB_MT+13;
            WB_MT+13: `MRD(w_mt_mo + MO_TICS, WB_MT+14)                                                       // step 3
            WB_MT+14: if (mrd != 32'hFFFFFFFF) begin w_mt_t <= mrd - 1; `MWR(w_mt_mo + MO_TICS, mrd - 1, WB_MT+15) end
                      else `MRD(w_mt_mo + MO_FLAGS, WB_MT+18)
            WB_MT+15: if (w_mt_t == 0) `MRD(w_mt_mo + MO_STATE, WB_MT+16) else st <= WB_MT+1;
            WB_MT+16: `STATE(mrd, WB_MT+17)
            WB_MT+17: `WD_SETST(w_mt_mo, `STT_NEXT, WB_MT+1)
            WB_MT+18: if (!(mrd & MF_COUNTS_AS_KILL) || respawnmonsters == 0) st <= WB_MT+1;               // step 4
                      else `MRD(w_mt_mo + MO_MOVECOUNT, WB_MT+19)
            WB_MT+19: begin w_mt_t <= mrd + 1; `MWR(w_mt_mo + MO_MOVECOUNT, mrd + 1, WB_MT+20) end
            WB_MT+20: if (slt(w_mt_t, 420)) st <= WB_MT+1;
                      else if (leveltime[4:0] != 0) st <= WB_MT+1;
                      else begin
                          `P_RANDOM_STEP;
                          if (`P_RANDOM_NEXT > 8'd4) st <= WB_MT+1;
                          else begin P_NightmareRespawn_mobj <= w_mt_mo; `CALL(WB_NR, WB_MT+1) end
                      end
            WB_MT+1: `POPF(WB_MT+2)
            WB_MT+2: begin w_mt_mo <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 04 §7.1 P_SpawnPlayer(mt) ----
            S_P_SPAWNPLAYER: begin `PUSHF({w_pp_mt, w_pp_pn, w_pp_p, w_pp_mo, {11{32'd0}}}); w_pp_mt <= P_SpawnPlayer_mt;
                                   `MRD(P_SpawnPlayer_mt + ST_TYPE, WB_SP+0) end
            WB_SP+0: if (slt(mrd, 1) || sgt(mrd, 4)) st <= WB_SP+1;
                     else begin w_pp_pn <= mrd - 1; w_pp_p <= PLAYERS_BASE + ((mrd - 1) << 7);
                                `MRD(PLAYERS_BASE + ((mrd - 1) << 7) + P_INGAME, WB_SP+3) end
            WB_SP+3: if (mrd == 0) st <= WB_SP+1; else `MRD(w_pp_p + P_STATE, WB_SP+4)
            WB_SP+4: if (mrd == 2) begin G_PlayerReborn_p <= w_pp_pn; `CALL(S_G_PLAYERREBORN, WB_SP+5) end   // step 1
                     else st <= WB_SP+5;
            WB_SP+5: `MRD(w_pp_mt + ST_X, WB_SP+6)                                                           // step 2
            WB_SP+6: begin w_pp_t <= mrd << 16; `MRD(w_pp_mt + ST_Y, WB_SP+7) end
            WB_SP+7: `WD_SPAWN(w_pp_t, mrd << 16, W_ONFLOORZ, MT_PLAYER, WB_SP+8)
            WB_SP+8: begin w_pp_mo <= rv0; `MRD(rv0 + MO_FLAGS, WB_SP+9) end
            WB_SP+9: `MWR(w_pp_mo + MO_FLAGS, mrd + (w_pp_pn << 26), WB_SP+10)                                 // step 3
            WB_SP+10: `MRD(w_pp_mt + ST_ANGLE, WB_SP+11)                                                     // step 4
            WB_SP+11: `DIVS(sx64(mrd), 32'd45, WB_SP+12)
            WB_SP+12: `MWR(w_pp_mo + MO_ANGLE, div_q[31:0] << 29, WB_SP+13)
            WB_SP+13: `MWR(w_pp_mo + MO_PLAYER, w_pp_p, WB_SP+14)
            WB_SP+14: `MRD(w_pp_p + P_HEALTH, WB_SP+15)
            WB_SP+15: `MWR(w_pp_mo + MO_HEALTH, mrd, WB_SP+16)
            WB_SP+16: `MWR(w_pp_p + P_MO, w_pp_mo, WB_SP+17)                                                   // step 5
            WB_SP+17: `MWR(w_pp_p + P_STATE, 32'd0, WB_SP+18)                                                // step 6
            WB_SP+18: `MWR(w_pp_p + P_REFIRE, 32'd0, WB_SP+19)
            WB_SP+19: `MWR(w_pp_p + P_MESSAGE, 32'd0, WB_SP+20)
            WB_SP+20: `MWR(w_pp_p + P_DAMAGECOUNT, 32'd0, WB_SP+21)
            WB_SP+21: `MWR(w_pp_p + P_BONUSCOUNT, 32'd0, WB_SP+22)
            WB_SP+22: `MWR(w_pp_p + P_EXTRALIGHT, 32'd0, WB_SP+23)
            WB_SP+23: `MWR(w_pp_p + P_FIXEDCMAP, 32'd0, WB_SP+24)
            WB_SP+24: `MWR(w_pp_p + P_VIEWHEIGHT, W_VIEWHEIGHT, WB_SP+25)
            WB_SP+25: begin P_SetupPsprites_player <= w_pp_p; `CALL(S_P_SETUPPSPRITES, WB_SP+26) end         // step 7
            WB_SP+26: begin w_pp_i <= 0; st <= (deathmatch != 0) ? WB_SP+27 : WB_SP+28; end                  // step 8
            WB_SP+27: if (w_pp_i == 6) st <= WB_SP+28; else begin w_pp_i <= w_pp_i + 1; `MWR(w_pp_p + P_CARDS + w_pp_i, 32'd1, WB_SP+27) end
            WB_SP+28: if (w_pp_pn == consoleplayer) `CALL(S_ST_START, WB_SP+29) else st <= WB_SP+1;          // step 9
            WB_SP+29: `CALL(S_HU_START, WB_SP+1)
            WB_SP+1: `POPF(WB_SP+2)
            WB_SP+2: begin {w_pp_mt, w_pp_pn, w_pp_p, w_pp_mo} <= `FRAME >> 352; st <= `FRAME_RET; end

            // ---- 04 §8.2 P_RespawnSpecials ----
            S_P_RESPAWNSPECIALS: begin `PUSHF({w_rs_q, w_rs_x, w_rs_y, w_rs_i, w_rs_mo, {10{32'd0}}});
                if (deathmatch != 2 || iquehead == iquetail) st <= WB_RS+1;
                else begin w_rs_q <= ITEMQUE_BASE + (iquetail << 3); `MRD(ITEMQUE_BASE + (iquetail << 3) + ST_VALID, WB_RS+0) end
            end
            WB_RS+0: if (slt(leveltime - mrd, 1050)) st <= WB_RS+1; else `MRD(w_rs_q + ST_X, WB_RS+3)
            WB_RS+3: begin w_rs_x <= mrd << 16; `MRD(w_rs_q + ST_Y, WB_RS+4) end
            WB_RS+4: begin w_rs_y <= mrd << 16; `WD_PIS(w_rs_x, mrd << 16, WB_RS+5) end                       // step 1
            WB_RS+5: `MRD(rv0 + SS_SECTOR, WB_RS+6)
            WB_RS+6: `MRD(mrd + SEC_FLOORH, WB_RS+7)
            WB_RS+7: `WD_SPAWN(w_rs_x, w_rs_y, mrd, MT_ITEM_FOG, WB_RS+8)
            WB_RS+8: `WD_SOUND(rv0, SFX_ITMBK, WB_RS+9)
            WB_RS+9: `MRD(w_rs_q + ST_TYPE, WB_RS+10)                                                         // step 2
            WB_RS+10: begin w_tf_num <= mrd; `CALL(WB_TF, WB_RS+11) end
            WB_RS+11: if (slt(rv0, 0)) `WD_FATAL(8'h6E) else begin w_rs_i <= rv0; `MINFO(rv0, MI_FLAGS, WB_RS+12) end
            WB_RS+12: `WD_SPAWN(w_rs_x, w_rs_y, (mi_q & MF_HANGS_FROM_CEILING) ? W_ONCEILINGZ : W_ONFLOORZ, w_rs_i, WB_RS+13)   // step 3
            WB_RS+13: begin w_rs_mo <= rv0; `MRD(w_rs_q + ST_X, WB_RS+14) end
            WB_RS+14: `MWR(w_rs_mo + MO_SP_X, mrd, WB_RS+15)
            WB_RS+15: `MRD(w_rs_q + ST_Y, WB_RS+16)
            WB_RS+16: `MWR(w_rs_mo + MO_SP_Y, mrd, WB_RS+17)
            WB_RS+17: `MRD(w_rs_q + ST_ANGLE, WB_RS+18)
            WB_RS+18: `MWR(w_rs_mo + MO_SP_ANGLE, mrd, WB_RS+19)
            WB_RS+19: `MRD(w_rs_q + ST_TYPE, WB_RS+20)
            WB_RS+20: `MWR(w_rs_mo + MO_SP_TYPE, mrd, WB_RS+21)
            WB_RS+21: `MRD(w_rs_q + ST_OPTIONS, WB_RS+22)
            WB_RS+22: `MWR(w_rs_mo + MO_SP_OPTIONS, mrd, WB_RS+23)
            WB_RS+23: `MRD(w_rs_q + ST_ANGLE, WB_RS+24)
            WB_RS+24: `DIVS(sx64(mrd), 32'd45, WB_RS+25)
            WB_RS+25: `MWR(w_rs_mo + MO_ANGLE, div_q[31:0] << 29, WB_RS+26)
            WB_RS+26: begin iquetail <= (iquetail + 1) & 32'd127; st <= WB_RS+1; end                       // step 4
            WB_RS+1: `POPF(WB_RS+2)
            WB_RS+2: begin {w_rs_q, w_rs_x, w_rs_y, w_rs_i, w_rs_mo} <= `FRAME >> 320; st <= `FRAME_RET; end

// =====================================================================================
// p_tick.c
// =====================================================================================
            // ---- 04 §1.1 P_RunThinkers: removed slots are unlinked when the run reaches them ----
            S_P_RUNTHINKERS: begin `PUSHF({w_rt_th, {14{32'd0}}}); `MRD(THCAP + TH_NEXT, WB_RT+0) end
            WB_RT+0: begin w_rt_th <= mrd; st <= WB_RT+3; end
            WB_RT+3: if (w_rt_th == THCAP) st <= WB_RT+1; else `MRD(w_rt_th + TH_KIND, WB_RT+4)
            WB_RT+4: if (mrd == TK_REMOVED) `MRD(w_rt_th + TH_NEXT, WB_RT+5)
                     else if (mrd == TK_MOBJ) begin P_MobjThinker_mo <= w_rt_th; `CALL(S_P_MOBJTHINKER, WB_RT+9) end
                     else if (mrd != TK_FREE) begin T_RunMover_th <= w_rt_th; `CALL(S_T_RUNMOVER, WB_RT+9) end
                     else st <= WB_RT+9;
            WB_RT+5: begin w_rt_n <= mrd; `MRD(w_rt_th + TH_PREV, WB_RT+6) end
            WB_RT+6: begin w_rt_p <= mrd; `MWR(w_rt_n + TH_PREV, mrd, WB_RT+7) end
            WB_RT+7: `MWR(w_rt_p + TH_NEXT, w_rt_n, WB_RT+8)
            WB_RT+8: `MWR(w_rt_th + TH_KIND, TK_FREE, WB_RT+9)
            WB_RT+9: `MRD(w_rt_th + TH_NEXT, WB_RT+0)                     // read after the turn
            WB_RT+1: `POPF(WB_RT+2)
            WB_RT+2: begin w_rt_th <= `FRAME >> 448; st <= `FRAME_RET; end

            // ---- 01 §3.1 "the level" P_Ticker ----
            S_P_TICKER: begin `PUSHF({w_tk_i, {14{32'd0}}});
                if (paused != 0) st <= WB_TK+1;                                                             // step 1
                else if (netgame == 0 && menuactive != 0 && demoplayback == 0)                              // step 2
                    `MRD(PLAYERS_BASE + (consoleplayer << 7) + P_VIEWZ, WB_TK+0)
                else begin w_tk_i <= 0; st <= WB_TK+3; end
            end
            WB_TK+0: if (mrd != 1) st <= WB_TK+1; else begin w_tk_i <= 0; st <= WB_TK+3; end
            WB_TK+3: if (w_tk_i == 4) `CALL(S_P_RUNTHINKERS, WB_TK+6)                                          // step 4
                     else `MRD(PLAYERS_BASE + (w_tk_i << 7) + P_INGAME, WB_TK+4)                               // step 3
            WB_TK+4: if (mrd != 0) begin P_PlayerThink_player <= PLAYERS_BASE + (w_tk_i << 7); `CALL(S_P_PLAYERTHINK, WB_TK+5) end
                     else st <= WB_TK+5;
            WB_TK+5: begin w_tk_i <= w_tk_i + 1; st <= WB_TK+3; end
            WB_TK+6: `CALL(S_P_UPDATESPECIALS, WB_TK+7)                                                      // step 5
            WB_TK+7: `CALL(S_P_RESPAWNSPECIALS, WB_TK+8)                                                     // step 6
            WB_TK+8: begin leveltime <= leveltime + 1; st <= WB_TK+1; end                                   // step 7
            WB_TK+1: `POPF(WB_TK+2)
            WB_TK+2: begin w_tk_i <= `FRAME >> 448; st <= `FRAME_RET; end

// =====================================================================================
// p_setup.c (ch 03 §3 steps 4..10, ch 04 §5)
// =====================================================================================
            // ---- 04 §5.2 P_SpawnMapThing(mt) ----
            S_P_SPAWNMAPTHING: begin `PUSHF({w_smt_mt, w_smt_type, w_smt_opt, w_smt_i, w_smt_mobj, w_smt_fl, w_smt_dst, w_smt_mode, {7{32'd0}}});
                w_smt_mt <= P_SpawnMapThing_mt; `MRD(P_SpawnMapThing_mt + ST_TYPE, WB_SMT+0) end
            WB_SMT+0: begin w_smt_type <= mrd; `MRD(w_smt_mt + ST_OPTIONS, WB_SMT+3) end
            WB_SMT+3: begin w_smt_opt <= mrd;
                if (w_smt_type == 11) begin                                                                   // 1. deathmatch start
                    if (slt(numdmstarts, 10)) begin w_smt_dst <= DMSTARTS_BASE + (numdmstarts << 3); w_smt_mode <= 0; st <= WB_SMT+60; end
                    else st <= WB_SMT+1;
                end else if (sle(w_smt_type, 0)) st <= WB_SMT+1;                                              // 2.
                else if (sle(w_smt_type, 4)) begin w_smt_dst <= PSTARTS_BASE + ((w_smt_type - 1) << 3); w_smt_mode <= 1; st <= WB_SMT+60; end  // 3.
                else if (netgame == 0 && (mrd & 16)) st <= WB_SMT+1;                                        // 4.
                else st <= WB_SMT+4;
            end
            WB_SMT+4: if (!(w_smt_opt & skillbit(gameskill))) st <= WB_SMT+1;                                 // 5.
                      else begin w_tf_num <= w_smt_type; `CALL(WB_TF, WB_SMT+5) end                             // 6.
            WB_SMT+5: if (slt(rv0, 0)) `WD_FATAL(8'h6D) else begin w_smt_i <= rv0; `MINFO(rv0, MI_FLAGS, WB_SMT+6) end
            WB_SMT+6: begin w_smt_fl <= mi_q;
                if (deathmatch != 0 && (mi_q & MF_NOT_IN_DEATHMATCH)) st <= WB_SMT+1;                       // 7.
                else if (nomonsters != 0 && (w_smt_i == MT_LOST_SOUL || (mi_q & MF_COUNTS_AS_KILL))) st <= WB_SMT+1;   // 8.
                else `MRD(w_smt_mt + ST_X, WB_SMT+7)
            end
            WB_SMT+7: begin w_smt_t <= mrd << 16; `MRD(w_smt_mt + ST_Y, WB_SMT+8) end
            WB_SMT+8: `WD_SPAWN(w_smt_t, mrd << 16, (w_smt_fl & MF_HANGS_FROM_CEILING) ? W_ONCEILINGZ : W_ONFLOORZ, w_smt_i, WB_SMT+9)   // 9.
            WB_SMT+9: begin w_smt_mobj <= rv0; `MRD(w_smt_mt + ST_X, WB_SMT+10) end                             // 10.
            WB_SMT+10: `MWR(w_smt_mobj + MO_SP_X, mrd, WB_SMT+11)
            WB_SMT+11: `MRD(w_smt_mt + ST_Y, WB_SMT+12)
            WB_SMT+12: `MWR(w_smt_mobj + MO_SP_Y, mrd, WB_SMT+13)
            WB_SMT+13: `MRD(w_smt_mt + ST_ANGLE, WB_SMT+14)
            WB_SMT+14: `MWR(w_smt_mobj + MO_SP_ANGLE, mrd, WB_SMT+15)
            WB_SMT+15: `MWR(w_smt_mobj + MO_SP_TYPE, w_smt_type, WB_SMT+16)
            WB_SMT+16: `MWR(w_smt_mobj + MO_SP_OPTIONS, w_smt_opt, WB_SMT+17)
            WB_SMT+17: `MRD(w_smt_mobj + MO_TICS, WB_SMT+18)                                                  // 11.
            WB_SMT+18: if (sgt(mrd, 0)) begin `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, mrd, WB_SMT+19) end
                       else st <= WB_SMT+20;
            WB_SMT+19: `MWR(w_smt_mobj + MO_TICS, 32'd1 + div_r, WB_SMT+20)
            WB_SMT+20: `MRD(w_smt_mobj + MO_FLAGS, WB_SMT+21)                                                 // 12.
            WB_SMT+21: begin
                if (mrd & MF_COUNTS_AS_KILL) totalkills <= totalkills + 1;
                if (mrd & MF_COUNTS_AS_ITEM) totalitems <= totalitems + 1;
                `MRD(w_smt_mt + ST_ANGLE, WB_SMT+22)
            end
            WB_SMT+22: `DIVS(sx64(mrd), 32'd45, WB_SMT+23)                                                  // 13.
            WB_SMT+23: `MWR(w_smt_mobj + MO_ANGLE, div_q[31:0] << 29, WB_SMT+24)
            WB_SMT+24: if (w_smt_opt & 8) `MRD(w_smt_mobj + MO_FLAGS, WB_SMT+25) else st <= WB_SMT+1;           // 14.
            WB_SMT+25: `MWR(w_smt_mobj + MO_FLAGS, mrd | MF_AMBUSH, WB_SMT+1)
            // copy_start(w_smt_dst, mt)
            WB_SMT+60: `MRD(w_smt_mt + ST_X, WB_SMT+61)
            WB_SMT+61: `MWR(w_smt_dst + ST_X, mrd, WB_SMT+62)
            WB_SMT+62: `MRD(w_smt_mt + ST_Y, WB_SMT+63)
            WB_SMT+63: `MWR(w_smt_dst + ST_Y, mrd, WB_SMT+64)
            WB_SMT+64: `MRD(w_smt_mt + ST_ANGLE, WB_SMT+65)
            WB_SMT+65: `MWR(w_smt_dst + ST_ANGLE, mrd, WB_SMT+66)
            WB_SMT+66: `MRD(w_smt_mt + ST_TYPE, WB_SMT+67)
            WB_SMT+67: `MWR(w_smt_dst + ST_TYPE, mrd, WB_SMT+68)
            WB_SMT+68: `MRD(w_smt_mt + ST_OPTIONS, WB_SMT+69)
            WB_SMT+69: `MWR(w_smt_dst + ST_OPTIONS, mrd, WB_SMT+70)
            WB_SMT+70: `MWR(w_smt_dst + ST_VALID, 32'd1, WB_SMT+71)
            WB_SMT+71: if (w_smt_mode == 0) begin numdmstarts <= numdmstarts + 1; st <= WB_SMT+1; end
                       else begin
                           pstarts_seen <= pstarts_seen | (32'd1 << (w_smt_type - 1));
                           if (deathmatch == 0) begin P_SpawnPlayer_mt <= w_smt_dst; `CALL(S_P_SPAWNPLAYER, WB_SMT+1) end
                           else st <= WB_SMT+1;
                       end
            WB_SMT+1: `POPF(WB_SMT+2)
            WB_SMT+2: begin {w_smt_mt, w_smt_type, w_smt_opt, w_smt_i, w_smt_mobj, w_smt_fl, w_smt_dst, w_smt_mode} <= `FRAME >> 224; st <= `FRAME_RET; end

            // ---- 03 §3 P_SetupLevel(episode, map), steps 4..10 (top level: nothing to save) ----
            S_P_SETUPLEVEL: begin `PUSHF(480'd0); `CALL(S_P_INITTHINKERS, WB_SU+0) end                     // step 4
            WB_SU+0: begin wl_n0 <= w_name[31:0]; wl_n1 <= w_name[63:32]; `CALL(S_WCHECK, WB_SU+3) end   // step 5
            WB_SU+3: if (rv0[31]) `WD_FATAL(8'h60)
                     else begin w_su_lump <= rv0; leveltime <= 0; `WD_WPOS(rv0 + 10, WB_SU+4) end
            // P_LoadBlockMap (03 §2.10)
            WB_SU+4: begin blockmap_ba <= rv0; blockmap_len <= rv1; P_BlockmapEntry_index <= 0; `CALL(S_P_BLOCKMAPENTRY, WB_SU+5) end
            WB_SU+5: begin bmaporgx <= rv0 << 16; P_BlockmapEntry_index <= 1; `CALL(S_P_BLOCKMAPENTRY, WB_SU+6) end
            WB_SU+6: begin bmaporgy <= rv0 << 16; P_BlockmapEntry_index <= 2; `CALL(S_P_BLOCKMAPENTRY, WB_SU+7) end
            WB_SU+7: begin bmapwidth <= rv0; P_BlockmapEntry_index <= 3; `CALL(S_P_BLOCKMAPENTRY, WB_SU+8) end
            WB_SU+8: begin bmapheight <= rv0; mul_a <= bmapwidth; mul_b <= rv0; st <= WB_SU+9; end
            WB_SU+9: if (mul_p[63] || mul_p > 64'd262144) `WD_FATAL(8'h61)                                // TODO(world-rtl) as the C model
                     else `WD_ZERO(BLOCKLINKS_BASE, mul_p[31:0], WB_SU+10)
            // P_LoadVertexes (03 §2.4)
            WB_SU+10: `WD_WPOS(w_su_lump + 4, WB_SU+11)
            WB_SU+11: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd4, WB_SU+12) end
            WB_SU+12: if (sgt(div_q[31:0], 65536)) `WD_FATAL(8'h62)
                      else begin numvertexes <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+13; end
            WB_SU+13: if (!slt(w_su_i, w_su_n)) st <= WB_SU+20; else `WD_WREC(w_su_ba + (w_su_i << 2), 2, WB_SU+14)
            WB_SU+14: `MWR(VERTS_BASE + (w_su_i << 1), `WS16(0) << 16, WB_SU+15)
            WB_SU+15: `MWR(VERTS_BASE + (w_su_i << 1) + 1, `WS16(2) << 16, WB_SU+16)
            WB_SU+16: begin w_su_i <= w_su_i + 1; st <= WB_SU+13; end
            // P_LoadSectors (03 §2.8)
            WB_SU+20: `WD_WPOS(w_su_lump + 8, WB_SU+21)
            WB_SU+21: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd26, WB_SU+22) end
            WB_SU+22: if (sgt(div_q[31:0], 8192)) `WD_FATAL(8'h63)
                      else begin numsectors <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+23; end
            WB_SU+23: if (!slt(w_su_i, w_su_n)) st <= WB_SU+40;
                      else begin w_su_r <= w_su_ba + w_su_i * 26; w_su_s <= SECTORS_BASE + (w_su_i << SEC_SHIFT);
                                 `WD_ZERO(SECTORS_BASE + (w_su_i << SEC_SHIFT), 32, WB_SU+24) end
            WB_SU+24: `WD_WREC(w_su_r, 8, WB_SU+25)
            WB_SU+25: `MWR(w_su_s + SEC_FLOORH, `WS16(0) << 16, WB_SU+26)
            WB_SU+26: `MWR(w_su_s + SEC_CEILH, `WS16(2) << 16, WB_SU+27)
            WB_SU+27: begin R_FlatNumForName_ba <= w_su_r + 4; `CALL(S_R_FLATNUMFORNAME, WB_SU+28) end
            WB_SU+28: `MWR(w_su_s + SEC_FLOORPIC, rv0, WB_SU+29)
            WB_SU+29: begin R_FlatNumForName_ba <= w_su_r + 12; `CALL(S_R_FLATNUMFORNAME, WB_SU+30) end
            WB_SU+30: `MWR(w_su_s + SEC_CEILPIC, rv0, WB_SU+31)
            WB_SU+31: `MWR(w_su_s + SEC_LIGHT, `WS16(20), WB_SU+32)
            WB_SU+32: `MWR(w_su_s + SEC_SPECIAL, `WS16(22), WB_SU+33)
            WB_SU+33: `MWR(w_su_s + SEC_TAG, `WS16(24), WB_SU+34)
            WB_SU+34: `MWR(w_su_s + SEC_INDEX, w_su_i, WB_SU+35)
            WB_SU+35: begin w_su_i <= w_su_i + 1; st <= WB_SU+23; end
            // P_LoadSideDefs (03 §2.3)
            WB_SU+40: `WD_WPOS(w_su_lump + 3, WB_SU+41)
            WB_SU+41: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd30, WB_SU+42) end
            WB_SU+42: if (sgt(div_q[31:0], 65536)) `WD_FATAL(8'h64)
                      else begin numsides <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+43; end
            WB_SU+43: if (!slt(w_su_i, w_su_n)) st <= WB_SU+60;
                      else begin w_su_r <= w_su_ba + w_su_i * 30; w_su_s <= SIDES_BASE + (w_su_i << SIDE_SHIFT);
                                 `WD_ZERO(SIDES_BASE + (w_su_i << SIDE_SHIFT), 8, WB_SU+44) end
            WB_SU+44: `WD_WREC(w_su_r, 9, WB_SU+45)
            WB_SU+45: `MWR(w_su_s + SD_TEXOFS, `WS16(0) << 16, WB_SU+46)
            WB_SU+46: `MWR(w_su_s + SD_ROWOFS, `WS16(2) << 16, WB_SU+47)
            WB_SU+47: begin R_TextureNumForName_ba <= w_su_r + 4; `CALL(S_R_TEXTURENUMFORNAME, WB_SU+48) end
            WB_SU+48: `MWR(w_su_s + SD_TOPTEX, rv0, WB_SU+49)
            WB_SU+49: begin R_TextureNumForName_ba <= w_su_r + 12; `CALL(S_R_TEXTURENUMFORNAME, WB_SU+50) end
            WB_SU+50: `MWR(w_su_s + SD_BOTTEX, rv0, WB_SU+51)
            WB_SU+51: begin R_TextureNumForName_ba <= w_su_r + 20; `CALL(S_R_TEXTURENUMFORNAME, WB_SU+52) end
            WB_SU+52: `MWR(w_su_s + SD_MIDTEX, rv0, WB_SU+53)
            WB_SU+53: `MWR(w_su_s + SD_SECTOR, SECTORS_BASE + (`WU16(28) << SEC_SHIFT), WB_SU+54)
            WB_SU+54: begin w_su_i <= w_su_i + 1; st <= WB_SU+43; end
            // P_LoadLineDefs (03 §2.2)
            WB_SU+60: `WD_WPOS(w_su_lump + 2, WB_SU+61)
            WB_SU+61: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd14, WB_SU+62) end
            WB_SU+62: if (sgt(div_q[31:0], 32768)) `WD_FATAL(8'h65)
                      else begin numlines <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+63; end
            WB_SU+63: if (!slt(w_su_i, w_su_n)) st <= WB_SU+100;
                      else begin w_su_r <= w_su_ba + w_su_i * 14; w_su_s <= LINES_BASE + (w_su_i << LINE_SHIFT);
                                 `WD_ZERO(LINES_BASE + (w_su_i << LINE_SHIFT), 32, WB_SU+64) end
            WB_SU+64: `WD_WREC(w_su_r, 5, WB_SU+65)
            WB_SU+65: `MWR(w_su_s + LN_FLAGS, `WS16(4), WB_SU+66)
            WB_SU+66: `MWR(w_su_s + LN_SPECIAL, `WS16(6), WB_SU+67)
            WB_SU+67: `MWR(w_su_s + LN_TAG, `WS16(8), WB_SU+68)
            WB_SU+68: `MRD(VERTS_BASE + (`WU16(0) << 1), WB_SU+69)
            WB_SU+69: begin w_su_x1 <= mrd; `MRD(VERTS_BASE + (`WU16(0) << 1) + 1, WB_SU+70) end
            WB_SU+70: begin w_su_y1 <= mrd; `MRD(VERTS_BASE + (`WU16(2) << 1), WB_SU+71) end
            WB_SU+71: begin w_su_x2 <= mrd; `MRD(VERTS_BASE + (`WU16(2) << 1) + 1, WB_SU+72) end
            WB_SU+72: begin w_su_y2 <= mrd; `MWR(w_su_s + LN_V1X, w_su_x1, WB_SU+73) end
            WB_SU+73: `MWR(w_su_s + LN_V1Y, w_su_y1, WB_SU+74)
            WB_SU+74: `MWR(w_su_s + LN_V2X, w_su_x2, WB_SU+75)
            WB_SU+75: `MWR(w_su_s + LN_V2Y, w_su_y2, WB_SU+76)
            WB_SU+76: begin w_su_dx <= w_su_x2 - w_su_x1; w_su_dy <= w_su_y2 - w_su_y1; `MWR(w_su_s + LN_DX, w_su_x2 - w_su_x1, WB_SU+77) end
            WB_SU+77: `MWR(w_su_s + LN_DY, w_su_dy, WB_SU+78)
            WB_SU+78: if (w_su_dx == 0) begin w_su_t <= 1; st <= WB_SU+80; end
                      else if (w_su_dy == 0) begin w_su_t <= 0; st <= WB_SU+80; end
                      else `WD_FDIV(w_su_dy, w_su_dx, WB_SU+79)
            WB_SU+79: begin w_su_t <= sgt(rv0, 0) ? 32'd2 : 32'd3; st <= WB_SU+80; end
            WB_SU+80: `MWR(w_su_s + LN_SLOPE, w_su_t, WB_SU+81)
            WB_SU+81: `MWR(w_su_s + LN_BBOX_L, slt(w_su_x1, w_su_x2) ? w_su_x1 : w_su_x2, WB_SU+82)
            WB_SU+82: `MWR(w_su_s + LN_BBOX_R, slt(w_su_x1, w_su_x2) ? w_su_x2 : w_su_x1, WB_SU+83)
            WB_SU+83: `MWR(w_su_s + LN_BBOX_B, slt(w_su_y1, w_su_y2) ? w_su_y1 : w_su_y2, WB_SU+84)
            WB_SU+84: `MWR(w_su_s + LN_BBOX_T, slt(w_su_y1, w_su_y2) ? w_su_y2 : w_su_y1, WB_SU+85)
            WB_SU+85: begin w_su_sn0 <= `WS16(10); w_su_sn1 <= `WS16(12); `MWR(w_su_s + LN_SIDENUM0, `WS16(10), WB_SU+86) end
            WB_SU+86: `MWR(w_su_s + LN_SIDENUM1, w_su_sn1, WB_SU+87)
            WB_SU+87: `MWR(w_su_s + LN_SIDE0, (w_su_sn0 != 32'hFFFFFFFF) ? SIDES_BASE + ({16'd0, w_su_sn0[15:0]} << SIDE_SHIFT) : 32'd0, WB_SU+88)
            WB_SU+88: `MWR(w_su_s + LN_SIDE1, (w_su_sn1 != 32'hFFFFFFFF) ? SIDES_BASE + ({16'd0, w_su_sn1[15:0]} << SIDE_SHIFT) : 32'd0, WB_SU+89)
            WB_SU+89: if (w_su_sn0 == 32'hFFFFFFFF) `WD_FATAL(8'h69)
                      else `MRD(SIDES_BASE + ({16'd0, w_su_sn0[15:0]} << SIDE_SHIFT) + SD_SECTOR, WB_SU+90)
            WB_SU+90: `MWR(w_su_s + LN_FRONTSEC, mrd, WB_SU+91)
            WB_SU+91: if (w_su_sn1 != 32'hFFFFFFFF) `MRD(SIDES_BASE + ({16'd0, w_su_sn1[15:0]} << SIDE_SHIFT) + SD_SECTOR, WB_SU+92)
                      else `MWR(w_su_s + LN_BACKSEC, 32'd0, WB_SU+93)
            WB_SU+92: `MWR(w_su_s + LN_BACKSEC, mrd, WB_SU+93)
            WB_SU+93: `MWR(w_su_s + LN_INDEX, w_su_i, WB_SU+94)
            WB_SU+94: begin w_su_i <= w_su_i + 1; st <= WB_SU+63; end
            // P_LoadSubsectors (03 §2.6)
            WB_SU+100: `WD_WPOS(w_su_lump + 6, WB_SU+101)
            WB_SU+101: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd4, WB_SU+102) end
            WB_SU+102: if (sgt(div_q[31:0], 32768)) `WD_FATAL(8'h66)
                       else begin numsubsectors <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+103; end
            WB_SU+103: if (!slt(w_su_i, w_su_n)) st <= WB_SU+110;
                       else begin w_su_s <= SSECS_BASE + (w_su_i << SSEC_SHIFT); `WD_ZERO(SSECS_BASE + (w_su_i << SSEC_SHIFT), 4, WB_SU+104) end
            WB_SU+104: `WD_WREC(w_su_ba + (w_su_i << 2), 2, WB_SU+105)
            WB_SU+105: `MWR(w_su_s + SS_NUMLINES, `WU16(0), WB_SU+106)
            WB_SU+106: `MWR(w_su_s + SS_FIRSTLINE, `WU16(2), WB_SU+107)
            WB_SU+107: begin w_su_i <= w_su_i + 1; st <= WB_SU+103; end
            // P_LoadNodes (03 §2.7)
            WB_SU+110: `WD_WPOS(w_su_lump + 7, WB_SU+111)
            WB_SU+111: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd28, WB_SU+112) end
            WB_SU+112: if (sgt(div_q[31:0], 32768)) `WD_FATAL(8'h67)
                       else begin numnodes <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+113; end
            WB_SU+113: if (!slt(w_su_i, w_su_n)) st <= WB_SU+130;
                       else begin w_su_r <= w_su_ba + w_su_i * 28; w_su_s <= NODES_BASE + (w_su_i << NODE_SHIFT);
                                  `WD_ZERO(NODES_BASE + (w_su_i << NODE_SHIFT), 16, WB_SU+114) end
            WB_SU+114: `WD_WREC(w_su_r, 8, WB_SU+115)
            WB_SU+115: `MWR(w_su_s + ND_X, `WS16(0) << 16, WB_SU+116)
            WB_SU+116: `MWR(w_su_s + ND_Y, `WS16(2) << 16, WB_SU+117)
            WB_SU+117: `MWR(w_su_s + ND_DX, `WS16(4) << 16, WB_SU+118)
            WB_SU+118: begin w_su_k <= 0; `MWR(w_su_s + ND_DY, `WS16(6) << 16, WB_SU+119) end
            WB_SU+119: if (w_su_k == 4) st <= WB_SU+122;
                       else `MWR(w_su_s + ND_BBOX0 + w_su_k, `WS16(5'd8 + {w_su_k[3:0], 1'b0}) << 16, WB_SU+120)
            WB_SU+120: `MWR(w_su_s + ND_BBOX1 + w_su_k, `WS16(5'd16 + {w_su_k[3:0], 1'b0}) << 16, WB_SU+121)
            WB_SU+121: begin w_su_k <= w_su_k + 1; st <= WB_SU+119; end
            WB_SU+122: `MWR(w_su_s + ND_CHILD0, `WU16(24), WB_SU+123)
            WB_SU+123: `MWR(w_su_s + ND_CHILD1, `WU16(26), WB_SU+124)
            WB_SU+124: begin w_su_i <= w_su_i + 1; st <= WB_SU+113; end
            // P_SetupDummySector (03 §2.5)
            WB_SU+130: `WD_ZERO(DUMMYSEC_BASE, 32, WB_SU+131)
            WB_SU+131: `MWR(DUMMYSEC_BASE + SEC_FLOORH, 32'd1675863, WB_SU+132)
            WB_SU+132: `MWR(DUMMYSEC_BASE + SEC_CEILH, 32'd7341812, WB_SU+133)
            WB_SU+133: `MWR(DUMMYSEC_BASE + SEC_INDEX, 32'hFFFFFFFF, WB_SU+140)
            // P_LoadSegs (03 §2.5)
            WB_SU+140: `WD_WPOS(w_su_lump + 5, WB_SU+141)
            WB_SU+141: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd12, WB_SU+142) end
            WB_SU+142: if (sgt(div_q[31:0], 65536)) `WD_FATAL(8'h68)
                       else begin numsegs <= div_q[31:0]; w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+143; end
            WB_SU+143: if (!slt(w_su_i, w_su_n)) st <= WB_SU+180;
                       else begin w_su_r <= w_su_ba + w_su_i * 12; w_su_s <= SEGS_BASE + (w_su_i << SEG_SHIFT);
                                  `WD_ZERO(SEGS_BASE + (w_su_i << SEG_SHIFT), 16, WB_SU+144) end
            WB_SU+144: `WD_WREC(w_su_r, 4, WB_SU+145)
            WB_SU+145: `MRD(VERTS_BASE + (`WU16(0) << 1), WB_SU+146)
            WB_SU+146: `MWR(w_su_s + SG_V1X, mrd, WB_SU+147)
            WB_SU+147: `MRD(VERTS_BASE + (`WU16(0) << 1) + 1, WB_SU+148)
            WB_SU+148: `MWR(w_su_s + SG_V1Y, mrd, WB_SU+149)
            WB_SU+149: `MRD(VERTS_BASE + (`WU16(2) << 1), WB_SU+150)
            WB_SU+150: `MWR(w_su_s + SG_V2X, mrd, WB_SU+151)
            WB_SU+151: `MRD(VERTS_BASE + (`WU16(2) << 1) + 1, WB_SU+152)
            WB_SU+152: `MWR(w_su_s + SG_V2Y, mrd, WB_SU+153)
            WB_SU+153: `MWR(w_su_s + SG_ANGLE, `WU16(4) << 16, WB_SU+154)
            WB_SU+154: begin w_su_ld <= LINES_BASE + (`WU16(6) << LINE_SHIFT); w_su_t <= `WS16(8);
                             `MWR(w_su_s + SG_OFFSET, `WS16(10) << 16, WB_SU+155) end
            WB_SU+155: `MWR(w_su_s + SG_LINE, w_su_ld, WB_SU+156)
            WB_SU+156: `MWR(w_su_s + SG_SIDENUM, w_su_t, WB_SU+157)
            WB_SU+157: `MRD(w_su_ld + ((w_su_t != 0) ? LN_SIDENUM1 : LN_SIDENUM0), WB_SU+158)
            WB_SU+158: if (mrd == 32'hFFFFFFFF) `WD_FATAL(8'h6A)
                       else begin w_su_sd <= SIDES_BASE + ({16'd0, mrd[15:0]} << SIDE_SHIFT);
                                  `MWR(w_su_s + SG_SIDE, SIDES_BASE + ({16'd0, mrd[15:0]} << SIDE_SHIFT), WB_SU+159) end
            WB_SU+159: `MRD(w_su_sd + SD_SECTOR, WB_SU+160)
            WB_SU+160: `MWR(w_su_s + SG_FRONTSEC, mrd, WB_SU+161)
            WB_SU+161: `MRD(w_su_ld + LN_FLAGS, WB_SU+162)
            WB_SU+162: if (mrd & 4) `MRD(w_su_ld + ((w_su_t != 0) ? LN_SIDENUM0 : LN_SIDENUM1), WB_SU+163)
                       else `MWR(w_su_s + SG_BACKSEC, 32'd0, WB_SU+165)
            WB_SU+163: if (mrd == 32'hFFFFFFFF) `MWR(w_su_s + SG_BACKSEC, DUMMYSEC_BASE, WB_SU+165)
                       else `MRD(SIDES_BASE + ({16'd0, mrd[15:0]} << SIDE_SHIFT) + SD_SECTOR, WB_SU+164)
            WB_SU+164: `MWR(w_su_s + SG_BACKSEC, mrd, WB_SU+165)
            WB_SU+165: begin w_su_i <= w_su_i + 1; st <= WB_SU+143; end
            // REJECT
            WB_SU+180: `WD_WPOS(w_su_lump + 9, WB_SU+181)
            WB_SU+181: begin reject_ba <= rv0; reject_len <= rv1; w_su_i <= 0; st <= WB_SU+183; end
            // P_GroupLines (03 §2.6, §2.8)
            WB_SU+183: if (!slt(w_su_i, numsubsectors)) st <= WB_SU+186;
                       else `MRD(SSECS_BASE + (w_su_i << SSEC_SHIFT) + SS_FIRSTLINE, WB_SU+184)
            WB_SU+184: `MRD(SEGS_BASE + (mrd << SEG_SHIFT) + SG_FRONTSEC, WB_SU+185)
            WB_SU+185: begin w_su_i <= w_su_i + 1; `MWR(SSECS_BASE + (w_su_i << SSEC_SHIFT) + SS_SECTOR, mrd, WB_SU+183) end
            WB_SU+186: begin w_su_tot <= 0; w_su_j <= 0; st <= WB_SU+187; end
            WB_SU+187: if (!slt(w_su_j, numlines)) st <= WB_SU+196;
                       else `MRD(LINES_BASE + (w_su_j << LINE_SHIFT) + LN_FRONTSEC, WB_SU+188)
            WB_SU+188: begin w_su_fs <= mrd; `MRD(LINES_BASE + (w_su_j << LINE_SHIFT) + LN_BACKSEC, WB_SU+189) end
            WB_SU+189: begin w_su_bs <= mrd; w_su_tot <= w_su_tot + 1; `MRD(w_su_fs + SEC_LINECOUNT, WB_SU+190) end
            WB_SU+190: `MWR(w_su_fs + SEC_LINECOUNT, mrd + 1, WB_SU+191)
            WB_SU+191: if (w_su_bs != 0 && w_su_bs != w_su_fs) begin w_su_tot <= w_su_tot + 1; `MRD(w_su_bs + SEC_LINECOUNT, WB_SU+192) end
                       else st <= WB_SU+193;
            WB_SU+192: `MWR(w_su_bs + SEC_LINECOUNT, mrd + 1, WB_SU+193)
            WB_SU+193: begin w_su_j <= w_su_j + 1; st <= WB_SU+187; end
            WB_SU+196: if (sgt(w_su_tot, 131072)) `WD_FATAL(8'h6C)                                            // TODO(world-rtl) as the C model
                       else begin linelist_total <= w_su_tot; w_su_buf <= LINELIST_BASE; w_su_i <= 0; st <= WB_SU+197; end
            WB_SU+197: if (!slt(w_su_i, numsectors)) st <= WB_SU+230;
                       else begin
                           w_su_s <= SECTORS_BASE + (w_su_i << SEC_SHIFT);
                           w_su_top <= 32'h80000000; w_su_bot <= 32'h7FFFFFFF; w_su_lft <= 32'h7FFFFFFF; w_su_rgt <= 32'h80000000;
                           w_su_start <= w_su_buf; w_su_j <= 0;
                           `MWR(SECTORS_BASE + (w_su_i << SEC_SHIFT) + SEC_LINES, w_su_buf, WB_SU+199)
                       end
            WB_SU+199: if (!slt(w_su_j, numlines)) st <= WB_SU+210;
                       else begin w_su_li <= LINES_BASE + (w_su_j << LINE_SHIFT); `MRD(LINES_BASE + (w_su_j << LINE_SHIFT) + LN_FRONTSEC, WB_SU+200) end
            WB_SU+200: if (mrd == w_su_s) st <= WB_SU+202; else `MRD(w_su_li + LN_BACKSEC, WB_SU+201)
            WB_SU+201: if (mrd == w_su_s) st <= WB_SU+202; else st <= WB_SU+209;
            WB_SU+202: begin w_su_buf <= w_su_buf + 1; `MWR(w_su_buf, w_su_li, WB_SU+203) end
            WB_SU+203: `MRD(w_su_li + LN_V1X, WB_SU+204)
            WB_SU+204: begin w_su_gx <= mrd; `MRD(w_su_li + LN_V1Y, WB_SU+205) end
            WB_SU+205: begin                                     // first point; "only otherwise" kept
                if (slt(w_su_gx, w_su_lft)) w_su_lft <= w_su_gx; else if (sgt(w_su_gx, w_su_rgt)) w_su_rgt <= w_su_gx;
                if (slt(mrd, w_su_bot)) w_su_bot <= mrd; else if (sgt(mrd, w_su_top)) w_su_top <= mrd;
                `MRD(w_su_li + LN_V2X, WB_SU+206)
            end
            WB_SU+206: begin w_su_gx <= mrd; `MRD(w_su_li + LN_V2Y, WB_SU+207) end
            WB_SU+207: begin                                     // second point
                if (slt(w_su_gx, w_su_lft)) w_su_lft <= w_su_gx; else if (sgt(w_su_gx, w_su_rgt)) w_su_rgt <= w_su_gx;
                if (slt(mrd, w_su_bot)) w_su_bot <= mrd; else if (sgt(mrd, w_su_top)) w_su_top <= mrd;
                st <= WB_SU+209;
            end
            WB_SU+209: begin w_su_j <= w_su_j + 1; st <= WB_SU+199; end
            WB_SU+210: `MRD(w_su_s + SEC_LINECOUNT, WB_SU+211)
            WB_SU+211: if (w_su_buf - w_su_start != mrd) `WD_FATAL(8'h6B)
                       else `MWR(w_su_s + SEC_SOUNDX, sdiv2(w_su_rgt + w_su_lft), WB_SU+212)
            WB_SU+212: `MWR(w_su_s + SEC_SOUNDY, sdiv2(w_su_top + w_su_bot), WB_SU+213)
            WB_SU+213: `MWR(w_su_s + SEC_BBOX_T, clamphi(asr(w_su_top - bmaporgy + W_MAXRADIUS, 23), bmapheight), WB_SU+214)
            WB_SU+214: `MWR(w_su_s + SEC_BBOX_B, clamplo0(asr(w_su_bot - bmaporgy - W_MAXRADIUS, 23)), WB_SU+215)
            WB_SU+215: `MWR(w_su_s + SEC_BBOX_R, clamphi(asr(w_su_rgt - bmaporgx + W_MAXRADIUS, 23), bmapwidth), WB_SU+216)
            WB_SU+216: `MWR(w_su_s + SEC_BBOX_L, clamplo0(asr(w_su_lft - bmaporgx - W_MAXRADIUS, 23)), WB_SU+217)
            WB_SU+217: begin w_su_i <= w_su_i + 1; st <= WB_SU+197; end
            // step 7: P_LoadThings (04 §5.1)
            WB_SU+230: begin numdmstarts <= 0; pstarts_seen <= 0; `WD_WPOS(w_su_lump + 1, WB_SU+231) end
            WB_SU+231: begin w_su_ba <= rv0; `DIVS(sx64(rv1), 32'd10, WB_SU+232) end
            WB_SU+232: begin w_su_n <= div_q[31:0]; w_su_i <= 0; st <= WB_SU+233; end
            WB_SU+233: if (!slt(w_su_i, w_su_n)) st <= WB_SU+250;
                       else `WD_ZERO(W_MAPTHING, 8, WB_SU+234)
            WB_SU+234: `WD_WREC(w_su_ba + w_su_i * 10, 4, WB_SU+235)
            WB_SU+235: `MWR(W_MAPTHING + ST_X, `WS16(0), WB_SU+236)
            WB_SU+236: `MWR(W_MAPTHING + ST_Y, `WS16(2), WB_SU+237)
            WB_SU+237: `MWR(W_MAPTHING + ST_ANGLE, `WS16(4), WB_SU+238)
            WB_SU+238: `MWR(W_MAPTHING + ST_TYPE, `WS16(6), WB_SU+239)
            WB_SU+239: `MWR(W_MAPTHING + ST_OPTIONS, `WS16(8), WB_SU+240)
            WB_SU+240: if (is_doom2 == 0 && doom1_stop(`WS16(6))) st <= WB_SU+250;   // this and all that follow ignored
                       else begin P_SpawnMapThing_mt <= W_MAPTHING; `CALL(S_P_SPAWNMAPTHING, WB_SU+241) end
            WB_SU+241: begin w_su_i <= w_su_i + 1; st <= WB_SU+233; end
            WB_SU+250: begin w_su_i <= 0; st <= (deathmatch == 0) ? WB_SU+251 : WB_SU+255; end
            // 04 §5.1 a player in the game without a start
            WB_SU+251: if (w_su_i == 4) st <= WB_SU+260; else `MRD(PLAYERS_BASE + (w_su_i << 7) + P_INGAME, WB_SU+252)
            WB_SU+252: if (mrd != 0 && !pstarts_seen[w_su_i[1:0]]) `WD_FATAL(8'h77)
                       else begin w_su_i <= w_su_i + 1; st <= WB_SU+251; end
            // step 8: deathmatch bodies in player order
            WB_SU+255: if (w_su_i == 4) st <= WB_SU+260; else `MRD(PLAYERS_BASE + (w_su_i << 7) + P_INGAME, WB_SU+256)
            WB_SU+256: if (mrd == 0) begin w_su_i <= w_su_i + 1; st <= WB_SU+255; end
                       else `MWR(PLAYERS_BASE + (w_su_i << 7) + P_MO, 32'd0, WB_SU+257)
            WB_SU+257: begin G_DeathMatchSpawnPlayer_playernum <= w_su_i; `CALL(S_G_DEATHMATCHSPAWNPLAYER, WB_SU+258) end
            WB_SU+258: begin w_su_i <= w_su_i + 1; st <= WB_SU+255; end
            // steps 9, 10
            WB_SU+260: begin iquehead <= 0; iquetail <= 0; `CALL(S_P_SPAWNSPECIALS, WB_SU+1) end
            WB_SU+1: `POPF(WB_SU+2)
            WB_SU+2: st <= `FRAME_RET;
