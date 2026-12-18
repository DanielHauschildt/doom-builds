// ===========================================================================
// exports.vh : entry states of every routine that one subsystem calls in another.
// Calling convention: arguments in a0..a7, results in r0 (and r1). A callee may change
// a0..a7, r0, r1 and the shared multiplier inputs. Everything else it uses is its own.
// `CALL(F_X, my_return_state)` ... the callee ends with `RET.
// State space: 16 bits. Each subsystem owns 4096 states: core 0x0000, p05 0x1000, p06 0x2000,
// p07 0x3000, p08 0x4000, r09 0x5000, u10 0x6000, s11 0x7000. The first 128 of each range are
// the exported entries below; internal states start at base+128.
// ===========================================================================
localparam [15:0] S_HALT = 16'h0000;   // fatal error / end: engine stops (core)

// ----- core (chapters 01, 02, 03, 04, 12, 15) -------------------------------
localparam [15:0]
  F_FIXDIV        = 16'h0001, // a0 / a1 fixed point (02 3) -> r0
  F_IDIV          = 16'h0002, // signed a0 / a1, cut toward zero -> r0 quotient, r1 remainder (sign of a0). a1=0: r0=0
  F_UDIV          = 16'h0003, // unsigned a0 / a1 -> r0, r1 remainder
  F_POINTTOANGLE  = 16'h0004, // angle from (a0,a1) to (a2,a3) (02 5) -> r0
  F_POINTINSUBSEC = 16'h0005, // subsector address of point (a0,a1) (05 1.3) -> r0
  F_SETTHINGPOS   = 16'h0006, // link object a0 into its sector and cell lists (05 2); sets MO_SUBSEC
  F_UNSETTHINGPOS = 16'h0007, // unlink object a0 from its sector and cell lists
  F_LUMPNUM       = 16'h0008, // lump with name in a0 (bytes 0-3, little endian), a1 (bytes 4-7) -> r0 number or -1 (last one wins, case-insensitive)
  F_LUMPPTR       = 16'h0009, // lump number a0 -> r0 address of its data, r1 its length
  F_SPAWNMOBJ     = 16'h000A, // create object: x a0, y a1, z a2 (or ONFLOORZ/ONCEILINGZ), type a3 -> r0 address (04 3.1)
  F_REMOVEMOBJ    = 16'h000B, // remove object a0 (04 3.2)
  F_SETMOBJSTATE  = 16'h000C, // object a0 enters state a1 (04 2) -> r0 = 1 if still there, 0 if removed
  F_SPAWNPUFF     = 16'h000D, // puff at a0,a1,a2 (04 6.3); reads the last shot range
  F_SPAWNBLOOD    = 16'h000E, // blood at a0,a1,a2 with damage a3 (04 6.4)
  F_SPAWNMISSILE  = 16'h000F, // monster a0 fires type a2 at target a1 -> r0 missile (04 6.2)
  F_SPAWNPMISSILE = 16'h0010, // player body a0 fires type a1 (04 6.2)
  F_EXPLODEMISSILE= 16'h0011, // missile a0 explodes (04 6.1)
  F_NEWTHINKER    = 16'h0012, // allocate a zeroed 256-byte slot -> r0 (not yet in the list)
  F_ADDTHINKER    = 16'h0013, // append slot a0 with kind a1 at the end of the thinker list
  F_REMOVETHINKER = 16'h0014, // mark thinker a0 removed (TH_FUNC = TK_REMOVED); freed later by the thinker loop
  F_EXITLEVEL     = 16'h0015, // normal exit requested (01 6.1)
  F_SECRETEXIT    = 16'h0016, // secret exit requested
  F_SPAWNMAPTHING = 16'h0017, // internal
  F_PLAYERMSG     = 16'h0018, // a0 = player address, a1 = TXT_ id : sets PL_MESSAGE to the text's address
  F_TEXTADDR      = 16'h0019, // a0 = TXT_ id -> r0 address of its NUL-terminated string
  F_MOBJTHINKER   = 16'h001A; // internal

// ----- p05: movement, collision, shots, sight (chapter 05) ------------------
localparam [15:0]
  F_CHECKPOSITION = 16'h1000, // object a0 at (a1,a2) -> r0 = 1 fits (sets found floor/ceiling... in p05 globals)
  F_TRYMOVE       = 16'h1001, // object a0 to (a1,a2) -> r0 = 1 moved
  F_TELEPORTMOVE  = 16'h1002, // object a0 to (a1,a2), telefrag -> r0
  F_SLIDEMOVE     = 16'h1003, // object a0 slides (05 6)
  F_AIMLINEATTACK = 16'h1004, // object a0, angle a1, distance a2 -> r0 slope (sets last aimed object `linetarget`)
  F_LINEATTACK    = 16'h1005, // object a0, angle a1, distance a2, slope a3, damage a4
  F_USELINES      = 16'h1006, // player address a0 uses (05 10)
  F_RADIUSATTACK  = 16'h1007, // spot a0, source a1, damage a2 (05 11)
  F_CHANGESECTOR  = 16'h1008, // sector a0, crunch a1 -> r0 = 1 if something doesn't fit (05 12)
  F_CHECKSIGHT    = 16'h1009, // object a0 sees object a1 -> r0 (05 13)
  F_POINTONLINESIDE = 16'h100A, // point (a0,a1), line a2 -> r0 0 front / 1 back (05 1.1)
  F_LINEOPENING   = 16'h100B, // line a0: sets opentop/openbottom/openrange/lowfloor regs (05 1.5)
  F_BLOCKTHINGSITER = 16'h100C, // cell column a0, row a1, callback id a2 -> r0 = 0 if a callback stopped it
  F_BOXONLINESIDE = 16'h100D; // bbox at address a0 (top,bottom,left,right), line a1 -> r0 0,1 or -1

// callback ids for F_BLOCKTHINGSITER (the iterator calls the callback with a0 = the object; the callback returns r0 = 0 to stop)
localparam [7:0] CB_VILECHECK = 8'd1;   // implemented by p06 as F_PIT_VILECHECK

// ----- p06: monsters (chapter 06) -------------------------------------------
localparam [15:0]
  F_MOBJACTION    = 16'h2000, // object a0 runs action id a1 (any ACT_ that is not a weapon action and not BFG rays)
  F_NOISEALERT    = 16'h2001, // target a0, emitter a1 (06 1)
  F_PIT_VILECHECK = 16'h2002, // callback for the iterator: a0 = thing -> r0
  F_CHECKMELEERANGE = 16'h2003; // a0 = actor -> r0 (07 may need it? no: internal) (kept for completeness)

// ----- p07: weapons, items, damage (chapter 07) -----------------------------
localparam [15:0]
  F_MOVEPSPRITES  = 16'h3000, // player a0: weapon pictures take their tic (07 1.2)
  F_SETUPPSPRITES = 16'h3001, // player a0 enters a level / is reborn: weapon comes up (07 1.3)
  F_DROPWEAPON    = 16'h3002, // player a0 (death)
  F_TOUCHSPECIAL  = 16'h3003, // item a0 touched by object a1 (07 5)
  F_DAMAGEMOBJ    = 16'h3004, // target a0, inflictor a1, source a2, damage a3 (07 6)
  F_A_BFGSPRAY    = 16'h3005, // object action "BFG rays" on object a0
  F_PL_ACTION     = 16'h3006; // (internal dispatch of weapon actions)

// ----- p08: sectors and specials (chapter 08) -------------------------------
localparam [15:0]
  F_CROSSSPECIAL  = 16'h4000, // line a0 crossed from side a1 by object a2 (08 1.1)
  F_USESPECIAL    = 16'h4001, // object a0 uses line a1 from side a2 -> r0 (08 1.2)
  F_SHOOTSPECIAL  = 16'h4002, // object a0 shoots line a1 (08 1.3)
  F_PLAYERINSPECIAL = 16'h4003, // player a0 stands in a special sector (08 3.2)
  F_UPDATESPECIALS= 16'h4004, // tic step 3: level timer, animations, scrolling walls, switches (08)
  F_SPAWNSPECIALS = 16'h4005, // level start step 10 (08 12)
  F_INITSPECIALS  = 16'h4006, // program start: animation and switch lists (needs renderer's texture numbers)
  F_MOVERTHINK    = 16'h4007, // mover a0 (TH_FUNC = TK_CEILING..TK_FIRE) takes its turn
  F_EV_DODOOR     = 16'h4008, // line a0, door type a1 -> r0 (used by "last Keen" etc.)
  F_EV_DOFLOOR    = 16'h4009, // line a0, floor type a1 -> r0 (used by "last boss")
  F_TEXCHANGED    = 16'h400A; // unused

// ----- r09: 3D picture, drawing primitives (chapter 09) ---------------------
localparam [15:0]
  F_R_INIT        = 16'h5000, // program start: textures, flats, sprites, light tables
  F_R_TEXTURENUM  = 16'h5001, // name a0,a1 -> r0 texture number; -1 if unknown (caller decides fatal). '-' -> 0
  F_R_FLATNUM     = 16'h5002, // name a0,a1 -> r0 flat number (03 4.4); -1 if unknown
  F_R_RENDERVIEW  = 16'h5003, // draw the 3D view for player a0 into the framebuffer
  F_R_SETUPLEVEL  = 16'h5004, // after a level is loaded (sky flat, etc.)
  F_V_DRAWPATCH   = 16'h5005, // draw picture at lump address a2 at x a0, y a1 to the framebuffer (09 1.2), a3 = flags (bit0 mirrored)
  F_R_SETVIEWSIZE = 16'h5006, // a0 = screen size setting, a1 = detail
  F_R_DRAWBORDER  = 16'h5007, // view border (09 14.1)
  F_V_DRAWPATCHBUF= 16'h5008; // like V_DRAWPATCH but into the buffer at address a4 (320x200 bytes in RAM)

// ----- u10: status bar, messages, automap, menus, intermission, finale, melt -----------
localparam [15:0]
  F_UI_INIT       = 16'h6000, // program start
  F_UI_TICKER     = 16'h6001, // a0 = phase work: status bar, automap, messages (level tic) -- 01 3.1 step 7
  F_UI_DRAWER     = 16'h6002, // draw everything over the 3D view for the current phase
  F_UI_RESPONDER  = 16'h6003, // a0 = event (bit 8 = key down, bits 7:0 key code) -> r0 = 1 eaten
  F_UI_LEVELSTART = 16'h6004, // a level starts (status bar, messages, automap reset)
  F_WI_START      = 16'h6005, // intermission starts
  F_WI_TICKER     = 16'h6006,
  F_F_START       = 16'h6007, // finale starts
  F_F_TICKER      = 16'h6008,
  F_WIPE_START    = 16'h6009, // copy screen for the melt
  F_WIPE_DO       = 16'h600A, // one melt step -> r0 = 1 when done
  F_PAGE_DRAW     = 16'h600B, // draw full-screen page lump name a0,a1
  F_M_TICKER      = 16'h600C;

// ----- s11: sound and music --------------------------------------------------
localparam [15:0]
  F_S_STARTSOUND  = 16'h7000, // origin a0 (object/sector-origin address, 0 = none), sound a1
  F_S_STOPSOUND   = 16'h7001, // origin a0
  F_S_START       = 16'h7002, // level start: stop sounds, choose music (11 5)
  F_S_UPDATE      = 16'h7003, // after the tics: volume and direction for listener object a0
  F_S_CHANGEMUSIC = 16'h7004, // music a0, loop a1
  F_S_PAUSE       = 16'h7005, // a0 = 1 pause, 0 resume
  F_S_INIT        = 16'h7006;
