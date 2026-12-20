// e_am.vh -- automap (10 §3) and cheats (01 §9, 15 §5): declarations. States 15000..15499. GPLv2.
//   S_AM_RESP   01 §2.2 step 4 in a level (from S_FL_EV2): Enter (10 §2.3), cheats, AM_Responder; exits to
//               S_FL_EV (key used up) or back to S_FL_EV2 with am_pass set (steps 5, 6).
//   S_AM_GT     G_Ticker between ST_Ticker and HU_Ticker: owed key-0 feed, AM_Ticker; exits to S_FL_GT33.
//   S_AM_DRAW   D_Display, level with the automap open (10 §0.4): the map, then S_SB (status bar).
//   S_AM_TITLE  after the message line: map title (10 §2.1) while the automap is open; exits to S_FL_DD_PAL.
//   Lines go to the renderer as RP_CMD 5 (cut and drawn there, rtl/r_am*.vh), clearing as RP_CMD 6.
//   am_stopped / am_feed0 are also set where the automap closes because the local player dies (e_actors_states.vh
//   S_KM_27) or the level is completed (e_flow_states.vh S_FL_DC3): the key 0 for the cheats is then fed at the
//   next tic of a level or before the next key report of a level, whichever comes first.
    localparam S_AM_RESP = 15000, S_AM_R1 = 15001, S_AM_RESP0 = 15170, S_AM_PAN = 15002, S_AM_DT = 15003, S_AM_DT1 = 15004,
               S_AM_DT2 = 15005, S_AM_STOP = 15006, S_AM_STOP1 = 15007, S_AM_MK1 = 15008, S_AM_MK2 = 15009,
               S_AM_RS0 = 15010, S_AM_RS1 = 15011, S_AM_RS2 = 15012, S_AM_RS3 = 15013, S_AM_RS4 = 15014,
               S_AM_RS5 = 15015, S_AM_RS6 = 15016, S_AM_START = 15017, S_AM_ST1 = 15018, S_AM_PIC1 = 15019,
               S_AM_PIC2 = 15020, S_AM_PIC3 = 15021, S_AM_LI0 = 15022, S_AM_LI1 = 15023, S_AM_LI2 = 15024,
               S_AM_LI2B = 15025, S_AM_LI3 = 15026, S_AM_LI4 = 15027, S_AM_LI5 = 15028, S_AM_LI6 = 15029,
               S_AM_LI7 = 15030, S_AM_IV0 = 15031, S_AM_IV1 = 15032, S_AM_IV2 = 15033, S_AM_IV3 = 15034,
               S_AM_IV4 = 15035, S_AM_IV5 = 15036, S_AM_IV6 = 15037, S_AM_IV7 = 15038, S_AM_IV8 = 15039,
               S_AM_IV9 = 15040, S_AM_CWL = 15041, S_AM_CWL1 = 15042, S_AM_SETSC = 15043, S_AM_SETSC1 = 15044,
               S_AM_ANS = 15045, S_AM_ANS1 = 15046, S_AM_ANS2 = 15047, S_AM_ANS3 = 15048, S_AM_ANS4 = 15049,
               S_AM_GT = 15050, S_AM_TK1 = 15051, S_AM_TK2 = 15052, S_AM_TK3 = 15053, S_AM_TK4 = 15054,
               S_AM_TK5A = 15055, S_AM_TK5B = 15056, S_AM_TK5C = 15057, S_AM_TK5D = 15058, S_AM_TK6 = 15059,
               S_AM_TK7 = 15060, S_AM_TK8 = 15061, S_AM_TK9 = 15062, S_AM_DRAW = 15063, S_AM_DG0 = 15064,
               S_AM_DG1 = 15065, S_AM_DG2 = 15066, S_AM_DG3 = 15067, S_AM_DG4 = 15068, S_AM_W0 = 15069,
               S_AM_W0B = 15070, S_AM_W1 = 15071, S_AM_W2 = 15072, S_AM_W3 = 15073, S_AM_W4 = 15074,
               S_AM_W5 = 15075, S_AM_W6 = 15076, S_AM_W7 = 15077, S_AM_W8 = 15078, S_AM_W9 = 15079,
               S_AM_WV = 15080, S_AM_WV1 = 15081, S_AM_WV2 = 15082, S_AM_WV3 = 15083, S_AM_WV4 = 15084,
               S_AM_WN = 15085, S_AM_P0 = 15086, S_AM_P1 = 15087, S_AM_P2 = 15088, S_AM_P3 = 15089,
               S_AM_P4 = 15090, S_AM_PN0 = 15091, S_AM_PN1 = 15092, S_AM_PN2 = 15093, S_AM_PN3 = 15094,
               S_AM_PN4 = 15095, S_AM_PN5 = 15096, S_AM_PN6 = 15097, S_AM_PNX = 15098, S_AM_T0 = 15099,
               S_AM_T1 = 15100, S_AM_T2 = 15101, S_AM_T3 = 15102, S_AM_T4 = 15103, S_AM_T5 = 15104,
               S_AM_T6 = 15105, S_AM_X0 = 15106, S_AM_MD0 = 15107, S_AM_MD1 = 15108, S_AM_MD2 = 15109,
               S_AM_MD3 = 15110, S_AM_MD4 = 15111, S_AM_MD5 = 15112, S_AM_LC = 15113, S_AM_LC1 = 15114,
               S_AM_LC2 = 15115, S_AM_LC3 = 15116, S_AM_LC4 = 15117, S_AM_LC5 = 15118, S_AM_LC6 = 15119,
               S_AM_LC7 = 15120, S_AM_LC8 = 15121, S_AM_LC9 = 15122, S_AM_LC10 = 15123, S_AM_LCN = 15124,
               S_AM_ML = 15125, S_AM_ML1 = 15126, S_AM_ML2 = 15127, S_AM_ML3 = 15128, S_AM_ML4 = 15129,
               S_AM_RC = 15130, S_AM_RC1 = 15131, S_AM_RC2 = 15132, S_AM_TITLE = 15133, S_CH_RUN = 15134,
               S_CH_STEP = 15135, S_CH_FIRE = 15136, S_CH_GOD1 = 15137, S_CH_GOD2 = 15138, S_CH_GOD3 = 15139,
               S_CH_GOD4 = 15140, S_CH_GOD5 = 15141, S_CH_FA1 = 15142, S_CH_FA2 = 15143, S_CH_FA3 = 15144,
               S_CH_FA4 = 15145, S_CH_FA5 = 15146, S_CH_NC1 = 15147, S_CH_NC2 = 15148, S_CH_PW1 = 15149,
               S_CH_PW2 = 15150, S_CH_CS1 = 15151, S_CH_CS2 = 15152, S_CH_POS1 = 15153, S_CH_POS2 = 15154,
               S_CH_POS3 = 15155, S_CH_POS4 = 15156, S_CH_POS5 = 15157, S_CH_MUS = 15158, S_CH_MUS2 = 15159,
               S_CH_CLEV = 15160, S_CH_CLEV2 = 15161, S_FMT = 15162, S_FMT1 = 15163, S_FMT2 = 15164,
               S_FMT3 = 15165, S_FMT4 = 15166, S_FMT6 = 15167, S_FMT7 = 15168, S_FMT_EMIT = 15169;
    localparam [31:0] AM_MAXSCALE = 32'd344064;           // 5.25
    // ---- automap state (10 §3.1) ----
    reg [31:0] am_scale_mtof, am_scale_ftom, am_m_x, am_m_y, am_m_w, am_m_h, am_m_x2, am_m_y2;
    reg [31:0] am_min_x, am_min_y, am_max_x, am_max_y, am_min_scale;
    reg [31:0] am_old_x, am_old_y, am_old_w, am_old_h;
    reg [31:0] am_pan_x = 32'd0, am_pan_y = 32'd0;
    reg [1:0]  am_zoom = 2'd0;                            // 0 none, 1 in, 2 out
    reg        am_follow = 1'b1, am_grid = 1'b0, am_big = 1'b0;
    reg [1:0]  am_cheating = 2'd0;                        // iddt state
    reg [31:0] am_mkx [0:9];                              // marks; x = -1: erased
    reg [31:0] am_mky [0:9];
    reg [3:0]  am_mknum = 4'd0;
    reg [31:0] am_lastlevel = 32'hFFFFFFFF, am_lastepisode = 32'hFFFFFFFF;
    reg        am_oldvalid = 1'b0;
    reg [31:0] am_oldlx, am_oldly;
    reg [31:0] am_plr = PLAYERS_BASE, am_mo;
    reg        am_stopped = 1'b1, am_feed0 = 1'b0, am_pass = 1'b0, am_eat;
    reg [31:0] am_mk_ba [0:9];                            // ammnum0..9 byte addresses
    reg        am_pics = 1'b0;
    // ---- work registers ----
    integer    am_ii;
    reg [31:0] am_k, am_i, am_tx, am_ty, am_t1, am_tmp, am_li, am_flags, am_back, am_front;
    reg        am_allmap;
    reg [15:0] am_cwl_ret, am_sc_ret, am_lc_ret;
    reg [15:0] am_cr;                                      // call_ret of NetUpdate while the responder calls
    reg [31:0] am_l_ax, am_l_ay, am_l_bx, am_l_by;        // map line (units)
    reg [7:0]  am_l_col;
    reg [31:0] am_fx1, am_fy1, am_fx2, am_fy2;            // in pixels (renderer words)
    reg [3:0]  am_rcmd;
    reg [2:0]  am_rk;
    reg [4:0]  am_sh_i, am_sh_end;
    reg [31:0] am_lc_ang, am_lc_x, am_lc_y, am_lc_sin, am_lc_cos;
    reg [7:0]  am_lc_col;
    reg [1:0]  am_bsel = 2'd0;
    // ---- message formatter ----
    reg [31:0] fmt_ob, fmt_txt, fmt_a0, fmt_a1, fmt_a2, fmt_v;
    reg [5:0]  fmt_n;
    reg [1:0]  fmt_ai;
    reg [2:0]  fmt_hk;
    reg        fmt_go, fmt_sfx;
    reg [7:0]  fmt_ch;
    reg [15:0] fmt_eret, fmt_ret;
    wire [31:0] fmt_wa = fmt_ob + {26'd0, fmt_n};
    // ---- cheats ----
    reg [4:0]  ch_p [0:16];                               // progress of each cheat (order of 15 §5 / cheatseq16)
    reg        ch_init = 1'b0, ch_dt = 1'b0;
    reg [7:0]  ch_key, ch_mus0, ch_clev0;
    reg [3:0]  ch_i;
    reg [4:0]  ch_fc;
    reg [15:0] ch_ret;
    reg [31:0] ch_k, ch_t;

    // key number (01 §8.1) -> character code without Shift; keys without a character get codes >= 128
    function [7:0] am_char(input [7:0] k);
        case (k)
        8'd1: am_char = 8'd27;   8'd11: am_char = 8'h30;  8'd12: am_char = 8'h2D;  8'd13: am_char = 8'h3D;
        8'd14: am_char = 8'd127; 8'd15: am_char = 8'd9;
        8'd16: am_char = "q"; 8'd17: am_char = "w"; 8'd18: am_char = "e"; 8'd19: am_char = "r"; 8'd20: am_char = "t";
        8'd21: am_char = "y"; 8'd22: am_char = "u"; 8'd23: am_char = "i"; 8'd24: am_char = "o"; 8'd25: am_char = "p";
        8'd26: am_char = "["; 8'd27: am_char = "]"; 8'd28: am_char = 8'd13; 8'd29: am_char = 8'h9D;
        8'd30: am_char = "a"; 8'd31: am_char = "s"; 8'd32: am_char = "d"; 8'd33: am_char = "f"; 8'd34: am_char = "g";
        8'd35: am_char = "h"; 8'd36: am_char = "j"; 8'd37: am_char = "k"; 8'd38: am_char = "l";
        8'd39: am_char = ";"; 8'd40: am_char = 8'd39; 8'd41: am_char = "`"; 8'd42, 8'd54: am_char = 8'hB6; 8'd43: am_char = 8'd92;
        8'd44: am_char = "z"; 8'd45: am_char = "x"; 8'd46: am_char = "c"; 8'd47: am_char = "v"; 8'd48: am_char = "b";
        8'd49: am_char = "n"; 8'd50: am_char = "m"; 8'd51: am_char = ","; 8'd52: am_char = "."; 8'd53: am_char = "/";
        8'd55: am_char = "*"; 8'd56: am_char = 8'hB8; 8'd57: am_char = " ";
        8'd69: am_char = 8'hFF; 8'd72: am_char = 8'hAD; 8'd74: am_char = 8'h2D; 8'd75: am_char = 8'hAC; 8'd77: am_char = 8'hAE;
        8'd78: am_char = "+"; 8'd80: am_char = 8'hAF; 8'd87: am_char = 8'hD7; 8'd88: am_char = 8'hD8;
        default: begin
            if (k >= 8'd2 && k <= 8'd10) am_char = 8'd47 + k;                  // 1..9
            else if (k >= 8'd59 && k <= 8'd68) am_char = 8'hBB + (k - 8'd59);  // F1..F10
            else am_char = 8'h80 | k;
        end
        endcase
    endfunction
    // C division by 2 (toward zero)
    function [31:0] am_half(input [31:0] v);
        am_half = $signed(v + {31'd0, v[31]}) >>> 1;
    endfunction
    // grid start (10 §3.5 step 2): 128 units minus the remainder (sign of the dividend), unless it is 0
    function [31:0] am_grid_adj(input [31:0] d);
        reg [31:0] r;
        begin
            r = d[31] ? ((d[22:0] == 0) ? 32'd0 : {9'h1FF, d[22:0]}) : {9'd0, d[22:0]};
            am_grid_adj = (r == 0) ? 32'd0 : (32'd8388608 - r);
        end
    endfunction
    // cheat order of 01 §9.3 (index into cheatseq16); entry 4 is idspispopd (Doom) or idclip (Doom II)
    function [4:0] ch_list(input [3:0] i, input d2);
        case (i)
        4'd0: ch_list = 5'd2;  4'd1: ch_list = 5'd4;  4'd2: ch_list = 5'd3;  4'd3: ch_list = 5'd0;
        4'd4: ch_list = d2 ? 5'd6 : 5'd5;
        4'd5: ch_list = 5'd7;  4'd6: ch_list = 5'd8;  4'd7: ch_list = 5'd9;  4'd8: ch_list = 5'd10;
        4'd9: ch_list = 5'd11; 4'd10: ch_list = 5'd12; 4'd11: ch_list = 5'd13; 4'd12: ch_list = 5'd1;
        4'd13: ch_list = 5'd15; default: ch_list = 5'd14;
        endcase
    endfunction
    function [4:0] ch_seqlen(input [127:0] s);
        integer j; reg done;
        begin
            ch_seqlen = 5'd16; done = 1'b0;
            for (j = 0; j < 16; j = j + 1) if (!done && s[j*8 +: 8] == 8'd0) begin ch_seqlen = j; done = 1'b1; end
        end
    endfunction
    function [7:0] ch_byte(input [127:0] s, input [4:0] p);
        reg [127:0] t;
        begin t = s >> {p[3:0], 3'b000}; ch_byte = t[7:0]; end
    endfunction
    // shapes of 10 §3.6: 0..6 arrow, 7..22 arrow with the cheat, 23..25 object; {ax, ay, bx, by}
    function [127:0] am_shape(input [4:0] i);
        case (i)
        5'd0:  am_shape = {-32'sd1048576, 32'sd0, 32'sd1198372, 32'sd0};
        5'd1:  am_shape = {32'sd1198372, 32'sd0, 32'sd599186, 32'sd299593};
        5'd2:  am_shape = {32'sd1198372, 32'sd0, 32'sd599186, -32'sd299593};
        5'd3:  am_shape = {-32'sd1048576, 32'sd0, -32'sd1348168, 32'sd299593};
        5'd4:  am_shape = {-32'sd1048576, 32'sd0, -32'sd1348168, -32'sd299593};
        5'd5:  am_shape = {-32'sd748983, 32'sd0, -32'sd1048576, 32'sd299593};
        5'd6:  am_shape = {-32'sd748983, 32'sd0, -32'sd1048576, -32'sd299593};
        5'd7:  am_shape = {-32'sd1048576, 32'sd0, 32'sd1198372, 32'sd0};
        5'd8:  am_shape = {32'sd1198372, 32'sd0, 32'sd599186, 32'sd199728};
        5'd9:  am_shape = {32'sd1198372, 32'sd0, 32'sd599186, -32'sd199728};
        5'd10: am_shape = {-32'sd1048576, 32'sd0, -32'sd1348168, 32'sd199728};
        5'd11: am_shape = {-32'sd1048576, 32'sd0, -32'sd1348168, -32'sd199728};
        5'd12: am_shape = {-32'sd748983, 32'sd0, -32'sd1048576, 32'sd199728};
        5'd13: am_shape = {-32'sd748983, 32'sd0, -32'sd1048576, -32'sd199728};
        5'd14: am_shape = {-32'sd599186, 32'sd0, -32'sd599186, -32'sd199728};
        5'd15: am_shape = {-32'sd599186, -32'sd199728, -32'sd399458, -32'sd199728};
        5'd16: am_shape = {-32'sd399458, -32'sd199728, -32'sd399458, 32'sd299593};
        5'd17: am_shape = {-32'sd199728, 32'sd0, -32'sd199728, -32'sd199728};
        5'd18: am_shape = {-32'sd199728, -32'sd199728, 32'sd0, -32'sd199728};
        5'd19: am_shape = {32'sd0, -32'sd199728, 32'sd0, 32'sd299593};
        5'd20: am_shape = {32'sd199728, 32'sd299593, 32'sd199728, -32'sd171196};
        5'd21: am_shape = {32'sd199728, -32'sd171196, 32'sd237177, -32'sd208645};
        5'd22: am_shape = {32'sd237177, -32'sd208645, 32'sd319565, -32'sd171196};
        5'd23: am_shape = {-32'sd524288, -32'sd734000, 32'sd1048576, 32'sd0};
        5'd24: am_shape = {32'sd1048576, 32'sd0, -32'sd524288, 32'sd734000};
        default: am_shape = {-32'sd524288, 32'sd734000, -32'sd524288, -32'sd734000};
        endcase
    endfunction
    // map title text (10 §2.1): Doom 1 'title EeMm' (episode 5: 'title episode 5'), Doom II 'title MAPnn'; -1 = empty
    function [31:0] am_title_txt(input d2, input [31:0] ep, input [31:0] mp);
        begin
            am_title_txt = 32'hFFFFFFFF;
            if (d2) case (mp)
                1: am_title_txt = TXT_TITLE_MAP01;
                2: am_title_txt = TXT_TITLE_MAP02;
                3: am_title_txt = TXT_TITLE_MAP03;
                4: am_title_txt = TXT_TITLE_MAP04;
                5: am_title_txt = TXT_TITLE_MAP05;
                6: am_title_txt = TXT_TITLE_MAP06;
                7: am_title_txt = TXT_TITLE_MAP07;
                8: am_title_txt = TXT_TITLE_MAP08;
                9: am_title_txt = TXT_TITLE_MAP09;
                10: am_title_txt = TXT_TITLE_MAP10;
                11: am_title_txt = TXT_TITLE_MAP11;
                12: am_title_txt = TXT_TITLE_MAP12;
                13: am_title_txt = TXT_TITLE_MAP13;
                14: am_title_txt = TXT_TITLE_MAP14;
                15: am_title_txt = TXT_TITLE_MAP15;
                16: am_title_txt = TXT_TITLE_MAP16;
                17: am_title_txt = TXT_TITLE_MAP17;
                18: am_title_txt = TXT_TITLE_MAP18;
                19: am_title_txt = TXT_TITLE_MAP19;
                20: am_title_txt = TXT_TITLE_MAP20;
                21: am_title_txt = TXT_TITLE_MAP21;
                22: am_title_txt = TXT_TITLE_MAP22;
                23: am_title_txt = TXT_TITLE_MAP23;
                24: am_title_txt = TXT_TITLE_MAP24;
                25: am_title_txt = TXT_TITLE_MAP25;
                26: am_title_txt = TXT_TITLE_MAP26;
                27: am_title_txt = TXT_TITLE_MAP27;
                28: am_title_txt = TXT_TITLE_MAP28;
                29: am_title_txt = TXT_TITLE_MAP29;
                30: am_title_txt = TXT_TITLE_MAP30;
                31: am_title_txt = TXT_TITLE_MAP31;
                32: am_title_txt = TXT_TITLE_MAP32;
                default: ;
            endcase else if (ep == 5) am_title_txt = TXT_TITLE_EPISODE_5;
            else if (ep < 32'd5 && mp < 32'd10) case ({ep[3:0], mp[3:0]})
                8'h11: am_title_txt = TXT_TITLE_E1M1;
                8'h12: am_title_txt = TXT_TITLE_E1M2;
                8'h13: am_title_txt = TXT_TITLE_E1M3;
                8'h14: am_title_txt = TXT_TITLE_E1M4;
                8'h15: am_title_txt = TXT_TITLE_E1M5;
                8'h16: am_title_txt = TXT_TITLE_E1M6;
                8'h17: am_title_txt = TXT_TITLE_E1M7;
                8'h18: am_title_txt = TXT_TITLE_E1M8;
                8'h19: am_title_txt = TXT_TITLE_E1M9;
                8'h21: am_title_txt = TXT_TITLE_E2M1;
                8'h22: am_title_txt = TXT_TITLE_E2M2;
                8'h23: am_title_txt = TXT_TITLE_E2M3;
                8'h24: am_title_txt = TXT_TITLE_E2M4;
                8'h25: am_title_txt = TXT_TITLE_E2M5;
                8'h26: am_title_txt = TXT_TITLE_E2M6;
                8'h27: am_title_txt = TXT_TITLE_E2M7;
                8'h28: am_title_txt = TXT_TITLE_E2M8;
                8'h29: am_title_txt = TXT_TITLE_E2M9;
                8'h31: am_title_txt = TXT_TITLE_E3M1;
                8'h32: am_title_txt = TXT_TITLE_E3M2;
                8'h33: am_title_txt = TXT_TITLE_E3M3;
                8'h34: am_title_txt = TXT_TITLE_E3M4;
                8'h35: am_title_txt = TXT_TITLE_E3M5;
                8'h36: am_title_txt = TXT_TITLE_E3M6;
                8'h37: am_title_txt = TXT_TITLE_E3M7;
                8'h38: am_title_txt = TXT_TITLE_E3M8;
                8'h39: am_title_txt = TXT_TITLE_E3M9;
                8'h41: am_title_txt = TXT_TITLE_E4M1;
                8'h42: am_title_txt = TXT_TITLE_E4M2;
                8'h43: am_title_txt = TXT_TITLE_E4M3;
                8'h44: am_title_txt = TXT_TITLE_E4M4;
                8'h45: am_title_txt = TXT_TITLE_E4M5;
                8'h46: am_title_txt = TXT_TITLE_E4M6;
                8'h47: am_title_txt = TXT_TITLE_E4M7;
                8'h48: am_title_txt = TXT_TITLE_E4M8;
                8'h49: am_title_txt = TXT_TITLE_E4M9;
                default: ;
            endcase
        end
    endfunction
    wire [127:0] am_shp = am_shape(am_sh_i);
    wire [31:0]  am_shp_ax = am_shp[127:96], am_shp_ay = am_shp[95:64], am_shp_bx = am_shp[63:32], am_shp_by = am_shp[31:0];
    wire [31:0]  am_title = am_title_txt(is_doom2 != 0, gameepisode, gamemap);
    wire [7:0]   am_evc = am_char(fl_ev[7:0]);
    // 10 §3.7 step 1: both points beyond one edge of the window (points on an edge are inside)
    wire [3:0] am_oc1 = (($signed(am_l_ay) > $signed(am_m_y2)) ? 4'd1 : ($signed(am_l_ay) < $signed(am_m_y)) ? 4'd2 : 4'd0)
                      | (($signed(am_l_ax) < $signed(am_m_x)) ? 4'd4 : ($signed(am_l_ax) > $signed(am_m_x2)) ? 4'd8 : 4'd0);
    wire [3:0] am_oc2 = (($signed(am_l_by) > $signed(am_m_y2)) ? 4'd1 : ($signed(am_l_by) < $signed(am_m_y)) ? 4'd2 : 4'd0)
                      | (($signed(am_l_bx) < $signed(am_m_x)) ? 4'd4 : ($signed(am_l_bx) > $signed(am_m_x2)) ? 4'd8 : 4'd0);
    wire       am_rej = (am_oc1 & am_oc2) != 0;
    // 10 §3.4 step 3: window at (am_tx, am_ty) with its center limited to the level
    wire [31:0] am_cwl_x = ($signed(am_tx + am_half(am_m_w)) > $signed(am_max_x)) ? am_max_x - am_half(am_m_w) :
                           ($signed(am_tx + am_half(am_m_w)) < $signed(am_min_x)) ? am_min_x - am_half(am_m_w) : am_tx;
    wire [31:0] am_cwl_y = ($signed(am_ty + am_half(am_m_h)) > $signed(am_max_y)) ? am_max_y - am_half(am_m_h) :
                           ($signed(am_ty + am_half(am_m_h)) < $signed(am_min_y)) ? am_min_y - am_half(am_m_h) : am_ty;
    // cheat step for cheat ch_c with key ch_key (01 §9.1, 15 §5)
    wire [4:0]   ch_c = ch_dt ? 5'd16 : ch_list(ch_i, is_doom2 != 0);
    wire [127:0] ch_seq = cheatseq16[ch_c];
    wire [4:0]   ch_n = ch_seqlen(ch_seq);
    wire         ch_isparam = (ch_c == 5'd0 || ch_c == 5'd14);
    wire [4:0]   ch_pc = ch_p[ch_c];
    wire [7:0]   ch_sb = ch_byte(ch_seq, ch_pc);
    wire         ch_never = ch_isparam && ch_n < ((ch_c == 5'd0) ? 5'd5 : 5'd6);     // shortened idmus / idclev
    wire         ch_match = ch_pc < ch_n && ch_key == ch_sb;
    wire         ch_fire = !ch_never && (ch_n == 0 || (!ch_isparam && ch_match && ch_pc + 5'd1 == ch_n) || (ch_isparam && ch_pc == ch_n + 5'd1));
    wire [4:0]   ch_np = ch_never ? ch_pc : (ch_n == 0) ? 5'd0 : (ch_pc < ch_n) ? ((ch_match && !ch_fire) ? ch_pc + 5'd1 : 5'd0) :
                         (ch_isparam && ch_pc == ch_n) ? ch_n + 5'd1 : 5'd0;
    wire [31:0]  ch_pl = PLAYERS_BASE + (consoleplayer << 7);
    // values of the two keys after idmus / idclev (unsigned character codes)
    wire [31:0]  ch_ma = {24'd0, ch_mus0} - 32'd48, ch_mb = {24'd0, ch_key} - 32'd48;
    wire [31:0]  ch_mus_n10 = ch_ma * 10 + ch_mb, ch_mus_n9 = (ch_ma - 1) * 9 + (ch_mb - 1);
    wire [31:0]  ch_clev_a = {24'd0, ch_clev0} - 32'd48, ch_clev_b = ch_mb;
    wire [31:0]  ch_clev_n10 = ch_clev_a * 10 + ch_clev_b;
`ifndef SYNTHESIS
    // sim-only trace (+amdbg): engine state every 2^18 cycles
    reg am_dbg = 1'b0; reg [13:0] am_dbgc = 0;
    initial am_dbg = $test$plusargs("amdbg");
    always @(posedge clk) if (am_dbg) begin
        am_dbgc <= am_dbgc + 1'b1;
        if (am_dbgc == 0) $display("amdbg st %0d ret %0d addr %h req %0d gametic %0d am_i %0d r_busy %0d sp %0d", st, st_ret, m_addr, m_req, dbg_gametic, am_i, r_busy, sp);
    end
`endif
