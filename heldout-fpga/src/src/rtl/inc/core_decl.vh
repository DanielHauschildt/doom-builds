// ===========================================================================
// core_decl.vh : registers of the core (chapters 01-04, 12, 15) and the game-wide
// globals that every subsystem may read (and, where noted, write).
// ===========================================================================
localparam [15:0] F_PRESENT = 16'h001B; // upload palette if needed, stream the framebuffer to the display, wait
localparam [15:0] F_PLAYERREBORN = 16'h001C; // internal
localparam [15:0] F_SPAWNPLAYER = 16'h001D; // internal
localparam [15:0] F_CHECKSPOT = 16'h001E; // internal
localparam [15:0] F_WORLDDONE = 16'h001F; // u10: the intermission (or its text) has ended (01 6.4)

// ---- game state (01) ----
localparam [2:0] GS_LEVEL = 0, GS_INTERMISSION = 1, GS_FINALE = 2, GS_DEMOSCREEN = 3;
localparam [3:0] GA_NOTHING = 0, GA_LOADLEVEL = 1, GA_NEWGAME = 2, GA_LOADGAME = 3, GA_SAVEGAME = 4, GA_PLAYDEMO = 5,
                 GA_COMPLETED = 6, GA_VICTORY = 7, GA_WORLDDONE = 8, GA_SCREENSHOT = 9;
localparam [1:0] GM_SHAREWARE = 0, GM_REGISTERED = 1, GM_RETAIL = 2, GM_COMMERCIAL = 3;
reg [2:0]  gamestate;         // written by core (and u10 finale/intermission when they end via core routines)
reg [3:0]  gameaction;        // u10 may set GA_WORLDDONE etc. through core routines
reg [31:0] gameskill, gameepisode, gamemap;
reg [1:0]  gamemode;
reg        ver_ultimate;      // 1: Ultimate Doom rules (freedoom1); 0: version 1.9 (freedoom2)
reg        has_map31;
reg [31:0] leveltime, gametic, maketic;
reg [31:0] deathmatch;
reg        netgame, netdemo;
reg [3:0]  playeringame;
reg [1:0]  consoleplayer, displayplayer;
reg        demoplayback, singledemo, timingdemo;
reg [26:0] demo_p, demo_end;
reg        paused;            // u10 never writes it; core toggles
reg        menuactive;        // written by u10
reg        automapactive;     // written by u10 (core clears at level completion via u10? -> core clears directly)
reg        viewactive, usergame;
reg        respawnmonsters, respawnparm, fastparm, nomonsters;
reg [31:0] totalkills, totalitems, totalsecret;
reg        secretexit;
reg [31:0] skytexture;        // texture number of the sky (01 4.1), read by r09
reg [31:0] skyflatnum;        // flat number of F_SKY1, set by r09 (F_R_SETUPLEVEL / F_R_INIT)
reg [31:0] validcount;        // shared counter for "visited once" marks (p05)
reg [3:0]  cur_palette;       // wanted palette 0..13, written by u10 (status bar)
reg [2:0]  usegamma;          // brightness curve 0..4, written by u10
reg [3:0]  loaded_palette; reg [2:0] loaded_gamma; reg pal_valid;
reg [31:0] wipegamestate;     // u10 owns; core sets to -1 at level start ("next picture begins with a melt")
reg [31:0] demosequence, pagetic;
reg [31:0] pagename0, pagename1;  // lump name of the title page (u10 F_PAGE_DRAW draws it)
reg        advancedemo;
reg [31:0] bodyqueslot, iquehead, iquetail;
reg [31:0] dm_count;          // remembered deathmatch starts
reg [255:0] gamekeydown;
reg [31:0] turnheld;
reg        sendpause;
reg [3:0]  turbomark;
reg        loadlevel_in_progress;

// ---- WAD ----
reg [31:0] numlumps;
reg [26:0] wad_dir;           // address of the directory
reg [31:0] lump_playpal;      // address of PLAYPAL data

// ---- level data (03 2) ---- addresses are byte addresses in RAM
reg [31:0] maplump;
reg [31:0] numvertexes, numsectors, numsides, numlines, numsegs, numsubsectors, numnodes, numthings;
reg [26:0] vertexes, sectors, sides, lines, segs, subsectors, nodes, linebuffer, blocklinks;
reg [26:0] bmap_lump;         // address of the BLOCKMAP lump (s16 entries; entry k at bmap_lump + 2k)
reg [31:0] bmap_len;
reg [31:0] bmaporgx, bmaporgy, bmapwidth, bmapheight;   // origin is fixed point
reg [26:0] rejectmatrix;
reg [31:0] rejectlen;
reg [31:0] totallines;        // length of all sector line lists together (03 2.9)
reg [26:0] dummysector;       // the made-up back sector of 03 2.5
reg [26:0] level_alloc;       // bump pointer in LEVEL_BASE
reg [26:0] pool_bump;
reg [15:0] fq_head, fq_tail;  // free queue of thinker slots

localparam [26:0] THINKERCAP = GLB_CORE + 27'h000;   // prev @0, next @4
localparam [26:0] WMINFO     = GLB_CORE + 27'h100;   // intermission data, see WMI_*
localparam [26:0] PSTARTS    = GLB_CORE + 27'h300;   // 4 x 16: x,y,angle,type,options (s16 each)
localparam [26:0] DMSTARTS   = GLB_CORE + 27'h400;   // 10 x 16
localparam [26:0] BODYQUE    = GLB_CORE + 27'h500;   // 32 x 4
localparam [26:0] ITEMQUE    = GLB_CORE + 27'h600;   // 128 x 16: mapthing (10 bytes) at 0, time at 12
localparam [26:0] CORE_TMP   = GLB_CORE + 27'h1000;  // scratch
localparam [26:0] FREEQ      = FREE_BASE;           // 65536 x 4
localparam WMI_EPSD = 0, WMI_DIDSECRET = 4, WMI_LAST = 8, WMI_NEXT = 12, WMI_MAXKILLS = 16, WMI_MAXITEMS = 20,
           WMI_MAXSECRET = 24, WMI_MAXFRAGS = 28, WMI_PARTIME = 32, WMI_PNUM = 36,
           WMI_PLYR = 64 /* + 64*i: in 0, skills 4, sitems 8, ssecret 12, stime 16, frags 20 (4 x 4) */;

// ---- core state blocks (64 states each) ----
localparam [15:0] CB = 16'h0080;
localparam [15:0]
  C_BOOT   = CB + 16'h0000, C_UTIL = CB + 16'h0040, C_P2A = CB + 16'h0080, C_PIS = CB + 16'h00C0,
  C_STP    = CB + 16'h0100, C_USTP = CB + 16'h0140, C_LUMP = CB + 16'h0180, C_THK = CB + 16'h01C0,
  C_SPAWN  = CB + 16'h0200, C_REMOVE = CB + 16'h0240, C_SETST = CB + 16'h0280, C_PUFF = CB + 16'h02C0,
  C_MISS   = CB + 16'h0300, C_PMISS = CB + 16'h0340, C_EXPL = CB + 16'h0380, C_MTHINK = CB + 16'h03C0,
  C_XYM    = CB + 16'h0400, C_ZM = CB + 16'h0440, C_NRESP = CB + 16'h0480, C_PTHINK = CB + 16'h04C0,
  C_PTH2   = CB + 16'h0500, C_CALCH = CB + 16'h0540, C_DEATH = CB + 16'h0580, C_TICKER = CB + 16'h05C0,
  C_RUNTH  = CB + 16'h0600, C_LOAD = CB + 16'h0640, C_LOAD2 = CB + 16'h0680, C_LOAD3 = CB + 16'h06C0,
  C_LOAD4  = CB + 16'h0700, C_GROUP = CB + 16'h0740, C_THINGS = CB + 16'h0780, C_SMT = CB + 16'h07C0,
  C_SPL    = CB + 16'h0800, C_REBORN = CB + 16'h0840, C_GTICK = CB + 16'h0880, C_GACT = CB + 16'h08C0,
  C_INITNEW= CB + 16'h0900, C_DLOAD = CB + 16'h0940, C_DEMO = CB + 16'h0980, C_ADV = CB + 16'h09C0,
  C_MAIN   = CB + 16'h0A00, C_BUILD = CB + 16'h0A40, C_PRES = CB + 16'h0A80, C_DEH = CB + 16'h0AC0,
  C_DEH2   = CB + 16'h0B00, C_COMPL = CB + 16'h0B40, C_SPOT = CB + 16'h0B80, C_RESPIT = CB + 16'h0BC0,
  C_DONE   = CB + 16'h0C00, C_SPEC = CB + 16'h0C40, C_DEH3 = CB + 16'h0C80;
localparam [15:0] C_RETURN = C_UTIL + 0;   // a state that only returns

// ---- registers of individual core routines ----
reg [31:0] u_dx, u_dy, u_num, u_den; reg [2:0] u_oct;               // point to angle
reg [31:0] pis_x, pis_y, pis_n, pis_nx, pis_ny, pis_ndx; reg [26:0] pis_nd; // point in subsector
reg [26:0] stp_mo, stp_ss, stp_sec, stp_head; reg [31:0] stp_x, stp_y, stp_flags, stp_bx, stp_by; // (un)set position
reg [63:0] ln_t; reg [31:0] ln_i, ln_w0;                             // lump lookup
reg [26:0] nt_slot; reg [6:0] nt_i;                                  // new thinker
reg [26:0] at_th, at_last; reg [31:0] at_kind;                       // add thinker
reg [26:0] sp_mo; reg [31:0] sp_x, sp_y, sp_z, sp_type, sp_flags, sp_height, sp_state; reg [26:0] sp_info; // spawn
reg [26:0] rm_mo; reg [31:0] rm_flags, rm_type;                      // remove
reg [26:0] ss_mo; reg [31:0] ss_state, ss_next, ss_act;              // set state
reg [26:0] pf_mo; reg [31:0] pf_x, pf_y, pf_z, pf_dmg, pf_r1, pf_kind;  // puff / blood
reg [26:0] ms_src, ms_dst, ms_th; reg [31:0] ms_type, ms_an, ms_speed, ms_dist, ms_r1, ms_slope; // missiles
reg [26:0] ex_mo;                                                     // explode
reg [26:0] mt_mo; reg [31:0] mt_tics;                                 // mobj thinker
reg [26:0] xy_mo, xy_pl, xy_plmo; reg [31:0] xy_xmove, xy_ymove, xy_x, xy_y, xy_momx, xy_momy, xy_flags, xy_tx, xy_ty; // xy movement
reg [26:0] zm_mo, zm_pl, zm_tgt; reg [31:0] zm_z, zm_momz, zm_floorz, zm_ceilz, zm_height, zm_flags, zm_tz, zm_dist; // z movement
reg [26:0] nr_mo, nr_new; reg [31:0] nr_x, nr_y, nr_sx, nr_sy, nr_ang, nr_opt, nr_type; // nightmare respawn
reg [26:0] pt_pl, pt_mo; reg [31:0] pt_flags, pt_cmd, pt_buttons, pt_w, pt_angle, pt_tmp; reg [1:0] pt_num; // player think
reg [31:0] ch_bob, ch_vh, ch_dvh, ch_z, ch_ceil, ch_sin;              // calc height
reg [31:0] onground;                                                  // "player on ground" (04 9.4), one for all players
reg [26:0] rt_cur, rt_next, rt_prev;                                  // run thinkers
reg [31:0] tk_i;                                                      // ticker loop
reg [31:0] ld_i, ld_n, ld_t0, ld_t1, ld_t2, ld_t3, ld_w0, ld_w1; reg [26:0] ld_src, ld_dst, ld_p, ld_q; // level loading
reg [31:0] gl_left, gl_right, gl_top, gl_bottom;                      // group lines boxes
reg [31:0] smt_x, smt_y, smt_ang, smt_type, smt_opt, smt_i, smt_flags; reg [26:0] smt_mo, smt_src; // spawn map thing
reg [26:0] spl_pl, spl_mo, spl_th; reg [31:0] spl_num;               // spawn player
reg [31:0] gt_i;                                                      // G_Ticker loops
reg [31:0] in_skill, in_episode, in_map;                              // G_InitNew arguments
reg [31:0] cmd_fwd, cmd_side, cmd_turn, cmd_buttons;                  // command being built (01 2.5)
reg [31:0] pr_i, pr_r, pr_g, pr_b; reg [26:0] pr_src;                 // present
reg [31:0] dh_line_start, dh_frame, dh_val, dh_sign, dh_key0, dh_key1, dh_mode, dh_c, dh_k; reg [26:0] dh_p, dh_end, dh_lp; // dehacked
reg [31:0] cs_num, cs_x, cs_y, cs_ang; reg [26:0] cs_mt, cs_mo, cs_tmp; // check spot
reg [31:0] ri_i, ri_x, ri_y, ri_type; reg [26:0] ri_mo;                // item respawn
reg [31:0] main_n;
// temporaries assigned only with blocking '=' inside one state
reg [31:0] zm_dl, cht_vh, cht_dvh, ldt_b;
reg [31:0] demo_num;   // 1..4: DEMOn
reg [31:0] dh_tmp, dh_tmp2;
reg [26:0] dh_txtdst;

// par times in seconds (01 6.5)
function [31:0] PARTIME(input d2, input [31:0] ep, input [31:0] mp);
  reg [8:0] t;
  begin
    t = 0;
    if (d2 || ep == 4) begin
      case (d2 ? mp : mp + 1)
        1: t=30; 2: t=90; 3: t=120; 4: t=120; 5: t=90; 6: t=150; 7: t=120; 8: t=120; 9: t=270; 10: t=90;
        11: t=210; 12: t=150; 13: t=150; 14: t=150; 15: t=210; 16: t=150; 17: t=420; 18: t=150; 19: t=210; 20: t=150;
        21: t=240; 22: t=150; 23: t=180; 24: t=150; 25: t=150; 26: t=300; 27: t=330; 28: t=420; 29: t=300; 30: t=180;
        31: t=120; 32: t=30; default: t=0;
      endcase
    end else begin
      case ({ep[1:0], mp[3:0]})
        {2'd1,4'd1}: t=30;  {2'd1,4'd2}: t=75;  {2'd1,4'd3}: t=120; {2'd1,4'd4}: t=90;  {2'd1,4'd5}: t=165;
        {2'd1,4'd6}: t=180; {2'd1,4'd7}: t=180; {2'd1,4'd8}: t=30;  {2'd1,4'd9}: t=165;
        {2'd2,4'd1}: t=90;  {2'd2,4'd2}: t=90;  {2'd2,4'd3}: t=90;  {2'd2,4'd4}: t=120; {2'd2,4'd5}: t=90;
        {2'd2,4'd6}: t=360; {2'd2,4'd7}: t=240; {2'd2,4'd8}: t=30;  {2'd2,4'd9}: t=170;
        {2'd3,4'd1}: t=90;  {2'd3,4'd2}: t=45;  {2'd3,4'd3}: t=90;  {2'd3,4'd4}: t=150; {2'd3,4'd5}: t=90;
        {2'd3,4'd6}: t=90;  {2'd3,4'd7}: t=165; {2'd3,4'd8}: t=30;  {2'd3,4'd9}: t=135;
        default: t=0;
      endcase
    end
    PARTIME = {23'd0, t};
  end
endfunction

// ---- patch reading (15) ----
reg [7:0] dlb [0:63];
function [7:0] LC(input [7:0] c); LC = (c >= 8'h41 && c <= 8'h5A) ? c + 8'h20 : c; endfunction
wire [127:0] dlb16 = {dlb[0], dlb[1], dlb[2], dlb[3], dlb[4], dlb[5], dlb[6], dlb[7],
                      dlb[8], dlb[9], dlb[10], dlb[11], dlb[12], dlb[13], dlb[14], dlb[15]};
// compare the first n bytes of the line (d = dlb16, first byte in the top bits) with string s, ignoring case
function NAMEIS(input [4:0] n, input [127:0] s, input [127:0] d);
  integer i;
  begin NAMEIS = 1'b1;
    for (i = 0; i < 16; i = i + 1)
      if (i < n && LC(d[127 - 8*i -: 8]) != s[8*(n-1-i) +: 8]) NAMEIS = 1'b0;
  end
endfunction
function FIRSTWORD_SKIP(input [7:0] c0, input [7:0] c1, input [7:0] c2, input [7:0] c3, input [7:0] c4, input [7:0] c5,
                        input [7:0] c6, input [7:0] c7, input [31:0] n);
  reg [7:0] e4, e5, e6, e7;
  begin
    e4 = (n == 4) ? 8'h20 : c4; e5 = (n == 5) ? 8'h20 : c5; e6 = (n == 6) ? 8'h20 : c6; e7 = (n == 7) ? 8'h20 : c7;
    FIRSTWORD_SKIP =
      ({LC(c0),LC(c1),LC(c2),LC(c3),LC(c4)} == "thing" && (e5 == 8'h20 || e5 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3),LC(c4),LC(c5)} == "weapon" && (e6 == 8'h20 || e6 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3)} == "ammo" && (e4 == 8'h20 || e4 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3)} == "misc" && (e4 == 8'h20 || e4 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3),LC(c4)} == "sound" && (e5 == 8'h20 || e5 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3)} == "text" && (e4 == 8'h20 || e4 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3),LC(c4),LC(c5),LC(c6)} == "pointer" && (e7 == 8'h20 || e7 == 8'h09)) ||
      ({LC(c0),LC(c1),LC(c2),LC(c3),LC(c4)} == "cheat" && (e5 == 8'h20 || e5 == 8'h09)) ||
      (c0 == "[");   // text blocks: skipped (texts are not patched)
  end
endfunction
