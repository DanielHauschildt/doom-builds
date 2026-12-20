// e_melt.vh -- screen melt (10 §7, 09 §14.2): registers and states 15500..15699.  GPLv2.
// The band offsets live here (ml_off); every change is sent to the frame buffer (ml_we/ml_idx/ml_val),
// whose copy engine composes the shown picture from the new picture (screen), the old picture (kept by
// every normal copy) and the menu mask (pixels drawn by the menu of the first melt picture).
    reg signed [8:0] ml_off [0:159];       // band offsets, -15 .. 200
    reg signed [8:0] ml_v;                 // offset of the previous draw (all 320 are made)
    reg [8:0]  ml_k;                       // draw / band counter
    reg [31:0] ml_last, ml_tics;           // time steps seen, steps still to make
    reg        ml_done;                    // no band changed in any step of this refresh

    localparam S_MELT_START = 15500;         // from S_FL_DD_WIPE when the picture begins with a melt
    localparam S_MELT_R     = 15501;         // the 320 display draws
    localparam S_MELT_R1    = 15507;
    localparam S_MELT_WAIT  = 15502;         // wait for a time step
    localparam S_MELT_STEP  = 15503;         // one step of all 160 bands
    localparam S_MELT_STEP1 = 15504;
    localparam S_MELT_SHOW  = 15505;         // compose the picture into the display buffer
    localparam S_MELT_SHOW1 = 15506;

    function [1:0] ml_mod3(input [7:0] r);
        reg [7:0] t;
        begin t = r % 8'd3; ml_mod3 = t[1:0]; end
    endfunction
    // finale cast keys (10 §6.3 "Keys"; F_CastResponder), states 15600..
    reg [SW-1:0] ml_cr;                    // NetUpdate's call_ret while a sound is started
    localparam S_FCAST_KEY = 15600;        // from S_FL_EV2: a key went down during the cast
    localparam S_FCAST_K1  = 15601;
    localparam S_FCAST_K2  = 15602;
    localparam S_FCAST_K3  = 15603;
    localparam S_FCAST_K4  = 15604;
    // next offset of a band in a step (09 §14.2 table)
    function signed [8:0] ml_stepv(input signed [8:0] f);
        begin
            if (f < 0) ml_stepv = f + 9'sd1;
            else if (f < 9'sd16) ml_stepv = (f + f + 9'sd1 >= 9'sd200) ? 9'sd200 : f + f + 9'sd1;
            else if (f < 9'sd200) ml_stepv = (f + 9'sd8 >= 9'sd200) ? 9'sd200 : f + 9'sd8;
            else ml_stepv = f;
        end
    endfunction
