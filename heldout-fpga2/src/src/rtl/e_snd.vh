    // e_snd.vh -- engine side of the sound output (ch 11 §6): channel parameters for rtl/sound.v.  GPLv2.
    // Progress: done -- start event (toggle) set in S_FL_SS7 from the values S_FL_SNDT found
    // (sn_len captured in S_FL_NT4); on/vol/sep are wired straight from the chan_* arrays.
    // No states of its own (range 15700..15899 reserved).
    reg         sn_tgl = 1'b0;          // toggles once per started sound
    reg  [2:0]  sn_ch;
    reg  [31:0] sn_addr;                // byte address of the first played sample (lump + 8 + 16)
    reg  [31:0] sn_len;                 // played samples (c - 32)
    reg  [15:0] sn_rate;
    assign snd_tgl = sn_tgl; assign snd_ch = sn_ch; assign snd_addr = sn_addr; assign snd_len = sn_len; assign snd_rate = sn_rate;
    genvar sn_g;
    generate for (sn_g = 0; sn_g < 8; sn_g = sn_g + 1) begin : SN_CH
        assign snd_on[sn_g] = (chan_sfx[sn_g] != 0);
        assign snd_vol[sn_g*7 +: 7] = chan_vol[sn_g][6:0];
        assign snd_sep[sn_g*8 +: 8] = chan_sep[sn_g][7:0];
    end endgenerate
