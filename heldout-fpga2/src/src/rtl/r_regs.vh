// r_regs.vh -- renderer registers, internal memories (BRAMs), arithmetic units and helper functions.
    // ---------------- constants (r_main.c) ----------------
    localparam SCREENHEIGHTARRAY = 0;        // clipmem: [0,320) view height, [320,640) -1
    localparam NEGONEARRAY       = 320;
    localparam SPRCLIP_TOP       = 640;      // clip limits of the object being drawn (§9.2)
    localparam SPRCLIP_BOT       = 960;
    localparam OPENINGS0         = 1280;     // remembered columns (§15: 20480 allowed)
    localparam [31:0] NOCLIP     = 32'h80000000;

    // ---------------- machinery ----------------
    reg [9:0]  st, st_ret, call_ret, gb_ret, li_ret, ve_ret, fbs_ret, bp_ret, nl_ret, rsub_ret, findp_ret,
               newp_ret, chkp_ret, addline_ret, csolid_ret, cpass_ret, bbox_ret, swr_ret, sfga_ret, ptd_ret,
               gc_ret, dc_ret, px_ret, mp_ret, dsp_ret, pspr_ret, dspr_ret, rms_ret, dvs_ret, dmc_ret;
    reg [31:0] mrd, rv0;
    // the one multiplier
    reg  signed [31:0] mul_a, mul_b;
    wire signed [63:0] mul_p = mul_a * mul_b;
    // the one divider
    reg         div_start;
    reg  signed [63:0] div_n;
    reg  signed [31:0] div_d;
    wire        div_busy;
    wire signed [63:0] div_q;
    wire signed [31:0] div_r;
    sdiv u_rdiv (.clk(clk), .start(div_start), .n(div_n), .d(div_d), .busy(div_busy), .q(div_q), .r(div_r));

`define RFATAL(code)        begin err <= (code); st <= S_FATAL; end
`define GB(a, nxt)          begin gb_a <= (a); gb_ret <= (nxt); st <= S_GB; end
`define R32(a, nxt)         begin r32_a <= (a); call_ret <= (nxt); st <= S_R32; end
`define FDIV(a, b, nxt)     begin fd_a <= (a); fd_b <= (b); call_ret <= (nxt); st <= S_FIXEDDIV; end
`define PTOA(x, y, nxt)     begin pa_x2 <= (x); pa_y2 <= (y); call_ret <= (nxt); st <= S_PTOA; end
`define TEXTRANS(t, nxt)    begin if ((t) < 32'd2048) `MRD(TEXTRANS_BASE + (t), nxt) else begin mrd <= (t); st <= (nxt); end end
`define CLIPW(i, v)         if ((i) < 32'd32768) clipmem[(i) & 32'h7FFF] <= (v);

    // ---------------- tables (own copies of the ROMs) ----------------
    reg [31:0] trig_rom [0:14335];
    reg [31:0] atan_rom [0:2048];
    reg [31:0] stt_rom  [0:NUMSTATES*8-1];
    initial begin
        $readmemh({`MEMPATH, "trig.memh"}, trig_rom);
        $readmemh({`MEMPATH, "atan.memh"}, atan_rom);
        $readmemh({`MEMPATH, "states.memh"}, stt_rom);
    end
    reg [31:0] trig_q, atan_q, stt_q;

    // ---------------- internal memories (BRAM, synchronous read into *_q) ----------------
    reg [31:0]  cdat [0:1023];  reg [31:0] cq;       // texture byte cache: data
    reg [15:0]  ctag [0:1023];  reg [15:0] tq;       //   tag {valid, byte address [26:12]}
    reg [7:0]   cmaps [0:8703]; reg [7:0] cm_q;      // COLORMAP copy (34 x 256)
    reg [15:0]  vatx [0:4095];  reg [15:0] vatx_q;   // viewangletox (raw: -1 / viewwidth+1 clamped on read)
    reg [31:0]  xtva [0:320];   reg [31:0] xtva_q;   // xtoviewangle
    reg [31:0]  yslope [0:199]; reg [31:0] ys_q;
    reg [31:0]  distscale [0:319]; reg [31:0] dsc_q;
    reg [15:0]  clipmem [0:32767]; reg [15:0] cmq;   // clip arrays + openings (int16)
    reg [15:0]  floorclip [0:319]; reg [15:0] fc_q;
    reg [15:0]  ceilingclip [0:319]; reg [15:0] cc_q;
    reg [63:0]  ssm [0:511];    reg [63:0] ss_q;     // solidsegs {first, last}
    reg [383:0] dsm [0:255];    reg [383:0] dsq;     // drawsegs
    reg [127:0] vpinfo [0:127]; reg [127:0] vpi_q;   // visplanes {height, picnum, light, minx16, maxx16}
    reg [7:0]   vtop [0:41215]; reg [7:0] vt_q;      // visplane rows, 322 per plane (index x+1)
    reg [7:0]   vbot [0:41215]; reg [7:0] vb_q;
    reg [415:0] vsm [0:128];    reg [415:0] vsq;     // vissprites (+1 overflow slot)
    reg [31:0]  vsscale [0:128]; reg [31:0] vss_q;
    reg [7:0]   vsorted [0:127]; reg [7:0] vso_q;
    reg [15:0]  spanstart [0:199]; reg [15:0] sps_q;
    reg [16:0]  bstk [0:4095];  reg [16:0] bstk_q;   // BSP stack {side, node}
    reg [7:0]   dsl [0:47];                          // j*320/scaledwidth/2   (scalelight = startmap - dsl)
    reg [7:0]   dz [0:127];                          // (160/(j+1))/2          (zlight = startmap - dz)
    reg [31:0]  lp_lump [0:9], lp_pos [0:9];         // GRNROCK, FLOOR7_2, BRDR_T,B,L,R,TL,TR,BL,BR

    // ---------------- registers ----------------
    reg [31:0] rp_i, rp_cmd, rp_player, rp_setblocks, rp_detail, skytex, skyflat, rp_colormaps, numnodes,
               isdoom2, firstflat, rp_arg0, rp_arg1, ci, ti, wad_dir, cm_ba, cur_setblocks, cur_detail;
    reg        cm_valid, inited, size_valid, names_found;
    reg [31:0] fd_a, fd_b, pa_x2, pa_y2, pa_x, pa_y, pa_s; reg [2:0] pa_oct;
    reg [31:0] pos_x, pos_y, pos_lx, pos_ly, pos_ldx, pos_ldy, pos_dx, pos_dy, pos_left;
    reg [31:0] gb_a, r32_a, r32_q, r32_k, li_lump, li_pos, li_len; reg [7:0] gb;
    // view (ch09 §2, §3)
    reg [31:0] scaledviewwidth, viewheight, viewwidth, centerx, centery, viewwindowx, viewwindowy,
               centerxfrac, centeryfrac, projection, focal, clipangle, pspritescale, pspriteiscale;
    reg        detailshift;
    reg [31:0] mo, viewx, viewy, viewangle, extralight, viewz, viewsin, viewcos, fixedcmap, framecount;
    reg [5:0]  fuzzpos;
    reg [31:0] newend, ds_n, lastvisplane, lastopening, basexscale, baseyscale, num_vissprites;
    // border
    reg [31:0] vb_top, vb_side, vb_ofs, vb_i, ve_ofs, ve_cnt, ve_i, ve_a, bg_key, fy, fx, fk, fword;
    reg [31:0] bp_i, bp_x, bp_y, bp_pb, bp_w, bp_h, bp_col, bp_post, bp_p, bp_len, bp_k, bp_wba; reg [3:0] bp_phase;
    reg [31:0] nl_l, nl_k, nl_t; reg nl_z; reg [9:0] nl_found; reg [63:0] nl_name; integer nl_j;
    // BSP, subsector, planes
    reg [31:0] sp, cur, nd, rs_num, rs_count, rs_first, rs_i, frontsector, fs_floorh, fs_ceilh, fs_floorpic,
               fs_ceilpic, fs_light, fp_h, fp_pic, fp_light, th, fi, np_h, np_pic, np_light, np_minx, np_maxx,
               nv_base, cp_pi, cp_start, cp_stop, cp_intrl, cp_intrh, cp_unionl, cp_unionh, cx;
    reg [7:0]  floorplane, ceilingplane;
    reg        bb_other;
    // lines, clipping
    reg [31:0] curline, sg_v1x, sg_v1y, sg_v2x, sg_v2y, al_a1, al_a2, al_span, rw_angle1, al_x1, al_x2,
               backsector, bs_floorh, bs_ceilh, bs_floorpic, bs_ceilpic, bs_light, cl_first, cl_last,
               cs_start, cs_next, s_first, s_last, n_last;
    reg [63:0] n1;
    reg [31:0] bb_box, bb_t, bb_b, bb_l, bb_r, bb_a1, bb_a2, bb_span, bb_sx1, bb_sx2, bi; reg [7:0] bb_cc;
    // walls
    reg [31:0] swr_start, swr_stop;
    reg [31:0] sidedef, linedef, lflags, rw_normalangle, sw_distangle, sw_hyp, rw_distance, d_x1, d_x2, rw_x,
               rw_stopx, sfga_ang, rw_scale, d_scale1, d_scale2, rw_scalestep, worldtop, worldbottom,
               worldhigh, worldlow, midtexture, toptexture, bottomtexture, d_mtc, maskedtexturecol,
               sd_texofs, sd_rowofs, sd_toptex, sd_bottex, sd_midtex, sg_offset, rw_midtexturemid,
               rw_toptexturemid, rw_bottomtexturemid, d_sil, d_sprtop, d_sprbot, d_bsil, d_tsil, rw_offset,
               rw_centerangle, walllight, topstep, topfrac, bottomstep, bottomfrac, pixhigh, pixhighstep,
               pixlow, pixlowstep, txm_mask, txm_cols, txt_mask, txt_cols, txb_mask, txb_cols, sf_sinea,
               sf_num, ptd_dx, ptd_dy, sl_yl, sl_yh, sl_cc, sl_fc, sl_mid, sl_tcol, gc_mask, gc_cols, gc_col, gc_a;
    reg        markfloor, markceiling, maskedtexture, segtextured;
    // column / span / plane drawing
    reg [31:0] dc_x, dc_yl, dc_yh, dc_src, dc_srcend, dc_iscale, dc_texturemid, dc_frac, dc_dest, dc_y;
    reg [7:0]  dc_cmap, ds_cmap, pix_cmap; reg [1:0] dc_tr, pix_tr;
    reg [31:0] pix_ba, pix_end, fz_yl, fz_yh, fz_p; reg fz_k;
    reg [31:0] dp_i, dp_h, dp_pic, dp_light, dp_minx, dp_maxx, dp_base, dp_x, ds_src, ds_srcend, planeheight,
               planezlight, ms_t1, ms_b1, ms_t2, ms_b2, ms_t2o, ms_b2o, mp_y, mp_x1, mp_x2, mp_dist, mp_len,
               mp_ang, ds_xstep, ds_ystep, ds_xfrac, ds_yfrac, ds_y, ds_x1, ds_x2, ds_pos, ds_step, ds_dest, ds_x;
    // objects
    reg [31:0] ps_mx, ps_my, tr_x, tr_y, ps_gxt, ps_tz, ps_xscale, ps_tx, ps_sprite, ps_nf, ps_frame, ps_sf,
               ps_rot, ps_lump, ps_flip, ps_pb, ps_swidth, ps_stopoff, ps_x1, ps_x2, ps_vi;
    reg [31:0] vis_x1, vis_x2, vis_gx, vis_gy, vis_gz, vis_gzt, vis_startfrac, vis_scale, vis_xiscale,
               vis_texturemid, vis_patch, vis_cm, vis_flags;
    reg [31:0] si_n, si_i, best, bestscale, dm_i, vs_idx, dr_i, dr_sil; reg best_none; reg [127:0] used;
    reg [31:0] dq_curline, dq_x1, dq_x2, dq_scale1, dq_scale2, dq_scalestep, dq_sil, dq_bsil, dq_tsil,
               dq_sprtop, dq_sprbot, dq_mtc;
    reg [31:0] rm_x1, rm_x2, mfloorclip, mceilingclip, spritelight, rm_fs, rm_bs, rm_side, rm_tex, rm_light,
               rm_v1x, rm_v1y, rm_v2x, rm_ffl, rm_bfl, rm_fce, rm_bce, rm_mid, rm_comp, rm_compend, rm_mask,
               rm_cols, rm_col, rm_w1, spryscale, sprtopscreen;
    reg        rm_peg, dvs_fuzz, dmc_fuzz, pp_k;
    reg [31:0] dmc_post, dmc_limit, dmc_srcend, dmc_base, dmc_top, dmc_len, dmc_ts, dvs_pb, dvs_pend,
               dvs_frac, dvs_width, pp_state, pp_sx, pp_sy, pp_sprite, pp_frame;

    // ---------------- helper wires ----------------
    wire [31:0] vang_m90  = viewangle - 32'h40000000;
    wire [31:0] bgkey_now = (scaledviewwidth << 9) | (viewheight << 1) | (isdoom2 != 0 ? 32'd1 : 32'd0);
    wire [31:0] al_a1p = al_a1 + 32'h40000000, al_a2p = al_a2 + 32'h40000000;
    wire [31:0] bb_a1p = bb_a1 + 32'h40000000, bb_a2p = bb_a2 + 32'h40000000;
    wire [1:0]  bb_boxx = ($signed(viewx) <= $signed(bb_l)) ? 2'd0 : ($signed(viewx) < $signed(bb_r)) ? 2'd1 : 2'd2;
    wire [1:0]  bb_boxy = ($signed(viewy) >= $signed(bb_t)) ? 2'd0 : ($signed(viewy) > $signed(bb_b)) ? 2'd1 : 2'd2;
    wire [3:0]  bb_pos  = {bb_boxy, bb_boxx};
    wire [7:0]  bb_ccw  = checkcoord(bb_pos);
    wire [31:0] sw_dsc  = rv0 - rw_scale;
    wire [31:0] cpl_base = vbase({24'd0, ceilingplane}), fpl_base = vbase({24'd0, floorplane}), cpi_base = vbase(cp_pi);
    wire [12:0] sw_oa2  = offang2(rw_normalangle - rw_angle1);
    wire [31:0] cyf4    = asr(centeryfrac, 4);
    wire [31:0] sf_aa   = 32'h40000000 + (sfga_ang - viewangle);
    wire [31:0] sf_ab   = 32'h40000000 + (sfga_ang - rw_normalangle);
    wire [31:0] ptd_ang = atan_q + 32'h40000000;
    wire [31:0] rsl_ang = rw_centerangle + xtva_q;
    wire [31:0] mp_angw = viewangle + xtva_q;
    wire [31:0] dq_hiscale = ($signed(dq_scale1) > $signed(dq_scale2)) ? dq_scale1 : dq_scale2;
    wire [31:0] dq_loscale = ($signed(dq_scale1) > $signed(dq_scale2)) ? dq_scale2 : dq_scale1;
    wire [415:0] vis_pack = {vis_x1, vis_x2, vis_gx, vis_gy, vis_gz, vis_gzt, vis_startfrac, vis_scale, vis_xiscale,
                             vis_texturemid, vis_patch, vis_cm, vis_flags};
    // R_RenderSegLoop column values (from cc_q / fc_q)
    wire [31:0] w_cc  = sx16(cc_q), w_fc = sx16(fc_q);
    wire [31:0] w_yl0 = asr(topfrac + 32'd4095, 12);
    wire [31:0] w_yl  = ($signed(w_yl0) < $signed(w_cc + 1)) ? w_cc + 1 : w_yl0;
    wire [31:0] w_cbot = ($signed(w_yl - 1) >= $signed(w_fc)) ? w_fc - 1 : w_yl - 1;
    wire [31:0] w_yh0 = asr(bottomfrac, 12);
    wire [31:0] w_yh  = ($signed(w_yh0) >= $signed(w_fc)) ? w_fc - 1 : w_yh0;
    wire [31:0] w_ftop = ($signed(w_yh + 1) <= $signed(w_cc)) ? w_cc + 1 : w_yh + 1;
    // fuzz pattern (ch09 §12.1): bit set = row below
    wire [49:0] fuzzoff = 50'h2de19af21ddb5;

    // ---------------- functions ----------------
    function [31:0] fsize(input [31:0] v); fsize = v[31] ? -v : v; endfunction
    function [31:0] sx16(input [15:0] v); sx16 = {{16{v[15]}}, v}; endfunction
    function [7:0] bsel(input [31:0] w, input [1:0] k); bsel = w >> {k, 3'b000}; endfunction
    function [14:0] cidx(input [31:0] x); cidx = x[14:0]; endfunction
    function [9:0] cix(input [31:0] x); cix = x[11:2]; endfunction
    function [31:0] vbase(input [31:0] p); vbase = (p << 8) + (p << 6) + (p << 1); endfunction   // p * 322
    function [31:0] clamp15(input [31:0] v);
        clamp15 = $signed(v) < 0 ? 32'd0 : ($signed(v) > 15 ? 32'd15 : v);
    endfunction
    // light table: startmap(row) - d, limited to 0..31 (ch09 §4)
    function [7:0] lightc(input [31:0] row, input [7:0] d);
        reg [31:0] lv;
        begin
            lv = 32'd60 - (row << 2) - {24'd0, d};
            lightc = $signed(lv) < 0 ? 8'd0 : ($signed(lv) > 31 ? 8'd31 : lv[7:0]);
        end
    endfunction
    function [5:0] idx47(input [31:0] s); idx47 = (s >> 12) >= 48 ? 6'd47 : s[17:12]; endfunction   // unsigned
    function [5:0] idx47s(input [31:0] i); idx47s = ($signed(i) >= 48) ? 6'd47 : i[5:0]; endfunction
    function [15:0] tmclamp(input [31:0] t);
        tmclamp = ($signed(t) < -1) ? 16'hFFFF : ($signed(t) > $signed(viewwidth + 1)) ? (viewwidth[15:0] + 16'd1) : t[15:0];
    endfunction
    function [31:0] vatxc(input [15:0] v);
        vatxc = (v == 16'hFFFF) ? 32'd0 : ({16'd0, v} == viewwidth + 1) ? viewwidth : sx16(v);
    endfunction
    // view-edge clipping of a line's start (left) and end (right) angle; all ones = not visible
    function [32:0] clip1(input [31:0] a1, input [31:0] span);
        reg [31:0] t;
        begin
            t = a1 + clipangle;
            if (t > (clipangle << 1)) begin
                t = t - (clipangle << 1);
                clip1 = (t >= span) ? 33'h1FFFFFFFF : {1'b0, clipangle};
            end else clip1 = {1'b0, a1};
        end
    endfunction
    function [32:0] clip2(input [31:0] a2, input [31:0] span);
        reg [31:0] t;
        begin
            t = clipangle - a2;
            if (t > (clipangle << 1)) begin
                t = t - (clipangle << 1);
                clip2 = (t >= span) ? 33'h1FFFFFFFF : {1'b0, 32'd0 - clipangle};
            end else clip2 = {1'b0, a2};
        end
    endfunction
    // checkcoord[boxpos] as four 2-bit indices into {top, bottom, left, right}
    function [7:0] checkcoord(input [3:0] p);
        case (p)
            4'd0: checkcoord = {2'd3, 2'd0, 2'd2, 2'd1};
            4'd1: checkcoord = {2'd3, 2'd0, 2'd2, 2'd0};
            4'd2: checkcoord = {2'd3, 2'd1, 2'd2, 2'd0};
            4'd4: checkcoord = {2'd2, 2'd0, 2'd2, 2'd1};
            4'd6: checkcoord = {2'd3, 2'd1, 2'd3, 2'd0};
            4'd8: checkcoord = {2'd2, 2'd0, 2'd3, 2'd1};
            4'd9: checkcoord = {2'd2, 2'd1, 2'd3, 2'd1};
            4'd10: checkcoord = {2'd2, 2'd1, 2'd3, 2'd0};
            default: checkcoord = 8'd0;
        endcase
    endfunction
    function [31:0] bbsel(input [1:0] k);
        case (k) 2'd0: bbsel = bb_t; 2'd1: bbsel = bb_b; 2'd2: bbsel = bb_l; default: bbsel = bb_r; endcase
    endfunction
    // size of the signed angle difference, at most 90° (R_StoreWallRange) / its sine index
    function [31:0] offang(input [31:0] a);
        reg [31:0] t;
        begin t = a[31] ? (32'd0 - a) : a; offang = (t > 32'h40000000) ? 32'h40000000 : t; end
    endfunction
    function [12:0] offang2(input [31:0] a);
        reg [31:0] t;
        begin t = (a > 32'h80000000) ? (32'd0 - a) : a; if (t > 32'h40000000) t = 32'h40000000; offang2 = t[31:19]; end
    endfunction
    // texture byte address of the column drawer for frac
    function [31:0] dc_pa(input [31:0] frac);
        dc_pa = dc_src + ((dc_tr != 2'd0) ? (asr(frac, 16)) : {25'd0, frac[22:16]});
    endfunction
    function [31:0] spot(input [31:0] p); spot = {20'd0, p[15:10], p[31:26]}; endfunction
    function [9:0] spota(input [31:0] p); spota = cix(ds_src + spot(p)); endfunction
    // player colors (ch09 §12.2)
    function [7:0] xlat(input [7:0] b);
        if (pix_tr == 2'd0 || b[7:4] != 4'h7) xlat = b;
        else case (pix_tr)
            2'd1: xlat = {4'h6, b[3:0]};
            2'd2: xlat = {4'h4, b[3:0]};
            default: xlat = {4'h2, b[3:0]};
        endcase
    endfunction
    function [7:0] upc(input [7:0] c); upc = (c >= 8'h61 && c <= 8'h7A) ? c - 8'h20 : c; endfunction
    function [63:0] bname(input integer j);
        case (j)
            0: bname = 64'h004b434f524e5247;   // GRNROCK
            1: bname = 64'h325f37524f4f4c46;   // FLOOR7_2
            2: bname = 64'h0000545f52445242;   // BRDR_T
            3: bname = 64'h0000425f52445242;   // BRDR_B
            4: bname = 64'h00004c5f52445242;   // BRDR_L
            5: bname = 64'h0000525f52445242;   // BRDR_R
            6: bname = 64'h004c545f52445242;   // BRDR_TL
            7: bname = 64'h0052545f52445242;   // BRDR_TR
            8: bname = 64'h004c425f52445242;   // BRDR_BL
            default: bname = 64'h0052425f52445242;   // BRDR_BR
        endcase
    endfunction
    // arithmetic shift right, evaluated on its own (never in an unsigned context)
    function signed [31:0] asr(input [31:0] v, input [4:0] n); asr = $signed(v) >>> n; endfunction
