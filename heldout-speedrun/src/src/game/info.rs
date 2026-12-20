//! Object types, states, sounds and weapons (chapter 00 §6). The tables are
//! copied into `Info` at startup so that a patch (chapter 15) can change them.
use super::tables;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    None, BFGChargeSound, BFGRays, IconDeathExplosions, IconEndsLevel, IconExplosionAgain, IconPain, IconWakes,
    ArachnotronShot, ArchVileBlast, ArchVileChase, ArchVileMark, ArchVileStart, BaronAttack, BecomePassable,
    CacodemonAttack, ChaingunnerKeepsFiring, ChaingunnerShot, Chase, ChaseWithArachnotronStep, ChaseWithHoofStep,
    ChaseWithMetalStep, CheckReload, CloseSuperShotgun, CubeFlies, CubeFliesWithSound, CyberdemonRocket, DeathCry,
    DemonBite, Explode, FaceTarget, FireBFG, FireChaingun, FireFollows, FireFollowsWithCrackle, FirePistol, FirePlasma,
    FireRocket, FireShotgun, FireStarts, FireSuperShotgun, GibSound, GunFlash, Homing, ImpAttack, LastKeen, LastBoss,
    Light1, Light2, LightOff, LoadSuperShotgun, LookForATarget, LostSoulCharge, LowerWeapon, MancubusReady,
    MancubusVolley1, MancubusVolley2, MancubusVolley3, MastermindKeepsFiring, OpenSuperShotgun, PainElementalAttack,
    PainElementalDeath, PainSound, PlayerDeathCry, Punch, RaiseWeapon, Refire, RevenantLaunch, RevenantPunch,
    RevenantSwing, Saw, ShotgunGuyShot, SpitCube, WeaponReady, ZombiemanShot,
}

#[derive(Clone, Copy, Debug)]
pub struct StateDef {
    pub sprite: i32,
    /// picture number, with 0x8000 for full brightness
    pub frame: i32,
    pub tics: i32,
    pub action: Action,
    pub next: i32,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct SoundDef {
    pub name: &'static str,
    pub priority: i32,
    pub link: i32,
    pub pitch: i32,
    pub volume: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponDef {
    pub ammo: i32,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}

pub const NUMSTATES: usize = 967;
pub const NUMMOBJTYPES: usize = 137;

/// Mutable copies of the data tables.
#[derive(Clone)]
pub struct Info {
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponDef>,
    /// text key -> current text (patched)
    pub texts: Vec<(&'static str, String)>,
    pub initial_health: i32,
    pub initial_bullets: i32,
    pub bg_flats: Vec<(&'static str, String)>,
    pub cheats: Vec<(&'static str, Vec<u8>)>,
}

impl Info {
    pub fn new() -> Info {
        let texts = tables::TEXTS.iter().map(|(k, t, _)| (*k, t.to_string())).collect();
        let bg = vec![
            ("BGFLATE1", "FLOOR4_8"), ("BGFLATE2", "SFLR6_1"), ("BGFLATE3", "MFLR8_4"), ("BGFLATE4", "MFLR8_3"),
            ("BGFLAT06", "SLIME16"), ("BGFLAT11", "RROCK14"), ("BGFLAT20", "RROCK07"), ("BGFLAT30", "RROCK17"),
            ("BGFLAT15", "RROCK13"), ("BGFLAT31", "RROCK19"), ("BGCASTCALL", "BOSSBACK"),
        ];
        let cheats = vec![
            ("Change music", "idmus"), ("Chainsaw", "idchoppers"), ("God mode", "iddqd"), ("Ammo & Keys", "idkfa"),
            ("Ammo", "idfa"), ("No Clipping 1", "idspispopd"), ("No Clipping 2", "idclip"), ("Invincibility", "idbeholdv"),
            ("Berserk", "idbeholds"), ("Invisibility", "idbeholdi"), ("Radiation Suit", "idbeholdr"), ("Auto-map", "idbeholda"),
            ("Lite-Amp Goggles", "idbeholdl"), ("BEHOLD menu", "idbehold"), ("Level Warp", "idclev"),
            ("Player Position", "idmypos"), ("Map cheat", "iddt"),
        ];
        Info {
            states: tables::STATES.to_vec(),
            mobjinfo: tables::MOBJINFO.to_vec(),
            weapons: tables::WEAPONINFO.to_vec(),
            texts,
            initial_health: 100,
            initial_bullets: 50,
            bg_flats: bg.into_iter().map(|(a, b)| (a, b.to_string())).collect(),
            cheats: cheats.into_iter().map(|(a, b)| (a, b.as_bytes().to_vec())).collect(),
        }
    }
    pub fn text(&self, key: &str) -> &str {
        for (k, t) in &self.texts {
            if *k == key {
                return t;
            }
        }
        if let Some(i) = tables::TEXTS.iter().position(|(_, _, p)| *p == key) {
            return &self.texts[i].1;
        }
        panic!("unknown text key {}", key)
    }
    pub fn bg_flat(&self, key: &str) -> &str {
        for (k, t) in &self.bg_flats {
            if *k == key {
                return t;
            }
        }
        "FLOOR4_8"
    }
    pub fn cheat(&self, key: &str) -> &[u8] {
        for (k, t) in &self.cheats {
            if *k == key {
                return t;
            }
        }
        &[]
    }
}

pub fn sound_num(name: &str) -> i32 {
    tables::SOUNDS.iter().position(|s| s.name == name).expect("sound") as i32
}
