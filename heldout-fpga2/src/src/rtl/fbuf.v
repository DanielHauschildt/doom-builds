// fbuf.v -- the screen (320x200 bytes, never cleared) and the display copy shown by the video.
// Port A: drawing (read/write, 1-cycle read latency).  Copy engine: screen -> display buffer.
// Screen melt (10 §7): every normal copy also keeps the picture in `old` and clears the menu mask;
// a melt copy (copy_melt) composes the display from the screen (new picture), `old` and the band
// offsets: band x/2 with offset f shows new rows 0..f-1, below them old rows moved down by f; pixels
// marked in the menu mask (written while ml_mask_en) always come from the new picture.  GPLv2.
module fbuf (
    input  wire        clk,
    input  wire        a_we,
    input  wire [15:0] a_addr,
    input  wire [7:0]  a_wdata,
    output reg  [7:0]  a_rdata,
    input  wire        copy_start,      // copy the whole screen to the display buffer
    input  wire        copy_melt,       // ... or compose the melt (sampled with copy_start)
    output reg         copy_busy,
    input  wire        ml_mask_en,      // port A writes mark the menu mask
    input  wire        ml_we,           // band offset write
    input  wire [7:0]  ml_idx,
    input  wire signed [8:0] ml_val,
    input  wire [15:0] v_addr,          // video read port of the display buffer
    output reg  [7:0]  v_rdata
);
    reg [7:0] scr  [0:63999];
    reg [7:0] disp [0:63999];
    reg [7:0] old  [0:63999];
    reg       mask [0:63999];
    reg signed [8:0] moff [0:159];
    reg [15:0] ci, cwa;
    reg [8:0]  cx;
    reg [7:0]  cy;
    reg        cmelt;
    reg [7:0]  cdat, odat;
    reg        cvalid, csel, mq;
    integer k;
    initial begin
        for (k = 0; k < 64000; k = k + 1) begin scr[k] = 8'd0; disp[k] = 8'd0; old[k] = 8'd0; mask[k] = 1'b0; end
        for (k = 0; k < 160; k = k + 1) moff[k] = 9'sd0;
        copy_busy = 1'b0; cvalid = 1'b0;
    end
    // port A (drawing); the copy engine uses port A's read side only when nobody draws
    always @(posedge clk) begin
        if (a_we) scr[a_addr] <= a_wdata;
        a_rdata <= scr[a_addr];
    end
    always @(posedge clk) if (ml_we) moff[ml_idx] <= ml_val;
    // offset of the current band, negative counts as 0
    wire signed [8:0] f_raw = moff[cx[8:1]];
    wire [7:0]  fe   = f_raw[8] ? 8'd0 : f_raw[7:0];
    wire        fsel = {1'b0, cy} < {1'b0, fe};
    wire [15:0] oaddr = ci - {fe, 8'd0} - {2'd0, fe, 6'd0};    // ci - fe*320 (row y - f)
    // copy engine: second read port of scr, write port of disp
    always @(posedge clk) begin
        cvalid <= 1'b0;
        if (copy_start && !copy_busy) begin copy_busy <= 1'b1; ci <= 16'd0; cx <= 9'd0; cy <= 8'd0; cmelt <= copy_melt; end
        else if (copy_busy) begin
            cdat <= scr[ci]; cwa <= ci; cvalid <= 1'b1; csel <= fsel;
            if (ci == 16'd63999) copy_busy <= 1'b0;
            ci <= ci + 1'b1;
            if (cx == 9'd319) begin cx <= 9'd0; cy <= cy + 1'b1; end else cx <= cx + 1'b1;
        end
        if (cvalid) disp[cwa] <= (!cmelt || csel || mq) ? cdat : odat;
        v_rdata <= disp[v_addr];
    end
    // old picture: written by normal copies, read by melt copies
    always @(posedge clk) begin
        odat <= old[oaddr];
        if (cvalid && !cmelt) old[cwa] <= cdat;
    end
    // menu mask: set by drawing during the first melt picture, cleared by normal copies
    always @(posedge clk) begin
        mq <= mask[ci];
        if (cvalid && !cmelt) mask[cwa] <= 1'b0;
        else if (a_we && ml_mask_en) mask[a_addr] <= 1'b1;
    end
endmodule
