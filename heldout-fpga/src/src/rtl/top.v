// ===========================================================================
// Top level: engine + memory controller + framebuffer + video scanout.
// External memory: 64-bit wide, word address; read data = words [w] and [w+1]
// (two interleaved 32-bit banks), so any unaligned 32-bit read takes one cycle.
// ===========================================================================
`default_nettype none
module freedoom_top (
  input  wire        clk,
  input  wire        rst,
  // external RAM
  output wire [24:0] ext_addr,     // 32-bit word address (byte address >> 2)
  input  wire [63:0] ext_rdata,    // {mem[ext_addr+1], mem[ext_addr]}
  output wire        ext_we,
  output wire [7:0]  ext_be,       // byte enables over the 8 bytes starting at word ext_addr
  output wire [63:0] ext_wdata,
  input  wire        ext_wait,
  // video stream: 320x200 pixels, row by row, after each finished picture
  output reg         vid_valid,
  output reg  [23:0] vid_rgb,
  output reg         vid_last,
  // sound
  output wire [15:0] snd_l,
  output wire [15:0] snd_r,
  output wire        snd_strobe,
  // keys and time
  input  wire        key_strobe,
  input  wire [8:0]  key_event,
  input  wire        tic_pulse,
  // configuration pins
  input  wire [2:0]  cfg_playdemo,
  input  wire        cfg_timedemo,
  input  wire        cfg_nodraw,
  input  wire        cfg_warp,
  input  wire [2:0]  cfg_skill,
  input  wire [2:0]  cfg_episode,
  input  wire [5:0]  cfg_map,
  output wire [7:0]  fatal_code,
  output wire        halted,
  output wire [31:0] dbg_gametic
);
  wire [26:0] ma; wire mwe; wire [1:0] msz; wire [31:0] mwd; wire [31:0] mrd;
  wire [15:0] fb_addr; wire fb_we; wire [7:0] fb_wd; reg [7:0] fb_rd;
  wire pal_we; wire [7:0] pal_idx; wire [23:0] pal_rgb;
  wire vid_start; wire vid_busy;

  engine u_eng (
    .clk(clk), .rst(rst), .ma(ma), .mwe(mwe), .msz(msz), .mwd(mwd), .mrd(mrd), .mem_wait(ext_wait),
    .fb_addr(fb_addr), .fb_we(fb_we), .fb_wd(fb_wd), .fb_rd(fb_rd),
    .pal_we(pal_we), .pal_idx(pal_idx), .pal_rgb(pal_rgb), .vid_start(vid_start), .vid_busy(vid_busy),
    .snd_l(snd_l), .snd_r(snd_r), .snd_strobe(snd_strobe),
    .key_strobe(key_strobe), .key_event(key_event), .tic_pulse(tic_pulse),
    .cfg_playdemo(cfg_playdemo), .cfg_timedemo(cfg_timedemo), .cfg_nodraw(cfg_nodraw), .cfg_warp(cfg_warp),
    .cfg_skill(cfg_skill), .cfg_episode(cfg_episode), .cfg_map(cfg_map),
    .fatal_code(fatal_code), .halted(halted), .dbg_gametic(dbg_gametic));

  // ---------------- memory controller (combinational byte lane steering)
  wire [1:0] lane = ma[1:0];
  assign ext_addr = ma[26:2];
  wire [63:0] shifted = ext_rdata >> {lane, 3'b000};
  assign mrd = shifted[31:0];
  assign ext_we = mwe;
  wire [7:0] be0 = (msz == 2'd0) ? 8'b0000_0001 : (msz == 2'd1) ? 8'b0000_0011 : 8'b0000_1111;
  assign ext_be = mwe ? (be0 << lane) : 8'd0;
  assign ext_wdata = {32'd0, mwd} << {lane, 3'b000};

  // ---------------- framebuffer: 64000 bytes, two ports
  reg [7:0] fb [0:65535];
  reg [15:0] fb_addr_q;
  always @(posedge clk) begin
    if (fb_we) fb[fb_addr] <= fb_wd;
  end
  // read port A: data for the address the engine registered (engine sets fb_addr, reads next state)
  always @(*) fb_rd = fb[fb_addr];

  // ---------------- palette RAM (final RGB, written by the engine)
  reg [23:0] pal [0:255];
  always @(posedge clk) if (pal_we) pal[pal_idx] <= pal_rgb;

  // ---------------- scanout: streams 64000 pixels after vid_start
  reg [15:0] sc_addr;
  reg        sc_run;
  reg [7:0]  sc_pix;
  reg        sc_v1, sc_last1;
  assign vid_busy = sc_run | sc_v1 | vid_valid;
  always @(posedge clk) begin
    if (rst) begin sc_run <= 0; sc_v1 <= 0; vid_valid <= 0; vid_last <= 0; sc_addr <= 0; end
    else begin
      if (vid_start && !sc_run) begin sc_run <= 1; sc_addr <= 0; end
      else if (sc_run) begin
        sc_addr <= sc_addr + 16'd1;
        if (sc_addr == 16'd63999) sc_run <= 0;
      end
      sc_pix   <= fb[sc_addr];
      sc_v1    <= sc_run;
      sc_last1 <= sc_run && (sc_addr == 16'd63999);
      vid_valid <= sc_v1;
      vid_last  <= sc_last1;
      vid_rgb   <= pal[sc_pix];
    end
  end
endmodule
`default_nettype wire
