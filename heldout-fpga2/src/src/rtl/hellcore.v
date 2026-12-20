// hellcore.v -- top level of the "Hellcore" engine for the Freedoom game files.
// No processor: state machines, arithmetic units and memories only.  GPLv2.
//
// External memory: 128 MB, 32-bit words.  The harness/board loads the game file (WAD) at
// address 0 before reset is released; everything else is work memory of the circuit.
module hellcore #(
    parameter TIC_CYCLES = 1428571,
    parameter AUD_RATE = 11025              // sound output samples per second (35 * TIC_CYCLES cycles)
) (
    input  wire        clk,
    input  wire        rst,
    // external memory
    output wire        xm_req,
    output wire        xm_we,
    output wire [24:0] xm_addr,
    output wire [31:0] xm_wdata,
    output wire [3:0]  xm_be,
    input  wire        xm_ack,
    input  wire [31:0] xm_rdata,
    // keyboard (scan codes of ch 01 §8.1)
    input  wire        kb_valid,
    input  wire [7:0]  kb_code,
    input  wire        kb_down,
    // video
    output wire        vid_hs,
    output wire        vid_vs,
    output wire        vid_de,
    output wire [7:0]  vid_r,
    output wire [7:0]  vid_g,
    output wire [7:0]  vid_b,
    // sound (ch 11 §6): one strobe per output sample
    output wire signed [15:0] aud_l,
    output wire signed [15:0] aud_r,
    output wire        aud_valid,
    // status
    output wire [7:0]  err_code,
    output wire [7:0]  r_err,
    output wire [31:0] dbg_gametic,
    output wire [31:0] dbg_leveltime,
    output wire [7:0]  dbg_prnd,
    output wire [7:0]  dbg_gamestate,
    output wire [31:0] dbg_numsectors
);
    // ---- engine ----
    wire        e_req, e_we, e_ack; wire [24:0] e_addr; wire [31:0] e_wdata; wire [3:0] e_be;
    wire        pd_start, pd_flip, pd_busy, pd_err; wire [31:0] pd_ba; wire signed [15:0] pd_x, pd_y;
    wire        pd_clip; wire signed [15:0] pd_cx0, pd_cx1, pd_cy0, pd_cy1;   // status bar restore rectangle
    wire        copy_start, copy_busy, pal_we; wire [7:0] pal_idx; wire [23:0] pal_rgb; wire [2:0] gamma;
    wire        copy_melt, ml_mask_en, ml_we; wire [7:0] ml_idx; wire signed [8:0] ml_val;   // screen melt
    engine #(.TIC_CYCLES(TIC_CYCLES)) u_engine (
        .clk(clk), .rst(rst),
        .m_req(e_req), .m_we(e_we), .m_addr(e_addr), .m_wdata(e_wdata), .m_be(e_be), .m_ack(e_ack), .m_rdata(xm_rdata),
        .pd_start(pd_start), .pd_ba(pd_ba), .pd_x(pd_x), .pd_y(pd_y), .pd_flip(pd_flip), .pd_clip(pd_clip), .pd_cx0(pd_cx0), .pd_cx1(pd_cx1), .pd_cy0(pd_cy0), .pd_cy1(pd_cy1), .pd_busy(pd_busy), .pd_err(pd_err),
        .copy_start(copy_start), .copy_busy(copy_busy), .copy_melt(copy_melt), .ml_mask_en(ml_mask_en), .ml_we(ml_we), .ml_idx(ml_idx), .ml_val(ml_val),
        .pal_we(pal_we), .pal_idx(pal_idx), .pal_rgb(pal_rgb), .gamma(gamma),
        .kb_valid(kb_valid), .kb_code(kb_code), .kb_down(kb_down),
        .snd_tgl(snd_tgl), .snd_ch(snd_ch), .snd_addr(snd_addr), .snd_len(snd_len), .snd_rate(snd_rate), .snd_on(snd_on), .snd_vol(snd_vol), .snd_sep(snd_sep),
        .r_start(r_start), .r_busy(r_busy),
        .err_code(err_code), .dbg_gametic(dbg_gametic), .dbg_leveltime(dbg_leveltime), .dbg_prnd(dbg_prnd),
        .dbg_gamestate(dbg_gamestate), .dbg_numsectors(dbg_numsectors));
    // ---- renderer ----
    wire r_start, r_busy; wire r_req, r_we, r_ack; wire [24:0] r_addr; wire [31:0] r_wdata; wire [3:0] r_be;
    wire r_fb_we; wire [15:0] r_fb_addr; wire [7:0] r_fb_wdata;
    render u_render (.clk(clk), .rst(rst), .start(r_start), .busy(r_busy), .err(r_err),
        .m_req(r_req), .m_we(r_we), .m_addr(r_addr), .m_wdata(r_wdata), .m_be(r_be), .m_ack(r_ack), .m_rdata(xm_rdata),
        .fb_we(r_fb_we), .fb_addr(r_fb_addr), .fb_wdata(r_fb_wdata), .fb_rdata(fb_rdata));
    // ---- picture drawing unit ----
    wire p_req, p_ack; wire [24:0] p_addr;
    wire p_fb_we; wire [15:0] p_fb_addr; wire [7:0] p_fb_wdata;
    patchdraw u_pd (.clk(clk), .rst(rst), .start(pd_start), .ba(pd_ba), .x(pd_x), .y(pd_y), .flip(pd_flip), .clip(pd_clip), .cx0(pd_cx0), .cx1(pd_cx1), .cy0(pd_cy0), .cy1(pd_cy1),
        .busy(pd_busy), .err(pd_err), .m_req(p_req), .m_addr(p_addr), .m_ack(p_ack), .m_rdata(xm_rdata),
        .fb_we(p_fb_we), .fb_addr(p_fb_addr), .fb_wdata(p_fb_wdata));
    // ---- sound effect mixer ----
    wire snd_tgl; wire [2:0] snd_ch; wire [31:0] snd_addr, snd_len; wire [15:0] snd_rate; wire [7:0] snd_on; wire [55:0] snd_vol; wire [63:0] snd_sep;
    wire s_req, s_ack; wire [24:0] s_addr;
    sound #(.TIC_CYCLES(TIC_CYCLES), .AUD_RATE(AUD_RATE)) u_snd (.clk(clk), .rst(rst),
        .ev_tgl(snd_tgl), .ev_ch(snd_ch), .ev_addr(snd_addr), .ev_len(snd_len), .ev_rate(snd_rate), .on(snd_on), .vol(snd_vol), .sep(snd_sep),
        .m_req(s_req), .m_addr(s_addr), .m_ack(s_ack), .m_rdata(xm_rdata), .aud_l(aud_l), .aud_r(aud_r), .aud_valid(aud_valid));
    // ---- memory arbiter: 0 = picture unit, 1 = renderer, 2 = engine, 3 = sound ----
    xm_arb #(.N(4)) u_arb (.clk(clk), .rst(rst),
        .req({s_req, e_req, r_req, p_req}), .we({1'b0, e_we, r_we, 1'b0}), .addr({s_addr, e_addr, r_addr, p_addr}), .wdata({32'd0, e_wdata, r_wdata, 32'd0}),
        .be({4'd0, e_be, r_be, 4'd0}), .ack({s_ack, e_ack, r_ack, p_ack}),
        .x_req(xm_req), .x_we(xm_we), .x_addr(xm_addr), .x_wdata(xm_wdata), .x_be(xm_be), .x_ack(xm_ack));
    // ---- screen and display ----
    wire [15:0] v_addr; wire [7:0] v_data; wire [7:0] fb_rdata;
    // screen port: the renderer while it is busy, otherwise the picture unit
    wire fb_we = r_busy ? r_fb_we : p_fb_we;
    wire [15:0] fb_addr = r_busy ? r_fb_addr : p_fb_addr;
    wire [7:0] fb_wdata = r_busy ? r_fb_wdata : p_fb_wdata;
    fbuf u_fb (.clk(clk), .a_we(fb_we), .a_addr(fb_addr), .a_wdata(fb_wdata), .a_rdata(fb_rdata),
        .copy_start(copy_start), .copy_busy(copy_busy), .copy_melt(copy_melt), .ml_mask_en(ml_mask_en), .ml_we(ml_we), .ml_idx(ml_idx), .ml_val(ml_val),
        .v_addr(v_addr), .v_rdata(v_data));
    video u_vid (.clk(clk), .pal_we(pal_we), .pal_idx(pal_idx), .pal_rgb(pal_rgb), .gamma(gamma),
        .fb_addr(v_addr), .fb_data(v_data), .hs(vid_hs), .vs(vid_vs), .de(vid_de), .r(vid_r), .g(vid_g), .b(vid_b));
endmodule
