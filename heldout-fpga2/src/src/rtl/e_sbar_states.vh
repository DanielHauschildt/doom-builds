// e_sbar_states.vh -- status bar drawing (10 §1; ST_Drawer). Entered from D_Display after the view, exits to S_HU.
// Progress: complete drawing / every other picture (10 §1.2), restore from the empty bar, holes in the arms panel: done.
            S_SB: begin
                sb_pl <= PLAYERS_BASE + (consoleplayer << 7);
                // 10 §1.2 complete drawing: after ST_Start, melt, automap opened, second picture after a help page
                // (the full-screen trigger can't happen: the view size is fixed at 9)
                sb_full <= sb_first || fl_wipe || (sb_hs2 && !sb_hs1) || (automapactive != 0 && !sb_amprev);
                sb_first <= 1'b0; sb_amprev <= (automapactive != 0);
                if (!sb_init) begin sb_k <= 0; st <= S_SB_I1; end
                else begin sb_step <= 0; st <= S_SB_STEP; end
            end
            // ---- once: look up all 78 graphics ----
            S_SB_I1: begin wl_n0 <= sb_nm[31:0]; wl_n1 <= sb_nm[63:32]; `CALL(S_WCHECK, S_SB_I2) end
            S_SB_I2: begin
                if (rv0[31]) begin sb_ba[sb_k] <= 0; st <= S_SB_I4; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_SB_I3) end
            end
            S_SB_I3: begin sb_ba[sb_k] <= rv0; st <= S_SB_I4; end
            S_SB_I4: begin
                if (sb_k == 77) begin sb_init <= 1'b1; fl_rd_ba <= sb_ba[1]; `CALL(S_FL_RD32, S_SB_I5) end
                else begin sb_k <= sb_k + 1; st <= S_SB_I1; end
            end
            S_SB_I5: begin sb_wbig <= rv0[15:0]; sb_hbig <= rv0[31:16]; fl_rd_ba <= sb_ba[14]; `CALL(S_FL_RD32, S_SB_I6) end
            S_SB_I6: begin sb_wsml <= rv0[15:0]; sb_hsml <= rv0[31:16]; sb_step <= 0; st <= S_SB_STEP; end
            // ---- the parts in the order of 10 §1.2 (ST_drawWidgets); the empty bar, percent signs and
            // arms panel only in a complete drawing ----
            S_SB_STEP: begin
                sb_step <= sb_step + 1;
                sb_pret <= S_SB_STEP; sb_nret <= S_SB_STEP;
                case (sb_step)
                0:  if (sb_full) begin sb_pidx <= 0; sb_px <= 0; sb_py <= 168; st <= S_SB_PD; end   // empty bar
                1:  `MRD(sb_pl + P_READYWEAPON, S_SB_AM1)                                       // ammo
                2, 3, 4, 5, 6, 7, 8, 9:                                                         // ammo list: ammo, maximum
                    `MRD(sb_pl + (sb_step[0] ? P_MAXAMMO : P_AMMO) + ((sb_step - 2) >> 1), S_SB_L1)
                10: if (sb_full) begin sb_pidx <= 11; sb_px <= 90; sb_py <= 171; st <= S_SB_PD; end   // health %
                11: `MRD(sb_pl + P_HEALTH, S_SB_R1)
                12: if (sb_full) begin sb_pidx <= 11; sb_px <= 221; sb_py <= 171; st <= S_SB_PD; end  // armor %
                13: `MRD(sb_pl + P_ARMOR, S_SB_R2)
                14: if (sb_full && deathmatch == 0) begin sb_pidx <= 13; sb_px <= 104; sb_py <= 168; st <= S_SB_PD; end
                15, 16, 17, 18, 19, 20:                                                         // weapon numbers 2..7
                    if (deathmatch == 0) `MRD(sb_pl + P_WEAPONOWNED + sb_step - 14, S_SB_W1)
                21: begin                                                                       // face
                        if (sb_full || sb_oldf != $signed(st_faceindex)) begin
                            sb_mc_oldp <= (sb_oldf == -1) ? 7'd127 : 7'd36 + sb_oldf[6:0]; sb_mc_newp <= 7'd36 + st_faceindex[6:0];
                            sb_mc_x <= 143; sb_mc_y <= 168; sb_oldf <= st_faceindex; st <= S_SB_MC;
                        end
                    end
                22, 23, 24:                                                                     // keys
                    if (st_keyboxes[sb_step - 22] != 32'hFFFFFFFF && (sb_full || sb_oldk[sb_step - 22] != $signed(st_keyboxes[sb_step - 22]))) begin
                        sb_mc_oldp <= (sb_oldk[sb_step - 22] == -1) ? 7'd127 : 7'd30 + sb_oldk[sb_step - 22][6:0];
                        sb_mc_newp <= 7'd30 + st_keyboxes[sb_step - 22][6:0];
                        sb_mc_x <= 239; sb_mc_y <= 171 + (sb_step - 22) * 10;
                        sb_oldk[sb_step - 22] <= st_keyboxes[sb_step - 22]; st <= S_SB_MC;
                    end
                25: if (deathmatch != 0) begin sb_v <= st_fragscount; sb_nd <= 2; sb_nx <= 138; sb_ny <= 171; sb_big <= 1; st <= S_SB_NC; end
                default: st <= S_HU;                                                         // then the message line
                endcase
            end
            S_SB_AM1: begin   // fist, chainsaw: 1994 (field restored, nothing drawn)
                if (wpn_rom[(mrd << 3) + AC_WI_AMMO] == 5) begin sb_v <= 1994; sb_nd <= 3; sb_nx <= 44; sb_ny <= 171; sb_big <= 1; st <= S_SB_NC; end
                else `MRD(sb_pl + P_AMMO + wpn_rom[(mrd << 3) + AC_WI_AMMO], S_SB_K1)
            end
            S_SB_K1: begin sb_v <= mrd; sb_nd <= 3; sb_nx <= 44; sb_ny <= 171; sb_big <= 1; st <= S_SB_NC; end
            S_SB_R1: begin sb_v <= mrd; sb_nd <= 3; sb_nx <= 90; sb_ny <= 171; sb_big <= 1; st <= S_SB_NC; end
            S_SB_R2: begin sb_v <= mrd; sb_nd <= 3; sb_nx <= 221; sb_ny <= 171; sb_big <= 1; st <= S_SB_NC; end
            S_SB_W1: begin   // weapon number i = sb_step - 16 (sb_step already advanced): owned yellow, else grey
                if (sb_full || sb_oldw[sb_step - 16] != $signed(mrd)) begin
                    sb_mc_oldp <= (sb_oldw[sb_step - 16] == -1) ? 7'd127 : (sb_oldw[sb_step - 16] != 0) ? 7'd16 + {1'b0, sb_step} - 7'd16 : 7'd24 + {1'b0, sb_step} - 7'd16;
                    sb_mc_newp <= (mrd != 0) ? 7'd16 + {1'b0, sb_step} - 7'd16 : 7'd24 + {1'b0, sb_step} - 7'd16;
                    sb_mc_x <= 111 + ((sb_step - 16) % 3) * 12; sb_mc_y <= (sb_step - 16 < 3) ? 172 : 182;
                    sb_oldw[sb_step - 16] <= mrd; st <= S_SB_MC;
                end else st <= S_SB_STEP;
            end
            S_SB_L1: begin   // ammo list (sb_step already advanced): bullets 173, shells 179, cells 191, rockets 185
                sb_v <= mrd; sb_nd <= 3; sb_big <= 0; sb_nx <= sb_step[0] ? 288 : 314;
                case ((sb_step - 3) >> 1) 0: sb_ny <= 173; 1: sb_ny <= 179; 2: sb_ny <= 191; default: sb_ny <= 185; endcase
                st <= S_SB_NC;
            end
            // ---- multi-graphic part (STlib_updateMultIcon): restore the old graphic's field from the empty
            // bar (also in a complete drawing: the holes in the arms panel), then draw the new graphic ----
            S_SB_MC: begin
                if (sb_mc_oldp == 7'd127 || sb_ba[sb_mc_oldp] == 0) st <= S_SB_MC3;
                else begin fl_rd_ba <= sb_ba[sb_mc_oldp]; `CALL(S_FL_RD32, S_SB_MC1) end
            end
            S_SB_MC1: begin sb_rw <= rv0[15:0]; sb_rh <= rv0[31:16]; fl_rd_ba <= sb_ba[sb_mc_oldp] + 4; `CALL(S_FL_RD32, S_SB_MC2) end
            S_SB_MC2: begin sb_rx <= sb_mc_x - $signed(rv0[15:0]); sb_ry <= sb_mc_y - $signed(rv0[31:16]); sb_rret <= S_SB_MC3; st <= S_SB_RS; end
            S_SB_MC3: begin sb_pidx <= sb_mc_newp; sb_px <= sb_mc_x; sb_py <= sb_mc_y; sb_pret <= S_SB_STEP; st <= S_SB_PD; end
            // ---- restore the rectangle sb_rx, sb_ry, sb_rw x sb_rh from the empty bar (V_CopyRect from BG) ----
            S_SB_RS: begin
                if (sb_ba[0] == 0) st <= sb_rret;
                else begin
                    pd_ba <= sb_ba[0]; pd_x <= 0; pd_y <= 168; pd_flip <= 1'b0; pd_start <= 1'b1;
                    pd_clip <= 1'b1; pd_cx0 <= sb_rx; pd_cx1 <= sb_rx + sb_rw; pd_cy0 <= sb_ry; pd_cy1 <= sb_ry + sb_rh;
                    st <= S_SB_RS1;
                end
            end
            S_SB_RS1: if (!pd_start && !pd_busy) begin pd_clip <= 1'b0; st <= sb_rret; end
            // ---- patch draw: sb_pidx at (sb_px, sb_py), return to sb_pret ----
            S_SB_PD: begin
                if (sb_ba[sb_pidx] == 0) st <= sb_pret;
                else begin pd_ba <= sb_ba[sb_pidx]; pd_x <= sb_px; pd_y <= sb_py; pd_flip <= 1'b0; pd_start <= 1'b1; st <= S_SB_PD1; end
            end
            S_SB_PD1: if (!pd_start && !pd_busy) st <= sb_pret;
            // ---- number (10 §1.3, STlib_drawNum): its whole field (digits x width of 0, height of 0) back
            // from the empty bar, then sb_v, sb_nd digits, right edge sb_nx, row sb_ny, big/small ----
            S_SB_NC: begin
                sb_rx <= sb_nx - ((sb_nd == 3) ? ((sb_big ? sb_wbig : sb_wsml) << 1) + (sb_big ? sb_wbig : sb_wsml) : ((sb_big ? sb_wbig : sb_wsml) << 1));
                sb_rw <= (sb_nd == 3) ? ((sb_big ? sb_wbig : sb_wsml) << 1) + (sb_big ? sb_wbig : sb_wsml) : ((sb_big ? sb_wbig : sb_wsml) << 1);
                sb_ry <= sb_ny; sb_rh <= sb_big ? sb_hbig : sb_hsml; sb_rret <= S_SB_N0; st <= S_SB_RS;
            end
            S_SB_N0: begin
                if (sb_v == 1994) st <= sb_nret;
                else begin
                    sb_neg <= sb_v < 0;
                    if (sb_v < 0) sb_v <= (sb_nd == 2 && sb_v < -9) ? 9 : (sb_nd == 3 && sb_v < -99) ? 99 : -sb_v;
                    st <= S_SB_N1;
                end
            end
            S_SB_N1: begin
                sb_pret <= S_SB_N2;
                if (sb_v == 0) begin sb_pidx <= sb_big ? 1 : 14; sb_px <= sb_nx - (sb_big ? sb_wbig : sb_wsml); sb_py <= sb_ny; sb_nd <= 0; st <= S_SB_PD; end
                else begin sb_q <= 0; st <= S_SB_N3; end
            end
            S_SB_N3: begin   // divide by 10 by subtraction
                if (sb_v >= 10) begin sb_v <= sb_v - 10; sb_q <= sb_q + 1; end
                else begin
                    sb_nx <= sb_nx - (sb_big ? sb_wbig : sb_wsml);
                    sb_pidx <= (sb_big ? 1 : 14) + sb_v[3:0]; sb_px <= sb_nx - (sb_big ? sb_wbig : sb_wsml); sb_py <= sb_ny;
                    sb_v <= sb_q; sb_nd <= sb_nd - 1; st <= S_SB_PD;
                end
            end
            S_SB_N2: begin
                if (sb_v != 0 && sb_nd != 0) begin sb_q <= 0; st <= S_SB_N3; end
                else if (sb_neg) begin sb_neg <= 1'b0; sb_pidx <= 12; sb_px <= sb_nx - 8; sb_py <= sb_ny; sb_pret <= sb_nret; st <= S_SB_PD; end
                else st <= sb_nret;
            end
            // ---- 10 §1.5 palette of a level picture: red (pain, berserk), yellow (pickup), green (suit), else 0 ----
            S_SBP:  `MRD(PLAYERS_BASE + (consoleplayer << 7) + P_DAMAGECOUNT, S_SBP1)
            S_SBP1: begin sbp_cnt <= mrd; `MRD(PLAYERS_BASE + (consoleplayer << 7) + P_POWERS + 1, S_SBP2) end   // strength
            S_SBP2: begin
                if (sbp_c2 != 0) begin sbp_pal <= ((((sbp_c2 + 7) >>> 3) > 7) ? 7 : ((sbp_c2 + 7) >>> 3)) + 1; st <= S_SBP5; end
                else `MRD(PLAYERS_BASE + (consoleplayer << 7) + P_BONUSCOUNT, S_SBP3)
            end
            S_SBP3: begin
                if (mrd != 0) begin sbp_pal <= ((((mrd + 7) >> 3) > 3) ? 3 : ((mrd + 7) >> 3)) + 9; st <= S_SBP5; end
                else `MRD(PLAYERS_BASE + (consoleplayer << 7) + P_POWERS + 3, S_SBP4)                         // ironfeet
            end
            S_SBP4: begin sbp_pal <= ($signed(mrd) > 128 || mrd[3]) ? 13 : 0; st <= S_SBP5; end
            S_SBP5: begin
                if (sbp_pal != fl_pal_cur) begin fl_pal_cur <= sbp_pal; pal_sel <= sbp_pal; `CALL(S_PAL, S_FL_DD_BRD) end
                else st <= S_FL_DD_BRD;
            end
