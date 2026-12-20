`ifndef MEMPATH
`define MEMPATH "gen/"
`endif
// render.v -- the 3D picture of chapter 09 as a hand-written state machine (no processor), translated
// statement by statement from ../model/r_main.c.  It reads its command block at RPARAM_BASE in external
// memory when `start` pulses, draws into the screen through the fb port and drops `busy` when done.
//   RP_CMD 0: R_RenderPlayerView(RP_PLAYER)     (ch09 §13 steps 2..6)
//   RP_CMD 1: R_DrawViewBorder                  (ch09 §14.1)
//   RP_CMD 2: R_VideoErase(RP_ARG0, RP_ARG1)    (10 §0.5)
//   RP_CMD 3: flat RP_ARG0 tiled over the screen (10 §6.1); RP_CMD 4: picture columns (10 §6.2)
//   RP_CMD 5, 6: automap line and fill (10 §3.5-3.7, r_am*.vh); these skip the view size check
// Before every command the view size is applied (R_ExecuteSetViewSize, ch09 §2) when RP_SETBLOCKS /
// RP_DETAIL differ from the current ones.  The border pattern (R_FillBackScreen) is kept in XM at
// RSCRATCH_BASE (byte array of 320x168).
//
// Structure: one state register `st`.  The C functions have no recursion, so every non-leaf function
// has its own return-state register (<fn>_ret); leaf helpers (FixedDiv, PointToAngle2, point_on_side,
// R32) return through call_ret, the byte fetcher through gb_ret.  Internal arrays are BRAMs with a
// synchronous read: a state writes `X_q <= X[index]`, the next state uses X_q.
// Files: r_regs.vh (registers, memories), r_st.vh (state numbers, generated), r_*_states.vh (case items).
// GPLv2.
module render (
    input  wire        clk,
    input  wire        rst,
    input  wire        start,
    output reg         busy,
    output reg  [7:0]  err,
    // external memory master
    output reg         m_req,
    output reg         m_we,
    output reg  [24:0] m_addr,
    output reg  [31:0] m_wdata,
    output reg  [3:0]  m_be,
    input  wire        m_ack,
    input  wire [31:0] m_rdata,
    // screen port (1-cycle read latency)
    output reg         fb_we,
    output reg  [15:0] fb_addr,
    output reg  [7:0]  fb_wdata,
    input  wire [7:0]  fb_rdata
);
`include "layout.vh"
`include "defs.vh"
`include "fsm.vh"
`include "r_st.vh"
`include "r_regs.vh"
`include "r_am.vh"

    always @(posedge clk) begin
        fb_we <= 1'b0; div_start <= 1'b0;
        if (rst) begin
            st <= S_IDLE; busy <= 1'b0; err <= 8'd0; m_req <= 1'b0; m_we <= 1'b0;
            framecount <= 0; fuzzpos <= 0; size_valid <= 1'b0; cm_valid <= 1'b0; inited <= 1'b0;
            bg_key <= 32'hFFFFFFFF; names_found <= 1'b0;
        end else case (st)
            // ---- common machinery ----
            S_IDLE: if (start) begin busy <= 1'b1; err <= 8'd0; rp_i <= 0; st <= S_CMD; end
            S_MEMWAIT: if (m_ack) begin m_req <= 1'b0; m_we <= 1'b0; mrd <= m_rdata; st <= st_ret; end
            S_DIVWAIT: st <= S_DIVWAIT2;
            S_DIVWAIT2: if (!div_busy) st <= st_ret;
            S_DONE: begin busy <= 1'b0; st <= S_IDLE; end
            S_FATAL: begin
`ifdef SIM
                $display("render fatal %h: dc_x %0d yl %0d yh %0d dc_ret %0d vh %0d vw %0d", err, dc_x, $signed(dc_yl), $signed(dc_yh), dc_ret, viewheight, viewwidth);
`endif
                busy <= 1'b0; st <= S_IDLE;
            end      // err holds the code until the next command
`include "r_core_states.vh"
`include "r_view_states.vh"
`include "r_bsp_states.vh"
`include "r_wall_states.vh"
`include "r_plane_states.vh"
`include "r_sprite_states.vh"
`include "r_draw_states.vh"
`include "r_am_states.vh"
            default: begin err <= 8'hEE; st <= S_FATAL; end
        endcase
    end
endmodule
