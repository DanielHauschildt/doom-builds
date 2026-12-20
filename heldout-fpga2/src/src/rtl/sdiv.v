// sdiv.v -- sequential signed division, 64-bit numerator / 32-bit denominator.
// Quotient truncated toward zero (64 bits), remainder has the sign of the numerator.
// One quotient bit per clock (restoring), 65 cycles.  Division by zero gives q = 0.  GPLv2.
module sdiv (
    input  wire        clk,
    input  wire        start,
    input  wire signed [63:0] n,
    input  wire signed [31:0] d,
    output reg         busy,
    output reg  signed [63:0] q,
    output reg  signed [31:0] r
);
    reg [63:0] qq;          // quotient bits / shifted numerator
    reg [32:0] rem;         // partial remainder
    reg [31:0] dd;          // |d|
    reg        sq, sr;      // result signs
    reg [6:0]  cnt;
    wire [32:0] trial = {rem[31:0], qq[63]} - {1'b0, dd};
    initial busy = 1'b0;
    always @(posedge clk) begin
        if (start) begin
            qq   <= n[63] ? -n : n;
            dd   <= d[31] ? -d : d;
            sq   <= n[63] ^ d[31];
            sr   <= n[63];
            rem  <= 33'd0;
            cnt  <= 7'd64;
            busy <= 1'b1;
        end else if (busy) begin
            if (cnt != 0) begin
                if (!trial[32]) begin rem <= trial; qq <= {qq[62:0], 1'b1}; end
                else            begin rem <= {rem[31:0], qq[63]}; qq <= {qq[62:0], 1'b0}; end
                cnt <= cnt - 1'b1;
            end else begin
                q    <= sq ? -qq : qq;
                r    <= sr ? -rem[31:0] : rem[31:0];
                busy <= 1'b0;
            end
        end
    end
endmodule
