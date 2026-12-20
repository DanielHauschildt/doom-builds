// r_draw_states.vh -- the pixel loops: R_DrawColumn (ch09 §5.5, §8.3, player colors §12.2),
// R_DrawFuzzColumn (§12.1), R_DrawSpan (§6.2).  Texture bytes come through the 1024-word cache;
// at/after the end of readable data a byte reads as 0 (ch09 §7).  2 cycles per pixel on a cache hit
// (3 in low detail).
            // ---- shared pixel fetch: pix_ba (issued with cq/tq read) -> cm_q, continue at px_ret ----
            S_PXC: begin
                if (pix_ba >= pix_end) begin cm_q <= cmaps[{pix_cmap[5:0], xlat(8'd0)}]; st <= px_ret; end
                else if (tq == {1'b1, pix_ba[26:12]}) begin cm_q <= cmaps[{pix_cmap[5:0], xlat(bsel(cq, pix_ba[1:0]))}]; st <= px_ret; end
                else begin m_req <= 1'b1; m_we <= 1'b0; m_addr <= pix_ba[26:2]; st <= S_PXM; end
            end
            S_PXM: if (m_ack) begin
                m_req <= 1'b0; cdat[pix_ba[11:2]] <= m_rdata; ctag[pix_ba[11:2]] <= {1'b1, pix_ba[26:12]};
                cm_q <= cmaps[{pix_cmap[5:0], xlat(bsel(m_rdata, pix_ba[1:0]))}]; st <= px_ret;
            end

            // ---- R_DrawColumn: dc_x, dc_yl..dc_yh, dc_cmap, dc_src/dc_srcend, dc_iscale, dc_texturemid, dc_tr ----
            S_DC: begin
                if ($signed(dc_yh) < $signed(dc_yl)) st <= dc_ret;
                else if (dc_x >= 320 || $signed(dc_yl) < 0 || $signed(dc_yh) >= 200) `RFATAL(8'h30)
                else begin mul_a <= dc_yl - centery; mul_b <= dc_iscale; st <= S_DC1; end
            end
            S_DC1: begin
                dc_frac <= dc_texturemid + mul_p[31:0];
                dc_dest <= (viewwindowy + dc_yl) * 320 + viewwindowx + (dc_x << detailshift);
                dc_y <= dc_yl; pix_end <= dc_srcend; pix_cmap <= dc_cmap; pix_tr <= dc_tr; px_ret <= S_DC4;
                st <= S_DC2;
            end
            S_DC2: begin
                pix_ba <= dc_pa(dc_frac); cq <= cdat[cix(dc_pa(dc_frac))]; tq <= ctag[cix(dc_pa(dc_frac))];
                st <= S_PXC;
            end
            S_DC4: begin
                fb_we <= 1'b1; fb_addr <= dc_dest[15:0]; fb_wdata <= cm_q;
                if (detailshift) st <= S_DC5;
                else if (dc_y == dc_yh) st <= dc_ret;
                else begin
                    dc_y <= dc_y + 1; dc_dest <= dc_dest + 320; dc_frac <= dc_frac + dc_iscale;
                    pix_ba <= dc_pa(dc_frac + dc_iscale); cq <= cdat[cix(dc_pa(dc_frac + dc_iscale))]; tq <= ctag[cix(dc_pa(dc_frac + dc_iscale))];
                    st <= S_PXC;
                end
            end
            S_DC5: begin
                fb_we <= 1'b1; fb_addr <= dc_dest[15:0] + 16'd1; fb_wdata <= cm_q;
                if (dc_y == dc_yh) st <= dc_ret;
                else begin
                    dc_y <= dc_y + 1; dc_dest <= dc_dest + 320; dc_frac <= dc_frac + dc_iscale;
                    pix_ba <= dc_pa(dc_frac + dc_iscale); cq <= cdat[cix(dc_pa(dc_frac + dc_iscale))]; tq <= ctag[cix(dc_pa(dc_frac + dc_iscale))];
                    st <= S_PXC;
                end
            end

            // ---- R_DrawFuzzColumn (ch09 §12.1); fuzzpos persists forever ----
            S_FZ: begin
                fz_yl <= (dc_yl == 0) ? 32'd1 : dc_yl;
                fz_yh <= (dc_yh == viewheight - 1) ? viewheight - 2 : dc_yh;
                st <= S_FZ0;
            end
            S_FZ0: begin
                if ($signed(fz_yh) < $signed(fz_yl)) st <= dc_ret;
                else if (dc_x >= 320 || $signed(fz_yl) < 0 || $signed(fz_yh) >= 200) `RFATAL(8'h31)
                else begin
                    fz_p <= (viewwindowy + fz_yl) * 320 + viewwindowx + (dc_x << detailshift);
                    dc_y <= fz_yl; fz_k <= 1'b0; st <= S_FZ1;
                end
            end
            S_FZ1: begin fb_addr <= fz_p[15:0] + fz_k + (fuzzoff[fuzzpos] ? 16'd320 : 16'hFEC0); st <= S_FZ2; end
            S_FZ2: st <= S_FZ3;
            S_FZ3: begin cm_q <= cmaps[{6'd6, fb_rdata}]; st <= S_FZ4; end
            S_FZ4: begin
                fb_we <= 1'b1; fb_addr <= fz_p[15:0] + fz_k; fb_wdata <= cm_q;
                if (detailshift && !fz_k) begin fz_k <= 1'b1; st <= S_FZ1; end
                else begin
                    fz_k <= 1'b0; fuzzpos <= (fuzzpos == 49) ? 6'd0 : fuzzpos + 6'd1;
                    if (dc_y == fz_yh) st <= dc_ret;
                    else begin dc_y <= dc_y + 1; fz_p <= fz_p + 320; st <= S_FZ1; end
                end
            end

            // ---- R_DrawSpan: ds_y, ds_x1..ds_x2, ds_cmap, ds_src/ds_srcend, ds_xfrac/yfrac/xstep/ystep ----
            S_DSP: begin
                ds_pos <= {ds_xfrac[21:6], ds_yfrac[21:6]};
                ds_step <= {ds_xstep[21:6], ds_ystep[21:6]};
                ds_dest <= (viewwindowy + ds_y) * 320 + viewwindowx + (ds_x1 << detailshift);
                ds_x <= ds_x1; pix_end <= ds_srcend; pix_cmap <= ds_cmap; pix_tr <= 2'd0; px_ret <= S_DSP3;
                if ($signed(ds_x2) < $signed(ds_x1)) st <= dsp_ret; else st <= S_DSP1;
            end
            S_DSP1: begin
                pix_ba <= ds_src + spot(ds_pos); cq <= cdat[spota(ds_pos)]; tq <= ctag[spota(ds_pos)];
                st <= S_PXC;
            end
            S_DSP3: begin
                fb_we <= 1'b1; fb_addr <= ds_dest[15:0]; fb_wdata <= cm_q;
                if (detailshift) st <= S_DSP4;
                else if (ds_x == ds_x2) st <= dsp_ret;
                else begin
                    ds_x <= ds_x + 1; ds_dest <= ds_dest + 1; ds_pos <= ds_pos + ds_step;
                    pix_ba <= ds_src + spot(ds_pos + ds_step); cq <= cdat[spota(ds_pos + ds_step)]; tq <= ctag[spota(ds_pos + ds_step)];
                    st <= S_PXC;
                end
            end
            S_DSP4: begin
                fb_we <= 1'b1; fb_addr <= ds_dest[15:0] + 16'd1; fb_wdata <= cm_q;
                if (ds_x == ds_x2) st <= dsp_ret;
                else begin
                    ds_x <= ds_x + 1; ds_dest <= ds_dest + 2; ds_pos <= ds_pos + ds_step;
                    pix_ba <= ds_src + spot(ds_pos + ds_step); cq <= cdat[spota(ds_pos + ds_step)]; tq <= ctag[spota(ds_pos + ds_step)];
                    st <= S_PXC;
                end
            end
