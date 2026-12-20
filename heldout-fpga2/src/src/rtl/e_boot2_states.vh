// e_boot2_states.vh -- states of area boot2: R_InitData + texture/flat lookups (model/r_data.c, ch03 §4),
// D_ApplyDehacked (model/dehacked.c, ch15).  Registers and numbers in e_boot2.vh.  GPLv2.
            // =====================================================================================
            // private helpers of this area (return through their own registers, never through call_ret,
            // so leaf functions of this area can use them; they are never active twice)
            // ---- 8 bytes at any byte address b2_ba (little endian) -> b2_q (2 or 3 word reads) ----
            S_B2_RD8:  `MRD(b2_ba >> 2, S_B2_RD8A)
            S_B2_RD8A: begin b2_w0 <= mrd; `MRD((b2_ba >> 2) + 1, S_B2_RD8B) end
            S_B2_RD8B: begin
                if (b2_ba[1:0] == 2'd0) begin b2_q <= {mrd, b2_w0}; st <= b2_rret; end
                else begin b2_w1 <= mrd; `MRD((b2_ba >> 2) + 2, S_B2_RD8C) end
            end
            S_B2_RD8C: begin b2_q <= ({mrd, b2_w1, b2_w0} >> {b2_ba[1:0], 3'b000}); st <= b2_rret; end
            // ---- RB(b2_rba) -> b2_rbq, with a one-word cache (b2_cwv cleared at every entry of a user) ----
            S_B2_RB: begin
                if (b2_cwv && (b2_rba >> 2) == b2_cwa) begin b2_rbq <= b2_cw >> {b2_rba[1:0], 3'b000}; st <= b2_rbret; end
                else `MRD(b2_rba >> 2, S_B2_RB1)
            end
            S_B2_RB1: begin
                b2_cw <= mrd; b2_cwa <= b2_rba >> 2; b2_cwv <= 1'b1;
                b2_rbq <= mrd >> {b2_rba[1:0], 3'b000}; st <= b2_rbret;
            end

            // =====================================================================================
            // R_InitData (ch03 §4; model/r_data.c).  Non-leaf (calls W_CheckNumForName, lump position, S_ZERO).
            // ---- init_textures: PNAMES (ch03 §4.2) ----
            S_R_INITDATA: begin
                `PUSHF(480'd0); wpn_we <= 1'b0; b2_cwv <= 1'b0;
                wl_n0 <= 32'h4d414e50; wl_n1 <= 32'h00005345; `CALL(S_WCHECK, S_RID_PN1)   // "PNAMES"
            end
            S_RID_PN1: begin
                if (rv0[31]) begin err_code <= 8'hB0; st <= S_HALT; end            // W_GetNumForName: PNAMES
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_RID_PN2) end
            end
            S_RID_PN2: begin rid_pn <= rv0; `B2RD(rv0, S_RID_PN3) end
            S_RID_PN3: begin
                rid_nump <= b2_q[31:0];
                if ($signed(b2_q[31:0]) > 8192) begin err_code <= 8'hB1; st <= S_HALT; end   // too many patches
                else begin rid_i <= 0; st <= S_RID_PN4; end
            end
            S_RID_PN4: begin
                if ($signed(rid_i) >= $signed(rid_nump)) st <= S_RID_T1;
                else `B2RD(rid_pn + 4 + (rid_i << 3), S_RID_PN5)
            end
            S_RID_PN5: begin {wl_n1, wl_n0} <= b2_name8; `CALL(S_WCHECK, S_RID_PN6) end
            S_RID_PN6: begin rid_plook[rid_i[12:0]] <= rv0; rid_i <= rid_i + 1; st <= S_RID_PN4; end
            // ---- TEXTURE1, TEXTURE2 (optional) ----
            S_RID_T1: begin wl_n0 <= 32'h54584554; wl_n1 <= 32'h31455255; `CALL(S_WCHECK, S_RID_T2) end   // "TEXTURE1"
            S_RID_T2: begin
                if (rv0[31]) begin err_code <= 8'hB2; st <= S_HALT; end
                else begin rid_l1 <= rv0; wl_n0 <= 32'h54584554; wl_n1 <= 32'h32455255; `CALL(S_WCHECK, S_RID_T3) end   // "TEXTURE2"
            end
            S_RID_T3: begin rid_l2 <= rv0; wl_lump <= rid_l1; `CALL(S_WPOS, S_RID_T4) end
            S_RID_T4: begin rid_b1 <= rv0; rid_len1 <= rv1; `B2RD(rv0, S_RID_T5) end
            S_RID_T5: begin
                rid_num1 <= b2_q[31:0]; rid_num2 <= 0;
                if (rid_l2[31]) st <= S_RID_T8;
                else begin wl_lump <= rid_l2; `CALL(S_WPOS, S_RID_T6) end
            end
            S_RID_T6: begin rid_b2 <= rv0; rid_len2 <= rv1; `B2RD(rv0, S_RID_T7) end
            S_RID_T7: begin rid_num2 <= b2_q[31:0]; st <= S_RID_T8; end
            S_RID_T8: begin
                numtextures <= rid_num1 + rid_num2;
                if ($signed(rid_num1 + rid_num2) > 2048) begin err_code <= 8'hB3; st <= S_HALT; end   // MAXTEXTURES
                else begin rid_i <= 0; st <= S_RID_T9; end
            end
            // per texture: directory entry, TX_* record, patch check
            S_RID_T9: begin
                if ($signed(rid_i) >= $signed(numtextures)) st <= S_RID_T30;
                else if ($signed(rid_i) < $signed(rid_num1)) begin
                    rid_base <= rid_b1; rid_maxoff <= rid_len1; `B2RD(rid_b1 + 4 + (rid_i << 2), S_RID_T10)
                end else begin
                    rid_base <= rid_b2; rid_maxoff <= rid_len2; `B2RD(rid_b2 + 4 + ((rid_i - rid_num1) << 2), S_RID_T10)
                end
            end
            S_RID_T10: begin
                if ($signed(b2_q[31:0]) > $signed(rid_maxoff)) begin err_code <= 8'hB4; st <= S_HALT; end   // bad texture directory
                else begin rid_def <= rid_base + b2_q[31:0]; rid_w <= 0; st <= S_RID_T11; end
            end
            S_RID_T11: begin                                   // 16 words of the record = 0
                if (rid_w == 16) `B2RD(rid_def, S_RID_T12)
                else begin rid_w <= rid_w + 1; `MWR(rid_txi + rid_w, 32'd0, S_RID_T11) end
            end
            S_RID_T12: begin {rid_n1, rid_n0} <= b2_name8; `MWR(rid_txi + TX_NAME0, b2_name8, S_RID_T13) end
            S_RID_T13: `MWR(rid_txi + TX_NAME1, rid_n1, S_RID_T14)
            S_RID_T14: `B2RD(rid_def + 12, S_RID_T15)
            S_RID_T15: begin
                rid_width <= s16(b2_q[15:0]); rid_height <= s16(b2_q[31:16]);
                `MWR(rid_txi + TX_WIDTH, s16(b2_q[15:0]), S_RID_T16)
            end
            S_RID_T16: `MWR(rid_txi + TX_HEIGHT, rid_height, S_RID_T17)
            S_RID_T17: `MWR(rid_txi + TX_DEFADDR, rid_def, S_RID_T18)
            S_RID_T18: `B2RD(rid_def + 20, S_RID_T19)
            S_RID_T19: begin rid_np <= s16(b2_q[15:0]); rid_p <= 0; st <= S_RID_T20; end
            S_RID_T20: begin
                if ($signed(rid_p) >= $signed(rid_np)) begin      // ch03 §4.2 "Width": largest power of two <= width
                    rid_i <= rid_i + 1; `MWR(rid_txi + TX_WIDTHMASK, wmask(rid_width), S_RID_T9)
                end else `B2RD(rid_def + 22 + rid_p * 10 + 4, S_RID_T21)
            end
            S_RID_T21: begin
                if (b2_q[15] || $signed(s16(b2_q[15:0])) >= $signed(rid_nump)) begin err_code <= 8'hB5; st <= S_HALT; end   // Missing patch
                else begin rid_plq <= rid_plook[b2_q[12:0]]; st <= S_RID_T22; end
            end
            S_RID_T22: begin
                if (rid_plq == 32'hFFFFFFFF) begin err_code <= 8'hB5; st <= S_HALT; end            // Missing patch
                else begin rid_p <= rid_p + 1; st <= S_RID_T20; end
            end
            S_RID_T30: begin comp_next_ba <= COMPOSITE_BASE * 4; texcol_next <= TEXCOL_BASE; rid_i <= 0; st <= S_RID_G0; end
            // ---- generate_texture(rid_i): lookup + composite block (ch03 §4.2, ch09 §7) ----
            S_RID_G0: begin
                if ($signed(rid_i) >= $signed(numtextures)) begin rid_i <= 0; st <= S_RID_TT0; end
                else `MRD(rid_txi + TX_DEFADDR, S_RID_G1)
            end
            S_RID_G1: begin rid_def <= mrd; `MRD(rid_txi + TX_WIDTH, S_RID_G2) end
            S_RID_G2: begin rid_width <= mrd; `MRD(rid_txi + TX_HEIGHT, S_RID_G3) end
            S_RID_G3: begin rid_height <= mrd; `B2RD(rid_def + 20, S_RID_G4) end
            S_RID_G4: begin
                rid_np <= s16(b2_q[15:0]);
                rid_ncols <= ($signed(rid_width) > 0) ? rid_width : 32'd1;
                if ($signed(rid_width) > 32768) begin err_code <= 8'hB6; st <= S_HALT; end   // too wide
                else begin rid_x <= 0; st <= S_RID_G5; end
            end
            S_RID_G5: begin                                    // patchcount 0, collump -2, colofs 0
                if ($signed(rid_x) >= $signed(rid_ncols)) begin rid_p <= 0; st <= S_RID_G10; end
                else begin rid_col[rid_x[14:0]] <= {8'd0, 32'hFFFFFFFE, 16'd0}; rid_x <= rid_x + 1; end
            end
            // pass 1: count patches per column, last patch's column
            S_RID_G10: begin
                if ($signed(rid_p) >= $signed(rid_np)) begin rid_x <= 0; rid_compsize <= 0; st <= S_RID_G20; end
                else `B2RD(rid_def + 22 + rid_p * 10, S_RID_G11)
            end
            S_RID_G11: begin
                rid_ox <= s16(b2_q[15:0]); rid_oy <= s16(b2_q[31:16]);
                rid_plq <= rid_plook[b2_q[44:32]]; st <= S_RID_G12;
            end
            S_RID_G12: begin rid_lump <= rid_plq; wl_lump <= rid_plq; `CALL(S_WPOS, S_RID_G13) end
            S_RID_G13: begin rid_pb <= rv0; `B2RD(rv0, S_RID_G14) end
            S_RID_G14: begin
                rid_x2 <= ($signed(rid_ox + s16(b2_q[15:0])) > $signed(rid_width)) ? rid_width : rid_ox + s16(b2_q[15:0]);
                rid_x <= rid_ox[31] ? 32'd0 : rid_ox;
                st <= S_RID_G15;
            end
            S_RID_G15: begin
                if ($signed(rid_x) >= $signed(rid_x2)) begin rid_p <= rid_p + 1; st <= S_RID_G10; end
                else begin rid_colq <= rid_col[rid_x[14:0]]; `B2RD(rid_pb + 8 + ((rid_x - rid_ox) << 2), S_RID_G16) end
            end
            S_RID_G16: begin                                   // patchcount 8 bits; colofs lowest 16 bits of (ofs+3)
                rid_col[rid_x[14:0]] <= {rid_colq[55:48] + 8'd1, rid_lump, b2_q[15:0] + 16'd3};
                rid_x <= rid_x + 1; st <= S_RID_G15;
            end
            // pass 2: composite offsets; a column without patch stops the pass
            S_RID_G20: begin
                if ($signed(rid_x) >= $signed(rid_width)) st <= S_RID_G30;
                else begin rid_colq <= rid_col[rid_x[14:0]]; st <= S_RID_G21; end
            end
            S_RID_G21: begin
                if (rid_colq[55:48] == 8'd0) st <= S_RID_G30;   // "column without a patch" (message only)
                else if (rid_colq[55:48] > 8'd1) begin
                    if ($signed(rid_compsize) > $signed(32'd65536 - rid_height)) begin err_code <= 8'hB7; st <= S_HALT; end   // >64k
                    else begin
                        rid_col[rid_x[14:0]] <= {rid_colq[55:48], 32'hFFFFFFFF, rid_compsize[15:0]};
                        rid_compsize <= rid_compsize + rid_height; rid_x <= rid_x + 1; st <= S_RID_G20;
                    end
                end else begin rid_x <= rid_x + 1; st <= S_RID_G20; end
            end
            // composite block: zeroed, modelled zone header after it (ch09 §7)
            S_RID_G30: begin rid_block <= comp_next_ba; rid_n <= (rid_compsize + 7) & 32'hFFFFFFF8; st <= S_RID_G31; end
            S_RID_G31: begin
                if (rid_block + rid_n + COMP_PAD > (COMPOSITE_BASE + 4194304) * 4) begin err_code <= 8'hB8; st <= S_HALT; end   // composite area full
                else begin z_a <= rid_block >> 2; z_n <= (rid_n + COMP_PAD) >> 2; `CALL(S_ZERO, S_RID_G32) end
            end
            S_RID_G32: `MWR((rid_block + rid_n) >> 2, rid_n + 40, S_RID_G33)            // bytes n..n+3 = n+40
            S_RID_G33: `MWR((rid_block + rid_n + 16) >> 2, 32'd1, S_RID_G34)            // byte n+16 = 1
            S_RID_G34: `MWR((rid_block + rid_n + 20) >> 2, 32'h001D4A11, S_RID_G35)     // bytes n+20..22
            S_RID_G35: begin comp_next_ba <= rid_block + rid_n + COMP_PAD; `MWR(rid_txi + TX_COMPOSITE, rid_block, S_RID_G36) end
            S_RID_G36: begin rid_p <= 0; b2_cwv <= 1'b0; `MWR(rid_txi + TX_COMPSIZE, rid_compsize, S_RID_G40) end
            // fill the composite columns, patches in texture order
            S_RID_G40: begin
                if ($signed(rid_p) >= $signed(rid_np)) begin rid_x <= 0; st <= S_RID_G60; end
                else `B2RD(rid_def + 22 + rid_p * 10, S_RID_G41)
            end
            S_RID_G41: begin
                rid_ox <= s16(b2_q[15:0]); rid_oy <= s16(b2_q[31:16]);
                rid_plq <= rid_plook[b2_q[44:32]]; st <= S_RID_G42;
            end
            S_RID_G42: begin wl_lump <= rid_plq; `CALL(S_WPOS, S_RID_G43) end
            S_RID_G43: begin rid_pb <= rv0; `B2RD(rv0, S_RID_G44) end
            S_RID_G44: begin
                rid_x2 <= ($signed(rid_ox + s16(b2_q[15:0])) > $signed(rid_width)) ? rid_width : rid_ox + s16(b2_q[15:0]);
                rid_x <= rid_ox[31] ? 32'd0 : rid_ox;
                st <= S_RID_G45;
            end
            S_RID_G45: begin
                if ($signed(rid_x) >= $signed(rid_x2)) begin rid_p <= rid_p + 1; st <= S_RID_G40; end
                else begin rid_colq <= rid_col[rid_x[14:0]]; st <= S_RID_G46; end
            end
            S_RID_G46: begin
                if (rid_colq[47:16] != 32'hFFFFFFFF) begin rid_x <= rid_x + 1; st <= S_RID_G45; end
                else `B2RD(rid_pb + 8 + ((rid_x - rid_ox) << 2), S_RID_G47)
            end
            S_RID_G47: begin rid_post <= rid_pb + b2_q[31:0]; rid_cache <= rid_block + rid_colq[15:0]; st <= S_RID_G50; end
            // draw_column_in_cache(post, cache, originy, height)
            S_RID_G50: `B2RB(rid_post, S_RID_G51)
            S_RID_G51: begin
                if (b2_rbq == 8'hFF) begin rid_x <= rid_x + 1; st <= S_RID_G45; end
                else begin rid_top <= b2_rbq; `B2RB(rid_post + 1, S_RID_G52) end
            end
            S_RID_G52: begin                                   // kept mistake: cut above in NUMBER only
                rid_len <= b2_rbq;
                if ($signed(rid_oy + rid_top) < 0) begin rid_cnt <= b2_rbq + rid_oy + rid_top; rid_pos <= 0; end
                else begin rid_cnt <= b2_rbq; rid_pos <= rid_oy + rid_top; end
                st <= S_RID_G53;
            end
            S_RID_G53: begin
                if ($signed(rid_pos + rid_cnt) > $signed(rid_height)) rid_cnt <= rid_height - rid_pos;   // cut below
                rid_k <= 0; st <= S_RID_G54;
            end
            S_RID_G54: begin
                if ($signed(rid_k) >= $signed(rid_cnt)) begin rid_post <= rid_post + rid_len + 4; st <= S_RID_G50; end
                else begin rid_wba <= rid_cache + rid_pos + rid_k; `B2RB(rid_post + 3 + rid_k, S_RID_G55) end
            end
            S_RID_G55: begin
                if ((rid_wba >> 2) == b2_cwa) b2_cwv <= 1'b0;   // keep the read cache exact
                rid_k <= rid_k + 1; `MWRB(rid_wba, b2_rbq, S_RID_G54)
            end
            // TEXCOL entries (2 words per column, see model/r_data.c)
            S_RID_G60: begin
                if ($signed(texcol_next + (rid_ncols << 1)) > $signed(TEXCOL_BASE + TEXCOL_WORDS)) begin err_code <= 8'hB9; st <= S_HALT; end
                else begin
                    rid_cols <= texcol_next; texcol_next <= texcol_next + (rid_ncols << 1);
                    `MWR(rid_txi + TX_COLS, texcol_next, S_RID_G61)
                end
            end
            S_RID_G61: begin
                if ($signed(rid_x) >= $signed(rid_ncols)) begin rid_i <= rid_i + 1; st <= S_RID_G0; end
                else begin rid_colq <= rid_col[rid_x[14:0]]; st <= S_RID_G62; end
            end
            S_RID_G62: begin
                if (!rid_colq[47]) begin wl_lump <= rid_colq[47:16]; `CALL(S_WPOS, S_RID_G63) end   // patch column
                else if (rid_colq[47:16] == 32'hFFFFFFFF) begin                                       // put-together column
                    rid_w0 <= 32'h80000000 | (rid_block + rid_colq[15:0]); rid_w1 <= 32'hFFFFFFFF; st <= S_RID_G64;
                end else begin                                                                        // no patch
                    rid_w0 <= 32'h80000000 | rid_block; rid_w1 <= 32'hFFFFFFFF; st <= S_RID_G64;
                end
            end
            S_RID_G63: begin rid_w0 <= rv0 + rid_colq[15:0] - 3; rid_w1 <= rv0 + rv1; st <= S_RID_G64; end
            S_RID_G64: `MWR(rid_cols + (rid_x << 1), rid_w0, S_RID_G65)
            S_RID_G65: begin rid_x <= rid_x + 1; `MWR(rid_cols + (rid_x << 1) + 1, rid_w1, S_RID_G61) end
            // TEXTRANS identity (08 §11.1)
            S_RID_TT0: begin
                if (rid_i == 2048) st <= S_RID_F0;
                else begin rid_i <= rid_i + 1; `MWR(TEXTRANS_BASE + rid_i, rid_i, S_RID_TT0) end
            end
            // ---- init_flats (ch03 §4.4) ----
            S_RID_F0: begin wl_n0 <= 32'h54535f46; wl_n1 <= 32'h00545241; `CALL(S_WCHECK, S_RID_F1) end   // "F_START"
            S_RID_F1: begin
                if (rv0[31]) begin err_code <= 8'hBA; st <= S_HALT; end
                else begin firstflat <= rv0 + 1; wl_n0 <= 32'h4e455f46; wl_n1 <= 32'h00000044; `CALL(S_WCHECK, S_RID_F2) end   // "F_END"
            end
            S_RID_F2: begin
                if (rv0[31]) begin err_code <= 8'hBB; st <= S_HALT; end
                else begin lastflat <= rv0 - 1; numflats <= rv0 - firstflat; st <= S_RID_F3; end
            end
            S_RID_F3: begin
                if ($signed(numflats) > 1024) begin err_code <= 8'hBC; st <= S_HALT; end   // more than 1024 flats
                else begin rid_i <= 0; st <= S_RID_F4; end
            end
            S_RID_F4: begin
                if (rid_i == 1024) st <= S_RID_S0;
                else `MWR(FLATLUMP_BASE + rid_i, firstflat + rid_i, S_RID_F5)
            end
            S_RID_F5: begin rid_i <= rid_i + 1; `MWR(FLATTRANS_BASE + rid_i, rid_i, S_RID_F4) end
            // ---- init_sprites (ch03 §4.5) ----
            S_RID_S0: begin wl_n0 <= 32'h54535f53; wl_n1 <= 32'h00545241; `CALL(S_WCHECK, S_RID_S1) end   // "S_START"
            S_RID_S1: begin
                if (rv0[31]) begin err_code <= 8'hBD; st <= S_HALT; end
                else begin firstspritelump <= rv0 + 1; wl_n0 <= 32'h4e455f53; wl_n1 <= 32'h00000044; `CALL(S_WCHECK, S_RID_S2) end   // "S_END"
            end
            S_RID_S2: begin
                if (rv0[31]) begin err_code <= 8'hBE; st <= S_HALT; end
                else begin lastspritelump <= rv0 - 1; numspritelumps <= rv0 - firstspritelump; rid_spr <= 0; st <= S_RID_S3; end
            end
            S_RID_S3: begin
                if (rid_spr == NUMSPRITES) st <= S_RID_E0;
                else begin rid_cur <= upc4(rid_sprnames[rid_spr[7:0]]); rid_maxframe <= 32'hFFFFFFFF; rid_f <= 0; st <= S_RID_S4; end
            end
            S_RID_S4: begin                                    // sprtemp: rotate -1, lumps -1, flips 0
                if (rid_f == 29) begin rid_l <= firstspritelump; st <= S_RID_S5; end
                else begin
                    rid_srot[rid_f[4:0]] <= 2'b11; rid_sflip[rid_f[4:0]] <= 8'd0;
                    rid_slump[{rid_f[4:0], 3'd0}] <= 32'hFFFFFFFF; rid_slump[{rid_f[4:0], 3'd1}] <= 32'hFFFFFFFF;
                    rid_slump[{rid_f[4:0], 3'd2}] <= 32'hFFFFFFFF; rid_slump[{rid_f[4:0], 3'd3}] <= 32'hFFFFFFFF;
                    rid_slump[{rid_f[4:0], 3'd4}] <= 32'hFFFFFFFF; rid_slump[{rid_f[4:0], 3'd5}] <= 32'hFFFFFFFF;
                    rid_slump[{rid_f[4:0], 3'd6}] <= 32'hFFFFFFFF; rid_slump[{rid_f[4:0], 3'd7}] <= 32'hFFFFFFFF;
                    rid_f <= rid_f + 1;
                end
            end
            S_RID_S5: begin
                if ($signed(rid_l) > $signed(lastspritelump)) begin rid_f <= 0; st <= S_RID_S20; end
                else `MRD((wad_dir >> 2) + (rid_l << 2) + 2, S_RID_S6)
            end
            S_RID_S6: begin                                    // places 1-4, capitals or not
                if (upc4(cutname({32'd0, mrd})) != rid_cur) begin rid_l <= rid_l + 1; st <= S_RID_S5; end
                else `MRD((wad_dir >> 2) + (rid_l << 2) + 3, S_RID_S7)
            end
            S_RID_S7: begin                                    // raw name bytes 4..7 (a small letter is fatal)
                rid_nb <= mrd; rid_ifr <= {24'd0, mrd[7:0]} - 32'd65; rid_irot <= {24'd0, mrd[15:8]} - 32'd48;
                rid_iflip <= 1'b0; rid_inst2 <= 1'b0; st <= S_RID_S10;
            end
            // R_InstallSpriteLump(rid_l, rid_ifr, rid_irot, rid_iflip)
            S_RID_S10: begin
                if (rid_ifr >= 29 || rid_irot > 8) begin err_code <= 8'hBF; st <= S_HALT; end   // Bad frame characters
                else begin
                    if ($signed(rid_ifr) > $signed(rid_maxframe)) rid_maxframe <= rid_ifr;
                    st <= S_RID_S11;
                end
            end
            S_RID_S11: begin
                if (rid_irot == 0) begin
                    if (rid_srot[rid_ifr[4:0]] == 2'b00) begin err_code <= 8'hC8; st <= S_HALT; end        // multip rot=0 lump
                    else if (rid_srot[rid_ifr[4:0]] == 2'b01) begin err_code <= 8'hC9; st <= S_HALT; end   // rotations and a rot=0 lump
                    else begin
                        rid_srot[rid_ifr[4:0]] <= 2'b00; rid_sflip[rid_ifr[4:0]] <= rid_iflip ? 8'hFF : 8'h00;
                        rid_slump[{rid_ifr[4:0], 3'd0}] <= rid_l; rid_slump[{rid_ifr[4:0], 3'd1}] <= rid_l;
                        rid_slump[{rid_ifr[4:0], 3'd2}] <= rid_l; rid_slump[{rid_ifr[4:0], 3'd3}] <= rid_l;
                        rid_slump[{rid_ifr[4:0], 3'd4}] <= rid_l; rid_slump[{rid_ifr[4:0], 3'd5}] <= rid_l;
                        rid_slump[{rid_ifr[4:0], 3'd6}] <= rid_l; rid_slump[{rid_ifr[4:0], 3'd7}] <= rid_l;
                        st <= S_RID_S12;
                    end
                end else begin
                    if (rid_srot[rid_ifr[4:0]] == 2'b00) begin err_code <= 8'hC9; st <= S_HALT; end         // rotations and a rot=0 lump
                    else if (rid_slump[{rid_ifr[4:0], rid_irot_m1}] != 32'hFFFFFFFF) begin err_code <= 8'hCA; st <= S_HALT; end   // two lumps
                    else begin
                        rid_srot[rid_ifr[4:0]] <= 2'b01;
                        rid_slump[{rid_ifr[4:0], rid_irot_m1}] <= rid_l;
                        rid_sflip[rid_ifr[4:0]] <= (rid_sflip[rid_ifr[4:0]] & ~(8'd1 << rid_irot_m1)) | ({7'd0, rid_iflip} << rid_irot_m1);
                        st <= S_RID_S12;
                    end
                end
            end
            S_RID_S12: begin
                if (!rid_inst2 && rid_nb[23:16] != 8'd0) begin    // second picture of the lump, mirrored
                    rid_inst2 <= 1'b1; rid_iflip <= 1'b1;
                    rid_ifr <= {24'd0, rid_nb[23:16]} - 32'd65; rid_irot <= {24'd0, rid_nb[31:24]} - 32'd48;
                    st <= S_RID_S10;
                end else begin rid_l <= rid_l + 1; st <= S_RID_S5; end
            end
            // checks (frames 0..maxframe)
            S_RID_S20: begin
                if ($signed(rid_f) > $signed(rid_maxframe)) begin rid_f <= 0; st <= S_RID_S30; end
                else if (rid_srot[rid_f[4:0]] == 2'b11) begin err_code <= 8'hCB; st <= S_HALT; end      // is missing (gap)
                else if (rid_srot[rid_f[4:0]] == 2'b01 &&
                         (rid_slump[{rid_f[4:0], 3'd0}] == 32'hFFFFFFFF || rid_slump[{rid_f[4:0], 3'd1}] == 32'hFFFFFFFF ||
                          rid_slump[{rid_f[4:0], 3'd2}] == 32'hFFFFFFFF || rid_slump[{rid_f[4:0], 3'd3}] == 32'hFFFFFFFF ||
                          rid_slump[{rid_f[4:0], 3'd4}] == 32'hFFFFFFFF || rid_slump[{rid_f[4:0], 3'd5}] == 32'hFFFFFFFF ||
                          rid_slump[{rid_f[4:0], 3'd6}] == 32'hFFFFFFFF || rid_slump[{rid_f[4:0], 3'd7}] == 32'hFFFFFFFF)) begin
                    err_code <= 8'hCC; st <= S_HALT;                                                      // is missing rotations
                end else rid_f <= rid_f + 1;
            end
            // SPRDEF records of the 29 frames
            S_RID_S30: begin
                if (rid_f == 29) begin rid_spr <= rid_spr + 1; st <= S_RID_S3; end
                else begin
                    rid_sa <= SPRDEF_BASE + ((rid_spr * 29 + rid_f) << 4);
                    rid_pres <= ($signed(rid_f) <= $signed(rid_maxframe));
                    rid_r <= 0;
                    `MWR(SPRDEF_BASE + ((rid_spr * 29 + rid_f) << 4) + SF_ROTATE,
                         ($signed(rid_f) <= $signed(rid_maxframe)) ? {{30{rid_srot[rid_f[4:0]][1]}}, rid_srot[rid_f[4:0]]} : 32'hFFFFFFFF, S_RID_S31)
                end
            end
            S_RID_S31: begin
                if (rid_r == 8) `MWR(rid_sa + SF_FLIP, rid_pres ? {24'd0, rid_sflip[rid_f[4:0]]} : 32'd0, S_RID_S32)
                else begin
                    rid_r <= rid_r + 1;
                    `MWR(rid_sa + SF_LUMP + rid_r, rid_pres ? rid_slump[{rid_f[4:0], rid_r[2:0]}] : 32'hFFFFFFFF, S_RID_S31)
                end
            end
            S_RID_S32: begin rid_f <= rid_f + 1; `MWR(rid_sa + SF_NUMFRAMES, (rid_f == 0) ? rid_maxframe + 1 : 32'd0, S_RID_S30) end
            // ---- colors and sky (ch03 §4.6, ch09 §6.3) ----
            S_RID_E0: begin wl_n0 <= 32'h59414c50; wl_n1 <= 32'h004c4150; `CALL(S_WCHECK, S_RID_E1) end   // "PLAYPAL"
            S_RID_E1: begin
                if (rv0[31]) begin err_code <= 8'hCD; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_RID_E2) end
            end
            S_RID_E2: begin playpal_ba <= rv0; wl_n0 <= 32'h4f4c4f43; wl_n1 <= 32'h50414d52; `CALL(S_WCHECK, S_RID_E3) end   // "COLORMAP"
            S_RID_E3: begin
                if (rv0[31]) begin err_code <= 8'hCE; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_RID_E4) end
            end
            S_RID_E4: begin colormaps_ba <= rv0; wl_n0 <= 32'h4b535f46; wl_n1 <= 32'h00003159; `CALL(S_WCHECK, S_RID_E5) end   // "F_SKY1"
            S_RID_E5: begin
                if (rv0[31]) begin err_code <= 8'hCF; st <= S_HALT; end
                else begin skyflatnum <= rv0 - firstflat; `POPF(S_RID_RST) end
            end
            S_RID_RST: st <= `FRAME_RET;

            // =====================================================================================
            // R_CheckTextureNumForName(n0, n1) (ch03 §4.3) -- leaf; the FIRST texture with the name counts
            S_R_CHECKTEXTURENUMFORNAME: begin
                rtn_n0 <= upc4(R_CheckTextureNumForName_n0); rtn_n1 <= upc4(R_CheckTextureNumForName_n1);
                rtn_fatal <= 1'b0; st <= S_RTN_1;
            end
            S_RTN_1: begin
                if (rtn_n0[7:0] == 8'h2D) begin rv0 <= 32'd0; `RET_LEAF; end      // "-" = no texture
                else begin rtn_i <= 0; st <= S_RTN_2; end
            end
            S_RTN_2: begin
                if ($signed(rtn_i) >= $signed(numtextures)) begin
                    if (rtn_fatal) begin err_code <= 8'hC4; st <= S_HALT; end      // R_TextureNumForName: not found
                    else begin rv0 <= 32'hFFFFFFFF; `RET_LEAF; end
                end else `MRD(TEXINFO_BASE + (rtn_i << 4) + TX_NAME0, S_RTN_3)
            end
            S_RTN_3: begin
                if (mrd != rtn_n0) begin rtn_i <= rtn_i + 1; st <= S_RTN_2; end
                else `MRD(TEXINFO_BASE + (rtn_i << 4) + TX_NAME1, S_RTN_4)
            end
            S_RTN_4: begin
                if (mrd == rtn_n1) begin rv0 <= rtn_i; `RET_LEAF; end
                else begin rtn_i <= rtn_i + 1; st <= S_RTN_2; end
            end
            // R_TextureNumForName(ba) -- leaf (private read helper), fatal if missing
            S_R_TEXTURENUMFORNAME: `B2RD(R_TextureNumForName_ba, S_RTN_5)
            S_RTN_5: begin {rtn_n1, rtn_n0} <= b2_name8; rtn_fatal <= 1'b1; st <= S_RTN_1; end
            // R_TextureHeight(tex) -- leaf
            S_R_TEXTUREHEIGHT: `MRD(TEXINFO_BASE + (R_TextureHeight_tex << 4) + TX_HEIGHT, S_RTH_1)
            S_RTH_1: begin rv0 <= mrd << 16; `RET_LEAF; end
            // R_CheckFlatNumForName(n0, n1) (ch03 §4.4) -- calls W_CheckNumForName
            S_R_CHECKFLATNUMFORNAME: begin
                `PUSHF(480'd0);
                wl_n0 <= upc4(R_CheckFlatNumForName_n0); wl_n1 <= upc4(R_CheckFlatNumForName_n1);
                `CALL(S_WCHECK, S_RFN_1)
            end
            S_RFN_1: begin rv0 <= rv0[31] ? 32'hFFFFFFFF : rv0 - firstflat; `POPF(S_RFN_RST) end
            S_RFN_RST: st <= `FRAME_RET;
            // R_FlatNumForName(ba): among ALL lumps, last one wins; fatal if missing
            S_R_FLATNUMFORNAME: begin `PUSHF(480'd0); `B2RD(R_FlatNumForName_ba, S_RFN_2) end
            S_RFN_2: begin {wl_n1, wl_n0} <= b2_name8; `CALL(S_WCHECK, S_RFN_3) end
            S_RFN_3: begin
                if (rv0[31]) begin err_code <= 8'hC5; st <= S_HALT; end            // R_FlatNumForName: not found
                else begin rv0 <= rv0 - firstflat; `POPF(S_RFN_RST) end
            end

            // =====================================================================================
            // D_ApplyDehacked (ch15; model/dehacked.c).  Non-leaf (calls W_CheckNumForName, lump position).
            S_D_APPLYDEHACKED: begin `PUSHF(480'd0); wpn_we <= 1'b0; deh_i <= 0; st <= S_DEH_I0; end
            S_DEH_I0: begin                                    // cheat codes = originals (15 §5); bg names unpatched
                if (deh_i == 17) begin deh_i <= 0; deh_tp <= 0; st <= S_DEH_I1; end
                else begin
                    cheatseq16[deh_i[4:0]] <= deh_cheat_orig(deh_i[4:0]);
                    if (deh_i < 11) begin deh_bgflat[deh_i[3:0]] <= 32'd0; deh_bgflat1[deh_i[3:0]] <= 32'd0; end
                    deh_i <= deh_i + 1;
                end
            end
            S_DEH_I1: begin                                    // per text: no replacement
                if (deh_i == DEH_NUMTEXTS) st <= S_DEH_I2;
                else begin deh_i <= deh_i + 1; `MWR(DEH_REDIR_BASE + deh_i, 32'd0, S_DEH_I1) end
            end
            S_DEH_I2: begin wl_n0 <= 32'h45455246; wl_n1 <= 32'h4d4f4f44; `CALL(S_WCHECK, S_DEH_I3) end   // "FREEDOOM"
            S_DEH_I3: begin
                if (rv0[31]) st <= S_DEH_EXIT;
                else begin wl_n0 <= 32'h41484544; wl_n1 <= 32'h44454b43; `CALL(S_WCHECK, S_DEH_I4) end   // "DEHACKED"
            end
            S_DEH_I4: begin
                if (rv0[31]) st <= S_DEH_EXIT;
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_DEH_I5) end
            end
            S_DEH_I5: begin                                    // deh_parse
                deh_lp <= rv0; deh_lend <= rv0 + rv1; deh_ext <= 1'b0; b2_cwv <= 1'b0;
                deh_rlret <= S_DEH_H0; st <= S_DEH_RL0;
            end
            // 15 §2: the first line must be exactly one of the two
            S_DEH_H0: begin
                if (!deh_ok || deh_n != 28) st <= S_DEH_EXIT;   // "wrong first line, patch not applied"
                else begin deh_i <= 0; deh_m3 <= 1'b1; deh_m2 <= 1'b1; st <= S_DEH_H1; end
            end
            S_DEH_H1: begin
                if (deh_i == 28) begin
                    if (deh_m3 || deh_m2) begin deh_block <= DB_NONE; deh_frame <= 32'hFFFFFFFF; st <= S_DEH_L0; end
                    else st <= S_DEH_EXIT;
                end else begin
                    if (deh_line[deh_i[11:0]] != DEH_HDR30[deh_i[4:0]*8 +: 8]) deh_m3 <= 1'b0;
                    if (deh_line[deh_i[11:0]] != DEH_HDR23[deh_i[4:0]*8 +: 8]) deh_m2 <= 1'b0;
                    deh_i <= deh_i + 1;
                end
            end
            // ---- one line ----
            S_DEH_L0: begin deh_rlret <= S_DEH_L1; st <= S_DEH_RL0; end
            S_DEH_L1: begin
                if (!deh_ok) st <= S_DEH_EXIT;
                else begin deh_s <= 0; st <= S_DEH_L2; end
            end
            S_DEH_L2: begin
                if (deh_s < deh_n && isspc(deh_line[deh_s[11:0]])) deh_s <= deh_s + 1;
                else st <= S_DEH_L3;
            end
            S_DEH_L3: begin
                if (deh_s < deh_n && deh_line[deh_s[11:0]] == 8'h23) begin deh_k <= deh_s; deh_sh <= 192'd0; st <= S_DEH_C0; end   // '#'
                else if (deh_s == deh_n) begin deh_block <= DB_NONE; st <= S_DEH_L0; end   // empty line ends a block
                else if (deh_block == DB_NONE) begin deh_k <= deh_s; deh_nm <= 160'd0; deh_nl <= 0; st <= S_DEH_W1; end
                else begin deh_k <= deh_s; st <= S_DEH_Q1; end
            end
            // comment: strstr(s, "*allow-extended-strings*")
            S_DEH_C0: begin
                if (deh_k >= deh_n) st <= S_DEH_L0;
                else begin
                    deh_sh <= {deh_line[deh_k[11:0]], deh_sh[191:8]};
                    if ({deh_line[deh_k[11:0]], deh_sh[191:8]} == DEH_EXTSTR) deh_ext <= 1'b1;
                    deh_k <= deh_k + 1;
                end
            end
            // heading outside a block: first word (at most 63 characters)
            S_DEH_W1: begin
                if (deh_k < deh_n && !isspc(deh_line[deh_k[11:0]]) && deh_nl < 63) begin
                    if (deh_nl < 20) deh_nm[deh_nl[4:0]*8 +: 8] <= deh_line[deh_k[11:0]];
                    deh_nl <= deh_nl + 1; deh_k <= deh_k + 1;
                end else st <= S_DEH_W2;
            end
            S_DEH_W2: begin
                case ((deh_nl <= 20) ? deh_block_word(deh_lcnm) : 3'd0)
                    3'd1: begin deh_block <= DB_FRAME; deh_frame <= 32'hFFFFFFFF; st <= S_DEH_W3; end
                    3'd2: begin if (deh_ext) deh_block <= DB_STRINGS; st <= S_DEH_L0; end
                    3'd3: begin deh_block <= DB_CHEAT; st <= S_DEH_L0; end
                    3'd4: begin deh_block <= DB_SKIP; st <= S_DEH_L0; end   // TODO(flow): Thing..Pointer not used by Freedoom
                    default: st <= S_DEH_L0;                                // unknown words are ignored
                endcase
            end
            S_DEH_W3: begin                                    // parse_int(trim(s + n))
                if (deh_k < deh_n && isspc(deh_line[deh_k[11:0]])) deh_k <= deh_k + 1;
                else begin deh_pe <= deh_n; deh_piret <= S_DEH_W4; st <= S_DEH_PI0; end
            end
            S_DEH_W4: begin                                    // 15 §3: missing / outside 0..966 / not exactly "Frame": no effect
                if (deh_pok && !deh_pv[31] && $signed(deh_pv) <= NUMSTATES - 1 && deh_nl == 5 && deh_nm == DEH_W_FRAME)
                    deh_frame <= deh_pv;
                st <= S_DEH_L0;
            end
            // line inside a block: name = value, split at the first '='
            S_DEH_Q1: begin
                if (deh_k >= deh_n) st <= S_DEH_L0;            // lines without '=' ignored
                else if (deh_line[deh_k[11:0]] == 8'h3D) begin deh_eq <= deh_k; deh_ne <= deh_k; st <= S_DEH_Q2; end
                else deh_k <= deh_k + 1;
            end
            S_DEH_Q2: begin
                if (deh_ne > deh_s && isspc(deh_line[deh_ne[11:0] - 12'd1])) deh_ne <= deh_ne - 1;
                else begin deh_k <= deh_s; deh_nm <= 160'd0; deh_nl <= 0; st <= S_DEH_Q3; end
            end
            S_DEH_Q3: begin
                if (deh_k < deh_ne) begin
                    if (deh_nl < 20) deh_nm[deh_nl[4:0]*8 +: 8] <= deh_line[deh_k[11:0]];
                    deh_nl <= deh_nl + 1; deh_k <= deh_k + 1;
                end else begin deh_vs <= deh_eq + 1; st <= S_DEH_Q4; end
            end
            S_DEH_Q4: begin
                if (deh_vs < deh_n && isspc(deh_line[deh_vs[11:0]])) deh_vs <= deh_vs + 1;
                else begin deh_ve <= deh_n; st <= S_DEH_Q5; end
            end
            S_DEH_Q5: begin
                if (deh_ve > deh_vs && isspc(deh_line[deh_ve[11:0] - 12'd1])) deh_ve <= deh_ve - 1;
                else case (deh_block)
                    DB_FRAME:   begin deh_k <= deh_vs; deh_pe <= deh_ve; deh_piret <= S_DEH_FR0; st <= S_DEH_PI0; end
                    DB_STRINGS: st <= S_DEH_SL0;
                    DB_CHEAT:   st <= S_DEH_CH0;
                    default:    st <= S_DEH_L0;
                endcase
            end
            // parse_int from deh_k up to deh_pe -> deh_pv, deh_pok (15 §3; 32-bit wraparound)
            S_DEH_PI0: begin
                deh_pv <= 0; deh_pok <= 1'b0; deh_neg <= 1'b0;
                if (deh_k < deh_pe && (deh_line[deh_k[11:0]] == 8'h2B || deh_line[deh_k[11:0]] == 8'h2D)) begin
                    deh_neg <= (deh_line[deh_k[11:0]] == 8'h2D); deh_k <= deh_k + 1;
                end
                st <= S_DEH_PI1;
            end
            S_DEH_PI1: begin
                if (deh_k < deh_pe && deh_line[deh_k[11:0]] >= 8'h30 && deh_line[deh_k[11:0]] <= 8'h39) begin
                    deh_pv <= (deh_pv << 3) + (deh_pv << 1) + {24'd0, deh_line[deh_k[11:0]] - 8'h30};
                    deh_pok <= 1'b1; deh_k <= deh_k + 1;
                end else begin
                    if (deh_neg) deh_pv <= 32'd0 - deh_pv;
                    st <= deh_piret;
                end
            end
            // ---- Frame line (15 §3) ----
            S_DEH_FR0: begin
                if (deh_frame == NUMSTATES - 1) begin              // state 966 changes the fist (mistake kept)
                    case ((deh_nl <= 20) ? deh_frame_name(deh_lcnm) : 3'd0)
                        3'd3: begin wpn_we <= 1'b1; wpn_wa <= 7'd0 + WI_AMMO_B2;  wpn_wd <= deh_pv; st <= S_DEH_FR1; end   // Duration
                        3'd7: begin wpn_we <= 1'b1; wpn_wa <= 7'd0 + WI_UP_B2;    wpn_wd <= deh_pv; st <= S_DEH_FR1; end   // Codep frame
                        3'd4: begin wpn_we <= 1'b1; wpn_wa <= 7'd0 + WI_DOWN_B2;  wpn_wd <= deh_pv; st <= S_DEH_FR1; end   // Next frame
                        3'd5: begin wpn_we <= 1'b1; wpn_wa <= 7'd0 + WI_READY_B2; wpn_wd <= deh_pv; st <= S_DEH_FR1; end   // Unknown 1
                        3'd6: begin wpn_we <= 1'b1; wpn_wa <= 7'd0 + WI_ATK_B2;   wpn_wd <= deh_pv; st <= S_DEH_FR1; end   // Unknown 2
                        default: st <= S_DEH_EXIT;                 // "state 966: unknown name, patch reading ends"
                    endcase
                end else if (deh_frame[31]) st <= S_DEH_L0;        // block without effect
                else begin
                    stt_a <= deh_frame[9:0]; stt_wd <= deh_pv;
                    case ((deh_nl <= 20) ? deh_frame_name(deh_lcnm) : 3'd0)
                        3'd1: begin stt_wf <= 3'd0; stt_we <= 1'b1; end   // Sprite number    -> ST_SPRITE
                        3'd2: begin stt_wf <= 3'd1; stt_we <= 1'b1; end   // Sprite subnumber -> ST_FRAME
                        3'd3: begin stt_wf <= 3'd2; stt_we <= 1'b1; end   // Duration         -> ST_TICS
                        3'd4: begin stt_wf <= 3'd4; stt_we <= 1'b1; end   // Next frame       -> ST_NEXT
                        3'd5: begin stt_wf <= 3'd5; stt_we <= 1'b1; end   // Unknown 1        -> ST_MISC1
                        3'd6: begin stt_wf <= 3'd6; stt_we <= 1'b1; end   // Unknown 2        -> ST_MISC2
                        default: ;                                        // other names ignored
                    endcase
                    st <= S_DEH_L0;
                end
            end
            S_DEH_FR1: begin wpn_we <= 1'b0; st <= S_DEH_L0; end
            // ---- [STRINGS] line (15 §4) ----
            S_DEH_SL0: begin
                if (deh_nl <= 20 && deh_bg_idx(deh_nm) != 4'd15) begin   // finale background: name8(value)
                    deh_b <= deh_bg_idx(deh_nm); deh_k <= 0; deh_v64 <= 64'd0; st <= S_DEH_SB0;
                end else begin deh_i <= 0; st <= S_DEH_SL1; end
            end
            S_DEH_SB0: begin
                if (deh_k < 8 && deh_vs + deh_k < deh_ve) begin
                    deh_v64[deh_k[2:0]*8 +: 8] <= upc4({24'd0, deh_line[deh_vs[11:0] + deh_k[11:0]]}) & 32'hFF;
                    deh_k <= deh_k + 1;
                end else begin
                    deh_bgflat[deh_b] <= deh_v64[31:0]; deh_bgflat1[deh_b] <= deh_v64[63:32]; st <= S_DEH_L0;
                end
            end
            S_DEH_SL1: begin
                if (deh_i == DEH_NUMTEXTS) st <= S_DEH_L0;
                else if (deh_pn_i[165] && deh_nl <= 20 && deh_nl[4:0] == deh_pn_i[164:160] && deh_nm == deh_pn_i[159:0]) begin
                    deh_ci <= deh_cls_i;
                    if (deh_cls_i[9]) deh_i <= deh_i + 1;   // EMPTYSTRING, chat macros, D_CDROM: no effect
                    else if (deh_txt_ofs(deh_i[8:0]) == TXT_ASK_QUICKSAVE || deh_txt_ofs(deh_i[8:0]) == TXT_ASK_QUICKLOAD) begin
                        deh_k <= deh_vs; deh_mn <= 0; deh_mo <= 1'b0; st <= S_DEH_SM0;   // place markers
                    end else begin deh_j <= 0; st <= S_DEH_SJ0; end
                end else deh_i <= deh_i + 1;
            end
            S_DEH_SM0: begin                                   // count_markers(value)
                if (deh_k >= deh_ve) st <= S_DEH_SM1;
                else if (deh_line[deh_k[11:0]] == 8'h25 && deh_k + 1 < deh_ve) begin
                    if (deh_line[deh_k[11:0] + 12'd1] == 8'h73) deh_mn <= deh_mn + 1; else deh_mo <= 1'b1;
                    deh_k <= deh_k + 2;
                end else deh_k <= deh_k + 1;
            end
            S_DEH_SM1: begin
                if (deh_mn > 1 || deh_mo) begin deh_i <= deh_i + 1; st <= S_DEH_SL1; end   // English text stays
                else begin deh_j <= 0; st <= S_DEH_SJ0; end   // TODO(flow): without %s the value is shown without the name
            end
            // this text and every other text with the same English wording
            S_DEH_SJ0: begin
                if (deh_j == DEH_NUMTEXTS) begin deh_i <= deh_i + 1; st <= S_DEH_SL1; end
                else if (!deh_cls_j[9] && deh_cls_j[8:0] == deh_ci[8:0]) begin
                    if ($signed(deh_tp + (deh_ve - deh_vs) + 1) > DEH_TEXT_BYTES) begin err_code <= 8'hC0; st <= S_HALT; end   // text RAM full
                    else begin deh_len <= deh_ve - deh_vs; deh_k <= 0; st <= S_DEH_ST0; end
                end else deh_j <= deh_j + 1;
            end
            S_DEH_ST0: begin                                   // store_text(j, value)
                deh_wba <= DEH_TEXT_BASE * 4 + deh_tp + deh_k;
                if (deh_k < deh_len) begin deh_c <= deh_line[deh_vs[11:0] + deh_k[11:0]]; st <= S_DEH_ST1; end
                else begin deh_c <= 8'd0; st <= S_DEH_ST2; end
            end
            S_DEH_ST1: begin deh_k <= deh_k + 1; `MWRB(deh_wba, deh_c, S_DEH_ST0) end
            S_DEH_ST2: `MWRB(deh_wba, deh_c, S_DEH_ST3)
            S_DEH_ST3: `MWR(DEH_REDIR_BASE + deh_j, DEH_TEXT_BASE * 4 + deh_tp, S_DEH_ST4)
            S_DEH_ST4: begin deh_tp <= deh_tp + deh_len + 1; deh_j <= deh_j + 1; st <= S_DEH_SJ0; end
            // ---- Cheat line (15 §5) ----
            S_DEH_CH0: begin
                if (deh_nl > 20 || deh_cheat_idx(deh_lcnm) == 5'd31) st <= S_DEH_L0;   // unknown names ignored
                else begin
                    deh_b <= deh_cheat_idx(deh_lcnm); deh_k <= 0;
                    deh_cmax <= deh_cheat_orig(deh_cheat_idx(deh_lcnm)) >> 128;
                    st <= S_DEH_CH1;
                end
            end
            S_DEH_CH1: begin                                   // cut to the original length, ends before a byte 255
                if (deh_k < deh_cmax && deh_vs + deh_k < deh_ve && deh_line[deh_vs[11:0] + deh_k[11:0]] != 8'hFF) begin
                    cheatseq16[deh_b][deh_k[3:0]*8 +: 8] <= deh_line[deh_vs[11:0] + deh_k[11:0]];
                    deh_k <= deh_k + 1;
                end else begin cheatseq16[deh_b][deh_k[3:0]*8 +: 8] <= 8'd0; st <= S_DEH_L0; end
                // TODO(flow): cheats themselves are not modelled (15 §5)
            end
            // ---- read_line (15 §2, §4 backslashes) -> deh_line[0..deh_n-1], deh_ok; returns to deh_rlret ----
            S_DEH_RL0: begin
                deh_n <= 0;
                if (deh_lp >= deh_lend) begin deh_ok <= 1'b0; st <= deh_rlret; end
                else st <= S_DEH_RL1;
            end
            S_DEH_RL1: begin
                if (deh_lp >= deh_lend) st <= S_DEH_RLE;
                else `B2RB(deh_lp, S_DEH_RL2)
            end
            S_DEH_RL2: begin
                deh_c <= b2_rbq; deh_lp <= deh_lp + 1;
                if (b2_rbq == 8'd0) st <= S_DEH_RL1;                               // bytes of value 0 are ignored
                else if (b2_rbq == 8'd13) begin                                     // CR just before LF
                    if (deh_lp + 1 < deh_lend) `B2RB(deh_lp + 1, S_DEH_RL3)
                    else st <= S_DEH_RLA;
                end
                else if (b2_rbq == 8'd10) st <= S_DEH_RLE;
                else if (deh_ext && b2_rbq == 8'h5C) st <= S_DEH_RLB0;              // backslash
                else st <= S_DEH_RLA;
            end
            S_DEH_RL3: st <= (b2_rbq == 8'd10) ? S_DEH_RL1 : S_DEH_RLA;
            S_DEH_RLB0: begin
                if (deh_lp < deh_lend) `B2RB(deh_lp, S_DEH_RLB1)
                else st <= S_DEH_RLE;                          // backslash at the end of the lump: dropped
            end
            S_DEH_RLB1: begin
                deh_d <= b2_rbq;
                if (b2_rbq == 8'd0) begin deh_lp <= deh_lp + 1; st <= S_DEH_RLB0; end   // (zero bytes ignored)
                else if (b2_rbq == 8'd13 && deh_lp + 1 < deh_lend) `B2RB(deh_lp + 1, S_DEH_RLB2)
                else st <= S_DEH_RLB3;
            end
            S_DEH_RLB2: begin
                if (b2_rbq == 8'd10) begin deh_lp <= deh_lp + 1; deh_d <= 8'd10; end
                st <= S_DEH_RLB3;
            end
            S_DEH_RLB3: begin
                deh_lp <= deh_lp + 1;
                if (deh_d == 8'h6E) begin deh_c <= 8'd10; st <= S_DEH_RLA; end     // \n
                else if (deh_d == 8'd10) st <= S_DEH_RLW;                           // join the next line
                else begin deh_c <= deh_d; st <= S_DEH_RLA; end                     // backslash dropped
            end
            S_DEH_RLW: begin
                if (deh_lp < deh_lend) `B2RB(deh_lp, S_DEH_RLW1)
                else st <= S_DEH_RL1;
            end
            S_DEH_RLW1: begin
                if (b2_rbq == 8'h20 || b2_rbq == 8'h09) begin deh_lp <= deh_lp + 1; st <= S_DEH_RLW; end
                else st <= S_DEH_RL1;
            end
            S_DEH_RLA: begin
                if (deh_n < 4095) begin deh_line[deh_n[11:0]] <= deh_c; deh_n <= deh_n + 1; end
                st <= S_DEH_RL1;
            end
            S_DEH_RLE: begin deh_ok <= 1'b1; st <= deh_rlret; end
            S_DEH_EXIT: `POPF(S_DEH_RST)
            S_DEH_RST: st <= `FRAME_RET;
