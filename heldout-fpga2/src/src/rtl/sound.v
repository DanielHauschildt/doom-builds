// sound.v -- sound effect mixer (spec ch 11 §6): plays the 8 channels' DS lumps and produces a
// stereo stream of signed 16-bit samples at AUD_RATE samples per second.  GPLv2.
//
// The engine does all bookkeeping that matters for the game (11 §3/§4).  It tells this unit:
//   - ev_tgl toggles once per started sound; ev_ch/ev_addr/ev_len/ev_rate are valid when it changes
//     (ev_addr = byte address of the first played sample, ev_len = number of played samples:
//      the first and last 16 of the lump's samples are left out by the engine, 11 §6.1);
//   - on[i]  = channel i holds a sound (chan_sfx != 0); when it drops, the channel stops at once;
//   - vol/sep = current volume (0..127) and direction (0..254) of each channel (updated by 11 §4).
// A channel also stops by itself when its last sample has been played.
//
// Samples are fetched from external memory as 32-bit words through the lowest-priority arbiter port
// into a per-channel ring buffer (2^RING_LG words = 4*2^RING_LG samples ahead), so long memory
// stalls of the other masters don't starve the output.  If a channel's ring is empty when a sample
// is due, that channel is silent for that sample and doesn't advance (it stalls).
//
// Output rate: one aud_valid strobe per AUD_RATE-th of a second, with the second = 35 * TIC_CYCLES
// clock cycles (the same time base as the game tic).  Pitch: every sound plays at its recorded rate
// (snd_pitchshift is off, 11 §3.1); a lump with rate r advances r/AUD_RATE samples per output sample
// (nearest sample, no smoothing; 11 §6.2 leaves resampling free).
// Loudness (11 §6.2): left = (254-d)*v/127, right = d*v/127; a sample s (byte - 128) adds s*left to the
// left sum (full scale 32768 corresponds to 128*256, i.e. left/256 of full scale ~ left/255);
// the sums of all channels are cut off at the 16-bit limits.
module sound #(
    parameter TIC_CYCLES = 1428571,
    parameter AUD_RATE   = 11025,
    parameter RING_LG    = 6
) (
    input  wire        clk,
    input  wire        rst,
    // from the engine
    input  wire        ev_tgl,
    input  wire [2:0]  ev_ch,
    input  wire [31:0] ev_addr,
    input  wire [31:0] ev_len,
    input  wire [15:0] ev_rate,
    input  wire [7:0]  on,
    input  wire [55:0] vol,          // 8 x 7 bits
    input  wire [63:0] sep,          // 8 x 8 bits
    // external memory (read only)
    output reg         m_req,
    output reg  [24:0] m_addr,
    input  wire        m_ack,
    input  wire [31:0] m_rdata,
    // audio out
    output reg  signed [15:0] aud_l,
    output reg  signed [15:0] aud_r,
    output reg         aud_valid
);
    localparam [31:0] CPS   = TIC_CYCLES * 35;                                   // clock cycles per second
    localparam [63:0] KSTEP = ((64'd1 << 32) + AUD_RATE - 1) / AUD_RATE;          // step = rate*KSTEP >> 16 (16.16)
    localparam RING = 1 << RING_LG;

    // ---- output sample clock ----
    reg [31:0] racc; reg tick;
    always @(posedge clk) begin
        tick <= 1'b0;
        if (rst) racc <= 0;
        else if (racc + AUD_RATE >= CPS) begin racc <= racc + AUD_RATE - CPS; tick <= 1'b1; end
        else racc <= racc + AUD_RATE;
    end

    // ---- sample ring buffers: one simple dual-port memory, 8 x RING words ----
    reg [31:0] ring [0:8*RING-1];
    reg        rw_we; reg [RING_LG+2:0] rw_a, rr_a; reg [31:0] rw_d, ring_q;
    always @(posedge clk) begin
        if (rw_we) ring[rw_a] <= rw_d;
        ring_q <= ring[rr_a];
    end

    // ---- channel state ----
    reg [7:0]  act, gen;
    reg [26:0] base [0:7];       // byte address of sample 0
    reg [23:0] len  [0:7];       // number of samples
    reg [23:0] pi   [0:7];       // play position, integer part (sample index)
    reg [15:0] pf   [0:7];       //                fraction
    reg [18:0] step [0:7];       // 16.16 samples per output sample
    reg [24:0] fw   [0:7];       // next word address to fetch
    reg [24:0] endw [0:7];       // word address after the last word

    // pending start event
    reg        ev_seen, sp_v; reg [2:0] sp_ch; reg [26:0] sp_addr; reg [23:0] sp_len; reg [15:0] sp_rate;
    wire [34:0] sp_stepw = sp_rate * KSTEP[18:0];
    wire [26:0] sp_last  = sp_addr + sp_len - 27'd1;

    // fetch unit
    reg        f_busy, f_gen; reg [2:0] f_ch, rr;
    wire [26:0] f_cur = base[rr] + {3'd0, pi[rr]};
    wire [24:0] f_fill = fw[rr] - f_cur[26:2];

    // mixer
    localparam M_IDLE = 0, M_A = 1, M_B = 2, M_C = 3, M_OUT = 4;
    reg [2:0]  mst, mc;
    reg [1:0]  bsel;
    reg [7:0]  gl, gr;
    reg signed [23:0] accl, accr;
    wire [26:0] m_cur = base[mc] + {3'd0, pi[mc]};
    wire [6:0]  m_vol = vol[mc*7 +: 7];
    wire [7:0]  m_sep = (sep[mc*8 +: 8] > 8'd254) ? 8'd254 : sep[mc*8 +: 8];
    wire [14:0] m_pl  = (8'd254 - m_sep) * m_vol;
    wire [14:0] m_pr  = m_sep * m_vol;
    wire [30:0] m_ql  = m_pl * 16'd33027;              // x/127 = x*33027 >> 22 for x <= 254*127
    wire [30:0] m_qr  = m_pr * 16'd33027;
    wire [7:0]  m_byte = ring_q[bsel*8 +: 8];
    wire signed [8:0]  m_s  = $signed({1'b0, m_byte}) - 9'sd128;
    wire signed [17:0] m_cl = m_s * $signed({1'b0, gl});
    wire signed [17:0] m_cr = m_s * $signed({1'b0, gr});
    wire [39:0] m_np = {pi[mc], pf[mc]} + {21'd0, step[mc]};

    integer i;
`ifndef SYNTHESIS
    reg [31:0] dbg_under, dbg_samples, dbg_starts, dbg_clip;
    reg dbg_trace = 1'b0;
    initial dbg_trace = $test$plusargs("snddbg");
`endif
    always @(posedge clk) begin
        rw_we <= 1'b0; aud_valid <= 1'b0;
        if (rst) begin
            act <= 0; gen <= 0; ev_seen <= ev_tgl; sp_v <= 1'b0; f_busy <= 1'b0; m_req <= 1'b0; rr <= 0;
            mst <= M_IDLE; aud_l <= 0; aud_r <= 0;
`ifndef SYNTHESIS
            dbg_under <= 0; dbg_samples <= 0; dbg_starts <= 0; dbg_clip <= 0;
`endif
        end else begin
            // -- fetch: one channel checked per cycle, round robin; one word in flight --
            if (!f_busy) begin
                if (act[rr] && fw[rr] < endw[rr] && f_fill < RING) begin
                    m_req <= 1'b1; m_addr <= fw[rr]; f_ch <= rr; f_gen <= gen[rr]; f_busy <= 1'b1;
                end
                rr <= rr + 3'd1;
            end else if (m_ack) begin
                m_req <= 1'b0; f_busy <= 1'b0;
                if (gen[f_ch] == f_gen) begin
                    rw_we <= 1'b1; rw_a <= {f_ch, fw[f_ch][RING_LG-1:0]}; rw_d <= m_rdata;
                    fw[f_ch] <= fw[f_ch] + 25'd1;
                end
            end

            // -- mixer pass: once per output sample --
            case (mst)
                M_IDLE: if (tick) begin mc <= 0; accl <= 0; accr <= 0; mst <= M_A; end
                M_A: begin
                    if (act[mc] && m_cur[26:2] < fw[mc]) begin
                        rr_a <= {mc, m_cur[RING_LG+1:2]}; bsel <= m_cur[1:0];
                        gl <= m_ql[29:22]; gr <= m_qr[29:22];
                        mst <= M_B;
                    end else begin
`ifndef SYNTHESIS
                        if (act[mc]) dbg_under <= dbg_under + 1;
`endif
                        if (mc == 3'd7) mst <= M_OUT; else mc <= mc + 3'd1;
                    end
                end
                M_B: mst <= M_C;                                   // ring read
                M_C: begin
                    accl <= accl + m_cl; accr <= accr + m_cr;
                    pi[mc] <= m_np[39:16]; pf[mc] <= m_np[15:0];
                    if (m_np[39:16] >= len[mc]) act[mc] <= 1'b0;  // played to its end
                    if (mc == 3'd7) mst <= M_OUT; else begin mc <= mc + 3'd1; mst <= M_A; end
                end
                M_OUT: begin
                    aud_l <= (accl > 24'sd32767) ? 16'sd32767 : (accl < -24'sd32768) ? -16'sd32768 : accl[15:0];
                    aud_r <= (accr > 24'sd32767) ? 16'sd32767 : (accr < -24'sd32768) ? -16'sd32768 : accr[15:0];
                    aud_valid <= 1'b1; mst <= M_IDLE;
`ifndef SYNTHESIS
                    dbg_samples <= dbg_samples + 1;
                    if (accl > 24'sd32767 || accl < -24'sd32768 || accr > 24'sd32767 || accr < -24'sd32768) dbg_clip <= dbg_clip + 1;
`endif
                end
                default: mst <= M_IDLE;
            endcase

            // -- start events: latched at once, applied between mixer passes --
            if (ev_tgl != ev_seen) begin
                ev_seen <= ev_tgl; sp_v <= 1'b1; sp_ch <= ev_ch; sp_addr <= ev_addr[26:0];
                sp_len <= (ev_len[31:24] != 0) ? 24'hFFFFFF : ev_len[23:0]; sp_rate <= ev_rate;
            end else if (sp_v && mst == M_IDLE && !tick) begin
                sp_v <= 1'b0;
                if (sp_len != 0) begin
                    base[sp_ch] <= sp_addr; len[sp_ch] <= sp_len; pi[sp_ch] <= 0; pf[sp_ch] <= 0;
                    step[sp_ch] <= sp_stepw[34:16];
                    fw[sp_ch] <= sp_addr[26:2]; endw[sp_ch] <= sp_last[26:2] + 25'd1;
                    gen[sp_ch] <= ~gen[sp_ch]; act[sp_ch] <= 1'b1;
`ifndef SYNTHESIS
                    dbg_starts <= dbg_starts + 1;
                    if (dbg_trace) $display("sound start: sample %0d ch %0d addr %0d len %0d rate %0d vol %0d sep %0d", dbg_samples, sp_ch, sp_addr, sp_len, sp_rate, vol[sp_ch*7 +: 7], sep[sp_ch*8 +: 8]);
`endif
                end
            end

            // -- a channel whose sound the engine stopped goes silent at once --
            for (i = 0; i < 8; i = i + 1) if (!on[i]) act[i] <= 1'b0;
        end
    end
`ifndef SYNTHESIS
    final $fwrite(32'h80000002, "sound: %0d samples, %0d starts, %0d channel-samples starved, %0d clipped\n", dbg_samples, dbg_starts, dbg_under, dbg_clip);
`endif
endmodule
