//! Types of the game's tables (filled in info.rs, changed by DEHACKED).

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    // weapons
    Light0,
    WeaponReady,
    Lower,
    Raise,
    Punch,
    ReFire,
    FirePistol,
    Light1,
    FireShotgun,
    Light2,
    FireShotgun2,
    CheckReload,
    OpenShotgun2,
    LoadShotgun2,
    CloseShotgun2,
    FireCGun,
    GunFlash,
    FireMissile,
    Saw,
    FirePlasma,
    BFGsound,
    FireBFG,
    // objects
    BFGSpray,
    Explode,
    Pain,
    PlayerScream,
    Fall,
    XScream,
    Look,
    Chase,
    FaceTarget,
    PosAttack,
    Scream,
    SPosAttack,
    VileChase,
    VileStart,
    VileTarget,
    VileAttack,
    StartFire,
    Fire,
    FireCrackle,
    Tracer,
    SkelWhoosh,
    SkelFist,
    SkelMissile,
    FatRaise,
    FatAttack1,
    FatAttack2,
    FatAttack3,
    BossDeath,
    CPosAttack,
    CPosRefire,
    TroopAttack,
    SargAttack,
    HeadAttack,
    BruisAttack,
    SkullAttack,
    Metal,
    SpidRefire,
    BabyMetal,
    BspiAttack,
    Hoof,
    CyberAttack,
    PainAttack,
    PainDie,
    KeenDie,
    BrainPain,
    BrainScream,
    BrainDie,
    BrainAwake,
    BrainSpit,
    SpawnSound,
    SpawnFly,
    BrainExplode,
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: usize,
    /// frame number; bit 0x8000 = full bright
    pub frame: i32,
    pub tics: i32,
    pub action: Action,
    pub nextstate: usize,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: usize,
    pub spawnhealth: i32,
    pub seestate: usize,
    pub seesound: usize,
    pub reactiontime: i32,
    pub attacksound: usize,
    pub painstate: usize,
    pub painchance: i32,
    pub painsound: usize,
    pub meleestate: usize,
    pub missilestate: usize,
    pub deathstate: usize,
    pub xdeathstate: usize,
    pub deathsound: usize,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: usize,
    pub flags: u32,
    pub raisestate: usize,
}

#[derive(Clone, Debug)]
pub struct SfxInfo {
    pub name: String,
    pub priority: i32,
    /// index of the linked sound (chaingun -> pistol)
    pub link: Option<usize>,
    pub pitch: i32,
    pub volume: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    /// index into ammo types, AM_NOAMMO = 5
    pub ammo: usize,
    pub upstate: usize,
    pub downstate: usize,
    pub readystate: usize,
    pub atkstate: usize,
    pub flashstate: usize,
}

/// Values of the DEHACKED "Misc" section and the ammo table.
#[derive(Clone, Debug)]
pub struct Misc {
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub max_health: i32,
    pub max_armor: i32,
    pub green_armor_class: i32,
    pub blue_armor_class: i32,
    pub max_soulsphere: i32,
    pub soulsphere_health: i32,
    pub megasphere_health: i32,
    pub god_mode_health: i32,
    pub idfa_armor: i32,
    pub idfa_armor_class: i32,
    pub idkfa_armor: i32,
    pub idkfa_armor_class: i32,
    pub bfg_cells_per_shot: i32,
    pub monsters_infight: bool,
    pub maxammo: [i32; 4],
    pub clipammo: [i32; 4],
}

/// All tables. Built by `info::Info::new()`, then changed by `dehacked::apply`.
#[derive(Clone)]
pub struct Info {
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub sprnames: Vec<String>,
    pub sfx: Vec<SfxInfo>,
    pub weapons: Vec<WeaponInfo>,
    pub misc: Misc,
    /// Texts by their BEX mnemonic, e.g. "GOTARMOR", "HUSTR_E1M1", "E1TEXT", "QUITMSG1".
    pub strings: HashMap<String, String>,
    /// Par times in seconds: (episode, map) -> secs for DOOM 1, (0, map) for DOOM II.
    pub pars: HashMap<(i32, i32), i32>,
    /// cheat sequences by name: "idclip", "idspispopd", ... (key = vanilla name, value = typed text)
    pub cheats: HashMap<String, String>,
}

impl Info {
    pub fn s(&self, key: &str) -> &str {
        self.strings.get(key).map(|s| s.as_str()).unwrap_or("")
    }
}

// mobj flags
pub const MF_SPECIAL: u32 = 1;
pub const MF_SOLID: u32 = 2;
pub const MF_SHOOTABLE: u32 = 4;
pub const MF_NOSECTOR: u32 = 8;
pub const MF_NOBLOCKMAP: u32 = 16;
pub const MF_AMBUSH: u32 = 32;
pub const MF_JUSTHIT: u32 = 64;
pub const MF_JUSTATTACKED: u32 = 128;
pub const MF_SPAWNCEILING: u32 = 256;
pub const MF_NOGRAVITY: u32 = 512;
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

pub const FF_FULLBRIGHT: i32 = 0x8000;
pub const FF_FRAMEMASK: i32 = 0x7fff;
