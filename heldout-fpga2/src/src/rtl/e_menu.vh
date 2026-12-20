// e_menu.vh -- menus (10 §4). Declarations. States 14000..14999. GPLv2.
// S_M_RESP:   every key report (fl_ev: [8] down, [7:0] key) goes here first; exit to S_FL_EV if the menu ate it,
//             else to S_FL_EV2 (the game's own handling).
// S_M_START:  open the menu from the title loop (a key going down); exit to S_FL_EV.
// S_M_TICKER: once per tic before G_Ticker (CALL, leaf return with RET_LEAF).
// S_M_DRAW:   D_Display step 8 (menu on top of everything); exit to S_FL_DD_WIPE.
//
// Scope (see REPORT.md): view size and detail are only remembered (the picture keeps size 9, high detail);
// no saved games exist, so every load and save slot shows "empty slot" and can't be chosen; the volume
// sliders only change the stored numbers (sound: the volume used becomes setting x 8, 11 §1); mouse and
// joystick reports don't exist in the circuit.
    localparam S_M_RESP = 14000, S_M_START = 14001, S_M_TICKER = 14002, S_M_DRAW = 14003;
    // responder
    localparam S_M_EAT = 14010, S_M_PASS = 14011, S_M_R1 = 14012, S_M_R2 = 14013, S_M_R3 = 14014,
               S_M_DN = 14015, S_M_DN1 = 14016, S_M_UP = 14017, S_M_UP1 = 14018, S_M_SLIDE = 14019,
               S_M_ACT = 14020, S_M_SWN_EAT = 14021, S_M_STN_EAT = 14022, S_M_PIS_EAT = 14023,
               S_M_F11A = 14024, S_M_QW0 = 14025, S_M_QW1 = 14026, S_M_QEND = 14027;
    // what the items do (return to mn_eret)
    localparam S_M_NEWG = 14040, S_M_LOADG = 14041, S_M_SAVEG = 14042, S_M_QUIT = 14043, S_M_ENDG = 14044,
               S_M_MSGS = 14045, S_M_DETAIL = 14046, S_M_QSAVE = 14047, S_M_QLOAD = 14048;
    // M_StartMessage: copy the text(s) into the message buffer (return to mn_bret)
    localparam S_M_MB0 = 14060, S_M_MB1 = 14061, S_M_MB2 = 14062, S_M_MB3 = 14063, S_M_MB4 = 14064;
    // drawing
    localparam S_M_I1 = 14100, S_M_I2 = 14101, S_M_I3 = 14102, S_M_I4 = 14103,
               S_M_F1 = 14104, S_M_F2 = 14105, S_M_F3 = 14106, S_M_F4 = 14107,
               S_M_MS = 14110, S_M_MI = 14111, S_M_MI1 = 14112,
               S_M_PD = 14113, S_M_PD1 = 14114,
               S_M_TH = 14115, S_M_TH1 = 14116, S_M_TH2 = 14117,
               S_M_ES0 = 14118, S_M_ES1 = 14119,
               S_M_SL0 = 14120, S_M_SL1 = 14121, S_M_SL2 = 14122, S_M_SL3 = 14123,
               S_M_QD0 = 14130, S_M_QL = 14131, S_M_QW = 14132, S_M_QWW = 14133, S_M_QL2 = 14134,
               S_M_TX = 14140, S_M_TX1 = 14141, S_M_TX2 = 14142, S_M_TXS = 14143;

    // menus
    localparam MN_MAIN = 4'd0, MN_EPI = 4'd1, MN_NEWG = 4'd2, MN_OPT = 4'd3, MN_SND = 4'd4, MN_LOAD = 4'd5,
               MN_SAVE = 4'd6, MN_READ1 = 4'd7, MN_READ2 = 4'd8, MN_NONE = 4'd15;
    // answer routines of questions
    localparam MR_NONE = 2'd0, MR_NIGHTMARE = 2'd1, MR_ENDGAME = 2'd2, MR_QUIT = 2'd3;
    // keyboard numbers (01 §8.1)
    localparam MK_ESC = 8'd1, MK_MINUS = 8'd12, MK_EQUALS = 8'd13, MK_BKSP = 8'd14, MK_Y = 8'd21, MK_ENTER = 8'd28,
               MK_N = 8'd49, MK_SPACE = 8'd57, MK_F1 = 8'd59, MK_F2 = 8'd60, MK_F3 = 8'd61, MK_F4 = 8'd62,
               MK_F5 = 8'd63, MK_F6 = 8'd64, MK_F7 = 8'd65, MK_F8 = 8'd66, MK_F9 = 8'd67, MK_F10 = 8'd68,
               MK_UP = 8'd72, MK_KPMINUS = 8'd74, MK_LEFT = 8'd75, MK_RIGHT = 8'd77, MK_DOWN = 8'd80, MK_F11 = 8'd87;
    // graphics, looked up by name on the first menu picture (mn_ba, 0 = missing)
    localparam MG_DOOM = 6'd1, MG_NGAME = 6'd2, MG_OPTION = 6'd3, MG_LOADG = 6'd4, MG_SAVEG = 6'd5, MG_RDTHIS = 6'd6,
               MG_QUITG = 6'd7, MG_EPISOD = 6'd8, MG_EPI1 = 6'd9, MG_EPI2 = 6'd10, MG_EPI3 = 6'd11, MG_EPI4 = 6'd12,
               MG_NEWG = 6'd13, MG_SKILL = 6'd14, MG_JKILL = 6'd15, MG_ROUGH = 6'd16, MG_HURT = 6'd17, MG_ULTRA = 6'd18,
               MG_NMARE = 6'd19, MG_OPTTTL = 6'd20, MG_ENDGAM = 6'd21, MG_MESSG = 6'd22, MG_DETAIL = 6'd23,
               MG_SCRNSZ = 6'd24, MG_MSENS = 6'd25, MG_SVOL = 6'd26, MG_MSGON = 6'd27, MG_MSGOFF = 6'd28,
               MG_GDHIGH = 6'd29, MG_GDLOW = 6'd30, MG_SFXVOL = 6'd31, MG_MUSVOL = 6'd32, MG_THERML = 6'd33,
               MG_THERMM = 6'd34, MG_THERMR = 6'd35, MG_THERMO = 6'd36, MG_LSLEFT = 6'd37, MG_LSCNTR = 6'd38,
               MG_LSRGHT = 6'd39, MG_SKULL1 = 6'd40, MG_SKULL2 = 6'd41, MG_HELP = 6'd42, MG_HELP1 = 6'd43,
               MG_HELP2 = 6'd44, MG_LAST = 6'd44;

    // ---- state of the menu (C: m_menu.c statics; start values of M_Init) ----
    reg [3:0]  mn_cur = MN_MAIN;            // currentMenu
    reg [3:0]  mn_on = 4'd0;                // itemOn
    reg [35:0] mn_lastv = 36'h000000200;    // lastOn of each menu, 4 bits per menu; skill: the third item
    reg        mn_skull = 1'b0;             // whichSkull
    reg [3:0]  mn_skcnt = 4'd10;            // skullAnimCounter
    reg [1:0]  mn_epi = 2'd0;               // chosen episode - 1
    reg        mn_msgon = 1'b0;             // messageToPrint
    reg        mn_msgin = 1'b0;             // messageNeedsInput
    reg        mn_msglast = 1'b0;           // messageLastMenuActive (kept for completeness; no answer reads it)
    reg [1:0]  mn_msgrt = MR_NONE;          // messageRoutine
    reg [3:0]  mn_scrsz = 4'd6;             // screenSize = screenblocks - 3 (only remembered)
    reg        mn_detail = 1'b0;            // detailLevel (only remembered)
    reg [3:0]  mn_msens = 4'd5;             // mouseSensitivity
    reg [3:0]  mn_sfxvol = 4'd8, mn_musvol = 4'd8;
    reg        mn_init = 1'b0;
    reg [31:0] mn_ba [0:63];
    reg [5:0]  mn_g;
    // responder
    reg [15:0] mn_cr;                       // call_ret of NetUpdate, kept while the responder calls
    reg [7:0]  mn_k;
    reg [15:0] mn_eret;
    reg        mn_dir;
    reg [31:0] mn_wait;
    // message buffer (text of the note or question, or a slot description while a menu is drawn)
    reg [7:0]  mn_msg [0:255];
    reg [7:0]  mn_bi;
    reg signed [15:0] mn_hgt;               // M_StringHeight
    reg [31:0] mn_t1, mn_t2;
    reg [15:0] mn_bret;
    // drawing
    reg [3:0]  mn_step, mn_i;
    reg [4:0]  mn_k2;
    reg [5:0]  mn_pg;
    reg signed [15:0] mn_px, mn_py;
    reg        mn_popt;                     // 1: a missing graphic is left out (items)
    reg [15:0] mn_pret;
    reg signed [15:0] mn_thx, mn_thy;
    reg [4:0]  mn_thn, mn_thv, mn_thk;
    reg [15:0] mn_thret;
    reg [7:0]  mn_di, mn_dj;
    reg signed [15:0] mn_dx, mn_dy, mn_dx0, mn_dw;
    reg [15:0] mn_tret;
    reg        mn_tnl;                      // 1: M_WriteText line break (x back, 12 down); 0: a line ends the text
    reg [7:0]  mn_ch;

`define MN_SND(s, nxt)  begin S_StartSound_origin <= 0; S_StartSound_sfx <= (s); `CALL(S_S_STARTSOUND, nxt) end
`define MN_SETUP(m)     begin mn_cur <= (m); mn_on <= mn_lastv[{(m), 2'b00} +: 4]; end
`define MN_OPEN         if (menuactive == 0) begin menuactive <= 1; mn_cur <= MN_MAIN; mn_on <= mn_lastv[3:0]; end
`define MN_MSG(t1, t2, rt, inp) begin mn_t1 <= (t1); mn_t2 <= (t2); mn_msgrt <= (rt); mn_msgin <= (inp); \
            mn_msglast <= (menuactive != 0); mn_msgon <= 1'b1; menuactive <= 1; mn_bret <= mn_eret; st <= S_M_MB0; end

    // ---- the menus as tables (10 §4.1) ----
    function [3:0] mn_nitems(input [3:0] m, input d2, input ult);
        case (m)
        MN_MAIN: mn_nitems = d2 ? 4'd5 : 4'd6;
        MN_EPI:  mn_nitems = ult ? 4'd4 : 4'd3;
        MN_NEWG: mn_nitems = 4'd5;
        MN_OPT:  mn_nitems = 4'd8;
        MN_SND:  mn_nitems = 4'd4;
        MN_LOAD, MN_SAVE: mn_nitems = 4'd6;
        default: mn_nitems = 4'd1;
        endcase
    endfunction
    function signed [15:0] mn_x(input [3:0] m, input d2);
        case (m)
        MN_MAIN: mn_x = 16'sd97;
        MN_EPI, MN_NEWG: mn_x = 16'sd48;
        MN_OPT:  mn_x = 16'sd60;
        MN_READ1: mn_x = d2 ? 16'sd330 : 16'sd280;
        MN_READ2: mn_x = 16'sd330;
        default: mn_x = 16'sd80;                 // sound, load, save
        endcase
    endfunction
    function signed [15:0] mn_y(input [3:0] m, input d2);
        case (m)
        MN_MAIN: mn_y = d2 ? 16'sd72 : 16'sd64;
        MN_EPI, MN_NEWG: mn_y = 16'sd63;
        MN_OPT:  mn_y = 16'sd37;
        MN_SND:  mn_y = 16'sd64;
        MN_READ1: mn_y = d2 ? 16'sd165 : 16'sd185;
        MN_READ2: mn_y = 16'sd175;
        default: mn_y = 16'sd54;                 // load, save
        endcase
    endfunction
    function [3:0] mn_prev(input [3:0] m, input d2, input ult);
        case (m)
        MN_EPI, MN_OPT, MN_LOAD, MN_SAVE, MN_READ1: mn_prev = MN_MAIN;
        MN_NEWG:  mn_prev = d2 ? MN_MAIN : MN_EPI;
        MN_SND:   mn_prev = MN_OPT;
        MN_READ2: mn_prev = ult ? MN_NONE : MN_READ1;
        default:  mn_prev = MN_NONE;
        endcase
    endfunction
    // the graphic of item i (0 = none)
    function [5:0] mn_gfx(input [3:0] m, input [3:0] i, input d2);
        begin
            mn_gfx = 6'd0;
            case (m)
            MN_MAIN: case (i)
                     4'd0: mn_gfx = MG_NGAME; 4'd1: mn_gfx = MG_OPTION; 4'd2: mn_gfx = MG_LOADG; 4'd3: mn_gfx = MG_SAVEG;
                     4'd4: mn_gfx = d2 ? MG_QUITG : MG_RDTHIS; 4'd5: mn_gfx = MG_QUITG; default: mn_gfx = 6'd0;
                     endcase
            MN_EPI:  mn_gfx = (i < 4) ? MG_EPI1 + {2'd0, i} : 6'd0;
            MN_NEWG: mn_gfx = (i < 5) ? MG_JKILL + {2'd0, i} : 6'd0;
            MN_OPT:  case (i)
                     4'd0: mn_gfx = MG_ENDGAM; 4'd1: mn_gfx = MG_MESSG; 4'd2: mn_gfx = MG_DETAIL; 4'd3: mn_gfx = MG_SCRNSZ;
                     4'd5: mn_gfx = MG_MSENS; 4'd7: mn_gfx = MG_SVOL; default: mn_gfx = 6'd0;
                     endcase
            MN_SND:  mn_gfx = (i == 0) ? MG_SFXVOL : (i == 2) ? MG_MUSVOL : 6'd0;
            default: mn_gfx = 6'd0;
            endcase
        end
    endfunction
    // the letter (keyboard number) of item i (0 = none)
    function [7:0] mn_letter(input [3:0] m, input [3:0] i, input d2);
        begin
            mn_letter = 8'd0;
            case (m)
            MN_MAIN: case (i)
                     4'd0: mn_letter = 8'd49; 4'd1: mn_letter = 8'd24; 4'd2: mn_letter = 8'd38; 4'd3: mn_letter = 8'd31;   // n o l s
                     4'd4: mn_letter = d2 ? 8'd16 : 8'd19; 4'd5: mn_letter = 8'd16; default: mn_letter = 8'd0;          // r q
                     endcase
            MN_EPI:  case (i)
                     4'd0: mn_letter = 8'd37; 4'd1: mn_letter = 8'd20; 4'd2: mn_letter = 8'd23; 4'd3: mn_letter = 8'd20;   // k t i t
                     default: mn_letter = 8'd0;
                     endcase
            MN_NEWG: case (i)
                     4'd0: mn_letter = 8'd23; 4'd1: mn_letter = 8'd35; 4'd2: mn_letter = 8'd35; 4'd3: mn_letter = 8'd22;   // i h h u
                     4'd4: mn_letter = 8'd49; default: mn_letter = 8'd0;                                                     // n
                     endcase
            MN_OPT:  case (i)
                     4'd0: mn_letter = 8'd18; 4'd1: mn_letter = 8'd50; 4'd2: mn_letter = 8'd34; 4'd3: mn_letter = 8'd31;   // e m g s
                     4'd5: mn_letter = 8'd50; 4'd7: mn_letter = 8'd31; default: mn_letter = 8'd0;                           // m s
                     endcase
            MN_SND:  mn_letter = (i == 0) ? 8'd31 : (i == 2) ? 8'd50 : 8'd0;                                               // s m
            MN_LOAD, MN_SAVE: mn_letter = (i < 6) ? 8'd2 + {4'd0, i} : 8'd0;                                               // 1..6
            default: mn_letter = 8'd0;
            endcase
        end
    endfunction
    // 0: can't be chosen, 1: chosen with Enter, 2: slider, 3: empty
    function [1:0] mn_status(input [3:0] m, input [3:0] i);
        case (m)
        MN_OPT:  mn_status = (i == 3 || i == 5) ? 2'd2 : (i == 4 || i == 6) ? 2'd3 : 2'd1;
        MN_SND:  mn_status = (i == 0 || i == 2) ? 2'd2 : 2'd3;
        MN_LOAD, MN_SAVE: mn_status = 2'd0;      // no saved games: every slot is "empty slot" (scope)
        default: mn_status = 2'd1;
        endcase
    endfunction
    // the next item with letter k: first after item `on`, then from the first to `on` (10 §4.2) -> {found, item}
    function [4:0] mn_find(input [3:0] m, input [3:0] on, input [7:0] k, input d2, input ult);
        integer i;
        reg [3:0] n;
        reg       found;
        reg [3:0] idx;
        begin
            n = mn_nitems(m, d2, ult); found = 1'b0; idx = 4'd0;
            for (i = 0; i < 8; i = i + 1)
                if (!found && i > on && i < n && mn_letter(m, i[3:0], d2) == k) begin found = 1'b1; idx = i[3:0]; end
            for (i = 0; i < 8; i = i + 1)
                if (!found && i <= on && mn_letter(m, i[3:0], d2) == k) begin found = 1'b1; idx = i[3:0]; end
            mn_find = {found, idx};
        end
    endfunction
    function [31:0] mn_quit_txt(input d2, input [2:0] n);
        case ({d2, n})
        4'd0: mn_quit_txt = TXT_QUIT_DOOM_I_0;  4'd1: mn_quit_txt = TXT_QUIT_DOOM_I_1;
        4'd2: mn_quit_txt = TXT_QUIT_DOOM_I_2;  4'd3: mn_quit_txt = TXT_QUIT_DOOM_I_3;
        4'd4: mn_quit_txt = TXT_QUIT_DOOM_I_4;  4'd5: mn_quit_txt = TXT_QUIT_DOOM_I_5;
        4'd6: mn_quit_txt = TXT_QUIT_DOOM_I_6;  4'd7: mn_quit_txt = TXT_QUIT_DOOM_I_7;
        4'd8: mn_quit_txt = TXT_QUIT_DOOM_II_0; 4'd9: mn_quit_txt = TXT_QUIT_DOOM_II_1;
        4'd10: mn_quit_txt = TXT_QUIT_DOOM_II_2; 4'd11: mn_quit_txt = TXT_QUIT_DOOM_II_3;
        4'd12: mn_quit_txt = TXT_QUIT_DOOM_II_4; 4'd13: mn_quit_txt = TXT_QUIT_DOOM_II_5;
        4'd14: mn_quit_txt = TXT_QUIT_DOOM_II_6; default: mn_quit_txt = TXT_QUIT_DOOM_II_7;
        endcase
    endfunction
    function [31:0] mn_quit_sfx(input d2, input [2:0] n);
        case ({d2, n})
        4'd0: mn_quit_sfx = SFX_PLDETH; 4'd1: mn_quit_sfx = SFX_DMPAIN; 4'd2: mn_quit_sfx = SFX_POPAIN; 4'd3: mn_quit_sfx = SFX_SLOP;
        4'd4: mn_quit_sfx = SFX_TELEPT; 4'd5: mn_quit_sfx = SFX_POSIT1; 4'd6: mn_quit_sfx = SFX_POSIT3; 4'd7: mn_quit_sfx = SFX_SGTATK;
        4'd8: mn_quit_sfx = SFX_VILACT; 4'd9: mn_quit_sfx = SFX_GETPOW; 4'd10: mn_quit_sfx = SFX_BOSCUB; 4'd11: mn_quit_sfx = SFX_SLOP;
        4'd12: mn_quit_sfx = SFX_SKESWG; 4'd13: mn_quit_sfx = SFX_KNTDTH; 4'd14: mn_quit_sfx = SFX_BSPACT; default: mn_quit_sfx = SFX_SGTATK;
        endcase
    endfunction
    function [31:0] mn_gamma_txt(input [2:0] g);
        case (g)
        3'd0: mn_gamma_txt = TXT_GAMMA_0; 3'd1: mn_gamma_txt = TXT_GAMMA_1; 3'd2: mn_gamma_txt = TXT_GAMMA_2;
        3'd3: mn_gamma_txt = TXT_GAMMA_3; default: mn_gamma_txt = TXT_GAMMA_4;
        endcase
    endfunction
    function [63:0] mn_gname(input [5:0] k);
        case (k)
        6'd1: mn_gname = {32'h00004d4f, 32'h4f445f4d}; // M_DOOM
        6'd2: mn_gname = {32'h00454d41, 32'h474e5f4d}; // M_NGAME
        6'd3: mn_gname = {32'h4e4f4954, 32'h504f5f4d}; // M_OPTION
        6'd4: mn_gname = {32'h00474441, 32'h4f4c5f4d}; // M_LOADG
        6'd5: mn_gname = {32'h00474556, 32'h41535f4d}; // M_SAVEG
        6'd6: mn_gname = {32'h53494854, 32'h44525f4d}; // M_RDTHIS
        6'd7: mn_gname = {32'h00475449, 32'h55515f4d}; // M_QUITG
        6'd8: mn_gname = {32'h444f5349, 32'h50455f4d}; // M_EPISOD
        6'd9: mn_gname = {32'h00003149, 32'h50455f4d}; // M_EPI1
        6'd10: mn_gname = {32'h00003249, 32'h50455f4d}; // M_EPI2
        6'd11: mn_gname = {32'h00003349, 32'h50455f4d}; // M_EPI3
        6'd12: mn_gname = {32'h00003449, 32'h50455f4d}; // M_EPI4
        6'd13: mn_gname = {32'h00004757, 32'h454e5f4d}; // M_NEWG
        6'd14: mn_gname = {32'h004c4c49, 32'h4b535f4d}; // M_SKILL
        6'd15: mn_gname = {32'h004c4c49, 32'h4b4a5f4d}; // M_JKILL
        6'd16: mn_gname = {32'h00484755, 32'h4f525f4d}; // M_ROUGH
        6'd17: mn_gname = {32'h00005452, 32'h55485f4d}; // M_HURT
        6'd18: mn_gname = {32'h00415254, 32'h4c555f4d}; // M_ULTRA
        6'd19: mn_gname = {32'h00455241, 32'h4d4e5f4d}; // M_NMARE
        6'd20: mn_gname = {32'h4c545454, 32'h504f5f4d}; // M_OPTTTL
        6'd21: mn_gname = {32'h4d414744, 32'h4e455f4d}; // M_ENDGAM
        6'd22: mn_gname = {32'h00475353, 32'h454d5f4d}; // M_MESSG
        6'd23: mn_gname = {32'h4c494154, 32'h45445f4d}; // M_DETAIL
        6'd24: mn_gname = {32'h5a534e52, 32'h43535f4d}; // M_SCRNSZ
        6'd25: mn_gname = {32'h00534e45, 32'h534d5f4d}; // M_MSENS
        6'd26: mn_gname = {32'h00004c4f, 32'h56535f4d}; // M_SVOL
        6'd27: mn_gname = {32'h004e4f47, 32'h534d5f4d}; // M_MSGON
        6'd28: mn_gname = {32'h46464f47, 32'h534d5f4d}; // M_MSGOFF
        6'd29: mn_gname = {32'h48474948, 32'h44475f4d}; // M_GDHIGH
        6'd30: mn_gname = {32'h00574f4c, 32'h44475f4d}; // M_GDLOW
        6'd31: mn_gname = {32'h4c4f5658, 32'h46535f4d}; // M_SFXVOL
        6'd32: mn_gname = {32'h4c4f5653, 32'h554d5f4d}; // M_MUSVOL
        6'd33: mn_gname = {32'h4c4d5245, 32'h48545f4d}; // M_THERML
        6'd34: mn_gname = {32'h4d4d5245, 32'h48545f4d}; // M_THERMM
        6'd35: mn_gname = {32'h524d5245, 32'h48545f4d}; // M_THERMR
        6'd36: mn_gname = {32'h4f4d5245, 32'h48545f4d}; // M_THERMO
        6'd37: mn_gname = {32'h5446454c, 32'h534c5f4d}; // M_LSLEFT
        6'd38: mn_gname = {32'h52544e43, 32'h534c5f4d}; // M_LSCNTR
        6'd39: mn_gname = {32'h54484752, 32'h534c5f4d}; // M_LSRGHT
        6'd40: mn_gname = {32'h314c4c55, 32'h4b535f4d}; // M_SKULL1
        6'd41: mn_gname = {32'h324c4c55, 32'h4b535f4d}; // M_SKULL2
        6'd42: mn_gname = {32'h00000000, 32'h504c4548}; // HELP
        6'd43: mn_gname = {32'h00000031, 32'h504c4548}; // HELP1
        6'd44: mn_gname = {32'h00000032, 32'h504c4548}; // HELP2
        default: mn_gname = 64'd0;
        endcase
    endfunction
    wire [63:0] mn_nm = mn_gname(mn_g);
    // the current menu, item and character as seen by the states
    wire [3:0]  mn_n    = mn_nitems(mn_cur, is_doom2 != 0, is_ultimate != 0);
    wire [1:0]  mn_stt  = mn_status(mn_cur, mn_on);
    wire [3:0]  mn_pv   = mn_prev(mn_cur, is_doom2 != 0, is_ultimate != 0);
    wire [4:0]  mn_fnd  = mn_find(mn_cur, mn_on, mn_k, is_doom2 != 0, is_ultimate != 0);
    wire signed [15:0] mn_mx = mn_x(mn_cur, is_doom2 != 0), mn_my = mn_y(mn_cur, is_doom2 != 0);
    wire [3:0]  mn_up1  = (mn_on == 0) ? mn_n - 4'd1 : mn_on - 4'd1;
    wire [3:0]  mn_dn1  = (mn_on + 4'd1 > mn_n - 4'd1) ? 4'd0 : mn_on + 4'd1;
    // slider step: one less (mn_dir 0) or one more (1), within 0..max
    wire [3:0]  mn_sl_old = (mn_cur == MN_OPT) ? ((mn_on == 3) ? mn_scrsz : mn_msens) : ((mn_on == 0) ? mn_sfxvol : mn_musvol);
    wire [3:0]  mn_sl_max = (mn_cur == MN_OPT) ? ((mn_on == 3) ? 4'd8 : 4'd9) : 4'd15;
    wire [3:0]  mn_sl_new = mn_dir ? ((mn_sl_old < mn_sl_max) ? mn_sl_old + 4'd1 : mn_sl_old)
                                   : ((mn_sl_old != 0) ? mn_sl_old - 4'd1 : mn_sl_old);
    wire [7:0]  mn_mc   = mn_msg[mn_di];                        // character at the drawing cursor
    wire [7:0]  mn_mcj  = mn_msg[mn_dj];                        // character at the measuring cursor
    wire [7:0]  mn_ucd  = (mn_mc  >= 8'd97 && mn_mc  <= 8'd122) ? mn_mc  - 8'd32 : mn_mc;    // small letters as capitals
    wire [7:0]  mn_ucj  = (mn_mcj >= 8'd97 && mn_mcj <= 8'd122) ? mn_mcj - 8'd32 : mn_mcj;
    wire [5:0]  mn_gid  = mn_ucd[5:0] - 6'd33;                  // font index (valid for 33..95)
    wire [5:0]  mn_gjd  = mn_ucj[5:0] - 6'd33;
    wire        mn_hasg = mn_ucd >= 8'd33 && mn_ucd <= 8'd95 && hu_ba[mn_gid] != 0;
    wire        mn_hasj = mn_ucj >= 8'd33 && mn_ucj <= 8'd95 && hu_ba[mn_gjd] != 0;
`ifndef SYNTHESIS
    // simulation-only trace for the menu tests: the game the flow really runs (skill, episode, map, monsters)
    reg [31:0] mn_dbg_sk = 32'hFFFFFFFF, mn_dbg_tk = 32'hFFFFFFFF, mn_dbg_map = 32'hFFFFFFFF;
    reg mn_dbg_on = 1'b0;
    initial mn_dbg_on = $test$plusargs("mntrace");
    always @(posedge clk) if (mn_dbg_on) begin
        mn_dbg_sk <= gameskill; mn_dbg_tk <= totalkills; mn_dbg_map <= gamemap;
        if (gameskill != mn_dbg_sk || totalkills != mn_dbg_tk || gamemap != mn_dbg_map)
            $display("menu-trace: gametic %0d gameskill %0d episode %0d map %0d totalkills %0d usergame %0d",
                     gametic, gameskill, gameepisode, gamemap, totalkills, usergame);
    end
`endif
