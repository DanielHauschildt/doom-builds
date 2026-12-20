// e_flow_states.vh -- states of the flow area: g_game.c (tic, games, levels, rebirth, playback,
// title loop, intermission and finale tic logic), s_sound.c (sound logic), st_stuff.c (status bar
// face and message ticker) and the main loop of main.c (ch 01 §1.1, §2, §3, §7; ch 12 §3).
// State numbers: e_flow.vh.  Shared return state of the frames that hold only call_ret: S_FL_RETF.
            S_FL_RETF: st <= `FRAME_RET;

            // =====================================================================================
            // boot part of main.c: register start values (C initializers), D_IdentifyVersion (16 §16.2)
            // and the lumps the display needs.  Called by e_boot_states.vh after the header check.
            // =====================================================================================
            S_FL_BOOTINIT: begin
                `PUSHF(480'd0)
                // game.h "game setup / flow" block (g_game.c)
                is_doom2 <= 0; is_ultimate <= 0; gameskill <= 0; gameepisode <= 0; gamemap <= 0;
                netgame <= 0; deathmatch <= 0; respawnparm <= 0; respawnmonsters <= 0; fastparm <= 0; nomonsters <= 0;
                consoleplayer <= 0; displayplayer <= 0; gametic <= 0; leveltime <= 0; dbg_gametic <= 0;
                totalkills <= 0; totalitems <= 0; totalsecret <= 0;
                paused <= 0; menuactive <= 0; usergame <= 0; viewactive <= 0;
                gamestate <= FL_GS_DEMOSCREEN; gameaction <= FL_GA_NOTHING; demoplayback <= 0; demo_p <= 0; demo_end <= 0;
                secretexit <= 0; wminfo_next <= 0; wminfo_last <= 0; wminfo_didsecret <= 0;
                sky_texture <= 0; skyflatnum <= 0; nextmap_unchanged <= 0; lastnext_map <= 0; brain_switch <= 0;
                intermission_tics <= 0; finale_tics <= 0; demosequence <= 0; pagetic <= 0; levelstarttic <= 0;
                for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) input_cmd[fl_ii] <= 0;
                timelimit <= 0;                                   // NOTES.md: no -timer / -avg in the circuit
                // flow.h (g_game.c)
                gamemode_edition <= FL_EDITION_COMMERCIAL; netdemo <= 0; singledemo <= 0; advancedemo <= 0;
                quit_requested <= 0; demo_lump <= 32'hFFFFFFFF; wipegamestate <= FL_GS_DEMOSCREEN; page_lump <= 32'hFFFFFFFF;
                automapactive <= 0; wminfo_partime <= 0; wminfo_maxfrags <= 0; wminfo_maxkills <= 0;
                wminfo_maxitems <= 0; wminfo_maxsecret <= 0; wminfo_pnum <= 0; bodyqueslot <= 0; g_loading_level <= 0;
                levels_completed <= 0; quit_reason <= 0;
                wi_state <= 0; wi_spstate <= 0; wi_cntpause <= 0; wi_accelerate <= 0; wi_pointeron <= 0; wi_dofrags <= 0;
                wi_cnt <= 0; wi_cnt_time <= 0; wi_cnt_par <= 0; wi_epsd <= 0;
                for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) begin
                    wi_cnt_kills[fl_ii] <= 0; wi_cnt_items[fl_ii] <= 0; wi_cnt_secret[fl_ii] <= 0; wi_cnt_frags[fl_ii] <= 0;
                    wi_dm_totals[fl_ii] <= 0; wi_plyr_in[fl_ii] <= 0; wi_plyr_kills[fl_ii] <= 0; wi_plyr_items[fl_ii] <= 0;
                    wi_plyr_secret[fl_ii] <= 0; wi_plyr_time[fl_ii] <= 0;
                end
                for (fl_ii = 0; fl_ii < 16; fl_ii = fl_ii + 1) begin wi_dm_frags16[fl_ii] <= 0; wi_plyr_frags16[fl_ii] <= 0; end
                for (fl_ii = 0; fl_ii < 10; fl_ii = fl_ii + 1) begin wi_anim_ctr[fl_ii] <= 0; wi_anim_next[fl_ii] <= 0; end
                finalestage <= 0; finale_text <= 0; finale_flatidx <= 0;
                castnum <= 0; casttics <= 0; caststate <= 0; castdeath <= 0; castframes <= 0; castonmelee <= 0; castattacking <= 0;
                fl_savegameslot <= 0; fl_d_skill <= 0; fl_d_episode <= 0; fl_d_map <= 0; fl_demo_pending <= 0;
                for (fl_ii = 0; fl_ii < 32; fl_ii = fl_ii + 1) fl_bodyque[fl_ii] <= 0;
                // s_sound.c
                for (fl_ii = 0; fl_ii < 8; fl_ii = fl_ii + 1) begin
                    chan_origin[fl_ii] <= 0; chan_sfx[fl_ii] <= 0; chan_vol[fl_ii] <= 0; chan_sep[fl_ii] <= 0;
                    chan_pitch[fl_ii] <= 0; chan_endtic[fl_ii] <= 0;
                end
                snd_SfxVolume <= 64; mus_playing <= 0; mus_looping <= 0; mus_paused <= 0;
                // st_stuff.c
                st_faceindex <= 0; st_facecount <= 0; st_priority <= 0; st_lastattackdown <= 32'hFFFFFFFF;
                st_oldhealth <= 32'hFFFFFFFF; st_randomnumber <= 0; st_fragscount <= 0;
                for (fl_ii = 0; fl_ii < 9; fl_ii = fl_ii + 1) st_oldweaponsowned[fl_ii] <= 0;
                for (fl_ii = 0; fl_ii < 3; fl_ii = fl_ii + 1) st_keyboxes[fl_ii] <= 0;
                showMessages <= 1; message_on <= 0; message_counter <= 0; message_nottobeheard <= 0;
                message_dontfuckwithme <= 0; hu_msg_txt <= 32'hFFFFFFFF; hu_msg_arg <= 0;
                // main loop / display / input
                fl_tmr_run <= 1'b0; fl_steps_done <= 0; fl_kb_tail <= 0; fl_keydown <= 128'd0; fl_sendpause <= 1'b0;
                fl_turnheld <= 0; fl_cmd_n <= 0; fl_first <= 1'b0; fl_noinput <= 1'b0;
                fl_setsize <= 1'b1; fl_border <= 0; fl_oldgs <= 32'hFFFFFFFF; fl_vas <= 0; fl_menuas <= 0;
                fl_pal_cur <= 32'hFFFFFFFF;
                // D_IdentifyVersion (16 §16.2): no file name in the circuit, so the game is told by the
                // first lump named MAP01 or E1M1 (the C model's fallback; same result for freedoom1/2).
                fl_l <= 0; st <= S_FL_BI_SCAN;
            end
            S_FL_BI_SCAN: begin
                if (fl_l == numlumps) begin err_code <= 8'h60; st <= S_HALT; end   // "Unknown or invalid IWAD file."
                else `MRD((wad_dir >> 2) + (fl_l << 2) + 2, S_FL_BI_SCAN1)
            end
            S_FL_BI_SCAN1: begin fl_t <= mrd; `MRD((wad_dir >> 2) + (fl_l << 2) + 3, S_FL_BI_SCAN2) end
            S_FL_BI_SCAN2: begin
                if (fl_cutup({mrd, fl_t}) == fl_name("MAP01")) begin is_doom2 <= 1; st <= S_FL_BI_ED; end
                else if (fl_cutup({mrd, fl_t}) == fl_name("E1M1")) begin is_doom2 <= 0; st <= S_FL_BI_ED; end
                else begin fl_l <= fl_l + 1; st <= S_FL_BI_SCAN; end
            end
            S_FL_BI_ED: begin
                if (is_doom2) begin gamemode_edition <= FL_EDITION_COMMERCIAL; st <= S_FL_BI_ULT; end
                else begin wl_n0 <= fl_lo(fl_name("E4M1")); wl_n1 <= fl_hi(fl_name("E4M1")); `CALL(S_WCHECK, S_FL_BI_ED1) end
            end
            S_FL_BI_ED1: begin   // lump_counts: a lump that is the very first doesn't count (16 §16.2.2)
                if ($signed(rv0) > 0) begin gamemode_edition <= FL_EDITION_RETAIL; st <= S_FL_BI_ULT; end
                else begin wl_n0 <= fl_lo(fl_name("E3M1")); wl_n1 <= fl_hi(fl_name("E3M1")); `CALL(S_WCHECK, S_FL_BI_ED2) end
            end
            S_FL_BI_ED2: begin
                gamemode_edition <= ($signed(rv0) > 0) ? FL_EDITION_REGISTERED : FL_EDITION_SHAREWARE;
                st <= S_FL_BI_ULT;
            end
            S_FL_BI_ULT: begin
                // 16 §16.2.3; the recordings' version only gives a warning in the C model (not modelled here)
                is_ultimate <= (!is_doom2 && gamemode_edition == FL_EDITION_RETAIL) ? 1 : 0;
                // 01 §2.1: a Doom II game file without MAP01 ignores all input
                if (is_doom2) begin wl_n0 <= fl_lo(fl_name("MAP01")); wl_n1 <= fl_hi(fl_name("MAP01")); `CALL(S_WCHECK, S_FL_BI_M01) end
                else st <= S_FL_BI_CM;
            end
            S_FL_BI_M01: begin fl_noinput <= rv0[31]; st <= S_FL_BI_CM; end
            S_FL_BI_CM: begin wl_n0 <= fl_lo(fl_name("COLORMAP")); wl_n1 <= fl_hi(fl_name("COLORMAP")); `CALL(S_WCHECK, S_FL_BI_CM1) end
            S_FL_BI_CM1: begin
                if (rv0[31]) begin err_code <= 8'h61; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_FL_BI_CM2) end
            end
            S_FL_BI_CM2: begin fl_colormap_ba <= rv0; wl_n0 <= fl_lo(fl_name("STCFN033")); wl_n1 <= fl_hi(fl_name("STCFN033")); `CALL(S_WCHECK, S_FL_BI_FH) end
            S_FL_BI_FH: begin
                if (rv0[31]) begin err_code <= 8'h62; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_FL_BI_FH1) end
            end
            S_FL_BI_FH1: begin fl_rd_ba <= rv0; `CALL(S_FL_RD32, S_FL_BI_FH2) end
            S_FL_BI_FH2: begin   // font height = height of '!' (10 §0.3)
                fl_fonth <= {{16{rv0[31]}}, rv0[31:16]};
                wl_n0 <= fl_lo(fl_name("M_PAUSE")); wl_n1 <= fl_hi(fl_name("M_PAUSE")); `CALL(S_WCHECK, S_FL_BI_MP)
            end
            S_FL_BI_MP: begin
                if (rv0[31]) begin err_code <= 8'h63; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_FL_BI_MP1) end
            end
            S_FL_BI_MP1: begin fl_mpause_ba <= rv0; `POPF(S_FL_RETF) end

            // ---- main.c after the tables: players, the beginning (01 §1.1 step 5), the loop ----
            S_FL_MAIN: begin fl_k <= 0; st <= S_FL_MAIN1; end
            S_FL_MAIN1: begin
                if (fl_k == 4) st <= S_FL_MAIN2;
                else begin fl_k <= fl_k + 1; `MWR(fl_plp(fl_k) + P_INDEX, fl_k, S_FL_MAIN1) end
            end
            S_FL_MAIN2: `MWR(fl_plp(0) + P_INGAME, 32'd1, S_FL_MAIN3)    // single computer: player 0, local
            S_FL_MAIN3: begin
                consoleplayer <= 0; displayplayer <= 0;
                `CALL(S_D_STARTTITLE, S_FL_LOOP)                        // no -playdemo: the title loop
            end

            // =====================================================================================
            // Main loop (01 §3.5).  A time step every TIC_CYCLES clocks (counter in e_flow.vh).  At each
            // service point (NetUpdate) every new time step handles the waiting key reports (§2.2) and
            // makes one command (§2.5) unless 3 already wait (time beyond that is lost).  Then: wait
            // until a command waits, run one tic per waiting command, S_UpdateSounds, draw the picture.
            // The first group of tics draws no picture.
            // =====================================================================================
            S_FL_LOOP: begin fl_tmr_run <= 1'b1; fl_steps_done <= 0; fl_first <= 1'b1; st <= S_FL_TRY; end
            S_FL_TRY:  `CALL(S_FL_NETUPD, S_FL_TRY1)
            S_FL_TRY1: begin
                if (fl_cmd_n == 0) st <= S_FL_TRY;                          // 1. wait for the next time step
                else begin fl_runcnt <= fl_cmd_n; st <= S_FL_RUN; end
            end
            S_FL_RUN: begin                                              // 2. one tic per waiting command
                input_cmd[0] <= fl_cmdq_f[0]; input_cmd[1] <= fl_cmdq_s[0]; input_cmd[2] <= fl_cmdq_t[0]; input_cmd[3] <= fl_cmdq_b[0];
                fl_cmdq_f[0] <= fl_cmdq_f[1]; fl_cmdq_s[0] <= fl_cmdq_s[1]; fl_cmdq_t[0] <= fl_cmdq_t[1]; fl_cmdq_b[0] <= fl_cmdq_b[1];
                fl_cmdq_f[1] <= fl_cmdq_f[2]; fl_cmdq_s[1] <= fl_cmdq_s[2]; fl_cmdq_t[1] <= fl_cmdq_t[2]; fl_cmdq_b[1] <= fl_cmdq_b[2];
                fl_cmd_n <= fl_cmd_n - 1;
                `CALL(S_M_TICKER, S_FL_RUN0)                                 // M_Ticker, then G_Ticker
            end
            S_FL_RUN0: `CALL(S_G_TICKER, S_FL_RUN1)
            S_FL_RUN1: begin
                if (quit_requested) st <= S_FL_QUIT;
                else if (fl_runcnt == 1) st <= S_FL_SND;
                else begin fl_runcnt <= fl_runcnt - 1; st <= S_FL_RUN; end
            end
            S_FL_SND: begin                                              // 3. sounds for the local player
                if (gamestate == FL_GS_LEVEL) `MRD(fl_plp(consoleplayer) + P_MO, S_FL_SND1)
                else begin S_UpdateSounds_listener <= 0; `CALL(S_S_UPDATESOUNDS, S_FL_DISP) end
            end
            S_FL_SND1: begin S_UpdateSounds_listener <= mrd; `CALL(S_S_UPDATESOUNDS, S_FL_DISP) end
            S_FL_DISP: begin                                             // 4. the picture
                if (fl_first) begin fl_first <= 1'b0; st <= S_FL_TRY; end
                else `CALL(S_D_DISPLAY, S_FL_TRY)
            end
            S_FL_QUIT: st <= S_FL_QUIT;                                  // end of -playdemo (never in the circuit)

            // ---- NetUpdate (leaf): new time steps -> events + commands ----
            S_FL_NETUPD: begin fl_nu_n <= fl_steps_total - fl_steps_done; fl_steps_done <= fl_steps_total; st <= S_FL_NU1; end
            S_FL_NU1: begin
                if (fl_nu_n == 0) `RET_LEAF;
                else st <= S_FL_EV;
            end
            S_FL_EV: begin
                if (fl_kb_tail == fl_kb_head) st <= S_FL_BUILD;
                else begin
                    fl_ev <= {fl_kb_ring[fl_kb_tail][8], ((fl_kb_ring[fl_kb_tail][7:0] == 8'd42) ? 8'd54 : fl_kb_ring[fl_kb_tail][7:0])};  // both Shift keys are one
                    fl_kb_tail <= fl_kb_tail + 1'b1; st <= S_FL_EV1;
                end
            end
            S_FL_EV1: begin   // 01 §2.2 who gets a report: 1. the menu sees every report first (e_menu_states.vh)
                if (fl_noinput) st <= S_FL_EV;
                else st <= S_M_RESP;
            end
            S_FL_EV2: begin
                if (gamestate == FL_GS_LEVEL && fl_ev[8] && fl_ev[7:0] == FL_KEY_F12 && (singledemo || !deathmatch)) begin
                    fl_dp <= displayplayer; st <= S_FL_F12;               // 2. F12: next viewed player (§2.3)
                end else if (gameaction == FL_GA_NOTHING && !singledemo && (demoplayback || gamestate == FL_GS_DEMOSCREEN)) begin
                    // 3. title loop: a key going down opens the menu (M_StartControlPanel)
                    if (fl_ev[8]) st <= S_M_START; else st <= S_FL_EV;
                end else begin
                    // 4. chat (Enter), cheats (01 §9), automap in a level: e_am_states.vh, back here with am_pass set
                    if (gamestate == FL_GS_LEVEL && !am_pass) st <= S_AM_RESP;
                    else begin
                    am_pass <= 1'b0;
                    if (gamestate == FL_GS_FINALE && finalestage == 2 && fl_ev[8]) st <= S_FCAST_KEY;   // 5. cast keys (e_melt_states.vh)
                    else begin
                    if (fl_ev[8]) begin                                   // 6. the player's controls
                        if (fl_ev[7:0] == FL_KEY_PAUSE) fl_sendpause <= 1'b1;
                        else if (!fl_ev[7]) fl_keydown[fl_ev[6:0]] <= 1'b1;
                    end else if (!fl_ev[7]) fl_keydown[fl_ev[6:0]] <= 1'b0;
                    st <= S_FL_EV;
                    end
                    end
                end
            end
            S_FL_F12: begin
                fl_dp <= (fl_dp + 1) & 3;
                if (((fl_dp + 1) & 3) == consoleplayer) begin displayplayer <= (fl_dp + 1) & 3; st <= S_FL_EV; end
                else `MRD(fl_plp((fl_dp + 1) & 3) + P_INGAME, S_FL_F12_1)
            end
            S_FL_F12_1: begin
                if (mrd != 0) begin displayplayer <= fl_dp; st <= S_FL_EV; end
                else st <= S_FL_F12;
            end
            // G_BuildTiccmd (01 §2.5), keyboard only, default keys (01 §8.2)
            S_FL_BUILD: begin
                if (fl_cmd_n >= 3) `RET_LEAF;                               // more than 2 wait: the rest is lost
                else begin
                    // step 2: how long a turn is held (tics per command = 1)
                    fl_turnheld <= (fl_keydown[FL_KEY_RIGHT] || fl_keydown[FL_KEY_LEFT]) ? fl_turnheld + 1 : 0;
                    st <= S_FL_BUILD1;
                end
            end
            S_FL_BUILD1: begin
                fl_cmdq_f[fl_cmd_n] <= fl_bc_fwd; fl_cmdq_s[fl_cmd_n] <= fl_bc_side; fl_cmdq_t[fl_cmd_n] <= fl_bc_turn;
                fl_cmdq_b[fl_cmd_n] <= fl_sendpause ? 32'd129 : fl_bc_buttons;   // step 13: pause asked for
                fl_sendpause <= 1'b0;
                fl_cmd_n <= fl_cmd_n + 1; fl_nu_n <= fl_nu_n - 1; st <= S_FL_NU1;
            end

            // =====================================================================================
            // D_Display (01 §3.5 step 4, 10 §0.4): one picture.  RPARAM commands to the renderer,
            // the title page with the picture unit, palette, melt display draws, copy to the display.
            // =====================================================================================
            S_D_DISPLAY: begin
                `PUSHF(480'd0)
                if (fl_setsize) begin fl_setsize <= 1'b0; fl_border <= 3; fl_oldgs <= 32'hFFFFFFFF; end  // step 1 (09 §14.1)
                fl_wipe <= (gamestate != wipegamestate);                 // step 2: melt (10 §7)
                wipegamestate <= gamestate;
                st <= S_FL_DD1;
            end
            S_FL_DD1: begin
                if (gamestate == FL_GS_LEVEL) begin   // while the game clock is 0 a level draws nothing
                    if (gametic != 0 && automapactive == 0) begin fl_row <= 0; st <= S_FL_DD_ER; end
                    else if (gametic != 0) st <= S_AM_DRAW;   // automap (10 §3, e_am_states.vh), then status bar and messages
                    else st <= S_FL_DD_PAL;
                end else if (gamestate == FL_GS_DEMOSCREEN) begin wl_lump <= page_lump; `CALL(S_WPOS, S_FL_DD_PG) end
                else st <= S_WI_DRAW;     // intermission (10 §5) and finale (10 §6) drawing: e_wi_states.vh
            end
            S_FL_DD_PG: begin pd_ba <= rv0; pd_x <= 0; pd_y <= 0; pd_flip <= 1'b0; pd_start <= 1'b1; st <= S_FL_DD_PG1; end
            S_FL_DD_PG1: if (!pd_start && !pd_busy) begin
                if (pd_err) begin err_code <= 8'h6F; st <= S_HALT; end
                else st <= S_FL_DD_PAL;
            end
            // step 3 (10 §0.5 behind texts): message line (row 0) and chat line (row fonth+1), each
            // fonth+1 rows, outside the view (setblocks 9, high detail: x 16..303, y 12..155)
            S_FL_DD_ER: begin
                if ($signed(fl_row) > $signed(fl_fonth + fl_fonth + 1)) begin fl_rp_cmd <= 0; `CALL(S_FL_RCMD, S_SB) end  // step 4: the view
                else if ($signed(fl_row) < FL_VW_Y || $signed(fl_row) >= FL_VW_Y + FL_VW_H) begin
                    fl_rp_cmd <= 2; fl_rp_a0 <= fl_row * 320; fl_rp_a1 <= 320; `CALL(S_FL_RCMD, S_FL_DD_ER3)
                end else begin
                    fl_rp_cmd <= 2; fl_rp_a0 <= fl_row * 320; fl_rp_a1 <= FL_VW_X; `CALL(S_FL_RCMD, S_FL_DD_ER2)
                end
            end
            S_FL_DD_ER2: begin fl_rp_cmd <= 2; fl_rp_a0 <= fl_row * 320 + FL_VW_X + FL_VW_W; fl_rp_a1 <= FL_VW_X; `CALL(S_FL_RCMD, S_FL_DD_ER3) end
            S_FL_DD_ER3: begin fl_row <= fl_row + 1; st <= S_FL_DD_ER; end
            // step 5: palette.  TODO(flow-rtl): 10 §1.5 palette of the level (pain, bonus, suit) -- 0 for now
            S_FL_DD_PAL: begin
                if (gamestate == FL_GS_LEVEL) st <= S_SBP;                    // 10 §1.5 level palette (e_sbar_states.vh)
                else if (fl_pal_cur != 0) begin fl_pal_cur <= 0; pal_sel <= 0; `CALL(S_PAL, S_FL_DD_BRD) end
                else st <= S_FL_DD_BRD;
            end
            // step 6: view border (09 §14.1)
            S_FL_DD_BRD: begin
                if (gamestate == FL_GS_LEVEL && fl_oldgs != FL_GS_LEVEL) fl_vas <= 0;
                st <= S_FL_DD_BRD1;
            end
            S_FL_DD_BRD1: begin
                if (gamestate == FL_GS_LEVEL && automapactive == 0) begin    // view narrower than 320
                    if (menuactive != 0 || fl_menuas != 0 || fl_vas == 0 || fl_border != 0) begin
                        fl_border <= ((menuactive != 0 || fl_menuas != 0 || fl_vas == 0) ? 3 : fl_border) - 1;
                        fl_rp_cmd <= 1; `CALL(S_FL_RCMD, S_FL_DD_BRD2)
                    end else st <= S_FL_DD_BRD2;
                end else st <= S_FL_DD_BRD2;
            end
            S_FL_DD_BRD2: begin
                fl_menuas <= menuactive; fl_vas <= viewactive; fl_oldgs <= gamestate;
                if (paused != 0) begin                                    // step 7: m_pause
                    pd_ba <= fl_mpause_ba; pd_x <= FL_VW_X + (FL_VW_W - 68) / 2; pd_y <= automapactive ? 4 : FL_VW_Y + 4;
                    pd_flip <= 1'b0; pd_start <= 1'b1; st <= S_FL_DD_PS;
                end else begin ml_mask_en <= fl_wipe; st <= S_M_DRAW; end   // melt: the menu's pixels (e_melt_states.vh)
            end
            S_FL_DD_PS: if (!pd_start && !pd_busy) begin
                if (pd_err) begin err_code <= 8'h70; st <= S_HALT; end
                else begin ml_mask_en <= fl_wipe; st <= S_M_DRAW; end
            end
            // step 8: menu drawing in e_menu_states.vh (S_M_DRAW, then S_FL_DD_WIPE).  Melt: 320 display draws after the new picture (09 §14.2).
            // The melt itself (draws, bands, no tics during the melt): e_melt_states.vh.
            S_FL_DD_WIPE: begin
                ml_mask_en <= 1'b0;
                // help page drawn in this picture / the one before (10 §1.2 complete drawing, e_sbar_states.vh)
                sb_hs1 <= (menuactive != 0 && !mn_msgon && (mn_cur == MN_READ1 || mn_cur == MN_READ2)); sb_hs2 <= sb_hs1;
                if (fl_wipe) st <= S_MELT_START;
                else st <= S_FL_DD_COPY;
            end
            S_FL_DD_W1: begin
                if (fl_k == 320) st <= S_FL_DD_COPY;
                else begin `M_RANDOM_STEP; fl_k <= fl_k + 1; end
            end
            S_FL_DD_COPY: begin copy_start <= 1'b1; st <= S_FL_DD_COPY1; end
            S_FL_DD_COPY1: if (!copy_start && !copy_busy) `POPF(S_FL_RETF)

            // ---- renderer command (leaf): RPARAM block, start pulse, wait until done ----
            S_FL_RCMD: begin fl_rp_i <= 0; st <= S_FL_RCMD1; end
            S_FL_RCMD1: begin
                if (fl_rp_i == 14) begin r_start <= 1'b1; st <= S_FL_RCMD2; end
                else begin fl_rp_i <= fl_rp_i + 1; `MWR(RPARAM_BASE + fl_rp_i, fl_rp_word(fl_rp_i), S_FL_RCMD1) end
            end
            S_FL_RCMD2: if (!r_start && !r_busy) `RET_LEAF;

            // ---- 32 bits little-endian at any byte address (leaf): fl_rd_ba -> rv0 ----
            S_FL_RD32: `MRD(fl_rd_ba >> 2, S_FL_RD32_1)
            S_FL_RD32_1: begin
                fl_rd_w0 <= mrd;
                if (fl_rd_ba[1:0] == 2'd0) begin rv0 <= mrd; `RET_LEAF; end
                else `MRD((fl_rd_ba >> 2) + 1, S_FL_RD32_2)
            end
            S_FL_RD32_2: begin rv0 <= {mrd, fl_rd_w0} >> {fl_rd_ba[1:0], 3'b000}; `RET_LEAF; end

            // =====================================================================================
            // G_Ticker (01 §3.1 steps 2..8)
            // =====================================================================================
            S_G_TICKER: begin
                `PUSHF(480'd0)
`ifndef SYNTHESIS
                if (wid_sim_exitat != 0 && leveltime == wid_sim_exitat && gamestate == FL_GS_LEVEL && demoplayback == 0) begin
                    secretexit <= wid_sim_secret; gameaction <= FL_GA_COMPLETED;   // test hook +exitat (e_wi.vh)
                end
                if (wid_sim_map != 0 && !wid_sim_go && gameaction == FL_GA_NOTHING && !advancedemo) begin   // test hook +map: start a game
                    wid_sim_go <= 1'b1; fl_d_skill <= 2; fl_d_episode <= 1; fl_d_map <= 1; gameaction <= FL_GA_NEWGAME;
                end
`endif
                if (advancedemo) `CALL(S_D_DOADVANCEDEMO, S_FL_GT1)      // step 2
                else st <= S_FL_GT1;
            end
            S_FL_GT1: begin fl_gt_i <= 0; st <= S_FL_GT2; end
            // step 3: rebirth, in number order
            S_FL_GT2: begin
                if (fl_gt_i == 4) st <= S_FL_GT5;
                else `MRD(fl_plp(fl_gt_i) + P_INGAME, S_FL_GT3)
            end
            S_FL_GT3: begin
                if (mrd == 0) begin fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT2; end
                else `MRD(fl_plp(fl_gt_i) + P_STATE, S_FL_GT4)
            end
            S_FL_GT4: begin
                fl_gt_i <= fl_gt_i + 1;
                if (mrd == FL_PST_REBORN) begin fl_gdr_p <= fl_gt_i; `CALL(S_FL_DOREBORN, S_FL_GT2) end
                else st <= S_FL_GT2;
            end
            // step 4: pending changes (01 §3.2)
            S_FL_GT5: begin
                case (gameaction)
                    FL_GA_NOTHING:    begin fl_gt_i <= 0; st <= S_FL_GT10; end
                    FL_GA_LOADLEVEL:  `CALL(S_G_DOLOADLEVEL, S_FL_GT5)
                    FL_GA_NEWGAME:    `CALL(S_FL_DONEWGAME, S_FL_GT5)
                    FL_GA_LOADGAME:   begin err_code <= 8'h6C; st <= S_HALT; end   // TODO(flow): loading not modelled
                    FL_GA_SAVEGAME:   begin gameaction <= FL_GA_NOTHING;              // TODO(flow): no file written
                                         `MWR(fl_plp(consoleplayer) + P_MESSAGE, TXT_GAME_SAVED + 1, S_FL_GT5) end
                    FL_GA_PLAYDEMO:   `CALL(S_FL_DOPLAYDEMO, S_FL_GT5)
                    FL_GA_COMPLETED:  `CALL(S_FL_DOCOMPLETED, S_FL_GT5)
                    FL_GA_VICTORY:    `CALL(S_FL_FSTART, S_FL_GT5)
                    FL_GA_WORLDDONE:  `CALL(S_FL_DOWORLDDONE, S_FL_GT5)
                    FL_GA_SCREENSHOT: begin gameaction <= FL_GA_NOTHING;
                                         `MWR(fl_plp(consoleplayer) + P_MESSAGE, TXT_SCREENSHOT + 1, S_FL_GT5) end
                    default:       begin gameaction <= FL_GA_NOTHING; st <= S_FL_GT5; end
                endcase
            end
            // step 5: commands (01 §3.3)
            S_FL_GT10: begin
                if (fl_gt_i == 4) begin fl_gt_i <= 0; st <= S_FL_GT20; end
                else `MRD(fl_plp(fl_gt_i) + P_INGAME, S_FL_GT11)
            end
            S_FL_GT11: begin
                if (mrd == 0) begin fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT10; end
                else `MWR(fl_plp(fl_gt_i) + P_CMD_FWD, (fl_gt_i == consoleplayer) ? input_cmd[0] : 32'd0, S_FL_GT12)
            end
            S_FL_GT12: `MWR(fl_plp(fl_gt_i) + P_CMD_SIDE, (fl_gt_i == consoleplayer) ? input_cmd[1] : 32'd0, S_FL_GT13)
            S_FL_GT13: `MWR(fl_plp(fl_gt_i) + P_CMD_TURN, (fl_gt_i == consoleplayer) ? input_cmd[2] : 32'd0, S_FL_GT14)
            S_FL_GT14: `MWR(fl_plp(fl_gt_i) + P_CMD_BUTTONS, (fl_gt_i == consoleplayer) ? input_cmd[3] : 32'd0, S_FL_GT15)
            S_FL_GT15: begin   // 2. playback: G_ReadDemoTiccmd (12 §3.2, §1.3)
                if (!demoplayback) st <= S_FL_GT18;
                else if (demo_p + 4 > demo_end) `CALL(S_FL_CHECKDEMO, S_FL_GT_CDS1)
                else begin fl_rd_ba <= demo_p; `CALL(S_FL_RD32, S_FL_GT16) end
            end
            S_FL_GT16: begin
                if (rv0[7:0] == 8'h80) `CALL(S_FL_CHECKDEMO, S_FL_GT_CDS1)
                else begin fl_gt_cmd <= rv0; `MWR(fl_plp(fl_gt_i) + P_CMD_FWD, {{24{rv0[7]}}, rv0[7:0]}, S_FL_GT17) end
            end
            S_FL_GT17: `MWR(fl_plp(fl_gt_i) + P_CMD_SIDE, {{24{fl_gt_cmd[15]}}, fl_gt_cmd[15:8]}, S_FL_GT17A)
            S_FL_GT17A: `MWR(fl_plp(fl_gt_i) + P_CMD_TURN, {{16{fl_gt_cmd[23]}}, fl_gt_cmd[23:16], 8'd0}, S_FL_GT17B)
            S_FL_GT17B: begin demo_p <= demo_p + 4; `MWR(fl_plp(fl_gt_i) + P_CMD_BUTTONS, {24'd0, fl_gt_cmd[31:24]}, S_FL_GT18) end
            S_FL_GT_CDS1: begin
                if (quit_requested) st <= S_FL_GT_EXIT;                 // -playdemo ends here (tic not counted)
                else st <= S_FL_GT18;
            end
            S_FL_GT18: `MRD(fl_plp(fl_gt_i) + P_INGAME, S_FL_GT19)
            S_FL_GT19: begin
                if (mrd == 0) begin fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT10; end
                else `MRD(fl_plp(fl_gt_i) + P_CMD_FWD, S_FL_GT19A)
            end
            S_FL_GT19A: begin   // 3. turbo warning
                if ($signed(mrd) > 50) `MWR(fl_plp(fl_gt_i) + P_TURBOMARK, 32'd1, S_FL_GT19B)
                else st <= S_FL_GT19B;
            end
            S_FL_GT19B: begin
                if (gametic[4:0] == 5'd0 && gametic[6:5] == fl_gt_i[1:0]) `MRD(fl_plp(fl_gt_i) + P_TURBOMARK, S_FL_GT19C)
                else begin fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT10; end
            end
            S_FL_GT19C: begin
                if (mrd != 0) `MWR(fl_plp(consoleplayer) + P_MESSAGE, TXT_TURBO + 1, S_FL_GT19D)
                else begin fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT10; end
            end
            S_FL_GT19D: `MWR(fl_plp(consoleplayer) + P_MSGARG, fl_turbo_name(fl_gt_i), S_FL_GT19E)
            S_FL_GT19E: begin fl_gt_i <= fl_gt_i + 1; `MWR(fl_plp(fl_gt_i) + P_TURBOMARK, 32'd0, S_FL_GT10) end
            // step 6: pause and save buttons (01 §3.4)
            S_FL_GT20: begin
                if (fl_gt_i == 4) st <= S_FL_GT30;
                else `MRD(fl_plp(fl_gt_i) + P_INGAME, S_FL_GT21)
            end
            S_FL_GT21: begin
                if (mrd == 0) begin fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT20; end
                else `MRD(fl_plp(fl_gt_i) + P_CMD_BUTTONS, S_FL_GT22)
            end
            S_FL_GT22: begin
                if (mrd[7]) begin
                    if (mrd[1:0] == 2'd1) begin
                        if (paused == 0) begin paused <= 1; if (mus_playing != 0 && mus_paused == 0) mus_paused <= 1; end   // S_PauseSound
                        else begin paused <= 0; if (mus_playing != 0 && mus_paused != 0) mus_paused <= 0; end            // S_ResumeSound
                    end else if (mrd[1:0] == 2'd2) begin
                        fl_savegameslot <= (mrd & 32'h1c) >> 2; gameaction <= FL_GA_SAVEGAME;
                    end
                end
                fl_gt_i <= fl_gt_i + 1; st <= S_FL_GT20;
            end
            // step 7: the phase does its work
            S_FL_GT30: begin
                case (gamestate)
                    FL_GS_LEVEL:        `CALL(S_G_LEVELRUNS, S_FL_GT31)
                    FL_GS_INTERMISSION: `CALL(S_FL_WITICKER, S_FL_GT40)
                    FL_GS_FINALE:       `CALL(S_FL_FTICKER, S_FL_GT40)
                    FL_GS_DEMOSCREEN:   begin   // D_PageTicker (01 §7)
                        pagetic <= pagetic - 1;
                        if ($signed(pagetic - 1) < 0) advancedemo <= 1;
                        st <= S_FL_GT40;
                    end
                    default:         st <= S_FL_GT40;
                endcase
            end
            S_FL_GT31: begin
                if (rv0 != 0) `CALL(S_P_TICKER, S_FL_GT32)
                else st <= S_FL_GT32;
            end
            S_FL_GT32: `CALL(S_ST_TICKER, S_AM_GT)                      // then AM_Ticker (e_am_states.vh), back to S_FL_GT33
            S_FL_GT33: `CALL(S_HU_TICKER, S_FL_GT40)
            S_FL_GT40: begin gametic <= gametic + 1; dbg_gametic <= gametic + 1; st <= S_FL_GT_EXIT; end   // step 8
            S_FL_GT_EXIT: `POPF(S_FL_RETF)

            // ---- G_LevelRuns (01 §3.1 "the level" steps 1-2), leaf -> rv0 ----
            S_G_LEVELRUNS: begin
                if (paused != 0) begin rv0 <= 0; `RET_LEAF; end
                else if (menuactive != 0 && netgame == 0 && demoplayback == 0) `MRD(fl_plp(consoleplayer) + P_VIEWZ, S_FL_LR1)
                else begin rv0 <= 1; `RET_LEAF; end
            end
            S_FL_LR1: begin rv0 <= (mrd != 1) ? 0 : 1; `RET_LEAF; end

            // =====================================================================================
            // 04 §7.4 G_PlayerReborn (leaf)
            // =====================================================================================
            S_G_PLAYERREBORN: begin fl_pr_pl <= fl_plp(G_PlayerReborn_p); fl_pr_k <= 0; st <= S_FL_PR1; end
            S_FL_PR1: begin
                if (fl_pr_k == 10) begin fl_pr_k <= 0; st <= S_FL_PR3; end
                else `MRD(fl_pr_pl + fl_gpr_ofs(fl_pr_k), S_FL_PR2)
            end
            S_FL_PR2: begin fl_pr_v[fl_pr_k] <= mrd; fl_pr_k <= fl_pr_k + 1; st <= S_FL_PR1; end
            S_FL_PR3: begin   // everything else becomes 0
                if (fl_pr_k == PLAYER_SIZE) begin fl_pr_k <= 0; st <= S_FL_PR4; end
                else begin fl_pr_k <= fl_pr_k + 1; `MWR(fl_pr_pl + fl_pr_k, 32'd0, S_FL_PR3) end
            end
            S_FL_PR4: begin   // frags, kills, items, secrets, in game, index, turbo mark stay
                if (fl_pr_k == 10) begin fl_pr_k <= 0; st <= S_FL_PR5; end
                else begin fl_pr_k <= fl_pr_k + 1; `MWR(fl_pr_pl + fl_gpr_ofs(fl_pr_k), fl_pr_v[fl_pr_k], S_FL_PR4) end
            end
            S_FL_PR5: begin   // starting values
                if (fl_pr_k == 13) `RET_LEAF;
                else begin fl_pr_k <= fl_pr_k + 1; `MWR(fl_pr_pl + fl_gpr_cofs(fl_pr_k), fl_gpr_cval(fl_pr_k), S_FL_PR5) end
            end

            // =====================================================================================
            // 04 §7.2 / §7.3 G_CheckSpot -> rv0
            // =====================================================================================
            S_G_CHECKSPOT: begin
                `PUSHF({G_CheckSpot_playernum, G_CheckSpot_mthing, fl_gcs_x, fl_gcs_y, fl_gcs_mo, fl_gcs_i, 288'd0})
                `MRD(G_CheckSpot_mthing + ST_X, S_FL_CS1)
            end
            S_FL_CS1: begin fl_gcs_x <= mrd << 16; `MRD(G_CheckSpot_mthing + ST_Y, S_FL_CS2) end
            S_FL_CS2: begin fl_gcs_y <= mrd << 16; `MRD(fl_plp(G_CheckSpot_playernum) + P_MO, S_FL_CS3) end
            S_FL_CS3: begin
                fl_gcs_mo <= mrd;
                if (mrd == 0) begin fl_gcs_i <= 0; st <= S_FL_CS_L; end      // 04 §7.3: level being loaded
                else begin
                    P_CheckPosition_mo <= mrd; P_CheckPosition_x <= fl_gcs_x; P_CheckPosition_y <= fl_gcs_y;
                    `CALL(S_P_CHECKPOSITION, S_FL_CS10)                  // step 1
                end
            end
            S_FL_CS_L: begin
                if (fl_gcs_i == G_CheckSpot_playernum) begin rv0 <= 1; st <= S_FL_CS_EXIT; end
                else `MRD(fl_plp(fl_gcs_i) + P_MO, S_FL_CS_L1)
            end
            S_FL_CS_L1: begin fl_gcs_o <= mrd; `MRD(fl_plp(fl_gcs_i) + P_INGAME, S_FL_CS_L2) end
            S_FL_CS_L2: begin
                if (mrd != 0 && fl_gcs_o != 0) `MRD(fl_gcs_o + MO_X, S_FL_CS_L3)
                else begin fl_gcs_i <= fl_gcs_i + 1; st <= S_FL_CS_L; end
            end
            S_FL_CS_L3: begin
                if (mrd == fl_gcs_x) `MRD(fl_gcs_o + MO_Y, S_FL_CS_L4)
                else begin fl_gcs_i <= fl_gcs_i + 1; st <= S_FL_CS_L; end
            end
            S_FL_CS_L4: begin
                if (mrd == fl_gcs_y) begin rv0 <= 0; st <= S_FL_CS_EXIT; end
                else begin fl_gcs_i <= fl_gcs_i + 1; st <= S_FL_CS_L; end
            end
            S_FL_CS10: begin
                if (rv0 == 0) begin rv0 <= 0; st <= S_FL_CS_EXIT; end
                else if ($signed(bodyqueslot) >= 32) begin                // step 2: G_QueueBody
                    P_RemoveMobj_mo <= fl_bodyque[bodyqueslot[4:0]]; `CALL(S_P_REMOVEMOBJ, S_FL_CS11)
                end else st <= S_FL_CS11;
            end
            S_FL_CS11: begin
                fl_bodyque[bodyqueslot[4:0]] <= fl_gcs_mo; bodyqueslot <= bodyqueslot + 1;
                R_PointInSubsector_x <= fl_gcs_x; R_PointInSubsector_y <= fl_gcs_y;
                `CALL(S_R_POINTINSUBSECTOR, S_FL_CS12)                   // step 3: fog
            end
            S_FL_CS12: `MRD(rv0 + SS_SECTOR, S_FL_CS13)
            S_FL_CS13: `MRD(mrd + SEC_FLOORH, S_FL_CS14)
            S_FL_CS14: begin fl_gcs_fz <= mrd; `MRD(G_CheckSpot_mthing + ST_ANGLE, S_FL_CS15) end
            S_FL_CS15: `DIVS({{32{mrd[31]}}, mrd}, 32'sd45, S_FL_CS16)
            S_FL_CS16: begin
                P_SpawnMobj_x <= fl_gcs_x + fl_fog_dx(div_q[2:0]); P_SpawnMobj_y <= fl_gcs_y + fl_fog_dy(div_q[2:0]);
                P_SpawnMobj_z <= fl_gcs_fz; P_SpawnMobj_type <= MT_TELEPORT_FOG;
                `CALL(S_P_SPAWNMOBJ, S_FL_CS17)
            end
            S_FL_CS17: begin fl_gcs_fog <= rv0; `MRD(fl_plp(consoleplayer) + P_VIEWZ, S_FL_CS18) end
            S_FL_CS18: begin   // step 4
                if (mrd != 1) begin S_StartSound_origin <= fl_gcs_fog; S_StartSound_sfx <= SFX_TELEPT; `CALL(S_S_STARTSOUND, S_FL_CS19) end
                else st <= S_FL_CS19;
            end
            S_FL_CS19: begin rv0 <= 1; st <= S_FL_CS_EXIT; end
            S_FL_CS_EXIT: `POPF(S_FL_CS_RST)
            S_FL_CS_RST: begin
                {G_CheckSpot_playernum, G_CheckSpot_mthing, fl_gcs_x, fl_gcs_y, fl_gcs_mo, fl_gcs_i} <= `FRAME >> 288;
                st <= `FRAME_RET;
            end

            // ---- 04 §7.3 G_DeathMatchSpawnPlayer ----
            S_G_DEATHMATCHSPAWNPLAYER: begin
                `PUSHF({G_DeathMatchSpawnPlayer_playernum, fl_gdm_j, fl_gdm_st, 384'd0})
                if ($signed(numdmstarts) < 4) begin err_code <= 8'h6D; st <= S_HALT; end
                else begin fl_gdm_j <= 0; st <= S_FL_DM1; end
            end
            S_FL_DM1: begin
                if (fl_gdm_j == 20) begin fl_gdm_st <= PSTARTS_BASE + (G_DeathMatchSpawnPlayer_playernum << 3); st <= S_FL_DM_OWN; end
                else begin `P_RANDOM_STEP; `DIVS({56'd0, `P_RANDOM_NEXT}, numdmstarts, S_FL_DM2) end
            end
            S_FL_DM2: begin
                fl_gdm_st <= DMSTARTS_BASE + (div_r << 3);
                G_CheckSpot_playernum <= G_DeathMatchSpawnPlayer_playernum; G_CheckSpot_mthing <= DMSTARTS_BASE + (div_r << 3);
                `CALL(S_G_CHECKSPOT, S_FL_DM3)
            end
            S_FL_DM3: begin
                if (rv0 != 0) `MWR(fl_gdm_st + ST_TYPE, G_DeathMatchSpawnPlayer_playernum + 1, S_FL_DM4)
                else begin fl_gdm_j <= fl_gdm_j + 1; st <= S_FL_DM1; end
            end
            S_FL_DM4: begin P_SpawnPlayer_mt <= fl_gdm_st; `CALL(S_P_SPAWNPLAYER, S_FL_DM_EXIT) end
            S_FL_DM_OWN: `MRD(fl_gdm_st + ST_VALID, S_FL_DM_OWN1)        // after 20 failures: own start
            S_FL_DM_OWN1: begin
                if (mrd == 0) begin
                    if (g_loading_level != 0) begin err_code <= 8'h6E; st <= S_HALT; end   // no start for player
                    else st <= S_FL_DM_EXIT;
                end else begin P_SpawnPlayer_mt <= fl_gdm_st; `CALL(S_P_SPAWNPLAYER, S_FL_DM_EXIT) end
            end
            S_FL_DM_EXIT: `POPF(S_FL_DM_RST)
            S_FL_DM_RST: begin
                {G_DeathMatchSpawnPlayer_playernum, fl_gdm_j, fl_gdm_st} <= `FRAME >> 384; st <= `FRAME_RET;
            end

            // ---- 01 §5.1 / 04 §7.2 G_DoReborn(fl_gdr_p) ----
            S_FL_DOREBORN: begin
                `PUSHF({fl_gdr_p, fl_gdr_i, fl_gdr_own, 384'd0})
                if (netgame == 0) begin gameaction <= FL_GA_LOADLEVEL; st <= S_FL_DR_EXIT; end   // the level starts again
                else `MRD(fl_plp(fl_gdr_p) + P_MO, S_FL_DR1)
            end
            S_FL_DR1: begin
                if (mrd != 0) `MWR(mrd + MO_PLAYER, 32'd0, S_FL_DR2)    // step 1: an ordinary corpse
                else st <= S_FL_DR2;
            end
            S_FL_DR2: begin
                if (deathmatch != 0) begin G_DeathMatchSpawnPlayer_playernum <= fl_gdr_p; `CALL(S_G_DEATHMATCHSPAWNPLAYER, S_FL_DR_EXIT) end
                else begin
                    fl_gdr_own <= PSTARTS_BASE + (fl_gdr_p << 3);
                    G_CheckSpot_playernum <= fl_gdr_p; G_CheckSpot_mthing <= PSTARTS_BASE + (fl_gdr_p << 3);
                    `CALL(S_G_CHECKSPOT, S_FL_DR3)
                end
            end
            S_FL_DR3: begin
                if (rv0 != 0) begin P_SpawnPlayer_mt <= fl_gdr_own; `CALL(S_P_SPAWNPLAYER, S_FL_DR_EXIT) end
                else begin fl_gdr_i <= 0; st <= S_FL_DR4; end
            end
            S_FL_DR4: begin
                if (fl_gdr_i == 4) begin P_SpawnPlayer_mt <= fl_gdr_own; `CALL(S_P_SPAWNPLAYER, S_FL_DR_EXIT) end   // stuck
                else begin
                    G_CheckSpot_playernum <= fl_gdr_p; G_CheckSpot_mthing <= PSTARTS_BASE + (fl_gdr_i << 3);
                    `CALL(S_G_CHECKSPOT, S_FL_DR5)
                end
            end
            S_FL_DR5: begin
                if (rv0 != 0) `MWR(PSTARTS_BASE + (fl_gdr_i << 3) + ST_TYPE, fl_gdr_p + 1, S_FL_DR6)   // fake as this player
                else begin fl_gdr_i <= fl_gdr_i + 1; st <= S_FL_DR4; end
            end
            S_FL_DR6: begin P_SpawnPlayer_mt <= PSTARTS_BASE + (fl_gdr_i << 3); `CALL(S_P_SPAWNPLAYER, S_FL_DR7) end
            S_FL_DR7: `MWR(PSTARTS_BASE + (fl_gdr_i << 3) + ST_TYPE, fl_gdr_i + 1, S_FL_DR_EXIT)   // restore
            S_FL_DR_EXIT: `POPF(S_FL_DR_RST)
            S_FL_DR_RST: begin {fl_gdr_p, fl_gdr_i, fl_gdr_own} <= `FRAME >> 384; st <= `FRAME_RET; end

            // =====================================================================================
            // 01 §4.2 G_DoLoadLevel
            // =====================================================================================
            S_G_DOLOADLEVEL: begin
                `PUSHF({fl_gll_i, fl_gll_j, fl_gll_in, 384'd0})
                levelstarttic <= gametic;
                if (wipegamestate == FL_GS_LEVEL) wipegamestate <= 32'hFFFFFFFF;   // step 1: melt also level to level
                gamestate <= FL_GS_LEVEL;
                fl_gll_i <= 0; st <= S_FL_LL1;
            end
            S_FL_LL1: begin   // step 2
                if (fl_gll_i == 4) st <= S_FL_LL5;
                else `MRD(fl_plp(fl_gll_i) + P_INGAME, S_FL_LL2)
            end
            S_FL_LL2: begin fl_gll_in <= mrd; `MRD(fl_plp(fl_gll_i) + P_STATE, S_FL_LL3) end
            S_FL_LL3: begin
                fl_gll_j <= 0;
                if (fl_gll_in != 0 && mrd == FL_PST_DEAD) `MWR(fl_plp(fl_gll_i) + P_STATE, FL_PST_REBORN, S_FL_LL4)
                else st <= S_FL_LL4;
            end
            S_FL_LL4: begin
                if (fl_gll_j == 4) begin fl_gll_i <= fl_gll_i + 1; st <= S_FL_LL1; end
                else begin fl_gll_j <= fl_gll_j + 1; `MWR(fl_plp(fl_gll_i) + P_FRAGS + fl_gll_j, 32'd0, S_FL_LL4) end
            end
            S_FL_LL5: begin totalkills <= 0; totalitems <= 0; totalsecret <= 0; fl_gll_i <= 0; st <= S_FL_LL6; end   // 03 §3 step 1
            S_FL_LL6: begin
                if (fl_gll_i == 4) st <= S_FL_LL9;
                else `MWR(fl_plp(fl_gll_i) + P_KILLCOUNT, 32'd0, S_FL_LL7)
            end
            S_FL_LL7: `MWR(fl_plp(fl_gll_i) + P_ITEMCOUNT, 32'd0, S_FL_LL8)
            S_FL_LL8: begin fl_gll_i <= fl_gll_i + 1; `MWR(fl_plp(fl_gll_i) + P_SECRETCOUNT, 32'd0, S_FL_LL6) end
            S_FL_LL9: begin
                wminfo_maxfrags <= 0; wminfo_partime <= 180;
                `MWR(fl_plp(consoleplayer) + P_VIEWZ, 32'd1, S_FL_LL10)      // 03 §3 step 2
            end
            S_FL_LL10: `CALL(S_S_START, S_FL_LL11)                       // 03 §3 step 3
            S_FL_LL11: begin bodyqueslot <= 0; fl_gll_i <= 0; st <= S_FL_LL12; end
            S_FL_LL12: begin   // 01 §3.3 step 3: level start removes the turbo marks
                if (fl_gll_i == 4) st <= S_FL_LL13;
                else begin fl_gll_i <= fl_gll_i + 1; `MWR(fl_plp(fl_gll_i) + P_TURBOMARK, 32'd0, S_FL_LL12) end
            end
            S_FL_LL13: begin
                R_CheckFlatNumForName_n0 <= fl_lo(fl_name("F_SKY1")); R_CheckFlatNumForName_n1 <= fl_hi(fl_name("F_SKY1"));
                `CALL(S_R_CHECKFLATNUMFORNAME, S_FL_LL14)
            end
            S_FL_LL14: begin
                skyflatnum <= rv0; g_loading_level <= 1;
                P_SetupLevel_episode <= gameepisode; P_SetupLevel_map <= gamemap;
                `CALL(S_P_SETUPLEVEL, S_FL_LL15)                         // 03 §3 steps 4..10
            end
            S_FL_LL15: begin
                g_loading_level <= 0; displayplayer <= consoleplayer; gameaction <= FL_GA_NOTHING; paused <= 0;
                `POPF(S_FL_LL_RST)
            end
            S_FL_LL_RST: begin {fl_gll_i, fl_gll_j, fl_gll_in} <= `FRAME >> 384; st <= `FRAME_RET; end

            // ---- 01 §4.4 G_FastMonsters(fl_gfm_skill), leaf; old skill = gameskill ----
            S_FL_FASTMON: begin
                if (fastparm != 0 || (fl_gfm_skill == 4 && gameskill != 4)) begin fl_gfm_dbl <= 1'b0; fl_gfm_i <= 477; st <= S_FL_FM1; end
                else if (fl_gfm_skill != 4 && gameskill == 4) begin fl_gfm_dbl <= 1'b1; fl_gfm_i <= 477; st <= S_FL_FM1; end
                else `RET_LEAF;
            end
            S_FL_FM1: begin
                if (fl_gfm_i == 490) st <= S_FL_FM3;
                else `STATE(fl_gfm_i, S_FL_FM2)
            end
            S_FL_FM2: begin
                stt_wf <= 3'd2; stt_wd <= fl_gfm_dbl ? (`STT_TICS << 1) : ($signed(`STT_TICS) >>> 1); stt_we <= 1'b1;
                fl_gfm_i <= fl_gfm_i + 1; st <= S_FL_FM1;
            end
            S_FL_FM3: begin mi_a <= MT_BARON_SHOT * 32 + MI_SPEED; mi_wd <= fl_gfm_dbl ? (15 << 16) : (20 << 16); mi_we <= 1'b1; st <= S_FL_FM4; end
            S_FL_FM4: begin mi_a <= MT_CACODEMON_SHOT * 32 + MI_SPEED; mi_wd <= fl_gfm_dbl ? (10 << 16) : (20 << 16); mi_we <= 1'b1; st <= S_FL_FM5; end
            S_FL_FM5: begin mi_a <= MT_IMP_SHOT * 32 + MI_SPEED; mi_wd <= fl_gfm_dbl ? (10 << 16) : (20 << 16); mi_we <= 1'b1; `RET_LEAF; end

            // =====================================================================================
            // 01 §4.1 G_InitNew
            // =====================================================================================
            S_G_INITNEW: begin
                `PUSHF({G_InitNew_skill, G_InitNew_episode, G_InitNew_map, 384'd0})
                if (paused != 0) begin paused <= 0; if (mus_playing != 0 && mus_paused != 0) mus_paused <= 0; end   // step 1
                st <= S_FL_IN1;
            end
            S_FL_IN1: begin   // steps 2..4
                fl_gin_sk <= ($signed(G_InitNew_skill) > 4) ? 4 : G_InitNew_skill;
                fl_gin_ep <= fl_clamp_ep(G_InitNew_episode);
                fl_gin_mp <= ($signed(G_InitNew_map) < 1) ? 1 : (!is_doom2 && $signed(G_InitNew_map) > 9) ? 9 : G_InitNew_map;
                st <= S_FL_IN2;
            end
            S_FL_IN2: begin
                prndindex <= 8'd0; rndindex <= 8'd0;                     // step 5: M_ClearRandom
                respawnmonsters <= (fl_gin_sk == 4 || respawnparm != 0) ? 1 : 0;   // step 6
                fl_gfm_skill <= fl_gin_sk; `CALL(S_FL_FASTMON, S_FL_IN3)       // step 7
            end
            S_FL_IN3: begin fl_gin_i <= 0; st <= S_FL_IN4; end
            S_FL_IN4: begin   // step 8
                if (fl_gin_i == 4) st <= S_FL_IN5;
                else begin fl_gin_i <= fl_gin_i + 1; `MWR(fl_plp(fl_gin_i) + P_STATE, FL_PST_REBORN, S_FL_IN4) end
            end
            S_FL_IN5: begin   // step 9, step 10: the sky (13 #11: only here)
                usergame <= 1; paused <= 0; demoplayback <= 0; automapactive <= 0; viewactive <= 1;
                gameepisode <= fl_gin_ep; gamemap <= fl_gin_mp; gameskill <= fl_gin_sk;
                R_CheckTextureNumForName_n0 <= fl_name("SKY1") + ((fl_sky_n(fl_gin_ep, fl_gin_mp) - 1) << 24);
                R_CheckTextureNumForName_n1 <= 0;
                `CALL(S_R_CHECKTEXTURENUMFORNAME, S_FL_IN6)
            end
            S_FL_IN6: begin
                if (rv0[31]) begin err_code <= 8'h68; st <= S_HALT; end
                else begin sky_texture <= rv0; `CALL(S_G_DOLOADLEVEL, S_FL_IN7) end   // step 11
            end
            S_FL_IN7: `POPF(S_FL_IN_RST)
            S_FL_IN_RST: begin {G_InitNew_skill, G_InitNew_episode, G_InitNew_map} <= `FRAME >> 384; st <= `FRAME_RET; end

            // ---- 01 §4.3 G_DeferedInitNew (leaf) / G_DoNewGame ----
            S_G_DEFEREDINITNEW: begin
                fl_d_skill <= G_DeferedInitNew_skill; fl_d_episode <= G_DeferedInitNew_episode; fl_d_map <= G_DeferedInitNew_map;
                gameaction <= FL_GA_NEWGAME; `RET_LEAF;
            end
            S_FL_DONEWGAME: begin
                `PUSHF(480'd0)
                demoplayback <= 0; netdemo <= 0; netgame <= 0; deathmatch <= 0; fl_gng_i <= 1; st <= S_FL_NG1;
            end
            S_FL_NG1: begin
                if (fl_gng_i == 4) st <= S_FL_NG2;
                else begin fl_gng_i <= fl_gng_i + 1; `MWR(fl_plp(fl_gng_i) + P_INGAME, wid_sim_in, S_FL_NG1) end   // wid_sim_in: 0 (test hook +players)
            end
            S_FL_NG2: begin
                consoleplayer <= 0; respawnparm <= 0; fastparm <= 0; nomonsters <= 0;
                G_InitNew_skill <= fl_d_skill; G_InitNew_episode <= fl_d_episode; G_InitNew_map <= fl_d_map;
`ifndef SYNTHESIS
                if (wid_sim_map != 0) G_InitNew_map <= wid_sim_map;          // test hooks +map, +ep, +players, +dm (e_wi.vh)
                if (wid_sim_ep != 0) G_InitNew_episode <= wid_sim_ep;
                if (wid_sim_np > 1) begin netgame <= 1; deathmatch <= wid_sim_dm; end
`endif
                `CALL(S_G_INITNEW, S_FL_NG3)
            end
            S_FL_NG3: begin gameaction <= FL_GA_NOTHING; `POPF(S_FL_RETF) end

            // =====================================================================================
            // 12 §3 playback
            // =====================================================================================
            S_G_DEFEREDPLAYDEMO: begin fl_demo_pending <= G_DeferedPlayDemo_demonum; gameaction <= FL_GA_PLAYDEMO; `RET_LEAF; end
            S_FL_DOPLAYDEMO: begin
                `PUSHF(480'd0)
                gameaction <= FL_GA_NOTHING;
                wl_n0 <= fl_name("DEMO"); wl_n1 <= 32'h30 + fl_demo_pending;      // "DEMO<n>"
                `CALL(S_WCHECK, S_FL_PD1)
            end
            S_FL_PD1: begin
                if (rv0[31]) begin err_code <= 8'h69; st <= S_HALT; end   // missing: fatal (01 §7, 12 §3.1)
                else begin demo_lump <= rv0; wl_lump <= rv0; `CALL(S_WPOS, S_FL_PD2) end
            end
            S_FL_PD2: begin demo_p <= rv0; demo_end <= rv0 + rv1; fl_rd_ba <= rv0; `CALL(S_FL_RD32, S_FL_PD3) end
            S_FL_PD3: begin   // step 1 (12 §1.4)
                if (rv0[7:0] != 8'd109) begin err_code <= 8'h6A; st <= S_HALT; end
                else begin
                    fl_gpd_sk <= rv0[15:8]; fl_gpd_ep <= rv0[23:16]; fl_gpd_mp <= rv0[31:24];
                    fl_rd_ba <= demo_p + 4; `CALL(S_FL_RD32, S_FL_PD4)
                end
            end
            S_FL_PD4: begin   // step 2
                deathmatch <= rv0[7:0]; respawnparm <= rv0[15:8]; fastparm <= rv0[23:16]; nomonsters <= rv0[31:24];
                fl_rd_ba <= demo_p + 8; `CALL(S_FL_RD32, S_FL_PD5)
            end
            S_FL_PD5: begin consoleplayer <= rv0[7:0]; fl_gpd_in <= rv0[31:8]; fl_rd_ba <= demo_p + 12; `CALL(S_FL_RD32, S_FL_PD6) end
            S_FL_PD6: begin fl_gpd_in[31:24] <= rv0[7:0]; demo_p <= demo_p + 13; fl_gpd_i <= 0; st <= S_FL_PD7; end
            S_FL_PD7: begin
                if (fl_gpd_i == 4) begin netgame <= 0; netdemo <= 0; `MRD(fl_plp(1) + P_INGAME, S_FL_PD8) end
                else begin fl_gpd_i <= fl_gpd_i + 1; `MWR(fl_plp(fl_gpd_i) + P_INGAME, (fl_gpd_in[fl_gpd_i[1:0]*8 +: 8] != 8'd0) ? 32'd1 : 32'd0, S_FL_PD7) end
            end
            S_FL_PD8: begin   // step 3 (mistake kept: only player 1 makes a network game)
                if (mrd != 0) begin netgame <= 1; netdemo <= 1; end
                G_InitNew_skill <= fl_gpd_sk; G_InitNew_episode <= fl_gpd_ep; G_InitNew_map <= fl_gpd_mp;
                `CALL(S_G_INITNEW, S_FL_PD9)                             // step 4
            end
            S_FL_PD9: begin usergame <= 0; demoplayback <= 1; `POPF(S_FL_RETF) end   // step 5

            // ---- 12 §3.3 G_CheckDemoStatus (leaf) ----
            S_FL_CHECKDEMO: begin
                if (singledemo != 0) begin quit_requested <= 1; quit_reason <= 1; `RET_LEAF; end
                else begin demoplayback <= 0; netdemo <= 0; netgame <= 0; deathmatch <= 0; fl_gcd_i <= 1; st <= S_FL_CD1; end
            end
            S_FL_CD1: begin
                if (fl_gcd_i == 4) begin
                    respawnparm <= 0; fastparm <= 0; nomonsters <= 0; consoleplayer <= 0;
                    advancedemo <= 1; `RET_LEAF;                              // D_AdvanceDemo
                end else begin fl_gcd_i <= fl_gcd_i + 1; `MWR(fl_plp(fl_gcd_i) + P_INGAME, 32'd0, S_FL_CD1) end
            end

            // =====================================================================================
            // 01 §7 title loop
            // =====================================================================================
            S_D_ADVANCEDEMO: begin advancedemo <= 1; `RET_LEAF; end
            S_D_STARTTITLE: begin gameaction <= FL_GA_NOTHING; demosequence <= 32'hFFFFFFFF; advancedemo <= 1; `RET_LEAF; end
            S_D_DOADVANCEDEMO: begin
                `PUSHF(480'd0)
                `MWR(fl_plp(consoleplayer) + P_STATE, FL_PST_LIVE, S_FL_AD1)  // the local player is alive
            end
            S_FL_AD1: begin
                advancedemo <= 0; usergame <= 0; paused <= 0; gameaction <= FL_GA_NOTHING;
                `DIVS({{32{demosequence[31]}}, demosequence} + 64'sd1, is_ultimate ? 32'sd7 : 32'sd6, S_FL_AD2)   // 16 §16.5.19
            end
            S_FL_AD2: begin
                demosequence <= div_r; fl_gad_page <= 0;
                case (div_r[2:0])
                    3'd0: begin
                        pagetic <= is_doom2 ? 385 : 170; fl_gad_page <= 1;
                        S_StartMusic_music <= is_doom2 ? MUS_DM2TTL : MUS_INTRO; S_StartMusic_looping <= 0;
                        `CALL(S_S_STARTMUSIC, S_FL_AD3)
                    end
                    3'd1: begin fl_demo_pending <= 1; gameaction <= FL_GA_PLAYDEMO; st <= S_FL_AD3; end
                    3'd2: begin pagetic <= 200; fl_gad_page <= 2; st <= S_FL_AD3; end
                    3'd3: begin fl_demo_pending <= 2; gameaction <= FL_GA_PLAYDEMO; st <= S_FL_AD3; end
                    3'd4: begin
                        if (is_doom2) begin
                            pagetic <= 385; fl_gad_page <= 1; S_StartMusic_music <= MUS_DM2TTL; S_StartMusic_looping <= 0;
                            `CALL(S_S_STARTMUSIC, S_FL_AD3)
                        end else begin pagetic <= 200; fl_gad_page <= is_ultimate ? 2 : 3; st <= S_FL_AD3; end
                    end
                    3'd5: begin fl_demo_pending <= 3; gameaction <= FL_GA_PLAYDEMO; st <= S_FL_AD3; end
                    default: begin fl_demo_pending <= 4; gameaction <= FL_GA_PLAYDEMO; st <= S_FL_AD3; end
                endcase
            end
            S_FL_AD3: begin
                if (fl_gad_page != 0) begin
                    gamestate <= FL_GS_DEMOSCREEN;
                    wl_n0 <= fl_lo(fl_page_name(fl_gad_page)); wl_n1 <= fl_hi(fl_page_name(fl_gad_page));
                    `CALL(S_WCHECK, S_FL_AD4)
                end else `POPF(S_FL_RETF)
            end
            S_FL_AD4: begin
                if (rv0[31]) begin err_code <= 8'h6B; st <= S_HALT; end
                else begin page_lump <= rv0; `POPF(S_FL_RETF) end
            end

            // =====================================================================================
            // 01 §6 finishing a level
            // =====================================================================================
            S_G_EXITLEVEL: begin secretexit <= 0; gameaction <= FL_GA_COMPLETED; `RET_LEAF; end
            S_G_SECRETEXITLEVEL: begin
                `PUSHF(480'd0)
                wl_n0 <= fl_lo(fl_name("MAP31")); wl_n1 <= fl_hi(fl_name("MAP31")); `CALL(S_WCHECK, S_FL_SE1)
            end
            S_FL_SE1: begin   // 01 §6.1: normal in a Doom II file without MAP31
                secretexit <= (is_doom2 != 0 && rv0[31]) ? 0 : 1; gameaction <= FL_GA_COMPLETED;
                `POPF(S_FL_RETF)
            end
            // 01 §6.2 step 1 G_PlayerFinishLevel (leaf)
            S_G_PLAYERFINISHLEVEL: begin fl_gpf_pl <= fl_plp(G_PlayerFinishLevel_p); fl_gpf_i <= 0; st <= S_FL_PF1; end
            S_FL_PF1: begin
                if (fl_gpf_i == 6) `MRD(fl_gpf_pl + P_MO, S_FL_PF3)
                else `MWR(fl_gpf_pl + P_POWERS + fl_gpf_i, 32'd0, S_FL_PF2)
            end
            S_FL_PF2: begin fl_gpf_i <= fl_gpf_i + 1; `MWR(fl_gpf_pl + P_CARDS + fl_gpf_i, 32'd0, S_FL_PF1) end
            S_FL_PF3: begin
                fl_gpf_mo <= mrd;
                if (mrd != 0) `MRD(mrd + MO_FLAGS, S_FL_PF4)
                else st <= S_FL_PF5;
            end
            S_FL_PF4: `MWR(fl_gpf_mo + MO_FLAGS, mrd & ~MF_SHADOWED, S_FL_PF5)
            S_FL_PF5: `MWR(fl_gpf_pl + P_EXTRALIGHT, 32'd0, S_FL_PF6)
            S_FL_PF6: `MWR(fl_gpf_pl + P_FIXEDCMAP, 32'd0, S_FL_PF7)
            S_FL_PF7: `MWR(fl_gpf_pl + P_DAMAGECOUNT, 32'd0, S_FL_PF8)
            S_FL_PF8: `MWR(fl_gpf_pl + P_BONUSCOUNT, 32'd0, call_ret)

            // ---- 01 §6.2 G_DoCompleted ----
            S_FL_DOCOMPLETED: begin
                `PUSHF(480'd0)
                gameaction <= FL_GA_NOTHING; levels_completed <= levels_completed + 1; fl_gdc_i <= 0; st <= S_FL_DC1;
            end
            S_FL_DC1: begin   // step 1
                if (fl_gdc_i == 4) st <= S_FL_DC3;
                else `MRD(fl_plp(fl_gdc_i) + P_INGAME, S_FL_DC2)
            end
            S_FL_DC2: begin
                fl_gdc_i <= fl_gdc_i + 1;
                if (mrd != 0) begin G_PlayerFinishLevel_p <= fl_gdc_i; `CALL(S_G_PLAYERFINISHLEVEL, S_FL_DC1) end
                else st <= S_FL_DC1;
            end
            S_FL_DC3: begin
                automapactive <= 0;                                       // step 2
                if (automapactive != 0) begin am_stopped <= 1'b1; am_feed0 <= 1'b1; end   // AM_Stop: key 0 for the cheats (e_am.vh)
                if (!is_doom2 && gamemap == 8) begin gameaction <= FL_GA_VICTORY; st <= S_FL_DC_EXIT; end   // step 3
                else if (!is_doom2 && gamemap == 9) begin fl_gdc_i <= 0; st <= S_FL_DC4; end            // step 4
                else st <= S_FL_DC5;
            end
            S_FL_DC4: begin
                if (fl_gdc_i == 4) st <= S_FL_DC5;
                else begin fl_gdc_i <= fl_gdc_i + 1; `MWR(fl_plp(fl_gdc_i) + P_DIDSECRET, 32'd1, S_FL_DC4) end
            end
            S_FL_DC5: `MRD(fl_plp(consoleplayer) + P_DIDSECRET, S_FL_DC6)
            S_FL_DC6: begin   // step 5: 01 §6.3 the next map (0-based); "unchanged" keeps the last value
                wminfo_didsecret <= mrd; wi_epsd <= gameepisode - 1; wminfo_last <= gamemap - 1;
                if (is_doom2) begin
                    if (secretexit != 0) begin
                        if (gamemap == 15) wminfo_next <= 30; else if (gamemap == 31) wminfo_next <= 31;
                    end else wminfo_next <= (gamemap == 31 || gamemap == 32) ? 15 : gamemap;
                end else begin
                    if (secretexit != 0) wminfo_next <= 8;
                    else if (gamemap == 9) begin
                        case (gameepisode)
                            1: wminfo_next <= 3; 2: wminfo_next <= 5; 3: wminfo_next <= 6; 4: wminfo_next <= 2;
                            default: ;
                        endcase
                    end else wminfo_next <= gamemap;
                end
                st <= S_FL_DC7;
            end
            S_FL_DC7: begin
                lastnext_map <= wminfo_next + 1;
                wminfo_maxkills <= totalkills; wminfo_maxitems <= totalitems; wminfo_maxsecret <= totalsecret;
                wminfo_maxfrags <= 0;
                // 01 §6.5 par times
                if (is_doom2) wminfo_partime <= ($signed(gamemap) <= 32) ? 35 * fl_cpars(gamemap - 1) : -32'sd168538955;   // MAP33: raw
                else if ($signed(gameepisode) <= 3) wminfo_partime <= 35 * fl_pars(gameepisode, gamemap);
                else if (gameepisode == 4) wminfo_partime <= 35 * fl_cpars(gamemap);       // Doom II time of map m + 1
                else wminfo_partime <= 0;    // TODO(flow): episode >= 5 reads unknown memory in the original
                wminfo_pnum <= consoleplayer; fl_gdc_i <= 0; st <= S_FL_DC8;
            end
            S_FL_DC8: begin
                if (fl_gdc_i == 4) begin
                    gamestate <= FL_GS_INTERMISSION; viewactive <= 0; automapactive <= 0;   // step 6
                    `CALL(S_FL_WISTART, S_FL_DC_EXIT)
                end else `MRD(fl_plp(fl_gdc_i) + P_INGAME, S_FL_DC9)
            end
            S_FL_DC9:  begin wi_plyr_in[fl_gdc_i] <= (mrd != 0) ? 1 : 0; `MRD(fl_plp(fl_gdc_i) + P_KILLCOUNT, S_FL_DC10) end
            S_FL_DC10: begin wi_plyr_kills[fl_gdc_i] <= mrd; `MRD(fl_plp(fl_gdc_i) + P_ITEMCOUNT, S_FL_DC11) end
            S_FL_DC11: begin wi_plyr_items[fl_gdc_i] <= mrd; `MRD(fl_plp(fl_gdc_i) + P_SECRETCOUNT, S_FL_DC12) end
            S_FL_DC12: begin
                wi_plyr_secret[fl_gdc_i] <= mrd; wi_plyr_time[fl_gdc_i] <= leveltime; fl_gdc_j <= 0;
                `MRD(fl_plp(fl_gdc_i) + P_FRAGS, S_FL_DC13)
            end
            S_FL_DC13: begin
                wi_plyr_frags16[{fl_gdc_i[1:0], fl_gdc_j[1:0]}] <= mrd;
                if (fl_gdc_j == 3) begin fl_gdc_i <= fl_gdc_i + 1; st <= S_FL_DC8; end
                else begin fl_gdc_j <= fl_gdc_j + 1; `MRD(fl_plp(fl_gdc_i) + P_FRAGS + fl_gdc_j + 1, S_FL_DC13) end
            end
            S_FL_DC_EXIT: `POPF(S_FL_RETF)

            // ---- 01 §6.4 G_WorldDone (called when the intermission ends) / G_DoWorldDone ----
            S_G_WORLDDONE: begin
                `PUSHF(480'd0)
                gameaction <= FL_GA_WORLDDONE;
                if (secretexit != 0) `MWR(fl_plp(consoleplayer) + P_DIDSECRET, 32'd1, S_FL_WD1)
                else st <= S_FL_WD1;
            end
            S_FL_WD1: begin
                if (is_doom2 && (gamemap == 6 || gamemap == 11 || gamemap == 20 || gamemap == 30 ||
                                 ((gamemap == 15 || gamemap == 31) && secretexit != 0)))
                    `CALL(S_FL_FSTART, S_FL_WD2)
                else st <= S_FL_WD2;
            end
            S_FL_WD2: `POPF(S_FL_RETF)
            S_FL_DOWORLDDONE: begin
                `PUSHF(480'd0)
                gamestate <= FL_GS_LEVEL; gamemap <= wminfo_next + 1;
                `CALL(S_G_DOLOADLEVEL, S_FL_DW1)
            end
            S_FL_DW1: begin gameaction <= FL_GA_NOTHING; viewactive <= 1; `POPF(S_FL_RETF) end

            // =====================================================================================
            // 10 §5 intermission (tic logic and display draws)
            // =====================================================================================
            // WI_Start (register work, then a tail call of WI_initAnimatedBack)
            S_FL_WISTART: begin
                wi_accelerate <= 0; wi_cnt <= 0; intermission_tics <= 0;
                if (wminfo_maxkills == 0) wminfo_maxkills <= 1;           // 10 §5.4: total 0 counts as 1
                if (wminfo_maxitems == 0) wminfo_maxitems <= 1;
                if (wminfo_maxsecret == 0) wminfo_maxsecret <= 1;
                if (gamemode_edition != FL_EDITION_RETAIL && $signed(wi_epsd) > 2) wi_epsd <= wi_epsd - 3;   // 16 §16.6
                wi_state <= FL_WI_STATCOUNT; wi_cntpause <= FL_TICRATE; wi_spstate <= 1;
                if (deathmatch != 0) begin                                // 10 §5.6
                    for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) if (wi_plyr_in[fl_ii] != 0) begin
                        for (fl_jj = 0; fl_jj < 4; fl_jj = fl_jj + 1) if (wi_plyr_in[fl_jj] != 0) wi_dm_frags16[fl_ii*4 + fl_jj] <= 0;
                        wi_dm_totals[fl_ii] <= 0;
                    end
                end else if (netgame != 0) begin                          // 10 §5.5
                    for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) if (wi_plyr_in[fl_ii] != 0) begin
                        wi_cnt_kills[fl_ii] <= 0; wi_cnt_items[fl_ii] <= 0; wi_cnt_secret[fl_ii] <= 0; wi_cnt_frags[fl_ii] <= 0;
                    end
                    wi_dofrags <= ((wi_dofrags + fl_fs_all) != 0) ? 1 : 0;   // not reset (mistake kept)
                end else begin                                            // 10 §5.4
                    wi_cnt_kills[0] <= 32'hFFFFFFFF; wi_cnt_items[0] <= 32'hFFFFFFFF; wi_cnt_secret[0] <= 32'hFFFFFFFF;
                    wi_cnt_time <= 32'hFFFFFFFF; wi_cnt_par <= 32'hFFFFFFFF;
                end
                st <= S_FL_WIANIMINIT;
            end
            // WI_initAnimatedBack (leaf): one display draw per "always" animation (episodes 1 and 3)
            S_FL_WIANIMINIT: begin
                if (is_doom2 || $signed(wi_epsd) > 2) `RET_LEAF;
                else begin fl_wia_i <= 0; st <= S_FL_WAI1; end
            end
            S_FL_WAI1: begin
                if (fl_wia_i == fl_wi_nanims(wi_epsd)) `RET_LEAF;
                else begin
                    wi_anim_ctr[fl_wia_i] <= 32'hFFFFFFFF;
                    if (fl_anim_always(wi_epsd)) begin
                        `M_RANDOM_STEP;
                        `DIVS({56'd0, `M_RANDOM_NEXT}, fl_anim_period(wi_epsd, fl_wia_i), S_FL_WAI2)
                    end else begin wi_anim_next[fl_wia_i] <= intermission_tics + 1; fl_wia_i <= fl_wia_i + 1; end
                end
            end
            S_FL_WAI2: begin wi_anim_next[fl_wia_i] <= intermission_tics + 1 + div_r; fl_wia_i <= fl_wia_i + 1; st <= S_FL_WAI1; end
            // WI_updateAnimatedBack (leaf, registers only)
            S_FL_WIANIMUPD: begin
                if (!is_doom2 && $signed(wi_epsd) <= 2) begin
                    for (fl_ii = 0; fl_ii < 10; fl_ii = fl_ii + 1)
                        if (fl_ii < fl_wi_nanims(wi_epsd) && intermission_tics == wi_anim_next[fl_ii]) begin
                            if (fl_anim_always(wi_epsd)) begin
                                wi_anim_ctr[fl_ii] <= ($signed(wi_anim_ctr[fl_ii] + 1) >= $signed(fl_anim_pics(wi_epsd, fl_ii))) ? 0 : wi_anim_ctr[fl_ii] + 1;
                                wi_anim_next[fl_ii] <= intermission_tics + fl_anim_period(wi_epsd, fl_ii);
                            end else if (!(wi_state == FL_WI_STATCOUNT && fl_ii == 7) && wminfo_next == fl_anim_level(fl_ii)) begin
                                if (wi_anim_ctr[fl_ii] + 1 != fl_anim_pics(wi_epsd, fl_ii)) wi_anim_ctr[fl_ii] <= wi_anim_ctr[fl_ii] + 1;
                                wi_anim_next[fl_ii] <= intermission_tics + fl_anim_period(wi_epsd, fl_ii);
                            end
                        end
                end
                `RET_LEAF;
            end
            // WI_checkForAccelerate (leaf, 10 §5.2 step 2)
            S_FL_WIACCEL: begin fl_wac_i <= 0; st <= S_FL_WAC1; end
            S_FL_WAC1: begin
                if (fl_wac_i == 4) `RET_LEAF;
                else `MRD(fl_plp(fl_wac_i) + P_INGAME, S_FL_WAC2)
            end
            S_FL_WAC2: begin
                if (mrd == 0) begin fl_wac_i <= fl_wac_i + 1; st <= S_FL_WAC1; end
                else `MRD(fl_plp(fl_wac_i) + P_CMD_BUTTONS, S_FL_WAC3)
            end
            S_FL_WAC3: begin fl_wac_b <= mrd; `MRD(fl_plp(fl_wac_i) + P_ATTACKDOWN, S_FL_WAC4) end
            S_FL_WAC4: begin
                if (fl_wac_b[0]) begin if (mrd == 0) wi_accelerate <= 1; `MWR(fl_plp(fl_wac_i) + P_ATTACKDOWN, 32'd1, S_FL_WAC5) end
                else `MWR(fl_plp(fl_wac_i) + P_ATTACKDOWN, 32'd0, S_FL_WAC5)
            end
            S_FL_WAC5: `MRD(fl_plp(fl_wac_i) + P_USEDOWN, S_FL_WAC6)
            S_FL_WAC6: begin
                fl_wac_i <= fl_wac_i + 1;
                if (fl_wac_b[1]) begin if (mrd == 0) wi_accelerate <= 1; `MWR(fl_plp(fl_wac_i) + P_USEDOWN, 32'd1, S_FL_WAC1) end
                else `MWR(fl_plp(fl_wac_i) + P_USEDOWN, 32'd0, S_FL_WAC1)
            end
            // WI_Ticker (10 §5.2)
            S_FL_WITICKER: begin
                `PUSHF(480'd0)
                intermission_tics <= intermission_tics + 1;               // step 1
                if (intermission_tics + 1 == 1) begin
                    S_StartMusic_music <= is_doom2 ? MUS_DM2INT : MUS_INTER; S_StartMusic_looping <= 1;
                    `CALL(S_S_STARTMUSIC, S_FL_WT1)
                end else st <= S_FL_WT1;
            end
            S_FL_WT1: `CALL(S_FL_WIACCEL, S_FL_WT2)                      // step 2
            S_FL_WT2: begin                                              // step 3
                case (wi_state)
                    FL_WI_STATCOUNT: begin
                        if (deathmatch != 0) `CALL(S_FL_WIANIMUPD, S_FL_WDS1)
                        else if (netgame != 0) `CALL(S_FL_WIANIMUPD, S_FL_WNS1)
                        else begin   // WI_updateStats: goals first
                            `DIVS(fl_sx64(wi_plyr_kills[wminfo_pnum[1:0]] * 100), wminfo_maxkills, S_FL_WS1)
                        end
                    end
                    FL_WI_SHOWNEXTLOC: `CALL(S_FL_WIANIMUPD, S_FL_WT_SNL)
                    FL_WI_NOSTATE:     `CALL(S_FL_WIANIMUPD, S_FL_WT_NS)
                    default:        st <= S_FL_WT_EXIT;
                endcase
            end
            S_FL_WT_SNL: begin
                wi_cnt <= wi_cnt - 1;
                if (wi_cnt - 1 == 0 || wi_accelerate != 0) begin wi_state <= FL_WI_NOSTATE; wi_accelerate <= 0; wi_cnt <= 10; end
                else wi_pointeron <= (((wi_cnt - 1) & 31) < 20) ? 1 : 0;
                st <= S_FL_WT_EXIT;
            end
            S_FL_WT_NS: begin
                wi_cnt <= wi_cnt - 1;
                if (wi_cnt - 1 == 0) `CALL(S_G_WORLDDONE, S_FL_WT_EXIT)    // the intermission is over
                else st <= S_FL_WT_EXIT;
            end
            S_FL_WT_EXIT: `POPF(S_FL_RETF)
            // WI_nextPhase (shared tail of the three stats phases)
            S_FL_WT_NP: begin
                if (is_doom2) begin wi_state <= FL_WI_NOSTATE; wi_accelerate <= 0; wi_cnt <= 10; st <= S_FL_WT_EXIT; end
                else begin wi_state <= FL_WI_SHOWNEXTLOC; wi_accelerate <= 0; wi_cnt <= 4 * FL_TICRATE; `CALL(S_FL_WIANIMINIT, S_FL_WT_EXIT) end
            end
            // ---- WI_updateStats (10 §5.4) ----
            S_FL_WS1: begin fl_wi_gk <= div_q[31:0]; `DIVS(fl_sx64(wi_plyr_items[wminfo_pnum[1:0]] * 100), wminfo_maxitems, S_FL_WS2) end
            S_FL_WS2: begin fl_wi_gi <= div_q[31:0]; `DIVS(fl_sx64(wi_plyr_secret[wminfo_pnum[1:0]] * 100), wminfo_maxsecret, S_FL_WS3) end
            S_FL_WS3: begin fl_wi_gs <= div_q[31:0]; `DIVS(fl_sx64(wi_plyr_time[wminfo_pnum[1:0]]), FL_TICRATE, S_FL_WS4) end
            S_FL_WS4: begin fl_wi_gt <= div_q[31:0]; `DIVS(fl_sx64(wminfo_partime), FL_TICRATE, S_FL_WS5) end
            S_FL_WS5: begin fl_wi_gp <= div_q[31:0]; `CALL(S_FL_WIANIMUPD, S_FL_WS6) end
            S_FL_WS6: begin
                if (wi_accelerate != 0 && wi_spstate != 10) begin
                    wi_accelerate <= 0;
                    wi_cnt_kills[0] <= fl_wi_gk; wi_cnt_items[0] <= fl_wi_gi; wi_cnt_secret[0] <= fl_wi_gs; wi_cnt_time <= fl_wi_gt; wi_cnt_par <= fl_wi_gp;
                    wi_spstate <= 10;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WS7)
                end else st <= S_FL_WS7;
            end
            S_FL_WS7: begin
                if (wi_spstate == 2 || wi_spstate == 4 || wi_spstate == 6) begin
                    if (wi_spstate == 2) wi_cnt_kills[0] <= wi_cnt_kills[0] + 2;
                    else if (wi_spstate == 4) wi_cnt_items[0] <= wi_cnt_items[0] + 2;
                    else wi_cnt_secret[0] <= wi_cnt_secret[0] + 2;
                    if (intermission_tics[1:0] == 2'd0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PISTOL; `CALL(S_S_STARTSOUND, S_FL_WS8) end
                    else st <= S_FL_WS8;
                end else if (wi_spstate == 8) begin
                    if (intermission_tics[1:0] == 2'd0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PISTOL; `CALL(S_S_STARTSOUND, S_FL_WS10) end
                    else st <= S_FL_WS10;
                end else if (wi_spstate == 10) begin
                    if (wi_accelerate != 0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_SGCOCK; `CALL(S_S_STARTSOUND, S_FL_WT_NP) end
                    else st <= S_FL_WT_EXIT;
                end else begin
                    if (wi_spstate[0]) begin
                        wi_cntpause <= wi_cntpause - 1;
                        if (wi_cntpause - 1 == 0) begin wi_spstate <= wi_spstate + 1; wi_cntpause <= FL_TICRATE; end
                    end
                    st <= S_FL_WT_EXIT;
                end
            end
            S_FL_WS8: begin
                if ($signed(wi_spstate == 2 ? wi_cnt_kills[0] : wi_spstate == 4 ? wi_cnt_items[0] : wi_cnt_secret[0]) >=
                    $signed(wi_spstate == 2 ? fl_wi_gk : wi_spstate == 4 ? fl_wi_gi : fl_wi_gs)) begin
                    if (wi_spstate == 2) wi_cnt_kills[0] <= fl_wi_gk;
                    else if (wi_spstate == 4) wi_cnt_items[0] <= fl_wi_gi;
                    else wi_cnt_secret[0] <= fl_wi_gs;
                    wi_spstate <= wi_spstate + 1;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WT_EXIT)
                end else st <= S_FL_WT_EXIT;
            end
            S_FL_WS10: begin
                wi_cnt_time <= ($signed(wi_cnt_time + 3) >= $signed(fl_wi_gt)) ? fl_wi_gt : wi_cnt_time + 3;
                wi_cnt_par <= wi_cnt_par + 3;
                if ($signed(wi_cnt_par + 3) >= $signed(fl_wi_gp)) begin
                    wi_cnt_par <= fl_wi_gp;
                    if ($signed(wi_cnt_time + 3) >= $signed(fl_wi_gt)) begin
                        wi_spstate <= wi_spstate + 1;
                        S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WT_EXIT)
                    end else st <= S_FL_WT_EXIT;
                end else st <= S_FL_WT_EXIT;
            end
            // ---- WI_updateNetgameStats (10 §5.5) ----
            S_FL_WNS1: begin
                if (wi_accelerate != 0 && wi_spstate != 10) begin wi_accelerate <= 0; fl_wns_i <= 0; st <= S_FL_WNS_A; end
                else st <= S_FL_WNS2;
            end
            S_FL_WNS_A: begin
                if (fl_wns_i == 4) begin
                    wi_spstate <= 10;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WNS2)
                end else if (wi_plyr_in[fl_wns_i[1:0]] == 0) fl_wns_i <= fl_wns_i + 1;
                else `DIVS(fl_sx64(wi_plyr_kills[fl_wns_i[1:0]] * 100), wminfo_maxkills, S_FL_WNS_A1)
            end
            S_FL_WNS_A1: begin wi_cnt_kills[fl_wns_i[1:0]] <= div_q[31:0]; `DIVS(fl_sx64(wi_plyr_items[fl_wns_i[1:0]] * 100), wminfo_maxitems, S_FL_WNS_A2) end
            S_FL_WNS_A2: begin wi_cnt_items[fl_wns_i[1:0]] <= div_q[31:0]; `DIVS(fl_sx64(wi_plyr_secret[fl_wns_i[1:0]] * 100), wminfo_maxsecret, S_FL_WNS_A3) end
            S_FL_WNS_A3: begin
                wi_cnt_secret[fl_wns_i[1:0]] <= div_q[31:0];
                if (wi_dofrags != 0) wi_cnt_frags[fl_wns_i[1:0]] <= fl_fs[fl_wns_i[1:0]];
                fl_wns_i <= fl_wns_i + 1; st <= S_FL_WNS_A;
            end
            S_FL_WNS2: begin
                if (wi_spstate == 2 || wi_spstate == 4 || wi_spstate == 6) begin
                    if (intermission_tics[1:0] == 2'd0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PISTOL; `CALL(S_S_STARTSOUND, S_FL_WNS3) end
                    else st <= S_FL_WNS3;
                end else if (wi_spstate == 8) begin
                    if (intermission_tics[1:0] == 2'd0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PISTOL; `CALL(S_S_STARTSOUND, S_FL_WNS8) end
                    else st <= S_FL_WNS8;
                end else if (wi_spstate == 10) begin
                    if (wi_accelerate != 0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_SGCOCK; `CALL(S_S_STARTSOUND, S_FL_WT_NP) end
                    else st <= S_FL_WT_EXIT;
                end else begin
                    if (wi_spstate[0]) begin
                        wi_cntpause <= wi_cntpause - 1;
                        if (wi_cntpause - 1 == 0) begin wi_spstate <= wi_spstate + 1; wi_cntpause <= FL_TICRATE; end
                    end
                    st <= S_FL_WT_EXIT;
                end
            end
            S_FL_WNS3: begin fl_wns_still <= 0; fl_wns_i <= 0; st <= S_FL_WNS4; end
            S_FL_WNS4: begin
                if (fl_wns_i == 4) st <= S_FL_WNS6;
                else if (wi_plyr_in[fl_wns_i[1:0]] == 0) fl_wns_i <= fl_wns_i + 1;
                else if (wi_spstate == 2) `DIVS(fl_sx64(wi_plyr_kills[fl_wns_i[1:0]] * 100), wminfo_maxkills, S_FL_WNS5)
                else if (wi_spstate == 4) `DIVS(fl_sx64(wi_plyr_items[fl_wns_i[1:0]] * 100), wminfo_maxitems, S_FL_WNS5)
                else `DIVS(fl_sx64(wi_plyr_secret[fl_wns_i[1:0]] * 100), wminfo_maxsecret, S_FL_WNS5)
            end
            S_FL_WNS5: begin
                if (wi_spstate == 2) begin
                    if ($signed(wi_cnt_kills[fl_wns_i[1:0]] + 2) >= $signed(div_q[31:0])) wi_cnt_kills[fl_wns_i[1:0]] <= div_q[31:0];
                    else begin wi_cnt_kills[fl_wns_i[1:0]] <= wi_cnt_kills[fl_wns_i[1:0]] + 2; fl_wns_still <= 1; end
                end else if (wi_spstate == 4) begin
                    if ($signed(wi_cnt_items[fl_wns_i[1:0]] + 2) >= $signed(div_q[31:0])) wi_cnt_items[fl_wns_i[1:0]] <= div_q[31:0];
                    else begin wi_cnt_items[fl_wns_i[1:0]] <= wi_cnt_items[fl_wns_i[1:0]] + 2; fl_wns_still <= 1; end
                end else begin
                    if ($signed(wi_cnt_secret[fl_wns_i[1:0]] + 2) >= $signed(div_q[31:0])) wi_cnt_secret[fl_wns_i[1:0]] <= div_q[31:0];
                    else begin wi_cnt_secret[fl_wns_i[1:0]] <= wi_cnt_secret[fl_wns_i[1:0]] + 2; fl_wns_still <= 1; end
                end
                fl_wns_i <= fl_wns_i + 1; st <= S_FL_WNS4;
            end
            S_FL_WNS6: begin
                if (fl_wns_still == 0) begin
                    wi_spstate <= wi_spstate + ((wi_spstate == 6) ? ((wi_dofrags == 0) ? 3 : 1) : 1);
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WT_EXIT)
                end else st <= S_FL_WT_EXIT;
            end
            S_FL_WNS8: begin
                fl_wns_still <= 0;
                for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) if (wi_plyr_in[fl_ii] != 0) begin
                    if ($signed(wi_cnt_frags[fl_ii] + 1) >= $signed(fl_fs[fl_ii])) wi_cnt_frags[fl_ii] <= fl_fs[fl_ii];
                    else wi_cnt_frags[fl_ii] <= wi_cnt_frags[fl_ii] + 1;
                end
                st <= S_FL_WNS9;
            end
            S_FL_WNS9: begin   // stillticking: some player's count is still below its sum
                if (!fl_fs_done) st <= S_FL_WT_EXIT;
                else begin
                    wi_spstate <= wi_spstate + 1;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PLDETH; `CALL(S_S_STARTSOUND, S_FL_WT_EXIT)
                end
            end
            // ---- WI_updateDeathmatchStats (10 §5.6) ----
            S_FL_WDS1: begin
                if (wi_accelerate != 0 && wi_spstate != 4) begin
                    wi_accelerate <= 0;
                    for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) if (wi_plyr_in[fl_ii] != 0) begin
                        for (fl_jj = 0; fl_jj < 4; fl_jj = fl_jj + 1) if (wi_plyr_in[fl_jj] != 0)
                            wi_dm_frags16[fl_ii*4 + fl_jj] <= wi_plyr_frags16[fl_ii*4 + fl_jj];
                        wi_dm_totals[fl_ii] <= fl_fs[fl_ii];
                    end
                    wi_spstate <= 4;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WDS2)
                end else st <= S_FL_WDS2;
            end
            S_FL_WDS2: begin
                if (wi_spstate == 2) begin
                    if (intermission_tics[1:0] == 2'd0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_PISTOL; `CALL(S_S_STARTSOUND, S_FL_WDS3) end
                    else st <= S_FL_WDS3;
                end else if (wi_spstate == 4) begin
                    if (wi_accelerate != 0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_SLOP; `CALL(S_S_STARTSOUND, S_FL_WT_NP) end
                    else st <= S_FL_WT_EXIT;
                end else begin
                    if (wi_spstate[0]) begin
                        wi_cntpause <= wi_cntpause - 1;
                        if (wi_cntpause - 1 == 0) begin wi_spstate <= wi_spstate + 1; wi_cntpause <= FL_TICRATE; end
                    end
                    st <= S_FL_WT_EXIT;
                end
            end
            S_FL_WDS3: begin
                fl_wds_still <= fl_dm_tick;
                for (fl_ii = 0; fl_ii < 4; fl_ii = fl_ii + 1) if (wi_plyr_in[fl_ii] != 0) begin
                    for (fl_jj = 0; fl_jj < 4; fl_jj = fl_jj + 1)
                        if (wi_plyr_in[fl_jj] != 0 && wi_dm_frags16[fl_ii*4 + fl_jj] != wi_plyr_frags16[fl_ii*4 + fl_jj])
                            wi_dm_frags16[fl_ii*4 + fl_jj] <= fl_dm_step(wi_dm_frags16[fl_ii*4 + fl_jj], wi_plyr_frags16[fl_ii*4 + fl_jj]);
                    wi_dm_totals[fl_ii] <= fl_clamp99(fl_fs[fl_ii]);
                end
                st <= S_FL_WDS4;
            end
            S_FL_WDS4: begin
                if (fl_wds_still) st <= S_FL_WT_EXIT;
                else begin
                    wi_spstate <= wi_spstate + 1;
                    S_StartSound_origin <= 0; S_StartSound_sfx <= SFX_BAREXP; `CALL(S_S_STARTSOUND, S_FL_WT_EXIT)
                end
            end

            // =====================================================================================
            // 10 §6 finale (tic logic)
            // =====================================================================================
            // F_StartFinale (10 §6.1): register work, then a tail call of S_StartMusic
            S_FL_FSTART: begin
                gameaction <= FL_GA_NOTHING; gamestate <= FL_GS_FINALE; viewactive <= 0; automapactive <= 0;
                if (!is_doom2) begin
                    S_StartMusic_music <= MUS_VICTOR;
                    case (gameepisode)
                        2: begin finale_text <= TXT_FINALE_E2; finale_flatidx <= FL_BG_E2; end
                        3: begin finale_text <= TXT_FINALE_E3; finale_flatidx <= FL_BG_E3; end
                        4: begin finale_text <= TXT_FINALE_E4; finale_flatidx <= FL_BG_E4; end
                        default: begin finale_text <= TXT_FINALE_E1; finale_flatidx <= FL_BG_E1; end   // TODO(flow): episode >= 5
                    endcase
                end else begin
                    S_StartMusic_music <= MUS_READ_M;
                    case (gamemap)
                        6:  begin finale_text <= TXT_FINALE_MAP06; finale_flatidx <= FL_BG_06; end
                        11: begin finale_text <= TXT_FINALE_MAP11; finale_flatidx <= FL_BG_11; end
                        15: begin finale_text <= TXT_FINALE_MAP15; finale_flatidx <= FL_BG_15; end
                        20: begin finale_text <= TXT_FINALE_MAP20; finale_flatidx <= FL_BG_20; end
                        30: begin finale_text <= TXT_FINALE_MAP30; finale_flatidx <= FL_BG_30; end
                        31: begin finale_text <= TXT_FINALE_MAP31; finale_flatidx <= FL_BG_31; end
                        default: ;
                    endcase
                end
                finalestage <= 0; finale_tics <= 0;
                S_StartMusic_looping <= 1; st <= S_S_STARTMUSIC;
            end
            // F_StartCast (10 §6.3): tail call of S_StartMusic
            S_FL_FSTARTCAST: `MINFO(fl_castorder(0), MI_SEE_STATE, S_FL_FC1)
            S_FL_FC1: begin caststate <= mi_q; `STATE(mi_q, S_FL_FC2) end
            S_FL_FC2: begin
                wipegamestate <= 32'hFFFFFFFF;                            // 10 §7: the cast begins with a melt
                castnum <= 0; casttics <= `STT_TICS;
                castdeath <= 0; finalestage <= 2; castframes <= 0; castonmelee <= 0; castattacking <= 0;
                S_StartMusic_music <= MUS_EVIL; S_StartMusic_looping <= 1; st <= S_S_STARTMUSIC;
            end
            // F_Ticker (10 §6.1 each tic)
            S_FL_FTICKER: begin
                `PUSHF(480'd0)
                if (is_doom2 && $signed(finale_tics) > 50) begin fl_fft_i <= 0; st <= S_FL_FT1; end   // step 1
                else st <= S_FL_FT3;
            end
            S_FL_FT1: begin
                if (fl_fft_i == 4) st <= S_FL_FT3;
                else `MRD(fl_plp(fl_fft_i) + P_CMD_BUTTONS, S_FL_FT2)
            end
            S_FL_FT2: begin   // any of the four players, in game or not
                if (mrd != 0) begin
                    if (gamemap == 30) `CALL(S_FL_FSTARTCAST, S_FL_FT3)
                    else begin gameaction <= FL_GA_WORLDDONE; st <= S_FL_FT3; end
                end else begin fl_fft_i <= fl_fft_i + 1; st <= S_FL_FT1; end
            end
            S_FL_FT3: begin
                finale_tics <= finale_tics + 1;                           // step 2
                if (finalestage == 2) st <= S_FL_CT0;                      // step 3
                else if (is_doom2) st <= S_FL_FT_EXIT;
                else if (finalestage == 0) begin D_TextLen_txt <= finale_text; `CALL(S_D_TEXTLEN, S_FL_FT4) end
                else st <= S_FL_FT_EXIT;
            end
            S_FL_FT4: begin   // step 4
                if ($signed(finale_tics) > $signed(rv0 * 3 + 250)) begin
                    finale_tics <= 0; finalestage <= 1; wipegamestate <= 32'hFFFFFFFF;
                    if (gameepisode == 3) begin S_StartMusic_music <= MUS_BUNNY; S_StartMusic_looping <= 0; `CALL(S_S_STARTMUSIC, S_FL_FT_EXIT) end
                    else st <= S_FL_FT_EXIT;
                end else st <= S_FL_FT_EXIT;
            end
            S_FL_FT_EXIT: `POPF(S_FL_RETF)
            // F_CastTicker (10 §6.3), inside F_Ticker's frame.  Keys during the cast: S_FCAST_KEY (e_melt_states.vh)
            S_FL_CT0: begin
                casttics <= casttics - 1;
                if ($signed(casttics - 1) > 0) st <= S_FL_FT_EXIT;
                else `STATE(caststate, S_FL_CT1)
            end
            S_FL_CT1: begin
                fl_fct_stop <= 1'b0;
                if ($signed(`STT_TICS) == -1 || `STT_NEXT == 0) begin   // step 1: next character
                    castnum <= (castnum + 1 == 17) ? 0 : castnum + 1; castdeath <= 0;
                    fl_fct_t <= fl_castorder((castnum + 1 == 17) ? 0 : castnum + 1);
                    `MINFO(fl_castorder((castnum + 1 == 17) ? 0 : castnum + 1), MI_SEE_SOUND, S_FL_CT2)
                end else if (caststate == 154) begin fl_fct_stop <= 1'b1; fl_fct_t <= fl_castorder(castnum); st <= S_FL_CT5; end   // step 2
                else begin                                                // step 3
                    fl_fct_t <= fl_castorder(castnum);
                    caststate <= `STT_NEXT; castframes <= castframes + 1;
                    if (fl_cast_sound(`STT_NEXT) != 0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= fl_cast_sound(`STT_NEXT); `CALL(S_S_STARTSOUND, S_FL_CT5) end
                    else st <= S_FL_CT5;
                end
            end
            S_FL_CT2: begin
                if (mi_q != 0) begin S_StartSound_origin <= 0; S_StartSound_sfx <= mi_q; `CALL(S_S_STARTSOUND, S_FL_CT3) end
                else st <= S_FL_CT3;
            end
            S_FL_CT3: `MINFO(fl_fct_t, MI_SEE_STATE, S_FL_CT4)
            S_FL_CT4: begin caststate <= mi_q; castframes <= 0; st <= S_FL_CT5; end
            S_FL_CT5: begin   // step 4
                if (!fl_fct_stop && castframes == 12) begin
                    castattacking <= 1;
                    `MINFO(fl_fct_t, (castonmelee != 0) ? MI_MELEE_STATE : MI_MISSILE_STATE, S_FL_CT6)
                end else st <= S_FL_CT8;
            end
            S_FL_CT6: begin
                caststate <= mi_q; castonmelee <= castonmelee ^ 1;
                if (mi_q == 0) `MINFO(fl_fct_t, (castonmelee == 0) ? MI_MELEE_STATE : MI_MISSILE_STATE, S_FL_CT7)
                else st <= S_FL_CT8;
            end
            S_FL_CT7: begin caststate <= mi_q; st <= S_FL_CT8; end
            S_FL_CT8: `MINFO(fl_fct_t, MI_SEE_STATE, S_FL_CT9)
            S_FL_CT9: begin   // step 5
                if (fl_fct_stop || (castattacking != 0 && (castframes == 24 || caststate == mi_q))) begin
                    castattacking <= 0; castframes <= 0; caststate <= mi_q;
                    `STATE(mi_q, S_FL_CT10)
                end else `STATE(caststate, S_FL_CT10)
            end
            S_FL_CT10: begin casttics <= ($signed(`STT_TICS) == -1) ? 15 : `STT_TICS; st <= S_FL_FT_EXIT; end   // step 6

            // =====================================================================================
            // ch 11 sound logic (s_sound.c)
            // =====================================================================================
            S_S_STOPCHANNEL: begin chan_sfx[S_StopChannel_cnum[2:0]] <= 0; chan_origin[S_StopChannel_cnum[2:0]] <= 0; `RET_LEAF; end
            // 11 §3 step 5: of the sounds from the same source, the one on the lowest channel stops (leaf)
            S_S_STOPSOUND: begin
                if (fl_stop_c != 8) begin
                    chan_sfx[fl_stop_c] <= 0; chan_origin[fl_stop_c] <= 0;
                end
                `RET_LEAF;
            end
            S_S_PAUSESOUND: begin if (mus_playing != 0 && mus_paused == 0) mus_paused <= 1; `RET_LEAF; end
            S_S_RESUMESOUND: begin if (mus_playing != 0 && mus_paused != 0) mus_paused <= 0; `RET_LEAF; end
            // 11 §5.1 S_StartMusic
            S_S_STARTMUSIC: begin
                if ($signed(S_StartMusic_music) < 1 || $signed(S_StartMusic_music) >= NUMMUSIC) begin err_code <= 8'h65; st <= S_HALT; end
                else if (mus_playing == S_StartMusic_music) `RET_LEAF;
                else begin
                    `PUSHF(480'd0)
                    wl_n0 <= fl_lo(fl_cutup({fl_mus_rom[{S_StartMusic_music[6:0], 1'b1}][15:0], fl_mus_rom[{S_StartMusic_music[6:0], 1'b0}], 16'h5F44})); wl_n1 <= fl_hi(fl_cutup({fl_mus_rom[{S_StartMusic_music[6:0], 1'b1}][15:0], fl_mus_rom[{S_StartMusic_music[6:0], 1'b0}], 16'h5F44}));  // "D_"+name
                    `CALL(S_WCHECK, S_FL_SM1)
                end
            end
            S_FL_SM1: begin
                if (rv0[31]) begin err_code <= 8'h66; st <= S_HALT; end   // music lump missing
                else begin mus_playing <= S_StartMusic_music; mus_looping <= S_StartMusic_looping; mus_paused <= 0; `POPF(S_FL_RETF) end
            end
            // 03 §3 step 3 / 11 §5.2 S_Start: all sounds stop, the level's music (tail call of S_StartMusic)
            S_S_START: begin
                for (fl_ii = 0; fl_ii < 8; fl_ii = fl_ii + 1) if (chan_sfx[fl_ii] != 0) begin chan_sfx[fl_ii] <= 0; chan_origin[fl_ii] <= 0; end
                mus_paused <= 0; S_StartMusic_looping <= 1;
                if (is_doom2) begin S_StartMusic_music <= MUS_RUNNIN + gamemap - 1; st <= S_S_STARTMUSIC; end   // MAP36 on: fatal
                else if ($signed(gameepisode) < 4) begin S_StartMusic_music <= MUS_E1M1 + (gameepisode - 1) * 9 + gamemap - 1; st <= S_S_STARTMUSIC; end
                else `DIVS(fl_sx64(gamemap - 1), 32'sd9, S_FL_SST1)
            end
            S_FL_SST1: begin S_StartMusic_music <= fl_spmus(div_r[3:0]); st <= S_S_STARTMUSIC; end   // TODO(flow): episode >= 5

            // 11 §3 S_StartSound
            S_S_STARTSOUND: begin
                `PUSHF(480'd0)
                if ($signed(S_StartSound_sfx) < 1 || $signed(S_StartSound_sfx) >= NUMSFX) begin err_code <= 8'h64; st <= S_HALT; end
                else begin
                    fl_ss_pri <= sfx_rom[S_StartSound_sfx * 8 + 2];
                    fl_ss_vol <= snd_SfxVolume + ((sfx_rom[S_StartSound_sfx * 8 + 3] != 0) ? sfx_rom[S_StartSound_sfx * 8 + 5] : 0);
                    fl_ss_pitch <= (sfx_rom[S_StartSound_sfx * 8 + 3] != 0) ? sfx_rom[S_StartSound_sfx * 8 + 4] : 128;
                    st <= S_FL_SS0;
                end
            end
            S_FL_SS0: begin   // step 1: a linked sound plays another one instead
                if (sfx_rom[S_StartSound_sfx * 8 + 3] != 0 && $signed(fl_ss_vol) < 1) st <= S_FL_SS_EXIT;
                else begin
                    if ($signed(fl_ss_vol) > $signed(snd_SfxVolume)) fl_ss_vol <= snd_SfxVolume;
                    `MRD(fl_plp(consoleplayer) + P_MO, S_FL_SS1)
                end
            end
            S_FL_SS1: begin   // step 2 (no listener body: heard like nowhere)
                if (S_StartSound_origin != 0 && S_StartSound_origin != mrd && mrd != 0) begin
                    fl_adj_lis <= mrd; fl_adj_src <= S_StartSound_origin; `CALL(S_FL_ADJ, S_FL_SS2)
                end else begin fl_ss_sep <= FL_NORM_SEP; st <= S_FL_SS3; end
            end
            S_FL_SS2: begin
                fl_ss_sep <= (fl_adj_sx == fl_adj_lx && fl_adj_sy == fl_adj_ly) ? FL_NORM_SEP : fl_adj_sep;
                if (rv0 == 0) st <= S_FL_SS_EXIT;                         // step 3: not audible
                else begin fl_ss_vol <= fl_adj_vol; st <= S_FL_SS3; end
            end
            S_FL_SS3: begin   // step 4: one display draw for the pitch (13 #13)
                if ((S_StartSound_sfx >= SFX_SAWUP && S_StartSound_sfx <= SFX_SAWHIT) ||
                    (S_StartSound_sfx != SFX_ITEMUP && S_StartSound_sfx != SFX_TINK)) `M_RANDOM_STEP;
                // step 5: S_StopSound(origin)
                if (fl_ss_org_c != 8) begin
                    chan_sfx[fl_ss_org_c] <= 0; chan_origin[fl_ss_org_c] <= 0;
                end
                st <= S_FL_SS4;
            end
            S_FL_SS4: begin   // step 6: lowest free channel, else lowest with priority number >= the new one
                if (fl_free_c != 8) begin fl_ss_c <= fl_free_c; st <= S_FL_SS6; end
                else begin fl_ss_c <= 0; st <= S_FL_SS5; end
            end
            S_FL_SS5: begin
                if (fl_ss_c == 8) st <= S_FL_SS_EXIT;
                else if ($signed(sfx_rom[chan_sfx[fl_ss_c[2:0]] * 8 + 2]) >= $signed(fl_ss_pri)) begin
                    chan_sfx[fl_ss_c[2:0]] <= 0; chan_origin[fl_ss_c[2:0]] <= 0; st <= S_FL_SS6;
                end else fl_ss_c <= fl_ss_c + 1;
            end
            S_FL_SS6: begin   // step 7
                chan_sfx[fl_ss_c[2:0]] <= S_StartSound_sfx; chan_origin[fl_ss_c[2:0]] <= S_StartSound_origin;
                chan_vol[fl_ss_c[2:0]] <= fl_ss_vol; chan_sep[fl_ss_c[2:0]] <= fl_ss_sep; chan_pitch[fl_ss_c[2:0]] <= fl_ss_pitch;
                fl_snt_sfx <= S_StartSound_sfx; `CALL(S_FL_SNDT, S_FL_SS7)
            end
            S_FL_SS7: begin
                chan_endtic[fl_ss_c[2:0]] <= gametic + rv0; st <= S_FL_SS_EXIT;
                if (rv0 != 0) begin sn_tgl <= ~sn_tgl; sn_ch <= fl_ss_c[2:0]; sn_addr <= fl_snt_p + 24; sn_rate <= fl_snt_rate[15:0]; end   // sound output (e_snd.vh)
            end
            S_FL_SS_EXIT: `POPF(S_FL_RETF)

            // 11 §2.2 / §2.3 S_AdjustSoundParams(fl_adj_lis, fl_adj_src) -> rv0 audible, fl_adj_vol, fl_adj_sep
            S_FL_ADJ: begin
                `PUSHF(480'd0)
                if (fl_is_mobj(fl_adj_src)) `MRD(fl_adj_src + MO_X, S_FL_AJ1)
                else if (fl_is_sector(fl_adj_src)) `MRD(fl_adj_src + SEC_SOUNDX, S_FL_AJ1S)
                else if (fl_is_button(fl_adj_src)) begin
                    // 08 §10 (13 #29): y 0, x = raw remaining time of the NEXT place, 0 for the last place
                    if (fl_adj_src + FL_BUTTON_SIZE < BUTTONS_BASE + FL_MAXBUTTONS * FL_BUTTON_SIZE) `MRD(fl_adj_src + FL_BUTTON_SIZE + FL_BT_TIMER, S_FL_AJ_B)
                    else begin fl_adj_sx <= 0; fl_adj_sy <= 0; st <= S_FL_AJ3; end
                end else begin err_code <= 8'h67; st <= S_HALT; end       // bad sound origin
            end
            S_FL_AJ1:  begin fl_adj_sx <= mrd; `MRD(fl_adj_src + MO_Y, S_FL_AJ2) end
            S_FL_AJ1S: begin fl_adj_sx <= mrd; `MRD(fl_adj_src + SEC_SOUNDY, S_FL_AJ2) end
            S_FL_AJ_B: begin fl_adj_sx <= mrd; fl_adj_sy <= 0; st <= S_FL_AJ3; end
            S_FL_AJ2:  begin fl_adj_sy <= mrd; st <= S_FL_AJ3; end
            S_FL_AJ3:  `MRD(fl_adj_lis + MO_X, S_FL_AJ4)
            S_FL_AJ4:  begin fl_adj_lx <= mrd; `MRD(fl_adj_lis + MO_Y, S_FL_AJ5) end
            S_FL_AJ5:  begin fl_adj_ly <= mrd; fl_adj_dist <= aprox_dist(fl_adj_lx - fl_adj_sx, mrd - fl_adj_sy); st <= S_FL_AJ6; end
            S_FL_AJ6: begin
                if (gamemap != 8 && $signed(fl_adj_dist) > FL_S_CLIPPING_DIST) begin rv0 <= 0; st <= S_FL_AJ_EXIT; end   // §2.2 row 1
                else begin pa_x1 <= fl_adj_lx; pa_y1 <= fl_adj_ly; pa_x2 <= fl_adj_sx; pa_y2 <= fl_adj_sy; `CALL(S_PTOA, S_FL_AJ7) end
            end
            S_FL_AJ7: begin fl_adj_ang <= rv0; `MRD(fl_adj_lis + MO_ANGLE, S_FL_AJ8) end
            S_FL_AJ8: begin   // §2.3 step 1 (mistake kept)
                if (fl_adj_ang > mrd) `TRIG_SIN((fl_adj_ang - mrd) >> 19, S_FL_AJ9)
                else `TRIG_SIN((fl_adj_ang + (32'hFFFFFFFF - mrd)) >> 19, S_FL_AJ9)
            end
            S_FL_AJ9: begin mul_a <= 96 * 65536; mul_b <= trig_q; st <= S_FL_AJ10; end
            S_FL_AJ10: begin
                fl_adj_sep <= 128 - fl_sra16(`FIXMUL);                          // §2.3 step 2
                if ($signed(fl_adj_dist) < FL_S_CLOSE_DIST) begin fl_adj_vol <= snd_SfxVolume; st <= S_FL_AJ_RET; end
                else if (gamemap == 8) begin
                    mul_a <= snd_SfxVolume - 15;
                    mul_b <= fl_sra16(FL_S_CLIPPING_DIST - (($signed(fl_adj_dist) > FL_S_CLIPPING_DIST) ? FL_S_CLIPPING_DIST : fl_adj_dist));
                    st <= S_FL_AJ11;
                end else begin mul_a <= snd_SfxVolume; mul_b <= fl_sra16(FL_S_CLIPPING_DIST - fl_adj_dist); st <= S_FL_AJ11; end
            end
            S_FL_AJ11: `DIVS(fl_sx64(mul_p[31:0]), FL_S_ATTENUATOR, S_FL_AJ12)
            S_FL_AJ12: begin fl_adj_vol <= ((gamemap == 8) ? 15 : 0) + div_q[31:0]; st <= S_FL_AJ_RET; end
            S_FL_AJ_RET: begin rv0 <= ($signed(fl_adj_vol) > 0) ? 1 : 0; st <= S_FL_AJ_EXIT; end
            S_FL_AJ_EXIT: `POPF(S_FL_RETF)

            // sound_tics(fl_snt_sfx): length of a sound in tics, for freeing its channel (11 §4); output only.
            // TODO(flow): exact end time belongs to the mixer; invalid lumps (11 §6.1) end at the next update.
            S_FL_SNDT: begin
                `PUSHF(480'd0)
                wl_n0 <= fl_lo(fl_cutup({sfx_rom[fl_snd_link(fl_snt_sfx) * 8 + 1][15:0], sfx_rom[fl_snd_link(fl_snt_sfx) * 8], 16'h5344})); wl_n1 <= fl_hi(fl_cutup({sfx_rom[fl_snd_link(fl_snt_sfx) * 8 + 1][15:0], sfx_rom[fl_snd_link(fl_snt_sfx) * 8], 16'h5344}));  // "DS"+name
                `CALL(S_WCHECK, S_FL_NT1)
            end
            S_FL_NT1: begin
                if (rv0[31]) begin rv0 <= 0; st <= S_FL_NT_EXIT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_FL_NT2) end
            end
            S_FL_NT2: begin
                fl_snt_p <= rv0; fl_snt_len <= rv1;
                if ($signed(rv1) < 8) begin rv0 <= 0; st <= S_FL_NT_EXIT; end
                else begin fl_rd_ba <= rv0; `CALL(S_FL_RD32, S_FL_NT3) end
            end
            S_FL_NT3: begin
                if (rv0[15:0] != 16'd3) begin rv0 <= 0; st <= S_FL_NT_EXIT; end
                else begin fl_snt_rate <= rv0[31:16]; fl_rd_ba <= fl_snt_p + 4; `CALL(S_FL_RD32, S_FL_NT4) end
            end
            S_FL_NT4: begin
                sn_len <= rv0 - 32;   // sound output (e_snd.vh): played samples
                if ($signed(rv0) > $signed(fl_snt_len - 8) || $signed(rv0) <= 48 || fl_snt_rate == 0) begin rv0 <= 0; st <= S_FL_NT_EXIT; end
                else `DIVS(fl_sx64(rv0 - 32) * 35 + fl_snt_rate - 1, fl_snt_rate, S_FL_NT5)
            end
            S_FL_NT5: begin rv0 <= div_q[31:0]; st <= S_FL_NT_EXIT; end
            S_FL_NT_EXIT: `POPF(S_FL_RETF)

            // 11 §4 S_UpdateSounds: once per displayed picture, no draws
            S_S_UPDATESOUNDS: begin `PUSHF(480'd0) fl_su_c <= 0; st <= S_FL_SU1; end
            S_FL_SU1: begin
                if (fl_su_c == 8) `POPF(S_FL_RETF)
                else if (chan_sfx[fl_su_c[2:0]] == 0) fl_su_c <= fl_su_c + 1;
                else if ($signed(gametic) >= $signed(chan_endtic[fl_su_c[2:0]])) begin
                    chan_sfx[fl_su_c[2:0]] <= 0; chan_origin[fl_su_c[2:0]] <= 0; fl_su_c <= fl_su_c + 1;
                end else if (chan_origin[fl_su_c[2:0]] == 0 || chan_origin[fl_su_c[2:0]] == S_UpdateSounds_listener || S_UpdateSounds_listener == 0)
                    fl_su_c <= fl_su_c + 1;
                else begin fl_adj_lis <= S_UpdateSounds_listener; fl_adj_src <= chan_origin[fl_su_c[2:0]]; `CALL(S_FL_ADJ, S_FL_SU2) end
            end
            S_FL_SU2: begin
                if (rv0 == 0) begin chan_sfx[fl_su_c[2:0]] <= 0; chan_origin[fl_su_c[2:0]] <= 0; end
                else begin chan_vol[fl_su_c[2:0]] <= fl_adj_vol; chan_sep[fl_su_c[2:0]] <= fl_adj_sep; end
                fl_su_c <= fl_su_c + 1; st <= S_FL_SU1;
            end

            // =====================================================================================
            // st_stuff.c: status bar ticker (10 §1.4) and messages (10 §2)
            // =====================================================================================
            S_P_SETMESSAGE: `MWR(P_SetMessage_player + P_MESSAGE, P_SetMessage_txt + 1, call_ret)
            S_HU_START: begin
                message_on <= 0; message_dontfuckwithme <= 0; message_nottobeheard <= 0; hu_msg_txt <= 32'hFFFFFFFF;
                `RET_LEAF;   // TODO(flow): chat lines (not modelled)
            end
            // 10 §1.4 / 04 §7.1 step 9 ST_Start (leaf; includes HU_Start)
            S_ST_START: begin
                st_faceindex <= 0; st_oldhealth <= 32'hFFFFFFFF; fl_sts_i <= 0; st <= S_FL_STS1;
                // status bar drawing (e_sbar.vh): st_firsttime, old graphics of weapon numbers, face, keys forgotten
                sb_first <= 1'b1; sb_oldf <= -1;
                for (fl_ii = 0; fl_ii < 6; fl_ii = fl_ii + 1) sb_oldw[fl_ii] <= -1;
                for (fl_ii = 0; fl_ii < 3; fl_ii = fl_ii + 1) sb_oldk[fl_ii] <= -1;
            end
            S_FL_STS1: begin
                if (fl_sts_i == 9) begin
                    for (fl_ii = 0; fl_ii < 3; fl_ii = fl_ii + 1) st_keyboxes[fl_ii] <= 32'hFFFFFFFF;
                    message_on <= 0; message_dontfuckwithme <= 0; message_nottobeheard <= 0; hu_msg_txt <= 32'hFFFFFFFF;
                    `RET_LEAF;
                end else `MRD(fl_plp(consoleplayer) + P_WEAPONOWNED + fl_sts_i, S_FL_STS2)
            end
            S_FL_STS2: begin st_oldweaponsowned[fl_sts_i] <= mrd; fl_sts_i <= fl_sts_i + 1; st <= S_FL_STS1; end
            // 10 §2.2 HU_Ticker (leaf)
            S_HU_TICKER: begin
                if (message_counter != 0) begin                           // step 1
                    message_counter <= message_counter - 1;
                    if (message_counter - 1 == 0) begin message_on <= 0; message_nottobeheard <= 0; end
                end
                st <= S_FL_HU1;
            end
            S_FL_HU1: begin
                if (showMessages != 0 || message_dontfuckwithme != 0) `MRD(fl_plp(consoleplayer) + P_MESSAGE, S_FL_HU2)
                else `RET_LEAF;
            end
            S_FL_HU2: begin
                if ((mrd != 0 && message_nottobeheard == 0) || message_dontfuckwithme != 0) begin
                    hu_msg_txt <= mrd - 1; `MRD(fl_plp(consoleplayer) + P_MSGARG, S_FL_HU3)
                end else `RET_LEAF;
            end
            S_FL_HU3: begin hu_msg_arg <= mrd; message_on <= 1; `MWR(fl_plp(consoleplayer) + P_MESSAGE, 32'd0, S_FL_HU4) end
            S_FL_HU4: begin
                message_counter <= FL_HU_MSGTIMEOUT; message_nottobeheard <= message_dontfuckwithme; message_dontfuckwithme <= 0;
                `RET_LEAF;   // step 3: TODO(flow): chat letters in a network game
            end
            // 10 §1.4 ST_Ticker: once per tic of a level, first one display draw, always
            S_ST_TICKER: begin
                `PUSHF(480'd0)
                fl_stk_pl <= fl_plp(consoleplayer);
                st_randomnumber <= `M_RANDOM_NEXT; `M_RANDOM_STEP;
                fl_stk_i <= 0; st <= S_FL_STK_K;
            end
            S_FL_STK_K: begin   // ST_updateWidgets: keys (skull key wins)
                if (fl_stk_i == 3) `MRD(fl_stk_pl + P_MO, S_FL_STK_R1)
                else `MRD(fl_stk_pl + P_CARDS + fl_stk_i, S_FL_STK_K1)
            end
            S_FL_STK_K1: begin fl_stk_c <= mrd; `MRD(fl_stk_pl + P_CARDS + fl_stk_i + 3, S_FL_STK_K2) end
            S_FL_STK_K2: begin
                st_keyboxes[fl_stk_i] <= (mrd != 0) ? fl_stk_i + 3 : (fl_stk_c != 0) ? fl_stk_i : 32'hFFFFFFFF;
                fl_stk_i <= fl_stk_i + 1; st <= S_FL_STK_K;
            end
            S_FL_STK_R1: begin fl_stk_mo <= mrd;     `MRD(fl_stk_pl + P_ATTACKER, S_FL_STK_R2) end
            S_FL_STK_R2: begin fl_stk_att <= mrd;    `MRD(fl_stk_pl + P_HEALTH, S_FL_STK_R3) end
            S_FL_STK_R3: begin fl_stk_h <= mrd;      `MRD(fl_stk_pl + P_BONUSCOUNT, S_FL_STK_R4) end
            S_FL_STK_R4: begin fl_stk_bonus <= mrd;  `MRD(fl_stk_pl + P_DAMAGECOUNT, S_FL_STK_R5) end
            S_FL_STK_R5: begin fl_stk_dmg <= mrd;    `MRD(fl_stk_pl + P_ATTACKDOWN, S_FL_STK_R6) end
            S_FL_STK_R6: begin fl_stk_atk <= mrd;    `MRD(fl_stk_pl + P_CHEATS, S_FL_STK_R7) end
            S_FL_STK_R7: begin fl_stk_cheats <= mrd; `MRD(fl_stk_pl + P_POWERS, S_FL_STK_R8) end
            S_FL_STK_R8: begin fl_stk_pw0 <= mrd; fl_stk_i <= 0; st <= S_FL_STK_W; end
            S_FL_STK_W: begin
                if (fl_stk_i == 9) st <= S_FL_STK_PO;
                else `MRD(fl_stk_pl + P_WEAPONOWNED + fl_stk_i, S_FL_STK_W1)
            end
            S_FL_STK_W1: begin fl_stk_wo[fl_stk_i] <= mrd; fl_stk_i <= fl_stk_i + 1; st <= S_FL_STK_W; end
            S_FL_STK_PO: `DIVS(fl_sx64((100 - (($signed(fl_stk_h) > 100) ? 100 : fl_stk_h)) * 5), 32'sd101, S_FL_STK_PO1)   // pain level
            S_FL_STK_PO1: begin fl_stk_po <= div_q[31:0] << 3; `DIVS({32'd0, st_randomnumber}, 32'sd3, S_FL_STK_PO2) end
            S_FL_STK_PO2: begin fl_stk_rm3 <= div_r; st <= S_FL_STK_F1; end
            S_FL_STK_F1: begin   // step 1: dead
                if ($signed(st_priority) < 10 && fl_stk_h == 0) begin st_priority <= 9; st_faceindex <= FL_ST_DEADFACE; st_facecount <= 1; end
                st <= S_FL_STK_F2;
            end
            S_FL_STK_F2: begin   // step 2: new weapon
                if ($signed(st_priority) < 9 && fl_stk_bonus != 0) begin
                    for (fl_ii = 0; fl_ii < 9; fl_ii = fl_ii + 1) st_oldweaponsowned[fl_ii] <= fl_stk_wo[fl_ii];
                    if (fl_st_grin(0)) begin st_priority <= 8; st_facecount <= FL_ST_EVILGRINCOUNT; st_faceindex <= fl_stk_po + FL_ST_EVILGRINOFFSET; end
                end
                st <= S_FL_STK_F3;
            end
            S_FL_STK_F3: begin   // step 3: attacked
                if ($signed(st_priority) < 8 && fl_stk_dmg != 0 && fl_stk_att != 0 && fl_stk_att != fl_stk_mo && fl_stk_mo != 0) begin
                    st_priority <= 7;
                    if ($signed(fl_stk_h - st_oldhealth) > FL_ST_MUCHPAIN) begin
                        st_facecount <= FL_ST_TURNCOUNT; st_faceindex <= fl_stk_po + FL_ST_OUCHOFFSET; st <= S_FL_STK_F4;
                    end else `MRD(fl_stk_mo + MO_X, S_FL_STK_A1)
                end else st <= S_FL_STK_F4;
            end
            S_FL_STK_A1: begin pa_x1 <= mrd; `MRD(fl_stk_mo + MO_Y, S_FL_STK_A2) end
            S_FL_STK_A2: begin pa_y1 <= mrd; `MRD(fl_stk_att + MO_X, S_FL_STK_A3) end
            S_FL_STK_A3: begin pa_x2 <= mrd; `MRD(fl_stk_att + MO_Y, S_FL_STK_A4) end
            S_FL_STK_A4: begin pa_y2 <= mrd; `CALL(S_PTOA, S_FL_STK_A5) end
            S_FL_STK_A5: begin fl_stk_bad <= rv0; `MRD(fl_stk_mo + MO_ANGLE, S_FL_STK_A6) end
            S_FL_STK_A6: begin
                st_facecount <= FL_ST_TURNCOUNT; st_faceindex <= fl_stk_po + fl_face_turn(fl_stk_bad, mrd);
                st <= S_FL_STK_F4;
            end
            S_FL_STK_F4: begin   // step 4: other damage
                if ($signed(st_priority) < 7 && fl_stk_dmg != 0) begin
                    if ($signed(fl_stk_h - st_oldhealth) > FL_ST_MUCHPAIN) begin
                        st_priority <= 7; st_facecount <= FL_ST_TURNCOUNT; st_faceindex <= fl_stk_po + FL_ST_OUCHOFFSET;
                    end else begin
                        st_priority <= 6; st_facecount <= FL_ST_TURNCOUNT; st_faceindex <= fl_stk_po + FL_ST_RAMPAGEOFFSET;
                    end
                end
                st <= S_FL_STK_F5;
            end
            S_FL_STK_F5: begin   // step 5: firing
                if ($signed(st_priority) < 6) begin
                    if (fl_stk_atk != 0) begin
                        if (st_lastattackdown == 32'hFFFFFFFF) st_lastattackdown <= FL_ST_RAMPAGEDELAY;
                        else if (st_lastattackdown - 1 == 0) begin
                            st_priority <= 5; st_faceindex <= fl_stk_po + FL_ST_RAMPAGEOFFSET; st_facecount <= 1; st_lastattackdown <= 1;
                        end else st_lastattackdown <= st_lastattackdown - 1;
                    end else st_lastattackdown <= 32'hFFFFFFFF;
                end
                st <= S_FL_STK_F6;
            end
            S_FL_STK_F6: begin   // step 6: god
                if ($signed(st_priority) < 5 && (fl_stk_cheats[1] || fl_stk_pw0 != 0)) begin
                    st_priority <= 4; st_faceindex <= FL_ST_GODFACE; st_facecount <= 1;
                end
                st <= S_FL_STK_F7;
            end
            S_FL_STK_F7: begin   // step 7: straight
                if (st_facecount == 0) begin st_faceindex <= fl_stk_po + fl_stk_rm3; st_facecount <= FL_ST_STRAIGHTFACECOUNT; st_priority <= 0; end
                st <= S_FL_STK_F8;
            end
            S_FL_STK_F8: begin st_facecount <= st_facecount - 1; fl_stk_i <= 0; fl_stk_sum <= 0; st <= S_FL_STK_FR; end   // step 8
            S_FL_STK_FR: begin   // frags
                if (fl_stk_i == 4) begin st_fragscount <= fl_stk_sum; `MRD(fl_stk_pl + P_HEALTH, S_FL_STK_OH) end
                else `MRD(fl_stk_pl + P_FRAGS + fl_stk_i, S_FL_STK_FR1)
            end
            S_FL_STK_FR1: begin
                fl_stk_sum <= (fl_stk_i != consoleplayer) ? fl_stk_sum + mrd : fl_stk_sum - mrd;
                fl_stk_i <= fl_stk_i + 1; st <= S_FL_STK_FR;
            end
            S_FL_STK_OH: begin st_oldhealth <= mrd; `POPF(S_FL_RETF) end
