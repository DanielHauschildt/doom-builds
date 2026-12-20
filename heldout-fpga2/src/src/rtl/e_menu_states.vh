// e_menu_states.vh -- menus (10 §4): M_Responder, M_StartControlPanel, M_Ticker, M_Drawer. GPLv2.
// PROGRESS (menu task): DONE. 10 §4.1-4.6 implemented and tested (title menu, cursor, letters, Doom II skill, fd1 episodes+nightmare,
//   options/sliders/messages/detail, sound menu, Backspace, help, F2/F4/F5/F6/F7/F8/F9/F10/F11, quit, end game); hash 120M OK.
// Sounds come from nowhere (S_StartSound with origin 0).  The responder runs inside NetUpdate (a leaf
// that returns through call_ret), so it keeps call_ret in mn_cr while it calls and gives it back at exit.

            // =====================================================================================
            // M_Responder (10 §4.2-4.5).  Only a key going down is a report for the menu.
            // =====================================================================================
            S_M_RESP: begin
                mn_cr <= call_ret;
                if (!fl_ev[8]) st <= S_FL_EV2;
                else begin mn_k <= fl_ev[7:0]; st <= S_M_R1; end
            end
            S_M_EAT:  begin call_ret <= mn_cr; st <= S_FL_EV; end           // used up
            S_M_PASS: begin call_ret <= mn_cr; st <= S_FL_EV2; end          // passed on to the game
            // ---- 10 §4.5 a note or question is open ----
            S_M_R1: begin
                if (mn_msgon) begin
                    if (mn_msgin && !(mn_k == MK_SPACE || mn_k == MK_N || mn_k == MK_Y || mn_k == MK_ESC)) st <= S_M_PASS;
                    else begin
                        // the effect of the answer, then the menu closes in any case, then swtchx
                        mn_msgon <= 1'b0; menuactive <= 0;
                        if (mn_msgrt == MR_NIGHTMARE && mn_k == MK_Y) begin              // M_VerifyNightmare
                            fl_d_skill <= 4; fl_d_episode <= {30'd0, mn_epi} + 1; fl_d_map <= 1; gameaction <= FL_GA_NEWGAME;
                        end
                        if (mn_msgrt == MR_ENDGAME && mn_k == MK_Y) begin                // M_EndGameResponse: D_StartTitle
                            mn_lastv[{mn_cur, 2'b00} +: 4] <= mn_on;
                            gameaction <= FL_GA_NOTHING; demosequence <= 32'hFFFFFFFF; advancedemo <= 1;
                        end
                        if (mn_msgrt == MR_QUIT && mn_k == MK_Y) begin                   // M_QuitResponse
                            if (netgame != 0) st <= S_M_QEND;                            // at once, without a sound
                            else `MN_SND(mn_quit_sfx(is_doom2 != 0, gametic[4:2]), S_M_QW0)
                        end else `MN_SND(SFX_SWTCHX, S_M_EAT)
                    end
                end else st <= S_M_R2;
            end
            // quit: 1.5 seconds (105 of 70 per second, 52.5 tics), then the program ends
            S_M_QW0: begin mn_wait <= (TIC_CYCLES * 105) / 2; st <= S_M_QW1; end
            S_M_QW1: begin
                if (mn_wait == 0) st <= S_M_QEND;
                else mn_wait <= mn_wait - 1;
            end
            S_M_QEND: begin
`ifndef SYNTHESIS
                $display("M_QuitResponse: the program ends (gametic %0d)", gametic);
`endif
                quit_requested <= 1; st <= S_FL_QUIT;
            end
            // ---- 10 §4.4 function keys and Escape, only while no menu is open ----
            S_M_R2: begin
                if (menuactive == 0) begin
                    case (mn_k)
                    MK_MINUS, MK_KPMINUS, MK_EQUALS: begin                              // view size (only remembered)
                        if (automapactive != 0) st <= S_M_PASS;                         // (no chat in the circuit)
                        else begin
                            if (mn_k == MK_EQUALS) begin if (mn_scrsz < 8) mn_scrsz <= mn_scrsz + 1; end
                            else if (mn_scrsz != 0) mn_scrsz <= mn_scrsz - 1;
                            fl_setsize <= 1'b1;
                            `MN_SND(SFX_STNMOV, S_M_EAT)
                        end
                    end
                    MK_F1:  begin `MN_OPEN mn_cur <= (is_ultimate != 0) ? MN_READ2 : MN_READ1; mn_on <= 0; `MN_SND(SFX_SWTCHN, S_M_EAT) end
                    MK_F2:  begin `MN_OPEN mn_eret <= S_M_EAT; `MN_SND(SFX_SWTCHN, S_M_SAVEG) end
                    MK_F3:  begin `MN_OPEN mn_eret <= S_M_EAT; `MN_SND(SFX_SWTCHN, S_M_LOADG) end
                    MK_F4:  begin `MN_OPEN mn_cur <= MN_SND; mn_on <= 0; `MN_SND(SFX_SWTCHN, S_M_EAT) end
                    MK_F5:  begin mn_eret <= S_M_SWN_EAT; st <= S_M_DETAIL; end
                    MK_F6:  begin mn_eret <= S_M_EAT; `MN_SND(SFX_SWTCHN, S_M_QSAVE) end
                    MK_F7:  begin mn_eret <= S_M_EAT; `MN_SND(SFX_SWTCHN, S_M_ENDG) end
                    MK_F8:  begin mn_eret <= S_M_SWN_EAT; st <= S_M_MSGS; end
                    MK_F9:  begin mn_eret <= S_M_EAT; `MN_SND(SFX_SWTCHN, S_M_QLOAD) end
                    MK_F10: begin mn_eret <= S_M_EAT; `MN_SND(SFX_SWTCHN, S_M_QUIT) end
                    MK_F11: begin                                                       // gamma: 4 is followed by 0
                        gamma <= (gamma >= 3'd4) ? 3'd0 : gamma + 3'd1;
                        `MWR(fl_plp(consoleplayer) + P_MESSAGE, mn_gamma_txt((gamma >= 3'd4) ? 3'd0 : gamma + 3'd1) + 1, S_M_F11A)
                    end
                    MK_ESC: begin `MN_OPEN `MN_SND(SFX_SWTCHN, S_M_EAT) end
                    default: st <= S_M_PASS;
                    endcase
                end else st <= S_M_R3;
            end
            // palette 0 is shown (the level's remembered palette fl_pal_cur stays, 10 §1.5)
            S_M_F11A: begin pal_sel <= 0; `CALL(S_PAL, S_M_EAT) end
            S_M_SWN_EAT: `MN_SND(SFX_SWTCHN, S_M_EAT)
            S_M_STN_EAT: `MN_SND(SFX_STNMOV, S_M_EAT)
            S_M_PIS_EAT: `MN_SND(SFX_PISTOL, S_M_EAT)
            // ---- 10 §4.2 keys in an open menu ----
            S_M_R3: begin
                case (mn_k)
                MK_DOWN: st <= S_M_DN;
                MK_UP:   st <= S_M_UP;
                MK_LEFT, MK_RIGHT: begin
                    if (mn_stt == 2'd2) begin mn_dir <= (mn_k == MK_RIGHT); mn_eret <= S_M_EAT; `MN_SND(SFX_STNMOV, S_M_SLIDE) end
                    else st <= S_M_EAT;
                end
                MK_ENTER: begin
                    if (mn_stt == 2'd1 || mn_stt == 2'd2) begin
                        mn_lastv[{mn_cur, 2'b00} +: 4] <= mn_on;
                        if (mn_stt == 2'd2) begin mn_dir <= 1'b1; mn_eret <= S_M_STN_EAT; st <= S_M_SLIDE; end
                        else begin mn_eret <= S_M_PIS_EAT; st <= S_M_ACT; end
                    end else st <= S_M_EAT;                                              // can't be chosen: no sound
                end
                MK_ESC: begin mn_lastv[{mn_cur, 2'b00} +: 4] <= mn_on; menuactive <= 0; `MN_SND(SFX_SWTCHX, S_M_EAT) end
                MK_BKSP: begin
                    mn_lastv[{mn_cur, 2'b00} +: 4] <= mn_on;
                    if (mn_pv != MN_NONE) begin mn_cur <= mn_pv; mn_on <= mn_lastv[{mn_pv, 2'b00} +: 4]; `MN_SND(SFX_SWTCHN, S_M_EAT) end
                    else st <= S_M_EAT;
                end
                default: begin
                    if (mn_fnd[4]) begin mn_on <= mn_fnd[3:0]; `MN_SND(SFX_PSTOP, S_M_EAT) end
                    else st <= S_M_PASS;
                end
                endcase
            end
            // down / up: empty items are skipped, pstop for every step
            S_M_DN:  begin mn_on <= mn_dn1; `MN_SND(SFX_PSTOP, S_M_DN1) end
            S_M_DN1: if (mn_stt == 2'd3) st <= S_M_DN; else st <= S_M_EAT;
            S_M_UP:  begin mn_on <= mn_up1; `MN_SND(SFX_PSTOP, S_M_UP1) end
            S_M_UP1: if (mn_stt == 2'd3) st <= S_M_UP; else st <= S_M_EAT;
            // ---- sliders: view size, mouse speed, sound and music volume (return to mn_eret) ----
            S_M_SLIDE: begin
                if (mn_cur == MN_OPT && mn_on == 3) begin mn_scrsz <= mn_sl_new; fl_setsize <= 1'b1; end   // M_SizeDisplay
                else if (mn_cur == MN_OPT) mn_msens <= mn_sl_new;                                         // M_ChangeSensitivity
                else if (mn_on == 0) begin mn_sfxvol <= mn_sl_new; snd_SfxVolume <= {28'd0, mn_sl_new} << 3; end  // 11 §1
                else mn_musvol <= mn_sl_new;
                st <= mn_eret;
            end
            // ---- 10 §4.3 what an item does (return to mn_eret) ----
            S_M_ACT: begin
                case (mn_cur)
                MN_MAIN: case ((is_doom2 != 0 && mn_on == 4) ? 4'd5 : mn_on)
                         4'd0: st <= S_M_NEWG;
                         4'd1: begin `MN_SETUP(MN_OPT) st <= mn_eret; end
                         4'd2: st <= S_M_LOADG;
                         4'd3: st <= S_M_SAVEG;
                         4'd4: begin `MN_SETUP(((is_ultimate != 0) ? MN_READ2 : MN_READ1)) st <= mn_eret; end   // help pages
                         default: st <= S_M_QUIT;
                         endcase
                MN_EPI: begin                                                           // M_Episode
                    if (gamemode_edition == FL_EDITION_SHAREWARE && mn_on != 0) begin
                        `MN_SETUP(MN_READ1)
                        `MN_MSG(TXT_NOTE_SHAREWARE, 32'hFFFFFFFF, MR_NONE, 1'b0)
                    end else begin mn_epi <= mn_on[1:0]; `MN_SETUP(MN_NEWG) st <= mn_eret; end
                end
                MN_NEWG: begin                                                          // M_ChooseSkill
                    if (mn_on == 4) `MN_MSG(TXT_ASK_NIGHTMARE, 32'hFFFFFFFF, MR_NIGHTMARE, 1'b1)
                    else begin
                        fl_d_skill <= {28'd0, mn_on}; fl_d_episode <= {30'd0, mn_epi} + 1; fl_d_map <= 1; gameaction <= FL_GA_NEWGAME;
                        menuactive <= 0; st <= mn_eret;
                    end
                end
                MN_OPT: case (mn_on)
                        4'd0: st <= S_M_ENDG;
                        4'd1: st <= S_M_MSGS;
                        4'd2: st <= S_M_DETAIL;
                        4'd7: begin `MN_SETUP(MN_SND) st <= mn_eret; end
                        default: st <= mn_eret;
                        endcase
                MN_READ1: begin
                    if (is_doom2 != 0) `MN_SETUP(MN_MAIN) else `MN_SETUP(MN_READ2)      // M_FinishReadThis / M_ReadThis2
                    st <= mn_eret;
                end
                MN_READ2: begin `MN_SETUP(MN_MAIN) st <= mn_eret; end                 // M_FinishReadThis
                default: st <= mn_eret;
                endcase
            end
            S_M_NEWG: begin                                                             // M_NewGame
                if (netgame != 0 && demoplayback == 0) `MN_MSG(TXT_NOTE_NEW_GAME_IN_NETWORK_GAME, 32'hFFFFFFFF, MR_NONE, 1'b0)
                else begin
                    if (is_doom2 != 0) `MN_SETUP(MN_NEWG) else `MN_SETUP(MN_EPI)
                    st <= mn_eret;
                end
            end
            S_M_LOADG: begin                                                            // M_LoadGame
                if (netgame != 0) `MN_MSG(TXT_NOTE_LOAD_IN_NETWORK_GAME, 32'hFFFFFFFF, MR_NONE, 1'b0)
                else begin `MN_SETUP(MN_LOAD) st <= mn_eret; end
            end
            S_M_SAVEG: begin                                                            // M_SaveGame
                if (usergame == 0) `MN_MSG(TXT_NOTE_SAVE_WITHOUT_GAME, 32'hFFFFFFFF, MR_NONE, 1'b0)
                else if (gamestate != FL_GS_LEVEL) st <= mn_eret;
                else begin `MN_SETUP(MN_SAVE) st <= mn_eret; end
            end
            S_M_QUIT: `MN_MSG(mn_quit_txt(is_doom2 != 0, gametic[2:0]), TXT_QUIT_ENDING, MR_QUIT, 1'b1)   // M_QuitDOOM
            S_M_ENDG: begin                                                             // M_EndGame
                if (usergame == 0) `MN_SND(SFX_OOF, mn_eret)
                else if (netgame != 0) `MN_MSG(TXT_NOTE_END_NETWORK_GAME, 32'hFFFFFFFF, MR_NONE, 1'b0)
                else `MN_MSG(TXT_ASK_END_GAME, 32'hFFFFFFFF, MR_ENDGAME, 1'b1)
            end
            S_M_MSGS: begin                                                             // M_ChangeMessages
                showMessages <= (showMessages != 0) ? 0 : 1; message_dontfuckwithme <= 1;
                `MWR(fl_plp(consoleplayer) + P_MESSAGE, ((showMessages != 0) ? TXT_MESSAGES_OFF : TXT_MESSAGES_ON) + 1, mn_eret)
            end
            S_M_DETAIL: begin                                                           // M_ChangeDetail (only remembered)
                mn_detail <= ~mn_detail; fl_setsize <= 1'b1;
                `MWR(fl_plp(consoleplayer) + P_MESSAGE, (mn_detail ? TXT_HIGH_DETAIL : TXT_LOW_DETAIL) + 1, mn_eret)
            end
            S_M_QSAVE: begin                                                            // M_QuickSave: no slot is ever remembered
                if (usergame == 0) `MN_SND(SFX_OOF, mn_eret)
                else if (gamestate != FL_GS_LEVEL) st <= mn_eret;
                else begin `MN_OPEN `MN_SETUP(MN_SAVE) st <= mn_eret; end
            end
            S_M_QLOAD: begin                                                            // M_QuickLoad
                if (netgame != 0) `MN_MSG(TXT_NOTE_QUICKLOAD_IN_NETWORK_GAME, 32'hFFFFFFFF, MR_NONE, 1'b0)
                else `MN_MSG(TXT_NOTE_NO_QUICKSAVE_SLOT, 32'hFFFFFFFF, MR_NONE, 1'b0)
            end
            // ---- M_StartMessage: the text (and, for quit, an empty line and a second text) into mn_msg ----
            S_M_MB0: begin mn_bi <= 0; mn_hgt <= fl_fonth[15:0]; tx_txt <= mn_t1; tx_ret <= S_M_MB1; st <= S_TX_OPEN; end
            S_M_MB1: begin tx_ret <= S_M_MB2; st <= S_TX_GET; end
            S_M_MB2: begin
                if (tx_c == 0 || mn_bi >= 8'd252) begin
                    if (mn_t2 != 32'hFFFFFFFF && mn_bi < 8'd252) begin mn_msg[mn_bi] <= 8'd10; mn_bi <= mn_bi + 1; st <= S_M_MB3; end
                    else begin mn_msg[mn_bi] <= 8'd0; st <= mn_bret; end
                end else begin
                    mn_msg[mn_bi] <= tx_c; mn_bi <= mn_bi + 1;
                    if (tx_c == 8'd10) mn_hgt <= mn_hgt + fl_fonth[15:0];
                    st <= S_M_MB1;
                end
            end
            S_M_MB3: begin mn_msg[mn_bi] <= 8'd10; mn_bi <= mn_bi + 1; mn_hgt <= mn_hgt + fl_fonth[15:0] + fl_fonth[15:0]; st <= S_M_MB4; end
            S_M_MB4: begin tx_txt <= mn_t2; mn_t2 <= 32'hFFFFFFFF; tx_ret <= S_M_MB1; st <= S_TX_OPEN; end

            // =====================================================================================
            // M_StartControlPanel from the title loop (01 §2.2 step 3), no sound
            // =====================================================================================
            S_M_START: begin `MN_OPEN st <= S_FL_EV; end

            // =====================================================================================
            // M_Ticker: the skull (10 §4.1), every tic, menu open or not
            // =====================================================================================
            S_M_TICKER: begin
                if (mn_skcnt <= 4'd1) begin mn_skull <= ~mn_skull; mn_skcnt <= 4'd8; end
                else mn_skcnt <= mn_skcnt - 4'd1;
                `RET_LEAF;
            end

            // =====================================================================================
            // M_Drawer (10 §0.4 step 8, §4.1, §4.5): a note or question, else the open menu
            // =====================================================================================
            S_M_DRAW: begin
                if (!mn_msgon && menuactive == 0) st <= S_FL_DD_WIPE;
                else if (!mn_init) begin mn_g <= 1; st <= S_M_I1; end
                else if (!hu_init) begin hu_k <= 0; st <= S_M_F1; end
                else if (mn_msgon) st <= S_M_QD0;
                else begin mn_step <= 0; st <= S_M_MS; end
            end
            // ---- once: the menu graphics by name ----
            S_M_I1: begin wl_n0 <= mn_nm[31:0]; wl_n1 <= mn_nm[63:32]; `CALL(S_WCHECK, S_M_I2) end
            S_M_I2: begin
                if (rv0[31]) begin mn_ba[mn_g] <= 0; st <= S_M_I4; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_M_I3) end
            end
            S_M_I3: begin mn_ba[mn_g] <= rv0; st <= S_M_I4; end
            S_M_I4: begin
                if (mn_g == MG_LAST) begin mn_init <= 1'b1; st <= S_M_DRAW; end
                else begin mn_g <= mn_g + 1; st <= S_M_I1; end
            end
            // ---- once (if the message line hasn't done it yet): the font stcfn033..stcfn095 ----
            S_M_F1: begin wl_n0 <= hu_name[31:0]; wl_n1 <= hu_name[63:32]; `CALL(S_WCHECK, S_M_F2) end
            S_M_F2: begin
                if (rv0[31]) begin hu_ba[hu_k] <= 0; st <= S_M_F4; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_M_F3) end
            end
            S_M_F3: begin hu_ba[hu_k] <= rv0; st <= S_M_F4; end
            S_M_F4: begin
                if (hu_k == 62) begin hu_init <= 1'b1; st <= S_M_DRAW; end
                else begin hu_k <= hu_k + 1; st <= S_M_F1; end
            end
            // ---- what belongs to the menu as a whole (titles, settings, sliders, slots) ----
            S_M_MS: begin
                mn_step <= mn_step + 1; mn_pret <= S_M_MS; mn_thret <= S_M_MS; mn_popt <= 1'b0;
                case (mn_cur)
                MN_MAIN: if (mn_step == 0) begin mn_pg <= MG_DOOM; mn_px <= 94; mn_py <= 2; st <= S_M_PD; end
                         else st <= S_M_MI;
                MN_EPI:  if (mn_step == 0) begin mn_pg <= MG_EPISOD; mn_px <= 54; mn_py <= 38; st <= S_M_PD; end
                         else st <= S_M_MI;
                MN_NEWG: if (mn_step == 0) begin mn_pg <= MG_NEWG; mn_px <= 96; mn_py <= 14; st <= S_M_PD; end
                         else if (mn_step == 1) begin mn_pg <= MG_SKILL; mn_px <= 54; mn_py <= 38; st <= S_M_PD; end
                         else st <= S_M_MI;
                MN_OPT:  case (mn_step)
                         4'd0: begin mn_pg <= MG_OPTTTL; mn_px <= 108; mn_py <= 15; st <= S_M_PD; end
                         4'd1: begin mn_pg <= mn_detail ? MG_GDLOW : MG_GDHIGH; mn_px <= 235; mn_py <= 69; st <= S_M_PD; end
                         4'd2: begin mn_pg <= (showMessages != 0) ? MG_MSGON : MG_MSGOFF; mn_px <= 180; mn_py <= 53; st <= S_M_PD; end
                         4'd3: begin mn_thx <= 60; mn_thy <= 133; mn_thn <= 10; mn_thv <= {1'b0, mn_msens}; st <= S_M_TH; end
                         4'd4: begin mn_thx <= 60; mn_thy <= 101; mn_thn <= 9; mn_thv <= {1'b0, mn_scrsz}; st <= S_M_TH; end
                         default: st <= S_M_MI;
                         endcase
                MN_SND:  case (mn_step)
                         4'd0: begin mn_pg <= MG_SVOL; mn_px <= 60; mn_py <= 38; st <= S_M_PD; end
                         4'd1: begin mn_thx <= 80; mn_thy <= 80; mn_thn <= 16; mn_thv <= {1'b0, mn_sfxvol}; st <= S_M_TH; end
                         4'd2: begin mn_thx <= 80; mn_thy <= 112; mn_thn <= 16; mn_thv <= {1'b0, mn_musvol}; st <= S_M_TH; end
                         default: st <= S_M_MI;
                         endcase
                MN_LOAD, MN_SAVE:
                         case (mn_step)
                         4'd0: begin mn_pg <= (mn_cur == MN_LOAD) ? MG_LOADG : MG_SAVEG; mn_px <= 72; mn_py <= 28; st <= S_M_PD; end
                         4'd1: begin tx_xm <= 1'b0; tx_ptr <= TXT_EMPTY_SLOT; mn_bi <= 0; tx_ret <= S_M_ES1; st <= S_TX_GET; end  // not replaced by a patch
                         4'd2: begin mn_i <= 0; st <= S_M_SL0; end
                         default: st <= S_M_MI;
                         endcase
                MN_READ1: if (mn_step == 0) begin mn_pg <= (is_doom2 != 0) ? MG_HELP : MG_HELP2; mn_px <= 0; mn_py <= 0; st <= S_M_PD; end
                          else st <= S_M_MI;
                MN_READ2: if (mn_step == 0) begin mn_pg <= MG_HELP1; mn_px <= 0; mn_py <= 0; st <= S_M_PD; end
                          else st <= S_M_MI;
                default: st <= S_M_MI;
                endcase
            end
            // "empty slot" into the buffer
            S_M_ES1: begin
                mn_msg[mn_bi] <= tx_c;
                if (tx_c == 0) st <= S_M_MS;
                else begin mn_bi <= mn_bi + 1; tx_ret <= S_M_ES1; st <= S_TX_GET; end
            end
            // six slots: frame lsleft, 24 x lscntr, lsrght at y + 7, then the description at (80, y)
            S_M_SL0: begin
                mn_k2 <= 0; mn_pret <= S_M_SL1;
                if (mn_i == 6) st <= S_M_MS;
                else begin mn_pg <= MG_LSLEFT; mn_px <= 72; mn_py <= 16'sd61 + $signed({8'd0, mn_i, 4'd0}); st <= S_M_PD; end
            end
            S_M_SL1: begin
                if (mn_k2 == 24) begin mn_pg <= MG_LSRGHT; mn_px <= 272; mn_pret <= S_M_SL2; st <= S_M_PD; end
                else begin mn_pg <= MG_LSCNTR; mn_px <= 16'sd80 + $signed({8'd0, mn_k2, 3'd0}); mn_k2 <= mn_k2 + 1; mn_pret <= S_M_SL1; st <= S_M_PD; end
            end
            S_M_SL2: begin
                mn_di <= 0; mn_dx <= 80; mn_dx0 <= 80; mn_dy <= 16'sd54 + $signed({8'd0, mn_i, 4'd0}); mn_tnl <= 1'b1;
                mn_tret <= S_M_SL3; st <= S_M_TX;
            end
            S_M_SL3: begin mn_i <= mn_i + 1; st <= S_M_SL0; end
            // ---- the items from 0 on (a missing graphic is left out), then the skull ----
            S_M_MI: begin mn_i <= 0; st <= S_M_MI1; end
            S_M_MI1: begin
                if (mn_i == mn_n) begin
                    mn_pg <= mn_skull ? MG_SKULL2 : MG_SKULL1; mn_px <= mn_mx - 16'sd32;
                    mn_py <= mn_my - 16'sd5 + $signed({8'd0, mn_on, 4'd0}); mn_popt <= 1'b0; mn_pret <= S_FL_DD_WIPE; st <= S_M_PD;
                end else begin
                    mn_i <= mn_i + 1;
                    if (mn_gfx(mn_cur, mn_i, is_doom2 != 0) != 0) begin
                        mn_pg <= mn_gfx(mn_cur, mn_i, is_doom2 != 0); mn_px <= mn_mx; mn_py <= mn_my + $signed({8'd0, mn_i, 4'd0});
                        mn_popt <= 1'b1; mn_pret <= S_M_MI1; st <= S_M_PD;
                    end
                end
            end
            // ---- draw graphic mn_pg at (mn_px, mn_py), return to mn_pret ----
            S_M_PD: begin
                if (mn_ba[mn_pg] == 0) begin
                    if (mn_popt) st <= mn_pret;
                    else begin err_code <= 8'hE0; st <= S_HALT; end                     // missing graphic (10 §0.2)
                end else begin pd_ba <= mn_ba[mn_pg]; pd_x <= mn_px; pd_y <= mn_py; pd_flip <= 1'b0; pd_start <= 1'b1; st <= S_M_PD1; end
            end
            S_M_PD1: if (!pd_start && !pd_busy) begin
                if (pd_err) begin err_code <= 8'hE1; st <= S_HALT; end                  // not inside the picture (10 §0.2)
                else st <= mn_pret;
            end
            // ---- slider at (mn_thx, mn_thy), mn_thn steps, value mn_thv; return to mn_thret ----
            S_M_TH: begin mn_thk <= 0; mn_pg <= MG_THERML; mn_px <= mn_thx; mn_py <= mn_thy; mn_pret <= S_M_TH1; st <= S_M_PD; end
            S_M_TH1: begin
                if (mn_thk == mn_thn) begin
                    mn_pg <= MG_THERMR; mn_px <= mn_thx + 16'sd8 + $signed({8'd0, mn_thn, 3'd0}); mn_pret <= S_M_TH2; st <= S_M_PD;
                end else begin
                    mn_pg <= MG_THERMM; mn_px <= mn_thx + 16'sd8 + $signed({8'd0, mn_thk, 3'd0}); mn_thk <= mn_thk + 1; mn_pret <= S_M_TH1; st <= S_M_PD;
                end
            end
            S_M_TH2: begin mn_pg <= MG_THERMO; mn_px <= mn_thx + 16'sd8 + $signed({8'd0, mn_thv, 3'd0}); mn_pret <= mn_thret; st <= S_M_PD; end
            // ---- note or question: each line centered, the block centered at y = 100 ----
            S_M_QD0: begin mn_di <= 0; mn_dy <= 16'sd100 - (mn_hgt >>> 1); st <= S_M_QL; end
            S_M_QL: begin
                if (mn_mc == 0) st <= S_FL_DD_WIPE;
                else begin mn_dw <= 0; mn_dj <= mn_di; st <= S_M_QW; end
            end
            S_M_QW: begin                                                               // M_StringWidth of the line
                if (mn_mcj == 0 || mn_mcj == 8'd10) begin
                    mn_dx <= 16'sd160 - (mn_dw >>> 1); mn_dx0 <= 16'sd160 - (mn_dw >>> 1); mn_tnl <= 1'b0;
                    mn_tret <= S_M_QL2; st <= S_M_TX;
                end else if (mn_hasj) begin fl_rd_ba <= hu_ba[mn_gjd]; `CALL(S_FL_RD32, S_M_QWW) end
                else begin mn_dw <= mn_dw + 16'sd4; mn_dj <= mn_dj + 1; end
            end
            S_M_QWW: begin mn_dw <= mn_dw + $signed(rv0[15:0]); mn_dj <= mn_dj + 1; st <= S_M_QW; end
            S_M_QL2: begin
                if (mn_mc == 8'd10) begin mn_di <= mn_di + 1; mn_dy <= mn_dy + fl_fonth[15:0]; st <= S_M_QL; end
                else st <= S_FL_DD_WIPE;
            end
            // ---- M_WriteText from mn_msg[mn_di] at (mn_dx, mn_dy); return to mn_tret ----
            S_M_TX: begin
                if (mn_mc == 0) st <= mn_tret;
                else if (mn_mc == 8'd10) begin
                    if (mn_tnl) begin mn_dx <= mn_dx0; mn_dy <= mn_dy + 16'sd12; mn_di <= mn_di + 1; end
                    else st <= mn_tret;
                end else if (mn_hasg) begin mn_ch <= {2'b00, mn_gid}; fl_rd_ba <= hu_ba[mn_gid]; `CALL(S_FL_RD32, S_M_TX1) end
                else begin mn_dx <= mn_dx + 16'sd4; mn_di <= mn_di + 1; end
            end
            S_M_TX1: begin
                if (mn_dx + $signed(rv0[15:0]) > 16'sd320) st <= S_M_TXS;              // beyond column 320 ends the text
                else begin
                    pd_ba <= hu_ba[mn_ch[5:0]]; pd_x <= mn_dx; pd_y <= mn_dy; pd_flip <= 1'b0; pd_start <= 1'b1;
                    mn_dx <= mn_dx + $signed(rv0[15:0]); mn_di <= mn_di + 1; st <= S_M_TX2;
                end
            end
            S_M_TX2: if (!pd_start && !pd_busy) begin
                if (pd_err) begin err_code <= 8'hE1; st <= S_HALT; end
                else st <= S_M_TX;
            end
            S_M_TXS: begin                                                              // skip the rest of the text (line)
                if (mn_mc == 0 || (mn_mc == 8'd10 && !mn_tnl)) st <= mn_tret;
                else mn_di <= mn_di + 1;
            end
