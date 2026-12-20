`ifndef MEMPATH
`define MEMPATH "gen/"
`endif
// engine.v -- the game engine: one large hand-written state machine (no processor, no
// instruction memory).  It boots from the game file in external memory, runs the tics and
// sequences the drawing units.  Area files e_*.vh add registers and states.  GPLv2.
module engine #(
    parameter TIC_CYCLES = 1428571            // 50 MHz / 35
) (
    input  wire        clk,
    input  wire        rst,
    // external memory master
    output reg         m_req,
    output reg         m_we,
    output reg  [24:0] m_addr,
    output reg  [31:0] m_wdata,
    output reg  [3:0]  m_be,
    input  wire        m_ack,
    input  wire [31:0] m_rdata,
    // picture drawing unit
    output reg         pd_start,
    output reg  [31:0] pd_ba,
    output reg  signed [15:0] pd_x,
    output reg  signed [15:0] pd_y,
    output reg         pd_flip,
    output reg         pd_clip,         // restore a rectangle from the empty status bar (10 §1.2)
    output reg  signed [15:0] pd_cx0, pd_cx1, pd_cy0, pd_cy1,
    input  wire        pd_busy,
    input  wire        pd_err,
    // screen copy to display + palette
    output reg         copy_start,
    output reg         copy_melt,       // copy engine: compose the melt (10 §7) instead of copying
    output reg         ml_mask_en,      // screen writes also mark the menu mask (melt)
    output reg         ml_we,           // band offset write (melt)
    output reg  [7:0]  ml_idx,
    output reg  signed [8:0] ml_val,
    input  wire        copy_busy,
    output reg         pal_we,
    output reg  [7:0]  pal_idx,
    output reg  [23:0] pal_rgb,
    output reg  [2:0]  gamma,
    // keyboard events
    input  wire        kb_valid,
    input  wire [7:0]  kb_code,
    input  wire        kb_down,
    // sound output (ch 11 §6, rtl/sound.v; set in e_snd.vh)
    output wire        snd_tgl,         // toggles once per started sound
    output wire [2:0]  snd_ch,
    output wire [31:0] snd_addr,
    output wire [31:0] snd_len,
    output wire [15:0] snd_rate,
    output wire [7:0]  snd_on,
    output wire [55:0] snd_vol,
    output wire [63:0] snd_sep,
    // status
    // renderer
    output reg         r_start,
    input  wire        r_busy,
    // status / debug (read by the test harness; no influence on the circuit)
    output reg  [7:0]  err_code,
    output reg  [31:0] dbg_gametic,      // increments after every completed tic
    output reg  [31:0] dbg_leveltime,
    output reg  [7:0]  dbg_prnd,
    output reg  [7:0]  dbg_gamestate,
    output reg  [31:0] dbg_numsectors
);
`include "layout.vh"
`include "defs.vh"
`include "fsm.vh"

    // ---------------- common machinery ----------------
    localparam SW = 16;
    reg [SW-1:0] st, st_ret, call_ret;
    reg [31:0]   mrd;                         // last word read
    reg [31:0]   rv0, rv1;                    // function results
    // call stack: 512-bit frames
    reg [511:0]  stk [0:127];
    reg [6:0]    sp, stk_waddr, stk_raddr;
    reg          stk_we;
    reg [511:0]  stk_wdata, frame_q;
    always @(posedge clk) begin
        if (stk_we) stk[stk_waddr] <= stk_wdata;
    end
    // shared multiplier
    reg  signed [31:0] mul_a, mul_b;
    wire signed [63:0] mul_p = mul_a * mul_b;
    // shared divider
    reg         div_start;
    reg  signed [63:0] div_n;
    reg  signed [31:0] div_d;
    wire        div_busy;
    wire signed [63:0] div_q;
    wire signed [31:0] div_r;
    reg         div_go;
    sdiv u_div (.clk(clk), .start(div_start), .n(div_n), .d(div_d), .busy(div_busy), .q(div_q), .r(div_r));

    // common states
    localparam S_RESET   = 0;
    localparam S_MEMWAIT = 1;
    localparam S_POP     = 2;
    localparam S_POP2    = 3;
    localparam S_DIVWAIT = 4;
    localparam S_DIVWAIT2= 5;
    localparam S_HALT    = 6;

    // ---------------- areas ----------------
`include "e_core.vh"
`include "e_iface.vh"
`include "e_boot.vh"
    // area files (state number ranges):  core/boot 0..999, world 1000..4999, sectors 5000..7999,
    // actors 8000..11999, flow 12000..15999 (16-bit state register)
`include "e_world.vh"
`include "e_sectors.vh"
`include "e_actors.vh"
`include "e_flow.vh"
`include "e_sbar.vh"
`include "e_text.vh"
`include "e_wi.vh"
`include "e_menu.vh"
`include "e_melt.vh"
`include "e_boot2.vh"
`include "e_am.vh"
`include "e_snd.vh"

    always @(posedge clk) begin
        dbg_prnd <= prndindex; stk_we <= 1'b0; div_start <= 1'b0; pd_start <= 1'b0; r_start <= 1'b0; stt_we <= 1'b0; mi_we <= 1'b0; copy_start <= 1'b0; pal_we <= 1'b0; ml_we <= 1'b0;
        if (rst) begin
            st <= S_RESET; m_req <= 1'b0; sp <= 0; err_code <= 0; gamma <= 0; dbg_gametic <= 0; copy_melt <= 1'b0; ml_mask_en <= 1'b0; pd_clip <= 1'b0;
        end else case (st)
            S_RESET:   st <= S_BOOT;
            S_MEMWAIT: if (m_ack) begin m_req <= 1'b0; mrd <= m_rdata; st <= st_ret; end
            S_POP:     begin frame_q <= stk[stk_raddr]; st <= S_POP2; end
            S_POP2:    st <= st_ret;
            S_DIVWAIT: st <= S_DIVWAIT2;                  // divider starts
            S_DIVWAIT2: if (!div_busy) st <= st_ret;
            S_HALT:    st <= S_HALT;
`include "e_core_states.vh"
`include "e_boot_states.vh"
`include "e_world_states.vh"
`include "e_sectors_states.vh"
`include "e_actors_states.vh"
`include "e_flow_states.vh"
`include "e_sbar_states.vh"
`include "e_text_states.vh"
`include "e_wi_states.vh"
`include "e_menu_states.vh"
`include "e_melt_states.vh"
`include "e_boot2_states.vh"
`include "e_am_states.vh"
            default: begin err_code <= 8'hEE; st <= S_HALT; end
        endcase
    end
`ifndef SYNTHESIS
    // simulation-only trace of selected function entries (+dbg)
    reg dbg_on = 1'b0;
    initial dbg_on = $test$plusargs("dbg");
    always @(posedge clk) if (dbg_on) begin
        if (st == S_P_USELINES) $display("UseLines tic %0d pl %0d", dbg_gametic, P_UseLines_player);
        if (st == S_P_USESPECIALLINE) $display("UseSpecialLine tic %0d line %0d thing %0d", dbg_gametic, (P_UseSpecialLine_line - LINES_BASE) / 32, P_UseSpecialLine_thing);
        if (st == WB_PU+4) $display("UseTrav line %x", w_us_li);
        if (st == WB_PU+5) $display("UseTrav openrange %x opentop %x openbottom %x", openrange, opentop, openbottom);
        if (st == S_EV_VERTICALDOOR) $display("EV_VerticalDoor tic %0d line %0d", dbg_gametic, (EV_VerticalDoor_line - LINES_BASE) / 32);
    end
`endif
endmodule
