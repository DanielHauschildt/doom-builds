// r_wall_states.vh -- R_StoreWallRange (ch09 §5), R_ScaleFromGlobalAngle (§5.2), R_PointToDist (ch02 §7),
// R_RenderSegLoop (§5.4, §5.5), R_GetColumn (§7).
            S_SWR: begin
                if (ds_n == 256) st <= swr_ret;
                else `MRD(curline + SG_SIDE, S_SW1)
            end
            S_SW1: begin sidedef <= mrd; `MRD(curline + SG_LINE, S_SW2) end
            S_SW2: begin linedef <= mrd; `MRD(mrd + LN_FLAGS, S_SW3) end
            S_SW3: begin lflags <= mrd | 32'd256; `MWR(linedef + LN_FLAGS, mrd | 32'd256, S_SW4) end
            S_SW4: `MRD(curline + SG_ANGLE, S_SW5)
            S_SW5: begin rw_normalangle <= mrd + 32'h40000000; st <= S_SW6; end
            S_SW6: begin
                sw_distangle <= 32'h40000000 - offang(rw_normalangle - rw_angle1);
                ptd_ret <= S_SW7; st <= S_PTD;
            end
            S_SW7: begin sw_hyp <= rv0; trig_q <= trig_rom[14'd4096 + sw_distangle[31:19]]; st <= S_SW8; end
            S_SW8: begin mul_a <= sw_hyp; mul_b <= trig_q; st <= S_SW9; end
            S_SW9: begin
                rw_distance <= `FIXMUL; d_x1 <= swr_start; d_x2 <= swr_stop; rw_x <= swr_start; rw_stopx <= swr_stop + 1;
                xtva_q <= xtva[swr_start[8:0]]; st <= S_SW10;
            end
            S_SW10: begin sfga_ang <= viewangle + xtva_q; sfga_ret <= S_SW11; st <= S_SFGA; end
            S_SW11: begin
                rw_scale <= rv0; d_scale1 <= rv0;
                if ($signed(swr_stop) > $signed(swr_start)) begin xtva_q <= xtva[swr_stop[8:0]]; st <= S_SW12; end
                else begin d_scale2 <= rv0; rw_scalestep <= 0; st <= S_SW15; end
            end
            S_SW12: begin sfga_ang <= viewangle + xtva_q; sfga_ret <= S_SW13; st <= S_SFGA; end
            S_SW13: begin d_scale2 <= rv0; `DIVS({{32{sw_dsc[31]}}, sw_dsc}, swr_stop - swr_start, S_SW14) end
            S_SW14: begin rw_scalestep <= div_q[31:0]; st <= S_SW15; end
            S_SW15: begin
                worldtop <= fs_ceilh - viewz; worldbottom <= fs_floorh - viewz; worldhigh <= 0; worldlow <= 0;
                midtexture <= 0; toptexture <= 0; bottomtexture <= 0; maskedtexture <= 1'b0; d_mtc <= NOCLIP;
                `MRD(sidedef + SD_TEXOFS, S_SW16)
            end
            S_SW16: begin sd_texofs <= mrd; `MRD(sidedef + SD_ROWOFS, S_SW17) end
            S_SW17: begin sd_rowofs <= mrd; `MRD(sidedef + SD_TOPTEX, S_SW18) end
            S_SW18: begin sd_toptex <= mrd; `MRD(sidedef + SD_BOTTEX, S_SW19) end
            S_SW19: begin sd_bottex <= mrd; `MRD(sidedef + SD_MIDTEX, S_SW20) end
            S_SW20: begin sd_midtex <= mrd; `MRD(curline + SG_OFFSET, S_SW21) end
            S_SW21: begin sg_offset <= mrd; if (backsector == 0) st <= S_SW22; else st <= S_SW30; end
            // one-sided: solid wall
            S_SW22: `TEXTRANS(sd_midtex, S_SW23)
            S_SW23: begin
                midtexture <= mrd; markfloor <= 1'b1; markceiling <= 1'b1;
                if (lflags & 32'd16) `MRD(TEXINFO_BASE + (sd_midtex << 4) + TX_HEIGHT, S_SW24)
                else begin rw_midtexturemid <= worldtop + sd_rowofs; st <= S_SW25; end
            end
            S_SW24: begin rw_midtexturemid <= fs_floorh + (mrd << 16) - viewz + sd_rowofs; st <= S_SW25; end
            S_SW25: begin
                d_sil <= 3; d_sprtop <= SCREENHEIGHTARRAY; d_sprbot <= NEGONEARRAY;
                d_bsil <= 32'h7FFFFFFF; d_tsil <= 32'h80000000; st <= S_SW40;
            end
            // two-sided (ch09 §9.1, §5.3, §5.4)
            S_SW30: begin
                d_sprtop <= NOCLIP; d_sprbot <= NOCLIP;
                if ($signed(fs_floorh) > $signed(bs_floorh)) begin d_sil <= 1; d_bsil <= fs_floorh; end
                else if ($signed(bs_floorh) > $signed(viewz)) begin d_sil <= 1; d_bsil <= 32'h7FFFFFFF; end
                else begin d_sil <= 0; d_bsil <= 0; end
                st <= S_SW31;
            end
            S_SW31: begin
                if ($signed(fs_ceilh) < $signed(bs_ceilh)) begin d_sil <= d_sil | 2; d_tsil <= fs_ceilh; end
                else if ($signed(bs_ceilh) < $signed(viewz)) begin d_sil <= d_sil | 2; d_tsil <= 32'h80000000; end
                else d_tsil <= 0;
                st <= S_SW32;
            end
            S_SW32: begin
                if ($signed(bs_ceilh) <= $signed(fs_floorh)) begin d_sprbot <= NEGONEARRAY; d_bsil <= 32'h7FFFFFFF; d_sil <= d_sil | 1; end
                st <= S_SW33;
            end
            S_SW33: begin
                if ($signed(bs_floorh) >= $signed(fs_ceilh)) begin d_sprtop <= SCREENHEIGHTARRAY; d_tsil <= 32'h80000000; d_sil <= d_sil | 2; end
                worldhigh <= bs_ceilh - viewz; worldlow <= bs_floorh - viewz;
                st <= S_SW34;
            end
            S_SW34: begin
                if (fs_ceilpic == skyflat && bs_ceilpic == skyflat) worldtop <= worldhigh;
                st <= S_SW35;
            end
            S_SW35: begin
                if ($signed(bs_ceilh) <= $signed(fs_floorh) || $signed(bs_floorh) >= $signed(fs_ceilh)) begin
                    markfloor <= 1'b1; markceiling <= 1'b1;
                end else begin
                    markfloor <= (worldlow != worldbottom || bs_floorpic != fs_floorpic || bs_light != fs_light);
                    markceiling <= (worldhigh != worldtop || bs_ceilpic != fs_ceilpic || bs_light != fs_light);
                end
                st <= S_SW36;
            end
            S_SW36: begin if ($signed(worldhigh) < $signed(worldtop)) `TEXTRANS(sd_toptex, S_SW37) else st <= S_SW39; end
            S_SW37: begin
                toptexture <= mrd;
                if (lflags & 32'd8) begin rw_toptexturemid <= worldtop; st <= S_SW39; end
                else `MRD(TEXINFO_BASE + (sd_toptex << 4) + TX_HEIGHT, S_SW38)
            end
            S_SW38: begin rw_toptexturemid <= bs_ceilh + (mrd << 16) - viewz; st <= S_SW39; end
            S_SW39: begin if ($signed(worldlow) > $signed(worldbottom)) `TEXTRANS(sd_bottex, S_SW39B) else st <= S_SW39C; end
            S_SW39B: begin bottomtexture <= mrd; rw_bottomtexturemid <= (lflags & 32'd16) ? worldtop : worldlow; st <= S_SW39C; end
            S_SW39C: begin
                rw_toptexturemid <= rw_toptexturemid + sd_rowofs; rw_bottomtexturemid <= rw_bottomtexturemid + sd_rowofs;
                if (sd_midtex != 0) begin
                    maskedtexture <= 1'b1; d_mtc <= lastopening - rw_x; maskedtexturecol <= lastopening - rw_x;
                    lastopening <= lastopening + rw_stopx - rw_x;
                end
                st <= S_SW40;
            end
            // ch09 §5.5 texture offset, §4 light of the wall
            S_SW40: begin
                if (midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture) begin
                    segtextured <= 1'b1; trig_q <= trig_rom[14'd4096 + sw_oa2]; st <= S_SW41;
                end else begin segtextured <= 1'b0; st <= S_SW45; end
            end
            S_SW41: begin mul_a <= sw_hyp; mul_b <= trig_q; st <= S_SW42; end
            S_SW42: begin
                rw_offset <= ((rw_normalangle - rw_angle1 < 32'h80000000) ? (32'd0 - `FIXMUL) : `FIXMUL) + sd_texofs + sg_offset;
                rw_centerangle <= 32'h40000000 + viewangle - rw_normalangle;
                if (fixedcmap == 0)
                    walllight <= clamp15((asr(fs_light, 4)) + extralight
                                         - ((sg_v1y == sg_v2y) ? 1 : 0) + ((sg_v1y != sg_v2y && sg_v1x == sg_v2x) ? 1 : 0));
                st <= S_SW45;
            end
            S_SW45: begin
                if ($signed(fs_floorh) >= $signed(viewz)) markfloor <= 1'b0;
                if ($signed(fs_ceilh) <= $signed(viewz) && fs_ceilpic != skyflat) markceiling <= 1'b0;
                worldtop <= asr(worldtop, 4); worldbottom <= asr(worldbottom, 4);
                st <= S_SW46;
            end
            S_SW46: begin mul_a <= rw_scalestep; mul_b <= worldtop; st <= S_SW47; end
            S_SW47: begin topstep <= 32'd0 - `FIXMUL; mul_a <= worldtop; mul_b <= rw_scale; st <= S_SW48; end
            S_SW48: begin topfrac <= cyf4 - `FIXMUL; mul_a <= rw_scalestep; mul_b <= worldbottom; st <= S_SW49; end
            S_SW49: begin bottomstep <= 32'd0 - `FIXMUL; mul_a <= worldbottom; mul_b <= rw_scale; st <= S_SW50; end
            S_SW50: begin
                bottomfrac <= cyf4 - `FIXMUL;
                if (backsector != 0) begin worldhigh <= asr(worldhigh, 4); worldlow <= asr(worldlow, 4); st <= S_SW51; end
                else st <= S_SW56;
            end
            S_SW51: begin if ($signed(worldhigh) < $signed(worldtop)) begin mul_a <= worldhigh; mul_b <= rw_scale; st <= S_SW52; end else st <= S_SW54; end
            S_SW52: begin pixhigh <= cyf4 - `FIXMUL; mul_a <= rw_scalestep; mul_b <= worldhigh; st <= S_SW53; end
            S_SW53: begin pixhighstep <= 32'd0 - `FIXMUL; st <= S_SW54; end
            S_SW54: begin if ($signed(worldlow) > $signed(worldbottom)) begin mul_a <= worldlow; mul_b <= rw_scale; st <= S_SW55; end else st <= S_SW56; end
            S_SW55: begin pixlow <= cyf4 - `FIXMUL; mul_a <= rw_scalestep; mul_b <= worldlow; st <= S_SW55B; end
            S_SW55B: begin pixlowstep <= 32'd0 - `FIXMUL; st <= S_SW56; end
            S_SW56: begin
                if (markceiling) begin cp_pi <= {24'd0, ceilingplane}; cp_start <= rw_x; cp_stop <= rw_stopx - 1; chkp_ret <= S_SW57; st <= S_CHKP; end
                else st <= S_SW58;
            end
            S_SW57: begin ceilingplane <= rv0[7:0]; st <= S_SW58; end
            S_SW58: begin
                if (markfloor) begin cp_pi <= {24'd0, floorplane}; cp_start <= rw_x; cp_stop <= rw_stopx - 1; chkp_ret <= S_SW59; st <= S_CHKP; end
                else st <= S_SW60;
            end
            S_SW59: begin floorplane <= rv0[7:0]; st <= S_SW60; end
            // texture records of the three textures (width mask, first column entry)
            S_SW60: begin if (midtexture != 0) `MRD(TEXINFO_BASE + (midtexture << 4) + TX_WIDTHMASK, S_SW61) else st <= S_SW63; end
            S_SW61: begin txm_mask <= mrd; `MRD(TEXINFO_BASE + (midtexture << 4) + TX_COLS, S_SW62) end
            S_SW62: begin txm_cols <= mrd; st <= S_SW63; end
            S_SW63: begin if (toptexture != 0) `MRD(TEXINFO_BASE + (toptexture << 4) + TX_WIDTHMASK, S_SW64) else st <= S_SW66; end
            S_SW64: begin txt_mask <= mrd; `MRD(TEXINFO_BASE + (toptexture << 4) + TX_COLS, S_SW65) end
            S_SW65: begin txt_cols <= mrd; st <= S_SW66; end
            S_SW66: begin if (bottomtexture != 0) `MRD(TEXINFO_BASE + (bottomtexture << 4) + TX_WIDTHMASK, S_SW67) else st <= S_SW69; end
            S_SW67: begin txb_mask <= mrd; `MRD(TEXINFO_BASE + (bottomtexture << 4) + TX_COLS, S_SW68) end
            S_SW68: begin txb_cols <= mrd; st <= S_SW69; end
            S_SW69: st <= S_RSL0;
            // ch09 §9.1 limits remembered for objects
            S_SW70: begin
                if (((d_sil & 2) || maskedtexture) && d_sprtop == NOCLIP) begin ci <= swr_start; st <= S_SW71; end
                else st <= S_SW73;
            end
            S_SW71: begin
                if (ci == rw_stopx) begin d_sprtop <= lastopening - swr_start; lastopening <= lastopening + rw_stopx - swr_start; st <= S_SW73; end
                else begin cc_q <= ceilingclip[ci[8:0]]; st <= S_SW72; end
            end
            S_SW72: begin `CLIPW(lastopening + ci - swr_start, cc_q) ci <= ci + 1; st <= S_SW71; end
            S_SW73: begin
                if (((d_sil & 1) || maskedtexture) && d_sprbot == NOCLIP) begin ci <= swr_start; st <= S_SW74; end
                else st <= S_SW76;
            end
            S_SW74: begin
                if (ci == rw_stopx) begin d_sprbot <= lastopening - swr_start; lastopening <= lastopening + rw_stopx - swr_start; st <= S_SW76; end
                else begin fc_q <= floorclip[ci[8:0]]; st <= S_SW75; end
            end
            S_SW75: begin `CLIPW(lastopening + ci - swr_start, fc_q) ci <= ci + 1; st <= S_SW74; end
            S_SW76: begin
                if (maskedtexture && !(d_sil & 2)) begin d_sil <= d_sil | 2; d_tsil <= 32'h80000000; end
                st <= S_SW77;
            end
            S_SW77: begin
                if (maskedtexture && !(d_sil & 1)) begin d_sil <= d_sil | 1; d_bsil <= 32'h7FFFFFFF; end
                st <= S_SW78;
            end
            S_SW78: begin
                dsm[ds_n[7:0]] <= {curline, d_x1, d_x2, d_scale1, d_scale2, rw_scalestep, d_sil, d_bsil, d_tsil, d_sprtop, d_sprbot, d_mtc};
                ds_n <= ds_n + 1; st <= swr_ret;
            end

            // ---- R_ScaleFromGlobalAngle (ch09 §5.2) sfga_ang -> rv0 ----
            S_SFGA: begin trig_q <= trig_rom[14'd4096 + sf_aa[31:19]]; st <= S_SFGA1; end
            S_SFGA1: begin sf_sinea <= trig_q; trig_q <= trig_rom[14'd4096 + sf_ab[31:19]]; st <= S_SFGA2; end
            S_SFGA2: begin mul_a <= projection; mul_b <= trig_q; st <= S_SFGA3; end
            S_SFGA3: begin sf_num <= `FIXMUL << detailshift; mul_a <= rw_distance; mul_b <= sf_sinea; st <= S_SFGA4; end
            S_SFGA4: begin
                if ($signed(`FIXMUL) > (asr(sf_num, 16))) `FDIV(sf_num, `FIXMUL, S_SFGA5)
                else begin rv0 <= 32'h00400000; st <= sfga_ret; end
            end
            S_SFGA5: begin
                if ($signed(rv0) > $signed(32'h00400000)) rv0 <= 32'h00400000;
                else if ($signed(rv0) < 256) rv0 <= 256;
                st <= sfga_ret;
            end
            // ---- R_PointToDist(sg_v1x, sg_v1y) (ch02 §7) -> rv0 ----
            S_PTD: begin
                if ($signed(fsize(sg_v1y - viewy)) > $signed(fsize(sg_v1x - viewx))) begin ptd_dx <= fsize(sg_v1y - viewy); ptd_dy <= fsize(sg_v1x - viewx); end
                else begin ptd_dx <= fsize(sg_v1x - viewx); ptd_dy <= fsize(sg_v1y - viewy); end
                st <= S_PTD1;
            end
            S_PTD1: begin
                if (ptd_dx == 0 && ptd_dy == 0) begin rv0 <= 0; st <= ptd_ret; end
                else `FDIV(ptd_dy, ptd_dx, S_PTD2)
            end
            S_PTD2: begin
                if ($signed(rv0) < 0) atan_q <= atan_rom[0];
                else if ((asr(rv0, 5)) > 2048) atan_q <= atan_rom[2048];
                else atan_q <= atan_rom[rv0[16:5]];
                st <= S_PTD3;
            end
            S_PTD3: begin trig_q <= trig_rom[14'd4096 + ptd_ang[31:19]]; st <= S_PTD4; end
            S_PTD4: `FDIV(ptd_dx, trig_q, S_PTD5)
            S_PTD5: st <= ptd_ret;

            // ---- R_RenderSegLoop (ch09 §5.4) ----
            S_RSL0: begin
                if ($signed(rw_x) >= $signed(rw_stopx)) st <= S_SW70;
                else begin cc_q <= ceilingclip[rw_x[8:0]]; fc_q <= floorclip[rw_x[8:0]]; st <= S_RSL1; end
            end
            S_RSL1: begin
                sl_yl <= w_yl; sl_yh <= w_yh; sl_cc <= w_cc; sl_fc <= w_fc;
                if (markceiling && $signed(w_cc + 1) <= $signed(w_cbot)) begin
                    vtop[cpl_base + rw_x + 1] <= w_cc[7:0] + 8'd1;
                    vbot[cpl_base + rw_x + 1] <= w_cbot[7:0];
                end
                st <= S_RSL2;
            end
            S_RSL2: begin
                if (markfloor && $signed(w_ftop) <= $signed(w_fc - 1)) begin
                    vtop[fpl_base + rw_x + 1] <= w_ftop[7:0];
                    vbot[fpl_base + rw_x + 1] <= w_fc[7:0] - 8'd1;
                end
                if (segtextured) begin xtva_q <= xtva[rw_x[8:0]]; st <= S_RSL3; end
                else st <= S_RSL8;
            end
            S_RSL3: begin trig_q <= trig_rom[rsl_ang[31:19]]; st <= S_RSL4; end
            S_RSL4: begin mul_a <= trig_q; mul_b <= rw_distance; st <= S_RSL5; end
            S_RSL5: begin
                sl_tcol <= asr(rw_offset - `FIXMUL, 16);
                dc_cmap <= (fixedcmap != 0) ? fixedcmap[7:0] : lightc(walllight, dsl[idx47(rw_scale)]);
                dc_x <= rw_x; dc_tr <= 2'd0;
                if (rw_scale == 0) begin dc_iscale <= 32'hFFFFFFFF; st <= S_RSL8; end
                else if (rw_scale[31]) begin dc_iscale <= 32'd1; st <= S_RSL8; end
                else `DIVS({32'd0, 32'hFFFFFFFF}, rw_scale, S_RSL6)
            end
            S_RSL6: begin dc_iscale <= div_q[31:0]; st <= S_RSL8; end
            S_RSL8: begin
                if (midtexture != 0) begin
                    dc_yl <= sl_yl; dc_yh <= sl_yh; dc_texturemid <= rw_midtexturemid;
                    gc_mask <= txm_mask; gc_cols <= txm_cols; gc_col <= sl_tcol; gc_ret <= S_RSL9; st <= S_GC;
                end else st <= S_RSL10;
            end
            S_RSL9: begin dc_ret <= S_RSL9B; st <= S_DC; end
            S_RSL9B: begin ceilingclip[rw_x[8:0]] <= viewheight[15:0]; floorclip[rw_x[8:0]] <= 16'hFFFF; st <= S_RSLN; end
            S_RSL10: begin
                if (toptexture != 0) begin
                    sl_mid <= (asr(pixhigh, 12) >= $signed(sl_fc)) ? sl_fc - 1 : (asr(pixhigh, 12));
                    pixhigh <= pixhigh + pixhighstep; st <= S_RSL11;
                end else begin
                    if (markceiling) begin ceilingclip[rw_x[8:0]] <= sl_yl[15:0] - 16'd1; sl_cc <= sl_yl - 1; end
                    st <= S_RSL13;
                end
            end
            S_RSL11: begin
                if ($signed(sl_mid) >= $signed(sl_yl)) begin
                    dc_yl <= sl_yl; dc_yh <= sl_mid; dc_texturemid <= rw_toptexturemid;
                    gc_mask <= txt_mask; gc_cols <= txt_cols; gc_col <= sl_tcol; gc_ret <= S_RSL12; st <= S_GC;
                end else begin ceilingclip[rw_x[8:0]] <= sl_yl[15:0] - 16'd1; sl_cc <= sl_yl - 1; st <= S_RSL13; end
            end
            S_RSL12: begin dc_ret <= S_RSL12B; st <= S_DC; end
            S_RSL12B: begin ceilingclip[rw_x[8:0]] <= sl_mid[15:0]; sl_cc <= sl_mid; st <= S_RSL13; end
            S_RSL13: begin
                if (bottomtexture != 0) begin
                    sl_mid <= (asr(pixlow + 32'd4095, 12) <= $signed(sl_cc)) ? sl_cc + 1 : (asr(pixlow + 32'd4095, 12));
                    pixlow <= pixlow + pixlowstep; st <= S_RSL14;
                end else begin
                    if (markfloor) floorclip[rw_x[8:0]] <= sl_yh[15:0] + 16'd1;
                    st <= S_RSL16;
                end
            end
            S_RSL14: begin
                if ($signed(sl_mid) <= $signed(sl_yh)) begin
                    dc_yl <= sl_mid; dc_yh <= sl_yh; dc_texturemid <= rw_bottomtexturemid;
                    gc_mask <= txb_mask; gc_cols <= txb_cols; gc_col <= sl_tcol; gc_ret <= S_RSL15; st <= S_GC;
                end else begin floorclip[rw_x[8:0]] <= sl_yh[15:0] + 16'd1; st <= S_RSL16; end
            end
            S_RSL15: begin dc_ret <= S_RSL15B; st <= S_DC; end
            S_RSL15B: begin floorclip[rw_x[8:0]] <= sl_mid[15:0]; st <= S_RSL16; end
            S_RSL16: begin
                if (maskedtexture) `CLIPW(maskedtexturecol + rw_x, sl_tcol[15:0])
                st <= S_RSLN;
            end
            S_RSLN: begin
                rw_scale <= rw_scale + rw_scalestep; topfrac <= topfrac + topstep; bottomfrac <= bottomfrac + bottomstep;
                rw_x <= rw_x + 1; st <= S_RSL0;
            end
            // ---- R_GetColumn (ch09 §7): gc_col of the texture (gc_mask, gc_cols) -> dc_src, dc_srcend ----
            S_GC: begin gc_a <= gc_cols + ((gc_col & gc_mask) << 1); `MRD(gc_cols + ((gc_col & gc_mask) << 1) + 1, S_GC1) end
            S_GC1: begin dc_srcend <= mrd; `MRD(gc_a, S_GC2) end
            S_GC2: begin dc_src <= mrd[31] ? {1'b0, mrd[30:0]} : mrd + 3; st <= gc_ret; end
