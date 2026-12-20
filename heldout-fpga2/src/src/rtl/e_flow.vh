// e_flow.vh -- registers, state numbers and helper functions of the flow area
// (g_game.c, s_sound.c, st_stuff.c, main loop of main.c).  Entries 12000..12099 are in e_iface.vh;
// internal states 12100.. are numbered below (generated from the labels of e_flow_states.vh).
`define FL_PRESENT        // tells e_boot_states.vh that the flow area is present

    // ---------------- constants (prefixed FL_ so other areas' names can't collide) ----------------
    localparam FL_GS_LEVEL = 0, FL_GS_INTERMISSION = 1, FL_GS_FINALE = 2, FL_GS_DEMOSCREEN = 3;
    localparam FL_GA_NOTHING = 0, FL_GA_LOADLEVEL = 1, FL_GA_NEWGAME = 2, FL_GA_LOADGAME = 3, FL_GA_SAVEGAME = 4,
               FL_GA_PLAYDEMO = 5, FL_GA_COMPLETED = 6, FL_GA_VICTORY = 7, FL_GA_WORLDDONE = 8, FL_GA_SCREENSHOT = 9;
    localparam FL_PST_LIVE = 0, FL_PST_DEAD = 1, FL_PST_REBORN = 2;
    localparam FL_EDITION_SHAREWARE = 0, FL_EDITION_REGISTERED = 1, FL_EDITION_RETAIL = 2, FL_EDITION_COMMERCIAL = 3;
    localparam FL_BG_E1 = 0, FL_BG_E2 = 1, FL_BG_E3 = 2, FL_BG_E4 = 3, FL_BG_06 = 4, FL_BG_11 = 5, FL_BG_20 = 6,
               FL_BG_30 = 7, FL_BG_15 = 8, FL_BG_31 = 9;
    localparam FL_WI_STATCOUNT = 0, FL_WI_SHOWNEXTLOC = 1, FL_WI_NOSTATE = 2;
    localparam FL_TICRATE = 35;
    // default keys (01 §8.1 / §8.2)
    localparam FL_KEY_RIGHT = 77, FL_KEY_LEFT = 75, FL_KEY_UP = 72, FL_KEY_DOWN = 80, FL_KEY_STRAFELEFT = 51,
               FL_KEY_STRAFERIGHT = 52, FL_KEY_FIRE = 29, FL_KEY_USE = 57, FL_KEY_STRAFE = 56, FL_KEY_SPEED = 54,
               FL_KEY_PAUSE = 69, FL_KEY_F12 = 88, FL_KEY_WEAPON1 = 2;
    // view of setblocks 9, high detail (09 §2): columns 16..303, rows 12..155
    localparam FL_VW_X = 16, FL_VW_Y = 12, FL_VW_W = 288, FL_VW_H = 144;
    // sound (11 §2)
    localparam FL_NORM_SEP = 128, FL_S_CLIPPING_DIST = 1200 * 65536, FL_S_CLOSE_DIST = 200 * 65536, FL_S_ATTENUATOR = 1000;
    // returning-switch places (model/sectors.h; IFACE-MISSING: not in layout.vh)
    localparam FL_MAXBUTTONS = 16, FL_BUTTON_SIZE = 8, FL_BT_TIMER = 3;
    // status bar face / messages (10 §1.4, §2.2)
    localparam FL_ST_TURNOFFSET = 3, FL_ST_OUCHOFFSET = 5, FL_ST_EVILGRINOFFSET = 6, FL_ST_RAMPAGEOFFSET = 7,
               FL_ST_GODFACE = 40, FL_ST_DEADFACE = 41, FL_ST_MUCHPAIN = 20, FL_ST_TURNCOUNT = 35,
               FL_ST_EVILGRINCOUNT = 70, FL_ST_STRAIGHTFACECOUNT = 17, FL_ST_RAMPAGEDELAY = 70, FL_HU_MSGTIMEOUT = 140;

    // ---------------- interface items missing from e_iface.vh ----------------
    // IFACE-MISSING: s_sound.c globals chan_pitch[8], chan_endtic[8] (flow.h) are not in e_iface.vh.
    reg [31:0] chan_pitch [0:7];
    reg [31:0] chan_endtic [0:7];
    // IFACE-MISSING: wi_dm_frags[4][4] and wi_plyr_frags[4][4] are declared [0:3] in e_iface.vh; the flow
    // area keeps the 16-entry arrays here (index p*4+i).
    reg [31:0] wi_dm_frags16 [0:15];
    reg [31:0] wi_plyr_frags16 [0:15];
    // IFACE-MISSING: D_TextLen(txt) (dehacked.c, 15 §4: length of a possibly patched text) is needed by
    // F_Ticker; owner = the DEHACKED engineer.  Entry number chosen here until the integrator assigns one.
    localparam S_D_TEXTLEN = 12099;
    reg [31:0] D_TextLen_txt;

    // ---------------- g_game.c statics ----------------
    reg [31:0] fl_bodyque [0:31];                 // 04 §7.2 body queue
    reg [31:0] fl_savegameslot, fl_d_skill, fl_d_episode, fl_d_map, fl_demo_pending;

    // ---------------- main loop: time steps, key reports, commands ----------------
    reg        fl_tmr_run;                         // 0 until the loop starts
    reg [31:0] fl_tmr_cnt, fl_steps_total, fl_steps_done;
    always @(posedge clk) begin                    // time step counter (01 §3.5)
        if (rst || !fl_tmr_run) begin fl_tmr_cnt <= 0; fl_steps_total <= 1; end
        else if (fl_tmr_cnt == TIC_CYCLES - 1) begin fl_tmr_cnt <= 0; fl_steps_total <= fl_steps_total + 1; end
        else fl_tmr_cnt <= fl_tmr_cnt + 1;
    end
    // ring of 64 key reports {down, scan code} (01 §2.1): 64 waiting count as empty
    reg [8:0]  fl_kb_ring [0:63];
    reg [5:0]  fl_kb_head, fl_kb_tail;
    always @(posedge clk) begin
        if (rst) fl_kb_head <= 0;
        else if (kb_valid) begin fl_kb_ring[fl_kb_head] <= {kb_down, kb_code}; fl_kb_head <= fl_kb_head + 1'b1; end
    end
    // status outputs (read by the harness)
    always @(posedge clk) begin
        dbg_leveltime <= leveltime; dbg_gamestate <= gamestate[7:0]; dbg_numsectors <= numsectors;
    end
    reg [8:0]   fl_ev;
    reg [127:0] fl_keydown;                        // held keys (gamekeydown)
    reg         fl_sendpause, fl_noinput, fl_first;
    reg [31:0]  fl_turnheld, fl_nu_n, fl_runcnt, fl_dp;
    reg [31:0]  fl_cmdq_f [0:2], fl_cmdq_s [0:2], fl_cmdq_t [0:2], fl_cmdq_b [0:2];
    reg [31:0]  fl_cmd_n;
    // G_BuildTiccmd (01 §2.5), keyboard only, default keys; uses the turn counter already updated
    wire        fl_bc_strafe = fl_keydown[FL_KEY_STRAFE];
    wire        fl_bc_speed  = fl_keydown[FL_KEY_SPEED];          // joyb_speed 2 < 20: no "always run"
    wire [31:0] fl_bc_fmove  = fl_bc_speed ? 32'd50 : 32'd25;
    wire [31:0] fl_bc_smove  = fl_bc_speed ? 32'd40 : 32'd24;
    wire [31:0] fl_bc_tspeed = ($signed(fl_turnheld) < 6) ? 32'd320 : (fl_bc_speed ? 32'd1280 : 32'd640);
    wire [31:0] fl_bc_side0  = (fl_bc_strafe && fl_keydown[FL_KEY_RIGHT] ? fl_bc_smove : 32'd0)
                             - (fl_bc_strafe && fl_keydown[FL_KEY_LEFT]  ? fl_bc_smove : 32'd0)
                             + (fl_keydown[FL_KEY_STRAFERIGHT] ? fl_bc_smove : 32'd0)
                             - (fl_keydown[FL_KEY_STRAFELEFT]  ? fl_bc_smove : 32'd0);
    wire [31:0] fl_bc_fwd0   = (fl_keydown[FL_KEY_UP] ? fl_bc_fmove : 32'd0) - (fl_keydown[FL_KEY_DOWN] ? fl_bc_fmove : 32'd0);
    wire [31:0] fl_bc_turn0  = (!fl_bc_strafe && fl_keydown[FL_KEY_LEFT]  ? fl_bc_tspeed : 32'd0)
                             - (!fl_bc_strafe && fl_keydown[FL_KEY_RIGHT] ? fl_bc_tspeed : 32'd0);
    // step 12: both limited to the running speed (50), stored in 8 bits; turn in 16 bits
    wire [31:0] fl_bc_fwd    = ($signed(fl_bc_fwd0) > 50) ? 32'd50 : ($signed(fl_bc_fwd0) < -50) ? -32'sd50 : fl_bc_fwd0;
    wire [31:0] fl_bc_side   = ($signed(fl_bc_side0) > 50) ? 32'd50 : ($signed(fl_bc_side0) < -50) ? -32'sd50 : fl_bc_side0;
    wire [31:0] fl_bc_turn   = {{16{fl_bc_turn0[15]}}, fl_bc_turn0[15:0]};
    // step 7, 8: fire, use, lowest held weapon key 1..8
    wire [31:0] fl_bc_weap   = fl_keydown[FL_KEY_WEAPON1]     ? 32'h04 : fl_keydown[FL_KEY_WEAPON1 + 1] ? 32'h0C :
                               fl_keydown[FL_KEY_WEAPON1 + 2] ? 32'h14 : fl_keydown[FL_KEY_WEAPON1 + 3] ? 32'h1C :
                               fl_keydown[FL_KEY_WEAPON1 + 4] ? 32'h24 : fl_keydown[FL_KEY_WEAPON1 + 5] ? 32'h2C :
                               fl_keydown[FL_KEY_WEAPON1 + 6] ? 32'h34 : fl_keydown[FL_KEY_WEAPON1 + 7] ? 32'h3C : 32'h00;
    wire [31:0] fl_bc_buttons = (fl_keydown[FL_KEY_FIRE] ? 32'd1 : 32'd0) | (fl_keydown[FL_KEY_USE] ? 32'd2 : 32'd0) | fl_bc_weap;

    // ---------------- display ----------------
    reg         fl_setsize, fl_wipe;
    reg [31:0]  fl_border, fl_oldgs, fl_vas, fl_menuas, fl_pal_cur, fl_row, fl_k, fl_l, fl_t;
    reg [31:0]  fl_colormap_ba, fl_mpause_ba, fl_fonth;
    reg [31:0]  fl_rp_cmd, fl_rp_a0, fl_rp_a1, fl_rp_i;
    reg [31:0]  fl_rd_ba, fl_rd_w0;
    integer     fl_ii, fl_jj;

    // ---------------- function locals ----------------
    reg [31:0] fl_gt_i, fl_gt_cmd;                                          // G_Ticker
    reg [31:0] fl_pr_pl, fl_pr_k; reg [31:0] fl_pr_v [0:9];                 // G_PlayerReborn
    reg [31:0] fl_gcs_x, fl_gcs_y, fl_gcs_mo, fl_gcs_i, fl_gcs_o, fl_gcs_fz, fl_gcs_fog;   // G_CheckSpot
    reg [31:0] fl_gdm_j, fl_gdm_st;                                         // G_DeathMatchSpawnPlayer
    reg [31:0] fl_gdr_p, fl_gdr_i, fl_gdr_own;                              // G_DoReborn
    reg [31:0] fl_gll_i, fl_gll_j, fl_gll_in;                               // G_DoLoadLevel
    reg [31:0] fl_gfm_skill, fl_gfm_i; reg fl_gfm_dbl;                      // G_FastMonsters
    reg [31:0] fl_gin_sk, fl_gin_ep, fl_gin_mp, fl_gin_i;                   // G_InitNew
    reg [31:0] fl_gng_i, fl_gcd_i, fl_gad_page;                             // G_DoNewGame, G_CheckDemoStatus, D_DoAdvanceDemo
    reg [31:0] fl_gpd_sk, fl_gpd_ep, fl_gpd_mp, fl_gpd_in, fl_gpd_i;        // G_DoPlayDemo
    reg [31:0] fl_gpf_pl, fl_gpf_i, fl_gpf_mo;                              // G_PlayerFinishLevel
    reg [31:0] fl_gdc_i, fl_gdc_j;                                          // G_DoCompleted
    reg [31:0] fl_wia_i, fl_wac_i, fl_wac_b, fl_wns_i, fl_wns_still;        // intermission
    reg [31:0] fl_wi_gk, fl_wi_gi, fl_wi_gs, fl_wi_gt, fl_wi_gp;
    reg        fl_wds_still;
    reg [31:0] fl_fft_i, fl_fct_t; reg fl_fct_stop;                         // finale
    reg [31:0] fl_ss_pri, fl_ss_vol, fl_ss_pitch, fl_ss_sep, fl_ss_c;       // S_StartSound
    reg [31:0] fl_adj_lis, fl_adj_src, fl_adj_sx, fl_adj_sy, fl_adj_lx, fl_adj_ly, fl_adj_dist, fl_adj_ang, fl_adj_sep, fl_adj_vol;
    reg [31:0] fl_snt_sfx, fl_snt_p, fl_snt_len, fl_snt_rate, fl_su_c;      // sound_tics, S_UpdateSounds
    reg [31:0] fl_sts_i;                                                    // ST_Start
    reg [31:0] fl_stk_pl, fl_stk_i, fl_stk_c, fl_stk_mo, fl_stk_att, fl_stk_h, fl_stk_bonus, fl_stk_dmg, fl_stk_atk,
               fl_stk_cheats, fl_stk_pw0, fl_stk_po, fl_stk_rm3, fl_stk_bad, fl_stk_sum;   // ST_Ticker
    reg [31:0] fl_stk_wo [0:8];

    // music names (gen/music.memh: 2 words per music)
    reg [31:0] fl_mus_rom [0:NUMMUSIC*2-1];
    initial $readmemh({`MEMPATH, "music.memh"}, fl_mus_rom);

    // ---------------- helper functions ----------------
    // 8-character name literal ("TITLEPIC") -> {n1, n0} as little-endian words, zero padded
    function [63:0] fl_name(input [63:0] s);
        integer i; reg [63:0] t;
        begin
            t = s;
            for (i = 0; i < 8; i = i + 1) if (t[63:56] == 8'd0 && t != 64'd0) t = t << 8;
            for (i = 0; i < 8; i = i + 1) fl_name[i*8 +: 8] = t[(7-i)*8 +: 8];
        end
    endfunction
    // name8: cut at the first zero byte and upper-cased (like W_CheckNumForName expects)
    function [63:0] fl_cutup(input [63:0] nm);
        reg [63:0] c;
        begin c = cutname(nm); fl_cutup = {upc4(c[63:32]), upc4(c[31:0])}; end
    endfunction
    function [31:0] fl_lo(input [63:0] v); fl_lo = v[31:0]; endfunction
    function [31:0] fl_hi(input [63:0] v); fl_hi = v[63:32]; endfunction
    function [63:0] fl_page_name(input [31:0] g);   // title loop pages (01 §7)
        fl_page_name = (g == 1) ? fl_name("TITLEPIC") : (g == 2) ? fl_name("CREDIT") : fl_name("HELP2");
    endfunction
    function [31:0] fl_plp(input [31:0] i); fl_plp = PLAYERS_BASE + (i << 7); endfunction
    function [63:0] fl_sx64(input [31:0] v); fl_sx64 = {{32{v[31]}}, v}; endfunction
    function [31:0] fl_sra16(input [31:0] v); fl_sra16 = {{16{v[31]}}, v[31:16]}; endfunction
    // 04 §7.2 fog shift table (raw), by direction / 45 (values from 180 deg on: original mistake kept)
    function [31:0] fl_fog_dx(input [2:0] d);
        case (d) 0: fl_fog_dx = 1310700; 1: fl_fog_dx = 926460; 2: fl_fog_dx = -500; 3: fl_fog_dx = -927160;
                 4: fl_fog_dx = 500; 5: fl_fog_dx = 1311720; 6: fl_fog_dx = 500; default: fl_fog_dx = 927160; endcase
    endfunction
    function [31:0] fl_fog_dy(input [2:0] d);
        case (d) 0: fl_fog_dy = 500; 1: fl_fog_dy = 927160; 2: fl_fog_dy = 1310700; 3: fl_fog_dy = 926460;
                 4: fl_fog_dy = 876761216; 5: fl_fog_dy = -1309700; 6: fl_fog_dy = 500; default: fl_fog_dy = 1311720; endcase
    endfunction
    // 01 §6.5 par times in seconds
    function [31:0] fl_pars(input [31:0] e, input [31:0] m);
        begin
            fl_pars = 0;
            if (e == 1) case (m) 1: fl_pars = 30; 2: fl_pars = 75; 3: fl_pars = 120; 4: fl_pars = 90; 5: fl_pars = 165;
                                 6: fl_pars = 180; 7: fl_pars = 180; 8: fl_pars = 30; 9: fl_pars = 165; default: ; endcase
            else if (e == 2) case (m) 1: fl_pars = 90; 2: fl_pars = 90; 3: fl_pars = 90; 4: fl_pars = 120; 5: fl_pars = 90;
                                 6: fl_pars = 360; 7: fl_pars = 240; 8: fl_pars = 30; 9: fl_pars = 170; default: ; endcase
            else if (e == 3) case (m) 1: fl_pars = 90; 2: fl_pars = 45; 3: fl_pars = 90; 4: fl_pars = 150; 5: fl_pars = 90;
                                 6: fl_pars = 90; 7: fl_pars = 165; 8: fl_pars = 30; 9: fl_pars = 135; default: ; endcase
        end
    endfunction
    function [31:0] fl_cpars(input [31:0] i);
        case (i)
            0: fl_cpars = 30;   1: fl_cpars = 90;   2: fl_cpars = 120;  3: fl_cpars = 120;  4: fl_cpars = 90;   5: fl_cpars = 150;
            6: fl_cpars = 120;  7: fl_cpars = 120;  8: fl_cpars = 270;  9: fl_cpars = 90;   10: fl_cpars = 210; 11: fl_cpars = 150;
            12: fl_cpars = 150; 13: fl_cpars = 150; 14: fl_cpars = 210; 15: fl_cpars = 150; 16: fl_cpars = 420; 17: fl_cpars = 150;
            18: fl_cpars = 210; 19: fl_cpars = 150; 20: fl_cpars = 240; 21: fl_cpars = 150; 22: fl_cpars = 180; 23: fl_cpars = 150;
            24: fl_cpars = 150; 25: fl_cpars = 300; 26: fl_cpars = 330; 27: fl_cpars = 420; 28: fl_cpars = 300; 29: fl_cpars = 180;
            30: fl_cpars = 120; 31: fl_cpars = 30;
            default: fl_cpars = 0;    // TODO(flow-rtl): out-of-table reads of the original (map < 1) are undefined
        endcase
    endfunction
    // 10 §6.3 the cast
    function [31:0] fl_castorder(input [31:0] n);
        case (n)
            0: fl_castorder = MT_ZOMBIEMAN;    1: fl_castorder = MT_SHOTGUN_GUY;  2: fl_castorder = MT_CHAINGUNNER;
            3: fl_castorder = MT_IMP;          4: fl_castorder = MT_DEMON;        5: fl_castorder = MT_LOST_SOUL;
            6: fl_castorder = MT_CACODEMON;    7: fl_castorder = MT_HELL_KNIGHT;  8: fl_castorder = MT_BARON;
            9: fl_castorder = MT_ARACHNOTRON;  10: fl_castorder = MT_PAIN_ELEMENTAL; 11: fl_castorder = MT_REVENANT;
            12: fl_castorder = MT_MANCUBUS;    13: fl_castorder = MT_ARCH_VILE;   14: fl_castorder = MT_SPIDER_MASTERMIND;
            15: fl_castorder = MT_CYBERDEMON;  default: fl_castorder = MT_PLAYER;
        endcase
    endfunction
    function [31:0] fl_cast_sound(input [31:0] s);
        case (s)
            154: fl_cast_sound = SFX_DSHTGN;  185: fl_cast_sound = SFX_PISTOL;  218: fl_cast_sound = SFX_SHOTGN;
            256: fl_cast_sound = SFX_VILATK;  336: fl_cast_sound = SFX_SKESWG;  338: fl_cast_sound = SFX_SKEPCH;
            340: fl_cast_sound = SFX_SKEATK;  377, 380, 383: fl_cast_sound = SFX_FIRSHT;
            417, 418, 419: fl_cast_sound = SFX_SHOTGN;  454: fl_cast_sound = SFX_CLAW;  486: fl_cast_sound = SFX_SGTATK;
            505, 538, 567: fl_cast_sound = SFX_FIRSHT;  590: fl_cast_sound = SFX_SKLATK;  616, 617: fl_cast_sound = SFX_SHOTGN;
            648: fl_cast_sound = SFX_PLASMA;  685, 687, 689: fl_cast_sound = SFX_RLAUNC;  710: fl_cast_sound = SFX_SKLATK;
            default: fl_cast_sound = 0;
        endcase
    endfunction
    // 10 §5.7 animations of episodes 1..3 (Doom 1); e = wi_epsd (0..2)
    function [31:0] fl_wi_nanims(input [31:0] e); fl_wi_nanims = (e == 0) ? 10 : (e == 1) ? 9 : 6; endfunction
    function        fl_anim_always(input [31:0] e); fl_anim_always = (e != 1); endfunction
    function [31:0] fl_anim_period(input [31:0] e, input [31:0] i); fl_anim_period = (e == 2 && i == 5) ? FL_TICRATE / 4 : FL_TICRATE / 3; endfunction
    function [31:0] fl_anim_pics(input [31:0] e, input [31:0] i); fl_anim_pics = (e == 1 && i != 7) ? 1 : 3; endfunction
    function [31:0] fl_anim_level(input [31:0] i); fl_anim_level = (i < 7) ? i + 1 : 8; endfunction
    // WI_fragSum(p)
    // WI_fragSum(p) and its users, as combinational logic (Yosys cannot inline functions that read module state)
    reg [31:0] fl_fs [0:3];
    reg [31:0] fl_fs_all; reg fl_fs_done, fl_dm_tick;
    integer fl_fsi, fl_fsj;
    always @* begin
        for (fl_fsi = 0; fl_fsi < 4; fl_fsi = fl_fsi + 1) begin
            fl_fs[fl_fsi] = 0;
            for (fl_fsj = 0; fl_fsj < 4; fl_fsj = fl_fsj + 1)
                if (wi_plyr_in[fl_fsj] != 0 && fl_fsj != fl_fsi) fl_fs[fl_fsi] = fl_fs[fl_fsi] + wi_plyr_frags16[fl_fsi*4 + fl_fsj];
            fl_fs[fl_fsi] = fl_fs[fl_fsi] - wi_plyr_frags16[fl_fsi*4 + fl_fsi];
        end
        fl_fs_all = 0; fl_fs_done = 1'b1; fl_dm_tick = 1'b0;
        for (fl_fsi = 0; fl_fsi < 4; fl_fsi = fl_fsi + 1) begin
            if (wi_plyr_in[fl_fsi] != 0) fl_fs_all = fl_fs_all + fl_fs[fl_fsi];
            if (wi_plyr_in[fl_fsi] != 0 && wi_cnt_frags[fl_fsi] != fl_fs[fl_fsi]) fl_fs_done = 1'b0;
            for (fl_fsj = 0; fl_fsj < 4; fl_fsj = fl_fsj + 1)
                if (wi_plyr_in[fl_fsi] != 0 && wi_plyr_in[fl_fsj] != 0 && wi_dm_frags16[fl_fsi*4 + fl_fsj] != wi_plyr_frags16[fl_fsi*4 + fl_fsj]) fl_dm_tick = 1'b1;
        end
    end
    function [31:0] fl_clamp99(input [31:0] v); fl_clamp99 = ($signed(v) > 99) ? 99 : ($signed(v) < -99) ? -32'sd99 : v; endfunction
    function [31:0] fl_dm_step(input [31:0] d, input [31:0] p); fl_dm_step = fl_clamp99($signed(p) < 0 ? d - 1 : d + 1); endfunction
    function [31:0] fl_turbo_name(input [31:0] i);
        fl_turbo_name = (i == 0) ? TXT_CHAT_PLAYER_0 : (i == 1) ? TXT_CHAT_PLAYER_1 : (i == 2) ? TXT_CHAT_PLAYER_2 : TXT_CHAT_PLAYER_3;
    endfunction
    function [31:0] fl_spmus(input [3:0] i);
        case (i) 0: fl_spmus = MUS_E3M4; 1: fl_spmus = MUS_E3M2; 2: fl_spmus = MUS_E3M3; 3: fl_spmus = MUS_E1M5; 4: fl_spmus = MUS_E2M7;
                 5: fl_spmus = MUS_E2M4; 6: fl_spmus = MUS_E2M6; 7: fl_spmus = MUS_E2M5; default: fl_spmus = MUS_E1M9; endcase
    endfunction
    // RPARAM block word i (layout.vh)
    function [31:0] fl_rp_word(input [31:0] i);
        case (i)
            RP_CMD: fl_rp_word = fl_rp_cmd;            RP_PLAYER: fl_rp_word = fl_plp(displayplayer);
            RP_SETBLOCKS: fl_rp_word = 9;              RP_DETAIL: fl_rp_word = 0;
            RP_SKYTEX: fl_rp_word = sky_texture;       RP_SKYFLAT: fl_rp_word = skyflatnum;
            RP_COLORMAPS: fl_rp_word = fl_colormap_ba; RP_PLAYPAL: fl_rp_word = pal_base_ba;
            RP_NUMNODES: fl_rp_word = numnodes;        RP_ISDOOM2: fl_rp_word = is_doom2;
            RP_FIRSTFLAT: fl_rp_word = firstflat;      RP_ARG0: fl_rp_word = fl_rp_a0;
            RP_ARG1: fl_rp_word = fl_rp_a1;            default: fl_rp_word = numsectors;
        endcase
    endfunction
    // G_PlayerReborn: kept fields (frags, kills, items, secrets, in game, index, turbo mark) and starting values
    function [31:0] fl_gpr_ofs(input [31:0] k);
        case (k) 0, 1, 2, 3: fl_gpr_ofs = P_FRAGS + k; 4: fl_gpr_ofs = P_KILLCOUNT; 5: fl_gpr_ofs = P_ITEMCOUNT;
                 6: fl_gpr_ofs = P_SECRETCOUNT; 7: fl_gpr_ofs = P_INGAME; 8: fl_gpr_ofs = P_INDEX; default: fl_gpr_ofs = P_TURBOMARK; endcase
    endfunction
    function [31:0] fl_gpr_cofs(input [31:0] k);
        case (k) 0: fl_gpr_cofs = P_USEDOWN; 1: fl_gpr_cofs = P_ATTACKDOWN; 2: fl_gpr_cofs = P_STATE; 3: fl_gpr_cofs = P_HEALTH;
                 4: fl_gpr_cofs = P_READYWEAPON; 5: fl_gpr_cofs = P_PENDINGWEAPON; 6: fl_gpr_cofs = P_WEAPONOWNED;
                 7: fl_gpr_cofs = P_WEAPONOWNED + 1; 8: fl_gpr_cofs = P_AMMO; 9: fl_gpr_cofs = P_MAXAMMO;
                 10: fl_gpr_cofs = P_MAXAMMO + 1; 11: fl_gpr_cofs = P_MAXAMMO + 2; default: fl_gpr_cofs = P_MAXAMMO + 3; endcase
    endfunction
    function [31:0] fl_gpr_cval(input [31:0] k);   // TODO(flow): patch Misc "Initial Health" (unused by Freedoom)
        case (k) 0, 1: fl_gpr_cval = 1; 2: fl_gpr_cval = FL_PST_LIVE; 3: fl_gpr_cval = 100; 4, 5, 6, 7: fl_gpr_cval = 1;
                 8: fl_gpr_cval = 50; 9: fl_gpr_cval = 200; 10: fl_gpr_cval = 50; 11: fl_gpr_cval = 300; default: fl_gpr_cval = 50; endcase
    endfunction
    // 01 §4.1 step 3 episode
    function [31:0] fl_clamp_ep(input [31:0] e);
        reg [31:0] r;
        begin
            if (is_ultimate != 0) r = (e == 0) ? 4 : e;                                 // 16 §16.5.17
            else r = ($signed(e) < 1) ? 1 : ($signed(e) > 3) ? 3 : e;
            if (gamemode_edition == FL_EDITION_SHAREWARE && $signed(r) > 1) r = 1;
            fl_clamp_ep = r;
        end
    endfunction
    // 01 §4.1 step 10: sky number 1..4
    function [31:0] fl_sky_n(input [31:0] e, input [31:0] m);
        if (is_doom2 != 0) fl_sky_n = ($signed(m) < 12) ? 1 : ($signed(m) < 21) ? 2 : 3;
        else fl_sky_n = (e == 2) ? 2 : (e == 3) ? 3 : (e == 4) ? 4 : 1;
    endfunction
    // sound channel searches (8 = none)
    function [3:0] fl_chan_find_org(input [31:0] o);
        integer c; reg [3:0] r;
        begin r = 8; for (c = 7; c >= 0; c = c - 1) if (chan_sfx[c] != 0 && chan_origin[c] == o) r = c; fl_chan_find_org = r; end
    endfunction
    function [3:0] fl_chan_find_free(input dummy);
        integer c; reg [3:0] r;
        begin r = 8; for (c = 7; c >= 0; c = c - 1) if (chan_sfx[c] == 0) r = c; fl_chan_find_free = r; end
    endfunction
    // 11 §1 kinds of sound origins
    wire [3:0] fl_stop_c   = fl_chan_find_org(S_StopSound_origin);    // S_StopSound's channel
    wire [3:0] fl_ss_org_c = fl_chan_find_org(S_StartSound_origin);   // S_StartSound step 5
    wire [3:0] fl_free_c   = fl_chan_find_free(1'b0);
    function fl_is_mobj(input [31:0] o);   fl_is_mobj = (o >= POOL_BASE && o < POOL_BASE + (POOL_SLOTS << SLOT_SHIFT)); endfunction
    function fl_is_sector(input [31:0] o); fl_is_sector = (o >= SECTORS_BASE && o < LINES_BASE); endfunction
    function fl_is_button(input [31:0] o); fl_is_button = (o >= BUTTONS_BASE && o < BUTTONS_BASE + FL_MAXBUTTONS * FL_BUTTON_SIZE); endfunction
    function [31:0] fl_snd_link(input [31:0] s); fl_snd_link = (sfx_rom[s * 8 + 3] != 0) ? sfx_rom[s * 8 + 3] : s; endfunction
    // 10 §1.4 step 3: offset of the turned face
    function [31:0] fl_face_turn(input [31:0] bad, input [31:0] ma);
        reg [31:0] diff; reg i;
        begin
            if (bad > ma) begin diff = bad - ma; i = (diff > 32'h80000000); end
            else begin diff = ma - bad; i = (diff <= 32'h80000000); end
            fl_face_turn = (diff < 32'h20000000) ? FL_ST_RAMPAGEOFFSET : i ? FL_ST_TURNOFFSET : FL_ST_TURNOFFSET + 1;
        end
    endfunction
    function fl_st_grin(input dummy);   // 10 §1.4 step 2: a weapon is owned that wasn't before
        integer i; reg g;
        begin g = 1'b0; for (i = 0; i < 9; i = i + 1) if (st_oldweaponsowned[i] != fl_stk_wo[i]) g = 1'b1; fl_st_grin = g; end
    endfunction

    // ---------------- state numbers (generated from the labels of e_flow_states.vh) ----------------
//GEN-BEGIN
    localparam S_FL_RETF                = 12100;
    localparam S_FL_BOOTINIT            = 12101;
    localparam S_FL_BI_SCAN             = 12102;
    localparam S_FL_BI_SCAN1            = 12103;
    localparam S_FL_BI_SCAN2            = 12104;
    localparam S_FL_BI_ED               = 12105;
    localparam S_FL_BI_ED1              = 12106;
    localparam S_FL_BI_ED2              = 12107;
    localparam S_FL_BI_ULT              = 12108;
    localparam S_FL_BI_M01              = 12109;
    localparam S_FL_BI_CM               = 12110;
    localparam S_FL_BI_CM1              = 12111;
    localparam S_FL_BI_CM2              = 12112;
    localparam S_FL_BI_FH               = 12113;
    localparam S_FL_BI_FH1              = 12114;
    localparam S_FL_BI_FH2              = 12115;
    localparam S_FL_BI_MP               = 12116;
    localparam S_FL_BI_MP1              = 12117;
    localparam S_FL_MAIN                = 12118;
    localparam S_FL_MAIN1               = 12119;
    localparam S_FL_MAIN2               = 12120;
    localparam S_FL_MAIN3               = 12121;
    localparam S_FL_LOOP                = 12122;
    localparam S_FL_TRY                 = 12123;
    localparam S_FL_TRY1                = 12124;
    localparam S_FL_RUN                 = 12125;
    localparam S_FL_RUN1                = 12126;
    localparam S_FL_SND                 = 12127;
    localparam S_FL_SND1                = 12128;
    localparam S_FL_DISP                = 12129;
    localparam S_FL_QUIT                = 12130;
    localparam S_FL_NETUPD              = 12131;
    localparam S_FL_NU1                 = 12132;
    localparam S_FL_EV                  = 12133;
    localparam S_FL_EV1                 = 12134;
    localparam S_FL_F12                 = 12135;
    localparam S_FL_F12_1               = 12136;
    localparam S_FL_BUILD               = 12137;
    localparam S_FL_BUILD1              = 12138;
    localparam S_FL_DD1                 = 12139;
    localparam S_FL_DD_PG               = 12140;
    localparam S_FL_DD_PG1              = 12141;
    localparam S_FL_DD_ER               = 12142;
    localparam S_FL_DD_ER2              = 12143;
    localparam S_FL_DD_ER3              = 12144;
    localparam S_FL_DD_PAL              = 12145;
    localparam S_FL_DD_BRD              = 12146;
    localparam S_FL_DD_BRD1             = 12147;
    localparam S_FL_DD_BRD2             = 12148;
    localparam S_FL_DD_PS               = 12149;
    localparam S_FL_DD_WIPE             = 12150;
    localparam S_FL_DD_W1               = 12151;
    localparam S_FL_DD_COPY             = 12152;
    localparam S_FL_DD_COPY1            = 12153;
    localparam S_FL_RCMD                = 12154;
    localparam S_FL_RCMD1               = 12155;
    localparam S_FL_RCMD2               = 12156;
    localparam S_FL_RD32                = 12157;
    localparam S_FL_RD32_1              = 12158;
    localparam S_FL_RD32_2              = 12159;
    localparam S_FL_GT1                 = 12160;
    localparam S_FL_GT2                 = 12161;
    localparam S_FL_GT3                 = 12162;
    localparam S_FL_GT4                 = 12163;
    localparam S_FL_GT5                 = 12164;
    localparam S_FL_GT10                = 12165;
    localparam S_FL_GT11                = 12166;
    localparam S_FL_GT12                = 12167;
    localparam S_FL_GT13                = 12168;
    localparam S_FL_GT14                = 12169;
    localparam S_FL_GT15                = 12170;
    localparam S_FL_GT16                = 12171;
    localparam S_FL_GT17                = 12172;
    localparam S_FL_GT17A               = 12173;
    localparam S_FL_GT17B               = 12174;
    localparam S_FL_GT_CDS1             = 12175;
    localparam S_FL_GT18                = 12176;
    localparam S_FL_GT19                = 12177;
    localparam S_FL_GT19A               = 12178;
    localparam S_FL_GT19B               = 12179;
    localparam S_FL_GT19C               = 12180;
    localparam S_FL_GT19D               = 12181;
    localparam S_FL_GT19E               = 12182;
    localparam S_FL_GT20                = 12183;
    localparam S_FL_GT21                = 12184;
    localparam S_FL_GT22                = 12185;
    localparam S_FL_GT30                = 12186;
    localparam S_FL_GT31                = 12187;
    localparam S_FL_GT32                = 12188;
    localparam S_FL_GT33                = 12189;
    localparam S_FL_GT40                = 12190;
    localparam S_FL_GT_EXIT             = 12191;
    localparam S_FL_LR1                 = 12192;
    localparam S_FL_PR1                 = 12193;
    localparam S_FL_PR2                 = 12194;
    localparam S_FL_PR3                 = 12195;
    localparam S_FL_PR4                 = 12196;
    localparam S_FL_PR5                 = 12197;
    localparam S_FL_CS1                 = 12198;
    localparam S_FL_CS2                 = 12199;
    localparam S_FL_CS3                 = 12200;
    localparam S_FL_CS_L                = 12201;
    localparam S_FL_CS_L1               = 12202;
    localparam S_FL_CS_L2               = 12203;
    localparam S_FL_CS_L3               = 12204;
    localparam S_FL_CS_L4               = 12205;
    localparam S_FL_CS10                = 12206;
    localparam S_FL_CS11                = 12207;
    localparam S_FL_CS12                = 12208;
    localparam S_FL_CS13                = 12209;
    localparam S_FL_CS14                = 12210;
    localparam S_FL_CS15                = 12211;
    localparam S_FL_CS16                = 12212;
    localparam S_FL_CS17                = 12213;
    localparam S_FL_CS18                = 12214;
    localparam S_FL_CS19                = 12215;
    localparam S_FL_CS_EXIT             = 12216;
    localparam S_FL_CS_RST              = 12217;
    localparam S_FL_DM1                 = 12218;
    localparam S_FL_DM2                 = 12219;
    localparam S_FL_DM3                 = 12220;
    localparam S_FL_DM4                 = 12221;
    localparam S_FL_DM_OWN              = 12222;
    localparam S_FL_DM_OWN1             = 12223;
    localparam S_FL_DM_EXIT             = 12224;
    localparam S_FL_DM_RST              = 12225;
    localparam S_FL_DOREBORN            = 12226;
    localparam S_FL_DR1                 = 12227;
    localparam S_FL_DR2                 = 12228;
    localparam S_FL_DR3                 = 12229;
    localparam S_FL_DR4                 = 12230;
    localparam S_FL_DR5                 = 12231;
    localparam S_FL_DR6                 = 12232;
    localparam S_FL_DR7                 = 12233;
    localparam S_FL_DR_EXIT             = 12234;
    localparam S_FL_DR_RST              = 12235;
    localparam S_FL_LL1                 = 12236;
    localparam S_FL_LL2                 = 12237;
    localparam S_FL_LL3                 = 12238;
    localparam S_FL_LL4                 = 12239;
    localparam S_FL_LL5                 = 12240;
    localparam S_FL_LL6                 = 12241;
    localparam S_FL_LL7                 = 12242;
    localparam S_FL_LL8                 = 12243;
    localparam S_FL_LL9                 = 12244;
    localparam S_FL_LL10                = 12245;
    localparam S_FL_LL11                = 12246;
    localparam S_FL_LL12                = 12247;
    localparam S_FL_LL13                = 12248;
    localparam S_FL_LL14                = 12249;
    localparam S_FL_LL15                = 12250;
    localparam S_FL_LL_RST              = 12251;
    localparam S_FL_FASTMON             = 12252;
    localparam S_FL_FM1                 = 12253;
    localparam S_FL_FM2                 = 12254;
    localparam S_FL_FM3                 = 12255;
    localparam S_FL_FM4                 = 12256;
    localparam S_FL_FM5                 = 12257;
    localparam S_FL_IN1                 = 12258;
    localparam S_FL_IN2                 = 12259;
    localparam S_FL_IN3                 = 12260;
    localparam S_FL_IN4                 = 12261;
    localparam S_FL_IN5                 = 12262;
    localparam S_FL_IN6                 = 12263;
    localparam S_FL_IN7                 = 12264;
    localparam S_FL_IN_RST              = 12265;
    localparam S_FL_DONEWGAME           = 12266;
    localparam S_FL_NG1                 = 12267;
    localparam S_FL_NG2                 = 12268;
    localparam S_FL_NG3                 = 12269;
    localparam S_FL_DOPLAYDEMO          = 12270;
    localparam S_FL_PD1                 = 12271;
    localparam S_FL_PD2                 = 12272;
    localparam S_FL_PD3                 = 12273;
    localparam S_FL_PD4                 = 12274;
    localparam S_FL_PD5                 = 12275;
    localparam S_FL_PD6                 = 12276;
    localparam S_FL_PD7                 = 12277;
    localparam S_FL_PD8                 = 12278;
    localparam S_FL_PD9                 = 12279;
    localparam S_FL_CHECKDEMO           = 12280;
    localparam S_FL_CD1                 = 12281;
    localparam S_FL_AD1                 = 12282;
    localparam S_FL_AD2                 = 12283;
    localparam S_FL_AD3                 = 12284;
    localparam S_FL_AD4                 = 12285;
    localparam S_FL_SE1                 = 12286;
    localparam S_FL_PF1                 = 12287;
    localparam S_FL_PF2                 = 12288;
    localparam S_FL_PF3                 = 12289;
    localparam S_FL_PF4                 = 12290;
    localparam S_FL_PF5                 = 12291;
    localparam S_FL_PF6                 = 12292;
    localparam S_FL_PF7                 = 12293;
    localparam S_FL_PF8                 = 12294;
    localparam S_FL_DOCOMPLETED         = 12295;
    localparam S_FL_DC1                 = 12296;
    localparam S_FL_DC2                 = 12297;
    localparam S_FL_DC3                 = 12298;
    localparam S_FL_DC4                 = 12299;
    localparam S_FL_DC5                 = 12300;
    localparam S_FL_DC6                 = 12301;
    localparam S_FL_DC7                 = 12302;
    localparam S_FL_DC8                 = 12303;
    localparam S_FL_DC9                 = 12304;
    localparam S_FL_DC10                = 12305;
    localparam S_FL_DC11                = 12306;
    localparam S_FL_DC12                = 12307;
    localparam S_FL_DC13                = 12308;
    localparam S_FL_DC_EXIT             = 12309;
    localparam S_FL_WD1                 = 12310;
    localparam S_FL_WD2                 = 12311;
    localparam S_FL_DOWORLDDONE         = 12312;
    localparam S_FL_DW1                 = 12313;
    localparam S_FL_WISTART             = 12314;
    localparam S_FL_WIANIMINIT          = 12315;
    localparam S_FL_WAI1                = 12316;
    localparam S_FL_WAI2                = 12317;
    localparam S_FL_WIANIMUPD           = 12318;
    localparam S_FL_WIACCEL             = 12319;
    localparam S_FL_WAC1                = 12320;
    localparam S_FL_WAC2                = 12321;
    localparam S_FL_WAC3                = 12322;
    localparam S_FL_WAC4                = 12323;
    localparam S_FL_WAC5                = 12324;
    localparam S_FL_WAC6                = 12325;
    localparam S_FL_WITICKER            = 12326;
    localparam S_FL_WT1                 = 12327;
    localparam S_FL_WT2                 = 12328;
    localparam S_FL_WT_SNL              = 12329;
    localparam S_FL_WT_NS               = 12330;
    localparam S_FL_WT_EXIT             = 12331;
    localparam S_FL_WT_NP               = 12332;
    localparam S_FL_WS1                 = 12333;
    localparam S_FL_WS2                 = 12334;
    localparam S_FL_WS3                 = 12335;
    localparam S_FL_WS4                 = 12336;
    localparam S_FL_WS5                 = 12337;
    localparam S_FL_WS6                 = 12338;
    localparam S_FL_WS7                 = 12339;
    localparam S_FL_WS8                 = 12340;
    localparam S_FL_WS10                = 12341;
    localparam S_FL_WNS1                = 12342;
    localparam S_FL_WNS_A               = 12343;
    localparam S_FL_WNS_A1              = 12344;
    localparam S_FL_WNS_A2              = 12345;
    localparam S_FL_WNS_A3              = 12346;
    localparam S_FL_WNS2                = 12347;
    localparam S_FL_WNS3                = 12348;
    localparam S_FL_WNS4                = 12349;
    localparam S_FL_WNS5                = 12350;
    localparam S_FL_WNS6                = 12351;
    localparam S_FL_WNS8                = 12352;
    localparam S_FL_WNS9                = 12353;
    localparam S_FL_WDS1                = 12354;
    localparam S_FL_WDS2                = 12355;
    localparam S_FL_WDS3                = 12356;
    localparam S_FL_WDS4                = 12357;
    localparam S_FL_FSTART              = 12358;
    localparam S_FL_FSTARTCAST          = 12359;
    localparam S_FL_FC1                 = 12360;
    localparam S_FL_FC2                 = 12361;
    localparam S_FL_FTICKER             = 12362;
    localparam S_FL_FT1                 = 12363;
    localparam S_FL_FT2                 = 12364;
    localparam S_FL_FT3                 = 12365;
    localparam S_FL_FT4                 = 12366;
    localparam S_FL_FT_EXIT             = 12367;
    localparam S_FL_CT0                 = 12368;
    localparam S_FL_CT1                 = 12369;
    localparam S_FL_CT2                 = 12370;
    localparam S_FL_CT3                 = 12371;
    localparam S_FL_CT4                 = 12372;
    localparam S_FL_CT5                 = 12373;
    localparam S_FL_CT6                 = 12374;
    localparam S_FL_CT7                 = 12375;
    localparam S_FL_CT8                 = 12376;
    localparam S_FL_CT9                 = 12377;
    localparam S_FL_CT10                = 12378;
    localparam S_FL_SM1                 = 12379;
    localparam S_FL_SST1                = 12380;
    localparam S_FL_SS0                 = 12381;
    localparam S_FL_SS1                 = 12382;
    localparam S_FL_SS2                 = 12383;
    localparam S_FL_SS3                 = 12384;
    localparam S_FL_SS4                 = 12385;
    localparam S_FL_SS5                 = 12386;
    localparam S_FL_SS6                 = 12387;
    localparam S_FL_SS7                 = 12388;
    localparam S_FL_SS_EXIT             = 12389;
    localparam S_FL_ADJ                 = 12390;
    localparam S_FL_AJ1                 = 12391;
    localparam S_FL_AJ1S                = 12392;
    localparam S_FL_AJ_B                = 12393;
    localparam S_FL_AJ2                 = 12394;
    localparam S_FL_AJ3                 = 12395;
    localparam S_FL_AJ4                 = 12396;
    localparam S_FL_AJ5                 = 12397;
    localparam S_FL_AJ6                 = 12398;
    localparam S_FL_AJ7                 = 12399;
    localparam S_FL_AJ8                 = 12400;
    localparam S_FL_AJ9                 = 12401;
    localparam S_FL_AJ10                = 12402;
    localparam S_FL_AJ11                = 12403;
    localparam S_FL_AJ12                = 12404;
    localparam S_FL_AJ_RET              = 12405;
    localparam S_FL_AJ_EXIT             = 12406;
    localparam S_FL_SNDT                = 12407;
    localparam S_FL_NT1                 = 12408;
    localparam S_FL_NT2                 = 12409;
    localparam S_FL_NT3                 = 12410;
    localparam S_FL_NT4                 = 12411;
    localparam S_FL_NT5                 = 12412;
    localparam S_FL_NT_EXIT             = 12413;
    localparam S_FL_SU1                 = 12414;
    localparam S_FL_SU2                 = 12415;
    localparam S_FL_STS1                = 12416;
    localparam S_FL_STS2                = 12417;
    localparam S_FL_HU1                 = 12418;
    localparam S_FL_HU2                 = 12419;
    localparam S_FL_HU3                 = 12420;
    localparam S_FL_HU4                 = 12421;
    localparam S_FL_STK_K               = 12422;
    localparam S_FL_STK_K1              = 12423;
    localparam S_FL_STK_K2              = 12424;
    localparam S_FL_STK_R1              = 12425;
    localparam S_FL_STK_R2              = 12426;
    localparam S_FL_STK_R3              = 12427;
    localparam S_FL_STK_R4              = 12428;
    localparam S_FL_STK_R5              = 12429;
    localparam S_FL_STK_R6              = 12430;
    localparam S_FL_STK_R7              = 12431;
    localparam S_FL_STK_R8              = 12432;
    localparam S_FL_STK_W               = 12433;
    localparam S_FL_STK_W1              = 12434;
    localparam S_FL_STK_PO              = 12435;
    localparam S_FL_STK_PO1             = 12436;
    localparam S_FL_STK_PO2             = 12437;
    localparam S_FL_STK_F1              = 12438;
    localparam S_FL_STK_F2              = 12439;
    localparam S_FL_STK_F3              = 12440;
    localparam S_FL_STK_A1              = 12441;
    localparam S_FL_STK_A2              = 12442;
    localparam S_FL_STK_A3              = 12443;
    localparam S_FL_STK_A4              = 12444;
    localparam S_FL_STK_A5              = 12445;
    localparam S_FL_STK_A6              = 12446;
    localparam S_FL_STK_F4              = 12447;
    localparam S_FL_STK_F5              = 12448;
    localparam S_FL_STK_F6              = 12449;
    localparam S_FL_STK_F7              = 12450;
    localparam S_FL_STK_F8              = 12451;
    localparam S_FL_STK_FR              = 12452;
    localparam S_FL_STK_FR1             = 12453;
    localparam S_FL_STK_OH              = 12454;
    localparam S_FL_EV2                 = 12455;
    localparam S_FL_RUN0                = 12456;
//GEN-END
