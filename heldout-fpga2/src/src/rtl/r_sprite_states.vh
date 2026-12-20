// r_sprite_states.vh -- objects (ch09 §8, §9), walls with holes (§10), weapon pictures (§11).
            // ---- R_ProjectSprite(th) (ch09 §8.1, §8.2) ----
            S_PSPR: `MRD(th + MO_X, S_PS1)
            S_PS1: begin ps_mx <= mrd; tr_x <= mrd - viewx; `MRD(th + MO_Y, S_PS2) end
            S_PS2: begin ps_my <= mrd; tr_y <= mrd - viewy; mul_a <= tr_x; mul_b <= viewcos; st <= S_PS3; end
            S_PS3: begin ps_gxt <= `FIXMUL; mul_a <= tr_y; mul_b <= viewsin; st <= S_PS4; end
            S_PS4: begin ps_tz <= ps_gxt + `FIXMUL; st <= S_PS5; end
            S_PS5: begin
                if ($signed(ps_tz) < $signed(32'h00040000)) st <= pspr_ret;
                else `FDIV(projection, ps_tz, S_PS6)
            end
            S_PS6: begin ps_xscale <= rv0; mul_a <= tr_x; mul_b <= viewsin; st <= S_PS7; end
            S_PS7: begin ps_gxt <= 32'd0 - `FIXMUL; mul_a <= tr_y; mul_b <= viewcos; st <= S_PS8; end
            S_PS8: begin ps_tx <= 32'd0 - (`FIXMUL + ps_gxt); st <= S_PS9; end
            S_PS9: begin
                if ($signed(fsize(ps_tx)) > $signed(ps_tz << 2)) st <= pspr_ret;
                else `MRD(th + MO_SPRITE, S_PS10)
            end
            S_PS10: begin
                ps_sprite <= mrd;
                if (mrd >= NUMSPRITES) `RFATAL(8'h40)
                else `MRD(SPRDEF_BASE + mrd * 464 + SF_NUMFRAMES, S_PS11)
            end
            S_PS11: begin ps_nf <= mrd; `MRD(th + MO_FRAME, S_PS12) end
            S_PS12: begin
                ps_frame <= mrd;
                if ($signed({17'd0, mrd[14:0]}) >= $signed(ps_nf)) `RFATAL(8'h41)
                else begin
                    ps_sf <= SPRDEF_BASE + ps_sprite * 464 + (mrd[14:0] << 4);
                    `MRD(SPRDEF_BASE + ps_sprite * 464 + (mrd[14:0] << 4) + SF_ROTATE, S_PS13)
                end
            end
            S_PS13: begin
                if (mrd == 1) `PTOA(ps_mx, ps_my, S_PS14)
                else begin ps_rot <= 0; st <= S_PS15B; end
            end
            S_PS14: `MRD(th + MO_ANGLE, S_PS15)
            S_PS15: begin ps_rot <= (rv0 - mrd + 32'h90000000) >> 29; st <= S_PS15B; end
            S_PS15B: `MRD(ps_sf + SF_LUMP + ps_rot, S_PS16)
            S_PS16: begin ps_lump <= mrd; `MRD(ps_sf + SF_FLIP, S_PS17) end
            S_PS17: begin ps_flip <= (mrd >> ps_rot) & 1; li_lump <= ps_lump; li_ret <= S_PS18; st <= S_LINFO; end
            S_PS18: begin ps_pb <= li_pos; `R32(li_pos, S_PS19) end
            S_PS19: begin ps_swidth <= sx16(r32_q[15:0]) << 16; `R32(ps_pb + 4, S_PS20) end
            S_PS20: begin ps_tx <= ps_tx - (sx16(r32_q[15:0]) << 16); ps_stopoff <= sx16(r32_q[31:16]) << 16; st <= S_PS22; end
            S_PS22: begin mul_a <= ps_tx; mul_b <= ps_xscale; st <= S_PS23; end
            S_PS23: begin
                if (asr(centerxfrac + `FIXMUL, 16) > $signed(viewwidth)) st <= pspr_ret;
                else begin ps_x1 <= asr(centerxfrac + `FIXMUL, 16); ps_tx <= ps_tx + ps_swidth; st <= S_PS25; end
            end
            S_PS25: begin mul_a <= ps_tx; mul_b <= ps_xscale; st <= S_PS26; end
            S_PS26: begin
                if ($signed(asr(centerxfrac + `FIXMUL, 16) - 1) < 0) st <= pspr_ret;
                else begin
                    ps_x2 <= (asr(centerxfrac + `FIXMUL, 16)) - 1;
                    ps_vi <= (num_vissprites < 128) ? num_vissprites : 128;
                    if (num_vissprites < 128) num_vissprites <= num_vissprites + 1;
                    `MRD(th + MO_FLAGS, S_PS28)
                end
            end
            S_PS28: begin vis_flags <= mrd; `MRD(th + MO_Z, S_PS29) end
            S_PS29: begin
                vis_gz <= mrd; vis_gzt <= mrd + ps_stopoff; vis_texturemid <= mrd + ps_stopoff - viewz;
                vis_gx <= ps_mx; vis_gy <= ps_my; vis_scale <= ps_xscale << detailshift;
                vis_x1 <= ($signed(ps_x1) < 0) ? 0 : ps_x1;
                vis_x2 <= ($signed(ps_x2) >= $signed(viewwidth)) ? viewwidth - 1 : ps_x2;
                `FDIV(32'd65536, ps_xscale, S_PS31)
            end
            S_PS31: begin
                if (ps_flip[0]) begin vis_startfrac <= ps_swidth - 1; vis_xiscale <= 32'd0 - rv0; end
                else begin vis_startfrac <= 0; vis_xiscale <= rv0; end
                st <= S_PS32;
            end
            S_PS32: begin
                if ($signed(vis_x1) > $signed(ps_x1)) begin mul_a <= vis_xiscale; mul_b <= vis_x1 - ps_x1; st <= S_PS33; end
                else st <= S_PS34;
            end
            S_PS33: begin vis_startfrac <= vis_startfrac + mul_p[31:0]; st <= S_PS34; end
            S_PS34: begin
                vis_patch <= ps_lump;
                if (vis_flags & MF_SHADOWED) vis_cm <= 32'hFFFFFFFF;
                else if (fixedcmap != 0) vis_cm <= fixedcmap;
                else if (ps_frame & 32'h8000) vis_cm <= 0;
                else vis_cm <= {24'd0, lightc(spritelight, dsl[idx47s(asr(ps_xscale, (12 - detailshift)))])};
                st <= S_PS35;
            end
            S_PS35: begin
                vsm[ps_vi[7:0]] <= vis_pack; vsscale[ps_vi[7:0]] <= vis_scale;
                st <= pspr_ret;
            end

            // ---- R_DrawMasked (ch09 §9.2, §13 steps 4..6) ----
            S_DM: begin si_n <= 0; used <= 128'd0; st <= S_SORT1; end
            S_SORT1: begin
                if (si_n == num_vissprites) begin si_n <= 0; st <= S_DM3; end
                else begin best_none <= 1'b1; si_i <= 0; st <= S_SORT2; end
            end
            S_SORT2: begin
                if (si_i == num_vissprites) begin used[best[6:0]] <= 1'b1; vsorted[si_n[6:0]] <= best[7:0]; si_n <= si_n + 1; st <= S_SORT1; end
                else begin vss_q <= vsscale[si_i[7:0]]; st <= S_SORT3; end
            end
            S_SORT3: begin
                if (!used[si_i[6:0]] && (best_none || $signed(vss_q) < $signed(bestscale))) begin bestscale <= vss_q; best <= si_i; best_none <= 1'b0; end
                si_i <= si_i + 1; st <= S_SORT2;
            end
            S_DM3: begin
                if (si_n == num_vissprites) begin dm_i <= ds_n; st <= S_DM6; end
                else begin vso_q <= vsorted[si_n[6:0]]; st <= S_DM4; end
            end
            S_DM4: begin vs_idx <= {24'd0, vso_q}; dspr_ret <= S_DM5; st <= S_DSPR; end
            S_DM5: begin si_n <= si_n + 1; st <= S_DM3; end
            S_DM6: begin
                if (dm_i == 0) st <= S_DPS;
                else begin dsq <= dsm[dm_i[7:0] - 1]; dm_i <= dm_i - 1; st <= S_DM7; end
            end
            S_DM7: begin
                {dq_curline, dq_x1, dq_x2, dq_scale1, dq_scale2, dq_scalestep, dq_sil, dq_bsil, dq_tsil, dq_sprtop, dq_sprbot, dq_mtc} <= dsq;
                if (dsq[31:0] != NOCLIP) st <= S_DM8; else st <= S_DM6;
            end
            S_DM8: begin rm_x1 <= dq_x1; rm_x2 <= dq_x2; rms_ret <= S_DM6; st <= S_RMS; end

            // ---- R_DrawSprite(vs_idx) (ch09 §9.2) ----
            S_DSPR: begin vsq <= vsm[vs_idx[7:0]]; st <= S_DSPR1; end
            S_DSPR1: begin
                {vis_x1, vis_x2, vis_gx, vis_gy, vis_gz, vis_gzt, vis_startfrac, vis_scale, vis_xiscale, vis_texturemid, vis_patch, vis_cm, vis_flags} <= vsq;
                ci <= vsq[415:384]; st <= S_DSPR2;
            end
            S_DSPR2: begin
                if ($signed(ci) > $signed(vis_x2)) begin dr_i <= ds_n; st <= S_DSPR4; end
                else begin `CLIPW(SPRCLIP_BOT + ci, 16'hFFFE) st <= S_DSPR2B; end
            end
            S_DSPR2B: begin `CLIPW(SPRCLIP_TOP + ci, 16'hFFFE) ci <= ci + 1; st <= S_DSPR2; end
            S_DSPR4: begin
                if (dr_i == 0) begin ci <= vis_x1; st <= S_DSPR21; end
                else begin dsq <= dsm[dr_i[7:0] - 1]; dr_i <= dr_i - 1; st <= S_DSPR5; end
            end
            S_DSPR5: begin
                {dq_curline, dq_x1, dq_x2, dq_scale1, dq_scale2, dq_scalestep, dq_sil, dq_bsil, dq_tsil, dq_sprtop, dq_sprbot, dq_mtc} <= dsq;
                st <= S_DSPR5B;
            end
            S_DSPR5B: begin
                if ($signed(dq_x1) > $signed(vis_x2) || $signed(dq_x2) < $signed(vis_x1) || (dq_sil == 0 && dq_mtc == NOCLIP)) st <= S_DSPR4;
                else begin
                    rm_x1 <= ($signed(dq_x1) < $signed(vis_x1)) ? vis_x1 : dq_x1;
                    rm_x2 <= ($signed(dq_x2) > $signed(vis_x2)) ? vis_x2 : dq_x2;
                    if ($signed(dq_hiscale) < $signed(vis_scale)) st <= S_DSPR7B;       // behind the wall piece
                    else if ($signed(dq_loscale) < $signed(vis_scale)) `MRD(dq_curline + SG_V1X, S_DSPR6)
                    else st <= S_DSPR8;
                end
            end
            S_DSPR6: begin pos_x <= vis_gx; pos_y <= vis_gy; pos_lx <= mrd; `MRD(dq_curline + SG_V1Y, S_DSPR6B) end
            S_DSPR6B: begin pos_ly <= mrd; `MRD(dq_curline + SG_V2X, S_DSPR6C) end
            S_DSPR6C: begin pos_ldx <= mrd - pos_lx; `MRD(dq_curline + SG_V2Y, S_DSPR6D) end
            S_DSPR6D: begin pos_ldy <= mrd - pos_ly; `CALL(S_POS, S_DSPR7) end
            S_DSPR7: begin if (rv0 == 0) st <= S_DSPR7B; else st <= S_DSPR8; end
            S_DSPR7B: begin
                if (dq_mtc != NOCLIP) begin rms_ret <= S_DSPR4; st <= S_RMS; end
                else st <= S_DSPR4;
            end
            S_DSPR8: begin
                dr_sil <= dq_sil & (($signed(vis_gz) >= $signed(dq_bsil)) ? 32'hFFFFFFFE : 32'hFFFFFFFF)
                                 & (($signed(vis_gzt) <= $signed(dq_tsil)) ? 32'hFFFFFFFD : 32'hFFFFFFFF);
                ci <= rm_x1; st <= S_DSPR9;
            end
            S_DSPR9: begin
                if ($signed(ci) > $signed(rm_x2)) st <= S_DSPR4;
                else if (dr_sil & 1) begin cmq <= clipmem[cidx(SPRCLIP_BOT + ci)]; st <= S_DSPR10; end
                else st <= S_DSPR12;
            end
            S_DSPR10: begin if (cmq == 16'hFFFE) begin cmq <= clipmem[cidx(dq_sprbot + ci)]; st <= S_DSPR11; end else st <= S_DSPR12; end
            S_DSPR11: begin `CLIPW(SPRCLIP_BOT + ci, cmq) st <= S_DSPR12; end
            S_DSPR12: begin
                if (dr_sil & 2) begin cmq <= clipmem[cidx(SPRCLIP_TOP + ci)]; st <= S_DSPR13; end
                else st <= S_DSPR15;
            end
            S_DSPR13: begin if (cmq == 16'hFFFE) begin cmq <= clipmem[cidx(dq_sprtop + ci)]; st <= S_DSPR14; end else st <= S_DSPR15; end
            S_DSPR14: begin `CLIPW(SPRCLIP_TOP + ci, cmq) st <= S_DSPR15; end
            S_DSPR15: begin ci <= ci + 1; st <= S_DSPR9; end
            S_DSPR21: begin
                if ($signed(ci) > $signed(vis_x2)) begin mfloorclip <= SPRCLIP_BOT; mceilingclip <= SPRCLIP_TOP; dvs_ret <= dspr_ret; st <= S_DVS; end
                else begin cmq <= clipmem[cidx(SPRCLIP_BOT + ci)]; st <= S_DSPR22; end
            end
            S_DSPR22: begin if (cmq == 16'hFFFE) `CLIPW(SPRCLIP_BOT + ci, viewheight[15:0]) st <= S_DSPR23; end
            S_DSPR23: begin cmq <= clipmem[cidx(SPRCLIP_TOP + ci)]; st <= S_DSPR24; end
            S_DSPR24: begin if (cmq == 16'hFFFE) `CLIPW(SPRCLIP_TOP + ci, 16'hFFFF) ci <= ci + 1; st <= S_DSPR21; end

            // ---- R_RenderMaskedSegRange(dq_*, rm_x1, rm_x2) (ch09 §10) ----
            S_RMS: `MRD(dq_curline + SG_FRONTSEC, S_RMS1)
            S_RMS1: begin rm_fs <= mrd; `MRD(dq_curline + SG_BACKSEC, S_RMS2) end
            S_RMS2: begin rm_bs <= mrd; `MRD(dq_curline + SG_SIDE, S_RMS3) end
            S_RMS3: begin rm_side <= mrd; `MRD(mrd + SD_MIDTEX, S_RMS4) end
            S_RMS4: `TEXTRANS(mrd, S_RMS5)
            S_RMS5: begin rm_tex <= mrd; `MRD(rm_fs + SEC_LIGHT, S_RMS6) end
            S_RMS6: begin rm_light <= (asr(mrd, 4)) + extralight; `MRD(dq_curline + SG_V1X, S_RMS7) end
            S_RMS7: begin rm_v1x <= mrd; `MRD(dq_curline + SG_V1Y, S_RMS8) end
            S_RMS8: begin rm_v1y <= mrd; `MRD(dq_curline + SG_V2X, S_RMS9) end
            S_RMS9: begin rm_v2x <= mrd; `MRD(dq_curline + SG_V2Y, S_RMS10) end
            S_RMS10: begin
                walllight <= clamp15(rm_light - ((rm_v1y == mrd) ? 1 : 0) + ((rm_v1y != mrd && rm_v1x == rm_v2x) ? 1 : 0));
                mul_a <= rm_x1 - dq_x1; mul_b <= dq_scalestep; st <= S_RMS12;
            end
            S_RMS12: begin
                spryscale <= dq_scale1 + mul_p[31:0]; mfloorclip <= dq_sprbot; mceilingclip <= dq_sprtop;
                `MRD(dq_curline + SG_LINE, S_RMS13)
            end
            S_RMS13: `MRD(mrd + LN_FLAGS, S_RMS14)
            S_RMS14: begin rm_peg <= mrd[4]; `MRD(rm_fs + SEC_FLOORH, S_RMS15) end
            S_RMS15: begin rm_ffl <= mrd; `MRD(rm_bs + SEC_FLOORH, S_RMS16) end
            S_RMS16: begin rm_bfl <= mrd; `MRD(rm_fs + SEC_CEILH, S_RMS17) end
            S_RMS17: begin rm_fce <= mrd; `MRD(rm_bs + SEC_CEILH, S_RMS18) end
            S_RMS18: begin rm_bce <= mrd; `MRD(TEXINFO_BASE + (rm_tex << 4) + TX_HEIGHT, S_RMS19) end
            S_RMS19: begin
                if (rm_peg) rm_mid <= (($signed(rm_ffl) > $signed(rm_bfl)) ? rm_ffl : rm_bfl) + (mrd << 16) - viewz;
                else rm_mid <= (($signed(rm_fce) < $signed(rm_bce)) ? rm_fce : rm_bce) - viewz;
                `MRD(rm_side + SD_ROWOFS, S_RMS20)
            end
            S_RMS20: begin dc_texturemid <= rm_mid + mrd; dc_tr <= 2'd0; `MRD(TEXINFO_BASE + (rm_tex << 4) + TX_COMPOSITE, S_RMS21) end
            S_RMS21: begin rm_comp <= mrd; `MRD(TEXINFO_BASE + (rm_tex << 4) + TX_COMPSIZE, S_RMS22) end
            S_RMS22: begin rm_compend <= rm_comp + mrd; `MRD(TEXINFO_BASE + (rm_tex << 4) + TX_WIDTHMASK, S_RMS23) end
            S_RMS23: begin rm_mask <= mrd; `MRD(TEXINFO_BASE + (rm_tex << 4) + TX_COLS, S_RMS24) end
            S_RMS24: begin rm_cols <= mrd; dc_x <= rm_x1; st <= S_RMS25; end
            S_RMS25: begin
                if ($signed(dc_x) > $signed(rm_x2)) st <= rms_ret;
                else begin cmq <= clipmem[cidx(dq_mtc + dc_x)]; st <= S_RMS26; end
            end
            S_RMS26: begin
                if (cmq != 16'h7FFF) begin
                    dc_cmap <= (fixedcmap != 0) ? fixedcmap[7:0] : lightc(walllight, dsl[idx47(spryscale)]);
                    mul_a <= dc_texturemid; mul_b <= spryscale; rm_col <= sx16(cmq); st <= S_RMS27;
                end else st <= S_RMS40;
            end
            S_RMS27: begin
                sprtopscreen <= centeryfrac - `FIXMUL;
                if (spryscale == 0) begin dc_iscale <= 32'hFFFFFFFF; st <= S_RMS29; end
                else if (spryscale[31]) begin dc_iscale <= 32'd1; st <= S_RMS29; end
                else `DIVS({32'd0, 32'hFFFFFFFF}, spryscale, S_RMS28)
            end
            S_RMS28: begin dc_iscale <= div_q[31:0]; st <= S_RMS29; end
            S_RMS29: begin gc_a <= rm_cols + ((rm_col & rm_mask) << 1); `MRD(rm_cols + ((rm_col & rm_mask) << 1) + 1, S_RMS30) end
            S_RMS30: begin rm_w1 <= mrd; `MRD(gc_a, S_RMS31) end
            S_RMS31: begin
                dmc_ret <= S_RMS32; dmc_fuzz <= 1'b0;
                if (mrd[31]) begin
                    if ({1'b0, mrd[30:0]} != rm_comp) begin dmc_post <= {1'b0, mrd[30:0]} - 3; dmc_limit <= rm_compend; dmc_srcend <= 32'hFFFFFFFF; st <= S_DMC; end
                    else st <= S_RMS32;
                end else begin dmc_post <= mrd; dmc_limit <= 32'hFFFFFFFF; dmc_srcend <= rm_w1; st <= S_DMC; end
            end
            S_RMS32: begin `CLIPW(dq_mtc + dc_x, 16'h7FFF) st <= S_RMS40; end
            S_RMS40: begin spryscale <= spryscale + dq_scalestep; dc_x <= dc_x + 1; st <= S_RMS25; end

            // ---- R_DrawVisSprite(vis_*) (ch09 §8.3) ----
            S_DVS: begin li_lump <= vis_patch; li_ret <= S_DVS1; st <= S_LINFO; end
            S_DVS1: begin
                dvs_pb <= li_pos; dvs_pend <= li_pos + li_len; dvs_fuzz <= vis_cm[31];
                dc_cmap <= vis_cm[31] ? 8'd0 : vis_cm[7:0];
                dc_tr <= vis_cm[31] ? 2'd0 : vis_flags[27:26];
                dc_iscale <= asr(fsize(vis_xiscale), detailshift);
                dc_texturemid <= vis_texturemid; dvs_frac <= vis_startfrac; spryscale <= vis_scale;
                mul_a <= vis_texturemid; mul_b <= vis_scale; st <= S_DVS2;
            end
            S_DVS2: begin sprtopscreen <= centeryfrac - `FIXMUL; `R32(dvs_pb, S_DVS3) end
            S_DVS3: begin dvs_width <= sx16(r32_q[15:0]); dc_x <= vis_x1; st <= S_DVS4; end
            S_DVS4: begin
                if ($signed(dc_x) > $signed(vis_x2)) st <= dvs_ret;
                else if ($signed(dvs_frac) < 0 || asr(dvs_frac, 16) >= $signed(dvs_width)) `RFATAL(8'h42)
                else `R32(dvs_pb + 8 + ((asr(dvs_frac, 16)) << 2), S_DVS5)
            end
            S_DVS5: begin
                dmc_post <= dvs_pb + r32_q; dmc_limit <= dvs_pend; dmc_srcend <= dvs_pend; dmc_fuzz <= dvs_fuzz;
                dmc_ret <= S_DVS6; st <= S_DMC;
            end
            S_DVS6: begin dc_x <= dc_x + 1; dvs_frac <= dvs_frac + vis_xiscale; st <= S_DVS4; end

            // ---- R_DrawMaskedColumn(dmc_post, dmc_limit, dmc_srcend, dmc_fuzz) (ch09 §8.3) ----
            S_DMC: begin dmc_base <= dc_texturemid; st <= S_DMC1; end
            S_DMC1: begin
                if (dmc_post >= dmc_limit) begin dc_texturemid <= dmc_base; st <= dmc_ret; end
                else `GB(dmc_post, S_DMC2)
            end
            S_DMC2: begin
                if (gb == 8'hFF) begin dc_texturemid <= dmc_base; st <= dmc_ret; end
                else begin dmc_top <= {24'd0, gb}; `GB(dmc_post + 1, S_DMC3) end
            end
            S_DMC3: begin dmc_len <= {24'd0, gb}; mul_a <= spryscale; mul_b <= dmc_top; st <= S_DMC4; end
            S_DMC4: begin dmc_ts <= sprtopscreen + mul_p[31:0]; mul_b <= dmc_len; st <= S_DMC5; end
            S_DMC5: begin
                dc_yl <= asr(dmc_ts + 32'd65535, 16);
                dc_yh <= asr(dmc_ts + mul_p[31:0] - 32'd1, 16);
                cmq <= clipmem[cidx(mfloorclip + dc_x)]; st <= S_DMC6;
            end
            S_DMC6: begin
                if ($signed(dc_yh) >= $signed(sx16(cmq))) dc_yh <= sx16(cmq) - 1;
                cmq <= clipmem[cidx(mceilingclip + dc_x)]; st <= S_DMC7;
            end
            S_DMC7: begin if ($signed(dc_yl) <= $signed(sx16(cmq))) dc_yl <= sx16(cmq) + 1; st <= S_DMC8; end
            S_DMC8: begin
                if ($signed(dc_yl) <= $signed(dc_yh)) begin
                    dc_src <= dmc_post + 3; dc_srcend <= dmc_srcend; dc_texturemid <= dmc_base - (dmc_top << 16);
                    dc_ret <= S_DMC9; st <= dmc_fuzz ? S_FZ : S_DC;
                end else st <= S_DMC9;
            end
            S_DMC9: begin dmc_post <= dmc_post + dmc_len + 4; st <= S_DMC1; end

            // ---- R_DrawPlayerSprites (ch09 §11) ----
            S_DPS: `MRD(rp_player + P_MO, S_DPS1)
            S_DPS1: `MRD(mrd + MO_SUBSEC, S_DPS2)
            S_DPS2: `MRD(mrd + SS_SECTOR, S_DPS3)
            S_DPS3: `MRD(mrd + SEC_LIGHT, S_DPS4)
            S_DPS4: begin
                spritelight <= clamp15((asr(mrd, 4)) + extralight);
                mfloorclip <= SCREENHEIGHTARRAY; mceilingclip <= NEGONEARRAY; pp_k <= 0;
                `MRD(rp_player + P_PSP0_STATE, S_DPS5)
            end
            S_DPS5: begin
                if (mrd != 0) begin pp_state <= mrd; `MRD(rp_player + (pp_k ? P_PSP1_SX : P_PSP0_SX), S_DPS6) end
                else st <= S_DPS8;
            end
            S_DPS6: begin pp_sx <= mrd; `MRD(rp_player + (pp_k ? P_PSP1_SY : P_PSP0_SY), S_DPS7) end
            S_DPS7: begin pp_sy <= mrd; st <= S_PSP; end
            S_DPS8: begin
                mfloorclip <= SCREENHEIGHTARRAY; mceilingclip <= NEGONEARRAY;
                if (pp_k) st <= S_DONE;
                else begin pp_k <= 1'b1; `MRD(rp_player + P_PSP1_STATE, S_DPS5) end
            end
            // R_DrawPSprite(pp_state, pp_sx, pp_sy)
            // TODO(render-rtl): sprite/frame come from this module's copy of states.memh; DEHACKED patches
            //                   applied by the engine to its own state table are not seen here.
            S_PSP: begin stt_q <= stt_rom[{pp_state[9:0], 3'd0}]; st <= S_PSP1; end
            S_PSP1: begin pp_sprite <= stt_q; stt_q <= stt_rom[{pp_state[9:0], 3'd1}]; st <= S_PSP2; end
            S_PSP2: begin
                pp_frame <= stt_q;
                if (pp_sprite >= NUMSPRITES) `RFATAL(8'h43)
                else `MRD(SPRDEF_BASE + pp_sprite * 464 + SF_NUMFRAMES, S_PSP3)
            end
            S_PSP3: begin
                if ($signed({17'd0, pp_frame[14:0]}) >= $signed(mrd)) `RFATAL(8'h44)
                else begin
                    ps_sf <= SPRDEF_BASE + pp_sprite * 464 + (pp_frame[14:0] << 4);
                    `MRD(SPRDEF_BASE + pp_sprite * 464 + (pp_frame[14:0] << 4) + SF_LUMP, S_PSP4)
                end
            end
            S_PSP4: begin ps_lump <= mrd; `MRD(ps_sf + SF_FLIP, S_PSP5) end
            S_PSP5: begin ps_flip <= mrd & 1; li_lump <= ps_lump; li_ret <= S_PSP6; st <= S_LINFO; end
            S_PSP6: begin ps_pb <= li_pos; `R32(li_pos, S_PSP7) end
            S_PSP7: begin ps_swidth <= sx16(r32_q[15:0]) << 16; `R32(ps_pb + 4, S_PSP8) end
            S_PSP8: begin
                ps_tx <= pp_sx - 32'h00A00000 - (sx16(r32_q[15:0]) << 16); ps_stopoff <= sx16(r32_q[31:16]) << 16;
                st <= S_PSP9;
            end
            S_PSP9: begin mul_a <= ps_tx; mul_b <= pspritescale; st <= S_PSP10; end
            S_PSP10: begin
                if (asr(centerxfrac + `FIXMUL, 16) > $signed(viewwidth)) st <= S_DPS8;
                else begin ps_x1 <= asr(centerxfrac + `FIXMUL, 16); ps_tx <= ps_tx + ps_swidth; st <= S_PSP11; end
            end
            S_PSP11: begin mul_a <= ps_tx; mul_b <= pspritescale; st <= S_PSP12; end
            S_PSP12: begin
                if ($signed(asr(centerxfrac + `FIXMUL, 16) - 1) < 0) st <= S_DPS8;
                else begin
                    ps_x2 <= (asr(centerxfrac + `FIXMUL, 16)) - 1;
                    vis_flags <= 0;
                    vis_texturemid <= 32'h00648000 - (pp_sy - ps_stopoff);
                    vis_x1 <= ($signed(ps_x1) < 0) ? 0 : ps_x1;
                    vis_scale <= pspritescale << detailshift;
                    if (ps_flip[0]) begin vis_xiscale <= 32'd0 - pspriteiscale; vis_startfrac <= ps_swidth - 1; end
                    else begin vis_xiscale <= pspriteiscale; vis_startfrac <= 0; end
                    st <= S_PSP13;
                end
            end
            S_PSP13: begin
                vis_x2 <= ($signed(ps_x2) >= $signed(viewwidth)) ? viewwidth - 1 : ps_x2;
                if ($signed(vis_x1) > $signed(ps_x1)) begin mul_a <= vis_xiscale; mul_b <= vis_x1 - ps_x1; st <= S_PSP14; end
                else st <= S_PSP15;
            end
            S_PSP14: begin vis_startfrac <= vis_startfrac + mul_p[31:0]; st <= S_PSP15; end
            S_PSP15: begin vis_patch <= ps_lump; `MRD(rp_player + P_POWERS + 2, S_PSP16) end
            S_PSP16: begin
                if ($signed(mrd) > 128 || (mrd & 8)) vis_cm <= 32'hFFFFFFFF;
                else if (fixedcmap != 0) vis_cm <= fixedcmap;
                else if (pp_frame & 32'h8000) vis_cm <= 0;
                else vis_cm <= {24'd0, lightc(spritelight, dsl[47])};
                dvs_ret <= S_DPS8; st <= S_DVS;
            end
