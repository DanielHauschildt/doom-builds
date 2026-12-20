// layout.vh -- memory map and record layouts shared by the RTL and the C reference model.
// Only lines of the form "localparam NAME = expr;" and // comments (C includes this file
// with "#define localparam static const int").  Expressions use only + - * ( ) and decimal.
// All addresses are 32-bit WORD addresses into the external memory (XM).
// Pointers stored in records are word addresses; 0 means "none".
// GPLv2.

// ---------------- external memory map ----------------
localparam XM_WORDS       = 33554432;            // 128 MB
localparam WAD_BASE       = 0;                   // game file bytes at byte address 0 (max 32 MB)
localparam G_BASE         = 8388608;             // 0x0800000 : globals block
localparam PLAYERS_BASE   = 8388608;             // 4 players x 128 words
localparam PLAYER_SIZE    = 128;
localparam THCAP          = 8389120;             // thinker list head node (TH_PREV/TH_NEXT used)
localparam PSTARTS_BASE   = 8389136;             // 4 player starts x 8 words (x,y,angle,type,options, valid)
localparam DMSTARTS_BASE  = 8389168;             // 10 deathmatch starts x 8 words
localparam ITEMQUE_BASE   = 8389248;             // 128 x 8 words : x,y,angle,type,options,time
localparam ACTCEIL_BASE   = 8390272;             // 30 words: active ceilings (ptr or 0)
localparam ACTPLAT_BASE   = 8390304;             // 30 words: active plats
localparam BUTTONS_BASE   = 8390336;             // 16 x 8 words: line, where, btexture, btimer, soundorg(sector ptr)
localparam SCROLL_BASE    = 8390464;             // 64 words: scrolling lines (ptr)
localparam BRAINTARG_BASE = 8390528;             // 32 words: Icon target spots (ptr)
localparam SPECHIT_BASE   = 8390560;             // 64 words: touched lines (ptr)
localparam INTERCEPT_BASE = 8390656;             // 4096 x 4 words: frac, isaline, ptr, 0
localparam PLAYERSEEN_BASE= 8407040;             // spare

// ---------------- boot-time tables (built from the WAD by the boot FSM) ----------------
localparam TEXINFO_BASE   = 8650752;             // 0x840000 : per texture 16 words (TX_*), max 2048 textures
localparam TEXCOL_BASE    = 8683520;             // per texture column: byte address of column data, 0x840000+32768
localparam TEXCOL_WORDS   = 262144;
localparam TEXTRANS_BASE  = 8945664;             // 2048 words : animated texture translation
localparam FLATTRANS_BASE = 8947712;             // 1024 words : animated flat translation
localparam FLATLUMP_BASE  = 8948736;             // 1024 words : lump index of flat n (firstflat + n)
localparam SPRDEF_BASE    = 8949760;             // 138 sprites x 29 frames x 16 words (SF_*)
localparam SPRDEF_WORDS   = 64224;
localparam ANIMDEF_BASE   = 9015296;             // 32 x 4 words: istexture, picnum, basepic, numpics
localparam SWITCHTEX_BASE = 9015424;             // 128 words: switch texture numbers (pairs), terminated by -1
localparam LUMPHASH_BASE  = 9015552;             // spare
localparam COMPOSITE_BASE = 9437184;             // 0x900000 : composite texture columns (bytes), 4M words

// ---------------- level data (rebuilt at each level start) ----------------
localparam SECTORS_BASE   = 16777216;            // 0x1000000 : max 8192 sectors x 32 words
localparam SEC_SHIFT      = 5;
localparam LINES_BASE     = 17039360;            // 0x1040000 : max 32768 lines x 32 words
localparam LINE_SHIFT     = 5;
localparam SIDES_BASE     = 18087936;            // 0x1140000 : max 65536 sides x 8 words
localparam SIDE_SHIFT     = 3;
localparam SEGS_BASE      = 18612224;            // 0x11C0000 : max 65536 segs x 16 words
localparam SEG_SHIFT      = 4;
localparam SSECS_BASE     = 19660800;            // 0x12C0000 : max 32768 subsectors x 4 words
localparam SSEC_SHIFT     = 2;
localparam NODES_BASE     = 19791872;            // 0x12E0000 : max 32768 nodes x 16 words
localparam NODE_SHIFT     = 4;
localparam LINELIST_BASE  = 20316160;            // 0x1360000 : sector line lists (line ptrs), 131072 words
localparam BLOCKLINKS_BASE= 20447232;            // 0x1380000 : head mobj per blockmap cell, max 262144 cells
localparam DUMMYSEC_BASE  = 20709376;            // 0x13C0000 : the made-up sector of 03 §2.5 (32 words)
localparam VERTS_BASE     = 20709632;            // 0x13C0100 : vertexes x 2 words (x,y fixed), max 65536

// ---------------- thinker / object pool ----------------
localparam POOL_BASE      = 20971520;            // 0x1400000
localparam POOL_SLOTS     = 65536;               // ring of slots, 64 words each
localparam SLOT_SHIFT     = 6;

// ---------------- renderer scratch in XM ----------------
localparam RSCRATCH_BASE  = 25165824;            // 0x1800000

// ======================= records =======================
// Sector (32 words)
localparam SEC_FLOORH     = 0;
localparam SEC_CEILH      = 1;
localparam SEC_FLOORPIC   = 2;
localparam SEC_CEILPIC    = 3;
localparam SEC_LIGHT      = 4;
localparam SEC_SPECIAL    = 5;
localparam SEC_TAG        = 6;
localparam SEC_SNDTRAV    = 7;     // noise value of 06 §1 (0,1,2)
localparam SEC_SNDTARGET  = 8;     // mobj ptr
localparam SEC_BBOX_L     = 9;     // block range: column low (west)
localparam SEC_BBOX_R     = 10;    // column high (east)
localparam SEC_BBOX_B     = 11;    // row low (south)
localparam SEC_BBOX_T     = 12;    // row high (north)
localparam SEC_SOUNDX     = 13;    // center (sound origin)
localparam SEC_SOUNDY     = 14;
localparam SEC_VALID      = 15;    // validcount for game searches
localparam SEC_SPECDATA   = 16;    // attached mover ptr or 0
localparam SEC_LINECOUNT  = 17;
localparam SEC_LINES      = 18;    // word address of first entry in LINELIST
localparam SEC_THINGLIST  = 19;    // first mobj in sector list
localparam SEC_INDEX      = 20;    // sector number
localparam SEC_RVALID     = 21;    // renderer: frame number when its objects were added
localparam SEC_SNDSLOT    = 22;    // sound: this sector is a sound origin (channel bookkeeping)

// Line (32 words)
localparam LN_V1X         = 0;
localparam LN_V1Y         = 1;
localparam LN_V2X         = 2;
localparam LN_V2Y         = 3;
localparam LN_DX          = 4;
localparam LN_DY          = 5;
localparam LN_FLAGS       = 6;
localparam LN_SPECIAL     = 7;
localparam LN_TAG         = 8;
localparam LN_SIDE0       = 9;     // side ptr or 0
localparam LN_SIDE1       = 10;    // side ptr or 0
localparam LN_BBOX_T      = 11;    // top    (max y)
localparam LN_BBOX_B      = 12;    // bottom (min y)
localparam LN_BBOX_L      = 13;    // left   (min x)
localparam LN_BBOX_R      = 14;    // right  (max x)
localparam LN_SLOPE       = 15;    // 0 horizontal, 1 vertical, 2 rising (positive), 3 falling (negative)
localparam LN_FRONTSEC    = 16;
localparam LN_BACKSEC     = 17;    // 0 if no back side
localparam LN_VALID       = 18;
localparam LN_INDEX       = 19;
localparam LN_SIDENUM0    = 20;    // raw side numbers from the map (-1 none)
localparam LN_SIDENUM1    = 21;

// Side (8 words)
localparam SD_TEXOFS      = 0;
localparam SD_ROWOFS      = 1;
localparam SD_TOPTEX      = 2;
localparam SD_BOTTEX      = 3;
localparam SD_MIDTEX      = 4;
localparam SD_SECTOR      = 5;     // sector ptr

// Seg (16 words)
localparam SG_V1X         = 0;
localparam SG_V1Y         = 1;
localparam SG_V2X         = 2;
localparam SG_V2Y         = 3;
localparam SG_OFFSET      = 4;
localparam SG_ANGLE       = 5;
localparam SG_SIDE        = 6;     // side ptr
localparam SG_LINE        = 7;     // line ptr
localparam SG_FRONTSEC    = 8;
localparam SG_BACKSEC     = 9;     // 0 none, may be DUMMYSEC_BASE
localparam SG_SIDENUM     = 10;    // 0 front, 1 back

// Subsector (4 words)
localparam SS_NUMLINES    = 0;
localparam SS_FIRSTLINE   = 1;     // seg index
localparam SS_SECTOR      = 2;     // sector ptr

// Node (16 words)
localparam ND_X           = 0;
localparam ND_Y           = 1;
localparam ND_DX          = 2;
localparam ND_DY          = 3;
localparam ND_BBOX0       = 4;     // right box: top,bottom,left,right (4..7)
localparam ND_BBOX1       = 8;     // left box (8..11)
localparam ND_CHILD0      = 12;    // right child (raw 16-bit unsigned)
localparam ND_CHILD1      = 13;    // left child

// Thinker header (every pool slot)
localparam TH_KIND        = 0;     // TK_*
localparam TH_PREV        = 1;
localparam TH_NEXT        = 2;
localparam TK_FREE        = 0;
localparam TK_MOBJ        = 1;
localparam TK_DOOR        = 2;
localparam TK_FLOOR       = 3;
localparam TK_CEILING     = 4;
localparam TK_PLAT        = 5;
localparam TK_FLASH       = 6;
localparam TK_STROBE      = 7;
localparam TK_GLOW        = 8;
localparam TK_FIRE        = 9;
localparam TK_REMOVED     = 15;    // removed, unlinked by the run loop

// Mobj (pool slot)
localparam MO_X           = 3;
localparam MO_Y           = 4;
localparam MO_Z           = 5;
localparam MO_SNEXT       = 6;
localparam MO_SPREV       = 7;
localparam MO_ANGLE       = 8;
localparam MO_SPRITE      = 9;
localparam MO_FRAME       = 10;
localparam MO_BNEXT       = 11;
localparam MO_BPREV       = 12;
localparam MO_SUBSEC      = 13;    // subsector ptr
localparam MO_FLOORZ      = 14;
localparam MO_CEILZ       = 15;
localparam MO_RADIUS      = 16;
localparam MO_HEIGHT      = 17;
localparam MO_MOMX        = 18;
localparam MO_MOMY        = 19;
localparam MO_MOMZ        = 20;
localparam MO_VALID       = 21;
localparam MO_TYPE        = 22;
localparam MO_TICS        = 23;
localparam MO_STATE       = 24;
localparam MO_FLAGS       = 25;
localparam MO_HEALTH      = 26;
localparam MO_MOVEDIR     = 27;
localparam MO_MOVECOUNT   = 28;
localparam MO_TARGET      = 29;
localparam MO_REACTION    = 30;
localparam MO_THRESHOLD   = 31;
localparam MO_PLAYER      = 32;    // player ptr or 0
localparam MO_LASTLOOK    = 33;
localparam MO_SP_X        = 34;    // map entry (spawnpoint), 16-bit values sign extended
localparam MO_SP_Y        = 35;
localparam MO_SP_ANGLE    = 36;
localparam MO_SP_TYPE     = 37;
localparam MO_SP_OPTIONS  = 38;
localparam MO_TRACER      = 39;
localparam MO_SECTOR      = 40;    // sector ptr (of MO_SUBSEC), cached
localparam MO_SNDSLOT     = 41;    // sound bookkeeping

// Movers (pool slot, after the header)
localparam MV_SECTOR      = 3;
localparam MV_TYPE        = 4;
localparam MV_SPEED       = 5;
localparam MV_DIR         = 6;
// door
localparam DR_TOPHEIGHT   = 7;
localparam DR_TOPWAIT     = 8;
localparam DR_TOPCOUNT    = 9;
// floor
localparam FL_CRUSH       = 7;
localparam FL_NEWSPECIAL  = 8;
localparam FL_TEXTURE     = 9;
localparam FL_DEST        = 10;
// ceiling
localparam CE_BOTTOM      = 7;
localparam CE_TOP         = 8;
localparam CE_CRUSH       = 9;
localparam CE_TAG         = 10;
localparam CE_OLDDIR      = 11;
// plat (MV_DIR unused; status in PL_STATUS)
localparam PL_LOW         = 7;
localparam PL_HIGH        = 8;
localparam PL_WAIT        = 9;
localparam PL_COUNT       = 10;
localparam PL_STATUS      = 11;
localparam PL_OLDSTATUS   = 12;
localparam PL_CRUSH       = 13;
localparam PL_TAG         = 14;
// lights
localparam LT_COUNT       = 7;
localparam LT_MAXLIGHT    = 8;     // bright
localparam LT_MINLIGHT    = 9;     // dark
localparam LT_MAXTIME     = 10;    // broken: longest bright (64) / strobe: bright time
localparam LT_MINTIME     = 11;    // broken: longest dark (7)  / strobe: dark time
localparam LT_DIR         = 12;    // glow direction

// Player (128 words)
localparam P_MO           = 0;
localparam P_STATE        = 1;     // 0 alive, 1 dead, 2 reborn
localparam P_CMD_FWD      = 2;     // signed 8 bits, sign extended
localparam P_CMD_SIDE     = 3;
localparam P_CMD_TURN     = 4;     // signed 16
localparam P_CMD_BUTTONS  = 5;     // 0..255
localparam P_CMD_CONSIST  = 6;
localparam P_CMD_CHAT     = 7;
localparam P_VIEWZ        = 8;
localparam P_VIEWHEIGHT   = 9;
localparam P_DELTAVH      = 10;
localparam P_BOB          = 11;
localparam P_HEALTH       = 12;
localparam P_ARMOR        = 13;
localparam P_ARMORTYPE    = 14;
localparam P_POWERS       = 15;    // 6: invuln, strength, invis, ironfeet, allmap, infrared
localparam P_CARDS        = 21;    // 6: blue, yellow, red card; blue, yellow, red skull
localparam P_BACKPACK     = 27;
localparam P_FRAGS        = 28;    // 4
localparam P_READYWEAPON  = 32;
localparam P_PENDINGWEAPON= 33;    // 10 = none
localparam P_WEAPONOWNED  = 34;    // 9
localparam P_AMMO         = 43;    // 4
localparam P_MAXAMMO      = 47;    // 4
localparam P_ATTACKDOWN   = 51;
localparam P_USEDOWN      = 52;
localparam P_CHEATS       = 53;    // 1 noclip, 2 god
localparam P_REFIRE       = 54;
localparam P_KILLCOUNT    = 55;
localparam P_ITEMCOUNT    = 56;
localparam P_SECRETCOUNT  = 57;
localparam P_MESSAGE      = 58;    // text byte offset + 1, 0 none
localparam P_DAMAGECOUNT  = 59;
localparam P_BONUSCOUNT   = 60;
localparam P_ATTACKER     = 61;
localparam P_EXTRALIGHT   = 62;
localparam P_FIXEDCMAP    = 63;
localparam P_COLORMAP     = 64;
localparam P_PSP0_STATE   = 65;    // weapon picture: state (0 = empty), tics, sx, sy
localparam P_PSP0_TICS    = 66;
localparam P_PSP0_SX      = 67;
localparam P_PSP0_SY      = 68;
localparam P_PSP1_STATE   = 69;    // flash picture
localparam P_PSP1_TICS    = 70;
localparam P_PSP1_SX      = 71;
localparam P_PSP1_SY      = 72;
localparam P_DIDSECRET    = 73;
localparam P_INGAME       = 74;
localparam P_TURBOMARK    = 75;
localparam P_INDEX        = 76;    // player number
localparam P_MSGARG       = 77;    // argument for formatted messages

// Player start / deathmatch start / item queue records (8 words)
localparam ST_X           = 0;
localparam ST_Y           = 1;
localparam ST_ANGLE       = 2;
localparam ST_TYPE        = 3;
localparam ST_OPTIONS     = 4;
localparam ST_VALID       = 5;     // item queue: time removed

// Texture info (16 words)
localparam TX_NAME0       = 0;
localparam TX_NAME1       = 1;
localparam TX_WIDTH       = 2;
localparam TX_HEIGHT      = 3;
localparam TX_WIDTHMASK   = 4;
localparam TX_COLS        = 5;     // word address of first entry in TEXCOL
localparam TX_COMPOSITE   = 6;     // byte address of composite block
localparam TX_COMPSIZE    = 7;     // bytes in composite block
localparam TX_DEFADDR     = 8;     // byte address of the texture definition in TEXTURE1/2
// TEXCOL entry: bit 31 set = composite column (byte address in low 31 bits) else patch column
//   (byte address of the column's first post in the WAD); the drawn pixels start 3 bytes later.

// Sprite frame (16 words): rotate, lump[8], flip bits
localparam SF_ROTATE      = 0;     // -1 = frame absent, 0 = one view, 1 = eight views
localparam SF_LUMP        = 1;     // 8 lump numbers (views 1..8, or lump[0] for view 0)
localparam SF_FLIP        = 9;     // bit v set = view v+1 mirrored
localparam SF_NUMFRAMES   = 10;    // stored in frame 0 only: number of frames of the sprite

// Render command block: the engine writes it, then pulses the renderer's start (ch 09, 10 §0.5).
localparam RPARAM_BASE    = 8407040;
localparam RP_CMD         = 0;     // 0 render the view of RP_PLAYER, 1 draw view border, 2 video erase (RP_ARG0 ofs, RP_ARG1 count)
localparam RP_PLAYER      = 1;
localparam RP_SETBLOCKS   = 2;     // requested view size (applied by the renderer when it differs)
localparam RP_DETAIL      = 3;
localparam RP_SKYTEX      = 4;
localparam RP_SKYFLAT     = 5;
localparam RP_COLORMAPS   = 6;     // byte address of COLORMAP
localparam RP_PLAYPAL     = 7;     // byte address of PLAYPAL
localparam RP_NUMNODES    = 8;
localparam RP_ISDOOM2     = 9;
localparam RP_FIRSTFLAT   = 10;
localparam RP_ARG0        = 11;
localparam RP_ARG1        = 12;
localparam RP_NUMSECTORS  = 13;
// Automap commands (10 §3.5-3.7; rtl/r_am*.vh): RP_CMD 5 = line from (X1,Y1) to (X2,Y2) in pixels (cut and
// drawn by the renderer), RP_CMD 6 = RP_AM_X1 = first pixel offset, RP_AM_Y1 = count, filled with RP_AM_COL.
// Only RP_CMD and these words are read for commands 5 and 6.
localparam RP_AM_X1       = 16;
localparam RP_AM_Y1       = 17;
localparam RP_AM_X2       = 18;
localparam RP_AM_Y2       = 19;
localparam RP_AM_COL      = 20;
// Formatted messages of the automap and the cheats (e_am_states.vh): 4 buffers of 64 bytes (16 words each)
localparam AM_MSGBUF_BASE = RPARAM_BASE + 64;      // word address, 64 words
