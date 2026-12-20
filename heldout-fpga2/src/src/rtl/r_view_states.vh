// r_view_states.vh -- R_RenderPlayerView setup (R_SetupFrame, clear, ch09 §3, §13), border and
// "video erase" (ch09 §14.1, R_FillBackScreen into XM at RSCRATCH_BASE as 320x200 bytes).
            S_RPV: `MRD(rp_player + P_MO, S_RPV1)
            S_RPV1: begin mo <= mrd; `MRD(mrd + MO_X, S_RPV2) end
            S_RPV2: begin viewx <= mrd; `MRD(mo + MO_Y, S_RPV3) end
            S_RPV3: begin viewy <= mrd; `MRD(mo + MO_ANGLE, S_RPV4) end
            S_RPV4: begin viewangle <= mrd; `MRD(rp_player + P_EXTRALIGHT, S_RPV5) end
            S_RPV5: begin extralight <= mrd; `MRD(rp_player + P_VIEWZ, S_RPV6) end
            S_RPV6: begin viewz <= mrd; trig_q <= trig_rom[14'd4096 + viewangle[31:19]]; st <= S_RPV7; end
            S_RPV7: begin viewsin <= trig_q; trig_q <= trig_rom[14'd6144 + viewangle[31:19]]; st <= S_RPV8; end
            S_RPV8: begin viewcos <= trig_q; `MRD(rp_player + P_FIXEDCMAP, S_RPV9) end
            S_RPV9: begin
                fixedcmap <= mrd; framecount <= framecount + 1;
                ssm[0] <= {32'h80000001, 32'hFFFFFFFF}; st <= S_RPV10;
            end
            S_RPV10: begin ssm[1] <= {viewwidth, 32'h7FFFFFFF}; newend <= 2; ds_n <= 0; ci <= 0; st <= S_CLP1; end
            // clear_planes (ch09 §6)
            S_CLP1: begin
                floorclip[ci[8:0]] <= viewheight[15:0]; ceilingclip[ci[8:0]] <= 16'hFFFF;
                if (ci + 1 >= viewwidth) st <= S_CLP2; else ci <= ci + 1;
            end
            S_CLP2: begin
                lastvisplane <= 0; lastopening <= OPENINGS0;
                trig_q <= trig_rom[14'd6144 + vang_m90[31:19]]; st <= S_CLP3;
            end
            S_CLP3: `FDIV(trig_q, centerxfrac, S_CLP4)
            S_CLP4: begin basexscale <= rv0; trig_q <= trig_rom[14'd4096 + vang_m90[31:19]]; st <= S_CLP5; end
            S_CLP5: `FDIV(trig_q, centerxfrac, S_CLP6)
            S_CLP6: begin baseyscale <= 32'd0 - rv0; num_vissprites <= 0; st <= S_BSP; end

            // ---- R_DrawViewBorder (ch09 §14.1) ----
            S_DVB: begin
                if (scaledviewwidth == 320) st <= S_DONE;
                else begin vb_top <= (168 - viewheight) >> 1; vb_side <= (320 - scaledviewwidth) >> 1; st <= S_DVB1; end
            end
            S_DVB1: begin ve_ofs <= 0; ve_cnt <= vb_top * 320 + vb_side; ve_ret <= S_DVB2; st <= S_VE; end
            S_DVB2: begin ve_ofs <= (viewheight + vb_top) * 320 - vb_side; ve_cnt <= vb_top * 320 + vb_side; ve_ret <= S_DVB3; st <= S_VE; end
            S_DVB3: begin vb_ofs <= vb_top * 320 + 320 - vb_side; vb_i <= 1; st <= S_DVB4; end
            S_DVB4: begin
                if ($signed(vb_i) >= $signed(viewheight)) st <= S_DONE;
                else begin ve_ofs <= vb_ofs; ve_cnt <= vb_side << 1; ve_ret <= S_DVB5; st <= S_VE; end
            end
            S_DVB5: begin vb_ofs <= vb_ofs + 320; vb_i <= vb_i + 1; st <= S_DVB4; end

            // ---- R_VideoErase(ve_ofs, ve_cnt) ----
            S_VE: begin
                if (bg_key != bgkey_now) begin fbs_ret <= S_VE1; st <= S_FBS; end
                else st <= S_VE1;
            end
            S_VE1: begin
                if ($signed(ve_ofs) < 0 || $signed(ve_cnt) <= 0 || $signed(ve_ofs + ve_cnt) > 64000) st <= ve_ret;
                else begin ve_i <= 0; ve_a <= ve_ofs; st <= S_VE2; end
            end
            S_VE2: begin
                if (ve_i == ve_cnt) st <= ve_ret;
                else if (ve_i == 0 || ve_a[1:0] == 2'd0) `MRD(RSCRATCH_BASE + (ve_a >> 2), S_VE3)
                else st <= S_VE3;
            end
            S_VE3: begin
                fb_we <= 1'b1; fb_addr <= ve_a[15:0]; fb_wdata <= bsel(mrd, ve_a[1:0]);
                ve_a <= ve_a + 1; ve_i <= ve_i + 1; st <= S_VE2;
            end

            // ---- R_FillBackScreen (ch09 §14.1) ----
            S_FBS: begin
                bg_key <= bgkey_now;
                if (bg_key == 32'hFFFFFFFF) begin ci <= 0; st <= S_FBZ; end   // first use: buffer starts at 0
                else st <= S_FBS1;
            end
            S_FBZ: begin
                if (ci == 16000) st <= S_FBS1;
                else begin ci <= ci + 1; `MWR(RSCRATCH_BASE + ci, 32'd0, S_FBZ) end
            end
            S_FBS1: begin
                if (scaledviewwidth == 320) st <= fbs_ret;
                else if (!names_found) begin nl_ret <= S_FBS2; st <= S_NL; end
                else st <= S_FBS2;
            end
            S_FBS2: begin fy <= 0; fx <= 0; fk <= 0; st <= S_FBS3; end
            S_FBS3: `GB((isdoom2 != 0 ? lp_pos[0] : lp_pos[1]) + ((fy & 63) << 6) + ((fx + fk) & 63), S_FBS4)
            S_FBS4: begin
                fword <= {gb, fword[31:8]};
                if (fk == 3) begin fk <= 0; st <= S_FBS5; end
                else begin fk <= fk + 1; st <= S_FBS3; end
            end
            S_FBS5: begin
                if (fx == 316) begin fx <= 0; fy <= fy + 1; end else fx <= fx + 4;
                `MWR(RSCRATCH_BASE + ((fy * 320 + fx) >> 2), fword, S_FBS6)
            end
            S_FBS6: begin if (fy == 168) begin bp_phase <= 0; bp_i <= 0; st <= S_FBP; end else st <= S_FBS3; end
            // the frame pieces, in the order of the C model
            S_FBP: begin
                bp_ret <= S_FBP;
                case (bp_phase)
                    4'd0: if ($signed(bp_i) < $signed(scaledviewwidth)) begin bp_x <= viewwindowx + bp_i; bp_y <= viewwindowy - 8; bp_pb <= lp_pos[2]; bp_i <= bp_i + 8; st <= S_BP; end
                          else begin bp_phase <= 1; bp_i <= 0; end
                    4'd1: if ($signed(bp_i) < $signed(scaledviewwidth)) begin bp_x <= viewwindowx + bp_i; bp_y <= viewwindowy + viewheight; bp_pb <= lp_pos[3]; bp_i <= bp_i + 8; st <= S_BP; end
                          else begin bp_phase <= 2; bp_i <= 0; end
                    4'd2: if ($signed(bp_i) < $signed(viewheight)) begin bp_x <= viewwindowx - 8; bp_y <= viewwindowy + bp_i; bp_pb <= lp_pos[4]; bp_i <= bp_i + 8; st <= S_BP; end
                          else begin bp_phase <= 3; bp_i <= 0; end
                    4'd3: if ($signed(bp_i) < $signed(viewheight)) begin bp_x <= viewwindowx + scaledviewwidth; bp_y <= viewwindowy + bp_i; bp_pb <= lp_pos[5]; bp_i <= bp_i + 8; st <= S_BP; end
                          else begin bp_phase <= 4; bp_i <= 0; end
                    4'd4: begin bp_x <= viewwindowx - 8; bp_y <= viewwindowy - 8; bp_pb <= lp_pos[6]; bp_phase <= 5; st <= S_BP; end
                    4'd5: begin bp_x <= viewwindowx + scaledviewwidth; bp_y <= viewwindowy - 8; bp_pb <= lp_pos[7]; bp_phase <= 6; st <= S_BP; end
                    4'd6: begin bp_x <= viewwindowx - 8; bp_y <= viewwindowy + viewheight; bp_pb <= lp_pos[8]; bp_phase <= 7; st <= S_BP; end
                    4'd7: begin bp_x <= viewwindowx + scaledviewwidth; bp_y <= viewwindowy + viewheight; bp_pb <= lp_pos[9]; bp_phase <= 8; st <= S_BP; end
                    default: st <= fbs_ret;
                endcase
            end
            // draw_patch_to(backscreen, bp_x, bp_y, bp_pb): ch09 §1.2, strips clipped at the screen end
            S_BP: `R32(bp_pb, S_BP1)
            S_BP1: begin bp_w <= sx16(r32_q[15:0]); bp_h <= sx16(r32_q[31:16]); `R32(bp_pb + 4, S_BP2) end
            S_BP2: begin bp_y <= bp_y - sx16(r32_q[31:16]); bp_x <= bp_x - sx16(r32_q[15:0]); st <= S_BP3; end
            S_BP3: begin
                if ($signed(bp_x) < 0 || $signed(bp_x + bp_w) > 320 || $signed(bp_y) < 0 || $signed(bp_y + bp_h) > 200) `RFATAL(8'h51)
                else begin bp_col <= 0; st <= S_BP4; end
            end
            S_BP4: begin
                if ($signed(bp_col) >= $signed(bp_w)) st <= bp_ret;
                else `R32(bp_pb + 8 + (bp_col << 2), S_BP5)
            end
            S_BP5: begin bp_post <= bp_pb + r32_q; st <= S_BP6; end
            S_BP6: `GB(bp_post, S_BP7)
            S_BP7: begin
                if (gb == 8'hFF) begin bp_col <= bp_col + 1; st <= S_BP4; end
                else begin bp_p <= (bp_y + gb) * 320 + bp_x + bp_col; `GB(bp_post + 1, S_BP8) end
            end
            S_BP8: begin bp_len <= gb; bp_k <= 0; st <= S_BP9; end
            S_BP9: begin
                if (bp_k == bp_len) begin bp_post <= bp_post + bp_len + 4; st <= S_BP6; end
                else `GB(bp_post + 3 + bp_k, S_BP10)
            end
            S_BP10: begin
                bp_wba <= (RSCRATCH_BASE << 2) + bp_p;
                if ($signed(bp_p) < 64000) st <= S_BP11; else begin bp_p <= bp_p + 320; bp_k <= bp_k + 1; st <= S_BP9; end
            end
            S_BP11: begin bp_p <= bp_p + 320; bp_k <= bp_k + 1; `MWRB(bp_wba, gb, S_BP9) end

            // ---- lump names of the border pieces (W_GetNumForName: last lump with the name) ----
            S_NL: `R32(32'd4, S_NL0)
            S_NL0: begin nl_l <= r32_q - 1; nl_found <= 10'd0; st <= S_NL1; end
            S_NL1: begin
                if ($signed(nl_l) < 0) begin
                    if (nl_found[9:2] != 8'hFF || !(isdoom2 != 0 ? nl_found[0] : nl_found[1])) `RFATAL(8'h50)
                    else begin nl_t <= 0; st <= S_NL5; end
                end else begin nl_k <= 0; nl_z <= 1'b0; st <= S_NL2; end
            end
            S_NL2: `GB(wad_dir + (nl_l << 4) + 8 + nl_k, S_NL3)
            S_NL3: begin
                nl_name <= {upc((nl_z || gb == 8'd0) ? 8'd0 : gb), nl_name[63:8]};
                if (gb == 8'd0) nl_z <= 1'b1;
                if (nl_k == 7) st <= S_NL4; else begin nl_k <= nl_k + 1; st <= S_NL2; end
            end
            S_NL4: begin
                for (nl_j = 0; nl_j < 10; nl_j = nl_j + 1)
                    if (!nl_found[nl_j] && nl_name == bname(nl_j)) begin nl_found[nl_j] <= 1'b1; lp_lump[nl_j] <= nl_l; end
                nl_l <= nl_l - 1; st <= S_NL1;
            end
            S_NL5: begin
                if (nl_t == 10) begin names_found <= 1'b1; st <= nl_ret; end
                else if (!nl_found[nl_t]) begin nl_t <= nl_t + 1; end
                else begin li_lump <= lp_lump[nl_t]; li_ret <= S_NL6; st <= S_LINFO; end
            end
            S_NL6: begin lp_pos[nl_t] <= li_pos; nl_t <= nl_t + 1; st <= S_NL5; end

            // ---- RP_CMD 3: the whole screen in 64x64 tiles of the flat at byte address RP_ARG0 (10 §6.1) ----
            S_FF: `GB(rp_arg0 + ((fy & 63) << 6) + (fx & 63), S_FF1)
            S_FF1: begin
                fb_we <= 1'b1; fb_addr <= fy * 320 + fx; fb_wdata <= gb;
                if (fx == 319) begin fx <= 0; fy <= fy + 1; st <= (fy == 199) ? S_DONE : S_FF; end
                else begin fx <= fx + 1; st <= S_FF; end
            end
            // ---- RP_CMD 4: columns of the picture at RP_ARG0, offsets ignored (10 §6.2):
            //      RP_ARG1 = {count[29:20], first picture column[19:10], first screen column[9:0]} ----
            S_PCOL: begin
                if (bp_i == rp_arg1[29:20]) st <= S_DONE;
                else `R32(rp_arg0 + 8 + ((rp_arg1[19:10] + bp_i) << 2), S_PCOL1)
            end
            S_PCOL1: begin bp_post <= rp_arg0 + r32_q; st <= S_PCOL2; end
            S_PCOL2: `GB(bp_post, S_PCOL3)
            S_PCOL3: begin
                if (gb == 8'hFF) begin bp_i <= bp_i + 1; st <= S_PCOL; end
                else begin bp_p <= gb * 320 + rp_arg1[9:0] + bp_i; `GB(bp_post + 1, S_PCOL4) end
            end
            S_PCOL4: begin bp_len <= gb; bp_k <= 0; st <= S_PCOL5; end
            S_PCOL5: begin
                if (bp_k == bp_len) begin bp_post <= bp_post + bp_len + 4; st <= S_PCOL2; end
                else `GB(bp_post + 3 + bp_k, S_PCOL6)
            end
            S_PCOL6: begin
                if (bp_p < 64000) begin fb_we <= 1'b1; fb_addr <= bp_p[15:0]; fb_wdata <= gb; end
                bp_p <= bp_p + 320; bp_k <= bp_k + 1; st <= S_PCOL5;
            end
