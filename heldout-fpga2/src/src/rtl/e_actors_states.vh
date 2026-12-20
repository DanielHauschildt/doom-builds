// e_actors_states.vh -- states of the actors area: model/p_enemy.c (ch 06), p_pspr.c (ch 07 §1-§3),
// p_inter.c (ch 07 §4-§7), p_user.c (ch 04 §9).  Hand-written, statement by statement.
//
// Recursion rule used throughout this file: a non-leaf function copies its arguments into its own
// LOCAL registers (ac_<fn>_*) in its entry state, in the same state as the PUSHF that saves the
// caller's copies of those locals; after any call it reads only locals (argument registers may
// have been overwritten by a nested call of the same function).  Exits: POPF + restore.
// "Leaf-like" functions (no call, or only tail calls / calls of non-reentrant leaves with
// call_ret kept in a register) use their argument registers directly.

// =====================================================================================
// P_NoiseAlert (ch 06 §1) -- exported; tail-calls P_RecursiveSound(mo_sector(emitter), 0)
// =====================================================================================
            S_P_NOISEALERT: begin
                soundtarget <= P_NoiseAlert_target;
                validcount  <= validcount + 1;
                `MRD(P_NoiseAlert_emitter + MO_SUBSEC, S_NA_1)
            end
            S_NA_1: `MRD(mrd + SS_SECTOR, S_NA_2)
            S_NA_2: begin ac_rs_asec <= mrd; ac_rs_asb <= 0; st <= S_RS; end
// ---- P_RecursiveSound(sec, soundblocks) (ch 06 §1): depth-first flood, recursive ----
            S_RS: begin
                `PUSHF({ac_rs_sec, ac_rs_sb, ac_rs_n, ac_rs_lst, ac_rs_i, 320'd0});
                ac_rs_sec <= ac_rs_asec; ac_rs_sb <= ac_rs_asb;
                `MRD(ac_rs_asec + SEC_VALID, S_RS_1)
            end
            S_RS_1: if (mrd == validcount) `MRD(ac_rs_sec + SEC_SNDTRAV, S_RS_2) else st <= S_RS_3;
            S_RS_2: if ($signed(mrd) <= $signed(ac_rs_sb + 32'd1)) st <= S_RS_X; else st <= S_RS_3;
            S_RS_3: `MWR(ac_rs_sec + SEC_VALID, validcount, S_RS_4)
            S_RS_4: `MWR(ac_rs_sec + SEC_SNDTRAV, ac_rs_sb + 32'd1, S_RS_5)
            S_RS_5: `MWR(ac_rs_sec + SEC_SNDTARGET, soundtarget, S_RS_6)
            S_RS_6: `MRD(ac_rs_sec + SEC_LINECOUNT, S_RS_7)
            S_RS_7: begin ac_rs_n <= mrd; `MRD(ac_rs_sec + SEC_LINES, S_RS_8) end
            S_RS_8: begin ac_rs_lst <= mrd; ac_rs_i <= 0; st <= S_RS_L; end
            S_RS_L: if ($signed(ac_rs_i) >= $signed(ac_rs_n)) st <= S_RS_X; else `MRD(ac_rs_lst + ac_rs_i, S_RS_L1)
            S_RS_L1: begin ac_rs_ln <= mrd; `MRD(mrd + LN_FLAGS, S_RS_L2) end
            S_RS_L2: begin ac_rs_fl <= mrd; if (!mrd[2]) st <= S_RS_NX; else `MRD(ac_rs_ln + LN_FRONTSEC, S_RS_L3) end
            S_RS_L3: begin ac_rs_front <= mrd; `MRD(ac_rs_ln + LN_BACKSEC, S_RS_L4) end
            S_RS_L4: begin ac_rs_back <= mrd; if (mrd == 0) st <= S_RS_NX; else `MRD(ac_rs_front + SEC_CEILH, S_RS_L5) end
            S_RS_L5: begin ac_rs_t0 <= mrd; `MRD(ac_rs_back + SEC_CEILH, S_RS_L6) end
            S_RS_L6: begin ac_rs_top <= acf_smin(ac_rs_t0, mrd); `MRD(ac_rs_front + SEC_FLOORH, S_RS_L7) end
            S_RS_L7: begin ac_rs_t0 <= mrd; `MRD(ac_rs_back + SEC_FLOORH, S_RS_L8) end
            S_RS_L8: begin
                if ($signed(ac_rs_top - acf_smax(ac_rs_t0, mrd)) <= 0) st <= S_RS_NX;   // closed: stops
                else begin
                    ac_rs_asec <= (ac_rs_front == ac_rs_sec) ? ac_rs_back : ac_rs_front;
                    if (ac_rs_fl[6]) begin                                            // sound-blocking
                        if (ac_rs_sb == 0) begin ac_rs_asb <= 1; `CALL(S_RS, S_RS_NX) end
                        else st <= S_RS_NX;
                    end else begin ac_rs_asb <= ac_rs_sb; `CALL(S_RS, S_RS_NX) end
                end
            end
            S_RS_NX: begin ac_rs_i <= ac_rs_i + 1; st <= S_RS_L; end
            S_RS_X: `POPF(S_RS_R)
            S_RS_R: begin {ac_rs_sec, ac_rs_sb, ac_rs_n, ac_rs_lst, ac_rs_i} <= `FRAME >> 320; st <= `FRAME_RET; end

// =====================================================================================
// P_CheckMeleeRange(actor) (ch 06 §3.1) -> rv0 (non-zero = in reach); tail-calls P_CheckSight
// =====================================================================================
            S_CMR: `MRD(ac_cmr_actor + MO_TARGET, S_CMR_1)
            S_CMR_1: begin ac_cmr_pl <= mrd; if (mrd == 0) begin rv0 <= 0; `RET_LEAF; end else `MRD(mrd + MO_X, S_CMR_2) end
            S_CMR_2: begin ac_cmr_px <= mrd; `MRD(ac_cmr_pl + MO_Y, S_CMR_3) end
            S_CMR_3: begin ac_cmr_py <= mrd; `MRD(ac_cmr_actor + MO_X, S_CMR_4) end
            S_CMR_4: begin ac_cmr_px <= ac_cmr_px - mrd; `MRD(ac_cmr_actor + MO_Y, S_CMR_5) end
            S_CMR_5: begin ac_cmr_dist <= aprox_dist(ac_cmr_px, ac_cmr_py - mrd); `MRD(ac_cmr_pl + MO_TYPE, S_CMR_6) end
            S_CMR_6: `MINFO(mrd, MI_RADIUS, S_CMR_7)
            S_CMR_7: if ($signed(ac_cmr_dist) >= $signed(32'd2883584 + mi_q)) begin rv0 <= 0; `RET_LEAF; end   // 44 units + radius
                     else begin P_CheckSight_t1 <= ac_cmr_actor; P_CheckSight_t2 <= ac_cmr_pl; st <= S_P_CHECKSIGHT; end

// =====================================================================================
// P_CheckMissileRange(actor) (ch 06 §3.2) -> rv0
// =====================================================================================
            S_CMI: begin `PUSHF({ac_cmi_a, ac_cmi_t, 416'd0}); ac_cmi_a <= ac_cmi_actor; `MRD(ac_cmi_actor + MO_TARGET, S_CMI_1) end
            S_CMI_1: begin ac_cmi_t <= mrd; P_CheckSight_t1 <= ac_cmi_a; P_CheckSight_t2 <= mrd; `CALL(S_P_CHECKSIGHT, S_CMI_2) end
            S_CMI_2: if (rv0 == 0) st <= S_CMI_R0; else `MRD(ac_cmi_a + MO_FLAGS, S_CMI_3)                  // 1
            S_CMI_3: if (mrd & MF_JUST_HURT) `MWR(ac_cmi_a + MO_FLAGS, mrd & ~MF_JUST_HURT, S_CMI_R1)      // 2
                     else `MRD(ac_cmi_a + MO_REACTION, S_CMI_4)
            S_CMI_4: if (mrd != 0) st <= S_CMI_R0; else `MRD(ac_cmi_t + MO_X, S_CMI_5)                       // 3
            S_CMI_5: begin ac_cmi_dx <= mrd; `MRD(ac_cmi_t + MO_Y, S_CMI_6) end                               // 4
            S_CMI_6: begin ac_cmi_dy <= mrd; `MRD(ac_cmi_a + MO_X, S_CMI_7) end
            S_CMI_7: begin ac_cmi_dx <= ac_cmi_dx - mrd; `MRD(ac_cmi_a + MO_Y, S_CMI_8) end
            S_CMI_8: begin ac_cmi_dist <= aprox_dist(ac_cmi_dx, ac_cmi_dy - mrd) - 32'h00400000; `MRD(ac_cmi_a + MO_TYPE, S_CMI_9) end
            S_CMI_9: begin ac_cmi_type <= mrd; `MINFO(mrd, MI_MELEE_STATE, S_CMI_10) end
            S_CMI_10: begin
                if (mi_q == 0) ac_cmi_dist <= $signed(ac_cmi_dist - 32'h00800000) >>> 16;
                else           ac_cmi_dist <= $signed(ac_cmi_dist) >>> 16;
                st <= S_CMI_11;
            end
            S_CMI_11: begin                                                                                  // 5, 6
                if ((ac_cmi_type == MT_ARCH_VILE && $signed(ac_cmi_dist) > 896) ||
                    (ac_cmi_type == MT_REVENANT && $signed(ac_cmi_dist) < 196)) st <= S_CMI_R0;
                else begin ac_cmi_dist <= acf_mrdist(ac_cmi_dist, ac_cmi_type); st <= S_CMI_12; end
            end
            S_CMI_12: begin `P_RANDOM_STEP;                                                                  // 7
                rv0 <= ($signed({24'd0, `P_RANDOM_NEXT}) < $signed(ac_cmi_dist)) ? 32'd0 : 32'd1; st <= S_CMI_X; end
            S_CMI_R0: begin rv0 <= 0; st <= S_CMI_X; end
            S_CMI_R1: begin rv0 <= 1; st <= S_CMI_X; end
            S_CMI_X: `POPF(S_CMI_R)
            S_CMI_R: begin {ac_cmi_a, ac_cmi_t} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// P_Move(actor) (ch 06 §4.1) -> rv0
// =====================================================================================
            S_MV: begin `PUSHF({ac_mv_a, ac_mv_good, 416'd0}); ac_mv_a <= ac_mv_actor; `MRD(ac_mv_actor + MO_MOVEDIR, S_MV_1) end
            S_MV_1: begin
                ac_mv_dir <= mrd;
                if (mrd == 8) st <= S_MV_R0;
                else if (mrd > 8) begin err_code <= 8'hA0; st <= S_HALT; end              // "Weird actor->movedir!"
                else `MRD(ac_mv_a + MO_TYPE, S_MV_2)
            end
            S_MV_2: `MINFO(mrd, MI_SPEED, S_MV_3)
            S_MV_3: begin mul_a <= mi_q; mul_b <= acf_xspeed(ac_mv_dir); `MRD(ac_mv_a + MO_X, S_MV_4) end
            S_MV_4: begin ac_mv_tx <= mrd + mul_p[31:0]; mul_b <= acf_yspeed(ac_mv_dir); `MRD(ac_mv_a + MO_Y, S_MV_5) end
            S_MV_5: begin P_TryMove_mo <= ac_mv_a; P_TryMove_x <= ac_mv_tx; P_TryMove_y <= mrd + mul_p[31:0]; `CALL(S_P_TRYMOVE, S_MV_6) end
            S_MV_6: if (rv0 != 0) `MRD(ac_mv_a + MO_FLAGS, S_MV_20) else `MRD(ac_mv_a + MO_FLAGS, S_MV_7)
            S_MV_7: begin ac_mv_fl <= mrd;                                                   // 1. floating monster
                if ((mrd & MF_FLOATS) && floatok != 0) `MRD(ac_mv_a + MO_Z, S_MV_8) else st <= S_MV_10; end
            S_MV_8: `MWR(ac_mv_a + MO_Z, ($signed(mrd) < $signed(tmfloorz)) ? mrd + 32'h00040000 : mrd - 32'h00040000, S_MV_9)
            S_MV_9: `MWR(ac_mv_a + MO_FLAGS, ac_mv_fl | MF_ADJUSTING_HEIGHT, S_MV_R1)
            S_MV_10: if ($signed(numspechit) <= 0) st <= S_MV_R0;                          // 2
                     else begin ac_mv_good <= 0; `MWR(ac_mv_a + MO_MOVEDIR, 32'd8, S_MV_11) end
            S_MV_11: begin                                                                   // 3. last to first
                numspechit <= numspechit - 1;
                if (numspechit == 0) begin rv0 <= ac_mv_good; st <= S_MV_X; end
                else `MRD(SPECHIT_BASE + numspechit - 1, S_MV_12)
            end
            S_MV_12: begin P_UseSpecialLine_thing <= ac_mv_a; P_UseSpecialLine_line <= mrd; P_UseSpecialLine_side <= 0;
                `CALL(S_P_USESPECIALLINE, S_MV_13) end
            S_MV_13: begin if (rv0 != 0) ac_mv_good <= 1; st <= S_MV_11; end
            S_MV_20: `MWR(ac_mv_a + MO_FLAGS, mrd & ~MF_ADJUSTING_HEIGHT, (mrd & MF_FLOATS) ? S_MV_R1 : S_MV_21)
            S_MV_21: `MRD(ac_mv_a + MO_FLOORZ, S_MV_22)
            S_MV_22: `MWR(ac_mv_a + MO_Z, mrd, S_MV_R1)
            S_MV_R0: begin rv0 <= 0; st <= S_MV_X; end
            S_MV_R1: begin rv0 <= 1; st <= S_MV_X; end
            S_MV_X: `POPF(S_MV_R)
            S_MV_R: begin {ac_mv_a, ac_mv_good} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- P_TryWalk(actor) (ch 06 §4.2) -> rv0 ----
            S_TW: begin `PUSHF({ac_tw_a, 448'd0}); ac_tw_a <= ac_tw_actor; ac_mv_actor <= ac_tw_actor; `CALL(S_MV, S_TW_1) end
            S_TW_1: if (rv0 == 0) st <= S_TW_X;
                    else begin `P_RANDOM_STEP; `MWR(ac_tw_a + MO_MOVECOUNT, {28'd0, `P_RANDOM_NEXT[3:0]}, S_TW_2) end
            S_TW_2: begin rv0 <= 1; st <= S_TW_X; end
            S_TW_X: `POPF(S_TW_R)
            S_TW_R: begin ac_tw_a <= `FRAME >> 448; st <= `FRAME_RET; end

// =====================================================================================
// P_NewChaseDir(actor) (ch 06 §4.3)
// =====================================================================================
            S_NC: begin
                `PUSHF({ac_nc_a, ac_nc_old, ac_nc_turn, ac_nc_dx, ac_nc_dy, ac_nc_d1, ac_nc_d2, ac_nc_tdir, ac_nc_up, 192'd0});
                ac_nc_a <= ac_nc_actor; `MRD(ac_nc_actor + MO_TARGET, S_NC_1)
            end
            S_NC_1: begin ac_nc_t <= mrd; if (mrd == 0) begin err_code <= 8'hA1; st <= S_HALT; end else `MRD(ac_nc_a + MO_MOVEDIR, S_NC_2) end
            S_NC_2: begin ac_nc_old <= mrd; ac_nc_turn <= acf_opposite(mrd); `MRD(ac_nc_t + MO_X, S_NC_3) end
            S_NC_3: begin ac_nc_dx <= mrd; `MRD(ac_nc_t + MO_Y, S_NC_4) end
            S_NC_4: begin ac_nc_dy <= mrd; `MRD(ac_nc_a + MO_X, S_NC_5) end
            S_NC_5: begin ac_nc_dx <= ac_nc_dx - mrd; `MRD(ac_nc_a + MO_Y, S_NC_6) end
            S_NC_6: begin ac_nc_dy <= ac_nc_dy - mrd; st <= S_NC_7; end
            S_NC_7: begin
                ac_nc_d1 <= ($signed(ac_nc_dx) > $signed(32'h000A0000)) ? 32'd0 :
                            ($signed(ac_nc_dx) < $signed(32'hFFF60000)) ? 32'd4 : 32'd8;
                ac_nc_d2 <= ($signed(ac_nc_dy) < $signed(32'hFFF60000)) ? 32'd6 :
                            ($signed(ac_nc_dy) > $signed(32'h000A0000)) ? 32'd2 : 32'd8;
                st <= S_NC_8;
            end
            S_NC_8: if (ac_nc_d1 != 8 && ac_nc_d2 != 8) `MWR(ac_nc_a + MO_MOVEDIR, acf_diag(ac_nc_dx, ac_nc_dy), S_NC_9)   // 1
                    else st <= S_NC_10;
            S_NC_9: if (acf_diag(ac_nc_dx, ac_nc_dy) != ac_nc_turn) begin ac_tw_actor <= ac_nc_a; `CALL(S_TW, S_NC_9B) end
                    else st <= S_NC_10;
            S_NC_9B: st <= (rv0 != 0) ? S_NC_X : S_NC_10;
            S_NC_10: begin `P_RANDOM_STEP;                                                   // 2. draw always made
                if (`P_RANDOM_NEXT > 8'd200 || $signed(fsize(ac_nc_dy)) > $signed(fsize(ac_nc_dx))) begin
                    ac_nc_d1 <= ac_nc_d2; ac_nc_d2 <= ac_nc_d1; end
                st <= S_NC_11; end
            S_NC_11: begin
                if (ac_nc_d1 == ac_nc_turn) ac_nc_d1 <= 8;
                if (ac_nc_d2 == ac_nc_turn) ac_nc_d2 <= 8;
                st <= S_NC_12;
            end
            S_NC_12: if (ac_nc_d1 != 8) `MWR(ac_nc_a + MO_MOVEDIR, ac_nc_d1, S_NC_12A) else st <= S_NC_13;
            S_NC_12A: begin ac_tw_actor <= ac_nc_a; `CALL(S_TW, S_NC_12B) end
            S_NC_12B: st <= (rv0 != 0) ? S_NC_X : S_NC_13;
            S_NC_13: if (ac_nc_d2 != 8) `MWR(ac_nc_a + MO_MOVEDIR, ac_nc_d2, S_NC_13A) else st <= S_NC_14;
            S_NC_13A: begin ac_tw_actor <= ac_nc_a; `CALL(S_TW, S_NC_13B) end
            S_NC_13B: st <= (rv0 != 0) ? S_NC_X : S_NC_14;
            S_NC_14: if (ac_nc_old != 8) `MWR(ac_nc_a + MO_MOVEDIR, ac_nc_old, S_NC_14A) else st <= S_NC_15;   // 3
            S_NC_14A: begin ac_tw_actor <= ac_nc_a; `CALL(S_TW, S_NC_14B) end
            S_NC_14B: st <= (rv0 != 0) ? S_NC_X : S_NC_15;
            S_NC_15: begin `P_RANDOM_STEP;                                                   // 4. any way
                if (`P_RANDOM_NEXT & 8'd1) begin ac_nc_up <= 1; ac_nc_tdir <= 0; end
                else begin ac_nc_up <= 0; ac_nc_tdir <= 7; end
                st <= S_NC_16; end
            S_NC_16: if (ac_nc_tdir > 7) st <= S_NC_18;                                     // 8 going up, -1 going down
                     else if (ac_nc_tdir != ac_nc_turn) `MWR(ac_nc_a + MO_MOVEDIR, ac_nc_tdir, S_NC_17)
                     else ac_nc_tdir <= ac_nc_up[0] ? ac_nc_tdir + 1 : ac_nc_tdir - 1;
            S_NC_17: begin ac_tw_actor <= ac_nc_a; `CALL(S_TW, S_NC_17B) end
            S_NC_17B: if (rv0 != 0) st <= S_NC_X;
                      else begin ac_nc_tdir <= ac_nc_up[0] ? ac_nc_tdir + 1 : ac_nc_tdir - 1; st <= S_NC_16; end
            S_NC_18: if (ac_nc_turn != 8) `MWR(ac_nc_a + MO_MOVEDIR, ac_nc_turn, S_NC_18A) else st <= S_NC_19;  // 5
            S_NC_18A: begin ac_tw_actor <= ac_nc_a; `CALL(S_TW, S_NC_18B) end
            S_NC_18B: st <= (rv0 != 0) ? S_NC_X : S_NC_19;
            S_NC_19: `MWR(ac_nc_a + MO_MOVEDIR, 32'd8, S_NC_X)
            S_NC_X: `POPF(S_NC_R)
            S_NC_R: begin {ac_nc_a, ac_nc_old, ac_nc_turn, ac_nc_dx, ac_nc_dy, ac_nc_d1, ac_nc_d2, ac_nc_tdir, ac_nc_up} <= `FRAME >> 192;
                st <= `FRAME_RET; end

// =====================================================================================
// P_LookForPlayers(actor, allaround) (ch 06 §2.1) -> rv0 -- exported
// =====================================================================================
            S_P_LOOKFORPLAYERS: begin
                `PUSHF({ac_lp_a, ac_lp_all, ac_lp_c, ac_lp_stop, ac_lp_pmo, 320'd0});
                ac_lp_a <= P_LookForPlayers_actor; ac_lp_all <= P_LookForPlayers_allaround; ac_lp_c <= 0;
                `MRD(P_LookForPlayers_actor + MO_LASTLOOK, S_LP_1)
            end
            S_LP_1: begin ac_lp_stop <= (mrd - 1) & 3; st <= S_LP_T; end
            S_LP_T: `MRD(ac_lp_a + MO_LASTLOOK, S_LP_T1)
            S_LP_T1: begin ac_lp_ll <= mrd; ac_lp_p <= PLAYERS_BASE + (mrd << 7); `MRD(PLAYERS_BASE + (mrd << 7) + P_INGAME, S_LP_T2) end
            S_LP_T2: if (mrd == 0) st <= S_LP_INC;                                           // 1
                     else if (ac_lp_c == 2 || ac_lp_ll == ac_lp_stop) begin rv0 <= 0; st <= S_LP_X; end   // 2
                     else begin ac_lp_c <= ac_lp_c + 1; `MRD(ac_lp_p + P_HEALTH, S_LP_T3) end
            S_LP_T3: if ($signed(mrd) <= 0) st <= S_LP_INC; else `MRD(ac_lp_p + P_MO, S_LP_T4)   // 3
            S_LP_T4: begin ac_lp_pmo <= mrd; P_CheckSight_t1 <= ac_lp_a; P_CheckSight_t2 <= mrd; `CALL(S_P_CHECKSIGHT, S_LP_T5) end
            S_LP_T5: if (rv0 == 0) st <= S_LP_INC; else if (ac_lp_all != 0) st <= S_LP_FOUND; else `MRD(ac_lp_a + MO_X, S_LP_T6)
            S_LP_T6: begin ac_lp_ax <= mrd; `MRD(ac_lp_a + MO_Y, S_LP_T7) end                     // 4
            S_LP_T7: begin ac_lp_ay <= mrd; `MRD(ac_lp_pmo + MO_X, S_LP_T8) end
            S_LP_T8: begin ac_lp_px <= mrd; `MRD(ac_lp_pmo + MO_Y, S_LP_T9) end
            S_LP_T9: begin ac_lp_py <= mrd; pa_x1 <= ac_lp_ax; pa_y1 <= ac_lp_ay; pa_x2 <= ac_lp_px; pa_y2 <= mrd; `CALL(S_PTOA, S_LP_T10) end
            S_LP_T10: begin ac_lp_an <= rv0; `MRD(ac_lp_a + MO_ANGLE, S_LP_T11) end
            S_LP_T11: if ((ac_lp_an - mrd) > 32'h40000000 && (ac_lp_an - mrd) < 32'hC0000000 &&
                          $signed(aprox_dist(ac_lp_px - ac_lp_ax, ac_lp_py - ac_lp_ay)) > $signed(32'h00400000)) st <= S_LP_INC;   // behind
                      else st <= S_LP_FOUND;
            S_LP_FOUND: begin rv0 <= 1; `MWR(ac_lp_a + MO_TARGET, ac_lp_pmo, S_LP_X) end            // 5
            S_LP_INC: `MRD(ac_lp_a + MO_LASTLOOK, S_LP_INC1)
            S_LP_INC1: `MWR(ac_lp_a + MO_LASTLOOK, (mrd + 1) & 3, S_LP_T)
            S_LP_X: `POPF(S_LP_R)
            S_LP_R: begin {ac_lp_a, ac_lp_all, ac_lp_c, ac_lp_stop, ac_lp_pmo} <= `FRAME >> 320; st <= `FRAME_RET; end

// =====================================================================================
// A_Look(actor) (ch 06 §2)
// =====================================================================================
            S_AL: begin `PUSHF({ac_al_a, 448'd0}); ac_al_a <= ac_al_actor; `MWR(ac_al_actor + MO_THRESHOLD, 32'd0, S_AL_1) end
            S_AL_1: `MRD(ac_al_a + MO_SUBSEC, S_AL_2)
            S_AL_2: `MRD(mrd + SS_SECTOR, S_AL_3)
            S_AL_3: `MRD(mrd + SEC_SNDTARGET, S_AL_4)
            S_AL_4: begin ac_al_targ <= mrd; if (mrd == 0) st <= S_AL_10; else `MRD(mrd + MO_FLAGS, S_AL_5) end          // 1
            S_AL_5: if (!(mrd & MF_SHOOTABLE)) st <= S_AL_10; else `MWR(ac_al_a + MO_TARGET, ac_al_targ, S_AL_6)
            S_AL_6: `MRD(ac_al_a + MO_FLAGS, S_AL_7)
            S_AL_7: if (mrd & MF_AMBUSH) `AC_SIGHT(ac_al_a, ac_al_targ, S_AL_8) else st <= S_AL_SEE;
            S_AL_8: st <= (rv0 != 0) ? S_AL_SEE : S_AL_10;
            S_AL_10: begin P_LookForPlayers_actor <= ac_al_a; P_LookForPlayers_allaround <= 0; `CALL(S_P_LOOKFORPLAYERS, S_AL_11) end   // 2, 3
            S_AL_11: st <= (rv0 != 0) ? S_AL_SEE : S_AL_X;
            S_AL_SEE: `MRD(ac_al_a + MO_TYPE, S_AL_S1)                                        // seeyou
            S_AL_S1: begin ac_al_type <= mrd; `MINFO(mrd, MI_SEE_SOUND, S_AL_S2) end
            S_AL_S2: if (mi_q == 0) st <= S_AL_ST;
                else if (mi_q == SFX_POSIT1 || mi_q == SFX_POSIT2 || mi_q == SFX_POSIT3) begin
                    `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, 32'd3, S_AL_S3) end
                else if (mi_q == SFX_BGSIT1 || mi_q == SFX_BGSIT2) begin
                    `P_RANDOM_STEP; ac_al_snd <= SFX_BGSIT1 + {31'd0, `P_RANDOM_NEXT[0]}; st <= S_AL_S4; end
                else begin ac_al_snd <= mi_q; st <= S_AL_S4; end
            S_AL_S3: begin ac_al_snd <= SFX_POSIT1 + div_r; st <= S_AL_S4; end
            S_AL_S4: `AC_SND((ac_al_type == MT_SPIDER_MASTERMIND || ac_al_type == MT_CYBERDEMON) ? 32'd0 : ac_al_a, ac_al_snd, S_AL_ST)
            S_AL_ST: `MINFO(ac_al_type, MI_SEE_STATE, S_AL_ST1)
            S_AL_ST1: `AC_SETST(ac_al_a, mi_q, S_AL_X)
            S_AL_X: `POPF(S_AL_R)
            S_AL_R: begin ac_al_a <= `FRAME >> 448; st <= `FRAME_RET; end

// =====================================================================================
// A_Chase(actor) (ch 06 §5)
// =====================================================================================
            S_CH: begin `PUSHF({ac_ch_a, ac_ch_type, 416'd0}); ac_ch_a <= ac_ch_actor; `MRD(ac_ch_actor + MO_REACTION, S_CH_1) end
            S_CH_1: if (mrd != 0) `MWR(ac_ch_a + MO_REACTION, mrd - 1, S_CH_2) else st <= S_CH_2;          // 1
            S_CH_2: `MRD(ac_ch_a + MO_THRESHOLD, S_CH_3)                                                      // 2
            S_CH_3: begin ac_ch_thr <= mrd; if (mrd == 0) st <= S_CH_6; else `MRD(ac_ch_a + MO_TARGET, S_CH_4) end
            S_CH_4: if (mrd == 0) `MWR(ac_ch_a + MO_THRESHOLD, 32'd0, S_CH_6) else `MRD(mrd + MO_HEALTH, S_CH_5)
            S_CH_5: `MWR(ac_ch_a + MO_THRESHOLD, ($signed(mrd) <= 0) ? 32'd0 : ac_ch_thr - 1, S_CH_6)
            S_CH_6: `MRD(ac_ch_a + MO_MOVEDIR, S_CH_7)                                                         // 3
            S_CH_7: begin ac_ch_dir <= mrd; if ($signed(mrd) < 8) `MRD(ac_ch_a + MO_ANGLE, S_CH_8) else st <= S_CH_9; end
            S_CH_8: `MWR(ac_ch_a + MO_ANGLE, acf_turn(mrd, ac_ch_dir), S_CH_9)
            S_CH_9: `MRD(ac_ch_a + MO_TARGET, S_CH_10)                                                        // 4
            S_CH_10: if (mrd == 0) st <= S_CH_LOST; else `MRD(mrd + MO_FLAGS, S_CH_11)
            S_CH_11: if (!(mrd & MF_SHOOTABLE)) st <= S_CH_LOST; else `MRD(ac_ch_a + MO_FLAGS, S_CH_12)
            S_CH_LOST: begin P_LookForPlayers_actor <= ac_ch_a; P_LookForPlayers_allaround <= 1; `CALL(S_P_LOOKFORPLAYERS, S_CH_LOST1) end
            S_CH_LOST1: if (rv0 != 0) st <= S_CH_X; else `MRD(ac_ch_a + MO_TYPE, S_CH_LOST2)
            S_CH_LOST2: `MINFO(mrd, MI_FIRST_STATE, S_CH_LOST3)
            S_CH_LOST3: `AC_SETST(ac_ch_a, mi_q, S_CH_X)
            S_CH_12: if (mrd & MF_JUST_ATTACKED) `MWR(ac_ch_a + MO_FLAGS, mrd & ~MF_JUST_ATTACKED, S_CH_13)   // 5
                     else `MRD(ac_ch_a + MO_TYPE, S_CH_20)
            S_CH_13: if (gameskill != 4 && fastparm == 0) begin ac_nc_actor <= ac_ch_a; `CALL(S_NC, S_CH_X) end else st <= S_CH_X;
            S_CH_20: begin ac_ch_type <= mrd; `MINFO(mrd, MI_MELEE_STATE, S_CH_21) end                      // 6
            S_CH_21: if (mi_q != 0) begin ac_cmr_actor <= ac_ch_a; `CALL(S_CMR, S_CH_22) end else st <= S_CH_30;
            S_CH_22: if (rv0 != 0) `MINFO(ac_ch_type, MI_ATTACK_SOUND, S_CH_23) else st <= S_CH_30;
            S_CH_23: if (mi_q != 0) `AC_SND(ac_ch_a, mi_q, S_CH_24) else st <= S_CH_24;
            S_CH_24: `MINFO(ac_ch_type, MI_MELEE_STATE, S_CH_25)
            S_CH_25: `AC_SETST(ac_ch_a, mi_q, S_CH_X)
            S_CH_30: `MINFO(ac_ch_type, MI_MISSILE_STATE, S_CH_31)                                           // 7
            S_CH_31: if (mi_q == 0) st <= S_CH_40; else `MRD(ac_ch_a + MO_MOVECOUNT, S_CH_32)
            S_CH_32: if ($signed(gameskill) < 4 && fastparm == 0 && mrd != 0) st <= S_CH_40;
                     else begin ac_cmi_actor <= ac_ch_a; `CALL(S_CMI, S_CH_33) end
            S_CH_33: if (rv0 != 0) `MINFO(ac_ch_type, MI_MISSILE_STATE, S_CH_34) else st <= S_CH_40;
            S_CH_34: `AC_SETST(ac_ch_a, mi_q, S_CH_35)
            S_CH_35: `MRD(ac_ch_a + MO_FLAGS, S_CH_36)
            S_CH_36: `MWR(ac_ch_a + MO_FLAGS, mrd | MF_JUST_ATTACKED, S_CH_X)
            S_CH_40: if (netgame == 0) st <= S_CH_50; else `MRD(ac_ch_a + MO_THRESHOLD, S_CH_41)            // 8
            S_CH_41: if (mrd != 0) st <= S_CH_50; else `MRD(ac_ch_a + MO_TARGET, S_CH_42)
            S_CH_42: `AC_SIGHT(ac_ch_a, mrd, S_CH_43)
            S_CH_43: if (rv0 != 0) st <= S_CH_50;
                     else begin P_LookForPlayers_actor <= ac_ch_a; P_LookForPlayers_allaround <= 1; `CALL(S_P_LOOKFORPLAYERS, S_CH_44) end
            S_CH_44: st <= (rv0 != 0) ? S_CH_X : S_CH_50;
            S_CH_50: `MRD(ac_ch_a + MO_MOVECOUNT, S_CH_51)                                                    // 9
            S_CH_51: begin ac_ch_mc <= mrd - 1; `MWR(ac_ch_a + MO_MOVECOUNT, mrd - 1, S_CH_52) end
            S_CH_52: if ($signed(ac_ch_mc) < 0) begin ac_nc_actor <= ac_ch_a; `CALL(S_NC, S_CH_60) end
                     else begin ac_mv_actor <= ac_ch_a; `CALL(S_MV, S_CH_53) end
            S_CH_53: if (rv0 == 0) begin ac_nc_actor <= ac_ch_a; `CALL(S_NC, S_CH_60) end else st <= S_CH_60;
            S_CH_60: `MINFO(ac_ch_type, MI_ACTIVE_SOUND, S_CH_61)                                            // 10
            S_CH_61: if (mi_q != 0) begin
                         `P_RANDOM_STEP;
                         if (`P_RANDOM_NEXT < 8'd3) `AC_SND(ac_ch_a, mi_q, S_CH_X) else st <= S_CH_X;
                     end else st <= S_CH_X;
            S_CH_X: `POPF(S_CH_R)
            S_CH_R: begin {ac_ch_a, ac_ch_type} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// A_FaceTarget(actor) (ch 06 §6.1) -- exported; leaf except the leaf S_PTOA (call_ret kept in ac_ft_ret)
// =====================================================================================
            S_A_FACETARGET: `MRD(A_FaceTarget_actor + MO_TARGET, S_FT_1)
            S_FT_1: begin ac_ft_t <= mrd; if (mrd == 0) `RET_LEAF; else `MRD(A_FaceTarget_actor + MO_FLAGS, S_FT_2) end
            S_FT_2: `MWR(A_FaceTarget_actor + MO_FLAGS, mrd & ~MF_AMBUSH, S_FT_3)
            S_FT_3: `MRD(A_FaceTarget_actor + MO_X, S_FT_4)
            S_FT_4: begin pa_x1 <= mrd; `MRD(A_FaceTarget_actor + MO_Y, S_FT_5) end
            S_FT_5: begin pa_y1 <= mrd; `MRD(ac_ft_t + MO_X, S_FT_6) end
            S_FT_6: begin pa_x2 <= mrd; `MRD(ac_ft_t + MO_Y, S_FT_7) end
            S_FT_7: begin pa_y2 <= mrd; ac_ft_ret <= call_ret; `CALL(S_PTOA, S_FT_8) end
            S_FT_8: begin ac_ft_a <= rv0; call_ret <= ac_ft_ret; `MRD(ac_ft_t + MO_FLAGS, S_FT_9) end
            S_FT_9: if (mrd & MF_SHADOWED) begin `P_RANDOM_STEP; ac_ft_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_FT_10; end
                    else st <= S_FT_11;
            S_FT_10: begin `P_RANDOM_STEP; ac_ft_a <= ac_ft_a + ((ac_ft_r - {24'd0, `P_RANDOM_NEXT}) << 21); st <= S_FT_11; end   // spread 21
            S_FT_11: `MWR(A_FaceTarget_actor + MO_ANGLE, ac_ft_a, call_ret)

// =====================================================================================
// monster_bullet(actor, bangle, slope) (ch 06 §6.2): spread, damage, then tail-call P_LineAttack
// =====================================================================================
            S_MB: begin `P_RANDOM_STEP; ac_mb_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_MB_1; end
            S_MB_1: begin `P_RANDOM_STEP; ac_mb_angle <= ac_mb_angle + ((ac_mb_r - {24'd0, `P_RANDOM_NEXT}) << 20); st <= S_MB_2; end
            S_MB_2: begin `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, 32'd5, S_MB_3) end
            S_MB_3: begin P_LineAttack_t1 <= ac_mb_actor; P_LineAttack_angle <= ac_mb_angle; P_LineAttack_distance <= 32'h08000000;
                P_LineAttack_slope <= ac_mb_slope; P_LineAttack_damage <= (div_r + 1) * 3; st <= S_P_LINEATTACK; end

// ---- A_PosAttack (k=0), A_SPosAttack (k=1), A_CPosAttack (k=2) (ch 06 §6.2) ----
            S_GA: begin `PUSHF({ac_ga_a, ac_ga_k, ac_ga_ang, ac_ga_slope, ac_ga_i, 320'd0});
                ac_ga_a <= ac_ga_actor; ac_ga_k <= ac_ga_kind; `MRD(ac_ga_actor + MO_TARGET, S_GA_1) end
            S_GA_1: if (mrd == 0) st <= S_GA_X; else if (ac_ga_k == 0) st <= S_GA_2; else `AC_SND(ac_ga_a, SFX_SHOTGN, S_GA_2)
            S_GA_2: `AC_FACE(ac_ga_a, S_GA_3)
            S_GA_3: `MRD(ac_ga_a + MO_ANGLE, S_GA_4)
            S_GA_4: begin ac_ga_ang <= mrd; P_AimLineAttack_t1 <= ac_ga_a; P_AimLineAttack_angle <= mrd;
                P_AimLineAttack_distance <= 32'h08000000; `CALL(S_P_AIMLINEATTACK, S_GA_5) end
            S_GA_5: begin ac_ga_slope <= rv0; ac_ga_i <= 0; if (ac_ga_k == 0) `AC_SND(ac_ga_a, SFX_PISTOL, S_GA_6) else st <= S_GA_6; end
            S_GA_6: if (ac_ga_i == ((ac_ga_k == 1) ? 32'd3 : 32'd1)) st <= S_GA_X;
                    else begin ac_ga_i <= ac_ga_i + 1; ac_mb_actor <= ac_ga_a; ac_mb_angle <= ac_ga_ang; ac_mb_slope <= ac_ga_slope; `CALL(S_MB, S_GA_6) end
            S_GA_X: `POPF(S_GA_R)
            S_GA_R: begin {ac_ga_a, ac_ga_k, ac_ga_ang, ac_ga_slope, ac_ga_i} <= `FRAME >> 320; st <= `FRAME_RET; end

// ---- keep_firing(actor, limit) (ch 06 §6.2): chaingunner 40, mastermind 10 ----
            S_KF: begin `PUSHF({ac_kf_a, ac_kf_lim, 416'd0}); ac_kf_a <= ac_kf_actor; ac_kf_lim <= ac_kf_limit; `AC_FACE(ac_kf_actor, S_KF_1) end
            S_KF_1: begin `P_RANDOM_STEP; if ({24'd0, `P_RANDOM_NEXT} < ac_kf_lim) st <= S_KF_X; else `MRD(ac_kf_a + MO_TARGET, S_KF_2) end
            S_KF_2: begin ac_kf_t <= mrd; if (mrd == 0) st <= S_KF_SEE; else `MRD(mrd + MO_HEALTH, S_KF_3) end
            S_KF_3: if ($signed(mrd) <= 0) st <= S_KF_SEE; else `AC_SIGHT(ac_kf_a, ac_kf_t, S_KF_4)
            S_KF_4: st <= (rv0 != 0) ? S_KF_X : S_KF_SEE;
            S_KF_SEE: `MRD(ac_kf_a + MO_TYPE, S_KF_S1)
            S_KF_S1: `MINFO(mrd, MI_SEE_STATE, S_KF_S2)
            S_KF_S2: `AC_SETST(ac_kf_a, mi_q, S_KF_X)
            S_KF_X: `POPF(S_KF_R)
            S_KF_R: begin {ac_kf_a, ac_kf_lim} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- melee-or-missile attacks (ch 06 §6.3): A_TroopAttack, A_SargAttack, A_HeadAttack, A_BruisAttack, A_SkelFist
//      params: face, sound before the roll (s1), roll mod/mul, sound after the roll (s2), missile type (0 none)
            S_ML: begin `PUSHF({ac_ml_a, ac_ml_t, ac_ml_fc, ac_ml_s1, ac_ml_md, ac_ml_mu, ac_ml_s2, ac_ml_ms, ac_ml_dmg, 192'd0});
                ac_ml_a <= ac_ml_actor; ac_ml_fc <= ac_ml_face; ac_ml_s1 <= ac_ml_snd1; ac_ml_md <= ac_ml_mod; ac_ml_mu <= ac_ml_mul;
                ac_ml_s2 <= ac_ml_snd2; ac_ml_ms <= ac_ml_mis; `MRD(ac_ml_actor + MO_TARGET, S_ML_1) end
            S_ML_1: begin ac_ml_t <= mrd; if (mrd == 0) st <= S_ML_X; else if (ac_ml_fc != 0) `AC_FACE(ac_ml_a, S_ML_2) else st <= S_ML_2; end
            S_ML_2: begin ac_cmr_actor <= ac_ml_a; `CALL(S_CMR, S_ML_3) end
            S_ML_3: if (rv0 == 0) st <= S_ML_MIS; else if (ac_ml_s1 != 0) `AC_SND(ac_ml_a, ac_ml_s1, S_ML_4) else st <= S_ML_4;
            S_ML_4: begin `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, ac_ml_md, S_ML_5) end
            S_ML_5: begin ac_ml_dmg <= acf_mulk(div_r + 1, ac_ml_mu); if (ac_ml_s2 != 0) `AC_SND(ac_ml_a, ac_ml_s2, S_ML_6) else st <= S_ML_6; end
            S_ML_6: begin P_DamageMobj_target <= ac_ml_t; P_DamageMobj_inflictor <= ac_ml_a; P_DamageMobj_source <= ac_ml_a;
                P_DamageMobj_damage <= ac_ml_dmg; `CALL(S_P_DAMAGEMOBJ, S_ML_X) end
            S_ML_MIS: if (ac_ml_ms == 0) st <= S_ML_X;
                      else begin P_SpawnMissile_source <= ac_ml_a; P_SpawnMissile_dest <= ac_ml_t; P_SpawnMissile_type <= ac_ml_ms; `CALL(S_P_SPAWNMISSILE, S_ML_X) end
            S_ML_X: `POPF(S_ML_R)
            S_ML_R: begin {ac_ml_a, ac_ml_t, ac_ml_fc, ac_ml_s1, ac_ml_md, ac_ml_mu, ac_ml_s2, ac_ml_ms, ac_ml_dmg} <= `FRAME >> 192; st <= `FRAME_RET; end

// ---- face then missile at the (re-read) target (ch 06 §6.3): A_CyberAttack, A_BspiAttack ----
            S_FM: begin `PUSHF({ac_fm_a, ac_fm_ty, 416'd0}); ac_fm_a <= ac_fm_actor; ac_fm_ty <= ac_fm_type; `MRD(ac_fm_actor + MO_TARGET, S_FM_1) end
            S_FM_1: if (mrd == 0) st <= S_FM_X; else `AC_FACE(ac_fm_a, S_FM_2)
            S_FM_2: `MRD(ac_fm_a + MO_TARGET, S_FM_3)
            S_FM_3: begin P_SpawnMissile_source <= ac_fm_a; P_SpawnMissile_dest <= mrd; P_SpawnMissile_type <= ac_fm_ty; `CALL(S_P_SPAWNMISSILE, S_FM_X) end
            S_FM_X: `POPF(S_FM_R)
            S_FM_R: begin {ac_fm_a, ac_fm_ty} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- face then sound: A_SkelWhoosh (target checked), A_FatRaise (not checked) (ch 06 §6.3, §6.5) ----
            S_FS: begin `PUSHF({ac_fs_a, ac_fs_s, 416'd0}); ac_fs_a <= ac_fs_actor; ac_fs_s <= ac_fs_snd;
                if (ac_fs_chk != 0) `MRD(ac_fs_actor + MO_TARGET, S_FS_1) else st <= S_FS_2; end
            S_FS_1: if (mrd == 0) st <= S_FS_X; else st <= S_FS_2;
            S_FS_2: `AC_FACE(ac_fs_a, S_FS_3)
            S_FS_3: `AC_SND(ac_fs_a, ac_fs_s, S_FS_X)
            S_FS_X: `POPF(S_FS_R)
            S_FS_R: begin {ac_fs_a, ac_fs_s} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// A_SkelMissile (ch 06 §6.4)
// =====================================================================================
            S_SM: begin `PUSHF({ac_sm_a, ac_sm_mo, 416'd0}); ac_sm_a <= ac_sm_actor; `MRD(ac_sm_actor + MO_TARGET, S_SM_1) end
            S_SM_1: if (mrd == 0) st <= S_SM_X; else `AC_FACE(ac_sm_a, S_SM_2)
            S_SM_2: `MRD(ac_sm_a + MO_Z, S_SM_3)
            S_SM_3: `MWR(ac_sm_a + MO_Z, mrd + 32'h00100000, S_SM_4)                    // as if 16 units higher
            S_SM_4: `MRD(ac_sm_a + MO_TARGET, S_SM_5)
            S_SM_5: begin P_SpawnMissile_source <= ac_sm_a; P_SpawnMissile_dest <= mrd; P_SpawnMissile_type <= MT_REVENANT_MISSILE; `CALL(S_P_SPAWNMISSILE, S_SM_6) end
            S_SM_6: begin ac_sm_mo <= rv0; `MRD(ac_sm_a + MO_Z, S_SM_7) end
            S_SM_7: `MWR(ac_sm_a + MO_Z, mrd - 32'h00100000, S_SM_8)
            S_SM_8: `MRD(ac_sm_mo + MO_X, S_SM_9)
            S_SM_9: begin ac_sm_t0 <= mrd; `MRD(ac_sm_mo + MO_MOMX, S_SM_10) end
            S_SM_10: `MWR(ac_sm_mo + MO_X, ac_sm_t0 + mrd, S_SM_11)                    // shift without relinking
            S_SM_11: `MRD(ac_sm_mo + MO_Y, S_SM_12)
            S_SM_12: begin ac_sm_t0 <= mrd; `MRD(ac_sm_mo + MO_MOMY, S_SM_13) end
            S_SM_13: `MWR(ac_sm_mo + MO_Y, ac_sm_t0 + mrd, S_SM_14)
            S_SM_14: `MRD(ac_sm_a + MO_TARGET, S_SM_15)
            S_SM_15: `MWR(ac_sm_mo + MO_TRACER, mrd, S_SM_X)
            S_SM_X: `POPF(S_SM_R)
            S_SM_R: begin {ac_sm_a, ac_sm_mo} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- A_Tracer (ch 06 §6.4): homing, uses the game clock ----
            S_TR: if (gametic[1:0] != 2'd0) `RET_LEAF;
                  else begin `PUSHF({ac_tr_a, ac_tr_th, ac_tr_dest, 384'd0}); ac_tr_a <= ac_tr_actor; `MRD(ac_tr_actor + MO_X, S_TR_1) end
            S_TR_1: begin ac_tr_x <= mrd; `MRD(ac_tr_a + MO_Y, S_TR_2) end
            S_TR_2: begin ac_tr_y <= mrd; `MRD(ac_tr_a + MO_Z, S_TR_3) end
            S_TR_3: begin P_SpawnPuff_x <= ac_tr_x; P_SpawnPuff_y <= ac_tr_y; P_SpawnPuff_z <= mrd; `CALL(S_P_SPAWNPUFF, S_TR_4) end   // 1
            S_TR_4: `MRD(ac_tr_a + MO_X, S_TR_5)                                                              // 2
            S_TR_5: begin ac_tr_x <= mrd; `MRD(ac_tr_a + MO_MOMX, S_TR_6) end
            S_TR_6: begin ac_tr_x <= ac_tr_x - mrd; `MRD(ac_tr_a + MO_Y, S_TR_7) end
            S_TR_7: begin ac_tr_y <= mrd; `MRD(ac_tr_a + MO_MOMY, S_TR_8) end
            S_TR_8: begin ac_tr_y <= ac_tr_y - mrd; `MRD(ac_tr_a + MO_Z, S_TR_9) end
            S_TR_9: begin P_SpawnMobj_x <= ac_tr_x; P_SpawnMobj_y <= ac_tr_y; P_SpawnMobj_z <= mrd; P_SpawnMobj_type <= MT_SMOKE; `CALL(S_P_SPAWNMOBJ, S_TR_10) end
            S_TR_10: begin ac_tr_th <= rv0; `MWR(rv0 + MO_MOMZ, 32'h00010000, S_TR_11) end
            S_TR_11: `MRD(ac_tr_th + MO_TICS, S_TR_12)
            S_TR_12: begin `P_RANDOM_STEP; ac_tr_t0 <= mrd - {30'd0, `P_RANDOM_NEXT[1:0]}; `MWR(ac_tr_th + MO_TICS, mrd - {30'd0, `P_RANDOM_NEXT[1:0]}, S_TR_13) end
            S_TR_13: if ($signed(ac_tr_t0) < 1) `MWR(ac_tr_th + MO_TICS, 32'd1, S_TR_14) else st <= S_TR_14;
            S_TR_14: `MRD(ac_tr_a + MO_TRACER, S_TR_15)                                                     // 3
            S_TR_15: begin ac_tr_dest <= mrd; if (mrd == 0) st <= S_TR_X; else `MRD(mrd + MO_HEALTH, S_TR_16) end
            S_TR_16: if ($signed(mrd) <= 0) st <= S_TR_X; else `MRD(ac_tr_a + MO_X, S_TR_17)
            S_TR_17: begin ac_tr_ax <= mrd; `MRD(ac_tr_a + MO_Y, S_TR_18) end                               // 4
            S_TR_18: begin ac_tr_ay <= mrd; `MRD(ac_tr_dest + MO_X, S_TR_19) end
            S_TR_19: begin ac_tr_dx <= mrd; `MRD(ac_tr_dest + MO_Y, S_TR_20) end
            S_TR_20: begin ac_tr_dy <= mrd; pa_x1 <= ac_tr_ax; pa_y1 <= ac_tr_ay; pa_x2 <= ac_tr_dx; pa_y2 <= mrd; `CALL(S_PTOA, S_TR_21) end
            S_TR_21: begin ac_tr_t0 <= rv0; `MRD(ac_tr_a + MO_ANGLE, S_TR_22) end
            S_TR_22: `MWR(ac_tr_a + MO_ANGLE, acf_trace(ac_tr_t0, mrd), S_TR_23)
            S_TR_23: begin ac_mfa_mo <= ac_tr_a; `CALL(S_MFA, S_TR_24) end                                 // 5
            S_TR_24: `MRD(ac_tr_a + MO_TYPE, S_TR_25)                                                        // 6
            S_TR_25: `MINFO(mrd, MI_SPEED, S_TR_26)
            S_TR_26: `DIVS(acf_sext(aprox_dist(ac_tr_dx - ac_tr_ax, ac_tr_dy - ac_tr_ay)), mi_q, S_TR_27)
            S_TR_27: begin ac_tr_dist <= ($signed(div_q[31:0]) < 1) ? 32'd1 : div_q[31:0]; `MRD(ac_tr_dest + MO_Z, S_TR_28) end
            S_TR_28: begin ac_tr_t0 <= mrd + 32'h00280000; `MRD(ac_tr_a + MO_Z, S_TR_29) end
            S_TR_29: `DIVS(acf_sext(ac_tr_t0 - mrd), ac_tr_dist, S_TR_30)
            S_TR_30: begin ac_tr_t0 <= div_q[31:0]; `MRD(ac_tr_a + MO_MOMZ, S_TR_31) end
            S_TR_31: `MWR(ac_tr_a + MO_MOMZ, ($signed(ac_tr_t0) < $signed(mrd)) ? mrd - 32'd8192 : mrd + 32'd8192, S_TR_X)
            S_TR_X: `POPF(S_TR_R)
            S_TR_R: begin {ac_tr_a, ac_tr_th, ac_tr_dest} <= `FRAME >> 384; st <= `FRAME_RET; end

// ---- mom_from_angle(mo) (ch 06 §6.4 step 5, §6.5): leaf ----
            S_MFA: `MRD(ac_mfa_mo + MO_ANGLE, S_MFA_1)
            S_MFA_1: begin ac_mfa_an <= mrd; `MRD(ac_mfa_mo + MO_TYPE, S_MFA_2) end
            S_MFA_2: `MINFO(mrd, MI_SPEED, S_MFA_3)
            S_MFA_3: begin ac_mfa_sp <= mi_q; `TRIG_COS(ac_mfa_an[31:19], S_MFA_4) end
            S_MFA_4: begin mul_a <= ac_mfa_sp; mul_b <= trig_q; st <= S_MFA_5; end
            S_MFA_5: `MWR(ac_mfa_mo + MO_MOMX, `FIXMUL, S_MFA_6)
            S_MFA_6: `TRIG_SIN(ac_mfa_an[31:19], S_MFA_7)
            S_MFA_7: begin mul_b <= trig_q; st <= S_MFA_8; end
            S_MFA_8: `MWR(ac_mfa_mo + MO_MOMY, `FIXMUL, call_ret)
// ---- turn_shot(mo, delta) (ch 06 §6.5): leaf, tail-calls mom_from_angle ----
            S_TS: `MRD(ac_ts_mo + MO_ANGLE, S_TS_1)
            S_TS_1: `MWR(ac_ts_mo + MO_ANGLE, mrd + ac_ts_d, S_TS_2)
            S_TS_2: begin ac_mfa_mo <= ac_ts_mo; st <= S_MFA; end

// ---- A_FatAttack1 (k=0), A_FatAttack2 (k=1), A_FatAttack3 (k=2) (ch 06 §6.5) ----
            S_FA: begin `PUSHF({ac_fa_a, ac_fa_k, 416'd0}); ac_fa_a <= ac_fa_actor; ac_fa_k <= ac_fa_kind; `AC_FACE(ac_fa_actor, S_FA_1) end
            S_FA_1: if (ac_fa_k == 2) st <= S_FA_3; else `MRD(ac_fa_a + MO_ANGLE, S_FA_2)
            S_FA_2: `MWR(ac_fa_a + MO_ANGLE, (ac_fa_k == 0) ? mrd + 32'h08000000 : mrd - 32'h08000000, S_FA_3)
            S_FA_3: `MRD(ac_fa_a + MO_TARGET, S_FA_4)
            S_FA_4: begin P_SpawnMissile_source <= ac_fa_a; P_SpawnMissile_dest <= mrd; P_SpawnMissile_type <= MT_MANCUBUS_SHOT; `CALL(S_P_SPAWNMISSILE, S_FA_5) end
            S_FA_5: if (ac_fa_k == 2) begin ac_ts_mo <= rv0; ac_ts_d <= 32'hFC000000; `CALL(S_TS, S_FA_6) end else st <= S_FA_6;
            S_FA_6: `MRD(ac_fa_a + MO_TARGET, S_FA_7)
            S_FA_7: begin P_SpawnMissile_source <= ac_fa_a; P_SpawnMissile_dest <= mrd; P_SpawnMissile_type <= MT_MANCUBUS_SHOT; `CALL(S_P_SPAWNMISSILE, S_FA_8) end
            S_FA_8: begin ac_ts_mo <= rv0; ac_ts_d <= (ac_fa_k == 0) ? 32'h08000000 : (ac_fa_k == 1) ? 32'hF0000000 : 32'h04000000; `CALL(S_TS, S_FA_X) end
            S_FA_X: `POPF(S_FA_R)
            S_FA_R: begin {ac_fa_a, ac_fa_k} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// PIT_VileCheck(thing) (ch 06 §6.6) -> rv0 (1 = continue, 0 = stop); callback id 1 of the world's
// S_P_BLOCKTHINGSITERATOR.  NOTE C-vs-SPEC: model/p_enemy.c returns "check ? 1 : 0", i.e. it goes on
// when the corpse FITS and stops when it does not (spec: stop on the first corpse that fits; the
// original returns false = stop when it fits).  Translated as the C does (S_VC_17); tell the integrator.
// =====================================================================================
            S_PIT_VILECHECK: begin `PUSHF({ac_vc_th, 448'd0}); ac_vc_th <= PIT_VileCheck_thing; `MRD(PIT_VileCheck_thing + MO_FLAGS, S_VC_1) end
            S_VC_1: if (!(mrd & MF_CORPSE)) st <= S_VC_R1; else `MRD(ac_vc_th + MO_TICS, S_VC_2)
            S_VC_2: if (mrd != 32'hFFFFFFFF) st <= S_VC_R1; else `MRD(ac_vc_th + MO_TYPE, S_VC_3)          // endless state
            S_VC_3: begin ac_vc_type <= mrd; `MINFO(mrd, MI_RAISE_STATE, S_VC_4) end
            S_VC_4: if (mi_q == 0) st <= S_VC_R1; else `MINFO(ac_vc_type, MI_RADIUS, S_VC_5)
            S_VC_5: begin ac_vc_t0 <= mi_q; `MINFO(MT_ARCH_VILE[7:0], MI_RADIUS, S_VC_6) end
            S_VC_6: begin ac_vc_md <= ac_vc_t0 + mi_q; `MRD(ac_vc_th + MO_X, S_VC_7) end
            S_VC_7: if ($signed(fsize(mrd - viletryx)) > $signed(ac_vc_md)) st <= S_VC_R1; else `MRD(ac_vc_th + MO_Y, S_VC_8)
            S_VC_8: if ($signed(fsize(mrd - viletryy)) > $signed(ac_vc_md)) st <= S_VC_R1;
                    else begin corpsehit <= ac_vc_th; `MWR(ac_vc_th + MO_MOMX, 32'd0, S_VC_9) end
            S_VC_9: `MWR(ac_vc_th + MO_MOMY, 32'd0, S_VC_10)
            S_VC_10: `MRD(ac_vc_th + MO_HEIGHT, S_VC_11)
            S_VC_11: `MWR(ac_vc_th + MO_HEIGHT, mrd << 2, S_VC_12)
            S_VC_12: `MRD(ac_vc_th + MO_X, S_VC_13)
            S_VC_13: begin ac_vc_t0 <= mrd; `MRD(ac_vc_th + MO_Y, S_VC_14) end
            S_VC_14: begin P_CheckPosition_mo <= ac_vc_th; P_CheckPosition_x <= ac_vc_t0; P_CheckPosition_y <= mrd; `CALL(S_P_CHECKPOSITION, S_VC_15) end
            S_VC_15: begin ac_vc_chk <= rv0; `MRD(ac_vc_th + MO_HEIGHT, S_VC_16) end
            S_VC_16: `MWR(ac_vc_th + MO_HEIGHT, $signed(mrd) >>> 2, S_VC_17)
            S_VC_17: begin rv0 <= (ac_vc_chk != 0) ? 32'd0 : 32'd1; st <= S_VC_X; end                     // fits: stop (06 §6)
            S_VC_R1: begin rv0 <= 1; st <= S_VC_X; end
            S_VC_X: `POPF(S_VC_R)
            S_VC_R: begin ac_vc_th <= `FRAME >> 448; st <= `FRAME_RET; end

// ---- A_VileChase(actor) (ch 06 §6.6 raising the dead) ----
            S_VCH: begin `PUSHF({ac_vch_a, ac_vch_xh, ac_vch_yl, ac_vch_yh, ac_vch_bx, ac_vch_by, ac_vch_tmp, ac_vch_ct, 224'd0});
                ac_vch_a <= ac_vch_actor; `MRD(ac_vch_actor + MO_MOVEDIR, S_VCH_1) end
            S_VCH_1: begin ac_vch_dir <= mrd; if (mrd == 8) st <= S_VCH_CH; else `MRD(ac_vch_a + MO_TYPE, S_VCH_2) end
            S_VCH_2: `MINFO(mrd, MI_SPEED, S_VCH_3)
            S_VCH_3: begin mul_a <= mi_q; mul_b <= acf_xspeed(ac_vch_dir); `MRD(ac_vch_a + MO_X, S_VCH_4) end
            S_VCH_4: begin viletryx <= mrd + mul_p[31:0]; mul_b <= acf_yspeed(ac_vch_dir); `MRD(ac_vch_a + MO_Y, S_VCH_5) end
            S_VCH_5: begin viletryy <= mrd + mul_p[31:0]; st <= S_VCH_6; end
            S_VCH_6: begin
                ac_vch_bx <= $signed(viletryx - bmaporgx - 32'h00400000) >>> 23;
                ac_vch_xh <= $signed(viletryx - bmaporgx + 32'h00400000) >>> 23;
                ac_vch_yl <= $signed(viletryy - bmaporgy - 32'h00400000) >>> 23;
                ac_vch_yh <= $signed(viletryy - bmaporgy + 32'h00400000) >>> 23;
                st <= S_VCH_7;
            end
            S_VCH_7: if ($signed(ac_vch_bx) > $signed(ac_vch_xh)) st <= S_VCH_CH; else begin ac_vch_by <= ac_vch_yl; st <= S_VCH_8; end
            S_VCH_8: if ($signed(ac_vch_by) > $signed(ac_vch_yh)) begin ac_vch_bx <= ac_vch_bx + 1; st <= S_VCH_7; end
                     else begin P_BlockThingsIterator_x <= ac_vch_bx; P_BlockThingsIterator_y <= ac_vch_by; P_BlockThingsIterator_cb <= 1;
                         `CALL(S_P_BLOCKTHINGSITERATOR, S_VCH_9) end
            S_VCH_9: if (rv0 != 0) begin ac_vch_by <= ac_vch_by + 1; st <= S_VCH_8; end else `MRD(ac_vch_a + MO_TARGET, S_VCH_F1)
            S_VCH_F1: begin ac_vch_tmp <= mrd; `MWR(ac_vch_a + MO_TARGET, corpsehit, S_VCH_F2) end           // 1
            S_VCH_F2: `AC_FACE(ac_vch_a, S_VCH_F3)
            S_VCH_F3: `MWR(ac_vch_a + MO_TARGET, ac_vch_tmp, S_VCH_F4)
            S_VCH_F4: `AC_SETST(ac_vch_a, 32'd266, S_VCH_F5)                                                // 2. arch-vile heal 1
            S_VCH_F5: `AC_SND(corpsehit, SFX_SLOP, S_VCH_F6)
            S_VCH_F6: `MRD(corpsehit + MO_TYPE, S_VCH_F7)
            S_VCH_F7: begin ac_vch_ct <= mrd; `MINFO(mrd, MI_RAISE_STATE, S_VCH_F8) end
            S_VCH_F8: `AC_SETST(corpsehit, mi_q, S_VCH_F9)
            S_VCH_F9: `MRD(corpsehit + MO_HEIGHT, S_VCH_F10)                                                // 3
            S_VCH_F10: `MWR(corpsehit + MO_HEIGHT, mrd << 2, S_VCH_F11)
            S_VCH_F11: `MINFO(ac_vch_ct, MI_FLAGS, S_VCH_F12)
            S_VCH_F12: `MWR(corpsehit + MO_FLAGS, mi_q, S_VCH_F13)
            S_VCH_F13: `MINFO(ac_vch_ct, MI_HEALTH, S_VCH_F14)
            S_VCH_F14: `MWR(corpsehit + MO_HEALTH, mi_q, S_VCH_F15)
            S_VCH_F15: `MWR(corpsehit + MO_TARGET, 32'd0, S_VCH_X)                                          // 4. no chase
            S_VCH_CH: begin ac_ch_actor <= ac_vch_a; `CALL(S_CH, S_VCH_X) end
            S_VCH_X: `POPF(S_VCH_R)
            S_VCH_R: begin {ac_vch_a, ac_vch_xh, ac_vch_yl, ac_vch_yh, ac_vch_bx, ac_vch_by, ac_vch_tmp, ac_vch_ct} <= `FRAME >> 224; st <= `FRAME_RET; end

// ---- A_Fire(actor) with optional sound first: A_StartFire (flamst), A_FireCrackle (flame) (ch 06 §6.6) ----
            S_AF: begin `PUSHF({ac_af_a, ac_af_dest, ac_af_an, 384'd0}); ac_af_a <= ac_af_actor;
                if (ac_af_snd != 0) `AC_SND(ac_af_actor, ac_af_snd, S_AF_0) else st <= S_AF_0; end
            S_AF_0: `MRD(ac_af_a + MO_TRACER, S_AF_1)
            S_AF_1: begin ac_af_dest <= mrd; if (mrd == 0) st <= S_AF_X; else `MRD(ac_af_a + MO_TARGET, S_AF_2) end
            S_AF_2: `AC_SIGHT(mrd, ac_af_dest, S_AF_3)
            S_AF_3: if (rv0 == 0) st <= S_AF_X; else `MRD(ac_af_dest + MO_ANGLE, S_AF_4)
            S_AF_4: begin ac_af_an <= {19'd0, mrd[31:19]}; P_UnsetThingPosition_mo <= ac_af_a; `CALL(S_P_UNSETTHINGPOSITION, S_AF_5) end
            S_AF_5: `MRD(ac_af_dest + MO_X, S_AF_6)
            S_AF_6: begin ac_af_t0 <= mrd; `TRIG_COS(ac_af_an[12:0], S_AF_7) end
            S_AF_7: `MWR(ac_af_a + MO_X, ac_af_t0 + (trig_q << 4) + (trig_q << 3), S_AF_8)              // FixedMul(24*FRACUNIT, cos)
            S_AF_8: `MRD(ac_af_dest + MO_Y, S_AF_9)
            S_AF_9: begin ac_af_t0 <= mrd; `TRIG_SIN(ac_af_an[12:0], S_AF_10) end
            S_AF_10: `MWR(ac_af_a + MO_Y, ac_af_t0 + (trig_q << 4) + (trig_q << 3), S_AF_11)
            S_AF_11: `MRD(ac_af_dest + MO_Z, S_AF_12)
            S_AF_12: `MWR(ac_af_a + MO_Z, mrd, S_AF_13)
            S_AF_13: begin P_SetThingPosition_mo <= ac_af_a; `CALL(S_P_SETTHINGPOSITION, S_AF_X) end
            S_AF_X: `POPF(S_AF_R)
            S_AF_R: begin {ac_af_a, ac_af_dest, ac_af_an} <= `FRAME >> 384; st <= `FRAME_RET; end

// ---- A_VileTarget (marking the victim; fog at (x, x): kept mistake) ----
            S_VT: begin `PUSHF({ac_vt_a, ac_vt_t, ac_vt_fog, 384'd0}); ac_vt_a <= ac_vt_actor; `MRD(ac_vt_actor + MO_TARGET, S_VT_1) end
            S_VT_1: begin ac_vt_t <= mrd; if (mrd == 0) st <= S_VT_X; else `AC_FACE(ac_vt_a, S_VT_2) end
            S_VT_2: `MRD(ac_vt_t + MO_X, S_VT_3)
            S_VT_3: begin ac_vt_x <= mrd; `MRD(ac_vt_t + MO_Z, S_VT_4) end
            S_VT_4: begin P_SpawnMobj_x <= ac_vt_x; P_SpawnMobj_y <= ac_vt_x; P_SpawnMobj_z <= mrd; P_SpawnMobj_type <= MT_ARCH_VILE_FIRE; `CALL(S_P_SPAWNMOBJ, S_VT_5) end
            S_VT_5: begin ac_vt_fog <= rv0; `MWR(ac_vt_a + MO_TRACER, rv0, S_VT_6) end
            S_VT_6: `MWR(ac_vt_fog + MO_TARGET, ac_vt_a, S_VT_7)
            S_VT_7: `MWR(ac_vt_fog + MO_TRACER, ac_vt_t, S_VT_8)
            S_VT_8: begin ac_af_actor <= ac_vt_fog; ac_af_snd <= 0; `CALL(S_AF, S_VT_X) end
            S_VT_X: `POPF(S_VT_R)
            S_VT_R: begin {ac_vt_a, ac_vt_t, ac_vt_fog} <= `FRAME >> 384; st <= `FRAME_RET; end

// ---- A_VileAttack (the blast) ----
            S_VA: begin `PUSHF({ac_va_a, ac_va_t, ac_va_fire, ac_va_an, 352'd0}); ac_va_a <= ac_va_actor; `MRD(ac_va_actor + MO_TARGET, S_VA_1) end
            S_VA_1: begin ac_va_t <= mrd; if (mrd == 0) st <= S_VA_X; else `AC_FACE(ac_va_a, S_VA_2) end
            S_VA_2: `AC_SIGHT(ac_va_a, ac_va_t, S_VA_3)
            S_VA_3: if (rv0 == 0) st <= S_VA_X; else `AC_SND(ac_va_a, SFX_BAREXP, S_VA_4)
            S_VA_4: begin P_DamageMobj_target <= ac_va_t; P_DamageMobj_inflictor <= ac_va_a; P_DamageMobj_source <= ac_va_a;
                P_DamageMobj_damage <= 20; `CALL(S_P_DAMAGEMOBJ, S_VA_5) end
            S_VA_5: `MRD(ac_va_t + MO_TYPE, S_VA_6)
            S_VA_6: `MINFO(mrd, MI_MASS, S_VA_7)
            S_VA_7: `DIVS(64'd65536000, mi_q, S_VA_8)                                                     // 1000*FRACUNIT / mass
            S_VA_8: `MWR(ac_va_t + MO_MOMZ, div_q[31:0], S_VA_9)
            S_VA_9: `MRD(ac_va_a + MO_ANGLE, S_VA_10)
            S_VA_10: begin ac_va_an <= {19'd0, mrd[31:19]}; `MRD(ac_va_a + MO_TRACER, S_VA_11) end
            S_VA_11: begin ac_va_fire <= mrd; if (mrd == 0) st <= S_VA_X; else `MRD(ac_va_t + MO_X, S_VA_12) end
            S_VA_12: begin ac_va_t0 <= mrd; `TRIG_COS(ac_va_an[12:0], S_VA_13) end
            S_VA_13: `MWR(ac_va_fire + MO_X, ac_va_t0 - ((trig_q << 4) + (trig_q << 3)), S_VA_14)
            S_VA_14: `MRD(ac_va_t + MO_Y, S_VA_15)
            S_VA_15: begin ac_va_t0 <= mrd; `TRIG_SIN(ac_va_an[12:0], S_VA_16) end
            S_VA_16: `MWR(ac_va_fire + MO_Y, ac_va_t0 - ((trig_q << 4) + (trig_q << 3)), S_VA_17)
            S_VA_17: begin P_RadiusAttack_spot <= ac_va_fire; P_RadiusAttack_source <= ac_va_a; P_RadiusAttack_damage <= 70; `CALL(S_P_RADIUSATTACK, S_VA_X) end
            S_VA_X: `POPF(S_VA_R)
            S_VA_R: begin {ac_va_a, ac_va_t, ac_va_fire, ac_va_an} <= `FRAME >> 352; st <= `FRAME_RET; end

// =====================================================================================
// A_SkullAttack(actor) (ch 06 §6.7)
// =====================================================================================
            S_SK: begin `PUSHF({ac_sk_a, ac_sk_dest, 416'd0}); ac_sk_a <= ac_sk_actor; `MRD(ac_sk_actor + MO_TARGET, S_SK_1) end
            S_SK_1: begin ac_sk_dest <= mrd; if (mrd == 0) st <= S_SK_X; else `MRD(ac_sk_a + MO_FLAGS, S_SK_2) end
            S_SK_2: `MWR(ac_sk_a + MO_FLAGS, mrd | MF_CHARGING, S_SK_3)
            S_SK_3: `MRD(ac_sk_a + MO_TYPE, S_SK_4)
            S_SK_4: `MINFO(mrd, MI_ATTACK_SOUND, S_SK_5)
            S_SK_5: `AC_SND(ac_sk_a, mi_q, S_SK_6)
            S_SK_6: `AC_FACE(ac_sk_a, S_SK_7)
            S_SK_7: `MRD(ac_sk_a + MO_ANGLE, S_SK_8)
            S_SK_8: begin ac_sk_an <= {19'd0, mrd[31:19]}; `TRIG_COS(mrd[31:19], S_SK_9) end
            S_SK_9: `MWR(ac_sk_a + MO_MOMX, (trig_q << 4) + (trig_q << 2), S_SK_10)                     // FixedMul(20*FRACUNIT, cos)
            S_SK_10: `TRIG_SIN(ac_sk_an[12:0], S_SK_11)
            S_SK_11: `MWR(ac_sk_a + MO_MOMY, (trig_q << 4) + (trig_q << 2), S_SK_12)
            S_SK_12: `MRD(ac_sk_dest + MO_X, S_SK_13)
            S_SK_13: begin ac_sk_dx <= mrd; `MRD(ac_sk_dest + MO_Y, S_SK_14) end
            S_SK_14: begin ac_sk_dy <= mrd; `MRD(ac_sk_a + MO_X, S_SK_15) end
            S_SK_15: begin ac_sk_dx <= ac_sk_dx - mrd; `MRD(ac_sk_a + MO_Y, S_SK_16) end
            S_SK_16: `DIVS(acf_sext(aprox_dist(ac_sk_dx, ac_sk_dy - mrd)), 32'd1310720, S_SK_17)
            S_SK_17: begin ac_sk_dist <= ($signed(div_q[31:0]) < 1) ? 32'd1 : div_q[31:0]; `MRD(ac_sk_dest + MO_Z, S_SK_18) end
            S_SK_18: begin ac_sk_t0 <= mrd; `MRD(ac_sk_dest + MO_HEIGHT, S_SK_19) end
            S_SK_19: begin ac_sk_t0 <= ac_sk_t0 + ($signed(mrd) >>> 1); `MRD(ac_sk_a + MO_Z, S_SK_20) end
            S_SK_20: `DIVS(acf_sext(ac_sk_t0 - mrd), ac_sk_dist, S_SK_21)
            S_SK_21: `MWR(ac_sk_a + MO_MOMZ, div_q[31:0], S_SK_X)
            S_SK_X: `POPF(S_SK_R)
            S_SK_R: begin {ac_sk_a, ac_sk_dest} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// A_PainShootSkull(actor, angle) (ch 06 §6.8)
// =====================================================================================
            S_PS: begin `PUSHF({ac_ps_a, ac_ps_ang, ac_ps_nm, 384'd0}); ac_ps_a <= ac_ps_actor; ac_ps_ang <= ac_ps_angle; ac_ps_cnt <= 0;
                `MRD(THCAP + TH_NEXT, S_ACPS_1) end
            S_ACPS_1: begin ac_ps_th <= mrd; if (mrd == THCAP) st <= S_ACPS_4; else `MRD(mrd + TH_KIND, S_ACPS_2) end      // 1. count
            S_ACPS_2: if (mrd == TK_MOBJ) `MRD(ac_ps_th + MO_TYPE, S_ACPS_3) else `MRD(ac_ps_th + TH_NEXT, S_ACPS_1)
            S_ACPS_3: begin if (mrd == MT_LOST_SOUL) ac_ps_cnt <= ac_ps_cnt + 1; `MRD(ac_ps_th + TH_NEXT, S_ACPS_1) end
            S_ACPS_4: if ($signed(ac_ps_cnt) > 20) st <= S_PS_X; else `MRD(ac_ps_a + MO_TYPE, S_ACPS_5)
            S_ACPS_5: `MINFO(mrd, MI_RADIUS, S_ACPS_6)                                                          // 2
            S_ACPS_6: begin ac_ps_t0 <= mi_q; `MINFO(MT_LOST_SOUL[7:0], MI_RADIUS, S_ACPS_7) end
            S_ACPS_7: begin ac_ps_pre <= 32'h00040000 + acf_sdiv2((ac_ps_t0 + mi_q) * 3); `TRIG_COS(ac_ps_ang[31:19], S_ACPS_8) end
            S_ACPS_8: begin mul_a <= ac_ps_pre; mul_b <= trig_q; `MRD(ac_ps_a + MO_X, S_ACPS_9) end
            S_ACPS_9: begin ac_ps_x <= mrd + `FIXMUL; `TRIG_SIN(ac_ps_ang[31:19], S_ACPS_10) end
            S_ACPS_10: begin mul_b <= trig_q; `MRD(ac_ps_a + MO_Y, S_ACPS_11) end
            S_ACPS_11: begin ac_ps_y <= mrd + `FIXMUL; `MRD(ac_ps_a + MO_Z, S_ACPS_12) end
            S_ACPS_12: begin P_SpawnMobj_x <= ac_ps_x; P_SpawnMobj_y <= ac_ps_y; P_SpawnMobj_z <= mrd + 32'h00080000; P_SpawnMobj_type <= MT_LOST_SOUL;
                `CALL(S_P_SPAWNMOBJ, S_ACPS_13) end
            S_ACPS_13: begin ac_ps_nm <= rv0; `MRD(rv0 + MO_X, S_ACPS_14) end                                  // 3
            S_ACPS_14: begin ac_ps_x <= mrd; `MRD(ac_ps_nm + MO_Y, S_ACPS_15) end
            S_ACPS_15: begin P_TryMove_mo <= ac_ps_nm; P_TryMove_x <= ac_ps_x; P_TryMove_y <= mrd; `CALL(S_P_TRYMOVE, S_ACPS_16) end
            S_ACPS_16: if (rv0 == 0) begin P_DamageMobj_target <= ac_ps_nm; P_DamageMobj_inflictor <= ac_ps_a; P_DamageMobj_source <= ac_ps_a;
                         P_DamageMobj_damage <= 10000; `CALL(S_P_DAMAGEMOBJ, S_PS_X) end
                     else `MRD(ac_ps_a + MO_TARGET, S_ACPS_17)
            S_ACPS_17: `MWR(ac_ps_nm + MO_TARGET, mrd, S_ACPS_18)                                              // 4
            S_ACPS_18: begin ac_sk_actor <= ac_ps_nm; `CALL(S_SK, S_PS_X) end
            S_PS_X: `POPF(S_PS_R)
            S_PS_R: begin {ac_ps_a, ac_ps_ang, ac_ps_nm} <= `FRAME >> 384; st <= `FRAME_RET; end
// ---- A_PainAttack ----
            S_PA: begin `PUSHF({ac_pa_a, 448'd0}); ac_pa_a <= ac_pa_actor; `MRD(ac_pa_actor + MO_TARGET, S_ACPA_1) end
            S_ACPA_1: if (mrd == 0) st <= S_PA_X; else `AC_FACE(ac_pa_a, S_ACPA_2)
            S_ACPA_2: `MRD(ac_pa_a + MO_ANGLE, S_ACPA_3)
            S_ACPA_3: begin ac_ps_actor <= ac_pa_a; ac_ps_angle <= mrd; `CALL(S_PS, S_PA_X) end
            S_PA_X: `POPF(S_PA_R)
            S_PA_R: begin ac_pa_a <= `FRAME >> 448; st <= `FRAME_RET; end
// ---- A_PainDie: passable, then three skulls at +90, +180, +270 ----
            S_PD: begin `PUSHF({ac_pd_a, ac_pd_k, 416'd0}); ac_pd_a <= ac_pd_actor; `MRD(ac_pd_actor + MO_FLAGS, S_PD_1) end
            S_PD_1: begin ac_pd_k <= 1; `MWR(ac_pd_a + MO_FLAGS, mrd & ~MF_SOLID, S_PD_2) end
            S_PD_2: if (ac_pd_k == 4) st <= S_PD_X; else `MRD(ac_pd_a + MO_ANGLE, S_PD_3)
            S_PD_3: begin ac_ps_actor <= ac_pd_a; ac_ps_angle <= mrd + {ac_pd_k[1:0], 30'd0}; ac_pd_k <= ac_pd_k + 1; `CALL(S_PS, S_PD_2) end
            S_PD_X: `POPF(S_PD_R)
            S_PD_R: begin {ac_pd_a, ac_pd_k} <= `FRAME >> 416; st <= `FRAME_RET; end

// =====================================================================================
// ch 06 §7 pain and death: A_Pain, A_Scream, A_XScream, A_PlayerScream, A_Explode, A_Fall (leaf / tail calls)
// =====================================================================================
            S_APN: `MRD(ac_x_mo + MO_TYPE, S_APN_1)
            S_APN_1: `MINFO(mrd, MI_PAIN_SOUND, S_APN_2)
            S_APN_2: if (mi_q != 0) begin S_StartSound_origin <= ac_x_mo; S_StartSound_sfx <= mi_q; st <= S_S_STARTSOUND; end else `RET_LEAF;
            S_SC: `MRD(ac_x_mo + MO_TYPE, S_SC_1)
            S_SC_1: begin ac_x_type <= mrd; `MINFO(mrd, MI_DEATH_SOUND, S_SC_2) end
            S_SC_2: if (mi_q == 0) `RET_LEAF;
                else if (mi_q == SFX_PODTH1 || mi_q == SFX_PODTH2 || mi_q == SFX_PODTH3) begin
                    `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, 32'd3, S_SC_3) end
                else if (mi_q == SFX_BGDTH1 || mi_q == SFX_BGDTH2) begin
                    `P_RANDOM_STEP; ac_x_snd <= SFX_BGDTH1 + {31'd0, `P_RANDOM_NEXT[0]}; st <= S_SC_4; end
                else begin ac_x_snd <= mi_q; st <= S_SC_4; end
            S_SC_3: begin ac_x_snd <= SFX_PODTH1 + div_r; st <= S_SC_4; end
            S_SC_4: begin S_StartSound_origin <= (ac_x_type == MT_SPIDER_MASTERMIND || ac_x_type == MT_CYBERDEMON) ? 32'd0 : ac_x_mo;
                S_StartSound_sfx <= ac_x_snd; st <= S_S_STARTSOUND; end
            S_PSC: `MRD(ac_x_mo + MO_HEALTH, S_PSC_1)
            S_PSC_1: begin S_StartSound_origin <= ac_x_mo; S_StartSound_sfx <= (is_doom2 != 0 && $signed(mrd) < -50) ? SFX_PDIEHI : SFX_PLDETH;
                st <= S_S_STARTSOUND; end
            S_EXP: `MRD(ac_x_mo + MO_TARGET, S_EXP_1)
            S_EXP_1: begin P_RadiusAttack_spot <= ac_x_mo; P_RadiusAttack_source <= mrd; P_RadiusAttack_damage <= 128; st <= S_P_RADIUSATTACK; end
            S_FALL: `MRD(ac_x_mo + MO_FLAGS, S_FALL_1)
            S_FALL_1: `MWR(ac_x_mo + MO_FLAGS, mrd & ~MF_SOLID, call_ret)

// ---- other_alive_of_type(mo) (ch 06 §7.1) -> rv0: leaf walk of the object list ----
            S_OA: `MRD(ac_oa_mo + MO_TYPE, S_OA_1)
            S_OA_1: begin ac_oa_ty <= mrd; `MRD(THCAP + TH_NEXT, S_OA_2) end
            S_OA_2: begin ac_oa_th <= mrd; if (mrd == THCAP) begin rv0 <= 0; `RET_LEAF; end else `MRD(mrd + TH_KIND, S_OA_3) end
            S_OA_3: if (mrd != TK_MOBJ || ac_oa_th == ac_oa_mo) `MRD(ac_oa_th + TH_NEXT, S_OA_2) else `MRD(ac_oa_th + MO_TYPE, S_OA_4)
            S_OA_4: if (mrd != ac_oa_ty) `MRD(ac_oa_th + TH_NEXT, S_OA_2) else `MRD(ac_oa_th + MO_HEALTH, S_OA_5)
            S_OA_5: if ($signed(mrd) > 0) begin rv0 <= 1; `RET_LEAF; end else `MRD(ac_oa_th + TH_NEXT, S_OA_2)

// ---- A_BossDeath(mo) (ch 06 §7.1, 16 §16.5.2): reads, then a tail call ----
            S_BD: `MRD(ac_x_mo + MO_TYPE, S_BD_1)
            S_BD_1: begin ac_bd_type <= mrd; ac_bd_i <= 0;
                if (!acf_bossok(is_doom2, is_ultimate, gameepisode, gamemap, mrd)) `RET_LEAF; else st <= S_BD_2; end
            S_BD_2: if (ac_bd_i == 4) `RET_LEAF;                                                            // no player alive
                    else `MRD(PLAYERS_BASE + (ac_bd_i << 7) + P_INGAME, S_BD_3)
            S_BD_3: if (mrd == 0) begin ac_bd_i <= ac_bd_i + 1; st <= S_BD_2; end
                    else `MRD(PLAYERS_BASE + (ac_bd_i << 7) + P_HEALTH, S_BD_4)
            S_BD_4: if ($signed(mrd) > 0) st <= S_BD_5; else begin ac_bd_i <= ac_bd_i + 1; st <= S_BD_2; end
            S_BD_5: begin ac_oa_mo <= ac_x_mo; ac_bd_ret <= call_ret; `CALL(S_OA, S_BD_6) end
            S_BD_6: begin
                call_ret <= ac_bd_ret;
                if (rv0 != 0) st <= ac_bd_ret;
                else case (acf_bossact(is_doom2, gameepisode, gamemap, ac_bd_type))
                    2'd1: begin EV_DoFloorTag_tag <= 666; EV_DoFloorTag_floortype <= AC_FLOOR_LOWER_TO_LOWEST; st <= S_EV_DOFLOORTAG; end
                    2'd2: begin EV_DoFloorTag_tag <= 667; EV_DoFloorTag_floortype <= AC_FLOOR_RAISE_TO_TEXTURE; st <= S_EV_DOFLOORTAG; end
                    2'd3: begin EV_DoDoorTag_tag <= 666; EV_DoDoorTag_doortype <= AC_DOOR_BLAZE_OPEN; st <= S_EV_DODOORTAG; end
                    default: st <= S_G_EXITLEVEL;
                endcase
            end
// ---- A_KeenDie(mo) ----
            S_KD: `MRD(ac_x_mo + MO_FLAGS, S_KD_1)
            S_KD_1: `MWR(ac_x_mo + MO_FLAGS, mrd & ~MF_SOLID, S_KD_2)
            S_KD_2: begin ac_oa_mo <= ac_x_mo; ac_bd_ret <= call_ret; `CALL(S_OA, S_KD_3) end
            S_KD_3: begin call_ret <= ac_bd_ret;
                if (rv0 != 0) st <= ac_bd_ret;
                else begin EV_DoDoorTag_tag <= 666; EV_DoDoorTag_doortype <= AC_DOOR_OPEN; st <= S_EV_DODOORTAG; end end

// =====================================================================================
// ch 06 §8 Icon of Sin
// =====================================================================================
            S_BA: begin numbrainspots <= 0; brainspot_cur <= 0; `MRD(THCAP + TH_NEXT, S_BA_1) end            // A_BrainAwake
            S_BA_1: begin ac_ba_th <= mrd;
                if (mrd == THCAP) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BOSSIT; st <= S_S_STARTSOUND; end
                else `MRD(mrd + TH_KIND, S_BA_2) end
            S_BA_2: if (mrd != TK_MOBJ) `MRD(ac_ba_th + TH_NEXT, S_BA_1) else `MRD(ac_ba_th + MO_TYPE, S_BA_3)
            S_BA_3: if (mrd == MT_CUBE_TARGET && $signed(numbrainspots) < 32) `MWR(BRAINTARG_BASE + numbrainspots, ac_ba_th, S_BA_4)
                    else `MRD(ac_ba_th + TH_NEXT, S_BA_1)
            S_BA_4: begin numbrainspots <= numbrainspots + 1; `MRD(ac_ba_th + TH_NEXT, S_BA_1) end
// ---- brain_explosion(x, y): one explosion, steps 1..5 ----
            S_BE: begin `PUSHF({ac_be_th, 448'd0}); `P_RANDOM_STEP;
                P_SpawnMobj_x <= ac_be_x; P_SpawnMobj_y <= ac_be_y; P_SpawnMobj_z <= 32'd128 + {7'd0, `P_RANDOM_NEXT, 17'd0}; P_SpawnMobj_type <= MT_ROCKET;
                `CALL(S_P_SPAWNMOBJ, S_BE_1) end
            S_BE_1: begin ac_be_th <= rv0; `P_RANDOM_STEP; `MWR(rv0 + MO_MOMZ, {15'd0, `P_RANDOM_NEXT, 9'd0}, S_BE_2) end
            S_BE_2: `AC_SETST(ac_be_th, 32'd799, S_BE_3)                                                     // Icon explosion 1
            S_BE_3: `MRD(ac_be_th + MO_TICS, S_BE_4)
            S_BE_4: begin `P_RANDOM_STEP; ac_be_t0 <= mrd - {29'd0, `P_RANDOM_NEXT[2:0]}; `MWR(ac_be_th + MO_TICS, mrd - {29'd0, `P_RANDOM_NEXT[2:0]}, S_BE_5) end
            S_BE_5: if ($signed(ac_be_t0) < 1) `MWR(ac_be_th + MO_TICS, 32'd1, S_BE_X) else st <= S_BE_X;
            S_BE_X: `POPF(S_BE_R)
            S_BE_R: begin ac_be_th <= `FRAME >> 448; st <= `FRAME_RET; end
// ---- A_BrainScream: death explosions along x, then bosdth everywhere ----
            S_BS: begin `PUSHF({ac_bs_mo, ac_bs_y, ac_bs_off, 384'd0}); ac_bs_mo <= ac_x_mo; `MRD(ac_x_mo + MO_Y, S_ACBS_1) end
            S_ACBS_1: begin ac_bs_y <= mrd - 32'h01400000; ac_bs_off <= 32'hFF3C0000; st <= S_ACBS_2; end        // -196 units
            S_ACBS_2: if ($signed(ac_bs_off) >= $signed(32'h01400000)) `AC_SND(32'd0, SFX_BOSDTH, S_BS_X)
                    else `MRD(ac_bs_mo + MO_X, S_ACBS_3)
            S_ACBS_3: begin ac_be_x <= mrd + ac_bs_off; ac_be_y <= ac_bs_y; `CALL(S_BE, S_ACBS_4) end
            S_ACBS_4: begin ac_bs_off <= ac_bs_off + 32'h00080000; st <= S_ACBS_2; end
            S_BS_X: `POPF(S_BS_R)
            S_BS_R: begin {ac_bs_mo, ac_bs_y, ac_bs_off} <= `FRAME >> 384; st <= `FRAME_RET; end
// ---- A_BrainExplode: spread(0) before the height, then tail-call brain_explosion ----
            S_BX: begin `P_RANDOM_STEP; ac_bx_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_BX_1; end
            S_BX_1: begin `P_RANDOM_STEP; ac_bx_r <= ac_bx_r - {24'd0, `P_RANDOM_NEXT}; `MRD(ac_x_mo + MO_X, S_BX_2) end
            S_BX_2: begin ac_be_x <= mrd + (ac_bx_r << 11); `MRD(ac_x_mo + MO_Y, S_BX_3) end
            S_BX_3: begin ac_be_y <= mrd; st <= S_BE; end
// ---- A_BrainSpit ----
            S_BSP: begin
                brain_switch <= brain_switch ^ 32'd1;                                                         // 1
                if ($signed(gameskill) <= 1 && (brain_switch ^ 32'd1) == 0) `RET_LEAF;
                else if ($signed(numbrainspots) <= 0) `RET_LEAF;
                else begin `PUSHF({ac_bsp_mo, ac_bsp_targ, ac_bsp_nm, 384'd0}); ac_bsp_mo <= ac_x_mo; `MRD(BRAINTARG_BASE + brainspot_cur, S_BSP_1) end
            end
            S_BSP_1: begin ac_bsp_targ <= mrd; `DIVS(acf_sext(brainspot_cur + 1), numbrainspots, S_BSP_2) end   // 2
            S_BSP_2: begin brainspot_cur <= div_r; P_SpawnMissile_source <= ac_bsp_mo; P_SpawnMissile_dest <= ac_bsp_targ;
                P_SpawnMissile_type <= MT_SPAWN_CUBE; `CALL(S_P_SPAWNMISSILE, S_BSP_3) end                    // 3
            S_BSP_3: begin ac_bsp_nm <= rv0; `MWR(rv0 + MO_TARGET, ac_bsp_targ, S_BSP_4) end
            S_BSP_4: `MRD(ac_bsp_nm + MO_MOMY, S_BSP_5)                                                    // 4
            S_BSP_5: begin ac_bsp_my <= mrd; `MRD(ac_bsp_nm + MO_STATE, S_BSP_6) end
            S_BSP_6: `STATE(mrd, S_BSP_7)
            S_BSP_7: if (ac_bsp_my == 0 || `STT_TICS == 0) `MWR(ac_bsp_nm + MO_REACTION, 32'd0, S_BSP_20)
                     else begin ac_bsp_tics <= `STT_TICS; `MRD(ac_bsp_targ + MO_Y, S_BSP_8) end
            S_BSP_8: begin ac_bsp_t0 <= mrd; `MRD(ac_bsp_mo + MO_Y, S_BSP_9) end
            S_BSP_9: `DIVS(acf_sext(ac_bsp_t0 - mrd), ac_bsp_my, S_BSP_10)
            S_BSP_10: `DIVS(acf_sext(div_q[31:0]), ac_bsp_tics, S_BSP_11)
            S_BSP_11: `MWR(ac_bsp_nm + MO_REACTION, div_q[31:0], S_BSP_20)
            S_BSP_20: `AC_SND(32'd0, SFX_BOSPIT, S_BSP_X)                                                   // 5
            S_BSP_X: `POPF(S_BSP_R)
            S_BSP_R: begin {ac_bsp_mo, ac_bsp_targ, ac_bsp_nm} <= `FRAME >> 384; st <= `FRAME_RET; end
// ---- A_SpawnFly (flying cube), A_SpawnSound (boscub first) ----
            S_SF: begin `PUSHF({ac_sf_mo, ac_sf_targ, ac_sf_nm, 384'd0}); ac_sf_mo <= ac_sf_actor;
                if (ac_sf_snd != 0) `AC_SND(ac_sf_actor, ac_sf_snd, S_ACSF_0) else st <= S_ACSF_0; end
            S_ACSF_0: `MRD(ac_sf_mo + MO_REACTION, S_ACSF_1)
            S_ACSF_1: begin ac_sf_t0 <= mrd - 1; `MWR(ac_sf_mo + MO_REACTION, mrd - 1, S_ACSF_2) end
            S_ACSF_2: if (ac_sf_t0 != 0) st <= S_SF_X; else `MRD(ac_sf_mo + MO_TARGET, S_ACSF_3)
            S_ACSF_3: begin ac_sf_targ <= mrd; ac_sf_ph <= 0; st <= S_ACSF_4; end
            S_ACSF_4: if (ac_sf_targ == 0) begin ac_sf_x <= 0; ac_sf_y <= 0; ac_sf_z <= 0; st <= S_ACSF_7; end   // missing: 0,0,0
                    else `MRD(ac_sf_targ + MO_X, S_ACSF_5)
            S_ACSF_5: begin ac_sf_x <= mrd; `MRD(ac_sf_targ + MO_Y, S_ACSF_6) end
            S_ACSF_6: begin ac_sf_y <= mrd; `MRD(ac_sf_targ + MO_Z, S_SF_6B) end
            S_SF_6B: begin ac_sf_z <= mrd; st <= S_ACSF_7; end
            S_ACSF_7: begin P_SpawnMobj_x <= ac_sf_x; P_SpawnMobj_y <= ac_sf_y; P_SpawnMobj_z <= ac_sf_z;
                if (ac_sf_ph == 0) begin P_SpawnMobj_type <= MT_SPAWN_FIRE; `CALL(S_P_SPAWNMOBJ, S_ACSF_8) end       // 1
                else begin P_SpawnMobj_type <= ac_sf_ty; `CALL(S_P_SPAWNMOBJ, S_ACSF_12) end end                   // 3
            S_ACSF_8: `AC_SND(rv0, SFX_TELEPT, S_ACSF_9)
            S_ACSF_9: begin `P_RANDOM_STEP; ac_sf_ty <= acf_flytype(`P_RANDOM_NEXT); ac_sf_ph <= 1; st <= S_ACSF_4; end   // 2
            S_ACSF_12: begin ac_sf_nm <= rv0; P_LookForPlayers_actor <= rv0; P_LookForPlayers_allaround <= 1; `CALL(S_P_LOOKFORPLAYERS, S_ACSF_13) end
            S_ACSF_13: if (rv0 != 0) `MRD(ac_sf_nm + MO_TYPE, S_ACSF_14) else st <= S_ACSF_16;
            S_ACSF_14: `MINFO(mrd, MI_SEE_STATE, S_ACSF_15)
            S_ACSF_15: `AC_SETST(ac_sf_nm, mi_q, S_ACSF_16)
            S_ACSF_16: `MRD(ac_sf_nm + MO_X, S_ACSF_17)                                                         // 4
            S_ACSF_17: begin ac_sf_x <= mrd; `MRD(ac_sf_nm + MO_Y, S_ACSF_18) end
            S_ACSF_18: begin P_TeleportMove_mo <= ac_sf_nm; P_TeleportMove_x <= ac_sf_x; P_TeleportMove_y <= mrd; `CALL(S_P_TELEPORTMOVE, S_ACSF_19) end
            S_ACSF_19: begin P_RemoveMobj_mo <= ac_sf_mo; `CALL(S_P_REMOVEMOBJ, S_SF_X) end                    // 5
            S_SF_X: `POPF(S_SF_R)
            S_SF_R: begin {ac_sf_mo, ac_sf_targ, ac_sf_nm} <= `FRAME >> 384; st <= `FRAME_RET; end

// ---- chase with a step sound (dispatcher helper): sound, then tail-call A_Chase ----
            S_CS: begin `PUSHF({ac_cs_mo, 448'd0}); ac_cs_mo <= ac_cs_actor; `AC_SND(ac_cs_actor, ac_cs_snd, S_ACCS_1) end
            S_ACCS_1: begin ac_ch_actor <= ac_cs_mo; `POPF(S_ACCS_2) end
            S_ACCS_2: begin ac_cs_mo <= `FRAME >> 448; call_ret <= `FRAME_RET; st <= S_CH; end

// =====================================================================================
// P_CallAction(action, mo) (06 §12, 07 §10) -- exported dispatcher; every case tail-jumps
// =====================================================================================
            S_P_CALLACTION: case (P_CallAction_action)
                ACT_LOOK_FOR_A_TARGET:           begin ac_al_actor <= P_CallAction_mo; st <= S_AL; end
                ACT_CHASE:                       begin ac_ch_actor <= P_CallAction_mo; st <= S_CH; end
                ACT_CHASE_WITH_HOOF_STEP:        begin ac_cs_actor <= P_CallAction_mo; ac_cs_snd <= SFX_HOOF; st <= S_CS; end
                ACT_CHASE_WITH_METAL_STEP:       begin ac_cs_actor <= P_CallAction_mo; ac_cs_snd <= SFX_METAL; st <= S_CS; end
                ACT_CHASE_WITH_ARACHNOTRON_STEP: begin ac_cs_actor <= P_CallAction_mo; ac_cs_snd <= SFX_BSPWLK; st <= S_CS; end
                ACT_FACE_TARGET:                 begin A_FaceTarget_actor <= P_CallAction_mo; st <= S_A_FACETARGET; end
                ACT_ZOMBIEMAN_SHOT:              begin ac_ga_actor <= P_CallAction_mo; ac_ga_kind <= 0; st <= S_GA; end
                ACT_SHOTGUN_GUY_SHOT:            begin ac_ga_actor <= P_CallAction_mo; ac_ga_kind <= 1; st <= S_GA; end
                ACT_CHAINGUNNER_SHOT:            begin ac_ga_actor <= P_CallAction_mo; ac_ga_kind <= 2; st <= S_GA; end
                ACT_CHAINGUNNER_KEEPS_FIRING:    begin ac_kf_actor <= P_CallAction_mo; ac_kf_limit <= 40; st <= S_KF; end
                ACT_MASTERMIND_KEEPS_FIRING:     begin ac_kf_actor <= P_CallAction_mo; ac_kf_limit <= 10; st <= S_KF; end
                ACT_IMP_ATTACK:     begin ac_ml_actor <= P_CallAction_mo; ac_ml_face <= 1; ac_ml_snd1 <= SFX_CLAW; ac_ml_mod <= 8; ac_ml_mul <= 3;
                                          ac_ml_snd2 <= 0; ac_ml_mis <= MT_IMP_SHOT; st <= S_ML; end
                ACT_DEMON_BITE:     begin ac_ml_actor <= P_CallAction_mo; ac_ml_face <= 1; ac_ml_snd1 <= 0; ac_ml_mod <= 10; ac_ml_mul <= 4;
                                          ac_ml_snd2 <= 0; ac_ml_mis <= 0; st <= S_ML; end
                ACT_CACODEMON_ATTACK: begin ac_ml_actor <= P_CallAction_mo; ac_ml_face <= 1; ac_ml_snd1 <= 0; ac_ml_mod <= 6; ac_ml_mul <= 10;
                                          ac_ml_snd2 <= 0; ac_ml_mis <= MT_CACODEMON_SHOT; st <= S_ML; end
                ACT_BARON_ATTACK:   begin ac_ml_actor <= P_CallAction_mo; ac_ml_face <= 0; ac_ml_snd1 <= SFX_CLAW; ac_ml_mod <= 8; ac_ml_mul <= 10;
                                          ac_ml_snd2 <= 0; ac_ml_mis <= MT_BARON_SHOT; st <= S_ML; end
                ACT_REVENANT_PUNCH: begin ac_ml_actor <= P_CallAction_mo; ac_ml_face <= 1; ac_ml_snd1 <= 0; ac_ml_mod <= 10; ac_ml_mul <= 6;
                                          ac_ml_snd2 <= SFX_SKEPCH; ac_ml_mis <= 0; st <= S_ML; end
                ACT_CYBERDEMON_ROCKET:           begin ac_fm_actor <= P_CallAction_mo; ac_fm_type <= MT_ROCKET; st <= S_FM; end
                ACT_ARACHNOTRON_SHOT:            begin ac_fm_actor <= P_CallAction_mo; ac_fm_type <= MT_ARACHNOTRON_SHOT; st <= S_FM; end
                ACT_REVENANT_SWING:              begin ac_fs_actor <= P_CallAction_mo; ac_fs_snd <= SFX_SKESWG; ac_fs_chk <= 1; st <= S_FS; end
                ACT_REVENANT_LAUNCH:             begin ac_sm_actor <= P_CallAction_mo; st <= S_SM; end
                ACT_HOMING:                      begin ac_tr_actor <= P_CallAction_mo; st <= S_TR; end
                ACT_MANCUBUS_READY:              begin ac_fs_actor <= P_CallAction_mo; ac_fs_snd <= SFX_MANATK; ac_fs_chk <= 0; st <= S_FS; end
                ACT_MANCUBUS_VOLLEY_1:           begin ac_fa_actor <= P_CallAction_mo; ac_fa_kind <= 0; st <= S_FA; end
                ACT_MANCUBUS_VOLLEY_2:           begin ac_fa_actor <= P_CallAction_mo; ac_fa_kind <= 1; st <= S_FA; end
                ACT_MANCUBUS_VOLLEY_3:           begin ac_fa_actor <= P_CallAction_mo; ac_fa_kind <= 2; st <= S_FA; end
                ACT_ARCH_VILE_CHASE:             begin ac_vch_actor <= P_CallAction_mo; st <= S_VCH; end
                ACT_ARCH_VILE_START:             begin S_StartSound_origin <= P_CallAction_mo; S_StartSound_sfx <= SFX_VILATK; st <= S_S_STARTSOUND; end
                ACT_ARCH_VILE_MARK:              begin ac_vt_actor <= P_CallAction_mo; st <= S_VT; end
                ACT_ARCH_VILE_BLAST:             begin ac_va_actor <= P_CallAction_mo; st <= S_VA; end
                ACT_FIRE_FOLLOWS:                begin ac_af_actor <= P_CallAction_mo; ac_af_snd <= 0; st <= S_AF; end
                ACT_FIRE_FOLLOWS_WITH_CRACKLE:   begin ac_af_actor <= P_CallAction_mo; ac_af_snd <= SFX_FLAME; st <= S_AF; end
                ACT_FIRE_STARTS:                 begin ac_af_actor <= P_CallAction_mo; ac_af_snd <= SFX_FLAMST; st <= S_AF; end
                ACT_LOST_SOUL_CHARGE:            begin ac_sk_actor <= P_CallAction_mo; st <= S_SK; end
                ACT_PAIN_ELEMENTAL_ATTACK:       begin ac_pa_actor <= P_CallAction_mo; st <= S_PA; end
                ACT_PAIN_ELEMENTAL_DEATH:        begin ac_pd_actor <= P_CallAction_mo; st <= S_PD; end
                ACT_PAIN_SOUND:                  begin ac_x_mo <= P_CallAction_mo; st <= S_APN; end
                ACT_BECOME_PASSABLE:             begin ac_x_mo <= P_CallAction_mo; st <= S_FALL; end
                ACT_DEATH_CRY:                   begin ac_x_mo <= P_CallAction_mo; st <= S_SC; end
                ACT_GIB_SOUND:                   begin S_StartSound_origin <= P_CallAction_mo; S_StartSound_sfx <= SFX_SLOP; st <= S_S_STARTSOUND; end
                ACT_PLAYER_DEATH_CRY:            begin ac_x_mo <= P_CallAction_mo; st <= S_PSC; end
                ACT_EXPLODE:                     begin ac_x_mo <= P_CallAction_mo; st <= S_EXP; end
                ACT_LAST_BOSS:                   begin ac_x_mo <= P_CallAction_mo; st <= S_BD; end
                ACT_LAST_KEEN:                   begin ac_x_mo <= P_CallAction_mo; st <= S_KD; end
                ACT_ICON_WAKES:                  st <= S_BA;
                ACT_ICON_PAIN:                   begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BOSPN; st <= S_S_STARTSOUND; end
                ACT_ICON_DEATH_EXPLOSIONS:       begin ac_x_mo <= P_CallAction_mo; st <= S_BS; end
                ACT_ICON_ENDS_LEVEL:             st <= S_G_EXITLEVEL;
                ACT_ICON_EXPLOSION_AGAIN:        begin ac_x_mo <= P_CallAction_mo; st <= S_BX; end
                ACT_SPIT_CUBE:                   begin ac_x_mo <= P_CallAction_mo; st <= S_BSP; end
                ACT_CUBE_FLIES:                  begin ac_sf_actor <= P_CallAction_mo; ac_sf_snd <= 0; st <= S_SF; end
                ACT_CUBE_FLIES_WITH_SOUND:       begin ac_sf_actor <= P_CallAction_mo; ac_sf_snd <= SFX_BOSCUB; st <= S_SF; end
                ACT_BFG_RAYS:                    begin A_BFGSpray_mo <= P_CallAction_mo; st <= S_A_BFGSPRAY; end
                default:                         `RET_LEAF;      // weapon actions: nothing (15 §3)
            endcase

// =====================================================================================
// P_SetPsprite(player, position, state) (ch 07 §1.1) -- exported
// =====================================================================================
            S_P_SETPSPRITE: begin `PUSHF({ac_sp_pl, ac_sp_pos, ac_sp_pp, ac_sp_stn, 352'd0});
                ac_sp_pl <= P_SetPsprite_player; ac_sp_pos <= P_SetPsprite_position;
                ac_sp_pp <= P_SetPsprite_player + P_PSP0_STATE + (P_SetPsprite_position << 2); ac_sp_stn <= P_SetPsprite_state;
                st <= S_SP_L; end
            S_SP_L: if (ac_sp_stn == 0) `MWR(ac_sp_pp, 32'd0, S_SP_X) else `MWR(ac_sp_pp, ac_sp_stn, S_ACSP_1)   // 1 / 2
            S_ACSP_1: `STATE(ac_sp_stn, S_ACSP_2)
            S_ACSP_2: begin ac_sp_act <= `STT_ACTION; ac_sp_m1 <= `STT_MISC1; ac_sp_m2 <= `STT_MISC2; `MWR(ac_sp_pp + 1, `STT_TICS, S_ACSP_3) end
            S_ACSP_3: if (ac_sp_m1 != 0) `MWR(ac_sp_pp + 2, ac_sp_m1 << 16, S_SP_3B) else st <= S_ACSP_4;    // 3
            S_SP_3B: `MWR(ac_sp_pp + 3, ac_sp_m2 << 16, S_ACSP_4)
            S_ACSP_4: if (ac_sp_act != 0) begin                                                                // 4
                        P_CallPspAction_action <= ac_sp_act; P_CallPspAction_player <= ac_sp_pl; P_CallPspAction_position <= ac_sp_pos;
                        `CALL(S_P_CALLPSPACTION, S_ACSP_5) end
                    else st <= S_ACSP_6;
            S_ACSP_5: `MRD(ac_sp_pp, S_SP_5B)
            S_SP_5B: if (mrd == 0) st <= S_SP_X; else `STATE(mrd, S_ACSP_7)
            S_ACSP_6: `MRD(ac_sp_pp, S_SP_6B)
            S_SP_6B: `STATE(mrd, S_ACSP_7)
            S_ACSP_7: begin ac_sp_stn <= `STT_NEXT; `MRD(ac_sp_pp + 1, S_ACSP_8) end                           // 5
            S_ACSP_8: if (mrd == 0) st <= S_SP_L; else st <= S_SP_X;
            S_SP_X: `POPF(S_SP_R)
            S_SP_R: begin {ac_sp_pl, ac_sp_pos, ac_sp_pp, ac_sp_stn} <= `FRAME >> 352; st <= `FRAME_RET; end

// ---- P_MovePsprites(player) (ch 07 §1.2) -- exported ----
            S_P_MOVEPSPRITES: begin `PUSHF({ac_mp_pl, ac_mp_i, 416'd0}); ac_mp_pl <= P_MovePsprites_player; ac_mp_i <= 0; st <= S_MP_L; end
            S_MP_L: if (ac_mp_i == 2) `MRD(ac_mp_pl + P_PSP0_SX, S_MP_F1) else `MRD(ac_mp_pl + P_PSP0_STATE + (ac_mp_i << 2), S_ACMP_1)
            S_ACMP_1: if (mrd == 0) st <= S_MP_N; else `MRD(ac_mp_pl + P_PSP0_TICS + (ac_mp_i << 2), S_ACMP_2)
            S_ACMP_2: if (mrd == 32'hFFFFFFFF) st <= S_MP_N;
                    else begin ac_mp_t <= mrd - 1; `MWR(ac_mp_pl + P_PSP0_TICS + (ac_mp_i << 2), mrd - 1, S_ACMP_3) end
            S_ACMP_3: if (ac_mp_t != 0) st <= S_MP_N; else `MRD(ac_mp_pl + P_PSP0_STATE + (ac_mp_i << 2), S_ACMP_4)
            S_ACMP_4: `STATE(mrd, S_ACMP_5)
            S_ACMP_5: `AC_SETPSP(ac_mp_pl, ac_mp_i, `STT_NEXT, S_MP_N)
            S_MP_N: begin ac_mp_i <= ac_mp_i + 1; st <= S_MP_L; end
            S_MP_F1: `MWR(ac_mp_pl + P_PSP1_SX, mrd, S_MP_F2)
            S_MP_F2: `MRD(ac_mp_pl + P_PSP0_SY, S_MP_F3)
            S_MP_F3: `MWR(ac_mp_pl + P_PSP1_SY, mrd, S_MP_X)
            S_MP_X: `POPF(S_MP_R)
            S_MP_R: begin {ac_mp_pl, ac_mp_i} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- P_SetupPsprites(player) (ch 07 §1.3) -- exported; tail-calls P_BringUpWeapon ----
            S_P_SETUPPSPRITES: `MWR(P_SetupPsprites_player + P_PSP0_STATE, 32'd0, S_SU_1)
            S_SU_1: `MWR(P_SetupPsprites_player + P_PSP1_STATE, 32'd0, S_SU_2)
            S_SU_2: `MRD(P_SetupPsprites_player + P_READYWEAPON, S_SU_3)
            S_SU_3: `MWR(P_SetupPsprites_player + P_PENDINGWEAPON, mrd, S_SU_4)
            S_SU_4: begin P_BringUpWeapon_player <= P_SetupPsprites_player; st <= S_P_BRINGUPWEAPON; end

// ---- P_BringUpWeapon(player) (ch 07 §2.1) -- exported; call_ret kept in ac_bu_ret around the sound ----
            S_P_BRINGUPWEAPON: `MRD(P_BringUpWeapon_player + P_PENDINGWEAPON, S_BU_1)
            S_BU_1: if (mrd == AC_WP_NOCHANGE) `MRD(P_BringUpWeapon_player + P_READYWEAPON, S_BU_1B)        // 1
                    else begin ac_bu_pw <= mrd; st <= S_BU_2; end
            S_BU_1B: begin ac_bu_pw <= mrd; `MWR(P_BringUpWeapon_player + P_PENDINGWEAPON, mrd, S_BU_2) end
            S_BU_2: if (ac_bu_pw == AC_WP_CHAINSAW) `MRD(P_BringUpWeapon_player + P_MO, S_BU_2B) else st <= S_BU_3;   // 2
            S_BU_2B: begin ac_bu_ret <= call_ret; `AC_SND(mrd, SFX_SAWUP, S_BU_2C) end
            S_BU_2C: begin call_ret <= ac_bu_ret; st <= S_BU_3; end
            S_BU_3: `MWR(P_BringUpWeapon_player + P_PENDINGWEAPON, AC_WP_NOCHANGE, S_BU_4)                  // 3
            S_BU_4: `MWR(P_BringUpWeapon_player + P_PSP0_SY, 32'h00800000, S_BU_5)
            S_BU_5: begin P_SetPsprite_player <= P_BringUpWeapon_player; P_SetPsprite_position <= 0;            // 4 (tail call)
                P_SetPsprite_state <= wpn_rom[(ac_bu_pw << 3) + AC_WI_UP]; st <= S_P_SETPSPRITE; end

// ---- P_CheckAmmo(player) (ch 07 §2.5) -> rv0 -- exported ----
            S_P_CHECKAMMO: begin `PUSHF(480'd0); ac_ca_pl <= P_CheckAmmo_player; `MRD(P_CheckAmmo_player + P_READYWEAPON, S_CA_1) end
            S_CA_1: begin ac_ca_w <= mrd; ac_ca_am <= wpn_rom[(mrd << 3) + AC_WI_AMMO]; st <= S_CA_2; end
            S_CA_2: if (ac_ca_am == AC_AM_NOAMMO) begin rv0 <= 1; st <= S_CA_X; end
                    else `MRD(ac_ca_pl + P_AMMO + ac_ca_am, S_CA_3)
            S_CA_3: if ($signed(mrd) >= $signed((ac_ca_w == AC_WP_BFG) ? 32'd40 : (ac_ca_w == AC_WP_SUPERSHOTGUN) ? 32'd2 : 32'd1)) begin
                        rv0 <= 1; st <= S_CA_X; end
                    else begin ac_ca_k <= 0; st <= S_CA_4; end
            S_CA_4: if (ac_ca_k == 13) st <= S_CA_6;                                                      // owned[0..8], ammo[0..3]
                    else `MRD((ac_ca_k < 9) ? ac_ca_pl + P_WEAPONOWNED + ac_ca_k : ac_ca_pl + P_AMMO + ac_ca_k - 9, S_CA_5)
            S_CA_5: begin
                case (ac_ca_k)
                    9: ac_ca_clip <= mrd; 10: ac_ca_shell <= mrd; 11: ac_ca_cell <= mrd; 12: ac_ca_misl <= mrd;
                    default: ac_ca_own[ac_ca_k[3:0]] <= (mrd != 0);
                endcase
                ac_ca_k <= ac_ca_k + 1; st <= S_CA_4;
            end
            S_CA_6: `MWR(ac_ca_pl + P_PENDINGWEAPON, acf_pickweapon(ac_ca_own, ac_ca_clip, ac_ca_shell, ac_ca_cell, ac_ca_misl,
                                                                   gamemode_edition == 0, is_doom2 != 0), S_CA_7)
            S_CA_7: `MRD(ac_ca_pl + P_READYWEAPON, S_CA_8)
            S_CA_8: `AC_SETPSP(ac_ca_pl, 32'd0, wpn_rom[(mrd << 3) + AC_WI_DOWN], S_CA_9)
            S_CA_9: begin rv0 <= 0; st <= S_CA_X; end
            S_CA_X: `POPF(S_CA_R)
            S_CA_R: st <= `FRAME_RET;

// ---- P_FireWeapon(player) (ch 07 §2.4) ----
            S_FW: begin `PUSHF({ac_fw_pl, 448'd0}); ac_fw_pl <= ac_fw_player; P_CheckAmmo_player <= ac_fw_player; `CALL(S_P_CHECKAMMO, S_FW_1) end
            S_FW_1: if (rv0 == 0) st <= S_FW_X; else `MRD(ac_fw_pl + P_MO, S_FW_2)
            S_FW_2: `AC_SETST(mrd, AC_S_PLAY_ATK1, S_FW_3)
            S_FW_3: `MRD(ac_fw_pl + P_READYWEAPON, S_FW_4)
            S_FW_4: `AC_SETPSP(ac_fw_pl, 32'd0, wpn_rom[(mrd << 3) + AC_WI_ATK], S_FW_5)
            S_FW_5: `MRD(ac_fw_pl + P_MO, S_FW_6)
            S_FW_6: begin P_NoiseAlert_target <= mrd; P_NoiseAlert_emitter <= mrd; `CALL(S_P_NOISEALERT, S_FW_X) end
            S_FW_X: `POPF(S_FW_R)
            S_FW_R: begin ac_fw_pl <= `FRAME >> 448; st <= `FRAME_RET; end

// ---- P_DropWeapon(player) (ch 07 §7 step 3) -- exported; tail call ----
            S_P_DROPWEAPON: `MRD(P_DropWeapon_player + P_READYWEAPON, S_DW_1)
            S_DW_1: begin P_SetPsprite_player <= P_DropWeapon_player; P_SetPsprite_position <= 0;
                P_SetPsprite_state <= wpn_rom[(mrd << 3) + AC_WI_DOWN]; st <= S_P_SETPSPRITE; end

// ---- A_WeaponReady(player, pos) (ch 07 §2.3) ----
            S_WR: begin `PUSHF({ac_wr_pl, ac_wr_pos, ac_wr_mo, 384'd0}); ac_wr_pl <= ac_wr_player; ac_wr_pos <= ac_wr_position;
                `MRD(ac_wr_player + P_MO, S_WR_1) end
            S_WR_1: begin ac_wr_mo <= mrd; `MRD(mrd + MO_STATE, S_WR_2) end
            S_WR_2: if (mrd == AC_S_PLAY_ATK1 || mrd == AC_S_PLAY_ATK2) `AC_SETST(ac_wr_mo, AC_S_PLAY, S_WR_3) else st <= S_WR_3;   // 1
            S_WR_3: `MRD(ac_wr_pl + P_READYWEAPON, S_WR_4)                                                   // 2
            S_WR_4: if (mrd == AC_WP_CHAINSAW) `MRD(ac_wr_pl + P_PSP0_STATE + (ac_wr_pos << 2), S_WR_5) else st <= S_WR_6;
            S_WR_5: if (mrd == AC_S_SAW) `AC_SND(ac_wr_mo, SFX_SAWIDL, S_WR_6) else st <= S_WR_6;
            S_WR_6: `MRD(ac_wr_pl + P_PENDINGWEAPON, S_WR_7)                                                 // 3
            S_WR_7: if (mrd != AC_WP_NOCHANGE) st <= S_WR_DN; else `MRD(ac_wr_pl + P_HEALTH, S_WR_8)
            S_WR_8: if (mrd == 0) st <= S_WR_DN; else `MRD(ac_wr_pl + P_CMD_BUTTONS, S_WR_9)
            S_WR_DN: `MRD(ac_wr_pl + P_READYWEAPON, S_WR_DN1)
            S_WR_DN1: `AC_SETPSP(ac_wr_pl, 32'd0, wpn_rom[(mrd << 3) + AC_WI_DOWN], S_WR_X)
            S_WR_9: if (mrd & 1) `MRD(ac_wr_pl + P_ATTACKDOWN, S_WR_10) else `MWR(ac_wr_pl + P_ATTACKDOWN, 32'd0, S_WR_12)   // 4 / 5
            S_WR_10: begin ac_wr_ad <= mrd; `MRD(ac_wr_pl + P_READYWEAPON, S_WR_11) end
            S_WR_11: if (ac_wr_ad == 0 || (mrd != AC_WP_MISSILE && mrd != AC_WP_BFG)) `MWR(ac_wr_pl + P_ATTACKDOWN, 32'd1, S_WR_11B)
                     else st <= S_WR_12;
            S_WR_11B: begin ac_fw_player <= ac_wr_pl; `CALL(S_FW, S_WR_X) end
            S_WR_12: `MRD(ac_wr_pl + P_BOB, S_WR_13)                                                        // 6. bob
            S_WR_13: begin ac_wr_bob <= mrd; `TRIG_COS((leveltime << 7) & 32'd8191, S_WR_14) end
            S_WR_14: begin mul_a <= ac_wr_bob; mul_b <= trig_q; st <= S_WR_15; end
            S_WR_15: `MWR(ac_wr_pl + P_PSP0_SX + (ac_wr_pos << 2), 32'h00010000 + `FIXMUL, S_WR_16)
            S_WR_16: `TRIG_SIN((leveltime << 7) & 32'd4095, S_WR_17)
            S_WR_17: begin mul_b <= trig_q; st <= S_WR_18; end
            S_WR_18: `MWR(ac_wr_pl + P_PSP0_SY + (ac_wr_pos << 2), 32'h00200000 + `FIXMUL, S_WR_X)
            S_WR_X: `POPF(S_WR_R)
            S_WR_R: begin {ac_wr_pl, ac_wr_pos, ac_wr_mo} <= `FRAME >> 384; st <= `FRAME_RET; end

// ---- A_ReFire(player) (ch 07 §2.6), with optional sound first (close super shotgun: dbcls) ----
            S_RF: begin `PUSHF({ac_rf_pl, 448'd0}); ac_rf_pl <= ac_rf_player;
                if (ac_rf_snd != 0) `AC_SND(ac_rf_mo, ac_rf_snd, S_RF_0) else st <= S_RF_0; end
            S_RF_0: `MRD(ac_rf_pl + P_CMD_BUTTONS, S_RF_1)
            S_RF_1: if (!(mrd & 1)) st <= S_RF_NO; else `MRD(ac_rf_pl + P_PENDINGWEAPON, S_RF_2)
            S_RF_2: if (mrd != AC_WP_NOCHANGE) st <= S_RF_NO; else `MRD(ac_rf_pl + P_HEALTH, S_RF_3)
            S_RF_3: if (mrd == 0) st <= S_RF_NO; else `MRD(ac_rf_pl + P_REFIRE, S_RF_4)
            S_RF_4: `MWR(ac_rf_pl + P_REFIRE, mrd + 1, S_RF_5)
            S_RF_5: begin ac_fw_player <= ac_rf_pl; `CALL(S_FW, S_RF_X) end
            S_RF_NO: `MWR(ac_rf_pl + P_REFIRE, 32'd0, S_RF_NO1)
            S_RF_NO1: begin P_CheckAmmo_player <= ac_rf_pl; `CALL(S_P_CHECKAMMO, S_RF_X) end
            S_RF_X: `POPF(S_RF_R)
            S_RF_R: begin ac_rf_pl <= `FRAME >> 448; st <= `FRAME_RET; end

// ---- A_Lower(player, pos) (ch 07 §2.2): leaf with tail calls ----
            S_LW: `MRD(ac_lw_pl + P_PSP0_SY + (ac_lw_pos << 2), S_LW_1)
            S_LW_1: begin ac_lw_v <= mrd + 32'h00060000; `MWR(ac_lw_pl + P_PSP0_SY + (ac_lw_pos << 2), mrd + 32'h00060000, S_LW_2) end
            S_LW_2: if ($signed(ac_lw_v) < $signed(32'h00800000)) `RET_LEAF; else `MRD(ac_lw_pl + P_STATE, S_LW_3)
            S_LW_3: if (mrd == 1) `MWR(ac_lw_pl + P_PSP0_SY + (ac_lw_pos << 2), 32'h00800000, call_ret)     // 1. dead
                    else `MRD(ac_lw_pl + P_HEALTH, S_LW_4)
            S_LW_4: if (mrd == 0) begin P_SetPsprite_player <= ac_lw_pl; P_SetPsprite_position <= 0; P_SetPsprite_state <= 0; st <= S_P_SETPSPRITE; end
                    else `MRD(ac_lw_pl + P_PENDINGWEAPON, S_LW_5)
            S_LW_5: `MWR(ac_lw_pl + P_READYWEAPON, mrd, S_LW_6)                                            // 3
            S_LW_6: begin P_BringUpWeapon_player <= ac_lw_pl; st <= S_P_BRINGUPWEAPON; end
// ---- A_Raise(player, pos) (ch 07 §2.1): leaf with tail call ----
            S_RA: `MRD(ac_lw_pl + P_PSP0_SY + (ac_lw_pos << 2), S_RA_1)
            S_RA_1: begin ac_lw_v <= mrd - 32'h00060000; `MWR(ac_lw_pl + P_PSP0_SY + (ac_lw_pos << 2), mrd - 32'h00060000, S_RA_2) end
            S_RA_2: if ($signed(ac_lw_v) > $signed(32'h00200000)) `RET_LEAF; else `MWR(ac_lw_pl + P_PSP0_SY + (ac_lw_pos << 2), 32'h00200000, S_RA_3)
            S_RA_3: `MRD(ac_lw_pl + P_READYWEAPON, S_RA_4)
            S_RA_4: begin P_SetPsprite_player <= ac_lw_pl; P_SetPsprite_position <= 0; P_SetPsprite_state <= wpn_rom[(mrd << 3) + AC_WI_READY];
                st <= S_P_SETPSPRITE; end
// ---- A_GunFlash(player) (ch 07 §2.7) ----
            S_GF: begin `PUSHF({ac_gf_pl, 448'd0}); ac_gf_pl <= ac_gf_player; `MRD(ac_gf_player + P_MO, S_GF_1) end
            S_GF_1: `AC_SETST(mrd, AC_S_PLAY_ATK2, S_GF_2)
            S_GF_2: `MRD(ac_gf_pl + P_READYWEAPON, S_GF_3)
            S_GF_3: `AC_SETPSP(ac_gf_pl, 32'd1, wpn_rom[(mrd << 3) + AC_WI_FLASH], S_GF_X)
            S_GF_X: `POPF(S_GF_R)
            S_GF_R: begin ac_gf_pl <= `FRAME >> 448; st <= `FRAME_RET; end

// ---- P_BulletSlope(mo) (ch 07 §3.1) -> bulletslope register ----
            S_BSL: begin `PUSHF({ac_bsl_mo, ac_bsl_an, 416'd0}); ac_bsl_mo <= ac_bsl_actor; `MRD(ac_bsl_actor + MO_ANGLE, S_BSL_1) end
            S_BSL_1: begin ac_bsl_an <= mrd; `AC_AIM(ac_bsl_mo, mrd, 32'h04000000, S_BSL_2) end
            S_BSL_2: begin bulletslope <= rv0; if (linetarget != 0) st <= S_BSL_X;
                else begin ac_bsl_an <= ac_bsl_an + 32'h04000000; `AC_AIM(ac_bsl_mo, ac_bsl_an + 32'h04000000, 32'h04000000, S_BSL_3) end end
            S_BSL_3: begin bulletslope <= rv0; if (linetarget != 0) st <= S_BSL_X;
                else begin ac_bsl_an <= ac_bsl_an - 32'h08000000; `AC_AIM(ac_bsl_mo, ac_bsl_an - 32'h08000000, 32'h04000000, S_BSL_4) end end
            S_BSL_4: begin bulletslope <= rv0; st <= S_BSL_X; end
            S_BSL_X: `POPF(S_BSL_R)
            S_BSL_R: begin {ac_bsl_mo, ac_bsl_an} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- P_GunShot(mo, accurate) (ch 07 §3.2): damage before spread; tail-calls P_LineAttack ----
            S_GS: begin `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, 32'd3, S_GS_1) end
            S_GS_1: begin ac_gs_dmg <= (div_r + 1) * 5; `MRD(ac_gs_mo + MO_ANGLE, S_GS_2) end
            S_GS_2: begin ac_gs_ang <= mrd; st <= (ac_gs_acc != 0) ? S_GS_4 : S_GS_3; end
            S_GS_3: begin `P_RANDOM_STEP; ac_gs_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_GS_3B; end
            S_GS_3B: begin `P_RANDOM_STEP; ac_gs_ang <= ac_gs_ang + ((ac_gs_r - {24'd0, `P_RANDOM_NEXT}) << 18); st <= S_GS_4; end
            S_GS_4: begin P_LineAttack_t1 <= ac_gs_mo; P_LineAttack_angle <= ac_gs_ang; P_LineAttack_distance <= 32'h08000000;
                P_LineAttack_slope <= bulletslope; P_LineAttack_damage <= ac_gs_dmg; st <= S_P_LINEATTACK; end

// ---- A_FirePistol (k=0), A_FireShotgun (k=1), A_FireShotgun2 (k=2), A_FireCGun (k=3) (ch 07 §3.3) ----
            S_FG: begin `PUSHF({ac_fg_pl, ac_fg_pos, ac_fg_k, ac_fg_mo, ac_fg_i, 320'd0});
                ac_fg_pl <= ac_fg_player; ac_fg_pos <= ac_fg_position; ac_fg_k <= ac_fg_kind; ac_fg_mo <= ac_fg_pmo;
                `AC_SND(ac_fg_pmo, (ac_fg_kind == 1) ? SFX_SHOTGN : (ac_fg_kind == 2) ? SFX_DSHTGN : SFX_PISTOL, S_FG_1) end
            S_FG_1: if (ac_fg_k == 3) `MRD(ac_fg_pl + P_READYWEAPON, S_FG_1A) else st <= S_FG_2;
            S_FG_1A: `MRD(ac_fg_pl + P_AMMO + wpn_rom[(mrd << 3) + AC_WI_AMMO], S_FG_1B)
            S_FG_1B: if (mrd == 0) st <= S_FG_X; else st <= S_FG_2;
            S_FG_2: `AC_SETST(ac_fg_mo, AC_S_PLAY_ATK2, S_FG_3)
            S_FG_3: `MRD(ac_fg_pl + P_READYWEAPON, S_FG_4)
            S_FG_4: begin ac_fg_ad <= ac_fg_pl + P_AMMO + wpn_rom[(mrd << 3) + AC_WI_AMMO]; `MRD(ac_fg_pl + P_AMMO + wpn_rom[(mrd << 3) + AC_WI_AMMO], S_FG_5) end
            S_FG_5: `MWR(ac_fg_ad, mrd - ((ac_fg_k == 2) ? 32'd2 : 32'd1), S_FG_6)
            S_FG_6: `MRD(ac_fg_pl + P_READYWEAPON, S_FG_7)
            S_FG_7: begin ac_fg_f <= wpn_rom[(mrd << 3) + AC_WI_FLASH];
                if (ac_fg_k == 3) `MRD(ac_fg_pl + P_PSP0_STATE + (ac_fg_pos << 2), S_FG_8)
                else `AC_SETPSP(ac_fg_pl, 32'd1, wpn_rom[(mrd << 3) + AC_WI_FLASH], S_FG_9) end
            S_FG_8: `AC_SETPSP(ac_fg_pl, 32'd1, ac_fg_f + mrd - AC_S_CHAIN1, S_FG_9)
            S_FG_9: begin ac_bsl_actor <= ac_fg_mo; `CALL(S_BSL, S_FG_10) end
            S_FG_10: if (ac_fg_k == 0 || ac_fg_k == 3) `MRD(ac_fg_pl + P_REFIRE, S_FG_11) else begin ac_fg_i <= 0; st <= S_FG_12; end
            S_FG_11: begin ac_gs_mo <= ac_fg_mo; ac_gs_acc <= (mrd == 0); `CALL(S_GS, S_FG_X) end
            S_FG_12: if (ac_fg_i == ((ac_fg_k == 1) ? 32'd7 : 32'd20)) st <= S_FG_X;
                     else begin ac_fg_i <= ac_fg_i + 1;
                         if (ac_fg_k == 1) begin ac_gs_mo <= ac_fg_mo; ac_gs_acc <= 0; `CALL(S_GS, S_FG_12) end
                         else st <= S_FG_13; end
            S_FG_13: begin `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, 32'd3, S_FG_14) end                  // super shotgun pellet
            S_FG_14: begin ac_fg_dmg <= (div_r + 1) * 5; `MRD(ac_fg_mo + MO_ANGLE, S_FG_15) end
            S_FG_15: begin ac_fg_ang <= mrd; `P_RANDOM_STEP; ac_fg_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_FG_16; end
            S_FG_16: begin `P_RANDOM_STEP; ac_fg_ang <= ac_fg_ang + ((ac_fg_r - {24'd0, `P_RANDOM_NEXT}) << 19); st <= S_FG_17; end
            S_FG_17: begin `P_RANDOM_STEP; ac_fg_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_FG_18; end
            S_FG_18: begin `P_RANDOM_STEP; ac_fg_sl <= bulletslope + ((ac_fg_r - {24'd0, `P_RANDOM_NEXT}) << 5); st <= S_FG_19; end
            S_FG_19: begin P_LineAttack_t1 <= ac_fg_mo; P_LineAttack_angle <= ac_fg_ang; P_LineAttack_distance <= 32'h08000000;
                P_LineAttack_slope <= ac_fg_sl; P_LineAttack_damage <= ac_fg_dmg; `CALL(S_P_LINEATTACK, S_FG_12) end
            S_FG_X: `POPF(S_FG_R)
            S_FG_R: begin {ac_fg_pl, ac_fg_pos, ac_fg_k, ac_fg_mo, ac_fg_i} <= `FRAME >> 320; st <= `FRAME_RET; end

// ---- A_Punch (ch 07 §3.4) and A_Saw (§3.5): k = 0 punch, 1 saw ----
            S_PU: begin `PUSHF({ac_pu_pl, ac_pu_mo, ac_pu_k, ac_pu_ang, ac_pu_dmg, 320'd0});
                ac_pu_pl <= ac_pu_player; ac_pu_mo <= ac_pu_pmo; ac_pu_k <= ac_pu_kind;
                `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, 32'd10, S_PU_1) end
            S_PU_1: begin ac_pu_dmg <= (div_r + 1) << 1; if (ac_pu_k == 0) `MRD(ac_pu_pl + P_POWERS + AC_PW_STRENGTH, S_PU_2) else `MRD(ac_pu_mo + MO_ANGLE, S_PU_3) end
            S_PU_2: begin if (mrd != 0) ac_pu_dmg <= ac_pu_dmg * 10; `MRD(ac_pu_mo + MO_ANGLE, S_PU_3) end
            S_PU_3: begin ac_pu_ang <= mrd; `P_RANDOM_STEP; ac_pu_r <= {24'd0, `P_RANDOM_NEXT}; st <= S_PU_4; end
            S_PU_4: begin `P_RANDOM_STEP; ac_pu_ang <= ac_pu_ang + ((ac_pu_r - {24'd0, `P_RANDOM_NEXT}) << 18); st <= S_PU_5; end
            S_PU_5: `AC_AIM(ac_pu_mo, ac_pu_ang, (ac_pu_k == 0) ? 32'h00400000 : 32'h00400001, S_PU_6)
            S_PU_6: begin P_LineAttack_t1 <= ac_pu_mo; P_LineAttack_angle <= ac_pu_ang; P_LineAttack_distance <= (ac_pu_k == 0) ? 32'h00400000 : 32'h00400001;
                P_LineAttack_slope <= rv0; P_LineAttack_damage <= ac_pu_dmg; `CALL(S_P_LINEATTACK, S_PU_7) end
            S_PU_7: if (ac_pu_k == 0) begin if (linetarget == 0) st <= S_PU_X; else `AC_SND(ac_pu_mo, SFX_PUNCH, S_PU_8) end
                    else if (linetarget == 0) `AC_SND(ac_pu_mo, SFX_SAWFUL, S_PU_X)
                    else `AC_SND(ac_pu_mo, SFX_SAWHIT, S_PU_8)
            S_PU_8: `MRD(ac_pu_mo + MO_X, S_PU_9)
            S_PU_9: begin pa_x1 <= mrd; `MRD(ac_pu_mo + MO_Y, S_PU_10) end
            S_PU_10: begin pa_y1 <= mrd; `MRD(linetarget + MO_X, S_PU_11) end
            S_PU_11: begin pa_x2 <= mrd; `MRD(linetarget + MO_Y, S_PU_12) end
            S_PU_12: begin pa_y2 <= mrd; `CALL(S_PTOA, S_PU_13) end
            S_PU_13: if (ac_pu_k == 0) `MWR(ac_pu_mo + MO_ANGLE, rv0, S_PU_X)
                     else begin ac_pu_ang <= rv0; `MRD(ac_pu_mo + MO_ANGLE, S_PU_14) end
            S_PU_14: `MWR(ac_pu_mo + MO_ANGLE, acf_saw(ac_pu_ang, mrd), S_PU_15)
            S_PU_15: `MRD(ac_pu_mo + MO_FLAGS, S_PU_16)
            S_PU_16: `MWR(ac_pu_mo + MO_FLAGS, mrd | MF_JUST_ATTACKED, S_PU_X)
            S_PU_X: `POPF(S_PU_R)
            S_PU_R: begin {ac_pu_pl, ac_pu_mo, ac_pu_k, ac_pu_ang, ac_pu_dmg} <= `FRAME >> 320; st <= `FRAME_RET; end

// ---- A_FireMissile (k=0), A_FireBFG (k=1), A_FirePlasma (k=2) (ch 07 §3.6) ----
            S_FMS: begin `PUSHF({ac_fms_pl, ac_fms_k, 416'd0}); ac_fms_pl <= ac_fms_player; ac_fms_k <= ac_fms_kind;
                `MRD(ac_fms_player + P_READYWEAPON, S_FMS_1) end
            S_FMS_1: begin ac_fms_ad <= ac_fms_pl + P_AMMO + wpn_rom[(mrd << 3) + AC_WI_AMMO]; `MRD(ac_fms_pl + P_AMMO + wpn_rom[(mrd << 3) + AC_WI_AMMO], S_FMS_2) end
            S_FMS_2: `MWR(ac_fms_ad, mrd - ((ac_fms_k == 1) ? 32'd40 : 32'd1), S_FMS_3)
            S_FMS_3: if (ac_fms_k == 2) `MRD(ac_fms_pl + P_READYWEAPON, S_FMS_4) else st <= S_FMS_6;
            S_FMS_4: begin `P_RANDOM_STEP; `AC_SETPSP(ac_fms_pl, 32'd1, wpn_rom[(mrd << 3) + AC_WI_FLASH] + {31'd0, `P_RANDOM_NEXT[0]}, S_FMS_6) end
            S_FMS_6: `MRD(ac_fms_pl + P_MO, S_FMS_7)
            S_FMS_7: begin P_SpawnPlayerMissile_source <= mrd;
                P_SpawnPlayerMissile_type <= (ac_fms_k == 0) ? MT_ROCKET : (ac_fms_k == 1) ? MT_BFG_SHOT : MT_PLASMA_SHOT;
                `CALL(S_P_SPAWNPLAYERMISSILE, S_FMS_X) end
            S_FMS_X: `POPF(S_FMS_R)
            S_FMS_R: begin {ac_fms_pl, ac_fms_k} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- A_BFGSpray(mo) (ch 07 §3.7) -- exported ----
            S_A_BFGSPRAY: begin `PUSHF({ac_bfg_mo, ac_bfg_src, ac_bfg_i, ac_bfg_lt, 352'd0}); ac_bfg_mo <= A_BFGSpray_mo; `MRD(A_BFGSpray_mo + MO_TARGET, S_BFG_1) end
            S_BFG_1: begin ac_bfg_src <= mrd; ac_bfg_i <= 0; st <= S_BFG_2; end
            S_BFG_2: if (ac_bfg_i == 40) st <= S_BFG_X; else `MRD(ac_bfg_mo + MO_ANGLE, S_BFG_3)
            S_BFG_3: `AC_AIM(ac_bfg_src, mrd - 32'h20000000 + ac_bfg_i * 32'd26843545, 32'h04000000, S_BFG_4)   // 1
            S_BFG_4: if (linetarget == 0) begin ac_bfg_i <= ac_bfg_i + 1; st <= S_BFG_2; end                       // 2
                     else begin ac_bfg_lt <= linetarget; `MRD(linetarget + MO_X, S_BFG_5) end
            S_BFG_5: begin ac_bfg_x <= mrd; `MRD(ac_bfg_lt + MO_Y, S_BFG_6) end
            S_BFG_6: begin ac_bfg_y <= mrd; `MRD(ac_bfg_lt + MO_Z, S_BFG_7) end
            S_BFG_7: begin ac_bfg_z <= mrd; `MRD(ac_bfg_lt + MO_HEIGHT, S_BFG_8) end
            S_BFG_8: begin P_SpawnMobj_x <= ac_bfg_x; P_SpawnMobj_y <= ac_bfg_y; P_SpawnMobj_z <= ac_bfg_z + ($signed(mrd) >>> 2);
                P_SpawnMobj_type <= MT_BFG_HIT; `CALL(S_P_SPAWNMOBJ, S_BFG_9) end                                     // 3
            S_BFG_9: begin ac_bfg_dmg <= 0; ac_bfg_j <= 0; st <= S_BFG_10; end                                      // 4
            S_BFG_10: if (ac_bfg_j == 15) begin P_DamageMobj_target <= ac_bfg_lt; P_DamageMobj_inflictor <= ac_bfg_src;
                          P_DamageMobj_source <= ac_bfg_src; P_DamageMobj_damage <= ac_bfg_dmg; `CALL(S_P_DAMAGEMOBJ, S_BFG_11) end   // 5
                      else begin `P_RANDOM_STEP; ac_bfg_dmg <= ac_bfg_dmg + {29'd0, `P_RANDOM_NEXT[2:0]} + 1; ac_bfg_j <= ac_bfg_j + 1; end
            S_BFG_11: begin ac_bfg_i <= ac_bfg_i + 1; st <= S_BFG_2; end
            S_BFG_X: `POPF(S_BFG_R)
            S_BFG_R: begin {ac_bfg_mo, ac_bfg_src, ac_bfg_i, ac_bfg_lt} <= `FRAME >> 352; st <= `FRAME_RET; end

// =====================================================================================
// P_CallPspAction(action, player, position) (07 §10) -- exported dispatcher (mo read first, as the C)
// =====================================================================================
            S_P_CALLPSPACTION: `MRD(P_CallPspAction_player + P_MO, S_CPA_1)
            S_CPA_1: case (P_CallPspAction_action)
                ACT_WEAPON_READY:        begin ac_wr_player <= P_CallPspAction_player; ac_wr_position <= P_CallPspAction_position; st <= S_WR; end
                ACT_RAISE_WEAPON:        begin ac_lw_pl <= P_CallPspAction_player; ac_lw_pos <= P_CallPspAction_position; st <= S_RA; end
                ACT_LOWER_WEAPON:        begin ac_lw_pl <= P_CallPspAction_player; ac_lw_pos <= P_CallPspAction_position; st <= S_LW; end
                ACT_REFIRE:              begin ac_rf_player <= P_CallPspAction_player; ac_rf_mo <= mrd; ac_rf_snd <= 0; st <= S_RF; end
                ACT_CHECK_RELOAD:        begin P_CheckAmmo_player <= P_CallPspAction_player; st <= S_P_CHECKAMMO; end
                ACT_GUN_FLASH:           begin ac_gf_player <= P_CallPspAction_player; st <= S_GF; end
                ACT_LIGHT_OFF:           `MWR(P_CallPspAction_player + P_EXTRALIGHT, 32'd0, call_ret)
                ACT_LIGHT_1:             `MWR(P_CallPspAction_player + P_EXTRALIGHT, 32'd1, call_ret)
                ACT_LIGHT_2:             `MWR(P_CallPspAction_player + P_EXTRALIGHT, 32'd2, call_ret)
                ACT_PUNCH:               begin ac_pu_player <= P_CallPspAction_player; ac_pu_pmo <= mrd; ac_pu_kind <= 0; st <= S_PU; end
                ACT_SAW:                 begin ac_pu_player <= P_CallPspAction_player; ac_pu_pmo <= mrd; ac_pu_kind <= 1; st <= S_PU; end
                ACT_FIRE_PISTOL:         begin ac_fg_player <= P_CallPspAction_player; ac_fg_position <= P_CallPspAction_position; ac_fg_pmo <= mrd; ac_fg_kind <= 0; st <= S_FG; end
                ACT_FIRE_SHOTGUN:        begin ac_fg_player <= P_CallPspAction_player; ac_fg_position <= P_CallPspAction_position; ac_fg_pmo <= mrd; ac_fg_kind <= 1; st <= S_FG; end
                ACT_FIRE_SUPER_SHOTGUN:  begin ac_fg_player <= P_CallPspAction_player; ac_fg_position <= P_CallPspAction_position; ac_fg_pmo <= mrd; ac_fg_kind <= 2; st <= S_FG; end
                ACT_FIRE_CHAINGUN:       begin ac_fg_player <= P_CallPspAction_player; ac_fg_position <= P_CallPspAction_position; ac_fg_pmo <= mrd; ac_fg_kind <= 3; st <= S_FG; end
                ACT_OPEN_SUPER_SHOTGUN:  begin S_StartSound_origin <= mrd; S_StartSound_sfx <= SFX_DBOPN; st <= S_S_STARTSOUND; end
                ACT_LOAD_SUPER_SHOTGUN:  begin S_StartSound_origin <= mrd; S_StartSound_sfx <= SFX_DBLOAD; st <= S_S_STARTSOUND; end
                ACT_CLOSE_SUPER_SHOTGUN: begin ac_rf_player <= P_CallPspAction_player; ac_rf_mo <= mrd; ac_rf_snd <= SFX_DBCLS; st <= S_RF; end
                ACT_FIRE_ROCKET:         begin ac_fms_player <= P_CallPspAction_player; ac_fms_kind <= 0; st <= S_FMS; end
                ACT_FIRE_PLASMA:         begin ac_fms_player <= P_CallPspAction_player; ac_fms_kind <= 2; st <= S_FMS; end
                ACT_BFG_CHARGE_SOUND:    begin S_StartSound_origin <= mrd; S_StartSound_sfx <= SFX_BFG; st <= S_S_STARTSOUND; end
                ACT_FIRE_BFG:            begin ac_fms_player <= P_CallPspAction_player; ac_fms_kind <= 1; st <= S_FMS; end
                default:                 `RET_LEAF;      // object actions: nothing (15 §3)
            endcase

// =====================================================================================
// P_GiveAmmo(player, ammo, num) (ch 07 §4.1) -> rv0 -- exported, leaf
// =====================================================================================
            S_P_GIVEAMMO: if (P_GiveAmmo_ammo == AC_AM_NOAMMO) begin rv0 <= 0; `RET_LEAF; end
                else if ($signed(P_GiveAmmo_ammo) < 0 || $signed(P_GiveAmmo_ammo) > 4) begin err_code <= 8'hA2; st <= S_HALT; end   // bad type
                else `MRD(P_GiveAmmo_player + P_AMMO + P_GiveAmmo_ammo, S_GA2_1)
            S_GA2_1: begin ac_gam_cur <= mrd; `MRD(P_GiveAmmo_player + P_MAXAMMO + P_GiveAmmo_ammo, S_GA2_2) end
            S_GA2_2: if (ac_gam_cur == mrd) begin rv0 <= 0; `RET_LEAF; end
                     else begin ac_gam_n <= acf_ammonum(P_GiveAmmo_num, P_GiveAmmo_ammo, gameskill); st <= S_GA2_3; end
            S_GA2_3: `MWR(P_GiveAmmo_player + P_AMMO + P_GiveAmmo_ammo, ac_gam_cur + ac_gam_n, S_GA2_4)            // 3
            S_GA2_4: `MRD(P_GiveAmmo_player + P_MAXAMMO + P_GiveAmmo_ammo, S_GA2_5)
            S_GA2_5: if ($signed(ac_gam_cur + ac_gam_n) > $signed(mrd)) `MWR(P_GiveAmmo_player + P_AMMO + P_GiveAmmo_ammo, mrd, S_GA2_6)
                     else st <= S_GA2_6;
            S_GA2_6: if (ac_gam_cur != 0) st <= S_GA2_R1; else `MRD(P_GiveAmmo_player + P_READYWEAPON, S_GA2_7)   // 4
            S_GA2_7: case (P_GiveAmmo_ammo)
                    AC_AM_CLIP:  if (mrd == AC_WP_FIST) `MRD(P_GiveAmmo_player + P_WEAPONOWNED + AC_WP_CHAINGUN, S_GA2_8) else st <= S_GA2_R1;
                    AC_AM_SHELL: if (mrd == AC_WP_FIST || mrd == AC_WP_PISTOL) `MRD(P_GiveAmmo_player + P_WEAPONOWNED + AC_WP_SHOTGUN, S_GA2_9) else st <= S_GA2_R1;
                    AC_AM_CELL:  if (mrd == AC_WP_FIST || mrd == AC_WP_PISTOL) `MRD(P_GiveAmmo_player + P_WEAPONOWNED + AC_WP_PLASMA, S_GA2_10) else st <= S_GA2_R1;
                    AC_AM_MISL:  if (mrd == AC_WP_FIST) `MRD(P_GiveAmmo_player + P_WEAPONOWNED + AC_WP_MISSILE, S_GA2_11) else st <= S_GA2_R1;
                    default: st <= S_GA2_R1;
                endcase
            S_GA2_8: `MWR(P_GiveAmmo_player + P_PENDINGWEAPON, (mrd != 0) ? AC_WP_CHAINGUN : AC_WP_PISTOL, S_GA2_R1)
            S_GA2_9: if (mrd != 0) `MWR(P_GiveAmmo_player + P_PENDINGWEAPON, AC_WP_SHOTGUN, S_GA2_R1) else st <= S_GA2_R1;
            S_GA2_10: if (mrd != 0) `MWR(P_GiveAmmo_player + P_PENDINGWEAPON, AC_WP_PLASMA, S_GA2_R1) else st <= S_GA2_R1;
            S_GA2_11: if (mrd != 0) `MWR(P_GiveAmmo_player + P_PENDINGWEAPON, AC_WP_MISSILE, S_GA2_R1) else st <= S_GA2_R1;
            S_GA2_R1: begin rv0 <= 1; `RET_LEAF; end

// ---- P_GiveWeapon(player, weapon, dropped) (ch 07 §4.2) -> rv0; call_ret kept in ac_gw_ret ----
            S_GW: begin ac_gw_ret <= call_ret; ac_gw_am <= wpn_rom[(ac_gw_w << 3) + AC_WI_AMMO];
                if (netgame != 0 && deathmatch != 2 && ac_gw_dropped == 0) `MRD(ac_gw_pl + P_WEAPONOWNED + ac_gw_w, S_GW_N1)
                else st <= S_GW_1; end
            S_GW_N1: if (mrd != 0) begin rv0 <= 0; st <= ac_gw_ret; end else `MRD(ac_gw_pl + P_BONUSCOUNT, S_GW_N2)
            S_GW_N2: `MWR(ac_gw_pl + P_BONUSCOUNT, mrd + 6, S_GW_N3)
            S_GW_N3: `MWR(ac_gw_pl + P_WEAPONOWNED + ac_gw_w, 32'd1, S_GW_N4)
            S_GW_N4: begin P_GiveAmmo_player <= ac_gw_pl; P_GiveAmmo_ammo <= ac_gw_am; P_GiveAmmo_num <= (deathmatch != 0) ? 32'd5 : 32'd2;
                `CALL(S_P_GIVEAMMO, S_GW_N5) end
            S_GW_N5: `MWR(ac_gw_pl + P_PENDINGWEAPON, ac_gw_w, S_GW_N6)
            S_GW_N6: if (ac_gw_pl == PLAYERS_BASE + (consoleplayer << 7)) `AC_SND(32'd0, SFX_WPNUP, S_GW_N7) else st <= S_GW_N7;
            S_GW_N7: begin rv0 <= 0; st <= ac_gw_ret; end                                                   // always refused
            S_GW_1: if (ac_gw_am != AC_AM_NOAMMO) begin P_GiveAmmo_player <= ac_gw_pl; P_GiveAmmo_ammo <= ac_gw_am;
                        P_GiveAmmo_num <= (ac_gw_dropped != 0) ? 32'd1 : 32'd2; `CALL(S_P_GIVEAMMO, S_GW_2) end
                    else begin ac_gw_ga <= 0; st <= S_GW_3; end
            S_GW_2: begin ac_gw_ga <= rv0; st <= S_GW_3; end
            S_GW_3: `MRD(ac_gw_pl + P_WEAPONOWNED + ac_gw_w, S_GW_4)
            S_GW_4: if (mrd != 0) begin rv0 <= (ac_gw_ga != 0) ? 32'd1 : 32'd0; st <= ac_gw_ret; end
                    else `MWR(ac_gw_pl + P_WEAPONOWNED + ac_gw_w, 32'd1, S_GW_5)
            S_GW_5: `MWR(ac_gw_pl + P_PENDINGWEAPON, ac_gw_w, S_GW_6)
            S_GW_6: begin rv0 <= 1; st <= ac_gw_ret; end

// ---- P_GiveBody(player, num) (ch 07 §4.3) -> rv0 -- exported, leaf ----
            S_P_GIVEBODY: `MRD(P_GiveBody_player + P_HEALTH, S_GB_1)
            S_GB_1: if ($signed(mrd) >= 100) begin rv0 <= 0; `RET_LEAF; end
                    else begin ac_gb_h <= acf_smin(mrd + P_GiveBody_num, 32'd100); `MWR(P_GiveBody_player + P_HEALTH, acf_smin(mrd + P_GiveBody_num, 32'd100), S_GB_2) end
            S_GB_2: `MRD(P_GiveBody_player + P_MO, S_GB_3)
            S_GB_3: `MWR(mrd + MO_HEALTH, ac_gb_h, S_GB_4)
            S_GB_4: begin rv0 <= 1; `RET_LEAF; end
// ---- P_GiveArmor(player, armortype) -> rv0, leaf ----
            S_GAR: `MRD(ac_gar_pl + P_ARMOR, S_GAR_1)
            S_GAR_1: if ($signed(mrd) >= $signed(ac_gar_type * 100)) begin rv0 <= 0; `RET_LEAF; end
                     else `MWR(ac_gar_pl + P_ARMORTYPE, ac_gar_type, S_GAR_2)
            S_GAR_2: `MWR(ac_gar_pl + P_ARMOR, ac_gar_type * 100, S_GAR_3)
            S_GAR_3: begin rv0 <= 1; `RET_LEAF; end
// ---- P_GiveCard(player, card), leaf: the flash is SET to 6 ----
            S_GCD: `MRD(ac_gcd_pl + P_CARDS + ac_gcd_card, S_GCD_1)
            S_GCD_1: if (mrd != 0) `RET_LEAF; else `MWR(ac_gcd_pl + P_BONUSCOUNT, 32'd6, S_GCD_2)
            S_GCD_2: `MWR(ac_gcd_pl + P_CARDS + ac_gcd_card, 32'd1, call_ret)
// ---- P_GivePower(player, power) -> rv0 -- exported; call_ret kept in ac_gp_ret around P_GiveBody ----
            S_P_GIVEPOWER: case (P_GivePower_power)
                    AC_PW_INVULNERABILITY: `MWR(P_GivePower_player + P_POWERS + AC_PW_INVULNERABILITY, 32'd1050, S_GP_R1)
                    AC_PW_INVISIBILITY:    `MWR(P_GivePower_player + P_POWERS + AC_PW_INVISIBILITY, 32'd2100, S_GP_I1)
                    AC_PW_INFRARED:        `MWR(P_GivePower_player + P_POWERS + AC_PW_INFRARED, 32'd4200, S_GP_R1)
                    AC_PW_IRONFEET:        `MWR(P_GivePower_player + P_POWERS + AC_PW_IRONFEET, 32'd2100, S_GP_R1)
                    AC_PW_STRENGTH: begin ac_gp_ret <= call_ret; P_GiveBody_player <= P_GivePower_player; P_GiveBody_num <= 100;
                                          `CALL(S_P_GIVEBODY, S_GP_S1) end
                    default:               `MRD(P_GivePower_player + P_POWERS + P_GivePower_power, S_GP_M1)
                endcase
            S_GP_I1: `MRD(P_GivePower_player + P_MO, S_GP_I2)
            S_GP_I2: begin ac_gp_mo <= mrd; `MRD(mrd + MO_FLAGS, S_GP_I3) end
            S_GP_I3: `MWR(ac_gp_mo + MO_FLAGS, mrd | MF_SHADOWED, S_GP_R1)
            S_GP_S1: begin call_ret <= ac_gp_ret; `MWR(P_GivePower_player + P_POWERS + AC_PW_STRENGTH, 32'd1, S_GP_R1) end
            S_GP_M1: if (mrd != 0) begin rv0 <= 0; `RET_LEAF; end
                     else `MWR(P_GivePower_player + P_POWERS + P_GivePower_power, 32'd1, S_GP_R1)
            S_GP_R1: begin rv0 <= 1; `RET_LEAF; end

// =====================================================================================
// P_TouchSpecialThing(special, toucher) (ch 07 §5) -- exported
// =====================================================================================
            S_P_TOUCHSPECIALTHING: begin `PUSHF({ac_ts2_sp, ac_ts2_tch, ac_ts2_pl, ac_ts2_pmo, ac_ts2_snd, ac_ts2_dr, 288'd0});
                ac_ts2_sp <= P_TouchSpecialThing_special; ac_ts2_tch <= P_TouchSpecialThing_toucher; ac_ts2_snd <= SFX_ITEMUP;
                `MRD(P_TouchSpecialThing_special + MO_Z, S_TT_1) end
            S_TT_1: begin ac_ts2_t0 <= mrd; `MRD(ac_ts2_tch + MO_Z, S_TT_2) end
            S_TT_2: begin ac_ts2_t0 <= ac_ts2_t0 - mrd; `MRD(ac_ts2_tch + MO_HEIGHT, S_TT_3) end
            S_TT_3: if ($signed(ac_ts2_t0) > $signed(mrd) || $signed(ac_ts2_t0) < $signed(32'hFFF80000)) st <= S_TT_X;     // 1
                    else `MRD(ac_ts2_tch + MO_PLAYER, S_TT_4)
            S_TT_4: begin ac_ts2_pl <= mrd; `MRD(ac_ts2_tch + MO_HEALTH, S_TT_5) end
            S_TT_5: if ($signed(mrd) <= 0 || ac_ts2_pl == 0) st <= S_TT_X; else `MRD(ac_ts2_sp + MO_FLAGS, S_TT_6)     // 2
            S_TT_6: begin ac_ts2_dr <= ((mrd & MF_DROPPED) != 0) ? 32'd1 : 32'd0; `MRD(ac_ts2_pl + P_MO, S_TT_7) end
            S_TT_7: begin ac_ts2_pmo <= mrd; `MRD(ac_ts2_sp + MO_SPRITE, S_TT_8) end
            S_TT_8: case (mrd)                                                                            // 3, 4
                AC_SPR_ARM1: begin ac_gar_pl <= ac_ts2_pl; ac_gar_type <= 1; ac_ts2_txt <= TXT_PICKUP_GREEN_ARMOR; `CALL(S_GAR, S_TT_GAVE) end
                AC_SPR_ARM2: begin ac_gar_pl <= ac_ts2_pl; ac_gar_type <= 2; ac_ts2_txt <= TXT_PICKUP_BLUE_ARMOR; `CALL(S_GAR, S_TT_GAVE) end
                AC_SPR_BON1: begin ac_ts2_txt <= TXT_PICKUP_HEALTH_BONUS; ac_ts2_k <= 1; `MRD(ac_ts2_pl + P_HEALTH, S_TT_H1) end
                AC_SPR_SOUL: begin ac_ts2_txt <= TXT_PICKUP_SOULSPHERE; ac_ts2_snd <= SFX_GETPOW; ac_ts2_k <= 100; `MRD(ac_ts2_pl + P_HEALTH, S_TT_H1) end
                AC_SPR_BON2: `MRD(ac_ts2_pl + P_ARMOR, S_TT_A1)
                AC_SPR_MEGA: if (is_doom2 == 0) st <= S_TT_X; else `MWR(ac_ts2_pl + P_HEALTH, 32'd200, S_TT_M1)
                AC_SPR_BKEY: begin ac_ts2_k <= AC_IT_BLUECARD;    ac_ts2_txt <= TXT_PICKUP_BLUE_KEYCARD;    `MRD(ac_ts2_pl + P_CARDS + AC_IT_BLUECARD, S_TT_K1) end
                AC_SPR_YKEY: begin ac_ts2_k <= AC_IT_YELLOWCARD;  ac_ts2_txt <= TXT_PICKUP_YELLOW_KEYCARD;  `MRD(ac_ts2_pl + P_CARDS + AC_IT_YELLOWCARD, S_TT_K1) end
                AC_SPR_RKEY: begin ac_ts2_k <= AC_IT_REDCARD;     ac_ts2_txt <= TXT_PICKUP_RED_KEYCARD;     `MRD(ac_ts2_pl + P_CARDS + AC_IT_REDCARD, S_TT_K1) end
                AC_SPR_BSKU: begin ac_ts2_k <= AC_IT_BLUESKULL;   ac_ts2_txt <= TXT_PICKUP_BLUE_SKULL_KEY;  `MRD(ac_ts2_pl + P_CARDS + AC_IT_BLUESKULL, S_TT_K1) end
                AC_SPR_YSKU: begin ac_ts2_k <= AC_IT_YELLOWSKULL; ac_ts2_txt <= TXT_PICKUP_YELLOW_SKULL_KEY; `MRD(ac_ts2_pl + P_CARDS + AC_IT_YELLOWSKULL, S_TT_K1) end
                AC_SPR_RSKU: begin ac_ts2_k <= AC_IT_REDSKULL;    ac_ts2_txt <= TXT_PICKUP_RED_SKULL_KEY;   `MRD(ac_ts2_pl + P_CARDS + AC_IT_REDSKULL, S_TT_K1) end
                AC_SPR_STIM: begin ac_ts2_txt <= TXT_PICKUP_STIMPACK; P_GiveBody_player <= ac_ts2_pl; P_GiveBody_num <= 10; `CALL(S_P_GIVEBODY, S_TT_GAVE) end
                AC_SPR_MEDI: begin P_GiveBody_player <= ac_ts2_pl; P_GiveBody_num <= 25; `CALL(S_P_GIVEBODY, S_TT_MD1) end
                AC_SPR_PINV: begin ac_ts2_txt <= TXT_PICKUP_INVULNERABILITY; ac_ts2_snd <= SFX_GETPOW; `AC_POWER(ac_ts2_pl, AC_PW_INVULNERABILITY, S_TT_GAVE) end
                AC_SPR_PSTR: begin ac_ts2_snd <= SFX_GETPOW; `AC_POWER(ac_ts2_pl, AC_PW_STRENGTH, S_TT_ST1) end
                AC_SPR_PINS: begin ac_ts2_txt <= TXT_PICKUP_PARTIAL_INVISIBILITY; ac_ts2_snd <= SFX_GETPOW; `AC_POWER(ac_ts2_pl, AC_PW_INVISIBILITY, S_TT_GAVE) end
                AC_SPR_SUIT: begin ac_ts2_txt <= TXT_PICKUP_RADIATION_SUIT; ac_ts2_snd <= SFX_GETPOW; `AC_POWER(ac_ts2_pl, AC_PW_IRONFEET, S_TT_GAVE) end
                AC_SPR_PMAP: begin ac_ts2_txt <= TXT_PICKUP_COMPUTER_MAP; ac_ts2_snd <= SFX_GETPOW; `AC_POWER(ac_ts2_pl, AC_PW_ALLMAP, S_TT_GAVE) end
                AC_SPR_PVIS: begin ac_ts2_txt <= TXT_PICKUP_LIGHT_VISOR; ac_ts2_snd <= SFX_GETPOW; `AC_POWER(ac_ts2_pl, AC_PW_INFRARED, S_TT_GAVE) end
                AC_SPR_CLIP: begin ac_ts2_txt <= TXT_PICKUP_CLIP; `AC_AMMO(ac_ts2_pl, AC_AM_CLIP, (ac_ts2_dr != 0) ? 32'd0 : 32'd1, S_TT_GAVE) end
                AC_SPR_AMMO: begin ac_ts2_txt <= TXT_PICKUP_BOX_OF_BULLETS; `AC_AMMO(ac_ts2_pl, AC_AM_CLIP, 32'd5, S_TT_GAVE) end
                AC_SPR_ROCK: begin ac_ts2_txt <= TXT_PICKUP_ROCKET; `AC_AMMO(ac_ts2_pl, AC_AM_MISL, 32'd1, S_TT_GAVE) end
                AC_SPR_BROK: begin ac_ts2_txt <= TXT_PICKUP_BOX_OF_ROCKETS; `AC_AMMO(ac_ts2_pl, AC_AM_MISL, 32'd5, S_TT_GAVE) end
                AC_SPR_CELL: begin ac_ts2_txt <= TXT_PICKUP_ENERGY_CELL; `AC_AMMO(ac_ts2_pl, AC_AM_CELL, 32'd1, S_TT_GAVE) end
                AC_SPR_CELP: begin ac_ts2_txt <= TXT_PICKUP_CELL_PACK; `AC_AMMO(ac_ts2_pl, AC_AM_CELL, 32'd5, S_TT_GAVE) end
                AC_SPR_SHEL: begin ac_ts2_txt <= TXT_PICKUP_SHELLS; `AC_AMMO(ac_ts2_pl, AC_AM_SHELL, 32'd1, S_TT_GAVE) end
                AC_SPR_SBOX: begin ac_ts2_txt <= TXT_PICKUP_BOX_OF_SHELLS; `AC_AMMO(ac_ts2_pl, AC_AM_SHELL, 32'd5, S_TT_GAVE) end
                AC_SPR_BPAK: `MRD(ac_ts2_pl + P_BACKPACK, S_TT_B1)
                AC_SPR_BFUG: begin ac_ts2_txt <= TXT_PICKUP_BFG; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_BFG, 32'd0, S_TT_GAVE) end
                AC_SPR_MGUN: begin ac_ts2_txt <= TXT_PICKUP_CHAINGUN; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_CHAINGUN, ac_ts2_dr, S_TT_GAVE) end
                AC_SPR_CSAW: begin ac_ts2_txt <= TXT_PICKUP_CHAINSAW; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_CHAINSAW, 32'd0, S_TT_GAVE) end
                AC_SPR_LAUN: begin ac_ts2_txt <= TXT_PICKUP_ROCKET_LAUNCHER; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_MISSILE, 32'd0, S_TT_GAVE) end
                AC_SPR_PLAS: begin ac_ts2_txt <= TXT_PICKUP_PLASMA_RIFLE; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_PLASMA, 32'd0, S_TT_GAVE) end
                AC_SPR_SHOT: begin ac_ts2_txt <= TXT_PICKUP_SHOTGUN; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_SHOTGUN, ac_ts2_dr, S_TT_GAVE) end
                AC_SPR_SGN2: begin ac_ts2_txt <= TXT_PICKUP_SUPER_SHOTGUN; ac_ts2_snd <= SFX_WPNUP; `AC_WEAPON(ac_ts2_pl, AC_WP_SUPERSHOTGUN, ac_ts2_dr, S_TT_GAVE) end
                default: begin err_code <= 8'hA3; st <= S_HALT; end                                        // unknown gettable thing
            endcase
            S_TT_GAVE: if (rv0 == 0) st <= S_TT_X; else st <= S_TT_MSG;
            S_TT_MSG: begin P_SetMessage_player <= ac_ts2_pl; P_SetMessage_txt <= ac_ts2_txt; `CALL(S_P_SETMESSAGE, S_TT_FIN) end
            // health bonus (+1) / soulsphere (+100), max 200, never refused
            S_TT_H1: begin ac_ts2_t0 <= acf_smin(mrd + ac_ts2_k, 32'd200); `MWR(ac_ts2_pl + P_HEALTH, acf_smin(mrd + ac_ts2_k, 32'd200), S_TT_H2) end
            S_TT_H2: `MWR(ac_ts2_pmo + MO_HEALTH, ac_ts2_t0, S_TT_MSG)
            // armor bonus
            S_TT_A1: `MWR(ac_ts2_pl + P_ARMOR, acf_smin(mrd + 1, 32'd200), S_TT_A2)
            S_TT_A2: `MRD(ac_ts2_pl + P_ARMORTYPE, S_TT_A3)
            S_TT_A3: begin ac_ts2_txt <= TXT_PICKUP_ARMOR_BONUS; if (mrd == 0) `MWR(ac_ts2_pl + P_ARMORTYPE, 32'd1, S_TT_MSG) else st <= S_TT_MSG; end
            // megasphere
            S_TT_M1: `MWR(ac_ts2_pmo + MO_HEALTH, 32'd200, S_TT_M2)
            S_TT_M2: begin ac_gar_pl <= ac_ts2_pl; ac_gar_type <= 2; `CALL(S_GAR, S_TT_M3) end
            S_TT_M3: begin ac_ts2_txt <= TXT_PICKUP_MEGASPHERE; ac_ts2_snd <= SFX_GETPOW; st <= S_TT_MSG; end
            // keys: message only if new, then the card; network game: that is all
            S_TT_K1: if (mrd == 0) begin P_SetMessage_player <= ac_ts2_pl; P_SetMessage_txt <= ac_ts2_txt; `CALL(S_P_SETMESSAGE, S_TT_K2) end
                     else st <= S_TT_K2;
            S_TT_K2: begin ac_gcd_pl <= ac_ts2_pl; ac_gcd_card <= ac_ts2_k; `CALL(S_GCD, S_TT_K3) end
            S_TT_K3: st <= (netgame != 0) ? S_TT_X : S_TT_FIN;
            // medikit: health checked AFTER healing (kept mistake)
            S_TT_MD1: if (rv0 == 0) st <= S_TT_X; else `MRD(ac_ts2_pl + P_HEALTH, S_TT_MD2)
            S_TT_MD2: begin ac_ts2_txt <= ($signed(mrd) < 25) ? TXT_PICKUP_MEDIKIT_WHEN_BADLY_HURT : TXT_PICKUP_MEDIKIT; st <= S_TT_MSG; end
            // berserk
            S_TT_ST1: if (rv0 == 0) st <= S_TT_X;
                      else begin P_SetMessage_player <= ac_ts2_pl; P_SetMessage_txt <= TXT_PICKUP_BERSERK_PACK; `CALL(S_P_SETMESSAGE, S_TT_ST2) end
            S_TT_ST2: `MRD(ac_ts2_pl + P_READYWEAPON, S_TT_ST3)
            S_TT_ST3: if (mrd != AC_WP_FIST) `MWR(ac_ts2_pl + P_PENDINGWEAPON, AC_WP_FIST, S_TT_FIN) else st <= S_TT_FIN;
            // backpack: never refused
            S_TT_B1: begin ac_ts2_k <= 0; st <= (mrd != 0) ? S_TT_B5 : S_TT_B2; end
            S_TT_B2: if (ac_ts2_k == 4) `MWR(ac_ts2_pl + P_BACKPACK, 32'd1, S_TT_B4C) else `MRD(ac_ts2_pl + P_MAXAMMO + ac_ts2_k, S_TT_B3)
            S_TT_B3: `MWR(ac_ts2_pl + P_MAXAMMO + ac_ts2_k, mrd << 1, S_TT_B4)
            S_TT_B4: begin ac_ts2_k <= ac_ts2_k + 1; st <= S_TT_B2; end
            S_TT_B4C: begin ac_ts2_k <= 0; st <= S_TT_B5; end
            S_TT_B5: if (ac_ts2_k == 4) begin ac_ts2_txt <= TXT_PICKUP_BACKPACK; st <= S_TT_MSG; end
                     else `AC_AMMO(ac_ts2_pl, ac_ts2_k, 32'd1, S_TT_B6)
            S_TT_B6: begin ac_ts2_k <= ac_ts2_k + 1; st <= S_TT_B5; end
            // 5..8
            S_TT_FIN: `MRD(ac_ts2_sp + MO_FLAGS, S_TT_F1)
            S_TT_F1: if (mrd & MF_COUNTS_AS_ITEM) `MRD(ac_ts2_pl + P_ITEMCOUNT, S_TT_F2) else st <= S_TT_F3;
            S_TT_F2: `MWR(ac_ts2_pl + P_ITEMCOUNT, mrd + 1, S_TT_F3)
            S_TT_F3: begin P_RemoveMobj_mo <= ac_ts2_sp; `CALL(S_P_REMOVEMOBJ, S_TT_F4) end
            S_TT_F4: `MRD(ac_ts2_pl + P_BONUSCOUNT, S_TT_F5)
            S_TT_F5: `MWR(ac_ts2_pl + P_BONUSCOUNT, mrd + 6, S_TT_F6)
            S_TT_F6: if (ac_ts2_pl == PLAYERS_BASE + (consoleplayer << 7)) `AC_SND(32'd0, ac_ts2_snd, S_TT_X) else st <= S_TT_X;
            S_TT_X: `POPF(S_TT_R)
            S_TT_R: begin {ac_ts2_sp, ac_ts2_tch, ac_ts2_pl, ac_ts2_pmo, ac_ts2_snd, ac_ts2_dr} <= `FRAME >> 288; st <= `FRAME_RET; end

// =====================================================================================
// P_KillMobj(source, target) (ch 07 §7) -- exported
// =====================================================================================
            S_P_KILLMOBJ: begin `PUSHF({ac_km_src, ac_km_tgt, ac_km_tpl, ac_km_type, 352'd0});
                ac_km_src <= P_KillMobj_source; ac_km_tgt <= P_KillMobj_target; `MRD(P_KillMobj_target + MO_FLAGS, S_KM_1) end
            S_KM_1: begin ac_km_fl <= mrd & ~(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING); `MRD(ac_km_tgt + MO_TYPE, S_KM_2) end   // 1
            S_KM_2: begin ac_km_type <= mrd; ac_km_fl <= acf_killflags(ac_km_fl, mrd);
                `MWR(ac_km_tgt + MO_FLAGS, acf_killflags(ac_km_fl, mrd), S_KM_3) end
            S_KM_3: `MRD(ac_km_tgt + MO_HEIGHT, S_KM_4)
            S_KM_4: `MWR(ac_km_tgt + MO_HEIGHT, $signed(mrd) >>> 2, S_KM_5)
            S_KM_5: `MRD(ac_km_tgt + MO_PLAYER, S_KM_6)                                                      // 2. credit
            S_KM_6: begin ac_km_tpl <= mrd; if (ac_km_src == 0) st <= S_KM_10; else `MRD(ac_km_src + MO_PLAYER, S_KM_7) end
            S_KM_7: if (mrd == 0) st <= S_KM_10;
                    else begin ac_km_spl <= mrd; if (ac_km_fl & MF_COUNTS_AS_KILL) `MRD(mrd + P_KILLCOUNT, S_KM_8) else st <= S_KM_8B; end
            S_KM_8: `MWR(ac_km_spl + P_KILLCOUNT, mrd + 1, S_KM_8B)
            S_KM_8B: if (ac_km_tpl == 0) st <= S_KM_20; else `MRD(ac_km_tpl + P_INDEX, S_KM_9)
            S_KM_9: begin ac_km_fa <= ac_km_spl + P_FRAGS + mrd; `MRD(ac_km_spl + P_FRAGS + mrd, S_KM_9B) end
            S_KM_9B: `MWR(ac_km_fa, mrd + 1, S_KM_20)
            S_KM_10: if (netgame == 0 && (ac_km_fl & MF_COUNTS_AS_KILL)) `MRD(PLAYERS_BASE + P_KILLCOUNT, S_KM_11) else st <= S_KM_20;
            S_KM_11: `MWR(PLAYERS_BASE + P_KILLCOUNT, mrd + 1, S_KM_20)
            S_KM_20: if (ac_km_tpl == 0) st <= S_KM_30;                                                     // 3
                     else if (ac_km_src == 0) `MRD(ac_km_tpl + P_INDEX, S_KM_21) else st <= S_KM_23;
            S_KM_21: begin ac_km_fa <= ac_km_tpl + P_FRAGS + mrd; `MRD(ac_km_tpl + P_FRAGS + mrd, S_KM_22) end
            S_KM_22: `MWR(ac_km_fa, mrd + 1, S_KM_23)
            S_KM_23: `MRD(ac_km_tgt + MO_FLAGS, S_KM_24)
            S_KM_24: `MWR(ac_km_tgt + MO_FLAGS, mrd & ~MF_SOLID, S_KM_25)
            S_KM_25: `MWR(ac_km_tpl + P_STATE, 32'd1, S_KM_26)                                             // PST_DEAD
            S_KM_26: begin P_DropWeapon_player <= ac_km_tpl; `CALL(S_P_DROPWEAPON, S_KM_27) end
            S_KM_27: begin   // TODO(actors-rtl): automap not modelled; only the register is cleared, as the C does
                if (ac_km_tpl == PLAYERS_BASE + (consoleplayer << 7) && automapactive != 0) begin
                    automapactive <= 0; am_stopped <= 1'b1; am_feed0 <= 1'b1;      // AM_Stop: key 0 for the cheats (e_am.vh)
                end
                st <= S_KM_30; end
            S_KM_30: `MRD(ac_km_tgt + MO_HEALTH, S_KM_31)                                                    // 4
            S_KM_31: begin ac_km_hp <= mrd; `MINFO(ac_km_type, MI_HEALTH, S_KM_32) end
            S_KM_32: if ($signed(ac_km_hp) < $signed(32'd0 - mi_q)) `MINFO(ac_km_type, MI_GIB_STATE, S_KM_33)
                     else `MINFO(ac_km_type, MI_DEATH_STATE, S_KM_34)
            S_KM_33: if (mi_q != 0) `AC_SETST(ac_km_tgt, mi_q, S_KM_40) else `MINFO(ac_km_type, MI_DEATH_STATE, S_KM_34)
            S_KM_34: `AC_SETST(ac_km_tgt, mi_q, S_KM_40)
            S_KM_40: `MRD(ac_km_tgt + MO_TICS, S_KM_41)                                                      // 5
            S_KM_41: begin `P_RANDOM_STEP; ac_km_t0 <= mrd - {30'd0, `P_RANDOM_NEXT[1:0]}; `MWR(ac_km_tgt + MO_TICS, mrd - {30'd0, `P_RANDOM_NEXT[1:0]}, S_KM_42) end
            S_KM_42: if ($signed(ac_km_t0) < 1) `MWR(ac_km_tgt + MO_TICS, 32'd1, S_KM_43) else st <= S_KM_43;
            S_KM_43: begin                                                                                   // 6. drops
                ac_km_item <= (ac_km_type == MT_SS_SOLDIER || ac_km_type == MT_ZOMBIEMAN) ? MT_CLIP :
                              (ac_km_type == MT_SHOTGUN_GUY) ? MT_SHOTGUN_PICKUP : MT_CHAINGUN_PICKUP;
                if (ac_km_type == MT_SS_SOLDIER || ac_km_type == MT_ZOMBIEMAN || ac_km_type == MT_SHOTGUN_GUY || ac_km_type == MT_CHAINGUNNER)
                    `MRD(ac_km_tgt + MO_X, S_KM_44)
                else st <= S_KM_X;
            end
            S_KM_44: begin ac_km_t0 <= mrd; `MRD(ac_km_tgt + MO_Y, S_KM_45) end
            S_KM_45: begin P_SpawnMobj_x <= ac_km_t0; P_SpawnMobj_y <= mrd; P_SpawnMobj_z <= 32'h80000000; P_SpawnMobj_type <= ac_km_item;
                `CALL(S_P_SPAWNMOBJ, S_KM_46) end
            S_KM_46: begin ac_km_mo <= rv0; `MRD(rv0 + MO_FLAGS, S_KM_47) end
            S_KM_47: `MWR(ac_km_mo + MO_FLAGS, mrd | MF_DROPPED, S_KM_X)
            S_KM_X: `POPF(S_KM_R)
            S_KM_R: begin {ac_km_src, ac_km_tgt, ac_km_tpl, ac_km_type} <= `FRAME >> 352; st <= `FRAME_RET; end

// =====================================================================================
// P_DamageMobj(target, inflictor, source, damage) (ch 07 §6) -- exported
// =====================================================================================
            S_P_DAMAGEMOBJ: begin `PUSHF({ac_dm_tgt, ac_dm_inf, ac_dm_src, ac_dm_dmg, ac_dm_pl, ac_dm_type, 288'd0});
                ac_dm_tgt <= P_DamageMobj_target; ac_dm_inf <= P_DamageMobj_inflictor; ac_dm_src <= P_DamageMobj_source;
                ac_dm_dmg <= P_DamageMobj_damage; `MRD(P_DamageMobj_target + MO_FLAGS, S_DM_1) end
            S_DM_1: if (!(mrd & MF_SHOOTABLE)) st <= S_DM_X; else `MRD(ac_dm_tgt + MO_HEALTH, S_DM_2)         // 1
            S_DM_2: if ($signed(mrd) <= 0) st <= S_DM_X; else `MRD(ac_dm_tgt + MO_FLAGS, S_DM_3)
            S_DM_3: if (mrd & MF_CHARGING) `MWR(ac_dm_tgt + MO_MOMX, 32'd0, S_DM_3A) else st <= S_DM_4;      // 2
            S_DM_3A: `MWR(ac_dm_tgt + MO_MOMY, 32'd0, S_DM_3B)
            S_DM_3B: `MWR(ac_dm_tgt + MO_MOMZ, 32'd0, S_DM_4)
            S_DM_4: `MRD(ac_dm_tgt + MO_PLAYER, S_DM_5)
            S_DM_5: begin ac_dm_pl <= mrd; if (mrd != 0 && gameskill == 0) ac_dm_dmg <= $signed(ac_dm_dmg) >>> 1; st <= S_DM_6; end   // 3
            S_DM_6: if (ac_dm_inf == 0) st <= S_DM_20; else `MRD(ac_dm_tgt + MO_FLAGS, S_DM_7)               // 4. push
            S_DM_7: if (mrd & MF_NO_CLIPPING) st <= S_DM_20; else if (ac_dm_src == 0) st <= S_DM_10; else `MRD(ac_dm_src + MO_PLAYER, S_DM_8)
            S_DM_8: if (mrd == 0) st <= S_DM_10; else `MRD(mrd + P_READYWEAPON, S_DM_9)
            S_DM_9: if (mrd == AC_WP_CHAINSAW) st <= S_DM_20; else st <= S_DM_10;
            S_DM_10: `MRD(ac_dm_inf + MO_X, S_DM_11)
            S_DM_11: begin pa_x1 <= mrd; `MRD(ac_dm_inf + MO_Y, S_DM_12) end
            S_DM_12: begin pa_y1 <= mrd; `MRD(ac_dm_tgt + MO_X, S_DM_13) end
            S_DM_13: begin pa_x2 <= mrd; `MRD(ac_dm_tgt + MO_Y, S_DM_14) end
            S_DM_14: begin pa_y2 <= mrd; `CALL(S_PTOA, S_DM_15) end
            S_DM_15: begin ac_dm_ang <= rv0; `MRD(ac_dm_tgt + MO_TYPE, S_DM_16) end
            S_DM_16: `MINFO(mrd, MI_MASS, S_DM_17)
            S_DM_17: `DIVS(acf_sext(ac_dm_dmg * 32'd819200), mi_q, S_DM_18)                                // wraps, cut toward zero
            S_DM_18: begin ac_dm_th <= div_q[31:0]; if ($signed(ac_dm_dmg) < 40) `MRD(ac_dm_tgt + MO_HEALTH, S_DM_19) else st <= S_DM_24; end
            S_DM_19: if ($signed(ac_dm_dmg) > $signed(mrd)) `MRD(ac_dm_tgt + MO_Z, S_DM_21) else st <= S_DM_24;
            S_DM_21: begin ac_dm_t0 <= mrd; `MRD(ac_dm_inf + MO_Z, S_DM_22) end
            S_DM_22: begin
                if ($signed(ac_dm_t0 - mrd) > $signed(32'h00400000)) begin
                    `P_RANDOM_STEP;
                    if (`P_RANDOM_NEXT & 8'd1) begin ac_dm_ang <= ac_dm_ang + 32'h80000000; ac_dm_th <= ac_dm_th << 2; end   // falling forward
                end
                st <= S_DM_24;
            end
            S_DM_24: `TRIG_COS(ac_dm_ang[31:19], S_DM_25)
            S_DM_25: begin mul_a <= ac_dm_th; mul_b <= trig_q; `MRD(ac_dm_tgt + MO_MOMX, S_DM_26) end
            S_DM_26: `MWR(ac_dm_tgt + MO_MOMX, mrd + `FIXMUL, S_DM_27)
            S_DM_27: `TRIG_SIN(ac_dm_ang[31:19], S_DM_28)
            S_DM_28: begin mul_b <= trig_q; `MRD(ac_dm_tgt + MO_MOMY, S_DM_29) end
            S_DM_29: `MWR(ac_dm_tgt + MO_MOMY, mrd + `FIXMUL, S_DM_20)
            S_DM_20: if (ac_dm_pl == 0) st <= S_DM_50; else `MRD(ac_dm_tgt + MO_SUBSEC, S_DM_30)             // 5. player's part
            S_DM_30: `MRD(mrd + SS_SECTOR, S_DM_31)
            S_DM_31: `MRD(mrd + SEC_SPECIAL, S_DM_32)
            S_DM_32: begin ac_dm_s11 <= (mrd == 11) ? 32'd1 : 32'd0; `MRD(ac_dm_tgt + MO_HEALTH, S_DM_33) end
            S_DM_33: begin if (ac_dm_s11 != 0 && $signed(ac_dm_dmg) >= $signed(mrd)) ac_dm_dmg <= mrd - 1; st <= S_DM_34; end
            S_DM_34: if ($signed(ac_dm_dmg) < 1000) `MRD(ac_dm_pl + P_CHEATS, S_DM_35) else st <= S_DM_37;
            S_DM_35: if (mrd & AC_CF_GODMODE) st <= S_DM_X; else `MRD(ac_dm_pl + P_POWERS + AC_PW_INVULNERABILITY, S_DM_36)
            S_DM_36: if (mrd != 0) st <= S_DM_X; else st <= S_DM_37;
            S_DM_37: `MRD(ac_dm_pl + P_ARMORTYPE, S_DM_38)                                                  // 3. armor
            S_DM_38: if (mrd == 0) st <= S_DM_45;
                     else if (mrd == 1) `DIVS(acf_sext(ac_dm_dmg), 32'd3, S_DM_39)
                     else begin ac_dm_sv <= acf_sdiv2(ac_dm_dmg); st <= S_DM_40; end
            S_DM_39: begin ac_dm_sv <= div_q[31:0]; st <= S_DM_40; end
            S_DM_40: `MRD(ac_dm_pl + P_ARMOR, S_DM_41)
            S_DM_41: begin ac_dm_t0 <= mrd;
                if ($signed(mrd) <= $signed(ac_dm_sv)) begin ac_dm_sv <= mrd; `MWR(ac_dm_pl + P_ARMORTYPE, 32'd0, S_DM_42) end
                else st <= S_DM_42; end
            S_DM_42: `MWR(ac_dm_pl + P_ARMOR, ac_dm_t0 - ac_dm_sv, S_DM_43)
            S_DM_43: begin ac_dm_dmg <= ac_dm_dmg - ac_dm_sv; st <= S_DM_45; end
            S_DM_45: `MRD(ac_dm_pl + P_HEALTH, S_DM_46)                                                     // 4
            S_DM_46: `MWR(ac_dm_pl + P_HEALTH, ($signed(mrd - ac_dm_dmg) < 0) ? 32'd0 : mrd - ac_dm_dmg, S_DM_47)
            S_DM_47: `MWR(ac_dm_pl + P_ATTACKER, ac_dm_src, S_DM_48)                                       // 5
            S_DM_48: `MRD(ac_dm_pl + P_DAMAGECOUNT, S_DM_49)                                                // 6
            S_DM_49: `MWR(ac_dm_pl + P_DAMAGECOUNT, ($signed(mrd + ac_dm_dmg) > 100) ? 32'd100 : mrd + ac_dm_dmg, S_DM_50)
            S_DM_50: `MRD(ac_dm_tgt + MO_HEALTH, S_DM_51)                                                   // 6. own health
            S_DM_51: begin ac_dm_t0 <= mrd - ac_dm_dmg; `MWR(ac_dm_tgt + MO_HEALTH, mrd - ac_dm_dmg, S_DM_52) end
            S_DM_52: if ($signed(ac_dm_t0) <= 0) begin P_KillMobj_source <= ac_dm_src; P_KillMobj_target <= ac_dm_tgt; `CALL(S_P_KILLMOBJ, S_DM_X) end
                     else `MRD(ac_dm_tgt + MO_TYPE, S_DM_53)
            S_DM_53: begin ac_dm_type <= mrd; `MINFO(mrd, MI_PAIN_CHANCE, S_DM_54) end                     // 7. draw always made
            S_DM_54: begin `P_RANDOM_STEP; if ($signed({24'd0, `P_RANDOM_NEXT}) < $signed(mi_q)) `MRD(ac_dm_tgt + MO_FLAGS, S_DM_55) else st <= S_DM_58; end
            S_DM_55: if (mrd & MF_CHARGING) st <= S_DM_58; else `MWR(ac_dm_tgt + MO_FLAGS, mrd | MF_JUST_HURT, S_DM_56)
            S_DM_56: `MINFO(ac_dm_type, MI_PAIN_STATE, S_DM_57)
            S_DM_57: `AC_SETST(ac_dm_tgt, mi_q, S_DM_58)
            S_DM_58: `MWR(ac_dm_tgt + MO_REACTION, 32'd0, S_DM_59)                                         // 8
            S_DM_59: `MRD(ac_dm_tgt + MO_THRESHOLD, S_DM_60)                                                // 9. revenge
            S_DM_60: if ((mrd == 0 || ac_dm_type == MT_ARCH_VILE) && ac_dm_src != 0 && ac_dm_src != ac_dm_tgt) `MRD(ac_dm_src + MO_TYPE, S_DM_61)
                     else st <= S_DM_X;
            S_DM_61: if (mrd == MT_ARCH_VILE) st <= S_DM_X; else `MWR(ac_dm_tgt + MO_TARGET, ac_dm_src, S_DM_62)
            S_DM_62: `MWR(ac_dm_tgt + MO_THRESHOLD, 32'd100, S_DM_63)
            S_DM_63: `MRD(ac_dm_tgt + MO_STATE, S_DM_64)
            S_DM_64: begin ac_dm_t0 <= mrd; `MINFO(ac_dm_type, MI_FIRST_STATE, S_DM_65) end
            S_DM_65: if (ac_dm_t0 == mi_q) `MINFO(ac_dm_type, MI_SEE_STATE, S_DM_66) else st <= S_DM_X;
            S_DM_66: if (mi_q != 0) `AC_SETST(ac_dm_tgt, mi_q, S_DM_X) else st <= S_DM_X;
            S_DM_X: `POPF(S_DM_R)
            S_DM_R: begin {ac_dm_tgt, ac_dm_inf, ac_dm_src, ac_dm_dmg, ac_dm_pl, ac_dm_type} <= `FRAME >> 288; st <= `FRAME_RET; end

// =====================================================================================
// p_user.c (ch 04 §9)
// =====================================================================================
// ---- P_Thrust(mo, angle, move) (04 §9.3): leaf ----
            S_TH: `TRIG_COS(ac_th_angle[31:19], S_TH_1)
            S_TH_1: begin mul_a <= ac_th_move; mul_b <= trig_q; `MRD(ac_th_mo + MO_MOMX, S_TH_2) end
            S_TH_2: `MWR(ac_th_mo + MO_MOMX, mrd + `FIXMUL, S_TH_3)
            S_TH_3: `TRIG_SIN(ac_th_angle[31:19], S_TH_4)
            S_TH_4: begin mul_b <= trig_q; `MRD(ac_th_mo + MO_MOMY, S_TH_5) end
            S_TH_5: `MWR(ac_th_mo + MO_MOMY, mrd + `FIXMUL, call_ret)

// ---- P_CalcHeight(player) (04 §9.4): leaf ----
            S_CHH: `MRD(ac_chh_pl + P_MO, S_CHH_1)
            S_CHH_1: begin ac_chh_mo <= mrd; `MRD(mrd + MO_MOMX, S_CHH_2) end
            S_CHH_2: begin mul_a <= mrd; mul_b <= mrd; st <= S_CHH_3; end
            S_CHH_3: begin ac_chh_b0 <= `FIXMUL; `MRD(ac_chh_mo + MO_MOMY, S_CHH_4) end
            S_CHH_4: begin mul_a <= mrd; mul_b <= mrd; st <= S_CHH_5; end
            S_CHH_5: begin ac_chh_bob <= acf_bob(ac_chh_b0 + `FIXMUL); `MWR(ac_chh_pl + P_BOB, acf_bob(ac_chh_b0 + `FIXMUL), S_CHH_6) end
            S_CHH_6: `MRD(ac_chh_pl + P_CHEATS, S_CHH_7)
            S_CHH_7: if ((mrd & AC_CF_NOMOMENTUM) || onground == 0) `MRD(ac_chh_mo + MO_Z, S_CHH_8) else st <= S_CHH_10;
            S_CHH_8: begin ac_chh_t0 <= mrd; `MRD(ac_chh_pl + P_VIEWHEIGHT, S_CHH_9) end
            S_CHH_9: `MWR(ac_chh_pl + P_VIEWZ, ac_chh_t0 + mrd, call_ret)                                 // in the air: kept mistake
            S_CHH_10: `TRIG_SIN((leveltime * 32'd409) & 32'd8191, S_CHH_11)
            S_CHH_11: begin mul_a <= acf_sdiv2(ac_chh_bob); mul_b <= trig_q; st <= S_CHH_12; end
            S_CHH_12: begin ac_chh_bb <= `FIXMUL; `MRD(ac_chh_pl + P_STATE, S_CHH_13) end
            S_CHH_13: if (mrd == 0) `MRD(ac_chh_pl + P_VIEWHEIGHT, S_CHH_14) else st <= S_CHH_30;          // only if alive
            S_CHH_14: begin ac_chh_vh <= mrd; `MRD(ac_chh_pl + P_DELTAVH, S_CHH_15) end
            S_CHH_15: begin ac_chh_dv <= mrd; ac_chh_vh <= ac_chh_vh + mrd; `MWR(ac_chh_pl + P_VIEWHEIGHT, ac_chh_vh + mrd, S_CHH_16) end   // 1
            S_CHH_16: if ($signed(ac_chh_vh) > $signed(32'h00290000)) begin ac_chh_vh <= 32'h00290000; `MWR(ac_chh_pl + P_VIEWHEIGHT, 32'h00290000, S_CHH_17) end   // 2
                      else st <= S_CHH_18;
            S_CHH_17: begin ac_chh_dv <= 0; `MWR(ac_chh_pl + P_DELTAVH, 32'd0, S_CHH_18) end
            S_CHH_18: if ($signed(ac_chh_vh) < $signed(32'h00148000)) begin ac_chh_vh <= 32'h00148000; `MWR(ac_chh_pl + P_VIEWHEIGHT, 32'h00148000, S_CHH_19) end   // 3
                      else st <= S_CHH_20;
            S_CHH_19: if ($signed(ac_chh_dv) <= 0) begin ac_chh_dv <= 1; `MWR(ac_chh_pl + P_DELTAVH, 32'd1, S_CHH_20) end else st <= S_CHH_20;
            S_CHH_20: if (ac_chh_dv != 0) begin ac_chh_dv <= ac_chh_dv + 32'h4000; `MWR(ac_chh_pl + P_DELTAVH, ac_chh_dv + 32'h4000, S_CHH_21) end   // 4
                      else st <= S_CHH_30;
            S_CHH_21: if (ac_chh_dv == 0) `MWR(ac_chh_pl + P_DELTAVH, 32'd1, S_CHH_30) else st <= S_CHH_30;
            S_CHH_30: `MRD(ac_chh_mo + MO_Z, S_CHH_31)
            S_CHH_31: begin ac_chh_t0 <= mrd; `MRD(ac_chh_pl + P_VIEWHEIGHT, S_CHH_32) end
            S_CHH_32: begin ac_chh_t0 <= ac_chh_t0 + mrd + ac_chh_bb; `MRD(ac_chh_mo + MO_CEILZ, S_CHH_33) end
            S_CHH_33: `MWR(ac_chh_pl + P_VIEWZ, ($signed(ac_chh_t0) > $signed(mrd - 32'h00040000)) ? mrd - 32'h00040000 : ac_chh_t0, call_ret)

// ---- P_MovePlayer(player) (04 §9.3) ----
            S_MPL: begin `PUSHF({ac_mpl_pl, ac_mpl_mo, ac_mpl_fwd, ac_mpl_side, ac_mpl_ang, 320'd0}); ac_mpl_pl <= ac_mpl_player;
                `MRD(ac_mpl_player + P_MO, S_MPL_1) end
            S_MPL_1: begin ac_mpl_mo <= mrd; `MRD(ac_mpl_pl + P_CMD_FWD, S_MPL_2) end
            S_MPL_2: begin ac_mpl_fwd <= mrd; `MRD(ac_mpl_pl + P_CMD_SIDE, S_MPL_3) end
            S_MPL_3: begin ac_mpl_side <= mrd; `MRD(ac_mpl_pl + P_CMD_TURN, S_MPL_4) end
            S_MPL_4: begin ac_mpl_ang <= mrd << 16; `MRD(ac_mpl_mo + MO_ANGLE, S_MPL_5) end
            S_MPL_5: begin ac_mpl_ang <= mrd + ac_mpl_ang; `MWR(ac_mpl_mo + MO_ANGLE, mrd + ac_mpl_ang, S_MPL_6) end     // 1
            S_MPL_6: `MRD(ac_mpl_mo + MO_Z, S_MPL_7)
            S_MPL_7: begin ac_mpl_t0 <= mrd; `MRD(ac_mpl_mo + MO_FLOORZ, S_MPL_8) end
            S_MPL_8: begin onground <= ($signed(ac_mpl_t0) <= $signed(mrd)) ? 32'd1 : 32'd0;                               // 2
                if (ac_mpl_fwd != 0 && $signed(ac_mpl_t0) <= $signed(mrd)) begin                                           // 3
                    ac_th_mo <= ac_mpl_mo; ac_th_angle <= ac_mpl_ang; ac_th_move <= ac_mpl_fwd << 11; `CALL(S_TH, S_MPL_9) end
                else st <= S_MPL_9; end
            S_MPL_9: if (ac_mpl_side != 0 && onground != 0) begin                                                          // 4
                    ac_th_mo <= ac_mpl_mo; ac_th_angle <= ac_mpl_ang - 32'h40000000; ac_th_move <= ac_mpl_side << 11; `CALL(S_TH, S_MPL_10) end
                else st <= S_MPL_10;
            S_MPL_10: if (ac_mpl_fwd != 0 || ac_mpl_side != 0) `MRD(ac_mpl_mo + MO_STATE, S_MPL_11) else st <= S_MPL_X;   // 5
            S_MPL_11: if (mrd == AC_S_PLAY) `AC_SETST(ac_mpl_mo, AC_S_PLAY_RUN1, S_MPL_X) else st <= S_MPL_X;
            S_MPL_X: `POPF(S_MPL_R)
            S_MPL_R: begin {ac_mpl_pl, ac_mpl_mo, ac_mpl_fwd, ac_mpl_side, ac_mpl_ang} <= `FRAME >> 320; st <= `FRAME_RET; end

// ---- P_DeathThink(player) (04 §9.6) ----
            S_DT: begin `PUSHF({ac_dt_pl, ac_dt_mo, 416'd0}); ac_dt_pl <= ac_dt_player; `MRD(ac_dt_player + P_MO, S_DT_1) end
            S_DT_1: begin ac_dt_mo <= mrd; P_MovePsprites_player <= ac_dt_pl; `CALL(S_P_MOVEPSPRITES, S_DT_2) end        // 1
            S_DT_2: `MRD(ac_dt_pl + P_VIEWHEIGHT, S_DT_3)                                                                  // 2
            S_DT_3: if ($signed(mrd) > $signed(32'h00060000)) begin ac_dt_vh <= mrd - 32'h00010000; `MWR(ac_dt_pl + P_VIEWHEIGHT, mrd - 32'h00010000, S_DT_4) end
                    else begin ac_dt_vh <= mrd; st <= S_DT_4; end
            S_DT_4: if ($signed(ac_dt_vh) < $signed(32'h00060000)) `MWR(ac_dt_pl + P_VIEWHEIGHT, 32'h00060000, S_DT_5) else st <= S_DT_5;
            S_DT_5: `MWR(ac_dt_pl + P_DELTAVH, 32'd0, S_DT_6)
            S_DT_6: `MRD(ac_dt_mo + MO_Z, S_DT_7)                                                                          // 3
            S_DT_7: begin ac_dt_t0 <= mrd; `MRD(ac_dt_mo + MO_FLOORZ, S_DT_8) end
            S_DT_8: begin onground <= ($signed(ac_dt_t0) <= $signed(mrd)) ? 32'd1 : 32'd0; ac_chh_pl <= ac_dt_pl; `CALL(S_CHH, S_DT_9) end   // 4
            S_DT_9: `MRD(ac_dt_pl + P_ATTACKER, S_DT_10)                                                                   // 5
            S_DT_10: begin ac_dt_att <= mrd; if (mrd != 0 && mrd != ac_dt_mo) `MRD(ac_dt_mo + MO_X, S_DT_11) else st <= S_DT_20; end
            S_DT_11: begin pa_x1 <= mrd; `MRD(ac_dt_mo + MO_Y, S_DT_12) end
            S_DT_12: begin pa_y1 <= mrd; `MRD(ac_dt_att + MO_X, S_DT_13) end
            S_DT_13: begin pa_x2 <= mrd; `MRD(ac_dt_att + MO_Y, S_DT_14) end
            S_DT_14: begin pa_y2 <= mrd; `CALL(S_PTOA, S_DT_15) end
            S_DT_15: begin ac_dt_ang <= rv0; `MRD(ac_dt_mo + MO_ANGLE, S_DT_16) end
            S_DT_16: if ((ac_dt_ang - mrd) < AC_ANG5 || (ac_dt_ang - mrd) > (32'd0 - AC_ANG5)) `MWR(ac_dt_mo + MO_ANGLE, ac_dt_ang, S_DT_20)
                     else if ((ac_dt_ang - mrd) < 32'h80000000) `MWR(ac_dt_mo + MO_ANGLE, mrd + AC_ANG5, S_DT_30)
                     else `MWR(ac_dt_mo + MO_ANGLE, mrd - AC_ANG5, S_DT_30)
            S_DT_20: `MRD(ac_dt_pl + P_DAMAGECOUNT, S_DT_21)                                                                // 6
            S_DT_21: if (mrd != 0) `MWR(ac_dt_pl + P_DAMAGECOUNT, mrd - 1, S_DT_30) else st <= S_DT_30;
            S_DT_30: `MRD(ac_dt_pl + P_CMD_BUTTONS, S_DT_31)                                                                // 7
            S_DT_31: if (mrd & AC_BT_USE) `MWR(ac_dt_pl + P_STATE, 32'd2, S_DT_X) else st <= S_DT_X;
            S_DT_X: `POPF(S_DT_R)
            S_DT_R: begin {ac_dt_pl, ac_dt_mo} <= `FRAME >> 416; st <= `FRAME_RET; end

// ---- choose_weapon(player) (04 §9.5): leaf ----
            S_CW: `MRD(ac_cw_pl + P_CMD_BUTTONS, S_ACCW_1)
            S_ACCW_1: if (!(mrd & AC_BT_CHANGE)) `RET_LEAF; else begin ac_cw_nw <= (mrd & 32'h38) >> 3; `MRD(ac_cw_pl + P_READYWEAPON, S_ACCW_2) end
            S_ACCW_2: begin ac_cw_rw <= mrd; `MRD(ac_cw_pl + P_WEAPONOWNED + AC_WP_CHAINSAW, S_ACCW_3) end
            S_ACCW_3: begin ac_cw_os <= mrd; `MRD(ac_cw_pl + P_POWERS + AC_PW_STRENGTH, S_ACCW_4) end
            S_ACCW_4: begin ac_cw_str <= mrd; `MRD(ac_cw_pl + P_WEAPONOWNED + AC_WP_SUPERSHOTGUN, S_ACCW_5) end
            S_ACCW_5: begin ac_cw_nw <= acf_cw(ac_cw_nw, ac_cw_rw, ac_cw_os, ac_cw_str, mrd, is_doom2); st <= S_ACCW_6; end
            S_ACCW_6: `MRD(ac_cw_pl + P_WEAPONOWNED + ac_cw_nw, S_ACCW_7)
            S_ACCW_7: if (mrd != 0 && ac_cw_nw != ac_cw_rw && ((ac_cw_nw != AC_WP_PLASMA && ac_cw_nw != AC_WP_BFG) || gamemode_edition != 0))
                        `MWR(ac_cw_pl + P_PENDINGWEAPON, ac_cw_nw, call_ret)
                    else `RET_LEAF;

// ---- P_PlayerThink(player) (04 §9.2) -- exported ----
            S_P_PLAYERTHINK: begin `PUSHF({ac_pt_pl, ac_pt_mo, 416'd0}); ac_pt_pl <= P_PlayerThink_player; `MRD(P_PlayerThink_player + P_MO, S_PT_1) end
            S_PT_1: begin ac_pt_mo <= mrd; `MRD(ac_pt_pl + P_CHEATS, S_PT_2) end
            S_PT_2: begin ac_pt_t0 <= mrd; `MRD(ac_pt_mo + MO_FLAGS, S_PT_3) end                                          // 1
            S_PT_3: begin ac_pt_fl <= (ac_pt_t0 & AC_CF_NOCLIP) ? (mrd | MF_NO_CLIPPING) : (mrd & ~MF_NO_CLIPPING);
                `MWR(ac_pt_mo + MO_FLAGS, (ac_pt_t0 & AC_CF_NOCLIP) ? (mrd | MF_NO_CLIPPING) : (mrd & ~MF_NO_CLIPPING), S_PT_4) end
            S_PT_4: if (ac_pt_fl & MF_JUST_ATTACKED) `MWR(ac_pt_pl + P_CMD_TURN, 32'd0, S_PT_5) else st <= S_PT_8;         // 2. chainsaw pull
            S_PT_5: `MWR(ac_pt_pl + P_CMD_FWD, 32'd100, S_PT_6)
            S_PT_6: `MWR(ac_pt_pl + P_CMD_SIDE, 32'd0, S_PT_7)
            S_PT_7: `MWR(ac_pt_mo + MO_FLAGS, ac_pt_fl & ~MF_JUST_ATTACKED, S_PT_8)
            S_PT_8: `MRD(ac_pt_pl + P_STATE, S_PT_9)                                                                        // 3
            S_PT_9: if (mrd == 1) begin ac_dt_player <= ac_pt_pl; `CALL(S_DT, S_PT_X) end else `MRD(ac_pt_mo + MO_REACTION, S_PT_10)
            S_PT_10: if (mrd != 0) `MWR(ac_pt_mo + MO_REACTION, mrd - 1, S_PT_12)                                         // 4
                     else begin ac_mpl_player <= ac_pt_pl; `CALL(S_MPL, S_PT_12) end
            S_PT_12: begin ac_chh_pl <= ac_pt_pl; `CALL(S_CHH, S_PT_13) end                                                // 5
            S_PT_13: `MRD(ac_pt_pl + P_MO, S_PT_14)                                                                         // 6
            S_PT_14: `MRD(mrd + MO_SUBSEC, S_PT_15)
            S_PT_15: `MRD(mrd + SS_SECTOR, S_PT_16)
            S_PT_16: `MRD(mrd + SEC_SPECIAL, S_PT_17)
            S_PT_17: if (mrd != 0) begin P_PlayerInSpecialSector_player <= ac_pt_pl; `CALL(S_P_PLAYERINSPECIALSECTOR, S_PT_18) end else st <= S_PT_18;
            S_PT_18: `MRD(ac_pt_pl + P_CMD_BUTTONS, S_PT_19)                                                                // 7
            S_PT_19: if (mrd & AC_BT_SPECIAL) `MWR(ac_pt_pl + P_CMD_BUTTONS, 32'd0, S_PT_20) else st <= S_PT_20;
            S_PT_20: begin ac_cw_pl <= ac_pt_pl; `CALL(S_CW, S_PT_21) end                                                  // 8
            S_PT_21: `MRD(ac_pt_pl + P_CMD_BUTTONS, S_PT_22)                                                                // 9
            S_PT_22: if (mrd & AC_BT_USE) `MRD(ac_pt_pl + P_USEDOWN, S_PT_23) else `MWR(ac_pt_pl + P_USEDOWN, 32'd0, S_PT_25)
            S_PT_23: if (mrd == 0) begin P_UseLines_player <= ac_pt_pl; `CALL(S_P_USELINES, S_PT_24) end else st <= S_PT_25;
            S_PT_24: `MWR(ac_pt_pl + P_USEDOWN, 32'd1, S_PT_25)
            S_PT_25: begin P_MovePsprites_player <= ac_pt_pl; `CALL(S_P_MOVEPSPRITES, S_PT_26) end                       // 10
            S_PT_26: `MRD(ac_pt_pl + P_MO, S_PT_27)                                                                         // 11
            S_PT_27: begin ac_pt_mo <= mrd; `MRD(ac_pt_pl + P_POWERS + AC_PW_STRENGTH, S_PT_28) end
            S_PT_28: if (mrd != 0) `MWR(ac_pt_pl + P_POWERS + AC_PW_STRENGTH, mrd + 1, S_PT_29) else st <= S_PT_29;
            S_PT_29: `MRD(ac_pt_pl + P_POWERS + AC_PW_INVULNERABILITY, S_PT_30)
            S_PT_30: if (mrd != 0) `MWR(ac_pt_pl + P_POWERS + AC_PW_INVULNERABILITY, mrd - 1, S_PT_31) else st <= S_PT_31;
            S_PT_31: `MRD(ac_pt_pl + P_POWERS + AC_PW_INVISIBILITY, S_PT_32)
            S_PT_32: if (mrd != 0) begin ac_pt_t0 <= mrd - 1; `MWR(ac_pt_pl + P_POWERS + AC_PW_INVISIBILITY, mrd - 1, S_PT_33) end else st <= S_PT_35;
            S_PT_33: if (ac_pt_t0 == 0) `MRD(ac_pt_mo + MO_FLAGS, S_PT_34) else st <= S_PT_35;
            S_PT_34: `MWR(ac_pt_mo + MO_FLAGS, mrd & ~MF_SHADOWED, S_PT_35)
            S_PT_35: `MRD(ac_pt_pl + P_POWERS + AC_PW_INFRARED, S_PT_36)
            S_PT_36: if (mrd != 0) `MWR(ac_pt_pl + P_POWERS + AC_PW_INFRARED, mrd - 1, S_PT_37) else st <= S_PT_37;
            S_PT_37: `MRD(ac_pt_pl + P_POWERS + AC_PW_IRONFEET, S_PT_38)
            S_PT_38: if (mrd != 0) `MWR(ac_pt_pl + P_POWERS + AC_PW_IRONFEET, mrd - 1, S_PT_39) else st <= S_PT_39;
            S_PT_39: `MRD(ac_pt_pl + P_DAMAGECOUNT, S_PT_40)
            S_PT_40: if (mrd != 0) `MWR(ac_pt_pl + P_DAMAGECOUNT, mrd - 1, S_PT_41) else st <= S_PT_41;
            S_PT_41: `MRD(ac_pt_pl + P_BONUSCOUNT, S_PT_42)
            S_PT_42: if (mrd != 0) `MWR(ac_pt_pl + P_BONUSCOUNT, mrd - 1, S_PT_43) else st <= S_PT_43;
            S_PT_43: `MRD(ac_pt_pl + P_POWERS + AC_PW_INVULNERABILITY, S_PT_44)                                             // fixed light table
            S_PT_44: begin ac_pt_t0 <= mrd; `MRD(ac_pt_pl + P_POWERS + AC_PW_INFRARED, S_PT_45) end
            S_PT_45: `MWR(ac_pt_pl + P_FIXEDCMAP,
                          (ac_pt_t0 != 0) ? (($signed(ac_pt_t0) > 128 || ac_pt_t0[3]) ? 32'd32 : 32'd0) :
                          (mrd != 0) ? (($signed(mrd) > 128 || mrd[3]) ? 32'd1 : 32'd0) : 32'd0, S_PT_X)
            S_PT_X: `POPF(S_PT_R)
            S_PT_R: begin {ac_pt_pl, ac_pt_mo} <= `FRAME >> 416; st <= `FRAME_RET; end
