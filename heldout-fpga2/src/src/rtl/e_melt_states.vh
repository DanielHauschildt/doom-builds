// e_melt_states.vh -- screen melt (10 §7, 09 §14.2; f_wipe.c wipe_initMelt / wipe_doMelt and the wipe
// loop of D_Display).  Entered from S_FL_DD_WIPE inside the D_Display frame after the new picture (with
// pause graphic and menu) was drawn into the screen; ends with the normal copy S_FL_DD_COPY (which
// returns from D_Display).  No tics, no commands and no key handling during the melt: NetUpdate isn't
// called, so the time steps that pass are seen by the next NetUpdate (at most 3 commands wait).
// Progress: melt drawing done (offsets, steps by real time, compose in rtl/fbuf.v, menu mask).
            // ---- the 320 display draws (09 §14.2 "start values"); only the first 160 are used ----
            S_MELT_START: begin ml_k <= 0; ml_mask_en <= 1'b0; st <= S_MELT_R; end
            S_MELT_R: begin
                if (ml_k == 320) begin ml_last <= fl_steps_total - 1; st <= S_MELT_WAIT; end
                else begin
                    if (ml_k == 0) ml_v <= -$signed({5'd0, `M_RANDOM_NEXT[3:0]});
                    else if (ml_v + $signed({7'd0, ml_mod3(`M_RANDOM_NEXT)}) - 9'sd1 > 0) ml_v <= 0;
                    else if (ml_v + $signed({7'd0, ml_mod3(`M_RANDOM_NEXT)}) - 9'sd1 == -9'sd16) ml_v <= -9'sd15;
                    else ml_v <= ml_v + $signed({7'd0, ml_mod3(`M_RANDOM_NEXT)}) - 9'sd1;
                    `M_RANDOM_STEP;
                    ml_k <= ml_k + 1'b1;
                    st <= S_MELT_R1;
                end
            end
            S_MELT_R1: begin                                  // store the offset just made
                if (ml_k <= 160) begin ml_off[ml_k - 1] <= ml_v; ml_we <= 1'b1; ml_idx <= ml_k[7:0] - 8'd1; ml_val <= ml_v; end
                st <= S_MELT_R;
            end
            // ---- each refresh: as many steps as time steps have passed, at least one ----
            S_MELT_WAIT: begin
                if (fl_steps_total != ml_last) begin
                    ml_tics <= fl_steps_total - ml_last; ml_last <= fl_steps_total; ml_done <= 1'b1;
                    ml_k <= 0; st <= S_MELT_STEP;
                end
            end
            S_MELT_STEP: begin                                // one band per clock
                if (ml_k == 160) st <= S_MELT_STEP1;
                else begin
                    if (ml_off[ml_k] < 9'sd200) ml_done <= 1'b0;
                    ml_off[ml_k] <= ml_stepv(ml_off[ml_k]);
                    ml_we <= 1'b1; ml_idx <= ml_k[7:0]; ml_val <= ml_stepv(ml_off[ml_k]);
                    ml_k <= ml_k + 1'b1;
                end
            end
            S_MELT_STEP1: begin
                if (ml_tics != 1) begin ml_tics <= ml_tics - 1; ml_k <= 0; st <= S_MELT_STEP; end
                else if (ml_done) begin copy_melt <= 1'b0; st <= S_FL_DD_COPY; end   // over: the new picture
                else st <= S_MELT_SHOW;
            end
            // compose: band b shows new rows 0..f-1 and the old picture moved down by f; the menu's
            // pixels (drawn again over every refresh in the original) come from the new picture.
            S_MELT_SHOW: begin copy_melt <= 1'b1; copy_start <= 1'b1; st <= S_MELT_SHOW1; end
            S_MELT_SHOW1: if (!copy_start && !copy_busy) begin copy_melt <= 1'b0; st <= S_MELT_WAIT; end

            // ---- F_CastResponder (10 §6.3 "Keys", 01 §2.2 step 5): the key is used up; a character that
            // isn't dying yet dies: death state and its duration, step count 0, no attack, death sound ----
            S_FCAST_KEY: begin
                if (castdeath != 0) st <= S_FL_EV;
                else begin castdeath <= 1; `MINFO(fl_castorder(castnum), MI_DEATH_STATE, S_FCAST_K1) end
            end
            S_FCAST_K1: begin caststate <= mi_q; `STATE(mi_q, S_FCAST_K2) end
            S_FCAST_K2: begin
                casttics <= `STT_TICS; castframes <= 0; castattacking <= 0;
                `MINFO(fl_castorder(castnum), MI_DEATH_SOUND, S_FCAST_K3)
            end
            S_FCAST_K3: begin
                if (mi_q != 0) begin
                    ml_cr <= call_ret; S_StartSound_origin <= 0; S_StartSound_sfx <= mi_q; `CALL(S_S_STARTSOUND, S_FCAST_K4)
                end else st <= S_FL_EV;
            end
            S_FCAST_K4: begin call_ret <= ml_cr; st <= S_FL_EV; end
