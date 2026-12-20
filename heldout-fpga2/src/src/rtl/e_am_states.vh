// e_am_states.vh -- automap (10 §3) and cheats (01 §9, 15 §5): case items. GPLv2.
//
// Progress note (keep short):
//   done: AM_Responder (keys, iddt), AM_Start/LevelInit/initVariables, AM_Stop (feeds key 0 to the cheats),
//         AM_Ticker (follow, zoom, pan), AM_Drawer (clear, grid, lines, players, things, crosshair, marks)
//         through renderer commands 5/6, map title line, all cheats of 01 §9 with DEHACKED codes,
//         formatted messages ("marked spot n", idmypos) in XM buffers, Enter (10 §2.3).
//   status bar: AM_Start sets sb_first (e_sbar.vh, complete drawing of the bar).
//
// Entry points (see e_am.vh): S_AM_RESP (01 §2.2 step 4), S_AM_GT (G_Ticker, between ST_Ticker and
// HU_Ticker), S_AM_DRAW (D_Display level branch, exits to S_SB), S_AM_TITLE (after the message line).

            // =====================================================================================
            // 01 §2.2 step 4 in a level: chat (only Enter, 10 §2.3), cheats (01 §9), automap (10 §3.3)
            // =====================================================================================
            // We run inside NetUpdate (a leaf that returns through call_ret): keep call_ret in am_cr while calling.
            S_AM_RESP: begin am_cr <= call_ret; st <= S_AM_RESP0; end
            S_AM_RESP0: begin
                if (am_feed0) begin am_feed0 <= 1'b0; ch_key <= 8'd0; ch_ret <= S_AM_RESP0; st <= S_CH_RUN; end   // a closing that is still owed
                else if (fl_ev[8] && fl_ev[7:0] == 8'd28) begin            // Enter: the last message again, key used up
                    message_on <= 1; message_counter <= FL_HU_MSGTIMEOUT; call_ret <= am_cr; st <= S_FL_EV;
                end else if (fl_ev[8]) begin ch_key <= am_evc; ch_ret <= S_AM_R1; st <= S_CH_RUN; end
                else st <= S_AM_R1;
            end
            // ---- AM_Responder (10 §3.2, §3.3) ----
            S_AM_R1: begin
                am_eat <= 1'b1;
                if (automapactive == 0) begin
                    if (fl_ev[8] && am_evc == 8'd9) st <= S_AM_START;      // Tab opens the map
                    else begin am_eat <= 1'b0; st <= S_AM_DT2; end
                end else if (fl_ev[8]) begin
                    case (am_evc)
                    8'hAE, 8'hAC, 8'hAD, 8'hAF: begin                        // arrows: pan (units computed now)
                        if (!am_follow) begin mul_a <= 32'd4 << 16; mul_b <= am_scale_ftom; st <= S_AM_PAN; end
                        else begin am_eat <= 1'b0; st <= S_AM_DT; end
                    end
                    8'h2D: begin am_zoom <= 2'd2; st <= S_AM_DT; end          // '-': zoom out
                    8'h3D: begin am_zoom <= 2'd1; st <= S_AM_DT; end          // '=': zoom in
                    8'd9:  begin am_big <= 1'b0; viewactive <= 1; st <= S_AM_STOP; end   // Tab closes the map
                    8'h30: begin                                              // '0': overview
                        am_big <= ~am_big;
                        if (!am_big) begin
                            am_old_x <= am_m_x; am_old_y <= am_m_y; am_old_w <= am_m_w; am_old_h <= am_m_h;
                            am_scale_mtof <= am_min_scale; am_sc_ret <= S_AM_DT; st <= S_AM_SETSC;
                        end else st <= S_AM_RS0;
                    end
                    8'h66: begin                                              // 'f': following
                        am_follow <= ~am_follow; am_oldvalid <= 1'b0;
                        `MWR(am_plr + P_MESSAGE, (am_follow ? TXT_FOLLOW_MODE_OFF : TXT_FOLLOW_MODE_ON) + 1, S_AM_DT)
                    end
                    8'h67: begin                                              // 'g': grid
                        am_grid <= ~am_grid;
                        `MWR(am_plr + P_MESSAGE, (am_grid ? TXT_GRID_OFF : TXT_GRID_ON) + 1, S_AM_DT)
                    end
                    8'h6D: begin                                              // 'm': mark
                        fmt_txt <= TXT_MARKED_SPOT; fmt_sfx <= 1'b1; fmt_a0 <= {28'd0, am_mknum}; fmt_ret <= S_AM_MK1; st <= S_FMT;
                    end
                    8'h63: begin                                              // 'c': clear the marks
                        for (am_ii = 0; am_ii < 10; am_ii = am_ii + 1) am_mkx[am_ii] <= 32'hFFFFFFFF;
                        am_mknum <= 4'd0;
                        `MWR(am_plr + P_MESSAGE, TXT_MARKS_CLEARED + 1, S_AM_DT)
                    end
                    default: begin am_eat <= 1'b0; st <= S_AM_DT; end
                    endcase
                end else begin                                                // key up: always passed on
                    am_eat <= 1'b0;
                    case (am_evc)
                    8'hAE, 8'hAC: if (!am_follow) am_pan_x <= 0;
                    8'hAD, 8'hAF: if (!am_follow) am_pan_y <= 0;
                    8'h2D, 8'h3D: am_zoom <= 2'd0;
                    default: ;
                    endcase
                    st <= S_AM_DT2;
                end
            end
            S_AM_PAN: begin
                case (am_evc)
                8'hAE: am_pan_x <= `FIXMUL;
                8'hAC: am_pan_x <= 32'd0 - `FIXMUL;
                8'hAD: am_pan_y <= `FIXMUL;
                default: am_pan_y <= 32'd0 - `FIXMUL;
                endcase
                st <= S_AM_DT;
            end
            // the map cheat iddt (10 §3.3), not in deathmatch
            S_AM_DT: begin ch_key <= am_evc; ch_dt <= 1'b1; st <= S_AM_DT1; end
            S_AM_DT1: begin
                if (deathmatch == 0) begin
                    ch_p[16] <= ch_np;
                    if (ch_fire) begin am_eat <= 1'b0; am_cheating <= (am_cheating == 2'd2) ? 2'd0 : am_cheating + 2'd1; end
                end
                ch_dt <= 1'b0; st <= S_AM_DT2;
            end
            S_AM_DT2: begin
                call_ret <= am_cr;
                if (am_eat) st <= S_FL_EV;
                else begin am_pass <= 1'b1; st <= S_FL_EV2; end              // on to steps 5 and 6
            end
            // AM_Stop by its key: the cheats get a key with code 0 (10 §3.2)
            S_AM_STOP: begin automapactive <= 0; ch_key <= 8'd0; ch_ret <= S_AM_STOP1; st <= S_CH_RUN; end
            S_AM_STOP1: begin am_stopped <= 1'b1; st <= S_AM_DT; end
            // 'm' continued
            S_AM_MK1: `MWR(am_plr + P_MESSAGE, {1'b1, fmt_ob[30:0]} + 1, S_AM_MK2)
            S_AM_MK2: begin
                am_mkx[am_mknum] <= am_m_x + am_half(am_m_w); am_mky[am_mknum] <= am_m_y + am_half(am_m_h);
                am_mknum <= (am_mknum == 4'd9) ? 4'd0 : am_mknum + 4'd1;
                st <= S_AM_DT;
            end
            // '0' off: remembered size, remembered place or the player in the center, scale from the width
            S_AM_RS0: begin
                am_m_w <= am_old_w; am_m_h <= am_old_h;
                if (!am_follow) begin am_m_x <= am_old_x; am_m_y <= am_old_y; st <= S_AM_RS4; end
                else `MRD(am_plr + P_MO, S_AM_RS1)
            end
            S_AM_RS1: begin am_mo <= mrd; `MRD(mrd + MO_X, S_AM_RS2) end
            S_AM_RS2: begin am_m_x <= mrd - am_half(am_m_w); `MRD(am_mo + MO_Y, S_AM_RS3) end
            S_AM_RS3: begin am_m_y <= mrd - am_half(am_m_h); st <= S_AM_RS4; end
            S_AM_RS4: begin
                am_m_x2 <= am_m_x + am_m_w; am_m_y2 <= am_m_y + am_m_h;
                fd_a <= 32'd320 << 16; fd_b <= am_m_w; `CALL(S_FIXEDDIV, S_AM_RS5)
            end
            S_AM_RS5: begin am_scale_mtof <= rv0; fd_a <= 32'd65536; fd_b <= rv0; `CALL(S_FIXEDDIV, S_AM_RS6) end
            S_AM_RS6: begin am_scale_ftom <= rv0; st <= S_AM_DT; end

            // ---- AM_Start (10 §3.2) ----
            S_AM_START: begin
                if (!am_stopped) begin ch_key <= 8'd0; ch_ret <= S_AM_ST1; st <= S_CH_RUN; end   // closed by a new game: owed now
                else st <= S_AM_ST1;
            end
            S_AM_ST1: begin
                am_stopped <= 1'b0;
                if (!am_pics) begin am_k <= 0; st <= S_AM_PIC1; end
                else if (am_lastlevel != gamemap || am_lastepisode != gameepisode) st <= S_AM_LI0;
                else st <= S_AM_IV0;
            end
            // graphics ammnum0..9 (missing: fatal)
            S_AM_PIC1: begin wl_n0 <= 32'h4E4D4D41; wl_n1 <= {8'd0, 8'd48 + am_k[7:0], 16'h4D55}; `CALL(S_WCHECK, S_AM_PIC2) end
            S_AM_PIC2: begin
                if (rv0[31]) begin err_code <= 8'hD8; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_AM_PIC3) end
            end
            S_AM_PIC3: begin
                am_mk_ba[am_k[3:0]] <= rv0;
                if (am_k == 9) begin am_pics <= 1'b1; st <= S_AM_ST1; end
                else begin am_k <= am_k + 1; st <= S_AM_PIC1; end
            end
            // AM_LevelInit: marks erased, limits of the level, first scale
            S_AM_LI0: begin
                for (am_ii = 0; am_ii < 10; am_ii = am_ii + 1) am_mkx[am_ii] <= 32'hFFFFFFFF;
                am_mknum <= 4'd0;
                am_min_x <= 32'h7FFFFFFF; am_min_y <= 32'h7FFFFFFF; am_max_x <= 32'h80000001; am_max_y <= 32'h80000001;
                am_i <= 0; st <= S_AM_LI1;
            end
            S_AM_LI1: begin
                if (am_i == numvertexes) st <= S_AM_LI3;
                else `MRD(VERTS_BASE + (am_i << 1), S_AM_LI2)
            end
            S_AM_LI2: begin
                if ($signed(mrd) < $signed(am_min_x)) am_min_x <= mrd;
                else if ($signed(mrd) > $signed(am_max_x)) am_max_x <= mrd;
                `MRD(VERTS_BASE + (am_i << 1) + 1, S_AM_LI2B)
            end
            S_AM_LI2B: begin
                if ($signed(mrd) < $signed(am_min_y)) am_min_y <= mrd;
                else if ($signed(mrd) > $signed(am_max_y)) am_max_y <= mrd;
                am_i <= am_i + 1; st <= S_AM_LI1;
            end
            S_AM_LI3: begin fd_a <= 32'd320 << 16; fd_b <= am_max_x - am_min_x; `CALL(S_FIXEDDIV, S_AM_LI4) end
            S_AM_LI4: begin am_tmp <= rv0; fd_a <= 32'd168 << 16; fd_b <= am_max_y - am_min_y; `CALL(S_FIXEDDIV, S_AM_LI5) end
            S_AM_LI5: begin
                am_min_scale <= ($signed(am_tmp) < $signed(rv0)) ? am_tmp : rv0;
                fd_a <= ($signed(am_tmp) < $signed(rv0)) ? am_tmp : rv0; fd_b <= 32'd45875; `CALL(S_FIXEDDIV, S_AM_LI6)
            end
            S_AM_LI6: begin
                am_scale_mtof <= ($signed(rv0) > $signed(AM_MAXSCALE)) ? am_min_scale : rv0;
                fd_a <= 32'd65536; fd_b <= ($signed(rv0) > $signed(AM_MAXSCALE)) ? am_min_scale : rv0; `CALL(S_FIXEDDIV, S_AM_LI7)
            end
            S_AM_LI7: begin am_scale_ftom <= rv0; am_lastlevel <= gamemap; am_lastepisode <= gameepisode; st <= S_AM_IV0; end
            // AM_initVariables
            S_AM_IV0: begin
                automapactive <= 1; am_oldvalid <= 1'b0; am_pan_x <= 0; am_pan_y <= 0; am_zoom <= 2'd0;
                mul_a <= 32'd320 << 16; mul_b <= am_scale_ftom; st <= S_AM_IV1;
            end
            S_AM_IV1: begin am_m_w <= `FIXMUL; mul_a <= 32'd168 << 16; st <= S_AM_IV2; end
            S_AM_IV2: begin am_m_h <= `FIXMUL; am_k <= consoleplayer; `MRD(fl_plp(consoleplayer) + P_INGAME, S_AM_IV3) end
            S_AM_IV3: begin                                                   // the local player, else the first in the game
                if (mrd != 0) begin am_plr <= fl_plp(am_k); st <= S_AM_IV5; end
                else begin am_k <= 0; `MRD(fl_plp(0) + P_INGAME, S_AM_IV4) end
            end
            S_AM_IV4: begin
                if (mrd != 0 || am_k == 3) begin am_plr <= fl_plp(am_k); st <= S_AM_IV5; end
                else begin am_k <= am_k + 1; `MRD(fl_plp(am_k + 1) + P_INGAME, S_AM_IV4) end
            end
            S_AM_IV5: `MRD(am_plr + P_MO, S_AM_IV6)
            S_AM_IV6: begin am_mo <= mrd; `MRD(mrd + MO_X, S_AM_IV7) end
            S_AM_IV7: begin am_tx <= mrd - am_half(am_m_w); `MRD(am_mo + MO_Y, S_AM_IV8) end
            S_AM_IV8: begin am_ty <= mrd - am_half(am_m_h); am_cwl_ret <= S_AM_IV9; st <= S_AM_CWL1; end
            S_AM_IV9: begin
                am_old_x <= am_m_x; am_old_y <= am_m_y; am_old_w <= am_m_w; am_old_h <= am_m_h;
                sb_first <= 1'b1;                                             // ST_Responder: the bar is drawn completely
                viewactive <= 0; call_ret <= am_cr; st <= S_FL_EV;           // the opening Tab is used up
            end

            // ---- AM_changeWindowLoc (return am_cwl_ret) ----
            S_AM_CWL: begin
                if (am_pan_x != 0 || am_pan_y != 0) begin am_follow <= 1'b0; am_oldvalid <= 1'b0; end
                am_tx <= am_m_x + am_pan_x; am_ty <= am_m_y + am_pan_y; st <= S_AM_CWL1;
            end
            S_AM_CWL1: begin                                                  // the center is limited to the level
                am_m_x <= am_cwl_x; am_m_y <= am_cwl_y; am_m_x2 <= am_cwl_x + am_m_w; am_m_y2 <= am_cwl_y + am_m_h;
                st <= am_cwl_ret;
            end
            // ---- new scale am_scale_mtof: inverse scale, then rescale around the center (return am_sc_ret) ----
            S_AM_SETSC: begin fd_a <= 32'd65536; fd_b <= am_scale_mtof; `CALL(S_FIXEDDIV, S_AM_SETSC1) end
            S_AM_SETSC1: begin am_scale_ftom <= rv0; st <= S_AM_ANS; end
            // AM_activateNewScale
            S_AM_ANS: begin
                am_tx <= am_m_x + am_half(am_m_w); am_ty <= am_m_y + am_half(am_m_h);
                mul_a <= 32'd320 << 16; mul_b <= am_scale_ftom; st <= S_AM_ANS1;
            end
            S_AM_ANS1: begin am_m_w <= `FIXMUL; mul_a <= 32'd168 << 16; st <= S_AM_ANS2; end
            S_AM_ANS2: begin am_m_h <= `FIXMUL; am_m_x <= am_tx - am_half(am_m_w); st <= S_AM_ANS3; end
            S_AM_ANS3: begin am_m_y <= am_ty - am_half(am_m_h); am_m_x2 <= am_m_x + am_m_w; st <= S_AM_ANS4; end
            S_AM_ANS4: begin am_m_y2 <= am_m_y + am_m_h; st <= am_sc_ret; end

            // =====================================================================================
            // G_Ticker hook (after ST_Ticker): a closing that is still owed feeds the cheats, then AM_Ticker (10 §3.4)
            // =====================================================================================
            S_AM_GT: begin
                if (am_feed0) begin am_feed0 <= 1'b0; ch_key <= 8'd0; ch_ret <= S_AM_GT; st <= S_CH_RUN; end
                else if (automapactive != 0) st <= S_AM_TK1;
                else st <= S_FL_GT33;
            end
            S_AM_TK1: begin
                if (am_follow) `MRD(am_plr + P_MO, S_AM_TK2)
                else st <= S_AM_TK6;
            end
            S_AM_TK2: begin am_mo <= mrd; `MRD(mrd + MO_X, S_AM_TK3) end
            S_AM_TK3: begin am_tx <= mrd; `MRD(am_mo + MO_Y, S_AM_TK4) end
            S_AM_TK4: begin                                                   // 1. following
                am_ty <= mrd;
                if (!am_oldvalid || am_oldlx != am_tx || am_oldly != mrd) begin mul_a <= am_tx; mul_b <= am_scale_mtof; st <= S_AM_TK5A; end
                else st <= S_AM_TK6;
            end
            S_AM_TK5A: begin mul_a <= {mul_p[47:32], 16'd0}; mul_b <= am_scale_ftom; st <= S_AM_TK5B; end
            S_AM_TK5B: begin am_m_x <= `FIXMUL - am_half(am_m_w); mul_a <= am_ty; mul_b <= am_scale_mtof; st <= S_AM_TK5C; end
            S_AM_TK5C: begin mul_a <= {mul_p[47:32], 16'd0}; mul_b <= am_scale_ftom; st <= S_AM_TK5D; end
            S_AM_TK5D: begin
                am_m_y <= `FIXMUL - am_half(am_m_h); am_m_y2 <= `FIXMUL - am_half(am_m_h) + am_m_h; am_m_x2 <= am_m_x + am_m_w;
                am_oldvalid <= 1'b1; am_oldlx <= am_tx; am_oldly <= am_ty; st <= S_AM_TK6;
            end
            S_AM_TK6: begin                                                   // 2. zooming
                if (am_zoom != 0) begin mul_a <= am_scale_mtof; mul_b <= (am_zoom == 2'd1) ? 32'd66846 : 32'd64250; st <= S_AM_TK7; end
                else st <= S_AM_TK9;
            end
            S_AM_TK7: begin am_scale_mtof <= `FIXMUL; fd_a <= 32'd65536; fd_b <= `FIXMUL; `CALL(S_FIXEDDIV, S_AM_TK8) end
            S_AM_TK8: begin
                am_scale_ftom <= rv0;
                if ($signed(am_scale_mtof) < $signed(am_min_scale)) begin am_scale_mtof <= am_min_scale; am_sc_ret <= S_AM_TK9; st <= S_AM_SETSC; end
                else if ($signed(am_scale_mtof) > $signed(AM_MAXSCALE)) begin am_scale_mtof <= AM_MAXSCALE; am_sc_ret <= S_AM_TK9; st <= S_AM_SETSC; end
                else begin am_sc_ret <= S_AM_TK9; st <= S_AM_ANS; end
            end
            S_AM_TK9: begin                                                   // 3. panning
                if (am_pan_x != 0 || am_pan_y != 0) begin am_cwl_ret <= S_FL_GT33; st <= S_AM_CWL; end
                else st <= S_FL_GT33;
            end

            // =====================================================================================
            // AM_Drawer (10 §3.5), D_Display level branch; exits to the status bar
            // =====================================================================================
            S_AM_DRAW: begin am_rcmd <= 4'd6; am_fx1 <= 0; am_fy1 <= 320 * 168; am_l_col <= 8'd0; `CALL(S_AM_RC, S_AM_DG0) end
            // 2. grid
            S_AM_DG0: begin
                if (!am_grid) st <= S_AM_W0;
                else begin am_tx <= am_m_x + am_grid_adj(am_m_x - bmaporgx); st <= S_AM_DG1; end
            end
            S_AM_DG1: begin
                if ($signed(am_tx) < $signed(am_m_x + am_m_w)) begin
                    am_l_ax <= am_tx; am_l_ay <= am_m_y; am_l_bx <= am_tx; am_l_by <= am_m_y + am_m_h; am_l_col <= 8'd104;
                    `CALL(S_AM_ML, S_AM_DG2)
                end else begin am_ty <= am_m_y + am_grid_adj(am_m_y - bmaporgy); st <= S_AM_DG3; end
            end
            S_AM_DG2: begin am_tx <= am_tx + (32'd128 << 16); st <= S_AM_DG1; end
            S_AM_DG3: begin
                if ($signed(am_ty) < $signed(am_m_y + am_m_h)) begin
                    am_l_ax <= am_m_x; am_l_ay <= am_ty; am_l_bx <= am_m_x + am_m_w; am_l_by <= am_ty; am_l_col <= 8'd104;
                    `CALL(S_AM_ML, S_AM_DG4)
                end else st <= S_AM_W0;
            end
            S_AM_DG4: begin am_ty <= am_ty + (32'd128 << 16); st <= S_AM_DG3; end
            // 3. lines of the level
            S_AM_W0: `MRD(am_plr + P_POWERS + 4, S_AM_W0B)                     // computer map
            S_AM_W0B: begin am_allmap <= (mrd != 0); am_i <= 0; st <= S_AM_W1; end
            S_AM_W1: begin
                if (am_i == numlines) st <= S_AM_P0;
                else begin am_li <= LINES_BASE + (am_i << LINE_SHIFT); `MRD(LINES_BASE + (am_i << LINE_SHIFT) + LN_FLAGS, S_AM_W2) end
            end
            S_AM_W2: begin
                am_flags <= mrd;
                if (am_cheating != 0 || mrd[8]) begin                          // seen (or the cheat)
                    if (mrd[7] && am_cheating == 0) st <= S_AM_WN;              // never shown
                    else `MRD(am_li + LN_BACKSEC, S_AM_W3)
                end else if (am_allmap && !mrd[7]) begin am_l_col <= 8'd99; st <= S_AM_WV; end
                else st <= S_AM_WN;
            end
            S_AM_W3: begin
                am_back <= mrd;
                if (mrd == 0) begin am_l_col <= 8'd176; st <= S_AM_WV; end
                else `MRD(am_li + LN_SPECIAL, S_AM_W4)
            end
            S_AM_W4: begin
                if (mrd == 39) begin am_l_col <= 8'd184; st <= S_AM_WV; end
                else if (am_flags[5]) begin am_l_col <= 8'd176; st <= S_AM_WV; end
                else `MRD(am_li + LN_FRONTSEC, S_AM_W5)
            end
            S_AM_W5: begin am_front <= mrd; `MRD(mrd + SEC_FLOORH, S_AM_W6) end
            S_AM_W6: begin am_tmp <= mrd; `MRD(am_back + SEC_FLOORH, S_AM_W7) end
            S_AM_W7: begin
                if (mrd != am_tmp) begin am_l_col <= 8'd64; st <= S_AM_WV; end
                else `MRD(am_front + SEC_CEILH, S_AM_W8)
            end
            S_AM_W8: begin am_tmp <= mrd; `MRD(am_back + SEC_CEILH, S_AM_W9) end
            S_AM_W9: begin
                if (mrd != am_tmp) begin am_l_col <= 8'd231; st <= S_AM_WV; end
                else if (am_cheating != 0) begin am_l_col <= 8'd96; st <= S_AM_WV; end
                else st <= S_AM_WN;
            end
            S_AM_WV:  `MRD(am_li + LN_V1X, S_AM_WV1)
            S_AM_WV1: begin am_l_ax <= mrd; `MRD(am_li + LN_V1Y, S_AM_WV2) end
            S_AM_WV2: begin am_l_ay <= mrd; `MRD(am_li + LN_V2X, S_AM_WV3) end
            S_AM_WV3: begin am_l_bx <= mrd; `MRD(am_li + LN_V2Y, S_AM_WV4) end
            S_AM_WV4: begin am_l_by <= mrd; `CALL(S_AM_ML, S_AM_WN) end
            S_AM_WN:  begin am_i <= am_i + 1; st <= S_AM_W1; end
            // 4. players
            S_AM_P0: begin
                if (netgame == 0) `MRD(am_plr + P_MO, S_AM_P1)
                else begin am_k <= 0; st <= S_AM_PN0; end
            end
            S_AM_P1: begin am_mo <= mrd; `MRD(mrd + MO_ANGLE, S_AM_P2) end
            S_AM_P2: begin am_lc_ang <= mrd; `MRD(am_mo + MO_X, S_AM_P3) end
            S_AM_P3: begin am_lc_x <= mrd; `MRD(am_mo + MO_Y, S_AM_P4) end
            S_AM_P4: begin
                am_lc_y <= mrd; am_lc_col <= 8'd209;
                am_sh_i <= (am_cheating != 0) ? 5'd7 : 5'd0; am_sh_end <= (am_cheating != 0) ? 5'd23 : 5'd7;
                am_lc_ret <= S_AM_T0; st <= S_AM_LC;
            end
            S_AM_PN0: begin
                if (am_k == 4) st <= S_AM_T0;
                else if (deathmatch != 0 && singledemo == 0 && fl_plp(am_k) != am_plr) am_k <= am_k + 1;
                else `MRD(fl_plp(am_k) + P_INGAME, S_AM_PN1)
            end
            S_AM_PN1: begin
                if (mrd == 0) begin am_k <= am_k + 1; st <= S_AM_PN0; end
                else `MRD(fl_plp(am_k) + P_POWERS + 2, S_AM_PN2)
            end
            S_AM_PN2: begin
                am_lc_col <= (mrd != 0) ? 8'd246 : (am_k == 0) ? 8'd112 : (am_k == 1) ? 8'd96 : (am_k == 2) ? 8'd64 : 8'd176;
                `MRD(fl_plp(am_k) + P_MO, S_AM_PN3)
            end
            S_AM_PN3: begin am_mo <= mrd; `MRD(mrd + MO_ANGLE, S_AM_PN4) end
            S_AM_PN4: begin am_lc_ang <= mrd; `MRD(am_mo + MO_X, S_AM_PN5) end
            S_AM_PN5: begin am_lc_x <= mrd; `MRD(am_mo + MO_Y, S_AM_PN6) end
            S_AM_PN6: begin am_lc_y <= mrd; am_sh_i <= 5'd0; am_sh_end <= 5'd7; am_lc_ret <= S_AM_PNX; st <= S_AM_LC; end
            S_AM_PNX: begin am_k <= am_k + 1; st <= S_AM_PN0; end
            // 5. objects of the sector lists (cheat state 2)
            S_AM_T0: begin
                if (am_cheating != 2'd2) st <= S_AM_X0;
                else begin am_i <= 0; st <= S_AM_T1; end
            end
            S_AM_T1: begin
                if (am_i == numsectors) st <= S_AM_X0;
                else `MRD(SECTORS_BASE + (am_i << SEC_SHIFT) + SEC_THINGLIST, S_AM_T2)
            end
            S_AM_T2: begin
                if (mrd == 0) begin am_i <= am_i + 1; st <= S_AM_T1; end
                else begin am_mo <= mrd; `MRD(mrd + MO_ANGLE, S_AM_T3) end
            end
            S_AM_T3: begin am_lc_ang <= mrd; `MRD(am_mo + MO_X, S_AM_T4) end
            S_AM_T4: begin am_lc_x <= mrd; `MRD(am_mo + MO_Y, S_AM_T5) end
            S_AM_T5: begin am_lc_y <= mrd; am_lc_col <= 8'd112; am_sh_i <= 5'd23; am_sh_end <= 5'd26; am_lc_ret <= S_AM_T6; st <= S_AM_LC; end
            S_AM_T6: `MRD(am_mo + MO_SNEXT, S_AM_T2)
            // 6. crosshair
            S_AM_X0: begin am_rcmd <= 4'd6; am_fx1 <= 84 * 320 + 160; am_fy1 <= 1; am_l_col <= 8'd96; `CALL(S_AM_RC, S_AM_MD0) end
            // 7. marks
            S_AM_MD0: begin am_k <= 0; st <= S_AM_MD1; end
            S_AM_MD1: begin
                if (am_k == 10) st <= S_SB;                                    // then the status bar (10 §0.4)
                else if (am_mkx[am_k[3:0]] == 32'hFFFFFFFF) am_k <= am_k + 1;
                else begin mul_a <= am_mkx[am_k[3:0]] - am_m_x; mul_b <= am_scale_mtof; st <= S_AM_MD2; end
            end
            S_AM_MD2: begin am_fx1 <= {{16{mul_p[47]}}, mul_p[47:32]}; mul_a <= am_mky[am_k[3:0]] - am_m_y; st <= S_AM_MD3; end
            S_AM_MD3: begin am_fy1 <= 32'd168 - {{16{mul_p[47]}}, mul_p[47:32]}; st <= S_AM_MD4; end
            S_AM_MD4: begin
                if ($signed(am_fx1) >= 0 && $signed(am_fx1) <= 315 && $signed(am_fy1) >= 0 && $signed(am_fy1) <= 162) begin
                    pd_ba <= am_mk_ba[am_k[3:0]]; pd_x <= am_fx1[15:0]; pd_y <= am_fy1[15:0]; pd_flip <= 1'b0; pd_start <= 1'b1;
                    st <= S_AM_MD5;
                end else begin am_k <= am_k + 1; st <= S_AM_MD1; end
            end
            S_AM_MD5: if (!pd_start && !pd_busy) begin
                if (pd_err) begin err_code <= 8'hD9; st <= S_HALT; end
                else begin am_k <= am_k + 1; st <= S_AM_MD1; end
            end

            // ---- AM_drawLineCharacter: shape lines am_sh_i..am_sh_end-1, turned, moved (10 §3.6); return am_lc_ret ----
            S_AM_LC: begin
                if (am_sh_i == am_sh_end) st <= am_lc_ret;
                else if (am_lc_ang == 0) begin
                    am_l_ax <= am_shp_ax + am_lc_x; am_l_ay <= am_shp_ay + am_lc_y;
                    am_l_bx <= am_shp_bx + am_lc_x; am_l_by <= am_shp_by + am_lc_y; am_l_col <= am_lc_col;
                    `CALL(S_AM_ML, S_AM_LCN)
                end else `TRIG_SIN(am_lc_ang[31:19], S_AM_LC1)
            end
            S_AM_LC1: begin am_lc_sin <= trig_q; `TRIG_COS(am_lc_ang[31:19], S_AM_LC2) end
            S_AM_LC2: begin am_lc_cos <= trig_q; mul_a <= am_shp_ax; mul_b <= trig_q; st <= S_AM_LC3; end
            S_AM_LC3: begin am_t1 <= `FIXMUL; mul_a <= am_shp_ay; mul_b <= am_lc_sin; st <= S_AM_LC4; end
            S_AM_LC4: begin am_l_ax <= am_t1 - `FIXMUL + am_lc_x; mul_a <= am_shp_ax; mul_b <= am_lc_sin; st <= S_AM_LC5; end
            S_AM_LC5: begin am_t1 <= `FIXMUL; mul_a <= am_shp_ay; mul_b <= am_lc_cos; st <= S_AM_LC6; end
            S_AM_LC6: begin am_l_ay <= am_t1 + `FIXMUL + am_lc_y; mul_a <= am_shp_bx; mul_b <= am_lc_cos; st <= S_AM_LC7; end
            S_AM_LC7: begin am_t1 <= `FIXMUL; mul_a <= am_shp_by; mul_b <= am_lc_sin; st <= S_AM_LC8; end
            S_AM_LC8: begin am_l_bx <= am_t1 - `FIXMUL + am_lc_x; mul_a <= am_shp_bx; mul_b <= am_lc_sin; st <= S_AM_LC9; end
            S_AM_LC9: begin am_t1 <= `FIXMUL; mul_a <= am_shp_by; mul_b <= am_lc_cos; st <= S_AM_LC10; end
            S_AM_LC10: begin am_l_by <= am_t1 + `FIXMUL + am_lc_y; am_l_col <= am_lc_col; `CALL(S_AM_ML, S_AM_LCN) end
            S_AM_LCN: begin am_sh_i <= am_sh_i + 5'd1; st <= S_AM_LC; end

            // ---- AM_drawMline (leaf): 10 §3.7 step 1 here, column and row, then renderer command 5 ----
            S_AM_ML: begin
                if (am_rej) `RET_LEAF;
                else begin mul_a <= am_l_ax - am_m_x; mul_b <= am_scale_mtof; st <= S_AM_ML1; end
            end
            S_AM_ML1: begin am_fx1 <= {{16{mul_p[47]}}, mul_p[47:32]}; mul_a <= am_l_ay - am_m_y; st <= S_AM_ML2; end
            S_AM_ML2: begin am_fy1 <= 32'd168 - {{16{mul_p[47]}}, mul_p[47:32]}; mul_a <= am_l_bx - am_m_x; st <= S_AM_ML3; end
            S_AM_ML3: begin am_fx2 <= {{16{mul_p[47]}}, mul_p[47:32]}; mul_a <= am_l_by - am_m_y; st <= S_AM_ML4; end
            S_AM_ML4: begin am_fy2 <= 32'd168 - {{16{mul_p[47]}}, mul_p[47:32]}; am_rcmd <= 4'd5; st <= S_AM_RC; end
            // ---- renderer command am_rcmd with the RP_AM_* words (leaf) ----
            S_AM_RC: begin am_rk <= 0; st <= S_AM_RC1; end
            S_AM_RC1: begin
                am_rk <= am_rk + 1;
                case (am_rk)
                3'd0: `MWR(RPARAM_BASE + RP_AM_X1, am_fx1, S_AM_RC1)
                3'd1: `MWR(RPARAM_BASE + RP_AM_Y1, am_fy1, S_AM_RC1)
                3'd2: `MWR(RPARAM_BASE + RP_AM_X2, am_fx2, S_AM_RC1)
                3'd3: `MWR(RPARAM_BASE + RP_AM_Y2, am_fy2, S_AM_RC1)
                3'd4: `MWR(RPARAM_BASE + RP_AM_COL, {24'd0, am_l_col}, S_AM_RC1)
                3'd5: `MWR(RPARAM_BASE + RP_CMD, {28'd0, am_rcmd}, S_AM_RC1)
                default: begin r_start <= 1'b1; st <= S_AM_RC2; end
                endcase
            end
            S_AM_RC2: if (!r_start && !r_busy) `RET_LEAF;

            // ---- map title line (10 §2.1), after message and chat ----
            S_AM_TITLE: begin
                if (automapactive != 0 && am_title != 32'hFFFFFFFF) begin
                    hu_txt <= am_title; hu_arg <= 0; hu_x <= 0; hu_y <= 16'sd167 - $signed(fl_fonth[15:0]); hu_ret <= S_FL_DD_PAL; st <= S_HU_TEXT;
                end else st <= S_FL_DD_PAL;
            end

            // =====================================================================================
            // Cheats (01 §9): key ch_key to every cheat in the order of §9.3; return to ch_ret
            // =====================================================================================
            S_CH_RUN: begin
                ch_dt <= 1'b0;
                if (!ch_init) begin for (am_ii = 0; am_ii < 17; am_ii = am_ii + 1) ch_p[am_ii] <= 5'd0; ch_init <= 1'b1; end
                else if (netgame != 0) st <= ch_ret;                            // never in a network game
                else begin ch_i <= (gameskill == 4) ? 4'd14 : 4'd0; st <= S_CH_STEP; end   // nightmare: only idclev
            end
            S_CH_STEP: begin
                if (ch_i == 4'd15) st <= ch_ret;
                else begin
                    ch_p[ch_c] <= ch_np;
                    if (ch_c == 5'd0 && ch_isparam && !ch_never && ch_pc == ch_n) ch_mus0 <= ch_key;
                    if (ch_c == 5'd14 && ch_isparam && !ch_never && ch_pc == ch_n) ch_clev0 <= ch_key;
                    if (ch_fire) begin
                        ch_fc <= ch_c; st <= S_CH_FIRE;
                        ch_i <= (ch_i < 4'd5) ? 4'd5 : (ch_i < 4'd11) ? ch_i + 4'd1 : (ch_i < 4'd14) ? 4'd14 : 4'd15;   // "first only" groups
                    end else ch_i <= ch_i + 4'd1;
                end
            end
            S_CH_FIRE: begin
                ch_k <= 0;
                case (ch_fc)
                5'd2:       `MRD(ch_pl + P_CHEATS, S_CH_GOD1)                         // iddqd
                5'd3, 5'd4: `MWR(ch_pl + P_ARMOR, 32'd200, S_CH_FA1)                  // idkfa, idfa
                5'd0:       st <= S_CH_MUS;                                           // idmus
                5'd5, 5'd6: `MRD(ch_pl + P_CHEATS, S_CH_NC1)                          // no clipping
                5'd7, 5'd8, 5'd9, 5'd10, 5'd11, 5'd12: `MRD(ch_pl + P_POWERS + ch_fc - 7, S_CH_PW1)   // idbehold?
                5'd13:      `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_POWER_UP_LIST + 1, S_CH_STEP)          // idbehold
                5'd1:       `MWR(ch_pl + P_WEAPONOWNED + 7, 32'd1, S_CH_CS1)          // idchoppers
                5'd15:      `MRD(ch_pl + P_MO, S_CH_POS1)                             // idmypos
                default:    st <= S_CH_CLEV;                                          // idclev
                endcase
            end
            S_CH_GOD1: begin ch_t <= mrd ^ 32'd2; `MWR(ch_pl + P_CHEATS, mrd ^ 32'd2, S_CH_GOD2) end
            S_CH_GOD2: begin
                if (ch_t[1]) `MRD(ch_pl + P_MO, S_CH_GOD3)
                else `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_GOD_MODE_OFF + 1, S_CH_STEP)
            end
            S_CH_GOD3: begin
                if (mrd != 0) `MWR(mrd + MO_HEALTH, 32'd100, S_CH_GOD4)
                else st <= S_CH_GOD4;
            end
            S_CH_GOD4: `MWR(ch_pl + P_HEALTH, 32'd100, S_CH_GOD5)
            S_CH_GOD5: `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_GOD_MODE_ON + 1, S_CH_STEP)
            S_CH_FA1: `MWR(ch_pl + P_ARMORTYPE, 32'd2, S_CH_FA2)
            S_CH_FA2: begin
                if (ch_k == 9) begin ch_k <= 0; st <= S_CH_FA3; end
                else begin ch_k <= ch_k + 1; `MWR(ch_pl + P_WEAPONOWNED + ch_k, 32'd1, S_CH_FA2) end
            end
            S_CH_FA3: begin
                if (ch_k == 4) begin ch_k <= 0; st <= S_CH_FA5; end
                else `MRD(ch_pl + P_MAXAMMO + ch_k, S_CH_FA4)
            end
            S_CH_FA4: begin ch_k <= ch_k + 1; `MWR(ch_pl + P_AMMO + ch_k, mrd, S_CH_FA3) end
            S_CH_FA5: begin
                if (ch_fc == 5'd4) `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_WEAPONS + 1, S_CH_STEP)
                else if (ch_k == 6) `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_WEAPONS_AND_KEYS + 1, S_CH_STEP)
                else begin ch_k <= ch_k + 1; `MWR(ch_pl + P_CARDS + ch_k, 32'd1, S_CH_FA5) end
            end
            S_CH_NC1: begin ch_t <= mrd ^ 32'd1; `MWR(ch_pl + P_CHEATS, mrd ^ 32'd1, S_CH_NC2) end
            S_CH_NC2: `MWR(ch_pl + P_MESSAGE, (ch_t[0] ? TXT_CHEAT_NO_CLIPPING_ON : TXT_CHEAT_NO_CLIPPING_OFF) + 1, S_CH_STEP)
            S_CH_PW1: begin
                if (mrd == 0) begin P_GivePower_player <= ch_pl; P_GivePower_power <= ch_fc - 7; `CALL(S_P_GIVEPOWER, S_CH_PW2) end
                else `MWR(ch_pl + P_POWERS + ch_fc - 7, (ch_fc == 5'd8) ? 32'd0 : 32'd1, S_CH_PW2)
            end
            S_CH_PW2: `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_POWER_UP_TOGGLED + 1, S_CH_STEP)
            S_CH_CS1: `MWR(ch_pl + P_POWERS + 0, 32'd1, S_CH_CS2)
            S_CH_CS2: `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_CHAINSAW + 1, S_CH_STEP)
            S_CH_POS1: begin ch_t <= mrd; `MRD(mrd + MO_ANGLE, S_CH_POS2) end
            S_CH_POS2: begin fmt_a0 <= mrd; `MRD(ch_t + MO_X, S_CH_POS3) end
            S_CH_POS3: begin fmt_a1 <= mrd; `MRD(ch_t + MO_Y, S_CH_POS4) end
            S_CH_POS4: begin fmt_a2 <= mrd; fmt_txt <= TXT_CHEAT_POSITION; fmt_sfx <= 1'b0; fmt_ret <= S_CH_POS5; st <= S_FMT; end
            S_CH_POS5: `MWR(ch_pl + P_MESSAGE, {1'b1, fmt_ob[30:0]} + 1, S_CH_STEP)
            // 01 §9.5 music: key values are the (unsigned) character codes minus '0'
            S_CH_MUS: begin
                if (is_doom2 != 0 || is_ultimate == 0) begin
                    if ($signed(ch_mus_n10) > 35) `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_NO_SUCH_MUSIC + 1, S_CH_STEP)
                    else begin S_StartMusic_music <= MUS_RUNNIN + ch_mus_n10 - 1; S_StartMusic_looping <= 1; `CALL(S_S_STARTMUSIC, S_CH_MUS2) end
                end else begin
                    if ($signed(ch_mus_n9) > 31) `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_NO_SUCH_MUSIC + 1, S_CH_STEP)
                    else begin S_StartMusic_music <= MUS_E1M1 + ch_mus_n9; S_StartMusic_looping <= 1; `CALL(S_S_STARTMUSIC, S_CH_MUS2) end
                end
            end
            S_CH_MUS2: `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_MUSIC + 1, S_CH_STEP)
            // 01 §9.6 changing the level
            S_CH_CLEV: begin
                if (is_doom2 != 0) begin
                    if ($signed(ch_clev_n10) >= 1 && $signed(ch_clev_n10) <= 40) begin
                        G_DeferedInitNew_episode <= 1; G_DeferedInitNew_map <= ch_clev_n10;
                        `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_CHANGING_LEVEL + 1, S_CH_CLEV2)
                    end else st <= S_CH_STEP;
                end else begin
                    if ($signed(ch_clev_a) >= 1 && $signed(ch_clev_a) <= ((is_ultimate != 0) ? 4 : 3) && $signed(ch_clev_b) >= 1 && $signed(ch_clev_b) <= 9) begin
                        G_DeferedInitNew_episode <= ch_clev_a; G_DeferedInitNew_map <= ch_clev_b;
                        `MWR(ch_pl + P_MESSAGE, TXT_CHEAT_CHANGING_LEVEL + 1, S_CH_CLEV2)
                    end else st <= S_CH_STEP;
                end
            end
            S_CH_CLEV2: begin G_DeferedInitNew_skill <= gameskill; `CALL(S_G_DEFEREDINITNEW, S_CH_STEP) end

            // =====================================================================================
            // Message formatter: text fmt_txt (DEHACKED-aware) with %x = hexadecimal of fmt_a0, fmt_a1, fmt_a2,
            // then (fmt_sfx) a space and the digit fmt_a0; into the next 64-byte buffer at fmt_ob. Return fmt_ret.
            // =====================================================================================
            S_FMT: begin
                fmt_ob <= (AM_MSGBUF_BASE << 2) + {am_bsel, 6'd0}; am_bsel <= am_bsel + 2'd1; fmt_n <= 0; fmt_ai <= 0;
                tx_txt <= fmt_txt; tx_ret <= S_FMT1; st <= S_TX_OPEN;
            end
            S_FMT1: begin tx_ret <= S_FMT2; st <= S_TX_GET; end
            S_FMT2: begin
                if (tx_c == 8'd0) begin
                    if (fmt_sfx) begin fmt_ch <= 8'd32; fmt_eret <= S_FMT6; st <= S_FMT_EMIT; end
                    else begin fmt_ch <= 8'd0; fmt_eret <= fmt_ret; st <= S_FMT_EMIT; end
                end else if (tx_c == 8'd37) begin tx_ret <= S_FMT3; st <= S_TX_GET; end   // '%'
                else begin fmt_ch <= tx_c; fmt_eret <= S_FMT1; st <= S_FMT_EMIT; end
            end
            S_FMT3: begin
                if (tx_c == 8'd120) begin                                          // 'x'
                    fmt_v <= (fmt_ai == 0) ? fmt_a0 : (fmt_ai == 1) ? fmt_a1 : fmt_a2; fmt_ai <= fmt_ai + 2'd1;
                    fmt_hk <= 3'd7; fmt_go <= 1'b0; st <= S_FMT4;
                end else begin fmt_ch <= 8'd37; tx_ptr <= tx_ptr - 1; fmt_eret <= S_FMT1; st <= S_FMT_EMIT; end
            end
            S_FMT4: begin
                fmt_v <= fmt_v << 4; fmt_hk <= fmt_hk - 3'd1;
                if (fmt_v[31:28] != 0 || fmt_go || fmt_hk == 0) begin
                    fmt_go <= 1'b1; fmt_ch <= (fmt_v[31:28] < 10) ? 8'd48 + fmt_v[31:28] : 8'd87 + fmt_v[31:28];
                    fmt_eret <= (fmt_hk == 0) ? S_FMT1 : S_FMT4; st <= S_FMT_EMIT;
                end
            end
            S_FMT6: begin fmt_ch <= 8'd48 + fmt_a0[7:0]; fmt_eret <= S_FMT7; st <= S_FMT_EMIT; end
            S_FMT7: begin fmt_ch <= 8'd0; fmt_eret <= fmt_ret; st <= S_FMT_EMIT; end
            S_FMT_EMIT: begin
                if (fmt_n == 6'd63 && fmt_ch != 0) st <= fmt_eret;               // full: the rest is dropped
                else begin if (fmt_n != 6'd63) fmt_n <= fmt_n + 6'd1; `MWRB(fmt_wa, fmt_ch, fmt_eret) end
            end
