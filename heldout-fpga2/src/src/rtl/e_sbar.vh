// e_sbar.vh -- status bar drawing (10 §1.1-1.3), declarations. GPLv2.
// Complete drawing / every other picture (10 §1.2) as in ST_Drawer: sb_first (st_firsttime) asks for a
// complete drawing; numbers restore their field from the empty bar (patch unit with a clip rectangle),
// weapon numbers, face and keys remember their old graphic (sb_oldw/sb_oldf/sb_oldk, -1 = none).
// Patch positions are resolved once (lazily, on the first level picture) into sb_ba[].
    localparam S_SB = 12500, S_SB_I1 = 12501, S_SB_I2 = 12502, S_SB_I3 = 12503, S_SB_I4 = 12504,
               S_SB_I5 = 12505, S_SB_I6 = 12506, S_SB_STEP = 12507, S_SB_R1 = 12508, S_SB_R2 = 12509,
               S_SB_PD = 12510, S_SB_PD1 = 12511, S_SB_N0 = 12512, S_SB_N1 = 12513, S_SB_N2 = 12514,
               S_SB_N3 = 12515, S_SB_N4 = 12516, S_SB_N5 = 12517, S_SB_AM1 = 12518, S_SB_W1 = 12519,
               S_SB_K1 = 12520, S_SB_L1 = 12521,
               S_SB_NC = 12540, S_SB_MC = 12541, S_SB_MC1 = 12542, S_SB_MC2 = 12543, S_SB_MC3 = 12544,
               S_SB_RS = 12545, S_SB_RS1 = 12546,
               S_SBP = 12530, S_SBP1 = 12531, S_SBP2 = 12532, S_SBP3 = 12533, S_SBP4 = 12534, S_SBP5 = 12535;
    reg signed [31:0] sbp_cnt;
    reg [31:0] sbp_pal;
    wire signed [31:0] sbp_bz = 32'sd12 - $signed({6'd0, mrd[31:6]});               // berserk: 12 - counter/64
    wire signed [31:0] sbp_c2 = (mrd != 0 && sbp_bz > sbp_cnt) ? sbp_bz : sbp_cnt;
    reg [31:0] sb_ba [0:77];
    reg        sb_init = 1'b0;
    reg [6:0]  sb_k;
    reg [5:0]  sb_step;
    reg [15:0] sb_wbig, sb_wsml, sb_hbig, sb_hsml;   // width / height of the digit 0
    reg        sb_first = 1'b1;            // st_firsttime: next level picture draws the bar completely
    reg        sb_full;                    // this picture draws completely
    reg        sb_amprev = 1'b0;           // automap open at the previous level picture
    reg        sb_hs1 = 1'b0, sb_hs2 = 1'b0; // help page drawn one / two pictures ago (inhelpscreens, ...state)
    reg signed [31:0] sb_oldw [0:5];       // old values of the weapon numbers (-1: not drawn since ST_Start)
    reg signed [31:0] sb_oldf;             // old face
    reg signed [31:0] sb_oldk [0:2];       // old keys
    // multi-graphic part subroutine: old / new index, graphic base, position sb_px/sb_py
    reg [6:0]  sb_mc_oldp, sb_mc_newp;     // graphic indexes; old 127 = none
    reg signed [15:0] sb_mc_x, sb_mc_y;
    // restore-from-empty-bar subroutine: rectangle, return state
    reg signed [15:0] sb_rx, sb_ry, sb_rw, sb_rh;
    reg [15:0] sb_rret;
    reg [31:0] sb_pl;
    // patch draw subroutine
    reg [6:0]  sb_pidx;
    reg signed [15:0] sb_px, sb_py;
    reg [15:0] sb_pret;
    // number subroutine
    reg signed [31:0] sb_v;
    reg [31:0] sb_q;
    reg [1:0]  sb_nd;
    reg signed [15:0] sb_nx, sb_ny;
    reg        sb_big, sb_neg;
    reg [15:0] sb_nret;
    function [63:0] sb_name(input [6:0] k);
        case (k)
        7'd0: sb_name = {32'h00000052, 32'h41425453}; // STBAR
        7'd1: sb_name = {32'h00304d55, 32'h4e545453}; // STTNUM0
        7'd2: sb_name = {32'h00314d55, 32'h4e545453}; // STTNUM1
        7'd3: sb_name = {32'h00324d55, 32'h4e545453}; // STTNUM2
        7'd4: sb_name = {32'h00334d55, 32'h4e545453}; // STTNUM3
        7'd5: sb_name = {32'h00344d55, 32'h4e545453}; // STTNUM4
        7'd6: sb_name = {32'h00354d55, 32'h4e545453}; // STTNUM5
        7'd7: sb_name = {32'h00364d55, 32'h4e545453}; // STTNUM6
        7'd8: sb_name = {32'h00374d55, 32'h4e545453}; // STTNUM7
        7'd9: sb_name = {32'h00384d55, 32'h4e545453}; // STTNUM8
        7'd10: sb_name = {32'h00394d55, 32'h4e545453}; // STTNUM9
        7'd11: sb_name = {32'h544e4352, 32'h50545453}; // STTPRCNT
        7'd12: sb_name = {32'h53554e49, 32'h4d545453}; // STTMINUS
        7'd13: sb_name = {32'h0000534d, 32'h52415453}; // STARMS
        7'd14: sb_name = {32'h304d554e, 32'h53595453}; // STYSNUM0
        7'd15: sb_name = {32'h314d554e, 32'h53595453}; // STYSNUM1
        7'd16: sb_name = {32'h324d554e, 32'h53595453}; // STYSNUM2
        7'd17: sb_name = {32'h334d554e, 32'h53595453}; // STYSNUM3
        7'd18: sb_name = {32'h344d554e, 32'h53595453}; // STYSNUM4
        7'd19: sb_name = {32'h354d554e, 32'h53595453}; // STYSNUM5
        7'd20: sb_name = {32'h364d554e, 32'h53595453}; // STYSNUM6
        7'd21: sb_name = {32'h374d554e, 32'h53595453}; // STYSNUM7
        7'd22: sb_name = {32'h384d554e, 32'h53595453}; // STYSNUM8
        7'd23: sb_name = {32'h394d554e, 32'h53595453}; // STYSNUM9
        7'd24: sb_name = {32'h00324d55, 32'h4e475453}; // STGNUM2
        7'd25: sb_name = {32'h00334d55, 32'h4e475453}; // STGNUM3
        7'd26: sb_name = {32'h00344d55, 32'h4e475453}; // STGNUM4
        7'd27: sb_name = {32'h00354d55, 32'h4e475453}; // STGNUM5
        7'd28: sb_name = {32'h00364d55, 32'h4e475453}; // STGNUM6
        7'd29: sb_name = {32'h00374d55, 32'h4e475453}; // STGNUM7
        7'd30: sb_name = {32'h00305359, 32'h454b5453}; // STKEYS0
        7'd31: sb_name = {32'h00315359, 32'h454b5453}; // STKEYS1
        7'd32: sb_name = {32'h00325359, 32'h454b5453}; // STKEYS2
        7'd33: sb_name = {32'h00335359, 32'h454b5453}; // STKEYS3
        7'd34: sb_name = {32'h00345359, 32'h454b5453}; // STKEYS4
        7'd35: sb_name = {32'h00355359, 32'h454b5453}; // STKEYS5
        7'd36: sb_name = {32'h00303054, 32'h53465453}; // STFST00
        7'd37: sb_name = {32'h00313054, 32'h53465453}; // STFST01
        7'd38: sb_name = {32'h00323054, 32'h53465453}; // STFST02
        7'd39: sb_name = {32'h00303052, 32'h54465453}; // STFTR00
        7'd40: sb_name = {32'h0030304c, 32'h54465453}; // STFTL00
        7'd41: sb_name = {32'h30484355, 32'h4f465453}; // STFOUCH0
        7'd42: sb_name = {32'h00304c56, 32'h45465453}; // STFEVL0
        7'd43: sb_name = {32'h304c4c49, 32'h4b465453}; // STFKILL0
        7'd44: sb_name = {32'h00303154, 32'h53465453}; // STFST10
        7'd45: sb_name = {32'h00313154, 32'h53465453}; // STFST11
        7'd46: sb_name = {32'h00323154, 32'h53465453}; // STFST12
        7'd47: sb_name = {32'h00303152, 32'h54465453}; // STFTR10
        7'd48: sb_name = {32'h0030314c, 32'h54465453}; // STFTL10
        7'd49: sb_name = {32'h31484355, 32'h4f465453}; // STFOUCH1
        7'd50: sb_name = {32'h00314c56, 32'h45465453}; // STFEVL1
        7'd51: sb_name = {32'h314c4c49, 32'h4b465453}; // STFKILL1
        7'd52: sb_name = {32'h00303254, 32'h53465453}; // STFST20
        7'd53: sb_name = {32'h00313254, 32'h53465453}; // STFST21
        7'd54: sb_name = {32'h00323254, 32'h53465453}; // STFST22
        7'd55: sb_name = {32'h00303252, 32'h54465453}; // STFTR20
        7'd56: sb_name = {32'h0030324c, 32'h54465453}; // STFTL20
        7'd57: sb_name = {32'h32484355, 32'h4f465453}; // STFOUCH2
        7'd58: sb_name = {32'h00324c56, 32'h45465453}; // STFEVL2
        7'd59: sb_name = {32'h324c4c49, 32'h4b465453}; // STFKILL2
        7'd60: sb_name = {32'h00303354, 32'h53465453}; // STFST30
        7'd61: sb_name = {32'h00313354, 32'h53465453}; // STFST31
        7'd62: sb_name = {32'h00323354, 32'h53465453}; // STFST32
        7'd63: sb_name = {32'h00303352, 32'h54465453}; // STFTR30
        7'd64: sb_name = {32'h0030334c, 32'h54465453}; // STFTL30
        7'd65: sb_name = {32'h33484355, 32'h4f465453}; // STFOUCH3
        7'd66: sb_name = {32'h00334c56, 32'h45465453}; // STFEVL3
        7'd67: sb_name = {32'h334c4c49, 32'h4b465453}; // STFKILL3
        7'd68: sb_name = {32'h00303454, 32'h53465453}; // STFST40
        7'd69: sb_name = {32'h00313454, 32'h53465453}; // STFST41
        7'd70: sb_name = {32'h00323454, 32'h53465453}; // STFST42
        7'd71: sb_name = {32'h00303452, 32'h54465453}; // STFTR40
        7'd72: sb_name = {32'h0030344c, 32'h54465453}; // STFTL40
        7'd73: sb_name = {32'h34484355, 32'h4f465453}; // STFOUCH4
        7'd74: sb_name = {32'h00344c56, 32'h45465453}; // STFEVL4
        7'd75: sb_name = {32'h344c4c49, 32'h4b465453}; // STFKILL4
        7'd76: sb_name = {32'h0030444f, 32'h47465453}; // STFGOD0
        7'd77: sb_name = {32'h30444145, 32'h44465453}; // STFDEAD0
        default: sb_name = 64'd0;
        endcase
    endfunction
    wire [63:0] sb_nm = sb_name(sb_k);
