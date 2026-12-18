// ===========================================================================
// p05_decl.vh : movement, collision, shots, sight (chapter 05) -- registers
// ===========================================================================

// ---- results that later rules read (05 0.2). Global, never saved around nested calls ----
reg [26:0] ceilingline = 0;   // line that last lowered the found ceiling, 0 = none
reg [26:0] linetarget = 0;    // last aimed object, 0 = none
reg [31:0] attackrange = 0;   // last shot range
reg [26:0] tmthing = 0;       // checked object
reg [31:0] tmfloorz = 0, tmceilingz = 0, tmdropoffz = 0;  // found floor / ceiling / low floor
reg        floatok = 0;       // "would fit"
reg [31:0] numspechit = 0;    // count of touched lines (can be -1)
reg [31:0] opentop = 0, openbottom = 0, openrange = 0, lowfloor = 0;  // last opening

// other C-globals of the original (p_map.c, p_maputl.c): also shared, never saved
reg [31:0] tmx = 0, tmy = 0, tmflags = 0;
reg [31:0] tmbbox_top = 0, tmbbox_bot = 0, tmbbox_left = 0, tmbbox_right = 0;  // checked square (14.1 overwrites)
reg [31:0] crushchange = 0;   // squeeze check: movement crushes (14.1: 13th touched line)
reg        nofit = 0;         // squeeze check: something doesn't fit (14.1: 14th touched line)
reg [31:0] p5_trx = 0, p5_try = 0, p5_trdx = 0, p5_trdy = 0;  // the trace (divline) of the last path
reg [31:0] p5_nint = 0;       // number of crossings of the current/last trace (intercept_p)
reg [26:0] shootthing = 0; reg [31:0] shootz = 0, la_damage = 0, aimslope = 0, topslope = 0, bottomslope = 0;
reg [26:0] slidemo = 0; reg [31:0] p5_bsf = 0, p5_ssf = 0; reg [26:0] p5_bsl = 0, p5_ssl = 0;
reg [31:0] tmxmove = 0, tmymove = 0;
reg [26:0] usething = 0;
reg [26:0] bombspot = 0, bombsource = 0; reg [31:0] bombdamage = 0;

// ---- memory in GLB_P05 ----
localparam [26:0] SPECHIT    = GLB_P05 + 27'h0000;  // touched lines: 4-byte line pointers, entry i at SPECHIT + 4*i (512 entries)
localparam [26:0] INTERCEPTS = GLB_P05 + 27'h0800;  // crossings: 16 bytes each: frac @0, kind @4 (1 line / 0 object), pointer @8
localparam [31:0] P5_MAXINT  = 32'd896;              // capacity of INTERCEPTS

// ---- internal callback ids for the cell iterator (CB_VILECHECK = 1 is exported) ----
localparam [7:0] CB_CHECKTHING = 8'd2, CB_STOMP = 8'd3, CB_RADIUS = 8'd4, CB_CHANGESEC = 8'd5, CB_ADDTHING = 8'd6;
// traversers of the path traverse
localparam [2:0] TR_SLIDE = 3'd1, TR_AIM = 3'd2, TR_SHOOT = 3'd3, TR_USE = 3'd4;

// ---- state blocks (64 states each) ----
localparam [15:0] P5B = 16'h1080;
localparam [15:0]
  P5_U    = P5B + 16'h0000, P5_U2  = P5B + 16'h0040, P5_BLI = P5B + 16'h0080, P5_BTI = P5B + 16'h00C0,
  P5_CP   = P5B + 16'h0100, P5_CT  = P5B + 16'h0140, P5_CL  = P5B + 16'h0180, P5_TM  = P5B + 16'h01C0,
  P5_TP   = P5B + 16'h0200, P5_SL  = P5B + 16'h0240, P5_SL2 = P5B + 16'h0280, P5_PT  = P5B + 16'h02C0,
  P5_AD   = P5B + 16'h0300, P5_TV  = P5B + 16'h0340, P5_AIM = P5B + 16'h0380, P5_SH  = P5B + 16'h03C0,
  P5_SH2  = P5B + 16'h0400, P5_USE = P5B + 16'h0440, P5_RA  = P5B + 16'h0480, P5_CS  = P5B + 16'h04C0,
  P5_SG   = P5B + 16'h0500, P5_SG2 = P5B + 16'h0540, P5_OV  = P5B + 16'h0580;
// subroutine entries
localparam [15:0]
  P5_POLS  = P5_U + 0,    // side of point (p5_px,p5_py) to line (p5_lx,p5_ly,p5_ldx,p5_ldy), 05 1.1 -> p5_side
  P5_PODS  = P5_U + 2,    // same, 05 1.2
  P5_DLS   = P5_U + 4,    // sight side test 05 13.3 -> 0,1,2
  P5_IVEC  = P5_U + 8,    // crossing fraction: trace (p5_ax..p5_ady), line (p5_lx..p5_ldy) -> r0
  P5_OPEN  = P5_U + 12,   // opening of line p5_oln
  P5_GEO   = P5_U + 24,   // load v1/d of line p5_ln into p5_g* and p5_l*
  P5_ADDL  = P5_AD + 0,   // crossings with line p5_ln
  P5_ADDT  = P5_AD + 16,  // crossings with object a0
  P5_ADDI  = P5_AD + 32,  // store a crossing
  P5_CN    = P5_SG + 32,  // sight: node p5_bsp (recursive)
  P5_CSS   = P5_SG2 + 0;  // sight: subsector p5_ssn

// ---- locals (saved on the data stack where a routine calls something that can come back) ----
reg [31:0] p5_px, p5_py, p5_lx, p5_ly, p5_ldx, p5_ldy; reg [1:0] p5_side, p5_s1;
reg [31:0] p5_ax, p5_ay, p5_adx, p5_ady, p5_den;
reg [31:0] p5_gx, p5_gy, p5_gdx, p5_gdy;
reg [26:0] p5_ln, p5_oln, p5_ofs, p5_obs, p5_lp; reg [31:0] p5_oc, p5_of; reg p5_odf, p5_odc;
reg [31:0] p5_bx, p5_by; reg [7:0] p5_cb; reg [1:0] p5_lcb; reg [26:0] p5_mo;
reg [31:0] p5_cx, p5_cy, p5_cxl, p5_cxh, p5_cyl, p5_cyh;
reg [26:0] p5_th; reg [31:0] p5_thf, p5_t, p5_bd, p5_rnd, p5_rnd2, p5_mz, p5_tz, p5_ttype; reg [26:0] p5_tgt;
reg [31:0] p5_slope; reg [1:0] p5_p1;
reg [26:0] p5_tmo, p5_cln; reg [31:0] p5_tx, p5_ty, p5_oldx, p5_oldy, p5_tflags, p5_th2;
reg [26:0] p5_pmo; reg [31:0] p5_ptx, p5_pty;
reg [26:0] p5_smo; reg [31:0] p5_hit, p5_momx, p5_momy, p5_mx, p5_my, p5_leadx, p5_leady, p5_trailx, p5_traily;
reg [31:0] p5_lineang, p5_newlen; reg p5_hside;
reg [31:0] p5_x1, p5_y1, p5_x2, p5_y2, p5_xt1, p5_yt1, p5_xt2, p5_yt2, p5_mapx, p5_mapy, p5_mxs, p5_mys;
reg [31:0] p5_xstep, p5_ystep, p5_xint, p5_yint, p5_partial, p5_pcount; reg [1:0] p5_ptf; reg [2:0] p5_trav;
reg [31:0] p5_ifr, p5_ikind; reg [26:0] p5_iptr;
reg [31:0] p5_qx, p5_qy;
reg [31:0] p5_tvcnt, p5_tvdist, p5_tvin, p5_tvi;
reg [31:0] p5_inf, p5_ink; reg [26:0] p5_inp;
reg [26:0] p5_li; reg [31:0] p5_dist, p5_ang, p5_sx, p5_sy, p5_dx2, p5_dy2, p5_hf, p5_hx, p5_hy, p5_hz, p5_tts;
reg [31:0] p5_rdist;
reg [26:0] p5_sec; reg p5_onfloor; reg [31:0] p5_hgt; reg [26:0] p5_bmo;
// sight
reg [26:0] p5_s1mo, p5_s2mo; reg [31:0] p5_sec1, p5_pnum; reg [7:0] p5_rbyte;
reg [31:0] p5_szs, p5_stop, p5_sbot, p5_ssx, p5_ssy, p5_sdx, p5_sdy, p5_t2x, p5_t2y;
reg [31:0] p5_bsp; reg [26:0] p5_nd; reg p5_cside; reg p5_sres;
reg [31:0] p5_ssn, p5_scount; reg [26:0] p5_sseg, p5_sln, p5_fs, p5_bs;
reg [31:0] p5_v1x, p5_v1y, p5_vdx, p5_vdy, p5_ff, p5_fc, p5_bf, p5_bc, p5_sot, p5_sob, p5_sfrac;
// box side (export)
reg [31:0] p5_bt, p5_bb, p5_bl, p5_br;
// temporaries assigned only with blocking '=' inside one state
reg [31:0] p5_b0, p5_b1, p5_b2, p5_b3;

// synthesized byte of a too-short sight table (03 2.9, 13 13.2 row 22): byte number off after the lump's end
function [7:0] P5_REJPAD(input [31:0] off, input [31:0] tl);
  reg [31:0] v;
  begin
    v = {tl[29:0], 2'b00} + 32'd24;
    case (off)
      0: P5_REJPAD = v[7:0]; 1: P5_REJPAD = v[15:8]; 2: P5_REJPAD = v[23:16]; 3: P5_REJPAD = v[31:24];
      8: P5_REJPAD = 8'd50; 12: P5_REJPAD = 8'h11; 13: P5_REJPAD = 8'h4A; 14: P5_REJPAD = 8'h1D;
      default: P5_REJPAD = 8'd0;
    endcase
  end
endfunction

`ifdef TRACE_P05
`ifndef SYNTHESIS
// observer only: shadows the writes to the body of player 0 and prints one line per tic
reg [26:0] p5d_mo = 0; reg [31:0] p5d_x, p5d_y, p5d_z, p5d_ang, p5d_mx, p5d_my, p5d_tic = 0;
always @(posedge clk) begin
  if (mwe && ma == PLAYERS) $display("P05 dbg write %h <= %h sz %0d", ma, mwd, msz);
  if (mwe && msz == 2'd2) begin
    if (ma == PLAYERS + PL_MO) begin p5d_mo <= mwd[26:0]; $display("P05 player body %h", mwd); end
    if (p5d_mo != 0) begin
      if (ma == p5d_mo + MO_X) p5d_x <= mwd;
      if (ma == p5d_mo + MO_Y) p5d_y <= mwd;
      if (ma == p5d_mo + MO_Z) p5d_z <= mwd;
      if (ma == p5d_mo + MO_ANGLE) p5d_ang <= mwd;
      if (ma == p5d_mo + MO_MOMX) p5d_mx <= mwd;
      if (ma == p5d_mo + MO_MOMY) p5d_my <= mwd;
    end
  end
  if (gametic != p5d_tic) begin
    p5d_tic <= gametic;
    if (p5d_mo != 0)
      $display("P05T %0d x %0d.%0d y %0d.%0d z %0d ang %0d mom %0d %0d nsh %0d", p5d_tic,
        $signed(p5d_x) >>> 16, p5d_x[15:0], $signed(p5d_y) >>> 16, p5d_y[15:0], $signed(p5d_z) >>> 16,
        p5d_ang >> 22, $signed(p5d_mx), $signed(p5d_my), $signed(numspechit));
  end
end
`endif
`endif
