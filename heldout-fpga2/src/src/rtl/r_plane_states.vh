// r_plane_states.vh -- R_DrawPlanes (ch09 §6.2, sky §6.3), R_MakeSpans, R_MapPlane.
            S_DP: begin
                if ($signed(lastopening - OPENINGS0) > 20480) `RFATAL(8'h24)
                else begin dp_i <= 0; st <= S_DP1; end
            end
            S_DP1: begin
                if (dp_i == lastvisplane) st <= S_DM;
                else begin vpi_q <= vpinfo[dp_i[6:0]]; st <= S_DP2; end
            end
            S_DP2: begin
                dp_h <= vpi_q[127:96]; dp_pic <= vpi_q[95:64]; dp_light <= vpi_q[63:32];
                dp_minx <= sx16(vpi_q[31:16]); dp_maxx <= sx16(vpi_q[15:0]); dp_base <= vbase(dp_i);
                if ($signed(sx16(vpi_q[31:16])) > $signed(sx16(vpi_q[15:0]))) begin dp_i <= dp_i + 1; st <= S_DP1; end
                else if (vpi_q[95:64] == skyflat) begin
                    dc_iscale <= asr(pspriteiscale, detailshift); dc_cmap <= 8'd0;
                    dc_texturemid <= 32'h00640000; dc_tr <= 2'd0;
                    `MRD(TEXINFO_BASE + (skytex << 4) + TX_WIDTHMASK, S_SKY0)
                end else st <= S_DPF1;
            end
            // sky (ch09 §6.3)
            S_SKY0: begin gc_mask <= mrd; `MRD(TEXINFO_BASE + (skytex << 4) + TX_COLS, S_SKY0B) end
            S_SKY0B: begin gc_cols <= mrd; dp_x <= dp_minx; st <= S_SKY1; end
            S_SKY1: begin
                if ($signed(dp_x) > $signed(dp_maxx)) begin dp_i <= dp_i + 1; st <= S_DP1; end
                else begin vt_q <= vtop[dp_base + dp_x + 1]; vb_q <= vbot[dp_base + dp_x + 1]; st <= S_SKY2; end
            end
            S_SKY2: begin
                if (vt_q <= vb_q) begin xtva_q <= xtva[dp_x[8:0]]; st <= S_SKY3; end
                else begin dp_x <= dp_x + 1; st <= S_SKY1; end
            end
            S_SKY3: begin
                dc_yl <= {24'd0, vt_q}; dc_yh <= {24'd0, vb_q}; dc_x <= dp_x;
                gc_col <= (viewangle + xtva_q) >> 22; gc_ret <= S_SKY4; st <= S_GC;
            end
            S_SKY4: begin dc_ret <= S_SKY5; st <= S_DC; end
            S_SKY5: begin dp_x <= dp_x + 1; st <= S_SKY1; end
            // flat (animated, 08 §11.1)
            S_DPF1: begin
                if (dp_pic < 1024) `MRD(FLATTRANS_BASE + dp_pic, S_DPF2)
                else begin mrd <= dp_pic; st <= S_DPF2; end
            end
            S_DPF2: begin
                if (mrd < 1024) `MRD(FLATLUMP_BASE + mrd, S_DPF3)
                else begin mrd <= firstflat + mrd; st <= S_DPF3; end
            end
            S_DPF3: begin li_lump <= mrd; li_ret <= S_DPF4; st <= S_LINFO; end
            S_DPF4: begin
                ds_src <= li_pos; ds_srcend <= li_pos + li_len;
                planeheight <= fsize(dp_h - viewz);
                planezlight <= clamp15((asr(dp_light, 4)) + extralight);
                vtop[dp_base + dp_maxx + 2] <= 8'hFF; st <= S_DPF5;
            end
            S_DPF5: begin vtop[dp_base + dp_minx] <= 8'hFF; vb_q <= vbot[dp_base + dp_minx]; dp_x <= dp_minx; st <= S_DPF5B; end
            S_DPF5B: begin ms_t1 <= 32'd255; ms_b1 <= {24'd0, vb_q}; st <= S_DPF6; end
            S_DPF6: begin
                if ($signed(dp_x) > $signed(dp_maxx + 1)) begin dp_i <= dp_i + 1; st <= S_DP1; end
                else begin vt_q <= vtop[dp_base + dp_x + 1]; vb_q <= vbot[dp_base + dp_x + 1]; st <= S_DPF7; end
            end
            S_DPF7: begin
                ms_t2 <= {24'd0, vt_q}; ms_b2 <= {24'd0, vb_q}; ms_t2o <= {24'd0, vt_q}; ms_b2o <= {24'd0, vb_q};
                st <= S_MS1;
            end
            S_DPF8: begin ms_t1 <= ms_t2o; ms_b1 <= ms_b2o; dp_x <= dp_x + 1; st <= S_DPF6; end
            // R_MakeSpans(dp_x, t1, b1, t2, b2)
            S_MS1: begin
                if ($signed(ms_t1) < $signed(ms_t2) && $signed(ms_t1) <= $signed(ms_b1)) begin sps_q <= spanstart[ms_t1[7:0]]; st <= S_MS1B; end
                else st <= S_MS2;
            end
            S_MS1B: begin mp_y <= ms_t1; mp_x1 <= sx16(sps_q); mp_x2 <= dp_x - 1; ms_t1 <= ms_t1 + 1; mp_ret <= S_MS1; st <= S_MP; end
            S_MS2: begin
                if ($signed(ms_b1) > $signed(ms_b2) && $signed(ms_b1) >= $signed(ms_t1)) begin sps_q <= spanstart[ms_b1[7:0]]; st <= S_MS2B; end
                else st <= S_MS3;
            end
            S_MS2B: begin mp_y <= ms_b1; mp_x1 <= sx16(sps_q); mp_x2 <= dp_x - 1; ms_b1 <= ms_b1 - 1; mp_ret <= S_MS2; st <= S_MP; end
            S_MS3: begin
                if ($signed(ms_t2) < $signed(ms_t1) && $signed(ms_t2) <= $signed(ms_b2)) begin spanstart[ms_t2[7:0]] <= dp_x[15:0]; ms_t2 <= ms_t2 + 1; end
                else st <= S_MS4;
            end
            S_MS4: begin
                if ($signed(ms_b2) > $signed(ms_b1) && $signed(ms_b2) >= $signed(ms_t2)) begin spanstart[ms_b2[7:0]] <= dp_x[15:0]; ms_b2 <= ms_b2 - 1; end
                else st <= S_DPF8;
            end
            // R_MapPlane(mp_y, mp_x1, mp_x2) (ch09 §6.2)
            S_MP: begin ys_q <= yslope[mp_y[7:0]]; st <= S_MP1; end
            S_MP1: begin mul_a <= planeheight; mul_b <= ys_q; st <= S_MP2; end
            S_MP2: begin mp_dist <= `FIXMUL; mul_a <= `FIXMUL; mul_b <= basexscale; st <= S_MP3; end
            S_MP3: begin ds_xstep <= `FIXMUL; mul_a <= mp_dist; mul_b <= baseyscale; dsc_q <= distscale[mp_x1[8:0]]; st <= S_MP4; end
            S_MP4: begin ds_ystep <= `FIXMUL; mul_a <= mp_dist; mul_b <= dsc_q; xtva_q <= xtva[mp_x1[8:0]]; st <= S_MP5; end
            S_MP5: begin mp_len <= `FIXMUL; mp_ang <= (viewangle + xtva_q) >> 19; trig_q <= trig_rom[14'd6144 + mp_angw[31:19]]; st <= S_MP6; end
            S_MP6: begin mul_a <= trig_q; mul_b <= mp_len; trig_q <= trig_rom[14'd4096 + mp_ang[12:0]]; st <= S_MP7; end
            S_MP7: begin ds_xfrac <= viewx + `FIXMUL; mul_a <= trig_q; mul_b <= mp_len; st <= S_MP8; end
            S_MP8: begin
                ds_yfrac <= (32'd0 - viewy) - `FIXMUL;
                ds_cmap <= (fixedcmap != 0) ? fixedcmap[7:0] : lightc(planezlight, dz[(mp_dist[31:20] >= 127) ? 7'd127 : mp_dist[26:20]]);
                ds_y <= mp_y; ds_x1 <= mp_x1; ds_x2 <= mp_x2; dsp_ret <= mp_ret; st <= S_DSP;
            end
