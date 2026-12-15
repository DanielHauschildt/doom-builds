//! Record types for the generated tables in data.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None, BFGSpray, BFGsound, BabyMetal, BossDeath, BrainAwake, BrainDie, BrainExplode, BrainPain,
    BrainScream, BrainSpit, BruisAttack, BspiAttack, CPosAttack, CPosRefire, Chase, CheckReload,
    CloseShotgun2, CyberAttack, Explode, FaceTarget, Fall, FatAttack1, FatAttack2, FatAttack3, FatRaise,
    Fire, FireBFG, FireCGun, FireCrackle, FireMissile, FirePistol, FirePlasma, FireShotgun, FireShotgun2,
    GunFlash, HeadAttack, Hoof, KeenDie, Light0, Light1, Light2, LoadShotgun2, Look, Lower, Metal,
    OpenShotgun2, Pain, PainAttack, PainDie, PlayerScream, PosAttack, Punch, Raise, ReFire, SPosAttack,
    SargAttack, Saw, Scream, SkelFist, SkelMissile, SkelWhoosh, SkullAttack, SpawnFly, SpawnSound,
    SpidRefire, StartFire, Tracer, TroopAttack, VileAttack, VileChase, VileStart, VileTarget,
    WeaponReady, XScream,
}
#[derive(Clone, Copy, Debug)]
pub struct State { pub sprite: i32, pub frame: i32, pub tics: i32, pub action: Action, pub next: usize, pub misc1: i32, pub misc2: i32 }
#[derive(Clone, Copy, Debug)]
pub struct MobjInfo {
    pub doomednum: i32, pub spawnstate: usize, pub spawnhealth: i32, pub seestate: usize, pub seesound: usize,
    pub reactiontime: i32, pub attacksound: usize, pub painstate: usize, pub painchance: i32, pub painsound: usize,
    pub meleestate: usize, pub missilestate: usize, pub deathstate: usize, pub xdeathstate: usize,
    pub deathsound: usize, pub speed: i32, pub radius: i32, pub height: i32, pub mass: i32, pub damage: i32,
    pub activesound: usize, pub flags: i32, pub raisestate: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo { pub ammo: usize, pub upstate: usize, pub downstate: usize, pub readystate: usize, pub atkstate: usize, pub flashstate: usize }
#[derive(Clone, Copy, Debug)]
pub struct SfxInfo { pub name: &'static str, pub priority: i32, pub link: i32, pub link_pitch: i32, pub link_volume: i32 }
