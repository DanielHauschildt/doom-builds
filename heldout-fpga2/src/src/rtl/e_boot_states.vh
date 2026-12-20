// e_boot_states.vh -- boot: header, boot order of main.c, palette loader, WAD directory functions.
            S_BOOT:  `MRD(25'd0, S_BOOT1)
            S_BOOT1: begin
                if (mrd != 32'h44415749 && mrd != 32'h44415750) begin err_code <= 8'h01; st <= S_HALT; end
                else `MRD(25'd1, S_BOOT2)
            end
            S_BOOT2: begin numlumps <= mrd; `MRD(25'd2, S_BOOT3) end
            S_BOOT3: begin
                wad_dir <= mrd;
                if (mrd[1:0] != 2'b00) begin err_code <= 8'h02; st <= S_HALT; end
                // flow: start values, D_IdentifyVersion (16 §16.2).  FL_PRESENT: e_flow.vh is not blanked.
`ifdef FL_PRESENT
                else `CALL(S_FL_BOOTINIT, S_BOOT4)
`else
                else st <= S_BOOT4;
`endif
            end
            // ---- boot order of main.c (01 §1.1) ----
            S_BOOT4: `CALL(S_D_APPLYDEHACKED, S_BOOT5)        // 15 §1 / 16 §16.2.4
            S_BOOT5: `CALL(S_R_INITDATA, S_BOOT6)
            S_BOOT6: `CALL(S_P_INITSWITCHLIST, S_BOOT7)
            S_BOOT7: `CALL(S_P_INITPICANIMS, S_BOOT8)
            S_BOOT8: begin wl_n0 <= 32'h59414C50; wl_n1 <= 32'h004C4150; `CALL(S_WCHECK, S_BOOT9) end   // "PLAYPAL"
            S_BOOT9: begin
                if (rv0[31]) begin err_code <= 8'h05; st <= S_HALT; end
                else begin wl_lump <= rv0; `CALL(S_WPOS, S_BOOT10) end
            end
            S_BOOT10: begin   // then flow: players, the title loop, the main loop
                pal_base_ba <= rv0;
`ifdef FL_PRESENT
                st <= S_FL_MAIN;
`else
                st <= S_IDLE;
`endif
            end
            // ---- load palette pal_sel of PLAYPAL into the video palette (leaf) ----
            S_PAL: begin pal_ba <= pal_base_ba + pal_sel * 768; pal_i <= 0; st <= S_PAL3; end
            S_PAL3: `MRD((pal_ba >> 2) + pal_i * 3, S_PAL4)
            S_PAL4: begin pal_w0 <= mrd; `MRD((pal_ba >> 2) + pal_i * 3 + 1, S_PAL5) end
            S_PAL5: begin pal_w1 <= mrd; `MRD((pal_ba >> 2) + pal_i * 3 + 2, S_PAL6) end
            S_PAL6: begin pal_w2 <= mrd; pal_k <= 0; st <= S_PAL7; end
            S_PAL7: begin
                pal_we <= 1'b1; pal_idx <= {pal_i[5:0], pal_k};
                pal_rgb <= {pal_bytes[pal_k*24 +: 8], pal_bytes[pal_k*24+8 +: 8], pal_bytes[pal_k*24+16 +: 8]};
                pal_k <= pal_k + 1'b1;
                if (pal_k == 2'd3) begin
                    pal_i <= pal_i + 1;
                    if (pal_i == 63) `RET_LEAF;
                    else st <= S_PAL3;
                end
            end
            S_IDLE: st <= S_IDLE;
            // ---- W_CheckNumForName (leaf): last lump with the name wins ----
            S_WCHECK: begin wl_l <= numlumps; st <= S_WCHECK1; end
            S_WCHECK1: begin
                if (wl_l == 0) begin rv0 <= 32'hFFFFFFFF; `RET_LEAF; end
                else begin wl_l <= wl_l - 1; `MRD((wad_dir >> 2) + ((wl_l - 1) << 2) + 2, S_WCHECK2) end
            end
            S_WCHECK2: begin
                wl_t <= mrd;
                `MRD((wad_dir >> 2) + (wl_l << 2) + 3, S_WCHECK3)
            end
            S_WCHECK3: begin
                if ({upc4(cutname({mrd, wl_t})>>32), upc4(cutname({mrd, wl_t}))} == {wl_n1, wl_n0}) begin
                    rv0 <= wl_l; `RET_LEAF;
                end else st <= S_WCHECK1;
            end
            // ---- lump position and length (leaf) ----
            S_WPOS:  `MRD((wad_dir >> 2) + (wl_lump << 2), S_WPOS1)
            S_WPOS1: begin rv0 <= mrd; `MRD((wad_dir >> 2) + (wl_lump << 2) + 1, S_WPOS2) end
            S_WPOS2: begin rv1 <= mrd; `RET_LEAF; end
