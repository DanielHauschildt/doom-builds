// e_boot.vh -- registers and states of the boot sequence and the WAD directory functions.
    localparam S_BOOT      = 16;
    localparam S_BOOT1     = 17;
    localparam S_BOOT2     = 18;
    localparam S_BOOT3     = 19;
    // boot sequence of main.c (01 §1.1) after the header: flow's start values + D_IdentifyVersion,
    // D_ApplyDehacked, R_InitData, P_InitSwitchList, P_InitPicAnims, PLAYPAL, then flow's S_FL_MAIN
    localparam S_BOOT4     = 20;
    localparam S_BOOT5     = 21;
    localparam S_BOOT6     = 22;
    localparam S_BOOT7     = 23;
    localparam S_BOOT8     = 28;
    localparam S_BOOT9     = 29;
    localparam S_BOOT10    = 35;
    // palette loader (leaf): arg pal_sel (palette number of PLAYPAL) -> video palette
    localparam S_PAL       = 24;
    localparam S_PAL3      = 27;
    localparam S_PAL4      = 31;
    localparam S_PAL5      = 32;
    localparam S_PAL6      = 33;
    localparam S_PAL7      = 34;
    localparam S_IDLE      = 30;
    // W_CheckNumForName: args wl_n0, wl_n1 (upper case) -> rv0 = lump number or -1
    localparam S_WCHECK    = 40;
    localparam S_WCHECK1   = 41;
    localparam S_WCHECK2   = 42;
    localparam S_WCHECK3   = 43;
    // W_LumpPos/Len: arg wl_lump -> rv0 = byte address, rv1 = length
    localparam S_WPOS      = 44;
    localparam S_WPOS1     = 45;
    localparam S_WPOS2     = 46;

    reg [31:0] numlumps, wad_dir;
    reg [31:0] wl_n0, wl_n1, wl_l, wl_lump, wl_t;
    reg [1:0]  pal_k;
    wire [95:0] pal_bytes = {pal_w2, pal_w1, pal_w0};
    reg [31:0] pal_ba, pal_i, pal_w0, pal_w1, pal_w2;
    reg [7:0]  pal_sel;
    reg [31:0] pal_base_ba;                    // byte address of PLAYPAL (found at boot)
    function [31:0] upc4(input [31:0] w);     // upper-case 4 packed characters
        integer i; reg [7:0] c;
        begin
            for (i = 0; i < 4; i = i + 1) begin
                c = w[i*8 +: 8];
                upc4[i*8 +: 8] = (c >= 8'h61 && c <= 8'h7A) ? c - 8'h20 : c;
            end
        end
    endfunction
    // name words with everything after the first zero byte cleared
    function [63:0] cutname(input [63:0] nm);
        integer i; reg z;
        begin
            z = 1'b0;
            for (i = 0; i < 8; i = i + 1) begin
                if (nm[i*8 +: 8] == 8'd0) z = 1'b1;
                cutname[i*8 +: 8] = z ? 8'd0 : nm[i*8 +: 8];
            end
        end
    endfunction
