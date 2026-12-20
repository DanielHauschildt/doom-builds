// r_core_states.vh -- renderer: command block, one-time tables, leaf helpers (ch02 math, byte fetch
// with the 1024-word texture cache, lump directory), R_ExecuteSetViewSize (ch09 §2, §3.1, §4, §6.2).
            // ---- command block (layout.vh RPARAM) ----
            S_CMD: `MRD(RPARAM_BASE + rp_i, S_CMD1)
            S_CMD1: begin
                case (rp_i[3:0])
                    4'd0:  rp_cmd <= mrd;
                    4'd1:  rp_player <= mrd;
                    4'd2:  rp_setblocks <= mrd;
                    4'd3:  rp_detail <= mrd;
                    4'd4:  skytex <= mrd;
                    4'd5:  skyflat <= mrd;
                    4'd6:  rp_colormaps <= mrd;
                    4'd8:  numnodes <= mrd;
                    4'd9:  isdoom2 <= mrd;
                    4'd10: firstflat <= mrd;
                    4'd11: rp_arg0 <= mrd;
                    4'd12: rp_arg1 <= mrd;
                    default: ;
                endcase
                if (rp_i == 12) begin ci <= 0; st <= S_CCLR; end
                else begin rp_i <= rp_i + 1; st <= S_CMD; end
                if (rp_i == 0 && mrd >= 32'd5) st <= S_RA0;          // automap commands (r_am_states.vh)
            end
            // texture cache: invalidate at every command (the source bytes never change, this is only
            // insurance against stale contents after reset)
            S_CCLR: begin ctag[ci[9:0]] <= 16'd0; if (ci == 1023) st <= S_WADDIR; else ci <= ci + 1; end
            S_WADDIR: `R32(32'd8, S_WADDIR1)
            S_WADDIR1: begin
                wad_dir <= r32_q;
                if (!cm_valid || cm_ba != rp_colormaps) begin ci <= 0; st <= S_CMAP; end
                else st <= S_INITDZ;
            end
            // R_Init: copy of COLORMAP (34 x 256 bytes)
            S_CMAP: `GB(rp_colormaps + ci, S_CMAP1)
            S_CMAP1: begin
                cmaps[ci[13:0]] <= gb;
                if (ci == 8703) begin cm_valid <= 1'b1; cm_ba <= rp_colormaps; st <= S_INITDZ; end
                else begin ci <= ci + 1; st <= S_CMAP; end
            end
            // ch09 §4 floor light table: zlight[i][j] = startmap(i) - (160/(j+1))/2, kept as dz[j]
            S_INITDZ: if (inited) st <= S_SIZECHK; else begin ci <= 0; st <= S_DZ1; end
            S_DZ1: `DIVS(64'd160, ci + 1, S_DZ2)
            S_DZ2: begin
                dz[ci[6:0]] <= div_q[8:1];
                if (ci == 127) begin inited <= 1'b1; st <= S_SIZECHK; end
                else begin ci <= ci + 1; st <= S_DZ1; end
            end
            S_SIZECHK: begin
                if (!size_valid || rp_setblocks != cur_setblocks || rp_detail != cur_detail) st <= S_SVS;
                else st <= S_DISPATCH;
            end
            S_DISPATCH: begin
                case (rp_cmd)
                    32'd0: st <= S_RPV;
                    32'd1: st <= S_DVB;
                    32'd2: begin ve_ofs <= rp_arg0; ve_cnt <= rp_arg1; ve_ret <= S_DONE; st <= S_VE; end
                    32'd3: begin fy <= 0; fx <= 0; st <= S_FF; end                // 10 §6.1 flat behind the finale text
                    32'd4: begin bp_i <= 0; st <= S_PCOL; end                      // 10 §6.2 columns of a picture
                    default: st <= S_DONE;
                endcase
            end

            // ---- FixedDiv (ch02 §3) -> rv0 (leaf) ----
            S_FIXEDDIV: begin
                if ((asr(fsize(fd_a), 14)) >= $signed(fsize(fd_b))) begin
                    rv0 <= (fd_a[31] ^ fd_b[31]) ? 32'h80000000 : 32'h7FFFFFFF; st <= call_ret;
                end else `DIVS({{16{fd_a[31]}}, fd_a, 16'd0}, fd_b, S_FIXEDDIV1)
            end
            S_FIXEDDIV1: begin rv0 <= div_q[31:0]; st <= call_ret; end
            // ---- R_PointToAngle2(viewx, viewy, pa_x2, pa_y2) (ch02 §5) -> rv0 (leaf) ----
            S_PTOA: begin pa_x <= pa_x2 - viewx; pa_y <= pa_y2 - viewy; st <= S_PTOA1; end
            S_PTOA1: begin
                if (pa_x == 0 && pa_y == 0) begin rv0 <= 0; st <= call_ret; end
                else begin
                    pa_oct <= {pa_x[31], pa_y[31], ($signed(fsize(pa_x)) > $signed(fsize(pa_y)))};
                    pa_x <= fsize(pa_x); pa_y <= fsize(pa_y);
                    st <= S_PTOA2;
                end
            end
            S_PTOA2: begin
                if ((pa_oct[0] ? pa_x : pa_y) < 32'd512) begin pa_s <= 2048; st <= S_PTOA4; end
                else `DIVS({32'd0, ((pa_oct[0] ? pa_y : pa_x) << 3)}, ((pa_oct[0] ? pa_x : pa_y) >> 8), S_PTOA3)
            end
            S_PTOA3: begin pa_s <= (div_q > 64'd2048) ? 32'd2048 : div_q[31:0]; st <= S_PTOA4; end
            S_PTOA4: begin atan_q <= atan_rom[pa_s[11:0]]; st <= S_PTOA5; end
            S_PTOA5: begin
                case (pa_oct)
                    3'b001: rv0 <= atan_q;
                    3'b000: rv0 <= 32'h40000000 - 1 - atan_q;
                    3'b011: rv0 <= 32'd0 - atan_q;
                    3'b010: rv0 <= 32'hC0000000 + atan_q;
                    3'b101: rv0 <= 32'h80000000 - 1 - atan_q;
                    3'b100: rv0 <= 32'h40000000 + atan_q;
                    3'b111: rv0 <= 32'h80000000 + atan_q;
                    3'b110: rv0 <= 32'hC0000000 - 1 - atan_q;
                endcase
                st <= call_ret;
            end
            // ---- point_on_side (ch05 §1.3) pos_* -> rv0 (leaf) ----
            S_POS: begin
                if (pos_ldx == 0) begin
                    rv0 <= ($signed(pos_x) <= $signed(pos_lx)) ? ($signed(pos_ldy) > 0) : ($signed(pos_ldy) < 0); st <= call_ret;
                end else if (pos_ldy == 0) begin
                    rv0 <= ($signed(pos_y) <= $signed(pos_ly)) ? ($signed(pos_ldx) < 0) : ($signed(pos_ldx) > 0); st <= call_ret;
                end else begin pos_dx <= pos_x - pos_lx; pos_dy <= pos_y - pos_ly; st <= S_POS1; end
            end
            S_POS1: begin
                if ((pos_ldy ^ pos_ldx ^ pos_dx ^ pos_dy) & 32'h80000000) begin
                    rv0 <= (pos_ldy[31] ^ pos_dx[31]) ? 32'd1 : 32'd0; st <= call_ret;
                end else begin mul_a <= asr(pos_ldy, 16); mul_b <= pos_dx; st <= S_POS2; end
            end
            S_POS2: begin pos_left <= `FIXMUL; mul_a <= pos_dy; mul_b <= asr(pos_ldx, 16); st <= S_POS3; end
            S_POS3: begin rv0 <= ($signed(`FIXMUL) < $signed(pos_left)) ? 32'd0 : 32'd1; st <= call_ret; end

            // ---- byte fetch through the cache: gb_a -> gb, returns to gb_ret ----
            S_GB: begin cq <= cdat[gb_a[11:2]]; tq <= ctag[gb_a[11:2]]; st <= S_GB1; end
            S_GB1: begin
                if (tq == {1'b1, gb_a[26:12]}) begin gb <= bsel(cq, gb_a[1:0]); st <= gb_ret; end
                else begin m_req <= 1'b1; m_we <= 1'b0; m_addr <= gb_a[26:2]; st <= S_GB2; end
            end
            S_GB2: if (m_ack) begin
                m_req <= 1'b0; cdat[gb_a[11:2]] <= m_rdata; ctag[gb_a[11:2]] <= {1'b1, gb_a[26:12]};
                gb <= bsel(m_rdata, gb_a[1:0]); st <= gb_ret;
            end
            // ---- R32: little-endian 32-bit value at byte address r32_a -> r32_q (leaf) ----
            S_R32: begin r32_k <= 0; `GB(r32_a, S_R32_1) end
            S_R32_1: begin
                r32_q <= {gb, r32_q[31:8]};
                if (r32_k == 3) st <= call_ret;
                else begin r32_k <= r32_k + 1; `GB(r32_a + r32_k + 1, S_R32_1) end
            end
            // ---- W_LumpPos / W_LumpLen of li_lump -> li_pos, li_len ----
            S_LINFO: `R32(wad_dir + (li_lump << 4), S_LINFO1)
            S_LINFO1: begin li_pos <= r32_q; `R32(wad_dir + (li_lump << 4) + 4, S_LINFO2) end
            S_LINFO2: begin li_len <= r32_q; st <= li_ret; end

            // ---- R_ExecuteSetViewSize (ch09 §2) ----
            S_SVS: begin
                cur_setblocks <= rp_setblocks; cur_detail <= rp_detail; size_valid <= 1'b1;
                if (rp_setblocks == 11) begin scaledviewwidth <= 320; viewheight <= 200; st <= S_SVS2; end
                else begin scaledviewwidth <= rp_setblocks << 5; `DIVS({32'd0, rp_setblocks * 168}, 32'd10, S_SVS1) end
            end
            S_SVS1: begin viewheight <= div_q[31:0] & 32'hFFFFFFF8; st <= S_SVS2; end
            S_SVS2: begin detailshift <= rp_detail[0]; viewwidth <= scaledviewwidth >> rp_detail[0]; st <= S_SVS3; end
            S_SVS3: begin
                centery <= viewheight >> 1; centerx <= viewwidth >> 1;
                viewwindowx <= (320 - scaledviewwidth) >> 1;
                viewwindowy <= (scaledviewwidth == 320) ? 0 : (asr(168 - viewheight, 1));
                st <= S_SVS4;
            end
            S_SVS4: begin
                centerxfrac <= centerx << 16; centeryfrac <= centery << 16; projection <= centerx << 16;
                trig_q <= trig_rom[3072]; st <= S_SVS5;
            end
            // ch09 §3.1 init_texture_mapping
            S_SVS5: `FDIV(centerxfrac, trig_q, S_SVS6)
            S_SVS6: begin focal <= rv0; ci <= 0; st <= S_TM1; end
            S_TM1: begin trig_q <= trig_rom[ci[11:0]]; st <= S_TM2; end
            S_TM2: begin
                if ($signed(trig_q) > 131072) begin vatx[ci[11:0]] <= 16'hFFFF; st <= S_TMN; end
                else if ($signed(trig_q) < -131072) begin vatx[ci[11:0]] <= viewwidth + 1; st <= S_TMN; end
                else begin mul_a <= trig_q; mul_b <= focal; st <= S_TM3; end
            end
            S_TM3: begin vatx[ci[11:0]] <= tmclamp(asr(centerxfrac - `FIXMUL + 32'd65535, 16)); st <= S_TMN; end
            S_TMN: begin if (ci == 4095) begin ci <= viewwidth; ti <= 0; st <= S_TM5; end else begin ci <= ci + 1; st <= S_TM1; end end
            // xtoviewangle: x from viewwidth down to 0, the index only grows (the table falls)
            S_TM5: begin vatx_q <= vatx[ti[11:0]]; st <= S_TM6; end
            S_TM6: begin
                if ($signed({{16{vatx_q[15]}}, vatx_q}) > $signed(ci)) begin ti <= ti + 1; st <= S_TM5; end
                else begin
                    xtva[ci[8:0]] <= (ti << 19) - 32'h40000000;
                    if (ci == 0) begin clipangle <= (ti << 19) - 32'h40000000; st <= S_SVS7; end
                    else begin ci <= ci - 1; st <= S_TM5; end
                end
            end
            // ch09 §11 weapon scale
            S_SVS7: `DIVS({32'd0, viewwidth << 16}, 32'd320, S_SVS8)
            S_SVS8: begin pspritescale <= div_q[31:0]; `DIVS(64'd20971520, viewwidth, S_SVS9) end
            S_SVS9: begin pspriteiscale <= div_q[31:0]; ci <= 0; st <= S_SVS10; end
            S_SVS10: begin clipmem[ci[14:0]] <= viewheight[15:0]; st <= S_SVS11; end
            S_SVS11: begin
                clipmem[320 + ci[14:0]] <= 16'hFFFF;
                if (ci == 319) begin ci <= 0; st <= S_YS1; end else begin ci <= ci + 1; st <= S_SVS10; end
            end
            // ch09 §6.2 distance factor per row
            S_YS1: begin
                if (ci == viewheight) begin ci <= 0; st <= S_DS1; end
                else `FDIV((((viewwidth << detailshift) >> 1) << 16), fsize(((ci - (viewheight >> 1)) << 16) + 32'd32768), S_YS2)
            end
            S_YS2: begin yslope[ci[7:0]] <= rv0; ci <= ci + 1; st <= S_YS1; end
            S_DS1: begin
                if (ci == viewwidth) begin ci <= 0; st <= S_SL1; end
                else begin xtva_q <= xtva[ci[8:0]]; st <= S_DS2; end
            end
            S_DS2: begin trig_q <= trig_rom[14'd6144 + xtva_q[31:19]]; st <= S_DS3; end
            S_DS3: `FDIV(32'd65536, fsize(trig_q), S_DS4)
            S_DS4: begin distscale[ci[8:0]] <= rv0; ci <= ci + 1; st <= S_DS1; end
            // ch09 §4 wall/object light: scalelight[i][j] = startmap(i) - j*320/scaledwidth/2, kept as dsl[j]
            S_SL1: `DIVS({32'd0, (ci << 8) + (ci << 6)}, (viewwidth << detailshift), S_SL2)
            S_SL2: begin
                dsl[ci[5:0]] <= div_q[8:1];
                if (ci == 47) st <= S_DISPATCH; else begin ci <= ci + 1; st <= S_SL1; end
            end
