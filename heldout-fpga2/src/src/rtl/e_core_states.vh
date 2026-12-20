// e_core_states.vh -- states of the core functions.
            S_TWAIT: st <= st_ret;
            // ---- FixedDiv (ch 02 §3) ----
            S_FIXEDDIV: begin
                if (($signed(fsize(fd_a)) >>> 14) >= $signed(fsize(fd_b))) begin
                    rv0 <= (fd_a[31] ^ fd_b[31]) ? 32'h80000000 : 32'h7FFFFFFF; `RET_LEAF;
                end else `DIVS({{16{fd_a[31]}}, fd_a, 16'd0}, fd_b, S_FIXEDDIV1)
            end
            S_FIXEDDIV1: begin rv0 <= div_q[31:0]; `RET_LEAF; end
            // ---- R_PointToAngle2 (ch 02 §5) ----
            S_PTOA: begin
                pa_x <= pa_x2 - pa_x1; pa_y <= pa_y2 - pa_y1; st <= S_PTOA1;
            end
            S_PTOA1: begin
                if (pa_x == 0 && pa_y == 0) begin rv0 <= 0; `RET_LEAF; end
                else begin
                    pa_oct <= {pa_x[31], pa_y[31], ($signed(fsize(pa_x)) > $signed(fsize(pa_y)))};
                    pa_x <= fsize(pa_x); pa_y <= fsize(pa_y);
                    st <= S_PTOA2;
                end
            end
            S_PTOA2: begin   // SlopeDiv(shorter, longer): longer < 512 -> 2048, else (shorter<<3)/(longer>>8) max 2048
                if ((pa_oct[0] ? pa_x : pa_y) < 32'd512) begin rv1 <= 2048; st <= S_PTOA4; end
                else `DIVS({32'd0, ((pa_oct[0] ? pa_y : pa_x) << 3)}, ((pa_oct[0] ? pa_x : pa_y) >> 8), S_PTOA3)
            end
            S_PTOA3: begin rv1 <= (div_q > 64'd2048) ? 32'd2048 : div_q[31:0]; st <= S_PTOA4; end
            S_PTOA4: begin atan_a <= rv1[11:0]; st_ret <= S_PTOA4 + 1; st <= S_TWAIT; end
            S_PTOA4 + 1: begin
                case (pa_oct)
                    3'b001: rv0 <= atan_q;                              // x>=0,y>=0, |x|>|y|
                    3'b000: rv0 <= 32'h40000000 - 1 - atan_q;          // x>=0,y>=0
                    3'b011: rv0 <= 32'd0 - atan_q;                     // x>=0,y<0, |x|>|y|
                    3'b010: rv0 <= 32'hC0000000 + atan_q;              // x>=0,y<0
                    3'b101: rv0 <= 32'h80000000 - 1 - atan_q;          // x<0,y>=0, |x|>|y|
                    3'b100: rv0 <= 32'h40000000 + atan_q;              // x<0,y>=0
                    3'b111: rv0 <= 32'h80000000 + atan_q;              // x<0,y<0, |x|>|y|
                    3'b110: rv0 <= 32'hC0000000 - 1 - atan_q;          // x<0,y<0
                endcase
                `RET_LEAF;
            end
            // ---- thinker pool (ring allocator, slot 0 unused) ----
            S_THALLOC: begin tha_n <= 0; st <= S_THALLOC1; end
            S_THALLOC1: begin
                if (tha_n == POOL_SLOTS) begin err_code <= 8'h10; st <= S_HALT; end
                else `MRD(POOL_BASE + (pool_next << SLOT_SHIFT) + TH_KIND, S_THALLOC2)
            end
            S_THALLOC2: begin
                if (mrd == TK_FREE) begin
                    rv0 <= POOL_BASE + (pool_next << SLOT_SHIFT);
                    z_a <= POOL_BASE + (pool_next << SLOT_SHIFT); z_n <= 64;
                    st <= S_ZERO;          // tail call: S_ZERO returns to our caller
                end else st <= S_THALLOC1;
                tha_n <= tha_n + 1;
                pool_next <= (pool_next == POOL_SLOTS - 1) ? 1 : pool_next + 1;
            end
            S_ADDTH: `MRD(THCAP + TH_PREV, S_ADDTH1)
            S_ADDTH1: begin at_last <= mrd; `MWR(mrd + TH_NEXT, at_th, S_ADDTH2) end
            S_ADDTH2: `MWR(at_th + TH_PREV, at_last, S_ADDTH3)
            S_ADDTH3: `MWR(at_th + TH_NEXT, THCAP, S_ADDTH4)
            S_ADDTH4: `MWR(THCAP + TH_PREV, at_th, call_ret)
            S_ZERO: begin
                if (z_n == 0) `RET_LEAF;
                else begin z_n <= z_n - 1; z_a <= z_a + 1; `MWR(z_a, 32'd0, S_ZERO) end
            end
