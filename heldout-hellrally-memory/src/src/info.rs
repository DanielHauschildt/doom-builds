//! DOOM v1.9 info tables (info.c / info.h / sounds.c / sounds.h), transcribed to Rust.
//!
//! Original: Copyright (C) 1993-1996 id Software, Inc. Released under the GNU GPL v2.
//! Indexes and ordering match the original enums (statenum_t, mobjtype_t, spritenum_t,
//! sfxenum_t, musicenum_t) so DEHACKED patches and demos line up.

#![allow(dead_code, non_upper_case_globals, clippy::too_many_arguments)]

/// FRACUNIT (16.16 fixed point one).
const F: i32 = 65536;
/// Fullbright frame flag.
const B: u32 = 0x8000;

/// Action functions referenced by the state table (`A_` prefix removed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None, Light0, WeaponReady, Lower, Raise, Punch, ReFire, FirePistol, Light1, FireShotgun, Light2, FireShotgun2, CheckReload, OpenShotgun2, LoadShotgun2, CloseShotgun2, FireCGun, GunFlash, FireMissile, Saw, FirePlasma, BFGsound, FireBFG, BFGSpray, Explode, Pain, PlayerScream, Fall, XScream, Look, Chase, FaceTarget, PosAttack, Scream, SPosAttack, VileChase, VileStart, VileTarget, VileAttack, StartFire, Fire, FireCrackle, Tracer, SkelWhoosh, SkelFist, SkelMissile, FatRaise, FatAttack1, FatAttack2, FatAttack3, BossDeath, CPosAttack, CPosRefire, TroopAttack, SargAttack, HeadAttack, BruisAttack, SkullAttack, Metal, SpidRefire, BabyMetal, BspiAttack, Hoof, CyberAttack, PainAttack, PainDie, KeenDie, BrainPain, BrainScream, BrainDie, BrainAwake, BrainSpit, SpawnSound, SpawnFly, BrainExplode,
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: u16,
    /// Frame number; bit 0x8000 = fullbright.
    pub frame: u32,
    pub tics: i32,
    pub action: Action,
    pub next: u16,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: u16,
    pub spawnhealth: i32,
    pub seestate: u16,
    pub seesound: u16,
    pub reactiontime: i32,
    pub attacksound: u16,
    pub painstate: u16,
    pub painchance: i32,
    pub painsound: u16,
    pub meleestate: u16,
    pub missilestate: u16,
    pub deathstate: u16,
    pub xdeathstate: u16,
    pub deathsound: u16,
    /// Fixed point for missiles, plain integer for monsters (as in info.c).
    pub speed: i32,
    /// Fixed point 16.16.
    pub radius: i32,
    /// Fixed point 16.16.
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: u16,
    pub flags: u32,
    pub raisestate: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct SfxInfo {
    /// Lump name, lowercase, without the "ds" prefix.
    pub name: &'static str,
    pub priority: i32,
    /// Index of linked sfx (0 = none).
    pub link: u16,
    pub pitch: i32,
    pub volume: i32,
}

pub const NUMSPRITES: usize = 138;
pub const NUMSTATES: usize = 967;
pub const NUMMOBJTYPES: usize = 137;
pub const NUMSFX: usize = 109;
pub const NUMMUSIC: usize = 68;

// mobj flags (p_mobj.h)
pub const MF_SPECIAL: u32 = 0x1;
pub const MF_SOLID: u32 = 0x2;
pub const MF_SHOOTABLE: u32 = 0x4;
pub const MF_NOSECTOR: u32 = 0x8;
pub const MF_NOBLOCKMAP: u32 = 0x10;
pub const MF_AMBUSH: u32 = 0x20;
pub const MF_JUSTHIT: u32 = 0x40;
pub const MF_JUSTATTACKED: u32 = 0x80;
pub const MF_SPAWNCEILING: u32 = 0x100;
pub const MF_NOGRAVITY: u32 = 0x200;
pub const MF_DROPOFF: u32 = 0x400;
pub const MF_PICKUP: u32 = 0x800;
pub const MF_NOCLIP: u32 = 0x1000;
pub const MF_SLIDE: u32 = 0x2000;
pub const MF_FLOAT: u32 = 0x4000;
pub const MF_TELEPORT: u32 = 0x8000;
pub const MF_MISSILE: u32 = 0x10000;
pub const MF_DROPPED: u32 = 0x20000;
pub const MF_SHADOW: u32 = 0x40000;
pub const MF_NOBLOOD: u32 = 0x80000;
pub const MF_CORPSE: u32 = 0x100000;
pub const MF_INFLOAT: u32 = 0x200000;
pub const MF_COUNTKILL: u32 = 0x400000;
pub const MF_COUNTITEM: u32 = 0x800000;
pub const MF_SKULLFLY: u32 = 0x1000000;
pub const MF_NOTDMATCH: u32 = 0x2000000;
pub const MF_TRANSLATION: u32 = 0xc000000;
pub const MF_TRANSSHIFT: u32 = 26;

// spritenum_t
pub const SPR_TROO: u16 = 0;
pub const SPR_SHTG: u16 = 1;
pub const SPR_PUNG: u16 = 2;
pub const SPR_PISG: u16 = 3;
pub const SPR_PISF: u16 = 4;
pub const SPR_SHTF: u16 = 5;
pub const SPR_SHT2: u16 = 6;
pub const SPR_CHGG: u16 = 7;
pub const SPR_CHGF: u16 = 8;
pub const SPR_MISG: u16 = 9;
pub const SPR_MISF: u16 = 10;
pub const SPR_SAWG: u16 = 11;
pub const SPR_PLSG: u16 = 12;
pub const SPR_PLSF: u16 = 13;
pub const SPR_BFGG: u16 = 14;
pub const SPR_BFGF: u16 = 15;
pub const SPR_BLUD: u16 = 16;
pub const SPR_PUFF: u16 = 17;
pub const SPR_BAL1: u16 = 18;
pub const SPR_BAL2: u16 = 19;
pub const SPR_PLSS: u16 = 20;
pub const SPR_PLSE: u16 = 21;
pub const SPR_MISL: u16 = 22;
pub const SPR_BFS1: u16 = 23;
pub const SPR_BFE1: u16 = 24;
pub const SPR_BFE2: u16 = 25;
pub const SPR_TFOG: u16 = 26;
pub const SPR_IFOG: u16 = 27;
pub const SPR_PLAY: u16 = 28;
pub const SPR_POSS: u16 = 29;
pub const SPR_SPOS: u16 = 30;
pub const SPR_VILE: u16 = 31;
pub const SPR_FIRE: u16 = 32;
pub const SPR_FATB: u16 = 33;
pub const SPR_FBXP: u16 = 34;
pub const SPR_SKEL: u16 = 35;
pub const SPR_MANF: u16 = 36;
pub const SPR_FATT: u16 = 37;
pub const SPR_CPOS: u16 = 38;
pub const SPR_SARG: u16 = 39;
pub const SPR_HEAD: u16 = 40;
pub const SPR_BAL7: u16 = 41;
pub const SPR_BOSS: u16 = 42;
pub const SPR_BOS2: u16 = 43;
pub const SPR_SKUL: u16 = 44;
pub const SPR_SPID: u16 = 45;
pub const SPR_BSPI: u16 = 46;
pub const SPR_APLS: u16 = 47;
pub const SPR_APBX: u16 = 48;
pub const SPR_CYBR: u16 = 49;
pub const SPR_PAIN: u16 = 50;
pub const SPR_SSWV: u16 = 51;
pub const SPR_KEEN: u16 = 52;
pub const SPR_BBRN: u16 = 53;
pub const SPR_BOSF: u16 = 54;
pub const SPR_ARM1: u16 = 55;
pub const SPR_ARM2: u16 = 56;
pub const SPR_BAR1: u16 = 57;
pub const SPR_BEXP: u16 = 58;
pub const SPR_FCAN: u16 = 59;
pub const SPR_BON1: u16 = 60;
pub const SPR_BON2: u16 = 61;
pub const SPR_BKEY: u16 = 62;
pub const SPR_RKEY: u16 = 63;
pub const SPR_YKEY: u16 = 64;
pub const SPR_BSKU: u16 = 65;
pub const SPR_RSKU: u16 = 66;
pub const SPR_YSKU: u16 = 67;
pub const SPR_STIM: u16 = 68;
pub const SPR_MEDI: u16 = 69;
pub const SPR_SOUL: u16 = 70;
pub const SPR_PINV: u16 = 71;
pub const SPR_PSTR: u16 = 72;
pub const SPR_PINS: u16 = 73;
pub const SPR_MEGA: u16 = 74;
pub const SPR_SUIT: u16 = 75;
pub const SPR_PMAP: u16 = 76;
pub const SPR_PVIS: u16 = 77;
pub const SPR_CLIP: u16 = 78;
pub const SPR_AMMO: u16 = 79;
pub const SPR_ROCK: u16 = 80;
pub const SPR_BROK: u16 = 81;
pub const SPR_CELL: u16 = 82;
pub const SPR_CELP: u16 = 83;
pub const SPR_SHEL: u16 = 84;
pub const SPR_SBOX: u16 = 85;
pub const SPR_BPAK: u16 = 86;
pub const SPR_BFUG: u16 = 87;
pub const SPR_MGUN: u16 = 88;
pub const SPR_CSAW: u16 = 89;
pub const SPR_LAUN: u16 = 90;
pub const SPR_PLAS: u16 = 91;
pub const SPR_SHOT: u16 = 92;
pub const SPR_SGN2: u16 = 93;
pub const SPR_COLU: u16 = 94;
pub const SPR_SMT2: u16 = 95;
pub const SPR_GOR1: u16 = 96;
pub const SPR_POL2: u16 = 97;
pub const SPR_POL5: u16 = 98;
pub const SPR_POL4: u16 = 99;
pub const SPR_POL3: u16 = 100;
pub const SPR_POL1: u16 = 101;
pub const SPR_POL6: u16 = 102;
pub const SPR_GOR2: u16 = 103;
pub const SPR_GOR3: u16 = 104;
pub const SPR_GOR4: u16 = 105;
pub const SPR_GOR5: u16 = 106;
pub const SPR_SMIT: u16 = 107;
pub const SPR_COL1: u16 = 108;
pub const SPR_COL2: u16 = 109;
pub const SPR_COL3: u16 = 110;
pub const SPR_COL4: u16 = 111;
pub const SPR_CAND: u16 = 112;
pub const SPR_CBRA: u16 = 113;
pub const SPR_COL6: u16 = 114;
pub const SPR_TRE1: u16 = 115;
pub const SPR_TRE2: u16 = 116;
pub const SPR_ELEC: u16 = 117;
pub const SPR_CEYE: u16 = 118;
pub const SPR_FSKU: u16 = 119;
pub const SPR_COL5: u16 = 120;
pub const SPR_TBLU: u16 = 121;
pub const SPR_TGRN: u16 = 122;
pub const SPR_TRED: u16 = 123;
pub const SPR_SMBT: u16 = 124;
pub const SPR_SMGT: u16 = 125;
pub const SPR_SMRT: u16 = 126;
pub const SPR_HDB1: u16 = 127;
pub const SPR_HDB2: u16 = 128;
pub const SPR_HDB3: u16 = 129;
pub const SPR_HDB4: u16 = 130;
pub const SPR_HDB5: u16 = 131;
pub const SPR_HDB6: u16 = 132;
pub const SPR_POB1: u16 = 133;
pub const SPR_POB2: u16 = 134;
pub const SPR_BRS1: u16 = 135;
pub const SPR_TLMP: u16 = 136;
pub const SPR_TLP2: u16 = 137;

pub const SPRNAMES: [&str; NUMSPRITES] = [
    "TROO", "SHTG", "PUNG", "PISG", "PISF", "SHTF", "SHT2", "CHGG", "CHGF", "MISG", "MISF", "SAWG",
    "PLSG", "PLSF", "BFGG", "BFGF", "BLUD", "PUFF", "BAL1", "BAL2", "PLSS", "PLSE", "MISL", "BFS1",
    "BFE1", "BFE2", "TFOG", "IFOG", "PLAY", "POSS", "SPOS", "VILE", "FIRE", "FATB", "FBXP", "SKEL",
    "MANF", "FATT", "CPOS", "SARG", "HEAD", "BAL7", "BOSS", "BOS2", "SKUL", "SPID", "BSPI", "APLS",
    "APBX", "CYBR", "PAIN", "SSWV", "KEEN", "BBRN", "BOSF", "ARM1", "ARM2", "BAR1", "BEXP", "FCAN",
    "BON1", "BON2", "BKEY", "RKEY", "YKEY", "BSKU", "RSKU", "YSKU", "STIM", "MEDI", "SOUL", "PINV",
    "PSTR", "PINS", "MEGA", "SUIT", "PMAP", "PVIS", "CLIP", "AMMO", "ROCK", "BROK", "CELL", "CELP",
    "SHEL", "SBOX", "BPAK", "BFUG", "MGUN", "CSAW", "LAUN", "PLAS", "SHOT", "SGN2", "COLU", "SMT2",
    "GOR1", "POL2", "POL5", "POL4", "POL3", "POL1", "POL6", "GOR2", "GOR3", "GOR4", "GOR5", "SMIT",
    "COL1", "COL2", "COL3", "COL4", "CAND", "CBRA", "COL6", "TRE1", "TRE2", "ELEC", "CEYE", "FSKU",
    "COL5", "TBLU", "TGRN", "TRED", "SMBT", "SMGT", "SMRT", "HDB1", "HDB2", "HDB3", "HDB4", "HDB5",
    "HDB6", "POB1", "POB2", "BRS1", "TLMP", "TLP2",
];

// statenum_t
pub const S_NULL: u16 = 0;
pub const S_LIGHTDONE: u16 = 1;
pub const S_PUNCH: u16 = 2;
pub const S_PUNCHDOWN: u16 = 3;
pub const S_PUNCHUP: u16 = 4;
pub const S_PUNCH1: u16 = 5;
pub const S_PUNCH2: u16 = 6;
pub const S_PUNCH3: u16 = 7;
pub const S_PUNCH4: u16 = 8;
pub const S_PUNCH5: u16 = 9;
pub const S_PISTOL: u16 = 10;
pub const S_PISTOLDOWN: u16 = 11;
pub const S_PISTOLUP: u16 = 12;
pub const S_PISTOL1: u16 = 13;
pub const S_PISTOL2: u16 = 14;
pub const S_PISTOL3: u16 = 15;
pub const S_PISTOL4: u16 = 16;
pub const S_PISTOLFLASH: u16 = 17;
pub const S_SGUN: u16 = 18;
pub const S_SGUNDOWN: u16 = 19;
pub const S_SGUNUP: u16 = 20;
pub const S_SGUN1: u16 = 21;
pub const S_SGUN2: u16 = 22;
pub const S_SGUN3: u16 = 23;
pub const S_SGUN4: u16 = 24;
pub const S_SGUN5: u16 = 25;
pub const S_SGUN6: u16 = 26;
pub const S_SGUN7: u16 = 27;
pub const S_SGUN8: u16 = 28;
pub const S_SGUN9: u16 = 29;
pub const S_SGUNFLASH1: u16 = 30;
pub const S_SGUNFLASH2: u16 = 31;
pub const S_DSGUN: u16 = 32;
pub const S_DSGUNDOWN: u16 = 33;
pub const S_DSGUNUP: u16 = 34;
pub const S_DSGUN1: u16 = 35;
pub const S_DSGUN2: u16 = 36;
pub const S_DSGUN3: u16 = 37;
pub const S_DSGUN4: u16 = 38;
pub const S_DSGUN5: u16 = 39;
pub const S_DSGUN6: u16 = 40;
pub const S_DSGUN7: u16 = 41;
pub const S_DSGUN8: u16 = 42;
pub const S_DSGUN9: u16 = 43;
pub const S_DSGUN10: u16 = 44;
pub const S_DSNR1: u16 = 45;
pub const S_DSNR2: u16 = 46;
pub const S_DSGUNFLASH1: u16 = 47;
pub const S_DSGUNFLASH2: u16 = 48;
pub const S_CHAIN: u16 = 49;
pub const S_CHAINDOWN: u16 = 50;
pub const S_CHAINUP: u16 = 51;
pub const S_CHAIN1: u16 = 52;
pub const S_CHAIN2: u16 = 53;
pub const S_CHAIN3: u16 = 54;
pub const S_CHAINFLASH1: u16 = 55;
pub const S_CHAINFLASH2: u16 = 56;
pub const S_MISSILE: u16 = 57;
pub const S_MISSILEDOWN: u16 = 58;
pub const S_MISSILEUP: u16 = 59;
pub const S_MISSILE1: u16 = 60;
pub const S_MISSILE2: u16 = 61;
pub const S_MISSILE3: u16 = 62;
pub const S_MISSILEFLASH1: u16 = 63;
pub const S_MISSILEFLASH2: u16 = 64;
pub const S_MISSILEFLASH3: u16 = 65;
pub const S_MISSILEFLASH4: u16 = 66;
pub const S_SAW: u16 = 67;
pub const S_SAWB: u16 = 68;
pub const S_SAWDOWN: u16 = 69;
pub const S_SAWUP: u16 = 70;
pub const S_SAW1: u16 = 71;
pub const S_SAW2: u16 = 72;
pub const S_SAW3: u16 = 73;
pub const S_PLASMA: u16 = 74;
pub const S_PLASMADOWN: u16 = 75;
pub const S_PLASMAUP: u16 = 76;
pub const S_PLASMA1: u16 = 77;
pub const S_PLASMA2: u16 = 78;
pub const S_PLASMAFLASH1: u16 = 79;
pub const S_PLASMAFLASH2: u16 = 80;
pub const S_BFG: u16 = 81;
pub const S_BFGDOWN: u16 = 82;
pub const S_BFGUP: u16 = 83;
pub const S_BFG1: u16 = 84;
pub const S_BFG2: u16 = 85;
pub const S_BFG3: u16 = 86;
pub const S_BFG4: u16 = 87;
pub const S_BFGFLASH1: u16 = 88;
pub const S_BFGFLASH2: u16 = 89;
pub const S_BLOOD1: u16 = 90;
pub const S_BLOOD2: u16 = 91;
pub const S_BLOOD3: u16 = 92;
pub const S_PUFF1: u16 = 93;
pub const S_PUFF2: u16 = 94;
pub const S_PUFF3: u16 = 95;
pub const S_PUFF4: u16 = 96;
pub const S_TBALL1: u16 = 97;
pub const S_TBALL2: u16 = 98;
pub const S_TBALLX1: u16 = 99;
pub const S_TBALLX2: u16 = 100;
pub const S_TBALLX3: u16 = 101;
pub const S_RBALL1: u16 = 102;
pub const S_RBALL2: u16 = 103;
pub const S_RBALLX1: u16 = 104;
pub const S_RBALLX2: u16 = 105;
pub const S_RBALLX3: u16 = 106;
pub const S_PLASBALL: u16 = 107;
pub const S_PLASBALL2: u16 = 108;
pub const S_PLASEXP: u16 = 109;
pub const S_PLASEXP2: u16 = 110;
pub const S_PLASEXP3: u16 = 111;
pub const S_PLASEXP4: u16 = 112;
pub const S_PLASEXP5: u16 = 113;
pub const S_ROCKET: u16 = 114;
pub const S_BFGSHOT: u16 = 115;
pub const S_BFGSHOT2: u16 = 116;
pub const S_BFGLAND: u16 = 117;
pub const S_BFGLAND2: u16 = 118;
pub const S_BFGLAND3: u16 = 119;
pub const S_BFGLAND4: u16 = 120;
pub const S_BFGLAND5: u16 = 121;
pub const S_BFGLAND6: u16 = 122;
pub const S_BFGEXP: u16 = 123;
pub const S_BFGEXP2: u16 = 124;
pub const S_BFGEXP3: u16 = 125;
pub const S_BFGEXP4: u16 = 126;
pub const S_EXPLODE1: u16 = 127;
pub const S_EXPLODE2: u16 = 128;
pub const S_EXPLODE3: u16 = 129;
pub const S_TFOG: u16 = 130;
pub const S_TFOG01: u16 = 131;
pub const S_TFOG02: u16 = 132;
pub const S_TFOG2: u16 = 133;
pub const S_TFOG3: u16 = 134;
pub const S_TFOG4: u16 = 135;
pub const S_TFOG5: u16 = 136;
pub const S_TFOG6: u16 = 137;
pub const S_TFOG7: u16 = 138;
pub const S_TFOG8: u16 = 139;
pub const S_TFOG9: u16 = 140;
pub const S_TFOG10: u16 = 141;
pub const S_IFOG: u16 = 142;
pub const S_IFOG01: u16 = 143;
pub const S_IFOG02: u16 = 144;
pub const S_IFOG2: u16 = 145;
pub const S_IFOG3: u16 = 146;
pub const S_IFOG4: u16 = 147;
pub const S_IFOG5: u16 = 148;
pub const S_PLAY: u16 = 149;
pub const S_PLAY_RUN1: u16 = 150;
pub const S_PLAY_RUN2: u16 = 151;
pub const S_PLAY_RUN3: u16 = 152;
pub const S_PLAY_RUN4: u16 = 153;
pub const S_PLAY_ATK1: u16 = 154;
pub const S_PLAY_ATK2: u16 = 155;
pub const S_PLAY_PAIN: u16 = 156;
pub const S_PLAY_PAIN2: u16 = 157;
pub const S_PLAY_DIE1: u16 = 158;
pub const S_PLAY_DIE2: u16 = 159;
pub const S_PLAY_DIE3: u16 = 160;
pub const S_PLAY_DIE4: u16 = 161;
pub const S_PLAY_DIE5: u16 = 162;
pub const S_PLAY_DIE6: u16 = 163;
pub const S_PLAY_DIE7: u16 = 164;
pub const S_PLAY_XDIE1: u16 = 165;
pub const S_PLAY_XDIE2: u16 = 166;
pub const S_PLAY_XDIE3: u16 = 167;
pub const S_PLAY_XDIE4: u16 = 168;
pub const S_PLAY_XDIE5: u16 = 169;
pub const S_PLAY_XDIE6: u16 = 170;
pub const S_PLAY_XDIE7: u16 = 171;
pub const S_PLAY_XDIE8: u16 = 172;
pub const S_PLAY_XDIE9: u16 = 173;
pub const S_POSS_STND: u16 = 174;
pub const S_POSS_STND2: u16 = 175;
pub const S_POSS_RUN1: u16 = 176;
pub const S_POSS_RUN2: u16 = 177;
pub const S_POSS_RUN3: u16 = 178;
pub const S_POSS_RUN4: u16 = 179;
pub const S_POSS_RUN5: u16 = 180;
pub const S_POSS_RUN6: u16 = 181;
pub const S_POSS_RUN7: u16 = 182;
pub const S_POSS_RUN8: u16 = 183;
pub const S_POSS_ATK1: u16 = 184;
pub const S_POSS_ATK2: u16 = 185;
pub const S_POSS_ATK3: u16 = 186;
pub const S_POSS_PAIN: u16 = 187;
pub const S_POSS_PAIN2: u16 = 188;
pub const S_POSS_DIE1: u16 = 189;
pub const S_POSS_DIE2: u16 = 190;
pub const S_POSS_DIE3: u16 = 191;
pub const S_POSS_DIE4: u16 = 192;
pub const S_POSS_DIE5: u16 = 193;
pub const S_POSS_XDIE1: u16 = 194;
pub const S_POSS_XDIE2: u16 = 195;
pub const S_POSS_XDIE3: u16 = 196;
pub const S_POSS_XDIE4: u16 = 197;
pub const S_POSS_XDIE5: u16 = 198;
pub const S_POSS_XDIE6: u16 = 199;
pub const S_POSS_XDIE7: u16 = 200;
pub const S_POSS_XDIE8: u16 = 201;
pub const S_POSS_XDIE9: u16 = 202;
pub const S_POSS_RAISE1: u16 = 203;
pub const S_POSS_RAISE2: u16 = 204;
pub const S_POSS_RAISE3: u16 = 205;
pub const S_POSS_RAISE4: u16 = 206;
pub const S_SPOS_STND: u16 = 207;
pub const S_SPOS_STND2: u16 = 208;
pub const S_SPOS_RUN1: u16 = 209;
pub const S_SPOS_RUN2: u16 = 210;
pub const S_SPOS_RUN3: u16 = 211;
pub const S_SPOS_RUN4: u16 = 212;
pub const S_SPOS_RUN5: u16 = 213;
pub const S_SPOS_RUN6: u16 = 214;
pub const S_SPOS_RUN7: u16 = 215;
pub const S_SPOS_RUN8: u16 = 216;
pub const S_SPOS_ATK1: u16 = 217;
pub const S_SPOS_ATK2: u16 = 218;
pub const S_SPOS_ATK3: u16 = 219;
pub const S_SPOS_PAIN: u16 = 220;
pub const S_SPOS_PAIN2: u16 = 221;
pub const S_SPOS_DIE1: u16 = 222;
pub const S_SPOS_DIE2: u16 = 223;
pub const S_SPOS_DIE3: u16 = 224;
pub const S_SPOS_DIE4: u16 = 225;
pub const S_SPOS_DIE5: u16 = 226;
pub const S_SPOS_XDIE1: u16 = 227;
pub const S_SPOS_XDIE2: u16 = 228;
pub const S_SPOS_XDIE3: u16 = 229;
pub const S_SPOS_XDIE4: u16 = 230;
pub const S_SPOS_XDIE5: u16 = 231;
pub const S_SPOS_XDIE6: u16 = 232;
pub const S_SPOS_XDIE7: u16 = 233;
pub const S_SPOS_XDIE8: u16 = 234;
pub const S_SPOS_XDIE9: u16 = 235;
pub const S_SPOS_RAISE1: u16 = 236;
pub const S_SPOS_RAISE2: u16 = 237;
pub const S_SPOS_RAISE3: u16 = 238;
pub const S_SPOS_RAISE4: u16 = 239;
pub const S_SPOS_RAISE5: u16 = 240;
pub const S_VILE_STND: u16 = 241;
pub const S_VILE_STND2: u16 = 242;
pub const S_VILE_RUN1: u16 = 243;
pub const S_VILE_RUN2: u16 = 244;
pub const S_VILE_RUN3: u16 = 245;
pub const S_VILE_RUN4: u16 = 246;
pub const S_VILE_RUN5: u16 = 247;
pub const S_VILE_RUN6: u16 = 248;
pub const S_VILE_RUN7: u16 = 249;
pub const S_VILE_RUN8: u16 = 250;
pub const S_VILE_RUN9: u16 = 251;
pub const S_VILE_RUN10: u16 = 252;
pub const S_VILE_RUN11: u16 = 253;
pub const S_VILE_RUN12: u16 = 254;
pub const S_VILE_ATK1: u16 = 255;
pub const S_VILE_ATK2: u16 = 256;
pub const S_VILE_ATK3: u16 = 257;
pub const S_VILE_ATK4: u16 = 258;
pub const S_VILE_ATK5: u16 = 259;
pub const S_VILE_ATK6: u16 = 260;
pub const S_VILE_ATK7: u16 = 261;
pub const S_VILE_ATK8: u16 = 262;
pub const S_VILE_ATK9: u16 = 263;
pub const S_VILE_ATK10: u16 = 264;
pub const S_VILE_ATK11: u16 = 265;
pub const S_VILE_HEAL1: u16 = 266;
pub const S_VILE_HEAL2: u16 = 267;
pub const S_VILE_HEAL3: u16 = 268;
pub const S_VILE_PAIN: u16 = 269;
pub const S_VILE_PAIN2: u16 = 270;
pub const S_VILE_DIE1: u16 = 271;
pub const S_VILE_DIE2: u16 = 272;
pub const S_VILE_DIE3: u16 = 273;
pub const S_VILE_DIE4: u16 = 274;
pub const S_VILE_DIE5: u16 = 275;
pub const S_VILE_DIE6: u16 = 276;
pub const S_VILE_DIE7: u16 = 277;
pub const S_VILE_DIE8: u16 = 278;
pub const S_VILE_DIE9: u16 = 279;
pub const S_VILE_DIE10: u16 = 280;
pub const S_FIRE1: u16 = 281;
pub const S_FIRE2: u16 = 282;
pub const S_FIRE3: u16 = 283;
pub const S_FIRE4: u16 = 284;
pub const S_FIRE5: u16 = 285;
pub const S_FIRE6: u16 = 286;
pub const S_FIRE7: u16 = 287;
pub const S_FIRE8: u16 = 288;
pub const S_FIRE9: u16 = 289;
pub const S_FIRE10: u16 = 290;
pub const S_FIRE11: u16 = 291;
pub const S_FIRE12: u16 = 292;
pub const S_FIRE13: u16 = 293;
pub const S_FIRE14: u16 = 294;
pub const S_FIRE15: u16 = 295;
pub const S_FIRE16: u16 = 296;
pub const S_FIRE17: u16 = 297;
pub const S_FIRE18: u16 = 298;
pub const S_FIRE19: u16 = 299;
pub const S_FIRE20: u16 = 300;
pub const S_FIRE21: u16 = 301;
pub const S_FIRE22: u16 = 302;
pub const S_FIRE23: u16 = 303;
pub const S_FIRE24: u16 = 304;
pub const S_FIRE25: u16 = 305;
pub const S_FIRE26: u16 = 306;
pub const S_FIRE27: u16 = 307;
pub const S_FIRE28: u16 = 308;
pub const S_FIRE29: u16 = 309;
pub const S_FIRE30: u16 = 310;
pub const S_SMOKE1: u16 = 311;
pub const S_SMOKE2: u16 = 312;
pub const S_SMOKE3: u16 = 313;
pub const S_SMOKE4: u16 = 314;
pub const S_SMOKE5: u16 = 315;
pub const S_TRACER: u16 = 316;
pub const S_TRACER2: u16 = 317;
pub const S_TRACEEXP1: u16 = 318;
pub const S_TRACEEXP2: u16 = 319;
pub const S_TRACEEXP3: u16 = 320;
pub const S_SKEL_STND: u16 = 321;
pub const S_SKEL_STND2: u16 = 322;
pub const S_SKEL_RUN1: u16 = 323;
pub const S_SKEL_RUN2: u16 = 324;
pub const S_SKEL_RUN3: u16 = 325;
pub const S_SKEL_RUN4: u16 = 326;
pub const S_SKEL_RUN5: u16 = 327;
pub const S_SKEL_RUN6: u16 = 328;
pub const S_SKEL_RUN7: u16 = 329;
pub const S_SKEL_RUN8: u16 = 330;
pub const S_SKEL_RUN9: u16 = 331;
pub const S_SKEL_RUN10: u16 = 332;
pub const S_SKEL_RUN11: u16 = 333;
pub const S_SKEL_RUN12: u16 = 334;
pub const S_SKEL_FIST1: u16 = 335;
pub const S_SKEL_FIST2: u16 = 336;
pub const S_SKEL_FIST3: u16 = 337;
pub const S_SKEL_FIST4: u16 = 338;
pub const S_SKEL_MISS1: u16 = 339;
pub const S_SKEL_MISS2: u16 = 340;
pub const S_SKEL_MISS3: u16 = 341;
pub const S_SKEL_MISS4: u16 = 342;
pub const S_SKEL_PAIN: u16 = 343;
pub const S_SKEL_PAIN2: u16 = 344;
pub const S_SKEL_DIE1: u16 = 345;
pub const S_SKEL_DIE2: u16 = 346;
pub const S_SKEL_DIE3: u16 = 347;
pub const S_SKEL_DIE4: u16 = 348;
pub const S_SKEL_DIE5: u16 = 349;
pub const S_SKEL_DIE6: u16 = 350;
pub const S_SKEL_RAISE1: u16 = 351;
pub const S_SKEL_RAISE2: u16 = 352;
pub const S_SKEL_RAISE3: u16 = 353;
pub const S_SKEL_RAISE4: u16 = 354;
pub const S_SKEL_RAISE5: u16 = 355;
pub const S_SKEL_RAISE6: u16 = 356;
pub const S_FATSHOT1: u16 = 357;
pub const S_FATSHOT2: u16 = 358;
pub const S_FATSHOTX1: u16 = 359;
pub const S_FATSHOTX2: u16 = 360;
pub const S_FATSHOTX3: u16 = 361;
pub const S_FATT_STND: u16 = 362;
pub const S_FATT_STND2: u16 = 363;
pub const S_FATT_RUN1: u16 = 364;
pub const S_FATT_RUN2: u16 = 365;
pub const S_FATT_RUN3: u16 = 366;
pub const S_FATT_RUN4: u16 = 367;
pub const S_FATT_RUN5: u16 = 368;
pub const S_FATT_RUN6: u16 = 369;
pub const S_FATT_RUN7: u16 = 370;
pub const S_FATT_RUN8: u16 = 371;
pub const S_FATT_RUN9: u16 = 372;
pub const S_FATT_RUN10: u16 = 373;
pub const S_FATT_RUN11: u16 = 374;
pub const S_FATT_RUN12: u16 = 375;
pub const S_FATT_ATK1: u16 = 376;
pub const S_FATT_ATK2: u16 = 377;
pub const S_FATT_ATK3: u16 = 378;
pub const S_FATT_ATK4: u16 = 379;
pub const S_FATT_ATK5: u16 = 380;
pub const S_FATT_ATK6: u16 = 381;
pub const S_FATT_ATK7: u16 = 382;
pub const S_FATT_ATK8: u16 = 383;
pub const S_FATT_ATK9: u16 = 384;
pub const S_FATT_ATK10: u16 = 385;
pub const S_FATT_PAIN: u16 = 386;
pub const S_FATT_PAIN2: u16 = 387;
pub const S_FATT_DIE1: u16 = 388;
pub const S_FATT_DIE2: u16 = 389;
pub const S_FATT_DIE3: u16 = 390;
pub const S_FATT_DIE4: u16 = 391;
pub const S_FATT_DIE5: u16 = 392;
pub const S_FATT_DIE6: u16 = 393;
pub const S_FATT_DIE7: u16 = 394;
pub const S_FATT_DIE8: u16 = 395;
pub const S_FATT_DIE9: u16 = 396;
pub const S_FATT_DIE10: u16 = 397;
pub const S_FATT_RAISE1: u16 = 398;
pub const S_FATT_RAISE2: u16 = 399;
pub const S_FATT_RAISE3: u16 = 400;
pub const S_FATT_RAISE4: u16 = 401;
pub const S_FATT_RAISE5: u16 = 402;
pub const S_FATT_RAISE6: u16 = 403;
pub const S_FATT_RAISE7: u16 = 404;
pub const S_FATT_RAISE8: u16 = 405;
pub const S_CPOS_STND: u16 = 406;
pub const S_CPOS_STND2: u16 = 407;
pub const S_CPOS_RUN1: u16 = 408;
pub const S_CPOS_RUN2: u16 = 409;
pub const S_CPOS_RUN3: u16 = 410;
pub const S_CPOS_RUN4: u16 = 411;
pub const S_CPOS_RUN5: u16 = 412;
pub const S_CPOS_RUN6: u16 = 413;
pub const S_CPOS_RUN7: u16 = 414;
pub const S_CPOS_RUN8: u16 = 415;
pub const S_CPOS_ATK1: u16 = 416;
pub const S_CPOS_ATK2: u16 = 417;
pub const S_CPOS_ATK3: u16 = 418;
pub const S_CPOS_ATK4: u16 = 419;
pub const S_CPOS_PAIN: u16 = 420;
pub const S_CPOS_PAIN2: u16 = 421;
pub const S_CPOS_DIE1: u16 = 422;
pub const S_CPOS_DIE2: u16 = 423;
pub const S_CPOS_DIE3: u16 = 424;
pub const S_CPOS_DIE4: u16 = 425;
pub const S_CPOS_DIE5: u16 = 426;
pub const S_CPOS_DIE6: u16 = 427;
pub const S_CPOS_DIE7: u16 = 428;
pub const S_CPOS_XDIE1: u16 = 429;
pub const S_CPOS_XDIE2: u16 = 430;
pub const S_CPOS_XDIE3: u16 = 431;
pub const S_CPOS_XDIE4: u16 = 432;
pub const S_CPOS_XDIE5: u16 = 433;
pub const S_CPOS_XDIE6: u16 = 434;
pub const S_CPOS_RAISE1: u16 = 435;
pub const S_CPOS_RAISE2: u16 = 436;
pub const S_CPOS_RAISE3: u16 = 437;
pub const S_CPOS_RAISE4: u16 = 438;
pub const S_CPOS_RAISE5: u16 = 439;
pub const S_CPOS_RAISE6: u16 = 440;
pub const S_CPOS_RAISE7: u16 = 441;
pub const S_TROO_STND: u16 = 442;
pub const S_TROO_STND2: u16 = 443;
pub const S_TROO_RUN1: u16 = 444;
pub const S_TROO_RUN2: u16 = 445;
pub const S_TROO_RUN3: u16 = 446;
pub const S_TROO_RUN4: u16 = 447;
pub const S_TROO_RUN5: u16 = 448;
pub const S_TROO_RUN6: u16 = 449;
pub const S_TROO_RUN7: u16 = 450;
pub const S_TROO_RUN8: u16 = 451;
pub const S_TROO_ATK1: u16 = 452;
pub const S_TROO_ATK2: u16 = 453;
pub const S_TROO_ATK3: u16 = 454;
pub const S_TROO_PAIN: u16 = 455;
pub const S_TROO_PAIN2: u16 = 456;
pub const S_TROO_DIE1: u16 = 457;
pub const S_TROO_DIE2: u16 = 458;
pub const S_TROO_DIE3: u16 = 459;
pub const S_TROO_DIE4: u16 = 460;
pub const S_TROO_DIE5: u16 = 461;
pub const S_TROO_XDIE1: u16 = 462;
pub const S_TROO_XDIE2: u16 = 463;
pub const S_TROO_XDIE3: u16 = 464;
pub const S_TROO_XDIE4: u16 = 465;
pub const S_TROO_XDIE5: u16 = 466;
pub const S_TROO_XDIE6: u16 = 467;
pub const S_TROO_XDIE7: u16 = 468;
pub const S_TROO_XDIE8: u16 = 469;
pub const S_TROO_RAISE1: u16 = 470;
pub const S_TROO_RAISE2: u16 = 471;
pub const S_TROO_RAISE3: u16 = 472;
pub const S_TROO_RAISE4: u16 = 473;
pub const S_TROO_RAISE5: u16 = 474;
pub const S_SARG_STND: u16 = 475;
pub const S_SARG_STND2: u16 = 476;
pub const S_SARG_RUN1: u16 = 477;
pub const S_SARG_RUN2: u16 = 478;
pub const S_SARG_RUN3: u16 = 479;
pub const S_SARG_RUN4: u16 = 480;
pub const S_SARG_RUN5: u16 = 481;
pub const S_SARG_RUN6: u16 = 482;
pub const S_SARG_RUN7: u16 = 483;
pub const S_SARG_RUN8: u16 = 484;
pub const S_SARG_ATK1: u16 = 485;
pub const S_SARG_ATK2: u16 = 486;
pub const S_SARG_ATK3: u16 = 487;
pub const S_SARG_PAIN: u16 = 488;
pub const S_SARG_PAIN2: u16 = 489;
pub const S_SARG_DIE1: u16 = 490;
pub const S_SARG_DIE2: u16 = 491;
pub const S_SARG_DIE3: u16 = 492;
pub const S_SARG_DIE4: u16 = 493;
pub const S_SARG_DIE5: u16 = 494;
pub const S_SARG_DIE6: u16 = 495;
pub const S_SARG_RAISE1: u16 = 496;
pub const S_SARG_RAISE2: u16 = 497;
pub const S_SARG_RAISE3: u16 = 498;
pub const S_SARG_RAISE4: u16 = 499;
pub const S_SARG_RAISE5: u16 = 500;
pub const S_SARG_RAISE6: u16 = 501;
pub const S_HEAD_STND: u16 = 502;
pub const S_HEAD_RUN1: u16 = 503;
pub const S_HEAD_ATK1: u16 = 504;
pub const S_HEAD_ATK2: u16 = 505;
pub const S_HEAD_ATK3: u16 = 506;
pub const S_HEAD_PAIN: u16 = 507;
pub const S_HEAD_PAIN2: u16 = 508;
pub const S_HEAD_PAIN3: u16 = 509;
pub const S_HEAD_DIE1: u16 = 510;
pub const S_HEAD_DIE2: u16 = 511;
pub const S_HEAD_DIE3: u16 = 512;
pub const S_HEAD_DIE4: u16 = 513;
pub const S_HEAD_DIE5: u16 = 514;
pub const S_HEAD_DIE6: u16 = 515;
pub const S_HEAD_RAISE1: u16 = 516;
pub const S_HEAD_RAISE2: u16 = 517;
pub const S_HEAD_RAISE3: u16 = 518;
pub const S_HEAD_RAISE4: u16 = 519;
pub const S_HEAD_RAISE5: u16 = 520;
pub const S_HEAD_RAISE6: u16 = 521;
pub const S_BRBALL1: u16 = 522;
pub const S_BRBALL2: u16 = 523;
pub const S_BRBALLX1: u16 = 524;
pub const S_BRBALLX2: u16 = 525;
pub const S_BRBALLX3: u16 = 526;
pub const S_BOSS_STND: u16 = 527;
pub const S_BOSS_STND2: u16 = 528;
pub const S_BOSS_RUN1: u16 = 529;
pub const S_BOSS_RUN2: u16 = 530;
pub const S_BOSS_RUN3: u16 = 531;
pub const S_BOSS_RUN4: u16 = 532;
pub const S_BOSS_RUN5: u16 = 533;
pub const S_BOSS_RUN6: u16 = 534;
pub const S_BOSS_RUN7: u16 = 535;
pub const S_BOSS_RUN8: u16 = 536;
pub const S_BOSS_ATK1: u16 = 537;
pub const S_BOSS_ATK2: u16 = 538;
pub const S_BOSS_ATK3: u16 = 539;
pub const S_BOSS_PAIN: u16 = 540;
pub const S_BOSS_PAIN2: u16 = 541;
pub const S_BOSS_DIE1: u16 = 542;
pub const S_BOSS_DIE2: u16 = 543;
pub const S_BOSS_DIE3: u16 = 544;
pub const S_BOSS_DIE4: u16 = 545;
pub const S_BOSS_DIE5: u16 = 546;
pub const S_BOSS_DIE6: u16 = 547;
pub const S_BOSS_DIE7: u16 = 548;
pub const S_BOSS_RAISE1: u16 = 549;
pub const S_BOSS_RAISE2: u16 = 550;
pub const S_BOSS_RAISE3: u16 = 551;
pub const S_BOSS_RAISE4: u16 = 552;
pub const S_BOSS_RAISE5: u16 = 553;
pub const S_BOSS_RAISE6: u16 = 554;
pub const S_BOSS_RAISE7: u16 = 555;
pub const S_BOS2_STND: u16 = 556;
pub const S_BOS2_STND2: u16 = 557;
pub const S_BOS2_RUN1: u16 = 558;
pub const S_BOS2_RUN2: u16 = 559;
pub const S_BOS2_RUN3: u16 = 560;
pub const S_BOS2_RUN4: u16 = 561;
pub const S_BOS2_RUN5: u16 = 562;
pub const S_BOS2_RUN6: u16 = 563;
pub const S_BOS2_RUN7: u16 = 564;
pub const S_BOS2_RUN8: u16 = 565;
pub const S_BOS2_ATK1: u16 = 566;
pub const S_BOS2_ATK2: u16 = 567;
pub const S_BOS2_ATK3: u16 = 568;
pub const S_BOS2_PAIN: u16 = 569;
pub const S_BOS2_PAIN2: u16 = 570;
pub const S_BOS2_DIE1: u16 = 571;
pub const S_BOS2_DIE2: u16 = 572;
pub const S_BOS2_DIE3: u16 = 573;
pub const S_BOS2_DIE4: u16 = 574;
pub const S_BOS2_DIE5: u16 = 575;
pub const S_BOS2_DIE6: u16 = 576;
pub const S_BOS2_DIE7: u16 = 577;
pub const S_BOS2_RAISE1: u16 = 578;
pub const S_BOS2_RAISE2: u16 = 579;
pub const S_BOS2_RAISE3: u16 = 580;
pub const S_BOS2_RAISE4: u16 = 581;
pub const S_BOS2_RAISE5: u16 = 582;
pub const S_BOS2_RAISE6: u16 = 583;
pub const S_BOS2_RAISE7: u16 = 584;
pub const S_SKULL_STND: u16 = 585;
pub const S_SKULL_STND2: u16 = 586;
pub const S_SKULL_RUN1: u16 = 587;
pub const S_SKULL_RUN2: u16 = 588;
pub const S_SKULL_ATK1: u16 = 589;
pub const S_SKULL_ATK2: u16 = 590;
pub const S_SKULL_ATK3: u16 = 591;
pub const S_SKULL_ATK4: u16 = 592;
pub const S_SKULL_PAIN: u16 = 593;
pub const S_SKULL_PAIN2: u16 = 594;
pub const S_SKULL_DIE1: u16 = 595;
pub const S_SKULL_DIE2: u16 = 596;
pub const S_SKULL_DIE3: u16 = 597;
pub const S_SKULL_DIE4: u16 = 598;
pub const S_SKULL_DIE5: u16 = 599;
pub const S_SKULL_DIE6: u16 = 600;
pub const S_SPID_STND: u16 = 601;
pub const S_SPID_STND2: u16 = 602;
pub const S_SPID_RUN1: u16 = 603;
pub const S_SPID_RUN2: u16 = 604;
pub const S_SPID_RUN3: u16 = 605;
pub const S_SPID_RUN4: u16 = 606;
pub const S_SPID_RUN5: u16 = 607;
pub const S_SPID_RUN6: u16 = 608;
pub const S_SPID_RUN7: u16 = 609;
pub const S_SPID_RUN8: u16 = 610;
pub const S_SPID_RUN9: u16 = 611;
pub const S_SPID_RUN10: u16 = 612;
pub const S_SPID_RUN11: u16 = 613;
pub const S_SPID_RUN12: u16 = 614;
pub const S_SPID_ATK1: u16 = 615;
pub const S_SPID_ATK2: u16 = 616;
pub const S_SPID_ATK3: u16 = 617;
pub const S_SPID_ATK4: u16 = 618;
pub const S_SPID_PAIN: u16 = 619;
pub const S_SPID_PAIN2: u16 = 620;
pub const S_SPID_DIE1: u16 = 621;
pub const S_SPID_DIE2: u16 = 622;
pub const S_SPID_DIE3: u16 = 623;
pub const S_SPID_DIE4: u16 = 624;
pub const S_SPID_DIE5: u16 = 625;
pub const S_SPID_DIE6: u16 = 626;
pub const S_SPID_DIE7: u16 = 627;
pub const S_SPID_DIE8: u16 = 628;
pub const S_SPID_DIE9: u16 = 629;
pub const S_SPID_DIE10: u16 = 630;
pub const S_SPID_DIE11: u16 = 631;
pub const S_BSPI_STND: u16 = 632;
pub const S_BSPI_STND2: u16 = 633;
pub const S_BSPI_SIGHT: u16 = 634;
pub const S_BSPI_RUN1: u16 = 635;
pub const S_BSPI_RUN2: u16 = 636;
pub const S_BSPI_RUN3: u16 = 637;
pub const S_BSPI_RUN4: u16 = 638;
pub const S_BSPI_RUN5: u16 = 639;
pub const S_BSPI_RUN6: u16 = 640;
pub const S_BSPI_RUN7: u16 = 641;
pub const S_BSPI_RUN8: u16 = 642;
pub const S_BSPI_RUN9: u16 = 643;
pub const S_BSPI_RUN10: u16 = 644;
pub const S_BSPI_RUN11: u16 = 645;
pub const S_BSPI_RUN12: u16 = 646;
pub const S_BSPI_ATK1: u16 = 647;
pub const S_BSPI_ATK2: u16 = 648;
pub const S_BSPI_ATK3: u16 = 649;
pub const S_BSPI_ATK4: u16 = 650;
pub const S_BSPI_PAIN: u16 = 651;
pub const S_BSPI_PAIN2: u16 = 652;
pub const S_BSPI_DIE1: u16 = 653;
pub const S_BSPI_DIE2: u16 = 654;
pub const S_BSPI_DIE3: u16 = 655;
pub const S_BSPI_DIE4: u16 = 656;
pub const S_BSPI_DIE5: u16 = 657;
pub const S_BSPI_DIE6: u16 = 658;
pub const S_BSPI_DIE7: u16 = 659;
pub const S_BSPI_RAISE1: u16 = 660;
pub const S_BSPI_RAISE2: u16 = 661;
pub const S_BSPI_RAISE3: u16 = 662;
pub const S_BSPI_RAISE4: u16 = 663;
pub const S_BSPI_RAISE5: u16 = 664;
pub const S_BSPI_RAISE6: u16 = 665;
pub const S_BSPI_RAISE7: u16 = 666;
pub const S_ARACH_PLAZ: u16 = 667;
pub const S_ARACH_PLAZ2: u16 = 668;
pub const S_ARACH_PLEX: u16 = 669;
pub const S_ARACH_PLEX2: u16 = 670;
pub const S_ARACH_PLEX3: u16 = 671;
pub const S_ARACH_PLEX4: u16 = 672;
pub const S_ARACH_PLEX5: u16 = 673;
pub const S_CYBER_STND: u16 = 674;
pub const S_CYBER_STND2: u16 = 675;
pub const S_CYBER_RUN1: u16 = 676;
pub const S_CYBER_RUN2: u16 = 677;
pub const S_CYBER_RUN3: u16 = 678;
pub const S_CYBER_RUN4: u16 = 679;
pub const S_CYBER_RUN5: u16 = 680;
pub const S_CYBER_RUN6: u16 = 681;
pub const S_CYBER_RUN7: u16 = 682;
pub const S_CYBER_RUN8: u16 = 683;
pub const S_CYBER_ATK1: u16 = 684;
pub const S_CYBER_ATK2: u16 = 685;
pub const S_CYBER_ATK3: u16 = 686;
pub const S_CYBER_ATK4: u16 = 687;
pub const S_CYBER_ATK5: u16 = 688;
pub const S_CYBER_ATK6: u16 = 689;
pub const S_CYBER_PAIN: u16 = 690;
pub const S_CYBER_DIE1: u16 = 691;
pub const S_CYBER_DIE2: u16 = 692;
pub const S_CYBER_DIE3: u16 = 693;
pub const S_CYBER_DIE4: u16 = 694;
pub const S_CYBER_DIE5: u16 = 695;
pub const S_CYBER_DIE6: u16 = 696;
pub const S_CYBER_DIE7: u16 = 697;
pub const S_CYBER_DIE8: u16 = 698;
pub const S_CYBER_DIE9: u16 = 699;
pub const S_CYBER_DIE10: u16 = 700;
pub const S_PAIN_STND: u16 = 701;
pub const S_PAIN_RUN1: u16 = 702;
pub const S_PAIN_RUN2: u16 = 703;
pub const S_PAIN_RUN3: u16 = 704;
pub const S_PAIN_RUN4: u16 = 705;
pub const S_PAIN_RUN5: u16 = 706;
pub const S_PAIN_RUN6: u16 = 707;
pub const S_PAIN_ATK1: u16 = 708;
pub const S_PAIN_ATK2: u16 = 709;
pub const S_PAIN_ATK3: u16 = 710;
pub const S_PAIN_ATK4: u16 = 711;
pub const S_PAIN_PAIN: u16 = 712;
pub const S_PAIN_PAIN2: u16 = 713;
pub const S_PAIN_DIE1: u16 = 714;
pub const S_PAIN_DIE2: u16 = 715;
pub const S_PAIN_DIE3: u16 = 716;
pub const S_PAIN_DIE4: u16 = 717;
pub const S_PAIN_DIE5: u16 = 718;
pub const S_PAIN_DIE6: u16 = 719;
pub const S_PAIN_RAISE1: u16 = 720;
pub const S_PAIN_RAISE2: u16 = 721;
pub const S_PAIN_RAISE3: u16 = 722;
pub const S_PAIN_RAISE4: u16 = 723;
pub const S_PAIN_RAISE5: u16 = 724;
pub const S_PAIN_RAISE6: u16 = 725;
pub const S_SSWV_STND: u16 = 726;
pub const S_SSWV_STND2: u16 = 727;
pub const S_SSWV_RUN1: u16 = 728;
pub const S_SSWV_RUN2: u16 = 729;
pub const S_SSWV_RUN3: u16 = 730;
pub const S_SSWV_RUN4: u16 = 731;
pub const S_SSWV_RUN5: u16 = 732;
pub const S_SSWV_RUN6: u16 = 733;
pub const S_SSWV_RUN7: u16 = 734;
pub const S_SSWV_RUN8: u16 = 735;
pub const S_SSWV_ATK1: u16 = 736;
pub const S_SSWV_ATK2: u16 = 737;
pub const S_SSWV_ATK3: u16 = 738;
pub const S_SSWV_ATK4: u16 = 739;
pub const S_SSWV_ATK5: u16 = 740;
pub const S_SSWV_ATK6: u16 = 741;
pub const S_SSWV_PAIN: u16 = 742;
pub const S_SSWV_PAIN2: u16 = 743;
pub const S_SSWV_DIE1: u16 = 744;
pub const S_SSWV_DIE2: u16 = 745;
pub const S_SSWV_DIE3: u16 = 746;
pub const S_SSWV_DIE4: u16 = 747;
pub const S_SSWV_DIE5: u16 = 748;
pub const S_SSWV_XDIE1: u16 = 749;
pub const S_SSWV_XDIE2: u16 = 750;
pub const S_SSWV_XDIE3: u16 = 751;
pub const S_SSWV_XDIE4: u16 = 752;
pub const S_SSWV_XDIE5: u16 = 753;
pub const S_SSWV_XDIE6: u16 = 754;
pub const S_SSWV_XDIE7: u16 = 755;
pub const S_SSWV_XDIE8: u16 = 756;
pub const S_SSWV_XDIE9: u16 = 757;
pub const S_SSWV_RAISE1: u16 = 758;
pub const S_SSWV_RAISE2: u16 = 759;
pub const S_SSWV_RAISE3: u16 = 760;
pub const S_SSWV_RAISE4: u16 = 761;
pub const S_SSWV_RAISE5: u16 = 762;
pub const S_KEENSTND: u16 = 763;
pub const S_COMMKEEN: u16 = 764;
pub const S_COMMKEEN2: u16 = 765;
pub const S_COMMKEEN3: u16 = 766;
pub const S_COMMKEEN4: u16 = 767;
pub const S_COMMKEEN5: u16 = 768;
pub const S_COMMKEEN6: u16 = 769;
pub const S_COMMKEEN7: u16 = 770;
pub const S_COMMKEEN8: u16 = 771;
pub const S_COMMKEEN9: u16 = 772;
pub const S_COMMKEEN10: u16 = 773;
pub const S_COMMKEEN11: u16 = 774;
pub const S_COMMKEEN12: u16 = 775;
pub const S_KEENPAIN: u16 = 776;
pub const S_KEENPAIN2: u16 = 777;
pub const S_BRAIN: u16 = 778;
pub const S_BRAIN_PAIN: u16 = 779;
pub const S_BRAIN_DIE1: u16 = 780;
pub const S_BRAIN_DIE2: u16 = 781;
pub const S_BRAIN_DIE3: u16 = 782;
pub const S_BRAIN_DIE4: u16 = 783;
pub const S_BRAINEYE: u16 = 784;
pub const S_BRAINEYESEE: u16 = 785;
pub const S_BRAINEYE1: u16 = 786;
pub const S_SPAWN1: u16 = 787;
pub const S_SPAWN2: u16 = 788;
pub const S_SPAWN3: u16 = 789;
pub const S_SPAWN4: u16 = 790;
pub const S_SPAWNFIRE1: u16 = 791;
pub const S_SPAWNFIRE2: u16 = 792;
pub const S_SPAWNFIRE3: u16 = 793;
pub const S_SPAWNFIRE4: u16 = 794;
pub const S_SPAWNFIRE5: u16 = 795;
pub const S_SPAWNFIRE6: u16 = 796;
pub const S_SPAWNFIRE7: u16 = 797;
pub const S_SPAWNFIRE8: u16 = 798;
pub const S_BRAINEXPLODE1: u16 = 799;
pub const S_BRAINEXPLODE2: u16 = 800;
pub const S_BRAINEXPLODE3: u16 = 801;
pub const S_ARM1: u16 = 802;
pub const S_ARM1A: u16 = 803;
pub const S_ARM2: u16 = 804;
pub const S_ARM2A: u16 = 805;
pub const S_BAR1: u16 = 806;
pub const S_BAR2: u16 = 807;
pub const S_BEXP: u16 = 808;
pub const S_BEXP2: u16 = 809;
pub const S_BEXP3: u16 = 810;
pub const S_BEXP4: u16 = 811;
pub const S_BEXP5: u16 = 812;
pub const S_BBAR1: u16 = 813;
pub const S_BBAR2: u16 = 814;
pub const S_BBAR3: u16 = 815;
pub const S_BON1: u16 = 816;
pub const S_BON1A: u16 = 817;
pub const S_BON1B: u16 = 818;
pub const S_BON1C: u16 = 819;
pub const S_BON1D: u16 = 820;
pub const S_BON1E: u16 = 821;
pub const S_BON2: u16 = 822;
pub const S_BON2A: u16 = 823;
pub const S_BON2B: u16 = 824;
pub const S_BON2C: u16 = 825;
pub const S_BON2D: u16 = 826;
pub const S_BON2E: u16 = 827;
pub const S_BKEY: u16 = 828;
pub const S_BKEY2: u16 = 829;
pub const S_RKEY: u16 = 830;
pub const S_RKEY2: u16 = 831;
pub const S_YKEY: u16 = 832;
pub const S_YKEY2: u16 = 833;
pub const S_BSKULL: u16 = 834;
pub const S_BSKULL2: u16 = 835;
pub const S_RSKULL: u16 = 836;
pub const S_RSKULL2: u16 = 837;
pub const S_YSKULL: u16 = 838;
pub const S_YSKULL2: u16 = 839;
pub const S_STIM: u16 = 840;
pub const S_MEDI: u16 = 841;
pub const S_SOUL: u16 = 842;
pub const S_SOUL2: u16 = 843;
pub const S_SOUL3: u16 = 844;
pub const S_SOUL4: u16 = 845;
pub const S_SOUL5: u16 = 846;
pub const S_SOUL6: u16 = 847;
pub const S_PINV: u16 = 848;
pub const S_PINV2: u16 = 849;
pub const S_PINV3: u16 = 850;
pub const S_PINV4: u16 = 851;
pub const S_PSTR: u16 = 852;
pub const S_PINS: u16 = 853;
pub const S_PINS2: u16 = 854;
pub const S_PINS3: u16 = 855;
pub const S_PINS4: u16 = 856;
pub const S_MEGA: u16 = 857;
pub const S_MEGA2: u16 = 858;
pub const S_MEGA3: u16 = 859;
pub const S_MEGA4: u16 = 860;
pub const S_SUIT: u16 = 861;
pub const S_PMAP: u16 = 862;
pub const S_PMAP2: u16 = 863;
pub const S_PMAP3: u16 = 864;
pub const S_PMAP4: u16 = 865;
pub const S_PMAP5: u16 = 866;
pub const S_PMAP6: u16 = 867;
pub const S_PVIS: u16 = 868;
pub const S_PVIS2: u16 = 869;
pub const S_CLIP: u16 = 870;
pub const S_AMMO: u16 = 871;
pub const S_ROCK: u16 = 872;
pub const S_BROK: u16 = 873;
pub const S_CELL: u16 = 874;
pub const S_CELP: u16 = 875;
pub const S_SHEL: u16 = 876;
pub const S_SBOX: u16 = 877;
pub const S_BPAK: u16 = 878;
pub const S_BFUG: u16 = 879;
pub const S_MGUN: u16 = 880;
pub const S_CSAW: u16 = 881;
pub const S_LAUN: u16 = 882;
pub const S_PLAS: u16 = 883;
pub const S_SHOT: u16 = 884;
pub const S_SHOT2: u16 = 885;
pub const S_COLU: u16 = 886;
pub const S_STALAG: u16 = 887;
pub const S_BLOODYTWITCH: u16 = 888;
pub const S_BLOODYTWITCH2: u16 = 889;
pub const S_BLOODYTWITCH3: u16 = 890;
pub const S_BLOODYTWITCH4: u16 = 891;
pub const S_DEADTORSO: u16 = 892;
pub const S_DEADBOTTOM: u16 = 893;
pub const S_HEADSONSTICK: u16 = 894;
pub const S_GIBS: u16 = 895;
pub const S_HEADONASTICK: u16 = 896;
pub const S_HEADCANDLES: u16 = 897;
pub const S_HEADCANDLES2: u16 = 898;
pub const S_DEADSTICK: u16 = 899;
pub const S_LIVESTICK: u16 = 900;
pub const S_LIVESTICK2: u16 = 901;
pub const S_MEAT2: u16 = 902;
pub const S_MEAT3: u16 = 903;
pub const S_MEAT4: u16 = 904;
pub const S_MEAT5: u16 = 905;
pub const S_STALAGTITE: u16 = 906;
pub const S_TALLGRNCOL: u16 = 907;
pub const S_SHRTGRNCOL: u16 = 908;
pub const S_TALLREDCOL: u16 = 909;
pub const S_SHRTREDCOL: u16 = 910;
pub const S_CANDLESTIK: u16 = 911;
pub const S_CANDELABRA: u16 = 912;
pub const S_SKULLCOL: u16 = 913;
pub const S_TORCHTREE: u16 = 914;
pub const S_BIGTREE: u16 = 915;
pub const S_TECHPILLAR: u16 = 916;
pub const S_EVILEYE: u16 = 917;
pub const S_EVILEYE2: u16 = 918;
pub const S_EVILEYE3: u16 = 919;
pub const S_EVILEYE4: u16 = 920;
pub const S_FLOATSKULL: u16 = 921;
pub const S_FLOATSKULL2: u16 = 922;
pub const S_FLOATSKULL3: u16 = 923;
pub const S_HEARTCOL: u16 = 924;
pub const S_HEARTCOL2: u16 = 925;
pub const S_BLUETORCH: u16 = 926;
pub const S_BLUETORCH2: u16 = 927;
pub const S_BLUETORCH3: u16 = 928;
pub const S_BLUETORCH4: u16 = 929;
pub const S_GREENTORCH: u16 = 930;
pub const S_GREENTORCH2: u16 = 931;
pub const S_GREENTORCH3: u16 = 932;
pub const S_GREENTORCH4: u16 = 933;
pub const S_REDTORCH: u16 = 934;
pub const S_REDTORCH2: u16 = 935;
pub const S_REDTORCH3: u16 = 936;
pub const S_REDTORCH4: u16 = 937;
pub const S_BTORCHSHRT: u16 = 938;
pub const S_BTORCHSHRT2: u16 = 939;
pub const S_BTORCHSHRT3: u16 = 940;
pub const S_BTORCHSHRT4: u16 = 941;
pub const S_GTORCHSHRT: u16 = 942;
pub const S_GTORCHSHRT2: u16 = 943;
pub const S_GTORCHSHRT3: u16 = 944;
pub const S_GTORCHSHRT4: u16 = 945;
pub const S_RTORCHSHRT: u16 = 946;
pub const S_RTORCHSHRT2: u16 = 947;
pub const S_RTORCHSHRT3: u16 = 948;
pub const S_RTORCHSHRT4: u16 = 949;
pub const S_HANGNOGUTS: u16 = 950;
pub const S_HANGBNOBRAIN: u16 = 951;
pub const S_HANGTLOOKDN: u16 = 952;
pub const S_HANGTSKULL: u16 = 953;
pub const S_HANGTLOOKUP: u16 = 954;
pub const S_HANGTNOBRAIN: u16 = 955;
pub const S_COLONGIBS: u16 = 956;
pub const S_SMALLPOOL: u16 = 957;
pub const S_BRAINSTEM: u16 = 958;
pub const S_TECHLAMP: u16 = 959;
pub const S_TECHLAMP2: u16 = 960;
pub const S_TECHLAMP3: u16 = 961;
pub const S_TECHLAMP4: u16 = 962;
pub const S_TECH2LAMP: u16 = 963;
pub const S_TECH2LAMP2: u16 = 964;
pub const S_TECH2LAMP3: u16 = 965;
pub const S_TECH2LAMP4: u16 = 966;

// mobjtype_t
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

// sfxenum_t
pub const SFX_NONE: u16 = 0;
pub const SFX_PISTOL: u16 = 1;
pub const SFX_SHOTGN: u16 = 2;
pub const SFX_SGCOCK: u16 = 3;
pub const SFX_DSHTGN: u16 = 4;
pub const SFX_DBOPN: u16 = 5;
pub const SFX_DBCLS: u16 = 6;
pub const SFX_DBLOAD: u16 = 7;
pub const SFX_PLASMA: u16 = 8;
pub const SFX_BFG: u16 = 9;
pub const SFX_SAWUP: u16 = 10;
pub const SFX_SAWIDL: u16 = 11;
pub const SFX_SAWFUL: u16 = 12;
pub const SFX_SAWHIT: u16 = 13;
pub const SFX_RLAUNC: u16 = 14;
pub const SFX_RXPLOD: u16 = 15;
pub const SFX_FIRSHT: u16 = 16;
pub const SFX_FIRXPL: u16 = 17;
pub const SFX_PSTART: u16 = 18;
pub const SFX_PSTOP: u16 = 19;
pub const SFX_DOROPN: u16 = 20;
pub const SFX_DORCLS: u16 = 21;
pub const SFX_STNMOV: u16 = 22;
pub const SFX_SWTCHN: u16 = 23;
pub const SFX_SWTCHX: u16 = 24;
pub const SFX_PLPAIN: u16 = 25;
pub const SFX_DMPAIN: u16 = 26;
pub const SFX_POPAIN: u16 = 27;
pub const SFX_VIPAIN: u16 = 28;
pub const SFX_MNPAIN: u16 = 29;
pub const SFX_PEPAIN: u16 = 30;
pub const SFX_SLOP: u16 = 31;
pub const SFX_ITEMUP: u16 = 32;
pub const SFX_WPNUP: u16 = 33;
pub const SFX_OOF: u16 = 34;
pub const SFX_TELEPT: u16 = 35;
pub const SFX_POSIT1: u16 = 36;
pub const SFX_POSIT2: u16 = 37;
pub const SFX_POSIT3: u16 = 38;
pub const SFX_BGSIT1: u16 = 39;
pub const SFX_BGSIT2: u16 = 40;
pub const SFX_SGTSIT: u16 = 41;
pub const SFX_CACSIT: u16 = 42;
pub const SFX_BRSSIT: u16 = 43;
pub const SFX_CYBSIT: u16 = 44;
pub const SFX_SPISIT: u16 = 45;
pub const SFX_BSPSIT: u16 = 46;
pub const SFX_KNTSIT: u16 = 47;
pub const SFX_VILSIT: u16 = 48;
pub const SFX_MANSIT: u16 = 49;
pub const SFX_PESIT: u16 = 50;
pub const SFX_SKLATK: u16 = 51;
pub const SFX_SGTATK: u16 = 52;
pub const SFX_SKEPCH: u16 = 53;
pub const SFX_VILATK: u16 = 54;
pub const SFX_CLAW: u16 = 55;
pub const SFX_SKESWG: u16 = 56;
pub const SFX_PLDETH: u16 = 57;
pub const SFX_PDIEHI: u16 = 58;
pub const SFX_PODTH1: u16 = 59;
pub const SFX_PODTH2: u16 = 60;
pub const SFX_PODTH3: u16 = 61;
pub const SFX_BGDTH1: u16 = 62;
pub const SFX_BGDTH2: u16 = 63;
pub const SFX_SGTDTH: u16 = 64;
pub const SFX_CACDTH: u16 = 65;
pub const SFX_SKLDTH: u16 = 66;
pub const SFX_BRSDTH: u16 = 67;
pub const SFX_CYBDTH: u16 = 68;
pub const SFX_SPIDTH: u16 = 69;
pub const SFX_BSPDTH: u16 = 70;
pub const SFX_VILDTH: u16 = 71;
pub const SFX_KNTDTH: u16 = 72;
pub const SFX_PEDTH: u16 = 73;
pub const SFX_SKEDTH: u16 = 74;
pub const SFX_POSACT: u16 = 75;
pub const SFX_BGACT: u16 = 76;
pub const SFX_DMACT: u16 = 77;
pub const SFX_BSPACT: u16 = 78;
pub const SFX_BSPWLK: u16 = 79;
pub const SFX_VILACT: u16 = 80;
pub const SFX_NOWAY: u16 = 81;
pub const SFX_BAREXP: u16 = 82;
pub const SFX_PUNCH: u16 = 83;
pub const SFX_HOOF: u16 = 84;
pub const SFX_METAL: u16 = 85;
pub const SFX_CHGUN: u16 = 86;
pub const SFX_TINK: u16 = 87;
pub const SFX_BDOPN: u16 = 88;
pub const SFX_BDCLS: u16 = 89;
pub const SFX_ITMBK: u16 = 90;
pub const SFX_FLAME: u16 = 91;
pub const SFX_FLAMST: u16 = 92;
pub const SFX_GETPOW: u16 = 93;
pub const SFX_BOSPIT: u16 = 94;
pub const SFX_BOSCUB: u16 = 95;
pub const SFX_BOSSIT: u16 = 96;
pub const SFX_BOSPN: u16 = 97;
pub const SFX_BOSDTH: u16 = 98;
pub const SFX_MANATK: u16 = 99;
pub const SFX_MANDTH: u16 = 100;
pub const SFX_SSSIT: u16 = 101;
pub const SFX_SSDTH: u16 = 102;
pub const SFX_KEENPN: u16 = 103;
pub const SFX_KEENDT: u16 = 104;
pub const SFX_SKEACT: u16 = 105;
pub const SFX_SKESIT: u16 = 106;
pub const SFX_SKEATK: u16 = 107;
pub const SFX_RADIO: u16 = 108;

/// musicenum_t lump names (lowercase, without "d_"); index 0 is mus_None.
pub const MUSIC_NAMES: [&str; NUMMUSIC] = [
    "", "e1m1", "e1m2", "e1m3", "e1m4", "e1m5", "e1m6", "e1m7", "e1m8", "e1m9",
    "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1",
    "e3m2", "e3m3", "e3m4", "e3m5", "e3m6", "e3m7", "e3m8", "e3m9", "inter", "intro",
    "bunny", "victor", "introa", "runnin", "stalks", "countd", "betwee", "doom", "the_da", "shawn",
    "ddtblu", "in_cit", "dead", "stlks2", "theda2", "doom2", "ddtbl2", "runni2", "dead2", "stlks3",
    "romero", "shawn2", "messag", "count2", "ddtbl3", "ampie", "theda3", "adrian", "messg2", "romer2",
    "tense", "shawn3", "openin", "evil", "ultima", "read_m", "dm2ttl", "dm2int",
];

const fn st(sprite: u16, frame: u32, tics: i32, action: Action, next: u16) -> State {
    State { sprite, frame, tics, action, next, misc1: 0, misc2: 0 }
}

/// The state table (`states[NUMSTATES]` in info.c).
pub fn states() -> Vec<State> {
    use Action as A;
    vec![
        st(SPR_TROO, 0, -1, A::None, S_NULL), // 0 S_NULL
        st(SPR_SHTG, 4, 0, A::Light0, S_NULL), // 1 S_LIGHTDONE
        st(SPR_PUNG, 0, 1, A::WeaponReady, S_PUNCH), // 2 S_PUNCH
        st(SPR_PUNG, 0, 1, A::Lower, S_PUNCHDOWN), // 3 S_PUNCHDOWN
        st(SPR_PUNG, 0, 1, A::Raise, S_PUNCHUP), // 4 S_PUNCHUP
        st(SPR_PUNG, 1, 4, A::None, S_PUNCH2), // 5 S_PUNCH1
        st(SPR_PUNG, 2, 4, A::Punch, S_PUNCH3), // 6 S_PUNCH2
        st(SPR_PUNG, 3, 5, A::None, S_PUNCH4), // 7 S_PUNCH3
        st(SPR_PUNG, 2, 4, A::None, S_PUNCH5), // 8 S_PUNCH4
        st(SPR_PUNG, 1, 5, A::ReFire, S_PUNCH), // 9 S_PUNCH5
        st(SPR_PISG, 0, 1, A::WeaponReady, S_PISTOL), // 10 S_PISTOL
        st(SPR_PISG, 0, 1, A::Lower, S_PISTOLDOWN), // 11 S_PISTOLDOWN
        st(SPR_PISG, 0, 1, A::Raise, S_PISTOLUP), // 12 S_PISTOLUP
        st(SPR_PISG, 0, 4, A::None, S_PISTOL2), // 13 S_PISTOL1
        st(SPR_PISG, 1, 6, A::FirePistol, S_PISTOL3), // 14 S_PISTOL2
        st(SPR_PISG, 2, 4, A::None, S_PISTOL4), // 15 S_PISTOL3
        st(SPR_PISG, 1, 5, A::ReFire, S_PISTOL), // 16 S_PISTOL4
        st(SPR_PISF, B | 0, 7, A::Light1, S_LIGHTDONE), // 17 S_PISTOLFLASH
        st(SPR_SHTG, 0, 1, A::WeaponReady, S_SGUN), // 18 S_SGUN
        st(SPR_SHTG, 0, 1, A::Lower, S_SGUNDOWN), // 19 S_SGUNDOWN
        st(SPR_SHTG, 0, 1, A::Raise, S_SGUNUP), // 20 S_SGUNUP
        st(SPR_SHTG, 0, 3, A::None, S_SGUN2), // 21 S_SGUN1
        st(SPR_SHTG, 0, 7, A::FireShotgun, S_SGUN3), // 22 S_SGUN2
        st(SPR_SHTG, 1, 5, A::None, S_SGUN4), // 23 S_SGUN3
        st(SPR_SHTG, 2, 5, A::None, S_SGUN5), // 24 S_SGUN4
        st(SPR_SHTG, 3, 4, A::None, S_SGUN6), // 25 S_SGUN5
        st(SPR_SHTG, 2, 5, A::None, S_SGUN7), // 26 S_SGUN6
        st(SPR_SHTG, 1, 5, A::None, S_SGUN8), // 27 S_SGUN7
        st(SPR_SHTG, 0, 3, A::None, S_SGUN9), // 28 S_SGUN8
        st(SPR_SHTG, 0, 7, A::ReFire, S_SGUN), // 29 S_SGUN9
        st(SPR_SHTF, B | 0, 4, A::Light1, S_SGUNFLASH2), // 30 S_SGUNFLASH1
        st(SPR_SHTF, B | 1, 3, A::Light2, S_LIGHTDONE), // 31 S_SGUNFLASH2
        st(SPR_SHT2, 0, 1, A::WeaponReady, S_DSGUN), // 32 S_DSGUN
        st(SPR_SHT2, 0, 1, A::Lower, S_DSGUNDOWN), // 33 S_DSGUNDOWN
        st(SPR_SHT2, 0, 1, A::Raise, S_DSGUNUP), // 34 S_DSGUNUP
        st(SPR_SHT2, 0, 3, A::None, S_DSGUN2), // 35 S_DSGUN1
        st(SPR_SHT2, 0, 7, A::FireShotgun2, S_DSGUN3), // 36 S_DSGUN2
        st(SPR_SHT2, 1, 7, A::None, S_DSGUN4), // 37 S_DSGUN3
        st(SPR_SHT2, 2, 7, A::CheckReload, S_DSGUN5), // 38 S_DSGUN4
        st(SPR_SHT2, 3, 7, A::OpenShotgun2, S_DSGUN6), // 39 S_DSGUN5
        st(SPR_SHT2, 4, 7, A::None, S_DSGUN7), // 40 S_DSGUN6
        st(SPR_SHT2, 5, 7, A::LoadShotgun2, S_DSGUN8), // 41 S_DSGUN7
        st(SPR_SHT2, 6, 6, A::None, S_DSGUN9), // 42 S_DSGUN8
        st(SPR_SHT2, 7, 6, A::CloseShotgun2, S_DSGUN10), // 43 S_DSGUN9
        st(SPR_SHT2, 0, 5, A::ReFire, S_DSGUN), // 44 S_DSGUN10
        st(SPR_SHT2, 1, 7, A::None, S_DSNR2), // 45 S_DSNR1
        st(SPR_SHT2, 0, 3, A::None, S_DSGUNDOWN), // 46 S_DSNR2
        st(SPR_SHT2, B | 8, 5, A::Light1, S_DSGUNFLASH2), // 47 S_DSGUNFLASH1
        st(SPR_SHT2, B | 9, 4, A::Light2, S_LIGHTDONE), // 48 S_DSGUNFLASH2
        st(SPR_CHGG, 0, 1, A::WeaponReady, S_CHAIN), // 49 S_CHAIN
        st(SPR_CHGG, 0, 1, A::Lower, S_CHAINDOWN), // 50 S_CHAINDOWN
        st(SPR_CHGG, 0, 1, A::Raise, S_CHAINUP), // 51 S_CHAINUP
        st(SPR_CHGG, 0, 4, A::FireCGun, S_CHAIN2), // 52 S_CHAIN1
        st(SPR_CHGG, 1, 4, A::FireCGun, S_CHAIN3), // 53 S_CHAIN2
        st(SPR_CHGG, 1, 0, A::ReFire, S_CHAIN), // 54 S_CHAIN3
        st(SPR_CHGF, B | 0, 5, A::Light1, S_LIGHTDONE), // 55 S_CHAINFLASH1
        st(SPR_CHGF, B | 1, 5, A::Light2, S_LIGHTDONE), // 56 S_CHAINFLASH2
        st(SPR_MISG, 0, 1, A::WeaponReady, S_MISSILE), // 57 S_MISSILE
        st(SPR_MISG, 0, 1, A::Lower, S_MISSILEDOWN), // 58 S_MISSILEDOWN
        st(SPR_MISG, 0, 1, A::Raise, S_MISSILEUP), // 59 S_MISSILEUP
        st(SPR_MISG, 1, 8, A::GunFlash, S_MISSILE2), // 60 S_MISSILE1
        st(SPR_MISG, 1, 12, A::FireMissile, S_MISSILE3), // 61 S_MISSILE2
        st(SPR_MISG, 1, 0, A::ReFire, S_MISSILE), // 62 S_MISSILE3
        st(SPR_MISF, B | 0, 3, A::Light1, S_MISSILEFLASH2), // 63 S_MISSILEFLASH1
        st(SPR_MISF, B | 1, 4, A::None, S_MISSILEFLASH3), // 64 S_MISSILEFLASH2
        st(SPR_MISF, B | 2, 4, A::Light2, S_MISSILEFLASH4), // 65 S_MISSILEFLASH3
        st(SPR_MISF, B | 3, 4, A::Light2, S_LIGHTDONE), // 66 S_MISSILEFLASH4
        st(SPR_SAWG, 2, 4, A::WeaponReady, S_SAWB), // 67 S_SAW
        st(SPR_SAWG, 3, 4, A::WeaponReady, S_SAW), // 68 S_SAWB
        st(SPR_SAWG, 2, 1, A::Lower, S_SAWDOWN), // 69 S_SAWDOWN
        st(SPR_SAWG, 2, 1, A::Raise, S_SAWUP), // 70 S_SAWUP
        st(SPR_SAWG, 0, 4, A::Saw, S_SAW2), // 71 S_SAW1
        st(SPR_SAWG, 1, 4, A::Saw, S_SAW3), // 72 S_SAW2
        st(SPR_SAWG, 1, 0, A::ReFire, S_SAW), // 73 S_SAW3
        st(SPR_PLSG, 0, 1, A::WeaponReady, S_PLASMA), // 74 S_PLASMA
        st(SPR_PLSG, 0, 1, A::Lower, S_PLASMADOWN), // 75 S_PLASMADOWN
        st(SPR_PLSG, 0, 1, A::Raise, S_PLASMAUP), // 76 S_PLASMAUP
        st(SPR_PLSG, 0, 3, A::FirePlasma, S_PLASMA2), // 77 S_PLASMA1
        st(SPR_PLSG, 1, 20, A::ReFire, S_PLASMA), // 78 S_PLASMA2
        st(SPR_PLSF, B | 0, 4, A::Light1, S_LIGHTDONE), // 79 S_PLASMAFLASH1
        st(SPR_PLSF, B | 1, 4, A::Light1, S_LIGHTDONE), // 80 S_PLASMAFLASH2
        st(SPR_BFGG, 0, 1, A::WeaponReady, S_BFG), // 81 S_BFG
        st(SPR_BFGG, 0, 1, A::Lower, S_BFGDOWN), // 82 S_BFGDOWN
        st(SPR_BFGG, 0, 1, A::Raise, S_BFGUP), // 83 S_BFGUP
        st(SPR_BFGG, 0, 20, A::BFGsound, S_BFG2), // 84 S_BFG1
        st(SPR_BFGG, 1, 10, A::GunFlash, S_BFG3), // 85 S_BFG2
        st(SPR_BFGG, 1, 10, A::FireBFG, S_BFG4), // 86 S_BFG3
        st(SPR_BFGG, 1, 20, A::ReFire, S_BFG), // 87 S_BFG4
        st(SPR_BFGF, B | 0, 11, A::Light1, S_BFGFLASH2), // 88 S_BFGFLASH1
        st(SPR_BFGF, B | 1, 6, A::Light2, S_LIGHTDONE), // 89 S_BFGFLASH2
        st(SPR_BLUD, 2, 8, A::None, S_BLOOD2), // 90 S_BLOOD1
        st(SPR_BLUD, 1, 8, A::None, S_BLOOD3), // 91 S_BLOOD2
        st(SPR_BLUD, 0, 8, A::None, S_NULL), // 92 S_BLOOD3
        st(SPR_PUFF, B | 0, 4, A::None, S_PUFF2), // 93 S_PUFF1
        st(SPR_PUFF, 1, 4, A::None, S_PUFF3), // 94 S_PUFF2
        st(SPR_PUFF, 2, 4, A::None, S_PUFF4), // 95 S_PUFF3
        st(SPR_PUFF, 3, 4, A::None, S_NULL), // 96 S_PUFF4
        st(SPR_BAL1, B | 0, 4, A::None, S_TBALL2), // 97 S_TBALL1
        st(SPR_BAL1, B | 1, 4, A::None, S_TBALL1), // 98 S_TBALL2
        st(SPR_BAL1, B | 2, 6, A::None, S_TBALLX2), // 99 S_TBALLX1
        st(SPR_BAL1, B | 3, 6, A::None, S_TBALLX3), // 100 S_TBALLX2
        st(SPR_BAL1, B | 4, 6, A::None, S_NULL), // 101 S_TBALLX3
        st(SPR_BAL2, B | 0, 4, A::None, S_RBALL2), // 102 S_RBALL1
        st(SPR_BAL2, B | 1, 4, A::None, S_RBALL1), // 103 S_RBALL2
        st(SPR_BAL2, B | 2, 6, A::None, S_RBALLX2), // 104 S_RBALLX1
        st(SPR_BAL2, B | 3, 6, A::None, S_RBALLX3), // 105 S_RBALLX2
        st(SPR_BAL2, B | 4, 6, A::None, S_NULL), // 106 S_RBALLX3
        st(SPR_PLSS, B | 0, 6, A::None, S_PLASBALL2), // 107 S_PLASBALL
        st(SPR_PLSS, B | 1, 6, A::None, S_PLASBALL), // 108 S_PLASBALL2
        st(SPR_PLSE, B | 0, 4, A::None, S_PLASEXP2), // 109 S_PLASEXP
        st(SPR_PLSE, B | 1, 4, A::None, S_PLASEXP3), // 110 S_PLASEXP2
        st(SPR_PLSE, B | 2, 4, A::None, S_PLASEXP4), // 111 S_PLASEXP3
        st(SPR_PLSE, B | 3, 4, A::None, S_PLASEXP5), // 112 S_PLASEXP4
        st(SPR_PLSE, B | 4, 4, A::None, S_NULL), // 113 S_PLASEXP5
        st(SPR_MISL, B | 0, 1, A::None, S_ROCKET), // 114 S_ROCKET
        st(SPR_BFS1, B | 0, 4, A::None, S_BFGSHOT2), // 115 S_BFGSHOT
        st(SPR_BFS1, B | 1, 4, A::None, S_BFGSHOT), // 116 S_BFGSHOT2
        st(SPR_BFE1, B | 0, 8, A::None, S_BFGLAND2), // 117 S_BFGLAND
        st(SPR_BFE1, B | 1, 8, A::None, S_BFGLAND3), // 118 S_BFGLAND2
        st(SPR_BFE1, B | 2, 8, A::BFGSpray, S_BFGLAND4), // 119 S_BFGLAND3
        st(SPR_BFE1, B | 3, 8, A::None, S_BFGLAND5), // 120 S_BFGLAND4
        st(SPR_BFE1, B | 4, 8, A::None, S_BFGLAND6), // 121 S_BFGLAND5
        st(SPR_BFE1, B | 5, 8, A::None, S_NULL), // 122 S_BFGLAND6
        st(SPR_BFE2, B | 0, 8, A::None, S_BFGEXP2), // 123 S_BFGEXP
        st(SPR_BFE2, B | 1, 8, A::None, S_BFGEXP3), // 124 S_BFGEXP2
        st(SPR_BFE2, B | 2, 8, A::None, S_BFGEXP4), // 125 S_BFGEXP3
        st(SPR_BFE2, B | 3, 8, A::None, S_NULL), // 126 S_BFGEXP4
        st(SPR_MISL, B | 1, 8, A::Explode, S_EXPLODE2), // 127 S_EXPLODE1
        st(SPR_MISL, B | 2, 6, A::None, S_EXPLODE3), // 128 S_EXPLODE2
        st(SPR_MISL, B | 3, 4, A::None, S_NULL), // 129 S_EXPLODE3
        st(SPR_TFOG, B | 0, 6, A::None, S_TFOG01), // 130 S_TFOG
        st(SPR_TFOG, B | 1, 6, A::None, S_TFOG02), // 131 S_TFOG01
        st(SPR_TFOG, B | 0, 6, A::None, S_TFOG2), // 132 S_TFOG02
        st(SPR_TFOG, B | 1, 6, A::None, S_TFOG3), // 133 S_TFOG2
        st(SPR_TFOG, B | 2, 6, A::None, S_TFOG4), // 134 S_TFOG3
        st(SPR_TFOG, B | 3, 6, A::None, S_TFOG5), // 135 S_TFOG4
        st(SPR_TFOG, B | 4, 6, A::None, S_TFOG6), // 136 S_TFOG5
        st(SPR_TFOG, B | 5, 6, A::None, S_TFOG7), // 137 S_TFOG6
        st(SPR_TFOG, B | 6, 6, A::None, S_TFOG8), // 138 S_TFOG7
        st(SPR_TFOG, B | 7, 6, A::None, S_TFOG9), // 139 S_TFOG8
        st(SPR_TFOG, B | 8, 6, A::None, S_TFOG10), // 140 S_TFOG9
        st(SPR_TFOG, B | 9, 6, A::None, S_NULL), // 141 S_TFOG10
        st(SPR_IFOG, B | 0, 6, A::None, S_IFOG01), // 142 S_IFOG
        st(SPR_IFOG, B | 1, 6, A::None, S_IFOG02), // 143 S_IFOG01
        st(SPR_IFOG, B | 0, 6, A::None, S_IFOG2), // 144 S_IFOG02
        st(SPR_IFOG, B | 1, 6, A::None, S_IFOG3), // 145 S_IFOG2
        st(SPR_IFOG, B | 2, 6, A::None, S_IFOG4), // 146 S_IFOG3
        st(SPR_IFOG, B | 3, 6, A::None, S_IFOG5), // 147 S_IFOG4
        st(SPR_IFOG, B | 4, 6, A::None, S_NULL), // 148 S_IFOG5
        st(SPR_PLAY, 0, -1, A::None, S_NULL), // 149 S_PLAY
        st(SPR_PLAY, 0, 4, A::None, S_PLAY_RUN2), // 150 S_PLAY_RUN1
        st(SPR_PLAY, 1, 4, A::None, S_PLAY_RUN3), // 151 S_PLAY_RUN2
        st(SPR_PLAY, 2, 4, A::None, S_PLAY_RUN4), // 152 S_PLAY_RUN3
        st(SPR_PLAY, 3, 4, A::None, S_PLAY_RUN1), // 153 S_PLAY_RUN4
        st(SPR_PLAY, 4, 12, A::None, S_PLAY), // 154 S_PLAY_ATK1
        st(SPR_PLAY, B | 5, 6, A::None, S_PLAY_ATK1), // 155 S_PLAY_ATK2
        st(SPR_PLAY, 6, 4, A::None, S_PLAY_PAIN2), // 156 S_PLAY_PAIN
        st(SPR_PLAY, 6, 4, A::Pain, S_PLAY), // 157 S_PLAY_PAIN2
        st(SPR_PLAY, 7, 10, A::None, S_PLAY_DIE2), // 158 S_PLAY_DIE1
        st(SPR_PLAY, 8, 10, A::PlayerScream, S_PLAY_DIE3), // 159 S_PLAY_DIE2
        st(SPR_PLAY, 9, 10, A::Fall, S_PLAY_DIE4), // 160 S_PLAY_DIE3
        st(SPR_PLAY, 10, 10, A::None, S_PLAY_DIE5), // 161 S_PLAY_DIE4
        st(SPR_PLAY, 11, 10, A::None, S_PLAY_DIE6), // 162 S_PLAY_DIE5
        st(SPR_PLAY, 12, 10, A::None, S_PLAY_DIE7), // 163 S_PLAY_DIE6
        st(SPR_PLAY, 13, -1, A::None, S_NULL), // 164 S_PLAY_DIE7
        st(SPR_PLAY, 14, 5, A::None, S_PLAY_XDIE2), // 165 S_PLAY_XDIE1
        st(SPR_PLAY, 15, 5, A::XScream, S_PLAY_XDIE3), // 166 S_PLAY_XDIE2
        st(SPR_PLAY, 16, 5, A::Fall, S_PLAY_XDIE4), // 167 S_PLAY_XDIE3
        st(SPR_PLAY, 17, 5, A::None, S_PLAY_XDIE5), // 168 S_PLAY_XDIE4
        st(SPR_PLAY, 18, 5, A::None, S_PLAY_XDIE6), // 169 S_PLAY_XDIE5
        st(SPR_PLAY, 19, 5, A::None, S_PLAY_XDIE7), // 170 S_PLAY_XDIE6
        st(SPR_PLAY, 20, 5, A::None, S_PLAY_XDIE8), // 171 S_PLAY_XDIE7
        st(SPR_PLAY, 21, 5, A::None, S_PLAY_XDIE9), // 172 S_PLAY_XDIE8
        st(SPR_PLAY, 22, -1, A::None, S_NULL), // 173 S_PLAY_XDIE9
        st(SPR_POSS, 0, 10, A::Look, S_POSS_STND2), // 174 S_POSS_STND
        st(SPR_POSS, 1, 10, A::Look, S_POSS_STND), // 175 S_POSS_STND2
        st(SPR_POSS, 0, 4, A::Chase, S_POSS_RUN2), // 176 S_POSS_RUN1
        st(SPR_POSS, 0, 4, A::Chase, S_POSS_RUN3), // 177 S_POSS_RUN2
        st(SPR_POSS, 1, 4, A::Chase, S_POSS_RUN4), // 178 S_POSS_RUN3
        st(SPR_POSS, 1, 4, A::Chase, S_POSS_RUN5), // 179 S_POSS_RUN4
        st(SPR_POSS, 2, 4, A::Chase, S_POSS_RUN6), // 180 S_POSS_RUN5
        st(SPR_POSS, 2, 4, A::Chase, S_POSS_RUN7), // 181 S_POSS_RUN6
        st(SPR_POSS, 3, 4, A::Chase, S_POSS_RUN8), // 182 S_POSS_RUN7
        st(SPR_POSS, 3, 4, A::Chase, S_POSS_RUN1), // 183 S_POSS_RUN8
        st(SPR_POSS, 4, 10, A::FaceTarget, S_POSS_ATK2), // 184 S_POSS_ATK1
        st(SPR_POSS, 5, 8, A::PosAttack, S_POSS_ATK3), // 185 S_POSS_ATK2
        st(SPR_POSS, 4, 8, A::None, S_POSS_RUN1), // 186 S_POSS_ATK3
        st(SPR_POSS, 6, 3, A::None, S_POSS_PAIN2), // 187 S_POSS_PAIN
        st(SPR_POSS, 6, 3, A::Pain, S_POSS_RUN1), // 188 S_POSS_PAIN2
        st(SPR_POSS, 7, 5, A::None, S_POSS_DIE2), // 189 S_POSS_DIE1
        st(SPR_POSS, 8, 5, A::Scream, S_POSS_DIE3), // 190 S_POSS_DIE2
        st(SPR_POSS, 9, 5, A::Fall, S_POSS_DIE4), // 191 S_POSS_DIE3
        st(SPR_POSS, 10, 5, A::None, S_POSS_DIE5), // 192 S_POSS_DIE4
        st(SPR_POSS, 11, -1, A::None, S_NULL), // 193 S_POSS_DIE5
        st(SPR_POSS, 12, 5, A::None, S_POSS_XDIE2), // 194 S_POSS_XDIE1
        st(SPR_POSS, 13, 5, A::XScream, S_POSS_XDIE3), // 195 S_POSS_XDIE2
        st(SPR_POSS, 14, 5, A::Fall, S_POSS_XDIE4), // 196 S_POSS_XDIE3
        st(SPR_POSS, 15, 5, A::None, S_POSS_XDIE5), // 197 S_POSS_XDIE4
        st(SPR_POSS, 16, 5, A::None, S_POSS_XDIE6), // 198 S_POSS_XDIE5
        st(SPR_POSS, 17, 5, A::None, S_POSS_XDIE7), // 199 S_POSS_XDIE6
        st(SPR_POSS, 18, 5, A::None, S_POSS_XDIE8), // 200 S_POSS_XDIE7
        st(SPR_POSS, 19, 5, A::None, S_POSS_XDIE9), // 201 S_POSS_XDIE8
        st(SPR_POSS, 20, -1, A::None, S_NULL), // 202 S_POSS_XDIE9
        st(SPR_POSS, 10, 5, A::None, S_POSS_RAISE2), // 203 S_POSS_RAISE1
        st(SPR_POSS, 9, 5, A::None, S_POSS_RAISE3), // 204 S_POSS_RAISE2
        st(SPR_POSS, 8, 5, A::None, S_POSS_RAISE4), // 205 S_POSS_RAISE3
        st(SPR_POSS, 7, 5, A::None, S_POSS_RUN1), // 206 S_POSS_RAISE4
        st(SPR_SPOS, 0, 10, A::Look, S_SPOS_STND2), // 207 S_SPOS_STND
        st(SPR_SPOS, 1, 10, A::Look, S_SPOS_STND), // 208 S_SPOS_STND2
        st(SPR_SPOS, 0, 3, A::Chase, S_SPOS_RUN2), // 209 S_SPOS_RUN1
        st(SPR_SPOS, 0, 3, A::Chase, S_SPOS_RUN3), // 210 S_SPOS_RUN2
        st(SPR_SPOS, 1, 3, A::Chase, S_SPOS_RUN4), // 211 S_SPOS_RUN3
        st(SPR_SPOS, 1, 3, A::Chase, S_SPOS_RUN5), // 212 S_SPOS_RUN4
        st(SPR_SPOS, 2, 3, A::Chase, S_SPOS_RUN6), // 213 S_SPOS_RUN5
        st(SPR_SPOS, 2, 3, A::Chase, S_SPOS_RUN7), // 214 S_SPOS_RUN6
        st(SPR_SPOS, 3, 3, A::Chase, S_SPOS_RUN8), // 215 S_SPOS_RUN7
        st(SPR_SPOS, 3, 3, A::Chase, S_SPOS_RUN1), // 216 S_SPOS_RUN8
        st(SPR_SPOS, 4, 10, A::FaceTarget, S_SPOS_ATK2), // 217 S_SPOS_ATK1
        st(SPR_SPOS, B | 5, 10, A::SPosAttack, S_SPOS_ATK3), // 218 S_SPOS_ATK2
        st(SPR_SPOS, 4, 10, A::None, S_SPOS_RUN1), // 219 S_SPOS_ATK3
        st(SPR_SPOS, 6, 3, A::None, S_SPOS_PAIN2), // 220 S_SPOS_PAIN
        st(SPR_SPOS, 6, 3, A::Pain, S_SPOS_RUN1), // 221 S_SPOS_PAIN2
        st(SPR_SPOS, 7, 5, A::None, S_SPOS_DIE2), // 222 S_SPOS_DIE1
        st(SPR_SPOS, 8, 5, A::Scream, S_SPOS_DIE3), // 223 S_SPOS_DIE2
        st(SPR_SPOS, 9, 5, A::Fall, S_SPOS_DIE4), // 224 S_SPOS_DIE3
        st(SPR_SPOS, 10, 5, A::None, S_SPOS_DIE5), // 225 S_SPOS_DIE4
        st(SPR_SPOS, 11, -1, A::None, S_NULL), // 226 S_SPOS_DIE5
        st(SPR_SPOS, 12, 5, A::None, S_SPOS_XDIE2), // 227 S_SPOS_XDIE1
        st(SPR_SPOS, 13, 5, A::XScream, S_SPOS_XDIE3), // 228 S_SPOS_XDIE2
        st(SPR_SPOS, 14, 5, A::Fall, S_SPOS_XDIE4), // 229 S_SPOS_XDIE3
        st(SPR_SPOS, 15, 5, A::None, S_SPOS_XDIE5), // 230 S_SPOS_XDIE4
        st(SPR_SPOS, 16, 5, A::None, S_SPOS_XDIE6), // 231 S_SPOS_XDIE5
        st(SPR_SPOS, 17, 5, A::None, S_SPOS_XDIE7), // 232 S_SPOS_XDIE6
        st(SPR_SPOS, 18, 5, A::None, S_SPOS_XDIE8), // 233 S_SPOS_XDIE7
        st(SPR_SPOS, 19, 5, A::None, S_SPOS_XDIE9), // 234 S_SPOS_XDIE8
        st(SPR_SPOS, 20, -1, A::None, S_NULL), // 235 S_SPOS_XDIE9
        st(SPR_SPOS, 11, 5, A::None, S_SPOS_RAISE2), // 236 S_SPOS_RAISE1
        st(SPR_SPOS, 10, 5, A::None, S_SPOS_RAISE3), // 237 S_SPOS_RAISE2
        st(SPR_SPOS, 9, 5, A::None, S_SPOS_RAISE4), // 238 S_SPOS_RAISE3
        st(SPR_SPOS, 8, 5, A::None, S_SPOS_RAISE5), // 239 S_SPOS_RAISE4
        st(SPR_SPOS, 7, 5, A::None, S_SPOS_RUN1), // 240 S_SPOS_RAISE5
        st(SPR_VILE, 0, 10, A::Look, S_VILE_STND2), // 241 S_VILE_STND
        st(SPR_VILE, 1, 10, A::Look, S_VILE_STND), // 242 S_VILE_STND2
        st(SPR_VILE, 0, 2, A::VileChase, S_VILE_RUN2), // 243 S_VILE_RUN1
        st(SPR_VILE, 0, 2, A::VileChase, S_VILE_RUN3), // 244 S_VILE_RUN2
        st(SPR_VILE, 1, 2, A::VileChase, S_VILE_RUN4), // 245 S_VILE_RUN3
        st(SPR_VILE, 1, 2, A::VileChase, S_VILE_RUN5), // 246 S_VILE_RUN4
        st(SPR_VILE, 2, 2, A::VileChase, S_VILE_RUN6), // 247 S_VILE_RUN5
        st(SPR_VILE, 2, 2, A::VileChase, S_VILE_RUN7), // 248 S_VILE_RUN6
        st(SPR_VILE, 3, 2, A::VileChase, S_VILE_RUN8), // 249 S_VILE_RUN7
        st(SPR_VILE, 3, 2, A::VileChase, S_VILE_RUN9), // 250 S_VILE_RUN8
        st(SPR_VILE, 4, 2, A::VileChase, S_VILE_RUN10), // 251 S_VILE_RUN9
        st(SPR_VILE, 4, 2, A::VileChase, S_VILE_RUN11), // 252 S_VILE_RUN10
        st(SPR_VILE, 5, 2, A::VileChase, S_VILE_RUN12), // 253 S_VILE_RUN11
        st(SPR_VILE, 5, 2, A::VileChase, S_VILE_RUN1), // 254 S_VILE_RUN12
        st(SPR_VILE, B | 6, 0, A::VileStart, S_VILE_ATK2), // 255 S_VILE_ATK1
        st(SPR_VILE, B | 6, 10, A::FaceTarget, S_VILE_ATK3), // 256 S_VILE_ATK2
        st(SPR_VILE, B | 7, 8, A::VileTarget, S_VILE_ATK4), // 257 S_VILE_ATK3
        st(SPR_VILE, B | 8, 8, A::FaceTarget, S_VILE_ATK5), // 258 S_VILE_ATK4
        st(SPR_VILE, B | 9, 8, A::FaceTarget, S_VILE_ATK6), // 259 S_VILE_ATK5
        st(SPR_VILE, B | 10, 8, A::FaceTarget, S_VILE_ATK7), // 260 S_VILE_ATK6
        st(SPR_VILE, B | 11, 8, A::FaceTarget, S_VILE_ATK8), // 261 S_VILE_ATK7
        st(SPR_VILE, B | 12, 8, A::FaceTarget, S_VILE_ATK9), // 262 S_VILE_ATK8
        st(SPR_VILE, B | 13, 8, A::FaceTarget, S_VILE_ATK10), // 263 S_VILE_ATK9
        st(SPR_VILE, B | 14, 8, A::VileAttack, S_VILE_ATK11), // 264 S_VILE_ATK10
        st(SPR_VILE, B | 15, 20, A::None, S_VILE_RUN1), // 265 S_VILE_ATK11
        st(SPR_VILE, B | 26, 10, A::None, S_VILE_HEAL2), // 266 S_VILE_HEAL1
        st(SPR_VILE, B | 27, 10, A::None, S_VILE_HEAL3), // 267 S_VILE_HEAL2
        st(SPR_VILE, B | 28, 10, A::None, S_VILE_RUN1), // 268 S_VILE_HEAL3
        st(SPR_VILE, 16, 5, A::None, S_VILE_PAIN2), // 269 S_VILE_PAIN
        st(SPR_VILE, 16, 5, A::Pain, S_VILE_RUN1), // 270 S_VILE_PAIN2
        st(SPR_VILE, 16, 7, A::None, S_VILE_DIE2), // 271 S_VILE_DIE1
        st(SPR_VILE, 17, 7, A::Scream, S_VILE_DIE3), // 272 S_VILE_DIE2
        st(SPR_VILE, 18, 7, A::Fall, S_VILE_DIE4), // 273 S_VILE_DIE3
        st(SPR_VILE, 19, 7, A::None, S_VILE_DIE5), // 274 S_VILE_DIE4
        st(SPR_VILE, 20, 7, A::None, S_VILE_DIE6), // 275 S_VILE_DIE5
        st(SPR_VILE, 21, 7, A::None, S_VILE_DIE7), // 276 S_VILE_DIE6
        st(SPR_VILE, 22, 7, A::None, S_VILE_DIE8), // 277 S_VILE_DIE7
        st(SPR_VILE, 23, 5, A::None, S_VILE_DIE9), // 278 S_VILE_DIE8
        st(SPR_VILE, 24, 5, A::None, S_VILE_DIE10), // 279 S_VILE_DIE9
        st(SPR_VILE, 25, -1, A::None, S_NULL), // 280 S_VILE_DIE10
        st(SPR_FIRE, B | 0, 2, A::StartFire, S_FIRE2), // 281 S_FIRE1
        st(SPR_FIRE, B | 1, 2, A::Fire, S_FIRE3), // 282 S_FIRE2
        st(SPR_FIRE, B | 0, 2, A::Fire, S_FIRE4), // 283 S_FIRE3
        st(SPR_FIRE, B | 1, 2, A::Fire, S_FIRE5), // 284 S_FIRE4
        st(SPR_FIRE, B | 2, 2, A::FireCrackle, S_FIRE6), // 285 S_FIRE5
        st(SPR_FIRE, B | 1, 2, A::Fire, S_FIRE7), // 286 S_FIRE6
        st(SPR_FIRE, B | 2, 2, A::Fire, S_FIRE8), // 287 S_FIRE7
        st(SPR_FIRE, B | 1, 2, A::Fire, S_FIRE9), // 288 S_FIRE8
        st(SPR_FIRE, B | 2, 2, A::Fire, S_FIRE10), // 289 S_FIRE9
        st(SPR_FIRE, B | 3, 2, A::Fire, S_FIRE11), // 290 S_FIRE10
        st(SPR_FIRE, B | 2, 2, A::Fire, S_FIRE12), // 291 S_FIRE11
        st(SPR_FIRE, B | 3, 2, A::Fire, S_FIRE13), // 292 S_FIRE12
        st(SPR_FIRE, B | 2, 2, A::Fire, S_FIRE14), // 293 S_FIRE13
        st(SPR_FIRE, B | 3, 2, A::Fire, S_FIRE15), // 294 S_FIRE14
        st(SPR_FIRE, B | 4, 2, A::Fire, S_FIRE16), // 295 S_FIRE15
        st(SPR_FIRE, B | 3, 2, A::Fire, S_FIRE17), // 296 S_FIRE16
        st(SPR_FIRE, B | 4, 2, A::Fire, S_FIRE18), // 297 S_FIRE17
        st(SPR_FIRE, B | 3, 2, A::Fire, S_FIRE19), // 298 S_FIRE18
        st(SPR_FIRE, B | 4, 2, A::FireCrackle, S_FIRE20), // 299 S_FIRE19
        st(SPR_FIRE, B | 5, 2, A::Fire, S_FIRE21), // 300 S_FIRE20
        st(SPR_FIRE, B | 4, 2, A::Fire, S_FIRE22), // 301 S_FIRE21
        st(SPR_FIRE, B | 5, 2, A::Fire, S_FIRE23), // 302 S_FIRE22
        st(SPR_FIRE, B | 4, 2, A::Fire, S_FIRE24), // 303 S_FIRE23
        st(SPR_FIRE, B | 5, 2, A::Fire, S_FIRE25), // 304 S_FIRE24
        st(SPR_FIRE, B | 6, 2, A::Fire, S_FIRE26), // 305 S_FIRE25
        st(SPR_FIRE, B | 7, 2, A::Fire, S_FIRE27), // 306 S_FIRE26
        st(SPR_FIRE, B | 6, 2, A::Fire, S_FIRE28), // 307 S_FIRE27
        st(SPR_FIRE, B | 7, 2, A::Fire, S_FIRE29), // 308 S_FIRE28
        st(SPR_FIRE, B | 6, 2, A::Fire, S_FIRE30), // 309 S_FIRE29
        st(SPR_FIRE, B | 7, 2, A::Fire, S_NULL), // 310 S_FIRE30
        st(SPR_PUFF, 1, 4, A::None, S_SMOKE2), // 311 S_SMOKE1
        st(SPR_PUFF, 2, 4, A::None, S_SMOKE3), // 312 S_SMOKE2
        st(SPR_PUFF, 1, 4, A::None, S_SMOKE4), // 313 S_SMOKE3
        st(SPR_PUFF, 2, 4, A::None, S_SMOKE5), // 314 S_SMOKE4
        st(SPR_PUFF, 3, 4, A::None, S_NULL), // 315 S_SMOKE5
        st(SPR_FATB, B | 0, 2, A::Tracer, S_TRACER2), // 316 S_TRACER
        st(SPR_FATB, B | 1, 2, A::Tracer, S_TRACER), // 317 S_TRACER2
        st(SPR_FBXP, B | 0, 8, A::None, S_TRACEEXP2), // 318 S_TRACEEXP1
        st(SPR_FBXP, B | 1, 6, A::None, S_TRACEEXP3), // 319 S_TRACEEXP2
        st(SPR_FBXP, B | 2, 4, A::None, S_NULL), // 320 S_TRACEEXP3
        st(SPR_SKEL, 0, 10, A::Look, S_SKEL_STND2), // 321 S_SKEL_STND
        st(SPR_SKEL, 1, 10, A::Look, S_SKEL_STND), // 322 S_SKEL_STND2
        st(SPR_SKEL, 0, 2, A::Chase, S_SKEL_RUN2), // 323 S_SKEL_RUN1
        st(SPR_SKEL, 0, 2, A::Chase, S_SKEL_RUN3), // 324 S_SKEL_RUN2
        st(SPR_SKEL, 1, 2, A::Chase, S_SKEL_RUN4), // 325 S_SKEL_RUN3
        st(SPR_SKEL, 1, 2, A::Chase, S_SKEL_RUN5), // 326 S_SKEL_RUN4
        st(SPR_SKEL, 2, 2, A::Chase, S_SKEL_RUN6), // 327 S_SKEL_RUN5
        st(SPR_SKEL, 2, 2, A::Chase, S_SKEL_RUN7), // 328 S_SKEL_RUN6
        st(SPR_SKEL, 3, 2, A::Chase, S_SKEL_RUN8), // 329 S_SKEL_RUN7
        st(SPR_SKEL, 3, 2, A::Chase, S_SKEL_RUN9), // 330 S_SKEL_RUN8
        st(SPR_SKEL, 4, 2, A::Chase, S_SKEL_RUN10), // 331 S_SKEL_RUN9
        st(SPR_SKEL, 4, 2, A::Chase, S_SKEL_RUN11), // 332 S_SKEL_RUN10
        st(SPR_SKEL, 5, 2, A::Chase, S_SKEL_RUN12), // 333 S_SKEL_RUN11
        st(SPR_SKEL, 5, 2, A::Chase, S_SKEL_RUN1), // 334 S_SKEL_RUN12
        st(SPR_SKEL, 6, 0, A::FaceTarget, S_SKEL_FIST2), // 335 S_SKEL_FIST1
        st(SPR_SKEL, 6, 6, A::SkelWhoosh, S_SKEL_FIST3), // 336 S_SKEL_FIST2
        st(SPR_SKEL, 7, 6, A::FaceTarget, S_SKEL_FIST4), // 337 S_SKEL_FIST3
        st(SPR_SKEL, 8, 6, A::SkelFist, S_SKEL_RUN1), // 338 S_SKEL_FIST4
        st(SPR_SKEL, B | 9, 0, A::FaceTarget, S_SKEL_MISS2), // 339 S_SKEL_MISS1
        st(SPR_SKEL, B | 9, 10, A::FaceTarget, S_SKEL_MISS3), // 340 S_SKEL_MISS2
        st(SPR_SKEL, 10, 10, A::SkelMissile, S_SKEL_MISS4), // 341 S_SKEL_MISS3
        st(SPR_SKEL, 10, 10, A::FaceTarget, S_SKEL_RUN1), // 342 S_SKEL_MISS4
        st(SPR_SKEL, 11, 5, A::None, S_SKEL_PAIN2), // 343 S_SKEL_PAIN
        st(SPR_SKEL, 11, 5, A::Pain, S_SKEL_RUN1), // 344 S_SKEL_PAIN2
        st(SPR_SKEL, 11, 7, A::None, S_SKEL_DIE2), // 345 S_SKEL_DIE1
        st(SPR_SKEL, 12, 7, A::None, S_SKEL_DIE3), // 346 S_SKEL_DIE2
        st(SPR_SKEL, 13, 7, A::Scream, S_SKEL_DIE4), // 347 S_SKEL_DIE3
        st(SPR_SKEL, 14, 7, A::Fall, S_SKEL_DIE5), // 348 S_SKEL_DIE4
        st(SPR_SKEL, 15, 7, A::None, S_SKEL_DIE6), // 349 S_SKEL_DIE5
        st(SPR_SKEL, 16, -1, A::None, S_NULL), // 350 S_SKEL_DIE6
        st(SPR_SKEL, 16, 5, A::None, S_SKEL_RAISE2), // 351 S_SKEL_RAISE1
        st(SPR_SKEL, 15, 5, A::None, S_SKEL_RAISE3), // 352 S_SKEL_RAISE2
        st(SPR_SKEL, 14, 5, A::None, S_SKEL_RAISE4), // 353 S_SKEL_RAISE3
        st(SPR_SKEL, 13, 5, A::None, S_SKEL_RAISE5), // 354 S_SKEL_RAISE4
        st(SPR_SKEL, 12, 5, A::None, S_SKEL_RAISE6), // 355 S_SKEL_RAISE5
        st(SPR_SKEL, 11, 5, A::None, S_SKEL_RUN1), // 356 S_SKEL_RAISE6
        st(SPR_MANF, B | 0, 4, A::None, S_FATSHOT2), // 357 S_FATSHOT1
        st(SPR_MANF, B | 1, 4, A::None, S_FATSHOT1), // 358 S_FATSHOT2
        st(SPR_MISL, B | 1, 8, A::None, S_FATSHOTX2), // 359 S_FATSHOTX1
        st(SPR_MISL, B | 2, 6, A::None, S_FATSHOTX3), // 360 S_FATSHOTX2
        st(SPR_MISL, B | 3, 4, A::None, S_NULL), // 361 S_FATSHOTX3
        st(SPR_FATT, 0, 15, A::Look, S_FATT_STND2), // 362 S_FATT_STND
        st(SPR_FATT, 1, 15, A::Look, S_FATT_STND), // 363 S_FATT_STND2
        st(SPR_FATT, 0, 4, A::Chase, S_FATT_RUN2), // 364 S_FATT_RUN1
        st(SPR_FATT, 0, 4, A::Chase, S_FATT_RUN3), // 365 S_FATT_RUN2
        st(SPR_FATT, 1, 4, A::Chase, S_FATT_RUN4), // 366 S_FATT_RUN3
        st(SPR_FATT, 1, 4, A::Chase, S_FATT_RUN5), // 367 S_FATT_RUN4
        st(SPR_FATT, 2, 4, A::Chase, S_FATT_RUN6), // 368 S_FATT_RUN5
        st(SPR_FATT, 2, 4, A::Chase, S_FATT_RUN7), // 369 S_FATT_RUN6
        st(SPR_FATT, 3, 4, A::Chase, S_FATT_RUN8), // 370 S_FATT_RUN7
        st(SPR_FATT, 3, 4, A::Chase, S_FATT_RUN9), // 371 S_FATT_RUN8
        st(SPR_FATT, 4, 4, A::Chase, S_FATT_RUN10), // 372 S_FATT_RUN9
        st(SPR_FATT, 4, 4, A::Chase, S_FATT_RUN11), // 373 S_FATT_RUN10
        st(SPR_FATT, 5, 4, A::Chase, S_FATT_RUN12), // 374 S_FATT_RUN11
        st(SPR_FATT, 5, 4, A::Chase, S_FATT_RUN1), // 375 S_FATT_RUN12
        st(SPR_FATT, 6, 20, A::FatRaise, S_FATT_ATK2), // 376 S_FATT_ATK1
        st(SPR_FATT, B | 7, 10, A::FatAttack1, S_FATT_ATK3), // 377 S_FATT_ATK2
        st(SPR_FATT, 8, 5, A::FaceTarget, S_FATT_ATK4), // 378 S_FATT_ATK3
        st(SPR_FATT, 6, 5, A::FaceTarget, S_FATT_ATK5), // 379 S_FATT_ATK4
        st(SPR_FATT, B | 7, 10, A::FatAttack2, S_FATT_ATK6), // 380 S_FATT_ATK5
        st(SPR_FATT, 8, 5, A::FaceTarget, S_FATT_ATK7), // 381 S_FATT_ATK6
        st(SPR_FATT, 6, 5, A::FaceTarget, S_FATT_ATK8), // 382 S_FATT_ATK7
        st(SPR_FATT, B | 7, 10, A::FatAttack3, S_FATT_ATK9), // 383 S_FATT_ATK8
        st(SPR_FATT, 8, 5, A::FaceTarget, S_FATT_ATK10), // 384 S_FATT_ATK9
        st(SPR_FATT, 6, 5, A::FaceTarget, S_FATT_RUN1), // 385 S_FATT_ATK10
        st(SPR_FATT, 9, 3, A::None, S_FATT_PAIN2), // 386 S_FATT_PAIN
        st(SPR_FATT, 9, 3, A::Pain, S_FATT_RUN1), // 387 S_FATT_PAIN2
        st(SPR_FATT, 10, 6, A::None, S_FATT_DIE2), // 388 S_FATT_DIE1
        st(SPR_FATT, 11, 6, A::Scream, S_FATT_DIE3), // 389 S_FATT_DIE2
        st(SPR_FATT, 12, 6, A::Fall, S_FATT_DIE4), // 390 S_FATT_DIE3
        st(SPR_FATT, 13, 6, A::None, S_FATT_DIE5), // 391 S_FATT_DIE4
        st(SPR_FATT, 14, 6, A::None, S_FATT_DIE6), // 392 S_FATT_DIE5
        st(SPR_FATT, 15, 6, A::None, S_FATT_DIE7), // 393 S_FATT_DIE6
        st(SPR_FATT, 16, 6, A::None, S_FATT_DIE8), // 394 S_FATT_DIE7
        st(SPR_FATT, 17, 6, A::None, S_FATT_DIE9), // 395 S_FATT_DIE8
        st(SPR_FATT, 18, 6, A::None, S_FATT_DIE10), // 396 S_FATT_DIE9
        st(SPR_FATT, 19, -1, A::BossDeath, S_NULL), // 397 S_FATT_DIE10
        st(SPR_FATT, 17, 5, A::None, S_FATT_RAISE2), // 398 S_FATT_RAISE1
        st(SPR_FATT, 16, 5, A::None, S_FATT_RAISE3), // 399 S_FATT_RAISE2
        st(SPR_FATT, 15, 5, A::None, S_FATT_RAISE4), // 400 S_FATT_RAISE3
        st(SPR_FATT, 14, 5, A::None, S_FATT_RAISE5), // 401 S_FATT_RAISE4
        st(SPR_FATT, 13, 5, A::None, S_FATT_RAISE6), // 402 S_FATT_RAISE5
        st(SPR_FATT, 12, 5, A::None, S_FATT_RAISE7), // 403 S_FATT_RAISE6
        st(SPR_FATT, 11, 5, A::None, S_FATT_RAISE8), // 404 S_FATT_RAISE7
        st(SPR_FATT, 10, 5, A::None, S_FATT_RUN1), // 405 S_FATT_RAISE8
        st(SPR_CPOS, 0, 10, A::Look, S_CPOS_STND2), // 406 S_CPOS_STND
        st(SPR_CPOS, 1, 10, A::Look, S_CPOS_STND), // 407 S_CPOS_STND2
        st(SPR_CPOS, 0, 3, A::Chase, S_CPOS_RUN2), // 408 S_CPOS_RUN1
        st(SPR_CPOS, 0, 3, A::Chase, S_CPOS_RUN3), // 409 S_CPOS_RUN2
        st(SPR_CPOS, 1, 3, A::Chase, S_CPOS_RUN4), // 410 S_CPOS_RUN3
        st(SPR_CPOS, 1, 3, A::Chase, S_CPOS_RUN5), // 411 S_CPOS_RUN4
        st(SPR_CPOS, 2, 3, A::Chase, S_CPOS_RUN6), // 412 S_CPOS_RUN5
        st(SPR_CPOS, 2, 3, A::Chase, S_CPOS_RUN7), // 413 S_CPOS_RUN6
        st(SPR_CPOS, 3, 3, A::Chase, S_CPOS_RUN8), // 414 S_CPOS_RUN7
        st(SPR_CPOS, 3, 3, A::Chase, S_CPOS_RUN1), // 415 S_CPOS_RUN8
        st(SPR_CPOS, 4, 10, A::FaceTarget, S_CPOS_ATK2), // 416 S_CPOS_ATK1
        st(SPR_CPOS, B | 5, 4, A::CPosAttack, S_CPOS_ATK3), // 417 S_CPOS_ATK2
        st(SPR_CPOS, B | 4, 4, A::CPosAttack, S_CPOS_ATK4), // 418 S_CPOS_ATK3
        st(SPR_CPOS, 5, 1, A::CPosRefire, S_CPOS_ATK2), // 419 S_CPOS_ATK4
        st(SPR_CPOS, 6, 3, A::None, S_CPOS_PAIN2), // 420 S_CPOS_PAIN
        st(SPR_CPOS, 6, 3, A::Pain, S_CPOS_RUN1), // 421 S_CPOS_PAIN2
        st(SPR_CPOS, 7, 5, A::None, S_CPOS_DIE2), // 422 S_CPOS_DIE1
        st(SPR_CPOS, 8, 5, A::Scream, S_CPOS_DIE3), // 423 S_CPOS_DIE2
        st(SPR_CPOS, 9, 5, A::Fall, S_CPOS_DIE4), // 424 S_CPOS_DIE3
        st(SPR_CPOS, 10, 5, A::None, S_CPOS_DIE5), // 425 S_CPOS_DIE4
        st(SPR_CPOS, 11, 5, A::None, S_CPOS_DIE6), // 426 S_CPOS_DIE5
        st(SPR_CPOS, 12, 5, A::None, S_CPOS_DIE7), // 427 S_CPOS_DIE6
        st(SPR_CPOS, 13, -1, A::None, S_NULL), // 428 S_CPOS_DIE7
        st(SPR_CPOS, 14, 5, A::None, S_CPOS_XDIE2), // 429 S_CPOS_XDIE1
        st(SPR_CPOS, 15, 5, A::XScream, S_CPOS_XDIE3), // 430 S_CPOS_XDIE2
        st(SPR_CPOS, 16, 5, A::Fall, S_CPOS_XDIE4), // 431 S_CPOS_XDIE3
        st(SPR_CPOS, 17, 5, A::None, S_CPOS_XDIE5), // 432 S_CPOS_XDIE4
        st(SPR_CPOS, 18, 5, A::None, S_CPOS_XDIE6), // 433 S_CPOS_XDIE5
        st(SPR_CPOS, 19, -1, A::None, S_NULL), // 434 S_CPOS_XDIE6
        st(SPR_CPOS, 13, 5, A::None, S_CPOS_RAISE2), // 435 S_CPOS_RAISE1
        st(SPR_CPOS, 12, 5, A::None, S_CPOS_RAISE3), // 436 S_CPOS_RAISE2
        st(SPR_CPOS, 11, 5, A::None, S_CPOS_RAISE4), // 437 S_CPOS_RAISE3
        st(SPR_CPOS, 10, 5, A::None, S_CPOS_RAISE5), // 438 S_CPOS_RAISE4
        st(SPR_CPOS, 9, 5, A::None, S_CPOS_RAISE6), // 439 S_CPOS_RAISE5
        st(SPR_CPOS, 8, 5, A::None, S_CPOS_RAISE7), // 440 S_CPOS_RAISE6
        st(SPR_CPOS, 7, 5, A::None, S_CPOS_RUN1), // 441 S_CPOS_RAISE7
        st(SPR_TROO, 0, 10, A::Look, S_TROO_STND2), // 442 S_TROO_STND
        st(SPR_TROO, 1, 10, A::Look, S_TROO_STND), // 443 S_TROO_STND2
        st(SPR_TROO, 0, 3, A::Chase, S_TROO_RUN2), // 444 S_TROO_RUN1
        st(SPR_TROO, 0, 3, A::Chase, S_TROO_RUN3), // 445 S_TROO_RUN2
        st(SPR_TROO, 1, 3, A::Chase, S_TROO_RUN4), // 446 S_TROO_RUN3
        st(SPR_TROO, 1, 3, A::Chase, S_TROO_RUN5), // 447 S_TROO_RUN4
        st(SPR_TROO, 2, 3, A::Chase, S_TROO_RUN6), // 448 S_TROO_RUN5
        st(SPR_TROO, 2, 3, A::Chase, S_TROO_RUN7), // 449 S_TROO_RUN6
        st(SPR_TROO, 3, 3, A::Chase, S_TROO_RUN8), // 450 S_TROO_RUN7
        st(SPR_TROO, 3, 3, A::Chase, S_TROO_RUN1), // 451 S_TROO_RUN8
        st(SPR_TROO, 4, 8, A::FaceTarget, S_TROO_ATK2), // 452 S_TROO_ATK1
        st(SPR_TROO, 5, 8, A::FaceTarget, S_TROO_ATK3), // 453 S_TROO_ATK2
        st(SPR_TROO, 6, 6, A::TroopAttack, S_TROO_RUN1), // 454 S_TROO_ATK3
        st(SPR_TROO, 7, 2, A::None, S_TROO_PAIN2), // 455 S_TROO_PAIN
        st(SPR_TROO, 7, 2, A::Pain, S_TROO_RUN1), // 456 S_TROO_PAIN2
        st(SPR_TROO, 8, 8, A::None, S_TROO_DIE2), // 457 S_TROO_DIE1
        st(SPR_TROO, 9, 8, A::Scream, S_TROO_DIE3), // 458 S_TROO_DIE2
        st(SPR_TROO, 10, 6, A::None, S_TROO_DIE4), // 459 S_TROO_DIE3
        st(SPR_TROO, 11, 6, A::Fall, S_TROO_DIE5), // 460 S_TROO_DIE4
        st(SPR_TROO, 12, -1, A::None, S_NULL), // 461 S_TROO_DIE5
        st(SPR_TROO, 13, 5, A::None, S_TROO_XDIE2), // 462 S_TROO_XDIE1
        st(SPR_TROO, 14, 5, A::XScream, S_TROO_XDIE3), // 463 S_TROO_XDIE2
        st(SPR_TROO, 15, 5, A::None, S_TROO_XDIE4), // 464 S_TROO_XDIE3
        st(SPR_TROO, 16, 5, A::Fall, S_TROO_XDIE5), // 465 S_TROO_XDIE4
        st(SPR_TROO, 17, 5, A::None, S_TROO_XDIE6), // 466 S_TROO_XDIE5
        st(SPR_TROO, 18, 5, A::None, S_TROO_XDIE7), // 467 S_TROO_XDIE6
        st(SPR_TROO, 19, 5, A::None, S_TROO_XDIE8), // 468 S_TROO_XDIE7
        st(SPR_TROO, 20, -1, A::None, S_NULL), // 469 S_TROO_XDIE8
        st(SPR_TROO, 12, 8, A::None, S_TROO_RAISE2), // 470 S_TROO_RAISE1
        st(SPR_TROO, 11, 8, A::None, S_TROO_RAISE3), // 471 S_TROO_RAISE2
        st(SPR_TROO, 10, 6, A::None, S_TROO_RAISE4), // 472 S_TROO_RAISE3
        st(SPR_TROO, 9, 6, A::None, S_TROO_RAISE5), // 473 S_TROO_RAISE4
        st(SPR_TROO, 8, 6, A::None, S_TROO_RUN1), // 474 S_TROO_RAISE5
        st(SPR_SARG, 0, 10, A::Look, S_SARG_STND2), // 475 S_SARG_STND
        st(SPR_SARG, 1, 10, A::Look, S_SARG_STND), // 476 S_SARG_STND2
        st(SPR_SARG, 0, 2, A::Chase, S_SARG_RUN2), // 477 S_SARG_RUN1
        st(SPR_SARG, 0, 2, A::Chase, S_SARG_RUN3), // 478 S_SARG_RUN2
        st(SPR_SARG, 1, 2, A::Chase, S_SARG_RUN4), // 479 S_SARG_RUN3
        st(SPR_SARG, 1, 2, A::Chase, S_SARG_RUN5), // 480 S_SARG_RUN4
        st(SPR_SARG, 2, 2, A::Chase, S_SARG_RUN6), // 481 S_SARG_RUN5
        st(SPR_SARG, 2, 2, A::Chase, S_SARG_RUN7), // 482 S_SARG_RUN6
        st(SPR_SARG, 3, 2, A::Chase, S_SARG_RUN8), // 483 S_SARG_RUN7
        st(SPR_SARG, 3, 2, A::Chase, S_SARG_RUN1), // 484 S_SARG_RUN8
        st(SPR_SARG, 4, 8, A::FaceTarget, S_SARG_ATK2), // 485 S_SARG_ATK1
        st(SPR_SARG, 5, 8, A::FaceTarget, S_SARG_ATK3), // 486 S_SARG_ATK2
        st(SPR_SARG, 6, 8, A::SargAttack, S_SARG_RUN1), // 487 S_SARG_ATK3
        st(SPR_SARG, 7, 2, A::None, S_SARG_PAIN2), // 488 S_SARG_PAIN
        st(SPR_SARG, 7, 2, A::Pain, S_SARG_RUN1), // 489 S_SARG_PAIN2
        st(SPR_SARG, 8, 8, A::None, S_SARG_DIE2), // 490 S_SARG_DIE1
        st(SPR_SARG, 9, 8, A::Scream, S_SARG_DIE3), // 491 S_SARG_DIE2
        st(SPR_SARG, 10, 4, A::None, S_SARG_DIE4), // 492 S_SARG_DIE3
        st(SPR_SARG, 11, 4, A::Fall, S_SARG_DIE5), // 493 S_SARG_DIE4
        st(SPR_SARG, 12, 4, A::None, S_SARG_DIE6), // 494 S_SARG_DIE5
        st(SPR_SARG, 13, -1, A::None, S_NULL), // 495 S_SARG_DIE6
        st(SPR_SARG, 13, 5, A::None, S_SARG_RAISE2), // 496 S_SARG_RAISE1
        st(SPR_SARG, 12, 5, A::None, S_SARG_RAISE3), // 497 S_SARG_RAISE2
        st(SPR_SARG, 11, 5, A::None, S_SARG_RAISE4), // 498 S_SARG_RAISE3
        st(SPR_SARG, 10, 5, A::None, S_SARG_RAISE5), // 499 S_SARG_RAISE4
        st(SPR_SARG, 9, 5, A::None, S_SARG_RAISE6), // 500 S_SARG_RAISE5
        st(SPR_SARG, 8, 5, A::None, S_SARG_RUN1), // 501 S_SARG_RAISE6
        st(SPR_HEAD, 0, 10, A::Look, S_HEAD_STND), // 502 S_HEAD_STND
        st(SPR_HEAD, 0, 3, A::Chase, S_HEAD_RUN1), // 503 S_HEAD_RUN1
        st(SPR_HEAD, 1, 5, A::FaceTarget, S_HEAD_ATK2), // 504 S_HEAD_ATK1
        st(SPR_HEAD, 2, 5, A::FaceTarget, S_HEAD_ATK3), // 505 S_HEAD_ATK2
        st(SPR_HEAD, B | 3, 5, A::HeadAttack, S_HEAD_RUN1), // 506 S_HEAD_ATK3
        st(SPR_HEAD, 4, 3, A::None, S_HEAD_PAIN2), // 507 S_HEAD_PAIN
        st(SPR_HEAD, 4, 3, A::Pain, S_HEAD_PAIN3), // 508 S_HEAD_PAIN2
        st(SPR_HEAD, 5, 6, A::None, S_HEAD_RUN1), // 509 S_HEAD_PAIN3
        st(SPR_HEAD, 6, 8, A::None, S_HEAD_DIE2), // 510 S_HEAD_DIE1
        st(SPR_HEAD, 7, 8, A::Scream, S_HEAD_DIE3), // 511 S_HEAD_DIE2
        st(SPR_HEAD, 8, 8, A::None, S_HEAD_DIE4), // 512 S_HEAD_DIE3
        st(SPR_HEAD, 9, 8, A::None, S_HEAD_DIE5), // 513 S_HEAD_DIE4
        st(SPR_HEAD, 10, 8, A::Fall, S_HEAD_DIE6), // 514 S_HEAD_DIE5
        st(SPR_HEAD, 11, -1, A::None, S_NULL), // 515 S_HEAD_DIE6
        st(SPR_HEAD, 11, 8, A::None, S_HEAD_RAISE2), // 516 S_HEAD_RAISE1
        st(SPR_HEAD, 10, 8, A::None, S_HEAD_RAISE3), // 517 S_HEAD_RAISE2
        st(SPR_HEAD, 9, 8, A::None, S_HEAD_RAISE4), // 518 S_HEAD_RAISE3
        st(SPR_HEAD, 8, 8, A::None, S_HEAD_RAISE5), // 519 S_HEAD_RAISE4
        st(SPR_HEAD, 7, 8, A::None, S_HEAD_RAISE6), // 520 S_HEAD_RAISE5
        st(SPR_HEAD, 6, 8, A::None, S_HEAD_RUN1), // 521 S_HEAD_RAISE6
        st(SPR_BAL7, B | 0, 4, A::None, S_BRBALL2), // 522 S_BRBALL1
        st(SPR_BAL7, B | 1, 4, A::None, S_BRBALL1), // 523 S_BRBALL2
        st(SPR_BAL7, B | 2, 6, A::None, S_BRBALLX2), // 524 S_BRBALLX1
        st(SPR_BAL7, B | 3, 6, A::None, S_BRBALLX3), // 525 S_BRBALLX2
        st(SPR_BAL7, B | 4, 6, A::None, S_NULL), // 526 S_BRBALLX3
        st(SPR_BOSS, 0, 10, A::Look, S_BOSS_STND2), // 527 S_BOSS_STND
        st(SPR_BOSS, 1, 10, A::Look, S_BOSS_STND), // 528 S_BOSS_STND2
        st(SPR_BOSS, 0, 3, A::Chase, S_BOSS_RUN2), // 529 S_BOSS_RUN1
        st(SPR_BOSS, 0, 3, A::Chase, S_BOSS_RUN3), // 530 S_BOSS_RUN2
        st(SPR_BOSS, 1, 3, A::Chase, S_BOSS_RUN4), // 531 S_BOSS_RUN3
        st(SPR_BOSS, 1, 3, A::Chase, S_BOSS_RUN5), // 532 S_BOSS_RUN4
        st(SPR_BOSS, 2, 3, A::Chase, S_BOSS_RUN6), // 533 S_BOSS_RUN5
        st(SPR_BOSS, 2, 3, A::Chase, S_BOSS_RUN7), // 534 S_BOSS_RUN6
        st(SPR_BOSS, 3, 3, A::Chase, S_BOSS_RUN8), // 535 S_BOSS_RUN7
        st(SPR_BOSS, 3, 3, A::Chase, S_BOSS_RUN1), // 536 S_BOSS_RUN8
        st(SPR_BOSS, 4, 8, A::FaceTarget, S_BOSS_ATK2), // 537 S_BOSS_ATK1
        st(SPR_BOSS, 5, 8, A::FaceTarget, S_BOSS_ATK3), // 538 S_BOSS_ATK2
        st(SPR_BOSS, 6, 8, A::BruisAttack, S_BOSS_RUN1), // 539 S_BOSS_ATK3
        st(SPR_BOSS, 7, 2, A::None, S_BOSS_PAIN2), // 540 S_BOSS_PAIN
        st(SPR_BOSS, 7, 2, A::Pain, S_BOSS_RUN1), // 541 S_BOSS_PAIN2
        st(SPR_BOSS, 8, 8, A::None, S_BOSS_DIE2), // 542 S_BOSS_DIE1
        st(SPR_BOSS, 9, 8, A::Scream, S_BOSS_DIE3), // 543 S_BOSS_DIE2
        st(SPR_BOSS, 10, 8, A::None, S_BOSS_DIE4), // 544 S_BOSS_DIE3
        st(SPR_BOSS, 11, 8, A::Fall, S_BOSS_DIE5), // 545 S_BOSS_DIE4
        st(SPR_BOSS, 12, 8, A::None, S_BOSS_DIE6), // 546 S_BOSS_DIE5
        st(SPR_BOSS, 13, 8, A::None, S_BOSS_DIE7), // 547 S_BOSS_DIE6
        st(SPR_BOSS, 14, -1, A::BossDeath, S_NULL), // 548 S_BOSS_DIE7
        st(SPR_BOSS, 14, 8, A::None, S_BOSS_RAISE2), // 549 S_BOSS_RAISE1
        st(SPR_BOSS, 13, 8, A::None, S_BOSS_RAISE3), // 550 S_BOSS_RAISE2
        st(SPR_BOSS, 12, 8, A::None, S_BOSS_RAISE4), // 551 S_BOSS_RAISE3
        st(SPR_BOSS, 11, 8, A::None, S_BOSS_RAISE5), // 552 S_BOSS_RAISE4
        st(SPR_BOSS, 10, 8, A::None, S_BOSS_RAISE6), // 553 S_BOSS_RAISE5
        st(SPR_BOSS, 9, 8, A::None, S_BOSS_RAISE7), // 554 S_BOSS_RAISE6
        st(SPR_BOSS, 8, 8, A::None, S_BOSS_RUN1), // 555 S_BOSS_RAISE7
        st(SPR_BOS2, 0, 10, A::Look, S_BOS2_STND2), // 556 S_BOS2_STND
        st(SPR_BOS2, 1, 10, A::Look, S_BOS2_STND), // 557 S_BOS2_STND2
        st(SPR_BOS2, 0, 3, A::Chase, S_BOS2_RUN2), // 558 S_BOS2_RUN1
        st(SPR_BOS2, 0, 3, A::Chase, S_BOS2_RUN3), // 559 S_BOS2_RUN2
        st(SPR_BOS2, 1, 3, A::Chase, S_BOS2_RUN4), // 560 S_BOS2_RUN3
        st(SPR_BOS2, 1, 3, A::Chase, S_BOS2_RUN5), // 561 S_BOS2_RUN4
        st(SPR_BOS2, 2, 3, A::Chase, S_BOS2_RUN6), // 562 S_BOS2_RUN5
        st(SPR_BOS2, 2, 3, A::Chase, S_BOS2_RUN7), // 563 S_BOS2_RUN6
        st(SPR_BOS2, 3, 3, A::Chase, S_BOS2_RUN8), // 564 S_BOS2_RUN7
        st(SPR_BOS2, 3, 3, A::Chase, S_BOS2_RUN1), // 565 S_BOS2_RUN8
        st(SPR_BOS2, 4, 8, A::FaceTarget, S_BOS2_ATK2), // 566 S_BOS2_ATK1
        st(SPR_BOS2, 5, 8, A::FaceTarget, S_BOS2_ATK3), // 567 S_BOS2_ATK2
        st(SPR_BOS2, 6, 8, A::BruisAttack, S_BOS2_RUN1), // 568 S_BOS2_ATK3
        st(SPR_BOS2, 7, 2, A::None, S_BOS2_PAIN2), // 569 S_BOS2_PAIN
        st(SPR_BOS2, 7, 2, A::Pain, S_BOS2_RUN1), // 570 S_BOS2_PAIN2
        st(SPR_BOS2, 8, 8, A::None, S_BOS2_DIE2), // 571 S_BOS2_DIE1
        st(SPR_BOS2, 9, 8, A::Scream, S_BOS2_DIE3), // 572 S_BOS2_DIE2
        st(SPR_BOS2, 10, 8, A::None, S_BOS2_DIE4), // 573 S_BOS2_DIE3
        st(SPR_BOS2, 11, 8, A::Fall, S_BOS2_DIE5), // 574 S_BOS2_DIE4
        st(SPR_BOS2, 12, 8, A::None, S_BOS2_DIE6), // 575 S_BOS2_DIE5
        st(SPR_BOS2, 13, 8, A::None, S_BOS2_DIE7), // 576 S_BOS2_DIE6
        st(SPR_BOS2, 14, -1, A::None, S_NULL), // 577 S_BOS2_DIE7
        st(SPR_BOS2, 14, 8, A::None, S_BOS2_RAISE2), // 578 S_BOS2_RAISE1
        st(SPR_BOS2, 13, 8, A::None, S_BOS2_RAISE3), // 579 S_BOS2_RAISE2
        st(SPR_BOS2, 12, 8, A::None, S_BOS2_RAISE4), // 580 S_BOS2_RAISE3
        st(SPR_BOS2, 11, 8, A::None, S_BOS2_RAISE5), // 581 S_BOS2_RAISE4
        st(SPR_BOS2, 10, 8, A::None, S_BOS2_RAISE6), // 582 S_BOS2_RAISE5
        st(SPR_BOS2, 9, 8, A::None, S_BOS2_RAISE7), // 583 S_BOS2_RAISE6
        st(SPR_BOS2, 8, 8, A::None, S_BOS2_RUN1), // 584 S_BOS2_RAISE7
        st(SPR_SKUL, B | 0, 10, A::Look, S_SKULL_STND2), // 585 S_SKULL_STND
        st(SPR_SKUL, B | 1, 10, A::Look, S_SKULL_STND), // 586 S_SKULL_STND2
        st(SPR_SKUL, B | 0, 6, A::Chase, S_SKULL_RUN2), // 587 S_SKULL_RUN1
        st(SPR_SKUL, B | 1, 6, A::Chase, S_SKULL_RUN1), // 588 S_SKULL_RUN2
        st(SPR_SKUL, B | 2, 10, A::FaceTarget, S_SKULL_ATK2), // 589 S_SKULL_ATK1
        st(SPR_SKUL, B | 3, 4, A::SkullAttack, S_SKULL_ATK3), // 590 S_SKULL_ATK2
        st(SPR_SKUL, B | 2, 4, A::None, S_SKULL_ATK4), // 591 S_SKULL_ATK3
        st(SPR_SKUL, B | 3, 4, A::None, S_SKULL_ATK3), // 592 S_SKULL_ATK4
        st(SPR_SKUL, B | 4, 3, A::None, S_SKULL_PAIN2), // 593 S_SKULL_PAIN
        st(SPR_SKUL, B | 4, 6, A::Pain, S_SKULL_RUN1), // 594 S_SKULL_PAIN2
        st(SPR_SKUL, B | 5, 6, A::None, S_SKULL_DIE2), // 595 S_SKULL_DIE1
        st(SPR_SKUL, B | 6, 6, A::Scream, S_SKULL_DIE3), // 596 S_SKULL_DIE2
        st(SPR_SKUL, B | 7, 6, A::None, S_SKULL_DIE4), // 597 S_SKULL_DIE3
        st(SPR_SKUL, B | 8, 6, A::Fall, S_SKULL_DIE5), // 598 S_SKULL_DIE4
        st(SPR_SKUL, 9, 6, A::None, S_SKULL_DIE6), // 599 S_SKULL_DIE5
        st(SPR_SKUL, 10, 6, A::None, S_NULL), // 600 S_SKULL_DIE6
        st(SPR_SPID, 0, 10, A::Look, S_SPID_STND2), // 601 S_SPID_STND
        st(SPR_SPID, 1, 10, A::Look, S_SPID_STND), // 602 S_SPID_STND2
        st(SPR_SPID, 0, 3, A::Metal, S_SPID_RUN2), // 603 S_SPID_RUN1
        st(SPR_SPID, 0, 3, A::Chase, S_SPID_RUN3), // 604 S_SPID_RUN2
        st(SPR_SPID, 1, 3, A::Chase, S_SPID_RUN4), // 605 S_SPID_RUN3
        st(SPR_SPID, 1, 3, A::Chase, S_SPID_RUN5), // 606 S_SPID_RUN4
        st(SPR_SPID, 2, 3, A::Metal, S_SPID_RUN6), // 607 S_SPID_RUN5
        st(SPR_SPID, 2, 3, A::Chase, S_SPID_RUN7), // 608 S_SPID_RUN6
        st(SPR_SPID, 3, 3, A::Chase, S_SPID_RUN8), // 609 S_SPID_RUN7
        st(SPR_SPID, 3, 3, A::Chase, S_SPID_RUN9), // 610 S_SPID_RUN8
        st(SPR_SPID, 4, 3, A::Metal, S_SPID_RUN10), // 611 S_SPID_RUN9
        st(SPR_SPID, 4, 3, A::Chase, S_SPID_RUN11), // 612 S_SPID_RUN10
        st(SPR_SPID, 5, 3, A::Chase, S_SPID_RUN12), // 613 S_SPID_RUN11
        st(SPR_SPID, 5, 3, A::Chase, S_SPID_RUN1), // 614 S_SPID_RUN12
        st(SPR_SPID, B | 0, 20, A::FaceTarget, S_SPID_ATK2), // 615 S_SPID_ATK1
        st(SPR_SPID, B | 6, 4, A::SPosAttack, S_SPID_ATK3), // 616 S_SPID_ATK2
        st(SPR_SPID, B | 7, 4, A::SPosAttack, S_SPID_ATK4), // 617 S_SPID_ATK3
        st(SPR_SPID, B | 7, 1, A::SpidRefire, S_SPID_ATK2), // 618 S_SPID_ATK4
        st(SPR_SPID, 8, 3, A::None, S_SPID_PAIN2), // 619 S_SPID_PAIN
        st(SPR_SPID, 8, 3, A::Pain, S_SPID_RUN1), // 620 S_SPID_PAIN2
        st(SPR_SPID, 9, 20, A::Scream, S_SPID_DIE2), // 621 S_SPID_DIE1
        st(SPR_SPID, 10, 10, A::Fall, S_SPID_DIE3), // 622 S_SPID_DIE2
        st(SPR_SPID, 11, 10, A::None, S_SPID_DIE4), // 623 S_SPID_DIE3
        st(SPR_SPID, 12, 10, A::None, S_SPID_DIE5), // 624 S_SPID_DIE4
        st(SPR_SPID, 13, 10, A::None, S_SPID_DIE6), // 625 S_SPID_DIE5
        st(SPR_SPID, 14, 10, A::None, S_SPID_DIE7), // 626 S_SPID_DIE6
        st(SPR_SPID, 15, 10, A::None, S_SPID_DIE8), // 627 S_SPID_DIE7
        st(SPR_SPID, 16, 10, A::None, S_SPID_DIE9), // 628 S_SPID_DIE8
        st(SPR_SPID, 17, 10, A::None, S_SPID_DIE10), // 629 S_SPID_DIE9
        st(SPR_SPID, 18, 30, A::None, S_SPID_DIE11), // 630 S_SPID_DIE10
        st(SPR_SPID, 18, -1, A::BossDeath, S_NULL), // 631 S_SPID_DIE11
        st(SPR_BSPI, 0, 10, A::Look, S_BSPI_STND2), // 632 S_BSPI_STND
        st(SPR_BSPI, 1, 10, A::Look, S_BSPI_STND), // 633 S_BSPI_STND2
        st(SPR_BSPI, 0, 20, A::None, S_BSPI_RUN1), // 634 S_BSPI_SIGHT
        st(SPR_BSPI, 0, 3, A::BabyMetal, S_BSPI_RUN2), // 635 S_BSPI_RUN1
        st(SPR_BSPI, 0, 3, A::Chase, S_BSPI_RUN3), // 636 S_BSPI_RUN2
        st(SPR_BSPI, 1, 3, A::Chase, S_BSPI_RUN4), // 637 S_BSPI_RUN3
        st(SPR_BSPI, 1, 3, A::Chase, S_BSPI_RUN5), // 638 S_BSPI_RUN4
        st(SPR_BSPI, 2, 3, A::Chase, S_BSPI_RUN6), // 639 S_BSPI_RUN5
        st(SPR_BSPI, 2, 3, A::Chase, S_BSPI_RUN7), // 640 S_BSPI_RUN6
        st(SPR_BSPI, 3, 3, A::BabyMetal, S_BSPI_RUN8), // 641 S_BSPI_RUN7
        st(SPR_BSPI, 3, 3, A::Chase, S_BSPI_RUN9), // 642 S_BSPI_RUN8
        st(SPR_BSPI, 4, 3, A::Chase, S_BSPI_RUN10), // 643 S_BSPI_RUN9
        st(SPR_BSPI, 4, 3, A::Chase, S_BSPI_RUN11), // 644 S_BSPI_RUN10
        st(SPR_BSPI, 5, 3, A::Chase, S_BSPI_RUN12), // 645 S_BSPI_RUN11
        st(SPR_BSPI, 5, 3, A::Chase, S_BSPI_RUN1), // 646 S_BSPI_RUN12
        st(SPR_BSPI, B | 0, 20, A::FaceTarget, S_BSPI_ATK2), // 647 S_BSPI_ATK1
        st(SPR_BSPI, B | 6, 4, A::BspiAttack, S_BSPI_ATK3), // 648 S_BSPI_ATK2
        st(SPR_BSPI, B | 7, 4, A::None, S_BSPI_ATK4), // 649 S_BSPI_ATK3
        st(SPR_BSPI, B | 7, 1, A::SpidRefire, S_BSPI_ATK2), // 650 S_BSPI_ATK4
        st(SPR_BSPI, 8, 3, A::None, S_BSPI_PAIN2), // 651 S_BSPI_PAIN
        st(SPR_BSPI, 8, 3, A::Pain, S_BSPI_RUN1), // 652 S_BSPI_PAIN2
        st(SPR_BSPI, 9, 20, A::Scream, S_BSPI_DIE2), // 653 S_BSPI_DIE1
        st(SPR_BSPI, 10, 7, A::Fall, S_BSPI_DIE3), // 654 S_BSPI_DIE2
        st(SPR_BSPI, 11, 7, A::None, S_BSPI_DIE4), // 655 S_BSPI_DIE3
        st(SPR_BSPI, 12, 7, A::None, S_BSPI_DIE5), // 656 S_BSPI_DIE4
        st(SPR_BSPI, 13, 7, A::None, S_BSPI_DIE6), // 657 S_BSPI_DIE5
        st(SPR_BSPI, 14, 7, A::None, S_BSPI_DIE7), // 658 S_BSPI_DIE6
        st(SPR_BSPI, 15, -1, A::BossDeath, S_NULL), // 659 S_BSPI_DIE7
        st(SPR_BSPI, 15, 5, A::None, S_BSPI_RAISE2), // 660 S_BSPI_RAISE1
        st(SPR_BSPI, 14, 5, A::None, S_BSPI_RAISE3), // 661 S_BSPI_RAISE2
        st(SPR_BSPI, 13, 5, A::None, S_BSPI_RAISE4), // 662 S_BSPI_RAISE3
        st(SPR_BSPI, 12, 5, A::None, S_BSPI_RAISE5), // 663 S_BSPI_RAISE4
        st(SPR_BSPI, 11, 5, A::None, S_BSPI_RAISE6), // 664 S_BSPI_RAISE5
        st(SPR_BSPI, 10, 5, A::None, S_BSPI_RAISE7), // 665 S_BSPI_RAISE6
        st(SPR_BSPI, 9, 5, A::None, S_BSPI_RUN1), // 666 S_BSPI_RAISE7
        st(SPR_APLS, B | 0, 5, A::None, S_ARACH_PLAZ2), // 667 S_ARACH_PLAZ
        st(SPR_APLS, B | 1, 5, A::None, S_ARACH_PLAZ), // 668 S_ARACH_PLAZ2
        st(SPR_APBX, B | 0, 5, A::None, S_ARACH_PLEX2), // 669 S_ARACH_PLEX
        st(SPR_APBX, B | 1, 5, A::None, S_ARACH_PLEX3), // 670 S_ARACH_PLEX2
        st(SPR_APBX, B | 2, 5, A::None, S_ARACH_PLEX4), // 671 S_ARACH_PLEX3
        st(SPR_APBX, B | 3, 5, A::None, S_ARACH_PLEX5), // 672 S_ARACH_PLEX4
        st(SPR_APBX, B | 4, 5, A::None, S_NULL), // 673 S_ARACH_PLEX5
        st(SPR_CYBR, 0, 10, A::Look, S_CYBER_STND2), // 674 S_CYBER_STND
        st(SPR_CYBR, 1, 10, A::Look, S_CYBER_STND), // 675 S_CYBER_STND2
        st(SPR_CYBR, 0, 3, A::Hoof, S_CYBER_RUN2), // 676 S_CYBER_RUN1
        st(SPR_CYBR, 0, 3, A::Chase, S_CYBER_RUN3), // 677 S_CYBER_RUN2
        st(SPR_CYBR, 1, 3, A::Chase, S_CYBER_RUN4), // 678 S_CYBER_RUN3
        st(SPR_CYBR, 1, 3, A::Chase, S_CYBER_RUN5), // 679 S_CYBER_RUN4
        st(SPR_CYBR, 2, 3, A::Chase, S_CYBER_RUN6), // 680 S_CYBER_RUN5
        st(SPR_CYBR, 2, 3, A::Chase, S_CYBER_RUN7), // 681 S_CYBER_RUN6
        st(SPR_CYBR, 3, 3, A::Metal, S_CYBER_RUN8), // 682 S_CYBER_RUN7
        st(SPR_CYBR, 3, 3, A::Chase, S_CYBER_RUN1), // 683 S_CYBER_RUN8
        st(SPR_CYBR, 4, 6, A::FaceTarget, S_CYBER_ATK2), // 684 S_CYBER_ATK1
        st(SPR_CYBR, 5, 12, A::CyberAttack, S_CYBER_ATK3), // 685 S_CYBER_ATK2
        st(SPR_CYBR, 4, 12, A::FaceTarget, S_CYBER_ATK4), // 686 S_CYBER_ATK3
        st(SPR_CYBR, 5, 12, A::CyberAttack, S_CYBER_ATK5), // 687 S_CYBER_ATK4
        st(SPR_CYBR, 4, 12, A::FaceTarget, S_CYBER_ATK6), // 688 S_CYBER_ATK5
        st(SPR_CYBR, 5, 12, A::CyberAttack, S_CYBER_RUN1), // 689 S_CYBER_ATK6
        st(SPR_CYBR, 6, 10, A::Pain, S_CYBER_RUN1), // 690 S_CYBER_PAIN
        st(SPR_CYBR, 7, 10, A::None, S_CYBER_DIE2), // 691 S_CYBER_DIE1
        st(SPR_CYBR, 8, 10, A::Scream, S_CYBER_DIE3), // 692 S_CYBER_DIE2
        st(SPR_CYBR, 9, 10, A::None, S_CYBER_DIE4), // 693 S_CYBER_DIE3
        st(SPR_CYBR, 10, 10, A::None, S_CYBER_DIE5), // 694 S_CYBER_DIE4
        st(SPR_CYBR, 11, 10, A::None, S_CYBER_DIE6), // 695 S_CYBER_DIE5
        st(SPR_CYBR, 12, 10, A::Fall, S_CYBER_DIE7), // 696 S_CYBER_DIE6
        st(SPR_CYBR, 13, 10, A::None, S_CYBER_DIE8), // 697 S_CYBER_DIE7
        st(SPR_CYBR, 14, 10, A::None, S_CYBER_DIE9), // 698 S_CYBER_DIE8
        st(SPR_CYBR, 15, 30, A::None, S_CYBER_DIE10), // 699 S_CYBER_DIE9
        st(SPR_CYBR, 15, -1, A::BossDeath, S_NULL), // 700 S_CYBER_DIE10
        st(SPR_PAIN, 0, 10, A::Look, S_PAIN_STND), // 701 S_PAIN_STND
        st(SPR_PAIN, 0, 3, A::Chase, S_PAIN_RUN2), // 702 S_PAIN_RUN1
        st(SPR_PAIN, 0, 3, A::Chase, S_PAIN_RUN3), // 703 S_PAIN_RUN2
        st(SPR_PAIN, 1, 3, A::Chase, S_PAIN_RUN4), // 704 S_PAIN_RUN3
        st(SPR_PAIN, 1, 3, A::Chase, S_PAIN_RUN5), // 705 S_PAIN_RUN4
        st(SPR_PAIN, 2, 3, A::Chase, S_PAIN_RUN6), // 706 S_PAIN_RUN5
        st(SPR_PAIN, 2, 3, A::Chase, S_PAIN_RUN1), // 707 S_PAIN_RUN6
        st(SPR_PAIN, 3, 5, A::FaceTarget, S_PAIN_ATK2), // 708 S_PAIN_ATK1
        st(SPR_PAIN, 4, 5, A::FaceTarget, S_PAIN_ATK3), // 709 S_PAIN_ATK2
        st(SPR_PAIN, B | 5, 5, A::FaceTarget, S_PAIN_ATK4), // 710 S_PAIN_ATK3
        st(SPR_PAIN, B | 5, 0, A::PainAttack, S_PAIN_RUN1), // 711 S_PAIN_ATK4
        st(SPR_PAIN, 6, 6, A::None, S_PAIN_PAIN2), // 712 S_PAIN_PAIN
        st(SPR_PAIN, 6, 6, A::Pain, S_PAIN_RUN1), // 713 S_PAIN_PAIN2
        st(SPR_PAIN, B | 7, 8, A::None, S_PAIN_DIE2), // 714 S_PAIN_DIE1
        st(SPR_PAIN, B | 8, 8, A::Scream, S_PAIN_DIE3), // 715 S_PAIN_DIE2
        st(SPR_PAIN, B | 9, 8, A::None, S_PAIN_DIE4), // 716 S_PAIN_DIE3
        st(SPR_PAIN, B | 10, 8, A::None, S_PAIN_DIE5), // 717 S_PAIN_DIE4
        st(SPR_PAIN, B | 11, 8, A::PainDie, S_PAIN_DIE6), // 718 S_PAIN_DIE5
        st(SPR_PAIN, B | 12, 8, A::None, S_NULL), // 719 S_PAIN_DIE6
        st(SPR_PAIN, 12, 8, A::None, S_PAIN_RAISE2), // 720 S_PAIN_RAISE1
        st(SPR_PAIN, 11, 8, A::None, S_PAIN_RAISE3), // 721 S_PAIN_RAISE2
        st(SPR_PAIN, 10, 8, A::None, S_PAIN_RAISE4), // 722 S_PAIN_RAISE3
        st(SPR_PAIN, 9, 8, A::None, S_PAIN_RAISE5), // 723 S_PAIN_RAISE4
        st(SPR_PAIN, 8, 8, A::None, S_PAIN_RAISE6), // 724 S_PAIN_RAISE5
        st(SPR_PAIN, 7, 8, A::None, S_PAIN_RUN1), // 725 S_PAIN_RAISE6
        st(SPR_SSWV, 0, 10, A::Look, S_SSWV_STND2), // 726 S_SSWV_STND
        st(SPR_SSWV, 1, 10, A::Look, S_SSWV_STND), // 727 S_SSWV_STND2
        st(SPR_SSWV, 0, 3, A::Chase, S_SSWV_RUN2), // 728 S_SSWV_RUN1
        st(SPR_SSWV, 0, 3, A::Chase, S_SSWV_RUN3), // 729 S_SSWV_RUN2
        st(SPR_SSWV, 1, 3, A::Chase, S_SSWV_RUN4), // 730 S_SSWV_RUN3
        st(SPR_SSWV, 1, 3, A::Chase, S_SSWV_RUN5), // 731 S_SSWV_RUN4
        st(SPR_SSWV, 2, 3, A::Chase, S_SSWV_RUN6), // 732 S_SSWV_RUN5
        st(SPR_SSWV, 2, 3, A::Chase, S_SSWV_RUN7), // 733 S_SSWV_RUN6
        st(SPR_SSWV, 3, 3, A::Chase, S_SSWV_RUN8), // 734 S_SSWV_RUN7
        st(SPR_SSWV, 3, 3, A::Chase, S_SSWV_RUN1), // 735 S_SSWV_RUN8
        st(SPR_SSWV, 4, 10, A::FaceTarget, S_SSWV_ATK2), // 736 S_SSWV_ATK1
        st(SPR_SSWV, 5, 10, A::FaceTarget, S_SSWV_ATK3), // 737 S_SSWV_ATK2
        st(SPR_SSWV, B | 6, 4, A::CPosAttack, S_SSWV_ATK4), // 738 S_SSWV_ATK3
        st(SPR_SSWV, 5, 6, A::FaceTarget, S_SSWV_ATK5), // 739 S_SSWV_ATK4
        st(SPR_SSWV, B | 6, 4, A::CPosAttack, S_SSWV_ATK6), // 740 S_SSWV_ATK5
        st(SPR_SSWV, 5, 1, A::CPosRefire, S_SSWV_ATK2), // 741 S_SSWV_ATK6
        st(SPR_SSWV, 7, 3, A::None, S_SSWV_PAIN2), // 742 S_SSWV_PAIN
        st(SPR_SSWV, 7, 3, A::Pain, S_SSWV_RUN1), // 743 S_SSWV_PAIN2
        st(SPR_SSWV, 8, 5, A::None, S_SSWV_DIE2), // 744 S_SSWV_DIE1
        st(SPR_SSWV, 9, 5, A::Scream, S_SSWV_DIE3), // 745 S_SSWV_DIE2
        st(SPR_SSWV, 10, 5, A::Fall, S_SSWV_DIE4), // 746 S_SSWV_DIE3
        st(SPR_SSWV, 11, 5, A::None, S_SSWV_DIE5), // 747 S_SSWV_DIE4
        st(SPR_SSWV, 12, -1, A::None, S_NULL), // 748 S_SSWV_DIE5
        st(SPR_SSWV, 13, 5, A::None, S_SSWV_XDIE2), // 749 S_SSWV_XDIE1
        st(SPR_SSWV, 14, 5, A::XScream, S_SSWV_XDIE3), // 750 S_SSWV_XDIE2
        st(SPR_SSWV, 15, 5, A::Fall, S_SSWV_XDIE4), // 751 S_SSWV_XDIE3
        st(SPR_SSWV, 16, 5, A::None, S_SSWV_XDIE5), // 752 S_SSWV_XDIE4
        st(SPR_SSWV, 17, 5, A::None, S_SSWV_XDIE6), // 753 S_SSWV_XDIE5
        st(SPR_SSWV, 18, 5, A::None, S_SSWV_XDIE7), // 754 S_SSWV_XDIE6
        st(SPR_SSWV, 19, 5, A::None, S_SSWV_XDIE8), // 755 S_SSWV_XDIE7
        st(SPR_SSWV, 20, 5, A::None, S_SSWV_XDIE9), // 756 S_SSWV_XDIE8
        st(SPR_SSWV, 21, -1, A::None, S_NULL), // 757 S_SSWV_XDIE9
        st(SPR_SSWV, 12, 5, A::None, S_SSWV_RAISE2), // 758 S_SSWV_RAISE1
        st(SPR_SSWV, 11, 5, A::None, S_SSWV_RAISE3), // 759 S_SSWV_RAISE2
        st(SPR_SSWV, 10, 5, A::None, S_SSWV_RAISE4), // 760 S_SSWV_RAISE3
        st(SPR_SSWV, 9, 5, A::None, S_SSWV_RAISE5), // 761 S_SSWV_RAISE4
        st(SPR_SSWV, 8, 5, A::None, S_SSWV_RUN1), // 762 S_SSWV_RAISE5
        st(SPR_KEEN, 0, -1, A::None, S_KEENSTND), // 763 S_KEENSTND
        st(SPR_KEEN, 0, 6, A::None, S_COMMKEEN2), // 764 S_COMMKEEN
        st(SPR_KEEN, 1, 6, A::None, S_COMMKEEN3), // 765 S_COMMKEEN2
        st(SPR_KEEN, 2, 6, A::Scream, S_COMMKEEN4), // 766 S_COMMKEEN3
        st(SPR_KEEN, 3, 6, A::None, S_COMMKEEN5), // 767 S_COMMKEEN4
        st(SPR_KEEN, 4, 6, A::None, S_COMMKEEN6), // 768 S_COMMKEEN5
        st(SPR_KEEN, 5, 6, A::None, S_COMMKEEN7), // 769 S_COMMKEEN6
        st(SPR_KEEN, 6, 6, A::None, S_COMMKEEN8), // 770 S_COMMKEEN7
        st(SPR_KEEN, 7, 6, A::None, S_COMMKEEN9), // 771 S_COMMKEEN8
        st(SPR_KEEN, 8, 6, A::None, S_COMMKEEN10), // 772 S_COMMKEEN9
        st(SPR_KEEN, 9, 6, A::None, S_COMMKEEN11), // 773 S_COMMKEEN10
        st(SPR_KEEN, 10, 6, A::KeenDie, S_COMMKEEN12), // 774 S_COMMKEEN11
        st(SPR_KEEN, 11, -1, A::None, S_NULL), // 775 S_COMMKEEN12
        st(SPR_KEEN, 12, 4, A::None, S_KEENPAIN2), // 776 S_KEENPAIN
        st(SPR_KEEN, 12, 8, A::Pain, S_KEENSTND), // 777 S_KEENPAIN2
        st(SPR_BBRN, 0, -1, A::None, S_NULL), // 778 S_BRAIN
        st(SPR_BBRN, 1, 36, A::BrainPain, S_BRAIN), // 779 S_BRAIN_PAIN
        st(SPR_BBRN, 0, 100, A::BrainScream, S_BRAIN_DIE2), // 780 S_BRAIN_DIE1
        st(SPR_BBRN, 0, 10, A::None, S_BRAIN_DIE3), // 781 S_BRAIN_DIE2
        st(SPR_BBRN, 0, 10, A::None, S_BRAIN_DIE4), // 782 S_BRAIN_DIE3
        st(SPR_BBRN, 0, -1, A::BrainDie, S_NULL), // 783 S_BRAIN_DIE4
        st(SPR_SSWV, 0, 10, A::Look, S_BRAINEYE), // 784 S_BRAINEYE
        st(SPR_SSWV, 0, 181, A::BrainAwake, S_BRAINEYE1), // 785 S_BRAINEYESEE
        st(SPR_SSWV, 0, 150, A::BrainSpit, S_BRAINEYE1), // 786 S_BRAINEYE1
        st(SPR_BOSF, B | 0, 3, A::SpawnSound, S_SPAWN2), // 787 S_SPAWN1
        st(SPR_BOSF, B | 1, 3, A::SpawnFly, S_SPAWN3), // 788 S_SPAWN2
        st(SPR_BOSF, B | 2, 3, A::SpawnFly, S_SPAWN4), // 789 S_SPAWN3
        st(SPR_BOSF, B | 3, 3, A::SpawnFly, S_SPAWN1), // 790 S_SPAWN4
        st(SPR_FIRE, B | 0, 4, A::Fire, S_SPAWNFIRE2), // 791 S_SPAWNFIRE1
        st(SPR_FIRE, B | 1, 4, A::Fire, S_SPAWNFIRE3), // 792 S_SPAWNFIRE2
        st(SPR_FIRE, B | 2, 4, A::Fire, S_SPAWNFIRE4), // 793 S_SPAWNFIRE3
        st(SPR_FIRE, B | 3, 4, A::Fire, S_SPAWNFIRE5), // 794 S_SPAWNFIRE4
        st(SPR_FIRE, B | 4, 4, A::Fire, S_SPAWNFIRE6), // 795 S_SPAWNFIRE5
        st(SPR_FIRE, B | 5, 4, A::Fire, S_SPAWNFIRE7), // 796 S_SPAWNFIRE6
        st(SPR_FIRE, B | 6, 4, A::Fire, S_SPAWNFIRE8), // 797 S_SPAWNFIRE7
        st(SPR_FIRE, B | 7, 4, A::Fire, S_NULL), // 798 S_SPAWNFIRE8
        st(SPR_MISL, B | 1, 10, A::None, S_BRAINEXPLODE2), // 799 S_BRAINEXPLODE1
        st(SPR_MISL, B | 2, 10, A::None, S_BRAINEXPLODE3), // 800 S_BRAINEXPLODE2
        st(SPR_MISL, B | 3, 10, A::BrainExplode, S_NULL), // 801 S_BRAINEXPLODE3
        st(SPR_ARM1, 0, 6, A::None, S_ARM1A), // 802 S_ARM1
        st(SPR_ARM1, B | 1, 7, A::None, S_ARM1), // 803 S_ARM1A
        st(SPR_ARM2, 0, 6, A::None, S_ARM2A), // 804 S_ARM2
        st(SPR_ARM2, B | 1, 6, A::None, S_ARM2), // 805 S_ARM2A
        st(SPR_BAR1, 0, 6, A::None, S_BAR2), // 806 S_BAR1
        st(SPR_BAR1, 1, 6, A::None, S_BAR1), // 807 S_BAR2
        st(SPR_BEXP, B | 0, 5, A::None, S_BEXP2), // 808 S_BEXP
        st(SPR_BEXP, B | 1, 5, A::Scream, S_BEXP3), // 809 S_BEXP2
        st(SPR_BEXP, B | 2, 5, A::None, S_BEXP4), // 810 S_BEXP3
        st(SPR_BEXP, B | 3, 10, A::Explode, S_BEXP5), // 811 S_BEXP4
        st(SPR_BEXP, B | 4, 10, A::None, S_NULL), // 812 S_BEXP5
        st(SPR_FCAN, B | 0, 4, A::None, S_BBAR2), // 813 S_BBAR1
        st(SPR_FCAN, B | 1, 4, A::None, S_BBAR3), // 814 S_BBAR2
        st(SPR_FCAN, B | 2, 4, A::None, S_BBAR1), // 815 S_BBAR3
        st(SPR_BON1, 0, 6, A::None, S_BON1A), // 816 S_BON1
        st(SPR_BON1, 1, 6, A::None, S_BON1B), // 817 S_BON1A
        st(SPR_BON1, 2, 6, A::None, S_BON1C), // 818 S_BON1B
        st(SPR_BON1, 3, 6, A::None, S_BON1D), // 819 S_BON1C
        st(SPR_BON1, 2, 6, A::None, S_BON1E), // 820 S_BON1D
        st(SPR_BON1, 1, 6, A::None, S_BON1), // 821 S_BON1E
        st(SPR_BON2, 0, 6, A::None, S_BON2A), // 822 S_BON2
        st(SPR_BON2, 1, 6, A::None, S_BON2B), // 823 S_BON2A
        st(SPR_BON2, 2, 6, A::None, S_BON2C), // 824 S_BON2B
        st(SPR_BON2, 3, 6, A::None, S_BON2D), // 825 S_BON2C
        st(SPR_BON2, 2, 6, A::None, S_BON2E), // 826 S_BON2D
        st(SPR_BON2, 1, 6, A::None, S_BON2), // 827 S_BON2E
        st(SPR_BKEY, 0, 10, A::None, S_BKEY2), // 828 S_BKEY
        st(SPR_BKEY, B | 1, 10, A::None, S_BKEY), // 829 S_BKEY2
        st(SPR_RKEY, 0, 10, A::None, S_RKEY2), // 830 S_RKEY
        st(SPR_RKEY, B | 1, 10, A::None, S_RKEY), // 831 S_RKEY2
        st(SPR_YKEY, 0, 10, A::None, S_YKEY2), // 832 S_YKEY
        st(SPR_YKEY, B | 1, 10, A::None, S_YKEY), // 833 S_YKEY2
        st(SPR_BSKU, 0, 10, A::None, S_BSKULL2), // 834 S_BSKULL
        st(SPR_BSKU, B | 1, 10, A::None, S_BSKULL), // 835 S_BSKULL2
        st(SPR_RSKU, 0, 10, A::None, S_RSKULL2), // 836 S_RSKULL
        st(SPR_RSKU, B | 1, 10, A::None, S_RSKULL), // 837 S_RSKULL2
        st(SPR_YSKU, 0, 10, A::None, S_YSKULL2), // 838 S_YSKULL
        st(SPR_YSKU, B | 1, 10, A::None, S_YSKULL), // 839 S_YSKULL2
        st(SPR_STIM, 0, -1, A::None, S_NULL), // 840 S_STIM
        st(SPR_MEDI, 0, -1, A::None, S_NULL), // 841 S_MEDI
        st(SPR_SOUL, B | 0, 6, A::None, S_SOUL2), // 842 S_SOUL
        st(SPR_SOUL, B | 1, 6, A::None, S_SOUL3), // 843 S_SOUL2
        st(SPR_SOUL, B | 2, 6, A::None, S_SOUL4), // 844 S_SOUL3
        st(SPR_SOUL, B | 3, 6, A::None, S_SOUL5), // 845 S_SOUL4
        st(SPR_SOUL, B | 2, 6, A::None, S_SOUL6), // 846 S_SOUL5
        st(SPR_SOUL, B | 1, 6, A::None, S_SOUL), // 847 S_SOUL6
        st(SPR_PINV, B | 0, 6, A::None, S_PINV2), // 848 S_PINV
        st(SPR_PINV, B | 1, 6, A::None, S_PINV3), // 849 S_PINV2
        st(SPR_PINV, B | 2, 6, A::None, S_PINV4), // 850 S_PINV3
        st(SPR_PINV, B | 3, 6, A::None, S_PINV), // 851 S_PINV4
        st(SPR_PSTR, B | 0, -1, A::None, S_NULL), // 852 S_PSTR
        st(SPR_PINS, B | 0, 6, A::None, S_PINS2), // 853 S_PINS
        st(SPR_PINS, B | 1, 6, A::None, S_PINS3), // 854 S_PINS2
        st(SPR_PINS, B | 2, 6, A::None, S_PINS4), // 855 S_PINS3
        st(SPR_PINS, B | 3, 6, A::None, S_PINS), // 856 S_PINS4
        st(SPR_MEGA, B | 0, 6, A::None, S_MEGA2), // 857 S_MEGA
        st(SPR_MEGA, B | 1, 6, A::None, S_MEGA3), // 858 S_MEGA2
        st(SPR_MEGA, B | 2, 6, A::None, S_MEGA4), // 859 S_MEGA3
        st(SPR_MEGA, B | 3, 6, A::None, S_MEGA), // 860 S_MEGA4
        st(SPR_SUIT, B | 0, -1, A::None, S_NULL), // 861 S_SUIT
        st(SPR_PMAP, B | 0, 6, A::None, S_PMAP2), // 862 S_PMAP
        st(SPR_PMAP, B | 1, 6, A::None, S_PMAP3), // 863 S_PMAP2
        st(SPR_PMAP, B | 2, 6, A::None, S_PMAP4), // 864 S_PMAP3
        st(SPR_PMAP, B | 3, 6, A::None, S_PMAP5), // 865 S_PMAP4
        st(SPR_PMAP, B | 2, 6, A::None, S_PMAP6), // 866 S_PMAP5
        st(SPR_PMAP, B | 1, 6, A::None, S_PMAP), // 867 S_PMAP6
        st(SPR_PVIS, B | 0, 6, A::None, S_PVIS2), // 868 S_PVIS
        st(SPR_PVIS, 1, 6, A::None, S_PVIS), // 869 S_PVIS2
        st(SPR_CLIP, 0, -1, A::None, S_NULL), // 870 S_CLIP
        st(SPR_AMMO, 0, -1, A::None, S_NULL), // 871 S_AMMO
        st(SPR_ROCK, 0, -1, A::None, S_NULL), // 872 S_ROCK
        st(SPR_BROK, 0, -1, A::None, S_NULL), // 873 S_BROK
        st(SPR_CELL, 0, -1, A::None, S_NULL), // 874 S_CELL
        st(SPR_CELP, 0, -1, A::None, S_NULL), // 875 S_CELP
        st(SPR_SHEL, 0, -1, A::None, S_NULL), // 876 S_SHEL
        st(SPR_SBOX, 0, -1, A::None, S_NULL), // 877 S_SBOX
        st(SPR_BPAK, 0, -1, A::None, S_NULL), // 878 S_BPAK
        st(SPR_BFUG, 0, -1, A::None, S_NULL), // 879 S_BFUG
        st(SPR_MGUN, 0, -1, A::None, S_NULL), // 880 S_MGUN
        st(SPR_CSAW, 0, -1, A::None, S_NULL), // 881 S_CSAW
        st(SPR_LAUN, 0, -1, A::None, S_NULL), // 882 S_LAUN
        st(SPR_PLAS, 0, -1, A::None, S_NULL), // 883 S_PLAS
        st(SPR_SHOT, 0, -1, A::None, S_NULL), // 884 S_SHOT
        st(SPR_SGN2, 0, -1, A::None, S_NULL), // 885 S_SHOT2
        st(SPR_COLU, B | 0, -1, A::None, S_NULL), // 886 S_COLU
        st(SPR_SMT2, 0, -1, A::None, S_NULL), // 887 S_STALAG
        st(SPR_GOR1, 0, 10, A::None, S_BLOODYTWITCH2), // 888 S_BLOODYTWITCH
        st(SPR_GOR1, 1, 15, A::None, S_BLOODYTWITCH3), // 889 S_BLOODYTWITCH2
        st(SPR_GOR1, 2, 8, A::None, S_BLOODYTWITCH4), // 890 S_BLOODYTWITCH3
        st(SPR_GOR1, 1, 6, A::None, S_BLOODYTWITCH), // 891 S_BLOODYTWITCH4
        st(SPR_PLAY, 13, -1, A::None, S_NULL), // 892 S_DEADTORSO
        st(SPR_PLAY, 18, -1, A::None, S_NULL), // 893 S_DEADBOTTOM
        st(SPR_POL2, 0, -1, A::None, S_NULL), // 894 S_HEADSONSTICK
        st(SPR_POL5, 0, -1, A::None, S_NULL), // 895 S_GIBS
        st(SPR_POL4, 0, -1, A::None, S_NULL), // 896 S_HEADONASTICK
        st(SPR_POL3, B | 0, 6, A::None, S_HEADCANDLES2), // 897 S_HEADCANDLES
        st(SPR_POL3, B | 1, 6, A::None, S_HEADCANDLES), // 898 S_HEADCANDLES2
        st(SPR_POL1, 0, -1, A::None, S_NULL), // 899 S_DEADSTICK
        st(SPR_POL6, 0, 6, A::None, S_LIVESTICK2), // 900 S_LIVESTICK
        st(SPR_POL6, 1, 8, A::None, S_LIVESTICK), // 901 S_LIVESTICK2
        st(SPR_GOR2, 0, -1, A::None, S_NULL), // 902 S_MEAT2
        st(SPR_GOR3, 0, -1, A::None, S_NULL), // 903 S_MEAT3
        st(SPR_GOR4, 0, -1, A::None, S_NULL), // 904 S_MEAT4
        st(SPR_GOR5, 0, -1, A::None, S_NULL), // 905 S_MEAT5
        st(SPR_SMIT, 0, -1, A::None, S_NULL), // 906 S_STALAGTITE
        st(SPR_COL1, 0, -1, A::None, S_NULL), // 907 S_TALLGRNCOL
        st(SPR_COL2, 0, -1, A::None, S_NULL), // 908 S_SHRTGRNCOL
        st(SPR_COL3, 0, -1, A::None, S_NULL), // 909 S_TALLREDCOL
        st(SPR_COL4, 0, -1, A::None, S_NULL), // 910 S_SHRTREDCOL
        st(SPR_CAND, B | 0, -1, A::None, S_NULL), // 911 S_CANDLESTIK
        st(SPR_CBRA, B | 0, -1, A::None, S_NULL), // 912 S_CANDELABRA
        st(SPR_COL6, 0, -1, A::None, S_NULL), // 913 S_SKULLCOL
        st(SPR_TRE1, 0, -1, A::None, S_NULL), // 914 S_TORCHTREE
        st(SPR_TRE2, 0, -1, A::None, S_NULL), // 915 S_BIGTREE
        st(SPR_ELEC, 0, -1, A::None, S_NULL), // 916 S_TECHPILLAR
        st(SPR_CEYE, B | 0, 6, A::None, S_EVILEYE2), // 917 S_EVILEYE
        st(SPR_CEYE, B | 1, 6, A::None, S_EVILEYE3), // 918 S_EVILEYE2
        st(SPR_CEYE, B | 2, 6, A::None, S_EVILEYE4), // 919 S_EVILEYE3
        st(SPR_CEYE, B | 1, 6, A::None, S_EVILEYE), // 920 S_EVILEYE4
        st(SPR_FSKU, B | 0, 6, A::None, S_FLOATSKULL2), // 921 S_FLOATSKULL
        st(SPR_FSKU, B | 1, 6, A::None, S_FLOATSKULL3), // 922 S_FLOATSKULL2
        st(SPR_FSKU, B | 2, 6, A::None, S_FLOATSKULL), // 923 S_FLOATSKULL3
        st(SPR_COL5, 0, 14, A::None, S_HEARTCOL2), // 924 S_HEARTCOL
        st(SPR_COL5, 1, 14, A::None, S_HEARTCOL), // 925 S_HEARTCOL2
        st(SPR_TBLU, B | 0, 4, A::None, S_BLUETORCH2), // 926 S_BLUETORCH
        st(SPR_TBLU, B | 1, 4, A::None, S_BLUETORCH3), // 927 S_BLUETORCH2
        st(SPR_TBLU, B | 2, 4, A::None, S_BLUETORCH4), // 928 S_BLUETORCH3
        st(SPR_TBLU, B | 3, 4, A::None, S_BLUETORCH), // 929 S_BLUETORCH4
        st(SPR_TGRN, B | 0, 4, A::None, S_GREENTORCH2), // 930 S_GREENTORCH
        st(SPR_TGRN, B | 1, 4, A::None, S_GREENTORCH3), // 931 S_GREENTORCH2
        st(SPR_TGRN, B | 2, 4, A::None, S_GREENTORCH4), // 932 S_GREENTORCH3
        st(SPR_TGRN, B | 3, 4, A::None, S_GREENTORCH), // 933 S_GREENTORCH4
        st(SPR_TRED, B | 0, 4, A::None, S_REDTORCH2), // 934 S_REDTORCH
        st(SPR_TRED, B | 1, 4, A::None, S_REDTORCH3), // 935 S_REDTORCH2
        st(SPR_TRED, B | 2, 4, A::None, S_REDTORCH4), // 936 S_REDTORCH3
        st(SPR_TRED, B | 3, 4, A::None, S_REDTORCH), // 937 S_REDTORCH4
        st(SPR_SMBT, B | 0, 4, A::None, S_BTORCHSHRT2), // 938 S_BTORCHSHRT
        st(SPR_SMBT, B | 1, 4, A::None, S_BTORCHSHRT3), // 939 S_BTORCHSHRT2
        st(SPR_SMBT, B | 2, 4, A::None, S_BTORCHSHRT4), // 940 S_BTORCHSHRT3
        st(SPR_SMBT, B | 3, 4, A::None, S_BTORCHSHRT), // 941 S_BTORCHSHRT4
        st(SPR_SMGT, B | 0, 4, A::None, S_GTORCHSHRT2), // 942 S_GTORCHSHRT
        st(SPR_SMGT, B | 1, 4, A::None, S_GTORCHSHRT3), // 943 S_GTORCHSHRT2
        st(SPR_SMGT, B | 2, 4, A::None, S_GTORCHSHRT4), // 944 S_GTORCHSHRT3
        st(SPR_SMGT, B | 3, 4, A::None, S_GTORCHSHRT), // 945 S_GTORCHSHRT4
        st(SPR_SMRT, B | 0, 4, A::None, S_RTORCHSHRT2), // 946 S_RTORCHSHRT
        st(SPR_SMRT, B | 1, 4, A::None, S_RTORCHSHRT3), // 947 S_RTORCHSHRT2
        st(SPR_SMRT, B | 2, 4, A::None, S_RTORCHSHRT4), // 948 S_RTORCHSHRT3
        st(SPR_SMRT, B | 3, 4, A::None, S_RTORCHSHRT), // 949 S_RTORCHSHRT4
        st(SPR_HDB1, 0, -1, A::None, S_NULL), // 950 S_HANGNOGUTS
        st(SPR_HDB2, 0, -1, A::None, S_NULL), // 951 S_HANGBNOBRAIN
        st(SPR_HDB3, 0, -1, A::None, S_NULL), // 952 S_HANGTLOOKDN
        st(SPR_HDB4, 0, -1, A::None, S_NULL), // 953 S_HANGTSKULL
        st(SPR_HDB5, 0, -1, A::None, S_NULL), // 954 S_HANGTLOOKUP
        st(SPR_HDB6, 0, -1, A::None, S_NULL), // 955 S_HANGTNOBRAIN
        st(SPR_POB1, 0, -1, A::None, S_NULL), // 956 S_COLONGIBS
        st(SPR_POB2, 0, -1, A::None, S_NULL), // 957 S_SMALLPOOL
        st(SPR_BRS1, 0, -1, A::None, S_NULL), // 958 S_BRAINSTEM
        st(SPR_TLMP, B | 0, 4, A::None, S_TECHLAMP2), // 959 S_TECHLAMP
        st(SPR_TLMP, B | 1, 4, A::None, S_TECHLAMP3), // 960 S_TECHLAMP2
        st(SPR_TLMP, B | 2, 4, A::None, S_TECHLAMP4), // 961 S_TECHLAMP3
        st(SPR_TLMP, B | 3, 4, A::None, S_TECHLAMP), // 962 S_TECHLAMP4
        st(SPR_TLP2, B | 0, 4, A::None, S_TECH2LAMP2), // 963 S_TECH2LAMP
        st(SPR_TLP2, B | 1, 4, A::None, S_TECH2LAMP3), // 964 S_TECH2LAMP2
        st(SPR_TLP2, B | 2, 4, A::None, S_TECH2LAMP4), // 965 S_TECH2LAMP3
        st(SPR_TLP2, B | 3, 4, A::None, S_TECH2LAMP), // 966 S_TECH2LAMP4
    ]
}

const fn mi(
    doomednum: i32, spawnstate: u16, spawnhealth: i32, seestate: u16, seesound: u16,
    reactiontime: i32, attacksound: u16, painstate: u16, painchance: i32, painsound: u16,
    meleestate: u16, missilestate: u16, deathstate: u16, xdeathstate: u16, deathsound: u16,
    speed: i32, radius: i32, height: i32, mass: i32, damage: i32, activesound: u16, flags: u32,
    raisestate: u16,
) -> MobjInfo {
    MobjInfo {
        doomednum, spawnstate, spawnhealth, seestate, seesound, reactiontime, attacksound,
        painstate, painchance, painsound, meleestate, missilestate, deathstate, xdeathstate,
        deathsound, speed, radius, height, mass, damage, activesound, flags, raisestate,
    }
}

/// The thing type table (`mobjinfo[NUMMOBJTYPES]` in info.c). Argument order matches info.c:
/// doomednum, spawnstate, spawnhealth, seestate, seesound, reactiontime, attacksound, painstate,
/// painchance, painsound, meleestate, missilestate, deathstate, xdeathstate, deathsound, speed,
/// radius, height, mass, damage, activesound, flags, raisestate.
pub fn mobjinfo() -> Vec<MobjInfo> {
    vec![
        // MT_PLAYER
        mi(-1, S_PLAY, 100, S_PLAY_RUN1, SFX_NONE, 0, SFX_NONE, S_PLAY_PAIN, 255, SFX_PLPAIN, S_NULL, S_PLAY_ATK1, S_PLAY_DIE1, S_PLAY_XDIE1, SFX_PLDETH, 0, 16 * F, 56 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SHOOTABLE | MF_DROPOFF | MF_PICKUP | MF_NOTDMATCH, S_NULL),
        // MT_POSSESSED
        mi(3004, S_POSS_STND, 20, S_POSS_RUN1, SFX_POSIT1, 8, SFX_PISTOL, S_POSS_PAIN, 200, SFX_POPAIN, S_NULL, S_POSS_ATK1, S_POSS_DIE1, S_POSS_XDIE1, SFX_PODTH1, 8, 20 * F, 56 * F, 100, 0, SFX_POSACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_POSS_RAISE1),
        // MT_SHOTGUY
        mi(9, S_SPOS_STND, 30, S_SPOS_RUN1, SFX_POSIT2, 8, SFX_NONE, S_SPOS_PAIN, 170, SFX_POPAIN, S_NULL, S_SPOS_ATK1, S_SPOS_DIE1, S_SPOS_XDIE1, SFX_PODTH2, 8, 20 * F, 56 * F, 100, 0, SFX_POSACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_SPOS_RAISE1),
        // MT_VILE
        mi(64, S_VILE_STND, 700, S_VILE_RUN1, SFX_VILSIT, 8, SFX_NONE, S_VILE_PAIN, 10, SFX_VIPAIN, S_NULL, S_VILE_ATK1, S_VILE_DIE1, S_NULL, SFX_VILDTH, 15, 20 * F, 56 * F, 500, 0, SFX_VILACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_NULL),
        // MT_FIRE
        mi(-1, S_FIRE1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_UNDEAD
        mi(66, S_SKEL_STND, 300, S_SKEL_RUN1, SFX_SKESIT, 8, SFX_NONE, S_SKEL_PAIN, 100, SFX_POPAIN, S_SKEL_FIST1, S_SKEL_MISS1, S_SKEL_DIE1, S_NULL, SFX_SKEDTH, 10, 20 * F, 56 * F, 500, 0, SFX_SKEACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_SKEL_RAISE1),
        // MT_TRACER
        mi(-1, S_TRACER, 1000, S_NULL, SFX_SKEATK, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_TRACEEXP1, S_NULL, SFX_BAREXP, 10 * F, 11 * F, 8 * F, 100, 10, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_SMOKE
        mi(-1, S_SMOKE1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_FATSO
        mi(67, S_FATT_STND, 600, S_FATT_RUN1, SFX_MANSIT, 8, SFX_NONE, S_FATT_PAIN, 80, SFX_MNPAIN, S_NULL, S_FATT_ATK1, S_FATT_DIE1, S_NULL, SFX_MANDTH, 8, 48 * F, 64 * F, 1000, 0, SFX_POSACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_FATT_RAISE1),
        // MT_FATSHOT
        mi(-1, S_FATSHOT1, 1000, S_NULL, SFX_FIRSHT, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_FATSHOTX1, S_NULL, SFX_FIRXPL, 20 * F, 6 * F, 8 * F, 100, 8, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_CHAINGUY
        mi(65, S_CPOS_STND, 70, S_CPOS_RUN1, SFX_POSIT2, 8, SFX_NONE, S_CPOS_PAIN, 170, SFX_POPAIN, S_NULL, S_CPOS_ATK1, S_CPOS_DIE1, S_CPOS_XDIE1, SFX_PODTH2, 8, 20 * F, 56 * F, 100, 0, SFX_POSACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_CPOS_RAISE1),
        // MT_TROOP
        mi(3001, S_TROO_STND, 60, S_TROO_RUN1, SFX_BGSIT1, 8, SFX_NONE, S_TROO_PAIN, 200, SFX_POPAIN, S_TROO_ATK1, S_TROO_ATK1, S_TROO_DIE1, S_TROO_XDIE1, SFX_BGDTH1, 8, 20 * F, 56 * F, 100, 0, SFX_BGACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_TROO_RAISE1),
        // MT_SERGEANT
        mi(3002, S_SARG_STND, 150, S_SARG_RUN1, SFX_SGTSIT, 8, SFX_SGTATK, S_SARG_PAIN, 180, SFX_DMPAIN, S_SARG_ATK1, S_NULL, S_SARG_DIE1, S_NULL, SFX_SGTDTH, 10, 30 * F, 56 * F, 400, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_SARG_RAISE1),
        // MT_SHADOWS
        mi(58, S_SARG_STND, 150, S_SARG_RUN1, SFX_SGTSIT, 8, SFX_SGTATK, S_SARG_PAIN, 180, SFX_DMPAIN, S_SARG_ATK1, S_NULL, S_SARG_DIE1, S_NULL, SFX_SGTDTH, 10, 30 * F, 56 * F, 400, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_SHADOW | MF_COUNTKILL, S_SARG_RAISE1),
        // MT_HEAD
        mi(3005, S_HEAD_STND, 400, S_HEAD_RUN1, SFX_CACSIT, 8, SFX_NONE, S_HEAD_PAIN, 128, SFX_DMPAIN, S_NULL, S_HEAD_ATK1, S_HEAD_DIE1, S_NULL, SFX_CACDTH, 8, 31 * F, 56 * F, 400, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL, S_HEAD_RAISE1),
        // MT_BRUISER
        mi(3003, S_BOSS_STND, 1000, S_BOSS_RUN1, SFX_BRSSIT, 8, SFX_NONE, S_BOSS_PAIN, 50, SFX_DMPAIN, S_BOSS_ATK1, S_BOSS_ATK1, S_BOSS_DIE1, S_NULL, SFX_BRSDTH, 8, 24 * F, 64 * F, 1000, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_BOSS_RAISE1),
        // MT_BRUISERSHOT
        mi(-1, S_BRBALL1, 1000, S_NULL, SFX_FIRSHT, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_BRBALLX1, S_NULL, SFX_FIRXPL, 15 * F, 6 * F, 8 * F, 100, 8, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_KNIGHT
        mi(69, S_BOS2_STND, 500, S_BOS2_RUN1, SFX_KNTSIT, 8, SFX_NONE, S_BOS2_PAIN, 50, SFX_DMPAIN, S_BOS2_ATK1, S_BOS2_ATK1, S_BOS2_DIE1, S_NULL, SFX_KNTDTH, 8, 24 * F, 64 * F, 1000, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_BOS2_RAISE1),
        // MT_SKULL
        mi(3006, S_SKULL_STND, 100, S_SKULL_RUN1, SFX_NONE, 8, SFX_SKLATK, S_SKULL_PAIN, 256, SFX_DMPAIN, S_NULL, S_SKULL_ATK1, S_SKULL_DIE1, S_NULL, SFX_FIRXPL, 8, 16 * F, 56 * F, 50, 3, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY, S_NULL),
        // MT_SPIDER
        mi(7, S_SPID_STND, 3000, S_SPID_RUN1, SFX_SPISIT, 8, SFX_SHOTGN, S_SPID_PAIN, 40, SFX_DMPAIN, S_NULL, S_SPID_ATK1, S_SPID_DIE1, S_NULL, SFX_SPIDTH, 12, 128 * F, 100 * F, 1000, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_NULL),
        // MT_BABY
        mi(68, S_BSPI_STND, 500, S_BSPI_SIGHT, SFX_BSPSIT, 8, SFX_NONE, S_BSPI_PAIN, 128, SFX_DMPAIN, S_NULL, S_BSPI_ATK1, S_BSPI_DIE1, S_NULL, SFX_BSPDTH, 12, 64 * F, 64 * F, 600, 0, SFX_BSPACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_BSPI_RAISE1),
        // MT_CYBORG
        mi(16, S_CYBER_STND, 4000, S_CYBER_RUN1, SFX_CYBSIT, 8, SFX_NONE, S_CYBER_PAIN, 20, SFX_DMPAIN, S_NULL, S_CYBER_ATK1, S_CYBER_DIE1, S_NULL, SFX_CYBDTH, 16, 40 * F, 110 * F, 1000, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_NULL),
        // MT_PAIN
        mi(71, S_PAIN_STND, 400, S_PAIN_RUN1, SFX_PESIT, 8, SFX_NONE, S_PAIN_PAIN, 128, SFX_PEPAIN, S_NULL, S_PAIN_ATK1, S_PAIN_DIE1, S_NULL, SFX_PEDTH, 8, 31 * F, 56 * F, 400, 0, SFX_DMACT, MF_SOLID | MF_SHOOTABLE | MF_FLOAT | MF_NOGRAVITY | MF_COUNTKILL, S_PAIN_RAISE1),
        // MT_WOLFSS
        mi(84, S_SSWV_STND, 50, S_SSWV_RUN1, SFX_SSSIT, 8, SFX_NONE, S_SSWV_PAIN, 170, SFX_POPAIN, S_NULL, S_SSWV_ATK1, S_SSWV_DIE1, S_SSWV_XDIE1, SFX_SSDTH, 8, 20 * F, 56 * F, 100, 0, SFX_POSACT, MF_SOLID | MF_SHOOTABLE | MF_COUNTKILL, S_SSWV_RAISE1),
        // MT_KEEN
        mi(72, S_KEENSTND, 100, S_NULL, SFX_NONE, 8, SFX_NONE, S_KEENPAIN, 256, SFX_KEENPN, S_NULL, S_NULL, S_COMMKEEN, S_NULL, SFX_KEENDT, 0, 16 * F, 72 * F, 10000000, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY | MF_SHOOTABLE | MF_COUNTKILL, S_NULL),
        // MT_BOSSBRAIN
        mi(88, S_BRAIN, 250, S_NULL, SFX_NONE, 8, SFX_NONE, S_BRAIN_PAIN, 255, SFX_BOSPN, S_NULL, S_NULL, S_BRAIN_DIE1, S_NULL, SFX_BOSDTH, 0, 16 * F, 16 * F, 10000000, 0, SFX_NONE, MF_SOLID | MF_SHOOTABLE, S_NULL),
        // MT_BOSSSPIT
        mi(89, S_BRAINEYE, 1000, S_BRAINEYESEE, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 32 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOSECTOR, S_NULL),
        // MT_BOSSTARGET
        mi(87, S_NULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 32 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOSECTOR, S_NULL),
        // MT_SPAWNSHOT
        mi(-1, S_SPAWN1, 1000, S_NULL, SFX_BOSPIT, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_FIRXPL, 10 * F, 6 * F, 32 * F, 100, 3, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY | MF_NOCLIP, S_NULL),
        // MT_SPAWNFIRE
        mi(-1, S_SPAWNFIRE1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_BARREL
        mi(2035, S_BAR1, 20, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_BEXP, S_NULL, SFX_BAREXP, 0, 10 * F, 42 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SHOOTABLE | MF_NOBLOOD, S_NULL),
        // MT_TROOPSHOT
        mi(-1, S_TBALL1, 1000, S_NULL, SFX_FIRSHT, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_TBALLX1, S_NULL, SFX_FIRXPL, 10 * F, 6 * F, 8 * F, 100, 3, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_HEADSHOT
        mi(-1, S_RBALL1, 1000, S_NULL, SFX_FIRSHT, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_RBALLX1, S_NULL, SFX_FIRXPL, 10 * F, 6 * F, 8 * F, 100, 5, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_ROCKET
        mi(-1, S_ROCKET, 1000, S_NULL, SFX_RLAUNC, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_EXPLODE1, S_NULL, SFX_BAREXP, 20 * F, 11 * F, 8 * F, 100, 20, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_PLASMA
        mi(-1, S_PLASBALL, 1000, S_NULL, SFX_PLASMA, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_PLASEXP, S_NULL, SFX_FIRXPL, 25 * F, 13 * F, 8 * F, 100, 5, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_BFG
        mi(-1, S_BFGSHOT, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_BFGLAND, S_NULL, SFX_RXPLOD, 25 * F, 13 * F, 8 * F, 100, 100, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_ARACHPLAZ
        mi(-1, S_ARACH_PLAZ, 1000, S_NULL, SFX_PLASMA, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_ARACH_PLEX, S_NULL, SFX_FIRXPL, 25 * F, 13 * F, 8 * F, 100, 5, SFX_NONE, MF_NOBLOCKMAP | MF_MISSILE | MF_DROPOFF | MF_NOGRAVITY, S_NULL),
        // MT_PUFF
        mi(-1, S_PUFF1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_BLOOD
        mi(-1, S_BLOOD1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP, S_NULL),
        // MT_TFOG
        mi(-1, S_TFOG, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_IFOG
        mi(-1, S_IFOG, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_TELEPORTMAN
        mi(14, S_NULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOSECTOR, S_NULL),
        // MT_EXTRABFG
        mi(-1, S_BFGEXP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP | MF_NOGRAVITY, S_NULL),
        // MT_MISC0
        mi(2018, S_ARM1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC1
        mi(2019, S_ARM2, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC2
        mi(2014, S_BON1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_MISC3
        mi(2015, S_BON2, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_MISC4
        mi(5, S_BKEY, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_NOTDMATCH, S_NULL),
        // MT_MISC5
        mi(13, S_RKEY, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_NOTDMATCH, S_NULL),
        // MT_MISC6
        mi(6, S_YKEY, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_NOTDMATCH, S_NULL),
        // MT_MISC7
        mi(39, S_YSKULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_NOTDMATCH, S_NULL),
        // MT_MISC8
        mi(38, S_RSKULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_NOTDMATCH, S_NULL),
        // MT_MISC9
        mi(40, S_BSKULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_NOTDMATCH, S_NULL),
        // MT_MISC10
        mi(2011, S_STIM, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC11
        mi(2012, S_MEDI, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC12
        mi(2013, S_SOUL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_INV
        mi(2022, S_PINV, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_MISC13
        mi(2023, S_PSTR, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_INS
        mi(2024, S_PINS, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_MISC14
        mi(2025, S_SUIT, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC15
        mi(2026, S_PMAP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_MISC16
        mi(2045, S_PVIS, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_MEGA
        mi(83, S_MEGA, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL | MF_COUNTITEM, S_NULL),
        // MT_CLIP
        mi(2007, S_CLIP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC17
        mi(2048, S_AMMO, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC18
        mi(2010, S_ROCK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC19
        mi(2046, S_BROK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC20
        mi(2047, S_CELL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC21
        mi(17, S_CELP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC22
        mi(2008, S_SHEL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC23
        mi(2049, S_SBOX, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC24
        mi(8, S_BPAK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC25
        mi(2006, S_BFUG, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_CHAINGUN
        mi(2002, S_MGUN, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC26
        mi(2005, S_CSAW, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC27
        mi(2003, S_LAUN, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC28
        mi(2004, S_PLAS, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_SHOTGUN
        mi(2001, S_SHOT, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_SUPERSHOTGUN
        mi(82, S_SHOT2, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_SPECIAL, S_NULL),
        // MT_MISC29
        mi(85, S_TECHLAMP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC30
        mi(86, S_TECH2LAMP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC31
        mi(2028, S_COLU, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC32
        mi(30, S_TALLGRNCOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC33
        mi(31, S_SHRTGRNCOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC34
        mi(32, S_TALLREDCOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC35
        mi(33, S_SHRTREDCOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC36
        mi(37, S_SKULLCOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC37
        mi(36, S_HEARTCOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC38
        mi(41, S_EVILEYE, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC39
        mi(42, S_FLOATSKULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC40
        mi(43, S_TORCHTREE, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC41
        mi(44, S_BLUETORCH, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC42
        mi(45, S_GREENTORCH, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC43
        mi(46, S_REDTORCH, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC44
        mi(55, S_BTORCHSHRT, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC45
        mi(56, S_GTORCHSHRT, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC46
        mi(57, S_RTORCHSHRT, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC47
        mi(47, S_STALAGTITE, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC48
        mi(48, S_TECHPILLAR, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC49
        mi(34, S_CANDLESTIK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC50
        mi(35, S_CANDELABRA, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC51
        mi(49, S_BLOODYTWITCH, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 68 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC52
        mi(50, S_MEAT2, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 84 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC53
        mi(51, S_MEAT3, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 84 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC54
        mi(52, S_MEAT4, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 68 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC55
        mi(53, S_MEAT5, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 52 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC56
        mi(59, S_MEAT2, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 84 * F, 100, 0, SFX_NONE, MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC57
        mi(60, S_MEAT4, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 68 * F, 100, 0, SFX_NONE, MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC58
        mi(61, S_MEAT3, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 52 * F, 100, 0, SFX_NONE, MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC59
        mi(62, S_MEAT5, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 52 * F, 100, 0, SFX_NONE, MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC60
        mi(63, S_BLOODYTWITCH, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 68 * F, 100, 0, SFX_NONE, MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC61
        mi(22, S_HEAD_DIE6, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC62
        mi(15, S_PLAY_DIE7, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC63
        mi(18, S_POSS_DIE5, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC64
        mi(21, S_SARG_DIE6, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC65
        mi(23, S_SKULL_DIE6, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC66
        mi(20, S_TROO_DIE5, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC67
        mi(19, S_SPOS_DIE5, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC68
        mi(10, S_PLAY_XDIE9, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC69
        mi(12, S_PLAY_XDIE9, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC70
        mi(28, S_HEADSONSTICK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC71
        mi(24, S_GIBS, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, 0, S_NULL),
        // MT_MISC72
        mi(27, S_HEADONASTICK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC73
        mi(29, S_HEADCANDLES, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC74
        mi(25, S_DEADSTICK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC75
        mi(26, S_LIVESTICK, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC76
        mi(54, S_BIGTREE, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 32 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC77
        mi(70, S_BBAR1, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 16 * F, 100, 0, SFX_NONE, MF_SOLID, S_NULL),
        // MT_MISC78
        mi(73, S_HANGNOGUTS, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 88 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC79
        mi(74, S_HANGBNOBRAIN, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 88 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC80
        mi(75, S_HANGTLOOKDN, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 64 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC81
        mi(76, S_HANGTSKULL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 64 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC82
        mi(77, S_HANGTLOOKUP, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 64 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC83
        mi(78, S_HANGTNOBRAIN, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 16 * F, 64 * F, 100, 0, SFX_NONE, MF_SOLID | MF_SPAWNCEILING | MF_NOGRAVITY, S_NULL),
        // MT_MISC84
        mi(79, S_COLONGIBS, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP, S_NULL),
        // MT_MISC85
        mi(80, S_SMALLPOOL, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP, S_NULL),
        // MT_MISC86
        mi(81, S_BRAINSTEM, 1000, S_NULL, SFX_NONE, 8, SFX_NONE, S_NULL, 0, SFX_NONE, S_NULL, S_NULL, S_NULL, S_NULL, SFX_NONE, 0, 20 * F, 16 * F, 100, 0, SFX_NONE, MF_NOBLOCKMAP, S_NULL),
    ]
}

/// The sound table (`S_sfx[]` in sounds.c); entry 0 is sfx_None.
pub fn sfx() -> Vec<SfxInfo> {
    const fn s(name: &'static str, priority: i32) -> SfxInfo {
        SfxInfo { name, priority, link: 0, pitch: -1, volume: -1 }
    }
    vec![
        s("none", 0),
        s("pistol", 64),
        s("shotgn", 64),
        s("sgcock", 64),
        s("dshtgn", 64),
        s("dbopn", 64),
        s("dbcls", 64),
        s("dbload", 64),
        s("plasma", 64),
        s("bfg", 64),
        s("sawup", 64),
        s("sawidl", 118),
        s("sawful", 64),
        s("sawhit", 64),
        s("rlaunc", 64),
        s("rxplod", 70),
        s("firsht", 70),
        s("firxpl", 70),
        s("pstart", 100),
        s("pstop", 100),
        s("doropn", 100),
        s("dorcls", 100),
        s("stnmov", 119),
        s("swtchn", 78),
        s("swtchx", 78),
        s("plpain", 96),
        s("dmpain", 96),
        s("popain", 96),
        s("vipain", 96),
        s("mnpain", 96),
        s("pepain", 96),
        s("slop", 78),
        s("itemup", 78),
        s("wpnup", 78),
        s("oof", 96),
        s("telept", 32),
        s("posit1", 98),
        s("posit2", 98),
        s("posit3", 98),
        s("bgsit1", 98),
        s("bgsit2", 98),
        s("sgtsit", 98),
        s("cacsit", 98),
        s("brssit", 94),
        s("cybsit", 92),
        s("spisit", 90),
        s("bspsit", 90),
        s("kntsit", 90),
        s("vilsit", 90),
        s("mansit", 90),
        s("pesit", 90),
        s("sklatk", 70),
        s("sgtatk", 70),
        s("skepch", 70),
        s("vilatk", 70),
        s("claw", 70),
        s("skeswg", 70),
        s("pldeth", 32),
        s("pdiehi", 32),
        s("podth1", 70),
        s("podth2", 70),
        s("podth3", 70),
        s("bgdth1", 70),
        s("bgdth2", 70),
        s("sgtdth", 70),
        s("cacdth", 70),
        s("skldth", 70),
        s("brsdth", 32),
        s("cybdth", 32),
        s("spidth", 32),
        s("bspdth", 32),
        s("vildth", 32),
        s("kntdth", 32),
        s("pedth", 32),
        s("skedth", 32),
        s("posact", 120),
        s("bgact", 120),
        s("dmact", 120),
        s("bspact", 100),
        s("bspwlk", 100),
        s("vilact", 100),
        s("noway", 78),
        s("barexp", 60),
        s("punch", 64),
        s("hoof", 70),
        s("metal", 70),
        SfxInfo { name: "chgun", priority: 64, link: SFX_PISTOL, pitch: 150, volume: 0 },
        s("tink", 60),
        s("bdopn", 100),
        s("bdcls", 100),
        s("itmbk", 100),
        s("flame", 32),
        s("flamst", 32),
        s("getpow", 60),
        s("bospit", 70),
        s("boscub", 70),
        s("bossit", 70),
        s("bospn", 70),
        s("bosdth", 70),
        s("manatk", 70),
        s("mandth", 70),
        s("sssit", 70),
        s("ssdth", 70),
        s("keenpn", 70),
        s("keendt", 70),
        s("skeact", 70),
        s("skesit", 70),
        s("skeatk", 70),
        s("radio", 60),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_sizes() {
        let st = states();
        assert_eq!(st.len(), NUMSTATES);
        assert_eq!(mobjinfo().len(), NUMMOBJTYPES);
        assert_eq!(sfx().len(), NUMSFX);
        assert_eq!(SPRNAMES.len(), NUMSPRITES);
        for s in &st {
            assert!((s.next as usize) < NUMSTATES);
            assert!((s.sprite as usize) < NUMSPRITES);
        }
        for m in mobjinfo() {
            for s in [m.spawnstate, m.seestate, m.painstate, m.meleestate, m.missilestate,
                      m.deathstate, m.xdeathstate, m.raisestate] {
                assert!((s as usize) < NUMSTATES);
            }
            for s in [m.seesound, m.attacksound, m.painsound, m.deathsound, m.activesound] {
                assert!((s as usize) < NUMSFX);
            }
        }
        assert_eq!(S_TECH2LAMP4 as usize, NUMSTATES - 1);
        assert_eq!(MT_MISC86, NUMMOBJTYPES - 1);
        assert_eq!(SFX_RADIO as usize, NUMSFX - 1);
    }
}
