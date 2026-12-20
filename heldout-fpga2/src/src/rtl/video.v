`ifndef MEMPATH
`define MEMPATH "gen/"
`endif
// video.v -- scan-out of the display buffer: 320x200 active, palette (from PLAYPAL, loaded by
// the engine), gamma curve (gamma.json), lowest two bits of each color cleared (ch 09 §1.3).
// Timing: 400 x 225 clocks per frame, one pixel per clock (a real board would use a pixel clock
// and line doubling to 640x400 / 640x480).  GPLv2.
module video (
    input  wire        clk,
    input  wire        pal_we,          // palette write: index, RGB
    input  wire [7:0]  pal_idx,
    input  wire [23:0] pal_rgb,
    input  wire [2:0]  gamma,
    output wire [15:0] fb_addr,
    input  wire [7:0]  fb_data,
    output reg         hs, vs, de,
    output reg  [7:0]  r, g, b
);
    reg [8:0] hc = 0, vc = 0;
    reg [23:0] pal [0:255];
    reg [7:0]  gam [0:1279];
    initial $readmemh({`MEMPATH, "gamma.memh"}, gam);
    always @(posedge clk) if (pal_we) pal[pal_idx] <= pal_rgb;
    assign fb_addr = vc[7:0] * 16'd320 + hc;
    reg de1, hs1, vs1;
    reg [23:0] c2;
    reg de2, hs2, vs2;
    always @(posedge clk) begin
        hc <= (hc == 9'd399) ? 9'd0 : hc + 1'b1;
        if (hc == 9'd399) vc <= (vc == 9'd224) ? 9'd0 : vc + 1'b1;
        de1 <= (hc < 9'd320) && (vc < 9'd200);
        hs1 <= (hc >= 9'd340) && (hc < 9'd380);
        vs1 <= (vc >= 9'd210) && (vc < 9'd213);
        // stage 2: palette lookup of the byte read in stage 1
        c2 <= pal[fb_data]; de2 <= de1; hs2 <= hs1; vs2 <= vs1;
        // stage 3: gamma
        r <= gam[{gamma, 8'd0} + c2[23:16]] & 8'hFC;
        g <= gam[{gamma, 8'd0} + c2[15:8]]  & 8'hFC;
        b <= gam[{gamma, 8'd0} + c2[7:0]]   & 8'hFC;
        de <= de2; hs <= hs2; vs <= vs2;
    end
endmodule
