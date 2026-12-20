// fsm.vh -- coding conventions for the hand-written state machines (engine, renderer).  GPLv2.
//
// Every "function" of the game rules is a group of states of one big FSM (register `st`).
// There is no instruction memory: `st` is plain state, every state is written out by hand.
//
// External memory (XM, 32-bit words, word address):
//   `MRD(addr, NEXT)        read a word; in state NEXT the word is in `mrd`
//   `MWR(addr, data, NEXT)  write a word; continue in NEXT
//   `MWRB(baddr, byte, NEXT) write one byte (byte address)
//   The shared wait state S_MEMWAIT completes the access (1 cycle with a zero-wait memory).
//
// Calls (subroutines; recursion allowed):
//   `CALL(F, NEXT)    jump to function F; it returns to NEXT.
//   A function that calls nothing (leaf) returns with `RET_LEAF  (st <= call_ret; call_ret is
//   untouched while a leaf runs).  A function that calls others saves call_ret and up to 15 of
//   its own registers (arguments + locals) in ONE wide stack frame at entry and restores them at
//   exit; its registers can therefore only be changed by its own re-entry, which the frame undoes:
//     entry state:   `PUSHF({r1, r2, ...pad to 15 words...})   -- writes {call_ret, regs}
//     exit:          `POPF(S_F_RESTORE)   then in S_F_RESTORE: {r1, r2, ...} <= `FRAME; st <= `FRAME_RET;
//   Arguments go in the callee's own registers before the CALL; results in rv0/rv1.
//
// Multiplier: set mul_a, mul_b in one state; next state reads mul_p (64-bit signed product).
//   `FIXMUL = mul_p[47:16] (fixed-point product, rounded down).
// Divider: `DIVS(num64, den32, NEXT)  signed 64/32 division, result in div_q (64-bit, truncated
//   toward zero) and div_r.  FixedDiv(a,b) of chapter 02 is the function S_FIXEDDIV.

`define MRD(a, nxt)        begin m_req <= 1'b1; m_we <= 1'b0; m_addr <= (a); st_ret <= (nxt); st <= S_MEMWAIT; end
`define MWR(a, d, nxt)     begin m_req <= 1'b1; m_we <= 1'b1; m_be <= 4'hF; m_addr <= (a); m_wdata <= (d); st_ret <= (nxt); st <= S_MEMWAIT; end
`define MWRB(ba, d, nxt)   begin m_req <= 1'b1; m_we <= 1'b1; m_be <= (4'h1 << (ba[1:0])); m_addr <= ((ba) >> 2); m_wdata <= {4{d[7:0]}}; st_ret <= (nxt); st <= S_MEMWAIT; end
`define CALL(f, nxt)       begin call_ret <= (nxt); st <= (f); end
`define RET_LEAF           st <= call_ret
`define PUSHF(regs)        begin stk_we <= 1'b1; stk_waddr <= sp; stk_wdata <= {call_ret, regs}; sp <= sp + 1'b1; end
`define POPF(restore)      begin stk_raddr <= sp - 1'b1; sp <= sp - 1'b1; st_ret <= (restore); st <= S_POP; end
`define FRAME              frame_q[479:0]
`define FRAME_RET          frame_q[511:480]
`define FIXMUL             mul_p[47:16]
`define DIVS(n, d, nxt)    begin div_start <= 1'b1; div_n <= (n); div_d <= (d); st_ret <= (nxt); st <= S_DIVWAIT; end
