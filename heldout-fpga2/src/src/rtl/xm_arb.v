// xm_arb.v -- external memory arbiter, fixed priority (master 0 highest).  A request is held by
// its master until acknowledged; a granted master keeps the grant until its ack.  GPLv2.
module xm_arb #(parameter N = 4) (
    input  wire            clk,
    input  wire            rst,
    input  wire [N-1:0]    req,
    input  wire [N-1:0]    we,
    input  wire [N*25-1:0] addr,
    input  wire [N*32-1:0] wdata,
    input  wire [N*4-1:0]  be,
    output wire [N-1:0]    ack,
    // to memory
    output wire            x_req,
    output wire            x_we,
    output wire [24:0]     x_addr,
    output wire [31:0]     x_wdata,
    output wire [3:0]      x_be,
    input  wire            x_ack
);
    reg [7:0] lockid; reg locked;
    reg [7:0] g;
    integer i;
    always @* begin
        g = 8'hFF;
        if (locked) g = lockid;
        else for (i = N - 1; i >= 0; i = i - 1) if (req[i]) g = i;
    end
    wire gv = (g != 8'hFF) && req[g];
    assign x_req   = gv;
    assign x_we    = gv ? we[g] : 1'b0;
    assign x_addr  = gv ? addr[g*25 +: 25] : 25'd0;
    assign x_wdata = gv ? wdata[g*32 +: 32] : 32'd0;
    assign x_be    = gv ? be[g*4 +: 4] : 4'd0;
    genvar k;
    generate for (k = 0; k < N; k = k + 1) begin : A
        assign ack[k] = x_ack && gv && (g == k);
    end endgenerate
    always @(posedge clk) begin
        if (rst) locked <= 1'b0;
        else if (gv && !x_ack) begin locked <= 1'b1; lockid <= g; end
        else locked <= 1'b0;
    end
endmodule
