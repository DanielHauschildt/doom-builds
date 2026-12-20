// patchdraw.v -- draws a picture (ch 03 §4.1) from external memory onto the screen at x,y
// (ch 09 §1.2 / ch 10 §0.2): corner at x - left offset, y - top offset; optional mirroring;
// transparent where no strip covers.  A picture not completely on the screen is a fatal error
// (err).  GPLv2.
module patchdraw (
    input  wire        clk,
    input  wire        rst,
    input  wire        start,
    input  wire [31:0] ba,            // byte address of the picture lump
    input  wire signed [15:0] x,
    input  wire signed [15:0] y,
    input  wire        flip,
    input  wire        clip,          // only write pixels inside [cx0,cx1) x [cy0,cy1) (status bar restore, 10 §1.2)
    input  wire signed [15:0] cx0, cx1, cy0, cy1,
    output reg         busy,
    output reg         err,
    // external memory (read only)
    output reg         m_req,
    output reg  [24:0] m_addr,
    input  wire        m_ack,
    input  wire [31:0] m_rdata,
    // screen write
    output reg         fb_we,
    output reg  [15:0] fb_addr,
    output reg  [7:0]  fb_wdata
);
    localparam S_IDLE=0, S_GB=1, S_GBW=2, S_H0=3, S_H1=4, S_CHK=5, S_COL=6, S_COL1=7, S_POST=8,
               S_POST1=9, S_PIX=10, S_PIX1=11, S_NEXTCOL=12;
    reg [3:0]  st, gb_ret;
    reg [31:0] gb_a;          // byte address to fetch
    reg [7:0]  gb;            // fetched byte
    reg [31:0] cw; reg [29:0] cwa; reg cv;
    reg [3:0]  hi;            // header byte index
    reg [63:0] hdr;
    reg signed [15:0] w, h, x0, y0;
    reg [15:0] c;             // column
    reg [31:0] p;             // post pointer
    reg [1:0]  k;             // byte index for 32-bit column offset
    reg [31:0] colofs;
    reg [7:0]  top, len, i;
    reg        clp;
    reg signed [15:0] kx0, kx1, ky0, ky1;
    wire signed [15:0] pix_y = y0 + $signed({8'd0, top}) + $signed({8'd0, i});
    wire signed [15:0] col_x = x0 + $signed(c);
    wire [7:0] cbyte = cw >> {gb_a[1:0], 3'b0};
    always @(posedge clk) begin
        fb_we <= 1'b0;
        if (rst) begin st <= S_IDLE; busy <= 1'b0; err <= 1'b0; m_req <= 1'b0; cv <= 1'b0; end
        else case (st)
        S_IDLE: if (start) begin
                busy <= 1'b1; err <= 1'b0; cv <= 1'b0; hi <= 0; gb_a <= ba; gb_ret <= S_H0; st <= S_GB;
                clp <= clip; kx0 <= cx0; kx1 <= cx1; ky0 <= cy0; ky1 <= cy1;
            end
        // ---- byte fetch with a one-word cache ----
        S_GB: if (cv && cwa == gb_a[31:2]) begin gb <= cbyte; st <= gb_ret; end
              else begin m_req <= 1'b1; m_addr <= gb_a[26:2]; st <= S_GBW; end
        S_GBW: if (m_ack) begin
                m_req <= 1'b0; cw <= m_rdata; cwa <= gb_a[31:2]; cv <= 1'b1;
                gb <= m_rdata >> {gb_a[1:0], 3'b0}; st <= gb_ret;
            end
        // ---- header: width, height, left offset, top offset ----
        S_H0: begin
                hdr <= {gb, hdr[63:8]};
                if (hi == 4'd7) st <= S_CHK;
                else begin hi <= hi + 1'b1; gb_a <= gb_a + 1'b1; gb_ret <= S_H0; st <= S_GB; end
            end
        S_CHK: begin
                w  <= hdr[15:0]; h <= hdr[31:16];
                x0 <= x - $signed(hdr[47:32]); y0 <= y - $signed(hdr[63:48]);
                st <= S_H1;
            end
        S_H1: begin
                if (x0 < 0 || x0 + w > 320 || y0 < 0 || y0 + h > 200) begin
                    err <= 1'b1; busy <= 1'b0; st <= S_IDLE;
                end else if (w <= 0) begin busy <= 1'b0; st <= S_IDLE; end
                else begin c <= 16'd0; k <= 2'd0; st <= S_COL; end
            end
        // ---- column offset (32-bit) of picture column c (mirrored: w-1-c) ----
        S_COL: if (clp && (col_x < kx0 || col_x >= kx1)) st <= S_NEXTCOL;
            else begin
                gb_a <= ba + 32'd8 + {(flip ? (w - 16'sd1 - $signed(c)) : $signed(c)), 2'b00} + k;
                gb_ret <= S_COL1; st <= S_GB;
            end
        S_COL1: begin
                colofs <= {gb, colofs[31:8]};
                if (k == 2'd3) begin p <= ba + {gb, colofs[31:8]}; st <= S_POST; end
                else begin k <= k + 1'b1; st <= S_COL; end
            end
        // ---- strips ----
        S_POST: begin gb_a <= p; gb_ret <= S_POST1; st <= S_GB; end
        S_POST1: begin
                if (gb == 8'hFF) st <= S_NEXTCOL;
                else begin top <= gb; gb_a <= p + 1; gb_ret <= S_PIX; st <= S_GB; i <= 8'd0; k <= 2'd0; end
            end
        S_PIX: begin   // gb = length (first time), then pixels
                if (k == 2'd0) begin len <= gb; k <= 2'd1;
                    if (gb == 8'd0) begin p <= p + 32'd4; st <= S_POST; end
                    else begin gb_a <= p + 32'd3; gb_ret <= S_PIX1; st <= S_GB; end
                end
            end
        S_PIX1: begin
                fb_we <= !clp || (pix_y >= ky0 && pix_y < ky1);
                fb_addr <= (y0 + top + i) * 16'd320 + x0 + c;
                fb_wdata <= gb;
                if (i + 1'b1 == len) begin p <= p + len + 32'd4; st <= S_POST; end
                else begin i <= i + 1'b1; gb_a <= gb_a + 1'b1; gb_ret <= S_PIX1; st <= S_GB; end
            end
        S_NEXTCOL: begin
                if (c + 1'b1 == w) begin busy <= 1'b0; st <= S_IDLE; end
                else begin c <= c + 1'b1; k <= 2'd0; st <= S_COL; end
            end
        default: st <= S_IDLE;
        endcase
    end
endmodule
