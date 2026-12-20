// e_text.vh -- texts (10 §0.3, 15 §4): ROM of texts.json, reader that follows DEHACKED replacements,
// D_TextLen, and the font drawer used for the message line (10 §2.1). Declarations. GPLv2.
//
// tx_open(txt)  S_TX_OPEN  (return tx_ret):  cursor at the start of text txt (TXT byte offset), replaced or not
// tx_get        S_TX_GET   (return tx_ret):  tx_c = next byte, cursor advances
// D_TextLen     S_D_TEXTLEN (leaf, call_ret): rv0 = length of the (possibly replaced) text D_TextLen_txt
// hu_text       S_HU_TEXT  (return hu_ret):  draw text hu_txt (with %s = text hu_arg) at (hu_x, hu_y), 80 characters at most
    localparam S_TX_OPEN = 12600, S_TX_OPEN1 = 12601, S_TX_GET = 12602, S_TX_GET1 = 12603, S_TX_GET2 = 12604,
               S_TX_GET3 = 12605,
               S_TL0 = 12610, S_TL1 = 12611, S_TL2 = 12612,
               S_HU = 12620, S_HU_TEXT = 12621, S_HU_T1 = 12622, S_HU_T2 = 12623, S_HU_T3 = 12624, S_HU_T4 = 12625,
               S_HU_T5 = 12626, S_HU_T6 = 12627, S_HU_T7 = 12628, S_HU_T8 = 12629, S_HU_T9 = 12630,
               S_HU_I1 = 12640, S_HU_I2 = 12641, S_HU_I3 = 12642, S_HU_I4 = 12643;
    // the ROM (block RAM, registered read)
    reg [7:0]  tx_rom [0:TEXTS_BYTES-1];
    initial $readmemh({`MEMPATH, "texts.memh"}, tx_rom);
    reg [15:0] tx_ra;
    reg [7:0]  tx_q;
    always @(posedge clk) tx_q <= tx_rom[tx_ra];
    // cursor
    reg [31:0] tx_txt, tx_ptr;
    reg        tx_xm;                 // 1: replaced text in external memory (byte address tx_ptr)
    reg [7:0]  tx_c;
    reg [15:0] tx_ret;
    // D_TextLen
    reg [31:0] tl_n;
    // font drawer
    reg [31:0] hu_ba [0:62];          // byte address of stcfn033..stcfn095, 0 = missing
    reg        hu_init = 1'b0;
    reg [5:0]  hu_k;
    reg [31:0] hu_txt, hu_arg;
    reg signed [15:0] hu_x, hu_y;
    reg [15:0] hu_ret;
    reg [6:0]  hu_n;                  // characters taken
    reg        hu_nest;               // inside the %s argument
    reg [31:0] hu_sptr; reg hu_sxm;   // outer cursor while inside %s
    reg [7:0]  hu_ch;
    wire [7:0] hu_uc = (tx_c >= 8'd97 && tx_c <= 8'd122) ? tx_c - 8'd32 : tx_c;   // small letters as capitals
    // lump name "STCFN" + 3 digits of hu_k + 33, as {chars 4..7, chars 0..3}, little-endian bytes
    wire [6:0]  hu_cn = hu_k + 7'd33;
    wire [7:0]  hu_d1 = 8'd48 + hu_cn % 7'd10, hu_d10 = 8'd48 + (hu_cn / 7'd10) % 7'd10, hu_d100 = 8'd48 + hu_cn / 7'd100;
    wire [63:0] hu_name = {hu_d1, hu_d10, hu_d100, 8'h4E, 32'h46435453};
