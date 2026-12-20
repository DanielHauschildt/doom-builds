// e_text_states.vh -- text reader, D_TextLen, font drawer, message line (10 §0.3, §2.1). GPLv2.
            // ---- open text tx_txt: replaced (DEH_REDIR_BASE word != 0, byte address) or the ROM ----
            S_TX_OPEN: begin
                if (tx_txt[31]) begin tx_xm <= 1'b1; tx_ptr <= {1'b0, tx_txt[30:0]}; st <= tx_ret; end   // formatted message in XM (e_am_states.vh)
                else `MRD(DEH_REDIR_BASE + txt_index(tx_txt), S_TX_OPEN1)
            end
            S_TX_OPEN1: begin
                if (mrd != 0) begin tx_xm <= 1'b1; tx_ptr <= mrd; end
                else begin tx_xm <= 1'b0; tx_ptr <= tx_txt; end
                st <= tx_ret;
            end
            // ---- next byte -> tx_c ----
            S_TX_GET: begin
                tx_ptr <= tx_ptr + 1;
                if (tx_xm) `MRD(tx_ptr >> 2, S_TX_GET3)
                else begin tx_ra <= tx_ptr[15:0]; st <= S_TX_GET1; end
            end
            S_TX_GET1: st <= S_TX_GET2;                      // ROM read latency
            S_TX_GET2: begin tx_c <= tx_q; st <= tx_ret; end
            S_TX_GET3: begin tx_c <= mrd >> {tx_ptr[1:0] - 2'd1, 3'b000}; st <= tx_ret; end   // tx_ptr already advanced
            // ---- D_TextLen(D_TextLen_txt) -> rv0 (leaf) ----
            S_D_TEXTLEN: begin tx_txt <= D_TextLen_txt; tx_ret <= S_TL0; tl_n <= 0; st <= S_TX_OPEN; end
            S_TL0: begin tx_ret <= S_TL1; st <= S_TX_GET; end
            S_TL1: if (tx_c == 0) begin rv0 <= tl_n; `RET_LEAF; end
                   else begin tl_n <= tl_n + 1; tx_ret <= S_TL1; st <= S_TX_GET; end
            // ---- the message line of a level picture (10 §2.1), after the status bar ----
            S_HU: begin
                if (message_on != 0 && hu_msg_txt != 32'hFFFFFFFF) begin
                    hu_txt <= hu_msg_txt; hu_arg <= hu_msg_arg; hu_x <= 0; hu_y <= 0; hu_ret <= S_AM_TITLE; st <= S_HU_TEXT;
                end else st <= S_AM_TITLE;                          // then the map title (e_am_states.vh)
            end
            // ---- draw a text with the font ----
            S_HU_TEXT: begin
                if (!hu_init) begin hu_k <= 0; st <= S_HU_I1; end
                else begin tx_txt <= hu_txt; tx_ret <= S_HU_T1; hu_n <= 0; hu_nest <= 1'b0; st <= S_TX_OPEN; end
            end
            S_HU_I1: begin wl_n0 <= hu_name[31:0]; wl_n1 <= hu_name[63:32]; `CALL(S_WCHECK, S_HU_I2) end
            S_HU_I2: if (rv0[31]) begin hu_ba[hu_k] <= 0; st <= S_HU_I4; end
                     else begin wl_lump <= rv0; `CALL(S_WPOS, S_HU_I3) end
            S_HU_I3: begin hu_ba[hu_k] <= rv0; st <= S_HU_I4; end
            S_HU_I4: if (hu_k == 62) begin hu_init <= 1'b1; st <= S_HU_TEXT; end
                     else begin hu_k <= hu_k + 1; st <= S_HU_I1; end
            S_HU_T1: begin tx_ret <= S_HU_T2; st <= S_TX_GET; end
            S_HU_T2: begin
                if (tx_c == 0) begin
                    if (hu_nest) begin hu_nest <= 1'b0; tx_ptr <= hu_sptr; tx_xm <= hu_sxm; st <= S_HU_T1; end
                    else st <= hu_ret;
                end else if (hu_n == 80) st <= hu_ret;                               // at most 80 characters
                else if (tx_c == 8'd37 && !hu_nest) begin tx_ret <= S_HU_T3; st <= S_TX_GET; end   // '%'
                else begin hu_ch <= hu_uc; hu_n <= hu_n + 1; st <= S_HU_T5; end
            end
            S_HU_T3: begin   // after '%': 's' puts in the text hu_arg, anything else is shown as it is
                if (tx_c == 8'd115) begin hu_sptr <= tx_ptr; hu_sxm <= tx_xm; hu_nest <= 1'b1; tx_txt <= hu_arg; tx_ret <= S_HU_T1; st <= S_TX_OPEN; end
                else begin hu_ch <= 8'd37; hu_n <= hu_n + 1; tx_ptr <= tx_ptr - 1; st <= S_HU_T5; end
            end
            S_HU_T5: begin
                if (hu_ch >= 8'd33 && hu_ch <= 8'd95 && hu_ba[hu_ch - 8'd33] != 0) `MRD(hu_ba[hu_ch - 8'd33] >> 2, S_HU_T6)   // width
                else if (hu_x + 4 >= 320) st <= hu_ret;                              // a step of 4 that reaches 320
                else begin hu_x <= hu_x + 4; st <= S_HU_T1; end
            end
            S_HU_T6: begin
                if (hu_x + $signed({1'b0, mrd[14:0]}) > 320) st <= hu_ret;            // would go beyond column 320
                else begin
                    pd_ba <= hu_ba[hu_ch - 8'd33]; pd_x <= hu_x; pd_y <= hu_y; pd_flip <= 1'b0; pd_start <= 1'b1;
                    hu_x <= hu_x + $signed({1'b0, mrd[14:0]}); st <= S_HU_T7;
                end
            end
            S_HU_T7: if (!pd_start && !pd_busy) st <= S_HU_T1;
