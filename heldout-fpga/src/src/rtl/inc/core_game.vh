// ===========================================================================
// core_game.vh : start, main loop, tics, game flow, recordings, title loop (01, 12)
// ===========================================================================

// ---- start of the program (01 1.1) ----
C_BOOT: begin `RD(WAD_BASE + 4, C_BOOT + 1) end
C_BOOT + 1: begin numlumps <= mrd; `RD(WAD_BASE + 8, C_BOOT + 2) end
C_BOOT + 2: begin wad_dir <= WAD_BASE + mrd[26:0]; gt_i <= 0; st <= C_BOOT + 3; end
// player numbers
C_BOOT + 3: if (gt_i == 4) st <= C_BOOT + 4; else begin `WR32(A_PLAYER(gt_i[1:0]) + PL_NUM, gt_i, C_BOOT + 3) gt_i <= gt_i + 1; end
// game (16 2.1 by contents): first MAP01 or E1M1 in file order
C_BOOT + 4: begin gt_i <= 0; st <= C_BOOT + 5; end
C_BOOT + 5: if (gt_i == numlumps) `FATAL(8'h30) else `RD(wad_dir + {gt_i[22:0], 4'd8}, C_BOOT + 6)
C_BOOT + 6: begin ld_w0 <= mrd; `RD(wad_dir + {gt_i[22:0], 4'd12}, C_BOOT + 7) end
C_BOOT + 7: begin
  if (NORMNAME(ld_w0, mrd) == {32'h0000_0031, 32'h3050_414D}) begin gamemode <= GM_COMMERCIAL; st <= C_BOOT + 10; end   // MAP01
  else if (NORMNAME(ld_w0, mrd) == {32'h0, 32'h314D_3145}) begin gamemode <= GM_SHAREWARE; st <= C_BOOT + 8; end      // E1M1
  else begin gt_i <= gt_i + 1; st <= C_BOOT + 5; end
end
// edition of Doom: retail if E4M1 (not the very first lump), registered if E3M1
C_BOOT + 8: begin a0 <= 32'h314D_3445; a1 <= 0; `CALL(F_LUMPNUM, C_BOOT + 9) end
C_BOOT + 9: begin
  if (!r0[31] && r0 != 0) begin gamemode <= GM_RETAIL; ver_ultimate <= 1'b1; st <= C_BOOT + 12; end
  else begin a0 <= 32'h314D_3345; a1 <= 0; `CALL(F_LUMPNUM, C_BOOT + 11) end
end
C_BOOT + 11: begin if (!r0[31] && r0 != 0) gamemode <= GM_REGISTERED; ver_ultimate <= 1'b0; st <= C_BOOT + 12; end
C_BOOT + 10: begin ver_ultimate <= 1'b0; st <= C_BOOT + 12; end    // Doom II: version 1.9 for the Freedoom recordings
C_BOOT + 12: begin a0 <= 32'h3350_414D; a1 <= 32'h31; `CALL(F_LUMPNUM, C_BOOT + 13) end   // MAP31
C_BOOT + 13: begin has_map31 <= !r0[31]; a0 <= 32'h59414C50; a1 <= 32'h4C4150; `CALL(F_LUMPNUM, C_BOOT + 14) end  // PLAYPAL
C_BOOT + 14: begin a0 <= r0; `CALL(F_LUMPPTR, C_BOOT + 15) end
C_BOOT + 15: begin lump_playpal <= r0; a0 <= 32'h45455246; a1 <= 32'h4D4F4F44; `CALL(F_LUMPNUM, C_BOOT + 16) end   // FREEDOOM
C_BOOT + 16: if (!r0[31]) `CALL(C_DEH, C_BOOT + 17) else st <= C_BOOT + 17;
C_BOOT + 17: `CALL(F_R_INIT, C_BOOT + 18)
C_BOOT + 18: `CALL(F_INITSPECIALS, C_BOOT + 19)
C_BOOT + 19: `CALL(F_UI_INIT, C_BOOT + 20)
C_BOOT + 20: `CALL(F_S_INIT, C_BOOT + 21)
C_BOOT + 21: begin
  // 01 1.1 step 5: what to begin with
  gametic <= 0; maketic <= 0; usegamma <= 0;
  if (cfg_playdemo != 0) begin
    singledemo <= 1'b1; timingdemo <= cfg_timedemo; gameaction <= GA_PLAYDEMO; demo_num <= {29'd0, cfg_playdemo};
    st <= C_MAIN;
  end else if (cfg_warp) begin
    in_skill <= cfg_skill; in_episode <= cfg_episode; in_map <= cfg_map; `CALL(C_INITNEW, C_MAIN)
  end else begin
    gameaction <= GA_NOTHING; demosequence <= 32'hFFFFFFFF; advancedemo <= 1'b1; st <= C_MAIN;
  end
end

// ---- main loop (01 3.5) ----
C_MAIN: begin
  // input reports
  if (!kq_empty) begin kq_pop <= 1'b1; a0 <= {23'd0, kq[kq_head]}; `CALL(F_UI_RESPONDER, C_MAIN + 1) end
  else st <= C_MAIN + 3;
end
C_MAIN + 1: begin
  if (r0 == 0) begin
    // player's controls (01 2.2 step 6)
    if (a0[7:0] == 8'hFF) begin if (a0[8]) sendpause <= 1'b1; end
    else if (a0[7:0] == 8'hD8 && a0[8] && gamestate == GS_LEVEL && deathmatch == 0) begin
      // F12: next viewed player
      displayplayer <= displayplayer + 2'd1;
    end else gamekeydown[a0[7:0]] <= a0[8];
  end
  st <= C_MAIN;
end
C_MAIN + 3: begin
  if (timingdemo || cfg_nodraw) begin
    // as fast as possible: one command, one tic
    `CALL(F_M_TICKER, C_MAIN + 4)
  end else if (maketic != tic_count && (maketic - gametic) < 3) begin
    `CALL(F_M_TICKER, C_MAIN + 4)
  end else if (maketic != tic_count) begin
    maketic <= tic_count;       // time beyond 3 waiting commands is lost
    st <= C_MAIN + 6;
  end else st <= C_MAIN + 6;
end
C_MAIN + 4: `CALL(C_BUILD, C_MAIN + 5)
C_MAIN + 5: begin if (!timingdemo && !cfg_nodraw && maketic + 1 != tic_count) maketic <= maketic + 1; else maketic <= maketic + 1; st <= C_MAIN + 6; end
C_MAIN + 6: begin
  // run every waiting command
  if (gametic != maketic) begin
    if (advancedemo) `CALL(C_ADV, C_MAIN + 7)
    else st <= C_MAIN + 7;
  end else if (main_n != 0) begin main_n <= 0; st <= C_MAIN + 9; end
  else st <= C_MAIN;  // wait for the next time step
end
C_MAIN + 7: `CALL(C_GTICK, C_MAIN + 8)
C_MAIN + 8: begin gametic <= gametic + 1; dbg_gametic <= gametic + 1; main_n <= main_n + 1; st <= C_MAIN + 6; end
C_MAIN + 9: begin a0 <= A_PLAYER(consoleplayer); `RD(A_PLAYER(consoleplayer) + PL_MO, C_MAIN + 10) end
C_MAIN + 10: begin a0 <= mrd; `CALL(F_S_UPDATE, C_MAIN + 11) end
C_MAIN + 11: if (cfg_nodraw) st <= C_MAIN; else `CALL(F_UI_DRAWER, C_MAIN)

// ---- making a command (01 2.5) for the local player; stored in the command buffer of the local player at CORE_TMP ----
C_BUILD: begin
  cmd_fwd <= 0; cmd_side <= 0; cmd_turn <= 0; cmd_buttons <= 0;
  if (gamekeydown[8'hAC] || gamekeydown[8'hAE]) turnheld <= turnheld + 1; else turnheld <= 0;
  st <= C_BUILD + 1;
end
C_BUILD + 1: begin : build1
  reg run, strafe; reg [31:0] tv, f, s;
  run = gamekeydown[8'hB6]; strafe = gamekeydown[8'hB8];
  tv = SLT(turnheld, 6) ? 32'd320 : (run ? 32'd1280 : 32'd640);
  f = 0; s = 0;
  if (strafe) begin
    if (gamekeydown[8'hAE]) s = s + (run ? 32'd40 : 32'd24);
    if (gamekeydown[8'hAC]) s = s - (run ? 32'd40 : 32'd24);
  end else begin
    if (gamekeydown[8'hAE]) cmd_turn <= 32'd0 - tv + ((gamekeydown[8'hAC]) ? tv : 32'd0);
    else if (gamekeydown[8'hAC]) cmd_turn <= tv;
  end
  if (gamekeydown[8'hAD]) f = f + (run ? 32'd50 : 32'd25);
  if (gamekeydown[8'hAF]) f = f - (run ? 32'd50 : 32'd25);
  if (gamekeydown[8'h2E]) s = s + (run ? 32'd40 : 32'd24);   // '.'
  if (gamekeydown[8'h2C]) s = s - (run ? 32'd40 : 32'd24);   // ','
  if (SGT(f, 50)) f = 50; if (SLT(f, -50)) f = -50;
  if (SGT(s, 50)) s = 50; if (SLT(s, -50)) s = -50;
  cmd_fwd <= f; cmd_side <= s;
  cmd_buttons <= (gamekeydown[8'h9D] ? 32'd1 : 32'd0) | (gamekeydown[8'h20] ? 32'd2 : 32'd0) |
                 (gamekeydown[8'h31] ? 32'd4 | (0 << 3) : gamekeydown[8'h32] ? 32'd4 | (1 << 3) : gamekeydown[8'h33] ? 32'd4 | (2 << 3) :
                  gamekeydown[8'h34] ? 32'd4 | (3 << 3) : gamekeydown[8'h35] ? 32'd4 | (4 << 3) : gamekeydown[8'h36] ? 32'd4 | (5 << 3) :
                  gamekeydown[8'h37] ? 32'd4 | (6 << 3) : gamekeydown[8'h38] ? 32'd4 | (7 << 3) : 32'd0);
  st <= C_BUILD + 2;
end
C_BUILD + 2: begin
  if (sendpause) begin sendpause <= 1'b0; cmd_buttons <= 32'd129; end
  st <= C_BUILD + 3;
end
// store: forward s8, side s8, turn s16 at CORE_TMP; buttons at CORE_TMP+7
C_BUILD + 3: `WR32(CORE_TMP, {cmd_turn[15:0], cmd_side[7:0], cmd_fwd[7:0]}, C_BUILD + 4)
C_BUILD + 4: `WR32(CORE_TMP + 4, {cmd_buttons[7:0], 24'd0}, C_RETURN)

// ---- one tic (01 3.1) ----
C_GTICK: begin gt_i <= 0; st <= C_GTICK + 1; end
// 3. rebirth
C_GTICK + 1: begin
  if (gt_i == 4) st <= C_GTICK + 5;
  else if (playeringame[gt_i[1:0]]) `RD(A_PLAYER(gt_i[1:0]) + PL_PLAYERSTATE, C_GTICK + 2)
  else begin gt_i <= gt_i + 1; st <= C_GTICK + 1; end
end
C_GTICK + 2: begin
  if (mrd == PST_REBORN) begin
    if (!netgame) gameaction <= GA_LOADLEVEL;
    else begin a0 <= gt_i; `CALL(C_SPOT, C_GTICK + 3) end
  end
  gt_i <= gt_i + 1; if (!(mrd == PST_REBORN && netgame)) st <= C_GTICK + 1;
end
C_GTICK + 3: st <= C_GTICK + 1;
// 4. pending changes
C_GTICK + 5: begin
  case (gameaction)
    GA_NOTHING: begin gt_i <= 0; st <= C_GTICK + 10; end
    GA_LOADLEVEL: `CALL(C_DLOAD, C_GTICK + 5)
    GA_NEWGAME: begin
      // 01 4.3
      demoplayback <= 1'b0; netdemo <= 1'b0; netgame <= 1'b0; deathmatch <= 0;
      playeringame <= 4'b0001; consoleplayer <= 0; respawnparm <= 0; fastparm <= 0; nomonsters <= 0;
      `CALL(C_INITNEW, C_GTICK + 5)
    end
    GA_PLAYDEMO: `CALL(C_DEMO, C_GTICK + 5)
    GA_COMPLETED: `CALL(C_COMPL, C_GTICK + 5)
    GA_VICTORY: begin gameaction <= GA_NOTHING; `CALL(F_F_START, C_GTICK + 5) end
    GA_WORLDDONE: begin gameaction <= GA_NOTHING; gamestate <= GS_LEVEL; st <= C_GTICK + 6; end
    default: gameaction <= GA_NOTHING;   // load, save, screen shot: not implemented
  endcase
end
C_GTICK + 6: `RD(WMINFO + WMI_NEXT, C_GTICK + 7)
C_GTICK + 7: begin gamemap <= mrd + 1; viewactive <= 1'b1; `CALL(C_DLOAD, C_GTICK + 5) end
// 5. commands
C_GTICK + 10: begin
  if (gt_i == 4) begin gt_i <= 0; st <= C_GTICK + 20; end
  else if (playeringame[gt_i[1:0]]) begin
    if (gt_i[1:0] == consoleplayer) `RD(CORE_TMP, C_GTICK + 11)
    else `RD(A_PLAYER(gt_i[1:0]) + PL_CMD, C_GTICK + 11)   // other players: command keeps its old content
  end else begin gt_i <= gt_i + 1; st <= C_GTICK + 10; end
end
C_GTICK + 11: `WR32(A_PLAYER(gt_i[1:0]) + PL_CMD, mrd, C_GTICK + 12)
C_GTICK + 12: `RD((gt_i[1:0] == consoleplayer) ? CORE_TMP + 4 : A_PLAYER(gt_i[1:0]) + PL_CMD + 4, C_GTICK + 13)
C_GTICK + 13: `WR32(A_PLAYER(gt_i[1:0]) + PL_CMD + 4, mrd, C_GTICK + 14)
C_GTICK + 14: begin
  if (demoplayback) begin
    if (demo_p >= demo_end) st <= C_GTICK + 17;
    else `RD(demo_p, C_GTICK + 15)
  end else st <= C_GTICK + 16;
end
C_GTICK + 15: begin
  if (mrd[7:0] == 8'h80) st <= C_GTICK + 17;
  else begin
    demo_p <= demo_p + 4;
    `WR32(A_PLAYER(gt_i[1:0]) + PL_CMD, {mrd[23:16], 8'd0, mrd[15:0]}, C_GTICK + 18)
    ld_w1 <= mrd;
  end
end
C_GTICK + 18: `WR8(A_PLAYER(gt_i[1:0]) + PL_CMD_BUTTONS, ld_w1[31:24], C_GTICK + 16)
// end of the recording (12 3.3)
C_GTICK + 17: begin
  if (timingdemo || singledemo) begin
`ifndef SYNTHESIS
    $display("DEMO END: gametic %0d leveltime %0d", gametic, leveltime);
`endif
    fatal_code <= 8'hFF; st <= S_HALT;
  end else begin
    demoplayback <= 1'b0; netdemo <= 1'b0; netgame <= 1'b0; deathmatch <= 0; playeringame <= playeringame & 4'b0001;
    respawnparm <= 0; fastparm <= 0; nomonsters <= 0; consoleplayer <= 0;
    advancedemo <= 1'b1;
    gt_i <= 4; st <= C_GTICK + 10;   // the rest of the tic still runs
  end
end
C_GTICK + 16: begin
  // turbo warning (01 3.3 step 3): mark only
  `RD(A_PLAYER(gt_i[1:0]) + PL_CMD_FWD, C_GTICK + 19)
end
C_GTICK + 19: begin
  if (SGT(SX8(mrd[7:0]), 50)) turbomark[gt_i[1:0]] <= 1'b1;
  gt_i <= gt_i + 1; st <= C_GTICK + 10;
end
// 6. pause and save buttons
C_GTICK + 20: begin
  if (gt_i == 4) st <= C_GTICK + 23;
  else if (playeringame[gt_i[1:0]]) `RD(A_PLAYER(gt_i[1:0]) + PL_CMD_BUTTONS, C_GTICK + 21)
  else begin gt_i <= gt_i + 1; st <= C_GTICK + 20; end
end
C_GTICK + 21: begin
  if (mrd[7] && mrd[1:0] == 2'd1) begin paused <= !paused; a0 <= paused ? 32'd0 : 32'd1; `CALL(F_S_PAUSE, C_GTICK + 22) end
  else st <= C_GTICK + 22;
end
C_GTICK + 22: begin gt_i <= gt_i + 1; st <= C_GTICK + 20; end
// 7. the phase
C_GTICK + 23: begin
  case (gamestate)
    GS_LEVEL: `CALL(C_TICKER, C_GTICK + 24)
    GS_INTERMISSION: `CALL(F_WI_TICKER, C_RETURN)
    GS_FINALE: `CALL(F_F_TICKER, C_RETURN)
    default: begin
      // title page (01 7)
      pagetic <= pagetic - 1;
      if (SLT(pagetic - 1, 0)) advancedemo <= 1'b1;
      `RET;
    end
  endcase
end
C_GTICK + 24: `CALL(F_UI_TICKER, C_RETURN)

// ---- the level (01 3.1, 04 1.1) ----
C_TICKER: begin
  if (paused) `RET
  else if (menuactive && !netgame && !demoplayback) `RD(A_PLAYER(consoleplayer) + PL_VIEWZ, C_TICKER + 1)
  else begin tk_i <= 0; st <= C_TICKER + 2; end
end
C_TICKER + 1: if (mrd != 1) `RET else begin tk_i <= 0; st <= C_TICKER + 2; end
C_TICKER + 2: begin
  if (tk_i == 4) st <= C_TICKER + 4;
  else if (playeringame[tk_i[1:0]]) begin a0 <= A_PLAYER(tk_i[1:0]); `CALL(C_PTHINK, C_TICKER + 3) end
  else begin tk_i <= tk_i + 1; st <= C_TICKER + 2; end
end
C_TICKER + 3: begin tk_i <= tk_i + 1; st <= C_TICKER + 2; end
C_TICKER + 4: `CALL(C_RUNTH, C_TICKER + 5)
C_TICKER + 5: `CALL(F_UPDATESPECIALS, C_TICKER + 6)
C_TICKER + 6: if (deathmatch == 2) `CALL(C_RESPIT, C_TICKER + 7) else st <= C_TICKER + 7;
C_TICKER + 7: begin leveltime <= leveltime + 1; `RET; end

// ---- thinkers in order of creation (04 1.1 step 2) ----
C_RUNTH: `RD(THINKERCAP + TH_NEXT, C_RUNTH + 1)
C_RUNTH + 1: begin
  rt_cur <= mrd;
  if (mrd == THINKERCAP) `RET
  else `RD(mrd + TH_FUNC, C_RUNTH + 2)
end
C_RUNTH + 2: begin
  if (mrd == TK_REMOVED) `RD(rt_cur + TH_NEXT, C_RUNTH + 3)
  else if (mrd == TK_MOBJ) begin a0 <= rt_cur; `CALL(F_MOBJTHINKER, C_RUNTH + 7) end
  else if (mrd == TK_NONE) st <= C_RUNTH + 7;
  else begin a0 <= rt_cur; `CALL(F_MOVERTHINK, C_RUNTH + 7) end
end
C_RUNTH + 3: begin rt_next <= mrd; `RD(rt_cur + TH_PREV, C_RUNTH + 4) end
C_RUNTH + 4: begin rt_prev <= mrd; `WR32(rt_next + TH_PREV, mrd, C_RUNTH + 5) end
C_RUNTH + 5: `WR32(rt_prev + TH_NEXT, rt_next, C_RUNTH + 6)
C_RUNTH + 6: begin `WR32(FREEQ + {fq_tail, 2'b00}, rt_cur, C_RUNTH + 7) fq_tail <= fq_tail + 16'd1; end
C_RUNTH + 7: `RD(rt_cur + TH_NEXT, C_RUNTH + 1)

// ---- items coming back (04 8.2) ----
C_RESPIT: begin
  if (iquehead == iquetail) `RET
  else `RD(ITEMQUE + {iquetail[6:0], 4'd12}, C_RESPIT + 1)
end
C_RESPIT + 1: if (SLT(leveltime - mrd, 1050)) `RET else `RD(ITEMQUE + {iquetail[6:0], 4'd0}, C_RESPIT + 2)
C_RESPIT + 2: begin ri_x <= {mrd[15:0], 16'd0}; ri_y <= {mrd[31:16], 16'd0}; a0 <= {mrd[15:0], 16'd0}; a1 <= {mrd[31:16], 16'd0};
  `CALL(F_POINTINSUBSEC, C_RESPIT + 3) end
C_RESPIT + 3: `RD(r0 + SS_SECTOR, C_RESPIT + 4)
C_RESPIT + 4: `RD(mrd + SEC_FLOORH, C_RESPIT + 5)
C_RESPIT + 5: begin a0 <= ri_x; a1 <= ri_y; a2 <= mrd; a3 <= MT_ITEM_FOG; `CALL(F_SPAWNMOBJ, C_RESPIT + 6) end
C_RESPIT + 6: begin a0 <= r0; a1 <= SFX_ITMBK; `CALL(F_S_STARTSOUND, C_RESPIT + 7) end
C_RESPIT + 7: `RD(ITEMQUE + {iquetail[6:0], 4'd4}, C_RESPIT + 8)
C_RESPIT + 8: begin ri_type <= SX16(mrd[31:16]); ri_i <= 0; st <= C_RESPIT + 9; end
C_RESPIT + 9: if (ri_i == NUM_TYPES) `FATAL(8'h22) else `RD(A_INFO(ri_i) + MI_DOOMEDNUM, C_RESPIT + 10)
C_RESPIT + 10: if (mrd == ri_type) `RD(A_INFO(ri_i) + MI_FLAGS, C_RESPIT + 11) else begin ri_i <= ri_i + 1; st <= C_RESPIT + 9; end
C_RESPIT + 11: begin a0 <= ri_x; a1 <= ri_y; a2 <= (mrd & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ; a3 <= ri_i; `CALL(F_SPAWNMOBJ, C_RESPIT + 12) end
C_RESPIT + 12: begin ri_mo <= r0; `RD(ITEMQUE + {iquetail[6:0], 4'd0}, C_RESPIT + 13) end
C_RESPIT + 13: `WR32(ri_mo + MO_SPAWN_X, mrd, C_RESPIT + 14)
C_RESPIT + 14: `RD(ITEMQUE + {iquetail[6:0], 4'd4}, C_RESPIT + 15)
C_RESPIT + 15: begin ri_x <= SX16(mrd[15:0]); `WR32(ri_mo + MO_SPAWN_X + 4, mrd, C_RESPIT + 16) end
C_RESPIT + 16: `RD(ITEMQUE + {iquetail[6:0], 4'd8}, C_RESPIT + 17)
C_RESPIT + 17: begin `WR16(ri_mo + MO_SPAWN_X + 8, mrd, C_RESPIT + 18) a0 <= ri_x; a1 <= 45; end
C_RESPIT + 18: `CALL(F_IDIV, C_RESPIT + 19)
C_RESPIT + 19: begin iquetail <= (iquetail + 1) & 32'd127; `WR32(ri_mo + MO_ANGLE, {r0[2:0], 29'd0}, C_RETURN) end

// ---- starting a game (01 4.1): in_skill, in_episode, in_map ----
C_INITNEW: begin
  if (paused) begin paused <= 1'b0; a0 <= 0; `CALL(F_S_PAUSE, C_INITNEW + 1) end
  else st <= C_INITNEW + 1;
end
C_INITNEW + 1: begin
  if (SGT(in_skill, 4)) in_skill <= 4;
  if (ver_ultimate) begin if (in_episode == 0) in_episode <= 4; end
  else begin if (SLT(in_episode, 1)) in_episode <= 1; else if (SGT(in_episode, 3)) in_episode <= 3; end
  st <= C_INITNEW + 2;
end
C_INITNEW + 2: begin
  if (gamemode == GM_SHAREWARE && SGT(in_episode, 1)) in_episode <= 1;
  if (SLT(in_map, 1)) in_map <= 1;
  else if (gamemode != GM_COMMERCIAL && SGT(in_map, 9)) in_map <= 9;
  prndindex <= 0; rndindex <= 0;
  respawnmonsters <= (in_skill == 4) || respawnparm;
  gt_i <= 477;
  st <= C_INITNEW + 3;
end
// fast monsters (01 4.4)
C_INITNEW + 3: begin
  if (fastparm || (in_skill == 4 && gameskill != 4)) begin ld_t0 <= 1; st <= C_INITNEW + 4; end
  else if (in_skill != 4 && gameskill == 4) begin ld_t0 <= 2; st <= C_INITNEW + 4; end
  else st <= C_INITNEW + 10;
end
C_INITNEW + 4: if (gt_i == 490) st <= C_INITNEW + 6; else `RD(A_STATE(gt_i) + ST_TICS, C_INITNEW + 5)
C_INITNEW + 5: begin `WR32(A_STATE(gt_i) + ST_TICS, (ld_t0 == 1) ? SHR(mrd, 1) : (mrd << 1), C_INITNEW + 4) gt_i <= gt_i + 1; end
C_INITNEW + 6: `WR32(A_INFO(MT_BARON_SHOT) + MI_SPEED, (ld_t0 == 1) ? 32'h140000 : 32'hF0000, C_INITNEW + 7)
C_INITNEW + 7: `WR32(A_INFO(MT_CACODEMON_SHOT) + MI_SPEED, (ld_t0 == 1) ? 32'h140000 : 32'hA0000, C_INITNEW + 8)
C_INITNEW + 8: `WR32(A_INFO(MT_IMP_SHOT) + MI_SPEED, (ld_t0 == 1) ? 32'h140000 : 32'hA0000, C_INITNEW + 10)
C_INITNEW + 10: begin gt_i <= 0; st <= C_INITNEW + 11; end
C_INITNEW + 11: if (gt_i == 4) st <= C_INITNEW + 12; else begin `WR32(A_PLAYER(gt_i[1:0]) + PL_PLAYERSTATE, PST_REBORN, C_INITNEW + 11) gt_i <= gt_i + 1; end
C_INITNEW + 12: begin
  usergame <= 1'b1; paused <= 1'b0; demoplayback <= 1'b0; automapactive <= 1'b0; viewactive <= 1'b1;
  gameepisode <= in_episode; gamemap <= in_map; gameskill <= in_skill;
  // sky (01 4.1 step 10)
  if (gamemode == GM_COMMERCIAL) begin a0 <= 32'h31594B53 + ((SLT(in_map, 12)) ? 32'd0 : (SLT(in_map, 21)) ? 32'h01000000 : 32'h02000000) - 32'h00000000; end
  else a0 <= 32'h30594B53 + {((in_episode >= 1 && in_episode <= 4) ? in_episode[7:0] : 8'd1), 24'd0};
  a1 <= 0;
  st <= C_INITNEW + 13;
end
C_INITNEW + 13: begin
  // "SKY" + digit: bytes S K Y d -> word {d, Y, K, S}
  if (gamemode == GM_COMMERCIAL) a0 <= {(SLT(gamemap, 12) ? 8'h31 : SLT(gamemap, 21) ? 8'h32 : 8'h33), 8'h59, 8'h4B, 8'h53};
  else a0 <= {8'h30 + ((gameepisode >= 1 && gameepisode <= 4) ? gameepisode[7:0] : 8'd1), 8'h59, 8'h4B, 8'h53};
  st <= C_INITNEW + 14;
end
C_INITNEW + 14: `CALL(F_R_TEXTURENUM, C_INITNEW + 15)
C_INITNEW + 15: begin skytexture <= r0; `CALL(C_DLOAD, C_RETURN) end

// ---- playing a recording (12 3.1): demosequence 1..4 names DEMOn ----
C_DEMO: begin gameaction <= GA_NOTHING; a0 <= 32'h4F4D4544; a1 <= {24'd0, 8'h30 + demo_num[7:0]}; `CALL(F_LUMPNUM, C_DEMO + 1) end
C_DEMO + 1: if (r0[31]) `FATAL(8'h40) else begin a0 <= r0; `CALL(F_LUMPPTR, C_DEMO + 2) end
C_DEMO + 2: begin demo_p <= r0[26:0]; demo_end <= r0[26:0] + r1[26:0]; `RD(r0, C_DEMO + 3) end
C_DEMO + 3: begin
  if (mrd[7:0] != 8'd109) `FATAL(8'h41)
  else begin
    in_skill <= mrd[15:8]; in_episode <= mrd[23:16]; in_map <= mrd[31:24];
    `RD(demo_p + 4, C_DEMO + 4)
  end
end
C_DEMO + 4: begin
  deathmatch <= mrd[7:0]; respawnparm <= mrd[15:8] != 0; fastparm <= mrd[23:16] != 0; nomonsters <= mrd[31:24] != 0;
  `RD(demo_p + 8, C_DEMO + 5)
end
C_DEMO + 5: begin
  consoleplayer <= mrd[1:0];
  playeringame <= {mrd[31:24] != 0, mrd[23:16] != 0, mrd[15:8] != 0, 1'b0};
  st <= C_DEMO + 6;
end
C_DEMO + 6: `RD(demo_p + 12, C_DEMO + 7)
C_DEMO + 7: begin
  playeringame[3] <= mrd[7:0] != 0;
  if (playeringame[1]) begin netgame <= 1'b1; netdemo <= 1'b1; end
  demo_p <= demo_p + 13;
  `CALL(C_INITNEW, C_DEMO + 8)
end
C_DEMO + 8: begin usergame <= 1'b0; demoplayback <= 1'b1; `RET; end

// ---- title loop step (01 7) ----
C_ADV: begin
  advancedemo <= 1'b0; usergame <= 1'b0; paused <= 1'b0; gameaction <= GA_NOTHING;
  `WR32(A_PLAYER(consoleplayer) + PL_PLAYERSTATE, PST_LIVE, C_ADV + 1)
end
C_ADV + 1: begin
  if (ver_ultimate) demosequence <= (demosequence + 1 == 7) ? 0 : demosequence + 1;
  else demosequence <= (demosequence + 1 == 6) ? 0 : demosequence + 1;
  st <= C_ADV + 2;
end
C_ADV + 2: begin
  case (demosequence)
    0: begin pagetic <= (gamemode == GM_COMMERCIAL) ? 32'd385 : 32'd170; gamestate <= GS_DEMOSCREEN;
         pagename0 <= 32'h4C544954; pagename1 <= 32'h43495045;   // TITLEPIC
         a0 <= (gamemode == GM_COMMERCIAL) ? MUS_DM2TTL : MUS_INTRO; a1 <= 0; `CALL(F_S_CHANGEMUSIC, C_RETURN) end
    1: begin gameaction <= GA_PLAYDEMO; demo_num <= 1; `RET; end
    2: begin pagetic <= 32'd200; gamestate <= GS_DEMOSCREEN; pagename0 <= 32'h44455243; pagename1 <= 32'h5449; `RET; end // CREDIT
    3: begin gameaction <= GA_PLAYDEMO; demo_num <= 2; `RET; end
    4: begin
         gamestate <= GS_DEMOSCREEN;
         if (gamemode == GM_COMMERCIAL) begin pagetic <= 32'd385; pagename0 <= 32'h4C544954; pagename1 <= 32'h43495045;
           a0 <= MUS_DM2TTL; a1 <= 0; `CALL(F_S_CHANGEMUSIC, C_RETURN) end
         else begin pagetic <= 32'd200;
           if (ver_ultimate) begin pagename0 <= 32'h44455243; pagename1 <= 32'h5449; end
           else begin pagename0 <= 32'h504C4548; pagename1 <= 32'h32; end   // HELP2
           `RET; end
       end
    default: begin gameaction <= GA_PLAYDEMO; demo_num <= (demosequence == 5) ? 32'd3 : 32'd4; `RET; end   // 5: DEMO3, 6: DEMO4
  endcase
end

// ---- level completed (01 6.2) ----
C_COMPL: begin gameaction <= GA_NOTHING; gt_i <= 0; st <= C_COMPL + 1; end
C_COMPL + 1: begin
  if (gt_i == 4) st <= C_COMPL + 12;
  else if (playeringame[gt_i[1:0]]) begin ld_t0 <= 0; st <= C_COMPL + 2; end
  else begin gt_i <= gt_i + 1; st <= C_COMPL + 1; end
end
C_COMPL + 2: begin // powers (6) and cards (6): offsets 44..91
  if (ld_t0 == 12) st <= C_COMPL + 3;
  else begin `WR32(A_PLAYER(gt_i[1:0]) + PL_POWERS + {ld_t0[3:0], 2'b00}, 0, C_COMPL + 2) ld_t0 <= ld_t0 + 1; end
end
C_COMPL + 3: `RD(A_PLAYER(gt_i[1:0]) + PL_MO, C_COMPL + 4)
C_COMPL + 4: begin ld_p <= mrd; `RD(mrd + MO_FLAGS, C_COMPL + 5) end
C_COMPL + 5: `WR32(ld_p + MO_FLAGS, mrd & ~MF_SHADOW, C_COMPL + 6)
C_COMPL + 6: `WR32(A_PLAYER(gt_i[1:0]) + PL_EXTRALIGHT, 0, C_COMPL + 7)
C_COMPL + 7: `WR32(A_PLAYER(gt_i[1:0]) + PL_FIXEDCOLORMAP, 0, C_COMPL + 8)
C_COMPL + 8: `WR32(A_PLAYER(gt_i[1:0]) + PL_DAMAGECOUNT, 0, C_COMPL + 9)
C_COMPL + 9: begin `WR32(A_PLAYER(gt_i[1:0]) + PL_BONUSCOUNT, 0, C_COMPL + 1) gt_i <= gt_i + 1; end
C_COMPL + 12: begin
  automapactive <= 1'b0;
  if (gamemode != GM_COMMERCIAL && gamemap == 8) begin gameaction <= GA_VICTORY; `RET; end
  else if (gamemode != GM_COMMERCIAL && gamemap == 9) begin gt_i <= 0; st <= C_COMPL + 13; end
  else st <= C_COMPL + 14;
end
C_COMPL + 13: if (gt_i == 4) st <= C_COMPL + 14; else begin `WR32(A_PLAYER(gt_i[1:0]) + PL_DIDSECRET, 1, C_COMPL + 13) gt_i <= gt_i + 1; end
C_COMPL + 14: `RD(A_PLAYER(consoleplayer) + PL_DIDSECRET, C_COMPL + 15)
C_COMPL + 15: `WR32(WMINFO + WMI_DIDSECRET, mrd, C_COMPL + 16)
C_COMPL + 16: `WR32(WMINFO + WMI_EPSD, gameepisode - 1, C_COMPL + 17)
C_COMPL + 17: `WR32(WMINFO + WMI_LAST, gamemap - 1, C_COMPL + 18)
C_COMPL + 18: begin
  if (gamemode == GM_COMMERCIAL) begin
    if (secretexit) begin
      if (gamemap == 15) `WR32(WMINFO + WMI_NEXT, 30, C_COMPL + 19)
      else if (gamemap == 31) `WR32(WMINFO + WMI_NEXT, 31, C_COMPL + 19)
      else st <= C_COMPL + 19;
    end else begin
      if (gamemap == 31 || gamemap == 32) `WR32(WMINFO + WMI_NEXT, 15, C_COMPL + 19)
      else `WR32(WMINFO + WMI_NEXT, gamemap, C_COMPL + 19)
    end
  end else begin
    if (secretexit) `WR32(WMINFO + WMI_NEXT, 8, C_COMPL + 19)
    else if (gamemap == 9) begin
      case (gameepisode)
        1: `WR32(WMINFO + WMI_NEXT, 3, C_COMPL + 19)
        2: `WR32(WMINFO + WMI_NEXT, 5, C_COMPL + 19)
        3: `WR32(WMINFO + WMI_NEXT, 6, C_COMPL + 19)
        4: `WR32(WMINFO + WMI_NEXT, 2, C_COMPL + 19)
        default: st <= C_COMPL + 19;
      endcase
    end else `WR32(WMINFO + WMI_NEXT, gamemap, C_COMPL + 19)
  end
end
C_COMPL + 19: `WR32(WMINFO + WMI_MAXKILLS, totalkills, C_COMPL + 20)
C_COMPL + 20: `WR32(WMINFO + WMI_MAXITEMS, totalitems, C_COMPL + 21)
C_COMPL + 21: `WR32(WMINFO + WMI_MAXSECRET, totalsecret, C_COMPL + 22)
C_COMPL + 22: `WR32(WMINFO + WMI_MAXFRAGS, 0, C_COMPL + 23)
C_COMPL + 23: `WR32(WMINFO + WMI_PARTIME, (gamemode == GM_COMMERCIAL && gamemap == 33) ? -32'd168538955 : 32'd35 * PARTIME(gamemode == GM_COMMERCIAL, gameepisode, gamemap), C_COMPL + 24)
C_COMPL + 24: begin `WR32(WMINFO + WMI_PNUM, consoleplayer, C_COMPL + 25) gt_i <= 0; end
C_COMPL + 25: begin
  if (gt_i == 4) begin gamestate <= GS_INTERMISSION; viewactive <= 1'b0; automapactive <= 1'b0; `CALL(F_WI_START, C_RETURN) end
  else `WR32(WMINFO + WMI_PLYR + {gt_i[1:0], 6'd0}, playeringame[gt_i[1:0]], C_COMPL + 26)
end
C_COMPL + 26: `RD(A_PLAYER(gt_i[1:0]) + PL_KILLCOUNT, C_COMPL + 27)
C_COMPL + 27: `WR32(WMINFO + WMI_PLYR + {gt_i[1:0], 6'd4}, mrd, C_COMPL + 28)
C_COMPL + 28: `RD(A_PLAYER(gt_i[1:0]) + PL_ITEMCOUNT, C_COMPL + 29)
C_COMPL + 29: `WR32(WMINFO + WMI_PLYR + {gt_i[1:0], 6'd8}, mrd, C_COMPL + 30)
C_COMPL + 30: `RD(A_PLAYER(gt_i[1:0]) + PL_SECRETCOUNT, C_COMPL + 31)
C_COMPL + 31: `WR32(WMINFO + WMI_PLYR + {gt_i[1:0], 6'd12}, mrd, C_COMPL + 32)
C_COMPL + 32: `WR32(WMINFO + WMI_PLYR + {gt_i[1:0], 6'd16}, leveltime, C_COMPL + 33)
C_COMPL + 33: begin ld_t0 <= 0; st <= C_COMPL + 34; end
C_COMPL + 34: if (ld_t0 == 4) begin gt_i <= gt_i + 1; st <= C_COMPL + 25; end
              else `RD(A_PLAYER(gt_i[1:0]) + PL_FRAGS + {ld_t0[1:0], 2'b00}, C_COMPL + 35)
C_COMPL + 35: begin `WR32(WMINFO + WMI_PLYR + {gt_i[1:0], 6'd20} + {ld_t0[1:0], 2'b00}, mrd, C_COMPL + 34) ld_t0 <= ld_t0 + 1; end

// ---- exits (01 6.1) ----
F_EXITLEVEL: begin secretexit <= 1'b0; gameaction <= GA_COMPLETED; `RET; end
F_SECRETEXIT: begin secretexit <= (gamemode == GM_COMMERCIAL && !has_map31) ? 1'b0 : 1'b1; gameaction <= GA_COMPLETED; `RET; end

// ---- rebirth in a network game (04 7.2): a0 = player number ----
C_SPOT: begin cs_num <= a0; `RD(A_PLAYER(a0[1:0]) + PL_MO, C_SPOT + 1) end
C_SPOT + 1: begin cs_mo <= mrd; `WR32(mrd + MO_PLAYER, 0, C_SPOT + 2) end
C_SPOT + 2: begin cs_mt <= PSTARTS + {cs_num[1:0], 4'd0}; ld_t3 <= 32'hFFFFFFFF; st <= C_SPOT + 3; end
// test own start (ld_t3 = -1), then starts 0..3
C_SPOT + 3: `RD(cs_mt, C_SPOT + 4)
C_SPOT + 4: begin cs_x <= {mrd[15:0], 16'd0}; cs_y <= {mrd[31:16], 16'd0}; a0 <= cs_mo; a1 <= {mrd[15:0], 16'd0}; a2 <= {mrd[31:16], 16'd0};
  `CALL(F_CHECKPOSITION, C_SPOT + 5) end
C_SPOT + 5: begin
  if (r0 != 0) st <= C_SPOT + 10;     // free
  else if (ld_t3 == 3) begin cs_mt <= PSTARTS + {cs_num[1:0], 4'd0}; st <= C_SPOT + 20; end  // none free: own start anyway
  else begin ld_t3 <= ld_t3 + 1; cs_mt <= PSTARTS + {ld_t3[1:0] + 2'd1, 4'd0}; st <= C_SPOT + 3; end
end
// free: queue of bodies, fog, then the body
C_SPOT + 10: begin
  if (SGE(bodyqueslot, 32)) `RD(BODYQUE + {bodyqueslot[4:0], 2'b00}, C_SPOT + 11)
  else st <= C_SPOT + 12;
end
C_SPOT + 11: begin a0 <= mrd; `CALL(F_REMOVEMOBJ, C_SPOT + 12) end
C_SPOT + 12: begin `WR32(BODYQUE + {bodyqueslot[4:0], 2'b00}, cs_mo, C_SPOT + 13) bodyqueslot <= bodyqueslot + 1; end
C_SPOT + 13: begin a0 <= cs_x; a1 <= cs_y; `CALL(F_POINTINSUBSEC, C_SPOT + 14) end
C_SPOT + 14: `RD(r0 + SS_SECTOR, C_SPOT + 15)
C_SPOT + 15: begin cs_tmp <= mrd; `RD(cs_mt + 4, C_SPOT + 16) end
C_SPOT + 16: begin a0 <= SX16(mrd[15:0]); a1 <= 45; `CALL(F_IDIV, C_SPOT + 17) end
C_SPOT + 17: begin cs_ang <= {29'd0, r0[2:0]}; `RD(cs_tmp + SEC_FLOORH, C_SPOT + 18) end
C_SPOT + 18: begin
  case (cs_ang[2:0])
    3'd0: begin a0 <= cs_x + 32'd1310700; a1 <= cs_y + 32'd500; end
    3'd1: begin a0 <= cs_x + 32'd926460; a1 <= cs_y + 32'd927160; end
    3'd2: begin a0 <= cs_x - 32'd500; a1 <= cs_y + 32'd1310700; end
    3'd3: begin a0 <= cs_x - 32'd927160; a1 <= cs_y + 32'd926460; end
    3'd4: begin a0 <= cs_x + 32'd500; a1 <= cs_y + 32'd876761216; end
    3'd5: begin a0 <= cs_x + 32'd1311720; a1 <= cs_y - 32'd1309700; end
    3'd6: begin a0 <= cs_x + 32'd500; a1 <= cs_y + 32'd500; end
    default: begin a0 <= cs_x + 32'd927160; a1 <= cs_y + 32'd1311720; end
  endcase
  a2 <= mrd; a3 <= MT_TELEPORT_FOG; `CALL(F_SPAWNMOBJ, C_SPOT + 19)
end
C_SPOT + 19: begin cs_tmp <= r0; `RD(A_PLAYER(consoleplayer) + PL_VIEWZ, C_SPOT + 21) end
C_SPOT + 21: if (mrd != 1) begin a0 <= cs_tmp; a1 <= SFX_TELEPT; `CALL(F_S_STARTSOUND, C_SPOT + 20) end else st <= C_SPOT + 20;
// create the body of player cs_num at start cs_mt (the start's own type is ignored: the record is copied with our number)
C_SPOT + 20: `RD(cs_mt, C_SPOT + 22)
C_SPOT + 22: `WR32(CORE_TMP + 16, mrd, C_SPOT + 23)
C_SPOT + 23: `RD(cs_mt + 4, C_SPOT + 24)
C_SPOT + 24: `WR32(CORE_TMP + 20, {cs_num[15:0] + 16'd1, mrd[15:0]}, C_SPOT + 25)
C_SPOT + 25: begin a0 <= CORE_TMP + 16; `CALL(F_SPAWNPLAYER, C_RETURN) end

// ---- the intermission has ended (01 6.4): called by u10 ----
F_WORLDDONE: begin
  gameaction <= GA_WORLDDONE;
  if (secretexit) `WR32(A_PLAYER(consoleplayer) + PL_DIDSECRET, 1, C_DONE + 1) else st <= C_DONE + 1;
end
C_DONE + 1: begin
  if (gamemode == GM_COMMERCIAL && ((gamemap == 15 || gamemap == 31) ? secretexit : (gamemap == 6 || gamemap == 11 || gamemap == 20 || gamemap == 30)))
    `CALL(F_F_START, C_RETURN)
  else `RET
end
