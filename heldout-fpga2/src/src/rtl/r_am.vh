// r_am.vh -- renderer: automap commands (10 §3.5-3.7), registers and state numbers. GPLv2.
//   RP_CMD 5: line (RP_AM_X1, RP_AM_Y1) - (RP_AM_X2, RP_AM_Y2) in whole pixels of the 320x168 map area,
//             color RP_AM_COL: cut at the edges (10 §3.7 step 3), then the pixels (step 4).
//   RP_CMD 6: RP_AM_Y1 pixels from screen offset RP_AM_X1 get color RP_AM_COL (clearing, crosshair).
// The command block is read from word 0 (RP_CMD) and the RP_AM_* words only; no view size check.
    localparam S_RA0 = 600, S_RA1 = 601, S_RA2 = 602, S_RA3 = 603, S_RA4 = 604, S_RA5 = 605,
               S_RAF = 606, S_RAOC = 607, S_RACUT = 608, S_RACUT1 = 609, S_RACUT2 = 610,
               S_RAD0 = 611, S_RAD1 = 612, S_RAD2 = 613;
    reg signed [31:0] ra_ax, ra_ay, ra_bx, ra_by, ra_den, ra_d, ra_x, ra_y;
    reg [31:0] ra_a2, ra_b2;            // twice the distance in columns / rows
    reg        ra_sx, ra_sy, ra_xmaj, ra_first;
    reg [3:0]  ra_out;
    reg [7:0]  ra_col;
    reg [15:0] ra_fi, ra_fn;
    // sides of a point (10 §3.7 step 2): 1 above, 2 below, 4 left, 8 right
    function [3:0] ra_oc(input signed [31:0] x, input signed [31:0] y);
        ra_oc = ((y < 0) ? 4'd1 : (y >= 168) ? 4'd2 : 4'd0) | ((x < 0) ? 4'd4 : (x >= 320) ? 4'd8 : 4'd0);
    endfunction
    wire [3:0] ra_oc1 = ra_oc(ra_ax, ra_ay);
    wire [3:0] ra_oc2 = ra_oc(ra_bx, ra_by);
    wire signed [31:0] ra_dx = ra_bx - ra_ax;
    wire signed [31:0] ra_dy = ra_by - ra_ay;
