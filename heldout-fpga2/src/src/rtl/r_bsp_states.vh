// r_bsp_states.vh -- BSP walk (ch09 §5.1, explicit stack), R_Subsector, R_AddSprites, R_AddLine,
// solid/pass clipping, the box test.
            S_BSP: begin
                sp <= 0;
                if (numnodes == 0) begin rs_num <= 0; rsub_ret <= S_DP; st <= S_RSUB; end
                else begin cur <= numnodes - 1; st <= S_BSP1; end
            end
            S_BSP1: begin
                if (cur[15]) begin rs_num <= {17'd0, cur[14:0]}; rsub_ret <= S_BSPP; st <= S_RSUB; end
                else begin nd <= NODES_BASE + (cur[15:0] << 4); `MRD(NODES_BASE + (cur[15:0] << 4) + ND_X, S_BSP2) end
            end
            S_BSP2: begin pos_x <= viewx; pos_y <= viewy; pos_lx <= mrd; `MRD(nd + ND_Y, S_BSP3) end
            S_BSP3: begin pos_ly <= mrd; `MRD(nd + ND_DX, S_BSP4) end
            S_BSP4: begin pos_ldx <= mrd; `MRD(nd + ND_DY, S_BSP5) end
            S_BSP5: begin pos_ldy <= mrd; `CALL(S_POS, S_BSP6) end
            S_BSP6: begin
                if (sp == 4096) `RFATAL(8'h20)
                else begin
                    bstk[sp[11:0]] <= {rv0[0], cur[15:0]}; sp <= sp + 1;
                    `MRD(nd + (rv0[0] ? ND_CHILD1 : ND_CHILD0), S_BSP7)
                end
            end
            S_BSP7: begin cur <= mrd & 32'hFFFF; st <= S_BSP1; end
            S_BSPP: begin
                if (sp == 0) st <= S_DP;
                else begin bstk_q <= bstk[sp[11:0] - 1]; sp <= sp - 1; st <= S_BSPP1; end
            end
            S_BSPP1: begin
                nd <= NODES_BASE + (bstk_q[15:0] << 4); bb_other <= ~bstk_q[16];
                bb_box <= NODES_BASE + (bstk_q[15:0] << 4) + (bstk_q[16] ? ND_BBOX0 : ND_BBOX1);
                bbox_ret <= S_BSPP2; st <= S_BBOX;
            end
            S_BSPP2: begin
                if (rv0[0]) `MRD(nd + (bb_other ? ND_CHILD1 : ND_CHILD0), S_BSP7)
                else st <= S_BSPP;
            end

            // ---- R_Subsector (ch09 §5.1) ----
            // TODO(render-rtl): the "ss >= numsubsectors" fatal check needs numsubsectors in RPARAM.
            S_RSUB: `MRD(SSECS_BASE + (rs_num << 2) + SS_SECTOR, S_RSUB1)
            S_RSUB1: begin frontsector <= mrd; `MRD(SSECS_BASE + (rs_num << 2) + SS_NUMLINES, S_RSUB2) end
            S_RSUB2: begin rs_count <= mrd; `MRD(SSECS_BASE + (rs_num << 2) + SS_FIRSTLINE, S_RSUB3) end
            S_RSUB3: begin rs_first <= mrd; `MRD(frontsector + SEC_FLOORH, S_RSUB4) end
            S_RSUB4: begin fs_floorh <= mrd; `MRD(frontsector + SEC_CEILH, S_RSUB5) end
            S_RSUB5: begin fs_ceilh <= mrd; `MRD(frontsector + SEC_FLOORPIC, S_RSUB6) end
            S_RSUB6: begin fs_floorpic <= mrd; `MRD(frontsector + SEC_CEILPIC, S_RSUB7) end
            S_RSUB7: begin fs_ceilpic <= mrd; `MRD(frontsector + SEC_LIGHT, S_RSUB8) end
            S_RSUB8: begin
                fs_light <= mrd;
                if ($signed(fs_floorh) < $signed(viewz)) begin
                    fp_h <= fs_floorh; fp_pic <= fs_floorpic; fp_light <= mrd; findp_ret <= S_RSUB9; st <= S_FINDP;
                end else begin floorplane <= 8'hFF; st <= S_RSUB10; end
            end
            S_RSUB9: begin floorplane <= rv0[7:0]; st <= S_RSUB10; end
            S_RSUB10: begin
                if ($signed(fs_ceilh) > $signed(viewz) || fs_ceilpic == skyflat) begin
                    fp_h <= fs_ceilh; fp_pic <= fs_ceilpic; fp_light <= fs_light; findp_ret <= S_RSUB11; st <= S_FINDP;
                end else begin ceilingplane <= 8'hFF; st <= S_RSUB12; end
            end
            S_RSUB11: begin ceilingplane <= rv0[7:0]; st <= S_RSUB12; end
            // R_AddSprites (ch09 §8.1)
            S_RSUB12: `MRD(frontsector + SEC_RVALID, S_RSUB13)
            S_RSUB13: begin
                if (mrd == framecount) begin rs_i <= 0; st <= S_RSUB17; end
                else `MWR(frontsector + SEC_RVALID, framecount, S_RSUB14)
            end
            S_RSUB14: begin spritelight <= clamp15((asr(fs_light, 4)) + extralight); `MRD(frontsector + SEC_THINGLIST, S_RSUB15) end
            S_RSUB15: begin
                if (mrd == 0) begin rs_i <= 0; st <= S_RSUB17; end
                else begin th <= mrd; pspr_ret <= S_RSUB16; st <= S_PSPR; end
            end
            S_RSUB16: `MRD(th + MO_SNEXT, S_RSUB15)
            // segs of the subsector
            S_RSUB17: begin
                if (rs_i == rs_count) begin
                    if ($signed(newend) > 32) `RFATAL(8'h21)
                    else st <= rsub_ret;
                end else begin
                    curline <= SEGS_BASE + ((rs_first + rs_i) << 4); rs_i <= rs_i + 1;
                    addline_ret <= S_RSUB17; st <= S_ADDLINE;
                end
            end

            // ---- R_FindPlane (ch09 §6.1) fp_* -> rv0 ----
            S_FINDP: begin
                if (fp_pic == skyflat) begin fp_h <= 0; fp_light <= 0; end
                fi <= 0; st <= S_FINDP1;
            end
            S_FINDP1: begin
                if (fi == lastvisplane) begin
                    np_h <= fp_h; np_pic <= fp_pic; np_light <= fp_light; np_minx <= 320; np_maxx <= 32'hFFFFFFFF;
                    newp_ret <= findp_ret; st <= S_NEWP;
                end else begin vpi_q <= vpinfo[fi[6:0]]; st <= S_FINDP2; end
            end
            S_FINDP2: begin
                if (vpi_q[127:96] == fp_h && vpi_q[95:64] == fp_pic && vpi_q[63:32] == fp_light) begin rv0 <= fi; st <= findp_ret; end
                else begin fi <= fi + 1; st <= S_FINDP1; end
            end
            // new plane: rows of all columns empty (0xff)
            S_NEWP: begin
                if (lastvisplane == 128) `RFATAL(8'h22)
                else begin
                    vpinfo[lastvisplane[6:0]] <= {np_h, np_pic, np_light, np_minx[15:0], np_maxx[15:0]};
                    nv_base <= vbase(lastvisplane); ci <= 0; st <= S_NEWP1;
                end
            end
            S_NEWP1: begin
                vtop[nv_base + ci[8:0]] <= 8'hFF; vbot[nv_base + ci[8:0]] <= 8'h00;
                if (ci == 321) begin rv0 <= lastvisplane; lastvisplane <= lastvisplane + 1; st <= newp_ret; end
                else ci <= ci + 1;
            end
            // ---- R_CheckPlane (ch09 §6.1) cp_pi, cp_start, cp_stop -> rv0 ----
            S_CHKP: begin vpi_q <= vpinfo[cp_pi[6:0]]; st <= S_CHKP1; end
            S_CHKP1: begin
                if ($signed(cp_start) < $signed(sx16(vpi_q[31:16]))) begin cp_intrl <= sx16(vpi_q[31:16]); cp_unionl <= cp_start; cx <= sx16(vpi_q[31:16]); end
                else begin cp_unionl <= sx16(vpi_q[31:16]); cp_intrl <= cp_start; cx <= cp_start; end
                if ($signed(cp_stop) > $signed(sx16(vpi_q[15:0]))) begin cp_intrh <= sx16(vpi_q[15:0]); cp_unionh <= cp_stop; end
                else begin cp_unionh <= sx16(vpi_q[15:0]); cp_intrh <= cp_stop; end
                st <= S_CHKP2;
            end
            S_CHKP2: begin
                if ($signed(cx) > $signed(cp_intrh)) begin
                    vpinfo[cp_pi[6:0]] <= {vpi_q[127:32], cp_unionl[15:0], cp_unionh[15:0]};
                    rv0 <= cp_pi; st <= chkp_ret;
                end else begin vt_q <= vtop[cpi_base + cx + 1]; st <= S_CHKP3; end
            end
            S_CHKP3: begin
                if (vt_q != 8'hFF) begin
                    np_h <= vpi_q[127:96]; np_pic <= vpi_q[95:64]; np_light <= vpi_q[63:32];
                    np_minx <= cp_start; np_maxx <= cp_stop; newp_ret <= chkp_ret; st <= S_NEWP;
                end else begin cx <= cx + 1; st <= S_CHKP2; end
            end

            // ---- R_AddLine (ch09 §5.1) curline ----
            S_ADDLINE: `MRD(curline + SG_V1X, S_AL1)
            S_AL1: begin sg_v1x <= mrd; `MRD(curline + SG_V1Y, S_AL2) end
            S_AL2: begin sg_v1y <= mrd; `MRD(curline + SG_V2X, S_AL3) end
            S_AL3: begin sg_v2x <= mrd; `MRD(curline + SG_V2Y, S_AL4) end
            S_AL4: begin sg_v2y <= mrd; `PTOA(sg_v1x, sg_v1y, S_AL5) end
            S_AL5: begin al_a1 <= rv0; `PTOA(sg_v2x, sg_v2y, S_AL6) end
            S_AL6: begin
                if (al_a1 - rv0 >= 32'h80000000) st <= addline_ret;
                else begin
                    rw_angle1 <= al_a1; al_span <= al_a1 - rv0;
                    al_a1 <= al_a1 - viewangle; al_a2 <= rv0 - viewangle; st <= S_AL7;
                end
            end
            S_AL7: begin
                if (clip1(al_a1, al_span) == 33'h1FFFFFFFF) st <= addline_ret;
                else begin al_a1 <= clip1(al_a1, al_span); st <= S_AL8; end
            end
            S_AL8: begin
                if (clip2(al_a2, al_span) == 33'h1FFFFFFFF) st <= addline_ret;
                else begin al_a2 <= clip2(al_a2, al_span); st <= S_AL9; end
            end
            S_AL9: begin vatx_q <= vatx[al_a1p[30:19]]; st <= S_AL10; end
            S_AL10: begin al_x1 <= vatxc(vatx_q); vatx_q <= vatx[al_a2p[30:19]]; st <= S_AL11; end
            S_AL11: begin
                al_x2 <= vatxc(vatx_q);
                if (al_x1 == vatxc(vatx_q)) st <= addline_ret;
                else `MRD(curline + SG_BACKSEC, S_AL12)
            end
            S_AL12: begin
                backsector <= mrd;
                if (mrd == 0) st <= S_ALSOLID;
                else `MRD(mrd + SEC_FLOORH, S_AL13)
            end
            S_AL13: begin bs_floorh <= mrd; `MRD(backsector + SEC_CEILH, S_AL14) end
            S_AL14: begin bs_ceilh <= mrd; `MRD(backsector + SEC_FLOORPIC, S_AL15) end
            S_AL15: begin bs_floorpic <= mrd; `MRD(backsector + SEC_CEILPIC, S_AL16) end
            S_AL16: begin bs_ceilpic <= mrd; `MRD(backsector + SEC_LIGHT, S_AL17) end
            S_AL17: begin bs_light <= mrd; st <= S_AL18; end
            S_AL18: begin
                if ($signed(bs_ceilh) <= $signed(fs_floorh) || $signed(bs_floorh) >= $signed(fs_ceilh)) st <= S_ALSOLID;
                else if (bs_ceilh != fs_ceilh || bs_floorh != fs_floorh) st <= S_ALPASS;
                else if (bs_ceilpic == fs_ceilpic && bs_floorpic == fs_floorpic && bs_light == fs_light) `MRD(curline + SG_SIDE, S_AL19)
                else st <= S_ALPASS;
            end
            S_AL19: `MRD(mrd + SD_MIDTEX, S_AL20)
            S_AL20: begin if (mrd == 0) st <= addline_ret; else st <= S_ALPASS; end
            S_ALSOLID: begin cl_first <= al_x1; cl_last <= al_x2 - 1; csolid_ret <= addline_ret; st <= S_CSOLID; end
            S_ALPASS:  begin cl_first <= al_x1; cl_last <= al_x2 - 1; cpass_ret <= addline_ret; st <= S_CPASS; end

            // ---- R_ClipSolidWallSegment (ch09 §5.1) cl_first, cl_last ----
            S_CSOLID: begin cs_start <= 0; ss_q <= ssm[0]; st <= S_CS1; end
            S_CS1: begin
                if ($signed(ss_q[31:0]) < $signed(cl_first - 1)) begin ss_q <= ssm[cs_start[8:0] + 1]; cs_start <= cs_start + 1; end
                else begin s_first <= ss_q[63:32]; s_last <= ss_q[31:0]; st <= S_CS2; end
            end
            S_CS2: begin
                if ($signed(cl_first) < $signed(s_first)) begin
                    if ($signed(cl_last) < $signed(s_first - 1)) begin swr_start <= cl_first; swr_stop <= cl_last; swr_ret <= S_CS3; st <= S_SWR; end
                    else begin swr_start <= cl_first; swr_stop <= s_first - 1; swr_ret <= S_CS5; st <= S_SWR; end
                end else st <= S_CS6;
            end
            S_CS3: begin
                if ($signed(newend + 1) >= 296) `RFATAL(8'h23)
                else begin cs_next <= newend; newend <= newend + 1; st <= S_CS4; end
            end
            S_CS4: begin
                if (cs_next == cs_start) begin ssm[cs_next[8:0]] <= {cl_first, cl_last}; st <= csolid_ret; end
                else begin ss_q <= ssm[cs_next[8:0] - 1]; st <= S_CS4B; end
            end
            S_CS4B: begin ssm[cs_next[8:0]] <= ss_q; cs_next <= cs_next - 1; st <= S_CS4; end
            S_CS5: begin s_first <= cl_first; ssm[cs_start[8:0]] <= {cl_first, s_last}; st <= S_CS6; end
            S_CS6: begin
                if ($signed(cl_last) <= $signed(s_last)) st <= csolid_ret;
                else begin cs_next <= cs_start; n_last <= s_last; st <= S_CS7; end
            end
            S_CS7: begin ss_q <= ssm[cs_next[8:0] + 1]; st <= S_CS8; end
            S_CS8: begin
                n1 <= ss_q;
                if ($signed(cl_last) >= $signed(ss_q[63:32] - 1)) begin
                    swr_start <= n_last + 1; swr_stop <= ss_q[63:32] - 1; swr_ret <= S_CS9; st <= S_SWR;
                end else begin swr_start <= n_last + 1; swr_stop <= cl_last; swr_ret <= S_CS10; st <= S_SWR; end
            end
            S_CS9: begin
                cs_next <= cs_next + 1; n_last <= n1[31:0];
                if ($signed(cl_last) <= $signed(n1[31:0])) begin ssm[cs_start[8:0]] <= {s_first, n1[31:0]}; st <= S_CRUNCH; end
                else st <= S_CS7;
            end
            S_CS10: begin ssm[cs_start[8:0]] <= {s_first, cl_last}; st <= S_CRUNCH; end
            S_CRUNCH: begin if (cs_next == cs_start) st <= csolid_ret; else st <= S_CR1; end
            // kept mistake (ch09 §15): the copy goes one entry too far
            S_CR1: begin
                if (cs_next == newend) begin newend <= cs_start + 1; st <= csolid_ret; end
                else begin ss_q <= ssm[cs_next[8:0] + 1]; cs_next <= cs_next + 1; st <= S_CR2; end
            end
            S_CR2: begin ssm[cs_start[8:0] + 1] <= ss_q; cs_start <= cs_start + 1; st <= S_CR1; end

            // ---- R_ClipPassWallSegment (ch09 §5.1) ----
            S_CPASS: begin cs_start <= 0; ss_q <= ssm[0]; st <= S_CPA1; end
            S_CPA1: begin
                if ($signed(ss_q[31:0]) < $signed(cl_first - 1)) begin ss_q <= ssm[cs_start[8:0] + 1]; cs_start <= cs_start + 1; end
                else begin s_first <= ss_q[63:32]; s_last <= ss_q[31:0]; st <= S_CPA2; end
            end
            S_CPA2: begin
                if ($signed(cl_first) < $signed(s_first)) begin
                    if ($signed(cl_last) < $signed(s_first - 1)) begin swr_start <= cl_first; swr_stop <= cl_last; swr_ret <= cpass_ret; st <= S_SWR; end
                    else begin swr_start <= cl_first; swr_stop <= s_first - 1; swr_ret <= S_CPA3; st <= S_SWR; end
                end else st <= S_CPA3;
            end
            S_CPA3: begin
                if ($signed(cl_last) <= $signed(s_last)) st <= cpass_ret;
                else begin n_last <= s_last; st <= S_CPA4; end
            end
            S_CPA4: begin ss_q <= ssm[cs_start[8:0] + 1]; st <= S_CPA5; end
            S_CPA5: begin
                n1 <= ss_q;
                if ($signed(cl_last) >= $signed(ss_q[63:32] - 1)) begin
                    swr_start <= n_last + 1; swr_stop <= ss_q[63:32] - 1; swr_ret <= S_CPA6; st <= S_SWR;
                end else begin swr_start <= n_last + 1; swr_stop <= cl_last; swr_ret <= cpass_ret; st <= S_SWR; end
            end
            S_CPA6: begin
                cs_start <= cs_start + 1; n_last <= n1[31:0];
                if ($signed(cl_last) <= $signed(n1[31:0])) st <= cpass_ret; else st <= S_CPA4;
            end

            // ---- R_CheckBBox (ch09 §5.1 "Is a box visible?") bb_box -> rv0 ----
            S_BBOX: `MRD(bb_box, S_BB1)
            S_BB1: begin bb_t <= mrd; `MRD(bb_box + 1, S_BB2) end
            S_BB2: begin bb_b <= mrd; `MRD(bb_box + 2, S_BB3) end
            S_BB3: begin bb_l <= mrd; `MRD(bb_box + 3, S_BB4) end
            S_BB4: begin bb_r <= mrd; st <= S_BB5; end
            S_BB5: begin
                if (bb_pos == 4'd5) begin rv0 <= 1; st <= bbox_ret; end
                else begin
                    bb_cc <= checkcoord(bb_pos);
                    `PTOA(bbsel(bb_ccw[7:6]), bbsel(bb_ccw[5:4]), S_BB6)
                end
            end
            S_BB6: begin bb_a1 <= rv0 - viewangle; `PTOA(bbsel(bb_cc[3:2]), bbsel(bb_cc[1:0]), S_BB7) end
            S_BB7: begin
                if (bb_a1 - (rv0 - viewangle) >= 32'h80000000) begin rv0 <= 1; st <= bbox_ret; end
                else begin bb_a2 <= rv0 - viewangle; bb_span <= bb_a1 - (rv0 - viewangle); st <= S_BB8; end
            end
            S_BB8: begin
                if (clip1(bb_a1, bb_span) == 33'h1FFFFFFFF) begin rv0 <= 0; st <= bbox_ret; end
                else begin bb_a1 <= clip1(bb_a1, bb_span); st <= S_BB9; end
            end
            S_BB9: begin
                if (clip2(bb_a2, bb_span) == 33'h1FFFFFFFF) begin rv0 <= 0; st <= bbox_ret; end
                else begin bb_a2 <= clip2(bb_a2, bb_span); st <= S_BB10; end
            end
            S_BB10: begin vatx_q <= vatx[bb_a1p[30:19]]; st <= S_BB11; end
            S_BB11: begin bb_sx1 <= vatxc(vatx_q); vatx_q <= vatx[bb_a2p[30:19]]; st <= S_BB12; end
            S_BB12: begin
                if (bb_sx1 == vatxc(vatx_q)) begin rv0 <= 0; st <= bbox_ret; end
                else begin bb_sx2 <= vatxc(vatx_q) - 1; bi <= 0; ss_q <= ssm[0]; st <= S_BB13; end
            end
            S_BB13: begin
                if ($signed(ss_q[31:0]) < $signed(bb_sx2)) begin ss_q <= ssm[bi[8:0] + 1]; bi <= bi + 1; end
                else begin
                    rv0 <= ($signed(bb_sx1) >= $signed(ss_q[63:32]) && $signed(bb_sx2) <= $signed(ss_q[31:0])) ? 32'd0 : 32'd1;
                    st <= bbox_ret;
                end
            end
