// e_wi.vh -- intermission (10 §5) and finale (10 §6) drawing. Declarations. States 13000..13999. GPLv2.
// Entry S_WI_DRAW: entered from D_Display (step 4) for every non-level, non-title picture; exits to S_FL_DD_PAL.
// The drawing only reads the state of the flow area (wi_*, wminfo_*, finale*, cast*); it changes no game
// state.  Every graphic is looked up by its lump name at run time:
//   wid_ba[0..52]   fixed names (wid_name), looked up once, on the first picture
//   wid_an_ba[0..29] the animation pictures of the current episode (10 §5.7), looked up per episode
//   S_WID_LK        any other name (map names, finale flat, cast background) through a 2-entry cache
// Flats (finale text) and picture columns (bunny scroll) are drawn by the renderer (RP_CMD 3 and 4).
    localparam S_WI_DRAW = 13000;
    localparam S_WID_I1 = 13001, S_WID_I2 = 13002, S_WID_I3 = 13003, S_WID_I4 = 13004, S_WID_I5 = 13005,
               S_WID_I6 = 13006, S_WID_I7 = 13007, S_WID_GO = 13008, S_WID_END = 13009;
    // helpers
    localparam S_WID_LK = 13010, S_WID_LK1 = 13011, S_WID_LK2 = 13012, S_WID_LK3 = 13013,
               S_WID_PD = 13014, S_WID_PD1 = 13015, S_WID_PDA = 13016, S_WID_PDA1 = 13017,
               S_WID_HDR = 13018, S_WID_HDR1 = 13019, S_WID_HDR2 = 13020,
               S_WID_NUM = 13021, S_WID_NUM1 = 13022, S_WID_NUM2 = 13023, S_WID_NUM3 = 13024, S_WID_NUM4 = 13025,
               S_WID_NUM5 = 13026, S_WID_NUM6 = 13027, S_WID_NUM7 = 13028,
               S_WID_PCT = 13029, S_WID_PCT1 = 13030,
               S_WID_TM = 13031, S_WID_TM1 = 13032, S_WID_TM2 = 13033, S_WID_TM3 = 13034, S_WID_TM4 = 13035,
               S_WID_TM5 = 13036, S_WID_TM6 = 13037, S_WID_TM7 = 13038, S_WID_TM8 = 13039,
               S_WID_LV = 13040;
    // intermission
    localparam S_WID_IB = 13050, S_WID_IA = 13051, S_WID_IA1 = 13052, S_WID_IS = 13053,
               S_WID_AL = 13054, S_WID_AL1 = 13055, S_WID_AL2 = 13056, S_WID_AL3 = 13057, S_WID_AL4 = 13058,
               S_WID_LF = 13060, S_WID_LF1 = 13061, S_WID_LF2 = 13062, S_WID_LF3 = 13063,
               S_WID_EL = 13064, S_WID_EL1 = 13065, S_WID_EL2 = 13066, S_WID_EL3 = 13067,
               S_WID_SPS = 13070, S_WID_NGS = 13071, S_WID_NGL = 13072, S_WID_NGP = 13073,
               S_WID_DMS = 13074, S_WID_DMP = 13075, S_WID_DMQ = 13076,
               S_WID_MP = 13080, S_WID_MP1 = 13081, S_WID_MP2 = 13082, S_WID_MP3 = 13083, S_WID_MP4 = 13084,
               S_WID_ON = 13085, S_WID_ON1 = 13086;
    // finale
    localparam S_WID_F0 = 13100, S_WID_TX = 13101, S_WID_TX1 = 13102, S_WID_TX2 = 13103, S_WID_TX3 = 13104,
               S_WID_TX4 = 13105, S_WID_TX5 = 13106, S_WID_TX6 = 13107, S_WID_TX7 = 13108,
               S_WID_CA = 13110, S_WID_CA1 = 13111, S_WID_CA2 = 13112, S_WID_CA3 = 13113, S_WID_CA4 = 13114,
               S_WID_CA5 = 13115, S_WID_CA6 = 13116, S_WID_CA7 = 13117, S_WID_CA8 = 13118, S_WID_CA9 = 13119,
               S_WID_CA10 = 13120, S_WID_CA11 = 13121, S_WID_CA12 = 13122, S_WID_CA13 = 13123, S_WID_CA14 = 13124,
               S_WID_CA15 = 13125,
               S_WID_BN = 13130, S_WID_BN1 = 13131, S_WID_BN2 = 13132, S_WID_BN3 = 13133, S_WID_BN4 = 13134,
               S_WID_BN5 = 13135;
    // fatal errors: graphic missing, graphic not completely on the screen, completed map above MAP33, flat missing
    localparam WID_E_MISSING = 8'hD0, WID_E_OFFSCREEN = 8'hD1, WID_E_MAP = 8'hD2, WID_E_FLAT = 8'hD3;
    // indexes into wid_ba
    localparam WID_WIMAP0 = 0, WID_INTERPIC = 3, WID_WIF = 4, WID_WIENTER = 5, WID_WINUM0 = 6, WID_WIMINUS = 16,
               WID_WIPCNT = 17, WID_WICOLON = 18, WID_WISUCKS = 19, WID_WIOSTK = 20, WID_WIOSTI = 21,
               WID_WISCRT2 = 22, WID_WITIME = 23, WID_WIPAR = 24, WID_WIOSTS = 25, WID_WIFRGS = 26, WID_WIOBJ = 27,
               WID_STFST01 = 28, WID_STPB0 = 29, WID_WIMSTT = 33, WID_WIKILRS = 34, WID_WIVCTMS = 35,
               WID_STFDEAD0 = 36, WID_WISPLAT = 37, WID_WIURH0 = 38, WID_WIURH1 = 39, WID_CREDIT = 40,
               WID_HELP2 = 41, WID_VICTORY2 = 42, WID_PFUB1 = 43, WID_PFUB2 = 44, WID_ENDPIC = 45, WID_END0 = 46,
               WID_NFIX = 53;

    function [63:0] wid_name(input [5:0] k);
        case (k)
        0: wid_name = fl_name("WIMAP0");     1: wid_name = fl_name("WIMAP1");    2: wid_name = fl_name("WIMAP2");
        3: wid_name = fl_name("INTERPIC");   4: wid_name = fl_name("WIF");       5: wid_name = fl_name("WIENTER");
        6: wid_name = fl_name("WINUM0");     7: wid_name = fl_name("WINUM1");    8: wid_name = fl_name("WINUM2");
        9: wid_name = fl_name("WINUM3");     10: wid_name = fl_name("WINUM4");   11: wid_name = fl_name("WINUM5");
        12: wid_name = fl_name("WINUM6");    13: wid_name = fl_name("WINUM7");   14: wid_name = fl_name("WINUM8");
        15: wid_name = fl_name("WINUM9");    16: wid_name = fl_name("WIMINUS");  17: wid_name = fl_name("WIPCNT");
        18: wid_name = fl_name("WICOLON");   19: wid_name = fl_name("WISUCKS");  20: wid_name = fl_name("WIOSTK");
        21: wid_name = fl_name("WIOSTI");    22: wid_name = fl_name("WISCRT2");  23: wid_name = fl_name("WITIME");
        24: wid_name = fl_name("WIPAR");     25: wid_name = fl_name("WIOSTS");   26: wid_name = fl_name("WIFRGS");
        27: wid_name = fl_name("WIOBJ");     28: wid_name = fl_name("STFST01");  29: wid_name = fl_name("STPB0");
        30: wid_name = fl_name("STPB1");     31: wid_name = fl_name("STPB2");    32: wid_name = fl_name("STPB3");
        33: wid_name = fl_name("WIMSTT");    34: wid_name = fl_name("WIKILRS");  35: wid_name = fl_name("WIVCTMS");
        36: wid_name = fl_name("STFDEAD0");  37: wid_name = fl_name("WISPLAT");  38: wid_name = fl_name("WIURH0");
        39: wid_name = fl_name("WIURH1");    40: wid_name = fl_name("CREDIT");   41: wid_name = fl_name("HELP2");
        42: wid_name = fl_name("VICTORY2");  43: wid_name = fl_name("PFUB1");    44: wid_name = fl_name("PFUB2");
        45: wid_name = fl_name("ENDPIC");    46: wid_name = fl_name("END0");     47: wid_name = fl_name("END1");
        48: wid_name = fl_name("END2");      49: wid_name = fl_name("END3");     50: wid_name = fl_name("END4");
        51: wid_name = fl_name("END5");      default: wid_name = fl_name("END6");
        endcase
    endfunction
    // 10 §6.1 flats behind the texts (index finale_flatidx), 10 §6.3 BOSSBACK (index 10)
    function [63:0] wid_bgname(input [3:0] i);
        case (i)
        0: wid_bgname = fl_name("FLOOR4_8"); 1: wid_bgname = fl_name("SFLR6_1");  2: wid_bgname = fl_name("MFLR8_4");
        3: wid_bgname = fl_name("MFLR8_3");  4: wid_bgname = fl_name("SLIME16");  5: wid_bgname = fl_name("RROCK14");
        6: wid_bgname = fl_name("RROCK07");  7: wid_bgname = fl_name("RROCK17");  8: wid_bgname = fl_name("RROCK13");
        9: wid_bgname = fl_name("RROCK19");  default: wid_bgname = fl_name("BOSSBACK");
        endcase
    endfunction
    // 10 §6.3 names of the cast, in the order of the cast
    function [31:0] wid_castname(input [4:0] n);
        case (n)
        0: wid_castname = TXT_CAST_ZOMBIEMAN;     1: wid_castname = TXT_CAST_SHOTGUN_GUY;   2: wid_castname = TXT_CAST_CHAINGUNNER;
        3: wid_castname = TXT_CAST_IMP;           4: wid_castname = TXT_CAST_DEMON;         5: wid_castname = TXT_CAST_LOST_SOUL;
        6: wid_castname = TXT_CAST_CACODEMON;     7: wid_castname = TXT_CAST_HELL_KNIGHT;   8: wid_castname = TXT_CAST_BARON;
        9: wid_castname = TXT_CAST_ARACHNOTRON;   10: wid_castname = TXT_CAST_PAIN_ELEMENTAL; 11: wid_castname = TXT_CAST_REVENANT;
        12: wid_castname = TXT_CAST_MANCUBUS;     13: wid_castname = TXT_CAST_ARCH_VILE;    14: wid_castname = TXT_CAST_SPIDER_MASTERMIND;
        15: wid_castname = TXT_CAST_CYBERDEMON;   default: wid_castname = TXT_CAST_PLAYER;
        endcase
    endfunction
    // 10 §5.7 places of the maps {x, y}, episode e 0..2, map n 0..8
    function [31:0] wid_lnode(input [1:0] e, input [3:0] n);
        case ({e, n})
        {2'd0, 4'd0}: wid_lnode = {16'd185, 16'd164}; {2'd0, 4'd1}: wid_lnode = {16'd148, 16'd143}; {2'd0, 4'd2}: wid_lnode = {16'd69, 16'd122};
        {2'd0, 4'd3}: wid_lnode = {16'd209, 16'd102}; {2'd0, 4'd4}: wid_lnode = {16'd116, 16'd89};  {2'd0, 4'd5}: wid_lnode = {16'd166, 16'd55};
        {2'd0, 4'd6}: wid_lnode = {16'd71, 16'd56};   {2'd0, 4'd7}: wid_lnode = {16'd135, 16'd29};  {2'd0, 4'd8}: wid_lnode = {16'd71, 16'd24};
        {2'd1, 4'd0}: wid_lnode = {16'd254, 16'd25};  {2'd1, 4'd1}: wid_lnode = {16'd97, 16'd50};   {2'd1, 4'd2}: wid_lnode = {16'd188, 16'd64};
        {2'd1, 4'd3}: wid_lnode = {16'd128, 16'd78};  {2'd1, 4'd4}: wid_lnode = {16'd214, 16'd92};  {2'd1, 4'd5}: wid_lnode = {16'd133, 16'd130};
        {2'd1, 4'd6}: wid_lnode = {16'd208, 16'd136}; {2'd1, 4'd7}: wid_lnode = {16'd148, 16'd140}; {2'd1, 4'd8}: wid_lnode = {16'd235, 16'd158};
        {2'd2, 4'd0}: wid_lnode = {16'd156, 16'd168}; {2'd2, 4'd1}: wid_lnode = {16'd48, 16'd154};  {2'd2, 4'd2}: wid_lnode = {16'd174, 16'd95};
        {2'd2, 4'd3}: wid_lnode = {16'd265, 16'd75};  {2'd2, 4'd4}: wid_lnode = {16'd130, 16'd48};  {2'd2, 4'd5}: wid_lnode = {16'd279, 16'd23};
        {2'd2, 4'd6}: wid_lnode = {16'd198, 16'd48};  {2'd2, 4'd7}: wid_lnode = {16'd140, 16'd25};  default:      wid_lnode = {16'd281, 16'd136};
        endcase
    endfunction
    // 10 §5.7 places of the animations {x, y}, episode e 0..2, animation a
    function [31:0] wid_aloc(input [1:0] e, input [3:0] a);
        case ({e, a})
        {2'd0, 4'd0}: wid_aloc = {16'd224, 16'd104}; {2'd0, 4'd1}: wid_aloc = {16'd184, 16'd160}; {2'd0, 4'd2}: wid_aloc = {16'd112, 16'd136};
        {2'd0, 4'd3}: wid_aloc = {16'd72, 16'd112};  {2'd0, 4'd4}: wid_aloc = {16'd88, 16'd96};   {2'd0, 4'd5}: wid_aloc = {16'd64, 16'd48};
        {2'd0, 4'd6}: wid_aloc = {16'd192, 16'd40};  {2'd0, 4'd7}: wid_aloc = {16'd136, 16'd16};  {2'd0, 4'd8}: wid_aloc = {16'd80, 16'd16};
        {2'd0, 4'd9}: wid_aloc = {16'd64, 16'd24};
        {2'd1, 4'd7}: wid_aloc = {16'd192, 16'd144};
        {2'd2, 4'd0}: wid_aloc = {16'd104, 16'd168}; {2'd2, 4'd1}: wid_aloc = {16'd40, 16'd136};  {2'd2, 4'd2}: wid_aloc = {16'd160, 16'd96};
        {2'd2, 4'd3}: wid_aloc = {16'd104, 16'd80};  {2'd2, 4'd4}: wid_aloc = {16'd120, 16'd32};  {2'd2, 4'd5}: wid_aloc = {16'd40, 16'd0};
        default: wid_aloc = {16'd128, 16'd136};      // episode 2, animations 0..6 and 8
        endcase
    endfunction
    function [3:0] wid_nanims(input [1:0] e); wid_nanims = (e == 0) ? 4'd10 : (e == 1) ? 4'd9 : 4'd6; endfunction
    function [1:0] wid_npics(input [1:0] e, input [3:0] a); wid_npics = (e == 1 && a != 7) ? 2'd1 : 2'd3; endfunction
    // C division by 2 and 4 (cut off toward zero)
    function [31:0] wid_div2(input [31:0] v); wid_div2 = v[31] ? 32'd0 - ((32'd0 - v) >> 1) : v >> 1; endfunction
    function [31:0] wid_div4(input [31:0] v); wid_div4 = v[31] ? 32'd0 - ((32'd0 - v) >> 2) : v >> 2; endfunction

    // fixed graphics
    reg [31:0] wid_ba [0:WID_NFIX-1];
    reg        wid_init = 1'b0;
    reg [5:0]  wid_k;
    wire [63:0] wid_nm = wid_name(wid_k);
    reg [31:0] wid_numw, wid_lh, wid_pcw, wid_colw;     // width of winum0, row step 3*h/2, widths of wipcnt, wicolon
    // name lookup with a 2-entry cache: {wid_n1, wid_n0} -> wid_lba (0 = missing), return to wid_lret
    reg [63:0] wid_lk_nm [0:1];
    reg [31:0] wid_lk_ba [0:1];
    reg [1:0]  wid_lk_v = 2'b00;
    reg        wid_lk_rr;
    reg [31:0] wid_n0, wid_n1, wid_lba;
    reg [15:0] wid_lret;
    // animation pictures of one episode: index animation*3 + picture
    reg [31:0] wid_an_ba [0:29];
    reg [31:0] wid_an_key = 32'd0;                     // episode + 1 of the table, 0 = none
    reg [4:0]  wid_an_j;
    reg [3:0]  wid_an_a;
    reg [1:0]  wid_an_p;
    wire [3:0] wid_an_an = (wi_epsd == 1 && wid_an_a == 8) ? 4'd4 : wid_an_a;   // animation 8 of episode 2 = that of 4
    // patch draw: wid_pba at (wid_px, wid_py), mirrored if wid_pflip; aligned by wid_pal:
    //   0 at x, 1 ending at x (x - width), 2 at x - width/2, 3 centered ((320 - width)/2); return to wid_pret
    reg [31:0] wid_pba, wid_px, wid_py;
    reg        wid_pflip;
    reg [1:0]  wid_pal;
    reg [15:0] wid_pret;
    // header of a graphic: wid_hba -> wid_w, wid_h, wid_lo, wid_to
    reg [31:0] wid_hba, wid_w, wid_h, wid_lo, wid_to;
    reg [15:0] wid_hret;
    // number (WI_drawNum): wid_nv, wid_nd digits (-1: as many as needed), ending at wid_nx, row wid_ny;
    // returns the new left edge in wid_nx
    reg [31:0] wid_nv, wid_nd, wid_nx, wid_ny, wid_nt;
    reg        wid_nneg;
    reg [15:0] wid_nret;
    // percent and time: value wid_tv at (wid_tx, wid_ty), return to wid_tret
    reg [31:0] wid_tv, wid_tx, wid_ty, wid_tdiv, wid_tq;
    reg [15:0] wid_tret;
    // map name: map wid_mv (0-based) -> wid_lba, return to wid_mret
    reg [31:0] wid_mv;
    reg [15:0] wid_mret;
    wire [5:0] wid_mv6 = wid_mv[5:0];
    wire [7:0] wid_mv_t = 8'h30 + wid_mv6 / 6'd10, wid_mv_o = 8'h30 + wid_mv6 % 6'd10;
    // "finished" / "entering": return to wid_fret
    reg [15:0] wid_fret;
    reg [31:0] wid_y, wid_L, wid_sw, wid_last, wid_sba, wid_slw;
    reg [4:0]  wid_step;
    reg [3:0]  wid_i, wid_j, wid_sub;
    reg        wid_ptr;
    reg        wid_ptr_end = 1'b0;                     // the end phase was shown once (10 §5.7 pointer)
    // map marks: map wid_on_n, graphics wid_on_c0 / wid_on_c1; return to wid_onret
    reg [3:0]  wid_on_n;
    reg        wid_on_i;
    reg [31:0] wid_on_c0, wid_on_c1;
    reg [15:0] wid_onret;
    wire [31:0] wid_on_xy = wid_lnode(wi_epsd[1:0], wid_on_n);
    wire [31:0] wid_on_l = {16'd0, wid_on_xy[31:16]} - wid_lo, wid_on_t = {16'd0, wid_on_xy[15:0]} - wid_to;
    wire        wid_on_fit = !wid_on_l[31] && $signed(wid_on_l + wid_w) < 320 && !wid_on_t[31] && $signed(wid_on_t + wid_h) < 200;
    // animations
    wire [31:0] wid_ctr = wi_anim_ctr[wid_i];
    wire [31:0] wid_axy = wid_aloc(wi_epsd[1:0], wid_i);
    // finale text and cast name
    reg [31:0] wid_cnt, wid_cx, wid_cy, wid_tw, wid_sf, wid_lump;
    reg [7:0]  wid_ch;
    reg        wid_flip;
    wire       wid_font = hu_uc >= 8'd33 && hu_uc <= 8'd95 && hu_ba[hu_uc - 8'd33] != 0;
    wire [31:0] wid_ft10 = finale_tics - 32'd10;
    wire [63:0] wid_bgname_w = wid_bgname(finale_flatidx[3:0]);
    wire [63:0] wid_bossback = wid_bgname(4'd10);
    // bunny scroll (10 §6.2)
    wire [31:0] wid_bt = finale_tics - 32'd230;
    wire [31:0] wid_bs0 = 32'd320 - wid_div2(wid_bt);
    wire [9:0]  wid_bsc = $signed(wid_bs0) > 320 ? 10'd320 : $signed(wid_bs0) < 0 ? 10'd0 : wid_bs0[9:0];
    wire [9:0]  wid_bin = 10'd320 - wid_bsc;
    reg [31:0] wid_laststage = 32'd0, wid_stage;

    // ---- simulation-only test hooks (absent plusargs change nothing) ----
    //   +exitat=<n>        a level is completed (normal exit; +secret=1: secret exit) when its clock (leveltime) is n
    //   +map=<n> +ep=<e>   first map / episode of a new game; +map also starts a game at the first tic
    //   +players=<n>       a new game is a net game with players 0..n-1 (+dm=1: deathmatch)
`ifndef SYNTHESIS
    reg [31:0] wid_sim_exitat = 0, wid_sim_secret = 0, wid_sim_map = 0, wid_sim_ep = 0, wid_sim_np = 0, wid_sim_dm = 0;
    initial begin
        if (!$value$plusargs("exitat=%d", wid_sim_exitat)) wid_sim_exitat = 0;
        if (!$value$plusargs("secret=%d", wid_sim_secret)) wid_sim_secret = 0;
        if (!$value$plusargs("map=%d", wid_sim_map)) wid_sim_map = 0;
        if (!$value$plusargs("ep=%d", wid_sim_ep)) wid_sim_ep = 0;
        if (!$value$plusargs("players=%d", wid_sim_np)) wid_sim_np = 0;
        if (!$value$plusargs("dm=%d", wid_sim_dm)) wid_sim_dm = 0;
    end
    reg wid_sim_go = 1'b0;                              // the +map game was started
    reg wid_trace = 1'b0; initial wid_trace = $test$plusargs("widtrace");   // +widtrace: print every graphic drawn
    wire [31:0] wid_sim_in = (fl_gng_i < wid_sim_np) ? 32'd1 : 32'd0;
`else
    wire [31:0] wid_sim_in = 32'd0;
`endif
