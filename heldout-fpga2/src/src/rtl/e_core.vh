// e_core.vh -- table memories and core functions of the engine (chapter 02).
//
// Table memories (BRAM, synchronous read).  Use the macros: they set the address, pass one wait
// state, and continue in NEXT where the *_q register holds the data:
//   `TRIG(index, NEXT)   trig_q  = tangent[index] (index 0..4095) / sine[index-4096] (see TRIG_SIN)
//   `ATAN(index, NEXT)   atan_q  = tantoangle[index]
//   `STATE(n, NEXT)      stt_q   = 256-bit record of state n: fields with `STT_SPRITE etc.
//   `MINFO(type, field, NEXT)  mi_q = mobjinfo[type][field]
// Random numbers: in one state, `P_RANDOM_NEXT` is the value of the next draw; the same state must
// do `P_RANDOM_STEP;` (one draw per state at most).  Same for the display sequence (M_RANDOM_*).
    localparam S_TWAIT      = 7;
    localparam S_FIXEDDIV   = 64;    // FixedDiv(fd_a, fd_b) -> rv0          (leaf)
    localparam S_FIXEDDIV1  = 65;
    localparam S_FIXEDDIV2  = 66;
    localparam S_PTOA       = 68;    // R_PointToAngle2(pa_x1,pa_y1,pa_x2,pa_y2) -> rv0 (leaf)
    localparam S_PTOA1      = 69;
    localparam S_PTOA2      = 70;
    localparam S_PTOA3      = 71;
    localparam S_PTOA4      = 72;
    localparam S_THALLOC    = 76;    // TH_Alloc() -> rv0 = zeroed pool slot   (leaf)
    localparam S_THALLOC1   = 77;
    localparam S_THALLOC2   = 78;
    localparam S_THALLOC3   = 79;
    localparam S_ADDTH      = 80;    // P_AddThinker(at_th)                    (leaf)
    localparam S_ADDTH1     = 81;
    localparam S_ADDTH2     = 82;
    localparam S_ADDTH3     = 83;
    localparam S_ADDTH4     = 84;
    localparam S_ZERO       = 86;    // zero XM words [z_a, z_a+z_n)           (leaf)
    localparam S_ZERO1      = 87;

    // ---- tables ----
    reg [31:0] trig_rom [0:14335];
    reg [31:0] atan_rom [0:2048];
    reg [7:0]  rnd_rom  [0:255];
    reg [31:0] stt_ram  [0:NUMSTATES*8-1];   // loaded word-wise, read 8 words at once
    reg [31:0] mi_ram   [0:NUMMOBJTYPES*32-1];
    reg [31:0] wpn_rom  [0:71];              // RAM: written only by D_ApplyDehacked (15 §3 state 966), read combinationally
    reg [31:0] sfx_rom  [0:NUMSFX*8-1];
    initial begin
        $readmemh({`MEMPATH, "trig.memh"}, trig_rom);
        $readmemh({`MEMPATH, "atan.memh"}, atan_rom);
        $readmemh({`MEMPATH, "random.memh"}, rnd_rom);
        $readmemh({`MEMPATH, "states.memh"}, stt_ram);
        $readmemh({`MEMPATH, "mobjinfo.memh"}, mi_ram);
        $readmemh({`MEMPATH, "weapons.memh"}, wpn_rom);
        $readmemh({`MEMPATH, "sounds.memh"}, sfx_rom);
    end
    reg  [13:0]  trig_a;  reg [31:0] trig_q;
    reg  [11:0]  atan_a;  reg [31:0] atan_q;
    reg  [9:0]   stt_a;   reg [255:0] stt_q;
    reg          stt_we;  reg [2:0] stt_wf; reg [31:0] stt_wd;
    reg  [12:0]  mi_a;    reg [31:0] mi_q;
    reg          mi_we;   reg [31:0] mi_wd;
    reg          wpn_we;  reg [6:0] wpn_wa; reg [31:0] wpn_wd;   // weapon table write port (boot2 drives it; one-cycle pulse)
    always @(posedge clk) begin
        trig_q <= trig_rom[trig_a];
        atan_q <= atan_rom[atan_a];
        stt_q  <= {stt_ram[{stt_a,3'd7}], stt_ram[{stt_a,3'd6}], stt_ram[{stt_a,3'd5}], stt_ram[{stt_a,3'd4}],
                   stt_ram[{stt_a,3'd3}], stt_ram[{stt_a,3'd2}], stt_ram[{stt_a,3'd1}], stt_ram[{stt_a,3'd0}]};
        if (stt_we) stt_ram[{stt_a, stt_wf}] <= stt_wd;
        mi_q <= mi_ram[mi_a];
        if (mi_we) mi_ram[mi_a] <= mi_wd;
        if (wpn_we) wpn_rom[wpn_wa] <= wpn_wd;
    end
`define TRIG(i, nxt)        begin trig_a <= (i); st_ret <= (nxt); st <= S_TWAIT; end
`define TRIG_SIN(i, nxt)    begin trig_a <= 14'd4096 + (i); st_ret <= (nxt); st <= S_TWAIT; end
`define TRIG_COS(i, nxt)    begin trig_a <= 14'd6144 + (i); st_ret <= (nxt); st <= S_TWAIT; end
`define ATAN(i, nxt)        begin atan_a <= (i); st_ret <= (nxt); st <= S_TWAIT; end
`define STATE(n, nxt)       begin stt_a <= (n); st_ret <= (nxt); st <= S_TWAIT; end
`define MINFO(t, f, nxt)    begin mi_a <= {(t), 5'd0} + (f); st_ret <= (nxt); st <= S_TWAIT; end
`define STT_SPRITE          stt_q[31:0]
`define STT_FRAME           stt_q[63:32]
`define STT_TICS            stt_q[95:64]
`define STT_ACTION          stt_q[127:96]
`define STT_NEXT            stt_q[159:128]
`define STT_MISC1           stt_q[191:160]
`define STT_MISC2           stt_q[223:192]

    // ---- random sequences (ch 02 §9) ----
    reg [7:0] prndindex, rndindex;
    wire [7:0] prnd_next = rnd_rom[prndindex + 8'd1];
    wire [7:0] mrnd_next = rnd_rom[rndindex + 8'd1];
`define P_RANDOM_NEXT       prnd_next
`define P_RANDOM_STEP       prndindex <= prndindex + 8'd1
`define M_RANDOM_NEXT       mrnd_next
`define M_RANDOM_STEP       rndindex <= rndindex + 8'd1

    // ---- core function registers ----
    reg [31:0] fd_a, fd_b;                       // FixedDiv args
    reg [31:0] pa_x1, pa_y1, pa_x2, pa_y2;       // PointToAngle args
    reg [31:0] pa_x, pa_y; reg [2:0] pa_oct;     // octant: bit2 x<0, bit1 y<0, bit0 |x|>|y|
    reg [31:0] at_th, at_last;                   // AddThinker
    reg [31:0] pool_next, tha_n;                 // allocator
    reg [31:0] z_a, z_n;                         // zero fill
    // size (absolute value) of a 32-bit number; the lowest number stays itself (ch 02 §1)
    function [31:0] fsize(input [31:0] v); fsize = v[31] ? -v : v; endfunction
    // approximate distance (ch 02 §6)
    function [31:0] aprox_dist(input [31:0] dx, input [31:0] dy);
        reg [31:0] ax, ay;
        begin
            ax = fsize(dx); ay = fsize(dy);
            if ($signed(ax) < $signed(ay)) aprox_dist = ax + ay - {ax[31], ax[31:1]};
            else                           aprox_dist = ax + ay - {ay[31], ay[31:1]};
        end
    endfunction
