// e_world.vh -- registers, constants and helpers of the world area (p_setup.c, p_mobj.c, p_tick.c,
// p_maputl.c, p_map.c, p_sight.c, P_InitThinkers/P_RemoveThinker of core.c).  Chapters 03, 04, 05.
//
// CALLBACK IDS
//   P_BlockThingsIterator_cb (S_P_BLOCKTHINGSITERATOR, args _x, _y, _cb; rv0 = 0 stopped / 1 done):
//     1 PIT_VileCheck          (actors area: S_PIT_VILECHECK, arg PIT_VileCheck_thing, result rv0)
//     2 PIT_CheckThing         3 PIT_StompThing         4 PIT_RadiusAttack
//     5 PIT_ChangeSector       6 PIT_AddThingIntercepts
//   P_BlockLinesIterator_cb (internal): 1 PIT_CheckLine, 2 PIT_AddLineIntercepts
//   P_TraverseIntercepts_cb / P_PathTraverse_trav (internal):
//     1 PTR_SlideTraverse, 2 PTR_AimTraverse, 3 PTR_ShootTraverse, 4 PTR_UseTraverse
//   An unknown id halts with err_code 0x76.
//
// ERROR CODES (err_code, state S_HALT): 0x60 map lump missing, 0x61 blockmap too big, 0x62..0x68 too many
//   vertexes/sectors/sides/lines/subsectors/nodes/segs, 0x69 line without front side, 0x6A seg side
//   missing, 0x6B line grouping miscount, 0x6C line list overflow, 0x6D unknown map thing, 0x6E unknown
//   respawn thing, 0x6F bad state number, 0x70 endless zero-tic state chain, 0x71 missile speed 0,
//   0x72 too many crossings, 0x73 spechit index, 0x74 negative spechit count, 0x75 slide crossing is
//   no line, 0x76 bad callback id, 0x77 a player in the game has no start.
//
// RECURSION: a non-leaf function copies its argument registers into private locals in its entry state
// and pushes, in the same clock, the caller's values of the locals it reads after a call that may
// re-enter it.  Frame layout: first listed register in FRAME[479:448].

// ---------------------------------------------------------------- IFACE-MISSING
`define IFACE_HAS_P_BLOCKTHINGSITERATOR
    localparam S_P_BLOCKTHINGSITERATOR = 1034;   // IFACE-MISSING: P_BlockThingsIterator(x, y, cb)
    reg [31:0] P_BlockThingsIterator_x, P_BlockThingsIterator_y, P_BlockThingsIterator_cb;
    localparam S_P_REMOVETHINKER = 1035;         // IFACE-MISSING: P_RemoveThinker(th) (leaf)
    reg [31:0] P_RemoveThinker_th;
    localparam S_P_INITTHINKERS = 1036;          // IFACE-MISSING: P_InitThinkers (leaf)
    reg [31:0] reject_len;                       // IFACE-MISSING: game.h global, byte length of REJECT
`ifndef IFACE_HAS_PIT_VILECHECK
    // IFACE-MISSING: declared by the actors area too (e_actors.vh, 8099); kept here so the world lints alone.
    // The integrator moves both to e_iface.vh and defines IFACE_HAS_PIT_VILECHECK.
    localparam S_PIT_VILECHECK = 8099;
    reg [31:0] PIT_VileCheck_thing;
`endif
    // the iface `trace` is one word; the divline of the last trace is kept here
    reg [31:0] trace_x, trace_y, trace_dx, trace_dy;

// ---------------------------------------------------------------- constants
    localparam IC_FRAC = 0, IC_ISALINE = 1, IC_PTR = 2;
    localparam [31:0] W_MAXRADIUS = 32'h00200000, W_16F = 32'h00100000, W_N16F = 32'hFFF00000,
                      W_24F = 32'h00180000, W_15F = 32'h000F0000, W_MAXMOVE = 32'h001E0000,
                      W_NMAXMOVE = 32'hFFE20000, W_STOP = 32'h00001000, W_NSTOP = 32'hFFFFF000,
                      W_32F = 32'h00200000, W_64F = 32'h00400000, W_1024F = 32'h04000000,
                      W_N8F = 32'hFFF80000, W_N2F = 32'hFFFE0000, W_VIEWHEIGHT = 32'h00290000,
                      W_FLOATSPEED = 32'h00040000, W_ONFLOORZ = 32'h80000000, W_ONCEILINGZ = 32'h7FFFFFFF;
    localparam [31:0] W_S_PLAY = 149, W_S_BLOOD2 = 91, W_S_BLOOD3 = 92, W_S_PUFF3 = 95, W_S_CRUSHED = 895;
    localparam [31:0] W_MAPTHING = DUMMYSEC_BASE + 64;   // scratch map thing record (8 words)

// ---------------------------------------------------------------- helper functions
    function slt(input [31:0] a, input [31:0] b); slt = $signed(a) <  $signed(b); endfunction
    function sle(input [31:0] a, input [31:0] b); sle = $signed(a) <= $signed(b); endfunction
    function sgt(input [31:0] a, input [31:0] b); sgt = $signed(a) >  $signed(b); endfunction
    function sge(input [31:0] a, input [31:0] b); sge = $signed(a) >= $signed(b); endfunction
    function [31:0] asr(input [31:0] v, input integer n); asr = $signed(v) >>> n; endfunction
    function msb(input [31:0] v); msb = v[31]; endfunction
    function [31:0] sext16(input [31:0] v); sext16 = {{16{v[15]}}, v[15:0]}; endfunction
    function [31:0] sdiv2(input [31:0] v); sdiv2 = $signed(v + {31'd0, v[31]}) >>> 1; endfunction   // toward 0
    function [63:0] sx64(input [31:0] v); sx64 = {{32{v[31]}}, v}; endfunction
    function [31:0] smin(input [31:0] a, input [31:0] b); smin = slt(a, b) ? a : b; endfunction
    function [31:0] smax(input [31:0] a, input [31:0] b); smax = sgt(a, b) ? a : b; endfunction
    function [31:0] clamphi(input [31:0] v, input [31:0] lim); clamphi = sge(v, lim) ? lim - 1 : v; endfunction
    function [31:0] clamplo0(input [31:0] v); clamplo0 = v[31] ? 32'd0 : v; endfunction
    // FixedDiv overflow test and saturated result (as S_FIXEDDIV)
    function fdiv_big(input [31:0] a, input [31:0] b); fdiv_big = ($signed(fsize(a)) >>> 14) >= $signed(fsize(b)); endfunction
    function [31:0] fdiv_sat(input [31:0] a, input [31:0] b); fdiv_sat = (a[31] ^ b[31]) ? 32'h80000000 : 32'h7FFFFFFF; endfunction
    // blockmap cell inside the grid
    function cellok(input [31:0] bx, input [31:0] by);
        cellok = !bx[31] && !by[31] && slt(bx, bmapwidth) && slt(by, bmapheight);
    endfunction
    // 04 §5.2 step 5: skill bit (gameskill -1 asks for bit 30)
    function [31:0] skillbit(input [31:0] sk);
        skillbit = (sk == 0) ? 32'd1 : (sk == 4) ? 32'd4 : (32'd1 << ((sk - 1) & 32'd31));
    endfunction
    // Doom 1: map things that end the list (03 §2.1)
    function doom1_stop(input [31:0] t);
        doom1_stop = (t >= 64 && t <= 69) || t == 71 || t == 84 || t == 88 || t == 89;
    endfunction
    // 16-bit fields of the record buffer (byte k of the record)
    function [31:0] wu16f(input [287:0] rec, input [1:0] off, input [31:0] k);
        reg [5:0] kk; begin kk = k[5:0] + {4'd0, off}; wu16f = {16'd0, rec[{kk, 3'b000} +: 16]}; end
    endfunction
`define WU16(k) (wu16f(w_wrec, w_wr_off, (k)))
`define WS16(k) (sext16(`WU16(k)))
    // decimal digits of 0..999 appended at byte p0 of an 8-byte name -> {new position, name}
    function [71:0] wd_num(input [63:0] r0, input [7:0] p0, input [31:0] n);
        reg [63:0] r; reg [7:0] p;
        begin
            r = r0; p = p0;
            if (n >= 100) begin r[p*8 +: 8] = 8'd48 + 8'(n / 100); p = p + 1; end
            if (n >= 10)  begin r[p*8 +: 8] = 8'd48 + 8'((n / 10) % 10); p = p + 1; end
            r[p*8 +: 8] = 8'd48 + 8'(n % 10); p = p + 1;
            wd_num = {p, r};
        end
    endfunction
    // 03 §3 step 5: "MAPxx" / "ExMy" packed as {wl_n1, wl_n0}, first character in the low byte.
    // TODO(world-rtl): numbers outside 0..999 (and negative) are not spelled as printf would.
    function [63:0] mapname(input [31:0] d2, input [31:0] ep, input [31:0] mp);
        reg [71:0] t;
        begin
            if (d2 != 0) begin
                if (mp < 10) t = wd_num(64'h30_50414D, 8'd4, mp);    // "MAP0"
                else         t = wd_num(64'h50414D, 8'd3, mp);       // "MAP"
            end else begin
                t = wd_num(64'h45, 8'd1, ep);                         // "E" ep
                t[t[71:64]*8 +: 8] = 8'h4D;                           // "M"
                t = wd_num(t[63:0], t[71:64] + 8'd1, mp);
            end
            mapname = t[63:0];
        end
    endfunction

// ---------------------------------------------------------------- call macros
`define WD_RV(b, v)                    begin rv0 <= (v); st <= (b) + 1; end
`define WD_FATAL(c)                    begin err_code <= (c); st <= S_HALT; end
`define WD_FDIV(a_, b_, nxt)           begin fd_a <= (a_); fd_b <= (b_); `CALL(S_FIXEDDIV, nxt) end
`define WD_PIS(x_, y_, nxt)            begin R_PointInSubsector_x <= (x_); R_PointInSubsector_y <= (y_); `CALL(S_R_POINTINSUBSECTOR, nxt) end
`define WD_POLS(x_, y_, l_, nxt)       begin P_PointOnLineSide_x <= (x_); P_PointOnLineSide_y <= (y_); P_PointOnLineSide_line <= (l_); `CALL(S_P_POINTONLINESIDE, nxt) end
`define WD_PODS(x_, y_, lx_, ly_, ldx_, ldy_, nxt) begin w_pd_x <= (x_); w_pd_y <= (y_); w_pd_lx <= (lx_); w_pd_ly <= (ly_); w_pd_ldx <= (ldx_); w_pd_ldy <= (ldy_); `CALL(WB_PODS, nxt) end
`define WD_DS(x_, y_, lx_, ly_, ldx_, ldy_, nxt)   begin w_ds_x <= (x_); w_ds_y <= (y_); w_ds_lx <= (lx_); w_ds_ly <= (ly_); w_ds_ldx <= (ldx_); w_ds_ldy <= (ldy_); `CALL(WB_DS, nxt) end
`define WD_IVEC(x2_, y2_, dx2_, dy2_, x1_, y1_, dx1_, dy1_, nxt) begin w_iv_x2 <= (x2_); w_iv_y2 <= (y2_); w_iv_dx2 <= (dx2_); w_iv_dy2 <= (dy2_); w_iv_x1 <= (x1_); w_iv_y1 <= (y1_); w_iv_dx1 <= (dx1_); w_iv_dy1 <= (dy1_); `CALL(WB_IVEC, nxt) end
`define WD_SPAWN(x_, y_, z_, t_, nxt)  begin P_SpawnMobj_x <= (x_); P_SpawnMobj_y <= (y_); P_SpawnMobj_z <= (z_); P_SpawnMobj_type <= (t_); `CALL(S_P_SPAWNMOBJ, nxt) end
`define WD_SETST(mo_, s_, nxt)         begin P_SetMobjState_mo <= (mo_); P_SetMobjState_state <= (s_); `CALL(S_P_SETMOBJSTATE, nxt) end
`define WD_TRY(mo_, x_, y_, nxt)       begin P_TryMove_mo <= (mo_); P_TryMove_x <= (x_); P_TryMove_y <= (y_); `CALL(S_P_TRYMOVE, nxt) end
`define WD_CHKPOS(mo_, x_, y_, nxt)    begin P_CheckPosition_mo <= (mo_); P_CheckPosition_x <= (x_); P_CheckPosition_y <= (y_); `CALL(S_P_CHECKPOSITION, nxt) end
`define WD_SOUND(o_, s_, nxt)          begin S_StartSound_origin <= (o_); S_StartSound_sfx <= (s_); `CALL(S_S_STARTSOUND, nxt) end
`define WD_DAMAGE(t_, i_, s_, d_, nxt) begin P_DamageMobj_target <= (t_); P_DamageMobj_inflictor <= (i_); P_DamageMobj_source <= (s_); P_DamageMobj_damage <= (d_); `CALL(S_P_DAMAGEMOBJ, nxt) end
`define WD_BTI(x_, y_, cb_, nxt)       begin P_BlockThingsIterator_x <= (x_); P_BlockThingsIterator_y <= (y_); P_BlockThingsIterator_cb <= (cb_); `CALL(S_P_BLOCKTHINGSITERATOR, nxt) end
`define WD_BLI(x_, y_, cb_, nxt)       begin P_BlockLinesIterator_x <= (x_); P_BlockLinesIterator_y <= (y_); P_BlockLinesIterator_cb <= (cb_); `CALL(WB_BLI, nxt) end
`define WD_PT(x1_, y1_, x2_, y2_, f_, t_, nxt) begin P_PathTraverse_x1 <= (x1_); P_PathTraverse_y1 <= (y1_); P_PathTraverse_x2 <= (x2_); P_PathTraverse_y2 <= (y2_); P_PathTraverse_flags <= (f_); P_PathTraverse_trav <= (t_); `CALL(WB_PT, nxt) end
`define WD_UNSET(mo_, nxt)             begin P_UnsetThingPosition_mo <= (mo_); `CALL(S_P_UNSETTHINGPOSITION, nxt) end
`define WD_SET(mo_, nxt)               begin P_SetThingPosition_mo <= (mo_); `CALL(S_P_SETTHINGPOSITION, nxt) end
`define WD_LOPEN(l_, nxt)              begin P_LineOpening_line <= (l_); `CALL(S_P_LINEOPENING, nxt) end
`define WD_REMOVE(mo_, nxt)            begin P_RemoveMobj_mo <= (mo_); `CALL(S_P_REMOVEMOBJ, nxt) end
`define WD_EXPLODE(mo_, nxt)           begin P_ExplodeMissile_mo <= (mo_); `CALL(S_P_EXPLODEMISSILE, nxt) end
`define WD_PUFF(x_, y_, z_, nxt)       begin P_SpawnPuff_x <= (x_); P_SpawnPuff_y <= (y_); P_SpawnPuff_z <= (z_); `CALL(S_P_SPAWNPUFF, nxt) end
`define WD_AIM(t_, a_, d_, nxt)        begin P_AimLineAttack_t1 <= (t_); P_AimLineAttack_angle <= (a_); P_AimLineAttack_distance <= (d_); `CALL(S_P_AIMLINEATTACK, nxt) end
`define WD_ZERO(a_, n_, nxt)           begin z_a <= (a_); z_n <= (n_); `CALL(S_ZERO, nxt) end
`define WD_WREC(ba_, n_, nxt)          begin w_wr_ba <= (ba_); w_wr_n <= (n_); `CALL(WB_WREC, nxt) end
`define WD_WPOS(l_, nxt)               begin wl_lump <= (l_); `CALL(S_WPOS, nxt) end

// ---------------------------------------------------------------- internal function arguments
    reg [31:0] P_BlockLinesIterator_x, P_BlockLinesIterator_y, P_BlockLinesIterator_cb;
    reg [31:0] PIT_CheckLine_ld, PIT_AddLineIntercepts_line, PIT_CheckThing_thing, PIT_StompThing_thing;
    reg [31:0] PIT_RadiusAttack_thing, PIT_ChangeSector_thing, PIT_AddThingIntercepts_mo;
    reg [31:0] P_TraverseIntercepts_cb, PTR_SlideTraverse_in, PTR_AimTraverse_in, PTR_ShootTraverse_in, PTR_UseTraverse_in;
    reg [31:0] P_PathTraverse_x1, P_PathTraverse_y1, P_PathTraverse_x2, P_PathTraverse_y2, P_PathTraverse_flags, P_PathTraverse_trav;
    reg [31:0] P_CrossSubsector_num, P_CrossBSPNode_bspnum, P_XYMovement_mo, P_ZMovement_mo, P_NightmareRespawn_mobj;

// ---------------------------------------------------------------- static world state (p_map.c / p_sight.c globals)
    reg [31:0] pstarts_seen, in_changesector, slidemo, bestslideline, bestslidefrac, tmxmove, tmymove;
    reg [31:0] shootthing, la_damage, shootz, aimslope, aim_topslope, aim_bottomslope, usething;
    reg [31:0] bombspot, bombsource, bombdamage, sightzstart, s_topslope, s_bottomslope;
    reg [31:0] strace_x, strace_y, strace_dx, strace_dy, t2x, t2y;

// ---------------------------------------------------------------- locals (generated list, one line per function)
    reg [287:0] w_wrec; reg [1:0] w_wr_off;
    wire [63:0] w_name = mapname(is_doom2, P_SetupLevel_episode, P_SetupLevel_map);   // 03 §3 step 5
//WORLD-LOCALS-BEGIN
    reg [31:0] w_pd_x;
    reg [31:0] w_ai_b, w_ai_dist, w_ai_f, w_ai_in, w_ai_li, w_ai_t, w_ai_th, w_ai_tts, w_ai_z, w_aic_frac, w_aic_ic, w_aic_isaline, w_aic_n, w_aic_ptr, w_al_ang, w_al_dist, w_al_h, w_al_mode, w_al_t1, w_al_x, w_al_x2, w_al_y, w_al_z, w_ali_ldx, w_ali_ldy, w_ali_line, w_ali_s1, w_ali_v1x, w_ali_v1y, w_ali_v2x, w_ali_v2y, w_ati_mo, w_ati_s1, w_ati_x, w_ati_x1, w_ati_x2, w_ati_y, w_ati_y1, w_ati_y2, w_bd_dmg, w_bd_th, w_bl_cb, w_bl_i, w_bl_line, w_bl_x, w_bl_y, w_bme_b, w_bme_w, w_bn_ldx, w_bn_ldy, w_bn_lx, w_bn_ly, w_bn_node, w_bn_num, w_bn_side, w_bt_cb, w_bt_mo, w_bt_x, w_bt_y, w_cl_b, w_cl_l, w_cl_ld, w_cl_ldx, w_cl_ldy, w_cl_lf, w_cl_p1, w_cl_p2, w_cl_r, w_cl_slope, w_cl_v1x, w_cl_v1y, w_cms_t, w_cms_th, w_cms_x, w_cms_y, w_cp_bx, w_cp_by, w_cp_mo, w_cp_sec, w_cp_x, w_cp_xh, w_cp_xl, w_cp_y, w_cp_yh, w_cp_yl, w_cs_b, w_cs_bc, w_cs_bf, w_cs_count, w_cs_f, w_cs_fc, w_cs_ff, w_cs_frac, w_cs_line, w_cs_s1, w_cs_seg, w_cs_v1x, w_cs_v1y, w_cs_v2x, w_cs_v2y, w_ct_bd, w_ct_src, w_ct_st, w_ct_tflags, w_ct_thing, w_ct_thz, w_ct_tz, w_ds_ldx, w_ds_ldy, w_ds_lx, w_ds_ly, w_ds_t, w_ds_x, w_ds_y, w_em_mo, w_hc_c, w_hc_h, w_hc_onfloor, w_hc_th, w_hc_x, w_hc_z, w_hs_da, w_hs_dx, w_hs_la, w_hs_len, w_hs_nl, w_hs_side, w_hs_x, w_iv_den, w_iv_dx1, w_iv_dx2, w_iv_dy1, w_iv_dy2, w_iv_num, w_iv_t, w_iv_x1, w_iv_x2, w_iv_y1, w_iv_y2, w_lo_b, w_lo_bc, w_lo_f, w_lo_fc, w_lo_ff, w_mt_mo, w_mt_t, w_mt_t2, w_nr_mo, w_nr_mobj, w_nr_t1, w_nr_t2, w_nr_type, w_nr_x, w_nr_y, w_pc_a, w_pc_mo, w_pc_th, w_pc_x, w_pc_y, w_pc_z, w_pcs_saved, w_pcs_sec, w_pcs_x, w_pcs_xh, w_pcs_y, w_pcs_yh, w_pcs_yl, w_pd_ldx, w_pd_ldy, w_pd_lx, w_pd_ly, w_pd_t, w_pd_y, w_pf_a, w_pf_th, w_pf_x, w_pf_y, w_pf_z, w_pis_n, w_pis_ndx, w_pis_ndy, w_pis_node, w_pis_nx, w_pis_ny, w_pis_side, w_pis_t, w_pol_ldx, w_pol_ldy, w_pol_lx, w_pol_ly, w_pol_t, w_pp_i, w_pp_mo, w_pp_mt, w_pp_p, w_pp_pn, w_pp_t, w_pr_dist, w_pr_dx, w_pr_dy, w_pr_th, w_ps_h, w_ps_in, w_ps_li, w_ps_x, w_pt_count, w_pt_flags, w_pt_mx, w_pt_mxs, w_pt_my, w_pt_mys, w_pt_part, w_pt_trav, w_pt_x1, w_pt_x2, w_pt_xint, w_pt_xstep, w_pt_xt1, w_pt_xt2, w_pt_y1, w_pt_y2, w_pt_yint, w_pt_ystep, w_pt_yt1, w_pt_yt2, w_ra_dmg, w_ra_spot, w_ra_src, w_ra_x, w_ra_xh, w_ra_xl, w_ra_y, w_ra_yh, w_ra_yl, w_rj_ba, w_rj_k, w_rm_fl, w_rm_mo, w_rm_q, w_rs_i, w_rs_mo, w_rs_q, w_rs_x, w_rs_y, w_rt_n, w_rt_p, w_rt_th, w_sh_b, w_sh_dist, w_sh_f, w_sh_frac, w_sh_in, w_sh_isline, w_sh_li, w_sh_t, w_sh_th, w_sh_x, w_sh_y, w_sh_z, w_sho_mo, w_sho_v, w_si_h, w_si_pnum, w_si_s1, w_si_s2, w_si_t1, w_si_t2, w_si_z2, w_sl_hit, w_sl_lx, w_sl_ly, w_sl_mo, w_sl_mx, w_sl_my, w_sl_nx, w_sl_ny, w_sl_px, w_sl_py, w_sl_r, w_sl_tx, w_sl_ty, w_sl_xx, w_sl_yy, w_smi_a, w_smi_an, w_smi_dest, w_smi_dist, w_smi_dx, w_smi_dy, w_smi_dz, w_smi_sp, w_smi_src, w_smi_t1, w_smi_t2, w_smi_th, w_smi_type, w_sms_chain, w_sms_mo, w_sms_state, w_smt_dst, w_smt_fl, w_smt_i, w_smt_mobj, w_smt_mode, w_smt_mt, w_smt_opt, w_smt_t, w_smt_type, w_spm_cz, w_spm_fz, w_spm_mo, w_spm_sec, w_spm_st, w_spm_type, w_spm_x, w_spm_y, w_spm_z, w_spp_an, w_spp_slope, w_spp_sp, w_spp_src, w_spp_t1, w_spp_t2, w_spp_t3, w_spp_th, w_spp_type, w_stp_bx, w_stp_by, w_stp_c, w_stp_fl, w_stp_h, w_stp_mo, w_stp_sec, w_stp_ss, w_stp_x, w_su_ba, w_su_bot, w_su_bs, w_su_buf, w_su_dx, w_su_dy, w_su_fs, w_su_gx, w_su_i, w_su_j, w_su_k, w_su_ld, w_su_lft, w_su_li, w_su_lump, w_su_n, w_su_r, w_su_rgt, w_su_s, w_su_sd, w_su_sn0, w_su_sn1, w_su_start, w_su_t, w_su_top, w_su_tot, w_su_x1, w_su_x2, w_su_y1, w_su_y2, w_sx_bd, w_sx_th, w_tf_i, w_tf_num, w_ti_cb, w_ti_count, w_ti_dist, w_ti_i, w_ti_in, w_tk_i, w_tm_fl, w_tm_h, w_tm_ld, w_tm_mo, w_tm_oldx, w_tm_oldy, w_tm_oside, w_tm_px, w_tm_side, w_tm_x, w_tm_y, w_tp_bx, w_tp_by, w_tp_mo, w_tp_sec, w_tp_x, w_tp_xh, w_tp_xl, w_tp_y, w_tp_yh, w_tp_yl, w_ul_ang, w_ul_x, w_ul_x2, w_ul_y, w_us_li, w_us_x, w_ut_bx, w_ut_by, w_ut_fl, w_ut_n, w_ut_p, w_wr_ba, w_wr_i, w_wr_n, w_xy_body, w_xy_fl, w_xy_fz, w_xy_mo, w_xy_mx, w_xy_my, w_xy_pl, w_xy_px, w_xy_py, w_xy_t, w_xy_xm, w_xy_ym, w_zm_cz, w_zm_delta, w_zm_dist, w_zm_dx, w_zm_fz, w_zm_h, w_zm_mo, w_zm_pl, w_zm_t, w_zm_tg, w_zm_z, w_zm_zpd_x;
//WORLD-LOCALS-END

// ---------------------------------------------------------------- state numbers (generated)
//WORLD-STATES-BEGIN
    localparam WB_WREC = 1100;   // 3 states
    localparam WB_BME = 1103;   // 3 states
    localparam WB_RJ = 1106;   // 2 states
    localparam WB_TF = 1108;   // 3 states
    localparam WB_SHO = 1111;   // 3 states
    localparam WB_IT = 1114;   // 2 states
    localparam WB_PIS = 1116;   // 10 states
    localparam WB_POLS = 1126;   // 7 states
    localparam WB_PODS = 1133;   // 3 states
    localparam WB_DS = 1136;   // 3 states
    localparam WB_IVEC = 1139;   // 8 states
    localparam WB_LO = 1147;   // 7 states
    localparam WB_UTP = 1154;   // 14 states
    localparam WB_STP = 1168;   // 24 states
    localparam WB_BLI = 1192;   // 10 states
    localparam WB_PCL = 1202;   // 27 states
    localparam WB_ALI = 1229;   // 17 states
    localparam WB_BTI = 1246;   // 7 states
    localparam WB_PCT = 1253;   // 41 states
    localparam WB_PST = 1294;   // 10 states
    localparam WB_PRA = 1304;   // 13 states
    localparam WB_PCS = 1317;   // 20 states
    localparam WB_ATI = 1337;   // 11 states
    localparam WB_AIC = 1348;   // 15 states
    localparam WB_TI = 1363;   // 8 states
    localparam WB_PSL = 1371;   // 22 states
    localparam WB_PAI = 1393;   // 38 states
    localparam WB_PSH = 1431;   // 75 states
    localparam WB_PU = 1506;   // 10 states
    localparam WB_PT = 1516;   // 21 states
    localparam WB_CP = 1537;   // 16 states
    localparam WB_TM = 1553;   // 25 states
    localparam WB_TP = 1578;   // 19 states
    localparam WB_SL = 1597;   // 58 states
    localparam WB_AL = 1655;   // 13 states
    localparam WB_UL = 1668;   // 8 states
    localparam WB_RA = 1676;   // 7 states
    localparam WB_HC = 1683;   // 16 states
    localparam WB_CS = 1699;   // 9 states
    localparam WB_CSS = 1708;   // 41 states
    localparam WB_BSP = 1749;   // 13 states
    localparam WB_SI = 1762;   // 19 states
    localparam WB_SMS = 1781;   // 13 states
    localparam WB_SPM = 1794;   // 33 states
    localparam WB_RM = 1827;   // 23 states
    localparam WB_EM = 1850;   // 13 states
    localparam WB_CMS = 1863;   // 13 states
    localparam WB_SMI = 1876;   // 35 states
    localparam WB_SPP = 1911;   // 25 states
    localparam WB_PF = 1936;   // 6 states
    localparam WB_BD = 1942;   // 6 states
    localparam WB_XY = 1948;   // 59 states
    localparam WB_ZM = 2007;   // 89 states
    localparam WB_NR = 2096;   // 38 states
    localparam WB_MT = 2134;   // 21 states
    localparam WB_SP = 2155;   // 30 states
    localparam WB_RS = 2185;   // 27 states
    localparam WB_RT = 2212;   // 10 states
    localparam WB_TK = 2222;   // 9 states
    localparam WB_SMT = 2231;   // 72 states
    localparam WB_SU = 2303;   // 261 states
    // last world state: 2563
//WORLD-STATES-END
