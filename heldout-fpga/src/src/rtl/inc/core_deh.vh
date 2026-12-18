// ===========================================================================
// core_deh.vh : the patch inside a Freedoom file (chapter 15), "Frame" blocks.
// Line by line: a line (without \r and \0) is collected in dlb[], then looked at.
// dh_mode: 0 outside a block, 1 frame block (dh_frame valid), 2 frame block without effect,
//          3 other block (skipped up to the next empty line), 9 stop (error)
// ===========================================================================
C_DEH: begin a0 <= 32'h41484544; a1 <= 32'h44454B43; `CALL(F_LUMPNUM, C_DEH + 1) end   // DEHACKED
C_DEH + 1: if (r0[31]) `RET else begin a0 <= r0; `CALL(F_LUMPPTR, C_DEH + 2) end
C_DEH + 2: begin dh_p <= r0; dh_end <= r0 + r1; dh_mode <= 0; dh_line_start <= 1; dh_k <= 0; st <= C_DEH + 3; end
// collect one line
C_DEH + 3: begin
  if (dh_p >= dh_end) begin
    if (dh_k != 0) st <= C_DEH + 10; else `RET
  end else `RD(dh_p, C_DEH + 4)
end
C_DEH + 4: begin
  dh_p <= dh_p + 1;
  if (mrd[7:0] == 8'h0A) st <= C_DEH + 10;
  else begin
    if (mrd[7:0] != 8'h0D && mrd[7:0] != 8'h00) begin
      // skip white space at the start of the line
      if (!(dh_k == 0 && (mrd[7:0] == 8'h20 || mrd[7:0] == 8'h09)) && dh_k < 63) begin dlb[dh_k[5:0]] <= mrd[7:0]; dh_k <= dh_k + 1; end
    end
    st <= C_DEH + 3;
  end
end
// look at the line (dlb[0..dh_k-1])
C_DEH + 10: begin
  dh_c <= 0; dh_val <= 0; dh_sign <= 0;
  if (dh_line_start != 0) begin
    // first line must be the header (15 2)
    dh_line_start <= 0;
    if (!(dlb[0] == "P" && dlb[1] == "a" && dlb[2] == "t" && dlb[3] == "c" && dlb[4] == "h" && dh_k >= 28)) dh_mode <= 9;
    st <= C_DEH + 11;
  end else if (dh_mode == 9) st <= C_DEH + 11;
  else if (dh_k == 0) begin dh_mode <= 0; st <= C_DEH + 11; end             // empty line ends a block
  else if (dlb[0] == "#") st <= C_DEH + 11;                                  // comment
  else if (dh_mode == 0) begin
    if (LC(dlb[0]) == "f" && LC(dlb[1]) == "r" && LC(dlb[2]) == "a" && LC(dlb[3]) == "m" && LC(dlb[4]) == "e" && (dh_k == 5 || dlb[5] == " " || dlb[5] == 8'h09)) begin
      if (dlb[0] == "F" && dlb[1] == "r" && dlb[2] == "a" && dlb[3] == "m" && dlb[4] == "e") begin dh_mode <= 1; dh_c <= 5; st <= C_DEH + 20; end
      else begin dh_mode <= 2; st <= C_DEH + 11; end
    end else if (FIRSTWORD_SKIP(dlb[0], dlb[1], dlb[2], dlb[3], dlb[4], dlb[5], dlb[6], dlb[7], dh_k)) begin dh_mode <= 3; st <= C_DEH + 11; end
    else st <= C_DEH + 11;
  end else if (dh_mode == 1) begin dh_c <= 0; st <= C_DEH + 30; end
  else st <= C_DEH + 11;
end
C_DEH + 11: begin dh_k <= 0; st <= C_DEH + 3; end
// "Frame" number: skip blanks, digits
C_DEH + 20: begin
  if (dh_c < dh_k && (dlb[dh_c[5:0]] == " " || dlb[dh_c[5:0]] == 8'h09)) dh_c <= dh_c + 1;
  else begin dh_frame <= 0; dh_tmp <= 0; st <= C_DEH + 21; end
end
C_DEH + 21: begin
  if (dh_c < dh_k && dlb[dh_c[5:0]] >= "0" && dlb[dh_c[5:0]] <= "9") begin
    dh_frame <= dh_frame * 10 + (dlb[dh_c[5:0]] - "0"); dh_tmp <= 1; dh_c <= dh_c + 1;
  end else begin
    if (dh_tmp == 0 || dh_frame > 966) dh_mode <= 2;
    st <= C_DEH + 11;
  end
end
// "name = value" in a frame block: find '='
C_DEH + 30: begin
  if (dh_c >= dh_k) st <= C_DEH + 11;                       // no equals sign: ignored
  else if (dlb[dh_c[5:0]] == "=") begin dh_tmp <= dh_c; dh_c <= dh_c + 1; st <= C_DEH + 31; end
  else dh_c <= dh_c + 1;
end
C_DEH + 31: begin   // skip blanks after '='
  if (dh_c < dh_k && (dlb[dh_c[5:0]] == " " || dlb[dh_c[5:0]] == 8'h09)) dh_c <= dh_c + 1;
  else begin dh_val <= 0; dh_sign <= 0; st <= C_DEH + 32; end
end
C_DEH + 32: begin   // optional sign
  if (dh_c < dh_k && (dlb[dh_c[5:0]] == "-" || dlb[dh_c[5:0]] == "+")) begin dh_sign <= (dlb[dh_c[5:0]] == "-"); dh_c <= dh_c + 1; end
  st <= C_DEH + 33;
end
C_DEH + 33: begin
  if (dh_c < dh_k && dlb[dh_c[5:0]] >= "0" && dlb[dh_c[5:0]] <= "9") begin dh_val <= dh_val * 10 + (dlb[dh_c[5:0]] - "0"); dh_c <= dh_c + 1; end
  else begin
    if (dh_sign != 0) dh_val <= 0 - dh_val;
    // name: dlb[0 .. dh_tmp-1] with trailing blanks removed
    dh_c <= dh_tmp;
    st <= C_DEH + 34;
  end
end
C_DEH + 34: begin
  if (dh_c != 0 && (dlb[dh_c[5:0] - 6'd1] == " " || dlb[dh_c[5:0] - 6'd1] == 8'h09)) dh_c <= dh_c - 1;
  else st <= C_DEH + 35;
end
C_DEH + 35: begin
  // dh_c = length of the name; compare (case-insensitive)
  if (dh_frame == 966) st <= C_DEH + 11;   // the fist (15 3) is not supported: ignored
  else if (dh_c == 13 && NAMEIS(13, "sprite number", dlb16)) `WR32(A_STATE(dh_frame) + ST_SPRITE, dh_val, C_DEH + 11)
  else if (dh_c == 16 && NAMEIS(16, "sprite subnumber", dlb16)) `WR32(A_STATE(dh_frame) + ST_FRAME, dh_val, C_DEH + 11)
  else if (dh_c == 8 && NAMEIS(8, "duration", dlb16)) `WR32(A_STATE(dh_frame) + ST_TICS, dh_val, C_DEH + 11)
  else if (dh_c == 10 && NAMEIS(10, "next frame", dlb16)) `WR32(A_STATE(dh_frame) + ST_NEXT, dh_val, C_DEH + 11)
  else if (dh_c == 9 && NAMEIS(9, "unknown 1", dlb16)) `WR32(A_STATE(dh_frame) + ST_MISC1, dh_val, C_DEH + 11)
  else if (dh_c == 9 && NAMEIS(9, "unknown 2", dlb16)) `WR32(A_STATE(dh_frame) + ST_MISC2, dh_val, C_DEH + 11)
  else st <= C_DEH + 11;
end
