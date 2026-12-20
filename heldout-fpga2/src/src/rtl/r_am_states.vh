// r_am_states.vh -- renderer: automap line and fill commands (10 §3.5-3.7). GPLv2.
            S_RA0: `MRD(RPARAM_BASE + RP_AM_X1, S_RA1)
            S_RA1: begin ra_ax <= mrd; `MRD(RPARAM_BASE + RP_AM_Y1, S_RA2) end
            S_RA2: begin ra_ay <= mrd; `MRD(RPARAM_BASE + RP_AM_X2, S_RA3) end
            S_RA3: begin ra_bx <= mrd; `MRD(RPARAM_BASE + RP_AM_Y2, S_RA4) end
            S_RA4: begin ra_by <= mrd; `MRD(RPARAM_BASE + RP_AM_COL, S_RA5) end
            S_RA5: begin
                ra_col <= mrd[7:0]; ra_fi <= ra_ax[15:0]; ra_fn <= ra_ay[15:0];
                if (rp_cmd == 32'd6) st <= S_RAF;
                else if (rp_cmd == 32'd5) st <= S_RAOC;
                else st <= S_DONE;
            end
            // ---- fill ----
            S_RAF: begin
                if (ra_fn == 0) st <= S_DONE;
                else begin fb_we <= 1'b1; fb_addr <= ra_fi; fb_wdata <= ra_col; ra_fi <= ra_fi + 1'b1; ra_fn <= ra_fn - 1'b1; end
            end
            // ---- 10 §3.7 step 2/3: sides and cutting ----
            S_RAOC: begin
                if ((ra_oc1 & ra_oc2) != 0) st <= S_DONE;                 // both on one side: not drawn
                else if ((ra_oc1 | ra_oc2) == 0) st <= S_RAD0;
                else st <= S_RACUT;
            end
            S_RACUT: begin
                ra_out <= (ra_oc1 != 0) ? ra_oc1 : ra_oc2; ra_first <= (ra_oc1 != 0);
                // products of whole pixels: 32-bit with wraparound (00 conventions), then divided toward zero
                if (((ra_oc1 != 0) ? ra_oc1[0] : ra_oc2[0])) begin          // above
                    mul_a <= ra_bx - ra_ax; mul_b <= ra_ay; ra_den <= ra_ay - ra_by;
                end else if (((ra_oc1 != 0) ? ra_oc1[1] : ra_oc2[1])) begin // below
                    mul_a <= ra_bx - ra_ax; mul_b <= ra_ay - 32'sd168; ra_den <= ra_ay - ra_by;
                end else if (((ra_oc1 != 0) ? ra_oc1[3] : ra_oc2[3])) begin // right
                    mul_a <= ra_by - ra_ay; mul_b <= 32'sd319 - ra_ax; ra_den <= ra_bx - ra_ax;
                end else begin                                              // left
                    mul_a <= ra_by - ra_ay; mul_b <= 32'sd0 - ra_ax; ra_den <= ra_bx - ra_ax;
                end
                st <= S_RACUT1;
            end
            S_RACUT1: `DIVS({{32{mul_p[31]}}, mul_p[31:0]}, ra_den, S_RACUT2)
            S_RACUT2: begin
                if (ra_out[0]) begin
                    if (ra_first) begin ra_ax <= ra_ax + div_q[31:0]; ra_ay <= 0; end else begin ra_bx <= ra_ax + div_q[31:0]; ra_by <= 0; end
                end else if (ra_out[1]) begin
                    if (ra_first) begin ra_ax <= ra_ax + div_q[31:0]; ra_ay <= 167; end else begin ra_bx <= ra_ax + div_q[31:0]; ra_by <= 167; end
                end else if (ra_out[3]) begin
                    if (ra_first) begin ra_ay <= ra_ay + div_q[31:0]; ra_ax <= 319; end else begin ra_by <= ra_ay + div_q[31:0]; ra_bx <= 319; end
                end else begin
                    if (ra_first) begin ra_ay <= ra_ay + div_q[31:0]; ra_ax <= 0; end else begin ra_by <= ra_ay + div_q[31:0]; ra_bx <= 0; end
                end
                st <= S_RAOC;
            end
            // ---- 10 §3.7 step 4: the pixels ----
            S_RAD0: begin
                ra_a2 <= ra_dx[31] ? (32'd0 - ra_dx) << 1 : ra_dx << 1;
                ra_b2 <= ra_dy[31] ? (32'd0 - ra_dy) << 1 : ra_dy << 1;
                ra_sx <= ra_dx[31]; ra_sy <= ra_dy[31]; ra_x <= ra_ax; ra_y <= ra_ay;
                st <= S_RAD1;
            end
            S_RAD1: begin
                ra_xmaj <= ($signed(ra_a2) > $signed(ra_b2));
                ra_d <= ($signed(ra_a2) > $signed(ra_b2)) ? ra_b2 - (ra_a2 >> 1) : ra_a2 - (ra_b2 >> 1);
                st <= S_RAD2;
            end
            S_RAD2: begin
                fb_we <= 1'b1; fb_addr <= ra_y[7:0] * 16'd320 + ra_x[8:0]; fb_wdata <= ra_col;
                if (ra_xmaj) begin
                    if (ra_x == ra_bx) st <= S_DONE;
                    else begin
                        if (ra_d >= 0) begin ra_y <= ra_sy ? ra_y - 1 : ra_y + 1; ra_d <= ra_d - ra_a2 + ra_b2; end
                        else ra_d <= ra_d + ra_b2;
                        ra_x <= ra_sx ? ra_x - 1 : ra_x + 1;
                    end
                end else begin
                    if (ra_y == ra_by) st <= S_DONE;
                    else begin
                        if (ra_d >= 0) begin ra_x <= ra_sx ? ra_x - 1 : ra_x + 1; ra_d <= ra_d - ra_b2 + ra_a2; end
                        else ra_d <= ra_d + ra_a2;
                        ra_y <= ra_sy ? ra_y - 1 : ra_y + 1;
                    end
                end
            end
