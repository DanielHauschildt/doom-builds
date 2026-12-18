// ui_common.wgsl — layout of the UI state in the U buffer, shared by the game side (ui_sim.wgsl) and the drawing side (ui_draw.wgsl).

// status bar (chapter 10 §1)
const U_FACE: i32 = 0;          // face: pain*8 + kind (0..39), 40 god, 41 dead
const U_FACECOUNT: i32 = 1;
const U_FACEPRIO: i32 = 2;
const U_FIRECOUNT: i32 = 3;     // -1 none
const U_OLDHEALTH: i32 = 4;
const U_OLDWEAP: i32 = 5;       // 9 words
const U_KEYS: i32 = 15;         // 3 words: -1 none, 0..5 graphic
const U_FRAGS: i32 = 18;
// messages (§2)
const U_MSG_ON: i32 = 32;
const U_MSG_COUNT: i32 = 33;
const U_MSG_PROT: i32 = 34;
const U_MSG_LEN: i32 = 35;
const U_MSG_PRIO: i32 = 36;     // the waiting message has priority
const U_MSG: i32 = 40;          // 80 chars
// automap (§3)
const AM_X: i32 = 128; const AM_Y: i32 = 129; const AM_W: i32 = 130; const AM_H: i32 = 131;
const AM_SCALE: i32 = 132; const AM_ISCALE: i32 = 133; const AM_MINSC: i32 = 134; const AM_MAXSC: i32 = 135;
const AM_FOLLOW: i32 = 136; const AM_GRID: i32 = 137; const AM_CHEAT: i32 = 138; const AM_MARKN: i32 = 139;
const AM_MARKS: i32 = 140;      // 10 x (x, y); x == MININT: none
const AM_PANX: i32 = 160; const AM_PANY: i32 = 161; const AM_ZOOM: i32 = 162;
const AM_LASTMAP: i32 = 163; const AM_LASTEP: i32 = 164;
const AM_MINX: i32 = 165; const AM_MAXX: i32 = 166; const AM_MINY: i32 = 167; const AM_MAXY: i32 = 168;
const AM_OLDLX: i32 = 169; const AM_OLDLY: i32 = 170;
const AM_SAVEX: i32 = 171; const AM_SAVEY: i32 = 172; const AM_SAVEW: i32 = 173; const AM_SAVEH: i32 = 174;
const AM_OVER: i32 = 175; const AM_PLR: i32 = 176; const AM_FEED: i32 = 177; const AM_FORCE: i32 = 178;
// menus (§4)
const M_CUR: i32 = 192;         // menu: 0 main, 1 episodes, 2 skill, 3 options, 4 sound, 5 load, 6 save, 7 help page 1, 8 help page 2
const M_ITEM: i32 = 193;        // 9 words: remembered item per menu
const M_SKULL: i32 = 202; const M_SKULLTIC: i32 = 203;
const M_MSGTYPE: i32 = 204;     // 0 none, 1 note, 2 question
const M_MSGTXT: i32 = 205;      // text id; -3 = quit question
const M_MSGACT: i32 = 206;      // what yes does: 1 nightmare, 2 end game, 3 quit
const M_EPI: i32 = 207; const M_QUITTIC: i32 = 208; const M_QUITTXT: i32 = 209; const M_HELPF1: i32 = 210;
// cheats (chapter 01 §9)
const U_CHEAT: i32 = 224;       // 17 progress counters
const U_CHEATARG: i32 = 242;    // 2 chars
// intermission (§5)
const WI_STATE: i32 = 256; const WI_CNT: i32 = 257; const WI_SP: i32 = 258;
const WI_CK: i32 = 259; const WI_CI: i32 = 260; const WI_CS: i32 = 261; const WI_CT: i32 = 262; const WI_CP: i32 = 263;
const WI_PAUSE: i32 = 264; const WI_ACCEL: i32 = 265; const WI_PTR: i32 = 266; const WI_MAPCNT: i32 = 267;
const WI_ANIM: i32 = 270;       // 10 x (picture, next tic); picture -1 invisible
const WI_PTRSEEN: i32 = 290;
const WI_COOP: i32 = 300;       // 4 players x (kills, items, secrets, frags)
const WI_DOFRAGS: i32 = 316; const WI_LASTFRAGS: i32 = 317;
const WI_DM: i32 = 320;         // 16 frags + 4 totals
const WI_HELD: i32 = 340;       // 4 x (fire held, use held)
// finale (§6)
const F_STAGE: i32 = 352; const F_COUNT: i32 = 353; const F_TEXT: i32 = 354; const F_FLAT0: i32 = 355; const F_FLAT1: i32 = 356;
const F_CASTNUM: i32 = 357; const F_CASTTICS: i32 = 358; const F_CASTSTATE: i32 = 359; const F_CASTDEATH: i32 = 360;
const F_CASTFRAMES: i32 = 361; const F_CASTMELEE: i32 = 362; const F_CASTATTACK: i32 = 363; const F_LASTEND: i32 = 364;
const F_BG0: i32 = 365; const F_BG1: i32 = 366;
const U_WIPE_REQ: i32 = 380;    // the game asks for a screen melt
const U_STFB: i32 = 381;       // player number for the face background, fixed at program start
const U_FEED: i32 = 382;        // the automap closed: the cheats get a key 0 before the next key
const WI_ANIMREQ: i32 = 383;    // the animations must be set up
const WI_FRAGSHOWN: i32 = 384;
const WI_BCNT: i32 = 390;
const U_FORCE_BORDER: i32 = 391;
const M_ON: i32 = 211;         // chosen item of the current menu
const M_MSGLEN: i32 = 400;
const M_MSGBUF: i32 = 401;      // 400 chars of the note or question
const AM_LINES: i32 = 100000;   // automap lines collected by the drawer: x1, y1, x2, y2, color
const AM_MAXLINES: i32 = 100000;
// drawing side
const U_GFX: i32 = 1024;        // lump numbers of the graphics below
const U_WIPE: i32 = 1400;       // 0 active, 1..160 strip values
const U_DRAWN_PAL: i32 = 1990;
const RV_BLOCKS: i32 = 1991; const RV_DETAIL: i32 = 1992; const U_WIPE_STEPS: i32 = 1993;
const U_REQ: i32 = 2048;        // draw requests, 8 words each
const MAXREQ: i32 = 6000;

const CAST_N: i32 = 17;
fn cast_type(i: i32) -> i32 {
  let t = array<i32, 17>(MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT,
    MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER);
  return t[i];
}
// graphics looked up once at start: GFX_<name> = index into the lump cache (U[U_GFX + i])
const GFX_STTNUM: i32 = 0;
const GFX_STYSNUM: i32 = 10;
const GFX_STGNUM: i32 = 20;
const GFX_STKEYS: i32 = 30;
const GFX_STBAR: i32 = 36;
const GFX_STARMS: i32 = 37;
const GFX_STTPRCNT: i32 = 38;
const GFX_STTMINUS: i32 = 39;
const GFX_STFB0: i32 = 40;
const GFX_STFB1: i32 = 41;
const GFX_STFB2: i32 = 42;
const GFX_STFB3: i32 = 43;
const GFX_STFGOD0: i32 = 44;
const GFX_STFDEAD0: i32 = 45;
const GFX_M_DOOM: i32 = 46;
const GFX_M_NGAME: i32 = 47;
const GFX_M_OPTION: i32 = 48;
const GFX_M_LOADG: i32 = 49;
const GFX_M_SAVEG: i32 = 50;
const GFX_M_RDTHIS: i32 = 51;
const GFX_M_QUITG: i32 = 52;
const GFX_M_EPISOD: i32 = 53;
const GFX_M_EPI1: i32 = 54;
const GFX_M_EPI2: i32 = 55;
const GFX_M_EPI3: i32 = 56;
const GFX_M_EPI4: i32 = 57;
const GFX_M_NEWG: i32 = 58;
const GFX_M_SKILL: i32 = 59;
const GFX_M_JKILL: i32 = 60;
const GFX_M_ROUGH: i32 = 61;
const GFX_M_HURT: i32 = 62;
const GFX_M_ULTRA: i32 = 63;
const GFX_M_NMARE: i32 = 64;
const GFX_M_OPTTTL: i32 = 65;
const GFX_M_ENDGAM: i32 = 66;
const GFX_M_MESSG: i32 = 67;
const GFX_M_DETAIL: i32 = 68;
const GFX_M_SCRNSZ: i32 = 69;
const GFX_M_MSENS: i32 = 70;
const GFX_M_SVOL: i32 = 71;
const GFX_M_MSGON: i32 = 72;
const GFX_M_MSGOFF: i32 = 73;
const GFX_M_GDHIGH: i32 = 74;
const GFX_M_GDLOW: i32 = 75;
const GFX_M_SFXVOL: i32 = 76;
const GFX_M_MUSVOL: i32 = 77;
const GFX_M_LSLEFT: i32 = 78;
const GFX_M_LSCNTR: i32 = 79;
const GFX_M_LSRGHT: i32 = 80;
const GFX_M_THERML: i32 = 81;
const GFX_M_THERMM: i32 = 82;
const GFX_M_THERMR: i32 = 83;
const GFX_M_THERMO: i32 = 84;
const GFX_M_SKULL1: i32 = 85;
const GFX_M_SKULL2: i32 = 86;
const GFX_M_PAUSE: i32 = 87;
const GFX_HELP1: i32 = 88;
const GFX_HELP2: i32 = 89;
const GFX_HELP: i32 = 90;
const GFX_WIMAP0: i32 = 91;
const GFX_WIMAP1: i32 = 92;
const GFX_WIMAP2: i32 = 93;
const GFX_INTERPIC: i32 = 94;
const GFX_WIF: i32 = 95;
const GFX_WIENTER: i32 = 96;
const GFX_WIMINUS: i32 = 97;
const GFX_WIPCNT: i32 = 98;
const GFX_WICOLON: i32 = 99;
const GFX_WISUCKS: i32 = 100;
const GFX_WIOSTK: i32 = 101;
const GFX_WIOSTI: i32 = 102;
const GFX_WISCRT2: i32 = 103;
const GFX_WITIME: i32 = 104;
const GFX_WIPAR: i32 = 105;
const GFX_WISPLAT: i32 = 106;
const GFX_WIURH0: i32 = 107;
const GFX_WIURH1: i32 = 108;
const GFX_WIOSTS: i32 = 109;
const GFX_WIFRGS: i32 = 110;
const GFX_WIOBJ: i32 = 111;
const GFX_WIMSTT: i32 = 112;
const GFX_WIKILRS: i32 = 113;
const GFX_WIVCTMS: i32 = 114;
const GFX_CREDIT: i32 = 115;
const GFX_VICTORY2: i32 = 116;
const GFX_PFUB1: i32 = 117;
const GFX_PFUB2: i32 = 118;
const GFX_ENDPIC: i32 = 119;
const GFX_BOSSBACK: i32 = 120;
const GFX_STMBARL: i32 = 121;
const GFX_STMBARR: i32 = 122;
const GFX_BRDR_T: i32 = 123;
const GFX_BRDR_B: i32 = 124;
const GFX_BRDR_L: i32 = 125;
const GFX_BRDR_R: i32 = 126;
const GFX_BRDR_TL: i32 = 127;
const GFX_BRDR_TR: i32 = 128;
const GFX_BRDR_BL: i32 = 129;
const GFX_BRDR_BR: i32 = 130;
const GFX_FLOOR7_2: i32 = 131;
const GFX_GRNROCK: i32 = 132;
const GFX_PLAYPAL: i32 = 133;
const GFX_WINUM: i32 = 134;
const GFX_STPB: i32 = 144;
const GFX_AMMNUM: i32 = 148;
const GFX_END: i32 = 158;
const GFX_FONT: i32 = 165;
const GFX_FACES: i32 = 228;
const NUMGFX: i32 = 268;
const GFXN = array<u32, 536>(
  0x4e545453u, 0x00304d55u, 0x4e545453u, 0x00314d55u, 0x4e545453u, 0x00324d55u, 0x4e545453u, 0x00334d55u,
  0x4e545453u, 0x00344d55u, 0x4e545453u, 0x00354d55u, 0x4e545453u, 0x00364d55u, 0x4e545453u, 0x00374d55u,
  0x4e545453u, 0x00384d55u, 0x4e545453u, 0x00394d55u, 0x53595453u, 0x304d554eu, 0x53595453u, 0x314d554eu,
  0x53595453u, 0x324d554eu, 0x53595453u, 0x334d554eu, 0x53595453u, 0x344d554eu, 0x53595453u, 0x354d554eu,
  0x53595453u, 0x364d554eu, 0x53595453u, 0x374d554eu, 0x53595453u, 0x384d554eu, 0x53595453u, 0x394d554eu,
  0x4e475453u, 0x00304d55u, 0x4e475453u, 0x00314d55u, 0x4e475453u, 0x00324d55u, 0x4e475453u, 0x00334d55u,
  0x4e475453u, 0x00344d55u, 0x4e475453u, 0x00354d55u, 0x4e475453u, 0x00364d55u, 0x4e475453u, 0x00374d55u,
  0x4e475453u, 0x00384d55u, 0x4e475453u, 0x00394d55u, 0x454b5453u, 0x00305359u, 0x454b5453u, 0x00315359u,
  0x454b5453u, 0x00325359u, 0x454b5453u, 0x00335359u, 0x454b5453u, 0x00345359u, 0x454b5453u, 0x00355359u,
  0x41425453u, 0x00000052u, 0x52415453u, 0x0000534du, 0x50545453u, 0x544e4352u, 0x4d545453u, 0x53554e49u,
  0x42465453u, 0x00000030u, 0x42465453u, 0x00000031u, 0x42465453u, 0x00000032u, 0x42465453u, 0x00000033u,
  0x47465453u, 0x0030444fu, 0x44465453u, 0x30444145u, 0x4f445f4du, 0x00004d4fu, 0x474e5f4du, 0x00454d41u,
  0x504f5f4du, 0x4e4f4954u, 0x4f4c5f4du, 0x00474441u, 0x41535f4du, 0x00474556u, 0x44525f4du, 0x53494854u,
  0x55515f4du, 0x00475449u, 0x50455f4du, 0x444f5349u, 0x50455f4du, 0x00003149u, 0x50455f4du, 0x00003249u,
  0x50455f4du, 0x00003349u, 0x50455f4du, 0x00003449u, 0x454e5f4du, 0x00004757u, 0x4b535f4du, 0x004c4c49u,
  0x4b4a5f4du, 0x004c4c49u, 0x4f525f4du, 0x00484755u, 0x55485f4du, 0x00005452u, 0x4c555f4du, 0x00415254u,
  0x4d4e5f4du, 0x00455241u, 0x504f5f4du, 0x4c545454u, 0x4e455f4du, 0x4d414744u, 0x454d5f4du, 0x00475353u,
  0x45445f4du, 0x4c494154u, 0x43535f4du, 0x5a534e52u, 0x534d5f4du, 0x00534e45u, 0x56535f4du, 0x00004c4fu,
  0x534d5f4du, 0x004e4f47u, 0x534d5f4du, 0x46464f47u, 0x44475f4du, 0x48474948u, 0x44475f4du, 0x00574f4cu,
  0x46535f4du, 0x4c4f5658u, 0x554d5f4du, 0x4c4f5653u, 0x534c5f4du, 0x5446454cu, 0x534c5f4du, 0x52544e43u,
  0x534c5f4du, 0x54484752u, 0x48545f4du, 0x4c4d5245u, 0x48545f4du, 0x4d4d5245u, 0x48545f4du, 0x524d5245u,
  0x48545f4du, 0x4f4d5245u, 0x4b535f4du, 0x314c4c55u, 0x4b535f4du, 0x324c4c55u, 0x41505f4du, 0x00455355u,
  0x504c4548u, 0x00000031u, 0x504c4548u, 0x00000032u, 0x504c4548u, 0x00000000u, 0x414d4957u, 0x00003050u,
  0x414d4957u, 0x00003150u, 0x414d4957u, 0x00003250u, 0x45544e49u, 0x43495052u, 0x00464957u, 0x00000000u,
  0x4e454957u, 0x00524554u, 0x494d4957u, 0x0053554eu, 0x43504957u, 0x0000544eu, 0x4f434957u, 0x004e4f4cu,
  0x55534957u, 0x00534b43u, 0x534f4957u, 0x00004b54u, 0x534f4957u, 0x00004954u, 0x43534957u, 0x00325452u,
  0x49544957u, 0x0000454du, 0x41504957u, 0x00000052u, 0x50534957u, 0x0054414cu, 0x52554957u, 0x00003048u,
  0x52554957u, 0x00003148u, 0x534f4957u, 0x00005354u, 0x52464957u, 0x00005347u, 0x424f4957u, 0x0000004au,
  0x534d4957u, 0x00005454u, 0x494b4957u, 0x0053524cu, 0x43564957u, 0x00534d54u, 0x44455243u, 0x00005449u,
  0x54434956u, 0x3259524fu, 0x42554650u, 0x00000031u, 0x42554650u, 0x00000032u, 0x50444e45u, 0x00004349u,
  0x53534f42u, 0x4b434142u, 0x424d5453u, 0x004c5241u, 0x424d5453u, 0x00525241u, 0x52445242u, 0x0000545fu,
  0x52445242u, 0x0000425fu, 0x52445242u, 0x00004c5fu, 0x52445242u, 0x0000525fu, 0x52445242u, 0x004c545fu,
  0x52445242u, 0x0052545fu, 0x52445242u, 0x004c425fu, 0x52445242u, 0x0052425fu, 0x4f4f4c46u, 0x325f3752u,
  0x524e5247u, 0x004b434fu, 0x59414c50u, 0x004c4150u, 0x554e4957u, 0x0000304du, 0x554e4957u, 0x0000314du,
  0x554e4957u, 0x0000324du, 0x554e4957u, 0x0000334du, 0x554e4957u, 0x0000344du, 0x554e4957u, 0x0000354du,
  0x554e4957u, 0x0000364du, 0x554e4957u, 0x0000374du, 0x554e4957u, 0x0000384du, 0x554e4957u, 0x0000394du,
  0x42505453u, 0x00000030u, 0x42505453u, 0x00000031u, 0x42505453u, 0x00000032u, 0x42505453u, 0x00000033u,
  0x4e4d4d41u, 0x00304d55u, 0x4e4d4d41u, 0x00314d55u, 0x4e4d4d41u, 0x00324d55u, 0x4e4d4d41u, 0x00334d55u,
  0x4e4d4d41u, 0x00344d55u, 0x4e4d4d41u, 0x00354d55u, 0x4e4d4d41u, 0x00364d55u, 0x4e4d4d41u, 0x00374d55u,
  0x4e4d4d41u, 0x00384d55u, 0x4e4d4d41u, 0x00394d55u, 0x30444e45u, 0x00000000u, 0x31444e45u, 0x00000000u,
  0x32444e45u, 0x00000000u, 0x33444e45u, 0x00000000u, 0x34444e45u, 0x00000000u, 0x35444e45u, 0x00000000u,
  0x36444e45u, 0x00000000u, 0x46435453u, 0x3333304eu, 0x46435453u, 0x3433304eu, 0x46435453u, 0x3533304eu,
  0x46435453u, 0x3633304eu, 0x46435453u, 0x3733304eu, 0x46435453u, 0x3833304eu, 0x46435453u, 0x3933304eu,
  0x46435453u, 0x3034304eu, 0x46435453u, 0x3134304eu, 0x46435453u, 0x3234304eu, 0x46435453u, 0x3334304eu,
  0x46435453u, 0x3434304eu, 0x46435453u, 0x3534304eu, 0x46435453u, 0x3634304eu, 0x46435453u, 0x3734304eu,
  0x46435453u, 0x3834304eu, 0x46435453u, 0x3934304eu, 0x46435453u, 0x3035304eu, 0x46435453u, 0x3135304eu,
  0x46435453u, 0x3235304eu, 0x46435453u, 0x3335304eu, 0x46435453u, 0x3435304eu, 0x46435453u, 0x3535304eu,
  0x46435453u, 0x3635304eu, 0x46435453u, 0x3735304eu, 0x46435453u, 0x3835304eu, 0x46435453u, 0x3935304eu,
  0x46435453u, 0x3036304eu, 0x46435453u, 0x3136304eu, 0x46435453u, 0x3236304eu, 0x46435453u, 0x3336304eu,
  0x46435453u, 0x3436304eu, 0x46435453u, 0x3536304eu, 0x46435453u, 0x3636304eu, 0x46435453u, 0x3736304eu,
  0x46435453u, 0x3836304eu, 0x46435453u, 0x3936304eu, 0x46435453u, 0x3037304eu, 0x46435453u, 0x3137304eu,
  0x46435453u, 0x3237304eu, 0x46435453u, 0x3337304eu, 0x46435453u, 0x3437304eu, 0x46435453u, 0x3537304eu,
  0x46435453u, 0x3637304eu, 0x46435453u, 0x3737304eu, 0x46435453u, 0x3837304eu, 0x46435453u, 0x3937304eu,
  0x46435453u, 0x3038304eu, 0x46435453u, 0x3138304eu, 0x46435453u, 0x3238304eu, 0x46435453u, 0x3338304eu,
  0x46435453u, 0x3438304eu, 0x46435453u, 0x3538304eu, 0x46435453u, 0x3638304eu, 0x46435453u, 0x3738304eu,
  0x46435453u, 0x3838304eu, 0x46435453u, 0x3938304eu, 0x46435453u, 0x3039304eu, 0x46435453u, 0x3139304eu,
  0x46435453u, 0x3239304eu, 0x46435453u, 0x3339304eu, 0x46435453u, 0x3439304eu, 0x46435453u, 0x3539304eu,
  0x53465453u, 0x00303054u, 0x53465453u, 0x00313054u, 0x53465453u, 0x00323054u, 0x54465453u, 0x00303052u,
  0x54465453u, 0x0030304cu, 0x4f465453u, 0x30484355u, 0x45465453u, 0x00304c56u, 0x4b465453u, 0x304c4c49u,
  0x53465453u, 0x00303154u, 0x53465453u, 0x00313154u, 0x53465453u, 0x00323154u, 0x54465453u, 0x00303152u,
  0x54465453u, 0x0030314cu, 0x4f465453u, 0x31484355u, 0x45465453u, 0x00314c56u, 0x4b465453u, 0x314c4c49u,
  0x53465453u, 0x00303254u, 0x53465453u, 0x00313254u, 0x53465453u, 0x00323254u, 0x54465453u, 0x00303252u,
  0x54465453u, 0x0030324cu, 0x4f465453u, 0x32484355u, 0x45465453u, 0x00324c56u, 0x4b465453u, 0x324c4c49u,
  0x53465453u, 0x00303354u, 0x53465453u, 0x00313354u, 0x53465453u, 0x00323354u, 0x54465453u, 0x00303352u,
  0x54465453u, 0x0030334cu, 0x4f465453u, 0x33484355u, 0x45465453u, 0x00334c56u, 0x4b465453u, 0x334c4c49u,
  0x53465453u, 0x00303454u, 0x53465453u, 0x00313454u, 0x53465453u, 0x00323454u, 0x54465453u, 0x00303452u,
  0x54465453u, 0x0030344cu, 0x4f465453u, 0x34484355u, 0x45465453u, 0x00344c56u, 0x4b465453u, 0x344c4c49u);
