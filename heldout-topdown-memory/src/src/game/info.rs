//! The game's tables as in DOOM 1.9 (states, objects, sprites, sounds, weapons, texts).
// Generated from compact lists; one state per line.
#![allow(dead_code)]

use super::defs::*;
use super::defs::Action as A;
use std::collections::HashMap;

pub const S_NULL: usize = 0;
pub const S_LIGHTDONE: usize = 1;
pub const S_PUNCH: usize = 2;
pub const S_PUNCHDOWN: usize = 3;
pub const S_PUNCHUP: usize = 4;
pub const S_PUNCH1: usize = 5;
pub const S_PUNCH2: usize = 6;
pub const S_PUNCH3: usize = 7;
pub const S_PUNCH4: usize = 8;
pub const S_PUNCH5: usize = 9;
pub const S_PISTOL: usize = 10;
pub const S_PISTOLDOWN: usize = 11;
pub const S_PISTOLUP: usize = 12;
pub const S_PISTOL1: usize = 13;
pub const S_PISTOL2: usize = 14;
pub const S_PISTOL3: usize = 15;
pub const S_PISTOL4: usize = 16;
pub const S_PISTOLFLASH: usize = 17;
pub const S_SGUN: usize = 18;
pub const S_SGUNDOWN: usize = 19;
pub const S_SGUNUP: usize = 20;
pub const S_SGUN1: usize = 21;
pub const S_SGUN2: usize = 22;
pub const S_SGUN3: usize = 23;
pub const S_SGUN4: usize = 24;
pub const S_SGUN5: usize = 25;
pub const S_SGUN6: usize = 26;
pub const S_SGUN7: usize = 27;
pub const S_SGUN8: usize = 28;
pub const S_SGUN9: usize = 29;
pub const S_SGUNFLASH1: usize = 30;
pub const S_SGUNFLASH2: usize = 31;
pub const S_DSGUN: usize = 32;
pub const S_DSGUNDOWN: usize = 33;
pub const S_DSGUNUP: usize = 34;
pub const S_DSGUN1: usize = 35;
pub const S_DSGUN2: usize = 36;
pub const S_DSGUN3: usize = 37;
pub const S_DSGUN4: usize = 38;
pub const S_DSGUN5: usize = 39;
pub const S_DSGUN6: usize = 40;
pub const S_DSGUN7: usize = 41;
pub const S_DSGUN8: usize = 42;
pub const S_DSGUN9: usize = 43;
pub const S_DSGUN10: usize = 44;
pub const S_DSNR1: usize = 45;
pub const S_DSNR2: usize = 46;
pub const S_DSGUNFLASH1: usize = 47;
pub const S_DSGUNFLASH2: usize = 48;
pub const S_CHAIN: usize = 49;
pub const S_CHAINDOWN: usize = 50;
pub const S_CHAINUP: usize = 51;
pub const S_CHAIN1: usize = 52;
pub const S_CHAIN2: usize = 53;
pub const S_CHAIN3: usize = 54;
pub const S_CHAINFLASH1: usize = 55;
pub const S_CHAINFLASH2: usize = 56;
pub const S_MISSILE: usize = 57;
pub const S_MISSILEDOWN: usize = 58;
pub const S_MISSILEUP: usize = 59;
pub const S_MISSILE1: usize = 60;
pub const S_MISSILE2: usize = 61;
pub const S_MISSILE3: usize = 62;
pub const S_MISSILEFLASH1: usize = 63;
pub const S_MISSILEFLASH2: usize = 64;
pub const S_MISSILEFLASH3: usize = 65;
pub const S_MISSILEFLASH4: usize = 66;
pub const S_SAW: usize = 67;
pub const S_SAWB: usize = 68;
pub const S_SAWDOWN: usize = 69;
pub const S_SAWUP: usize = 70;
pub const S_SAW1: usize = 71;
pub const S_SAW2: usize = 72;
pub const S_SAW3: usize = 73;
pub const S_PLASMA: usize = 74;
pub const S_PLASMADOWN: usize = 75;
pub const S_PLASMAUP: usize = 76;
pub const S_PLASMA1: usize = 77;
pub const S_PLASMA2: usize = 78;
pub const S_PLASMAFLASH1: usize = 79;
pub const S_PLASMAFLASH2: usize = 80;
pub const S_BFG: usize = 81;
pub const S_BFGDOWN: usize = 82;
pub const S_BFGUP: usize = 83;
pub const S_BFG1: usize = 84;
pub const S_BFG2: usize = 85;
pub const S_BFG3: usize = 86;
pub const S_BFG4: usize = 87;
pub const S_BFGFLASH1: usize = 88;
pub const S_BFGFLASH2: usize = 89;
pub const S_BLOOD1: usize = 90;
pub const S_BLOOD2: usize = 91;
pub const S_BLOOD3: usize = 92;
pub const S_PUFF1: usize = 93;
pub const S_PUFF2: usize = 94;
pub const S_PUFF3: usize = 95;
pub const S_PUFF4: usize = 96;
pub const S_TBALL1: usize = 97;
pub const S_TBALL2: usize = 98;
pub const S_TBALLX1: usize = 99;
pub const S_TBALLX2: usize = 100;
pub const S_TBALLX3: usize = 101;
pub const S_RBALL1: usize = 102;
pub const S_RBALL2: usize = 103;
pub const S_RBALLX1: usize = 104;
pub const S_RBALLX2: usize = 105;
pub const S_RBALLX3: usize = 106;
pub const S_PLASBALL: usize = 107;
pub const S_PLASBALL2: usize = 108;
pub const S_PLASEXP: usize = 109;
pub const S_PLASEXP2: usize = 110;
pub const S_PLASEXP3: usize = 111;
pub const S_PLASEXP4: usize = 112;
pub const S_PLASEXP5: usize = 113;
pub const S_ROCKET: usize = 114;
pub const S_BFGSHOT: usize = 115;
pub const S_BFGSHOT2: usize = 116;
pub const S_BFGLAND: usize = 117;
pub const S_BFGLAND2: usize = 118;
pub const S_BFGLAND3: usize = 119;
pub const S_BFGLAND4: usize = 120;
pub const S_BFGLAND5: usize = 121;
pub const S_BFGLAND6: usize = 122;
pub const S_BFGEXP: usize = 123;
pub const S_BFGEXP2: usize = 124;
pub const S_BFGEXP3: usize = 125;
pub const S_BFGEXP4: usize = 126;
pub const S_EXPLODE1: usize = 127;
pub const S_EXPLODE2: usize = 128;
pub const S_EXPLODE3: usize = 129;
pub const S_TFOG: usize = 130;
pub const S_TFOG01: usize = 131;
pub const S_TFOG02: usize = 132;
pub const S_TFOG2: usize = 133;
pub const S_TFOG3: usize = 134;
pub const S_TFOG4: usize = 135;
pub const S_TFOG5: usize = 136;
pub const S_TFOG6: usize = 137;
pub const S_TFOG7: usize = 138;
pub const S_TFOG8: usize = 139;
pub const S_TFOG9: usize = 140;
pub const S_TFOG10: usize = 141;
pub const S_IFOG: usize = 142;
pub const S_IFOG01: usize = 143;
pub const S_IFOG02: usize = 144;
pub const S_IFOG2: usize = 145;
pub const S_IFOG3: usize = 146;
pub const S_IFOG4: usize = 147;
pub const S_IFOG5: usize = 148;
pub const S_PLAY: usize = 149;
pub const S_PLAY_RUN1: usize = 150;
pub const S_PLAY_RUN2: usize = 151;
pub const S_PLAY_RUN3: usize = 152;
pub const S_PLAY_RUN4: usize = 153;
pub const S_PLAY_ATK1: usize = 154;
pub const S_PLAY_ATK2: usize = 155;
pub const S_PLAY_PAIN: usize = 156;
pub const S_PLAY_PAIN2: usize = 157;
pub const S_PLAY_DIE1: usize = 158;
pub const S_PLAY_DIE2: usize = 159;
pub const S_PLAY_DIE3: usize = 160;
pub const S_PLAY_DIE4: usize = 161;
pub const S_PLAY_DIE5: usize = 162;
pub const S_PLAY_DIE6: usize = 163;
pub const S_PLAY_DIE7: usize = 164;
pub const S_PLAY_XDIE1: usize = 165;
pub const S_PLAY_XDIE2: usize = 166;
pub const S_PLAY_XDIE3: usize = 167;
pub const S_PLAY_XDIE4: usize = 168;
pub const S_PLAY_XDIE5: usize = 169;
pub const S_PLAY_XDIE6: usize = 170;
pub const S_PLAY_XDIE7: usize = 171;
pub const S_PLAY_XDIE8: usize = 172;
pub const S_PLAY_XDIE9: usize = 173;
pub const S_POSS_STND: usize = 174;
pub const S_POSS_STND2: usize = 175;
pub const S_POSS_RUN1: usize = 176;
pub const S_POSS_RUN2: usize = 177;
pub const S_POSS_RUN3: usize = 178;
pub const S_POSS_RUN4: usize = 179;
pub const S_POSS_RUN5: usize = 180;
pub const S_POSS_RUN6: usize = 181;
pub const S_POSS_RUN7: usize = 182;
pub const S_POSS_RUN8: usize = 183;
pub const S_POSS_ATK1: usize = 184;
pub const S_POSS_ATK2: usize = 185;
pub const S_POSS_ATK3: usize = 186;
pub const S_POSS_PAIN: usize = 187;
pub const S_POSS_PAIN2: usize = 188;
pub const S_POSS_DIE1: usize = 189;
pub const S_POSS_DIE2: usize = 190;
pub const S_POSS_DIE3: usize = 191;
pub const S_POSS_DIE4: usize = 192;
pub const S_POSS_DIE5: usize = 193;
pub const S_POSS_XDIE1: usize = 194;
pub const S_POSS_XDIE2: usize = 195;
pub const S_POSS_XDIE3: usize = 196;
pub const S_POSS_XDIE4: usize = 197;
pub const S_POSS_XDIE5: usize = 198;
pub const S_POSS_XDIE6: usize = 199;
pub const S_POSS_XDIE7: usize = 200;
pub const S_POSS_XDIE8: usize = 201;
pub const S_POSS_XDIE9: usize = 202;
pub const S_POSS_RAISE1: usize = 203;
pub const S_POSS_RAISE2: usize = 204;
pub const S_POSS_RAISE3: usize = 205;
pub const S_POSS_RAISE4: usize = 206;
pub const S_SPOS_STND: usize = 207;
pub const S_SPOS_STND2: usize = 208;
pub const S_SPOS_RUN1: usize = 209;
pub const S_SPOS_RUN2: usize = 210;
pub const S_SPOS_RUN3: usize = 211;
pub const S_SPOS_RUN4: usize = 212;
pub const S_SPOS_RUN5: usize = 213;
pub const S_SPOS_RUN6: usize = 214;
pub const S_SPOS_RUN7: usize = 215;
pub const S_SPOS_RUN8: usize = 216;
pub const S_SPOS_ATK1: usize = 217;
pub const S_SPOS_ATK2: usize = 218;
pub const S_SPOS_ATK3: usize = 219;
pub const S_SPOS_PAIN: usize = 220;
pub const S_SPOS_PAIN2: usize = 221;
pub const S_SPOS_DIE1: usize = 222;
pub const S_SPOS_DIE2: usize = 223;
pub const S_SPOS_DIE3: usize = 224;
pub const S_SPOS_DIE4: usize = 225;
pub const S_SPOS_DIE5: usize = 226;
pub const S_SPOS_XDIE1: usize = 227;
pub const S_SPOS_XDIE2: usize = 228;
pub const S_SPOS_XDIE3: usize = 229;
pub const S_SPOS_XDIE4: usize = 230;
pub const S_SPOS_XDIE5: usize = 231;
pub const S_SPOS_XDIE6: usize = 232;
pub const S_SPOS_XDIE7: usize = 233;
pub const S_SPOS_XDIE8: usize = 234;
pub const S_SPOS_XDIE9: usize = 235;
pub const S_SPOS_RAISE1: usize = 236;
pub const S_SPOS_RAISE2: usize = 237;
pub const S_SPOS_RAISE3: usize = 238;
pub const S_SPOS_RAISE4: usize = 239;
pub const S_SPOS_RAISE5: usize = 240;
pub const S_VILE_STND: usize = 241;
pub const S_VILE_STND2: usize = 242;
pub const S_VILE_RUN1: usize = 243;
pub const S_VILE_RUN2: usize = 244;
pub const S_VILE_RUN3: usize = 245;
pub const S_VILE_RUN4: usize = 246;
pub const S_VILE_RUN5: usize = 247;
pub const S_VILE_RUN6: usize = 248;
pub const S_VILE_RUN7: usize = 249;
pub const S_VILE_RUN8: usize = 250;
pub const S_VILE_RUN9: usize = 251;
pub const S_VILE_RUN10: usize = 252;
pub const S_VILE_RUN11: usize = 253;
pub const S_VILE_RUN12: usize = 254;
pub const S_VILE_ATK1: usize = 255;
pub const S_VILE_ATK2: usize = 256;
pub const S_VILE_ATK3: usize = 257;
pub const S_VILE_ATK4: usize = 258;
pub const S_VILE_ATK5: usize = 259;
pub const S_VILE_ATK6: usize = 260;
pub const S_VILE_ATK7: usize = 261;
pub const S_VILE_ATK8: usize = 262;
pub const S_VILE_ATK9: usize = 263;
pub const S_VILE_ATK10: usize = 264;
pub const S_VILE_ATK11: usize = 265;
pub const S_VILE_HEAL1: usize = 266;
pub const S_VILE_HEAL2: usize = 267;
pub const S_VILE_HEAL3: usize = 268;
pub const S_VILE_PAIN: usize = 269;
pub const S_VILE_PAIN2: usize = 270;
pub const S_VILE_DIE1: usize = 271;
pub const S_VILE_DIE2: usize = 272;
pub const S_VILE_DIE3: usize = 273;
pub const S_VILE_DIE4: usize = 274;
pub const S_VILE_DIE5: usize = 275;
pub const S_VILE_DIE6: usize = 276;
pub const S_VILE_DIE7: usize = 277;
pub const S_VILE_DIE8: usize = 278;
pub const S_VILE_DIE9: usize = 279;
pub const S_VILE_DIE10: usize = 280;
pub const S_FIRE1: usize = 281;
pub const S_FIRE2: usize = 282;
pub const S_FIRE3: usize = 283;
pub const S_FIRE4: usize = 284;
pub const S_FIRE5: usize = 285;
pub const S_FIRE6: usize = 286;
pub const S_FIRE7: usize = 287;
pub const S_FIRE8: usize = 288;
pub const S_FIRE9: usize = 289;
pub const S_FIRE10: usize = 290;
pub const S_FIRE11: usize = 291;
pub const S_FIRE12: usize = 292;
pub const S_FIRE13: usize = 293;
pub const S_FIRE14: usize = 294;
pub const S_FIRE15: usize = 295;
pub const S_FIRE16: usize = 296;
pub const S_FIRE17: usize = 297;
pub const S_FIRE18: usize = 298;
pub const S_FIRE19: usize = 299;
pub const S_FIRE20: usize = 300;
pub const S_FIRE21: usize = 301;
pub const S_FIRE22: usize = 302;
pub const S_FIRE23: usize = 303;
pub const S_FIRE24: usize = 304;
pub const S_FIRE25: usize = 305;
pub const S_FIRE26: usize = 306;
pub const S_FIRE27: usize = 307;
pub const S_FIRE28: usize = 308;
pub const S_FIRE29: usize = 309;
pub const S_FIRE30: usize = 310;
pub const S_SMOKE1: usize = 311;
pub const S_SMOKE2: usize = 312;
pub const S_SMOKE3: usize = 313;
pub const S_SMOKE4: usize = 314;
pub const S_SMOKE5: usize = 315;
pub const S_TRACER: usize = 316;
pub const S_TRACER2: usize = 317;
pub const S_TRACEEXP1: usize = 318;
pub const S_TRACEEXP2: usize = 319;
pub const S_TRACEEXP3: usize = 320;
pub const S_SKEL_STND: usize = 321;
pub const S_SKEL_STND2: usize = 322;
pub const S_SKEL_RUN1: usize = 323;
pub const S_SKEL_RUN2: usize = 324;
pub const S_SKEL_RUN3: usize = 325;
pub const S_SKEL_RUN4: usize = 326;
pub const S_SKEL_RUN5: usize = 327;
pub const S_SKEL_RUN6: usize = 328;
pub const S_SKEL_RUN7: usize = 329;
pub const S_SKEL_RUN8: usize = 330;
pub const S_SKEL_RUN9: usize = 331;
pub const S_SKEL_RUN10: usize = 332;
pub const S_SKEL_RUN11: usize = 333;
pub const S_SKEL_RUN12: usize = 334;
pub const S_SKEL_FIST1: usize = 335;
pub const S_SKEL_FIST2: usize = 336;
pub const S_SKEL_FIST3: usize = 337;
pub const S_SKEL_FIST4: usize = 338;
pub const S_SKEL_MISS1: usize = 339;
pub const S_SKEL_MISS2: usize = 340;
pub const S_SKEL_MISS3: usize = 341;
pub const S_SKEL_MISS4: usize = 342;
pub const S_SKEL_PAIN: usize = 343;
pub const S_SKEL_PAIN2: usize = 344;
pub const S_SKEL_DIE1: usize = 345;
pub const S_SKEL_DIE2: usize = 346;
pub const S_SKEL_DIE3: usize = 347;
pub const S_SKEL_DIE4: usize = 348;
pub const S_SKEL_DIE5: usize = 349;
pub const S_SKEL_DIE6: usize = 350;
pub const S_SKEL_RAISE1: usize = 351;
pub const S_SKEL_RAISE2: usize = 352;
pub const S_SKEL_RAISE3: usize = 353;
pub const S_SKEL_RAISE4: usize = 354;
pub const S_SKEL_RAISE5: usize = 355;
pub const S_SKEL_RAISE6: usize = 356;
pub const S_FATSHOT1: usize = 357;
pub const S_FATSHOT2: usize = 358;
pub const S_FATSHOTX1: usize = 359;
pub const S_FATSHOTX2: usize = 360;
pub const S_FATSHOTX3: usize = 361;
pub const S_FATT_STND: usize = 362;
pub const S_FATT_STND2: usize = 363;
pub const S_FATT_RUN1: usize = 364;
pub const S_FATT_RUN2: usize = 365;
pub const S_FATT_RUN3: usize = 366;
pub const S_FATT_RUN4: usize = 367;
pub const S_FATT_RUN5: usize = 368;
pub const S_FATT_RUN6: usize = 369;
pub const S_FATT_RUN7: usize = 370;
pub const S_FATT_RUN8: usize = 371;
pub const S_FATT_RUN9: usize = 372;
pub const S_FATT_RUN10: usize = 373;
pub const S_FATT_RUN11: usize = 374;
pub const S_FATT_RUN12: usize = 375;
pub const S_FATT_ATK1: usize = 376;
pub const S_FATT_ATK2: usize = 377;
pub const S_FATT_ATK3: usize = 378;
pub const S_FATT_ATK4: usize = 379;
pub const S_FATT_ATK5: usize = 380;
pub const S_FATT_ATK6: usize = 381;
pub const S_FATT_ATK7: usize = 382;
pub const S_FATT_ATK8: usize = 383;
pub const S_FATT_ATK9: usize = 384;
pub const S_FATT_ATK10: usize = 385;
pub const S_FATT_PAIN: usize = 386;
pub const S_FATT_PAIN2: usize = 387;
pub const S_FATT_DIE1: usize = 388;
pub const S_FATT_DIE2: usize = 389;
pub const S_FATT_DIE3: usize = 390;
pub const S_FATT_DIE4: usize = 391;
pub const S_FATT_DIE5: usize = 392;
pub const S_FATT_DIE6: usize = 393;
pub const S_FATT_DIE7: usize = 394;
pub const S_FATT_DIE8: usize = 395;
pub const S_FATT_DIE9: usize = 396;
pub const S_FATT_DIE10: usize = 397;
pub const S_FATT_RAISE1: usize = 398;
pub const S_FATT_RAISE2: usize = 399;
pub const S_FATT_RAISE3: usize = 400;
pub const S_FATT_RAISE4: usize = 401;
pub const S_FATT_RAISE5: usize = 402;
pub const S_FATT_RAISE6: usize = 403;
pub const S_FATT_RAISE7: usize = 404;
pub const S_FATT_RAISE8: usize = 405;
pub const S_CPOS_STND: usize = 406;
pub const S_CPOS_STND2: usize = 407;
pub const S_CPOS_RUN1: usize = 408;
pub const S_CPOS_RUN2: usize = 409;
pub const S_CPOS_RUN3: usize = 410;
pub const S_CPOS_RUN4: usize = 411;
pub const S_CPOS_RUN5: usize = 412;
pub const S_CPOS_RUN6: usize = 413;
pub const S_CPOS_RUN7: usize = 414;
pub const S_CPOS_RUN8: usize = 415;
pub const S_CPOS_ATK1: usize = 416;
pub const S_CPOS_ATK2: usize = 417;
pub const S_CPOS_ATK3: usize = 418;
pub const S_CPOS_ATK4: usize = 419;
pub const S_CPOS_PAIN: usize = 420;
pub const S_CPOS_PAIN2: usize = 421;
pub const S_CPOS_DIE1: usize = 422;
pub const S_CPOS_DIE2: usize = 423;
pub const S_CPOS_DIE3: usize = 424;
pub const S_CPOS_DIE4: usize = 425;
pub const S_CPOS_DIE5: usize = 426;
pub const S_CPOS_DIE6: usize = 427;
pub const S_CPOS_DIE7: usize = 428;
pub const S_CPOS_XDIE1: usize = 429;
pub const S_CPOS_XDIE2: usize = 430;
pub const S_CPOS_XDIE3: usize = 431;
pub const S_CPOS_XDIE4: usize = 432;
pub const S_CPOS_XDIE5: usize = 433;
pub const S_CPOS_XDIE6: usize = 434;
pub const S_CPOS_RAISE1: usize = 435;
pub const S_CPOS_RAISE2: usize = 436;
pub const S_CPOS_RAISE3: usize = 437;
pub const S_CPOS_RAISE4: usize = 438;
pub const S_CPOS_RAISE5: usize = 439;
pub const S_CPOS_RAISE6: usize = 440;
pub const S_CPOS_RAISE7: usize = 441;
pub const S_TROO_STND: usize = 442;
pub const S_TROO_STND2: usize = 443;
pub const S_TROO_RUN1: usize = 444;
pub const S_TROO_RUN2: usize = 445;
pub const S_TROO_RUN3: usize = 446;
pub const S_TROO_RUN4: usize = 447;
pub const S_TROO_RUN5: usize = 448;
pub const S_TROO_RUN6: usize = 449;
pub const S_TROO_RUN7: usize = 450;
pub const S_TROO_RUN8: usize = 451;
pub const S_TROO_ATK1: usize = 452;
pub const S_TROO_ATK2: usize = 453;
pub const S_TROO_ATK3: usize = 454;
pub const S_TROO_PAIN: usize = 455;
pub const S_TROO_PAIN2: usize = 456;
pub const S_TROO_DIE1: usize = 457;
pub const S_TROO_DIE2: usize = 458;
pub const S_TROO_DIE3: usize = 459;
pub const S_TROO_DIE4: usize = 460;
pub const S_TROO_DIE5: usize = 461;
pub const S_TROO_XDIE1: usize = 462;
pub const S_TROO_XDIE2: usize = 463;
pub const S_TROO_XDIE3: usize = 464;
pub const S_TROO_XDIE4: usize = 465;
pub const S_TROO_XDIE5: usize = 466;
pub const S_TROO_XDIE6: usize = 467;
pub const S_TROO_XDIE7: usize = 468;
pub const S_TROO_XDIE8: usize = 469;
pub const S_TROO_RAISE1: usize = 470;
pub const S_TROO_RAISE2: usize = 471;
pub const S_TROO_RAISE3: usize = 472;
pub const S_TROO_RAISE4: usize = 473;
pub const S_TROO_RAISE5: usize = 474;
pub const S_SARG_STND: usize = 475;
pub const S_SARG_STND2: usize = 476;
pub const S_SARG_RUN1: usize = 477;
pub const S_SARG_RUN2: usize = 478;
pub const S_SARG_RUN3: usize = 479;
pub const S_SARG_RUN4: usize = 480;
pub const S_SARG_RUN5: usize = 481;
pub const S_SARG_RUN6: usize = 482;
pub const S_SARG_RUN7: usize = 483;
pub const S_SARG_RUN8: usize = 484;
pub const S_SARG_ATK1: usize = 485;
pub const S_SARG_ATK2: usize = 486;
pub const S_SARG_ATK3: usize = 487;
pub const S_SARG_PAIN: usize = 488;
pub const S_SARG_PAIN2: usize = 489;
pub const S_SARG_DIE1: usize = 490;
pub const S_SARG_DIE2: usize = 491;
pub const S_SARG_DIE3: usize = 492;
pub const S_SARG_DIE4: usize = 493;
pub const S_SARG_DIE5: usize = 494;
pub const S_SARG_DIE6: usize = 495;
pub const S_SARG_RAISE1: usize = 496;
pub const S_SARG_RAISE2: usize = 497;
pub const S_SARG_RAISE3: usize = 498;
pub const S_SARG_RAISE4: usize = 499;
pub const S_SARG_RAISE5: usize = 500;
pub const S_SARG_RAISE6: usize = 501;
pub const S_HEAD_STND: usize = 502;
pub const S_HEAD_RUN1: usize = 503;
pub const S_HEAD_ATK1: usize = 504;
pub const S_HEAD_ATK2: usize = 505;
pub const S_HEAD_ATK3: usize = 506;
pub const S_HEAD_PAIN: usize = 507;
pub const S_HEAD_PAIN2: usize = 508;
pub const S_HEAD_PAIN3: usize = 509;
pub const S_HEAD_DIE1: usize = 510;
pub const S_HEAD_DIE2: usize = 511;
pub const S_HEAD_DIE3: usize = 512;
pub const S_HEAD_DIE4: usize = 513;
pub const S_HEAD_DIE5: usize = 514;
pub const S_HEAD_DIE6: usize = 515;
pub const S_HEAD_RAISE1: usize = 516;
pub const S_HEAD_RAISE2: usize = 517;
pub const S_HEAD_RAISE3: usize = 518;
pub const S_HEAD_RAISE4: usize = 519;
pub const S_HEAD_RAISE5: usize = 520;
pub const S_HEAD_RAISE6: usize = 521;
pub const S_BRBALL1: usize = 522;
pub const S_BRBALL2: usize = 523;
pub const S_BRBALLX1: usize = 524;
pub const S_BRBALLX2: usize = 525;
pub const S_BRBALLX3: usize = 526;
pub const S_BOSS_STND: usize = 527;
pub const S_BOSS_STND2: usize = 528;
pub const S_BOSS_RUN1: usize = 529;
pub const S_BOSS_RUN2: usize = 530;
pub const S_BOSS_RUN3: usize = 531;
pub const S_BOSS_RUN4: usize = 532;
pub const S_BOSS_RUN5: usize = 533;
pub const S_BOSS_RUN6: usize = 534;
pub const S_BOSS_RUN7: usize = 535;
pub const S_BOSS_RUN8: usize = 536;
pub const S_BOSS_ATK1: usize = 537;
pub const S_BOSS_ATK2: usize = 538;
pub const S_BOSS_ATK3: usize = 539;
pub const S_BOSS_PAIN: usize = 540;
pub const S_BOSS_PAIN2: usize = 541;
pub const S_BOSS_DIE1: usize = 542;
pub const S_BOSS_DIE2: usize = 543;
pub const S_BOSS_DIE3: usize = 544;
pub const S_BOSS_DIE4: usize = 545;
pub const S_BOSS_DIE5: usize = 546;
pub const S_BOSS_DIE6: usize = 547;
pub const S_BOSS_DIE7: usize = 548;
pub const S_BOSS_RAISE1: usize = 549;
pub const S_BOSS_RAISE2: usize = 550;
pub const S_BOSS_RAISE3: usize = 551;
pub const S_BOSS_RAISE4: usize = 552;
pub const S_BOSS_RAISE5: usize = 553;
pub const S_BOSS_RAISE6: usize = 554;
pub const S_BOSS_RAISE7: usize = 555;
pub const S_BOS2_STND: usize = 556;
pub const S_BOS2_STND2: usize = 557;
pub const S_BOS2_RUN1: usize = 558;
pub const S_BOS2_RUN2: usize = 559;
pub const S_BOS2_RUN3: usize = 560;
pub const S_BOS2_RUN4: usize = 561;
pub const S_BOS2_RUN5: usize = 562;
pub const S_BOS2_RUN6: usize = 563;
pub const S_BOS2_RUN7: usize = 564;
pub const S_BOS2_RUN8: usize = 565;
pub const S_BOS2_ATK1: usize = 566;
pub const S_BOS2_ATK2: usize = 567;
pub const S_BOS2_ATK3: usize = 568;
pub const S_BOS2_PAIN: usize = 569;
pub const S_BOS2_PAIN2: usize = 570;
pub const S_BOS2_DIE1: usize = 571;
pub const S_BOS2_DIE2: usize = 572;
pub const S_BOS2_DIE3: usize = 573;
pub const S_BOS2_DIE4: usize = 574;
pub const S_BOS2_DIE5: usize = 575;
pub const S_BOS2_DIE6: usize = 576;
pub const S_BOS2_DIE7: usize = 577;
pub const S_BOS2_RAISE1: usize = 578;
pub const S_BOS2_RAISE2: usize = 579;
pub const S_BOS2_RAISE3: usize = 580;
pub const S_BOS2_RAISE4: usize = 581;
pub const S_BOS2_RAISE5: usize = 582;
pub const S_BOS2_RAISE6: usize = 583;
pub const S_BOS2_RAISE7: usize = 584;
pub const S_SKULL_STND: usize = 585;
pub const S_SKULL_STND2: usize = 586;
pub const S_SKULL_RUN1: usize = 587;
pub const S_SKULL_RUN2: usize = 588;
pub const S_SKULL_ATK1: usize = 589;
pub const S_SKULL_ATK2: usize = 590;
pub const S_SKULL_ATK3: usize = 591;
pub const S_SKULL_ATK4: usize = 592;
pub const S_SKULL_PAIN: usize = 593;
pub const S_SKULL_PAIN2: usize = 594;
pub const S_SKULL_DIE1: usize = 595;
pub const S_SKULL_DIE2: usize = 596;
pub const S_SKULL_DIE3: usize = 597;
pub const S_SKULL_DIE4: usize = 598;
pub const S_SKULL_DIE5: usize = 599;
pub const S_SKULL_DIE6: usize = 600;
pub const S_SPID_STND: usize = 601;
pub const S_SPID_STND2: usize = 602;
pub const S_SPID_RUN1: usize = 603;
pub const S_SPID_RUN2: usize = 604;
pub const S_SPID_RUN3: usize = 605;
pub const S_SPID_RUN4: usize = 606;
pub const S_SPID_RUN5: usize = 607;
pub const S_SPID_RUN6: usize = 608;
pub const S_SPID_RUN7: usize = 609;
pub const S_SPID_RUN8: usize = 610;
pub const S_SPID_RUN9: usize = 611;
pub const S_SPID_RUN10: usize = 612;
pub const S_SPID_RUN11: usize = 613;
pub const S_SPID_RUN12: usize = 614;
pub const S_SPID_ATK1: usize = 615;
pub const S_SPID_ATK2: usize = 616;
pub const S_SPID_ATK3: usize = 617;
pub const S_SPID_ATK4: usize = 618;
pub const S_SPID_PAIN: usize = 619;
pub const S_SPID_PAIN2: usize = 620;
pub const S_SPID_DIE1: usize = 621;
pub const S_SPID_DIE2: usize = 622;
pub const S_SPID_DIE3: usize = 623;
pub const S_SPID_DIE4: usize = 624;
pub const S_SPID_DIE5: usize = 625;
pub const S_SPID_DIE6: usize = 626;
pub const S_SPID_DIE7: usize = 627;
pub const S_SPID_DIE8: usize = 628;
pub const S_SPID_DIE9: usize = 629;
pub const S_SPID_DIE10: usize = 630;
pub const S_SPID_DIE11: usize = 631;
pub const S_BSPI_STND: usize = 632;
pub const S_BSPI_STND2: usize = 633;
pub const S_BSPI_SIGHT: usize = 634;
pub const S_BSPI_RUN1: usize = 635;
pub const S_BSPI_RUN2: usize = 636;
pub const S_BSPI_RUN3: usize = 637;
pub const S_BSPI_RUN4: usize = 638;
pub const S_BSPI_RUN5: usize = 639;
pub const S_BSPI_RUN6: usize = 640;
pub const S_BSPI_RUN7: usize = 641;
pub const S_BSPI_RUN8: usize = 642;
pub const S_BSPI_RUN9: usize = 643;
pub const S_BSPI_RUN10: usize = 644;
pub const S_BSPI_RUN11: usize = 645;
pub const S_BSPI_RUN12: usize = 646;
pub const S_BSPI_ATK1: usize = 647;
pub const S_BSPI_ATK2: usize = 648;
pub const S_BSPI_ATK3: usize = 649;
pub const S_BSPI_ATK4: usize = 650;
pub const S_BSPI_PAIN: usize = 651;
pub const S_BSPI_PAIN2: usize = 652;
pub const S_BSPI_DIE1: usize = 653;
pub const S_BSPI_DIE2: usize = 654;
pub const S_BSPI_DIE3: usize = 655;
pub const S_BSPI_DIE4: usize = 656;
pub const S_BSPI_DIE5: usize = 657;
pub const S_BSPI_DIE6: usize = 658;
pub const S_BSPI_DIE7: usize = 659;
pub const S_BSPI_RAISE1: usize = 660;
pub const S_BSPI_RAISE2: usize = 661;
pub const S_BSPI_RAISE3: usize = 662;
pub const S_BSPI_RAISE4: usize = 663;
pub const S_BSPI_RAISE5: usize = 664;
pub const S_BSPI_RAISE6: usize = 665;
pub const S_BSPI_RAISE7: usize = 666;
pub const S_ARACH_PLAZ: usize = 667;
pub const S_ARACH_PLAZ2: usize = 668;
pub const S_ARACH_PLEX: usize = 669;
pub const S_ARACH_PLEX2: usize = 670;
pub const S_ARACH_PLEX3: usize = 671;
pub const S_ARACH_PLEX4: usize = 672;
pub const S_ARACH_PLEX5: usize = 673;
pub const S_CYBER_STND: usize = 674;
pub const S_CYBER_STND2: usize = 675;
pub const S_CYBER_RUN1: usize = 676;
pub const S_CYBER_RUN2: usize = 677;
pub const S_CYBER_RUN3: usize = 678;
pub const S_CYBER_RUN4: usize = 679;
pub const S_CYBER_RUN5: usize = 680;
pub const S_CYBER_RUN6: usize = 681;
pub const S_CYBER_RUN7: usize = 682;
pub const S_CYBER_RUN8: usize = 683;
pub const S_CYBER_ATK1: usize = 684;
pub const S_CYBER_ATK2: usize = 685;
pub const S_CYBER_ATK3: usize = 686;
pub const S_CYBER_ATK4: usize = 687;
pub const S_CYBER_ATK5: usize = 688;
pub const S_CYBER_ATK6: usize = 689;
pub const S_CYBER_PAIN: usize = 690;
pub const S_CYBER_DIE1: usize = 691;
pub const S_CYBER_DIE2: usize = 692;
pub const S_CYBER_DIE3: usize = 693;
pub const S_CYBER_DIE4: usize = 694;
pub const S_CYBER_DIE5: usize = 695;
pub const S_CYBER_DIE6: usize = 696;
pub const S_CYBER_DIE7: usize = 697;
pub const S_CYBER_DIE8: usize = 698;
pub const S_CYBER_DIE9: usize = 699;
pub const S_CYBER_DIE10: usize = 700;
pub const S_PAIN_STND: usize = 701;
pub const S_PAIN_RUN1: usize = 702;
pub const S_PAIN_RUN2: usize = 703;
pub const S_PAIN_RUN3: usize = 704;
pub const S_PAIN_RUN4: usize = 705;
pub const S_PAIN_RUN5: usize = 706;
pub const S_PAIN_RUN6: usize = 707;
pub const S_PAIN_ATK1: usize = 708;
pub const S_PAIN_ATK2: usize = 709;
pub const S_PAIN_ATK3: usize = 710;
pub const S_PAIN_ATK4: usize = 711;
pub const S_PAIN_PAIN: usize = 712;
pub const S_PAIN_PAIN2: usize = 713;
pub const S_PAIN_DIE1: usize = 714;
pub const S_PAIN_DIE2: usize = 715;
pub const S_PAIN_DIE3: usize = 716;
pub const S_PAIN_DIE4: usize = 717;
pub const S_PAIN_DIE5: usize = 718;
pub const S_PAIN_DIE6: usize = 719;
pub const S_PAIN_RAISE1: usize = 720;
pub const S_PAIN_RAISE2: usize = 721;
pub const S_PAIN_RAISE3: usize = 722;
pub const S_PAIN_RAISE4: usize = 723;
pub const S_PAIN_RAISE5: usize = 724;
pub const S_PAIN_RAISE6: usize = 725;
pub const S_SSWV_STND: usize = 726;
pub const S_SSWV_STND2: usize = 727;
pub const S_SSWV_RUN1: usize = 728;
pub const S_SSWV_RUN2: usize = 729;
pub const S_SSWV_RUN3: usize = 730;
pub const S_SSWV_RUN4: usize = 731;
pub const S_SSWV_RUN5: usize = 732;
pub const S_SSWV_RUN6: usize = 733;
pub const S_SSWV_RUN7: usize = 734;
pub const S_SSWV_RUN8: usize = 735;
pub const S_SSWV_ATK1: usize = 736;
pub const S_SSWV_ATK2: usize = 737;
pub const S_SSWV_ATK3: usize = 738;
pub const S_SSWV_ATK4: usize = 739;
pub const S_SSWV_ATK5: usize = 740;
pub const S_SSWV_ATK6: usize = 741;
pub const S_SSWV_PAIN: usize = 742;
pub const S_SSWV_PAIN2: usize = 743;
pub const S_SSWV_DIE1: usize = 744;
pub const S_SSWV_DIE2: usize = 745;
pub const S_SSWV_DIE3: usize = 746;
pub const S_SSWV_DIE4: usize = 747;
pub const S_SSWV_DIE5: usize = 748;
pub const S_SSWV_XDIE1: usize = 749;
pub const S_SSWV_XDIE2: usize = 750;
pub const S_SSWV_XDIE3: usize = 751;
pub const S_SSWV_XDIE4: usize = 752;
pub const S_SSWV_XDIE5: usize = 753;
pub const S_SSWV_XDIE6: usize = 754;
pub const S_SSWV_XDIE7: usize = 755;
pub const S_SSWV_XDIE8: usize = 756;
pub const S_SSWV_XDIE9: usize = 757;
pub const S_SSWV_RAISE1: usize = 758;
pub const S_SSWV_RAISE2: usize = 759;
pub const S_SSWV_RAISE3: usize = 760;
pub const S_SSWV_RAISE4: usize = 761;
pub const S_SSWV_RAISE5: usize = 762;
pub const S_KEENSTND: usize = 763;
pub const S_COMMKEEN: usize = 764;
pub const S_COMMKEEN2: usize = 765;
pub const S_COMMKEEN3: usize = 766;
pub const S_COMMKEEN4: usize = 767;
pub const S_COMMKEEN5: usize = 768;
pub const S_COMMKEEN6: usize = 769;
pub const S_COMMKEEN7: usize = 770;
pub const S_COMMKEEN8: usize = 771;
pub const S_COMMKEEN9: usize = 772;
pub const S_COMMKEEN10: usize = 773;
pub const S_COMMKEEN11: usize = 774;
pub const S_COMMKEEN12: usize = 775;
pub const S_KEENPAIN: usize = 776;
pub const S_KEENPAIN2: usize = 777;
pub const S_BRAIN: usize = 778;
pub const S_BRAIN_PAIN: usize = 779;
pub const S_BRAIN_DIE1: usize = 780;
pub const S_BRAIN_DIE2: usize = 781;
pub const S_BRAIN_DIE3: usize = 782;
pub const S_BRAIN_DIE4: usize = 783;
pub const S_BRAINEYE: usize = 784;
pub const S_BRAINEYESEE: usize = 785;
pub const S_BRAINEYE1: usize = 786;
pub const S_SPAWN1: usize = 787;
pub const S_SPAWN2: usize = 788;
pub const S_SPAWN3: usize = 789;
pub const S_SPAWN4: usize = 790;
pub const S_SPAWNFIRE1: usize = 791;
pub const S_SPAWNFIRE2: usize = 792;
pub const S_SPAWNFIRE3: usize = 793;
pub const S_SPAWNFIRE4: usize = 794;
pub const S_SPAWNFIRE5: usize = 795;
pub const S_SPAWNFIRE6: usize = 796;
pub const S_SPAWNFIRE7: usize = 797;
pub const S_SPAWNFIRE8: usize = 798;
pub const S_BRAINEXPLODE1: usize = 799;
pub const S_BRAINEXPLODE2: usize = 800;
pub const S_BRAINEXPLODE3: usize = 801;
pub const S_ARM1: usize = 802;
pub const S_ARM1A: usize = 803;
pub const S_ARM2: usize = 804;
pub const S_ARM2A: usize = 805;
pub const S_BAR1: usize = 806;
pub const S_BAR2: usize = 807;
pub const S_BEXP: usize = 808;
pub const S_BEXP2: usize = 809;
pub const S_BEXP3: usize = 810;
pub const S_BEXP4: usize = 811;
pub const S_BEXP5: usize = 812;
pub const S_BBAR1: usize = 813;
pub const S_BBAR2: usize = 814;
pub const S_BBAR3: usize = 815;
pub const S_BON1: usize = 816;
pub const S_BON1A: usize = 817;
pub const S_BON1B: usize = 818;
pub const S_BON1C: usize = 819;
pub const S_BON1D: usize = 820;
pub const S_BON1E: usize = 821;
pub const S_BON2: usize = 822;
pub const S_BON2A: usize = 823;
pub const S_BON2B: usize = 824;
pub const S_BON2C: usize = 825;
pub const S_BON2D: usize = 826;
pub const S_BON2E: usize = 827;
pub const S_BKEY: usize = 828;
pub const S_BKEY2: usize = 829;
pub const S_RKEY: usize = 830;
pub const S_RKEY2: usize = 831;
pub const S_YKEY: usize = 832;
pub const S_YKEY2: usize = 833;
pub const S_BSKULL: usize = 834;
pub const S_BSKULL2: usize = 835;
pub const S_RSKULL: usize = 836;
pub const S_RSKULL2: usize = 837;
pub const S_YSKULL: usize = 838;
pub const S_YSKULL2: usize = 839;
pub const S_STIM: usize = 840;
pub const S_MEDI: usize = 841;
pub const S_SOUL: usize = 842;
pub const S_SOUL2: usize = 843;
pub const S_SOUL3: usize = 844;
pub const S_SOUL4: usize = 845;
pub const S_SOUL5: usize = 846;
pub const S_SOUL6: usize = 847;
pub const S_PINV: usize = 848;
pub const S_PINV2: usize = 849;
pub const S_PINV3: usize = 850;
pub const S_PINV4: usize = 851;
pub const S_PSTR: usize = 852;
pub const S_PINS: usize = 853;
pub const S_PINS2: usize = 854;
pub const S_PINS3: usize = 855;
pub const S_PINS4: usize = 856;
pub const S_MEGA: usize = 857;
pub const S_MEGA2: usize = 858;
pub const S_MEGA3: usize = 859;
pub const S_MEGA4: usize = 860;
pub const S_SUIT: usize = 861;
pub const S_PMAP: usize = 862;
pub const S_PMAP2: usize = 863;
pub const S_PMAP3: usize = 864;
pub const S_PMAP4: usize = 865;
pub const S_PMAP5: usize = 866;
pub const S_PMAP6: usize = 867;
pub const S_PVIS: usize = 868;
pub const S_PVIS2: usize = 869;
pub const S_CLIP: usize = 870;
pub const S_AMMO: usize = 871;
pub const S_ROCK: usize = 872;
pub const S_BROK: usize = 873;
pub const S_CELL: usize = 874;
pub const S_CELP: usize = 875;
pub const S_SHEL: usize = 876;
pub const S_SBOX: usize = 877;
pub const S_BPAK: usize = 878;
pub const S_BFUG: usize = 879;
pub const S_MGUN: usize = 880;
pub const S_CSAW: usize = 881;
pub const S_LAUN: usize = 882;
pub const S_PLAS: usize = 883;
pub const S_SHOT: usize = 884;
pub const S_SHOT2: usize = 885;
pub const S_COLU: usize = 886;
pub const S_STALAG: usize = 887;
pub const S_BLOODYTWITCH: usize = 888;
pub const S_BLOODYTWITCH2: usize = 889;
pub const S_BLOODYTWITCH3: usize = 890;
pub const S_BLOODYTWITCH4: usize = 891;
pub const S_DEADTORSO: usize = 892;
pub const S_DEADBOTTOM: usize = 893;
pub const S_HEADSONSTICK: usize = 894;
pub const S_GIBS: usize = 895;
pub const S_HEADONASTICK: usize = 896;
pub const S_HEADCANDLES: usize = 897;
pub const S_HEADCANDLES2: usize = 898;
pub const S_DEADSTICK: usize = 899;
pub const S_LIVESTICK: usize = 900;
pub const S_LIVESTICK2: usize = 901;
pub const S_MEAT2: usize = 902;
pub const S_MEAT3: usize = 903;
pub const S_MEAT4: usize = 904;
pub const S_MEAT5: usize = 905;
pub const S_STALAGTITE: usize = 906;
pub const S_TALLGRNCOL: usize = 907;
pub const S_SHRTGRNCOL: usize = 908;
pub const S_TALLREDCOL: usize = 909;
pub const S_SHRTREDCOL: usize = 910;
pub const S_CANDLESTIK: usize = 911;
pub const S_CANDELABRA: usize = 912;
pub const S_SKULLCOL: usize = 913;
pub const S_TORCHTREE: usize = 914;
pub const S_BIGTREE: usize = 915;
pub const S_TECHPILLAR: usize = 916;
pub const S_EVILEYE: usize = 917;
pub const S_EVILEYE2: usize = 918;
pub const S_EVILEYE3: usize = 919;
pub const S_EVILEYE4: usize = 920;
pub const S_FLOATSKULL: usize = 921;
pub const S_FLOATSKULL2: usize = 922;
pub const S_FLOATSKULL3: usize = 923;
pub const S_HEARTCOL: usize = 924;
pub const S_HEARTCOL2: usize = 925;
pub const S_BLUETORCH: usize = 926;
pub const S_BLUETORCH2: usize = 927;
pub const S_BLUETORCH3: usize = 928;
pub const S_BLUETORCH4: usize = 929;
pub const S_GREENTORCH: usize = 930;
pub const S_GREENTORCH2: usize = 931;
pub const S_GREENTORCH3: usize = 932;
pub const S_GREENTORCH4: usize = 933;
pub const S_REDTORCH: usize = 934;
pub const S_REDTORCH2: usize = 935;
pub const S_REDTORCH3: usize = 936;
pub const S_REDTORCH4: usize = 937;
pub const S_BTORCHSHRT: usize = 938;
pub const S_BTORCHSHRT2: usize = 939;
pub const S_BTORCHSHRT3: usize = 940;
pub const S_BTORCHSHRT4: usize = 941;
pub const S_GTORCHSHRT: usize = 942;
pub const S_GTORCHSHRT2: usize = 943;
pub const S_GTORCHSHRT3: usize = 944;
pub const S_GTORCHSHRT4: usize = 945;
pub const S_RTORCHSHRT: usize = 946;
pub const S_RTORCHSHRT2: usize = 947;
pub const S_RTORCHSHRT3: usize = 948;
pub const S_RTORCHSHRT4: usize = 949;
pub const S_HANGNOGUTS: usize = 950;
pub const S_HANGBNOBRAIN: usize = 951;
pub const S_HANGTLOOKDN: usize = 952;
pub const S_HANGTSKULL: usize = 953;
pub const S_HANGTLOOKUP: usize = 954;
pub const S_HANGTNOBRAIN: usize = 955;
pub const S_COLONGIBS: usize = 956;
pub const S_SMALLPOOL: usize = 957;
pub const S_BRAINSTEM: usize = 958;
pub const S_TECHLAMP: usize = 959;
pub const S_TECHLAMP2: usize = 960;
pub const S_TECHLAMP3: usize = 961;
pub const S_TECHLAMP4: usize = 962;
pub const S_TECH2LAMP: usize = 963;
pub const S_TECH2LAMP2: usize = 964;
pub const S_TECH2LAMP3: usize = 965;
pub const S_TECH2LAMP4: usize = 966;
pub const NUMSTATES: usize = 967;
pub const MT_PLAYER: usize = 0;
pub const MT_POSSESSED: usize = 1;
pub const MT_SHOTGUY: usize = 2;
pub const MT_VILE: usize = 3;
pub const MT_FIRE: usize = 4;
pub const MT_UNDEAD: usize = 5;
pub const MT_TRACER: usize = 6;
pub const MT_SMOKE: usize = 7;
pub const MT_FATSO: usize = 8;
pub const MT_FATSHOT: usize = 9;
pub const MT_CHAINGUY: usize = 10;
pub const MT_TROOP: usize = 11;
pub const MT_SERGEANT: usize = 12;
pub const MT_SHADOWS: usize = 13;
pub const MT_HEAD: usize = 14;
pub const MT_BRUISER: usize = 15;
pub const MT_BRUISERSHOT: usize = 16;
pub const MT_KNIGHT: usize = 17;
pub const MT_SKULL: usize = 18;
pub const MT_SPIDER: usize = 19;
pub const MT_BABY: usize = 20;
pub const MT_CYBORG: usize = 21;
pub const MT_PAIN: usize = 22;
pub const MT_WOLFSS: usize = 23;
pub const MT_KEEN: usize = 24;
pub const MT_BOSSBRAIN: usize = 25;
pub const MT_BOSSSPIT: usize = 26;
pub const MT_BOSSTARGET: usize = 27;
pub const MT_SPAWNSHOT: usize = 28;
pub const MT_SPAWNFIRE: usize = 29;
pub const MT_BARREL: usize = 30;
pub const MT_TROOPSHOT: usize = 31;
pub const MT_HEADSHOT: usize = 32;
pub const MT_ROCKET: usize = 33;
pub const MT_PLASMA: usize = 34;
pub const MT_BFG: usize = 35;
pub const MT_ARACHPLAZ: usize = 36;
pub const MT_PUFF: usize = 37;
pub const MT_BLOOD: usize = 38;
pub const MT_TFOG: usize = 39;
pub const MT_IFOG: usize = 40;
pub const MT_TELEPORTMAN: usize = 41;
pub const MT_EXTRABFG: usize = 42;
pub const MT_MISC0: usize = 43;
pub const MT_MISC1: usize = 44;
pub const MT_MISC2: usize = 45;
pub const MT_MISC3: usize = 46;
pub const MT_MISC4: usize = 47;
pub const MT_MISC5: usize = 48;
pub const MT_MISC6: usize = 49;
pub const MT_MISC7: usize = 50;
pub const MT_MISC8: usize = 51;
pub const MT_MISC9: usize = 52;
pub const MT_MISC10: usize = 53;
pub const MT_MISC11: usize = 54;
pub const MT_MISC12: usize = 55;
pub const MT_INV: usize = 56;
pub const MT_MISC13: usize = 57;
pub const MT_INS: usize = 58;
pub const MT_MISC14: usize = 59;
pub const MT_MISC15: usize = 60;
pub const MT_MISC16: usize = 61;
pub const MT_MEGA: usize = 62;
pub const MT_CLIP: usize = 63;
pub const MT_MISC17: usize = 64;
pub const MT_MISC18: usize = 65;
pub const MT_MISC19: usize = 66;
pub const MT_MISC20: usize = 67;
pub const MT_MISC21: usize = 68;
pub const MT_MISC22: usize = 69;
pub const MT_MISC23: usize = 70;
pub const MT_MISC24: usize = 71;
pub const MT_MISC25: usize = 72;
pub const MT_CHAINGUN: usize = 73;
pub const MT_MISC26: usize = 74;
pub const MT_MISC27: usize = 75;
pub const MT_MISC28: usize = 76;
pub const MT_SHOTGUN: usize = 77;
pub const MT_SUPERSHOTGUN: usize = 78;
pub const MT_MISC29: usize = 79;
pub const MT_MISC30: usize = 80;
pub const MT_MISC31: usize = 81;
pub const MT_MISC32: usize = 82;
pub const MT_MISC33: usize = 83;
pub const MT_MISC34: usize = 84;
pub const MT_MISC35: usize = 85;
pub const MT_MISC36: usize = 86;
pub const MT_MISC37: usize = 87;
pub const MT_MISC38: usize = 88;
pub const MT_MISC39: usize = 89;
pub const MT_MISC40: usize = 90;
pub const MT_MISC41: usize = 91;
pub const MT_MISC42: usize = 92;
pub const MT_MISC43: usize = 93;
pub const MT_MISC44: usize = 94;
pub const MT_MISC45: usize = 95;
pub const MT_MISC46: usize = 96;
pub const MT_MISC47: usize = 97;
pub const MT_MISC48: usize = 98;
pub const MT_MISC49: usize = 99;
pub const MT_MISC50: usize = 100;
pub const MT_MISC51: usize = 101;
pub const MT_MISC52: usize = 102;
pub const MT_MISC53: usize = 103;
pub const MT_MISC54: usize = 104;
pub const MT_MISC55: usize = 105;
pub const MT_MISC56: usize = 106;
pub const MT_MISC57: usize = 107;
pub const MT_MISC58: usize = 108;
pub const MT_MISC59: usize = 109;
pub const MT_MISC60: usize = 110;
pub const MT_MISC61: usize = 111;
pub const MT_MISC62: usize = 112;
pub const MT_MISC63: usize = 113;
pub const MT_MISC64: usize = 114;
pub const MT_MISC65: usize = 115;
pub const MT_MISC66: usize = 116;
pub const MT_MISC67: usize = 117;
pub const MT_MISC68: usize = 118;
pub const MT_MISC69: usize = 119;
pub const MT_MISC70: usize = 120;
pub const MT_MISC71: usize = 121;
pub const MT_MISC72: usize = 122;
pub const MT_MISC73: usize = 123;
pub const MT_MISC74: usize = 124;
pub const MT_MISC75: usize = 125;
pub const MT_MISC76: usize = 126;
pub const MT_MISC77: usize = 127;
pub const MT_MISC78: usize = 128;
pub const MT_MISC79: usize = 129;
pub const MT_MISC80: usize = 130;
pub const MT_MISC81: usize = 131;
pub const MT_MISC82: usize = 132;
pub const MT_MISC83: usize = 133;
pub const MT_MISC84: usize = 134;
pub const MT_MISC85: usize = 135;
pub const MT_MISC86: usize = 136;
pub const NUMMOBJTYPES: usize = 137;
pub const SPR_TROO: usize = 0;
pub const SPR_SHTG: usize = 1;
pub const SPR_PUNG: usize = 2;
pub const SPR_PISG: usize = 3;
pub const SPR_PISF: usize = 4;
pub const SPR_SHTF: usize = 5;
pub const SPR_SHT2: usize = 6;
pub const SPR_CHGG: usize = 7;
pub const SPR_CHGF: usize = 8;
pub const SPR_MISG: usize = 9;
pub const SPR_MISF: usize = 10;
pub const SPR_SAWG: usize = 11;
pub const SPR_PLSG: usize = 12;
pub const SPR_PLSF: usize = 13;
pub const SPR_BFGG: usize = 14;
pub const SPR_BFGF: usize = 15;
pub const SPR_BLUD: usize = 16;
pub const SPR_PUFF: usize = 17;
pub const SPR_BAL1: usize = 18;
pub const SPR_BAL2: usize = 19;
pub const SPR_PLSS: usize = 20;
pub const SPR_PLSE: usize = 21;
pub const SPR_MISL: usize = 22;
pub const SPR_BFS1: usize = 23;
pub const SPR_BFE1: usize = 24;
pub const SPR_BFE2: usize = 25;
pub const SPR_TFOG: usize = 26;
pub const SPR_IFOG: usize = 27;
pub const SPR_PLAY: usize = 28;
pub const SPR_POSS: usize = 29;
pub const SPR_SPOS: usize = 30;
pub const SPR_VILE: usize = 31;
pub const SPR_FIRE: usize = 32;
pub const SPR_FATB: usize = 33;
pub const SPR_FBXP: usize = 34;
pub const SPR_SKEL: usize = 35;
pub const SPR_MANF: usize = 36;
pub const SPR_FATT: usize = 37;
pub const SPR_CPOS: usize = 38;
pub const SPR_SARG: usize = 39;
pub const SPR_HEAD: usize = 40;
pub const SPR_BAL7: usize = 41;
pub const SPR_BOSS: usize = 42;
pub const SPR_BOS2: usize = 43;
pub const SPR_SKUL: usize = 44;
pub const SPR_SPID: usize = 45;
pub const SPR_BSPI: usize = 46;
pub const SPR_APLS: usize = 47;
pub const SPR_APBX: usize = 48;
pub const SPR_CYBR: usize = 49;
pub const SPR_PAIN: usize = 50;
pub const SPR_SSWV: usize = 51;
pub const SPR_KEEN: usize = 52;
pub const SPR_BBRN: usize = 53;
pub const SPR_BOSF: usize = 54;
pub const SPR_ARM1: usize = 55;
pub const SPR_ARM2: usize = 56;
pub const SPR_BAR1: usize = 57;
pub const SPR_BEXP: usize = 58;
pub const SPR_FCAN: usize = 59;
pub const SPR_BON1: usize = 60;
pub const SPR_BON2: usize = 61;
pub const SPR_BKEY: usize = 62;
pub const SPR_RKEY: usize = 63;
pub const SPR_YKEY: usize = 64;
pub const SPR_BSKU: usize = 65;
pub const SPR_RSKU: usize = 66;
pub const SPR_YSKU: usize = 67;
pub const SPR_STIM: usize = 68;
pub const SPR_MEDI: usize = 69;
pub const SPR_SOUL: usize = 70;
pub const SPR_PINV: usize = 71;
pub const SPR_PSTR: usize = 72;
pub const SPR_PINS: usize = 73;
pub const SPR_MEGA: usize = 74;
pub const SPR_SUIT: usize = 75;
pub const SPR_PMAP: usize = 76;
pub const SPR_PVIS: usize = 77;
pub const SPR_CLIP: usize = 78;
pub const SPR_AMMO: usize = 79;
pub const SPR_ROCK: usize = 80;
pub const SPR_BROK: usize = 81;
pub const SPR_CELL: usize = 82;
pub const SPR_CELP: usize = 83;
pub const SPR_SHEL: usize = 84;
pub const SPR_SBOX: usize = 85;
pub const SPR_BPAK: usize = 86;
pub const SPR_BFUG: usize = 87;
pub const SPR_MGUN: usize = 88;
pub const SPR_CSAW: usize = 89;
pub const SPR_LAUN: usize = 90;
pub const SPR_PLAS: usize = 91;
pub const SPR_SHOT: usize = 92;
pub const SPR_SGN2: usize = 93;
pub const SPR_COLU: usize = 94;
pub const SPR_SMT2: usize = 95;
pub const SPR_GOR1: usize = 96;
pub const SPR_POL2: usize = 97;
pub const SPR_POL5: usize = 98;
pub const SPR_POL4: usize = 99;
pub const SPR_POL3: usize = 100;
pub const SPR_POL1: usize = 101;
pub const SPR_POL6: usize = 102;
pub const SPR_GOR2: usize = 103;
pub const SPR_GOR3: usize = 104;
pub const SPR_GOR4: usize = 105;
pub const SPR_GOR5: usize = 106;
pub const SPR_SMIT: usize = 107;
pub const SPR_COL1: usize = 108;
pub const SPR_COL2: usize = 109;
pub const SPR_COL3: usize = 110;
pub const SPR_COL4: usize = 111;
pub const SPR_CAND: usize = 112;
pub const SPR_CBRA: usize = 113;
pub const SPR_COL6: usize = 114;
pub const SPR_TRE1: usize = 115;
pub const SPR_TRE2: usize = 116;
pub const SPR_ELEC: usize = 117;
pub const SPR_CEYE: usize = 118;
pub const SPR_FSKU: usize = 119;
pub const SPR_COL5: usize = 120;
pub const SPR_TBLU: usize = 121;
pub const SPR_TGRN: usize = 122;
pub const SPR_TRED: usize = 123;
pub const SPR_SMBT: usize = 124;
pub const SPR_SMGT: usize = 125;
pub const SPR_SMRT: usize = 126;
pub const SPR_HDB1: usize = 127;
pub const SPR_HDB2: usize = 128;
pub const SPR_HDB3: usize = 129;
pub const SPR_HDB4: usize = 130;
pub const SPR_HDB5: usize = 131;
pub const SPR_HDB6: usize = 132;
pub const SPR_POB1: usize = 133;
pub const SPR_POB2: usize = 134;
pub const SPR_BRS1: usize = 135;
pub const SPR_TLMP: usize = 136;
pub const SPR_TLP2: usize = 137;
pub const NUMSPRITES: usize = 138;
pub const SFX_NONE: usize = 0;
pub const SFX_PISTOL: usize = 1;
pub const SFX_SHOTGN: usize = 2;
pub const SFX_SGCOCK: usize = 3;
pub const SFX_DSHTGN: usize = 4;
pub const SFX_DBOPN: usize = 5;
pub const SFX_DBCLS: usize = 6;
pub const SFX_DBLOAD: usize = 7;
pub const SFX_PLASMA: usize = 8;
pub const SFX_BFG: usize = 9;
pub const SFX_SAWUP: usize = 10;
pub const SFX_SAWIDL: usize = 11;
pub const SFX_SAWFUL: usize = 12;
pub const SFX_SAWHIT: usize = 13;
pub const SFX_RLAUNC: usize = 14;
pub const SFX_RXPLOD: usize = 15;
pub const SFX_FIRSHT: usize = 16;
pub const SFX_FIRXPL: usize = 17;
pub const SFX_PSTART: usize = 18;
pub const SFX_PSTOP: usize = 19;
pub const SFX_DOROPN: usize = 20;
pub const SFX_DORCLS: usize = 21;
pub const SFX_STNMOV: usize = 22;
pub const SFX_SWTCHN: usize = 23;
pub const SFX_SWTCHX: usize = 24;
pub const SFX_PLPAIN: usize = 25;
pub const SFX_DMPAIN: usize = 26;
pub const SFX_POPAIN: usize = 27;
pub const SFX_VIPAIN: usize = 28;
pub const SFX_MNPAIN: usize = 29;
pub const SFX_PEPAIN: usize = 30;
pub const SFX_SLOP: usize = 31;
pub const SFX_ITEMUP: usize = 32;
pub const SFX_WPNUP: usize = 33;
pub const SFX_OOF: usize = 34;
pub const SFX_TELEPT: usize = 35;
pub const SFX_POSIT1: usize = 36;
pub const SFX_POSIT2: usize = 37;
pub const SFX_POSIT3: usize = 38;
pub const SFX_BGSIT1: usize = 39;
pub const SFX_BGSIT2: usize = 40;
pub const SFX_SGTSIT: usize = 41;
pub const SFX_CACSIT: usize = 42;
pub const SFX_BRSSIT: usize = 43;
pub const SFX_CYBSIT: usize = 44;
pub const SFX_SPISIT: usize = 45;
pub const SFX_BSPSIT: usize = 46;
pub const SFX_KNTSIT: usize = 47;
pub const SFX_VILSIT: usize = 48;
pub const SFX_MANSIT: usize = 49;
pub const SFX_PESIT: usize = 50;
pub const SFX_SKLATK: usize = 51;
pub const SFX_SGTATK: usize = 52;
pub const SFX_SKEPCH: usize = 53;
pub const SFX_VILATK: usize = 54;
pub const SFX_CLAW: usize = 55;
pub const SFX_SKESWG: usize = 56;
pub const SFX_PLDETH: usize = 57;
pub const SFX_PDIEHI: usize = 58;
pub const SFX_PODTH1: usize = 59;
pub const SFX_PODTH2: usize = 60;
pub const SFX_PODTH3: usize = 61;
pub const SFX_BGDTH1: usize = 62;
pub const SFX_BGDTH2: usize = 63;
pub const SFX_SGTDTH: usize = 64;
pub const SFX_CACDTH: usize = 65;
pub const SFX_SKLDTH: usize = 66;
pub const SFX_BRSDTH: usize = 67;
pub const SFX_CYBDTH: usize = 68;
pub const SFX_SPIDTH: usize = 69;
pub const SFX_BSPDTH: usize = 70;
pub const SFX_VILDTH: usize = 71;
pub const SFX_KNTDTH: usize = 72;
pub const SFX_PEDTH: usize = 73;
pub const SFX_SKEDTH: usize = 74;
pub const SFX_POSACT: usize = 75;
pub const SFX_BGACT: usize = 76;
pub const SFX_DMACT: usize = 77;
pub const SFX_BSPACT: usize = 78;
pub const SFX_BSPWLK: usize = 79;
pub const SFX_VILACT: usize = 80;
pub const SFX_NOWAY: usize = 81;
pub const SFX_BAREXP: usize = 82;
pub const SFX_PUNCH: usize = 83;
pub const SFX_HOOF: usize = 84;
pub const SFX_METAL: usize = 85;
pub const SFX_CHGUN: usize = 86;
pub const SFX_TINK: usize = 87;
pub const SFX_BDOPN: usize = 88;
pub const SFX_BDCLS: usize = 89;
pub const SFX_ITMBK: usize = 90;
pub const SFX_FLAME: usize = 91;
pub const SFX_FLAMST: usize = 92;
pub const SFX_GETPOW: usize = 93;
pub const SFX_BOSPIT: usize = 94;
pub const SFX_BOSCUB: usize = 95;
pub const SFX_BOSSIT: usize = 96;
pub const SFX_BOSPN: usize = 97;
pub const SFX_BOSDTH: usize = 98;
pub const SFX_MANATK: usize = 99;
pub const SFX_MANDTH: usize = 100;
pub const SFX_SSSIT: usize = 101;
pub const SFX_SSDTH: usize = 102;
pub const SFX_KEENPN: usize = 103;
pub const SFX_KEENDT: usize = 104;
pub const SFX_SKEACT: usize = 105;
pub const SFX_SKESIT: usize = 106;
pub const SFX_SKEATK: usize = 107;
pub const SFX_RADIO: usize = 108;
pub const NUMSFX: usize = 109;
pub const WP_FIST: usize = 0;
pub const WP_PISTOL: usize = 1;
pub const WP_SHOTGUN: usize = 2;
pub const WP_CHAINGUN: usize = 3;
pub const WP_MISSILE: usize = 4;
pub const WP_PLASMA: usize = 5;
pub const WP_BFG: usize = 6;
pub const WP_CHAINSAW: usize = 7;
pub const WP_SUPERSHOTGUN: usize = 8;
pub const NUMWEAPONS: usize = 9;
pub const WP_NOCHANGE: usize = 10;
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const NUMAMMO: usize = 4;
pub const AM_NOAMMO: usize = 5;

const fn st(sprite: usize, frame: i32, tics: i32, action: Action, nextstate: usize) -> State {
    State { sprite, frame, tics, action, nextstate, misc1: 0, misc2: 0 }
}

pub static STATES: [State; NUMSTATES] = [
    st(SPR_TROO, 0, -1, A::None, S_NULL), // NULL
    st(SPR_SHTG, 4, 0, A::Light0, S_NULL), // LIGHTDONE
    st(SPR_PUNG, 0, 1, A::WeaponReady, S_PUNCH), // PUNCH
    st(SPR_PUNG, 0, 1, A::Lower, S_PUNCHDOWN), // PUNCHDOWN
    st(SPR_PUNG, 0, 1, A::Raise, S_PUNCHUP), // PUNCHUP
    st(SPR_PUNG, 1, 4, A::None, S_PUNCH2), // PUNCH1
    st(SPR_PUNG, 2, 4, A::Punch, S_PUNCH3), // PUNCH2
    st(SPR_PUNG, 3, 5, A::None, S_PUNCH4), // PUNCH3
    st(SPR_PUNG, 2, 4, A::None, S_PUNCH5), // PUNCH4
    st(SPR_PUNG, 1, 5, A::ReFire, S_PUNCH), // PUNCH5
    st(SPR_PISG, 0, 1, A::WeaponReady, S_PISTOL), // PISTOL
    st(SPR_PISG, 0, 1, A::Lower, S_PISTOLDOWN), // PISTOLDOWN
    st(SPR_PISG, 0, 1, A::Raise, S_PISTOLUP), // PISTOLUP
    st(SPR_PISG, 0, 4, A::None, S_PISTOL2), // PISTOL1
    st(SPR_PISG, 1, 6, A::FirePistol, S_PISTOL3), // PISTOL2
    st(SPR_PISG, 2, 4, A::None, S_PISTOL4), // PISTOL3
    st(SPR_PISG, 1, 5, A::ReFire, S_PISTOL), // PISTOL4
    st(SPR_PISF, 32768, 7, A::Light1, S_LIGHTDONE), // PISTOLFLASH
    st(SPR_SHTG, 0, 1, A::WeaponReady, S_SGUN), // SGUN
    st(SPR_SHTG, 0, 1, A::Lower, S_SGUNDOWN), // SGUNDOWN
    st(SPR_SHTG, 0, 1, A::Raise, S_SGUNUP), // SGUNUP
    st(SPR_SHTG, 0, 3, A::None, S_SGUN2), // SGUN1
    st(SPR_SHTG, 0, 7, A::FireShotgun, S_SGUN3), // SGUN2
    st(SPR_SHTG, 1, 5, A::None, S_SGUN4), // SGUN3
    st(SPR_SHTG, 2, 5, A::None, S_SGUN5), // SGUN4
    st(SPR_SHTG, 3, 4, A::None, S_SGUN6), // SGUN5
    st(SPR_SHTG, 2, 5, A::None, S_SGUN7), // SGUN6
    st(SPR_SHTG, 1, 5, A::None, S_SGUN8), // SGUN7
    st(SPR_SHTG, 0, 3, A::None, S_SGUN9), // SGUN8
    st(SPR_SHTG, 0, 7, A::ReFire, S_SGUN), // SGUN9
    st(SPR_SHTF, 32768, 4, A::Light1, S_SGUNFLASH2), // SGUNFLASH1
    st(SPR_SHTF, 32769, 3, A::Light2, S_LIGHTDONE), // SGUNFLASH2
    st(SPR_SHT2, 0, 1, A::WeaponReady, S_DSGUN), // DSGUN
    st(SPR_SHT2, 0, 1, A::Lower, S_DSGUNDOWN), // DSGUNDOWN
    st(SPR_SHT2, 0, 1, A::Raise, S_DSGUNUP), // DSGUNUP
    st(SPR_SHT2, 0, 3, A::None, S_DSGUN2), // DSGUN1
    st(SPR_SHT2, 0, 7, A::FireShotgun2, S_DSGUN3), // DSGUN2
    st(SPR_SHT2, 1, 7, A::None, S_DSGUN4), // DSGUN3
    st(SPR_SHT2, 2, 7, A::CheckReload, S_DSGUN5), // DSGUN4
    st(SPR_SHT2, 3, 7, A::OpenShotgun2, S_DSGUN6), // DSGUN5
    st(SPR_SHT2, 4, 7, A::None, S_DSGUN7), // DSGUN6
    st(SPR_SHT2, 5, 7, A::LoadShotgun2, S_DSGUN8), // DSGUN7
    st(SPR_SHT2, 6, 6, A::None, S_DSGUN9), // DSGUN8
    st(SPR_SHT2, 7, 6, A::CloseShotgun2, S_DSGUN10), // DSGUN9
    st(SPR_SHT2, 0, 5, A::ReFire, S_DSGUN), // DSGUN10
    st(SPR_SHT2, 1, 7, A::None, S_DSNR2), // DSNR1
    st(SPR_SHT2, 0, 3, A::None, S_DSGUNDOWN), // DSNR2
    st(SPR_SHT2, 32776, 5, A::Light1, S_DSGUNFLASH2), // DSGUNFLASH1
    st(SPR_SHT2, 32777, 4, A::Light2, S_LIGHTDONE), // DSGUNFLASH2
    st(SPR_CHGG, 0, 1, A::WeaponReady, S_CHAIN), // CHAIN
    st(SPR_CHGG, 0, 1, A::Lower, S_CHAINDOWN), // CHAINDOWN
    st(SPR_CHGG, 0, 1, A::Raise, S_CHAINUP), // CHAINUP
    st(SPR_CHGG, 0, 4, A::FireCGun, S_CHAIN2), // CHAIN1
    st(SPR_CHGG, 1, 4, A::FireCGun, S_CHAIN3), // CHAIN2
    st(SPR_CHGG, 1, 0, A::ReFire, S_CHAIN), // CHAIN3
    st(SPR_CHGF, 32768, 5, A::Light1, S_LIGHTDONE), // CHAINFLASH1
    st(SPR_CHGF, 32769, 5, A::Light2, S_LIGHTDONE), // CHAINFLASH2
    st(SPR_MISG, 0, 1, A::WeaponReady, S_MISSILE), // MISSILE
    st(SPR_MISG, 0, 1, A::Lower, S_MISSILEDOWN), // MISSILEDOWN
    st(SPR_MISG, 0, 1, A::Raise, S_MISSILEUP), // MISSILEUP
    st(SPR_MISG, 1, 8, A::GunFlash, S_MISSILE2), // MISSILE1
    st(SPR_MISG, 1, 12, A::FireMissile, S_MISSILE3), // MISSILE2
    st(SPR_MISG, 1, 0, A::ReFire, S_MISSILE), // MISSILE3
    st(SPR_MISF, 32768, 3, A::Light1, S_MISSILEFLASH2), // MISSILEFLASH1
    st(SPR_MISF, 32769, 4, A::None, S_MISSILEFLASH3), // MISSILEFLASH2
    st(SPR_MISF, 32770, 4, A::Light2, S_MISSILEFLASH4), // MISSILEFLASH3
    st(SPR_MISF, 32771, 4, A::Light2, S_LIGHTDONE), // MISSILEFLASH4
    st(SPR_SAWG, 2, 4, A::WeaponReady, S_SAWB), // SAW
    st(SPR_SAWG, 3, 4, A::WeaponReady, S_SAW), // SAWB
    st(SPR_SAWG, 2, 1, A::Lower, S_SAWDOWN), // SAWDOWN
    st(SPR_SAWG, 2, 1, A::Raise, S_SAWUP), // SAWUP
    st(SPR_SAWG, 0, 4, A::Saw, S_SAW2), // SAW1
    st(SPR_SAWG, 1, 4, A::Saw, S_SAW3), // SAW2
    st(SPR_SAWG, 1, 0, A::ReFire, S_SAW), // SAW3
    st(SPR_PLSG, 0, 1, A::WeaponReady, S_PLASMA), // PLASMA
    st(SPR_PLSG, 0, 1, A::Lower, S_PLASMADOWN), // PLASMADOWN
    st(SPR_PLSG, 0, 1, A::Raise, S_PLASMAUP), // PLASMAUP
    st(SPR_PLSG, 0, 3, A::FirePlasma, S_PLASMA2), // PLASMA1
    st(SPR_PLSG, 1, 20, A::ReFire, S_PLASMA), // PLASMA2
    st(SPR_PLSF, 32768, 4, A::Light1, S_LIGHTDONE), // PLASMAFLASH1
    st(SPR_PLSF, 32769, 4, A::Light1, S_LIGHTDONE), // PLASMAFLASH2
    st(SPR_BFGG, 0, 1, A::WeaponReady, S_BFG), // BFG
    st(SPR_BFGG, 0, 1, A::Lower, S_BFGDOWN), // BFGDOWN
    st(SPR_BFGG, 0, 1, A::Raise, S_BFGUP), // BFGUP
    st(SPR_BFGG, 0, 20, A::BFGsound, S_BFG2), // BFG1
    st(SPR_BFGG, 1, 10, A::GunFlash, S_BFG3), // BFG2
    st(SPR_BFGG, 1, 10, A::FireBFG, S_BFG4), // BFG3
    st(SPR_BFGG, 1, 20, A::ReFire, S_BFG), // BFG4
    st(SPR_BFGF, 32768, 11, A::Light1, S_BFGFLASH2), // BFGFLASH1
    st(SPR_BFGF, 32769, 6, A::Light2, S_LIGHTDONE), // BFGFLASH2
    st(SPR_BLUD, 2, 8, A::None, S_BLOOD2), // BLOOD1
    st(SPR_BLUD, 1, 8, A::None, S_BLOOD3), // BLOOD2
    st(SPR_BLUD, 0, 8, A::None, S_NULL), // BLOOD3
    st(SPR_PUFF, 32768, 4, A::None, S_PUFF2), // PUFF1
    st(SPR_PUFF, 1, 4, A::None, S_PUFF3), // PUFF2
    st(SPR_PUFF, 2, 4, A::None, S_PUFF4), // PUFF3
    st(SPR_PUFF, 3, 4, A::None, S_NULL), // PUFF4
    st(SPR_BAL1, 32768, 4, A::None, S_TBALL2), // TBALL1
    st(SPR_BAL1, 32769, 4, A::None, S_TBALL1), // TBALL2
    st(SPR_BAL1, 32770, 6, A::None, S_TBALLX2), // TBALLX1
    st(SPR_BAL1, 32771, 6, A::None, S_TBALLX3), // TBALLX2
    st(SPR_BAL1, 32772, 6, A::None, S_NULL), // TBALLX3
    st(SPR_BAL2, 32768, 4, A::None, S_RBALL2), // RBALL1
    st(SPR_BAL2, 32769, 4, A::None, S_RBALL1), // RBALL2
    st(SPR_BAL2, 32770, 6, A::None, S_RBALLX2), // RBALLX1
    st(SPR_BAL2, 32771, 6, A::None, S_RBALLX3), // RBALLX2
    st(SPR_BAL2, 32772, 6, A::None, S_NULL), // RBALLX3
    st(SPR_PLSS, 32768, 6, A::None, S_PLASBALL2), // PLASBALL
    st(SPR_PLSS, 32769, 6, A::None, S_PLASBALL), // PLASBALL2
    st(SPR_PLSE, 32768, 4, A::None, S_PLASEXP2), // PLASEXP
    st(SPR_PLSE, 32769, 4, A::None, S_PLASEXP3), // PLASEXP2
    st(SPR_PLSE, 32770, 4, A::None, S_PLASEXP4), // PLASEXP3
    st(SPR_PLSE, 32771, 4, A::None, S_PLASEXP5), // PLASEXP4
    st(SPR_PLSE, 32772, 4, A::None, S_NULL), // PLASEXP5
    st(SPR_MISL, 32768, 1, A::None, S_ROCKET), // ROCKET
    st(SPR_BFS1, 32768, 4, A::None, S_BFGSHOT2), // BFGSHOT
    st(SPR_BFS1, 32769, 4, A::None, S_BFGSHOT), // BFGSHOT2
    st(SPR_BFE1, 32768, 8, A::None, S_BFGLAND2), // BFGLAND
    st(SPR_BFE1, 32769, 8, A::None, S_BFGLAND3), // BFGLAND2
    st(SPR_BFE1, 32770, 8, A::BFGSpray, S_BFGLAND4), // BFGLAND3
    st(SPR_BFE1, 32771, 8, A::None, S_BFGLAND5), // BFGLAND4
    st(SPR_BFE1, 32772, 8, A::None, S_BFGLAND6), // BFGLAND5
    st(SPR_BFE1, 32773, 8, A::None, S_NULL), // BFGLAND6
    st(SPR_BFE2, 32768, 8, A::None, S_BFGEXP2), // BFGEXP
    st(SPR_BFE2, 32769, 8, A::None, S_BFGEXP3), // BFGEXP2
    st(SPR_BFE2, 32770, 8, A::None, S_BFGEXP4), // BFGEXP3
    st(SPR_BFE2, 32771, 8, A::None, S_NULL), // BFGEXP4
    st(SPR_MISL, 32769, 8, A::Explode, S_EXPLODE2), // EXPLODE1
    st(SPR_MISL, 32770, 6, A::None, S_EXPLODE3), // EXPLODE2
    st(SPR_MISL, 32771, 4, A::None, S_NULL), // EXPLODE3
    st(SPR_TFOG, 32768, 6, A::None, S_TFOG01), // TFOG
    st(SPR_TFOG, 32769, 6, A::None, S_TFOG02), // TFOG01
    st(SPR_TFOG, 32768, 6, A::None, S_TFOG2), // TFOG02
    st(SPR_TFOG, 32769, 6, A::None, S_TFOG3), // TFOG2
    st(SPR_TFOG, 32770, 6, A::None, S_TFOG4), // TFOG3
    st(SPR_TFOG, 32771, 6, A::None, S_TFOG5), // TFOG4
    st(SPR_TFOG, 32772, 6, A::None, S_TFOG6), // TFOG5
    st(SPR_TFOG, 32773, 6, A::None, S_TFOG7), // TFOG6
    st(SPR_TFOG, 32774, 6, A::None, S_TFOG8), // TFOG7
    st(SPR_TFOG, 32775, 6, A::None, S_TFOG9), // TFOG8
    st(SPR_TFOG, 32776, 6, A::None, S_TFOG10), // TFOG9
    st(SPR_TFOG, 32777, 6, A::None, S_NULL), // TFOG10
    st(SPR_IFOG, 32768, 6, A::None, S_IFOG01), // IFOG
    st(SPR_IFOG, 32769, 6, A::None, S_IFOG02), // IFOG01
    st(SPR_IFOG, 32768, 6, A::None, S_IFOG2), // IFOG02
    st(SPR_IFOG, 32769, 6, A::None, S_IFOG3), // IFOG2
    st(SPR_IFOG, 32770, 6, A::None, S_IFOG4), // IFOG3
    st(SPR_IFOG, 32771, 6, A::None, S_IFOG5), // IFOG4
    st(SPR_IFOG, 32772, 6, A::None, S_NULL), // IFOG5
    st(SPR_PLAY, 0, -1, A::None, S_NULL), // PLAY
    st(SPR_PLAY, 0, 4, A::None, S_PLAY_RUN2), // PLAY_RUN1
    st(SPR_PLAY, 1, 4, A::None, S_PLAY_RUN3), // PLAY_RUN2
    st(SPR_PLAY, 2, 4, A::None, S_PLAY_RUN4), // PLAY_RUN3
    st(SPR_PLAY, 3, 4, A::None, S_PLAY_RUN1), // PLAY_RUN4
    st(SPR_PLAY, 4, 12, A::None, S_PLAY), // PLAY_ATK1
    st(SPR_PLAY, 32773, 6, A::None, S_PLAY_ATK1), // PLAY_ATK2
    st(SPR_PLAY, 6, 4, A::None, S_PLAY_PAIN2), // PLAY_PAIN
    st(SPR_PLAY, 6, 4, A::Pain, S_PLAY), // PLAY_PAIN2
    st(SPR_PLAY, 7, 10, A::None, S_PLAY_DIE2), // PLAY_DIE1
    st(SPR_PLAY, 8, 10, A::PlayerScream, S_PLAY_DIE3), // PLAY_DIE2
    st(SPR_PLAY, 9, 10, A::Fall, S_PLAY_DIE4), // PLAY_DIE3
    st(SPR_PLAY, 10, 10, A::None, S_PLAY_DIE5), // PLAY_DIE4
    st(SPR_PLAY, 11, 10, A::None, S_PLAY_DIE6), // PLAY_DIE5
    st(SPR_PLAY, 12, 10, A::None, S_PLAY_DIE7), // PLAY_DIE6
    st(SPR_PLAY, 13, -1, A::None, S_NULL), // PLAY_DIE7
    st(SPR_PLAY, 14, 5, A::None, S_PLAY_XDIE2), // PLAY_XDIE1
    st(SPR_PLAY, 15, 5, A::XScream, S_PLAY_XDIE3), // PLAY_XDIE2
    st(SPR_PLAY, 16, 5, A::Fall, S_PLAY_XDIE4), // PLAY_XDIE3
    st(SPR_PLAY, 17, 5, A::None, S_PLAY_XDIE5), // PLAY_XDIE4
    st(SPR_PLAY, 18, 5, A::None, S_PLAY_XDIE6), // PLAY_XDIE5
    st(SPR_PLAY, 19, 5, A::None, S_PLAY_XDIE7), // PLAY_XDIE6
    st(SPR_PLAY, 20, 5, A::None, S_PLAY_XDIE8), // PLAY_XDIE7
    st(SPR_PLAY, 21, 5, A::None, S_PLAY_XDIE9), // PLAY_XDIE8
    st(SPR_PLAY, 22, -1, A::None, S_NULL), // PLAY_XDIE9
    st(SPR_POSS, 0, 10, A::Look, S_POSS_STND2), // POSS_STND
    st(SPR_POSS, 1, 10, A::Look, S_POSS_STND), // POSS_STND2
    st(SPR_POSS, 0, 4, A::Chase, S_POSS_RUN2), // POSS_RUN1
    st(SPR_POSS, 0, 4, A::Chase, S_POSS_RUN3), // POSS_RUN2
    st(SPR_POSS, 1, 4, A::Chase, S_POSS_RUN4), // POSS_RUN3
    st(SPR_POSS, 1, 4, A::Chase, S_POSS_RUN5), // POSS_RUN4
    st(SPR_POSS, 2, 4, A::Chase, S_POSS_RUN6), // POSS_RUN5
    st(SPR_POSS, 2, 4, A::Chase, S_POSS_RUN7), // POSS_RUN6
    st(SPR_POSS, 3, 4, A::Chase, S_POSS_RUN8), // POSS_RUN7
    st(SPR_POSS, 3, 4, A::Chase, S_POSS_RUN1), // POSS_RUN8
    st(SPR_POSS, 4, 10, A::FaceTarget, S_POSS_ATK2), // POSS_ATK1
    st(SPR_POSS, 5, 8, A::PosAttack, S_POSS_ATK3), // POSS_ATK2
    st(SPR_POSS, 4, 8, A::None, S_POSS_RUN1), // POSS_ATK3
    st(SPR_POSS, 6, 3, A::None, S_POSS_PAIN2), // POSS_PAIN
    st(SPR_POSS, 6, 3, A::Pain, S_POSS_RUN1), // POSS_PAIN2
    st(SPR_POSS, 7, 5, A::None, S_POSS_DIE2), // POSS_DIE1
    st(SPR_POSS, 8, 5, A::Scream, S_POSS_DIE3), // POSS_DIE2
    st(SPR_POSS, 9, 5, A::Fall, S_POSS_DIE4), // POSS_DIE3
    st(SPR_POSS, 10, 5, A::None, S_POSS_DIE5), // POSS_DIE4
    st(SPR_POSS, 11, -1, A::None, S_NULL), // POSS_DIE5
    st(SPR_POSS, 12, 5, A::None, S_POSS_XDIE2), // POSS_XDIE1
    st(SPR_POSS, 13, 5, A::XScream, S_POSS_XDIE3), // POSS_XDIE2
    st(SPR_POSS, 14, 5, A::Fall, S_POSS_XDIE4), // POSS_XDIE3
    st(SPR_POSS, 15, 5, A::None, S_POSS_XDIE5), // POSS_XDIE4
    st(SPR_POSS, 16, 5, A::None, S_POSS_XDIE6), // POSS_XDIE5
    st(SPR_POSS, 17, 5, A::None, S_POSS_XDIE7), // POSS_XDIE6
    st(SPR_POSS, 18, 5, A::None, S_POSS_XDIE8), // POSS_XDIE7
    st(SPR_POSS, 19, 5, A::None, S_POSS_XDIE9), // POSS_XDIE8
    st(SPR_POSS, 20, -1, A::None, S_NULL), // POSS_XDIE9
    st(SPR_POSS, 10, 5, A::None, S_POSS_RAISE2), // POSS_RAISE1
    st(SPR_POSS, 9, 5, A::None, S_POSS_RAISE3), // POSS_RAISE2
    st(SPR_POSS, 8, 5, A::None, S_POSS_RAISE4), // POSS_RAISE3
    st(SPR_POSS, 7, 5, A::None, S_POSS_RUN1), // POSS_RAISE4
    st(SPR_SPOS, 0, 10, A::Look, S_SPOS_STND2), // SPOS_STND
    st(SPR_SPOS, 1, 10, A::Look, S_SPOS_STND), // SPOS_STND2
    st(SPR_SPOS, 0, 3, A::Chase, S_SPOS_RUN2), // SPOS_RUN1
    st(SPR_SPOS, 0, 3, A::Chase, S_SPOS_RUN3), // SPOS_RUN2
    st(SPR_SPOS, 1, 3, A::Chase, S_SPOS_RUN4), // SPOS_RUN3
    st(SPR_SPOS, 1, 3, A::Chase, S_SPOS_RUN5), // SPOS_RUN4
    st(SPR_SPOS, 2, 3, A::Chase, S_SPOS_RUN6), // SPOS_RUN5
    st(SPR_SPOS, 2, 3, A::Chase, S_SPOS_RUN7), // SPOS_RUN6
    st(SPR_SPOS, 3, 3, A::Chase, S_SPOS_RUN8), // SPOS_RUN7
    st(SPR_SPOS, 3, 3, A::Chase, S_SPOS_RUN1), // SPOS_RUN8
    st(SPR_SPOS, 4, 10, A::FaceTarget, S_SPOS_ATK2), // SPOS_ATK1
    st(SPR_SPOS, 32773, 10, A::SPosAttack, S_SPOS_ATK3), // SPOS_ATK2
    st(SPR_SPOS, 4, 10, A::None, S_SPOS_RUN1), // SPOS_ATK3
    st(SPR_SPOS, 6, 3, A::None, S_SPOS_PAIN2), // SPOS_PAIN
    st(SPR_SPOS, 6, 3, A::Pain, S_SPOS_RUN1), // SPOS_PAIN2
    st(SPR_SPOS, 7, 5, A::None, S_SPOS_DIE2), // SPOS_DIE1
    st(SPR_SPOS, 8, 5, A::Scream, S_SPOS_DIE3), // SPOS_DIE2
    st(SPR_SPOS, 9, 5, A::Fall, S_SPOS_DIE4), // SPOS_DIE3
    st(SPR_SPOS, 10, 5, A::None, S_SPOS_DIE5), // SPOS_DIE4
    st(SPR_SPOS, 11, -1, A::None, S_NULL), // SPOS_DIE5
    st(SPR_SPOS, 12, 5, A::None, S_SPOS_XDIE2), // SPOS_XDIE1
    st(SPR_SPOS, 13, 5, A::XScream, S_SPOS_XDIE3), // SPOS_XDIE2
    st(SPR_SPOS, 14, 5, A::Fall, S_SPOS_XDIE4), // SPOS_XDIE3
    st(SPR_SPOS, 15, 5, A::None, S_SPOS_XDIE5), // SPOS_XDIE4
    st(SPR_SPOS, 16, 5, A::None, S_SPOS_XDIE6), // SPOS_XDIE5
    st(SPR_SPOS, 17, 5, A::None, S_SPOS_XDIE7), // SPOS_XDIE6
    st(SPR_SPOS, 18, 5, A::None, S_SPOS_XDIE8), // SPOS_XDIE7
    st(SPR_SPOS, 19, 5, A::None, S_SPOS_XDIE9), // SPOS_XDIE8
    st(SPR_SPOS, 20, -1, A::None, S_NULL), // SPOS_XDIE9
    st(SPR_SPOS, 11, 5, A::None, S_SPOS_RAISE2), // SPOS_RAISE1
    st(SPR_SPOS, 10, 5, A::None, S_SPOS_RAISE3), // SPOS_RAISE2
    st(SPR_SPOS, 9, 5, A::None, S_SPOS_RAISE4), // SPOS_RAISE3
    st(SPR_SPOS, 8, 5, A::None, S_SPOS_RAISE5), // SPOS_RAISE4
    st(SPR_SPOS, 7, 5, A::None, S_SPOS_RUN1), // SPOS_RAISE5
    st(SPR_VILE, 0, 10, A::Look, S_VILE_STND2), // VILE_STND
    st(SPR_VILE, 1, 10, A::Look, S_VILE_STND), // VILE_STND2
    st(SPR_VILE, 0, 2, A::VileChase, S_VILE_RUN2), // VILE_RUN1
    st(SPR_VILE, 0, 2, A::VileChase, S_VILE_RUN3), // VILE_RUN2
    st(SPR_VILE, 1, 2, A::VileChase, S_VILE_RUN4), // VILE_RUN3
    st(SPR_VILE, 1, 2, A::VileChase, S_VILE_RUN5), // VILE_RUN4
    st(SPR_VILE, 2, 2, A::VileChase, S_VILE_RUN6), // VILE_RUN5
    st(SPR_VILE, 2, 2, A::VileChase, S_VILE_RUN7), // VILE_RUN6
    st(SPR_VILE, 3, 2, A::VileChase, S_VILE_RUN8), // VILE_RUN7
    st(SPR_VILE, 3, 2, A::VileChase, S_VILE_RUN9), // VILE_RUN8
    st(SPR_VILE, 4, 2, A::VileChase, S_VILE_RUN10), // VILE_RUN9
    st(SPR_VILE, 4, 2, A::VileChase, S_VILE_RUN11), // VILE_RUN10
    st(SPR_VILE, 5, 2, A::VileChase, S_VILE_RUN12), // VILE_RUN11
    st(SPR_VILE, 5, 2, A::VileChase, S_VILE_RUN1), // VILE_RUN12
    st(SPR_VILE, 32774, 0, A::VileStart, S_VILE_ATK2), // VILE_ATK1
    st(SPR_VILE, 32774, 10, A::FaceTarget, S_VILE_ATK3), // VILE_ATK2
    st(SPR_VILE, 32775, 8, A::VileTarget, S_VILE_ATK4), // VILE_ATK3
    st(SPR_VILE, 32776, 8, A::FaceTarget, S_VILE_ATK5), // VILE_ATK4
    st(SPR_VILE, 32777, 8, A::FaceTarget, S_VILE_ATK6), // VILE_ATK5
    st(SPR_VILE, 32778, 8, A::FaceTarget, S_VILE_ATK7), // VILE_ATK6
    st(SPR_VILE, 32779, 8, A::FaceTarget, S_VILE_ATK8), // VILE_ATK7
    st(SPR_VILE, 32780, 8, A::FaceTarget, S_VILE_ATK9), // VILE_ATK8
    st(SPR_VILE, 32781, 8, A::FaceTarget, S_VILE_ATK10), // VILE_ATK9
    st(SPR_VILE, 32782, 8, A::VileAttack, S_VILE_ATK11), // VILE_ATK10
    st(SPR_VILE, 32783, 20, A::None, S_VILE_RUN1), // VILE_ATK11
    st(SPR_VILE, 32794, 10, A::None, S_VILE_HEAL2), // VILE_HEAL1
    st(SPR_VILE, 32795, 10, A::None, S_VILE_HEAL3), // VILE_HEAL2
    st(SPR_VILE, 32796, 10, A::None, S_VILE_RUN1), // VILE_HEAL3
    st(SPR_VILE, 16, 5, A::None, S_VILE_PAIN2), // VILE_PAIN
    st(SPR_VILE, 16, 5, A::Pain, S_VILE_RUN1), // VILE_PAIN2
    st(SPR_VILE, 16, 7, A::None, S_VILE_DIE2), // VILE_DIE1
    st(SPR_VILE, 17, 7, A::Scream, S_VILE_DIE3), // VILE_DIE2
    st(SPR_VILE, 18, 7, A::Fall, S_VILE_DIE4), // VILE_DIE3
    st(SPR_VILE, 19, 7, A::None, S_VILE_DIE5), // VILE_DIE4
    st(SPR_VILE, 20, 7, A::None, S_VILE_DIE6), // VILE_DIE5
    st(SPR_VILE, 21, 7, A::None, S_VILE_DIE7), // VILE_DIE6
    st(SPR_VILE, 22, 7, A::None, S_VILE_DIE8), // VILE_DIE7
    st(SPR_VILE, 23, 5, A::None, S_VILE_DIE9), // VILE_DIE8
    st(SPR_VILE, 24, 5, A::None, S_VILE_DIE10), // VILE_DIE9
    st(SPR_VILE, 25, -1, A::None, S_NULL), // VILE_DIE10
    st(SPR_FIRE, 32768, 2, A::StartFire, S_FIRE2), // FIRE1
    st(SPR_FIRE, 32769, 2, A::Fire, S_FIRE3), // FIRE2
    st(SPR_FIRE, 32768, 2, A::Fire, S_FIRE4), // FIRE3
    st(SPR_FIRE, 32769, 2, A::Fire, S_FIRE5), // FIRE4
    st(SPR_FIRE, 32770, 2, A::FireCrackle, S_FIRE6), // FIRE5
    st(SPR_FIRE, 32769, 2, A::Fire, S_FIRE7), // FIRE6
    st(SPR_FIRE, 32770, 2, A::Fire, S_FIRE8), // FIRE7
    st(SPR_FIRE, 32769, 2, A::Fire, S_FIRE9), // FIRE8
    st(SPR_FIRE, 32770, 2, A::Fire, S_FIRE10), // FIRE9
    st(SPR_FIRE, 32771, 2, A::Fire, S_FIRE11), // FIRE10
    st(SPR_FIRE, 32770, 2, A::Fire, S_FIRE12), // FIRE11
    st(SPR_FIRE, 32771, 2, A::Fire, S_FIRE13), // FIRE12
    st(SPR_FIRE, 32770, 2, A::Fire, S_FIRE14), // FIRE13
    st(SPR_FIRE, 32771, 2, A::Fire, S_FIRE15), // FIRE14
    st(SPR_FIRE, 32772, 2, A::Fire, S_FIRE16), // FIRE15
    st(SPR_FIRE, 32771, 2, A::Fire, S_FIRE17), // FIRE16
    st(SPR_FIRE, 32772, 2, A::Fire, S_FIRE18), // FIRE17
    st(SPR_FIRE, 32771, 2, A::Fire, S_FIRE19), // FIRE18
    st(SPR_FIRE, 32772, 2, A::FireCrackle, S_FIRE20), // FIRE19
    st(SPR_FIRE, 32773, 2, A::Fire, S_FIRE21), // FIRE20
    st(SPR_FIRE, 32772, 2, A::Fire, S_FIRE22), // FIRE21
    st(SPR_FIRE, 32773, 2, A::Fire, S_FIRE23), // FIRE22
    st(SPR_FIRE, 32772, 2, A::Fire, S_FIRE24), // FIRE23
    st(SPR_FIRE, 32773, 2, A::Fire, S_FIRE25), // FIRE24
    st(SPR_FIRE, 32774, 2, A::Fire, S_FIRE26), // FIRE25
    st(SPR_FIRE, 32775, 2, A::Fire, S_FIRE27), // FIRE26
    st(SPR_FIRE, 32774, 2, A::Fire, S_FIRE28), // FIRE27
    st(SPR_FIRE, 32775, 2, A::Fire, S_FIRE29), // FIRE28
    st(SPR_FIRE, 32774, 2, A::Fire, S_FIRE30), // FIRE29
    st(SPR_FIRE, 32775, 2, A::Fire, S_NULL), // FIRE30
    st(SPR_PUFF, 1, 4, A::None, S_SMOKE2), // SMOKE1
    st(SPR_PUFF, 2, 4, A::None, S_SMOKE3), // SMOKE2
    st(SPR_PUFF, 1, 4, A::None, S_SMOKE4), // SMOKE3
    st(SPR_PUFF, 2, 4, A::None, S_SMOKE5), // SMOKE4
    st(SPR_PUFF, 3, 4, A::None, S_NULL), // SMOKE5
    st(SPR_FATB, 32768, 2, A::Tracer, S_TRACER2), // TRACER
    st(SPR_FATB, 32769, 2, A::Tracer, S_TRACER), // TRACER2
    st(SPR_FBXP, 32768, 8, A::None, S_TRACEEXP2), // TRACEEXP1
    st(SPR_FBXP, 32769, 6, A::None, S_TRACEEXP3), // TRACEEXP2
    st(SPR_FBXP, 32770, 4, A::None, S_NULL), // TRACEEXP3
    st(SPR_SKEL, 0, 10, A::Look, S_SKEL_STND2), // SKEL_STND
    st(SPR_SKEL, 1, 10, A::Look, S_SKEL_STND), // SKEL_STND2
    st(SPR_SKEL, 0, 2, A::Chase, S_SKEL_RUN2), // SKEL_RUN1
    st(SPR_SKEL, 0, 2, A::Chase, S_SKEL_RUN3), // SKEL_RUN2
    st(SPR_SKEL, 1, 2, A::Chase, S_SKEL_RUN4), // SKEL_RUN3
    st(SPR_SKEL, 1, 2, A::Chase, S_SKEL_RUN5), // SKEL_RUN4
    st(SPR_SKEL, 2, 2, A::Chase, S_SKEL_RUN6), // SKEL_RUN5
    st(SPR_SKEL, 2, 2, A::Chase, S_SKEL_RUN7), // SKEL_RUN6
    st(SPR_SKEL, 3, 2, A::Chase, S_SKEL_RUN8), // SKEL_RUN7
    st(SPR_SKEL, 3, 2, A::Chase, S_SKEL_RUN9), // SKEL_RUN8
    st(SPR_SKEL, 4, 2, A::Chase, S_SKEL_RUN10), // SKEL_RUN9
    st(SPR_SKEL, 4, 2, A::Chase, S_SKEL_RUN11), // SKEL_RUN10
    st(SPR_SKEL, 5, 2, A::Chase, S_SKEL_RUN12), // SKEL_RUN11
    st(SPR_SKEL, 5, 2, A::Chase, S_SKEL_RUN1), // SKEL_RUN12
    st(SPR_SKEL, 6, 0, A::FaceTarget, S_SKEL_FIST2), // SKEL_FIST1
    st(SPR_SKEL, 6, 6, A::SkelWhoosh, S_SKEL_FIST3), // SKEL_FIST2
    st(SPR_SKEL, 7, 6, A::FaceTarget, S_SKEL_FIST4), // SKEL_FIST3
    st(SPR_SKEL, 8, 6, A::SkelFist, S_SKEL_RUN1), // SKEL_FIST4
    st(SPR_SKEL, 32777, 0, A::FaceTarget, S_SKEL_MISS2), // SKEL_MISS1
    st(SPR_SKEL, 32777, 10, A::FaceTarget, S_SKEL_MISS3), // SKEL_MISS2
    st(SPR_SKEL, 10, 10, A::SkelMissile, S_SKEL_MISS4), // SKEL_MISS3
    st(SPR_SKEL, 10, 10, A::FaceTarget, S_SKEL_RUN1), // SKEL_MISS4
    st(SPR_SKEL, 11, 5, A::None, S_SKEL_PAIN2), // SKEL_PAIN
    st(SPR_SKEL, 11, 5, A::Pain, S_SKEL_RUN1), // SKEL_PAIN2
    st(SPR_SKEL, 11, 7, A::None, S_SKEL_DIE2), // SKEL_DIE1
    st(SPR_SKEL, 12, 7, A::None, S_SKEL_DIE3), // SKEL_DIE2
    st(SPR_SKEL, 13, 7, A::Scream, S_SKEL_DIE4), // SKEL_DIE3
    st(SPR_SKEL, 14, 7, A::Fall, S_SKEL_DIE5), // SKEL_DIE4
    st(SPR_SKEL, 15, 7, A::None, S_SKEL_DIE6), // SKEL_DIE5
    st(SPR_SKEL, 16, -1, A::None, S_NULL), // SKEL_DIE6
    st(SPR_SKEL, 16, 5, A::None, S_SKEL_RAISE2), // SKEL_RAISE1
    st(SPR_SKEL, 15, 5, A::None, S_SKEL_RAISE3), // SKEL_RAISE2
    st(SPR_SKEL, 14, 5, A::None, S_SKEL_RAISE4), // SKEL_RAISE3
    st(SPR_SKEL, 13, 5, A::None, S_SKEL_RAISE5), // SKEL_RAISE4
    st(SPR_SKEL, 12, 5, A::None, S_SKEL_RAISE6), // SKEL_RAISE5
    st(SPR_SKEL, 11, 5, A::None, S_SKEL_RUN1), // SKEL_RAISE6
    st(SPR_MANF, 32768, 4, A::None, S_FATSHOT2), // FATSHOT1
    st(SPR_MANF, 32769, 4, A::None, S_FATSHOT1), // FATSHOT2
    st(SPR_MISL, 32769, 8, A::None, S_FATSHOTX2), // FATSHOTX1
    st(SPR_MISL, 32770, 6, A::None, S_FATSHOTX3), // FATSHOTX2
    st(SPR_MISL, 32771, 4, A::None, S_NULL), // FATSHOTX3
    st(SPR_FATT, 0, 15, A::Look, S_FATT_STND2), // FATT_STND
    st(SPR_FATT, 1, 15, A::Look, S_FATT_STND), // FATT_STND2
    st(SPR_FATT, 0, 4, A::Chase, S_FATT_RUN2), // FATT_RUN1
    st(SPR_FATT, 0, 4, A::Chase, S_FATT_RUN3), // FATT_RUN2
    st(SPR_FATT, 1, 4, A::Chase, S_FATT_RUN4), // FATT_RUN3
    st(SPR_FATT, 1, 4, A::Chase, S_FATT_RUN5), // FATT_RUN4
    st(SPR_FATT, 2, 4, A::Chase, S_FATT_RUN6), // FATT_RUN5
    st(SPR_FATT, 2, 4, A::Chase, S_FATT_RUN7), // FATT_RUN6
    st(SPR_FATT, 3, 4, A::Chase, S_FATT_RUN8), // FATT_RUN7
    st(SPR_FATT, 3, 4, A::Chase, S_FATT_RUN9), // FATT_RUN8
    st(SPR_FATT, 4, 4, A::Chase, S_FATT_RUN10), // FATT_RUN9
    st(SPR_FATT, 4, 4, A::Chase, S_FATT_RUN11), // FATT_RUN10
    st(SPR_FATT, 5, 4, A::Chase, S_FATT_RUN12), // FATT_RUN11
    st(SPR_FATT, 5, 4, A::Chase, S_FATT_RUN1), // FATT_RUN12
    st(SPR_FATT, 6, 20, A::FatRaise, S_FATT_ATK2), // FATT_ATK1
    st(SPR_FATT, 32775, 10, A::FatAttack1, S_FATT_ATK3), // FATT_ATK2
    st(SPR_FATT, 8, 5, A::FaceTarget, S_FATT_ATK4), // FATT_ATK3
    st(SPR_FATT, 6, 5, A::FaceTarget, S_FATT_ATK5), // FATT_ATK4
    st(SPR_FATT, 32775, 10, A::FatAttack2, S_FATT_ATK6), // FATT_ATK5
    st(SPR_FATT, 8, 5, A::FaceTarget, S_FATT_ATK7), // FATT_ATK6
    st(SPR_FATT, 6, 5, A::FaceTarget, S_FATT_ATK8), // FATT_ATK7
    st(SPR_FATT, 32775, 10, A::FatAttack3, S_FATT_ATK9), // FATT_ATK8
    st(SPR_FATT, 8, 5, A::FaceTarget, S_FATT_ATK10), // FATT_ATK9
    st(SPR_FATT, 6, 5, A::FaceTarget, S_FATT_RUN1), // FATT_ATK10
    st(SPR_FATT, 9, 3, A::None, S_FATT_PAIN2), // FATT_PAIN
    st(SPR_FATT, 9, 3, A::Pain, S_FATT_RUN1), // FATT_PAIN2
    st(SPR_FATT, 10, 6, A::None, S_FATT_DIE2), // FATT_DIE1
    st(SPR_FATT, 11, 6, A::Scream, S_FATT_DIE3), // FATT_DIE2
    st(SPR_FATT, 12, 6, A::Fall, S_FATT_DIE4), // FATT_DIE3
    st(SPR_FATT, 13, 6, A::None, S_FATT_DIE5), // FATT_DIE4
    st(SPR_FATT, 14, 6, A::None, S_FATT_DIE6), // FATT_DIE5
    st(SPR_FATT, 15, 6, A::None, S_FATT_DIE7), // FATT_DIE6
    st(SPR_FATT, 16, 6, A::None, S_FATT_DIE8), // FATT_DIE7
    st(SPR_FATT, 17, 6, A::None, S_FATT_DIE9), // FATT_DIE8
    st(SPR_FATT, 18, 6, A::None, S_FATT_DIE10), // FATT_DIE9
    st(SPR_FATT, 19, -1, A::BossDeath, S_NULL), // FATT_DIE10
    st(SPR_FATT, 17, 5, A::None, S_FATT_RAISE2), // FATT_RAISE1
    st(SPR_FATT, 16, 5, A::None, S_FATT_RAISE3), // FATT_RAISE2
    st(SPR_FATT, 15, 5, A::None, S_FATT_RAISE4), // FATT_RAISE3
    st(SPR_FATT, 14, 5, A::None, S_FATT_RAISE5), // FATT_RAISE4
    st(SPR_FATT, 13, 5, A::None, S_FATT_RAISE6), // FATT_RAISE5
    st(SPR_FATT, 12, 5, A::None, S_FATT_RAISE7), // FATT_RAISE6
    st(SPR_FATT, 11, 5, A::None, S_FATT_RAISE8), // FATT_RAISE7
    st(SPR_FATT, 10, 5, A::None, S_FATT_RUN1), // FATT_RAISE8
    st(SPR_CPOS, 0, 10, A::Look, S_CPOS_STND2), // CPOS_STND
    st(SPR_CPOS, 1, 10, A::Look, S_CPOS_STND), // CPOS_STND2
    st(SPR_CPOS, 0, 3, A::Chase, S_CPOS_RUN2), // CPOS_RUN1
    st(SPR_CPOS, 0, 3, A::Chase, S_CPOS_RUN3), // CPOS_RUN2
    st(SPR_CPOS, 1, 3, A::Chase, S_CPOS_RUN4), // CPOS_RUN3
    st(SPR_CPOS, 1, 3, A::Chase, S_CPOS_RUN5), // CPOS_RUN4
    st(SPR_CPOS, 2, 3, A::Chase, S_CPOS_RUN6), // CPOS_RUN5
    st(SPR_CPOS, 2, 3, A::Chase, S_CPOS_RUN7), // CPOS_RUN6
    st(SPR_CPOS, 3, 3, A::Chase, S_CPOS_RUN8), // CPOS_RUN7
    st(SPR_CPOS, 3, 3, A::Chase, S_CPOS_RUN1), // CPOS_RUN8
    st(SPR_CPOS, 4, 10, A::FaceTarget, S_CPOS_ATK2), // CPOS_ATK1
    st(SPR_CPOS, 32773, 4, A::CPosAttack, S_CPOS_ATK3), // CPOS_ATK2
    st(SPR_CPOS, 32772, 4, A::CPosAttack, S_CPOS_ATK4), // CPOS_ATK3
    st(SPR_CPOS, 5, 1, A::CPosRefire, S_CPOS_ATK2), // CPOS_ATK4
    st(SPR_CPOS, 6, 3, A::None, S_CPOS_PAIN2), // CPOS_PAIN
    st(SPR_CPOS, 6, 3, A::Pain, S_CPOS_RUN1), // CPOS_PAIN2
    st(SPR_CPOS, 7, 5, A::None, S_CPOS_DIE2), // CPOS_DIE1
    st(SPR_CPOS, 8, 5, A::Scream, S_CPOS_DIE3), // CPOS_DIE2
    st(SPR_CPOS, 9, 5, A::Fall, S_CPOS_DIE4), // CPOS_DIE3
    st(SPR_CPOS, 10, 5, A::None, S_CPOS_DIE5), // CPOS_DIE4
    st(SPR_CPOS, 11, 5, A::None, S_CPOS_DIE6), // CPOS_DIE5
    st(SPR_CPOS, 12, 5, A::None, S_CPOS_DIE7), // CPOS_DIE6
    st(SPR_CPOS, 13, -1, A::None, S_NULL), // CPOS_DIE7
    st(SPR_CPOS, 14, 5, A::None, S_CPOS_XDIE2), // CPOS_XDIE1
    st(SPR_CPOS, 15, 5, A::XScream, S_CPOS_XDIE3), // CPOS_XDIE2
    st(SPR_CPOS, 16, 5, A::Fall, S_CPOS_XDIE4), // CPOS_XDIE3
    st(SPR_CPOS, 17, 5, A::None, S_CPOS_XDIE5), // CPOS_XDIE4
    st(SPR_CPOS, 18, 5, A::None, S_CPOS_XDIE6), // CPOS_XDIE5
    st(SPR_CPOS, 19, -1, A::None, S_NULL), // CPOS_XDIE6
    st(SPR_CPOS, 13, 5, A::None, S_CPOS_RAISE2), // CPOS_RAISE1
    st(SPR_CPOS, 12, 5, A::None, S_CPOS_RAISE3), // CPOS_RAISE2
    st(SPR_CPOS, 11, 5, A::None, S_CPOS_RAISE4), // CPOS_RAISE3
    st(SPR_CPOS, 10, 5, A::None, S_CPOS_RAISE5), // CPOS_RAISE4
    st(SPR_CPOS, 9, 5, A::None, S_CPOS_RAISE6), // CPOS_RAISE5
    st(SPR_CPOS, 8, 5, A::None, S_CPOS_RAISE7), // CPOS_RAISE6
    st(SPR_CPOS, 7, 5, A::None, S_CPOS_RUN1), // CPOS_RAISE7
    st(SPR_TROO, 0, 10, A::Look, S_TROO_STND2), // TROO_STND
    st(SPR_TROO, 1, 10, A::Look, S_TROO_STND), // TROO_STND2
    st(SPR_TROO, 0, 3, A::Chase, S_TROO_RUN2), // TROO_RUN1
    st(SPR_TROO, 0, 3, A::Chase, S_TROO_RUN3), // TROO_RUN2
    st(SPR_TROO, 1, 3, A::Chase, S_TROO_RUN4), // TROO_RUN3
    st(SPR_TROO, 1, 3, A::Chase, S_TROO_RUN5), // TROO_RUN4
    st(SPR_TROO, 2, 3, A::Chase, S_TROO_RUN6), // TROO_RUN5
    st(SPR_TROO, 2, 3, A::Chase, S_TROO_RUN7), // TROO_RUN6
    st(SPR_TROO, 3, 3, A::Chase, S_TROO_RUN8), // TROO_RUN7
    st(SPR_TROO, 3, 3, A::Chase, S_TROO_RUN1), // TROO_RUN8
    st(SPR_TROO, 4, 8, A::FaceTarget, S_TROO_ATK2), // TROO_ATK1
    st(SPR_TROO, 5, 8, A::FaceTarget, S_TROO_ATK3), // TROO_ATK2
    st(SPR_TROO, 6, 6, A::TroopAttack, S_TROO_RUN1), // TROO_ATK3
    st(SPR_TROO, 7, 2, A::None, S_TROO_PAIN2), // TROO_PAIN
    st(SPR_TROO, 7, 2, A::Pain, S_TROO_RUN1), // TROO_PAIN2
    st(SPR_TROO, 8, 8, A::None, S_TROO_DIE2), // TROO_DIE1
    st(SPR_TROO, 9, 8, A::Scream, S_TROO_DIE3), // TROO_DIE2
    st(SPR_TROO, 10, 6, A::None, S_TROO_DIE4), // TROO_DIE3
    st(SPR_TROO, 11, 6, A::Fall, S_TROO_DIE5), // TROO_DIE4
    st(SPR_TROO, 12, -1, A::None, S_NULL), // TROO_DIE5
    st(SPR_TROO, 13, 5, A::None, S_TROO_XDIE2), // TROO_XDIE1
    st(SPR_TROO, 14, 5, A::XScream, S_TROO_XDIE3), // TROO_XDIE2
    st(SPR_TROO, 15, 5, A::None, S_TROO_XDIE4), // TROO_XDIE3
    st(SPR_TROO, 16, 5, A::Fall, S_TROO_XDIE5), // TROO_XDIE4
    st(SPR_TROO, 17, 5, A::None, S_TROO_XDIE6), // TROO_XDIE5
    st(SPR_TROO, 18, 5, A::None, S_TROO_XDIE7), // TROO_XDIE6
    st(SPR_TROO, 19, 5, A::None, S_TROO_XDIE8), // TROO_XDIE7
    st(SPR_TROO, 20, -1, A::None, S_NULL), // TROO_XDIE8
    st(SPR_TROO, 12, 8, A::None, S_TROO_RAISE2), // TROO_RAISE1
    st(SPR_TROO, 11, 8, A::None, S_TROO_RAISE3), // TROO_RAISE2
    st(SPR_TROO, 10, 6, A::None, S_TROO_RAISE4), // TROO_RAISE3
    st(SPR_TROO, 9, 6, A::None, S_TROO_RAISE5), // TROO_RAISE4
    st(SPR_TROO, 8, 6, A::None, S_TROO_RUN1), // TROO_RAISE5
    st(SPR_SARG, 0, 10, A::Look, S_SARG_STND2), // SARG_STND
    st(SPR_SARG, 1, 10, A::Look, S_SARG_STND), // SARG_STND2
    st(SPR_SARG, 0, 2, A::Chase, S_SARG_RUN2), // SARG_RUN1
    st(SPR_SARG, 0, 2, A::Chase, S_SARG_RUN3), // SARG_RUN2
    st(SPR_SARG, 1, 2, A::Chase, S_SARG_RUN4), // SARG_RUN3
    st(SPR_SARG, 1, 2, A::Chase, S_SARG_RUN5), // SARG_RUN4
    st(SPR_SARG, 2, 2, A::Chase, S_SARG_RUN6), // SARG_RUN5
    st(SPR_SARG, 2, 2, A::Chase, S_SARG_RUN7), // SARG_RUN6
    st(SPR_SARG, 3, 2, A::Chase, S_SARG_RUN8), // SARG_RUN7
    st(SPR_SARG, 3, 2, A::Chase, S_SARG_RUN1), // SARG_RUN8
    st(SPR_SARG, 4, 8, A::FaceTarget, S_SARG_ATK2), // SARG_ATK1
    st(SPR_SARG, 5, 8, A::FaceTarget, S_SARG_ATK3), // SARG_ATK2
    st(SPR_SARG, 6, 8, A::SargAttack, S_SARG_RUN1), // SARG_ATK3
    st(SPR_SARG, 7, 2, A::None, S_SARG_PAIN2), // SARG_PAIN
    st(SPR_SARG, 7, 2, A::Pain, S_SARG_RUN1), // SARG_PAIN2
    st(SPR_SARG, 8, 8, A::None, S_SARG_DIE2), // SARG_DIE1
    st(SPR_SARG, 9, 8, A::Scream, S_SARG_DIE3), // SARG_DIE2
    st(SPR_SARG, 10, 4, A::None, S_SARG_DIE4), // SARG_DIE3
    st(SPR_SARG, 11, 4, A::Fall, S_SARG_DIE5), // SARG_DIE4
    st(SPR_SARG, 12, 4, A::None, S_SARG_DIE6), // SARG_DIE5
    st(SPR_SARG, 13, -1, A::None, S_NULL), // SARG_DIE6
    st(SPR_SARG, 13, 5, A::None, S_SARG_RAISE2), // SARG_RAISE1
    st(SPR_SARG, 12, 5, A::None, S_SARG_RAISE3), // SARG_RAISE2
    st(SPR_SARG, 11, 5, A::None, S_SARG_RAISE4), // SARG_RAISE3
    st(SPR_SARG, 10, 5, A::None, S_SARG_RAISE5), // SARG_RAISE4
    st(SPR_SARG, 9, 5, A::None, S_SARG_RAISE6), // SARG_RAISE5
    st(SPR_SARG, 8, 5, A::None, S_SARG_RUN1), // SARG_RAISE6
    st(SPR_HEAD, 0, 10, A::Look, S_HEAD_STND), // HEAD_STND
    st(SPR_HEAD, 0, 3, A::Chase, S_HEAD_RUN1), // HEAD_RUN1
    st(SPR_HEAD, 1, 5, A::FaceTarget, S_HEAD_ATK2), // HEAD_ATK1
    st(SPR_HEAD, 2, 5, A::FaceTarget, S_HEAD_ATK3), // HEAD_ATK2
    st(SPR_HEAD, 32771, 5, A::HeadAttack, S_HEAD_RUN1), // HEAD_ATK3
    st(SPR_HEAD, 4, 3, A::None, S_HEAD_PAIN2), // HEAD_PAIN
    st(SPR_HEAD, 4, 3, A::Pain, S_HEAD_PAIN3), // HEAD_PAIN2
    st(SPR_HEAD, 5, 6, A::None, S_HEAD_RUN1), // HEAD_PAIN3
    st(SPR_HEAD, 6, 8, A::None, S_HEAD_DIE2), // HEAD_DIE1
    st(SPR_HEAD, 7, 8, A::Scream, S_HEAD_DIE3), // HEAD_DIE2
    st(SPR_HEAD, 8, 8, A::None, S_HEAD_DIE4), // HEAD_DIE3
    st(SPR_HEAD, 9, 8, A::None, S_HEAD_DIE5), // HEAD_DIE4
    st(SPR_HEAD, 10, 8, A::Fall, S_HEAD_DIE6), // HEAD_DIE5
    st(SPR_HEAD, 11, -1, A::None, S_NULL), // HEAD_DIE6
    st(SPR_HEAD, 11, 8, A::None, S_HEAD_RAISE2), // HEAD_RAISE1
    st(SPR_HEAD, 10, 8, A::None, S_HEAD_RAISE3), // HEAD_RAISE2
    st(SPR_HEAD, 9, 8, A::None, S_HEAD_RAISE4), // HEAD_RAISE3
    st(SPR_HEAD, 8, 8, A::None, S_HEAD_RAISE5), // HEAD_RAISE4
    st(SPR_HEAD, 7, 8, A::None, S_HEAD_RAISE6), // HEAD_RAISE5
    st(SPR_HEAD, 6, 8, A::None, S_HEAD_RUN1), // HEAD_RAISE6
    st(SPR_BAL7, 32768, 4, A::None, S_BRBALL2), // BRBALL1
    st(SPR_BAL7, 32769, 4, A::None, S_BRBALL1), // BRBALL2
    st(SPR_BAL7, 32770, 6, A::None, S_BRBALLX2), // BRBALLX1
    st(SPR_BAL7, 32771, 6, A::None, S_BRBALLX3), // BRBALLX2
    st(SPR_BAL7, 32772, 6, A::None, S_NULL), // BRBALLX3
    st(SPR_BOSS, 0, 10, A::Look, S_BOSS_STND2), // BOSS_STND
    st(SPR_BOSS, 1, 10, A::Look, S_BOSS_STND), // BOSS_STND2
    st(SPR_BOSS, 0, 3, A::Chase, S_BOSS_RUN2), // BOSS_RUN1
    st(SPR_BOSS, 0, 3, A::Chase, S_BOSS_RUN3), // BOSS_RUN2
    st(SPR_BOSS, 1, 3, A::Chase, S_BOSS_RUN4), // BOSS_RUN3
    st(SPR_BOSS, 1, 3, A::Chase, S_BOSS_RUN5), // BOSS_RUN4
    st(SPR_BOSS, 2, 3, A::Chase, S_BOSS_RUN6), // BOSS_RUN5
    st(SPR_BOSS, 2, 3, A::Chase, S_BOSS_RUN7), // BOSS_RUN6
    st(SPR_BOSS, 3, 3, A::Chase, S_BOSS_RUN8), // BOSS_RUN7
    st(SPR_BOSS, 3, 3, A::Chase, S_BOSS_RUN1), // BOSS_RUN8
    st(SPR_BOSS, 4, 8, A::FaceTarget, S_BOSS_ATK2), // BOSS_ATK1
    st(SPR_BOSS, 5, 8, A::FaceTarget, S_BOSS_ATK3), // BOSS_ATK2
    st(SPR_BOSS, 6, 8, A::BruisAttack, S_BOSS_RUN1), // BOSS_ATK3
    st(SPR_BOSS, 7, 2, A::None, S_BOSS_PAIN2), // BOSS_PAIN
    st(SPR_BOSS, 7, 2, A::Pain, S_BOSS_RUN1), // BOSS_PAIN2
    st(SPR_BOSS, 8, 8, A::None, S_BOSS_DIE2), // BOSS_DIE1
    st(SPR_BOSS, 9, 8, A::Scream, S_BOSS_DIE3), // BOSS_DIE2
    st(SPR_BOSS, 10, 8, A::None, S_BOSS_DIE4), // BOSS_DIE3
    st(SPR_BOSS, 11, 8, A::Fall, S_BOSS_DIE5), // BOSS_DIE4
    st(SPR_BOSS, 12, 8, A::None, S_BOSS_DIE6), // BOSS_DIE5
    st(SPR_BOSS, 13, 8, A::None, S_BOSS_DIE7), // BOSS_DIE6
    st(SPR_BOSS, 14, -1, A::BossDeath, S_NULL), // BOSS_DIE7
    st(SPR_BOSS, 14, 8, A::None, S_BOSS_RAISE2), // BOSS_RAISE1
    st(SPR_BOSS, 13, 8, A::None, S_BOSS_RAISE3), // BOSS_RAISE2
    st(SPR_BOSS, 12, 8, A::None, S_BOSS_RAISE4), // BOSS_RAISE3
    st(SPR_BOSS, 11, 8, A::None, S_BOSS_RAISE5), // BOSS_RAISE4
    st(SPR_BOSS, 10, 8, A::None, S_BOSS_RAISE6), // BOSS_RAISE5
    st(SPR_BOSS, 9, 8, A::None, S_BOSS_RAISE7), // BOSS_RAISE6
    st(SPR_BOSS, 8, 8, A::None, S_BOSS_RUN1), // BOSS_RAISE7
    st(SPR_BOS2, 0, 10, A::Look, S_BOS2_STND2), // BOS2_STND
    st(SPR_BOS2, 1, 10, A::Look, S_BOS2_STND), // BOS2_STND2
    st(SPR_BOS2, 0, 3, A::Chase, S_BOS2_RUN2), // BOS2_RUN1
    st(SPR_BOS2, 0, 3, A::Chase, S_BOS2_RUN3), // BOS2_RUN2
    st(SPR_BOS2, 1, 3, A::Chase, S_BOS2_RUN4), // BOS2_RUN3
    st(SPR_BOS2, 1, 3, A::Chase, S_BOS2_RUN5), // BOS2_RUN4
    st(SPR_BOS2, 2, 3, A::Chase, S_BOS2_RUN6), // BOS2_RUN5
    st(SPR_BOS2, 2, 3, A::Chase, S_BOS2_RUN7), // BOS2_RUN6
    st(SPR_BOS2, 3, 3, A::Chase, S_BOS2_RUN8), // BOS2_RUN7
    st(SPR_BOS2, 3, 3, A::Chase, S_BOS2_RUN1), // BOS2_RUN8
    st(SPR_BOS2, 4, 8, A::FaceTarget, S_BOS2_ATK2), // BOS2_ATK1
    st(SPR_BOS2, 5, 8, A::FaceTarget, S_BOS2_ATK3), // BOS2_ATK2
    st(SPR_BOS2, 6, 8, A::BruisAttack, S_BOS2_RUN1), // BOS2_ATK3
    st(SPR_BOS2, 7, 2, A::None, S_BOS2_PAIN2), // BOS2_PAIN
    st(SPR_BOS2, 7, 2, A::Pain, S_BOS2_RUN1), // BOS2_PAIN2
    st(SPR_BOS2, 8, 8, A::None, S_BOS2_DIE2), // BOS2_DIE1
    st(SPR_BOS2, 9, 8, A::Scream, S_BOS2_DIE3), // BOS2_DIE2
    st(SPR_BOS2, 10, 8, A::None, S_BOS2_DIE4), // BOS2_DIE3
    st(SPR_BOS2, 11, 8, A::Fall, S_BOS2_DIE5), // BOS2_DIE4
    st(SPR_BOS2, 12, 8, A::None, S_BOS2_DIE6), // BOS2_DIE5
    st(SPR_BOS2, 13, 8, A::None, S_BOS2_DIE7), // BOS2_DIE6
    st(SPR_BOS2, 14, -1, A::None, S_NULL), // BOS2_DIE7
    st(SPR_BOS2, 14, 8, A::None, S_BOS2_RAISE2), // BOS2_RAISE1
    st(SPR_BOS2, 13, 8, A::None, S_BOS2_RAISE3), // BOS2_RAISE2
    st(SPR_BOS2, 12, 8, A::None, S_BOS2_RAISE4), // BOS2_RAISE3
    st(SPR_BOS2, 11, 8, A::None, S_BOS2_RAISE5), // BOS2_RAISE4
    st(SPR_BOS2, 10, 8, A::None, S_BOS2_RAISE6), // BOS2_RAISE5
    st(SPR_BOS2, 9, 8, A::None, S_BOS2_RAISE7), // BOS2_RAISE6
    st(SPR_BOS2, 8, 8, A::None, S_BOS2_RUN1), // BOS2_RAISE7
    st(SPR_SKUL, 32768, 10, A::Look, S_SKULL_STND2), // SKULL_STND
    st(SPR_SKUL, 32769, 10, A::Look, S_SKULL_STND), // SKULL_STND2
    st(SPR_SKUL, 32768, 6, A::Chase, S_SKULL_RUN2), // SKULL_RUN1
    st(SPR_SKUL, 32769, 6, A::Chase, S_SKULL_RUN1), // SKULL_RUN2
    st(SPR_SKUL, 32770, 10, A::FaceTarget, S_SKULL_ATK2), // SKULL_ATK1
    st(SPR_SKUL, 32771, 4, A::SkullAttack, S_SKULL_ATK3), // SKULL_ATK2
    st(SPR_SKUL, 32770, 4, A::None, S_SKULL_ATK4), // SKULL_ATK3
    st(SPR_SKUL, 32771, 4, A::None, S_SKULL_ATK3), // SKULL_ATK4
    st(SPR_SKUL, 32772, 3, A::None, S_SKULL_PAIN2), // SKULL_PAIN
    st(SPR_SKUL, 32772, 3, A::Pain, S_SKULL_RUN1), // SKULL_PAIN2
    st(SPR_SKUL, 32773, 6, A::None, S_SKULL_DIE2), // SKULL_DIE1
    st(SPR_SKUL, 32774, 6, A::Scream, S_SKULL_DIE3), // SKULL_DIE2
    st(SPR_SKUL, 32775, 6, A::None, S_SKULL_DIE4), // SKULL_DIE3
    st(SPR_SKUL, 32776, 6, A::Fall, S_SKULL_DIE5), // SKULL_DIE4
    st(SPR_SKUL, 9, 6, A::None, S_SKULL_DIE6), // SKULL_DIE5
    st(SPR_SKUL, 10, 6, A::None, S_NULL), // SKULL_DIE6
    st(SPR_SPID, 0, 10, A::Look, S_SPID_STND2), // SPID_STND
    st(SPR_SPID, 1, 10, A::Look, S_SPID_STND), // SPID_STND2
    st(SPR_SPID, 0, 3, A::Metal, S_SPID_RUN2), // SPID_RUN1
    st(SPR_SPID, 0, 3, A::Chase, S_SPID_RUN3), // SPID_RUN2
    st(SPR_SPID, 1, 3, A::Chase, S_SPID_RUN4), // SPID_RUN3
    st(SPR_SPID, 1, 3, A::Chase, S_SPID_RUN5), // SPID_RUN4
    st(SPR_SPID, 2, 3, A::Metal, S_SPID_RUN6), // SPID_RUN5
    st(SPR_SPID, 2, 3, A::Chase, S_SPID_RUN7), // SPID_RUN6
    st(SPR_SPID, 3, 3, A::Chase, S_SPID_RUN8), // SPID_RUN7
    st(SPR_SPID, 3, 3, A::Chase, S_SPID_RUN9), // SPID_RUN8
    st(SPR_SPID, 4, 3, A::Metal, S_SPID_RUN10), // SPID_RUN9
    st(SPR_SPID, 4, 3, A::Chase, S_SPID_RUN11), // SPID_RUN10
    st(SPR_SPID, 5, 3, A::Chase, S_SPID_RUN12), // SPID_RUN11
    st(SPR_SPID, 5, 3, A::Chase, S_SPID_RUN1), // SPID_RUN12
    st(SPR_SPID, 32768, 20, A::FaceTarget, S_SPID_ATK2), // SPID_ATK1
    st(SPR_SPID, 32774, 4, A::SPosAttack, S_SPID_ATK3), // SPID_ATK2
    st(SPR_SPID, 32775, 4, A::SPosAttack, S_SPID_ATK4), // SPID_ATK3
    st(SPR_SPID, 32775, 1, A::SpidRefire, S_SPID_ATK2), // SPID_ATK4
    st(SPR_SPID, 8, 3, A::None, S_SPID_PAIN2), // SPID_PAIN
    st(SPR_SPID, 8, 3, A::Pain, S_SPID_RUN1), // SPID_PAIN2
    st(SPR_SPID, 9, 20, A::Scream, S_SPID_DIE2), // SPID_DIE1
    st(SPR_SPID, 10, 10, A::Fall, S_SPID_DIE3), // SPID_DIE2
    st(SPR_SPID, 11, 10, A::None, S_SPID_DIE4), // SPID_DIE3
    st(SPR_SPID, 12, 10, A::None, S_SPID_DIE5), // SPID_DIE4
    st(SPR_SPID, 13, 10, A::None, S_SPID_DIE6), // SPID_DIE5
    st(SPR_SPID, 14, 10, A::None, S_SPID_DIE7), // SPID_DIE6
    st(SPR_SPID, 15, 10, A::None, S_SPID_DIE8), // SPID_DIE7
    st(SPR_SPID, 16, 10, A::None, S_SPID_DIE9), // SPID_DIE8
    st(SPR_SPID, 17, 10, A::None, S_SPID_DIE10), // SPID_DIE9
    st(SPR_SPID, 18, 30, A::None, S_SPID_DIE11), // SPID_DIE10
    st(SPR_SPID, 18, -1, A::BossDeath, S_NULL), // SPID_DIE11
    st(SPR_BSPI, 0, 10, A::Look, S_BSPI_STND2), // BSPI_STND
    st(SPR_BSPI, 1, 10, A::Look, S_BSPI_STND), // BSPI_STND2
    st(SPR_BSPI, 0, 20, A::None, S_BSPI_RUN1), // BSPI_SIGHT
    st(SPR_BSPI, 0, 3, A::BabyMetal, S_BSPI_RUN2), // BSPI_RUN1
    st(SPR_BSPI, 0, 3, A::Chase, S_BSPI_RUN3), // BSPI_RUN2
    st(SPR_BSPI, 1, 3, A::Chase, S_BSPI_RUN4), // BSPI_RUN3
    st(SPR_BSPI, 1, 3, A::Chase, S_BSPI_RUN5), // BSPI_RUN4
    st(SPR_BSPI, 2, 3, A::Chase, S_BSPI_RUN6), // BSPI_RUN5
    st(SPR_BSPI, 2, 3, A::Chase, S_BSPI_RUN7), // BSPI_RUN6
    st(SPR_BSPI, 3, 3, A::BabyMetal, S_BSPI_RUN8), // BSPI_RUN7
    st(SPR_BSPI, 3, 3, A::Chase, S_BSPI_RUN9), // BSPI_RUN8
    st(SPR_BSPI, 4, 3, A::Chase, S_BSPI_RUN10), // BSPI_RUN9
    st(SPR_BSPI, 4, 3, A::Chase, S_BSPI_RUN11), // BSPI_RUN10
    st(SPR_BSPI, 5, 3, A::Chase, S_BSPI_RUN12), // BSPI_RUN11
    st(SPR_BSPI, 5, 3, A::Chase, S_BSPI_RUN1), // BSPI_RUN12
    st(SPR_BSPI, 32768, 20, A::FaceTarget, S_BSPI_ATK2), // BSPI_ATK1
    st(SPR_BSPI, 32774, 4, A::BspiAttack, S_BSPI_ATK3), // BSPI_ATK2
    st(SPR_BSPI, 32775, 4, A::None, S_BSPI_ATK4), // BSPI_ATK3
    st(SPR_BSPI, 32775, 1, A::SpidRefire, S_BSPI_ATK2), // BSPI_ATK4
    st(SPR_BSPI, 8, 3, A::None, S_BSPI_PAIN2), // BSPI_PAIN
    st(SPR_BSPI, 8, 3, A::Pain, S_BSPI_RUN1), // BSPI_PAIN2
    st(SPR_BSPI, 9, 20, A::Scream, S_BSPI_DIE2), // BSPI_DIE1
    st(SPR_BSPI, 10, 7, A::Fall, S_BSPI_DIE3), // BSPI_DIE2
    st(SPR_BSPI, 11, 7, A::None, S_BSPI_DIE4), // BSPI_DIE3
    st(SPR_BSPI, 12, 7, A::None, S_BSPI_DIE5), // BSPI_DIE4
    st(SPR_BSPI, 13, 7, A::None, S_BSPI_DIE6), // BSPI_DIE5
    st(SPR_BSPI, 14, 7, A::None, S_BSPI_DIE7), // BSPI_DIE6
    st(SPR_BSPI, 15, -1, A::BossDeath, S_NULL), // BSPI_DIE7
    st(SPR_BSPI, 15, 5, A::None, S_BSPI_RAISE2), // BSPI_RAISE1
    st(SPR_BSPI, 14, 5, A::None, S_BSPI_RAISE3), // BSPI_RAISE2
    st(SPR_BSPI, 13, 5, A::None, S_BSPI_RAISE4), // BSPI_RAISE3
    st(SPR_BSPI, 12, 5, A::None, S_BSPI_RAISE5), // BSPI_RAISE4
    st(SPR_BSPI, 11, 5, A::None, S_BSPI_RAISE6), // BSPI_RAISE5
    st(SPR_BSPI, 10, 5, A::None, S_BSPI_RAISE7), // BSPI_RAISE6
    st(SPR_BSPI, 9, 5, A::None, S_BSPI_RUN1), // BSPI_RAISE7
    st(SPR_APLS, 32768, 5, A::None, S_ARACH_PLAZ2), // ARACH_PLAZ
    st(SPR_APLS, 32769, 5, A::None, S_ARACH_PLAZ), // ARACH_PLAZ2
    st(SPR_APBX, 32768, 5, A::None, S_ARACH_PLEX2), // ARACH_PLEX
    st(SPR_APBX, 32769, 5, A::None, S_ARACH_PLEX3), // ARACH_PLEX2
    st(SPR_APBX, 32770, 5, A::None, S_ARACH_PLEX4), // ARACH_PLEX3
    st(SPR_APBX, 32771, 5, A::None, S_ARACH_PLEX5), // ARACH_PLEX4
    st(SPR_APBX, 32772, 5, A::None, S_NULL), // ARACH_PLEX5
    st(SPR_CYBR, 0, 10, A::Look, S_CYBER_STND2), // CYBER_STND
    st(SPR_CYBR, 1, 10, A::Look, S_CYBER_STND), // CYBER_STND2
    st(SPR_CYBR, 0, 3, A::Hoof, S_CYBER_RUN2), // CYBER_RUN1
    st(SPR_CYBR, 0, 3, A::Chase, S_CYBER_RUN3), // CYBER_RUN2
    st(SPR_CYBR, 1, 3, A::Chase, S_CYBER_RUN4), // CYBER_RUN3
    st(SPR_CYBR, 1, 3, A::Chase, S_CYBER_RUN5), // CYBER_RUN4
    st(SPR_CYBR, 2, 3, A::Chase, S_CYBER_RUN6), // CYBER_RUN5
    st(SPR_CYBR, 2, 3, A::Chase, S_CYBER_RUN7), // CYBER_RUN6
    st(SPR_CYBR, 3, 3, A::Metal, S_CYBER_RUN8), // CYBER_RUN7
    st(SPR_CYBR, 3, 3, A::Chase, S_CYBER_RUN1), // CYBER_RUN8
    st(SPR_CYBR, 4, 6, A::FaceTarget, S_CYBER_ATK2), // CYBER_ATK1
    st(SPR_CYBR, 5, 12, A::CyberAttack, S_CYBER_ATK3), // CYBER_ATK2
    st(SPR_CYBR, 4, 12, A::FaceTarget, S_CYBER_ATK4), // CYBER_ATK3
    st(SPR_CYBR, 5, 12, A::CyberAttack, S_CYBER_ATK5), // CYBER_ATK4
    st(SPR_CYBR, 4, 12, A::FaceTarget, S_CYBER_ATK6), // CYBER_ATK5
    st(SPR_CYBR, 5, 12, A::CyberAttack, S_CYBER_RUN1), // CYBER_ATK6
    st(SPR_CYBR, 6, 10, A::Pain, S_CYBER_RUN1), // CYBER_PAIN
    st(SPR_CYBR, 7, 10, A::None, S_CYBER_DIE2), // CYBER_DIE1
    st(SPR_CYBR, 8, 10, A::Scream, S_CYBER_DIE3), // CYBER_DIE2
    st(SPR_CYBR, 9, 10, A::None, S_CYBER_DIE4), // CYBER_DIE3
    st(SPR_CYBR, 10, 10, A::None, S_CYBER_DIE5), // CYBER_DIE4
    st(SPR_CYBR, 11, 10, A::None, S_CYBER_DIE6), // CYBER_DIE5
    st(SPR_CYBR, 12, 10, A::Fall, S_CYBER_DIE7), // CYBER_DIE6
    st(SPR_CYBR, 13, 10, A::None, S_CYBER_DIE8), // CYBER_DIE7
    st(SPR_CYBR, 14, 10, A::None, S_CYBER_DIE9), // CYBER_DIE8
    st(SPR_CYBR, 15, 30, A::None, S_CYBER_DIE10), // CYBER_DIE9
    st(SPR_CYBR, 15, -1, A::BossDeath, S_NULL), // CYBER_DIE10
    st(SPR_PAIN, 0, 10, A::Look, S_PAIN_STND), // PAIN_STND
    st(SPR_PAIN, 0, 3, A::Chase, S_PAIN_RUN2), // PAIN_RUN1
    st(SPR_PAIN, 0, 3, A::Chase, S_PAIN_RUN3), // PAIN_RUN2
    st(SPR_PAIN, 1, 3, A::Chase, S_PAIN_RUN4), // PAIN_RUN3
    st(SPR_PAIN, 1, 3, A::Chase, S_PAIN_RUN5), // PAIN_RUN4
    st(SPR_PAIN, 2, 3, A::Chase, S_PAIN_RUN6), // PAIN_RUN5
    st(SPR_PAIN, 2, 3, A::Chase, S_PAIN_RUN1), // PAIN_RUN6
    st(SPR_PAIN, 3, 5, A::FaceTarget, S_PAIN_ATK2), // PAIN_ATK1
    st(SPR_PAIN, 4, 5, A::FaceTarget, S_PAIN_ATK3), // PAIN_ATK2
    st(SPR_PAIN, 32773, 5, A::FaceTarget, S_PAIN_ATK4), // PAIN_ATK3
    st(SPR_PAIN, 32773, 0, A::PainAttack, S_PAIN_RUN1), // PAIN_ATK4
    st(SPR_PAIN, 6, 6, A::None, S_PAIN_PAIN2), // PAIN_PAIN
    st(SPR_PAIN, 6, 6, A::Pain, S_PAIN_RUN1), // PAIN_PAIN2
    st(SPR_PAIN, 32775, 8, A::None, S_PAIN_DIE2), // PAIN_DIE1
    st(SPR_PAIN, 32776, 8, A::Scream, S_PAIN_DIE3), // PAIN_DIE2
    st(SPR_PAIN, 32777, 8, A::None, S_PAIN_DIE4), // PAIN_DIE3
    st(SPR_PAIN, 32778, 8, A::None, S_PAIN_DIE5), // PAIN_DIE4
    st(SPR_PAIN, 32779, 8, A::PainDie, S_PAIN_DIE6), // PAIN_DIE5
    st(SPR_PAIN, 32780, 8, A::None, S_NULL), // PAIN_DIE6
    st(SPR_PAIN, 12, 8, A::None, S_PAIN_RAISE2), // PAIN_RAISE1
    st(SPR_PAIN, 11, 8, A::None, S_PAIN_RAISE3), // PAIN_RAISE2
    st(SPR_PAIN, 10, 8, A::None, S_PAIN_RAISE4), // PAIN_RAISE3
    st(SPR_PAIN, 9, 8, A::None, S_PAIN_RAISE5), // PAIN_RAISE4
    st(SPR_PAIN, 8, 8, A::None, S_PAIN_RAISE6), // PAIN_RAISE5
    st(SPR_PAIN, 7, 8, A::None, S_PAIN_RUN1), // PAIN_RAISE6
    st(SPR_SSWV, 0, 10, A::Look, S_SSWV_STND2), // SSWV_STND
    st(SPR_SSWV, 1, 10, A::Look, S_SSWV_STND), // SSWV_STND2
    st(SPR_SSWV, 0, 3, A::Chase, S_SSWV_RUN2), // SSWV_RUN1
    st(SPR_SSWV, 0, 3, A::Chase, S_SSWV_RUN3), // SSWV_RUN2
    st(SPR_SSWV, 1, 3, A::Chase, S_SSWV_RUN4), // SSWV_RUN3
    st(SPR_SSWV, 1, 3, A::Chase, S_SSWV_RUN5), // SSWV_RUN4
    st(SPR_SSWV, 2, 3, A::Chase, S_SSWV_RUN6), // SSWV_RUN5
    st(SPR_SSWV, 2, 3, A::Chase, S_SSWV_RUN7), // SSWV_RUN6
    st(SPR_SSWV, 3, 3, A::Chase, S_SSWV_RUN8), // SSWV_RUN7
    st(SPR_SSWV, 3, 3, A::Chase, S_SSWV_RUN1), // SSWV_RUN8
    st(SPR_SSWV, 4, 10, A::FaceTarget, S_SSWV_ATK2), // SSWV_ATK1
    st(SPR_SSWV, 5, 10, A::FaceTarget, S_SSWV_ATK3), // SSWV_ATK2
    st(SPR_SSWV, 32774, 4, A::CPosAttack, S_SSWV_ATK4), // SSWV_ATK3
    st(SPR_SSWV, 5, 6, A::FaceTarget, S_SSWV_ATK5), // SSWV_ATK4
    st(SPR_SSWV, 32774, 4, A::CPosAttack, S_SSWV_ATK6), // SSWV_ATK5
    st(SPR_SSWV, 5, 1, A::CPosRefire, S_SSWV_ATK2), // SSWV_ATK6
    st(SPR_SSWV, 7, 3, A::None, S_SSWV_PAIN2), // SSWV_PAIN
    st(SPR_SSWV, 7, 3, A::Pain, S_SSWV_RUN1), // SSWV_PAIN2
    st(SPR_SSWV, 8, 5, A::None, S_SSWV_DIE2), // SSWV_DIE1
    st(SPR_SSWV, 9, 5, A::Scream, S_SSWV_DIE3), // SSWV_DIE2
    st(SPR_SSWV, 10, 5, A::Fall, S_SSWV_DIE4), // SSWV_DIE3
    st(SPR_SSWV, 11, 5, A::None, S_SSWV_DIE5), // SSWV_DIE4
    st(SPR_SSWV, 12, -1, A::None, S_NULL), // SSWV_DIE5
    st(SPR_SSWV, 13, 5, A::None, S_SSWV_XDIE2), // SSWV_XDIE1
    st(SPR_SSWV, 14, 5, A::XScream, S_SSWV_XDIE3), // SSWV_XDIE2
    st(SPR_SSWV, 15, 5, A::Fall, S_SSWV_XDIE4), // SSWV_XDIE3
    st(SPR_SSWV, 16, 5, A::None, S_SSWV_XDIE5), // SSWV_XDIE4
    st(SPR_SSWV, 17, 5, A::None, S_SSWV_XDIE6), // SSWV_XDIE5
    st(SPR_SSWV, 18, 5, A::None, S_SSWV_XDIE7), // SSWV_XDIE6
    st(SPR_SSWV, 19, 5, A::None, S_SSWV_XDIE8), // SSWV_XDIE7
    st(SPR_SSWV, 20, 5, A::None, S_SSWV_XDIE9), // SSWV_XDIE8
    st(SPR_SSWV, 21, -1, A::None, S_NULL), // SSWV_XDIE9
    st(SPR_SSWV, 12, 5, A::None, S_SSWV_RAISE2), // SSWV_RAISE1
    st(SPR_SSWV, 11, 5, A::None, S_SSWV_RAISE3), // SSWV_RAISE2
    st(SPR_SSWV, 10, 5, A::None, S_SSWV_RAISE4), // SSWV_RAISE3
    st(SPR_SSWV, 9, 5, A::None, S_SSWV_RAISE5), // SSWV_RAISE4
    st(SPR_SSWV, 8, 5, A::None, S_SSWV_RUN1), // SSWV_RAISE5
    st(SPR_KEEN, 0, -1, A::None, S_KEENSTND), // KEENSTND
    st(SPR_KEEN, 0, 6, A::None, S_COMMKEEN2), // COMMKEEN
    st(SPR_KEEN, 1, 6, A::None, S_COMMKEEN3), // COMMKEEN2
    st(SPR_KEEN, 2, 6, A::Scream, S_COMMKEEN4), // COMMKEEN3
    st(SPR_KEEN, 3, 6, A::None, S_COMMKEEN5), // COMMKEEN4
    st(SPR_KEEN, 4, 6, A::None, S_COMMKEEN6), // COMMKEEN5
    st(SPR_KEEN, 5, 6, A::None, S_COMMKEEN7), // COMMKEEN6
    st(SPR_KEEN, 6, 6, A::None, S_COMMKEEN8), // COMMKEEN7
    st(SPR_KEEN, 7, 6, A::None, S_COMMKEEN9), // COMMKEEN8
    st(SPR_KEEN, 8, 6, A::None, S_COMMKEEN10), // COMMKEEN9
    st(SPR_KEEN, 9, 6, A::None, S_COMMKEEN11), // COMMKEEN10
    st(SPR_KEEN, 10, 6, A::KeenDie, S_COMMKEEN12), // COMMKEEN11
    st(SPR_KEEN, 11, -1, A::None, S_NULL), // COMMKEEN12
    st(SPR_KEEN, 12, 4, A::None, S_KEENPAIN2), // KEENPAIN
    st(SPR_KEEN, 12, 8, A::Pain, S_KEENSTND), // KEENPAIN2
    st(SPR_BBRN, 0, -1, A::None, S_NULL), // BRAIN
    st(SPR_BBRN, 1, 36, A::BrainPain, S_BRAIN), // BRAIN_PAIN
    st(SPR_BBRN, 0, 100, A::BrainScream, S_BRAIN_DIE2), // BRAIN_DIE1
    st(SPR_BBRN, 0, 10, A::None, S_BRAIN_DIE3), // BRAIN_DIE2
    st(SPR_BBRN, 0, 10, A::None, S_BRAIN_DIE4), // BRAIN_DIE3
    st(SPR_BBRN, 0, -1, A::BrainDie, S_NULL), // BRAIN_DIE4
    st(SPR_SSWV, 0, 10, A::Look, S_BRAINEYE), // BRAINEYE
    st(SPR_SSWV, 0, 181, A::BrainAwake, S_BRAINEYE1), // BRAINEYESEE
    st(SPR_SSWV, 0, 150, A::BrainSpit, S_BRAINEYE1), // BRAINEYE1
    st(SPR_BOSF, 32768, 3, A::SpawnSound, S_SPAWN2), // SPAWN1
    st(SPR_BOSF, 32769, 3, A::SpawnFly, S_SPAWN3), // SPAWN2
    st(SPR_BOSF, 32770, 3, A::SpawnFly, S_SPAWN4), // SPAWN3
    st(SPR_BOSF, 32771, 3, A::SpawnFly, S_SPAWN1), // SPAWN4
    st(SPR_FIRE, 32768, 4, A::Fire, S_SPAWNFIRE2), // SPAWNFIRE1
    st(SPR_FIRE, 32769, 4, A::Fire, S_SPAWNFIRE3), // SPAWNFIRE2
    st(SPR_FIRE, 32770, 4, A::Fire, S_SPAWNFIRE4), // SPAWNFIRE3
    st(SPR_FIRE, 32771, 4, A::Fire, S_SPAWNFIRE5), // SPAWNFIRE4
    st(SPR_FIRE, 32772, 4, A::Fire, S_SPAWNFIRE6), // SPAWNFIRE5
    st(SPR_FIRE, 32773, 4, A::Fire, S_SPAWNFIRE7), // SPAWNFIRE6
    st(SPR_FIRE, 32774, 4, A::Fire, S_SPAWNFIRE8), // SPAWNFIRE7
    st(SPR_FIRE, 32775, 4, A::Fire, S_NULL), // SPAWNFIRE8
    st(SPR_MISL, 32769, 10, A::None, S_BRAINEXPLODE2), // BRAINEXPLODE1
    st(SPR_MISL, 32770, 10, A::None, S_BRAINEXPLODE3), // BRAINEXPLODE2
    st(SPR_MISL, 32771, 10, A::BrainExplode, S_NULL), // BRAINEXPLODE3
    st(SPR_ARM1, 0, 6, A::None, S_ARM1A), // ARM1
    st(SPR_ARM1, 32769, 7, A::None, S_ARM1), // ARM1A
    st(SPR_ARM2, 0, 6, A::None, S_ARM2A), // ARM2
    st(SPR_ARM2, 32769, 6, A::None, S_ARM2), // ARM2A
    st(SPR_BAR1, 0, 6, A::None, S_BAR2), // BAR1
    st(SPR_BAR1, 1, 6, A::None, S_BAR1), // BAR2
    st(SPR_BEXP, 32768, 5, A::None, S_BEXP2), // BEXP
    st(SPR_BEXP, 32769, 5, A::Scream, S_BEXP3), // BEXP2
    st(SPR_BEXP, 32770, 5, A::None, S_BEXP4), // BEXP3
    st(SPR_BEXP, 32771, 10, A::Explode, S_BEXP5), // BEXP4
    st(SPR_BEXP, 32772, 10, A::None, S_NULL), // BEXP5
    st(SPR_FCAN, 32768, 4, A::None, S_BBAR2), // BBAR1
    st(SPR_FCAN, 32769, 4, A::None, S_BBAR3), // BBAR2
    st(SPR_FCAN, 32770, 4, A::None, S_BBAR1), // BBAR3
    st(SPR_BON1, 0, 6, A::None, S_BON1A), // BON1
    st(SPR_BON1, 1, 6, A::None, S_BON1B), // BON1A
    st(SPR_BON1, 2, 6, A::None, S_BON1C), // BON1B
    st(SPR_BON1, 3, 6, A::None, S_BON1D), // BON1C
    st(SPR_BON1, 2, 6, A::None, S_BON1E), // BON1D
    st(SPR_BON1, 1, 6, A::None, S_BON1), // BON1E
    st(SPR_BON2, 0, 6, A::None, S_BON2A), // BON2
    st(SPR_BON2, 1, 6, A::None, S_BON2B), // BON2A
    st(SPR_BON2, 2, 6, A::None, S_BON2C), // BON2B
    st(SPR_BON2, 3, 6, A::None, S_BON2D), // BON2C
    st(SPR_BON2, 2, 6, A::None, S_BON2E), // BON2D
    st(SPR_BON2, 1, 6, A::None, S_BON2), // BON2E
    st(SPR_BKEY, 0, 10, A::None, S_BKEY2), // BKEY
    st(SPR_BKEY, 32769, 10, A::None, S_BKEY), // BKEY2
    st(SPR_RKEY, 0, 10, A::None, S_RKEY2), // RKEY
    st(SPR_RKEY, 32769, 10, A::None, S_RKEY), // RKEY2
    st(SPR_YKEY, 0, 10, A::None, S_YKEY2), // YKEY
    st(SPR_YKEY, 32769, 10, A::None, S_YKEY), // YKEY2
    st(SPR_BSKU, 0, 10, A::None, S_BSKULL2), // BSKULL
    st(SPR_BSKU, 32769, 10, A::None, S_BSKULL), // BSKULL2
    st(SPR_RSKU, 0, 10, A::None, S_RSKULL2), // RSKULL
    st(SPR_RSKU, 32769, 10, A::None, S_RSKULL), // RSKULL2
    st(SPR_YSKU, 0, 10, A::None, S_YSKULL2), // YSKULL
    st(SPR_YSKU, 32769, 10, A::None, S_YSKULL), // YSKULL2
    st(SPR_STIM, 0, -1, A::None, S_NULL), // STIM
    st(SPR_MEDI, 0, -1, A::None, S_NULL), // MEDI
    st(SPR_SOUL, 32768, 6, A::None, S_SOUL2), // SOUL
    st(SPR_SOUL, 32769, 6, A::None, S_SOUL3), // SOUL2
    st(SPR_SOUL, 32770, 6, A::None, S_SOUL4), // SOUL3
    st(SPR_SOUL, 32771, 6, A::None, S_SOUL5), // SOUL4
    st(SPR_SOUL, 32770, 6, A::None, S_SOUL6), // SOUL5
    st(SPR_SOUL, 32769, 6, A::None, S_SOUL), // SOUL6
    st(SPR_PINV, 32768, 6, A::None, S_PINV2), // PINV
    st(SPR_PINV, 32769, 6, A::None, S_PINV3), // PINV2
    st(SPR_PINV, 32770, 6, A::None, S_PINV4), // PINV3
    st(SPR_PINV, 32771, 6, A::None, S_PINV), // PINV4
    st(SPR_PSTR, 32768, -1, A::None, S_NULL), // PSTR
    st(SPR_PINS, 32768, 6, A::None, S_PINS2), // PINS
    st(SPR_PINS, 32769, 6, A::None, S_PINS3), // PINS2
    st(SPR_PINS, 32770, 6, A::None, S_PINS4), // PINS3
    st(SPR_PINS, 32771, 6, A::None, S_PINS), // PINS4
    st(SPR_MEGA, 32768, 6, A::None, S_MEGA2), // MEGA
    st(SPR_MEGA, 32769, 6, A::None, S_MEGA3), // MEGA2
    st(SPR_MEGA, 32770, 6, A::None, S_MEGA4), // MEGA3
    st(SPR_MEGA, 32771, 6, A::None, S_MEGA), // MEGA4
    st(SPR_SUIT, 32768, -1, A::None, S_NULL), // SUIT
    st(SPR_PMAP, 32768, 6, A::None, S_PMAP2), // PMAP
    st(SPR_PMAP, 32769, 6, A::None, S_PMAP3), // PMAP2
    st(SPR_PMAP, 32770, 6, A::None, S_PMAP4), // PMAP3
    st(SPR_PMAP, 32771, 6, A::None, S_PMAP5), // PMAP4
    st(SPR_PMAP, 32770, 6, A::None, S_PMAP6), // PMAP5
    st(SPR_PMAP, 32769, 6, A::None, S_PMAP), // PMAP6
    st(SPR_PVIS, 32768, 6, A::None, S_PVIS2), // PVIS
    st(SPR_PVIS, 1, 6, A::None, S_PVIS), // PVIS2
    st(SPR_CLIP, 0, -1, A::None, S_NULL), // CLIP
    st(SPR_AMMO, 0, -1, A::None, S_NULL), // AMMO
    st(SPR_ROCK, 0, -1, A::None, S_NULL), // ROCK
    st(SPR_BROK, 0, -1, A::None, S_NULL), // BROK
    st(SPR_CELL, 0, -1, A::None, S_NULL), // CELL
    st(SPR_CELP, 0, -1, A::None, S_NULL), // CELP
    st(SPR_SHEL, 0, -1, A::None, S_NULL), // SHEL
    st(SPR_SBOX, 0, -1, A::None, S_NULL), // SBOX
    st(SPR_BPAK, 0, -1, A::None, S_NULL), // BPAK
    st(SPR_BFUG, 0, -1, A::None, S_NULL), // BFUG
    st(SPR_MGUN, 0, -1, A::None, S_NULL), // MGUN
    st(SPR_CSAW, 0, -1, A::None, S_NULL), // CSAW
    st(SPR_LAUN, 0, -1, A::None, S_NULL), // LAUN
    st(SPR_PLAS, 0, -1, A::None, S_NULL), // PLAS
    st(SPR_SHOT, 0, -1, A::None, S_NULL), // SHOT
    st(SPR_SGN2, 0, -1, A::None, S_NULL), // SHOT2
    st(SPR_COLU, 32768, -1, A::None, S_NULL), // COLU
    st(SPR_SMT2, 0, -1, A::None, S_NULL), // STALAG
    st(SPR_GOR1, 0, 10, A::None, S_BLOODYTWITCH2), // BLOODYTWITCH
    st(SPR_GOR1, 1, 15, A::None, S_BLOODYTWITCH3), // BLOODYTWITCH2
    st(SPR_GOR1, 2, 8, A::None, S_BLOODYTWITCH4), // BLOODYTWITCH3
    st(SPR_GOR1, 1, 6, A::None, S_BLOODYTWITCH), // BLOODYTWITCH4
    st(SPR_PLAY, 13, -1, A::None, S_NULL), // DEADTORSO
    st(SPR_PLAY, 18, -1, A::None, S_NULL), // DEADBOTTOM
    st(SPR_POL2, 0, -1, A::None, S_NULL), // HEADSONSTICK
    st(SPR_POL5, 0, -1, A::None, S_NULL), // GIBS
    st(SPR_POL4, 0, -1, A::None, S_NULL), // HEADONASTICK
    st(SPR_POL3, 32768, 6, A::None, S_HEADCANDLES2), // HEADCANDLES
    st(SPR_POL3, 32769, 6, A::None, S_HEADCANDLES), // HEADCANDLES2
    st(SPR_POL1, 0, -1, A::None, S_NULL), // DEADSTICK
    st(SPR_POL6, 0, 6, A::None, S_LIVESTICK2), // LIVESTICK
    st(SPR_POL6, 1, 8, A::None, S_LIVESTICK), // LIVESTICK2
    st(SPR_GOR2, 0, -1, A::None, S_NULL), // MEAT2
    st(SPR_GOR3, 0, -1, A::None, S_NULL), // MEAT3
    st(SPR_GOR4, 0, -1, A::None, S_NULL), // MEAT4
    st(SPR_GOR5, 0, -1, A::None, S_NULL), // MEAT5
    st(SPR_SMIT, 0, -1, A::None, S_NULL), // STALAGTITE
    st(SPR_COL1, 0, -1, A::None, S_NULL), // TALLGRNCOL
    st(SPR_COL2, 0, -1, A::None, S_NULL), // SHRTGRNCOL
    st(SPR_COL3, 0, -1, A::None, S_NULL), // TALLREDCOL
    st(SPR_COL4, 0, -1, A::None, S_NULL), // SHRTREDCOL
    st(SPR_CAND, 32768, -1, A::None, S_NULL), // CANDLESTIK
    st(SPR_CBRA, 32768, -1, A::None, S_NULL), // CANDELABRA
    st(SPR_COL6, 0, -1, A::None, S_NULL), // SKULLCOL
    st(SPR_TRE1, 0, -1, A::None, S_NULL), // TORCHTREE
    st(SPR_TRE2, 0, -1, A::None, S_NULL), // BIGTREE
    st(SPR_ELEC, 0, -1, A::None, S_NULL), // TECHPILLAR
    st(SPR_CEYE, 32768, 6, A::None, S_EVILEYE2), // EVILEYE
    st(SPR_CEYE, 32769, 6, A::None, S_EVILEYE3), // EVILEYE2
    st(SPR_CEYE, 32770, 6, A::None, S_EVILEYE4), // EVILEYE3
    st(SPR_CEYE, 32769, 6, A::None, S_EVILEYE), // EVILEYE4
    st(SPR_FSKU, 32768, 6, A::None, S_FLOATSKULL2), // FLOATSKULL
    st(SPR_FSKU, 32769, 6, A::None, S_FLOATSKULL3), // FLOATSKULL2
    st(SPR_FSKU, 32770, 6, A::None, S_FLOATSKULL), // FLOATSKULL3
    st(SPR_COL5, 0, 14, A::None, S_HEARTCOL2), // HEARTCOL
    st(SPR_COL5, 1, 14, A::None, S_HEARTCOL), // HEARTCOL2
    st(SPR_TBLU, 32768, 4, A::None, S_BLUETORCH2), // BLUETORCH
    st(SPR_TBLU, 32769, 4, A::None, S_BLUETORCH3), // BLUETORCH2
    st(SPR_TBLU, 32770, 4, A::None, S_BLUETORCH4), // BLUETORCH3
    st(SPR_TBLU, 32771, 4, A::None, S_BLUETORCH), // BLUETORCH4
    st(SPR_TGRN, 32768, 4, A::None, S_GREENTORCH2), // GREENTORCH
    st(SPR_TGRN, 32769, 4, A::None, S_GREENTORCH3), // GREENTORCH2
    st(SPR_TGRN, 32770, 4, A::None, S_GREENTORCH4), // GREENTORCH3
    st(SPR_TGRN, 32771, 4, A::None, S_GREENTORCH), // GREENTORCH4
    st(SPR_TRED, 32768, 4, A::None, S_REDTORCH2), // REDTORCH
    st(SPR_TRED, 32769, 4, A::None, S_REDTORCH3), // REDTORCH2
    st(SPR_TRED, 32770, 4, A::None, S_REDTORCH4), // REDTORCH3
    st(SPR_TRED, 32771, 4, A::None, S_REDTORCH), // REDTORCH4
    st(SPR_SMBT, 32768, 4, A::None, S_BTORCHSHRT2), // BTORCHSHRT
    st(SPR_SMBT, 32769, 4, A::None, S_BTORCHSHRT3), // BTORCHSHRT2
    st(SPR_SMBT, 32770, 4, A::None, S_BTORCHSHRT4), // BTORCHSHRT3
    st(SPR_SMBT, 32771, 4, A::None, S_BTORCHSHRT), // BTORCHSHRT4
    st(SPR_SMGT, 32768, 4, A::None, S_GTORCHSHRT2), // GTORCHSHRT
    st(SPR_SMGT, 32769, 4, A::None, S_GTORCHSHRT3), // GTORCHSHRT2
    st(SPR_SMGT, 32770, 4, A::None, S_GTORCHSHRT4), // GTORCHSHRT3
    st(SPR_SMGT, 32771, 4, A::None, S_GTORCHSHRT), // GTORCHSHRT4
    st(SPR_SMRT, 32768, 4, A::None, S_RTORCHSHRT2), // RTORCHSHRT
    st(SPR_SMRT, 32769, 4, A::None, S_RTORCHSHRT3), // RTORCHSHRT2
    st(SPR_SMRT, 32770, 4, A::None, S_RTORCHSHRT4), // RTORCHSHRT3
    st(SPR_SMRT, 32771, 4, A::None, S_RTORCHSHRT), // RTORCHSHRT4
    st(SPR_HDB1, 0, -1, A::None, S_NULL), // HANGNOGUTS
    st(SPR_HDB2, 0, -1, A::None, S_NULL), // HANGBNOBRAIN
    st(SPR_HDB3, 0, -1, A::None, S_NULL), // HANGTLOOKDN
    st(SPR_HDB4, 0, -1, A::None, S_NULL), // HANGTSKULL
    st(SPR_HDB5, 0, -1, A::None, S_NULL), // HANGTLOOKUP
    st(SPR_HDB6, 0, -1, A::None, S_NULL), // HANGTNOBRAIN
    st(SPR_POB1, 0, -1, A::None, S_NULL), // COLONGIBS
    st(SPR_POB2, 0, -1, A::None, S_NULL), // SMALLPOOL
    st(SPR_BRS1, 0, -1, A::None, S_NULL), // BRAINSTEM
    st(SPR_TLMP, 32768, 4, A::None, S_TECHLAMP2), // TECHLAMP
    st(SPR_TLMP, 32769, 4, A::None, S_TECHLAMP3), // TECHLAMP2
    st(SPR_TLMP, 32770, 4, A::None, S_TECHLAMP4), // TECHLAMP3
    st(SPR_TLMP, 32771, 4, A::None, S_TECHLAMP), // TECHLAMP4
    st(SPR_TLP2, 32768, 4, A::None, S_TECH2LAMP2), // TECH2LAMP
    st(SPR_TLP2, 32769, 4, A::None, S_TECH2LAMP3), // TECH2LAMP2
    st(SPR_TLP2, 32770, 4, A::None, S_TECH2LAMP4), // TECH2LAMP3
    st(SPR_TLP2, 32771, 4, A::None, S_TECH2LAMP), // TECH2LAMP4
];

pub fn mobjinfo_table() -> Vec<MobjInfo> {
    const F: i32 = 1 << 16;
    let _ = F;
    let d = MobjInfo { doomednum: -1, spawnstate: S_NULL, spawnhealth: 1000, reactiontime: 8, radius: 20 * F, height: 16 * F, mass: 100, ..Default::default() };
    vec![
        MobjInfo { doomednum: -1, spawnstate: S_PLAY, spawnhealth: 100, seestate: S_PLAY_RUN1, reactiontime: 0, painstate: S_PLAY_PAIN, painchance: 255, painsound: SFX_PLPAIN, missilestate: S_PLAY_ATK1, deathstate: S_PLAY_DIE1, xdeathstate: S_PLAY_XDIE1, deathsound: SFX_PLDETH, radius: 16 * F, height: 56 * F, flags: MF_SOLID | MF_SHOOTABLE | MF_DROPOFF | MF_PICKUP | MF_NOTDMATCH, ..d }, // MT_PLAYER
        MobjInfo { doomednum: 3004, spawnstate: S_POSS_STND, spawnhealth: 20, seestate: S_POSS_RUN1, seesound: SFX_POSIT1, attacksound: SFX_PISTOL, painstate: S_POSS_PAIN, painchance: 200, painsound: SFX_POPAIN, missilestate: S_POSS_ATK1, deathstate: S_POSS_DIE1, xdeathstate: S_POSS_XDIE1, deathsound: SFX_PODTH1, speed: 8, radius: 20 * F, height: 56 * F, activesound: SFX_POSACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_POSS_RAISE1, ..d }, // MT_POSSESSED
        MobjInfo { doomednum: 9, spawnstate: S_SPOS_STND, spawnhealth: 30, seestate: S_SPOS_RUN1, seesound: SFX_POSIT2, painstate: S_SPOS_PAIN, painchance: 170, painsound: SFX_POPAIN, missilestate: S_SPOS_ATK1, deathstate: S_SPOS_DIE1, xdeathstate: S_SPOS_XDIE1, deathsound: SFX_PODTH2, speed: 8, radius: 20 * F, height: 56 * F, activesound: SFX_POSACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_SPOS_RAISE1, ..d }, // MT_SHOTGUY
        MobjInfo { doomednum: 64, spawnstate: S_VILE_STND, spawnhealth: 700, seestate: S_VILE_RUN1, seesound: SFX_VILSIT, painstate: S_VILE_PAIN, painchance: 10, painsound: SFX_VIPAIN, missilestate: S_VILE_ATK1, deathstate: S_VILE_DIE1, deathsound: SFX_VILDTH, speed: 15, radius: 20 * F, height: 56 * F, mass: 500, activesound: SFX_VILACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, ..d }, // MT_VILE
        MobjInfo { doomednum: -1, spawnstate: S_FIRE1, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_FIRE
        MobjInfo { doomednum: 66, spawnstate: S_SKEL_STND, spawnhealth: 300, seestate: S_SKEL_RUN1, seesound: SFX_SKESIT, painstate: S_SKEL_PAIN, painchance: 100, painsound: SFX_POPAIN, meleestate: S_SKEL_FIST1, missilestate: S_SKEL_MISS1, deathstate: S_SKEL_DIE1, deathsound: SFX_SKEDTH, speed: 10, radius: 20 * F, height: 56 * F, mass: 500, activesound: SFX_SKEACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_SKEL_RAISE1, ..d }, // MT_UNDEAD
        MobjInfo { doomednum: -1, spawnstate: S_TRACER, seesound: SFX_SKEATK, deathstate: S_TRACEEXP1, deathsound: SFX_BAREXP, speed: 10 * F, radius: 11 * F, height: 8 * F, damage: 10, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_TRACER
        MobjInfo { doomednum: -1, spawnstate: S_SMOKE1, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_SMOKE
        MobjInfo { doomednum: 67, spawnstate: S_FATT_STND, spawnhealth: 600, seestate: S_FATT_RUN1, seesound: SFX_MANSIT, painstate: S_FATT_PAIN, painchance: 80, painsound: SFX_MNPAIN, missilestate: S_FATT_ATK1, deathstate: S_FATT_DIE1, deathsound: SFX_MANDTH, speed: 8, radius: 48 * F, height: 64 * F, mass: 1000, activesound: SFX_POSACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_FATT_RAISE1, ..d }, // MT_FATSO
        MobjInfo { doomednum: -1, spawnstate: S_FATSHOT1, seesound: SFX_FIRSHT, deathstate: S_FATSHOTX1, deathsound: SFX_FIRXPL, speed: 20 * F, radius: 6 * F, height: 8 * F, damage: 8, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_FATSHOT
        MobjInfo { doomednum: 65, spawnstate: S_CPOS_STND, spawnhealth: 70, seestate: S_CPOS_RUN1, seesound: SFX_POSIT2, painstate: S_CPOS_PAIN, painchance: 170, painsound: SFX_POPAIN, missilestate: S_CPOS_ATK1, deathstate: S_CPOS_DIE1, xdeathstate: S_CPOS_XDIE1, deathsound: SFX_PODTH2, speed: 8, radius: 20 * F, height: 56 * F, activesound: SFX_POSACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_CPOS_RAISE1, ..d }, // MT_CHAINGUY
        MobjInfo { doomednum: 3001, spawnstate: S_TROO_STND, spawnhealth: 60, seestate: S_TROO_RUN1, seesound: SFX_BGSIT1, painstate: S_TROO_PAIN, painchance: 200, painsound: SFX_POPAIN, meleestate: S_TROO_ATK1, missilestate: S_TROO_ATK1, deathstate: S_TROO_DIE1, xdeathstate: S_TROO_XDIE1, deathsound: SFX_BGDTH1, speed: 8, radius: 20 * F, height: 56 * F, activesound: SFX_BGACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_TROO_RAISE1, ..d }, // MT_TROOP
        MobjInfo { doomednum: 3002, spawnstate: S_SARG_STND, spawnhealth: 150, seestate: S_SARG_RUN1, seesound: SFX_SGTSIT, attacksound: SFX_SGTATK, painstate: S_SARG_PAIN, painchance: 180, painsound: SFX_DMPAIN, meleestate: S_SARG_ATK1, deathstate: S_SARG_DIE1, deathsound: SFX_SGTDTH, speed: 10, radius: 30 * F, height: 56 * F, mass: 400, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_SARG_RAISE1, ..d }, // MT_SERGEANT
        MobjInfo { doomednum: 58, spawnstate: S_SARG_STND, spawnhealth: 150, seestate: S_SARG_RUN1, seesound: SFX_SGTSIT, attacksound: SFX_SGTATK, painstate: S_SARG_PAIN, painchance: 180, painsound: SFX_DMPAIN, meleestate: S_SARG_ATK1, deathstate: S_SARG_DIE1, deathsound: SFX_SGTDTH, speed: 10, radius: 30 * F, height: 56 * F, mass: 400, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_SHADOW | MF_COUNTKILL, raisestate: S_SARG_RAISE1, ..d }, // MT_SHADOWS
        MobjInfo { doomednum: 3005, spawnstate: S_HEAD_STND, spawnhealth: 400, seestate: S_HEAD_RUN1, seesound: SFX_CACSIT, painstate: S_HEAD_PAIN, painchance: 128, painsound: SFX_DMPAIN, missilestate: S_HEAD_ATK1, deathstate: S_HEAD_DIE1, deathsound: SFX_CACDTH, speed: 8, radius: 31 * F, height: 56 * F, mass: 400, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL, raisestate: S_HEAD_RAISE1, ..d }, // MT_HEAD
        MobjInfo { doomednum: 3003, spawnstate: S_BOSS_STND, spawnhealth: 1000, seestate: S_BOSS_RUN1, seesound: SFX_BRSSIT, painstate: S_BOSS_PAIN, painchance: 50, painsound: SFX_DMPAIN, meleestate: S_BOSS_ATK1, missilestate: S_BOSS_ATK1, deathstate: S_BOSS_DIE1, deathsound: SFX_BRSDTH, speed: 8, radius: 24 * F, height: 64 * F, mass: 1000, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_BOSS_RAISE1, ..d }, // MT_BRUISER
        MobjInfo { doomednum: -1, spawnstate: S_BRBALL1, seesound: SFX_FIRSHT, deathstate: S_BRBALLX1, deathsound: SFX_FIRXPL, speed: 15 * F, radius: 6 * F, height: 8 * F, damage: 8, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_BRUISERSHOT
        MobjInfo { doomednum: 69, spawnstate: S_BOS2_STND, spawnhealth: 500, seestate: S_BOS2_RUN1, seesound: SFX_KNTSIT, painstate: S_BOS2_PAIN, painchance: 50, painsound: SFX_DMPAIN, meleestate: S_BOS2_ATK1, missilestate: S_BOS2_ATK1, deathstate: S_BOS2_DIE1, deathsound: SFX_KNTDTH, speed: 8, radius: 24 * F, height: 64 * F, mass: 1000, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_BOS2_RAISE1, ..d }, // MT_KNIGHT
        MobjInfo { doomednum: 3006, spawnstate: S_SKULL_STND, spawnhealth: 100, seestate: S_SKULL_RUN1, attacksound: SFX_SKLATK, painstate: S_SKULL_PAIN, painchance: 256, painsound: SFX_DMPAIN, missilestate: S_SKULL_ATK1, deathstate: S_SKULL_DIE1, deathsound: SFX_FIRXPL, speed: 8, radius: 16 * F, height: 56 * F, mass: 50, damage: 3, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY, ..d }, // MT_SKULL
        MobjInfo { doomednum: 7, spawnstate: S_SPID_STND, spawnhealth: 3000, seestate: S_SPID_RUN1, seesound: SFX_SPISIT, attacksound: SFX_SHOTGN, painstate: S_SPID_PAIN, painchance: 40, painsound: SFX_DMPAIN, missilestate: S_SPID_ATK1, deathstate: S_SPID_DIE1, deathsound: SFX_SPIDTH, speed: 12, radius: 128 * F, height: 100 * F, mass: 1000, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, ..d }, // MT_SPIDER
        MobjInfo { doomednum: 68, spawnstate: S_BSPI_STND, spawnhealth: 500, seestate: S_BSPI_SIGHT, seesound: SFX_BSPSIT, painstate: S_BSPI_PAIN, painchance: 128, painsound: SFX_DMPAIN, missilestate: S_BSPI_ATK1, deathstate: S_BSPI_DIE1, deathsound: SFX_BSPDTH, speed: 12, radius: 64 * F, height: 64 * F, mass: 600, activesound: SFX_BSPACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_BSPI_RAISE1, ..d }, // MT_BABY
        MobjInfo { doomednum: 16, spawnstate: S_CYBER_STND, spawnhealth: 4000, seestate: S_CYBER_RUN1, seesound: SFX_CYBSIT, painstate: S_CYBER_PAIN, painchance: 20, painsound: SFX_DMPAIN, missilestate: S_CYBER_ATK1, deathstate: S_CYBER_DIE1, deathsound: SFX_CYBDTH, speed: 16, radius: 40 * F, height: 110 * F, mass: 1000, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, ..d }, // MT_CYBORG
        MobjInfo { doomednum: 71, spawnstate: S_PAIN_STND, spawnhealth: 400, seestate: S_PAIN_RUN1, seesound: SFX_PESIT, painstate: S_PAIN_PAIN, painchance: 128, painsound: SFX_PEPAIN, missilestate: S_PAIN_ATK1, deathstate: S_PAIN_DIE1, deathsound: SFX_PEDTH, speed: 8, radius: 31 * F, height: 56 * F, mass: 400, activesound: SFX_DMACT, flags: MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL, raisestate: S_PAIN_RAISE1, ..d }, // MT_PAIN
        MobjInfo { doomednum: 84, spawnstate: S_SSWV_STND, spawnhealth: 50, seestate: S_SSWV_RUN1, seesound: SFX_SSSIT, painstate: S_SSWV_PAIN, painchance: 170, painsound: SFX_POPAIN, missilestate: S_SSWV_ATK1, deathstate: S_SSWV_DIE1, xdeathstate: S_SSWV_XDIE1, deathsound: SFX_SSDTH, speed: 8, radius: 20 * F, height: 56 * F, activesound: SFX_POSACT, flags: MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, raisestate: S_SSWV_RAISE1, ..d }, // MT_WOLFSS
        MobjInfo { doomednum: 72, spawnstate: S_KEENSTND, spawnhealth: 100, painstate: S_KEENPAIN, painchance: 256, painsound: SFX_KEENPN, deathstate: S_COMMKEEN, deathsound: SFX_KEENDT, radius: 16 * F, height: 72 * F, mass: 10000000, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY | MF_SHOOTABLE | MF_COUNTKILL, ..d }, // MT_KEEN
        MobjInfo { doomednum: 88, spawnstate: S_BRAIN, spawnhealth: 250, painstate: S_BRAIN_PAIN, painchance: 255, painsound: SFX_BOSPN, deathstate: S_BRAIN_DIE1, deathsound: SFX_BOSDTH, radius: 16 * F, height: 16 * F, mass: 10000000, flags: MF_SOLID | MF_SHOOTABLE, ..d }, // MT_BOSSBRAIN
        MobjInfo { doomednum: 89, spawnstate: S_BRAINEYE, seestate: S_BRAINEYESEE, radius: 20 * F, height: 32 * F, flags: MF_NOBLOCKMAP | MF_NOSECTOR, ..d }, // MT_BOSSSPIT
        MobjInfo { doomednum: 87, spawnstate: S_NULL, radius: 20 * F, height: 32 * F, flags: MF_NOBLOCKMAP | MF_NOSECTOR, ..d }, // MT_BOSSTARGET
        MobjInfo { doomednum: -1, spawnstate: S_SPAWN1, seesound: SFX_BOSPIT, deathsound: SFX_FIRXPL, speed: 10 * F, radius: 6 * F, height: 32 * F, damage: 3, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY | MF_NOCLIP, ..d }, // MT_SPAWNSHOT
        MobjInfo { doomednum: -1, spawnstate: S_SPAWNFIRE1, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_SPAWNFIRE
        MobjInfo { doomednum: 2035, spawnstate: S_BAR1, spawnhealth: 20, deathstate: S_BEXP, deathsound: SFX_BAREXP, radius: 10 * F, height: 42 * F, flags: MF_SOLID | MF_SHOOTABLE | MF_NOBLOOD, ..d }, // MT_BARREL
        MobjInfo { doomednum: -1, spawnstate: S_TBALL1, seesound: SFX_FIRSHT, deathstate: S_TBALLX1, deathsound: SFX_FIRXPL, speed: 10 * F, radius: 6 * F, height: 8 * F, damage: 3, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_TROOPSHOT
        MobjInfo { doomednum: -1, spawnstate: S_RBALL1, seesound: SFX_FIRSHT, deathstate: S_RBALLX1, deathsound: SFX_FIRXPL, speed: 10 * F, radius: 6 * F, height: 8 * F, damage: 5, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_HEADSHOT
        MobjInfo { doomednum: -1, spawnstate: S_ROCKET, seesound: SFX_RLAUNC, deathstate: S_EXPLODE1, deathsound: SFX_BAREXP, speed: 20 * F, radius: 11 * F, height: 8 * F, damage: 20, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_ROCKET
        MobjInfo { doomednum: -1, spawnstate: S_PLASBALL, seesound: SFX_PLASMA, deathstate: S_PLASEXP, deathsound: SFX_FIRXPL, speed: 25 * F, radius: 13 * F, height: 8 * F, damage: 5, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_PLASMA
        MobjInfo { doomednum: -1, spawnstate: S_BFGSHOT, deathstate: S_BFGLAND, deathsound: SFX_RXPLOD, speed: 25 * F, radius: 13 * F, height: 8 * F, damage: 100, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_BFG
        MobjInfo { doomednum: -1, spawnstate: S_ARACH_PLAZ, seesound: SFX_PLASMA, deathstate: S_ARACH_PLEX, deathsound: SFX_FIRXPL, speed: 25 * F, radius: 13 * F, height: 8 * F, damage: 5, flags: MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, ..d }, // MT_ARACHPLAZ
        MobjInfo { doomednum: -1, spawnstate: S_PUFF1, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_PUFF
        MobjInfo { doomednum: -1, spawnstate: S_BLOOD1, flags: MF_NOBLOCKMAP, ..d }, // MT_BLOOD
        MobjInfo { doomednum: -1, spawnstate: S_TFOG, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_TFOG
        MobjInfo { doomednum: -1, spawnstate: S_IFOG, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_IFOG
        MobjInfo { doomednum: 14, spawnstate: S_NULL, flags: MF_NOBLOCKMAP | MF_NOSECTOR, ..d }, // MT_TELEPORTMAN
        MobjInfo { doomednum: -1, spawnstate: S_BFGEXP, flags: MF_NOBLOCKMAP | MF_NOGRAVITY, ..d }, // MT_EXTRABFG
        MobjInfo { doomednum: 2018, spawnstate: S_ARM1, flags: MF_SPECIAL, ..d }, // MT_MISC0
        MobjInfo { doomednum: 2019, spawnstate: S_ARM2, flags: MF_SPECIAL, ..d }, // MT_MISC1
        MobjInfo { doomednum: 2014, spawnstate: S_BON1, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MISC2
        MobjInfo { doomednum: 2015, spawnstate: S_BON2, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MISC3
        MobjInfo { doomednum: 5, spawnstate: S_BKEY, flags: MF_SPECIAL | MF_NOTDMATCH, ..d }, // MT_MISC4
        MobjInfo { doomednum: 13, spawnstate: S_RKEY, flags: MF_SPECIAL | MF_NOTDMATCH, ..d }, // MT_MISC5
        MobjInfo { doomednum: 6, spawnstate: S_YKEY, flags: MF_SPECIAL | MF_NOTDMATCH, ..d }, // MT_MISC6
        MobjInfo { doomednum: 39, spawnstate: S_YSKULL, flags: MF_SPECIAL | MF_NOTDMATCH, ..d }, // MT_MISC7
        MobjInfo { doomednum: 38, spawnstate: S_RSKULL, flags: MF_SPECIAL | MF_NOTDMATCH, ..d }, // MT_MISC8
        MobjInfo { doomednum: 40, spawnstate: S_BSKULL, flags: MF_SPECIAL | MF_NOTDMATCH, ..d }, // MT_MISC9
        MobjInfo { doomednum: 2011, spawnstate: S_STIM, flags: MF_SPECIAL, ..d }, // MT_MISC10
        MobjInfo { doomednum: 2012, spawnstate: S_MEDI, flags: MF_SPECIAL, ..d }, // MT_MISC11
        MobjInfo { doomednum: 2013, spawnstate: S_SOUL, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MISC12
        MobjInfo { doomednum: 2022, spawnstate: S_PINV, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_INV
        MobjInfo { doomednum: 2023, spawnstate: S_PSTR, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MISC13
        MobjInfo { doomednum: 2024, spawnstate: S_PINS, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_INS
        MobjInfo { doomednum: 2025, spawnstate: S_SUIT, flags: MF_SPECIAL, ..d }, // MT_MISC14
        MobjInfo { doomednum: 2026, spawnstate: S_PMAP, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MISC15
        MobjInfo { doomednum: 2045, spawnstate: S_PVIS, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MISC16
        MobjInfo { doomednum: 83, spawnstate: S_MEGA, flags: MF_SPECIAL | MF_COUNTITEM, ..d }, // MT_MEGA
        MobjInfo { doomednum: 2007, spawnstate: S_CLIP, flags: MF_SPECIAL, ..d }, // MT_CLIP
        MobjInfo { doomednum: 2048, spawnstate: S_AMMO, flags: MF_SPECIAL, ..d }, // MT_MISC17
        MobjInfo { doomednum: 2010, spawnstate: S_ROCK, flags: MF_SPECIAL, ..d }, // MT_MISC18
        MobjInfo { doomednum: 2046, spawnstate: S_BROK, flags: MF_SPECIAL, ..d }, // MT_MISC19
        MobjInfo { doomednum: 2047, spawnstate: S_CELL, flags: MF_SPECIAL, ..d }, // MT_MISC20
        MobjInfo { doomednum: 17, spawnstate: S_CELP, flags: MF_SPECIAL, ..d }, // MT_MISC21
        MobjInfo { doomednum: 2008, spawnstate: S_SHEL, flags: MF_SPECIAL, ..d }, // MT_MISC22
        MobjInfo { doomednum: 2049, spawnstate: S_SBOX, flags: MF_SPECIAL, ..d }, // MT_MISC23
        MobjInfo { doomednum: 8, spawnstate: S_BPAK, flags: MF_SPECIAL, ..d }, // MT_MISC24
        MobjInfo { doomednum: 2006, spawnstate: S_BFUG, flags: MF_SPECIAL, ..d }, // MT_MISC25
        MobjInfo { doomednum: 2002, spawnstate: S_MGUN, flags: MF_SPECIAL, ..d }, // MT_CHAINGUN
        MobjInfo { doomednum: 2005, spawnstate: S_CSAW, flags: MF_SPECIAL, ..d }, // MT_MISC26
        MobjInfo { doomednum: 2003, spawnstate: S_LAUN, flags: MF_SPECIAL, ..d }, // MT_MISC27
        MobjInfo { doomednum: 2004, spawnstate: S_PLAS, flags: MF_SPECIAL, ..d }, // MT_MISC28
        MobjInfo { doomednum: 2001, spawnstate: S_SHOT, flags: MF_SPECIAL, ..d }, // MT_SHOTGUN
        MobjInfo { doomednum: 82, spawnstate: S_SHOT2, flags: MF_SPECIAL, ..d }, // MT_SUPERSHOTGUN
        MobjInfo { doomednum: 85, spawnstate: S_TECHLAMP, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC29
        MobjInfo { doomednum: 86, spawnstate: S_TECH2LAMP, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC30
        MobjInfo { doomednum: 2028, spawnstate: S_COLU, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC31
        MobjInfo { doomednum: 30, spawnstate: S_TALLGRNCOL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC32
        MobjInfo { doomednum: 31, spawnstate: S_SHRTGRNCOL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC33
        MobjInfo { doomednum: 32, spawnstate: S_TALLREDCOL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC34
        MobjInfo { doomednum: 33, spawnstate: S_SHRTREDCOL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC35
        MobjInfo { doomednum: 37, spawnstate: S_SKULLCOL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC36
        MobjInfo { doomednum: 36, spawnstate: S_HEARTCOL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC37
        MobjInfo { doomednum: 41, spawnstate: S_EVILEYE, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC38
        MobjInfo { doomednum: 42, spawnstate: S_FLOATSKULL, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC39
        MobjInfo { doomednum: 43, spawnstate: S_TORCHTREE, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC40
        MobjInfo { doomednum: 44, spawnstate: S_BLUETORCH, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC41
        MobjInfo { doomednum: 45, spawnstate: S_GREENTORCH, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC42
        MobjInfo { doomednum: 46, spawnstate: S_REDTORCH, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC43
        MobjInfo { doomednum: 55, spawnstate: S_BTORCHSHRT, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC44
        MobjInfo { doomednum: 56, spawnstate: S_GTORCHSHRT, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC45
        MobjInfo { doomednum: 57, spawnstate: S_RTORCHSHRT, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC46
        MobjInfo { doomednum: 47, spawnstate: S_STALAGTITE, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC47
        MobjInfo { doomednum: 48, spawnstate: S_TECHPILLAR, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC48
        MobjInfo { doomednum: 34, spawnstate: S_CANDLESTIK, radius: 20 * F, flags: 0, ..d }, // MT_MISC49
        MobjInfo { doomednum: 35, spawnstate: S_CANDELABRA, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC50
        MobjInfo { doomednum: 49, spawnstate: S_BLOODYTWITCH, radius: 16 * F, height: 68 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC51
        MobjInfo { doomednum: 50, spawnstate: S_MEAT2, radius: 16 * F, height: 84 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC52
        MobjInfo { doomednum: 51, spawnstate: S_MEAT3, radius: 16 * F, height: 84 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC53
        MobjInfo { doomednum: 52, spawnstate: S_MEAT4, radius: 16 * F, height: 68 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC54
        MobjInfo { doomednum: 53, spawnstate: S_MEAT5, radius: 16 * F, height: 52 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC55
        MobjInfo { doomednum: 59, spawnstate: S_MEAT2, radius: 20 * F, height: 84 * F, flags: MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC56
        MobjInfo { doomednum: 60, spawnstate: S_MEAT4, radius: 20 * F, height: 68 * F, flags: MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC57
        MobjInfo { doomednum: 61, spawnstate: S_MEAT3, radius: 20 * F, height: 52 * F, flags: MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC58
        MobjInfo { doomednum: 62, spawnstate: S_MEAT5, radius: 20 * F, height: 52 * F, flags: MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC59
        MobjInfo { doomednum: 63, spawnstate: S_BLOODYTWITCH, radius: 20 * F, height: 68 * F, flags: MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC60
        MobjInfo { doomednum: 22, spawnstate: S_HEAD_DIE6, flags: 0, ..d }, // MT_MISC61
        MobjInfo { doomednum: 15, spawnstate: S_PLAY_DIE7, flags: 0, ..d }, // MT_MISC62
        MobjInfo { doomednum: 18, spawnstate: S_POSS_DIE5, flags: 0, ..d }, // MT_MISC63
        MobjInfo { doomednum: 21, spawnstate: S_SARG_DIE6, flags: 0, ..d }, // MT_MISC64
        MobjInfo { doomednum: 23, spawnstate: S_SKULL_DIE6, flags: 0, ..d }, // MT_MISC65
        MobjInfo { doomednum: 20, spawnstate: S_TROO_DIE5, flags: 0, ..d }, // MT_MISC66
        MobjInfo { doomednum: 19, spawnstate: S_SPOS_DIE5, flags: 0, ..d }, // MT_MISC67
        MobjInfo { doomednum: 10, spawnstate: S_PLAY_XDIE9, flags: 0, ..d }, // MT_MISC68
        MobjInfo { doomednum: 12, spawnstate: S_PLAY_XDIE9, flags: 0, ..d }, // MT_MISC69
        MobjInfo { doomednum: 28, spawnstate: S_HEADSONSTICK, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC70
        MobjInfo { doomednum: 24, spawnstate: S_GIBS, flags: 0, ..d }, // MT_MISC71
        MobjInfo { doomednum: 27, spawnstate: S_HEADONASTICK, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC72
        MobjInfo { doomednum: 29, spawnstate: S_HEADCANDLES, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC73
        MobjInfo { doomednum: 25, spawnstate: S_DEADSTICK, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC74
        MobjInfo { doomednum: 26, spawnstate: S_LIVESTICK, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC75
        MobjInfo { doomednum: 54, spawnstate: S_BIGTREE, radius: 32 * F, flags: MF_SOLID, ..d }, // MT_MISC76
        MobjInfo { doomednum: 70, spawnstate: S_BBAR1, radius: 16 * F, flags: MF_SOLID, ..d }, // MT_MISC77
        MobjInfo { doomednum: 73, spawnstate: S_HANGNOGUTS, radius: 16 * F, height: 88 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC78
        MobjInfo { doomednum: 74, spawnstate: S_HANGBNOBRAIN, radius: 16 * F, height: 88 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC79
        MobjInfo { doomednum: 75, spawnstate: S_HANGTLOOKDN, radius: 16 * F, height: 64 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC80
        MobjInfo { doomednum: 76, spawnstate: S_HANGTSKULL, radius: 16 * F, height: 64 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC81
        MobjInfo { doomednum: 77, spawnstate: S_HANGTLOOKUP, radius: 16 * F, height: 64 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC82
        MobjInfo { doomednum: 78, spawnstate: S_HANGTNOBRAIN, radius: 16 * F, height: 64 * F, flags: MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, ..d }, // MT_MISC83
        MobjInfo { doomednum: 79, spawnstate: S_COLONGIBS, flags: MF_NOBLOCKMAP, ..d }, // MT_MISC84
        MobjInfo { doomednum: 80, spawnstate: S_SMALLPOOL, flags: MF_NOBLOCKMAP, ..d }, // MT_MISC85
        MobjInfo { doomednum: 81, spawnstate: S_BRAINSTEM, flags: MF_NOBLOCKMAP, ..d }, // MT_MISC86
    ]
}

pub fn default_strings() -> HashMap<String, String> {
    let list: &[(&str, &str)] = &[
        ("PRESSKEY", "press a key."),
        ("PRESSYN", "press y or n."),
        ("QUITMSG", "are you sure you want to\nquit this great game?"),
        ("LOADNET", "you can't do load while in a net game!\n\npress a key."),
        ("QLOADNET", "you can't quickload during a netgame!\n\npress a key."),
        ("QSAVESPOT", "you haven't picked a quicksave slot yet!\n\npress a key."),
        ("SAVEDEAD", "you can't save if you aren't playing!\n\npress a key."),
        ("QSPROMPT", "quicksave over your game named\n\n'%s'?\n\npress y or n."),
        ("QLPROMPT", "do you want to quickload the game named\n\n'%s'?\n\npress y or n."),
        ("NEWGAME", "you can't start a new game\nwhile in a network game.\n\npress a key."),
        ("NIGHTMARE", "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n."),
        ("SWSTRING", "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key."),
        ("MSGOFF", "Messages OFF"),
        ("MSGON", "Messages ON"),
        ("NETEND", "you can't end a netgame!\n\npress a key."),
        ("ENDGAME", "are you sure you want to end the game?\n\npress y or n."),
        ("DOSY", "(press y to quit to dos.)"),
        ("DETAILHI", "High detail"),
        ("DETAILLO", "Low detail"),
        ("GAMMALVL0", "Gamma correction OFF"),
        ("GAMMALVL1", "Gamma correction level 1"),
        ("GAMMALVL2", "Gamma correction level 2"),
        ("GAMMALVL3", "Gamma correction level 3"),
        ("GAMMALVL4", "Gamma correction level 4"),
        ("EMPTYSTRING", "empty slot"),
        ("GOTARMOR", "Picked up the armor."),
        ("GOTMEGA", "Picked up the MegaArmor!"),
        ("GOTHTHBONUS", "Picked up a health bonus."),
        ("GOTARMBONUS", "Picked up an armor bonus."),
        ("GOTSTIM", "Picked up a stimpack."),
        ("GOTMEDINEED", "Picked up a medikit that you REALLY need!"),
        ("GOTMEDIKIT", "Picked up a medikit."),
        ("GOTSUPER", "Supercharge!"),
        ("GOTBLUECARD", "Picked up a blue keycard."),
        ("GOTYELWCARD", "Picked up a yellow keycard."),
        ("GOTREDCARD", "Picked up a red keycard."),
        ("GOTBLUESKUL", "Picked up a blue skull key."),
        ("GOTYELWSKUL", "Picked up a yellow skull key."),
        ("GOTREDSKULL", "Picked up a red skull key."),
        ("GOTINVUL", "Invulnerability!"),
        ("GOTBERSERK", "Berserk!"),
        ("GOTINVIS", "Partial Invisibility"),
        ("GOTSUIT", "Radiation Shielding Suit"),
        ("GOTMAP", "Computer Area Map"),
        ("GOTVISOR", "Light Amplification Visor"),
        ("GOTMSPHERE", "MegaSphere!"),
        ("GOTCLIP", "Picked up a clip."),
        ("GOTCLIPBOX", "Picked up a box of bullets."),
        ("GOTROCKET", "Picked up a rocket."),
        ("GOTROCKBOX", "Picked up a box of rockets."),
        ("GOTCELL", "Picked up an energy cell."),
        ("GOTCELLBOX", "Picked up an energy cell pack."),
        ("GOTSHELLS", "Picked up 4 shotgun shells."),
        ("GOTSHELLBOX", "Picked up a box of shotgun shells."),
        ("GOTBACKPACK", "Picked up a backpack full of ammo!"),
        ("GOTBFG9000", "You got the BFG9000!  Oh, yes."),
        ("GOTCHAINGUN", "You got the chaingun!"),
        ("GOTCHAINSAW", "A chainsaw!  Find some meat!"),
        ("GOTLAUNCHER", "You got the rocket launcher!"),
        ("GOTPLASMA", "You got the plasma gun!"),
        ("GOTSHOTGUN", "You got the shotgun!"),
        ("GOTSHOTGUN2", "You got the super shotgun!"),
        ("PD_BLUEO", "You need a blue key to activate this object"),
        ("PD_REDO", "You need a red key to activate this object"),
        ("PD_YELLOWO", "You need a yellow key to activate this object"),
        ("PD_BLUEK", "You need a blue key to open this door"),
        ("PD_REDK", "You need a red key to open this door"),
        ("PD_YELLOWK", "You need a yellow key to open this door"),
        ("GGSAVED", "game saved."),
        ("HUSTR_MSGU", "[Message unsent]"),
        ("HUSTR_E1M1", "E1M1: Hangar"),
        ("HUSTR_E1M2", "E1M2: Nuclear Plant"),
        ("HUSTR_E1M3", "E1M3: Toxin Refinery"),
        ("HUSTR_E1M4", "E1M4: Command Control"),
        ("HUSTR_E1M5", "E1M5: Phobos Lab"),
        ("HUSTR_E1M6", "E1M6: Central Processing"),
        ("HUSTR_E1M7", "E1M7: Computer Station"),
        ("HUSTR_E1M8", "E1M8: Phobos Anomaly"),
        ("HUSTR_E1M9", "E1M9: Military Base"),
        ("HUSTR_E2M1", "E2M1: Deimos Anomaly"),
        ("HUSTR_E2M2", "E2M2: Containment Area"),
        ("HUSTR_E2M3", "E2M3: Refinery"),
        ("HUSTR_E2M4", "E2M4: Deimos Lab"),
        ("HUSTR_E2M5", "E2M5: Command Center"),
        ("HUSTR_E2M6", "E2M6: Halls of the Damned"),
        ("HUSTR_E2M7", "E2M7: Spawning Vats"),
        ("HUSTR_E2M8", "E2M8: Tower of Babel"),
        ("HUSTR_E2M9", "E2M9: Fortress of Mystery"),
        ("HUSTR_E3M1", "E3M1: Hell Keep"),
        ("HUSTR_E3M2", "E3M2: Slough of Despair"),
        ("HUSTR_E3M3", "E3M3: Pandemonium"),
        ("HUSTR_E3M4", "E3M4: House of Pain"),
        ("HUSTR_E3M5", "E3M5: Unholy Cathedral"),
        ("HUSTR_E3M6", "E3M6: Mt. Erebus"),
        ("HUSTR_E3M7", "E3M7: Limbo"),
        ("HUSTR_E3M8", "E3M8: Dis"),
        ("HUSTR_E3M9", "E3M9: Warrens"),
        ("HUSTR_E4M1", "E4M1: Hell Beneath"),
        ("HUSTR_E4M2", "E4M2: Perfect Hatred"),
        ("HUSTR_E4M3", "E4M3: Sever The Wicked"),
        ("HUSTR_E4M4", "E4M4: Unruly Evil"),
        ("HUSTR_E4M5", "E4M5: They Will Repent"),
        ("HUSTR_E4M6", "E4M6: Against Thee Wickedly"),
        ("HUSTR_E4M7", "E4M7: And Hell Followed"),
        ("HUSTR_E4M8", "E4M8: Unto The Cruel"),
        ("HUSTR_E4M9", "E4M9: Fear"),
        ("HUSTR_1", "level 1: entryway"),
        ("HUSTR_2", "level 2: underhalls"),
        ("HUSTR_3", "level 3: the gantlet"),
        ("HUSTR_4", "level 4: the focus"),
        ("HUSTR_5", "level 5: the waste tunnels"),
        ("HUSTR_6", "level 6: the crusher"),
        ("HUSTR_7", "level 7: dead simple"),
        ("HUSTR_8", "level 8: tricks and traps"),
        ("HUSTR_9", "level 9: the pit"),
        ("HUSTR_10", "level 10: refueling base"),
        ("HUSTR_11", "level 11: 'o' of destruction!"),
        ("HUSTR_12", "level 12: the factory"),
        ("HUSTR_13", "level 13: downtown"),
        ("HUSTR_14", "level 14: the inmost dens"),
        ("HUSTR_15", "level 15: industrial zone"),
        ("HUSTR_16", "level 16: suburbs"),
        ("HUSTR_17", "level 17: tenements"),
        ("HUSTR_18", "level 18: the courtyard"),
        ("HUSTR_19", "level 19: the citadel"),
        ("HUSTR_20", "level 20: gotcha!"),
        ("HUSTR_21", "level 21: nirvana"),
        ("HUSTR_22", "level 22: the catacombs"),
        ("HUSTR_23", "level 23: barrels o' fun"),
        ("HUSTR_24", "level 24: the chasm"),
        ("HUSTR_25", "level 25: bloodfalls"),
        ("HUSTR_26", "level 26: the abandoned mines"),
        ("HUSTR_27", "level 27: monster condo"),
        ("HUSTR_28", "level 28: the spirit world"),
        ("HUSTR_29", "level 29: the living end"),
        ("HUSTR_30", "level 30: icon of sin"),
        ("HUSTR_31", "level 31: wolfenstein"),
        ("HUSTR_32", "level 32: grosse"),
        ("HUSTR_CHATMACRO1", "I'm ready to kick butt!"),
        ("HUSTR_CHATMACRO2", "I'm OK."),
        ("HUSTR_CHATMACRO3", "I'm not looking too good!"),
        ("HUSTR_CHATMACRO4", "Help!"),
        ("HUSTR_CHATMACRO5", "You suck!"),
        ("HUSTR_CHATMACRO6", "Next time, scumbag..."),
        ("HUSTR_CHATMACRO7", "Come here!"),
        ("HUSTR_CHATMACRO8", "I'll take care of it."),
        ("HUSTR_CHATMACRO9", "Yes"),
        ("HUSTR_CHATMACRO0", "No"),
        ("HUSTR_TALKTOSELF1", "You mumble to yourself"),
        ("HUSTR_TALKTOSELF2", "Who's there?"),
        ("HUSTR_TALKTOSELF3", "You scare yourself"),
        ("HUSTR_TALKTOSELF4", "You start to rave"),
        ("HUSTR_TALKTOSELF5", "You've lost it..."),
        ("HUSTR_MESSAGESENT", "[Message Sent]"),
        ("HUSTR_PLRGREEN", "Green: "),
        ("HUSTR_PLRINDIGO", "Indigo: "),
        ("HUSTR_PLRBROWN", "Brown: "),
        ("HUSTR_PLRRED", "Red: "),
        ("AMSTR_FOLLOWON", "Follow Mode ON"),
        ("AMSTR_FOLLOWOFF", "Follow Mode OFF"),
        ("AMSTR_GRIDON", "Grid ON"),
        ("AMSTR_GRIDOFF", "Grid OFF"),
        ("AMSTR_MARKEDSPOT", "Marked Spot"),
        ("AMSTR_MARKSCLEARED", "All Marks Cleared"),
        ("STSTR_MUS", "Music Change"),
        ("STSTR_NOMUS", "IMPOSSIBLE SELECTION"),
        ("STSTR_DQDON", "Degreelessness Mode On"),
        ("STSTR_DQDOFF", "Degreelessness Mode Off"),
        ("STSTR_KFAADDED", "Very Happy Ammo Added"),
        ("STSTR_FAADDED", "Ammo (no keys) Added"),
        ("STSTR_NCON", "No Clipping Mode ON"),
        ("STSTR_NCOFF", "No Clipping Mode OFF"),
        ("STSTR_BEHOLD", "inVuln, Str, Inviso, Rad, Allmap, or Lite-amp"),
        ("STSTR_BEHOLDX", "Power-up Toggled"),
        ("STSTR_CHOPPERS", "... doesn't suck - GM"),
        ("STSTR_CLEV", "Changing Level..."),
        ("E1TEXT", "Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n"),
        ("E2TEXT", "You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno."),
        ("E3TEXT", "The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ..."),
        ("E4TEXT", "the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!"),
        ("C1TEXT", "YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE."),
        ("C2TEXT", "YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY."),
        ("C3TEXT", "YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?"),
        ("C4TEXT", "THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n"),
        ("C5TEXT", "CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE."),
        ("C6TEXT", "CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n"),
        ("CC_ZOMBIE", "ZOMBIEMAN"),
        ("CC_SHOTGUN", "SHOTGUN GUY"),
        ("CC_HEAVY", "HEAVY WEAPON DUDE"),
        ("CC_IMP", "IMP"),
        ("CC_DEMON", "DEMON"),
        ("CC_LOST", "LOST SOUL"),
        ("CC_CACO", "CACODEMON"),
        ("CC_HELL", "HELL KNIGHT"),
        ("CC_BARON", "BARON OF HELL"),
        ("CC_ARACH", "ARACHNOTRON"),
        ("CC_PAIN", "PAIN ELEMENTAL"),
        ("CC_REVEN", "REVENANT"),
        ("CC_MANCU", "MANCUBUS"),
        ("CC_ARCH", "ARCH-VILE"),
        ("CC_SPIDER", "THE SPIDER MASTERMIND"),
        ("CC_CYBER", "THE CYBERDEMON"),
        ("CC_HERO", "OUR HERO"),
        ("BGFLATE1", "FLOOR4_8"),
        ("BGFLATE2", "SFLR6_1"),
        ("BGFLATE3", "MFLR8_4"),
        ("BGFLATE4", "MFLR8_3"),
        ("BGFLAT06", "SLIME16"),
        ("BGFLAT11", "RROCK14"),
        ("BGFLAT20", "RROCK07"),
        ("BGFLAT30", "RROCK17"),
        ("BGFLAT15", "RROCK13"),
        ("BGFLAT31", "RROCK19"),
        ("BGCASTCALL", "BOSSBACK"),
        ("QUITMSG1", "please don't leave, there's more\ndemons to toast!"),
        ("QUITMSG2", "let's beat it -- this is turning\ninto a bloodbath!"),
        ("QUITMSG3", "i wouldn't leave if i were you.\ndos is much worse."),
        ("QUITMSG4", "you're trying to say you like dos\nbetter than me, right?"),
        ("QUITMSG5", "don't leave yet -- there's a\ndemon around that corner!"),
        ("QUITMSG6", "ya know, next time you come in here\ni'm gonna toast ya."),
        ("QUITMSG7", "go ahead and leave. see if i care."),
        ("QUITMSG8", "you want to quit?\nthen, thou hast lost an eighth!"),
        ("QUITMSG9", "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!"),
        ("QUITMSG10", "get outta here and go back\nto your boring programs."),
        ("QUITMSG11", "if i were your boss, i'd \n deathmatch ya in a minute!"),
        ("QUITMSG12", "look, bud. you leave now\nand you forfeit your body count!"),
        ("QUITMSG13", "just leave. when you come\nback, i'll be waiting with a bat."),
        ("QUITMSG14", "you're lucky i don't smack\nyou for thinking about leaving."),
    ];
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub fn default_pars() -> HashMap<(i32, i32), i32> {
    let mut p = HashMap::new();
    for (m, t) in [30, 75, 120, 90, 165, 180, 180, 30, 165].iter().enumerate() { p.insert((1, m as i32 + 1), *t); }
    for (m, t) in [90, 90, 90, 120, 90, 360, 240, 30, 170].iter().enumerate() { p.insert((2, m as i32 + 1), *t); }
    for (m, t) in [90, 45, 90, 150, 90, 90, 165, 30, 135].iter().enumerate() { p.insert((3, m as i32 + 1), *t); }
    for (m, t) in [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30].iter().enumerate() { p.insert((0, m as i32 + 1), *t); }
    p
}

pub fn default_cheats() -> HashMap<String, String> {
    ["idmus", "iddqd", "idkfa", "idfa", "idclip", "idspispopd", "idbehold", "idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl", "idchoppers", "idclev", "idmypos", "iddt"].iter().map(|c| (c.to_string(), c.to_string())).collect()
}

pub fn sfx_table() -> Vec<SfxInfo> {
    let list: &[(&str, i32)] = &[("none", 0), ("pistol", 64), ("shotgn", 64), ("sgcock", 64), ("dshtgn", 64), ("dbopn", 64), ("dbcls", 64), ("dbload", 64), ("plasma", 64), ("bfg", 64), ("sawup", 64), ("sawidl", 118), ("sawful", 64), ("sawhit", 64), ("rlaunc", 64), ("rxplod", 70), ("firsht", 70), ("firxpl", 70), ("pstart", 100), ("pstop", 100), ("doropn", 100), ("dorcls", 100), ("stnmov", 119), ("swtchn", 78), ("swtchx", 78), ("plpain", 96), ("dmpain", 96), ("popain", 96), ("vipain", 96), ("mnpain", 96), ("pepain", 96), ("slop", 78), ("itemup", 78), ("wpnup", 78), ("oof", 96), ("telept", 32), ("posit1", 98), ("posit2", 98), ("posit3", 98), ("bgsit1", 98), ("bgsit2", 98), ("sgtsit", 98), ("cacsit", 98), ("brssit", 94), ("cybsit", 92), ("spisit", 90), ("bspsit", 90), ("kntsit", 90), ("vilsit", 90), ("mansit", 90), ("pesit", 90), ("sklatk", 70), ("sgtatk", 70), ("skepch", 70), ("vilatk", 70), ("claw", 70), ("skeswg", 70), ("pldeth", 32), ("pdiehi", 32), ("podth1", 70), ("podth2", 70), ("podth3", 70), ("bgdth1", 70), ("bgdth2", 70), ("sgtdth", 70), ("cacdth", 70), ("skldth", 70), ("brsdth", 32), ("cybdth", 32), ("spidth", 32), ("bspdth", 32), ("vildth", 32), ("kntdth", 32), ("pedth", 32), ("skedth", 32), ("posact", 120), ("bgact", 120), ("dmact", 120), ("bspact", 100), ("bspwlk", 100), ("vilact", 100), ("noway", 78), ("barexp", 60), ("punch", 64), ("hoof", 70), ("metal", 70), ("chgun", 64), ("tink", 60), ("bdopn", 100), ("bdcls", 100), ("itmbk", 100), ("flame", 32), ("flamst", 32), ("getpow", 60), ("bospit", 70), ("boscub", 70), ("bossit", 70), ("bospn", 70), ("bosdth", 70), ("manatk", 70), ("mandth", 70), ("sssit", 70), ("ssdth", 70), ("keenpn", 70), ("keendt", 70), ("skeact", 70), ("skesit", 70), ("skeatk", 70), ("radio", 60)];
    list.iter()
        .map(|&(n, p)| {
            let link = if n == "chgun" { Some(SFX_PISTOL) } else { None };
            SfxInfo { name: n.to_string(), priority: p, link, pitch: if link.is_some() { 150 } else { -1 }, volume: if link.is_some() { 0 } else { -1 } }
        })
        .collect()
}

pub fn weapon_table() -> Vec<WeaponInfo> {
    let w = |ammo, upstate, downstate, readystate, atkstate, flashstate| WeaponInfo { ammo, upstate, downstate, readystate, atkstate, flashstate };
    vec![
        w(AM_NOAMMO, S_PUNCHUP, S_PUNCHDOWN, S_PUNCH, S_PUNCH1, S_NULL),
        w(AM_CLIP, S_PISTOLUP, S_PISTOLDOWN, S_PISTOL, S_PISTOL1, S_PISTOLFLASH),
        w(AM_SHELL, S_SGUNUP, S_SGUNDOWN, S_SGUN, S_SGUN1, S_SGUNFLASH1),
        w(AM_CLIP, S_CHAINUP, S_CHAINDOWN, S_CHAIN, S_CHAIN1, S_CHAINFLASH1),
        w(AM_MISL, S_MISSILEUP, S_MISSILEDOWN, S_MISSILE, S_MISSILE1, S_MISSILEFLASH1),
        w(AM_CELL, S_PLASMAUP, S_PLASMADOWN, S_PLASMA, S_PLASMA1, S_PLASMAFLASH1),
        w(AM_CELL, S_BFGUP, S_BFGDOWN, S_BFG, S_BFG1, S_BFGFLASH1),
        w(AM_NOAMMO, S_SAWUP, S_SAWDOWN, S_SAW, S_SAW1, S_NULL),
        w(AM_SHELL, S_DSGUNUP, S_DSGUNDOWN, S_DSGUN, S_DSGUN1, S_DSGUNFLASH1),
    ]
}

pub const SPRNAMES: [&str; NUMSPRITES] = ["TROO", "SHTG", "PUNG", "PISG", "PISF", "SHTF", "SHT2", "CHGG", "CHGF", "MISG", "MISF", "SAWG", "PLSG", "PLSF", "BFGG", "BFGF", "BLUD", "PUFF", "BAL1", "BAL2", "PLSS", "PLSE", "MISL", "BFS1", "BFE1", "BFE2", "TFOG", "IFOG", "PLAY", "POSS", "SPOS", "VILE", "FIRE", "FATB", "FBXP", "SKEL", "MANF", "FATT", "CPOS", "SARG", "HEAD", "BAL7", "BOSS", "BOS2", "SKUL", "SPID", "BSPI", "APLS", "APBX", "CYBR", "PAIN", "SSWV", "KEEN", "BBRN", "BOSF", "ARM1", "ARM2", "BAR1", "BEXP", "FCAN", "BON1", "BON2", "BKEY", "RKEY", "YKEY", "BSKU", "RSKU", "YSKU", "STIM", "MEDI", "SOUL", "PINV", "PSTR", "PINS", "MEGA", "SUIT", "PMAP", "PVIS", "CLIP", "AMMO", "ROCK", "BROK", "CELL", "CELP", "SHEL", "SBOX", "BPAK", "BFUG", "MGUN", "CSAW", "LAUN", "PLAS", "SHOT", "SGN2", "COLU", "SMT2", "GOR1", "POL2", "POL5", "POL4", "POL3", "POL1", "POL6", "GOR2", "GOR3", "GOR4", "GOR5", "SMIT", "COL1", "COL2", "COL3", "COL4", "CAND", "CBRA", "COL6", "TRE1", "TRE2", "ELEC", "CEYE", "FSKU", "COL5", "TBLU", "TGRN", "TRED", "SMBT", "SMGT", "SMRT", "HDB1", "HDB2", "HDB3", "HDB4", "HDB5", "HDB6", "POB1", "POB2", "BRS1", "TLMP", "TLP2"];

impl Info {
    pub fn new() -> Info {
        Info {
            states: STATES.to_vec(),
            mobjinfo: mobjinfo_table(),
            sprnames: SPRNAMES.iter().map(|s| s.to_string()).collect(),
            sfx: sfx_table(),
            weapons: weapon_table(),
            misc: Misc {
                initial_health: 100,
                initial_bullets: 50,
                max_health: 200,
                max_armor: 200,
                green_armor_class: 1,
                blue_armor_class: 2,
                max_soulsphere: 200,
                soulsphere_health: 100,
                megasphere_health: 200,
                god_mode_health: 100,
                idfa_armor: 200,
                idfa_armor_class: 2,
                idkfa_armor: 200,
                idkfa_armor_class: 2,
                bfg_cells_per_shot: 40,
                monsters_infight: false,
                maxammo: [200, 50, 300, 50],
                clipammo: [10, 4, 20, 1],
            },
            strings: default_strings(),
            pars: default_pars(),
            cheats: default_cheats(),
        }
    }
}

impl Default for Info {
    fn default() -> Self {
        Info::new()
    }
}
