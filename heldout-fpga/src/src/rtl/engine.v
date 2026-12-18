// ===========================================================================
// engine: the whole game as one hard-wired state machine (no processor).
// Each rule of the spec is a fixed sequence of states; subroutine-like rules are
// entered through a hardware return stack of state numbers (cstk) and keep their
// C-style local variables in their own registers, saving them on the data stack (dstk)
// only where a rule can be re-entered (recursion through actions/damage).
// ===========================================================================
`default_nettype none
module engine (
  input  wire        clk,
  input  wire        rst,
  // external memory (through memctl): byte address, unaligned 32-bit read data one state later
  output reg  [26:0] ma,
  output reg         mwe,
  output reg  [1:0]  msz,      // 0 byte, 1 halfword, 2 word
  output reg  [31:0] mwd,
  input  wire [31:0] mrd,
  input  wire        mem_wait, // 1: hold the state machine (slow memory); 0 in simulation
  // framebuffer (internal 320x200 bytes)
  output reg  [15:0] fb_addr,
  output reg         fb_we,
  output reg  [7:0]  fb_wd,
  input  wire [7:0]  fb_rd,    // data at fb_addr, valid one state after fb_addr was set
  // palette RAM of the video unit: engine writes final RGB (after gamma)
  output reg         pal_we,
  output reg  [7:0]  pal_idx,
  output reg  [23:0] pal_rgb,
  // video scanout control
  output reg         vid_start,
  input  wire        vid_busy,
  // sound output (s11): mixed sample stream
  output reg  [15:0] snd_l,
  output reg  [15:0] snd_r,
  output reg         snd_strobe,
  // input
  input  wire        key_strobe,
  input  wire [8:0]  key_event,   // bit 8 = down, 7:0 = key code
  input  wire        tic_pulse,   // 35 Hz real-time tick
  // configuration pins (instead of a command line)
  input  wire [2:0]  cfg_playdemo, // 0: title loop; 1..4: -playdemo DEMOn
  input  wire        cfg_timedemo, // run as fast as possible, one tic per picture
  input  wire        cfg_nodraw,   // no pictures (only with timedemo/playdemo)
  input  wire        cfg_warp,     // start a new game at once with cfg_skill/episode/map
  input  wire [2:0]  cfg_skill,
  input  wire [2:0]  cfg_episode,
  input  wire [5:0]  cfg_map,
  // status
  output reg  [7:0]  fatal_code,
  output wire        halted,
  output reg  [31:0] dbg_gametic
);
`include "defs.vh"
`include "exports.vh"
`include "ids.vh"

  reg  [15:0] st;
  assign halted = (st == S_HALT);

  // ------------------------------------------------ call / data stacks
  reg  [15:0] cstk [0:255];
  reg  [7:0]  csp;
  reg  [31:0] dstk [0:1023];
  reg  [9:0]  dsp;
  // ------------------------------------------------ arguments / results
  reg  [31:0] a0, a1, a2, a3, a4, a5, a6, a7, r0, r1;
  // ------------------------------------------------ shared multipliers (combinational)
  reg  [31:0] mul_a, mul_b, mul2_a, mul2_b;
  wire [63:0] mul_p  = $signed(mul_a) * $signed(mul_b);
  wire [63:0] mul2_p = $signed(mul2_a) * $signed(mul2_b);
  wire [31:0] fmul   = mul_p[47:16];    // FixedMul(mul_a, mul_b), rounded down
  wire [31:0] fmul2  = mul2_p[47:16];
  // ------------------------------------------------ random table (chapter 02 9)
  reg  [7:0]  rndtable [0:255];
  initial $readmemh("random.hex", rndtable);
  reg  [7:0]  prndindex, rndindex;
  // ------------------------------------------------ shared sequential divider
  reg         div_start, div_signed;
  reg  [63:0] div_n;
  reg  [31:0] div_d;
  wire [63:0] div_q;
  wire [31:0] div_r;
  wire        div_busy;
  divider u_div (.clk(clk), .start(div_start), .sgn(div_signed), .n(div_n), .d(div_d),
                 .q(div_q), .r(div_r), .busy(div_busy));
  // ------------------------------------------------ key event FIFO
  reg  [8:0]  kq [0:15];
  reg  [3:0]  kq_head, kq_tail;
  wire        kq_empty = (kq_head == kq_tail);
  reg         kq_pop;
  always @(posedge clk) begin
    if (rst) kq_tail <= 0;
    else if (key_strobe && (kq_tail + 4'd1 != kq_head)) begin kq[kq_tail] <= key_event; kq_tail <= kq_tail + 4'd1; end
  end
  reg  [31:0] tic_count;   // 35 Hz time steps since start
  always @(posedge clk) if (rst) tic_count <= 0; else if (tic_pulse) tic_count <= tic_count + 1;

  // ------------------------------------------------ subsystem declarations
`include "core_decl.vh"
`include "p05_decl.vh"
`include "p06_decl.vh"
`include "p07_decl.vh"
`include "p08_decl.vh"
`include "r09_decl.vh"
`include "u10_decl.vh"
`include "s11_decl.vh"

  always @(posedge clk) begin
    mwe <= 1'b0;
    fb_we <= 1'b0;
    pal_we <= 1'b0;
    vid_start <= 1'b0;
    div_start <= 1'b0;
    kq_pop <= 1'b0;
    snd_strobe <= 1'b0;
    if (kq_pop) kq_head <= kq_head + 4'd1;
    if (rst) begin
      st <= C_BOOT;
      csp <= 0; dsp <= 0;
      kq_head <= 0;
      fatal_code <= 0;
      prndindex <= 0; rndindex <= 0;
      ma <= 0; msz <= 2'd2; mwd <= 0;
      dbg_gametic <= 0;
`include "core_reset.vh"
    end else if (!mem_wait) begin
      case (st)
`include "core_fsm.vh"
`include "p05_fsm.vh"
`include "p06_fsm.vh"
`include "p07_fsm.vh"
`include "p08_fsm.vh"
`include "r09_fsm.vh"
`include "u10_fsm.vh"
`include "s11_fsm.vh"
        default: begin
`ifndef SYNTHESIS
          $display("ENGINE: undefined state %h (return stack top %h)", st, cstk[csp-8'd1]);
`endif
          fatal_code <= 8'hEE; st <= S_HALT;
        end
      endcase
    end
  end
endmodule

// ---------------------------------------------------------------------------
// sequential divider: q = n / d cut toward zero, r = n - q*d (sign of n). 64 steps.
// sgn=0: unsigned. d = 0 gives q = all ones (callers check before).
module divider (input wire clk, input wire start, input wire sgn, input wire [63:0] n, input wire [31:0] d,
                output reg [63:0] q, output reg [31:0] r, output wire busy);
  reg [6:0]  cnt;
  reg [63:0] nn;
  reg [32:0] rem;
  reg [31:0] dd;
  reg        negq, negr;
  assign busy = (cnt != 0);
  wire [32:0] trial = {rem[31:0], nn[63]} - {1'b0, dd};
  always @(posedge clk) begin
    if (start) begin
      negq <= sgn & (n[63] ^ d[31]);
      negr <= sgn & n[63];
      nn   <= (sgn & n[63]) ? -n : n;
      dd   <= (sgn & d[31]) ? -d : d;
      rem  <= 0;
      cnt  <= 7'd64;
    end else if (cnt != 0) begin
      if (!trial[32]) begin rem <= trial; nn <= {nn[62:0], 1'b1}; end
      else begin rem <= {rem[31:0], nn[63]}; nn <= {nn[62:0], 1'b0}; end
      cnt <= cnt - 7'd1;
      if (cnt == 7'd1) begin
        q <= negq ? -( !trial[32] ? {nn[62:0],1'b1} : {nn[62:0],1'b0} ) : ( !trial[32] ? {nn[62:0],1'b1} : {nn[62:0],1'b0} );
        r <= negr ? -(!trial[32] ? trial[31:0] : {rem[30:0], nn[63]}) : (!trial[32] ? trial[31:0] : {rem[30:0], nn[63]});
      end
    end
  end
endmodule
`default_nettype wire
