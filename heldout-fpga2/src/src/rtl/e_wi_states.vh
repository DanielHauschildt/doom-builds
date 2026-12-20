// e_wi_states.vh -- intermission (10 §5) and finale (10 §6) drawing. GPLv2.
// Reads the flow state only; the one side effect is the sound `pistol` of the bunny scroll (10 §6.2).
// STATUS: all of 10 §5 and §6 drawn and checked by screenshot / +widtrace (Doom II SP, coop, DM, Doom 1 SP + map
//   phase + animations of episodes 1..3, MAP06 text, MAP30 text + cast, E1M8 credit, E3M8 bunny scroll + end0..6);
//   hash vs build/ref2.txt identical.  Not checked: cast characters after the first (the flow has no cast keys yet).
            // ---- first picture: look up the fixed graphics ----
            S_WI_DRAW: begin
                if (!wid_init) begin wid_k <= 0; st <= S_WID_I1; end
                else st <= S_WID_GO;
            end
            S_WID_I1: begin wl_n0 <= wid_nm[31:0]; wl_n1 <= wid_nm[63:32]; `CALL(S_WCHECK, S_WID_I2) end
            S_WID_I2: begin
                if (rv0[31]) begin wid_ba[wid_k] <= 0; st <= S_WID_I4; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_WID_I3) end
            end
            S_WID_I3: begin wid_ba[wid_k] <= rv0; st <= S_WID_I4; end
            S_WID_I4: begin
                if (wid_k == WID_NFIX - 1) begin fl_rd_ba <= wid_ba[WID_WINUM0]; `CALL(S_FL_RD32, S_WID_I5) end
                else begin wid_k <= wid_k + 1; st <= S_WID_I1; end
            end
            S_WID_I5: begin   // 10 §5.3 digit width; 10 §5.4 h = 3 x height of winum0 / 2
                wid_numw <= sx16(rv0); wid_lh <= wid_div2(sx16(rv0 >> 16) * 3);
                fl_rd_ba <= wid_ba[WID_WIPCNT]; `CALL(S_FL_RD32, S_WID_I6)
            end
            S_WID_I6: begin wid_pcw <= sx16(rv0); fl_rd_ba <= wid_ba[WID_WICOLON]; `CALL(S_FL_RD32, S_WID_I7) end
            S_WID_I7: begin wid_colw <= sx16(rv0); wid_init <= 1'b1; st <= S_WID_GO; end
            S_WID_GO: begin
                wid_pflip <= 1'b0; wid_pal <= 0;
                if (gamestate == FL_GS_INTERMISSION) st <= S_WID_IB;
                else if (gamestate == FL_GS_FINALE) st <= S_WID_F0;
                else st <= S_WID_END;
            end
            S_WID_END: st <= S_FL_DD_PAL;

            // =====================================================================================
            // helpers
            // =====================================================================================
            // ---- lump by name through the cache ----
            S_WID_LK: begin
                if (wid_lk_v[0] && wid_lk_nm[0] == {wid_n1, wid_n0}) begin wid_lba <= wid_lk_ba[0]; st <= wid_lret; end
                else if (wid_lk_v[1] && wid_lk_nm[1] == {wid_n1, wid_n0}) begin wid_lba <= wid_lk_ba[1]; st <= wid_lret; end
                else begin wl_n0 <= wid_n0; wl_n1 <= wid_n1; `CALL(S_WCHECK, S_WID_LK1) end
            end
            S_WID_LK1: begin
                if (rv0[31]) begin wid_lba <= 0; st <= S_WID_LK3; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_WID_LK2) end
            end
            S_WID_LK2: begin wid_lba <= rv0; st <= S_WID_LK3; end
            S_WID_LK3: begin
                wid_lk_nm[wid_lk_rr] <= {wid_n1, wid_n0}; wid_lk_ba[wid_lk_rr] <= wid_lba; wid_lk_v[wid_lk_rr] <= 1'b1;
                wid_lk_rr <= ~wid_lk_rr; st <= wid_lret;
            end
            // ---- map name (10 §5.3): wilv<e><m> in Doom 1, cwilv<nn> in Doom II ----
            S_WID_LV: begin
                if (is_doom2 != 0) begin wid_n0 <= 32'h4C495743; wid_n1 <= {8'h00, wid_mv_o, wid_mv_t, 8'h56}; end
                else begin wid_n0 <= 32'h564C4957; wid_n1 <= {16'h0000, 8'h30 + wid_mv[7:0], 8'h30 + wi_epsd[7:0]}; end
                wid_lret <= wid_mret; st <= S_WID_LK;
            end
            // ---- graphic header ----
            S_WID_HDR: begin
                if (wid_hba == 0) begin err_code <= WID_E_MISSING; st <= S_HALT; end
                else begin fl_rd_ba <= wid_hba; `CALL(S_FL_RD32, S_WID_HDR1) end
            end
            S_WID_HDR1: begin wid_w <= sx16(rv0); wid_h <= sx16(rv0 >> 16); fl_rd_ba <= wid_hba + 4; `CALL(S_FL_RD32, S_WID_HDR2) end
            S_WID_HDR2: begin wid_lo <= sx16(rv0); wid_to <= sx16(rv0 >> 16); st <= wid_hret; end
            // ---- aligned patch draw ----
            S_WID_PDA: begin
                if (wid_pal == 0) st <= S_WID_PD;
                else begin wid_hba <= wid_pba; wid_hret <= S_WID_PDA1; st <= S_WID_HDR; end
            end
            S_WID_PDA1: begin
                case (wid_pal)
                    2'd1: wid_px <= wid_px - wid_w;
                    2'd2: wid_px <= wid_px - wid_div2(wid_w);
                    default: wid_px <= wid_div2(32'd320 - wid_w);
                endcase
                wid_pal <= 0; st <= S_WID_PD;
            end
            // ---- patch draw (10 §0.2: missing or not completely on the screen is a fatal error) ----
            S_WID_PD: begin
                if (wid_pba == 0) begin err_code <= WID_E_MISSING; st <= S_HALT; end
                else begin
`ifndef SYNTHESIS
                    if (wid_trace) $display("WIDTRACE tic %0d st %0d ba %0d x %0d y %0d flip %0d d2 %0d ep %0d", gametic, wid_pret, wid_pba, $signed(wid_px), $signed(wid_py), wid_pflip, is_doom2, wi_epsd);
`endif
                    pd_ba <= wid_pba; pd_x <= wid_px[15:0]; pd_y <= wid_py[15:0]; pd_flip <= wid_pflip; pd_start <= 1'b1;
                    st <= S_WID_PD1;
                end
            end
            S_WID_PD1: if (!pd_start && !pd_busy) begin
                if (pd_err) begin err_code <= WID_E_OFFSCREEN; st <= S_HALT; end
                else begin wid_pflip <= 1'b0; st <= wid_pret; end
            end
            // ---- WI_drawNum (10 §5.3) ----
            S_WID_NUM: begin
                if (!wid_nd[31]) st <= S_WID_NUM2;
                else if (wid_nv == 0) begin wid_nd <= 1; st <= S_WID_NUM2; end
                else begin wid_nd <= 0; wid_nt <= wid_nv; st <= S_WID_NUM1; end
            end
            S_WID_NUM1: begin   // count the digits
                if (wid_nt == 0) st <= S_WID_NUM2;
                else begin wid_nd <= wid_nd + 1; `DIVS({{32{wid_nt[31]}}, wid_nt}, 32'sd10, S_WID_NUM7) end
            end
            S_WID_NUM7: begin wid_nt <= div_q[31:0]; st <= S_WID_NUM1; end
            S_WID_NUM2: begin wid_nneg <= wid_nv[31]; if (wid_nv[31]) wid_nv <= 32'd0 - wid_nv; st <= S_WID_NUM3; end
            S_WID_NUM3: begin
                if (wid_nv == 1994) begin wid_nx <= 0; st <= wid_nret; end   // 1994 draws nothing
                else st <= S_WID_NUM4;
            end
            S_WID_NUM4: begin
                if (wid_nd == 0 || wid_nd[31]) st <= S_WID_NUM6;
                else `DIVS({{32{wid_nv[31]}}, wid_nv}, 32'sd10, S_WID_NUM5)
            end
            S_WID_NUM5: begin
                wid_nx <= wid_nx - wid_numw;
                wid_pba <= wid_ba[WID_WINUM0 + (div_r[31] ? 32'd0 - div_r : div_r)];
                wid_px <= wid_nx - wid_numw; wid_py <= wid_ny; wid_pret <= S_WID_NUM4;
                wid_nv <= div_q[31:0]; wid_nd <= wid_nd - 1; st <= S_WID_PD;
            end
            S_WID_NUM6: begin   // wiminus 8 to the left, unless the game file has none
                if (wid_nneg && wid_ba[WID_WIMINUS] != 0) begin
                    wid_nx <= wid_nx - 8; wid_pba <= wid_ba[WID_WIMINUS]; wid_px <= wid_nx - 8; wid_py <= wid_ny;
                    wid_pret <= wid_nret; st <= S_WID_PD;
                end else st <= wid_nret;
            end
            // ---- percent: wipcnt at x and the number to the left of it; below 0 nothing ----
            S_WID_PCT: begin
                if (wid_tv[31]) st <= wid_tret;
                else begin wid_pba <= wid_ba[WID_WIPCNT]; wid_px <= wid_tx; wid_py <= wid_ty; wid_pret <= S_WID_PCT1; st <= S_WID_PD; end
            end
            S_WID_PCT1: begin wid_nv <= wid_tv; wid_nd <= 32'hFFFFFFFF; wid_nx <= wid_tx; wid_ny <= wid_ty; wid_nret <= wid_tret; st <= S_WID_NUM; end
            // ---- time in seconds, ending at x (WI_drawTime) ----
            S_WID_TM: begin
                if (wid_tv[31]) st <= wid_tret;
                else if ($signed(wid_tv) <= 3599) begin wid_tdiv <= 1; st <= S_WID_TM1; end
                else begin wid_hba <= wid_ba[WID_WISUCKS]; wid_hret <= S_WID_TM8; st <= S_WID_HDR; end
            end
            S_WID_TM1: `DIVS({32'd0, wid_tv}, wid_tdiv, S_WID_TM2)                 // t / div
            S_WID_TM2: `DIVS(div_q, 32'sd60, S_WID_TM3)                              // (t / div) % 60
            S_WID_TM3: begin wid_nv <= div_r; wid_nd <= 2; wid_nx <= wid_tx; wid_ny <= wid_ty; wid_nret <= S_WID_TM4; st <= S_WID_NUM; end
            S_WID_TM4: begin wid_tx <= wid_nx - wid_colw; wid_tdiv <= wid_tdiv * 60; st <= S_WID_TM5; end
            S_WID_TM5: `DIVS({32'd0, wid_tv}, wid_tdiv, S_WID_TM6)
            S_WID_TM6: begin
                wid_tq <= div_q[31:0];
                if (wid_tdiv == 60 || div_q != 0) begin
                    wid_pba <= wid_ba[WID_WICOLON]; wid_px <= wid_tx; wid_py <= wid_ty; wid_pret <= S_WID_TM7; st <= S_WID_PD;
                end else st <= S_WID_TM7;
            end
            S_WID_TM7: st <= (wid_tq != 0) ? S_WID_TM1 : wid_tret;
            S_WID_TM8: begin wid_pba <= wid_ba[WID_WISUCKS]; wid_px <= wid_tx - wid_w; wid_py <= wid_ty; wid_pret <= wid_tret; st <= S_WID_PD; end

            // =====================================================================================
            // intermission (10 §5)
            // =====================================================================================
            // 10 §5.3 background
            S_WID_IB: begin
                wid_pba <= (is_doom2 == 0 && $signed(wi_epsd) >= 0 && $signed(wi_epsd) < 3) ? wid_ba[WID_WIMAP0 + wi_epsd] : wid_ba[WID_INTERPIC];
                wid_px <= 0; wid_py <= 0; wid_pret <= S_WID_IA; st <= S_WID_PD;
            end
            // 10 §5.7 animations of episodes 1..3, in order of number
            S_WID_IA: begin
                if (is_doom2 == 0 && wi_epsd <= 2) begin
                    if (wid_an_key != wi_epsd + 1) st <= S_WID_AL;
                    else begin wid_i <= 0; st <= S_WID_IA1; end
                end else st <= S_WID_IS;
            end
            S_WID_IA1: begin
                if (wid_i == wid_nanims(wi_epsd[1:0])) st <= S_WID_IS;
                else begin
                    wid_i <= wid_i + 1;
                    if (!wid_ctr[31]) begin
                        wid_pba <= wid_an_ba[wid_i * 3 + wid_ctr[1:0]]; wid_px <= wid_axy[31:16]; wid_py <= wid_axy[15:0];
                        wid_pret <= S_WID_IA1; st <= S_WID_PD;
                    end
                end
            end
            // the animation pictures of episode wi_epsd: wia<e><aa><pp>
            S_WID_AL: begin wid_an_key <= wi_epsd + 1; wid_an_j <= 0; wid_an_a <= 0; wid_an_p <= 0; st <= S_WID_AL1; end
            S_WID_AL1: begin
                if (wid_an_j == 30) st <= S_WID_IA;
                else if (wid_an_a < wid_nanims(wi_epsd[1:0]) && wid_an_p < wid_npics(wi_epsd[1:0], wid_an_a)) begin
                    wl_n0 <= {8'h30 + wi_epsd[7:0], 24'h414957};
                    wl_n1 <= {8'h30 + {6'd0, wid_an_p}, 8'h30, 8'h30 + {4'd0, wid_an_an}, 8'h30};
                    `CALL(S_WCHECK, S_WID_AL2)
                end else begin wid_an_ba[wid_an_j] <= 0; st <= S_WID_AL4; end
            end
            S_WID_AL2: begin
                if (rv0[31]) begin wid_an_ba[wid_an_j] <= 0; st <= S_WID_AL4; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_WID_AL3) end
            end
            S_WID_AL3: begin wid_an_ba[wid_an_j] <= rv0; st <= S_WID_AL4; end
            S_WID_AL4: begin
                wid_an_j <= wid_an_j + 1;
                if (wid_an_p == 2) begin wid_an_p <= 0; wid_an_a <= wid_an_a + 1; end else wid_an_p <= wid_an_p + 1;
                st <= S_WID_AL1;
            end
            // the phase
            S_WID_IS: begin
                wid_step <= 0; wid_sub <= 0; wid_i <= 0; wid_j <= 0;
                case (wi_state)
                    FL_WI_STATCOUNT: st <= (deathmatch != 0) ? S_WID_DMS : (netgame != 0) ? S_WID_NGS : S_WID_SPS;
                    FL_WI_SHOWNEXTLOC: begin   // first picture of the map phase: the pointer as it was last
                        wid_ptr <= (wi_cnt == 4 * FL_TICRATE) ? wid_ptr_end : (wi_pointeron != 0);
                        st <= S_WID_MP;
                    end
                    default: begin wid_ptr <= 1'b1; wid_ptr_end <= 1'b1; st <= S_WID_MP; end   // end phase
                endcase
            end
            // ---- "finished" (WI_drawLF): name of the completed map, wif below ----
            S_WID_LF: begin
                if (is_doom2 != 0 && wminfo_last > 32) begin err_code <= WID_E_MAP; st <= S_HALT; end
                else if (is_doom2 != 0 && wminfo_last == 32) begin wid_y <= 2; st <= S_WID_LF2; end   // MAP33: only wif
                else begin wid_mv <= wminfo_last; wid_mret <= S_WID_LF1; st <= S_WID_LV; end
            end
            S_WID_LF1: begin wid_pba <= wid_lba; wid_px <= 0; wid_py <= 2; wid_pal <= 3; wid_pret <= S_WID_LF3; st <= S_WID_PDA; end
            S_WID_LF3: begin wid_y <= 2 + wid_div4(wid_h * 5); st <= S_WID_LF2; end
            S_WID_LF2: begin wid_pba <= wid_ba[WID_WIF]; wid_py <= wid_y; wid_pal <= 3; wid_pret <= wid_fret; st <= S_WID_PDA; end
            // ---- "entering" (WI_drawEL): wienter, name of the next map below at 2 + 5 x its height / 4 ----
            S_WID_EL: begin wid_mv <= wminfo_next; wid_mret <= S_WID_EL1; st <= S_WID_LV; end
            S_WID_EL1: begin wid_hba <= wid_lba; wid_sba <= wid_lba; wid_hret <= S_WID_EL2; st <= S_WID_HDR; end
            S_WID_EL2: begin
                wid_slw <= wid_w; wid_y <= 2 + wid_div4(wid_h * 5);
                wid_pba <= wid_ba[WID_WIENTER]; wid_py <= 2; wid_pal <= 3; wid_pret <= S_WID_EL3; st <= S_WID_PDA;
            end
            S_WID_EL3: begin wid_pba <= wid_sba; wid_px <= wid_div2(32'd320 - wid_slw); wid_py <= wid_y; wid_pret <= wid_fret; st <= S_WID_PD; end

            // ---- 10 §5.4 single player ----
            S_WID_SPS: begin
                wid_step <= wid_step + 1;
                wid_pret <= S_WID_SPS; wid_tret <= S_WID_SPS; wid_fret <= S_WID_SPS;
                case (wid_step)
                    0:  st <= S_WID_LF;
                    1:  begin wid_pba <= wid_ba[WID_WIOSTK]; wid_px <= 50; wid_py <= 50; st <= S_WID_PD; end
                    2:  begin wid_tv <= wi_cnt_kills[0]; wid_tx <= 270; wid_ty <= 50; st <= S_WID_PCT; end
                    3:  begin wid_pba <= wid_ba[WID_WIOSTI]; wid_px <= 50; wid_py <= 50 + wid_lh; st <= S_WID_PD; end
                    4:  begin wid_tv <= wi_cnt_items[0]; wid_tx <= 270; wid_ty <= 50 + wid_lh; st <= S_WID_PCT; end
                    5:  begin wid_pba <= wid_ba[WID_WISCRT2]; wid_px <= 50; wid_py <= 50 + (wid_lh << 1); st <= S_WID_PD; end
                    6:  begin wid_tv <= wi_cnt_secret[0]; wid_tx <= 270; wid_ty <= 50 + (wid_lh << 1); st <= S_WID_PCT; end
                    7:  begin wid_pba <= wid_ba[WID_WITIME]; wid_px <= 16; wid_py <= 168; st <= S_WID_PD; end
                    8:  begin wid_tv <= wi_cnt_time; wid_tx <= 144; wid_ty <= 168; st <= S_WID_TM; end
                    9:  if ($signed(wi_epsd) < 3) begin wid_pba <= wid_ba[WID_WIPAR]; wid_px <= 176; wid_py <= 168; st <= S_WID_PD; end
                    10: if ($signed(wi_epsd) < 3) begin wid_tv <= wi_cnt_par; wid_tx <= 304; wid_ty <= 168; st <= S_WID_TM; end
                    default: st <= S_WID_END;
                endcase
            end
            // ---- 10 §5.5 cooperative ----
            S_WID_NGS: begin
                wid_step <= wid_step + 1;
                wid_pret <= S_WID_NGS; wid_fret <= S_WID_NGS; wid_hret <= S_WID_NGL;
                case (wid_step)
                    0: st <= S_WID_LF;
                    1: begin wid_hba <= wid_ba[WID_STFST01]; st <= S_WID_HDR; end
                    2: begin wid_pba <= wid_ba[WID_WIOSTK]; wid_px <= wid_L + 64; wid_py <= 50; wid_pal <= 1; st <= S_WID_PDA; end
                    3: begin
                        wid_y <= 50 + wid_h;   // height of wiostk
                        wid_pba <= (wid_ba[WID_WIOBJ] != 0) ? wid_ba[WID_WIOBJ] : wid_ba[WID_WIOSTI];
                        wid_px <= wid_L + 128; wid_py <= 50; wid_pal <= 1; st <= S_WID_PDA;
                    end
                    4: begin wid_pba <= wid_ba[WID_WIOSTS]; wid_px <= wid_L + 192; wid_py <= 50; wid_pal <= 1; st <= S_WID_PDA; end
                    5: if (wi_dofrags != 0) begin wid_pba <= wid_ba[WID_WIFRGS]; wid_px <= wid_L + 256; wid_py <= 50; wid_pal <= 1; st <= S_WID_PDA; end
                    default: begin wid_i <= 0; wid_sub <= 0; st <= S_WID_NGP; end
                endcase
            end
            S_WID_NGL: begin wid_L <= 32 + wid_div2(wid_w) + ((wi_dofrags != 0) ? 0 : 32); st <= S_WID_NGS; end
            S_WID_NGP: begin   // rows of the players in the game
                wid_pret <= S_WID_NGP; wid_tret <= S_WID_NGP; wid_nret <= S_WID_NGP;
                if (wid_i == 4) st <= S_WID_END;
                else if (wi_plyr_in[wid_i[1:0]] == 0) wid_i <= wid_i + 1;
                else begin
                    wid_sub <= wid_sub + 1;
                    case (wid_sub)
                        0: begin wid_pba <= wid_ba[WID_STPB0 + wid_i]; wid_px <= wid_L; wid_py <= wid_y; wid_pal <= 1; st <= S_WID_PDA; end
                        1: if (wid_i == wminfo_pnum) begin wid_pba <= wid_ba[WID_STFST01]; wid_px <= wid_L - wid_w; wid_py <= wid_y; st <= S_WID_PD; end
                        2: begin wid_tv <= wi_cnt_kills[wid_i[1:0]]; wid_tx <= wid_L + 64 - wid_pcw; wid_ty <= wid_y + 10; st <= S_WID_PCT; end
                        3: begin wid_tv <= wi_cnt_items[wid_i[1:0]]; wid_tx <= wid_L + 128 - wid_pcw; wid_ty <= wid_y + 10; st <= S_WID_PCT; end
                        4: begin wid_tv <= wi_cnt_secret[wid_i[1:0]]; wid_tx <= wid_L + 192 - wid_pcw; wid_ty <= wid_y + 10; st <= S_WID_PCT; end
                        5: if (wi_dofrags != 0) begin
                               wid_nv <= wi_cnt_frags[wid_i[1:0]]; wid_nd <= 32'hFFFFFFFF; wid_nx <= wid_L + 256; wid_ny <= wid_y + 10; st <= S_WID_NUM;
                           end
                        default: begin wid_y <= wid_y + 33; wid_i <= wid_i + 1; wid_sub <= 0; end
                    endcase
                end
            end
            // ---- 10 §5.6 deathmatch ----
            S_WID_DMS: begin
                wid_step <= wid_step + 1;
                wid_pret <= S_WID_DMS; wid_fret <= S_WID_DMS;
                case (wid_step)
                    0: st <= S_WID_LF;
                    1: begin wid_pba <= wid_ba[WID_WIMSTT]; wid_px <= 269; wid_py <= 45; wid_pal <= 2; st <= S_WID_PDA; end
                    2: begin wid_pba <= wid_ba[WID_WIKILRS]; wid_px <= 10; wid_py <= 100; st <= S_WID_PD; end
                    3: begin wid_pba <= wid_ba[WID_WIVCTMS]; wid_px <= 5; wid_py <= 50; st <= S_WID_PD; end
                    default: begin wid_i <= 0; wid_sub <= 0; st <= S_WID_DMP; end
                endcase
            end
            S_WID_DMP: begin   // the players' pictures: column 82 + 40 i, row 68 + 33 i
                wid_pret <= S_WID_DMP;
                if (wid_i == 4) begin wid_i <= 0; wid_j <= 0; wid_sub <= 0; st <= S_WID_DMQ; end
                else if (wi_plyr_in[wid_i[1:0]] == 0) wid_i <= wid_i + 1;
                else begin
                    wid_sub <= wid_sub + 1;
                    case (wid_sub)
                        0: begin wid_pba <= wid_ba[WID_STPB0 + wid_i]; wid_px <= 82 + 40 * wid_i; wid_py <= 35; wid_pal <= 2; st <= S_WID_PDA; end
                        1: begin wid_pba <= wid_ba[WID_STPB0 + wid_i]; wid_px <= 42; wid_py <= 68 + 33 * wid_i; wid_pal <= 2; st <= S_WID_PDA; end
                        2: if (wid_i == wminfo_pnum) begin
                               wid_pba <= wid_ba[WID_STFDEAD0]; wid_px <= 82 + 40 * wid_i - wid_div2(wid_w); wid_py <= 35; st <= S_WID_PD;
                           end
                        3: if (wid_i == wminfo_pnum) begin
                               wid_pba <= wid_ba[WID_STFST01]; wid_px <= 42 - wid_div2(wid_w); wid_py <= 68 + 33 * wid_i; st <= S_WID_PD;
                           end
                        default: begin wid_i <= wid_i + 1; wid_sub <= 0; end
                    endcase
                end
            end
            S_WID_DMQ: begin   // frags on each player and the sum, two digits
                wid_nret <= S_WID_DMQ;
                if (wid_i == 4) st <= S_WID_END;
                else if (wi_plyr_in[wid_i[1:0]] == 0) wid_i <= wid_i + 1;
                else if (wid_sub == 0) begin
                    if (wid_j == 4) wid_sub <= 1;
                    else begin
                        wid_j <= wid_j + 1;
                        if (wi_plyr_in[wid_j[1:0]] != 0) begin
                            wid_nv <= wi_dm_frags16[{wid_i[1:0], wid_j[1:0]}]; wid_nd <= 2;
                            wid_nx <= 82 + 40 * wid_j + wid_numw; wid_ny <= 78 + 33 * wid_i; st <= S_WID_NUM;
                        end
                    end
                end else begin
                    wid_i <= wid_i + 1; wid_j <= 0; wid_sub <= 0;
                    wid_nv <= wi_dm_totals[wid_i[1:0]]; wid_nd <= 2; wid_nx <= 269 + wid_numw; wid_ny <= 78 + 33 * wid_i; st <= S_WID_NUM;
                end
            end
            // ---- 10 §5.7 map and end phase ----
            S_WID_MP: begin
                wid_onret <= S_WID_MP1; wid_fret <= S_WID_END;
                if (is_doom2 != 0) st <= (wminfo_next != 30) ? S_WID_EL : S_WID_END;   // not before MAP31 (mistake kept)
                else if ($signed(wi_epsd) > 2) st <= S_WID_EL;                         // episode 4: only the text
                else begin wid_last <= (wminfo_last == 8) ? wminfo_next - 1 : wminfo_last; wid_i <= 0; st <= S_WID_MP1; end
            end
            S_WID_MP1: begin   // marks on the completed maps
                if ($signed({28'd0, wid_i}) <= $signed(wid_last) && wid_i <= 8) begin
                    wid_on_n <= wid_i; wid_i <= wid_i + 1;
                    wid_on_c0 <= wid_ba[WID_WISPLAT]; wid_on_c1 <= wid_ba[WID_WISPLAT]; st <= S_WID_ON;
                end else st <= S_WID_MP2;
            end
            S_WID_MP2: begin   // the secret map
                wid_onret <= S_WID_MP3;
                if (wminfo_didsecret != 0) begin wid_on_n <= 8; wid_on_c0 <= wid_ba[WID_WISPLAT]; wid_on_c1 <= wid_ba[WID_WISPLAT]; st <= S_WID_ON; end
                else st <= S_WID_MP3;
            end
            S_WID_MP3: begin   // the pointer on the next map
                wid_onret <= S_WID_EL;
                if (wid_ptr && wminfo_next <= 8) begin
                    wid_on_n <= wminfo_next[3:0]; wid_on_c0 <= wid_ba[WID_WIURH0]; wid_on_c1 <= wid_ba[WID_WIURH1]; st <= S_WID_ON;
                end else st <= S_WID_EL;
            end
            // WI_drawOnLnode: the first graphic that fits completely, else nothing
            S_WID_ON: begin wid_on_i <= 1'b0; wid_hba <= wid_on_c0; wid_hret <= S_WID_ON1; st <= S_WID_HDR; end
            S_WID_ON1: begin
                if (wid_on_fit) begin
                    wid_pba <= wid_on_i ? wid_on_c1 : wid_on_c0; wid_px <= wid_on_xy[31:16]; wid_py <= wid_on_xy[15:0];
                    wid_pret <= wid_onret; st <= S_WID_PD;
                end else if (!wid_on_i) begin wid_on_i <= 1'b1; wid_hba <= wid_on_c1; st <= S_WID_HDR; end
                else st <= wid_onret;
            end

            // =====================================================================================
            // finale (10 §6)
            // =====================================================================================
            S_WID_F0: begin
                if (finalestage == 2) st <= S_WID_CA;
                else if (finalestage == 0) st <= S_WID_TX;
                else begin   // 10 §6.2 end pictures of Doom 1
                    wid_px <= 0; wid_py <= 0; wid_pret <= S_WID_END;
                    case (gameepisode)
                        1: begin wid_pba <= (gamemode_edition == FL_EDITION_RETAIL) ? wid_ba[WID_CREDIT] : wid_ba[WID_HELP2]; st <= S_WID_PD; end
                        2: begin wid_pba <= wid_ba[WID_VICTORY2]; st <= S_WID_PD; end
                        3: st <= S_WID_BN;
                        4: begin wid_pba <= wid_ba[WID_ENDPIC]; st <= S_WID_PD; end
                        default: st <= S_WID_END;
                    endcase
                end
            end
            // ---- 10 §6.1 the flat in tiles, then the text ----
            S_WID_TX: begin
                if (deh_bgflat[finale_flatidx[3:0]] != 0) begin wid_n0 <= deh_bgflat[finale_flatidx[3:0]]; wid_n1 <= deh_bgflat1[finale_flatidx[3:0]]; end
                else begin wid_n0 <= wid_bgname_w[31:0]; wid_n1 <= wid_bgname_w[63:32]; end
                wid_lret <= S_WID_TX1; st <= S_WID_LK;
            end
            S_WID_TX1: begin
                if (wid_lba == 0) begin err_code <= WID_E_FLAT; st <= S_HALT; end
                else begin fl_rp_cmd <= 3; fl_rp_a0 <= wid_lba; fl_rp_a1 <= 0; `CALL(S_FL_RCMD, S_WID_TX2) end
            end
            S_WID_TX2: begin   // the font graphics are looked up by the font drawer (it draws nothing at x 320)
                if (!hu_init) begin hu_txt <= finale_text; hu_arg <= finale_text; hu_x <= 320; hu_y <= 0; hu_ret <= S_WID_TX3; st <= S_HU_TEXT; end
                else st <= S_WID_TX3;
            end
            S_WID_TX3: `DIVS({{32{wid_ft10[31]}}, wid_ft10}, 32'sd3, S_WID_TX4)
            S_WID_TX4: begin
                wid_cnt <= div_q[31:0]; wid_cx <= 10; wid_cy <= 10;
                if ($signed(div_q[31:0]) <= 0) st <= S_WID_END;
                else begin tx_txt <= finale_text; tx_ret <= S_WID_TX5; st <= S_TX_OPEN; end
            end
            S_WID_TX5: begin
                if (wid_cnt == 0) st <= S_WID_END;
                else begin tx_ret <= S_WID_TX6; st <= S_TX_GET; end
            end
            S_WID_TX6: begin
                wid_cnt <= wid_cnt - 1;
                if (tx_c == 0) st <= S_WID_END;
                else if (tx_c == 8'd10) begin wid_cx <= 10; wid_cy <= wid_cy + 11; st <= S_WID_TX5; end   // line break
                else if (wid_font) begin wid_ch <= hu_uc; fl_rd_ba <= hu_ba[hu_uc - 8'd33]; `CALL(S_FL_RD32, S_WID_TX7) end
                else begin wid_cx <= wid_cx + 4; st <= S_WID_TX5; end
            end
            S_WID_TX7: begin
                if ($signed(wid_cx + sx16(rv0)) > 320) st <= S_WID_END;   // beyond column 320 ends the text
                else begin
                    wid_pba <= hu_ba[wid_ch - 8'd33]; wid_px <= wid_cx; wid_py <= wid_cy; wid_cx <= wid_cx + sx16(rv0);
                    wid_pret <= S_WID_TX5; st <= S_WID_PD;
                end
            end
            // ---- 10 §6.3 the cast: background, name, sprite ----
            S_WID_CA: begin
                if (deh_bgflat[10] != 0) begin wid_n0 <= deh_bgflat[10]; wid_n1 <= deh_bgflat1[10]; end
                else begin wid_n0 <= wid_bossback[31:0]; wid_n1 <= wid_bossback[63:32]; end
                wid_lret <= S_WID_CA1; st <= S_WID_LK;
            end
            S_WID_CA1: begin wid_pba <= wid_lba; wid_px <= 0; wid_py <= 0; wid_pret <= S_WID_CA2; st <= S_WID_PD; end
            S_WID_CA2: begin
                if (!hu_init) begin hu_txt <= wid_castname(castnum[4:0]); hu_arg <= wid_castname(castnum[4:0]); hu_x <= 320; hu_y <= 0; hu_ret <= S_WID_CA3; st <= S_HU_TEXT; end
                else st <= S_WID_CA3;
            end
            S_WID_CA3: begin tx_txt <= wid_castname(castnum[4:0]); wid_tw <= 0; tx_ret <= S_WID_CA4; st <= S_TX_OPEN; end
            S_WID_CA4: begin tx_ret <= S_WID_CA5; st <= S_TX_GET; end
            S_WID_CA5: begin   // width of the name
                if (tx_c == 0) st <= S_WID_CA7;
                else if (wid_font) begin fl_rd_ba <= hu_ba[hu_uc - 8'd33]; `CALL(S_FL_RD32, S_WID_CA6) end
                else begin wid_tw <= wid_tw + 4; st <= S_WID_CA4; end
            end
            S_WID_CA6: begin wid_tw <= wid_tw + sx16(rv0); st <= S_WID_CA4; end
            S_WID_CA7: begin wid_cx <= 160 - wid_div2(wid_tw); tx_txt <= wid_castname(castnum[4:0]); tx_ret <= S_WID_CA8; st <= S_TX_OPEN; end
            S_WID_CA8: begin tx_ret <= S_WID_CA9; st <= S_TX_GET; end
            S_WID_CA9: begin   // the name at y 180
                if (tx_c == 0) st <= S_WID_CA11;
                else if (wid_font) begin wid_ch <= hu_uc; fl_rd_ba <= hu_ba[hu_uc - 8'd33]; `CALL(S_FL_RD32, S_WID_CA10) end
                else begin wid_cx <= wid_cx + 4; st <= S_WID_CA8; end
            end
            S_WID_CA10: begin
                wid_pba <= hu_ba[wid_ch - 8'd33]; wid_px <= wid_cx; wid_py <= 180; wid_cx <= wid_cx + sx16(rv0);
                wid_pret <= S_WID_CA8; st <= S_WID_PD;
            end
            S_WID_CA11: `STATE(caststate, S_WID_CA12)
            S_WID_CA12: begin   // sprite frame of the state, view for angle 0 (or all directions)
                wid_sf <= SPRDEF_BASE + `STT_SPRITE * 464 + ((`STT_FRAME & 32'h7FFF) << 4);
                `MRD(SPRDEF_BASE + `STT_SPRITE * 464 + ((`STT_FRAME & 32'h7FFF) << 4) + SF_LUMP, S_WID_CA13)
            end
            S_WID_CA13: begin wid_lump <= mrd; `MRD(wid_sf + SF_FLIP, S_WID_CA14) end
            S_WID_CA14: begin wid_flip <= mrd[0]; wl_lump <= wid_lump; `CALL(S_WPOS, S_WID_CA15) end
            S_WID_CA15: begin wid_pba <= rv0; wid_px <= 160; wid_py <= 170; wid_pflip <= wid_flip; wid_pret <= S_WID_END; st <= S_WID_PD; end
            // ---- 10 §6.2 episode 3: pfub2 | pfub1 scrolled, then end0..end6 ----
            S_WID_BN: begin
                if (wid_bsc < 320) begin   // pfub2 from column wid_bsc at screen column 0
                    if (wid_ba[WID_PFUB2] == 0) begin err_code <= WID_E_MISSING; st <= S_HALT; end
                    else begin fl_rp_cmd <= 4; fl_rp_a0 <= wid_ba[WID_PFUB2]; fl_rp_a1 <= {2'b00, wid_bin, wid_bsc, 10'd0}; `CALL(S_FL_RCMD, S_WID_BN1) end
                end else st <= S_WID_BN1;
            end
            S_WID_BN1: begin
                if (wid_bsc > 0) begin    // pfub1 from column 0 at screen column 320 - wid_bsc
                    if (wid_ba[WID_PFUB1] == 0) begin err_code <= WID_E_MISSING; st <= S_HALT; end
                    else begin fl_rp_cmd <= 4; fl_rp_a0 <= wid_ba[WID_PFUB1]; fl_rp_a1 <= {2'b00, wid_bsc, 10'd0, wid_bin}; `CALL(S_FL_RCMD, S_WID_BN2) end
                end else st <= S_WID_BN2;
            end
            S_WID_BN2: begin
                wid_px <= 108; wid_py <= 68; wid_pret <= S_WID_END;
                if ($signed(finale_tics) < 1130) st <= S_WID_END;
                else if ($signed(finale_tics) < 1180) begin wid_laststage <= 0; wid_pba <= wid_ba[WID_END0]; st <= S_WID_PD; end
                else `DIVS({32'd0, finale_tics - 32'd1180}, 32'sd5, S_WID_BN3)
            end
            S_WID_BN3: begin
                wid_stage <= (div_q > 6) ? 32'd6 : div_q[31:0];
                st <= S_WID_BN4;
            end
            S_WID_BN4: begin
                if ($signed(wid_stage) > $signed(wid_laststage)) begin
                    wid_laststage <= wid_stage;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PISTOL; `CALL(S_S_STARTSOUND, S_WID_BN5)
                end else st <= S_WID_BN5;
            end
            S_WID_BN5: begin wid_pba <= wid_ba[WID_END0 + wid_stage]; st <= S_WID_PD; end
