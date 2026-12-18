// ===========================================================================
// defs.vh : memory map, structure layouts, macros. Shared by every subsystem.
// Included at module level inside module `engine`.
// ===========================================================================

// ---------------- external memory map (byte addresses, 27 bit = 128 MB) ---
localparam [26:0] WAD_BASE   = 27'h0000000;   // the IWAD file, raw bytes
localparam [26:0] TAB_BASE   = 27'h2000000;   // tables.bin from data/*.json
localparam [26:0] T_TAN      = TAB_BASE + 27'h00000; // 4096 x s32 (sine follows directly)
localparam [26:0] T_SINE     = TAB_BASE + 27'h04000; // 10240 x s32 ; cosine(i) = T_SINE + 4*(i+2048)
localparam [26:0] T_ATAN     = TAB_BASE + 27'h0E000; // 2049 x u32
localparam [26:0] T_RANDOM   = TAB_BASE + 27'h10800; // 256 bytes
localparam [26:0] T_STATES   = TAB_BASE + 27'h11000; // 967 x 32 bytes, see ST_*
localparam [26:0] T_INFO     = TAB_BASE + 27'h19000; // 137 x 128 bytes, see MI_*
localparam [26:0] T_WEAP     = TAB_BASE + 27'h1D800; // 9 x 32 bytes, see WI_*
localparam [26:0] T_SFX      = TAB_BASE + 27'h1DA00; // 109 x 32: name[8] ("DSxxxx"), prio@8, link@12, pitch@16, volume@20
localparam [26:0] T_MUSIC    = TAB_BASE + 27'h1E800; // 68 x 8: lump name "D_xxxx"
localparam [26:0] T_SPRNAMES = TAB_BASE + 27'h1EC00; // 138 x 4 chars
localparam [26:0] T_SWITCH   = TAB_BASE + 27'h1EE00; // 40 x 20: off name[8], on name[8], game@16
localparam [26:0] T_ANIM     = TAB_BASE + 27'h1F200; // 22 x 24: istexture@0, last[8]@4, first[8]@12, speed@20 ; ends with istexture=-1
localparam [26:0] T_GAMMA    = TAB_BASE + 27'h1F500; // 5 x 256 bytes
localparam [26:0] T_TXTPTR   = TAB_BASE + 27'h20000; // 298 x u32: byte address of NUL-terminated text (TXT_* ids). DEHACKED may redirect.
localparam [26:0] T_TXTPATCH = TAB_BASE + 27'h20800; // 298 x u32: address of patch-name string, 0 if none

localparam [26:0] WRK_BASE   = 27'h2100000;
localparam [26:0] PLAYERS    = 27'h2100000;   // 4 x 1024 bytes, see PL_*
localparam [26:0] GLB_CORE   = 27'h2101000;   // 16 KB scratch globals per subsystem
localparam [26:0] GLB_P05    = 27'h2105000;
localparam [26:0] GLB_P06    = 27'h2109000;
localparam [26:0] GLB_P07    = 27'h210D000;
localparam [26:0] GLB_P08    = 27'h2111000;
localparam [26:0] GLB_R09    = 27'h2115000;
localparam [26:0] GLB_U10    = 27'h2119000;
localparam [26:0] GLB_S11    = 27'h211D000;
localparam [26:0] LEVEL_BASE = 27'h2200000;   // level data, bump-allocated at every level start (12 MB)
localparam [26:0] LEVEL_END  = 27'h2E00000;
localparam [26:0] POOL_BASE  = 27'h2E00000;   // thinker pool: 65536 slots x 256 bytes = 16 MB
localparam [26:0] POOL_END   = 27'h3E00000;
localparam [26:0] REND_BASE  = 27'h3E00000;   // renderer private: 16 MB (textures, composites, tables, planes, ...)
localparam [26:0] UI_BASE    = 27'h4E00000;   // UI private: 8 MB (extra screens for melt, status bar background, ...)
localparam [26:0] SND_BASE   = 27'h5600000;   // sound private: 8 MB
localparam [26:0] FREE_BASE  = 27'h5E00000;   // unused up to 0x7FFFFFF

// ---------------- table record fields --------------------------------------
localparam ST_SPRITE = 0, ST_FRAME = 4, ST_TICS = 8, ST_ACTION = 12, ST_NEXT = 16, ST_MISC1 = 20, ST_MISC2 = 24;
localparam MI_DOOMEDNUM = 0, MI_SPAWNSTATE = 4, MI_SPAWNHEALTH = 8, MI_SEESTATE = 12, MI_SEESOUND = 16,
           MI_REACTIONTIME = 20, MI_ATTACKSOUND = 24, MI_PAINSTATE = 28, MI_PAINCHANCE = 32, MI_PAINSOUND = 36,
           MI_MELEESTATE = 40, MI_MISSILESTATE = 44, MI_DEATHSTATE = 48, MI_XDEATHSTATE = 52, MI_DEATHSOUND = 56,
           MI_SPEED = 60, MI_RADIUS = 64, MI_HEIGHT = 68, MI_MASS = 72, MI_DAMAGE = 76, MI_ACTIVESOUND = 80,
           MI_FLAGS = 84, MI_RAISESTATE = 88;
localparam WI_AMMO = 0, WI_UPSTATE = 4, WI_DOWNSTATE = 8, WI_READYSTATE = 12, WI_ATKSTATE = 16, WI_FLASHSTATE = 20;
// address helpers (sizes are powers of two)
function [26:0] A_STATE(input [31:0] s); A_STATE = T_STATES + {s[21:0], 5'd0}; endfunction
function [26:0] A_INFO (input [31:0] t); A_INFO  = T_INFO   + {t[19:0], 7'd0}; endfunction
function [26:0] A_WEAP (input [31:0] w); A_WEAP  = T_WEAP   + {w[21:0], 5'd0}; endfunction
function [26:0] A_SINE (input [31:0] i); A_SINE  = T_SINE   + {i[24:0], 2'd0}; endfunction // fine index
function [26:0] A_COS  (input [31:0] i); A_COS   = T_SINE   + {i[24:0], 2'd0} + 27'd8192; endfunction
function [26:0] A_PLAYER(input [1:0] p); A_PLAYER = PLAYERS + {p, 10'd0}; endfunction

// ---------------- mobj flags ----------------------------------------------
localparam [31:0] MF_SPECIAL = 32'h1, MF_SOLID = 32'h2, MF_SHOOTABLE = 32'h4, MF_NOSECTOR = 32'h8, MF_NOBLOCKMAP = 32'h10,
  MF_AMBUSH = 32'h20, MF_JUSTHIT = 32'h40, MF_JUSTATTACKED = 32'h80, MF_SPAWNCEILING = 32'h100, MF_NOGRAVITY = 32'h200,
  MF_DROPOFF = 32'h400, MF_PICKUP = 32'h800, MF_NOCLIP = 32'h1000, MF_SLIDE = 32'h2000, MF_FLOAT = 32'h4000,
  MF_TELEPORT = 32'h8000, MF_MISSILE = 32'h10000, MF_DROPPED = 32'h20000, MF_SHADOW = 32'h40000, MF_NOBLOOD = 32'h80000,
  MF_CORPSE = 32'h100000, MF_INFLOAT = 32'h200000, MF_COUNTKILL = 32'h400000, MF_COUNTITEM = 32'h800000,
  MF_SKULLFLY = 32'h1000000, MF_NOTDMATCH = 32'h2000000, MF_TRANSLATION = 32'h0C000000;

// ---------------- fixed point constants ------------------------------------
localparam [31:0] FRACUNIT = 32'h10000;
localparam [31:0] ONFLOORZ = 32'h80000000, ONCEILINGZ = 32'h7FFFFFFF;
localparam [31:0] ANG45 = 32'h20000000, ANG90 = 32'h40000000, ANG180 = 32'h80000000, ANG270 = 32'hC0000000;

// ---------------- thinker / mobj layout (slot = 256 bytes in the pool) ------
// every thinker (object or mover) begins with these three words:
localparam TH_PREV = 0, TH_NEXT = 4, TH_FUNC = 8;
// TH_FUNC values (kind of thinker):
localparam [31:0] TK_NONE = 0,        // paused ceiling / lift: keeps its place, takes no turn
                  TK_MOBJ = 1, TK_CEILING = 2, TK_DOOR = 3, TK_FLOOR = 4, TK_PLAT = 5,
                  TK_FLASH = 6, TK_STROBE = 7, TK_GLOW = 8, TK_FIRE = 9,
                  TK_REMOVED = 32'hFFFFFFFF; // removed: unlinked and freed when the thinker loop reaches it
// objects:
localparam MO_X = 12, MO_Y = 16, MO_Z = 20, MO_SNEXT = 24, MO_SPREV = 28, MO_ANGLE = 32, MO_SPRITE = 36, MO_FRAME = 40,
  MO_BNEXT = 44, MO_BPREV = 48, MO_SUBSEC = 52, MO_FLOORZ = 56, MO_CEILZ = 60, MO_RADIUS = 64, MO_HEIGHT = 68,
  MO_MOMX = 72, MO_MOMY = 76, MO_MOMZ = 80, MO_VALID = 84, MO_TYPE = 88, MO_TICS = 96, MO_STATE = 100,
  MO_FLAGS = 104, MO_HEALTH = 108, MO_MOVEDIR = 112, MO_MOVECOUNT = 116, MO_TARGET = 120, MO_REACTION = 124,
  MO_THRESHOLD = 128, MO_PLAYER = 132 /* player struct address or 0 */, MO_LASTLOOK = 136,
  MO_SPAWN_X = 140, MO_SPAWN_Y = 142, MO_SPAWN_ANGLE = 144, MO_SPAWN_TYPE = 146, MO_SPAWN_OPTIONS = 148, // 5 x s16
  MO_TRACER = 152,
  MO_PRIV = 160;   // 160..255 free for private per-object data (e.g. sound/renderer); zero at creation
// movers use offsets 12..255 freely (chapter 08 owner defines them in p08_decl.vh).

// ---------------- player layout (PLAYERS + 1024*n) --------------------------
localparam PL_MO = 0, PL_PLAYERSTATE = 4 /*0 live,1 dead,2 reborn*/,
  PL_CMD = 8 /* forward s8 @8, side s8 @9, angleturn s16 @10, consistancy @12, chatchar @14, buttons @15 */,
  PL_CMD_FWD = 8, PL_CMD_SIDE = 9, PL_CMD_TURN = 10, PL_CMD_CONS = 12, PL_CMD_CHAT = 14, PL_CMD_BUTTONS = 15,
  PL_VIEWZ = 16, PL_VIEWHEIGHT = 20, PL_DELTAVIEWHEIGHT = 24, PL_BOB = 28, PL_HEALTH = 32, PL_ARMORPOINTS = 36,
  PL_ARMORTYPE = 40, PL_POWERS = 44 /*6 x 4: invuln,strength,invis,ironfeet,allmap,infrared*/,
  PL_CARDS = 68 /*6 x 4*/, PL_BACKPACK = 92, PL_FRAGS = 96 /*4 x 4*/, PL_READYWEAPON = 112, PL_PENDINGWEAPON = 116,
  PL_WEAPONOWNED = 120 /*9 x 4*/, PL_AMMO = 156 /*4 x 4*/, PL_MAXAMMO = 172 /*4 x 4*/, PL_ATTACKDOWN = 188,
  PL_USEDOWN = 192, PL_CHEATS = 196, PL_REFIRE = 200, PL_KILLCOUNT = 204, PL_ITEMCOUNT = 208, PL_SECRETCOUNT = 212,
  PL_MESSAGE = 216 /* byte address of NUL-terminated text, 0 = none */, PL_DAMAGECOUNT = 220, PL_BONUSCOUNT = 224,
  PL_ATTACKER = 228, PL_EXTRALIGHT = 232, PL_FIXEDCOLORMAP = 236, PL_COLORMAP = 240,
  PL_PSP0 = 244 /* weapon: state 244, tics 248, sx 252, sy 256 */, PL_PSP1 = 260 /* flash: same */,
  PL_PSP_STATE = 0, PL_PSP_TICS = 4, PL_PSP_SX = 8, PL_PSP_SY = 12,
  PL_DIDSECRET = 276, PL_TURBOMARK = 280, PL_NUM = 284 /* player number 0..3, set at startup */,
  PL_PRIV = 512;   // 512..1023 free for subsystem private per-player data: 512..639 P07, 640..767 U10, 768..1023 core
localparam [31:0] PST_LIVE = 0, PST_DEAD = 1, PST_REBORN = 2;
localparam [31:0] CF_NOCLIP = 1, CF_GODMODE = 2, CF_NOMOMENTUM = 4;
localparam [31:0] BT_ATTACK = 1, BT_USE = 2, BT_CHANGE = 4, BT_SPECIAL = 128;
localparam pw_invulnerability = 0, pw_strength = 1, pw_invisibility = 2, pw_ironfeet = 3, pw_allmap = 4, pw_infrared = 5;

// ---------------- level data (allocated in LEVEL_BASE, pointers are byte addresses) -----
// vertex: 8 bytes
localparam VX_X = 0, VX_Y = 4;
// sector: 128 bytes
localparam SEC_FLOORH = 0, SEC_CEILH = 4, SEC_FLOORPIC = 8, SEC_CEILPIC = 12, SEC_LIGHT = 16, SEC_SPECIAL = 20,
  SEC_TAG = 24, SEC_SNDTRAV = 28, SEC_SNDTARGET = 32,
  SEC_BBOX = 36 /* blockbox: top 36, bottom 40, left 44, right 48 (block row/col numbers) */,
  SEC_SOUNDORG = 52 /* x 52, y 56, z 60: center of the sector (the address SEC+52 is the sound origin) */,
  SEC_VALID = 64, SEC_THINGLIST = 68, SEC_SPECIALDATA = 72, SEC_LINECOUNT = 76, SEC_LINES = 80 /* address of first entry in line-pointer buffer */,
  SEC_INDEX = 84, SEC_PRIV = 96; // 96..127: renderer private
// side: 32 bytes
localparam SD_TEXOFS = 0, SD_ROWOFS = 4, SD_TOP = 8, SD_BOTTOM = 12, SD_MID = 16, SD_SECTOR = 20 /*ptr*/, SD_INDEX = 24;
// line: 128 bytes
localparam LN_V1 = 0, LN_V2 = 4 /* vertex ptrs */, LN_DX = 8, LN_DY = 12, LN_FLAGS = 16, LN_SPECIAL = 20, LN_TAG = 24,
  LN_SIDE0 = 28, LN_SIDE1 = 32 /* side numbers, -1 = none */,
  LN_BBOX = 36 /* top 36, bottom 40, left 44, right 48 (fixed) */, LN_SLOPE = 52 /* 0 horiz,1 vert,2 positive,3 negative */,
  LN_FRONTSEC = 56, LN_BACKSEC = 60 /* sector ptrs, 0 = none */, LN_VALID = 64, LN_SPECIALDATA = 68, LN_INDEX = 72,
  LN_V1X = 76, LN_V1Y = 80, LN_V2X = 84, LN_V2Y = 88, LN_PRIV = 96; // 96..127 private (automap etc.)
localparam [31:0] ST_HORIZONTAL = 0, ST_VERTICAL = 1, ST_POSITIVE = 2, ST_NEGATIVE = 3;
localparam [31:0] ML_BLOCKING = 1, ML_BLOCKMONSTERS = 2, ML_TWOSIDED = 4, ML_DONTPEGTOP = 8, ML_DONTPEGBOTTOM = 16,
  ML_SECRET = 32, ML_SOUNDBLOCK = 64, ML_DONTDRAW = 128, ML_MAPPED = 256;
// seg: 64 bytes
localparam SG_V1 = 0, SG_V2 = 4, SG_OFFSET = 8, SG_ANGLE = 12, SG_SIDE = 16 /*ptr*/, SG_LINE = 20 /*ptr*/,
  SG_FRONT = 24, SG_BACK = 28 /*sector ptrs, 0 = none*/, SG_V1X = 32, SG_V1Y = 36, SG_V2X = 40, SG_V2Y = 44, SG_PRIV = 48;
// subsector: 16 bytes
localparam SS_SECTOR = 0, SS_NUMLINES = 4, SS_FIRSTLINE = 8;
// node: 64 bytes (all fixed point except children)
localparam ND_X = 0, ND_Y = 4, ND_DX = 8, ND_DY = 12, ND_BBOX0 = 16 /*top,bottom,left,right*/, ND_BBOX1 = 32,
  ND_CHILD0 = 48, ND_CHILD1 = 52 /* raw u16 */;
localparam BOXTOP = 0, BOXBOTTOM = 4, BOXLEFT = 8, BOXRIGHT = 12; // byte offsets inside a bbox

// ---------------- control macros ---------------------------------------------
// One state = one clock. Memory: `RD(addr,next)` -> in state `next` the 32 bits at byte addr (unaligned ok,
// little endian) are on `mrd`; they stay there until ma changes or a write happens.
`define GO(s)         st <= (s)
`define CALL(t,r)     begin cstk[csp] <= (r); csp <= csp + 8'd1; st <= (t); end
`define RET           begin csp <= csp - 8'd1; st <= cstk[csp - 8'd1]; end
`define RD(a,s)       begin ma <= (a); st <= (s); end
`define WR32(a,d,s)   begin ma <= (a); mwd <= (d); msz <= 2'd2; mwe <= 1'b1; st <= (s); end
`define WR16(a,d,s)   begin ma <= (a); mwd <= (d); msz <= 2'd1; mwe <= 1'b1; st <= (s); end
`define WR8(a,d,s)    begin ma <= (a); mwd <= (d); msz <= 2'd0; mwe <= 1'b1; st <= (s); end
`define PUSH(v)       begin dstk[dsp] <= (v); dsp <= dsp + 10'd1; end
`define TOP           dstk[dsp - 10'd1]
`define DROP          dsp <= dsp - 10'd1
// game random draw into register r (one per state): P_Random
`define PRANDOM(r)    begin prndindex <= prndindex + 8'd1; r <= {24'd0, rndtable[prndindex + 8'd1]}; end
// display random draw (M_Random)
`define MRANDOM(r)    begin rndindex <= rndindex + 8'd1; r <= {24'd0, rndtable[rndindex + 8'd1]}; end
`define FATAL(code)   begin fatal_code <= (code); st <= S_HALT; end

// ---------------- combinational helpers --------------------------------------
function [31:0] SX8 (input [7:0] v);  SX8  = {{24{v[7]}}, v};  endfunction
function [31:0] SX16(input [15:0] v); SX16 = {{16{v[15]}}, v}; endfunction
function [31:0] ABS (input [31:0] v); ABS  = v[31] ? -v : v; endfunction           // abs(MIN) = MIN
function [31:0] SHR (input [31:0] v, input [4:0] n); SHR = $signed(v) >>> n; endfunction // floor division by 2^n
function        SLT (input [31:0] a, input [31:0] b); SLT = $signed(a) < $signed(b); endfunction
function        SLE (input [31:0] a, input [31:0] b); SLE = $signed(a) <= $signed(b); endfunction
function        SGT (input [31:0] a, input [31:0] b); SGT = $signed(a) > $signed(b); endfunction
function        SGE (input [31:0] a, input [31:0] b); SGE = $signed(a) >= $signed(b); endfunction
// P_AproxDistance (chapter 02 6)
function [31:0] APROXDIST(input [31:0] dx, input [31:0] dy);
  reg [31:0] ax, ay;
  begin ax = ABS(dx); ay = ABS(dy);
    if (SLT(ax, ay)) APROXDIST = ax + ay - SHR(ax, 1); else APROXDIST = ax + ay - SHR(ay, 1);
  end
endfunction
// lump-name normalization: capitals, and every byte after the first zero byte is zero (03 1.3)
function [63:0] NORMNAME(input [31:0] w0, input [31:0] w1);
  reg [7:0] b; reg z; integer i; reg [63:0] v;
  begin v = {w1, w0}; z = 1'b0; NORMNAME = 64'd0;
    for (i = 0; i < 8; i = i + 1) begin
      b = v[8*i +: 8];
      if (b == 8'd0) z = 1'b1;
      if (z) b = 8'd0; else if (b >= 8'h61 && b <= 8'h7a) b = b - 8'h20;
      NORMNAME[8*i +: 8] = b;
    end
  end
endfunction
// C-style division by 2 (cut toward zero)
function [31:0] TDIV2(input [31:0] v); TDIV2 = $signed(v + {31'd0, v[31]}) >>> 1; endfunction
