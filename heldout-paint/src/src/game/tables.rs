// Made by tools/gen_tables.py from the data files of the spec. Values derived from id Software's GPL release, GPLv2.
#![allow(clippy::all)]
#[rustfmt::skip]
mod t {
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Act { None, LightOff, WeaponReady, LowerWeapon, RaiseWeapon, Punch, Refire, FirePistol, Light1, FireShotgun, Light2, FireSuperShotgun, CheckReload, OpenSuperShotgun, LoadSuperShotgun, CloseSuperShotgun, FireChaingun, GunFlash, FireRocket, Saw, FirePlasma, BfgChargeSound, FireBfg, BfgRays, Explode, PainSound, PlayerDeathCry, BecomePassable, GibSound, LookForATarget, Chase, FaceTarget, ZombiemanShot, DeathCry, ShotgunGuyShot, ArchVileChase, ArchVileStart, ArchVileMark, ArchVileBlast, FireStarts, FireFollows, FireFollowsWithCrackle, Homing, RevenantSwing, RevenantPunch, RevenantLaunch, MancubusReady, MancubusVolley1, MancubusVolley2, MancubusVolley3, LastBoss, ChaingunnerShot, ChaingunnerKeepsFiring, ImpAttack, DemonBite, CacodemonAttack, BaronAttack, LostSoulCharge, ChaseWithMetalStep, MastermindKeepsFiring, ChaseWithArachnotronStep, ArachnotronShot, ChaseWithHoofStep, CyberdemonRocket, PainElementalAttack, PainElementalDeath, LastKeen, IconPain, IconDeathExplosions, IconEndsLevel, IconWakes, SpitCube, CubeFliesWithSound, CubeFlies, IconExplosionAgain }
#[derive(Clone,Copy,Debug)]
pub struct State { pub sprite: u16, pub frame: i32, pub tics: i32, pub act: Act, pub next: u16, pub misc1: i32, pub misc2: i32 }
pub static STATES: [State; 967] = [
 State{sprite:0,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:1,frame:4,tics:0,act:Act::LightOff,next:0,misc1:0,misc2:0},
 State{sprite:2,frame:0,tics:1,act:Act::WeaponReady,next:2,misc1:0,misc2:0},
 State{sprite:2,frame:0,tics:1,act:Act::LowerWeapon,next:3,misc1:0,misc2:0},
 State{sprite:2,frame:0,tics:1,act:Act::RaiseWeapon,next:4,misc1:0,misc2:0},
 State{sprite:2,frame:1,tics:4,act:Act::None,next:6,misc1:0,misc2:0},
 State{sprite:2,frame:2,tics:4,act:Act::Punch,next:7,misc1:0,misc2:0},
 State{sprite:2,frame:3,tics:5,act:Act::None,next:8,misc1:0,misc2:0},
 State{sprite:2,frame:2,tics:4,act:Act::None,next:9,misc1:0,misc2:0},
 State{sprite:2,frame:1,tics:5,act:Act::Refire,next:2,misc1:0,misc2:0},
 State{sprite:3,frame:0,tics:1,act:Act::WeaponReady,next:10,misc1:0,misc2:0},
 State{sprite:3,frame:0,tics:1,act:Act::LowerWeapon,next:11,misc1:0,misc2:0},
 State{sprite:3,frame:0,tics:1,act:Act::RaiseWeapon,next:12,misc1:0,misc2:0},
 State{sprite:3,frame:0,tics:4,act:Act::None,next:14,misc1:0,misc2:0},
 State{sprite:3,frame:1,tics:6,act:Act::FirePistol,next:15,misc1:0,misc2:0},
 State{sprite:3,frame:2,tics:4,act:Act::None,next:16,misc1:0,misc2:0},
 State{sprite:3,frame:1,tics:5,act:Act::Refire,next:10,misc1:0,misc2:0},
 State{sprite:4,frame:32768,tics:7,act:Act::Light1,next:1,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:1,act:Act::WeaponReady,next:18,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:1,act:Act::LowerWeapon,next:19,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:1,act:Act::RaiseWeapon,next:20,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:3,act:Act::None,next:22,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:7,act:Act::FireShotgun,next:23,misc1:0,misc2:0},
 State{sprite:1,frame:1,tics:5,act:Act::None,next:24,misc1:0,misc2:0},
 State{sprite:1,frame:2,tics:5,act:Act::None,next:25,misc1:0,misc2:0},
 State{sprite:1,frame:3,tics:4,act:Act::None,next:26,misc1:0,misc2:0},
 State{sprite:1,frame:2,tics:5,act:Act::None,next:27,misc1:0,misc2:0},
 State{sprite:1,frame:1,tics:5,act:Act::None,next:28,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:3,act:Act::None,next:29,misc1:0,misc2:0},
 State{sprite:1,frame:0,tics:7,act:Act::Refire,next:18,misc1:0,misc2:0},
 State{sprite:5,frame:32768,tics:4,act:Act::Light1,next:31,misc1:0,misc2:0},
 State{sprite:5,frame:32769,tics:3,act:Act::Light2,next:1,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:1,act:Act::WeaponReady,next:32,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:1,act:Act::LowerWeapon,next:33,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:1,act:Act::RaiseWeapon,next:34,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:3,act:Act::None,next:36,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:7,act:Act::FireSuperShotgun,next:37,misc1:0,misc2:0},
 State{sprite:6,frame:1,tics:7,act:Act::None,next:38,misc1:0,misc2:0},
 State{sprite:6,frame:2,tics:7,act:Act::CheckReload,next:39,misc1:0,misc2:0},
 State{sprite:6,frame:3,tics:7,act:Act::OpenSuperShotgun,next:40,misc1:0,misc2:0},
 State{sprite:6,frame:4,tics:7,act:Act::None,next:41,misc1:0,misc2:0},
 State{sprite:6,frame:5,tics:7,act:Act::LoadSuperShotgun,next:42,misc1:0,misc2:0},
 State{sprite:6,frame:6,tics:6,act:Act::None,next:43,misc1:0,misc2:0},
 State{sprite:6,frame:7,tics:6,act:Act::CloseSuperShotgun,next:44,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:5,act:Act::Refire,next:32,misc1:0,misc2:0},
 State{sprite:6,frame:1,tics:7,act:Act::None,next:46,misc1:0,misc2:0},
 State{sprite:6,frame:0,tics:3,act:Act::None,next:33,misc1:0,misc2:0},
 State{sprite:6,frame:32776,tics:5,act:Act::Light1,next:48,misc1:0,misc2:0},
 State{sprite:6,frame:32777,tics:4,act:Act::Light2,next:1,misc1:0,misc2:0},
 State{sprite:7,frame:0,tics:1,act:Act::WeaponReady,next:49,misc1:0,misc2:0},
 State{sprite:7,frame:0,tics:1,act:Act::LowerWeapon,next:50,misc1:0,misc2:0},
 State{sprite:7,frame:0,tics:1,act:Act::RaiseWeapon,next:51,misc1:0,misc2:0},
 State{sprite:7,frame:0,tics:4,act:Act::FireChaingun,next:53,misc1:0,misc2:0},
 State{sprite:7,frame:1,tics:4,act:Act::FireChaingun,next:54,misc1:0,misc2:0},
 State{sprite:7,frame:1,tics:0,act:Act::Refire,next:49,misc1:0,misc2:0},
 State{sprite:8,frame:32768,tics:5,act:Act::Light1,next:1,misc1:0,misc2:0},
 State{sprite:8,frame:32769,tics:5,act:Act::Light2,next:1,misc1:0,misc2:0},
 State{sprite:9,frame:0,tics:1,act:Act::WeaponReady,next:57,misc1:0,misc2:0},
 State{sprite:9,frame:0,tics:1,act:Act::LowerWeapon,next:58,misc1:0,misc2:0},
 State{sprite:9,frame:0,tics:1,act:Act::RaiseWeapon,next:59,misc1:0,misc2:0},
 State{sprite:9,frame:1,tics:8,act:Act::GunFlash,next:61,misc1:0,misc2:0},
 State{sprite:9,frame:1,tics:12,act:Act::FireRocket,next:62,misc1:0,misc2:0},
 State{sprite:9,frame:1,tics:0,act:Act::Refire,next:57,misc1:0,misc2:0},
 State{sprite:10,frame:32768,tics:3,act:Act::Light1,next:64,misc1:0,misc2:0},
 State{sprite:10,frame:32769,tics:4,act:Act::None,next:65,misc1:0,misc2:0},
 State{sprite:10,frame:32770,tics:4,act:Act::Light2,next:66,misc1:0,misc2:0},
 State{sprite:10,frame:32771,tics:4,act:Act::Light2,next:1,misc1:0,misc2:0},
 State{sprite:11,frame:2,tics:4,act:Act::WeaponReady,next:68,misc1:0,misc2:0},
 State{sprite:11,frame:3,tics:4,act:Act::WeaponReady,next:67,misc1:0,misc2:0},
 State{sprite:11,frame:2,tics:1,act:Act::LowerWeapon,next:69,misc1:0,misc2:0},
 State{sprite:11,frame:2,tics:1,act:Act::RaiseWeapon,next:70,misc1:0,misc2:0},
 State{sprite:11,frame:0,tics:4,act:Act::Saw,next:72,misc1:0,misc2:0},
 State{sprite:11,frame:1,tics:4,act:Act::Saw,next:73,misc1:0,misc2:0},
 State{sprite:11,frame:1,tics:0,act:Act::Refire,next:67,misc1:0,misc2:0},
 State{sprite:12,frame:0,tics:1,act:Act::WeaponReady,next:74,misc1:0,misc2:0},
 State{sprite:12,frame:0,tics:1,act:Act::LowerWeapon,next:75,misc1:0,misc2:0},
 State{sprite:12,frame:0,tics:1,act:Act::RaiseWeapon,next:76,misc1:0,misc2:0},
 State{sprite:12,frame:0,tics:3,act:Act::FirePlasma,next:78,misc1:0,misc2:0},
 State{sprite:12,frame:1,tics:20,act:Act::Refire,next:74,misc1:0,misc2:0},
 State{sprite:13,frame:32768,tics:4,act:Act::Light1,next:1,misc1:0,misc2:0},
 State{sprite:13,frame:32769,tics:4,act:Act::Light1,next:1,misc1:0,misc2:0},
 State{sprite:14,frame:0,tics:1,act:Act::WeaponReady,next:81,misc1:0,misc2:0},
 State{sprite:14,frame:0,tics:1,act:Act::LowerWeapon,next:82,misc1:0,misc2:0},
 State{sprite:14,frame:0,tics:1,act:Act::RaiseWeapon,next:83,misc1:0,misc2:0},
 State{sprite:14,frame:0,tics:20,act:Act::BfgChargeSound,next:85,misc1:0,misc2:0},
 State{sprite:14,frame:1,tics:10,act:Act::GunFlash,next:86,misc1:0,misc2:0},
 State{sprite:14,frame:1,tics:10,act:Act::FireBfg,next:87,misc1:0,misc2:0},
 State{sprite:14,frame:1,tics:20,act:Act::Refire,next:81,misc1:0,misc2:0},
 State{sprite:15,frame:32768,tics:11,act:Act::Light1,next:89,misc1:0,misc2:0},
 State{sprite:15,frame:32769,tics:6,act:Act::Light2,next:1,misc1:0,misc2:0},
 State{sprite:16,frame:2,tics:8,act:Act::None,next:91,misc1:0,misc2:0},
 State{sprite:16,frame:1,tics:8,act:Act::None,next:92,misc1:0,misc2:0},
 State{sprite:16,frame:0,tics:8,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:17,frame:32768,tics:4,act:Act::None,next:94,misc1:0,misc2:0},
 State{sprite:17,frame:1,tics:4,act:Act::None,next:95,misc1:0,misc2:0},
 State{sprite:17,frame:2,tics:4,act:Act::None,next:96,misc1:0,misc2:0},
 State{sprite:17,frame:3,tics:4,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:18,frame:32768,tics:4,act:Act::None,next:98,misc1:0,misc2:0},
 State{sprite:18,frame:32769,tics:4,act:Act::None,next:97,misc1:0,misc2:0},
 State{sprite:18,frame:32770,tics:6,act:Act::None,next:100,misc1:0,misc2:0},
 State{sprite:18,frame:32771,tics:6,act:Act::None,next:101,misc1:0,misc2:0},
 State{sprite:18,frame:32772,tics:6,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:19,frame:32768,tics:4,act:Act::None,next:103,misc1:0,misc2:0},
 State{sprite:19,frame:32769,tics:4,act:Act::None,next:102,misc1:0,misc2:0},
 State{sprite:19,frame:32770,tics:6,act:Act::None,next:105,misc1:0,misc2:0},
 State{sprite:19,frame:32771,tics:6,act:Act::None,next:106,misc1:0,misc2:0},
 State{sprite:19,frame:32772,tics:6,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:20,frame:32768,tics:6,act:Act::None,next:108,misc1:0,misc2:0},
 State{sprite:20,frame:32769,tics:6,act:Act::None,next:107,misc1:0,misc2:0},
 State{sprite:21,frame:32768,tics:4,act:Act::None,next:110,misc1:0,misc2:0},
 State{sprite:21,frame:32769,tics:4,act:Act::None,next:111,misc1:0,misc2:0},
 State{sprite:21,frame:32770,tics:4,act:Act::None,next:112,misc1:0,misc2:0},
 State{sprite:21,frame:32771,tics:4,act:Act::None,next:113,misc1:0,misc2:0},
 State{sprite:21,frame:32772,tics:4,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:22,frame:32768,tics:1,act:Act::None,next:114,misc1:0,misc2:0},
 State{sprite:23,frame:32768,tics:4,act:Act::None,next:116,misc1:0,misc2:0},
 State{sprite:23,frame:32769,tics:4,act:Act::None,next:115,misc1:0,misc2:0},
 State{sprite:24,frame:32768,tics:8,act:Act::None,next:118,misc1:0,misc2:0},
 State{sprite:24,frame:32769,tics:8,act:Act::None,next:119,misc1:0,misc2:0},
 State{sprite:24,frame:32770,tics:8,act:Act::BfgRays,next:120,misc1:0,misc2:0},
 State{sprite:24,frame:32771,tics:8,act:Act::None,next:121,misc1:0,misc2:0},
 State{sprite:24,frame:32772,tics:8,act:Act::None,next:122,misc1:0,misc2:0},
 State{sprite:24,frame:32773,tics:8,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:25,frame:32768,tics:8,act:Act::None,next:124,misc1:0,misc2:0},
 State{sprite:25,frame:32769,tics:8,act:Act::None,next:125,misc1:0,misc2:0},
 State{sprite:25,frame:32770,tics:8,act:Act::None,next:126,misc1:0,misc2:0},
 State{sprite:25,frame:32771,tics:8,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:22,frame:32769,tics:8,act:Act::Explode,next:128,misc1:0,misc2:0},
 State{sprite:22,frame:32770,tics:6,act:Act::None,next:129,misc1:0,misc2:0},
 State{sprite:22,frame:32771,tics:4,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:26,frame:32768,tics:6,act:Act::None,next:131,misc1:0,misc2:0},
 State{sprite:26,frame:32769,tics:6,act:Act::None,next:132,misc1:0,misc2:0},
 State{sprite:26,frame:32768,tics:6,act:Act::None,next:133,misc1:0,misc2:0},
 State{sprite:26,frame:32769,tics:6,act:Act::None,next:134,misc1:0,misc2:0},
 State{sprite:26,frame:32770,tics:6,act:Act::None,next:135,misc1:0,misc2:0},
 State{sprite:26,frame:32771,tics:6,act:Act::None,next:136,misc1:0,misc2:0},
 State{sprite:26,frame:32772,tics:6,act:Act::None,next:137,misc1:0,misc2:0},
 State{sprite:26,frame:32773,tics:6,act:Act::None,next:138,misc1:0,misc2:0},
 State{sprite:26,frame:32774,tics:6,act:Act::None,next:139,misc1:0,misc2:0},
 State{sprite:26,frame:32775,tics:6,act:Act::None,next:140,misc1:0,misc2:0},
 State{sprite:26,frame:32776,tics:6,act:Act::None,next:141,misc1:0,misc2:0},
 State{sprite:26,frame:32777,tics:6,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:27,frame:32768,tics:6,act:Act::None,next:143,misc1:0,misc2:0},
 State{sprite:27,frame:32769,tics:6,act:Act::None,next:144,misc1:0,misc2:0},
 State{sprite:27,frame:32768,tics:6,act:Act::None,next:145,misc1:0,misc2:0},
 State{sprite:27,frame:32769,tics:6,act:Act::None,next:146,misc1:0,misc2:0},
 State{sprite:27,frame:32770,tics:6,act:Act::None,next:147,misc1:0,misc2:0},
 State{sprite:27,frame:32771,tics:6,act:Act::None,next:148,misc1:0,misc2:0},
 State{sprite:27,frame:32772,tics:6,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:28,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:28,frame:0,tics:4,act:Act::None,next:151,misc1:0,misc2:0},
 State{sprite:28,frame:1,tics:4,act:Act::None,next:152,misc1:0,misc2:0},
 State{sprite:28,frame:2,tics:4,act:Act::None,next:153,misc1:0,misc2:0},
 State{sprite:28,frame:3,tics:4,act:Act::None,next:150,misc1:0,misc2:0},
 State{sprite:28,frame:4,tics:12,act:Act::None,next:149,misc1:0,misc2:0},
 State{sprite:28,frame:32773,tics:6,act:Act::None,next:154,misc1:0,misc2:0},
 State{sprite:28,frame:6,tics:4,act:Act::None,next:157,misc1:0,misc2:0},
 State{sprite:28,frame:6,tics:4,act:Act::PainSound,next:149,misc1:0,misc2:0},
 State{sprite:28,frame:7,tics:10,act:Act::None,next:159,misc1:0,misc2:0},
 State{sprite:28,frame:8,tics:10,act:Act::PlayerDeathCry,next:160,misc1:0,misc2:0},
 State{sprite:28,frame:9,tics:10,act:Act::BecomePassable,next:161,misc1:0,misc2:0},
 State{sprite:28,frame:10,tics:10,act:Act::None,next:162,misc1:0,misc2:0},
 State{sprite:28,frame:11,tics:10,act:Act::None,next:163,misc1:0,misc2:0},
 State{sprite:28,frame:12,tics:10,act:Act::None,next:164,misc1:0,misc2:0},
 State{sprite:28,frame:13,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:28,frame:14,tics:5,act:Act::None,next:166,misc1:0,misc2:0},
 State{sprite:28,frame:15,tics:5,act:Act::GibSound,next:167,misc1:0,misc2:0},
 State{sprite:28,frame:16,tics:5,act:Act::BecomePassable,next:168,misc1:0,misc2:0},
 State{sprite:28,frame:17,tics:5,act:Act::None,next:169,misc1:0,misc2:0},
 State{sprite:28,frame:18,tics:5,act:Act::None,next:170,misc1:0,misc2:0},
 State{sprite:28,frame:19,tics:5,act:Act::None,next:171,misc1:0,misc2:0},
 State{sprite:28,frame:20,tics:5,act:Act::None,next:172,misc1:0,misc2:0},
 State{sprite:28,frame:21,tics:5,act:Act::None,next:173,misc1:0,misc2:0},
 State{sprite:28,frame:22,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:29,frame:0,tics:10,act:Act::LookForATarget,next:175,misc1:0,misc2:0},
 State{sprite:29,frame:1,tics:10,act:Act::LookForATarget,next:174,misc1:0,misc2:0},
 State{sprite:29,frame:0,tics:4,act:Act::Chase,next:177,misc1:0,misc2:0},
 State{sprite:29,frame:0,tics:4,act:Act::Chase,next:178,misc1:0,misc2:0},
 State{sprite:29,frame:1,tics:4,act:Act::Chase,next:179,misc1:0,misc2:0},
 State{sprite:29,frame:1,tics:4,act:Act::Chase,next:180,misc1:0,misc2:0},
 State{sprite:29,frame:2,tics:4,act:Act::Chase,next:181,misc1:0,misc2:0},
 State{sprite:29,frame:2,tics:4,act:Act::Chase,next:182,misc1:0,misc2:0},
 State{sprite:29,frame:3,tics:4,act:Act::Chase,next:183,misc1:0,misc2:0},
 State{sprite:29,frame:3,tics:4,act:Act::Chase,next:176,misc1:0,misc2:0},
 State{sprite:29,frame:4,tics:10,act:Act::FaceTarget,next:185,misc1:0,misc2:0},
 State{sprite:29,frame:5,tics:8,act:Act::ZombiemanShot,next:186,misc1:0,misc2:0},
 State{sprite:29,frame:4,tics:8,act:Act::None,next:176,misc1:0,misc2:0},
 State{sprite:29,frame:6,tics:3,act:Act::None,next:188,misc1:0,misc2:0},
 State{sprite:29,frame:6,tics:3,act:Act::PainSound,next:176,misc1:0,misc2:0},
 State{sprite:29,frame:7,tics:5,act:Act::None,next:190,misc1:0,misc2:0},
 State{sprite:29,frame:8,tics:5,act:Act::DeathCry,next:191,misc1:0,misc2:0},
 State{sprite:29,frame:9,tics:5,act:Act::BecomePassable,next:192,misc1:0,misc2:0},
 State{sprite:29,frame:10,tics:5,act:Act::None,next:193,misc1:0,misc2:0},
 State{sprite:29,frame:11,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:29,frame:12,tics:5,act:Act::None,next:195,misc1:0,misc2:0},
 State{sprite:29,frame:13,tics:5,act:Act::GibSound,next:196,misc1:0,misc2:0},
 State{sprite:29,frame:14,tics:5,act:Act::BecomePassable,next:197,misc1:0,misc2:0},
 State{sprite:29,frame:15,tics:5,act:Act::None,next:198,misc1:0,misc2:0},
 State{sprite:29,frame:16,tics:5,act:Act::None,next:199,misc1:0,misc2:0},
 State{sprite:29,frame:17,tics:5,act:Act::None,next:200,misc1:0,misc2:0},
 State{sprite:29,frame:18,tics:5,act:Act::None,next:201,misc1:0,misc2:0},
 State{sprite:29,frame:19,tics:5,act:Act::None,next:202,misc1:0,misc2:0},
 State{sprite:29,frame:20,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:29,frame:10,tics:5,act:Act::None,next:204,misc1:0,misc2:0},
 State{sprite:29,frame:9,tics:5,act:Act::None,next:205,misc1:0,misc2:0},
 State{sprite:29,frame:8,tics:5,act:Act::None,next:206,misc1:0,misc2:0},
 State{sprite:29,frame:7,tics:5,act:Act::None,next:176,misc1:0,misc2:0},
 State{sprite:30,frame:0,tics:10,act:Act::LookForATarget,next:208,misc1:0,misc2:0},
 State{sprite:30,frame:1,tics:10,act:Act::LookForATarget,next:207,misc1:0,misc2:0},
 State{sprite:30,frame:0,tics:3,act:Act::Chase,next:210,misc1:0,misc2:0},
 State{sprite:30,frame:0,tics:3,act:Act::Chase,next:211,misc1:0,misc2:0},
 State{sprite:30,frame:1,tics:3,act:Act::Chase,next:212,misc1:0,misc2:0},
 State{sprite:30,frame:1,tics:3,act:Act::Chase,next:213,misc1:0,misc2:0},
 State{sprite:30,frame:2,tics:3,act:Act::Chase,next:214,misc1:0,misc2:0},
 State{sprite:30,frame:2,tics:3,act:Act::Chase,next:215,misc1:0,misc2:0},
 State{sprite:30,frame:3,tics:3,act:Act::Chase,next:216,misc1:0,misc2:0},
 State{sprite:30,frame:3,tics:3,act:Act::Chase,next:209,misc1:0,misc2:0},
 State{sprite:30,frame:4,tics:10,act:Act::FaceTarget,next:218,misc1:0,misc2:0},
 State{sprite:30,frame:32773,tics:10,act:Act::ShotgunGuyShot,next:219,misc1:0,misc2:0},
 State{sprite:30,frame:4,tics:10,act:Act::None,next:209,misc1:0,misc2:0},
 State{sprite:30,frame:6,tics:3,act:Act::None,next:221,misc1:0,misc2:0},
 State{sprite:30,frame:6,tics:3,act:Act::PainSound,next:209,misc1:0,misc2:0},
 State{sprite:30,frame:7,tics:5,act:Act::None,next:223,misc1:0,misc2:0},
 State{sprite:30,frame:8,tics:5,act:Act::DeathCry,next:224,misc1:0,misc2:0},
 State{sprite:30,frame:9,tics:5,act:Act::BecomePassable,next:225,misc1:0,misc2:0},
 State{sprite:30,frame:10,tics:5,act:Act::None,next:226,misc1:0,misc2:0},
 State{sprite:30,frame:11,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:30,frame:12,tics:5,act:Act::None,next:228,misc1:0,misc2:0},
 State{sprite:30,frame:13,tics:5,act:Act::GibSound,next:229,misc1:0,misc2:0},
 State{sprite:30,frame:14,tics:5,act:Act::BecomePassable,next:230,misc1:0,misc2:0},
 State{sprite:30,frame:15,tics:5,act:Act::None,next:231,misc1:0,misc2:0},
 State{sprite:30,frame:16,tics:5,act:Act::None,next:232,misc1:0,misc2:0},
 State{sprite:30,frame:17,tics:5,act:Act::None,next:233,misc1:0,misc2:0},
 State{sprite:30,frame:18,tics:5,act:Act::None,next:234,misc1:0,misc2:0},
 State{sprite:30,frame:19,tics:5,act:Act::None,next:235,misc1:0,misc2:0},
 State{sprite:30,frame:20,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:30,frame:11,tics:5,act:Act::None,next:237,misc1:0,misc2:0},
 State{sprite:30,frame:10,tics:5,act:Act::None,next:238,misc1:0,misc2:0},
 State{sprite:30,frame:9,tics:5,act:Act::None,next:239,misc1:0,misc2:0},
 State{sprite:30,frame:8,tics:5,act:Act::None,next:240,misc1:0,misc2:0},
 State{sprite:30,frame:7,tics:5,act:Act::None,next:209,misc1:0,misc2:0},
 State{sprite:31,frame:0,tics:10,act:Act::LookForATarget,next:242,misc1:0,misc2:0},
 State{sprite:31,frame:1,tics:10,act:Act::LookForATarget,next:241,misc1:0,misc2:0},
 State{sprite:31,frame:0,tics:2,act:Act::ArchVileChase,next:244,misc1:0,misc2:0},
 State{sprite:31,frame:0,tics:2,act:Act::ArchVileChase,next:245,misc1:0,misc2:0},
 State{sprite:31,frame:1,tics:2,act:Act::ArchVileChase,next:246,misc1:0,misc2:0},
 State{sprite:31,frame:1,tics:2,act:Act::ArchVileChase,next:247,misc1:0,misc2:0},
 State{sprite:31,frame:2,tics:2,act:Act::ArchVileChase,next:248,misc1:0,misc2:0},
 State{sprite:31,frame:2,tics:2,act:Act::ArchVileChase,next:249,misc1:0,misc2:0},
 State{sprite:31,frame:3,tics:2,act:Act::ArchVileChase,next:250,misc1:0,misc2:0},
 State{sprite:31,frame:3,tics:2,act:Act::ArchVileChase,next:251,misc1:0,misc2:0},
 State{sprite:31,frame:4,tics:2,act:Act::ArchVileChase,next:252,misc1:0,misc2:0},
 State{sprite:31,frame:4,tics:2,act:Act::ArchVileChase,next:253,misc1:0,misc2:0},
 State{sprite:31,frame:5,tics:2,act:Act::ArchVileChase,next:254,misc1:0,misc2:0},
 State{sprite:31,frame:5,tics:2,act:Act::ArchVileChase,next:243,misc1:0,misc2:0},
 State{sprite:31,frame:32774,tics:0,act:Act::ArchVileStart,next:256,misc1:0,misc2:0},
 State{sprite:31,frame:32774,tics:10,act:Act::FaceTarget,next:257,misc1:0,misc2:0},
 State{sprite:31,frame:32775,tics:8,act:Act::ArchVileMark,next:258,misc1:0,misc2:0},
 State{sprite:31,frame:32776,tics:8,act:Act::FaceTarget,next:259,misc1:0,misc2:0},
 State{sprite:31,frame:32777,tics:8,act:Act::FaceTarget,next:260,misc1:0,misc2:0},
 State{sprite:31,frame:32778,tics:8,act:Act::FaceTarget,next:261,misc1:0,misc2:0},
 State{sprite:31,frame:32779,tics:8,act:Act::FaceTarget,next:262,misc1:0,misc2:0},
 State{sprite:31,frame:32780,tics:8,act:Act::FaceTarget,next:263,misc1:0,misc2:0},
 State{sprite:31,frame:32781,tics:8,act:Act::FaceTarget,next:264,misc1:0,misc2:0},
 State{sprite:31,frame:32782,tics:8,act:Act::ArchVileBlast,next:265,misc1:0,misc2:0},
 State{sprite:31,frame:32783,tics:20,act:Act::None,next:243,misc1:0,misc2:0},
 State{sprite:31,frame:32794,tics:10,act:Act::None,next:267,misc1:0,misc2:0},
 State{sprite:31,frame:32795,tics:10,act:Act::None,next:268,misc1:0,misc2:0},
 State{sprite:31,frame:32796,tics:10,act:Act::None,next:243,misc1:0,misc2:0},
 State{sprite:31,frame:16,tics:5,act:Act::None,next:270,misc1:0,misc2:0},
 State{sprite:31,frame:16,tics:5,act:Act::PainSound,next:243,misc1:0,misc2:0},
 State{sprite:31,frame:16,tics:7,act:Act::None,next:272,misc1:0,misc2:0},
 State{sprite:31,frame:17,tics:7,act:Act::DeathCry,next:273,misc1:0,misc2:0},
 State{sprite:31,frame:18,tics:7,act:Act::BecomePassable,next:274,misc1:0,misc2:0},
 State{sprite:31,frame:19,tics:7,act:Act::None,next:275,misc1:0,misc2:0},
 State{sprite:31,frame:20,tics:7,act:Act::None,next:276,misc1:0,misc2:0},
 State{sprite:31,frame:21,tics:7,act:Act::None,next:277,misc1:0,misc2:0},
 State{sprite:31,frame:22,tics:7,act:Act::None,next:278,misc1:0,misc2:0},
 State{sprite:31,frame:23,tics:5,act:Act::None,next:279,misc1:0,misc2:0},
 State{sprite:31,frame:24,tics:5,act:Act::None,next:280,misc1:0,misc2:0},
 State{sprite:31,frame:25,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:32,frame:32768,tics:2,act:Act::FireStarts,next:282,misc1:0,misc2:0},
 State{sprite:32,frame:32769,tics:2,act:Act::FireFollows,next:283,misc1:0,misc2:0},
 State{sprite:32,frame:32768,tics:2,act:Act::FireFollows,next:284,misc1:0,misc2:0},
 State{sprite:32,frame:32769,tics:2,act:Act::FireFollows,next:285,misc1:0,misc2:0},
 State{sprite:32,frame:32770,tics:2,act:Act::FireFollowsWithCrackle,next:286,misc1:0,misc2:0},
 State{sprite:32,frame:32769,tics:2,act:Act::FireFollows,next:287,misc1:0,misc2:0},
 State{sprite:32,frame:32770,tics:2,act:Act::FireFollows,next:288,misc1:0,misc2:0},
 State{sprite:32,frame:32769,tics:2,act:Act::FireFollows,next:289,misc1:0,misc2:0},
 State{sprite:32,frame:32770,tics:2,act:Act::FireFollows,next:290,misc1:0,misc2:0},
 State{sprite:32,frame:32771,tics:2,act:Act::FireFollows,next:291,misc1:0,misc2:0},
 State{sprite:32,frame:32770,tics:2,act:Act::FireFollows,next:292,misc1:0,misc2:0},
 State{sprite:32,frame:32771,tics:2,act:Act::FireFollows,next:293,misc1:0,misc2:0},
 State{sprite:32,frame:32770,tics:2,act:Act::FireFollows,next:294,misc1:0,misc2:0},
 State{sprite:32,frame:32771,tics:2,act:Act::FireFollows,next:295,misc1:0,misc2:0},
 State{sprite:32,frame:32772,tics:2,act:Act::FireFollows,next:296,misc1:0,misc2:0},
 State{sprite:32,frame:32771,tics:2,act:Act::FireFollows,next:297,misc1:0,misc2:0},
 State{sprite:32,frame:32772,tics:2,act:Act::FireFollows,next:298,misc1:0,misc2:0},
 State{sprite:32,frame:32771,tics:2,act:Act::FireFollows,next:299,misc1:0,misc2:0},
 State{sprite:32,frame:32772,tics:2,act:Act::FireFollowsWithCrackle,next:300,misc1:0,misc2:0},
 State{sprite:32,frame:32773,tics:2,act:Act::FireFollows,next:301,misc1:0,misc2:0},
 State{sprite:32,frame:32772,tics:2,act:Act::FireFollows,next:302,misc1:0,misc2:0},
 State{sprite:32,frame:32773,tics:2,act:Act::FireFollows,next:303,misc1:0,misc2:0},
 State{sprite:32,frame:32772,tics:2,act:Act::FireFollows,next:304,misc1:0,misc2:0},
 State{sprite:32,frame:32773,tics:2,act:Act::FireFollows,next:305,misc1:0,misc2:0},
 State{sprite:32,frame:32774,tics:2,act:Act::FireFollows,next:306,misc1:0,misc2:0},
 State{sprite:32,frame:32775,tics:2,act:Act::FireFollows,next:307,misc1:0,misc2:0},
 State{sprite:32,frame:32774,tics:2,act:Act::FireFollows,next:308,misc1:0,misc2:0},
 State{sprite:32,frame:32775,tics:2,act:Act::FireFollows,next:309,misc1:0,misc2:0},
 State{sprite:32,frame:32774,tics:2,act:Act::FireFollows,next:310,misc1:0,misc2:0},
 State{sprite:32,frame:32775,tics:2,act:Act::FireFollows,next:0,misc1:0,misc2:0},
 State{sprite:17,frame:1,tics:4,act:Act::None,next:312,misc1:0,misc2:0},
 State{sprite:17,frame:2,tics:4,act:Act::None,next:313,misc1:0,misc2:0},
 State{sprite:17,frame:1,tics:4,act:Act::None,next:314,misc1:0,misc2:0},
 State{sprite:17,frame:2,tics:4,act:Act::None,next:315,misc1:0,misc2:0},
 State{sprite:17,frame:3,tics:4,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:33,frame:32768,tics:2,act:Act::Homing,next:317,misc1:0,misc2:0},
 State{sprite:33,frame:32769,tics:2,act:Act::Homing,next:316,misc1:0,misc2:0},
 State{sprite:34,frame:32768,tics:8,act:Act::None,next:319,misc1:0,misc2:0},
 State{sprite:34,frame:32769,tics:6,act:Act::None,next:320,misc1:0,misc2:0},
 State{sprite:34,frame:32770,tics:4,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:35,frame:0,tics:10,act:Act::LookForATarget,next:322,misc1:0,misc2:0},
 State{sprite:35,frame:1,tics:10,act:Act::LookForATarget,next:321,misc1:0,misc2:0},
 State{sprite:35,frame:0,tics:2,act:Act::Chase,next:324,misc1:0,misc2:0},
 State{sprite:35,frame:0,tics:2,act:Act::Chase,next:325,misc1:0,misc2:0},
 State{sprite:35,frame:1,tics:2,act:Act::Chase,next:326,misc1:0,misc2:0},
 State{sprite:35,frame:1,tics:2,act:Act::Chase,next:327,misc1:0,misc2:0},
 State{sprite:35,frame:2,tics:2,act:Act::Chase,next:328,misc1:0,misc2:0},
 State{sprite:35,frame:2,tics:2,act:Act::Chase,next:329,misc1:0,misc2:0},
 State{sprite:35,frame:3,tics:2,act:Act::Chase,next:330,misc1:0,misc2:0},
 State{sprite:35,frame:3,tics:2,act:Act::Chase,next:331,misc1:0,misc2:0},
 State{sprite:35,frame:4,tics:2,act:Act::Chase,next:332,misc1:0,misc2:0},
 State{sprite:35,frame:4,tics:2,act:Act::Chase,next:333,misc1:0,misc2:0},
 State{sprite:35,frame:5,tics:2,act:Act::Chase,next:334,misc1:0,misc2:0},
 State{sprite:35,frame:5,tics:2,act:Act::Chase,next:323,misc1:0,misc2:0},
 State{sprite:35,frame:6,tics:0,act:Act::FaceTarget,next:336,misc1:0,misc2:0},
 State{sprite:35,frame:6,tics:6,act:Act::RevenantSwing,next:337,misc1:0,misc2:0},
 State{sprite:35,frame:7,tics:6,act:Act::FaceTarget,next:338,misc1:0,misc2:0},
 State{sprite:35,frame:8,tics:6,act:Act::RevenantPunch,next:323,misc1:0,misc2:0},
 State{sprite:35,frame:32777,tics:0,act:Act::FaceTarget,next:340,misc1:0,misc2:0},
 State{sprite:35,frame:32777,tics:10,act:Act::FaceTarget,next:341,misc1:0,misc2:0},
 State{sprite:35,frame:10,tics:10,act:Act::RevenantLaunch,next:342,misc1:0,misc2:0},
 State{sprite:35,frame:10,tics:10,act:Act::FaceTarget,next:323,misc1:0,misc2:0},
 State{sprite:35,frame:11,tics:5,act:Act::None,next:344,misc1:0,misc2:0},
 State{sprite:35,frame:11,tics:5,act:Act::PainSound,next:323,misc1:0,misc2:0},
 State{sprite:35,frame:11,tics:7,act:Act::None,next:346,misc1:0,misc2:0},
 State{sprite:35,frame:12,tics:7,act:Act::None,next:347,misc1:0,misc2:0},
 State{sprite:35,frame:13,tics:7,act:Act::DeathCry,next:348,misc1:0,misc2:0},
 State{sprite:35,frame:14,tics:7,act:Act::BecomePassable,next:349,misc1:0,misc2:0},
 State{sprite:35,frame:15,tics:7,act:Act::None,next:350,misc1:0,misc2:0},
 State{sprite:35,frame:16,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:35,frame:16,tics:5,act:Act::None,next:352,misc1:0,misc2:0},
 State{sprite:35,frame:15,tics:5,act:Act::None,next:353,misc1:0,misc2:0},
 State{sprite:35,frame:14,tics:5,act:Act::None,next:354,misc1:0,misc2:0},
 State{sprite:35,frame:13,tics:5,act:Act::None,next:355,misc1:0,misc2:0},
 State{sprite:35,frame:12,tics:5,act:Act::None,next:356,misc1:0,misc2:0},
 State{sprite:35,frame:11,tics:5,act:Act::None,next:323,misc1:0,misc2:0},
 State{sprite:36,frame:32768,tics:4,act:Act::None,next:358,misc1:0,misc2:0},
 State{sprite:36,frame:32769,tics:4,act:Act::None,next:357,misc1:0,misc2:0},
 State{sprite:22,frame:32769,tics:8,act:Act::None,next:360,misc1:0,misc2:0},
 State{sprite:22,frame:32770,tics:6,act:Act::None,next:361,misc1:0,misc2:0},
 State{sprite:22,frame:32771,tics:4,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:37,frame:0,tics:15,act:Act::LookForATarget,next:363,misc1:0,misc2:0},
 State{sprite:37,frame:1,tics:15,act:Act::LookForATarget,next:362,misc1:0,misc2:0},
 State{sprite:37,frame:0,tics:4,act:Act::Chase,next:365,misc1:0,misc2:0},
 State{sprite:37,frame:0,tics:4,act:Act::Chase,next:366,misc1:0,misc2:0},
 State{sprite:37,frame:1,tics:4,act:Act::Chase,next:367,misc1:0,misc2:0},
 State{sprite:37,frame:1,tics:4,act:Act::Chase,next:368,misc1:0,misc2:0},
 State{sprite:37,frame:2,tics:4,act:Act::Chase,next:369,misc1:0,misc2:0},
 State{sprite:37,frame:2,tics:4,act:Act::Chase,next:370,misc1:0,misc2:0},
 State{sprite:37,frame:3,tics:4,act:Act::Chase,next:371,misc1:0,misc2:0},
 State{sprite:37,frame:3,tics:4,act:Act::Chase,next:372,misc1:0,misc2:0},
 State{sprite:37,frame:4,tics:4,act:Act::Chase,next:373,misc1:0,misc2:0},
 State{sprite:37,frame:4,tics:4,act:Act::Chase,next:374,misc1:0,misc2:0},
 State{sprite:37,frame:5,tics:4,act:Act::Chase,next:375,misc1:0,misc2:0},
 State{sprite:37,frame:5,tics:4,act:Act::Chase,next:364,misc1:0,misc2:0},
 State{sprite:37,frame:6,tics:20,act:Act::MancubusReady,next:377,misc1:0,misc2:0},
 State{sprite:37,frame:32775,tics:10,act:Act::MancubusVolley1,next:378,misc1:0,misc2:0},
 State{sprite:37,frame:8,tics:5,act:Act::FaceTarget,next:379,misc1:0,misc2:0},
 State{sprite:37,frame:6,tics:5,act:Act::FaceTarget,next:380,misc1:0,misc2:0},
 State{sprite:37,frame:32775,tics:10,act:Act::MancubusVolley2,next:381,misc1:0,misc2:0},
 State{sprite:37,frame:8,tics:5,act:Act::FaceTarget,next:382,misc1:0,misc2:0},
 State{sprite:37,frame:6,tics:5,act:Act::FaceTarget,next:383,misc1:0,misc2:0},
 State{sprite:37,frame:32775,tics:10,act:Act::MancubusVolley3,next:384,misc1:0,misc2:0},
 State{sprite:37,frame:8,tics:5,act:Act::FaceTarget,next:385,misc1:0,misc2:0},
 State{sprite:37,frame:6,tics:5,act:Act::FaceTarget,next:364,misc1:0,misc2:0},
 State{sprite:37,frame:9,tics:3,act:Act::None,next:387,misc1:0,misc2:0},
 State{sprite:37,frame:9,tics:3,act:Act::PainSound,next:364,misc1:0,misc2:0},
 State{sprite:37,frame:10,tics:6,act:Act::None,next:389,misc1:0,misc2:0},
 State{sprite:37,frame:11,tics:6,act:Act::DeathCry,next:390,misc1:0,misc2:0},
 State{sprite:37,frame:12,tics:6,act:Act::BecomePassable,next:391,misc1:0,misc2:0},
 State{sprite:37,frame:13,tics:6,act:Act::None,next:392,misc1:0,misc2:0},
 State{sprite:37,frame:14,tics:6,act:Act::None,next:393,misc1:0,misc2:0},
 State{sprite:37,frame:15,tics:6,act:Act::None,next:394,misc1:0,misc2:0},
 State{sprite:37,frame:16,tics:6,act:Act::None,next:395,misc1:0,misc2:0},
 State{sprite:37,frame:17,tics:6,act:Act::None,next:396,misc1:0,misc2:0},
 State{sprite:37,frame:18,tics:6,act:Act::None,next:397,misc1:0,misc2:0},
 State{sprite:37,frame:19,tics:-1,act:Act::LastBoss,next:0,misc1:0,misc2:0},
 State{sprite:37,frame:17,tics:5,act:Act::None,next:399,misc1:0,misc2:0},
 State{sprite:37,frame:16,tics:5,act:Act::None,next:400,misc1:0,misc2:0},
 State{sprite:37,frame:15,tics:5,act:Act::None,next:401,misc1:0,misc2:0},
 State{sprite:37,frame:14,tics:5,act:Act::None,next:402,misc1:0,misc2:0},
 State{sprite:37,frame:13,tics:5,act:Act::None,next:403,misc1:0,misc2:0},
 State{sprite:37,frame:12,tics:5,act:Act::None,next:404,misc1:0,misc2:0},
 State{sprite:37,frame:11,tics:5,act:Act::None,next:405,misc1:0,misc2:0},
 State{sprite:37,frame:10,tics:5,act:Act::None,next:364,misc1:0,misc2:0},
 State{sprite:38,frame:0,tics:10,act:Act::LookForATarget,next:407,misc1:0,misc2:0},
 State{sprite:38,frame:1,tics:10,act:Act::LookForATarget,next:406,misc1:0,misc2:0},
 State{sprite:38,frame:0,tics:3,act:Act::Chase,next:409,misc1:0,misc2:0},
 State{sprite:38,frame:0,tics:3,act:Act::Chase,next:410,misc1:0,misc2:0},
 State{sprite:38,frame:1,tics:3,act:Act::Chase,next:411,misc1:0,misc2:0},
 State{sprite:38,frame:1,tics:3,act:Act::Chase,next:412,misc1:0,misc2:0},
 State{sprite:38,frame:2,tics:3,act:Act::Chase,next:413,misc1:0,misc2:0},
 State{sprite:38,frame:2,tics:3,act:Act::Chase,next:414,misc1:0,misc2:0},
 State{sprite:38,frame:3,tics:3,act:Act::Chase,next:415,misc1:0,misc2:0},
 State{sprite:38,frame:3,tics:3,act:Act::Chase,next:408,misc1:0,misc2:0},
 State{sprite:38,frame:4,tics:10,act:Act::FaceTarget,next:417,misc1:0,misc2:0},
 State{sprite:38,frame:32773,tics:4,act:Act::ChaingunnerShot,next:418,misc1:0,misc2:0},
 State{sprite:38,frame:32772,tics:4,act:Act::ChaingunnerShot,next:419,misc1:0,misc2:0},
 State{sprite:38,frame:5,tics:1,act:Act::ChaingunnerKeepsFiring,next:417,misc1:0,misc2:0},
 State{sprite:38,frame:6,tics:3,act:Act::None,next:421,misc1:0,misc2:0},
 State{sprite:38,frame:6,tics:3,act:Act::PainSound,next:408,misc1:0,misc2:0},
 State{sprite:38,frame:7,tics:5,act:Act::None,next:423,misc1:0,misc2:0},
 State{sprite:38,frame:8,tics:5,act:Act::DeathCry,next:424,misc1:0,misc2:0},
 State{sprite:38,frame:9,tics:5,act:Act::BecomePassable,next:425,misc1:0,misc2:0},
 State{sprite:38,frame:10,tics:5,act:Act::None,next:426,misc1:0,misc2:0},
 State{sprite:38,frame:11,tics:5,act:Act::None,next:427,misc1:0,misc2:0},
 State{sprite:38,frame:12,tics:5,act:Act::None,next:428,misc1:0,misc2:0},
 State{sprite:38,frame:13,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:38,frame:14,tics:5,act:Act::None,next:430,misc1:0,misc2:0},
 State{sprite:38,frame:15,tics:5,act:Act::GibSound,next:431,misc1:0,misc2:0},
 State{sprite:38,frame:16,tics:5,act:Act::BecomePassable,next:432,misc1:0,misc2:0},
 State{sprite:38,frame:17,tics:5,act:Act::None,next:433,misc1:0,misc2:0},
 State{sprite:38,frame:18,tics:5,act:Act::None,next:434,misc1:0,misc2:0},
 State{sprite:38,frame:19,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:38,frame:13,tics:5,act:Act::None,next:436,misc1:0,misc2:0},
 State{sprite:38,frame:12,tics:5,act:Act::None,next:437,misc1:0,misc2:0},
 State{sprite:38,frame:11,tics:5,act:Act::None,next:438,misc1:0,misc2:0},
 State{sprite:38,frame:10,tics:5,act:Act::None,next:439,misc1:0,misc2:0},
 State{sprite:38,frame:9,tics:5,act:Act::None,next:440,misc1:0,misc2:0},
 State{sprite:38,frame:8,tics:5,act:Act::None,next:441,misc1:0,misc2:0},
 State{sprite:38,frame:7,tics:5,act:Act::None,next:408,misc1:0,misc2:0},
 State{sprite:0,frame:0,tics:10,act:Act::LookForATarget,next:443,misc1:0,misc2:0},
 State{sprite:0,frame:1,tics:10,act:Act::LookForATarget,next:442,misc1:0,misc2:0},
 State{sprite:0,frame:0,tics:3,act:Act::Chase,next:445,misc1:0,misc2:0},
 State{sprite:0,frame:0,tics:3,act:Act::Chase,next:446,misc1:0,misc2:0},
 State{sprite:0,frame:1,tics:3,act:Act::Chase,next:447,misc1:0,misc2:0},
 State{sprite:0,frame:1,tics:3,act:Act::Chase,next:448,misc1:0,misc2:0},
 State{sprite:0,frame:2,tics:3,act:Act::Chase,next:449,misc1:0,misc2:0},
 State{sprite:0,frame:2,tics:3,act:Act::Chase,next:450,misc1:0,misc2:0},
 State{sprite:0,frame:3,tics:3,act:Act::Chase,next:451,misc1:0,misc2:0},
 State{sprite:0,frame:3,tics:3,act:Act::Chase,next:444,misc1:0,misc2:0},
 State{sprite:0,frame:4,tics:8,act:Act::FaceTarget,next:453,misc1:0,misc2:0},
 State{sprite:0,frame:5,tics:8,act:Act::FaceTarget,next:454,misc1:0,misc2:0},
 State{sprite:0,frame:6,tics:6,act:Act::ImpAttack,next:444,misc1:0,misc2:0},
 State{sprite:0,frame:7,tics:2,act:Act::None,next:456,misc1:0,misc2:0},
 State{sprite:0,frame:7,tics:2,act:Act::PainSound,next:444,misc1:0,misc2:0},
 State{sprite:0,frame:8,tics:8,act:Act::None,next:458,misc1:0,misc2:0},
 State{sprite:0,frame:9,tics:8,act:Act::DeathCry,next:459,misc1:0,misc2:0},
 State{sprite:0,frame:10,tics:6,act:Act::None,next:460,misc1:0,misc2:0},
 State{sprite:0,frame:11,tics:6,act:Act::BecomePassable,next:461,misc1:0,misc2:0},
 State{sprite:0,frame:12,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:0,frame:13,tics:5,act:Act::None,next:463,misc1:0,misc2:0},
 State{sprite:0,frame:14,tics:5,act:Act::GibSound,next:464,misc1:0,misc2:0},
 State{sprite:0,frame:15,tics:5,act:Act::None,next:465,misc1:0,misc2:0},
 State{sprite:0,frame:16,tics:5,act:Act::BecomePassable,next:466,misc1:0,misc2:0},
 State{sprite:0,frame:17,tics:5,act:Act::None,next:467,misc1:0,misc2:0},
 State{sprite:0,frame:18,tics:5,act:Act::None,next:468,misc1:0,misc2:0},
 State{sprite:0,frame:19,tics:5,act:Act::None,next:469,misc1:0,misc2:0},
 State{sprite:0,frame:20,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:0,frame:12,tics:8,act:Act::None,next:471,misc1:0,misc2:0},
 State{sprite:0,frame:11,tics:8,act:Act::None,next:472,misc1:0,misc2:0},
 State{sprite:0,frame:10,tics:6,act:Act::None,next:473,misc1:0,misc2:0},
 State{sprite:0,frame:9,tics:6,act:Act::None,next:474,misc1:0,misc2:0},
 State{sprite:0,frame:8,tics:6,act:Act::None,next:444,misc1:0,misc2:0},
 State{sprite:39,frame:0,tics:10,act:Act::LookForATarget,next:476,misc1:0,misc2:0},
 State{sprite:39,frame:1,tics:10,act:Act::LookForATarget,next:475,misc1:0,misc2:0},
 State{sprite:39,frame:0,tics:2,act:Act::Chase,next:478,misc1:0,misc2:0},
 State{sprite:39,frame:0,tics:2,act:Act::Chase,next:479,misc1:0,misc2:0},
 State{sprite:39,frame:1,tics:2,act:Act::Chase,next:480,misc1:0,misc2:0},
 State{sprite:39,frame:1,tics:2,act:Act::Chase,next:481,misc1:0,misc2:0},
 State{sprite:39,frame:2,tics:2,act:Act::Chase,next:482,misc1:0,misc2:0},
 State{sprite:39,frame:2,tics:2,act:Act::Chase,next:483,misc1:0,misc2:0},
 State{sprite:39,frame:3,tics:2,act:Act::Chase,next:484,misc1:0,misc2:0},
 State{sprite:39,frame:3,tics:2,act:Act::Chase,next:477,misc1:0,misc2:0},
 State{sprite:39,frame:4,tics:8,act:Act::FaceTarget,next:486,misc1:0,misc2:0},
 State{sprite:39,frame:5,tics:8,act:Act::FaceTarget,next:487,misc1:0,misc2:0},
 State{sprite:39,frame:6,tics:8,act:Act::DemonBite,next:477,misc1:0,misc2:0},
 State{sprite:39,frame:7,tics:2,act:Act::None,next:489,misc1:0,misc2:0},
 State{sprite:39,frame:7,tics:2,act:Act::PainSound,next:477,misc1:0,misc2:0},
 State{sprite:39,frame:8,tics:8,act:Act::None,next:491,misc1:0,misc2:0},
 State{sprite:39,frame:9,tics:8,act:Act::DeathCry,next:492,misc1:0,misc2:0},
 State{sprite:39,frame:10,tics:4,act:Act::None,next:493,misc1:0,misc2:0},
 State{sprite:39,frame:11,tics:4,act:Act::BecomePassable,next:494,misc1:0,misc2:0},
 State{sprite:39,frame:12,tics:4,act:Act::None,next:495,misc1:0,misc2:0},
 State{sprite:39,frame:13,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:39,frame:13,tics:5,act:Act::None,next:497,misc1:0,misc2:0},
 State{sprite:39,frame:12,tics:5,act:Act::None,next:498,misc1:0,misc2:0},
 State{sprite:39,frame:11,tics:5,act:Act::None,next:499,misc1:0,misc2:0},
 State{sprite:39,frame:10,tics:5,act:Act::None,next:500,misc1:0,misc2:0},
 State{sprite:39,frame:9,tics:5,act:Act::None,next:501,misc1:0,misc2:0},
 State{sprite:39,frame:8,tics:5,act:Act::None,next:477,misc1:0,misc2:0},
 State{sprite:40,frame:0,tics:10,act:Act::LookForATarget,next:502,misc1:0,misc2:0},
 State{sprite:40,frame:0,tics:3,act:Act::Chase,next:503,misc1:0,misc2:0},
 State{sprite:40,frame:1,tics:5,act:Act::FaceTarget,next:505,misc1:0,misc2:0},
 State{sprite:40,frame:2,tics:5,act:Act::FaceTarget,next:506,misc1:0,misc2:0},
 State{sprite:40,frame:32771,tics:5,act:Act::CacodemonAttack,next:503,misc1:0,misc2:0},
 State{sprite:40,frame:4,tics:3,act:Act::None,next:508,misc1:0,misc2:0},
 State{sprite:40,frame:4,tics:3,act:Act::PainSound,next:509,misc1:0,misc2:0},
 State{sprite:40,frame:5,tics:6,act:Act::None,next:503,misc1:0,misc2:0},
 State{sprite:40,frame:6,tics:8,act:Act::None,next:511,misc1:0,misc2:0},
 State{sprite:40,frame:7,tics:8,act:Act::DeathCry,next:512,misc1:0,misc2:0},
 State{sprite:40,frame:8,tics:8,act:Act::None,next:513,misc1:0,misc2:0},
 State{sprite:40,frame:9,tics:8,act:Act::None,next:514,misc1:0,misc2:0},
 State{sprite:40,frame:10,tics:8,act:Act::BecomePassable,next:515,misc1:0,misc2:0},
 State{sprite:40,frame:11,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:40,frame:11,tics:8,act:Act::None,next:517,misc1:0,misc2:0},
 State{sprite:40,frame:10,tics:8,act:Act::None,next:518,misc1:0,misc2:0},
 State{sprite:40,frame:9,tics:8,act:Act::None,next:519,misc1:0,misc2:0},
 State{sprite:40,frame:8,tics:8,act:Act::None,next:520,misc1:0,misc2:0},
 State{sprite:40,frame:7,tics:8,act:Act::None,next:521,misc1:0,misc2:0},
 State{sprite:40,frame:6,tics:8,act:Act::None,next:503,misc1:0,misc2:0},
 State{sprite:41,frame:32768,tics:4,act:Act::None,next:523,misc1:0,misc2:0},
 State{sprite:41,frame:32769,tics:4,act:Act::None,next:522,misc1:0,misc2:0},
 State{sprite:41,frame:32770,tics:6,act:Act::None,next:525,misc1:0,misc2:0},
 State{sprite:41,frame:32771,tics:6,act:Act::None,next:526,misc1:0,misc2:0},
 State{sprite:41,frame:32772,tics:6,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:42,frame:0,tics:10,act:Act::LookForATarget,next:528,misc1:0,misc2:0},
 State{sprite:42,frame:1,tics:10,act:Act::LookForATarget,next:527,misc1:0,misc2:0},
 State{sprite:42,frame:0,tics:3,act:Act::Chase,next:530,misc1:0,misc2:0},
 State{sprite:42,frame:0,tics:3,act:Act::Chase,next:531,misc1:0,misc2:0},
 State{sprite:42,frame:1,tics:3,act:Act::Chase,next:532,misc1:0,misc2:0},
 State{sprite:42,frame:1,tics:3,act:Act::Chase,next:533,misc1:0,misc2:0},
 State{sprite:42,frame:2,tics:3,act:Act::Chase,next:534,misc1:0,misc2:0},
 State{sprite:42,frame:2,tics:3,act:Act::Chase,next:535,misc1:0,misc2:0},
 State{sprite:42,frame:3,tics:3,act:Act::Chase,next:536,misc1:0,misc2:0},
 State{sprite:42,frame:3,tics:3,act:Act::Chase,next:529,misc1:0,misc2:0},
 State{sprite:42,frame:4,tics:8,act:Act::FaceTarget,next:538,misc1:0,misc2:0},
 State{sprite:42,frame:5,tics:8,act:Act::FaceTarget,next:539,misc1:0,misc2:0},
 State{sprite:42,frame:6,tics:8,act:Act::BaronAttack,next:529,misc1:0,misc2:0},
 State{sprite:42,frame:7,tics:2,act:Act::None,next:541,misc1:0,misc2:0},
 State{sprite:42,frame:7,tics:2,act:Act::PainSound,next:529,misc1:0,misc2:0},
 State{sprite:42,frame:8,tics:8,act:Act::None,next:543,misc1:0,misc2:0},
 State{sprite:42,frame:9,tics:8,act:Act::DeathCry,next:544,misc1:0,misc2:0},
 State{sprite:42,frame:10,tics:8,act:Act::None,next:545,misc1:0,misc2:0},
 State{sprite:42,frame:11,tics:8,act:Act::BecomePassable,next:546,misc1:0,misc2:0},
 State{sprite:42,frame:12,tics:8,act:Act::None,next:547,misc1:0,misc2:0},
 State{sprite:42,frame:13,tics:8,act:Act::None,next:548,misc1:0,misc2:0},
 State{sprite:42,frame:14,tics:-1,act:Act::LastBoss,next:0,misc1:0,misc2:0},
 State{sprite:42,frame:14,tics:8,act:Act::None,next:550,misc1:0,misc2:0},
 State{sprite:42,frame:13,tics:8,act:Act::None,next:551,misc1:0,misc2:0},
 State{sprite:42,frame:12,tics:8,act:Act::None,next:552,misc1:0,misc2:0},
 State{sprite:42,frame:11,tics:8,act:Act::None,next:553,misc1:0,misc2:0},
 State{sprite:42,frame:10,tics:8,act:Act::None,next:554,misc1:0,misc2:0},
 State{sprite:42,frame:9,tics:8,act:Act::None,next:555,misc1:0,misc2:0},
 State{sprite:42,frame:8,tics:8,act:Act::None,next:529,misc1:0,misc2:0},
 State{sprite:43,frame:0,tics:10,act:Act::LookForATarget,next:557,misc1:0,misc2:0},
 State{sprite:43,frame:1,tics:10,act:Act::LookForATarget,next:556,misc1:0,misc2:0},
 State{sprite:43,frame:0,tics:3,act:Act::Chase,next:559,misc1:0,misc2:0},
 State{sprite:43,frame:0,tics:3,act:Act::Chase,next:560,misc1:0,misc2:0},
 State{sprite:43,frame:1,tics:3,act:Act::Chase,next:561,misc1:0,misc2:0},
 State{sprite:43,frame:1,tics:3,act:Act::Chase,next:562,misc1:0,misc2:0},
 State{sprite:43,frame:2,tics:3,act:Act::Chase,next:563,misc1:0,misc2:0},
 State{sprite:43,frame:2,tics:3,act:Act::Chase,next:564,misc1:0,misc2:0},
 State{sprite:43,frame:3,tics:3,act:Act::Chase,next:565,misc1:0,misc2:0},
 State{sprite:43,frame:3,tics:3,act:Act::Chase,next:558,misc1:0,misc2:0},
 State{sprite:43,frame:4,tics:8,act:Act::FaceTarget,next:567,misc1:0,misc2:0},
 State{sprite:43,frame:5,tics:8,act:Act::FaceTarget,next:568,misc1:0,misc2:0},
 State{sprite:43,frame:6,tics:8,act:Act::BaronAttack,next:558,misc1:0,misc2:0},
 State{sprite:43,frame:7,tics:2,act:Act::None,next:570,misc1:0,misc2:0},
 State{sprite:43,frame:7,tics:2,act:Act::PainSound,next:558,misc1:0,misc2:0},
 State{sprite:43,frame:8,tics:8,act:Act::None,next:572,misc1:0,misc2:0},
 State{sprite:43,frame:9,tics:8,act:Act::DeathCry,next:573,misc1:0,misc2:0},
 State{sprite:43,frame:10,tics:8,act:Act::None,next:574,misc1:0,misc2:0},
 State{sprite:43,frame:11,tics:8,act:Act::BecomePassable,next:575,misc1:0,misc2:0},
 State{sprite:43,frame:12,tics:8,act:Act::None,next:576,misc1:0,misc2:0},
 State{sprite:43,frame:13,tics:8,act:Act::None,next:577,misc1:0,misc2:0},
 State{sprite:43,frame:14,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:43,frame:14,tics:8,act:Act::None,next:579,misc1:0,misc2:0},
 State{sprite:43,frame:13,tics:8,act:Act::None,next:580,misc1:0,misc2:0},
 State{sprite:43,frame:12,tics:8,act:Act::None,next:581,misc1:0,misc2:0},
 State{sprite:43,frame:11,tics:8,act:Act::None,next:582,misc1:0,misc2:0},
 State{sprite:43,frame:10,tics:8,act:Act::None,next:583,misc1:0,misc2:0},
 State{sprite:43,frame:9,tics:8,act:Act::None,next:584,misc1:0,misc2:0},
 State{sprite:43,frame:8,tics:8,act:Act::None,next:558,misc1:0,misc2:0},
 State{sprite:44,frame:32768,tics:10,act:Act::LookForATarget,next:586,misc1:0,misc2:0},
 State{sprite:44,frame:32769,tics:10,act:Act::LookForATarget,next:585,misc1:0,misc2:0},
 State{sprite:44,frame:32768,tics:6,act:Act::Chase,next:588,misc1:0,misc2:0},
 State{sprite:44,frame:32769,tics:6,act:Act::Chase,next:587,misc1:0,misc2:0},
 State{sprite:44,frame:32770,tics:10,act:Act::FaceTarget,next:590,misc1:0,misc2:0},
 State{sprite:44,frame:32771,tics:4,act:Act::LostSoulCharge,next:591,misc1:0,misc2:0},
 State{sprite:44,frame:32770,tics:4,act:Act::None,next:592,misc1:0,misc2:0},
 State{sprite:44,frame:32771,tics:4,act:Act::None,next:591,misc1:0,misc2:0},
 State{sprite:44,frame:32772,tics:3,act:Act::None,next:594,misc1:0,misc2:0},
 State{sprite:44,frame:32772,tics:3,act:Act::PainSound,next:587,misc1:0,misc2:0},
 State{sprite:44,frame:32773,tics:6,act:Act::None,next:596,misc1:0,misc2:0},
 State{sprite:44,frame:32774,tics:6,act:Act::DeathCry,next:597,misc1:0,misc2:0},
 State{sprite:44,frame:32775,tics:6,act:Act::None,next:598,misc1:0,misc2:0},
 State{sprite:44,frame:32776,tics:6,act:Act::BecomePassable,next:599,misc1:0,misc2:0},
 State{sprite:44,frame:9,tics:6,act:Act::None,next:600,misc1:0,misc2:0},
 State{sprite:44,frame:10,tics:6,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:45,frame:0,tics:10,act:Act::LookForATarget,next:602,misc1:0,misc2:0},
 State{sprite:45,frame:1,tics:10,act:Act::LookForATarget,next:601,misc1:0,misc2:0},
 State{sprite:45,frame:0,tics:3,act:Act::ChaseWithMetalStep,next:604,misc1:0,misc2:0},
 State{sprite:45,frame:0,tics:3,act:Act::Chase,next:605,misc1:0,misc2:0},
 State{sprite:45,frame:1,tics:3,act:Act::Chase,next:606,misc1:0,misc2:0},
 State{sprite:45,frame:1,tics:3,act:Act::Chase,next:607,misc1:0,misc2:0},
 State{sprite:45,frame:2,tics:3,act:Act::ChaseWithMetalStep,next:608,misc1:0,misc2:0},
 State{sprite:45,frame:2,tics:3,act:Act::Chase,next:609,misc1:0,misc2:0},
 State{sprite:45,frame:3,tics:3,act:Act::Chase,next:610,misc1:0,misc2:0},
 State{sprite:45,frame:3,tics:3,act:Act::Chase,next:611,misc1:0,misc2:0},
 State{sprite:45,frame:4,tics:3,act:Act::ChaseWithMetalStep,next:612,misc1:0,misc2:0},
 State{sprite:45,frame:4,tics:3,act:Act::Chase,next:613,misc1:0,misc2:0},
 State{sprite:45,frame:5,tics:3,act:Act::Chase,next:614,misc1:0,misc2:0},
 State{sprite:45,frame:5,tics:3,act:Act::Chase,next:603,misc1:0,misc2:0},
 State{sprite:45,frame:32768,tics:20,act:Act::FaceTarget,next:616,misc1:0,misc2:0},
 State{sprite:45,frame:32774,tics:4,act:Act::ShotgunGuyShot,next:617,misc1:0,misc2:0},
 State{sprite:45,frame:32775,tics:4,act:Act::ShotgunGuyShot,next:618,misc1:0,misc2:0},
 State{sprite:45,frame:32775,tics:1,act:Act::MastermindKeepsFiring,next:616,misc1:0,misc2:0},
 State{sprite:45,frame:8,tics:3,act:Act::None,next:620,misc1:0,misc2:0},
 State{sprite:45,frame:8,tics:3,act:Act::PainSound,next:603,misc1:0,misc2:0},
 State{sprite:45,frame:9,tics:20,act:Act::DeathCry,next:622,misc1:0,misc2:0},
 State{sprite:45,frame:10,tics:10,act:Act::BecomePassable,next:623,misc1:0,misc2:0},
 State{sprite:45,frame:11,tics:10,act:Act::None,next:624,misc1:0,misc2:0},
 State{sprite:45,frame:12,tics:10,act:Act::None,next:625,misc1:0,misc2:0},
 State{sprite:45,frame:13,tics:10,act:Act::None,next:626,misc1:0,misc2:0},
 State{sprite:45,frame:14,tics:10,act:Act::None,next:627,misc1:0,misc2:0},
 State{sprite:45,frame:15,tics:10,act:Act::None,next:628,misc1:0,misc2:0},
 State{sprite:45,frame:16,tics:10,act:Act::None,next:629,misc1:0,misc2:0},
 State{sprite:45,frame:17,tics:10,act:Act::None,next:630,misc1:0,misc2:0},
 State{sprite:45,frame:18,tics:30,act:Act::None,next:631,misc1:0,misc2:0},
 State{sprite:45,frame:18,tics:-1,act:Act::LastBoss,next:0,misc1:0,misc2:0},
 State{sprite:46,frame:0,tics:10,act:Act::LookForATarget,next:633,misc1:0,misc2:0},
 State{sprite:46,frame:1,tics:10,act:Act::LookForATarget,next:632,misc1:0,misc2:0},
 State{sprite:46,frame:0,tics:20,act:Act::None,next:635,misc1:0,misc2:0},
 State{sprite:46,frame:0,tics:3,act:Act::ChaseWithArachnotronStep,next:636,misc1:0,misc2:0},
 State{sprite:46,frame:0,tics:3,act:Act::Chase,next:637,misc1:0,misc2:0},
 State{sprite:46,frame:1,tics:3,act:Act::Chase,next:638,misc1:0,misc2:0},
 State{sprite:46,frame:1,tics:3,act:Act::Chase,next:639,misc1:0,misc2:0},
 State{sprite:46,frame:2,tics:3,act:Act::Chase,next:640,misc1:0,misc2:0},
 State{sprite:46,frame:2,tics:3,act:Act::Chase,next:641,misc1:0,misc2:0},
 State{sprite:46,frame:3,tics:3,act:Act::ChaseWithArachnotronStep,next:642,misc1:0,misc2:0},
 State{sprite:46,frame:3,tics:3,act:Act::Chase,next:643,misc1:0,misc2:0},
 State{sprite:46,frame:4,tics:3,act:Act::Chase,next:644,misc1:0,misc2:0},
 State{sprite:46,frame:4,tics:3,act:Act::Chase,next:645,misc1:0,misc2:0},
 State{sprite:46,frame:5,tics:3,act:Act::Chase,next:646,misc1:0,misc2:0},
 State{sprite:46,frame:5,tics:3,act:Act::Chase,next:635,misc1:0,misc2:0},
 State{sprite:46,frame:32768,tics:20,act:Act::FaceTarget,next:648,misc1:0,misc2:0},
 State{sprite:46,frame:32774,tics:4,act:Act::ArachnotronShot,next:649,misc1:0,misc2:0},
 State{sprite:46,frame:32775,tics:4,act:Act::None,next:650,misc1:0,misc2:0},
 State{sprite:46,frame:32775,tics:1,act:Act::MastermindKeepsFiring,next:648,misc1:0,misc2:0},
 State{sprite:46,frame:8,tics:3,act:Act::None,next:652,misc1:0,misc2:0},
 State{sprite:46,frame:8,tics:3,act:Act::PainSound,next:635,misc1:0,misc2:0},
 State{sprite:46,frame:9,tics:20,act:Act::DeathCry,next:654,misc1:0,misc2:0},
 State{sprite:46,frame:10,tics:7,act:Act::BecomePassable,next:655,misc1:0,misc2:0},
 State{sprite:46,frame:11,tics:7,act:Act::None,next:656,misc1:0,misc2:0},
 State{sprite:46,frame:12,tics:7,act:Act::None,next:657,misc1:0,misc2:0},
 State{sprite:46,frame:13,tics:7,act:Act::None,next:658,misc1:0,misc2:0},
 State{sprite:46,frame:14,tics:7,act:Act::None,next:659,misc1:0,misc2:0},
 State{sprite:46,frame:15,tics:-1,act:Act::LastBoss,next:0,misc1:0,misc2:0},
 State{sprite:46,frame:15,tics:5,act:Act::None,next:661,misc1:0,misc2:0},
 State{sprite:46,frame:14,tics:5,act:Act::None,next:662,misc1:0,misc2:0},
 State{sprite:46,frame:13,tics:5,act:Act::None,next:663,misc1:0,misc2:0},
 State{sprite:46,frame:12,tics:5,act:Act::None,next:664,misc1:0,misc2:0},
 State{sprite:46,frame:11,tics:5,act:Act::None,next:665,misc1:0,misc2:0},
 State{sprite:46,frame:10,tics:5,act:Act::None,next:666,misc1:0,misc2:0},
 State{sprite:46,frame:9,tics:5,act:Act::None,next:635,misc1:0,misc2:0},
 State{sprite:47,frame:32768,tics:5,act:Act::None,next:668,misc1:0,misc2:0},
 State{sprite:47,frame:32769,tics:5,act:Act::None,next:667,misc1:0,misc2:0},
 State{sprite:48,frame:32768,tics:5,act:Act::None,next:670,misc1:0,misc2:0},
 State{sprite:48,frame:32769,tics:5,act:Act::None,next:671,misc1:0,misc2:0},
 State{sprite:48,frame:32770,tics:5,act:Act::None,next:672,misc1:0,misc2:0},
 State{sprite:48,frame:32771,tics:5,act:Act::None,next:673,misc1:0,misc2:0},
 State{sprite:48,frame:32772,tics:5,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:49,frame:0,tics:10,act:Act::LookForATarget,next:675,misc1:0,misc2:0},
 State{sprite:49,frame:1,tics:10,act:Act::LookForATarget,next:674,misc1:0,misc2:0},
 State{sprite:49,frame:0,tics:3,act:Act::ChaseWithHoofStep,next:677,misc1:0,misc2:0},
 State{sprite:49,frame:0,tics:3,act:Act::Chase,next:678,misc1:0,misc2:0},
 State{sprite:49,frame:1,tics:3,act:Act::Chase,next:679,misc1:0,misc2:0},
 State{sprite:49,frame:1,tics:3,act:Act::Chase,next:680,misc1:0,misc2:0},
 State{sprite:49,frame:2,tics:3,act:Act::Chase,next:681,misc1:0,misc2:0},
 State{sprite:49,frame:2,tics:3,act:Act::Chase,next:682,misc1:0,misc2:0},
 State{sprite:49,frame:3,tics:3,act:Act::ChaseWithMetalStep,next:683,misc1:0,misc2:0},
 State{sprite:49,frame:3,tics:3,act:Act::Chase,next:676,misc1:0,misc2:0},
 State{sprite:49,frame:4,tics:6,act:Act::FaceTarget,next:685,misc1:0,misc2:0},
 State{sprite:49,frame:5,tics:12,act:Act::CyberdemonRocket,next:686,misc1:0,misc2:0},
 State{sprite:49,frame:4,tics:12,act:Act::FaceTarget,next:687,misc1:0,misc2:0},
 State{sprite:49,frame:5,tics:12,act:Act::CyberdemonRocket,next:688,misc1:0,misc2:0},
 State{sprite:49,frame:4,tics:12,act:Act::FaceTarget,next:689,misc1:0,misc2:0},
 State{sprite:49,frame:5,tics:12,act:Act::CyberdemonRocket,next:676,misc1:0,misc2:0},
 State{sprite:49,frame:6,tics:10,act:Act::PainSound,next:676,misc1:0,misc2:0},
 State{sprite:49,frame:7,tics:10,act:Act::None,next:692,misc1:0,misc2:0},
 State{sprite:49,frame:8,tics:10,act:Act::DeathCry,next:693,misc1:0,misc2:0},
 State{sprite:49,frame:9,tics:10,act:Act::None,next:694,misc1:0,misc2:0},
 State{sprite:49,frame:10,tics:10,act:Act::None,next:695,misc1:0,misc2:0},
 State{sprite:49,frame:11,tics:10,act:Act::None,next:696,misc1:0,misc2:0},
 State{sprite:49,frame:12,tics:10,act:Act::BecomePassable,next:697,misc1:0,misc2:0},
 State{sprite:49,frame:13,tics:10,act:Act::None,next:698,misc1:0,misc2:0},
 State{sprite:49,frame:14,tics:10,act:Act::None,next:699,misc1:0,misc2:0},
 State{sprite:49,frame:15,tics:30,act:Act::None,next:700,misc1:0,misc2:0},
 State{sprite:49,frame:15,tics:-1,act:Act::LastBoss,next:0,misc1:0,misc2:0},
 State{sprite:50,frame:0,tics:10,act:Act::LookForATarget,next:701,misc1:0,misc2:0},
 State{sprite:50,frame:0,tics:3,act:Act::Chase,next:703,misc1:0,misc2:0},
 State{sprite:50,frame:0,tics:3,act:Act::Chase,next:704,misc1:0,misc2:0},
 State{sprite:50,frame:1,tics:3,act:Act::Chase,next:705,misc1:0,misc2:0},
 State{sprite:50,frame:1,tics:3,act:Act::Chase,next:706,misc1:0,misc2:0},
 State{sprite:50,frame:2,tics:3,act:Act::Chase,next:707,misc1:0,misc2:0},
 State{sprite:50,frame:2,tics:3,act:Act::Chase,next:702,misc1:0,misc2:0},
 State{sprite:50,frame:3,tics:5,act:Act::FaceTarget,next:709,misc1:0,misc2:0},
 State{sprite:50,frame:4,tics:5,act:Act::FaceTarget,next:710,misc1:0,misc2:0},
 State{sprite:50,frame:32773,tics:5,act:Act::FaceTarget,next:711,misc1:0,misc2:0},
 State{sprite:50,frame:32773,tics:0,act:Act::PainElementalAttack,next:702,misc1:0,misc2:0},
 State{sprite:50,frame:6,tics:6,act:Act::None,next:713,misc1:0,misc2:0},
 State{sprite:50,frame:6,tics:6,act:Act::PainSound,next:702,misc1:0,misc2:0},
 State{sprite:50,frame:32775,tics:8,act:Act::None,next:715,misc1:0,misc2:0},
 State{sprite:50,frame:32776,tics:8,act:Act::DeathCry,next:716,misc1:0,misc2:0},
 State{sprite:50,frame:32777,tics:8,act:Act::None,next:717,misc1:0,misc2:0},
 State{sprite:50,frame:32778,tics:8,act:Act::None,next:718,misc1:0,misc2:0},
 State{sprite:50,frame:32779,tics:8,act:Act::PainElementalDeath,next:719,misc1:0,misc2:0},
 State{sprite:50,frame:32780,tics:8,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:50,frame:12,tics:8,act:Act::None,next:721,misc1:0,misc2:0},
 State{sprite:50,frame:11,tics:8,act:Act::None,next:722,misc1:0,misc2:0},
 State{sprite:50,frame:10,tics:8,act:Act::None,next:723,misc1:0,misc2:0},
 State{sprite:50,frame:9,tics:8,act:Act::None,next:724,misc1:0,misc2:0},
 State{sprite:50,frame:8,tics:8,act:Act::None,next:725,misc1:0,misc2:0},
 State{sprite:50,frame:7,tics:8,act:Act::None,next:702,misc1:0,misc2:0},
 State{sprite:51,frame:0,tics:10,act:Act::LookForATarget,next:727,misc1:0,misc2:0},
 State{sprite:51,frame:1,tics:10,act:Act::LookForATarget,next:726,misc1:0,misc2:0},
 State{sprite:51,frame:0,tics:3,act:Act::Chase,next:729,misc1:0,misc2:0},
 State{sprite:51,frame:0,tics:3,act:Act::Chase,next:730,misc1:0,misc2:0},
 State{sprite:51,frame:1,tics:3,act:Act::Chase,next:731,misc1:0,misc2:0},
 State{sprite:51,frame:1,tics:3,act:Act::Chase,next:732,misc1:0,misc2:0},
 State{sprite:51,frame:2,tics:3,act:Act::Chase,next:733,misc1:0,misc2:0},
 State{sprite:51,frame:2,tics:3,act:Act::Chase,next:734,misc1:0,misc2:0},
 State{sprite:51,frame:3,tics:3,act:Act::Chase,next:735,misc1:0,misc2:0},
 State{sprite:51,frame:3,tics:3,act:Act::Chase,next:728,misc1:0,misc2:0},
 State{sprite:51,frame:4,tics:10,act:Act::FaceTarget,next:737,misc1:0,misc2:0},
 State{sprite:51,frame:5,tics:10,act:Act::FaceTarget,next:738,misc1:0,misc2:0},
 State{sprite:51,frame:32774,tics:4,act:Act::ChaingunnerShot,next:739,misc1:0,misc2:0},
 State{sprite:51,frame:5,tics:6,act:Act::FaceTarget,next:740,misc1:0,misc2:0},
 State{sprite:51,frame:32774,tics:4,act:Act::ChaingunnerShot,next:741,misc1:0,misc2:0},
 State{sprite:51,frame:5,tics:1,act:Act::ChaingunnerKeepsFiring,next:737,misc1:0,misc2:0},
 State{sprite:51,frame:7,tics:3,act:Act::None,next:743,misc1:0,misc2:0},
 State{sprite:51,frame:7,tics:3,act:Act::PainSound,next:728,misc1:0,misc2:0},
 State{sprite:51,frame:8,tics:5,act:Act::None,next:745,misc1:0,misc2:0},
 State{sprite:51,frame:9,tics:5,act:Act::DeathCry,next:746,misc1:0,misc2:0},
 State{sprite:51,frame:10,tics:5,act:Act::BecomePassable,next:747,misc1:0,misc2:0},
 State{sprite:51,frame:11,tics:5,act:Act::None,next:748,misc1:0,misc2:0},
 State{sprite:51,frame:12,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:51,frame:13,tics:5,act:Act::None,next:750,misc1:0,misc2:0},
 State{sprite:51,frame:14,tics:5,act:Act::GibSound,next:751,misc1:0,misc2:0},
 State{sprite:51,frame:15,tics:5,act:Act::BecomePassable,next:752,misc1:0,misc2:0},
 State{sprite:51,frame:16,tics:5,act:Act::None,next:753,misc1:0,misc2:0},
 State{sprite:51,frame:17,tics:5,act:Act::None,next:754,misc1:0,misc2:0},
 State{sprite:51,frame:18,tics:5,act:Act::None,next:755,misc1:0,misc2:0},
 State{sprite:51,frame:19,tics:5,act:Act::None,next:756,misc1:0,misc2:0},
 State{sprite:51,frame:20,tics:5,act:Act::None,next:757,misc1:0,misc2:0},
 State{sprite:51,frame:21,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:51,frame:12,tics:5,act:Act::None,next:759,misc1:0,misc2:0},
 State{sprite:51,frame:11,tics:5,act:Act::None,next:760,misc1:0,misc2:0},
 State{sprite:51,frame:10,tics:5,act:Act::None,next:761,misc1:0,misc2:0},
 State{sprite:51,frame:9,tics:5,act:Act::None,next:762,misc1:0,misc2:0},
 State{sprite:51,frame:8,tics:5,act:Act::None,next:728,misc1:0,misc2:0},
 State{sprite:52,frame:0,tics:-1,act:Act::None,next:763,misc1:0,misc2:0},
 State{sprite:52,frame:0,tics:6,act:Act::None,next:765,misc1:0,misc2:0},
 State{sprite:52,frame:1,tics:6,act:Act::None,next:766,misc1:0,misc2:0},
 State{sprite:52,frame:2,tics:6,act:Act::DeathCry,next:767,misc1:0,misc2:0},
 State{sprite:52,frame:3,tics:6,act:Act::None,next:768,misc1:0,misc2:0},
 State{sprite:52,frame:4,tics:6,act:Act::None,next:769,misc1:0,misc2:0},
 State{sprite:52,frame:5,tics:6,act:Act::None,next:770,misc1:0,misc2:0},
 State{sprite:52,frame:6,tics:6,act:Act::None,next:771,misc1:0,misc2:0},
 State{sprite:52,frame:7,tics:6,act:Act::None,next:772,misc1:0,misc2:0},
 State{sprite:52,frame:8,tics:6,act:Act::None,next:773,misc1:0,misc2:0},
 State{sprite:52,frame:9,tics:6,act:Act::None,next:774,misc1:0,misc2:0},
 State{sprite:52,frame:10,tics:6,act:Act::LastKeen,next:775,misc1:0,misc2:0},
 State{sprite:52,frame:11,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:52,frame:12,tics:4,act:Act::None,next:777,misc1:0,misc2:0},
 State{sprite:52,frame:12,tics:8,act:Act::PainSound,next:763,misc1:0,misc2:0},
 State{sprite:53,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:53,frame:1,tics:36,act:Act::IconPain,next:778,misc1:0,misc2:0},
 State{sprite:53,frame:0,tics:100,act:Act::IconDeathExplosions,next:781,misc1:0,misc2:0},
 State{sprite:53,frame:0,tics:10,act:Act::None,next:782,misc1:0,misc2:0},
 State{sprite:53,frame:0,tics:10,act:Act::None,next:783,misc1:0,misc2:0},
 State{sprite:53,frame:0,tics:-1,act:Act::IconEndsLevel,next:0,misc1:0,misc2:0},
 State{sprite:51,frame:0,tics:10,act:Act::LookForATarget,next:784,misc1:0,misc2:0},
 State{sprite:51,frame:0,tics:181,act:Act::IconWakes,next:786,misc1:0,misc2:0},
 State{sprite:51,frame:0,tics:150,act:Act::SpitCube,next:786,misc1:0,misc2:0},
 State{sprite:54,frame:32768,tics:3,act:Act::CubeFliesWithSound,next:788,misc1:0,misc2:0},
 State{sprite:54,frame:32769,tics:3,act:Act::CubeFlies,next:789,misc1:0,misc2:0},
 State{sprite:54,frame:32770,tics:3,act:Act::CubeFlies,next:790,misc1:0,misc2:0},
 State{sprite:54,frame:32771,tics:3,act:Act::CubeFlies,next:787,misc1:0,misc2:0},
 State{sprite:32,frame:32768,tics:4,act:Act::FireFollows,next:792,misc1:0,misc2:0},
 State{sprite:32,frame:32769,tics:4,act:Act::FireFollows,next:793,misc1:0,misc2:0},
 State{sprite:32,frame:32770,tics:4,act:Act::FireFollows,next:794,misc1:0,misc2:0},
 State{sprite:32,frame:32771,tics:4,act:Act::FireFollows,next:795,misc1:0,misc2:0},
 State{sprite:32,frame:32772,tics:4,act:Act::FireFollows,next:796,misc1:0,misc2:0},
 State{sprite:32,frame:32773,tics:4,act:Act::FireFollows,next:797,misc1:0,misc2:0},
 State{sprite:32,frame:32774,tics:4,act:Act::FireFollows,next:798,misc1:0,misc2:0},
 State{sprite:32,frame:32775,tics:4,act:Act::FireFollows,next:0,misc1:0,misc2:0},
 State{sprite:22,frame:32769,tics:10,act:Act::None,next:800,misc1:0,misc2:0},
 State{sprite:22,frame:32770,tics:10,act:Act::None,next:801,misc1:0,misc2:0},
 State{sprite:22,frame:32771,tics:10,act:Act::IconExplosionAgain,next:0,misc1:0,misc2:0},
 State{sprite:55,frame:0,tics:6,act:Act::None,next:803,misc1:0,misc2:0},
 State{sprite:55,frame:32769,tics:7,act:Act::None,next:802,misc1:0,misc2:0},
 State{sprite:56,frame:0,tics:6,act:Act::None,next:805,misc1:0,misc2:0},
 State{sprite:56,frame:32769,tics:6,act:Act::None,next:804,misc1:0,misc2:0},
 State{sprite:57,frame:0,tics:6,act:Act::None,next:807,misc1:0,misc2:0},
 State{sprite:57,frame:1,tics:6,act:Act::None,next:806,misc1:0,misc2:0},
 State{sprite:58,frame:32768,tics:5,act:Act::None,next:809,misc1:0,misc2:0},
 State{sprite:58,frame:32769,tics:5,act:Act::DeathCry,next:810,misc1:0,misc2:0},
 State{sprite:58,frame:32770,tics:5,act:Act::None,next:811,misc1:0,misc2:0},
 State{sprite:58,frame:32771,tics:10,act:Act::Explode,next:812,misc1:0,misc2:0},
 State{sprite:58,frame:32772,tics:10,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:59,frame:32768,tics:4,act:Act::None,next:814,misc1:0,misc2:0},
 State{sprite:59,frame:32769,tics:4,act:Act::None,next:815,misc1:0,misc2:0},
 State{sprite:59,frame:32770,tics:4,act:Act::None,next:813,misc1:0,misc2:0},
 State{sprite:60,frame:0,tics:6,act:Act::None,next:817,misc1:0,misc2:0},
 State{sprite:60,frame:1,tics:6,act:Act::None,next:818,misc1:0,misc2:0},
 State{sprite:60,frame:2,tics:6,act:Act::None,next:819,misc1:0,misc2:0},
 State{sprite:60,frame:3,tics:6,act:Act::None,next:820,misc1:0,misc2:0},
 State{sprite:60,frame:2,tics:6,act:Act::None,next:821,misc1:0,misc2:0},
 State{sprite:60,frame:1,tics:6,act:Act::None,next:816,misc1:0,misc2:0},
 State{sprite:61,frame:0,tics:6,act:Act::None,next:823,misc1:0,misc2:0},
 State{sprite:61,frame:1,tics:6,act:Act::None,next:824,misc1:0,misc2:0},
 State{sprite:61,frame:2,tics:6,act:Act::None,next:825,misc1:0,misc2:0},
 State{sprite:61,frame:3,tics:6,act:Act::None,next:826,misc1:0,misc2:0},
 State{sprite:61,frame:2,tics:6,act:Act::None,next:827,misc1:0,misc2:0},
 State{sprite:61,frame:1,tics:6,act:Act::None,next:822,misc1:0,misc2:0},
 State{sprite:62,frame:0,tics:10,act:Act::None,next:829,misc1:0,misc2:0},
 State{sprite:62,frame:32769,tics:10,act:Act::None,next:828,misc1:0,misc2:0},
 State{sprite:63,frame:0,tics:10,act:Act::None,next:831,misc1:0,misc2:0},
 State{sprite:63,frame:32769,tics:10,act:Act::None,next:830,misc1:0,misc2:0},
 State{sprite:64,frame:0,tics:10,act:Act::None,next:833,misc1:0,misc2:0},
 State{sprite:64,frame:32769,tics:10,act:Act::None,next:832,misc1:0,misc2:0},
 State{sprite:65,frame:0,tics:10,act:Act::None,next:835,misc1:0,misc2:0},
 State{sprite:65,frame:32769,tics:10,act:Act::None,next:834,misc1:0,misc2:0},
 State{sprite:66,frame:0,tics:10,act:Act::None,next:837,misc1:0,misc2:0},
 State{sprite:66,frame:32769,tics:10,act:Act::None,next:836,misc1:0,misc2:0},
 State{sprite:67,frame:0,tics:10,act:Act::None,next:839,misc1:0,misc2:0},
 State{sprite:67,frame:32769,tics:10,act:Act::None,next:838,misc1:0,misc2:0},
 State{sprite:68,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:69,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:70,frame:32768,tics:6,act:Act::None,next:843,misc1:0,misc2:0},
 State{sprite:70,frame:32769,tics:6,act:Act::None,next:844,misc1:0,misc2:0},
 State{sprite:70,frame:32770,tics:6,act:Act::None,next:845,misc1:0,misc2:0},
 State{sprite:70,frame:32771,tics:6,act:Act::None,next:846,misc1:0,misc2:0},
 State{sprite:70,frame:32770,tics:6,act:Act::None,next:847,misc1:0,misc2:0},
 State{sprite:70,frame:32769,tics:6,act:Act::None,next:842,misc1:0,misc2:0},
 State{sprite:71,frame:32768,tics:6,act:Act::None,next:849,misc1:0,misc2:0},
 State{sprite:71,frame:32769,tics:6,act:Act::None,next:850,misc1:0,misc2:0},
 State{sprite:71,frame:32770,tics:6,act:Act::None,next:851,misc1:0,misc2:0},
 State{sprite:71,frame:32771,tics:6,act:Act::None,next:848,misc1:0,misc2:0},
 State{sprite:72,frame:32768,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:73,frame:32768,tics:6,act:Act::None,next:854,misc1:0,misc2:0},
 State{sprite:73,frame:32769,tics:6,act:Act::None,next:855,misc1:0,misc2:0},
 State{sprite:73,frame:32770,tics:6,act:Act::None,next:856,misc1:0,misc2:0},
 State{sprite:73,frame:32771,tics:6,act:Act::None,next:853,misc1:0,misc2:0},
 State{sprite:74,frame:32768,tics:6,act:Act::None,next:858,misc1:0,misc2:0},
 State{sprite:74,frame:32769,tics:6,act:Act::None,next:859,misc1:0,misc2:0},
 State{sprite:74,frame:32770,tics:6,act:Act::None,next:860,misc1:0,misc2:0},
 State{sprite:74,frame:32771,tics:6,act:Act::None,next:857,misc1:0,misc2:0},
 State{sprite:75,frame:32768,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:76,frame:32768,tics:6,act:Act::None,next:863,misc1:0,misc2:0},
 State{sprite:76,frame:32769,tics:6,act:Act::None,next:864,misc1:0,misc2:0},
 State{sprite:76,frame:32770,tics:6,act:Act::None,next:865,misc1:0,misc2:0},
 State{sprite:76,frame:32771,tics:6,act:Act::None,next:866,misc1:0,misc2:0},
 State{sprite:76,frame:32770,tics:6,act:Act::None,next:867,misc1:0,misc2:0},
 State{sprite:76,frame:32769,tics:6,act:Act::None,next:862,misc1:0,misc2:0},
 State{sprite:77,frame:32768,tics:6,act:Act::None,next:869,misc1:0,misc2:0},
 State{sprite:77,frame:1,tics:6,act:Act::None,next:868,misc1:0,misc2:0},
 State{sprite:78,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:79,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:80,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:81,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:82,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:83,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:84,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:85,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:86,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:87,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:88,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:89,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:90,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:91,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:92,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:93,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:94,frame:32768,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:95,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:96,frame:0,tics:10,act:Act::None,next:889,misc1:0,misc2:0},
 State{sprite:96,frame:1,tics:15,act:Act::None,next:890,misc1:0,misc2:0},
 State{sprite:96,frame:2,tics:8,act:Act::None,next:891,misc1:0,misc2:0},
 State{sprite:96,frame:1,tics:6,act:Act::None,next:888,misc1:0,misc2:0},
 State{sprite:28,frame:13,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:28,frame:18,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:97,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:98,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:99,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:100,frame:32768,tics:6,act:Act::None,next:898,misc1:0,misc2:0},
 State{sprite:100,frame:32769,tics:6,act:Act::None,next:897,misc1:0,misc2:0},
 State{sprite:101,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:102,frame:0,tics:6,act:Act::None,next:901,misc1:0,misc2:0},
 State{sprite:102,frame:1,tics:8,act:Act::None,next:900,misc1:0,misc2:0},
 State{sprite:103,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:104,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:105,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:106,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:107,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:108,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:109,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:110,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:111,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:112,frame:32768,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:113,frame:32768,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:114,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:115,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:116,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:117,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:118,frame:32768,tics:6,act:Act::None,next:918,misc1:0,misc2:0},
 State{sprite:118,frame:32769,tics:6,act:Act::None,next:919,misc1:0,misc2:0},
 State{sprite:118,frame:32770,tics:6,act:Act::None,next:920,misc1:0,misc2:0},
 State{sprite:118,frame:32769,tics:6,act:Act::None,next:917,misc1:0,misc2:0},
 State{sprite:119,frame:32768,tics:6,act:Act::None,next:922,misc1:0,misc2:0},
 State{sprite:119,frame:32769,tics:6,act:Act::None,next:923,misc1:0,misc2:0},
 State{sprite:119,frame:32770,tics:6,act:Act::None,next:921,misc1:0,misc2:0},
 State{sprite:120,frame:0,tics:14,act:Act::None,next:925,misc1:0,misc2:0},
 State{sprite:120,frame:1,tics:14,act:Act::None,next:924,misc1:0,misc2:0},
 State{sprite:121,frame:32768,tics:4,act:Act::None,next:927,misc1:0,misc2:0},
 State{sprite:121,frame:32769,tics:4,act:Act::None,next:928,misc1:0,misc2:0},
 State{sprite:121,frame:32770,tics:4,act:Act::None,next:929,misc1:0,misc2:0},
 State{sprite:121,frame:32771,tics:4,act:Act::None,next:926,misc1:0,misc2:0},
 State{sprite:122,frame:32768,tics:4,act:Act::None,next:931,misc1:0,misc2:0},
 State{sprite:122,frame:32769,tics:4,act:Act::None,next:932,misc1:0,misc2:0},
 State{sprite:122,frame:32770,tics:4,act:Act::None,next:933,misc1:0,misc2:0},
 State{sprite:122,frame:32771,tics:4,act:Act::None,next:930,misc1:0,misc2:0},
 State{sprite:123,frame:32768,tics:4,act:Act::None,next:935,misc1:0,misc2:0},
 State{sprite:123,frame:32769,tics:4,act:Act::None,next:936,misc1:0,misc2:0},
 State{sprite:123,frame:32770,tics:4,act:Act::None,next:937,misc1:0,misc2:0},
 State{sprite:123,frame:32771,tics:4,act:Act::None,next:934,misc1:0,misc2:0},
 State{sprite:124,frame:32768,tics:4,act:Act::None,next:939,misc1:0,misc2:0},
 State{sprite:124,frame:32769,tics:4,act:Act::None,next:940,misc1:0,misc2:0},
 State{sprite:124,frame:32770,tics:4,act:Act::None,next:941,misc1:0,misc2:0},
 State{sprite:124,frame:32771,tics:4,act:Act::None,next:938,misc1:0,misc2:0},
 State{sprite:125,frame:32768,tics:4,act:Act::None,next:943,misc1:0,misc2:0},
 State{sprite:125,frame:32769,tics:4,act:Act::None,next:944,misc1:0,misc2:0},
 State{sprite:125,frame:32770,tics:4,act:Act::None,next:945,misc1:0,misc2:0},
 State{sprite:125,frame:32771,tics:4,act:Act::None,next:942,misc1:0,misc2:0},
 State{sprite:126,frame:32768,tics:4,act:Act::None,next:947,misc1:0,misc2:0},
 State{sprite:126,frame:32769,tics:4,act:Act::None,next:948,misc1:0,misc2:0},
 State{sprite:126,frame:32770,tics:4,act:Act::None,next:949,misc1:0,misc2:0},
 State{sprite:126,frame:32771,tics:4,act:Act::None,next:946,misc1:0,misc2:0},
 State{sprite:127,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:128,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:129,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:130,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:131,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:132,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:133,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:134,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:135,frame:0,tics:-1,act:Act::None,next:0,misc1:0,misc2:0},
 State{sprite:136,frame:32768,tics:4,act:Act::None,next:960,misc1:0,misc2:0},
 State{sprite:136,frame:32769,tics:4,act:Act::None,next:961,misc1:0,misc2:0},
 State{sprite:136,frame:32770,tics:4,act:Act::None,next:962,misc1:0,misc2:0},
 State{sprite:136,frame:32771,tics:4,act:Act::None,next:959,misc1:0,misc2:0},
 State{sprite:137,frame:32768,tics:4,act:Act::None,next:964,misc1:0,misc2:0},
 State{sprite:137,frame:32769,tics:4,act:Act::None,next:965,misc1:0,misc2:0},
 State{sprite:137,frame:32770,tics:4,act:Act::None,next:966,misc1:0,misc2:0},
 State{sprite:137,frame:32771,tics:4,act:Act::None,next:963,misc1:0,misc2:0},
];
#[derive(Clone,Copy,Debug)]
pub struct Info { pub label: &'static str, pub doomednum: i32, pub health: i32, pub speed: i32, pub radius: i32, pub height: i32, pub mass: i32, pub damage: i32, pub reaction: i32, pub painchance: i32, pub flags: u32, pub spawn: u16, pub see: u16, pub pain: u16, pub melee: u16, pub missile: u16, pub death: u16, pub gib: u16, pub raise: u16, pub seesound: u8, pub attacksound: u8, pub painsound: u8, pub deathsound: u8, pub activesound: u8 }
pub static INFO: [Info; 137] = [
 Info{label:"player",doomednum:-1,health:100,speed:0,radius:1048576,height:3670016,mass:100,damage:0,reaction:0,painchance:255,flags:0x2000c06,spawn:149,see:150,pain:156,melee:0,missile:154,death:158,gib:165,raise:0,seesound:0,attacksound:0,painsound:25,deathsound:57,activesound:0},
 Info{label:"zombieman",doomednum:3004,health:20,speed:8,radius:1310720,height:3670016,mass:100,damage:0,reaction:8,painchance:200,flags:0x400006,spawn:174,see:176,pain:187,melee:0,missile:184,death:189,gib:194,raise:203,seesound:36,attacksound:1,painsound:27,deathsound:59,activesound:75},
 Info{label:"shotgun guy",doomednum:9,health:30,speed:8,radius:1310720,height:3670016,mass:100,damage:0,reaction:8,painchance:170,flags:0x400006,spawn:207,see:209,pain:220,melee:0,missile:217,death:222,gib:227,raise:236,seesound:37,attacksound:0,painsound:27,deathsound:60,activesound:75},
 Info{label:"arch-vile",doomednum:64,health:700,speed:15,radius:1310720,height:3670016,mass:500,damage:0,reaction:8,painchance:10,flags:0x400006,spawn:241,see:243,pain:269,melee:0,missile:255,death:271,gib:0,raise:0,seesound:48,attacksound:0,painsound:28,deathsound:71,activesound:80},
 Info{label:"arch-vile fire",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:281,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"revenant",doomednum:66,health:300,speed:10,radius:1310720,height:3670016,mass:500,damage:0,reaction:8,painchance:100,flags:0x400006,spawn:321,see:323,pain:343,melee:335,missile:339,death:345,gib:0,raise:351,seesound:106,attacksound:0,painsound:27,deathsound:74,activesound:105},
 Info{label:"revenant missile",doomednum:-1,health:1000,speed:655360,radius:720896,height:524288,mass:100,damage:10,reaction:8,painchance:0,flags:0x10610,spawn:316,see:0,pain:0,melee:0,missile:0,death:318,gib:0,raise:0,seesound:107,attacksound:0,painsound:0,deathsound:82,activesound:0},
 Info{label:"smoke",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:311,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"mancubus",doomednum:67,health:600,speed:8,radius:3145728,height:4194304,mass:1000,damage:0,reaction:8,painchance:80,flags:0x400006,spawn:362,see:364,pain:386,melee:0,missile:376,death:388,gib:0,raise:398,seesound:49,attacksound:0,painsound:29,deathsound:100,activesound:75},
 Info{label:"mancubus shot",doomednum:-1,health:1000,speed:1310720,radius:393216,height:524288,mass:100,damage:8,reaction:8,painchance:0,flags:0x10610,spawn:357,see:0,pain:0,melee:0,missile:0,death:359,gib:0,raise:0,seesound:16,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"chaingunner",doomednum:65,health:70,speed:8,radius:1310720,height:3670016,mass:100,damage:0,reaction:8,painchance:170,flags:0x400006,spawn:406,see:408,pain:420,melee:0,missile:416,death:422,gib:429,raise:435,seesound:37,attacksound:0,painsound:27,deathsound:60,activesound:75},
 Info{label:"imp",doomednum:3001,health:60,speed:8,radius:1310720,height:3670016,mass:100,damage:0,reaction:8,painchance:200,flags:0x400006,spawn:442,see:444,pain:455,melee:452,missile:452,death:457,gib:462,raise:470,seesound:39,attacksound:0,painsound:27,deathsound:62,activesound:76},
 Info{label:"demon",doomednum:3002,health:150,speed:10,radius:1966080,height:3670016,mass:400,damage:0,reaction:8,painchance:180,flags:0x400006,spawn:475,see:477,pain:488,melee:485,missile:0,death:490,gib:0,raise:496,seesound:41,attacksound:52,painsound:26,deathsound:64,activesound:77},
 Info{label:"spectre",doomednum:58,health:150,speed:10,radius:1966080,height:3670016,mass:400,damage:0,reaction:8,painchance:180,flags:0x440006,spawn:475,see:477,pain:488,melee:485,missile:0,death:490,gib:0,raise:496,seesound:41,attacksound:52,painsound:26,deathsound:64,activesound:77},
 Info{label:"cacodemon",doomednum:3005,health:400,speed:8,radius:2031616,height:3670016,mass:400,damage:0,reaction:8,painchance:128,flags:0x404206,spawn:502,see:503,pain:507,melee:0,missile:504,death:510,gib:0,raise:516,seesound:42,attacksound:0,painsound:26,deathsound:65,activesound:77},
 Info{label:"baron",doomednum:3003,health:1000,speed:8,radius:1572864,height:4194304,mass:1000,damage:0,reaction:8,painchance:50,flags:0x400006,spawn:527,see:529,pain:540,melee:537,missile:537,death:542,gib:0,raise:549,seesound:43,attacksound:0,painsound:26,deathsound:67,activesound:77},
 Info{label:"baron shot",doomednum:-1,health:1000,speed:983040,radius:393216,height:524288,mass:100,damage:8,reaction:8,painchance:0,flags:0x10610,spawn:522,see:0,pain:0,melee:0,missile:0,death:524,gib:0,raise:0,seesound:16,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"hell knight",doomednum:69,health:500,speed:8,radius:1572864,height:4194304,mass:1000,damage:0,reaction:8,painchance:50,flags:0x400006,spawn:556,see:558,pain:569,melee:566,missile:566,death:571,gib:0,raise:578,seesound:47,attacksound:0,painsound:26,deathsound:72,activesound:77},
 Info{label:"lost soul",doomednum:3006,health:100,speed:8,radius:1048576,height:3670016,mass:50,damage:3,reaction:8,painchance:256,flags:0x4206,spawn:585,see:587,pain:593,melee:0,missile:589,death:595,gib:0,raise:0,seesound:0,attacksound:51,painsound:26,deathsound:17,activesound:77},
 Info{label:"spider mastermind",doomednum:7,health:3000,speed:12,radius:8388608,height:6553600,mass:1000,damage:0,reaction:8,painchance:40,flags:0x400006,spawn:601,see:603,pain:619,melee:0,missile:615,death:621,gib:0,raise:0,seesound:45,attacksound:2,painsound:26,deathsound:69,activesound:77},
 Info{label:"arachnotron",doomednum:68,health:500,speed:12,radius:4194304,height:4194304,mass:600,damage:0,reaction:8,painchance:128,flags:0x400006,spawn:632,see:634,pain:651,melee:0,missile:647,death:653,gib:0,raise:660,seesound:46,attacksound:0,painsound:26,deathsound:70,activesound:78},
 Info{label:"cyberdemon",doomednum:16,health:4000,speed:16,radius:2621440,height:7208960,mass:1000,damage:0,reaction:8,painchance:20,flags:0x400006,spawn:674,see:676,pain:690,melee:0,missile:684,death:691,gib:0,raise:0,seesound:44,attacksound:0,painsound:26,deathsound:68,activesound:77},
 Info{label:"pain elemental",doomednum:71,health:400,speed:8,radius:2031616,height:3670016,mass:400,damage:0,reaction:8,painchance:128,flags:0x404206,spawn:701,see:702,pain:712,melee:0,missile:708,death:714,gib:0,raise:720,seesound:50,attacksound:0,painsound:30,deathsound:73,activesound:77},
 Info{label:"SS soldier",doomednum:84,health:50,speed:8,radius:1310720,height:3670016,mass:100,damage:0,reaction:8,painchance:170,flags:0x400006,spawn:726,see:728,pain:742,melee:0,missile:736,death:744,gib:749,raise:758,seesound:101,attacksound:0,painsound:27,deathsound:102,activesound:75},
 Info{label:"Commander Keen",doomednum:72,health:100,speed:0,radius:1048576,height:4718592,mass:10000000,damage:0,reaction:8,painchance:256,flags:0x400306,spawn:763,see:0,pain:776,melee:0,missile:0,death:764,gib:0,raise:0,seesound:0,attacksound:0,painsound:103,deathsound:104,activesound:0},
 Info{label:"Icon of Sin",doomednum:88,health:250,speed:0,radius:1048576,height:1048576,mass:10000000,damage:0,reaction:8,painchance:255,flags:0x6,spawn:778,see:0,pain:779,melee:0,missile:0,death:780,gib:0,raise:0,seesound:0,attacksound:0,painsound:97,deathsound:98,activesound:0},
 Info{label:"cube spitter",doomednum:89,health:1000,speed:0,radius:1310720,height:2097152,mass:100,damage:0,reaction:8,painchance:0,flags:0x18,spawn:784,see:785,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"cube target",doomednum:87,health:1000,speed:0,radius:1310720,height:2097152,mass:100,damage:0,reaction:8,painchance:0,flags:0x18,spawn:0,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"spawn cube",doomednum:-1,health:1000,speed:655360,radius:393216,height:2097152,mass:100,damage:3,reaction:8,painchance:0,flags:0x11610,spawn:787,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:94,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"spawn fire",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:791,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"barrel",doomednum:2035,health:20,speed:0,radius:655360,height:2752512,mass:100,damage:0,reaction:8,painchance:0,flags:0x80006,spawn:806,see:0,pain:0,melee:0,missile:0,death:808,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:82,activesound:0},
 Info{label:"imp shot",doomednum:-1,health:1000,speed:655360,radius:393216,height:524288,mass:100,damage:3,reaction:8,painchance:0,flags:0x10610,spawn:97,see:0,pain:0,melee:0,missile:0,death:99,gib:0,raise:0,seesound:16,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"cacodemon shot",doomednum:-1,health:1000,speed:655360,radius:393216,height:524288,mass:100,damage:5,reaction:8,painchance:0,flags:0x10610,spawn:102,see:0,pain:0,melee:0,missile:0,death:104,gib:0,raise:0,seesound:16,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"rocket",doomednum:-1,health:1000,speed:1310720,radius:720896,height:524288,mass:100,damage:20,reaction:8,painchance:0,flags:0x10610,spawn:114,see:0,pain:0,melee:0,missile:0,death:127,gib:0,raise:0,seesound:14,attacksound:0,painsound:0,deathsound:82,activesound:0},
 Info{label:"plasma shot",doomednum:-1,health:1000,speed:1638400,radius:851968,height:524288,mass:100,damage:5,reaction:8,painchance:0,flags:0x10610,spawn:107,see:0,pain:0,melee:0,missile:0,death:109,gib:0,raise:0,seesound:8,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"BFG shot",doomednum:-1,health:1000,speed:1638400,radius:851968,height:524288,mass:100,damage:100,reaction:8,painchance:0,flags:0x10610,spawn:115,see:0,pain:0,melee:0,missile:0,death:117,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:15,activesound:0},
 Info{label:"arachnotron shot",doomednum:-1,health:1000,speed:1638400,radius:851968,height:524288,mass:100,damage:5,reaction:8,painchance:0,flags:0x10610,spawn:667,see:0,pain:0,melee:0,missile:0,death:669,gib:0,raise:0,seesound:8,attacksound:0,painsound:0,deathsound:17,activesound:0},
 Info{label:"bullet puff",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:93,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"blood",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x10,spawn:90,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"teleport fog",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:130,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"item fog",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:142,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"teleport destination",doomednum:14,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x18,spawn:0,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"BFG hit",doomednum:-1,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x210,spawn:123,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"green armor",doomednum:2018,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:802,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"blue armor",doomednum:2019,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:804,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"health bonus",doomednum:2014,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:816,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"armor bonus",doomednum:2015,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:822,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"blue keycard",doomednum:5,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2000001,spawn:828,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"red keycard",doomednum:13,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2000001,spawn:830,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"yellow keycard",doomednum:6,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2000001,spawn:832,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"yellow skull key",doomednum:39,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2000001,spawn:838,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"red skull key",doomednum:38,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2000001,spawn:836,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"blue skull key",doomednum:40,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2000001,spawn:834,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"stimpack",doomednum:2011,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:840,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"medikit",doomednum:2012,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:841,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"soulsphere",doomednum:2013,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:842,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"invulnerability",doomednum:2022,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:848,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"berserk pack",doomednum:2023,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:852,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"partial invisibility",doomednum:2024,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:853,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"radiation suit",doomednum:2025,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:861,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"computer map",doomednum:2026,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:862,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"light visor",doomednum:2045,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:868,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"megasphere",doomednum:83,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x800001,spawn:857,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"clip",doomednum:2007,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:870,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"box of bullets",doomednum:2048,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:871,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"rocket pickup",doomednum:2010,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:872,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"box of rockets",doomednum:2046,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:873,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"energy cell",doomednum:2047,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:874,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"cell pack",doomednum:17,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:875,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"shells",doomednum:2008,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:876,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"box of shells",doomednum:2049,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:877,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"backpack",doomednum:8,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:878,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"BFG pickup",doomednum:2006,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:879,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"chaingun pickup",doomednum:2002,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:880,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"chainsaw pickup",doomednum:2005,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:881,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"rocket launcher pickup",doomednum:2003,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:882,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"plasma rifle pickup",doomednum:2004,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:883,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"shotgun pickup",doomednum:2001,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:884,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"super shotgun pickup",doomednum:82,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x1,spawn:885,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tall tech lamp",doomednum:85,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:959,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"short tech lamp",doomednum:86,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:963,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"floor lamp",doomednum:2028,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:886,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tall green column",doomednum:30,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:907,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"short green column",doomednum:31,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:908,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tall red column",doomednum:32,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:909,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"short red column",doomednum:33,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:910,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"red column with skull",doomednum:37,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:913,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"green column with heart",doomednum:36,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:924,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"evil eye",doomednum:41,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:917,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"floating skulls",doomednum:42,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:921,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"burnt tree",doomednum:43,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:914,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tall blue torch",doomednum:44,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:926,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tall green torch",doomednum:45,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:930,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tall red torch",doomednum:46,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:934,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"short blue torch",doomednum:55,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:938,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"short green torch",doomednum:56,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:942,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"short red torch",doomednum:57,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:946,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"brown stump",doomednum:47,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:906,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"tech pillar",doomednum:48,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:916,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"candle",doomednum:34,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:911,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"candelabra",doomednum:35,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:912,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"twitching body",doomednum:49,health:1000,speed:0,radius:1048576,height:4456448,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:888,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging victim, arms out",doomednum:50,health:1000,speed:0,radius:1048576,height:5505024,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:902,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging victim, one leg",doomednum:51,health:1000,speed:0,radius:1048576,height:5505024,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:903,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging pair of legs",doomednum:52,health:1000,speed:0,radius:1048576,height:4456448,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:904,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging leg",doomednum:53,health:1000,speed:0,radius:1048576,height:3407872,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:905,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging victim, arms out, passable",doomednum:59,health:1000,speed:0,radius:1310720,height:5505024,mass:100,damage:0,reaction:8,painchance:0,flags:0x300,spawn:902,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging pair of legs, passable",doomednum:60,health:1000,speed:0,radius:1310720,height:4456448,mass:100,damage:0,reaction:8,painchance:0,flags:0x300,spawn:904,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging victim, one leg, passable",doomednum:61,health:1000,speed:0,radius:1310720,height:3407872,mass:100,damage:0,reaction:8,painchance:0,flags:0x300,spawn:903,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging leg, passable",doomednum:62,health:1000,speed:0,radius:1310720,height:3407872,mass:100,damage:0,reaction:8,painchance:0,flags:0x300,spawn:905,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"twitching body, passable",doomednum:63,health:1000,speed:0,radius:1310720,height:4456448,mass:100,damage:0,reaction:8,painchance:0,flags:0x300,spawn:888,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead cacodemon",doomednum:22,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:515,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead player",doomednum:15,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:164,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead zombieman",doomednum:18,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:193,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead demon",doomednum:21,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:495,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead lost soul",doomednum:23,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:600,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead imp",doomednum:20,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:461,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"dead shotgun guy",doomednum:19,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:226,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"bloody mess",doomednum:10,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:173,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"bloody mess 2",doomednum:12,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:173,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"skull shish kebab",doomednum:28,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:894,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"pool of blood and flesh",doomednum:24,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x0,spawn:895,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"skull on a pole",doomednum:27,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:896,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"skulls and candles",doomednum:29,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:897,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"impaled body",doomednum:25,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:899,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"twitching impaled body",doomednum:26,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:900,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"big brown tree",doomednum:54,health:1000,speed:0,radius:2097152,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:915,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"burning barrel",doomednum:70,health:1000,speed:0,radius:1048576,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x2,spawn:813,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging, no guts",doomednum:73,health:1000,speed:0,radius:1048576,height:5767168,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:950,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging, no guts or brain",doomednum:74,health:1000,speed:0,radius:1048576,height:5767168,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:951,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging torso, looking down",doomednum:75,health:1000,speed:0,radius:1048576,height:4194304,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:952,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging torso, open skull",doomednum:76,health:1000,speed:0,radius:1048576,height:4194304,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:953,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging torso, looking up",doomednum:77,health:1000,speed:0,radius:1048576,height:4194304,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:954,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"hanging torso, no brain",doomednum:78,health:1000,speed:0,radius:1048576,height:4194304,mass:100,damage:0,reaction:8,painchance:0,flags:0x302,spawn:955,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"pool of blood",doomednum:79,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x10,spawn:956,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"small pool of blood",doomednum:80,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x10,spawn:957,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
 Info{label:"pool of brains",doomednum:81,health:1000,speed:0,radius:1310720,height:1048576,mass:100,damage:0,reaction:8,painchance:0,flags:0x10,spawn:958,see:0,pain:0,melee:0,missile:0,death:0,gib:0,raise:0,seesound:0,attacksound:0,painsound:0,deathsound:0,activesound:0},
];
#[derive(Clone,Copy,Debug)]
pub struct Weapon { pub ammo: i32, pub up: u16, pub down: u16, pub ready: u16, pub atk: u16, pub flash: u16 }
pub static WEAPONS: [Weapon; 9] = [
 Weapon{ammo:5,up:4,down:3,ready:2,atk:5,flash:0},
 Weapon{ammo:0,up:12,down:11,ready:10,atk:13,flash:17},
 Weapon{ammo:1,up:20,down:19,ready:18,atk:21,flash:30},
 Weapon{ammo:0,up:51,down:50,ready:49,atk:52,flash:55},
 Weapon{ammo:3,up:59,down:58,ready:57,atk:60,flash:63},
 Weapon{ammo:2,up:76,down:75,ready:74,atk:77,flash:79},
 Weapon{ammo:2,up:83,down:82,ready:81,atk:84,flash:88},
 Weapon{ammo:5,up:70,down:69,ready:67,atk:71,flash:0},
 Weapon{ammo:1,up:34,down:33,ready:32,atk:35,flash:47},
];
pub static SFX: [(&str, i32); 109] = [("none",0),("pistol",64),("shotgn",64),("sgcock",64),("dshtgn",64),("dbopn",64),("dbcls",64),("dbload",64),("plasma",64),("bfg",64),("sawup",64),("sawidl",118),("sawful",64),("sawhit",64),("rlaunc",64),("rxplod",70),("firsht",70),("firxpl",70),("pstart",100),("pstop",100),("doropn",100),("dorcls",100),("stnmov",119),("swtchn",78),("swtchx",78),("plpain",96),("dmpain",96),("popain",96),("vipain",96),("mnpain",96),("pepain",96),("slop",78),("itemup",78),("wpnup",78),("oof",96),("telept",32),("posit1",98),("posit2",98),("posit3",98),("bgsit1",98),("bgsit2",98),("sgtsit",98),("cacsit",98),("brssit",94),("cybsit",92),("spisit",90),("bspsit",90),("kntsit",90),("vilsit",90),("mansit",90),("pesit",90),("sklatk",70),("sgtatk",70),("skepch",70),("vilatk",70),("claw",70),("skeswg",70),("pldeth",32),("pdiehi",32),("podth1",70),("podth2",70),("podth3",70),("bgdth1",70),("bgdth2",70),("sgtdth",70),("cacdth",70),("skldth",70),("brsdth",32),("cybdth",32),("spidth",32),("bspdth",32),("vildth",32),("kntdth",32),("pedth",32),("skedth",32),("posact",120),("bgact",120),("dmact",120),("bspact",100),("bspwlk",100),("vilact",100),("noway",78),("barexp",60),("punch",64),("hoof",70),("metal",70),("chgun",64),("tink",60),("bdopn",100),("bdcls",100),("itmbk",100),("flame",32),("flamst",32),("getpow",60),("bospit",70),("boscub",70),("bossit",70),("bospn",70),("bosdth",70),("manatk",70),("mandth",70),("sssit",70),("ssdth",70),("keenpn",70),("keendt",70),("skeact",70),("skesit",70),("skeatk",70),("radio",60)];
pub mod sfx {
 pub const NONE: i32 = 0;
 pub const PISTOL: i32 = 1;
 pub const SHOTGN: i32 = 2;
 pub const SGCOCK: i32 = 3;
 pub const DSHTGN: i32 = 4;
 pub const DBOPN: i32 = 5;
 pub const DBCLS: i32 = 6;
 pub const DBLOAD: i32 = 7;
 pub const PLASMA: i32 = 8;
 pub const BFG: i32 = 9;
 pub const SAWUP: i32 = 10;
 pub const SAWIDL: i32 = 11;
 pub const SAWFUL: i32 = 12;
 pub const SAWHIT: i32 = 13;
 pub const RLAUNC: i32 = 14;
 pub const RXPLOD: i32 = 15;
 pub const FIRSHT: i32 = 16;
 pub const FIRXPL: i32 = 17;
 pub const PSTART: i32 = 18;
 pub const PSTOP: i32 = 19;
 pub const DOROPN: i32 = 20;
 pub const DORCLS: i32 = 21;
 pub const STNMOV: i32 = 22;
 pub const SWTCHN: i32 = 23;
 pub const SWTCHX: i32 = 24;
 pub const PLPAIN: i32 = 25;
 pub const DMPAIN: i32 = 26;
 pub const POPAIN: i32 = 27;
 pub const VIPAIN: i32 = 28;
 pub const MNPAIN: i32 = 29;
 pub const PEPAIN: i32 = 30;
 pub const SLOP: i32 = 31;
 pub const ITEMUP: i32 = 32;
 pub const WPNUP: i32 = 33;
 pub const OOF: i32 = 34;
 pub const TELEPT: i32 = 35;
 pub const POSIT1: i32 = 36;
 pub const POSIT2: i32 = 37;
 pub const POSIT3: i32 = 38;
 pub const BGSIT1: i32 = 39;
 pub const BGSIT2: i32 = 40;
 pub const SGTSIT: i32 = 41;
 pub const CACSIT: i32 = 42;
 pub const BRSSIT: i32 = 43;
 pub const CYBSIT: i32 = 44;
 pub const SPISIT: i32 = 45;
 pub const BSPSIT: i32 = 46;
 pub const KNTSIT: i32 = 47;
 pub const VILSIT: i32 = 48;
 pub const MANSIT: i32 = 49;
 pub const PESIT: i32 = 50;
 pub const SKLATK: i32 = 51;
 pub const SGTATK: i32 = 52;
 pub const SKEPCH: i32 = 53;
 pub const VILATK: i32 = 54;
 pub const CLAW: i32 = 55;
 pub const SKESWG: i32 = 56;
 pub const PLDETH: i32 = 57;
 pub const PDIEHI: i32 = 58;
 pub const PODTH1: i32 = 59;
 pub const PODTH2: i32 = 60;
 pub const PODTH3: i32 = 61;
 pub const BGDTH1: i32 = 62;
 pub const BGDTH2: i32 = 63;
 pub const SGTDTH: i32 = 64;
 pub const CACDTH: i32 = 65;
 pub const SKLDTH: i32 = 66;
 pub const BRSDTH: i32 = 67;
 pub const CYBDTH: i32 = 68;
 pub const SPIDTH: i32 = 69;
 pub const BSPDTH: i32 = 70;
 pub const VILDTH: i32 = 71;
 pub const KNTDTH: i32 = 72;
 pub const PEDTH: i32 = 73;
 pub const SKEDTH: i32 = 74;
 pub const POSACT: i32 = 75;
 pub const BGACT: i32 = 76;
 pub const DMACT: i32 = 77;
 pub const BSPACT: i32 = 78;
 pub const BSPWLK: i32 = 79;
 pub const VILACT: i32 = 80;
 pub const NOWAY: i32 = 81;
 pub const BAREXP: i32 = 82;
 pub const PUNCH: i32 = 83;
 pub const HOOF: i32 = 84;
 pub const METAL: i32 = 85;
 pub const CHGUN: i32 = 86;
 pub const TINK: i32 = 87;
 pub const BDOPN: i32 = 88;
 pub const BDCLS: i32 = 89;
 pub const ITMBK: i32 = 90;
 pub const FLAME: i32 = 91;
 pub const FLAMST: i32 = 92;
 pub const GETPOW: i32 = 93;
 pub const BOSPIT: i32 = 94;
 pub const BOSCUB: i32 = 95;
 pub const BOSSIT: i32 = 96;
 pub const BOSPN: i32 = 97;
 pub const BOSDTH: i32 = 98;
 pub const MANATK: i32 = 99;
 pub const MANDTH: i32 = 100;
 pub const SSSIT: i32 = 101;
 pub const SSDTH: i32 = 102;
 pub const KEENPN: i32 = 103;
 pub const KEENDT: i32 = 104;
 pub const SKEACT: i32 = 105;
 pub const SKESIT: i32 = 106;
 pub const SKEATK: i32 = 107;
 pub const RADIO: i32 = 108;
}
pub static MUSIC: [&str; 68] = ["0","e1m1","e1m2","e1m3","e1m4","e1m5","e1m6","e1m7","e1m8","e1m9","e2m1","e2m2","e2m3","e2m4","e2m5","e2m6","e2m7","e2m8","e2m9","e3m1","e3m2","e3m3","e3m4","e3m5","e3m6","e3m7","e3m8","e3m9","inter","intro","bunny","victor","introa","runnin","stalks","countd","betwee","doom","the_da","shawn","ddtblu","in_cit","dead","stlks2","theda2","doom2","ddtbl2","runni2","dead2","stlks3","romero","shawn2","messag","count2","ddtbl3","ampie","theda3","adrian","messg2","romer2","tense","shawn3","openin","evil","ultima","read_m","dm2ttl","dm2int"];
pub mod mt { // object types
 pub const PLAYER: usize = 0;
 pub const ZOMBIEMAN: usize = 1;
 pub const SHOTGUN_GUY: usize = 2;
 pub const ARCH_VILE: usize = 3;
 pub const ARCH_VILE_FIRE: usize = 4;
 pub const REVENANT: usize = 5;
 pub const REVENANT_MISSILE: usize = 6;
 pub const SMOKE: usize = 7;
 pub const MANCUBUS: usize = 8;
 pub const MANCUBUS_SHOT: usize = 9;
 pub const CHAINGUNNER: usize = 10;
 pub const IMP: usize = 11;
 pub const DEMON: usize = 12;
 pub const SPECTRE: usize = 13;
 pub const CACODEMON: usize = 14;
 pub const BARON: usize = 15;
 pub const BARON_SHOT: usize = 16;
 pub const HELL_KNIGHT: usize = 17;
 pub const LOST_SOUL: usize = 18;
 pub const SPIDER_MASTERMIND: usize = 19;
 pub const ARACHNOTRON: usize = 20;
 pub const CYBERDEMON: usize = 21;
 pub const PAIN_ELEMENTAL: usize = 22;
 pub const SS_SOLDIER: usize = 23;
 pub const COMMANDER_KEEN: usize = 24;
 pub const ICON_OF_SIN: usize = 25;
 pub const CUBE_SPITTER: usize = 26;
 pub const CUBE_TARGET: usize = 27;
 pub const SPAWN_CUBE: usize = 28;
 pub const SPAWN_FIRE: usize = 29;
 pub const BARREL: usize = 30;
 pub const IMP_SHOT: usize = 31;
 pub const CACODEMON_SHOT: usize = 32;
 pub const ROCKET: usize = 33;
 pub const PLASMA_SHOT: usize = 34;
 pub const BFG_SHOT: usize = 35;
 pub const ARACHNOTRON_SHOT: usize = 36;
 pub const BULLET_PUFF: usize = 37;
 pub const BLOOD: usize = 38;
 pub const TELEPORT_FOG: usize = 39;
 pub const ITEM_FOG: usize = 40;
 pub const TELEPORT_DESTINATION: usize = 41;
 pub const BFG_HIT: usize = 42;
 pub const GREEN_ARMOR: usize = 43;
 pub const BLUE_ARMOR: usize = 44;
 pub const HEALTH_BONUS: usize = 45;
 pub const ARMOR_BONUS: usize = 46;
 pub const BLUE_KEYCARD: usize = 47;
 pub const RED_KEYCARD: usize = 48;
 pub const YELLOW_KEYCARD: usize = 49;
 pub const YELLOW_SKULL_KEY: usize = 50;
 pub const RED_SKULL_KEY: usize = 51;
 pub const BLUE_SKULL_KEY: usize = 52;
 pub const STIMPACK: usize = 53;
 pub const MEDIKIT: usize = 54;
 pub const SOULSPHERE: usize = 55;
 pub const INVULNERABILITY: usize = 56;
 pub const BERSERK_PACK: usize = 57;
 pub const PARTIAL_INVISIBILITY: usize = 58;
 pub const RADIATION_SUIT: usize = 59;
 pub const COMPUTER_MAP: usize = 60;
 pub const LIGHT_VISOR: usize = 61;
 pub const MEGASPHERE: usize = 62;
 pub const CLIP: usize = 63;
 pub const BOX_OF_BULLETS: usize = 64;
 pub const ROCKET_PICKUP: usize = 65;
 pub const BOX_OF_ROCKETS: usize = 66;
 pub const ENERGY_CELL: usize = 67;
 pub const CELL_PACK: usize = 68;
 pub const SHELLS: usize = 69;
 pub const BOX_OF_SHELLS: usize = 70;
 pub const BACKPACK: usize = 71;
 pub const BFG_PICKUP: usize = 72;
 pub const CHAINGUN_PICKUP: usize = 73;
 pub const CHAINSAW_PICKUP: usize = 74;
 pub const ROCKET_LAUNCHER_PICKUP: usize = 75;
 pub const PLASMA_RIFLE_PICKUP: usize = 76;
 pub const SHOTGUN_PICKUP: usize = 77;
 pub const SUPER_SHOTGUN_PICKUP: usize = 78;
 pub const TALL_TECH_LAMP: usize = 79;
 pub const SHORT_TECH_LAMP: usize = 80;
 pub const FLOOR_LAMP: usize = 81;
 pub const TALL_GREEN_COLUMN: usize = 82;
 pub const SHORT_GREEN_COLUMN: usize = 83;
 pub const TALL_RED_COLUMN: usize = 84;
 pub const SHORT_RED_COLUMN: usize = 85;
 pub const RED_COLUMN_WITH_SKULL: usize = 86;
 pub const GREEN_COLUMN_WITH_HEART: usize = 87;
 pub const EVIL_EYE: usize = 88;
 pub const FLOATING_SKULLS: usize = 89;
 pub const BURNT_TREE: usize = 90;
 pub const TALL_BLUE_TORCH: usize = 91;
 pub const TALL_GREEN_TORCH: usize = 92;
 pub const TALL_RED_TORCH: usize = 93;
 pub const SHORT_BLUE_TORCH: usize = 94;
 pub const SHORT_GREEN_TORCH: usize = 95;
 pub const SHORT_RED_TORCH: usize = 96;
 pub const BROWN_STUMP: usize = 97;
 pub const TECH_PILLAR: usize = 98;
 pub const CANDLE: usize = 99;
 pub const CANDELABRA: usize = 100;
 pub const TWITCHING_BODY: usize = 101;
 pub const HANGING_VICTIM_ARMS_OUT: usize = 102;
 pub const HANGING_VICTIM_ONE_LEG: usize = 103;
 pub const HANGING_PAIR_OF_LEGS: usize = 104;
 pub const HANGING_LEG: usize = 105;
 pub const HANGING_VICTIM_ARMS_OUT_PASSABLE: usize = 106;
 pub const HANGING_PAIR_OF_LEGS_PASSABLE: usize = 107;
 pub const HANGING_VICTIM_ONE_LEG_PASSABLE: usize = 108;
 pub const HANGING_LEG_PASSABLE: usize = 109;
 pub const TWITCHING_BODY_PASSABLE: usize = 110;
 pub const DEAD_CACODEMON: usize = 111;
 pub const DEAD_PLAYER: usize = 112;
 pub const DEAD_ZOMBIEMAN: usize = 113;
 pub const DEAD_DEMON: usize = 114;
 pub const DEAD_LOST_SOUL: usize = 115;
 pub const DEAD_IMP: usize = 116;
 pub const DEAD_SHOTGUN_GUY: usize = 117;
 pub const BLOODY_MESS: usize = 118;
 pub const BLOODY_MESS_2: usize = 119;
 pub const SKULL_SHISH_KEBAB: usize = 120;
 pub const POOL_OF_BLOOD_AND_FLESH: usize = 121;
 pub const SKULL_ON_A_POLE: usize = 122;
 pub const SKULLS_AND_CANDLES: usize = 123;
 pub const IMPALED_BODY: usize = 124;
 pub const TWITCHING_IMPALED_BODY: usize = 125;
 pub const BIG_BROWN_TREE: usize = 126;
 pub const BURNING_BARREL: usize = 127;
 pub const HANGING_NO_GUTS: usize = 128;
 pub const HANGING_NO_GUTS_OR_BRAIN: usize = 129;
 pub const HANGING_TORSO_LOOKING_DOWN: usize = 130;
 pub const HANGING_TORSO_OPEN_SKULL: usize = 131;
 pub const HANGING_TORSO_LOOKING_UP: usize = 132;
 pub const HANGING_TORSO_NO_BRAIN: usize = 133;
 pub const POOL_OF_BLOOD: usize = 134;
 pub const SMALL_POOL_OF_BLOOD: usize = 135;
 pub const POOL_OF_BRAINS: usize = 136;
}
pub mod st { // states
 pub const NONE: usize = 0;
 pub const FLASH_END: usize = 1;
 pub const FIST_READY: usize = 2;
 pub const FIST_LOWER: usize = 3;
 pub const FIST_RAISE: usize = 4;
 pub const FIST_FIRE_1: usize = 5;
 pub const FIST_FIRE_2: usize = 6;
 pub const FIST_FIRE_3: usize = 7;
 pub const FIST_FIRE_4: usize = 8;
 pub const FIST_FIRE_5: usize = 9;
 pub const PISTOL_READY: usize = 10;
 pub const PISTOL_LOWER: usize = 11;
 pub const PISTOL_RAISE: usize = 12;
 pub const PISTOL_FIRE_1: usize = 13;
 pub const PISTOL_FIRE_2: usize = 14;
 pub const PISTOL_FIRE_3: usize = 15;
 pub const PISTOL_FIRE_4: usize = 16;
 pub const PISTOL_FLASH: usize = 17;
 pub const SHOTGUN_READY: usize = 18;
 pub const SHOTGUN_LOWER: usize = 19;
 pub const SHOTGUN_RAISE: usize = 20;
 pub const SHOTGUN_FIRE_1: usize = 21;
 pub const SHOTGUN_FIRE_2: usize = 22;
 pub const SHOTGUN_FIRE_3: usize = 23;
 pub const SHOTGUN_FIRE_4: usize = 24;
 pub const SHOTGUN_FIRE_5: usize = 25;
 pub const SHOTGUN_FIRE_6: usize = 26;
 pub const SHOTGUN_FIRE_7: usize = 27;
 pub const SHOTGUN_FIRE_8: usize = 28;
 pub const SHOTGUN_FIRE_9: usize = 29;
 pub const SHOTGUN_FLASH_1: usize = 30;
 pub const SHOTGUN_FLASH_2: usize = 31;
 pub const SUPER_SHOTGUN_READY: usize = 32;
 pub const SUPER_SHOTGUN_LOWER: usize = 33;
 pub const SUPER_SHOTGUN_RAISE: usize = 34;
 pub const SUPER_SHOTGUN_FIRE_1: usize = 35;
 pub const SUPER_SHOTGUN_FIRE_2: usize = 36;
 pub const SUPER_SHOTGUN_FIRE_3: usize = 37;
 pub const SUPER_SHOTGUN_FIRE_4: usize = 38;
 pub const SUPER_SHOTGUN_FIRE_5: usize = 39;
 pub const SUPER_SHOTGUN_FIRE_6: usize = 40;
 pub const SUPER_SHOTGUN_FIRE_7: usize = 41;
 pub const SUPER_SHOTGUN_FIRE_8: usize = 42;
 pub const SUPER_SHOTGUN_FIRE_9: usize = 43;
 pub const SUPER_SHOTGUN_FIRE_10: usize = 44;
 pub const SUPER_SHOTGUN_UNUSED_1: usize = 45;
 pub const SUPER_SHOTGUN_UNUSED_2: usize = 46;
 pub const SUPER_SHOTGUN_FLASH_1: usize = 47;
 pub const SUPER_SHOTGUN_FLASH_2: usize = 48;
 pub const CHAINGUN_READY: usize = 49;
 pub const CHAINGUN_LOWER: usize = 50;
 pub const CHAINGUN_RAISE: usize = 51;
 pub const CHAINGUN_FIRE_1: usize = 52;
 pub const CHAINGUN_FIRE_2: usize = 53;
 pub const CHAINGUN_FIRE_3: usize = 54;
 pub const CHAINGUN_FLASH_1: usize = 55;
 pub const CHAINGUN_FLASH_2: usize = 56;
 pub const ROCKET_LAUNCHER_READY: usize = 57;
 pub const ROCKET_LAUNCHER_LOWER: usize = 58;
 pub const ROCKET_LAUNCHER_RAISE: usize = 59;
 pub const ROCKET_LAUNCHER_FIRE_1: usize = 60;
 pub const ROCKET_LAUNCHER_FIRE_2: usize = 61;
 pub const ROCKET_LAUNCHER_FIRE_3: usize = 62;
 pub const ROCKET_LAUNCHER_FLASH_1: usize = 63;
 pub const ROCKET_LAUNCHER_FLASH_2: usize = 64;
 pub const ROCKET_LAUNCHER_FLASH_3: usize = 65;
 pub const ROCKET_LAUNCHER_FLASH_4: usize = 66;
 pub const CHAINSAW_READY: usize = 67;
 pub const CHAINSAW_READY_2: usize = 68;
 pub const CHAINSAW_LOWER: usize = 69;
 pub const CHAINSAW_RAISE: usize = 70;
 pub const CHAINSAW_FIRE_1: usize = 71;
 pub const CHAINSAW_FIRE_2: usize = 72;
 pub const CHAINSAW_FIRE_3: usize = 73;
 pub const PLASMA_RIFLE_READY: usize = 74;
 pub const PLASMA_RIFLE_LOWER: usize = 75;
 pub const PLASMA_RIFLE_RAISE: usize = 76;
 pub const PLASMA_RIFLE_FIRE_1: usize = 77;
 pub const PLASMA_RIFLE_FIRE_2: usize = 78;
 pub const PLASMA_RIFLE_FLASH_1: usize = 79;
 pub const PLASMA_RIFLE_FLASH_2: usize = 80;
 pub const BFG_READY: usize = 81;
 pub const BFG_LOWER: usize = 82;
 pub const BFG_RAISE: usize = 83;
 pub const BFG_FIRE_1: usize = 84;
 pub const BFG_FIRE_2: usize = 85;
 pub const BFG_FIRE_3: usize = 86;
 pub const BFG_FIRE_4: usize = 87;
 pub const BFG_FLASH_1: usize = 88;
 pub const BFG_FLASH_2: usize = 89;
 pub const BLOOD_1: usize = 90;
 pub const BLOOD_2: usize = 91;
 pub const BLOOD_3: usize = 92;
 pub const BULLET_PUFF_1: usize = 93;
 pub const BULLET_PUFF_2: usize = 94;
 pub const BULLET_PUFF_3: usize = 95;
 pub const BULLET_PUFF_4: usize = 96;
 pub const IMP_SHOT_1: usize = 97;
 pub const IMP_SHOT_2: usize = 98;
 pub const IMP_SHOT_BURST_1: usize = 99;
 pub const IMP_SHOT_BURST_2: usize = 100;
 pub const IMP_SHOT_BURST_3: usize = 101;
 pub const CACODEMON_SHOT_1: usize = 102;
 pub const CACODEMON_SHOT_2: usize = 103;
 pub const CACODEMON_SHOT_BURST_1: usize = 104;
 pub const CACODEMON_SHOT_BURST_2: usize = 105;
 pub const CACODEMON_SHOT_BURST_3: usize = 106;
 pub const PLASMA_SHOT: usize = 107;
 pub const PLASMA_SHOT_2: usize = 108;
 pub const PLASMA_SHOT_BURST: usize = 109;
 pub const PLASMA_SHOT_BURST_2: usize = 110;
 pub const PLASMA_SHOT_BURST_3: usize = 111;
 pub const PLASMA_SHOT_BURST_4: usize = 112;
 pub const PLASMA_SHOT_BURST_5: usize = 113;
 pub const ROCKET: usize = 114;
 pub const BFG_SHOT: usize = 115;
 pub const BFG_SHOT_2: usize = 116;
 pub const BFG_SHOT_BURST: usize = 117;
 pub const BFG_SHOT_BURST_2: usize = 118;
 pub const BFG_SHOT_BURST_3: usize = 119;
 pub const BFG_SHOT_BURST_4: usize = 120;
 pub const BFG_SHOT_BURST_5: usize = 121;
 pub const BFG_SHOT_BURST_6: usize = 122;
 pub const BFG_HIT: usize = 123;
 pub const BFG_HIT_2: usize = 124;
 pub const BFG_HIT_3: usize = 125;
 pub const BFG_HIT_4: usize = 126;
 pub const ROCKET_BURST_1: usize = 127;
 pub const ROCKET_BURST_2: usize = 128;
 pub const ROCKET_BURST_3: usize = 129;
 pub const TELEPORT_FOG: usize = 130;
 pub const TELEPORT_FOG_01: usize = 131;
 pub const TELEPORT_FOG_02: usize = 132;
 pub const TELEPORT_FOG_2: usize = 133;
 pub const TELEPORT_FOG_3: usize = 134;
 pub const TELEPORT_FOG_4: usize = 135;
 pub const TELEPORT_FOG_5: usize = 136;
 pub const TELEPORT_FOG_6: usize = 137;
 pub const TELEPORT_FOG_7: usize = 138;
 pub const TELEPORT_FOG_8: usize = 139;
 pub const TELEPORT_FOG_9: usize = 140;
 pub const TELEPORT_FOG_10: usize = 141;
 pub const ITEM_FOG: usize = 142;
 pub const ITEM_FOG_01: usize = 143;
 pub const ITEM_FOG_02: usize = 144;
 pub const ITEM_FOG_2: usize = 145;
 pub const ITEM_FOG_3: usize = 146;
 pub const ITEM_FOG_4: usize = 147;
 pub const ITEM_FOG_5: usize = 148;
 pub const PLAYER: usize = 149;
 pub const PLAYER_CHASE_1: usize = 150;
 pub const PLAYER_CHASE_2: usize = 151;
 pub const PLAYER_CHASE_3: usize = 152;
 pub const PLAYER_CHASE_4: usize = 153;
 pub const PLAYER_ATTACK_1: usize = 154;
 pub const PLAYER_ATTACK_2: usize = 155;
 pub const PLAYER_PAIN: usize = 156;
 pub const PLAYER_PAIN_2: usize = 157;
 pub const PLAYER_DEATH_1: usize = 158;
 pub const PLAYER_DEATH_2: usize = 159;
 pub const PLAYER_DEATH_3: usize = 160;
 pub const PLAYER_DEATH_4: usize = 161;
 pub const PLAYER_DEATH_5: usize = 162;
 pub const PLAYER_DEATH_6: usize = 163;
 pub const PLAYER_DEATH_7: usize = 164;
 pub const PLAYER_GIBBED_1: usize = 165;
 pub const PLAYER_GIBBED_2: usize = 166;
 pub const PLAYER_GIBBED_3: usize = 167;
 pub const PLAYER_GIBBED_4: usize = 168;
 pub const PLAYER_GIBBED_5: usize = 169;
 pub const PLAYER_GIBBED_6: usize = 170;
 pub const PLAYER_GIBBED_7: usize = 171;
 pub const PLAYER_GIBBED_8: usize = 172;
 pub const PLAYER_GIBBED_9: usize = 173;
 pub const ZOMBIEMAN_IDLE: usize = 174;
 pub const ZOMBIEMAN_IDLE_2: usize = 175;
 pub const ZOMBIEMAN_CHASE_1: usize = 176;
 pub const ZOMBIEMAN_CHASE_2: usize = 177;
 pub const ZOMBIEMAN_CHASE_3: usize = 178;
 pub const ZOMBIEMAN_CHASE_4: usize = 179;
 pub const ZOMBIEMAN_CHASE_5: usize = 180;
 pub const ZOMBIEMAN_CHASE_6: usize = 181;
 pub const ZOMBIEMAN_CHASE_7: usize = 182;
 pub const ZOMBIEMAN_CHASE_8: usize = 183;
 pub const ZOMBIEMAN_ATTACK_1: usize = 184;
 pub const ZOMBIEMAN_ATTACK_2: usize = 185;
 pub const ZOMBIEMAN_ATTACK_3: usize = 186;
 pub const ZOMBIEMAN_PAIN: usize = 187;
 pub const ZOMBIEMAN_PAIN_2: usize = 188;
 pub const ZOMBIEMAN_DEATH_1: usize = 189;
 pub const ZOMBIEMAN_DEATH_2: usize = 190;
 pub const ZOMBIEMAN_DEATH_3: usize = 191;
 pub const ZOMBIEMAN_DEATH_4: usize = 192;
 pub const ZOMBIEMAN_DEATH_5: usize = 193;
 pub const ZOMBIEMAN_GIBBED_1: usize = 194;
 pub const ZOMBIEMAN_GIBBED_2: usize = 195;
 pub const ZOMBIEMAN_GIBBED_3: usize = 196;
 pub const ZOMBIEMAN_GIBBED_4: usize = 197;
 pub const ZOMBIEMAN_GIBBED_5: usize = 198;
 pub const ZOMBIEMAN_GIBBED_6: usize = 199;
 pub const ZOMBIEMAN_GIBBED_7: usize = 200;
 pub const ZOMBIEMAN_GIBBED_8: usize = 201;
 pub const ZOMBIEMAN_GIBBED_9: usize = 202;
 pub const ZOMBIEMAN_RAISE_1: usize = 203;
 pub const ZOMBIEMAN_RAISE_2: usize = 204;
 pub const ZOMBIEMAN_RAISE_3: usize = 205;
 pub const ZOMBIEMAN_RAISE_4: usize = 206;
 pub const SHOTGUN_GUY_IDLE: usize = 207;
 pub const SHOTGUN_GUY_IDLE_2: usize = 208;
 pub const SHOTGUN_GUY_CHASE_1: usize = 209;
 pub const SHOTGUN_GUY_CHASE_2: usize = 210;
 pub const SHOTGUN_GUY_CHASE_3: usize = 211;
 pub const SHOTGUN_GUY_CHASE_4: usize = 212;
 pub const SHOTGUN_GUY_CHASE_5: usize = 213;
 pub const SHOTGUN_GUY_CHASE_6: usize = 214;
 pub const SHOTGUN_GUY_CHASE_7: usize = 215;
 pub const SHOTGUN_GUY_CHASE_8: usize = 216;
 pub const SHOTGUN_GUY_ATTACK_1: usize = 217;
 pub const SHOTGUN_GUY_ATTACK_2: usize = 218;
 pub const SHOTGUN_GUY_ATTACK_3: usize = 219;
 pub const SHOTGUN_GUY_PAIN: usize = 220;
 pub const SHOTGUN_GUY_PAIN_2: usize = 221;
 pub const SHOTGUN_GUY_DEATH_1: usize = 222;
 pub const SHOTGUN_GUY_DEATH_2: usize = 223;
 pub const SHOTGUN_GUY_DEATH_3: usize = 224;
 pub const SHOTGUN_GUY_DEATH_4: usize = 225;
 pub const SHOTGUN_GUY_DEATH_5: usize = 226;
 pub const SHOTGUN_GUY_GIBBED_1: usize = 227;
 pub const SHOTGUN_GUY_GIBBED_2: usize = 228;
 pub const SHOTGUN_GUY_GIBBED_3: usize = 229;
 pub const SHOTGUN_GUY_GIBBED_4: usize = 230;
 pub const SHOTGUN_GUY_GIBBED_5: usize = 231;
 pub const SHOTGUN_GUY_GIBBED_6: usize = 232;
 pub const SHOTGUN_GUY_GIBBED_7: usize = 233;
 pub const SHOTGUN_GUY_GIBBED_8: usize = 234;
 pub const SHOTGUN_GUY_GIBBED_9: usize = 235;
 pub const SHOTGUN_GUY_RAISE_1: usize = 236;
 pub const SHOTGUN_GUY_RAISE_2: usize = 237;
 pub const SHOTGUN_GUY_RAISE_3: usize = 238;
 pub const SHOTGUN_GUY_RAISE_4: usize = 239;
 pub const SHOTGUN_GUY_RAISE_5: usize = 240;
 pub const ARCH_VILE_IDLE: usize = 241;
 pub const ARCH_VILE_IDLE_2: usize = 242;
 pub const ARCH_VILE_CHASE_1: usize = 243;
 pub const ARCH_VILE_CHASE_2: usize = 244;
 pub const ARCH_VILE_CHASE_3: usize = 245;
 pub const ARCH_VILE_CHASE_4: usize = 246;
 pub const ARCH_VILE_CHASE_5: usize = 247;
 pub const ARCH_VILE_CHASE_6: usize = 248;
 pub const ARCH_VILE_CHASE_7: usize = 249;
 pub const ARCH_VILE_CHASE_8: usize = 250;
 pub const ARCH_VILE_CHASE_9: usize = 251;
 pub const ARCH_VILE_CHASE_10: usize = 252;
 pub const ARCH_VILE_CHASE_11: usize = 253;
 pub const ARCH_VILE_CHASE_12: usize = 254;
 pub const ARCH_VILE_ATTACK_1: usize = 255;
 pub const ARCH_VILE_ATTACK_2: usize = 256;
 pub const ARCH_VILE_ATTACK_3: usize = 257;
 pub const ARCH_VILE_ATTACK_4: usize = 258;
 pub const ARCH_VILE_ATTACK_5: usize = 259;
 pub const ARCH_VILE_ATTACK_6: usize = 260;
 pub const ARCH_VILE_ATTACK_7: usize = 261;
 pub const ARCH_VILE_ATTACK_8: usize = 262;
 pub const ARCH_VILE_ATTACK_9: usize = 263;
 pub const ARCH_VILE_ATTACK_10: usize = 264;
 pub const ARCH_VILE_ATTACK_11: usize = 265;
 pub const ARCH_VILE_HEAL_1: usize = 266;
 pub const ARCH_VILE_HEAL_2: usize = 267;
 pub const ARCH_VILE_HEAL_3: usize = 268;
 pub const ARCH_VILE_PAIN: usize = 269;
 pub const ARCH_VILE_PAIN_2: usize = 270;
 pub const ARCH_VILE_DEATH_1: usize = 271;
 pub const ARCH_VILE_DEATH_2: usize = 272;
 pub const ARCH_VILE_DEATH_3: usize = 273;
 pub const ARCH_VILE_DEATH_4: usize = 274;
 pub const ARCH_VILE_DEATH_5: usize = 275;
 pub const ARCH_VILE_DEATH_6: usize = 276;
 pub const ARCH_VILE_DEATH_7: usize = 277;
 pub const ARCH_VILE_DEATH_8: usize = 278;
 pub const ARCH_VILE_DEATH_9: usize = 279;
 pub const ARCH_VILE_DEATH_10: usize = 280;
 pub const ARCH_VILE_FIRE_1: usize = 281;
 pub const ARCH_VILE_FIRE_2: usize = 282;
 pub const ARCH_VILE_FIRE_3: usize = 283;
 pub const ARCH_VILE_FIRE_4: usize = 284;
 pub const ARCH_VILE_FIRE_5: usize = 285;
 pub const ARCH_VILE_FIRE_6: usize = 286;
 pub const ARCH_VILE_FIRE_7: usize = 287;
 pub const ARCH_VILE_FIRE_8: usize = 288;
 pub const ARCH_VILE_FIRE_9: usize = 289;
 pub const ARCH_VILE_FIRE_10: usize = 290;
 pub const ARCH_VILE_FIRE_11: usize = 291;
 pub const ARCH_VILE_FIRE_12: usize = 292;
 pub const ARCH_VILE_FIRE_13: usize = 293;
 pub const ARCH_VILE_FIRE_14: usize = 294;
 pub const ARCH_VILE_FIRE_15: usize = 295;
 pub const ARCH_VILE_FIRE_16: usize = 296;
 pub const ARCH_VILE_FIRE_17: usize = 297;
 pub const ARCH_VILE_FIRE_18: usize = 298;
 pub const ARCH_VILE_FIRE_19: usize = 299;
 pub const ARCH_VILE_FIRE_20: usize = 300;
 pub const ARCH_VILE_FIRE_21: usize = 301;
 pub const ARCH_VILE_FIRE_22: usize = 302;
 pub const ARCH_VILE_FIRE_23: usize = 303;
 pub const ARCH_VILE_FIRE_24: usize = 304;
 pub const ARCH_VILE_FIRE_25: usize = 305;
 pub const ARCH_VILE_FIRE_26: usize = 306;
 pub const ARCH_VILE_FIRE_27: usize = 307;
 pub const ARCH_VILE_FIRE_28: usize = 308;
 pub const ARCH_VILE_FIRE_29: usize = 309;
 pub const ARCH_VILE_FIRE_30: usize = 310;
 pub const SMOKE_1: usize = 311;
 pub const SMOKE_2: usize = 312;
 pub const SMOKE_3: usize = 313;
 pub const SMOKE_4: usize = 314;
 pub const SMOKE_5: usize = 315;
 pub const REVENANT_MISSILE: usize = 316;
 pub const REVENANT_MISSILE_2: usize = 317;
 pub const REVENANT_MISSILE_BURST_1: usize = 318;
 pub const REVENANT_MISSILE_BURST_2: usize = 319;
 pub const REVENANT_MISSILE_BURST_3: usize = 320;
 pub const REVENANT_IDLE: usize = 321;
 pub const REVENANT_IDLE_2: usize = 322;
 pub const REVENANT_CHASE_1: usize = 323;
 pub const REVENANT_CHASE_2: usize = 324;
 pub const REVENANT_CHASE_3: usize = 325;
 pub const REVENANT_CHASE_4: usize = 326;
 pub const REVENANT_CHASE_5: usize = 327;
 pub const REVENANT_CHASE_6: usize = 328;
 pub const REVENANT_CHASE_7: usize = 329;
 pub const REVENANT_CHASE_8: usize = 330;
 pub const REVENANT_CHASE_9: usize = 331;
 pub const REVENANT_CHASE_10: usize = 332;
 pub const REVENANT_CHASE_11: usize = 333;
 pub const REVENANT_CHASE_12: usize = 334;
 pub const REVENANT_PUNCH_1: usize = 335;
 pub const REVENANT_PUNCH_2: usize = 336;
 pub const REVENANT_PUNCH_3: usize = 337;
 pub const REVENANT_PUNCH_4: usize = 338;
 pub const REVENANT_LAUNCH_1: usize = 339;
 pub const REVENANT_LAUNCH_2: usize = 340;
 pub const REVENANT_LAUNCH_3: usize = 341;
 pub const REVENANT_LAUNCH_4: usize = 342;
 pub const REVENANT_PAIN: usize = 343;
 pub const REVENANT_PAIN_2: usize = 344;
 pub const REVENANT_DEATH_1: usize = 345;
 pub const REVENANT_DEATH_2: usize = 346;
 pub const REVENANT_DEATH_3: usize = 347;
 pub const REVENANT_DEATH_4: usize = 348;
 pub const REVENANT_DEATH_5: usize = 349;
 pub const REVENANT_DEATH_6: usize = 350;
 pub const REVENANT_RAISE_1: usize = 351;
 pub const REVENANT_RAISE_2: usize = 352;
 pub const REVENANT_RAISE_3: usize = 353;
 pub const REVENANT_RAISE_4: usize = 354;
 pub const REVENANT_RAISE_5: usize = 355;
 pub const REVENANT_RAISE_6: usize = 356;
 pub const MANCUBUS_SHOT_1: usize = 357;
 pub const MANCUBUS_SHOT_2: usize = 358;
 pub const MANCUBUS_SHOT_BURST_1: usize = 359;
 pub const MANCUBUS_SHOT_BURST_2: usize = 360;
 pub const MANCUBUS_SHOT_BURST_3: usize = 361;
 pub const MANCUBUS_IDLE: usize = 362;
 pub const MANCUBUS_IDLE_2: usize = 363;
 pub const MANCUBUS_CHASE_1: usize = 364;
 pub const MANCUBUS_CHASE_2: usize = 365;
 pub const MANCUBUS_CHASE_3: usize = 366;
 pub const MANCUBUS_CHASE_4: usize = 367;
 pub const MANCUBUS_CHASE_5: usize = 368;
 pub const MANCUBUS_CHASE_6: usize = 369;
 pub const MANCUBUS_CHASE_7: usize = 370;
 pub const MANCUBUS_CHASE_8: usize = 371;
 pub const MANCUBUS_CHASE_9: usize = 372;
 pub const MANCUBUS_CHASE_10: usize = 373;
 pub const MANCUBUS_CHASE_11: usize = 374;
 pub const MANCUBUS_CHASE_12: usize = 375;
 pub const MANCUBUS_ATTACK_1: usize = 376;
 pub const MANCUBUS_ATTACK_2: usize = 377;
 pub const MANCUBUS_ATTACK_3: usize = 378;
 pub const MANCUBUS_ATTACK_4: usize = 379;
 pub const MANCUBUS_ATTACK_5: usize = 380;
 pub const MANCUBUS_ATTACK_6: usize = 381;
 pub const MANCUBUS_ATTACK_7: usize = 382;
 pub const MANCUBUS_ATTACK_8: usize = 383;
 pub const MANCUBUS_ATTACK_9: usize = 384;
 pub const MANCUBUS_ATTACK_10: usize = 385;
 pub const MANCUBUS_PAIN: usize = 386;
 pub const MANCUBUS_PAIN_2: usize = 387;
 pub const MANCUBUS_DEATH_1: usize = 388;
 pub const MANCUBUS_DEATH_2: usize = 389;
 pub const MANCUBUS_DEATH_3: usize = 390;
 pub const MANCUBUS_DEATH_4: usize = 391;
 pub const MANCUBUS_DEATH_5: usize = 392;
 pub const MANCUBUS_DEATH_6: usize = 393;
 pub const MANCUBUS_DEATH_7: usize = 394;
 pub const MANCUBUS_DEATH_8: usize = 395;
 pub const MANCUBUS_DEATH_9: usize = 396;
 pub const MANCUBUS_DEATH_10: usize = 397;
 pub const MANCUBUS_RAISE_1: usize = 398;
 pub const MANCUBUS_RAISE_2: usize = 399;
 pub const MANCUBUS_RAISE_3: usize = 400;
 pub const MANCUBUS_RAISE_4: usize = 401;
 pub const MANCUBUS_RAISE_5: usize = 402;
 pub const MANCUBUS_RAISE_6: usize = 403;
 pub const MANCUBUS_RAISE_7: usize = 404;
 pub const MANCUBUS_RAISE_8: usize = 405;
 pub const CHAINGUNNER_IDLE: usize = 406;
 pub const CHAINGUNNER_IDLE_2: usize = 407;
 pub const CHAINGUNNER_CHASE_1: usize = 408;
 pub const CHAINGUNNER_CHASE_2: usize = 409;
 pub const CHAINGUNNER_CHASE_3: usize = 410;
 pub const CHAINGUNNER_CHASE_4: usize = 411;
 pub const CHAINGUNNER_CHASE_5: usize = 412;
 pub const CHAINGUNNER_CHASE_6: usize = 413;
 pub const CHAINGUNNER_CHASE_7: usize = 414;
 pub const CHAINGUNNER_CHASE_8: usize = 415;
 pub const CHAINGUNNER_ATTACK_1: usize = 416;
 pub const CHAINGUNNER_ATTACK_2: usize = 417;
 pub const CHAINGUNNER_ATTACK_3: usize = 418;
 pub const CHAINGUNNER_ATTACK_4: usize = 419;
 pub const CHAINGUNNER_PAIN: usize = 420;
 pub const CHAINGUNNER_PAIN_2: usize = 421;
 pub const CHAINGUNNER_DEATH_1: usize = 422;
 pub const CHAINGUNNER_DEATH_2: usize = 423;
 pub const CHAINGUNNER_DEATH_3: usize = 424;
 pub const CHAINGUNNER_DEATH_4: usize = 425;
 pub const CHAINGUNNER_DEATH_5: usize = 426;
 pub const CHAINGUNNER_DEATH_6: usize = 427;
 pub const CHAINGUNNER_DEATH_7: usize = 428;
 pub const CHAINGUNNER_GIBBED_1: usize = 429;
 pub const CHAINGUNNER_GIBBED_2: usize = 430;
 pub const CHAINGUNNER_GIBBED_3: usize = 431;
 pub const CHAINGUNNER_GIBBED_4: usize = 432;
 pub const CHAINGUNNER_GIBBED_5: usize = 433;
 pub const CHAINGUNNER_GIBBED_6: usize = 434;
 pub const CHAINGUNNER_RAISE_1: usize = 435;
 pub const CHAINGUNNER_RAISE_2: usize = 436;
 pub const CHAINGUNNER_RAISE_3: usize = 437;
 pub const CHAINGUNNER_RAISE_4: usize = 438;
 pub const CHAINGUNNER_RAISE_5: usize = 439;
 pub const CHAINGUNNER_RAISE_6: usize = 440;
 pub const CHAINGUNNER_RAISE_7: usize = 441;
 pub const IMP_IDLE: usize = 442;
 pub const IMP_IDLE_2: usize = 443;
 pub const IMP_CHASE_1: usize = 444;
 pub const IMP_CHASE_2: usize = 445;
 pub const IMP_CHASE_3: usize = 446;
 pub const IMP_CHASE_4: usize = 447;
 pub const IMP_CHASE_5: usize = 448;
 pub const IMP_CHASE_6: usize = 449;
 pub const IMP_CHASE_7: usize = 450;
 pub const IMP_CHASE_8: usize = 451;
 pub const IMP_ATTACK_1: usize = 452;
 pub const IMP_ATTACK_2: usize = 453;
 pub const IMP_ATTACK_3: usize = 454;
 pub const IMP_PAIN: usize = 455;
 pub const IMP_PAIN_2: usize = 456;
 pub const IMP_DEATH_1: usize = 457;
 pub const IMP_DEATH_2: usize = 458;
 pub const IMP_DEATH_3: usize = 459;
 pub const IMP_DEATH_4: usize = 460;
 pub const IMP_DEATH_5: usize = 461;
 pub const IMP_GIBBED_1: usize = 462;
 pub const IMP_GIBBED_2: usize = 463;
 pub const IMP_GIBBED_3: usize = 464;
 pub const IMP_GIBBED_4: usize = 465;
 pub const IMP_GIBBED_5: usize = 466;
 pub const IMP_GIBBED_6: usize = 467;
 pub const IMP_GIBBED_7: usize = 468;
 pub const IMP_GIBBED_8: usize = 469;
 pub const IMP_RAISE_1: usize = 470;
 pub const IMP_RAISE_2: usize = 471;
 pub const IMP_RAISE_3: usize = 472;
 pub const IMP_RAISE_4: usize = 473;
 pub const IMP_RAISE_5: usize = 474;
 pub const DEMON_IDLE: usize = 475;
 pub const DEMON_IDLE_2: usize = 476;
 pub const DEMON_CHASE_1: usize = 477;
 pub const DEMON_CHASE_2: usize = 478;
 pub const DEMON_CHASE_3: usize = 479;
 pub const DEMON_CHASE_4: usize = 480;
 pub const DEMON_CHASE_5: usize = 481;
 pub const DEMON_CHASE_6: usize = 482;
 pub const DEMON_CHASE_7: usize = 483;
 pub const DEMON_CHASE_8: usize = 484;
 pub const DEMON_ATTACK_1: usize = 485;
 pub const DEMON_ATTACK_2: usize = 486;
 pub const DEMON_ATTACK_3: usize = 487;
 pub const DEMON_PAIN: usize = 488;
 pub const DEMON_PAIN_2: usize = 489;
 pub const DEMON_DEATH_1: usize = 490;
 pub const DEMON_DEATH_2: usize = 491;
 pub const DEMON_DEATH_3: usize = 492;
 pub const DEMON_DEATH_4: usize = 493;
 pub const DEMON_DEATH_5: usize = 494;
 pub const DEMON_DEATH_6: usize = 495;
 pub const DEMON_RAISE_1: usize = 496;
 pub const DEMON_RAISE_2: usize = 497;
 pub const DEMON_RAISE_3: usize = 498;
 pub const DEMON_RAISE_4: usize = 499;
 pub const DEMON_RAISE_5: usize = 500;
 pub const DEMON_RAISE_6: usize = 501;
 pub const CACODEMON_IDLE: usize = 502;
 pub const CACODEMON_CHASE_1: usize = 503;
 pub const CACODEMON_ATTACK_1: usize = 504;
 pub const CACODEMON_ATTACK_2: usize = 505;
 pub const CACODEMON_ATTACK_3: usize = 506;
 pub const CACODEMON_PAIN: usize = 507;
 pub const CACODEMON_PAIN_2: usize = 508;
 pub const CACODEMON_PAIN_3: usize = 509;
 pub const CACODEMON_DEATH_1: usize = 510;
 pub const CACODEMON_DEATH_2: usize = 511;
 pub const CACODEMON_DEATH_3: usize = 512;
 pub const CACODEMON_DEATH_4: usize = 513;
 pub const CACODEMON_DEATH_5: usize = 514;
 pub const CACODEMON_DEATH_6: usize = 515;
 pub const CACODEMON_RAISE_1: usize = 516;
 pub const CACODEMON_RAISE_2: usize = 517;
 pub const CACODEMON_RAISE_3: usize = 518;
 pub const CACODEMON_RAISE_4: usize = 519;
 pub const CACODEMON_RAISE_5: usize = 520;
 pub const CACODEMON_RAISE_6: usize = 521;
 pub const BARON_SHOT_1: usize = 522;
 pub const BARON_SHOT_2: usize = 523;
 pub const BARON_SHOT_BURST_1: usize = 524;
 pub const BARON_SHOT_BURST_2: usize = 525;
 pub const BARON_SHOT_BURST_3: usize = 526;
 pub const BARON_IDLE: usize = 527;
 pub const BARON_IDLE_2: usize = 528;
 pub const BARON_CHASE_1: usize = 529;
 pub const BARON_CHASE_2: usize = 530;
 pub const BARON_CHASE_3: usize = 531;
 pub const BARON_CHASE_4: usize = 532;
 pub const BARON_CHASE_5: usize = 533;
 pub const BARON_CHASE_6: usize = 534;
 pub const BARON_CHASE_7: usize = 535;
 pub const BARON_CHASE_8: usize = 536;
 pub const BARON_ATTACK_1: usize = 537;
 pub const BARON_ATTACK_2: usize = 538;
 pub const BARON_ATTACK_3: usize = 539;
 pub const BARON_PAIN: usize = 540;
 pub const BARON_PAIN_2: usize = 541;
 pub const BARON_DEATH_1: usize = 542;
 pub const BARON_DEATH_2: usize = 543;
 pub const BARON_DEATH_3: usize = 544;
 pub const BARON_DEATH_4: usize = 545;
 pub const BARON_DEATH_5: usize = 546;
 pub const BARON_DEATH_6: usize = 547;
 pub const BARON_DEATH_7: usize = 548;
 pub const BARON_RAISE_1: usize = 549;
 pub const BARON_RAISE_2: usize = 550;
 pub const BARON_RAISE_3: usize = 551;
 pub const BARON_RAISE_4: usize = 552;
 pub const BARON_RAISE_5: usize = 553;
 pub const BARON_RAISE_6: usize = 554;
 pub const BARON_RAISE_7: usize = 555;
 pub const HELL_KNIGHT_IDLE: usize = 556;
 pub const HELL_KNIGHT_IDLE_2: usize = 557;
 pub const HELL_KNIGHT_CHASE_1: usize = 558;
 pub const HELL_KNIGHT_CHASE_2: usize = 559;
 pub const HELL_KNIGHT_CHASE_3: usize = 560;
 pub const HELL_KNIGHT_CHASE_4: usize = 561;
 pub const HELL_KNIGHT_CHASE_5: usize = 562;
 pub const HELL_KNIGHT_CHASE_6: usize = 563;
 pub const HELL_KNIGHT_CHASE_7: usize = 564;
 pub const HELL_KNIGHT_CHASE_8: usize = 565;
 pub const HELL_KNIGHT_ATTACK_1: usize = 566;
 pub const HELL_KNIGHT_ATTACK_2: usize = 567;
 pub const HELL_KNIGHT_ATTACK_3: usize = 568;
 pub const HELL_KNIGHT_PAIN: usize = 569;
 pub const HELL_KNIGHT_PAIN_2: usize = 570;
 pub const HELL_KNIGHT_DEATH_1: usize = 571;
 pub const HELL_KNIGHT_DEATH_2: usize = 572;
 pub const HELL_KNIGHT_DEATH_3: usize = 573;
 pub const HELL_KNIGHT_DEATH_4: usize = 574;
 pub const HELL_KNIGHT_DEATH_5: usize = 575;
 pub const HELL_KNIGHT_DEATH_6: usize = 576;
 pub const HELL_KNIGHT_DEATH_7: usize = 577;
 pub const HELL_KNIGHT_RAISE_1: usize = 578;
 pub const HELL_KNIGHT_RAISE_2: usize = 579;
 pub const HELL_KNIGHT_RAISE_3: usize = 580;
 pub const HELL_KNIGHT_RAISE_4: usize = 581;
 pub const HELL_KNIGHT_RAISE_5: usize = 582;
 pub const HELL_KNIGHT_RAISE_6: usize = 583;
 pub const HELL_KNIGHT_RAISE_7: usize = 584;
 pub const LOST_SOUL_IDLE: usize = 585;
 pub const LOST_SOUL_IDLE_2: usize = 586;
 pub const LOST_SOUL_CHASE_1: usize = 587;
 pub const LOST_SOUL_CHASE_2: usize = 588;
 pub const LOST_SOUL_ATTACK_1: usize = 589;
 pub const LOST_SOUL_ATTACK_2: usize = 590;
 pub const LOST_SOUL_ATTACK_3: usize = 591;
 pub const LOST_SOUL_ATTACK_4: usize = 592;
 pub const LOST_SOUL_PAIN: usize = 593;
 pub const LOST_SOUL_PAIN_2: usize = 594;
 pub const LOST_SOUL_DEATH_1: usize = 595;
 pub const LOST_SOUL_DEATH_2: usize = 596;
 pub const LOST_SOUL_DEATH_3: usize = 597;
 pub const LOST_SOUL_DEATH_4: usize = 598;
 pub const LOST_SOUL_DEATH_5: usize = 599;
 pub const LOST_SOUL_DEATH_6: usize = 600;
 pub const SPIDER_MASTERMIND_IDLE: usize = 601;
 pub const SPIDER_MASTERMIND_IDLE_2: usize = 602;
 pub const SPIDER_MASTERMIND_CHASE_1: usize = 603;
 pub const SPIDER_MASTERMIND_CHASE_2: usize = 604;
 pub const SPIDER_MASTERMIND_CHASE_3: usize = 605;
 pub const SPIDER_MASTERMIND_CHASE_4: usize = 606;
 pub const SPIDER_MASTERMIND_CHASE_5: usize = 607;
 pub const SPIDER_MASTERMIND_CHASE_6: usize = 608;
 pub const SPIDER_MASTERMIND_CHASE_7: usize = 609;
 pub const SPIDER_MASTERMIND_CHASE_8: usize = 610;
 pub const SPIDER_MASTERMIND_CHASE_9: usize = 611;
 pub const SPIDER_MASTERMIND_CHASE_10: usize = 612;
 pub const SPIDER_MASTERMIND_CHASE_11: usize = 613;
 pub const SPIDER_MASTERMIND_CHASE_12: usize = 614;
 pub const SPIDER_MASTERMIND_ATTACK_1: usize = 615;
 pub const SPIDER_MASTERMIND_ATTACK_2: usize = 616;
 pub const SPIDER_MASTERMIND_ATTACK_3: usize = 617;
 pub const SPIDER_MASTERMIND_ATTACK_4: usize = 618;
 pub const SPIDER_MASTERMIND_PAIN: usize = 619;
 pub const SPIDER_MASTERMIND_PAIN_2: usize = 620;
 pub const SPIDER_MASTERMIND_DEATH_1: usize = 621;
 pub const SPIDER_MASTERMIND_DEATH_2: usize = 622;
 pub const SPIDER_MASTERMIND_DEATH_3: usize = 623;
 pub const SPIDER_MASTERMIND_DEATH_4: usize = 624;
 pub const SPIDER_MASTERMIND_DEATH_5: usize = 625;
 pub const SPIDER_MASTERMIND_DEATH_6: usize = 626;
 pub const SPIDER_MASTERMIND_DEATH_7: usize = 627;
 pub const SPIDER_MASTERMIND_DEATH_8: usize = 628;
 pub const SPIDER_MASTERMIND_DEATH_9: usize = 629;
 pub const SPIDER_MASTERMIND_DEATH_10: usize = 630;
 pub const SPIDER_MASTERMIND_DEATH_11: usize = 631;
 pub const ARACHNOTRON_IDLE: usize = 632;
 pub const ARACHNOTRON_IDLE_2: usize = 633;
 pub const ARACHNOTRON_SIGHT: usize = 634;
 pub const ARACHNOTRON_CHASE_1: usize = 635;
 pub const ARACHNOTRON_CHASE_2: usize = 636;
 pub const ARACHNOTRON_CHASE_3: usize = 637;
 pub const ARACHNOTRON_CHASE_4: usize = 638;
 pub const ARACHNOTRON_CHASE_5: usize = 639;
 pub const ARACHNOTRON_CHASE_6: usize = 640;
 pub const ARACHNOTRON_CHASE_7: usize = 641;
 pub const ARACHNOTRON_CHASE_8: usize = 642;
 pub const ARACHNOTRON_CHASE_9: usize = 643;
 pub const ARACHNOTRON_CHASE_10: usize = 644;
 pub const ARACHNOTRON_CHASE_11: usize = 645;
 pub const ARACHNOTRON_CHASE_12: usize = 646;
 pub const ARACHNOTRON_ATTACK_1: usize = 647;
 pub const ARACHNOTRON_ATTACK_2: usize = 648;
 pub const ARACHNOTRON_ATTACK_3: usize = 649;
 pub const ARACHNOTRON_ATTACK_4: usize = 650;
 pub const ARACHNOTRON_PAIN: usize = 651;
 pub const ARACHNOTRON_PAIN_2: usize = 652;
 pub const ARACHNOTRON_DEATH_1: usize = 653;
 pub const ARACHNOTRON_DEATH_2: usize = 654;
 pub const ARACHNOTRON_DEATH_3: usize = 655;
 pub const ARACHNOTRON_DEATH_4: usize = 656;
 pub const ARACHNOTRON_DEATH_5: usize = 657;
 pub const ARACHNOTRON_DEATH_6: usize = 658;
 pub const ARACHNOTRON_DEATH_7: usize = 659;
 pub const ARACHNOTRON_RAISE_1: usize = 660;
 pub const ARACHNOTRON_RAISE_2: usize = 661;
 pub const ARACHNOTRON_RAISE_3: usize = 662;
 pub const ARACHNOTRON_RAISE_4: usize = 663;
 pub const ARACHNOTRON_RAISE_5: usize = 664;
 pub const ARACHNOTRON_RAISE_6: usize = 665;
 pub const ARACHNOTRON_RAISE_7: usize = 666;
 pub const ARACHNOTRON_SHOT: usize = 667;
 pub const ARACHNOTRON_SHOT_2: usize = 668;
 pub const ARACHNOTRON_SHOT_BURST: usize = 669;
 pub const ARACHNOTRON_SHOT_BURST_2: usize = 670;
 pub const ARACHNOTRON_SHOT_BURST_3: usize = 671;
 pub const ARACHNOTRON_SHOT_BURST_4: usize = 672;
 pub const ARACHNOTRON_SHOT_BURST_5: usize = 673;
 pub const CYBERDEMON_IDLE: usize = 674;
 pub const CYBERDEMON_IDLE_2: usize = 675;
 pub const CYBERDEMON_CHASE_1: usize = 676;
 pub const CYBERDEMON_CHASE_2: usize = 677;
 pub const CYBERDEMON_CHASE_3: usize = 678;
 pub const CYBERDEMON_CHASE_4: usize = 679;
 pub const CYBERDEMON_CHASE_5: usize = 680;
 pub const CYBERDEMON_CHASE_6: usize = 681;
 pub const CYBERDEMON_CHASE_7: usize = 682;
 pub const CYBERDEMON_CHASE_8: usize = 683;
 pub const CYBERDEMON_ATTACK_1: usize = 684;
 pub const CYBERDEMON_ATTACK_2: usize = 685;
 pub const CYBERDEMON_ATTACK_3: usize = 686;
 pub const CYBERDEMON_ATTACK_4: usize = 687;
 pub const CYBERDEMON_ATTACK_5: usize = 688;
 pub const CYBERDEMON_ATTACK_6: usize = 689;
 pub const CYBERDEMON_PAIN: usize = 690;
 pub const CYBERDEMON_DEATH_1: usize = 691;
 pub const CYBERDEMON_DEATH_2: usize = 692;
 pub const CYBERDEMON_DEATH_3: usize = 693;
 pub const CYBERDEMON_DEATH_4: usize = 694;
 pub const CYBERDEMON_DEATH_5: usize = 695;
 pub const CYBERDEMON_DEATH_6: usize = 696;
 pub const CYBERDEMON_DEATH_7: usize = 697;
 pub const CYBERDEMON_DEATH_8: usize = 698;
 pub const CYBERDEMON_DEATH_9: usize = 699;
 pub const CYBERDEMON_DEATH_10: usize = 700;
 pub const PAIN_ELEMENTAL_IDLE: usize = 701;
 pub const PAIN_ELEMENTAL_CHASE_1: usize = 702;
 pub const PAIN_ELEMENTAL_CHASE_2: usize = 703;
 pub const PAIN_ELEMENTAL_CHASE_3: usize = 704;
 pub const PAIN_ELEMENTAL_CHASE_4: usize = 705;
 pub const PAIN_ELEMENTAL_CHASE_5: usize = 706;
 pub const PAIN_ELEMENTAL_CHASE_6: usize = 707;
 pub const PAIN_ELEMENTAL_ATTACK_1: usize = 708;
 pub const PAIN_ELEMENTAL_ATTACK_2: usize = 709;
 pub const PAIN_ELEMENTAL_ATTACK_3: usize = 710;
 pub const PAIN_ELEMENTAL_ATTACK_4: usize = 711;
 pub const PAIN_ELEMENTAL_PAIN: usize = 712;
 pub const PAIN_ELEMENTAL_PAIN_2: usize = 713;
 pub const PAIN_ELEMENTAL_DEATH_1: usize = 714;
 pub const PAIN_ELEMENTAL_DEATH_2: usize = 715;
 pub const PAIN_ELEMENTAL_DEATH_3: usize = 716;
 pub const PAIN_ELEMENTAL_DEATH_4: usize = 717;
 pub const PAIN_ELEMENTAL_DEATH_5: usize = 718;
 pub const PAIN_ELEMENTAL_DEATH_6: usize = 719;
 pub const PAIN_ELEMENTAL_RAISE_1: usize = 720;
 pub const PAIN_ELEMENTAL_RAISE_2: usize = 721;
 pub const PAIN_ELEMENTAL_RAISE_3: usize = 722;
 pub const PAIN_ELEMENTAL_RAISE_4: usize = 723;
 pub const PAIN_ELEMENTAL_RAISE_5: usize = 724;
 pub const PAIN_ELEMENTAL_RAISE_6: usize = 725;
 pub const SS_SOLDIER_IDLE: usize = 726;
 pub const SS_SOLDIER_IDLE_2: usize = 727;
 pub const SS_SOLDIER_CHASE_1: usize = 728;
 pub const SS_SOLDIER_CHASE_2: usize = 729;
 pub const SS_SOLDIER_CHASE_3: usize = 730;
 pub const SS_SOLDIER_CHASE_4: usize = 731;
 pub const SS_SOLDIER_CHASE_5: usize = 732;
 pub const SS_SOLDIER_CHASE_6: usize = 733;
 pub const SS_SOLDIER_CHASE_7: usize = 734;
 pub const SS_SOLDIER_CHASE_8: usize = 735;
 pub const SS_SOLDIER_ATTACK_1: usize = 736;
 pub const SS_SOLDIER_ATTACK_2: usize = 737;
 pub const SS_SOLDIER_ATTACK_3: usize = 738;
 pub const SS_SOLDIER_ATTACK_4: usize = 739;
 pub const SS_SOLDIER_ATTACK_5: usize = 740;
 pub const SS_SOLDIER_ATTACK_6: usize = 741;
 pub const SS_SOLDIER_PAIN: usize = 742;
 pub const SS_SOLDIER_PAIN_2: usize = 743;
 pub const SS_SOLDIER_DEATH_1: usize = 744;
 pub const SS_SOLDIER_DEATH_2: usize = 745;
 pub const SS_SOLDIER_DEATH_3: usize = 746;
 pub const SS_SOLDIER_DEATH_4: usize = 747;
 pub const SS_SOLDIER_DEATH_5: usize = 748;
 pub const SS_SOLDIER_GIBBED_1: usize = 749;
 pub const SS_SOLDIER_GIBBED_2: usize = 750;
 pub const SS_SOLDIER_GIBBED_3: usize = 751;
 pub const SS_SOLDIER_GIBBED_4: usize = 752;
 pub const SS_SOLDIER_GIBBED_5: usize = 753;
 pub const SS_SOLDIER_GIBBED_6: usize = 754;
 pub const SS_SOLDIER_GIBBED_7: usize = 755;
 pub const SS_SOLDIER_GIBBED_8: usize = 756;
 pub const SS_SOLDIER_GIBBED_9: usize = 757;
 pub const SS_SOLDIER_RAISE_1: usize = 758;
 pub const SS_SOLDIER_RAISE_2: usize = 759;
 pub const SS_SOLDIER_RAISE_3: usize = 760;
 pub const SS_SOLDIER_RAISE_4: usize = 761;
 pub const SS_SOLDIER_RAISE_5: usize = 762;
 pub const COMMANDER_KEEN_IDLE: usize = 763;
 pub const COMMANDER_KEEN_DEATH: usize = 764;
 pub const COMMANDER_KEEN_DEATH_2: usize = 765;
 pub const COMMANDER_KEEN_DEATH_3: usize = 766;
 pub const COMMANDER_KEEN_DEATH_4: usize = 767;
 pub const COMMANDER_KEEN_DEATH_5: usize = 768;
 pub const COMMANDER_KEEN_DEATH_6: usize = 769;
 pub const COMMANDER_KEEN_DEATH_7: usize = 770;
 pub const COMMANDER_KEEN_DEATH_8: usize = 771;
 pub const COMMANDER_KEEN_DEATH_9: usize = 772;
 pub const COMMANDER_KEEN_DEATH_10: usize = 773;
 pub const COMMANDER_KEEN_DEATH_11: usize = 774;
 pub const COMMANDER_KEEN_DEATH_12: usize = 775;
 pub const COMMANDER_KEEN_PAIN: usize = 776;
 pub const COMMANDER_KEEN_PAIN_2: usize = 777;
 pub const ICON_OF_SIN: usize = 778;
 pub const ICON_OF_SIN_PAIN: usize = 779;
 pub const ICON_OF_SIN_DEATH_1: usize = 780;
 pub const ICON_OF_SIN_DEATH_2: usize = 781;
 pub const ICON_OF_SIN_DEATH_3: usize = 782;
 pub const ICON_OF_SIN_DEATH_4: usize = 783;
 pub const CUBE_SPITTER: usize = 784;
 pub const CUBE_SPITTER_AWAKE: usize = 785;
 pub const CUBE_SPITTER_1: usize = 786;
 pub const SPAWN_CUBE_1: usize = 787;
 pub const SPAWN_CUBE_2: usize = 788;
 pub const SPAWN_CUBE_3: usize = 789;
 pub const SPAWN_CUBE_4: usize = 790;
 pub const SPAWN_FIRE_1: usize = 791;
 pub const SPAWN_FIRE_2: usize = 792;
 pub const SPAWN_FIRE_3: usize = 793;
 pub const SPAWN_FIRE_4: usize = 794;
 pub const SPAWN_FIRE_5: usize = 795;
 pub const SPAWN_FIRE_6: usize = 796;
 pub const SPAWN_FIRE_7: usize = 797;
 pub const SPAWN_FIRE_8: usize = 798;
 pub const ICON_EXPLOSION_1: usize = 799;
 pub const ICON_EXPLOSION_2: usize = 800;
 pub const ICON_EXPLOSION_3: usize = 801;
 pub const GREEN_ARMOR: usize = 802;
 pub const GREEN_ARMOR_2: usize = 803;
 pub const BLUE_ARMOR: usize = 804;
 pub const BLUE_ARMOR_2: usize = 805;
 pub const BARREL_1: usize = 806;
 pub const BARREL_2: usize = 807;
 pub const BARREL_EXPLOSION: usize = 808;
 pub const BARREL_EXPLOSION_2: usize = 809;
 pub const BARREL_EXPLOSION_3: usize = 810;
 pub const BARREL_EXPLOSION_4: usize = 811;
 pub const BARREL_EXPLOSION_5: usize = 812;
 pub const BURNING_BARREL_1: usize = 813;
 pub const BURNING_BARREL_2: usize = 814;
 pub const BURNING_BARREL_3: usize = 815;
 pub const HEALTH_BONUS: usize = 816;
 pub const HEALTH_BONUS_2: usize = 817;
 pub const HEALTH_BONUS_3: usize = 818;
 pub const HEALTH_BONUS_4: usize = 819;
 pub const HEALTH_BONUS_5: usize = 820;
 pub const HEALTH_BONUS_6: usize = 821;
 pub const ARMOR_BONUS: usize = 822;
 pub const ARMOR_BONUS_2: usize = 823;
 pub const ARMOR_BONUS_3: usize = 824;
 pub const ARMOR_BONUS_4: usize = 825;
 pub const ARMOR_BONUS_5: usize = 826;
 pub const ARMOR_BONUS_6: usize = 827;
 pub const BLUE_KEYCARD: usize = 828;
 pub const BLUE_KEYCARD_2: usize = 829;
 pub const RED_KEYCARD: usize = 830;
 pub const RED_KEYCARD_2: usize = 831;
 pub const YELLOW_KEYCARD: usize = 832;
 pub const YELLOW_KEYCARD_2: usize = 833;
 pub const BLUE_SKULL_KEY: usize = 834;
 pub const BLUE_SKULL_KEY_2: usize = 835;
 pub const RED_SKULL_KEY: usize = 836;
 pub const RED_SKULL_KEY_2: usize = 837;
 pub const YELLOW_SKULL_KEY: usize = 838;
 pub const YELLOW_SKULL_KEY_2: usize = 839;
 pub const STIMPACK: usize = 840;
 pub const MEDIKIT: usize = 841;
 pub const SOULSPHERE: usize = 842;
 pub const SOULSPHERE_2: usize = 843;
 pub const SOULSPHERE_3: usize = 844;
 pub const SOULSPHERE_4: usize = 845;
 pub const SOULSPHERE_5: usize = 846;
 pub const SOULSPHERE_6: usize = 847;
 pub const INVULNERABILITY: usize = 848;
 pub const INVULNERABILITY_2: usize = 849;
 pub const INVULNERABILITY_3: usize = 850;
 pub const INVULNERABILITY_4: usize = 851;
 pub const BERSERK_PACK: usize = 852;
 pub const PARTIAL_INVISIBILITY: usize = 853;
 pub const PARTIAL_INVISIBILITY_2: usize = 854;
 pub const PARTIAL_INVISIBILITY_3: usize = 855;
 pub const PARTIAL_INVISIBILITY_4: usize = 856;
 pub const MEGASPHERE: usize = 857;
 pub const MEGASPHERE_2: usize = 858;
 pub const MEGASPHERE_3: usize = 859;
 pub const MEGASPHERE_4: usize = 860;
 pub const RADIATION_SUIT: usize = 861;
 pub const COMPUTER_MAP: usize = 862;
 pub const COMPUTER_MAP_2: usize = 863;
 pub const COMPUTER_MAP_3: usize = 864;
 pub const COMPUTER_MAP_4: usize = 865;
 pub const COMPUTER_MAP_5: usize = 866;
 pub const COMPUTER_MAP_6: usize = 867;
 pub const LIGHT_VISOR: usize = 868;
 pub const LIGHT_VISOR_2: usize = 869;
 pub const CLIP: usize = 870;
 pub const BOX_OF_BULLETS: usize = 871;
 pub const ROCKET_PICKUP: usize = 872;
 pub const BOX_OF_ROCKETS: usize = 873;
 pub const ENERGY_CELL: usize = 874;
 pub const CELL_PACK: usize = 875;
 pub const SHELLS: usize = 876;
 pub const BOX_OF_SHELLS: usize = 877;
 pub const BACKPACK: usize = 878;
 pub const BFG_PICKUP: usize = 879;
 pub const CHAINGUN_PICKUP: usize = 880;
 pub const CHAINSAW_PICKUP: usize = 881;
 pub const ROCKET_LAUNCHER_PICKUP: usize = 882;
 pub const PLASMA_RIFLE_PICKUP: usize = 883;
 pub const SHOTGUN_PICKUP: usize = 884;
 pub const SUPER_SHOTGUN_PICKUP: usize = 885;
 pub const FLOOR_LAMP: usize = 886;
 pub const FLOOR_LAMP_2: usize = 887;
 pub const TWITCHING_BODY: usize = 888;
 pub const TWITCHING_BODY_2: usize = 889;
 pub const TWITCHING_BODY_3: usize = 890;
 pub const TWITCHING_BODY_4: usize = 891;
 pub const TWITCHING_BODY_5: usize = 892;
 pub const TWITCHING_BODY_6: usize = 893;
 pub const SKULL_SHISH_KEBAB: usize = 894;
 pub const CRUSHED_REMAINS: usize = 895;
 pub const SKULL_ON_A_POLE: usize = 896;
 pub const SKULLS_AND_CANDLES: usize = 897;
 pub const SKULLS_AND_CANDLES_2: usize = 898;
 pub const IMPALED_BODY: usize = 899;
 pub const TWITCHING_IMPALED_BODY: usize = 900;
 pub const TWITCHING_IMPALED_BODY_2: usize = 901;
 pub const HANGING_VICTIM_ARMS_OUT: usize = 902;
 pub const HANGING_VICTIM_ONE_LEG: usize = 903;
 pub const HANGING_PAIR_OF_LEGS: usize = 904;
 pub const HANGING_LEG: usize = 905;
 pub const BROWN_STUMP: usize = 906;
 pub const TALL_GREEN_COLUMN: usize = 907;
 pub const SHORT_GREEN_COLUMN: usize = 908;
 pub const TALL_RED_COLUMN: usize = 909;
 pub const SHORT_RED_COLUMN: usize = 910;
 pub const CANDLE: usize = 911;
 pub const CANDELABRA: usize = 912;
 pub const RED_COLUMN_WITH_SKULL: usize = 913;
 pub const BURNT_TREE: usize = 914;
 pub const BIG_BROWN_TREE: usize = 915;
 pub const TECH_PILLAR: usize = 916;
 pub const EVIL_EYE: usize = 917;
 pub const EVIL_EYE_2: usize = 918;
 pub const EVIL_EYE_3: usize = 919;
 pub const EVIL_EYE_4: usize = 920;
 pub const FLOATING_SKULLS: usize = 921;
 pub const FLOATING_SKULLS_2: usize = 922;
 pub const FLOATING_SKULLS_3: usize = 923;
 pub const GREEN_COLUMN_WITH_HEART: usize = 924;
 pub const GREEN_COLUMN_WITH_HEART_2: usize = 925;
 pub const TALL_BLUE_TORCH: usize = 926;
 pub const TALL_BLUE_TORCH_2: usize = 927;
 pub const TALL_BLUE_TORCH_3: usize = 928;
 pub const TALL_BLUE_TORCH_4: usize = 929;
 pub const TALL_GREEN_TORCH: usize = 930;
 pub const TALL_GREEN_TORCH_2: usize = 931;
 pub const TALL_GREEN_TORCH_3: usize = 932;
 pub const TALL_GREEN_TORCH_4: usize = 933;
 pub const TALL_RED_TORCH: usize = 934;
 pub const TALL_RED_TORCH_2: usize = 935;
 pub const TALL_RED_TORCH_3: usize = 936;
 pub const TALL_RED_TORCH_4: usize = 937;
 pub const SHORT_BLUE_TORCH: usize = 938;
 pub const SHORT_BLUE_TORCH_2: usize = 939;
 pub const SHORT_BLUE_TORCH_3: usize = 940;
 pub const SHORT_BLUE_TORCH_4: usize = 941;
 pub const SHORT_GREEN_TORCH: usize = 942;
 pub const SHORT_GREEN_TORCH_2: usize = 943;
 pub const SHORT_GREEN_TORCH_3: usize = 944;
 pub const SHORT_GREEN_TORCH_4: usize = 945;
 pub const SHORT_RED_TORCH: usize = 946;
 pub const SHORT_RED_TORCH_2: usize = 947;
 pub const SHORT_RED_TORCH_3: usize = 948;
 pub const SHORT_RED_TORCH_4: usize = 949;
 pub const HANGING_NO_GUTS: usize = 950;
 pub const HANGING_NO_GUTS_OR_BRAIN: usize = 951;
 pub const HANGING_TORSO_LOOKING_DOWN: usize = 952;
 pub const HANGING_TORSO_OPEN_SKULL: usize = 953;
 pub const HANGING_TORSO_LOOKING_UP: usize = 954;
 pub const HANGING_TORSO_NO_BRAIN: usize = 955;
 pub const POOL_OF_BLOOD: usize = 956;
 pub const SMALL_POOL_OF_BLOOD: usize = 957;
 pub const POOL_OF_BRAINS: usize = 958;
 pub const TALL_TECH_LAMP: usize = 959;
 pub const TALL_TECH_LAMP_2: usize = 960;
 pub const TALL_TECH_LAMP_3: usize = 961;
 pub const TALL_TECH_LAMP_4: usize = 962;
 pub const SHORT_TECH_LAMP: usize = 963;
 pub const SHORT_TECH_LAMP_2: usize = 964;
 pub const SHORT_TECH_LAMP_3: usize = 965;
 pub const SHORT_TECH_LAMP_4: usize = 966;
}
pub static SPRITES: [&str; 138] = ["TROO","SHTG","PUNG","PISG","PISF","SHTF","SHT2","CHGG","CHGF","MISG","MISF","SAWG","PLSG","PLSF","BFGG","BFGF","BLUD","PUFF","BAL1","BAL2","PLSS","PLSE","MISL","BFS1","BFE1","BFE2","TFOG","IFOG","PLAY","POSS","SPOS","VILE","FIRE","FATB","FBXP","SKEL","MANF","FATT","CPOS","SARG","HEAD","BAL7","BOSS","BOS2","SKUL","SPID","BSPI","APLS","APBX","CYBR","PAIN","SSWV","KEEN","BBRN","BOSF","ARM1","ARM2","BAR1","BEXP","FCAN","BON1","BON2","BKEY","RKEY","YKEY","BSKU","RSKU","YSKU","STIM","MEDI","SOUL","PINV","PSTR","PINS","MEGA","SUIT","PMAP","PVIS","CLIP","AMMO","ROCK","BROK","CELL","CELP","SHEL","SBOX","BPAK","BFUG","MGUN","CSAW","LAUN","PLAS","SHOT","SGN2","COLU","SMT2","GOR1","POL2","POL5","POL4","POL3","POL1","POL6","GOR2","GOR3","GOR4","GOR5","SMIT","COL1","COL2","COL3","COL4","CAND","CBRA","COL6","TRE1","TRE2","ELEC","CEYE","FSKU","COL5","TBLU","TGRN","TRED","SMBT","SMGT","SMRT","HDB1","HDB2","HDB3","HDB4","HDB5","HDB6","POB1","POB2","BRS1","TLMP","TLP2"];
pub static SINE: [i32; 10240] = [
 25,75,125,175,226,276,326,376,427,477,527,578,628,678,728,779,
 829,879,929,980,1030,1080,1130,1181,1231,1281,1331,1382,1432,1482,1532,1583,
 1633,1683,1733,1784,1834,1884,1934,1985,2035,2085,2135,2186,2236,2286,2336,2387,
 2437,2487,2537,2587,2638,2688,2738,2788,2839,2889,2939,2989,3039,3090,3140,3190,
 3240,3291,3341,3391,3441,3491,3541,3592,3642,3692,3742,3792,3843,3893,3943,3993,
 4043,4093,4144,4194,4244,4294,4344,4394,4445,4495,4545,4595,4645,4695,4745,4796,
 4846,4896,4946,4996,5046,5096,5146,5197,5247,5297,5347,5397,5447,5497,5547,5597,
 5647,5697,5748,5798,5848,5898,5948,5998,6048,6098,6148,6198,6248,6298,6348,6398,
 6448,6498,6548,6598,6648,6698,6748,6798,6848,6898,6948,6998,7048,7098,7148,7198,
 7248,7298,7348,7398,7448,7498,7548,7598,7648,7697,7747,7797,7847,7897,7947,7997,
 8047,8097,8147,8196,8246,8296,8346,8396,8446,8496,8545,8595,8645,8695,8745,8794,
 8844,8894,8944,8994,9043,9093,9143,9193,9243,9292,9342,9392,9442,9491,9541,9591,
 9640,9690,9740,9790,9839,9889,9939,9988,10038,10088,10137,10187,10237,10286,10336,10386,
 10435,10485,10534,10584,10634,10683,10733,10782,10832,10882,10931,10981,11030,11080,11129,11179,
 11228,11278,11327,11377,11426,11476,11525,11575,11624,11674,11723,11773,11822,11872,11921,11970,
 12020,12069,12119,12168,12218,12267,12316,12366,12415,12464,12514,12563,12612,12662,12711,12760,
 12810,12859,12908,12957,13007,13056,13105,13154,13204,13253,13302,13351,13401,13450,13499,13548,
 13597,13647,13696,13745,13794,13843,13892,13941,13990,14040,14089,14138,14187,14236,14285,14334,
 14383,14432,14481,14530,14579,14628,14677,14726,14775,14824,14873,14922,14971,15020,15069,15118,
 15167,15215,15264,15313,15362,15411,15460,15509,15557,15606,15655,15704,15753,15802,15850,15899,
 15948,15997,16045,16094,16143,16191,16240,16289,16338,16386,16435,16484,16532,16581,16629,16678,
 16727,16775,16824,16872,16921,16970,17018,17067,17115,17164,17212,17261,17309,17358,17406,17455,
 17503,17551,17600,17648,17697,17745,17793,17842,17890,17939,17987,18035,18084,18132,18180,18228,
 18277,18325,18373,18421,18470,18518,18566,18614,18663,18711,18759,18807,18855,18903,18951,19000,
 19048,19096,19144,19192,19240,19288,19336,19384,19432,19480,19528,19576,19624,19672,19720,19768,
 19816,19864,19912,19959,20007,20055,20103,20151,20199,20246,20294,20342,20390,20438,20485,20533,
 20581,20629,20676,20724,20772,20819,20867,20915,20962,21010,21057,21105,21153,21200,21248,21295,
 21343,21390,21438,21485,21533,21580,21628,21675,21723,21770,21817,21865,21912,21960,22007,22054,
 22102,22149,22196,22243,22291,22338,22385,22433,22480,22527,22574,22621,22668,22716,22763,22810,
 22857,22904,22951,22998,23045,23092,23139,23186,23233,23280,23327,23374,23421,23468,23515,23562,
 23609,23656,23703,23750,23796,23843,23890,23937,23984,24030,24077,24124,24171,24217,24264,24311,
 24357,24404,24451,24497,24544,24591,24637,24684,24730,24777,24823,24870,24916,24963,25009,25056,
 25102,25149,25195,25241,25288,25334,25381,25427,25473,25520,25566,25612,25658,25705,25751,25797,
 25843,25889,25936,25982,26028,26074,26120,26166,26212,26258,26304,26350,26396,26442,26488,26534,
 26580,26626,26672,26718,26764,26810,26856,26902,26947,26993,27039,27085,27131,27176,27222,27268,
 27313,27359,27405,27450,27496,27542,27587,27633,27678,27724,27770,27815,27861,27906,27952,27997,
 28042,28088,28133,28179,28224,28269,28315,28360,28405,28451,28496,28541,28586,28632,28677,28722,
 28767,28812,28858,28903,28948,28993,29038,29083,29128,29173,29218,29263,29308,29353,29398,29443,
 29488,29533,29577,29622,29667,29712,29757,29801,29846,29891,29936,29980,30025,30070,30114,30159,
 30204,30248,30293,30337,30382,30426,30471,30515,30560,30604,30649,30693,30738,30782,30826,30871,
 30915,30959,31004,31048,31092,31136,31181,31225,31269,31313,31357,31402,31446,31490,31534,31578,
 31622,31666,31710,31754,31798,31842,31886,31930,31974,32017,32061,32105,32149,32193,32236,32280,
 32324,32368,32411,32455,32499,32542,32586,32630,32673,32717,32760,32804,32847,32891,32934,32978,
 33021,33065,33108,33151,33195,33238,33281,33325,33368,33411,33454,33498,33541,33584,33627,33670,
 33713,33756,33799,33843,33886,33929,33972,34015,34057,34100,34143,34186,34229,34272,34315,34358,
 34400,34443,34486,34529,34571,34614,34657,34699,34742,34785,34827,34870,34912,34955,34997,35040,
 35082,35125,35167,35210,35252,35294,35337,35379,35421,35464,35506,35548,35590,35633,35675,35717,
 35759,35801,35843,35885,35927,35969,36011,36053,36095,36137,36179,36221,36263,36305,36347,36388,
 36430,36472,36514,36555,36597,36639,36681,36722,36764,36805,36847,36889,36930,36972,37013,37055,
 37096,37137,37179,37220,37262,37303,37344,37386,37427,37468,37509,37551,37592,37633,37674,37715,
 37756,37797,37838,37879,37920,37961,38002,38043,38084,38125,38166,38207,38248,38288,38329,38370,
 38411,38451,38492,38533,38573,38614,38655,38695,38736,38776,38817,38857,38898,38938,38979,39019,
 39059,39100,39140,39180,39221,39261,39301,39341,39382,39422,39462,39502,39542,39582,39622,39662,
 39702,39742,39782,39822,39862,39902,39942,39982,40021,40061,40101,40141,40180,40220,40260,40300,
 40339,40379,40418,40458,40497,40537,40576,40616,40655,40695,40734,40773,40813,40852,40891,40931,
 40970,41009,41048,41087,41127,41166,41205,41244,41283,41322,41361,41400,41439,41478,41517,41556,
 41595,41633,41672,41711,41750,41788,41827,41866,41904,41943,41982,42020,42059,42097,42136,42174,
 42213,42251,42290,42328,42366,42405,42443,42481,42520,42558,42596,42634,42672,42711,42749,42787,
 42825,42863,42901,42939,42977,43015,43053,43091,43128,43166,43204,43242,43280,43317,43355,43393,
 43430,43468,43506,43543,43581,43618,43656,43693,43731,43768,43806,43843,43880,43918,43955,43992,
 44029,44067,44104,44141,44178,44215,44252,44289,44326,44363,44400,44437,44474,44511,44548,44585,
 44622,44659,44695,44732,44769,44806,44842,44879,44915,44952,44989,45025,45062,45098,45135,45171,
 45207,45244,45280,45316,45353,45389,45425,45462,45498,45534,45570,45606,45642,45678,45714,45750,
 45786,45822,45858,45894,45930,45966,46002,46037,46073,46109,46145,46180,46216,46252,46287,46323,
 46358,46394,46429,46465,46500,46536,46571,46606,46642,46677,46712,46747,46783,46818,46853,46888,
 46923,46958,46993,47028,47063,47098,47133,47168,47203,47238,47273,47308,47342,47377,47412,47446,
 47481,47516,47550,47585,47619,47654,47688,47723,47757,47792,47826,47860,47895,47929,47963,47998,
 48032,48066,48100,48134,48168,48202,48237,48271,48305,48338,48372,48406,48440,48474,48508,48542,
 48575,48609,48643,48676,48710,48744,48777,48811,48844,48878,48911,48945,48978,49012,49045,49078,
 49112,49145,49178,49211,49244,49278,49311,49344,49377,49410,49443,49476,49509,49542,49575,49608,
 49640,49673,49706,49739,49771,49804,49837,49869,49902,49935,49967,50000,50032,50065,50097,50129,
 50162,50194,50226,50259,50291,50323,50355,50387,50420,50452,50484,50516,50548,50580,50612,50644,
 50675,50707,50739,50771,50803,50834,50866,50898,50929,50961,50993,51024,51056,51087,51119,51150,
 51182,51213,51244,51276,51307,51338,51369,51401,51432,51463,51494,51525,51556,51587,51618,51649,
 51680,51711,51742,51773,51803,51834,51865,51896,51926,51957,51988,52018,52049,52079,52110,52140,
 52171,52201,52231,52262,52292,52322,52353,52383,52413,52443,52473,52503,52534,52564,52594,52624,
 52653,52683,52713,52743,52773,52803,52832,52862,52892,52922,52951,52981,53010,53040,53069,53099,
 53128,53158,53187,53216,53246,53275,53304,53334,53363,53392,53421,53450,53479,53508,53537,53566,
 53595,53624,53653,53682,53711,53739,53768,53797,53826,53854,53883,53911,53940,53969,53997,54026,
 54054,54082,54111,54139,54167,54196,54224,54252,54280,54308,54337,54365,54393,54421,54449,54477,
 54505,54533,54560,54588,54616,54644,54672,54699,54727,54755,54782,54810,54837,54865,54892,54920,
 54947,54974,55002,55029,55056,55084,55111,55138,55165,55192,55219,55246,55274,55300,55327,55354,
 55381,55408,55435,55462,55489,55515,55542,55569,55595,55622,55648,55675,55701,55728,55754,55781,
 55807,55833,55860,55886,55912,55938,55965,55991,56017,56043,56069,56095,56121,56147,56173,56199,
 56225,56250,56276,56302,56328,56353,56379,56404,56430,56456,56481,56507,56532,56557,56583,56608,
 56633,56659,56684,56709,56734,56760,56785,56810,56835,56860,56885,56910,56935,56959,56984,57009,
 57034,57059,57083,57108,57133,57157,57182,57206,57231,57255,57280,57304,57329,57353,57377,57402,
 57426,57450,57474,57498,57522,57546,57570,57594,57618,57642,57666,57690,57714,57738,57762,57785,
 57809,57833,57856,57880,57903,57927,57950,57974,57997,58021,58044,58067,58091,58114,58137,58160,
 58183,58207,58230,58253,58276,58299,58322,58345,58367,58390,58413,58436,58459,58481,58504,58527,
 58549,58572,58594,58617,58639,58662,58684,58706,58729,58751,58773,58795,58818,58840,58862,58884,
 58906,58928,58950,58972,58994,59016,59038,59059,59081,59103,59125,59146,59168,59190,59211,59233,
 59254,59276,59297,59318,59340,59361,59382,59404,59425,59446,59467,59488,59509,59530,59551,59572,
 59593,59614,59635,59656,59677,59697,59718,59739,59759,59780,59801,59821,59842,59862,59883,59903,
 59923,59944,59964,59984,60004,60025,60045,60065,60085,60105,60125,60145,60165,60185,60205,60225,
 60244,60264,60284,60304,60323,60343,60363,60382,60402,60421,60441,60460,60479,60499,60518,60537,
 60556,60576,60595,60614,60633,60652,60671,60690,60709,60728,60747,60766,60785,60803,60822,60841,
 60859,60878,60897,60915,60934,60952,60971,60989,61007,61026,61044,61062,61081,61099,61117,61135,
 61153,61171,61189,61207,61225,61243,61261,61279,61297,61314,61332,61350,61367,61385,61403,61420,
 61438,61455,61473,61490,61507,61525,61542,61559,61577,61594,61611,61628,61645,61662,61679,61696,
 61713,61730,61747,61764,61780,61797,61814,61831,61847,61864,61880,61897,61913,61930,61946,61963,
 61979,61995,62012,62028,62044,62060,62076,62092,62108,62125,62141,62156,62172,62188,62204,62220,
 62236,62251,62267,62283,62298,62314,62329,62345,62360,62376,62391,62407,62422,62437,62453,62468,
 62483,62498,62513,62528,62543,62558,62573,62588,62603,62618,62633,62648,62662,62677,62692,62706,
 62721,62735,62750,62764,62779,62793,62808,62822,62836,62850,62865,62879,62893,62907,62921,62935,
 62949,62963,62977,62991,63005,63019,63032,63046,63060,63074,63087,63101,63114,63128,63141,63155,
 63168,63182,63195,63208,63221,63235,63248,63261,63274,63287,63300,63313,63326,63339,63352,63365,
 63378,63390,63403,63416,63429,63441,63454,63466,63479,63491,63504,63516,63528,63541,63553,63565,
 63578,63590,63602,63614,63626,63638,63650,63662,63674,63686,63698,63709,63721,63733,63745,63756,
 63768,63779,63791,63803,63814,63825,63837,63848,63859,63871,63882,63893,63904,63915,63927,63938,
 63949,63960,63971,63981,63992,64003,64014,64025,64035,64046,64057,64067,64078,64088,64099,64109,
 64120,64130,64140,64151,64161,64171,64181,64192,64202,64212,64222,64232,64242,64252,64261,64271,
 64281,64291,64301,64310,64320,64330,64339,64349,64358,64368,64377,64387,64396,64405,64414,64424,
 64433,64442,64451,64460,64469,64478,64487,64496,64505,64514,64523,64532,64540,64549,64558,64566,
 64575,64584,64592,64601,64609,64617,64626,64634,64642,64651,64659,64667,64675,64683,64691,64699,
 64707,64715,64723,64731,64739,64747,64754,64762,64770,64777,64785,64793,64800,64808,64815,64822,
 64830,64837,64844,64852,64859,64866,64873,64880,64887,64895,64902,64908,64915,64922,64929,64936,
 64943,64949,64956,64963,64969,64976,64982,64989,64995,65002,65008,65015,65021,65027,65033,65040,
 65046,65052,65058,65064,65070,65076,65082,65088,65094,65099,65105,65111,65117,65122,65128,65133,
 65139,65144,65150,65155,65161,65166,65171,65177,65182,65187,65192,65197,65202,65207,65212,65217,
 65222,65227,65232,65237,65242,65246,65251,65256,65260,65265,65270,65274,65279,65283,65287,65292,
 65296,65300,65305,65309,65313,65317,65321,65325,65329,65333,65337,65341,65345,65349,65352,65356,
 65360,65363,65367,65371,65374,65378,65381,65385,65388,65391,65395,65398,65401,65404,65408,65411,
 65414,65417,65420,65423,65426,65429,65431,65434,65437,65440,65442,65445,65448,65450,65453,65455,
 65458,65460,65463,65465,65467,65470,65472,65474,65476,65478,65480,65482,65484,65486,65488,65490,
 65492,65494,65496,65497,65499,65501,65502,65504,65505,65507,65508,65510,65511,65513,65514,65515,
 65516,65518,65519,65520,65521,65522,65523,65524,65525,65526,65527,65527,65528,65529,65530,65530,
 65531,65531,65532,65532,65533,65533,65534,65534,65534,65535,65535,65535,65535,65535,65535,65535,
 65535,65535,65535,65535,65535,65535,65535,65534,65534,65534,65533,65533,65532,65532,65531,65531,
 65530,65530,65529,65528,65527,65527,65526,65525,65524,65523,65522,65521,65520,65519,65518,65516,
 65515,65514,65513,65511,65510,65508,65507,65505,65504,65502,65501,65499,65497,65496,65494,65492,
 65490,65488,65486,65484,65482,65480,65478,65476,65474,65472,65470,65467,65465,65463,65460,65458,
 65455,65453,65450,65448,65445,65442,65440,65437,65434,65431,65429,65426,65423,65420,65417,65414,
 65411,65408,65404,65401,65398,65395,65391,65388,65385,65381,65378,65374,65371,65367,65363,65360,
 65356,65352,65349,65345,65341,65337,65333,65329,65325,65321,65317,65313,65309,65305,65300,65296,
 65292,65287,65283,65279,65274,65270,65265,65260,65256,65251,65246,65242,65237,65232,65227,65222,
 65217,65212,65207,65202,65197,65192,65187,65182,65177,65171,65166,65161,65155,65150,65144,65139,
 65133,65128,65122,65117,65111,65105,65099,65094,65088,65082,65076,65070,65064,65058,65052,65046,
 65040,65033,65027,65021,65015,65008,65002,64995,64989,64982,64976,64969,64963,64956,64949,64943,
 64936,64929,64922,64915,64908,64902,64895,64887,64880,64873,64866,64859,64852,64844,64837,64830,
 64822,64815,64808,64800,64793,64785,64777,64770,64762,64754,64747,64739,64731,64723,64715,64707,
 64699,64691,64683,64675,64667,64659,64651,64642,64634,64626,64617,64609,64600,64592,64584,64575,
 64566,64558,64549,64540,64532,64523,64514,64505,64496,64487,64478,64469,64460,64451,64442,64433,
 64424,64414,64405,64396,64387,64377,64368,64358,64349,64339,64330,64320,64310,64301,64291,64281,
 64271,64261,64252,64242,64232,64222,64212,64202,64192,64181,64171,64161,64151,64140,64130,64120,
 64109,64099,64088,64078,64067,64057,64046,64035,64025,64014,64003,63992,63981,63971,63960,63949,
 63938,63927,63915,63904,63893,63882,63871,63859,63848,63837,63825,63814,63803,63791,63779,63768,
 63756,63745,63733,63721,63709,63698,63686,63674,63662,63650,63638,63626,63614,63602,63590,63578,
 63565,63553,63541,63528,63516,63504,63491,63479,63466,63454,63441,63429,63416,63403,63390,63378,
 63365,63352,63339,63326,63313,63300,63287,63274,63261,63248,63235,63221,63208,63195,63182,63168,
 63155,63141,63128,63114,63101,63087,63074,63060,63046,63032,63019,63005,62991,62977,62963,62949,
 62935,62921,62907,62893,62879,62865,62850,62836,62822,62808,62793,62779,62764,62750,62735,62721,
 62706,62692,62677,62662,62648,62633,62618,62603,62588,62573,62558,62543,62528,62513,62498,62483,
 62468,62453,62437,62422,62407,62391,62376,62360,62345,62329,62314,62298,62283,62267,62251,62236,
 62220,62204,62188,62172,62156,62141,62125,62108,62092,62076,62060,62044,62028,62012,61995,61979,
 61963,61946,61930,61913,61897,61880,61864,61847,61831,61814,61797,61780,61764,61747,61730,61713,
 61696,61679,61662,61645,61628,61611,61594,61577,61559,61542,61525,61507,61490,61473,61455,61438,
 61420,61403,61385,61367,61350,61332,61314,61297,61279,61261,61243,61225,61207,61189,61171,61153,
 61135,61117,61099,61081,61062,61044,61026,61007,60989,60971,60952,60934,60915,60897,60878,60859,
 60841,60822,60803,60785,60766,60747,60728,60709,60690,60671,60652,60633,60614,60595,60576,60556,
 60537,60518,60499,60479,60460,60441,60421,60402,60382,60363,60343,60323,60304,60284,60264,60244,
 60225,60205,60185,60165,60145,60125,60105,60085,60065,60045,60025,60004,59984,59964,59944,59923,
 59903,59883,59862,59842,59821,59801,59780,59759,59739,59718,59697,59677,59656,59635,59614,59593,
 59572,59551,59530,59509,59488,59467,59446,59425,59404,59382,59361,59340,59318,59297,59276,59254,
 59233,59211,59190,59168,59146,59125,59103,59081,59059,59038,59016,58994,58972,58950,58928,58906,
 58884,58862,58840,58818,58795,58773,58751,58729,58706,58684,58662,58639,58617,58594,58572,58549,
 58527,58504,58481,58459,58436,58413,58390,58367,58345,58322,58299,58276,58253,58230,58207,58183,
 58160,58137,58114,58091,58067,58044,58021,57997,57974,57950,57927,57903,57880,57856,57833,57809,
 57785,57762,57738,57714,57690,57666,57642,57618,57594,57570,57546,57522,57498,57474,57450,57426,
 57402,57377,57353,57329,57304,57280,57255,57231,57206,57182,57157,57133,57108,57083,57059,57034,
 57009,56984,56959,56935,56910,56885,56860,56835,56810,56785,56760,56734,56709,56684,56659,56633,
 56608,56583,56557,56532,56507,56481,56456,56430,56404,56379,56353,56328,56302,56276,56250,56225,
 56199,56173,56147,56121,56095,56069,56043,56017,55991,55965,55938,55912,55886,55860,55833,55807,
 55781,55754,55728,55701,55675,55648,55622,55595,55569,55542,55515,55489,55462,55435,55408,55381,
 55354,55327,55300,55274,55246,55219,55192,55165,55138,55111,55084,55056,55029,55002,54974,54947,
 54920,54892,54865,54837,54810,54782,54755,54727,54699,54672,54644,54616,54588,54560,54533,54505,
 54477,54449,54421,54393,54365,54337,54308,54280,54252,54224,54196,54167,54139,54111,54082,54054,
 54026,53997,53969,53940,53911,53883,53854,53826,53797,53768,53739,53711,53682,53653,53624,53595,
 53566,53537,53508,53479,53450,53421,53392,53363,53334,53304,53275,53246,53216,53187,53158,53128,
 53099,53069,53040,53010,52981,52951,52922,52892,52862,52832,52803,52773,52743,52713,52683,52653,
 52624,52594,52564,52534,52503,52473,52443,52413,52383,52353,52322,52292,52262,52231,52201,52171,
 52140,52110,52079,52049,52018,51988,51957,51926,51896,51865,51834,51803,51773,51742,51711,51680,
 51649,51618,51587,51556,51525,51494,51463,51432,51401,51369,51338,51307,51276,51244,51213,51182,
 51150,51119,51087,51056,51024,50993,50961,50929,50898,50866,50834,50803,50771,50739,50707,50675,
 50644,50612,50580,50548,50516,50484,50452,50420,50387,50355,50323,50291,50259,50226,50194,50162,
 50129,50097,50065,50032,50000,49967,49935,49902,49869,49837,49804,49771,49739,49706,49673,49640,
 49608,49575,49542,49509,49476,49443,49410,49377,49344,49311,49278,49244,49211,49178,49145,49112,
 49078,49045,49012,48978,48945,48911,48878,48844,48811,48777,48744,48710,48676,48643,48609,48575,
 48542,48508,48474,48440,48406,48372,48338,48304,48271,48237,48202,48168,48134,48100,48066,48032,
 47998,47963,47929,47895,47860,47826,47792,47757,47723,47688,47654,47619,47585,47550,47516,47481,
 47446,47412,47377,47342,47308,47273,47238,47203,47168,47133,47098,47063,47028,46993,46958,46923,
 46888,46853,46818,46783,46747,46712,46677,46642,46606,46571,46536,46500,46465,46429,46394,46358,
 46323,46287,46252,46216,46180,46145,46109,46073,46037,46002,45966,45930,45894,45858,45822,45786,
 45750,45714,45678,45642,45606,45570,45534,45498,45462,45425,45389,45353,45316,45280,45244,45207,
 45171,45135,45098,45062,45025,44989,44952,44915,44879,44842,44806,44769,44732,44695,44659,44622,
 44585,44548,44511,44474,44437,44400,44363,44326,44289,44252,44215,44178,44141,44104,44067,44029,
 43992,43955,43918,43880,43843,43806,43768,43731,43693,43656,43618,43581,43543,43506,43468,43430,
 43393,43355,43317,43280,43242,43204,43166,43128,43091,43053,43015,42977,42939,42901,42863,42825,
 42787,42749,42711,42672,42634,42596,42558,42520,42481,42443,42405,42366,42328,42290,42251,42213,
 42174,42136,42097,42059,42020,41982,41943,41904,41866,41827,41788,41750,41711,41672,41633,41595,
 41556,41517,41478,41439,41400,41361,41322,41283,41244,41205,41166,41127,41088,41048,41009,40970,
 40931,40891,40852,40813,40773,40734,40695,40655,40616,40576,40537,40497,40458,40418,40379,40339,
 40300,40260,40220,40180,40141,40101,40061,40021,39982,39942,39902,39862,39822,39782,39742,39702,
 39662,39622,39582,39542,39502,39462,39422,39382,39341,39301,39261,39221,39180,39140,39100,39059,
 39019,38979,38938,38898,38857,38817,38776,38736,38695,38655,38614,38573,38533,38492,38451,38411,
 38370,38329,38288,38248,38207,38166,38125,38084,38043,38002,37961,37920,37879,37838,37797,37756,
 37715,37674,37633,37592,37551,37509,37468,37427,37386,37344,37303,37262,37220,37179,37137,37096,
 37055,37013,36972,36930,36889,36847,36805,36764,36722,36681,36639,36597,36556,36514,36472,36430,
 36388,36347,36305,36263,36221,36179,36137,36095,36053,36011,35969,35927,35885,35843,35801,35759,
 35717,35675,35633,35590,35548,35506,35464,35421,35379,35337,35294,35252,35210,35167,35125,35082,
 35040,34997,34955,34912,34870,34827,34785,34742,34699,34657,34614,34571,34529,34486,34443,34400,
 34358,34315,34272,34229,34186,34143,34100,34057,34015,33972,33929,33886,33843,33799,33756,33713,
 33670,33627,33584,33541,33498,33454,33411,33368,33325,33281,33238,33195,33151,33108,33065,33021,
 32978,32934,32891,32847,32804,32760,32717,32673,32630,32586,32542,32499,32455,32411,32368,32324,
 32280,32236,32193,32149,32105,32061,32017,31974,31930,31886,31842,31798,31754,31710,31666,31622,
 31578,31534,31490,31446,31402,31357,31313,31269,31225,31181,31136,31092,31048,31004,30959,30915,
 30871,30826,30782,30738,30693,30649,30604,30560,30515,30471,30426,30382,30337,30293,30248,30204,
 30159,30114,30070,30025,29980,29936,29891,29846,29801,29757,29712,29667,29622,29577,29533,29488,
 29443,29398,29353,29308,29263,29218,29173,29128,29083,29038,28993,28948,28903,28858,28812,28767,
 28722,28677,28632,28586,28541,28496,28451,28405,28360,28315,28269,28224,28179,28133,28088,28042,
 27997,27952,27906,27861,27815,27770,27724,27678,27633,27587,27542,27496,27450,27405,27359,27313,
 27268,27222,27176,27131,27085,27039,26993,26947,26902,26856,26810,26764,26718,26672,26626,26580,
 26534,26488,26442,26396,26350,26304,26258,26212,26166,26120,26074,26028,25982,25936,25889,25843,
 25797,25751,25705,25658,25612,25566,25520,25473,25427,25381,25334,25288,25241,25195,25149,25102,
 25056,25009,24963,24916,24870,24823,24777,24730,24684,24637,24591,24544,24497,24451,24404,24357,
 24311,24264,24217,24171,24124,24077,24030,23984,23937,23890,23843,23796,23750,23703,23656,23609,
 23562,23515,23468,23421,23374,23327,23280,23233,23186,23139,23092,23045,22998,22951,22904,22857,
 22810,22763,22716,22668,22621,22574,22527,22480,22433,22385,22338,22291,22243,22196,22149,22102,
 22054,22007,21960,21912,21865,21817,21770,21723,21675,21628,21580,21533,21485,21438,21390,21343,
 21295,21248,21200,21153,21105,21057,21010,20962,20915,20867,20819,20772,20724,20676,20629,20581,
 20533,20485,20438,20390,20342,20294,20246,20199,20151,20103,20055,20007,19959,19912,19864,19816,
 19768,19720,19672,19624,19576,19528,19480,19432,19384,19336,19288,19240,19192,19144,19096,19048,
 19000,18951,18903,18855,18807,18759,18711,18663,18614,18566,18518,18470,18421,18373,18325,18277,
 18228,18180,18132,18084,18035,17987,17939,17890,17842,17793,17745,17697,17648,17600,17551,17503,
 17455,17406,17358,17309,17261,17212,17164,17115,17067,17018,16970,16921,16872,16824,16775,16727,
 16678,16629,16581,16532,16484,16435,16386,16338,16289,16240,16191,16143,16094,16045,15997,15948,
 15899,15850,15802,15753,15704,15655,15606,15557,15509,15460,15411,15362,15313,15264,15215,15167,
 15118,15069,15020,14971,14922,14873,14824,14775,14726,14677,14628,14579,14530,14481,14432,14383,
 14334,14285,14236,14187,14138,14089,14040,13990,13941,13892,13843,13794,13745,13696,13646,13597,
 13548,13499,13450,13401,13351,13302,13253,13204,13154,13105,13056,13007,12957,12908,12859,12810,
 12760,12711,12662,12612,12563,12514,12464,12415,12366,12316,12267,12218,12168,12119,12069,12020,
 11970,11921,11872,11822,11773,11723,11674,11624,11575,11525,11476,11426,11377,11327,11278,11228,
 11179,11129,11080,11030,10981,10931,10882,10832,10782,10733,10683,10634,10584,10534,10485,10435,
 10386,10336,10286,10237,10187,10137,10088,10038,9988,9939,9889,9839,9790,9740,9690,9640,
 9591,9541,9491,9442,9392,9342,9292,9243,9193,9143,9093,9043,8994,8944,8894,8844,
 8794,8745,8695,8645,8595,8545,8496,8446,8396,8346,8296,8246,8196,8147,8097,8047,
 7997,7947,7897,7847,7797,7747,7697,7648,7598,7548,7498,7448,7398,7348,7298,7248,
 7198,7148,7098,7048,6998,6948,6898,6848,6798,6748,6698,6648,6598,6548,6498,6448,
 6398,6348,6298,6248,6198,6148,6098,6048,5998,5948,5898,5848,5798,5748,5697,5647,
 5597,5547,5497,5447,5397,5347,5297,5247,5197,5146,5096,5046,4996,4946,4896,4846,
 4796,4745,4695,4645,4595,4545,4495,4445,4394,4344,4294,4244,4194,4144,4093,4043,
 3993,3943,3893,3843,3792,3742,3692,3642,3592,3541,3491,3441,3391,3341,3291,3240,
 3190,3140,3090,3039,2989,2939,2889,2839,2788,2738,2688,2638,2587,2537,2487,2437,
 2387,2336,2286,2236,2186,2135,2085,2035,1985,1934,1884,1834,1784,1733,1683,1633,
 1583,1532,1482,1432,1382,1331,1281,1231,1181,1130,1080,1030,980,929,879,829,
 779,728,678,628,578,527,477,427,376,326,276,226,175,125,75,25,
 -25,-75,-125,-175,-226,-276,-326,-376,-427,-477,-527,-578,-628,-678,-728,-779,
 -829,-879,-929,-980,-1030,-1080,-1130,-1181,-1231,-1281,-1331,-1382,-1432,-1482,-1532,-1583,
 -1633,-1683,-1733,-1784,-1834,-1884,-1934,-1985,-2035,-2085,-2135,-2186,-2236,-2286,-2336,-2387,
 -2437,-2487,-2537,-2588,-2638,-2688,-2738,-2788,-2839,-2889,-2939,-2989,-3039,-3090,-3140,-3190,
 -3240,-3291,-3341,-3391,-3441,-3491,-3541,-3592,-3642,-3692,-3742,-3792,-3843,-3893,-3943,-3993,
 -4043,-4093,-4144,-4194,-4244,-4294,-4344,-4394,-4445,-4495,-4545,-4595,-4645,-4695,-4745,-4796,
 -4846,-4896,-4946,-4996,-5046,-5096,-5146,-5197,-5247,-5297,-5347,-5397,-5447,-5497,-5547,-5597,
 -5647,-5697,-5748,-5798,-5848,-5898,-5948,-5998,-6048,-6098,-6148,-6198,-6248,-6298,-6348,-6398,
 -6448,-6498,-6548,-6598,-6648,-6698,-6748,-6798,-6848,-6898,-6948,-6998,-7048,-7098,-7148,-7198,
 -7248,-7298,-7348,-7398,-7448,-7498,-7548,-7598,-7648,-7697,-7747,-7797,-7847,-7897,-7947,-7997,
 -8047,-8097,-8147,-8196,-8246,-8296,-8346,-8396,-8446,-8496,-8545,-8595,-8645,-8695,-8745,-8794,
 -8844,-8894,-8944,-8994,-9043,-9093,-9143,-9193,-9243,-9292,-9342,-9392,-9442,-9491,-9541,-9591,
 -9640,-9690,-9740,-9790,-9839,-9889,-9939,-9988,-10038,-10088,-10137,-10187,-10237,-10286,-10336,-10386,
 -10435,-10485,-10534,-10584,-10634,-10683,-10733,-10782,-10832,-10882,-10931,-10981,-11030,-11080,-11129,-11179,
 -11228,-11278,-11327,-11377,-11426,-11476,-11525,-11575,-11624,-11674,-11723,-11773,-11822,-11872,-11921,-11970,
 -12020,-12069,-12119,-12168,-12218,-12267,-12316,-12366,-12415,-12464,-12514,-12563,-12612,-12662,-12711,-12760,
 -12810,-12859,-12908,-12957,-13007,-13056,-13105,-13154,-13204,-13253,-13302,-13351,-13401,-13450,-13499,-13548,
 -13597,-13647,-13696,-13745,-13794,-13843,-13892,-13941,-13990,-14040,-14089,-14138,-14187,-14236,-14285,-14334,
 -14383,-14432,-14481,-14530,-14579,-14628,-14677,-14726,-14775,-14824,-14873,-14922,-14971,-15020,-15069,-15118,
 -15167,-15215,-15264,-15313,-15362,-15411,-15460,-15509,-15557,-15606,-15655,-15704,-15753,-15802,-15850,-15899,
 -15948,-15997,-16045,-16094,-16143,-16191,-16240,-16289,-16338,-16386,-16435,-16484,-16532,-16581,-16629,-16678,
 -16727,-16775,-16824,-16872,-16921,-16970,-17018,-17067,-17115,-17164,-17212,-17261,-17309,-17358,-17406,-17455,
 -17503,-17551,-17600,-17648,-17697,-17745,-17793,-17842,-17890,-17939,-17987,-18035,-18084,-18132,-18180,-18228,
 -18277,-18325,-18373,-18421,-18470,-18518,-18566,-18614,-18663,-18711,-18759,-18807,-18855,-18903,-18951,-19000,
 -19048,-19096,-19144,-19192,-19240,-19288,-19336,-19384,-19432,-19480,-19528,-19576,-19624,-19672,-19720,-19768,
 -19816,-19864,-19912,-19959,-20007,-20055,-20103,-20151,-20199,-20246,-20294,-20342,-20390,-20438,-20485,-20533,
 -20581,-20629,-20676,-20724,-20772,-20819,-20867,-20915,-20962,-21010,-21057,-21105,-21153,-21200,-21248,-21295,
 -21343,-21390,-21438,-21485,-21533,-21580,-21628,-21675,-21723,-21770,-21817,-21865,-21912,-21960,-22007,-22054,
 -22102,-22149,-22196,-22243,-22291,-22338,-22385,-22433,-22480,-22527,-22574,-22621,-22668,-22716,-22763,-22810,
 -22857,-22904,-22951,-22998,-23045,-23092,-23139,-23186,-23233,-23280,-23327,-23374,-23421,-23468,-23515,-23562,
 -23609,-23656,-23703,-23750,-23796,-23843,-23890,-23937,-23984,-24030,-24077,-24124,-24171,-24217,-24264,-24311,
 -24357,-24404,-24451,-24497,-24544,-24591,-24637,-24684,-24730,-24777,-24823,-24870,-24916,-24963,-25009,-25056,
 -25102,-25149,-25195,-25241,-25288,-25334,-25381,-25427,-25473,-25520,-25566,-25612,-25658,-25705,-25751,-25797,
 -25843,-25889,-25936,-25982,-26028,-26074,-26120,-26166,-26212,-26258,-26304,-26350,-26396,-26442,-26488,-26534,
 -26580,-26626,-26672,-26718,-26764,-26810,-26856,-26902,-26947,-26993,-27039,-27085,-27131,-27176,-27222,-27268,
 -27313,-27359,-27405,-27450,-27496,-27542,-27587,-27633,-27678,-27724,-27770,-27815,-27861,-27906,-27952,-27997,
 -28042,-28088,-28133,-28179,-28224,-28269,-28315,-28360,-28405,-28451,-28496,-28541,-28586,-28632,-28677,-28722,
 -28767,-28812,-28858,-28903,-28948,-28993,-29038,-29083,-29128,-29173,-29218,-29263,-29308,-29353,-29398,-29443,
 -29488,-29533,-29577,-29622,-29667,-29712,-29757,-29801,-29846,-29891,-29936,-29980,-30025,-30070,-30114,-30159,
 -30204,-30248,-30293,-30337,-30382,-30426,-30471,-30515,-30560,-30604,-30649,-30693,-30738,-30782,-30826,-30871,
 -30915,-30959,-31004,-31048,-31092,-31136,-31181,-31225,-31269,-31313,-31357,-31402,-31446,-31490,-31534,-31578,
 -31622,-31666,-31710,-31754,-31798,-31842,-31886,-31930,-31974,-32017,-32061,-32105,-32149,-32193,-32236,-32280,
 -32324,-32368,-32411,-32455,-32499,-32542,-32586,-32630,-32673,-32717,-32760,-32804,-32847,-32891,-32934,-32978,
 -33021,-33065,-33108,-33151,-33195,-33238,-33281,-33325,-33368,-33411,-33454,-33498,-33541,-33584,-33627,-33670,
 -33713,-33756,-33799,-33843,-33886,-33929,-33972,-34015,-34057,-34100,-34143,-34186,-34229,-34272,-34315,-34358,
 -34400,-34443,-34486,-34529,-34571,-34614,-34657,-34699,-34742,-34785,-34827,-34870,-34912,-34955,-34997,-35040,
 -35082,-35125,-35167,-35210,-35252,-35294,-35337,-35379,-35421,-35464,-35506,-35548,-35590,-35633,-35675,-35717,
 -35759,-35801,-35843,-35885,-35927,-35969,-36011,-36053,-36095,-36137,-36179,-36221,-36263,-36305,-36347,-36388,
 -36430,-36472,-36514,-36555,-36597,-36639,-36681,-36722,-36764,-36805,-36847,-36889,-36930,-36972,-37013,-37055,
 -37096,-37137,-37179,-37220,-37262,-37303,-37344,-37386,-37427,-37468,-37509,-37551,-37592,-37633,-37674,-37715,
 -37756,-37797,-37838,-37879,-37920,-37961,-38002,-38043,-38084,-38125,-38166,-38207,-38248,-38288,-38329,-38370,
 -38411,-38451,-38492,-38533,-38573,-38614,-38655,-38695,-38736,-38776,-38817,-38857,-38898,-38938,-38979,-39019,
 -39059,-39100,-39140,-39180,-39221,-39261,-39301,-39341,-39382,-39422,-39462,-39502,-39542,-39582,-39622,-39662,
 -39702,-39742,-39782,-39822,-39862,-39902,-39942,-39982,-40021,-40061,-40101,-40141,-40180,-40220,-40260,-40299,
 -40339,-40379,-40418,-40458,-40497,-40537,-40576,-40616,-40655,-40695,-40734,-40773,-40813,-40852,-40891,-40931,
 -40970,-41009,-41048,-41087,-41127,-41166,-41205,-41244,-41283,-41322,-41361,-41400,-41439,-41478,-41517,-41556,
 -41595,-41633,-41672,-41711,-41750,-41788,-41827,-41866,-41904,-41943,-41982,-42020,-42059,-42097,-42136,-42174,
 -42213,-42251,-42290,-42328,-42366,-42405,-42443,-42481,-42520,-42558,-42596,-42634,-42672,-42711,-42749,-42787,
 -42825,-42863,-42901,-42939,-42977,-43015,-43053,-43091,-43128,-43166,-43204,-43242,-43280,-43317,-43355,-43393,
 -43430,-43468,-43506,-43543,-43581,-43618,-43656,-43693,-43731,-43768,-43806,-43843,-43880,-43918,-43955,-43992,
 -44029,-44067,-44104,-44141,-44178,-44215,-44252,-44289,-44326,-44363,-44400,-44437,-44474,-44511,-44548,-44585,
 -44622,-44659,-44695,-44732,-44769,-44806,-44842,-44879,-44915,-44952,-44989,-45025,-45062,-45098,-45135,-45171,
 -45207,-45244,-45280,-45316,-45353,-45389,-45425,-45462,-45498,-45534,-45570,-45606,-45642,-45678,-45714,-45750,
 -45786,-45822,-45858,-45894,-45930,-45966,-46002,-46037,-46073,-46109,-46145,-46180,-46216,-46252,-46287,-46323,
 -46358,-46394,-46429,-46465,-46500,-46536,-46571,-46606,-46642,-46677,-46712,-46747,-46783,-46818,-46853,-46888,
 -46923,-46958,-46993,-47028,-47063,-47098,-47133,-47168,-47203,-47238,-47273,-47308,-47342,-47377,-47412,-47446,
 -47481,-47516,-47550,-47585,-47619,-47654,-47688,-47723,-47757,-47792,-47826,-47860,-47895,-47929,-47963,-47998,
 -48032,-48066,-48100,-48134,-48168,-48202,-48236,-48271,-48304,-48338,-48372,-48406,-48440,-48474,-48508,-48542,
 -48575,-48609,-48643,-48676,-48710,-48744,-48777,-48811,-48844,-48878,-48911,-48945,-48978,-49012,-49045,-49078,
 -49112,-49145,-49178,-49211,-49244,-49278,-49311,-49344,-49377,-49410,-49443,-49476,-49509,-49542,-49575,-49608,
 -49640,-49673,-49706,-49739,-49771,-49804,-49837,-49869,-49902,-49935,-49967,-50000,-50032,-50065,-50097,-50129,
 -50162,-50194,-50226,-50259,-50291,-50323,-50355,-50387,-50420,-50452,-50484,-50516,-50548,-50580,-50612,-50644,
 -50675,-50707,-50739,-50771,-50803,-50834,-50866,-50898,-50929,-50961,-50993,-51024,-51056,-51087,-51119,-51150,
 -51182,-51213,-51244,-51276,-51307,-51338,-51369,-51401,-51432,-51463,-51494,-51525,-51556,-51587,-51618,-51649,
 -51680,-51711,-51742,-51773,-51803,-51834,-51865,-51896,-51926,-51957,-51988,-52018,-52049,-52079,-52110,-52140,
 -52171,-52201,-52231,-52262,-52292,-52322,-52353,-52383,-52413,-52443,-52473,-52503,-52534,-52564,-52594,-52624,
 -52653,-52683,-52713,-52743,-52773,-52803,-52832,-52862,-52892,-52922,-52951,-52981,-53010,-53040,-53069,-53099,
 -53128,-53158,-53187,-53216,-53246,-53275,-53304,-53334,-53363,-53392,-53421,-53450,-53479,-53508,-53537,-53566,
 -53595,-53624,-53653,-53682,-53711,-53739,-53768,-53797,-53826,-53854,-53883,-53911,-53940,-53969,-53997,-54026,
 -54054,-54082,-54111,-54139,-54167,-54196,-54224,-54252,-54280,-54308,-54337,-54365,-54393,-54421,-54449,-54477,
 -54505,-54533,-54560,-54588,-54616,-54644,-54672,-54699,-54727,-54755,-54782,-54810,-54837,-54865,-54892,-54920,
 -54947,-54974,-55002,-55029,-55056,-55084,-55111,-55138,-55165,-55192,-55219,-55246,-55274,-55300,-55327,-55354,
 -55381,-55408,-55435,-55462,-55489,-55515,-55542,-55569,-55595,-55622,-55648,-55675,-55701,-55728,-55754,-55781,
 -55807,-55833,-55860,-55886,-55912,-55938,-55965,-55991,-56017,-56043,-56069,-56095,-56121,-56147,-56173,-56199,
 -56225,-56250,-56276,-56302,-56328,-56353,-56379,-56404,-56430,-56456,-56481,-56507,-56532,-56557,-56583,-56608,
 -56633,-56659,-56684,-56709,-56734,-56760,-56785,-56810,-56835,-56860,-56885,-56910,-56935,-56959,-56984,-57009,
 -57034,-57059,-57083,-57108,-57133,-57157,-57182,-57206,-57231,-57255,-57280,-57304,-57329,-57353,-57377,-57402,
 -57426,-57450,-57474,-57498,-57522,-57546,-57570,-57594,-57618,-57642,-57666,-57690,-57714,-57738,-57762,-57785,
 -57809,-57833,-57856,-57880,-57903,-57927,-57950,-57974,-57997,-58021,-58044,-58067,-58091,-58114,-58137,-58160,
 -58183,-58207,-58230,-58253,-58276,-58299,-58322,-58345,-58367,-58390,-58413,-58436,-58459,-58481,-58504,-58527,
 -58549,-58572,-58594,-58617,-58639,-58662,-58684,-58706,-58729,-58751,-58773,-58795,-58818,-58840,-58862,-58884,
 -58906,-58928,-58950,-58972,-58994,-59016,-59038,-59059,-59081,-59103,-59125,-59146,-59168,-59190,-59211,-59233,
 -59254,-59276,-59297,-59318,-59340,-59361,-59382,-59404,-59425,-59446,-59467,-59488,-59509,-59530,-59551,-59572,
 -59593,-59614,-59635,-59656,-59677,-59697,-59718,-59739,-59759,-59780,-59801,-59821,-59842,-59862,-59883,-59903,
 -59923,-59944,-59964,-59984,-60004,-60025,-60045,-60065,-60085,-60105,-60125,-60145,-60165,-60185,-60205,-60225,
 -60244,-60264,-60284,-60304,-60323,-60343,-60363,-60382,-60402,-60421,-60441,-60460,-60479,-60499,-60518,-60537,
 -60556,-60576,-60595,-60614,-60633,-60652,-60671,-60690,-60709,-60728,-60747,-60766,-60785,-60803,-60822,-60841,
 -60859,-60878,-60897,-60915,-60934,-60952,-60971,-60989,-61007,-61026,-61044,-61062,-61081,-61099,-61117,-61135,
 -61153,-61171,-61189,-61207,-61225,-61243,-61261,-61279,-61297,-61314,-61332,-61350,-61367,-61385,-61403,-61420,
 -61438,-61455,-61473,-61490,-61507,-61525,-61542,-61559,-61577,-61594,-61611,-61628,-61645,-61662,-61679,-61696,
 -61713,-61730,-61747,-61764,-61780,-61797,-61814,-61831,-61847,-61864,-61880,-61897,-61913,-61930,-61946,-61963,
 -61979,-61995,-62012,-62028,-62044,-62060,-62076,-62092,-62108,-62125,-62141,-62156,-62172,-62188,-62204,-62220,
 -62236,-62251,-62267,-62283,-62298,-62314,-62329,-62345,-62360,-62376,-62391,-62407,-62422,-62437,-62453,-62468,
 -62483,-62498,-62513,-62528,-62543,-62558,-62573,-62588,-62603,-62618,-62633,-62648,-62662,-62677,-62692,-62706,
 -62721,-62735,-62750,-62764,-62779,-62793,-62808,-62822,-62836,-62850,-62865,-62879,-62893,-62907,-62921,-62935,
 -62949,-62963,-62977,-62991,-63005,-63019,-63032,-63046,-63060,-63074,-63087,-63101,-63114,-63128,-63141,-63155,
 -63168,-63182,-63195,-63208,-63221,-63235,-63248,-63261,-63274,-63287,-63300,-63313,-63326,-63339,-63352,-63365,
 -63378,-63390,-63403,-63416,-63429,-63441,-63454,-63466,-63479,-63491,-63504,-63516,-63528,-63541,-63553,-63565,
 -63578,-63590,-63602,-63614,-63626,-63638,-63650,-63662,-63674,-63686,-63698,-63709,-63721,-63733,-63745,-63756,
 -63768,-63779,-63791,-63803,-63814,-63825,-63837,-63848,-63859,-63871,-63882,-63893,-63904,-63915,-63927,-63938,
 -63949,-63960,-63971,-63981,-63992,-64003,-64014,-64025,-64035,-64046,-64057,-64067,-64078,-64088,-64099,-64109,
 -64120,-64130,-64140,-64151,-64161,-64171,-64181,-64192,-64202,-64212,-64222,-64232,-64242,-64252,-64261,-64271,
 -64281,-64291,-64301,-64310,-64320,-64330,-64339,-64349,-64358,-64368,-64377,-64387,-64396,-64405,-64414,-64424,
 -64433,-64442,-64451,-64460,-64469,-64478,-64487,-64496,-64505,-64514,-64523,-64532,-64540,-64549,-64558,-64566,
 -64575,-64584,-64592,-64601,-64609,-64617,-64626,-64634,-64642,-64651,-64659,-64667,-64675,-64683,-64691,-64699,
 -64707,-64715,-64723,-64731,-64739,-64747,-64754,-64762,-64770,-64777,-64785,-64793,-64800,-64808,-64815,-64822,
 -64830,-64837,-64844,-64852,-64859,-64866,-64873,-64880,-64887,-64895,-64902,-64908,-64915,-64922,-64929,-64936,
 -64943,-64949,-64956,-64963,-64969,-64976,-64982,-64989,-64995,-65002,-65008,-65015,-65021,-65027,-65033,-65040,
 -65046,-65052,-65058,-65064,-65070,-65076,-65082,-65088,-65094,-65099,-65105,-65111,-65117,-65122,-65128,-65133,
 -65139,-65144,-65150,-65155,-65161,-65166,-65171,-65177,-65182,-65187,-65192,-65197,-65202,-65207,-65212,-65217,
 -65222,-65227,-65232,-65237,-65242,-65246,-65251,-65256,-65260,-65265,-65270,-65274,-65279,-65283,-65287,-65292,
 -65296,-65300,-65305,-65309,-65313,-65317,-65321,-65325,-65329,-65333,-65337,-65341,-65345,-65349,-65352,-65356,
 -65360,-65363,-65367,-65371,-65374,-65378,-65381,-65385,-65388,-65391,-65395,-65398,-65401,-65404,-65408,-65411,
 -65414,-65417,-65420,-65423,-65426,-65429,-65431,-65434,-65437,-65440,-65442,-65445,-65448,-65450,-65453,-65455,
 -65458,-65460,-65463,-65465,-65467,-65470,-65472,-65474,-65476,-65478,-65480,-65482,-65484,-65486,-65488,-65490,
 -65492,-65494,-65496,-65497,-65499,-65501,-65502,-65504,-65505,-65507,-65508,-65510,-65511,-65513,-65514,-65515,
 -65516,-65518,-65519,-65520,-65521,-65522,-65523,-65524,-65525,-65526,-65527,-65527,-65528,-65529,-65530,-65530,
 -65531,-65531,-65532,-65532,-65533,-65533,-65534,-65534,-65534,-65535,-65535,-65535,-65535,-65535,-65535,-65535,
 -65535,-65535,-65535,-65535,-65535,-65535,-65535,-65534,-65534,-65534,-65533,-65533,-65532,-65532,-65531,-65531,
 -65530,-65530,-65529,-65528,-65527,-65527,-65526,-65525,-65524,-65523,-65522,-65521,-65520,-65519,-65518,-65516,
 -65515,-65514,-65513,-65511,-65510,-65508,-65507,-65505,-65504,-65502,-65501,-65499,-65497,-65496,-65494,-65492,
 -65490,-65488,-65486,-65484,-65482,-65480,-65478,-65476,-65474,-65472,-65470,-65467,-65465,-65463,-65460,-65458,
 -65455,-65453,-65450,-65448,-65445,-65442,-65440,-65437,-65434,-65431,-65429,-65426,-65423,-65420,-65417,-65414,
 -65411,-65408,-65404,-65401,-65398,-65395,-65391,-65388,-65385,-65381,-65378,-65374,-65371,-65367,-65363,-65360,
 -65356,-65352,-65349,-65345,-65341,-65337,-65333,-65329,-65325,-65321,-65317,-65313,-65309,-65305,-65300,-65296,
 -65292,-65287,-65283,-65279,-65274,-65270,-65265,-65260,-65256,-65251,-65246,-65242,-65237,-65232,-65227,-65222,
 -65217,-65212,-65207,-65202,-65197,-65192,-65187,-65182,-65177,-65171,-65166,-65161,-65155,-65150,-65144,-65139,
 -65133,-65128,-65122,-65117,-65111,-65105,-65099,-65094,-65088,-65082,-65076,-65070,-65064,-65058,-65052,-65046,
 -65040,-65033,-65027,-65021,-65015,-65008,-65002,-64995,-64989,-64982,-64976,-64969,-64963,-64956,-64949,-64943,
 -64936,-64929,-64922,-64915,-64908,-64902,-64895,-64887,-64880,-64873,-64866,-64859,-64852,-64844,-64837,-64830,
 -64822,-64815,-64808,-64800,-64793,-64785,-64777,-64770,-64762,-64754,-64747,-64739,-64731,-64723,-64715,-64707,
 -64699,-64691,-64683,-64675,-64667,-64659,-64651,-64642,-64634,-64626,-64617,-64609,-64601,-64592,-64584,-64575,
 -64566,-64558,-64549,-64540,-64532,-64523,-64514,-64505,-64496,-64487,-64478,-64469,-64460,-64451,-64442,-64433,
 -64424,-64414,-64405,-64396,-64387,-64377,-64368,-64358,-64349,-64339,-64330,-64320,-64310,-64301,-64291,-64281,
 -64271,-64261,-64252,-64242,-64232,-64222,-64212,-64202,-64192,-64181,-64171,-64161,-64151,-64140,-64130,-64120,
 -64109,-64099,-64088,-64078,-64067,-64057,-64046,-64035,-64025,-64014,-64003,-63992,-63981,-63971,-63960,-63949,
 -63938,-63927,-63915,-63904,-63893,-63882,-63871,-63859,-63848,-63837,-63825,-63814,-63803,-63791,-63779,-63768,
 -63756,-63745,-63733,-63721,-63709,-63698,-63686,-63674,-63662,-63650,-63638,-63626,-63614,-63602,-63590,-63578,
 -63565,-63553,-63541,-63528,-63516,-63504,-63491,-63479,-63466,-63454,-63441,-63429,-63416,-63403,-63390,-63378,
 -63365,-63352,-63339,-63326,-63313,-63300,-63287,-63274,-63261,-63248,-63235,-63221,-63208,-63195,-63182,-63168,
 -63155,-63141,-63128,-63114,-63101,-63087,-63074,-63060,-63046,-63032,-63019,-63005,-62991,-62977,-62963,-62949,
 -62935,-62921,-62907,-62893,-62879,-62865,-62850,-62836,-62822,-62808,-62793,-62779,-62764,-62750,-62735,-62721,
 -62706,-62692,-62677,-62662,-62648,-62633,-62618,-62603,-62588,-62573,-62558,-62543,-62528,-62513,-62498,-62483,
 -62468,-62453,-62437,-62422,-62407,-62391,-62376,-62360,-62345,-62329,-62314,-62298,-62283,-62267,-62251,-62236,
 -62220,-62204,-62188,-62172,-62156,-62141,-62125,-62108,-62092,-62076,-62060,-62044,-62028,-62012,-61995,-61979,
 -61963,-61946,-61930,-61913,-61897,-61880,-61864,-61847,-61831,-61814,-61797,-61780,-61764,-61747,-61730,-61713,
 -61696,-61679,-61662,-61645,-61628,-61611,-61594,-61577,-61559,-61542,-61525,-61507,-61490,-61473,-61455,-61438,
 -61420,-61403,-61385,-61367,-61350,-61332,-61314,-61297,-61279,-61261,-61243,-61225,-61207,-61189,-61171,-61153,
 -61135,-61117,-61099,-61081,-61062,-61044,-61026,-61007,-60989,-60971,-60952,-60934,-60915,-60897,-60878,-60859,
 -60841,-60822,-60803,-60785,-60766,-60747,-60728,-60709,-60690,-60671,-60652,-60633,-60614,-60595,-60576,-60556,
 -60537,-60518,-60499,-60479,-60460,-60441,-60421,-60402,-60382,-60363,-60343,-60323,-60304,-60284,-60264,-60244,
 -60225,-60205,-60185,-60165,-60145,-60125,-60105,-60085,-60065,-60045,-60025,-60004,-59984,-59964,-59944,-59923,
 -59903,-59883,-59862,-59842,-59821,-59801,-59780,-59759,-59739,-59718,-59697,-59677,-59656,-59635,-59614,-59593,
 -59572,-59551,-59530,-59509,-59488,-59467,-59446,-59425,-59404,-59382,-59361,-59340,-59318,-59297,-59276,-59254,
 -59233,-59211,-59189,-59168,-59146,-59125,-59103,-59081,-59059,-59038,-59016,-58994,-58972,-58950,-58928,-58906,
 -58884,-58862,-58840,-58818,-58795,-58773,-58751,-58729,-58706,-58684,-58662,-58639,-58617,-58594,-58572,-58549,
 -58527,-58504,-58481,-58459,-58436,-58413,-58390,-58367,-58345,-58322,-58299,-58276,-58253,-58230,-58207,-58183,
 -58160,-58137,-58114,-58091,-58067,-58044,-58021,-57997,-57974,-57950,-57927,-57903,-57880,-57856,-57833,-57809,
 -57785,-57762,-57738,-57714,-57690,-57666,-57642,-57618,-57594,-57570,-57546,-57522,-57498,-57474,-57450,-57426,
 -57402,-57377,-57353,-57329,-57304,-57280,-57255,-57231,-57206,-57182,-57157,-57133,-57108,-57083,-57059,-57034,
 -57009,-56984,-56959,-56935,-56910,-56885,-56860,-56835,-56810,-56785,-56760,-56734,-56709,-56684,-56659,-56633,
 -56608,-56583,-56557,-56532,-56507,-56481,-56456,-56430,-56404,-56379,-56353,-56328,-56302,-56276,-56250,-56225,
 -56199,-56173,-56147,-56121,-56095,-56069,-56043,-56017,-55991,-55965,-55938,-55912,-55886,-55860,-55833,-55807,
 -55781,-55754,-55728,-55701,-55675,-55648,-55622,-55595,-55569,-55542,-55515,-55489,-55462,-55435,-55408,-55381,
 -55354,-55327,-55300,-55274,-55246,-55219,-55192,-55165,-55138,-55111,-55084,-55056,-55029,-55002,-54974,-54947,
 -54920,-54892,-54865,-54837,-54810,-54782,-54755,-54727,-54699,-54672,-54644,-54616,-54588,-54560,-54533,-54505,
 -54477,-54449,-54421,-54393,-54365,-54337,-54308,-54280,-54252,-54224,-54196,-54167,-54139,-54111,-54082,-54054,
 -54026,-53997,-53969,-53940,-53911,-53883,-53854,-53826,-53797,-53768,-53739,-53711,-53682,-53653,-53624,-53595,
 -53566,-53537,-53508,-53479,-53450,-53421,-53392,-53363,-53334,-53304,-53275,-53246,-53216,-53187,-53158,-53128,
 -53099,-53069,-53040,-53010,-52981,-52951,-52922,-52892,-52862,-52832,-52803,-52773,-52743,-52713,-52683,-52653,
 -52624,-52594,-52564,-52534,-52503,-52473,-52443,-52413,-52383,-52353,-52322,-52292,-52262,-52231,-52201,-52171,
 -52140,-52110,-52079,-52049,-52018,-51988,-51957,-51926,-51896,-51865,-51834,-51803,-51773,-51742,-51711,-51680,
 -51649,-51618,-51587,-51556,-51525,-51494,-51463,-51432,-51401,-51369,-51338,-51307,-51276,-51244,-51213,-51182,
 -51150,-51119,-51087,-51056,-51024,-50993,-50961,-50929,-50898,-50866,-50834,-50803,-50771,-50739,-50707,-50675,
 -50644,-50612,-50580,-50548,-50516,-50484,-50452,-50420,-50387,-50355,-50323,-50291,-50259,-50226,-50194,-50162,
 -50129,-50097,-50065,-50032,-50000,-49967,-49935,-49902,-49869,-49837,-49804,-49771,-49739,-49706,-49673,-49640,
 -49608,-49575,-49542,-49509,-49476,-49443,-49410,-49377,-49344,-49311,-49278,-49244,-49211,-49178,-49145,-49112,
 -49078,-49045,-49012,-48978,-48945,-48911,-48878,-48844,-48811,-48777,-48744,-48710,-48676,-48643,-48609,-48575,
 -48542,-48508,-48474,-48440,-48406,-48372,-48338,-48305,-48271,-48237,-48202,-48168,-48134,-48100,-48066,-48032,
 -47998,-47963,-47929,-47895,-47860,-47826,-47792,-47757,-47723,-47688,-47654,-47619,-47585,-47550,-47516,-47481,
 -47446,-47412,-47377,-47342,-47307,-47273,-47238,-47203,-47168,-47133,-47098,-47063,-47028,-46993,-46958,-46923,
 -46888,-46853,-46818,-46783,-46747,-46712,-46677,-46642,-46606,-46571,-46536,-46500,-46465,-46429,-46394,-46358,
 -46323,-46287,-46251,-46216,-46180,-46145,-46109,-46073,-46037,-46002,-45966,-45930,-45894,-45858,-45822,-45786,
 -45750,-45714,-45678,-45642,-45606,-45570,-45534,-45498,-45462,-45425,-45389,-45353,-45316,-45280,-45244,-45207,
 -45171,-45135,-45098,-45062,-45025,-44989,-44952,-44915,-44879,-44842,-44806,-44769,-44732,-44695,-44659,-44622,
 -44585,-44548,-44511,-44474,-44437,-44400,-44363,-44326,-44289,-44252,-44215,-44178,-44141,-44104,-44067,-44029,
 -43992,-43955,-43918,-43880,-43843,-43806,-43768,-43731,-43693,-43656,-43618,-43581,-43543,-43506,-43468,-43430,
 -43393,-43355,-43317,-43280,-43242,-43204,-43166,-43128,-43091,-43053,-43015,-42977,-42939,-42901,-42863,-42825,
 -42787,-42749,-42711,-42672,-42634,-42596,-42558,-42520,-42481,-42443,-42405,-42366,-42328,-42290,-42251,-42213,
 -42174,-42136,-42097,-42059,-42020,-41982,-41943,-41904,-41866,-41827,-41788,-41750,-41711,-41672,-41633,-41595,
 -41556,-41517,-41478,-41439,-41400,-41361,-41322,-41283,-41244,-41205,-41166,-41127,-41087,-41048,-41009,-40970,
 -40931,-40891,-40852,-40813,-40773,-40734,-40695,-40655,-40616,-40576,-40537,-40497,-40458,-40418,-40379,-40339,
 -40299,-40260,-40220,-40180,-40141,-40101,-40061,-40021,-39982,-39942,-39902,-39862,-39822,-39782,-39742,-39702,
 -39662,-39622,-39582,-39542,-39502,-39462,-39422,-39382,-39341,-39301,-39261,-39221,-39180,-39140,-39100,-39059,
 -39019,-38979,-38938,-38898,-38857,-38817,-38776,-38736,-38695,-38655,-38614,-38573,-38533,-38492,-38451,-38411,
 -38370,-38329,-38288,-38248,-38207,-38166,-38125,-38084,-38043,-38002,-37961,-37920,-37879,-37838,-37797,-37756,
 -37715,-37674,-37633,-37592,-37550,-37509,-37468,-37427,-37386,-37344,-37303,-37262,-37220,-37179,-37137,-37096,
 -37055,-37013,-36972,-36930,-36889,-36847,-36805,-36764,-36722,-36681,-36639,-36597,-36556,-36514,-36472,-36430,
 -36388,-36347,-36305,-36263,-36221,-36179,-36137,-36095,-36053,-36011,-35969,-35927,-35885,-35843,-35801,-35759,
 -35717,-35675,-35633,-35590,-35548,-35506,-35464,-35421,-35379,-35337,-35294,-35252,-35210,-35167,-35125,-35082,
 -35040,-34997,-34955,-34912,-34870,-34827,-34785,-34742,-34699,-34657,-34614,-34571,-34529,-34486,-34443,-34400,
 -34358,-34315,-34272,-34229,-34186,-34143,-34100,-34057,-34015,-33972,-33929,-33886,-33843,-33799,-33756,-33713,
 -33670,-33627,-33584,-33541,-33498,-33454,-33411,-33368,-33325,-33281,-33238,-33195,-33151,-33108,-33065,-33021,
 -32978,-32934,-32891,-32847,-32804,-32760,-32717,-32673,-32630,-32586,-32542,-32499,-32455,-32411,-32368,-32324,
 -32280,-32236,-32193,-32149,-32105,-32061,-32017,-31974,-31930,-31886,-31842,-31798,-31754,-31710,-31666,-31622,
 -31578,-31534,-31490,-31446,-31402,-31357,-31313,-31269,-31225,-31181,-31136,-31092,-31048,-31004,-30959,-30915,
 -30871,-30826,-30782,-30738,-30693,-30649,-30604,-30560,-30515,-30471,-30426,-30382,-30337,-30293,-30248,-30204,
 -30159,-30114,-30070,-30025,-29980,-29936,-29891,-29846,-29801,-29757,-29712,-29667,-29622,-29577,-29533,-29488,
 -29443,-29398,-29353,-29308,-29263,-29218,-29173,-29128,-29083,-29038,-28993,-28948,-28903,-28858,-28812,-28767,
 -28722,-28677,-28632,-28586,-28541,-28496,-28451,-28405,-28360,-28315,-28269,-28224,-28179,-28133,-28088,-28042,
 -27997,-27952,-27906,-27861,-27815,-27770,-27724,-27678,-27633,-27587,-27542,-27496,-27450,-27405,-27359,-27313,
 -27268,-27222,-27176,-27131,-27085,-27039,-26993,-26947,-26902,-26856,-26810,-26764,-26718,-26672,-26626,-26580,
 -26534,-26488,-26442,-26396,-26350,-26304,-26258,-26212,-26166,-26120,-26074,-26028,-25982,-25936,-25889,-25843,
 -25797,-25751,-25705,-25658,-25612,-25566,-25520,-25473,-25427,-25381,-25334,-25288,-25241,-25195,-25149,-25102,
 -25056,-25009,-24963,-24916,-24870,-24823,-24777,-24730,-24684,-24637,-24591,-24544,-24497,-24451,-24404,-24357,
 -24311,-24264,-24217,-24171,-24124,-24077,-24030,-23984,-23937,-23890,-23843,-23796,-23750,-23703,-23656,-23609,
 -23562,-23515,-23468,-23421,-23374,-23327,-23280,-23233,-23186,-23139,-23092,-23045,-22998,-22951,-22904,-22857,
 -22810,-22763,-22716,-22668,-22621,-22574,-22527,-22480,-22432,-22385,-22338,-22291,-22243,-22196,-22149,-22102,
 -22054,-22007,-21960,-21912,-21865,-21817,-21770,-21723,-21675,-21628,-21580,-21533,-21485,-21438,-21390,-21343,
 -21295,-21248,-21200,-21153,-21105,-21057,-21010,-20962,-20915,-20867,-20819,-20772,-20724,-20676,-20629,-20581,
 -20533,-20485,-20438,-20390,-20342,-20294,-20246,-20199,-20151,-20103,-20055,-20007,-19959,-19912,-19864,-19816,
 -19768,-19720,-19672,-19624,-19576,-19528,-19480,-19432,-19384,-19336,-19288,-19240,-19192,-19144,-19096,-19048,
 -19000,-18951,-18903,-18855,-18807,-18759,-18711,-18663,-18614,-18566,-18518,-18470,-18421,-18373,-18325,-18277,
 -18228,-18180,-18132,-18084,-18035,-17987,-17939,-17890,-17842,-17793,-17745,-17697,-17648,-17600,-17551,-17503,
 -17455,-17406,-17358,-17309,-17261,-17212,-17164,-17115,-17067,-17018,-16970,-16921,-16872,-16824,-16775,-16727,
 -16678,-16629,-16581,-16532,-16484,-16435,-16386,-16338,-16289,-16240,-16191,-16143,-16094,-16045,-15997,-15948,
 -15899,-15850,-15802,-15753,-15704,-15655,-15606,-15557,-15509,-15460,-15411,-15362,-15313,-15264,-15215,-15167,
 -15118,-15069,-15020,-14971,-14922,-14873,-14824,-14775,-14726,-14677,-14628,-14579,-14530,-14481,-14432,-14383,
 -14334,-14285,-14236,-14187,-14138,-14089,-14040,-13990,-13941,-13892,-13843,-13794,-13745,-13696,-13647,-13597,
 -13548,-13499,-13450,-13401,-13351,-13302,-13253,-13204,-13154,-13105,-13056,-13007,-12957,-12908,-12859,-12810,
 -12760,-12711,-12662,-12612,-12563,-12514,-12464,-12415,-12366,-12316,-12267,-12217,-12168,-12119,-12069,-12020,
 -11970,-11921,-11872,-11822,-11773,-11723,-11674,-11624,-11575,-11525,-11476,-11426,-11377,-11327,-11278,-11228,
 -11179,-11129,-11080,-11030,-10981,-10931,-10882,-10832,-10782,-10733,-10683,-10634,-10584,-10534,-10485,-10435,
 -10386,-10336,-10286,-10237,-10187,-10137,-10088,-10038,-9988,-9939,-9889,-9839,-9790,-9740,-9690,-9640,
 -9591,-9541,-9491,-9442,-9392,-9342,-9292,-9243,-9193,-9143,-9093,-9043,-8994,-8944,-8894,-8844,
 -8794,-8745,-8695,-8645,-8595,-8545,-8496,-8446,-8396,-8346,-8296,-8246,-8196,-8147,-8097,-8047,
 -7997,-7947,-7897,-7847,-7797,-7747,-7697,-7648,-7598,-7548,-7498,-7448,-7398,-7348,-7298,-7248,
 -7198,-7148,-7098,-7048,-6998,-6948,-6898,-6848,-6798,-6748,-6698,-6648,-6598,-6548,-6498,-6448,
 -6398,-6348,-6298,-6248,-6198,-6148,-6098,-6048,-5998,-5948,-5898,-5848,-5798,-5747,-5697,-5647,
 -5597,-5547,-5497,-5447,-5397,-5347,-5297,-5247,-5197,-5146,-5096,-5046,-4996,-4946,-4896,-4846,
 -4796,-4745,-4695,-4645,-4595,-4545,-4495,-4445,-4394,-4344,-4294,-4244,-4194,-4144,-4093,-4043,
 -3993,-3943,-3893,-3843,-3792,-3742,-3692,-3642,-3592,-3541,-3491,-3441,-3391,-3341,-3291,-3240,
 -3190,-3140,-3090,-3039,-2989,-2939,-2889,-2839,-2788,-2738,-2688,-2638,-2588,-2537,-2487,-2437,
 -2387,-2336,-2286,-2236,-2186,-2135,-2085,-2035,-1985,-1934,-1884,-1834,-1784,-1733,-1683,-1633,
 -1583,-1532,-1482,-1432,-1382,-1331,-1281,-1231,-1181,-1130,-1080,-1030,-980,-929,-879,-829,
 -779,-728,-678,-628,-578,-527,-477,-427,-376,-326,-276,-226,-175,-125,-75,-25,
 25,75,125,175,226,276,326,376,427,477,527,578,628,678,728,779,
 829,879,929,980,1030,1080,1130,1181,1231,1281,1331,1382,1432,1482,1532,1583,
 1633,1683,1733,1784,1834,1884,1934,1985,2035,2085,2135,2186,2236,2286,2336,2387,
 2437,2487,2537,2587,2638,2688,2738,2788,2839,2889,2939,2989,3039,3090,3140,3190,
 3240,3291,3341,3391,3441,3491,3542,3592,3642,3692,3742,3792,3843,3893,3943,3993,
 4043,4093,4144,4194,4244,4294,4344,4394,4445,4495,4545,4595,4645,4695,4745,4796,
 4846,4896,4946,4996,5046,5096,5146,5197,5247,5297,5347,5397,5447,5497,5547,5597,
 5647,5697,5747,5798,5848,5898,5948,5998,6048,6098,6148,6198,6248,6298,6348,6398,
 6448,6498,6548,6598,6648,6698,6748,6798,6848,6898,6948,6998,7048,7098,7148,7198,
 7248,7298,7348,7398,7448,7498,7548,7598,7648,7697,7747,7797,7847,7897,7947,7997,
 8047,8097,8147,8196,8246,8296,8346,8396,8446,8496,8545,8595,8645,8695,8745,8794,
 8844,8894,8944,8994,9043,9093,9143,9193,9243,9292,9342,9392,9442,9491,9541,9591,
 9640,9690,9740,9790,9839,9889,9939,9988,10038,10088,10137,10187,10237,10286,10336,10386,
 10435,10485,10534,10584,10634,10683,10733,10782,10832,10882,10931,10981,11030,11080,11129,11179,
 11228,11278,11327,11377,11426,11476,11525,11575,11624,11674,11723,11773,11822,11872,11921,11970,
 12020,12069,12119,12168,12218,12267,12316,12366,12415,12464,12514,12563,12612,12662,12711,12760,
 12810,12859,12908,12957,13007,13056,13105,13154,13204,13253,13302,13351,13401,13450,13499,13548,
 13597,13647,13696,13745,13794,13843,13892,13941,13990,14040,14089,14138,14187,14236,14285,14334,
 14383,14432,14481,14530,14579,14628,14677,14726,14775,14824,14873,14922,14971,15020,15069,15118,
 15167,15215,15264,15313,15362,15411,15460,15509,15557,15606,15655,15704,15753,15802,15850,15899,
 15948,15997,16045,16094,16143,16191,16240,16289,16338,16386,16435,16484,16532,16581,16629,16678,
 16727,16775,16824,16872,16921,16970,17018,17067,17115,17164,17212,17261,17309,17358,17406,17455,
 17503,17551,17600,17648,17697,17745,17793,17842,17890,17939,17987,18035,18084,18132,18180,18228,
 18277,18325,18373,18421,18470,18518,18566,18614,18663,18711,18759,18807,18855,18903,18951,19000,
 19048,19096,19144,19192,19240,19288,19336,19384,19432,19480,19528,19576,19624,19672,19720,19768,
 19816,19864,19912,19959,20007,20055,20103,20151,20199,20246,20294,20342,20390,20438,20485,20533,
 20581,20629,20676,20724,20772,20819,20867,20915,20962,21010,21057,21105,21153,21200,21248,21295,
 21343,21390,21438,21485,21533,21580,21628,21675,21723,21770,21817,21865,21912,21960,22007,22054,
 22102,22149,22196,22243,22291,22338,22385,22432,22480,22527,22574,22621,22668,22716,22763,22810,
 22857,22904,22951,22998,23045,23092,23139,23186,23233,23280,23327,23374,23421,23468,23515,23562,
 23609,23656,23703,23750,23796,23843,23890,23937,23984,24030,24077,24124,24171,24217,24264,24311,
 24357,24404,24451,24497,24544,24591,24637,24684,24730,24777,24823,24870,24916,24963,25009,25056,
 25102,25149,25195,25241,25288,25334,25381,25427,25473,25520,25566,25612,25658,25705,25751,25797,
 25843,25889,25936,25982,26028,26074,26120,26166,26212,26258,26304,26350,26396,26442,26488,26534,
 26580,26626,26672,26718,26764,26810,26856,26902,26947,26993,27039,27085,27131,27176,27222,27268,
 27313,27359,27405,27450,27496,27542,27587,27633,27678,27724,27770,27815,27861,27906,27952,27997,
 28042,28088,28133,28179,28224,28269,28315,28360,28405,28451,28496,28541,28586,28632,28677,28722,
 28767,28812,28858,28903,28948,28993,29038,29083,29128,29173,29218,29263,29308,29353,29398,29443,
 29488,29533,29577,29622,29667,29712,29757,29801,29846,29891,29936,29980,30025,30070,30114,30159,
 30204,30248,30293,30337,30382,30427,30471,30516,30560,30604,30649,30693,30738,30782,30826,30871,
 30915,30959,31004,31048,31092,31136,31181,31225,31269,31313,31357,31402,31446,31490,31534,31578,
 31622,31666,31710,31754,31798,31842,31886,31930,31974,32017,32061,32105,32149,32193,32236,32280,
 32324,32368,32411,32455,32499,32542,32586,32630,32673,32717,32760,32804,32847,32891,32934,32978,
 33021,33065,33108,33151,33195,33238,33281,33325,33368,33411,33454,33498,33541,33584,33627,33670,
 33713,33756,33799,33843,33886,33929,33972,34015,34057,34100,34143,34186,34229,34272,34315,34358,
 34400,34443,34486,34529,34571,34614,34657,34699,34742,34785,34827,34870,34912,34955,34997,35040,
 35082,35125,35167,35210,35252,35294,35337,35379,35421,35464,35506,35548,35590,35633,35675,35717,
 35759,35801,35843,35885,35927,35969,36011,36053,36095,36137,36179,36221,36263,36305,36347,36388,
 36430,36472,36514,36556,36597,36639,36681,36722,36764,36805,36847,36889,36930,36972,37013,37055,
 37096,37137,37179,37220,37262,37303,37344,37386,37427,37468,37509,37551,37592,37633,37674,37715,
 37756,37797,37838,37879,37920,37961,38002,38043,38084,38125,38166,38207,38248,38288,38329,38370,
 38411,38451,38492,38533,38573,38614,38655,38695,38736,38776,38817,38857,38898,38938,38979,39019,
 39059,39100,39140,39180,39221,39261,39301,39341,39382,39422,39462,39502,39542,39582,39622,39662,
 39702,39742,39782,39822,39862,39902,39942,39982,40021,40061,40101,40141,40180,40220,40260,40299,
 40339,40379,40418,40458,40497,40537,40576,40616,40655,40695,40734,40773,40813,40852,40891,40931,
 40970,41009,41048,41087,41127,41166,41205,41244,41283,41322,41361,41400,41439,41478,41517,41556,
 41595,41633,41672,41711,41750,41788,41827,41866,41904,41943,41982,42020,42059,42097,42136,42174,
 42213,42251,42290,42328,42366,42405,42443,42481,42520,42558,42596,42634,42672,42711,42749,42787,
 42825,42863,42901,42939,42977,43015,43053,43091,43128,43166,43204,43242,43280,43317,43355,43393,
 43430,43468,43506,43543,43581,43618,43656,43693,43731,43768,43806,43843,43880,43918,43955,43992,
 44029,44067,44104,44141,44178,44215,44252,44289,44326,44363,44400,44437,44474,44511,44548,44585,
 44622,44659,44695,44732,44769,44806,44842,44879,44915,44952,44989,45025,45062,45098,45135,45171,
 45207,45244,45280,45316,45353,45389,45425,45462,45498,45534,45570,45606,45642,45678,45714,45750,
 45786,45822,45858,45894,45930,45966,46002,46037,46073,46109,46145,46180,46216,46252,46287,46323,
 46358,46394,46429,46465,46500,46536,46571,46606,46642,46677,46712,46747,46783,46818,46853,46888,
 46923,46958,46993,47028,47063,47098,47133,47168,47203,47238,47273,47308,47342,47377,47412,47446,
 47481,47516,47550,47585,47619,47654,47688,47723,47757,47792,47826,47861,47895,47929,47963,47998,
 48032,48066,48100,48134,48168,48202,48237,48271,48305,48338,48372,48406,48440,48474,48508,48542,
 48575,48609,48643,48676,48710,48744,48777,48811,48844,48878,48911,48945,48978,49012,49045,49078,
 49112,49145,49178,49211,49244,49278,49311,49344,49377,49410,49443,49476,49509,49542,49575,49608,
 49640,49673,49706,49739,49771,49804,49837,49869,49902,49935,49967,50000,50032,50064,50097,50129,
 50162,50194,50226,50259,50291,50323,50355,50387,50420,50452,50484,50516,50548,50580,50612,50644,
 50675,50707,50739,50771,50803,50834,50866,50898,50929,50961,50993,51024,51056,51087,51119,51150,
 51182,51213,51244,51276,51307,51338,51369,51401,51432,51463,51494,51525,51556,51587,51618,51649,
 51680,51711,51742,51773,51803,51834,51865,51896,51926,51957,51988,52018,52049,52079,52110,52140,
 52171,52201,52231,52262,52292,52322,52353,52383,52413,52443,52473,52503,52534,52564,52594,52624,
 52653,52683,52713,52743,52773,52803,52832,52862,52892,52922,52951,52981,53010,53040,53069,53099,
 53128,53158,53187,53216,53246,53275,53304,53334,53363,53392,53421,53450,53479,53508,53537,53566,
 53595,53624,53653,53682,53711,53739,53768,53797,53826,53854,53883,53912,53940,53969,53997,54026,
 54054,54082,54111,54139,54167,54196,54224,54252,54280,54309,54337,54365,54393,54421,54449,54477,
 54505,54533,54560,54588,54616,54644,54672,54699,54727,54755,54782,54810,54837,54865,54892,54920,
 54947,54974,55002,55029,55056,55084,55111,55138,55165,55192,55219,55246,55274,55300,55327,55354,
 55381,55408,55435,55462,55489,55515,55542,55569,55595,55622,55648,55675,55701,55728,55754,55781,
 55807,55833,55860,55886,55912,55938,55965,55991,56017,56043,56069,56095,56121,56147,56173,56199,
 56225,56250,56276,56302,56328,56353,56379,56404,56430,56456,56481,56507,56532,56557,56583,56608,
 56633,56659,56684,56709,56734,56760,56785,56810,56835,56860,56885,56910,56935,56959,56984,57009,
 57034,57059,57083,57108,57133,57157,57182,57206,57231,57255,57280,57304,57329,57353,57377,57402,
 57426,57450,57474,57498,57522,57546,57570,57594,57618,57642,57666,57690,57714,57738,57762,57785,
 57809,57833,57856,57880,57903,57927,57950,57974,57997,58021,58044,58067,58091,58114,58137,58160,
 58183,58207,58230,58253,58276,58299,58322,58345,58367,58390,58413,58436,58459,58481,58504,58527,
 58549,58572,58594,58617,58639,58662,58684,58706,58729,58751,58773,58795,58818,58840,58862,58884,
 58906,58928,58950,58972,58994,59016,59038,59059,59081,59103,59125,59146,59168,59190,59211,59233,
 59254,59276,59297,59318,59340,59361,59382,59404,59425,59446,59467,59488,59509,59530,59551,59572,
 59593,59614,59635,59656,59677,59697,59718,59739,59759,59780,59801,59821,59842,59862,59883,59903,
 59923,59944,59964,59984,60004,60025,60045,60065,60085,60105,60125,60145,60165,60185,60205,60225,
 60244,60264,60284,60304,60323,60343,60363,60382,60402,60421,60441,60460,60479,60499,60518,60537,
 60556,60576,60595,60614,60633,60652,60671,60690,60709,60728,60747,60766,60785,60803,60822,60841,
 60859,60878,60897,60915,60934,60952,60971,60989,61007,61026,61044,61062,61081,61099,61117,61135,
 61153,61171,61189,61207,61225,61243,61261,61279,61297,61314,61332,61350,61367,61385,61403,61420,
 61438,61455,61473,61490,61507,61525,61542,61559,61577,61594,61611,61628,61645,61662,61679,61696,
 61713,61730,61747,61764,61780,61797,61814,61831,61847,61864,61880,61897,61913,61930,61946,61963,
 61979,61995,62012,62028,62044,62060,62076,62092,62108,62125,62141,62156,62172,62188,62204,62220,
 62236,62251,62267,62283,62298,62314,62329,62345,62360,62376,62391,62407,62422,62437,62453,62468,
 62483,62498,62513,62528,62543,62558,62573,62588,62603,62618,62633,62648,62662,62677,62692,62706,
 62721,62735,62750,62764,62779,62793,62808,62822,62836,62850,62865,62879,62893,62907,62921,62935,
 62949,62963,62977,62991,63005,63019,63032,63046,63060,63074,63087,63101,63114,63128,63141,63155,
 63168,63182,63195,63208,63221,63235,63248,63261,63274,63287,63300,63313,63326,63339,63352,63365,
 63378,63390,63403,63416,63429,63441,63454,63466,63479,63491,63504,63516,63528,63541,63553,63565,
 63578,63590,63602,63614,63626,63638,63650,63662,63674,63686,63698,63709,63721,63733,63745,63756,
 63768,63779,63791,63803,63814,63825,63837,63848,63859,63871,63882,63893,63904,63915,63927,63938,
 63949,63960,63971,63981,63992,64003,64014,64025,64035,64046,64057,64067,64078,64088,64099,64109,
 64120,64130,64140,64151,64161,64171,64181,64192,64202,64212,64222,64232,64242,64252,64261,64271,
 64281,64291,64301,64310,64320,64330,64339,64349,64358,64368,64377,64387,64396,64405,64414,64424,
 64433,64442,64451,64460,64469,64478,64487,64496,64505,64514,64523,64532,64540,64549,64558,64566,
 64575,64584,64592,64600,64609,64617,64626,64634,64642,64651,64659,64667,64675,64683,64691,64699,
 64707,64715,64723,64731,64739,64747,64754,64762,64770,64777,64785,64793,64800,64808,64815,64822,
 64830,64837,64844,64852,64859,64866,64873,64880,64887,64895,64902,64908,64915,64922,64929,64936,
 64943,64949,64956,64963,64969,64976,64982,64989,64995,65002,65008,65015,65021,65027,65033,65040,
 65046,65052,65058,65064,65070,65076,65082,65088,65094,65099,65105,65111,65117,65122,65128,65133,
 65139,65144,65150,65155,65161,65166,65171,65177,65182,65187,65192,65197,65202,65207,65212,65217,
 65222,65227,65232,65237,65242,65246,65251,65256,65260,65265,65270,65274,65279,65283,65287,65292,
 65296,65300,65305,65309,65313,65317,65321,65325,65329,65333,65337,65341,65345,65349,65352,65356,
 65360,65363,65367,65371,65374,65378,65381,65385,65388,65391,65395,65398,65401,65404,65408,65411,
 65414,65417,65420,65423,65426,65429,65431,65434,65437,65440,65442,65445,65448,65450,65453,65455,
 65458,65460,65463,65465,65467,65470,65472,65474,65476,65478,65480,65482,65484,65486,65488,65490,
 65492,65494,65496,65497,65499,65501,65502,65504,65505,65507,65508,65510,65511,65513,65514,65515,
 65516,65518,65519,65520,65521,65522,65523,65524,65525,65526,65527,65527,65528,65529,65530,65530,
 65531,65531,65532,65532,65533,65533,65534,65534,65534,65535,65535,65535,65535,65535,65535,65535,
];
pub static TANGENT: [i32; 4096] = [
 -170910304,-56965752,-34178904,-24413316,-18988036,-15535599,-13145455,-11392683,-10052327,-8994149,-8137527,-7429880,-6835455,-6329090,-5892567,-5512368,
 -5178251,-4882318,-4618375,-4381502,-4167737,-3973855,-3797206,-3635590,-3487165,-3350381,-3223918,-3106651,-2997613,-2895966,-2800983,-2712030,
 -2628549,-2550052,-2476104,-2406322,-2340362,-2277919,-2218719,-2162516,-2109087,-2058233,-2009771,-1963536,-1919378,-1877161,-1836758,-1798063,
 -1760956,-1725348,-1691149,-1658278,-1626658,-1596220,-1566898,-1538632,-1511367,-1485049,-1459630,-1435065,-1411312,-1388330,-1366084,-1344537,
 -1323658,-1303416,-1283783,-1264730,-1246234,-1228269,-1210813,-1193846,-1177345,-1161294,-1145673,-1130465,-1115654,-1101225,-1087164,-1073455,
 -1060087,-1047046,-1034322,-1021901,-1009774,-997931,-986361,-975054,-964003,-953199,-942633,-932298,-922186,-912289,-902602,-893117,
 -883829,-874730,-865817,-857081,-848520,-840127,-831898,-823827,-815910,-808143,-800521,-793041,-785699,-778490,-771411,-764460,
 -757631,-750922,-744331,-737853,-731486,-725227,-719074,-713023,-707072,-701219,-695462,-689797,-684223,-678737,-673338,-668024,
 -662792,-657640,-652568,-647572,-642651,-637803,-633028,-628323,-623686,-619117,-614613,-610174,-605798,-601483,-597229,-593033,
 -588896,-584815,-580789,-576818,-572901,-569035,-565221,-561456,-557741,-554074,-550455,-546881,-543354,-539870,-536431,-533034,
 -529680,-526366,-523094,-519861,-516667,-513512,-510394,-507313,-504269,-501261,-498287,-495348,-492443,-489571,-486732,-483925,
 -481150,-478406,-475692,-473009,-470355,-467730,-465133,-462565,-460024,-457511,-455024,-452564,-450129,-447720,-445337,-442978,
 -440643,-438332,-436045,-433781,-431540,-429321,-427125,-424951,-422798,-420666,-418555,-416465,-414395,-412344,-410314,-408303,
 -406311,-404338,-402384,-400448,-398530,-396630,-394747,-392882,-391034,-389202,-387387,-385589,-383807,-382040,-380290,-378555,
 -376835,-375130,-373440,-371765,-370105,-368459,-366826,-365208,-363604,-362013,-360436,-358872,-357321,-355783,-354257,-352744,
 -351244,-349756,-348280,-346816,-345364,-343924,-342495,-341078,-339671,-338276,-336892,-335519,-334157,-332805,-331464,-330133,
 -328812,-327502,-326201,-324910,-323629,-322358,-321097,-319844,-318601,-317368,-316143,-314928,-313721,-312524,-311335,-310154,
 -308983,-307819,-306664,-305517,-304379,-303248,-302126,-301011,-299904,-298805,-297714,-296630,-295554,-294485,-293423,-292369,
 -291322,-290282,-289249,-288223,-287204,-286192,-285186,-284188,-283195,-282210,-281231,-280258,-279292,-278332,-277378,-276430,
 -275489,-274553,-273624,-272700,-271782,-270871,-269965,-269064,-268169,-267280,-266397,-265519,-264646,-263779,-262917,-262060,
 -261209,-260363,-259522,-258686,-257855,-257029,-256208,-255392,-254581,-253774,-252973,-252176,-251384,-250596,-249813,-249035,
 -248261,-247492,-246727,-245966,-245210,-244458,-243711,-242967,-242228,-241493,-240763,-240036,-239314,-238595,-237881,-237170,
 -236463,-235761,-235062,-234367,-233676,-232988,-232304,-231624,-230948,-230275,-229606,-228941,-228279,-227621,-226966,-226314,
 -225666,-225022,-224381,-223743,-223108,-222477,-221849,-221225,-220603,-219985,-219370,-218758,-218149,-217544,-216941,-216341,
 -215745,-215151,-214561,-213973,-213389,-212807,-212228,-211652,-211079,-210509,-209941,-209376,-208815,-208255,-207699,-207145,
 -206594,-206045,-205500,-204956,-204416,-203878,-203342,-202809,-202279,-201751,-201226,-200703,-200182,-199664,-199149,-198636,
 -198125,-197616,-197110,-196606,-196105,-195606,-195109,-194614,-194122,-193631,-193143,-192658,-192174,-191693,-191213,-190736,
 -190261,-189789,-189318,-188849,-188382,-187918,-187455,-186995,-186536,-186080,-185625,-185173,-184722,-184274,-183827,-183382,
 -182939,-182498,-182059,-181622,-181186,-180753,-180321,-179891,-179463,-179037,-178612,-178190,-177769,-177349,-176932,-176516,
 -176102,-175690,-175279,-174870,-174463,-174057,-173653,-173251,-172850,-172451,-172053,-171657,-171263,-170870,-170479,-170089,
 -169701,-169315,-168930,-168546,-168164,-167784,-167405,-167027,-166651,-166277,-165904,-165532,-165162,-164793,-164426,-164060,
 -163695,-163332,-162970,-162610,-162251,-161893,-161537,-161182,-160828,-160476,-160125,-159775,-159427,-159079,-158734,-158389,
 -158046,-157704,-157363,-157024,-156686,-156349,-156013,-155678,-155345,-155013,-154682,-154352,-154024,-153697,-153370,-153045,
 -152722,-152399,-152077,-151757,-151438,-151120,-150803,-150487,-150172,-149859,-149546,-149235,-148924,-148615,-148307,-148000,
 -147693,-147388,-147084,-146782,-146480,-146179,-145879,-145580,-145282,-144986,-144690,-144395,-144101,-143808,-143517,-143226,
 -142936,-142647,-142359,-142072,-141786,-141501,-141217,-140934,-140651,-140370,-140090,-139810,-139532,-139254,-138977,-138701,
 -138426,-138152,-137879,-137607,-137335,-137065,-136795,-136526,-136258,-135991,-135725,-135459,-135195,-134931,-134668,-134406,
 -134145,-133884,-133625,-133366,-133108,-132851,-132594,-132339,-132084,-131830,-131576,-131324,-131072,-130821,-130571,-130322,
 -130073,-129825,-129578,-129332,-129086,-128841,-128597,-128353,-128111,-127869,-127627,-127387,-127147,-126908,-126669,-126432,
 -126195,-125959,-125723,-125488,-125254,-125020,-124787,-124555,-124324,-124093,-123863,-123633,-123404,-123176,-122949,-122722,
 -122496,-122270,-122045,-121821,-121597,-121374,-121152,-120930,-120709,-120489,-120269,-120050,-119831,-119613,-119396,-119179,
 -118963,-118747,-118532,-118318,-118104,-117891,-117678,-117466,-117254,-117044,-116833,-116623,-116414,-116206,-115998,-115790,
 -115583,-115377,-115171,-114966,-114761,-114557,-114354,-114151,-113948,-113746,-113545,-113344,-113143,-112944,-112744,-112546,
 -112347,-112150,-111952,-111756,-111560,-111364,-111169,-110974,-110780,-110586,-110393,-110200,-110008,-109817,-109626,-109435,
 -109245,-109055,-108866,-108677,-108489,-108301,-108114,-107927,-107741,-107555,-107369,-107184,-107000,-106816,-106632,-106449,
 -106266,-106084,-105902,-105721,-105540,-105360,-105180,-105000,-104821,-104643,-104465,-104287,-104109,-103933,-103756,-103580,
 -103404,-103229,-103054,-102880,-102706,-102533,-102360,-102187,-102015,-101843,-101671,-101500,-101330,-101159,-100990,-100820,
 -100651,-100482,-100314,-100146,-99979,-99812,-99645,-99479,-99313,-99148,-98982,-98818,-98653,-98489,-98326,-98163,
 -98000,-97837,-97675,-97513,-97352,-97191,-97030,-96870,-96710,-96551,-96391,-96233,-96074,-95916,-95758,-95601,
 -95444,-95287,-95131,-94975,-94819,-94664,-94509,-94354,-94200,-94046,-93892,-93739,-93586,-93434,-93281,-93129,
 -92978,-92826,-92675,-92525,-92375,-92225,-92075,-91926,-91777,-91628,-91480,-91332,-91184,-91036,-90889,-90742,
 -90596,-90450,-90304,-90158,-90013,-89868,-89724,-89579,-89435,-89292,-89148,-89005,-88862,-88720,-88577,-88435,
 -88294,-88152,-88011,-87871,-87730,-87590,-87450,-87310,-87171,-87032,-86893,-86755,-86616,-86479,-86341,-86204,
 -86066,-85930,-85793,-85657,-85521,-85385,-85250,-85114,-84980,-84845,-84710,-84576,-84443,-84309,-84176,-84043,
 -83910,-83777,-83645,-83513,-83381,-83250,-83118,-82987,-82857,-82726,-82596,-82466,-82336,-82207,-82078,-81949,
 -81820,-81691,-81563,-81435,-81307,-81180,-81053,-80925,-80799,-80672,-80546,-80420,-80294,-80168,-80043,-79918,
 -79793,-79668,-79544,-79420,-79296,-79172,-79048,-78925,-78802,-78679,-78557,-78434,-78312,-78190,-78068,-77947,
 -77826,-77705,-77584,-77463,-77343,-77223,-77103,-76983,-76864,-76744,-76625,-76506,-76388,-76269,-76151,-76033,
 -75915,-75797,-75680,-75563,-75446,-75329,-75213,-75096,-74980,-74864,-74748,-74633,-74517,-74402,-74287,-74172,
 -74058,-73944,-73829,-73715,-73602,-73488,-73375,-73262,-73149,-73036,-72923,-72811,-72699,-72587,-72475,-72363,
 -72252,-72140,-72029,-71918,-71808,-71697,-71587,-71477,-71367,-71257,-71147,-71038,-70929,-70820,-70711,-70602,
 -70494,-70385,-70277,-70169,-70061,-69954,-69846,-69739,-69632,-69525,-69418,-69312,-69205,-69099,-68993,-68887,
 -68781,-68676,-68570,-68465,-68360,-68255,-68151,-68046,-67942,-67837,-67733,-67629,-67526,-67422,-67319,-67216,
 -67113,-67010,-66907,-66804,-66702,-66600,-66498,-66396,-66294,-66192,-66091,-65989,-65888,-65787,-65686,-65586,
 -65485,-65385,-65285,-65185,-65085,-64985,-64885,-64786,-64687,-64587,-64488,-64389,-64291,-64192,-64094,-63996,
 -63897,-63799,-63702,-63604,-63506,-63409,-63312,-63215,-63118,-63021,-62924,-62828,-62731,-62635,-62539,-62443,
 -62347,-62251,-62156,-62060,-61965,-61870,-61775,-61680,-61585,-61491,-61396,-61302,-61208,-61114,-61020,-60926,
 -60833,-60739,-60646,-60552,-60459,-60366,-60273,-60181,-60088,-59996,-59903,-59811,-59719,-59627,-59535,-59444,
 -59352,-59261,-59169,-59078,-58987,-58896,-58805,-58715,-58624,-58534,-58443,-58353,-58263,-58173,-58083,-57994,
 -57904,-57815,-57725,-57636,-57547,-57458,-57369,-57281,-57192,-57104,-57015,-56927,-56839,-56751,-56663,-56575,
 -56487,-56400,-56312,-56225,-56138,-56051,-55964,-55877,-55790,-55704,-55617,-55531,-55444,-55358,-55272,-55186,
 -55100,-55015,-54929,-54843,-54758,-54673,-54587,-54502,-54417,-54333,-54248,-54163,-54079,-53994,-53910,-53826,
 -53741,-53657,-53574,-53490,-53406,-53322,-53239,-53156,-53072,-52989,-52906,-52823,-52740,-52657,-52575,-52492,
 -52410,-52327,-52245,-52163,-52081,-51999,-51917,-51835,-51754,-51672,-51591,-51509,-51428,-51347,-51266,-51185,
 -51104,-51023,-50942,-50862,-50781,-50701,-50621,-50540,-50460,-50380,-50300,-50221,-50141,-50061,-49982,-49902,
 -49823,-49744,-49664,-49585,-49506,-49427,-49349,-49270,-49191,-49113,-49034,-48956,-48878,-48799,-48721,-48643,
 -48565,-48488,-48410,-48332,-48255,-48177,-48100,-48022,-47945,-47868,-47791,-47714,-47637,-47560,-47484,-47407,
 -47331,-47254,-47178,-47102,-47025,-46949,-46873,-46797,-46721,-46646,-46570,-46494,-46419,-46343,-46268,-46193,
 -46118,-46042,-45967,-45892,-45818,-45743,-45668,-45593,-45519,-45444,-45370,-45296,-45221,-45147,-45073,-44999,
 -44925,-44851,-44778,-44704,-44630,-44557,-44483,-44410,-44337,-44263,-44190,-44117,-44044,-43971,-43898,-43826,
 -43753,-43680,-43608,-43535,-43463,-43390,-43318,-43246,-43174,-43102,-43030,-42958,-42886,-42814,-42743,-42671,
 -42600,-42528,-42457,-42385,-42314,-42243,-42172,-42101,-42030,-41959,-41888,-41817,-41747,-41676,-41605,-41535,
 -41465,-41394,-41324,-41254,-41184,-41113,-41043,-40973,-40904,-40834,-40764,-40694,-40625,-40555,-40486,-40416,
 -40347,-40278,-40208,-40139,-40070,-40001,-39932,-39863,-39794,-39726,-39657,-39588,-39520,-39451,-39383,-39314,
 -39246,-39178,-39110,-39042,-38973,-38905,-38837,-38770,-38702,-38634,-38566,-38499,-38431,-38364,-38296,-38229,
 -38161,-38094,-38027,-37960,-37893,-37826,-37759,-37692,-37625,-37558,-37491,-37425,-37358,-37291,-37225,-37158,
 -37092,-37026,-36959,-36893,-36827,-36761,-36695,-36629,-36563,-36497,-36431,-36365,-36300,-36234,-36168,-36103,
 -36037,-35972,-35907,-35841,-35776,-35711,-35646,-35580,-35515,-35450,-35385,-35321,-35256,-35191,-35126,-35062,
 -34997,-34932,-34868,-34803,-34739,-34675,-34610,-34546,-34482,-34418,-34354,-34289,-34225,-34162,-34098,-34034,
 -33970,-33906,-33843,-33779,-33715,-33652,-33588,-33525,-33461,-33398,-33335,-33272,-33208,-33145,-33082,-33019,
 -32956,-32893,-32830,-32767,-32705,-32642,-32579,-32516,-32454,-32391,-32329,-32266,-32204,-32141,-32079,-32017,
 -31955,-31892,-31830,-31768,-31706,-31644,-31582,-31520,-31458,-31396,-31335,-31273,-31211,-31150,-31088,-31026,
 -30965,-30904,-30842,-30781,-30719,-30658,-30597,-30536,-30474,-30413,-30352,-30291,-30230,-30169,-30108,-30048,
 -29987,-29926,-29865,-29805,-29744,-29683,-29623,-29562,-29502,-29441,-29381,-29321,-29260,-29200,-29140,-29080,
 -29020,-28959,-28899,-28839,-28779,-28719,-28660,-28600,-28540,-28480,-28420,-28361,-28301,-28241,-28182,-28122,
 -28063,-28003,-27944,-27884,-27825,-27766,-27707,-27647,-27588,-27529,-27470,-27411,-27352,-27293,-27234,-27175,
 -27116,-27057,-26998,-26940,-26881,-26822,-26763,-26705,-26646,-26588,-26529,-26471,-26412,-26354,-26295,-26237,
 -26179,-26120,-26062,-26004,-25946,-25888,-25830,-25772,-25714,-25656,-25598,-25540,-25482,-25424,-25366,-25308,
 -25251,-25193,-25135,-25078,-25020,-24962,-24905,-24847,-24790,-24732,-24675,-24618,-24560,-24503,-24446,-24389,
 -24331,-24274,-24217,-24160,-24103,-24046,-23989,-23932,-23875,-23818,-23761,-23704,-23647,-23591,-23534,-23477,
 -23420,-23364,-23307,-23250,-23194,-23137,-23081,-23024,-22968,-22911,-22855,-22799,-22742,-22686,-22630,-22573,
 -22517,-22461,-22405,-22349,-22293,-22237,-22181,-22125,-22069,-22013,-21957,-21901,-21845,-21789,-21733,-21678,
 -21622,-21566,-21510,-21455,-21399,-21343,-21288,-21232,-21177,-21121,-21066,-21010,-20955,-20900,-20844,-20789,
 -20734,-20678,-20623,-20568,-20513,-20457,-20402,-20347,-20292,-20237,-20182,-20127,-20072,-20017,-19962,-19907,
 -19852,-19797,-19742,-19688,-19633,-19578,-19523,-19469,-19414,-19359,-19305,-19250,-19195,-19141,-19086,-19032,
 -18977,-18923,-18868,-18814,-18760,-18705,-18651,-18597,-18542,-18488,-18434,-18380,-18325,-18271,-18217,-18163,
 -18109,-18055,-18001,-17946,-17892,-17838,-17784,-17731,-17677,-17623,-17569,-17515,-17461,-17407,-17353,-17300,
 -17246,-17192,-17138,-17085,-17031,-16977,-16924,-16870,-16817,-16763,-16710,-16656,-16603,-16549,-16496,-16442,
 -16389,-16335,-16282,-16229,-16175,-16122,-16069,-16015,-15962,-15909,-15856,-15802,-15749,-15696,-15643,-15590,
 -15537,-15484,-15431,-15378,-15325,-15272,-15219,-15166,-15113,-15060,-15007,-14954,-14901,-14848,-14795,-14743,
 -14690,-14637,-14584,-14531,-14479,-14426,-14373,-14321,-14268,-14215,-14163,-14110,-14057,-14005,-13952,-13900,
 -13847,-13795,-13742,-13690,-13637,-13585,-13533,-13480,-13428,-13375,-13323,-13271,-13218,-13166,-13114,-13062,
 -13009,-12957,-12905,-12853,-12800,-12748,-12696,-12644,-12592,-12540,-12488,-12436,-12383,-12331,-12279,-12227,
 -12175,-12123,-12071,-12019,-11967,-11916,-11864,-11812,-11760,-11708,-11656,-11604,-11552,-11501,-11449,-11397,
 -11345,-11293,-11242,-11190,-11138,-11086,-11035,-10983,-10931,-10880,-10828,-10777,-10725,-10673,-10622,-10570,
 -10519,-10467,-10415,-10364,-10312,-10261,-10209,-10158,-10106,-10055,-10004,-9952,-9901,-9849,-9798,-9747,
 -9695,-9644,-9592,-9541,-9490,-9438,-9387,-9336,-9285,-9233,-9182,-9131,-9080,-9028,-8977,-8926,
 -8875,-8824,-8772,-8721,-8670,-8619,-8568,-8517,-8466,-8414,-8363,-8312,-8261,-8210,-8159,-8108,
 -8057,-8006,-7955,-7904,-7853,-7802,-7751,-7700,-7649,-7598,-7547,-7496,-7445,-7395,-7344,-7293,
 -7242,-7191,-7140,-7089,-7038,-6988,-6937,-6886,-6835,-6784,-6733,-6683,-6632,-6581,-6530,-6480,
 -6429,-6378,-6327,-6277,-6226,-6175,-6124,-6074,-6023,-5972,-5922,-5871,-5820,-5770,-5719,-5668,
 -5618,-5567,-5517,-5466,-5415,-5365,-5314,-5264,-5213,-5162,-5112,-5061,-5011,-4960,-4910,-4859,
 -4808,-4758,-4707,-4657,-4606,-4556,-4505,-4455,-4404,-4354,-4303,-4253,-4202,-4152,-4101,-4051,
 -4001,-3950,-3900,-3849,-3799,-3748,-3698,-3648,-3597,-3547,-3496,-3446,-3395,-3345,-3295,-3244,
 -3194,-3144,-3093,-3043,-2992,-2942,-2892,-2841,-2791,-2741,-2690,-2640,-2590,-2539,-2489,-2439,
 -2388,-2338,-2288,-2237,-2187,-2137,-2086,-2036,-1986,-1935,-1885,-1835,-1784,-1734,-1684,-1633,
 -1583,-1533,-1483,-1432,-1382,-1332,-1281,-1231,-1181,-1131,-1080,-1030,-980,-929,-879,-829,
 -779,-728,-678,-628,-578,-527,-477,-427,-376,-326,-276,-226,-175,-125,-75,-25,
 25,75,125,175,226,276,326,376,427,477,527,578,628,678,728,779,
 829,879,929,980,1030,1080,1131,1181,1231,1281,1332,1382,1432,1483,1533,1583,
 1633,1684,1734,1784,1835,1885,1935,1986,2036,2086,2137,2187,2237,2288,2338,2388,
 2439,2489,2539,2590,2640,2690,2741,2791,2841,2892,2942,2992,3043,3093,3144,3194,
 3244,3295,3345,3395,3446,3496,3547,3597,3648,3698,3748,3799,3849,3900,3950,4001,
 4051,4101,4152,4202,4253,4303,4354,4404,4455,4505,4556,4606,4657,4707,4758,4808,
 4859,4910,4960,5011,5061,5112,5162,5213,5264,5314,5365,5415,5466,5517,5567,5618,
 5668,5719,5770,5820,5871,5922,5972,6023,6074,6124,6175,6226,6277,6327,6378,6429,
 6480,6530,6581,6632,6683,6733,6784,6835,6886,6937,6988,7038,7089,7140,7191,7242,
 7293,7344,7395,7445,7496,7547,7598,7649,7700,7751,7802,7853,7904,7955,8006,8057,
 8108,8159,8210,8261,8312,8363,8414,8466,8517,8568,8619,8670,8721,8772,8824,8875,
 8926,8977,9028,9080,9131,9182,9233,9285,9336,9387,9438,9490,9541,9592,9644,9695,
 9747,9798,9849,9901,9952,10004,10055,10106,10158,10209,10261,10312,10364,10415,10467,10519,
 10570,10622,10673,10725,10777,10828,10880,10931,10983,11035,11086,11138,11190,11242,11293,11345,
 11397,11449,11501,11552,11604,11656,11708,11760,11812,11864,11916,11967,12019,12071,12123,12175,
 12227,12279,12331,12383,12436,12488,12540,12592,12644,12696,12748,12800,12853,12905,12957,13009,
 13062,13114,13166,13218,13271,13323,13375,13428,13480,13533,13585,13637,13690,13742,13795,13847,
 13900,13952,14005,14057,14110,14163,14215,14268,14321,14373,14426,14479,14531,14584,14637,14690,
 14743,14795,14848,14901,14954,15007,15060,15113,15166,15219,15272,15325,15378,15431,15484,15537,
 15590,15643,15696,15749,15802,15856,15909,15962,16015,16069,16122,16175,16229,16282,16335,16389,
 16442,16496,16549,16603,16656,16710,16763,16817,16870,16924,16977,17031,17085,17138,17192,17246,
 17300,17353,17407,17461,17515,17569,17623,17677,17731,17784,17838,17892,17946,18001,18055,18109,
 18163,18217,18271,18325,18380,18434,18488,18542,18597,18651,18705,18760,18814,18868,18923,18977,
 19032,19086,19141,19195,19250,19305,19359,19414,19469,19523,19578,19633,19688,19742,19797,19852,
 19907,19962,20017,20072,20127,20182,20237,20292,20347,20402,20457,20513,20568,20623,20678,20734,
 20789,20844,20900,20955,21010,21066,21121,21177,21232,21288,21343,21399,21455,21510,21566,21622,
 21678,21733,21789,21845,21901,21957,22013,22069,22125,22181,22237,22293,22349,22405,22461,22517,
 22573,22630,22686,22742,22799,22855,22911,22968,23024,23081,23137,23194,23250,23307,23364,23420,
 23477,23534,23591,23647,23704,23761,23818,23875,23932,23989,24046,24103,24160,24217,24274,24331,
 24389,24446,24503,24560,24618,24675,24732,24790,24847,24905,24962,25020,25078,25135,25193,25251,
 25308,25366,25424,25482,25540,25598,25656,25714,25772,25830,25888,25946,26004,26062,26120,26179,
 26237,26295,26354,26412,26471,26529,26588,26646,26705,26763,26822,26881,26940,26998,27057,27116,
 27175,27234,27293,27352,27411,27470,27529,27588,27647,27707,27766,27825,27884,27944,28003,28063,
 28122,28182,28241,28301,28361,28420,28480,28540,28600,28660,28719,28779,28839,28899,28959,29020,
 29080,29140,29200,29260,29321,29381,29441,29502,29562,29623,29683,29744,29805,29865,29926,29987,
 30048,30108,30169,30230,30291,30352,30413,30474,30536,30597,30658,30719,30781,30842,30904,30965,
 31026,31088,31150,31211,31273,31335,31396,31458,31520,31582,31644,31706,31768,31830,31892,31955,
 32017,32079,32141,32204,32266,32329,32391,32454,32516,32579,32642,32705,32767,32830,32893,32956,
 33019,33082,33145,33208,33272,33335,33398,33461,33525,33588,33652,33715,33779,33843,33906,33970,
 34034,34098,34162,34225,34289,34354,34418,34482,34546,34610,34675,34739,34803,34868,34932,34997,
 35062,35126,35191,35256,35321,35385,35450,35515,35580,35646,35711,35776,35841,35907,35972,36037,
 36103,36168,36234,36300,36365,36431,36497,36563,36629,36695,36761,36827,36893,36959,37026,37092,
 37158,37225,37291,37358,37425,37491,37558,37625,37692,37759,37826,37893,37960,38027,38094,38161,
 38229,38296,38364,38431,38499,38566,38634,38702,38770,38837,38905,38973,39042,39110,39178,39246,
 39314,39383,39451,39520,39588,39657,39726,39794,39863,39932,40001,40070,40139,40208,40278,40347,
 40416,40486,40555,40625,40694,40764,40834,40904,40973,41043,41113,41184,41254,41324,41394,41465,
 41535,41605,41676,41747,41817,41888,41959,42030,42101,42172,42243,42314,42385,42457,42528,42600,
 42671,42743,42814,42886,42958,43030,43102,43174,43246,43318,43390,43463,43535,43608,43680,43753,
 43826,43898,43971,44044,44117,44190,44263,44337,44410,44483,44557,44630,44704,44778,44851,44925,
 44999,45073,45147,45221,45296,45370,45444,45519,45593,45668,45743,45818,45892,45967,46042,46118,
 46193,46268,46343,46419,46494,46570,46646,46721,46797,46873,46949,47025,47102,47178,47254,47331,
 47407,47484,47560,47637,47714,47791,47868,47945,48022,48100,48177,48255,48332,48410,48488,48565,
 48643,48721,48799,48878,48956,49034,49113,49191,49270,49349,49427,49506,49585,49664,49744,49823,
 49902,49982,50061,50141,50221,50300,50380,50460,50540,50621,50701,50781,50862,50942,51023,51104,
 51185,51266,51347,51428,51509,51591,51672,51754,51835,51917,51999,52081,52163,52245,52327,52410,
 52492,52575,52657,52740,52823,52906,52989,53072,53156,53239,53322,53406,53490,53574,53657,53741,
 53826,53910,53994,54079,54163,54248,54333,54417,54502,54587,54673,54758,54843,54929,55015,55100,
 55186,55272,55358,55444,55531,55617,55704,55790,55877,55964,56051,56138,56225,56312,56400,56487,
 56575,56663,56751,56839,56927,57015,57104,57192,57281,57369,57458,57547,57636,57725,57815,57904,
 57994,58083,58173,58263,58353,58443,58534,58624,58715,58805,58896,58987,59078,59169,59261,59352,
 59444,59535,59627,59719,59811,59903,59996,60088,60181,60273,60366,60459,60552,60646,60739,60833,
 60926,61020,61114,61208,61302,61396,61491,61585,61680,61775,61870,61965,62060,62156,62251,62347,
 62443,62539,62635,62731,62828,62924,63021,63118,63215,63312,63409,63506,63604,63702,63799,63897,
 63996,64094,64192,64291,64389,64488,64587,64687,64786,64885,64985,65085,65185,65285,65385,65485,
 65586,65686,65787,65888,65989,66091,66192,66294,66396,66498,66600,66702,66804,66907,67010,67113,
 67216,67319,67422,67526,67629,67733,67837,67942,68046,68151,68255,68360,68465,68570,68676,68781,
 68887,68993,69099,69205,69312,69418,69525,69632,69739,69846,69954,70061,70169,70277,70385,70494,
 70602,70711,70820,70929,71038,71147,71257,71367,71477,71587,71697,71808,71918,72029,72140,72252,
 72363,72475,72587,72699,72811,72923,73036,73149,73262,73375,73488,73602,73715,73829,73944,74058,
 74172,74287,74402,74517,74633,74748,74864,74980,75096,75213,75329,75446,75563,75680,75797,75915,
 76033,76151,76269,76388,76506,76625,76744,76864,76983,77103,77223,77343,77463,77584,77705,77826,
 77947,78068,78190,78312,78434,78557,78679,78802,78925,79048,79172,79296,79420,79544,79668,79793,
 79918,80043,80168,80294,80420,80546,80672,80799,80925,81053,81180,81307,81435,81563,81691,81820,
 81949,82078,82207,82336,82466,82596,82726,82857,82987,83118,83250,83381,83513,83645,83777,83910,
 84043,84176,84309,84443,84576,84710,84845,84980,85114,85250,85385,85521,85657,85793,85930,86066,
 86204,86341,86479,86616,86755,86893,87032,87171,87310,87450,87590,87730,87871,88011,88152,88294,
 88435,88577,88720,88862,89005,89148,89292,89435,89579,89724,89868,90013,90158,90304,90450,90596,
 90742,90889,91036,91184,91332,91480,91628,91777,91926,92075,92225,92375,92525,92675,92826,92978,
 93129,93281,93434,93586,93739,93892,94046,94200,94354,94509,94664,94819,94975,95131,95287,95444,
 95601,95758,95916,96074,96233,96391,96551,96710,96870,97030,97191,97352,97513,97675,97837,98000,
 98163,98326,98489,98653,98818,98982,99148,99313,99479,99645,99812,99979,100146,100314,100482,100651,
 100820,100990,101159,101330,101500,101671,101843,102015,102187,102360,102533,102706,102880,103054,103229,103404,
 103580,103756,103933,104109,104287,104465,104643,104821,105000,105180,105360,105540,105721,105902,106084,106266,
 106449,106632,106816,107000,107184,107369,107555,107741,107927,108114,108301,108489,108677,108866,109055,109245,
 109435,109626,109817,110008,110200,110393,110586,110780,110974,111169,111364,111560,111756,111952,112150,112347,
 112546,112744,112944,113143,113344,113545,113746,113948,114151,114354,114557,114761,114966,115171,115377,115583,
 115790,115998,116206,116414,116623,116833,117044,117254,117466,117678,117891,118104,118318,118532,118747,118963,
 119179,119396,119613,119831,120050,120269,120489,120709,120930,121152,121374,121597,121821,122045,122270,122496,
 122722,122949,123176,123404,123633,123863,124093,124324,124555,124787,125020,125254,125488,125723,125959,126195,
 126432,126669,126908,127147,127387,127627,127869,128111,128353,128597,128841,129086,129332,129578,129825,130073,
 130322,130571,130821,131072,131324,131576,131830,132084,132339,132594,132851,133108,133366,133625,133884,134145,
 134406,134668,134931,135195,135459,135725,135991,136258,136526,136795,137065,137335,137607,137879,138152,138426,
 138701,138977,139254,139532,139810,140090,140370,140651,140934,141217,141501,141786,142072,142359,142647,142936,
 143226,143517,143808,144101,144395,144690,144986,145282,145580,145879,146179,146480,146782,147084,147388,147693,
 148000,148307,148615,148924,149235,149546,149859,150172,150487,150803,151120,151438,151757,152077,152399,152722,
 153045,153370,153697,154024,154352,154682,155013,155345,155678,156013,156349,156686,157024,157363,157704,158046,
 158389,158734,159079,159427,159775,160125,160476,160828,161182,161537,161893,162251,162610,162970,163332,163695,
 164060,164426,164793,165162,165532,165904,166277,166651,167027,167405,167784,168164,168546,168930,169315,169701,
 170089,170479,170870,171263,171657,172053,172451,172850,173251,173653,174057,174463,174870,175279,175690,176102,
 176516,176932,177349,177769,178190,178612,179037,179463,179891,180321,180753,181186,181622,182059,182498,182939,
 183382,183827,184274,184722,185173,185625,186080,186536,186995,187455,187918,188382,188849,189318,189789,190261,
 190736,191213,191693,192174,192658,193143,193631,194122,194614,195109,195606,196105,196606,197110,197616,198125,
 198636,199149,199664,200182,200703,201226,201751,202279,202809,203342,203878,204416,204956,205500,206045,206594,
 207145,207699,208255,208815,209376,209941,210509,211079,211652,212228,212807,213389,213973,214561,215151,215745,
 216341,216941,217544,218149,218758,219370,219985,220603,221225,221849,222477,223108,223743,224381,225022,225666,
 226314,226966,227621,228279,228941,229606,230275,230948,231624,232304,232988,233676,234367,235062,235761,236463,
 237170,237881,238595,239314,240036,240763,241493,242228,242967,243711,244458,245210,245966,246727,247492,248261,
 249035,249813,250596,251384,252176,252973,253774,254581,255392,256208,257029,257855,258686,259522,260363,261209,
 262060,262917,263779,264646,265519,266397,267280,268169,269064,269965,270871,271782,272700,273624,274553,275489,
 276430,277378,278332,279292,280258,281231,282210,283195,284188,285186,286192,287204,288223,289249,290282,291322,
 292369,293423,294485,295554,296630,297714,298805,299904,301011,302126,303248,304379,305517,306664,307819,308983,
 310154,311335,312524,313721,314928,316143,317368,318601,319844,321097,322358,323629,324910,326201,327502,328812,
 330133,331464,332805,334157,335519,336892,338276,339671,341078,342495,343924,345364,346816,348280,349756,351244,
 352744,354257,355783,357321,358872,360436,362013,363604,365208,366826,368459,370105,371765,373440,375130,376835,
 378555,380290,382040,383807,385589,387387,389202,391034,392882,394747,396630,398530,400448,402384,404338,406311,
 408303,410314,412344,414395,416465,418555,420666,422798,424951,427125,429321,431540,433781,436045,438332,440643,
 442978,445337,447720,450129,452564,455024,457511,460024,462565,465133,467730,470355,473009,475692,478406,481150,
 483925,486732,489571,492443,495348,498287,501261,504269,507313,510394,513512,516667,519861,523094,526366,529680,
 533034,536431,539870,543354,546881,550455,554074,557741,561456,565221,569035,572901,576818,580789,584815,588896,
 593033,597229,601483,605798,610174,614613,619117,623686,628323,633028,637803,642651,647572,652568,657640,662792,
 668024,673338,678737,684223,689797,695462,701219,707072,713023,719074,725227,731486,737853,744331,750922,757631,
 764460,771411,778490,785699,793041,800521,808143,815910,823827,831898,840127,848520,857081,865817,874730,883829,
 893117,902602,912289,922186,932298,942633,953199,964003,975054,986361,997931,1009774,1021901,1034322,1047046,1060087,
 1073455,1087164,1101225,1115654,1130465,1145673,1161294,1177345,1193846,1210813,1228269,1246234,1264730,1283783,1303416,1323658,
 1344537,1366084,1388330,1411312,1435065,1459630,1485049,1511367,1538632,1566898,1596220,1626658,1658278,1691149,1725348,1760956,
 1798063,1836758,1877161,1919378,1963536,2009771,2058233,2109087,2162516,2218719,2277919,2340362,2406322,2476104,2550052,2628549,
 2712030,2800983,2895966,2997613,3106651,3223918,3350381,3487165,3635590,3797206,3973855,4167737,4381502,4618375,4882318,5178251,
 5512368,5892567,6329090,6835455,7429880,8137527,8994149,10052327,11392683,13145455,15535599,18988036,24413316,34178904,56965752,170910304,
];
pub static ARCTAN: [u32; 2049] = [
 0,333772,667544,1001315,1335086,1668857,2002626,2336395,2670163,3003929,3337694,3671457,4005219,4338979,4672736,5006492,
 5340245,5673995,6007743,6341488,6675230,7008968,7342704,7676435,8010164,8343888,8677609,9011325,9345037,9678744,10012447,10346145,
 10679838,11013526,11347209,11680887,12014558,12348225,12681885,13015539,13349187,13682829,14016464,14350092,14683714,15017328,15350936,15684536,
 16018129,16351714,16685291,17018860,17352422,17685974,18019518,18353054,18686582,19020100,19353610,19687110,20020600,20354080,20687552,21021014,
 21354466,21687906,22021338,22354758,22688168,23021568,23354956,23688332,24021698,24355052,24688396,25021726,25355046,25688352,26021648,26354930,
 26688200,27021456,27354702,27687932,28021150,28354356,28687548,29020724,29353888,29687038,30020174,30353296,30686404,31019496,31352574,31685636,
 32018684,32351718,32684734,33017736,33350722,33683692,34016648,34349584,34682508,35015412,35348300,35681172,36014028,36346868,36679688,37012492,
 37345276,37678044,38010792,38343524,38676240,39008936,39341612,39674272,40006912,40339532,40672132,41004716,41337276,41669820,42002344,42334848,
 42667332,42999796,43332236,43664660,43997060,44329444,44661800,44994140,45326456,45658752,45991028,46323280,46655512,46987720,47319908,47652072,
 47984212,48316332,48648428,48980500,49312548,49644576,49976580,50308556,50640512,50972444,51304352,51636236,51968096,52299928,52631740,52963524,
 53295284,53627020,53958728,54290412,54622068,54953704,55285308,55616888,55948444,56279972,56611472,56942948,57274396,57605816,57937212,58268576,
 58599916,58931228,59262512,59593768,59924992,60256192,60587364,60918508,61249620,61580704,61911760,62242788,62573788,62904756,63235692,63566604,
 63897480,64228332,64559148,64889940,65220696,65551424,65882120,66212788,66543420,66874024,67204600,67535136,67865648,68196120,68526568,68856984,
 69187360,69517712,69848024,70178304,70508560,70838776,71168960,71499112,71829224,72159312,72489360,72819376,73149360,73479304,73809216,74139096,
 74468936,74798744,75128520,75458264,75787968,76117632,76447264,76776864,77106424,77435952,77765440,78094888,78424304,78753688,79083032,79412336,
 79741608,80070840,80400032,80729192,81058312,81387392,81716432,82045440,82374408,82703336,83032224,83361080,83689896,84018664,84347400,84676096,
 85004760,85333376,85661952,85990488,86318984,86647448,86975864,87304240,87632576,87960872,88289128,88617344,88945520,89273648,89601736,89929792,
 90257792,90585760,90913688,91241568,91569408,91897200,92224960,92552672,92880336,93207968,93535552,93863088,94190584,94518040,94845448,95172816,
 95500136,95827416,96154648,96481832,96808976,97136080,97463136,97790144,98117112,98444032,98770904,99097736,99424520,99751256,100077944,100404592,
 100731192,101057744,101384248,101710712,102037128,102363488,102689808,103016080,103342312,103668488,103994616,104320696,104646736,104972720,105298656,105624552,
 105950392,106276184,106601928,106927624,107253272,107578872,107904416,108229920,108555368,108880768,109206120,109531416,109856664,110181872,110507016,110832120,
 111157168,111482168,111807112,112132008,112456856,112781648,113106392,113431080,113755720,114080312,114404848,114729328,115053760,115378136,115702464,116026744,
 116350960,116675128,116999248,117323312,117647320,117971272,118295176,118619024,118942816,119266560,119590248,119913880,120237456,120560984,120884456,121207864,
 121531224,121854528,122177784,122500976,122824112,123147200,123470224,123793200,124116120,124438976,124761784,125084528,125407224,125729856,126052432,126374960,
 126697424,127019832,127342184,127664472,127986712,128308888,128631008,128953072,129275080,129597024,129918912,130240744,130562520,130884232,131205888,131527480,
 131849016,132170496,132491912,132813272,133134576,133455816,133776992,134098120,134419184,134740176,135061120,135382000,135702816,136023584,136344272,136664912,
 136985488,137306016,137626464,137946864,138267184,138587456,138907664,139227808,139547904,139867920,140187888,140507776,140827616,141147392,141467104,141786752,
 142106336,142425856,142745312,143064720,143384048,143703312,144022512,144341664,144660736,144979744,145298704,145617584,145936400,146255168,146573856,146892480,
 147211040,147529536,147847968,148166336,148484640,148802880,149121056,149439152,149757200,150075168,150393072,150710912,151028688,151346400,151664048,151981616,
 152299136,152616576,152933952,153251264,153568496,153885680,154202784,154519824,154836784,155153696,155470528,155787296,156104000,156420624,156737200,157053696,
 157370112,157686480,158002768,158318976,158635136,158951216,159267232,159583168,159899040,160214848,160530592,160846256,161161840,161477376,161792832,162108208,
 162423520,162738768,163053952,163369040,163684080,163999040,164313936,164628752,164943504,165258176,165572784,165887312,166201776,166516160,166830480,167144736,
 167458912,167773008,168087040,168400992,168714880,169028688,169342432,169656096,169969696,170283216,170596672,170910032,171223344,171536576,171849728,172162800,
 172475808,172788736,173101600,173414384,173727104,174039728,174352288,174664784,174977200,175289536,175601792,175913984,176226096,176538144,176850096,177161984,
 177473792,177785536,178097200,178408784,178720288,179031728,179343088,179654368,179965568,180276704,180587744,180898720,181209616,181520448,181831184,182141856,
 182452448,182762960,183073408,183383760,183694048,184004240,184314368,184624416,184934400,185244288,185554096,185863840,186173504,186483072,186792576,187102000,
 187411344,187720608,188029808,188338912,188647936,188956896,189265760,189574560,189883264,190191904,190500448,190808928,191117312,191425632,191733872,192042016,
 192350096,192658096,192966000,193273840,193581584,193889264,194196848,194504352,194811792,195119136,195426400,195733584,196040688,196347712,196654656,196961520,
 197268304,197574992,197881616,198188144,198494592,198800960,199107248,199413456,199719584,200025616,200331584,200637456,200943248,201248960,201554576,201860128,
 202165584,202470960,202776256,203081456,203386592,203691632,203996592,204301472,204606256,204910976,205215600,205520144,205824592,206128960,206433248,206737456,
 207041584,207345616,207649568,207953424,208257216,208560912,208864512,209168048,209471488,209774832,210078112,210381296,210684384,210987408,211290336,211593184,
 211895936,212198608,212501184,212803680,213106096,213408432,213710672,214012816,214314880,214616864,214918768,215220576,215522288,215823920,216125472,216426928,
 216728304,217029584,217330784,217631904,217932928,218233856,218534704,218835472,219136144,219436720,219737216,220037632,220337952,220638192,220938336,221238384,
 221538352,221838240,222138032,222437728,222737344,223036880,223336304,223635664,223934912,224234096,224533168,224832160,225131072,225429872,225728608,226027232,
 226325776,226624240,226922608,227220880,227519056,227817152,228115168,228413088,228710912,229008640,229306288,229603840,229901312,230198688,230495968,230793152,
 231090256,231387280,231684192,231981024,232277760,232574416,232870960,233167440,233463808,233760096,234056288,234352384,234648384,234944304,235240128,235535872,
 235831504,236127056,236422512,236717888,237013152,237308336,237603424,237898416,238193328,238488144,238782864,239077488,239372016,239666464,239960816,240255072,
 240549232,240843312,241137280,241431168,241724960,242018656,242312256,242605776,242899200,243192512,243485744,243778896,244071936,244364880,244657744,244950496,
 245243168,245535744,245828224,246120608,246412912,246705104,246997216,247289216,247581136,247872960,248164688,248456320,248747856,249039296,249330640,249621904,
 249913056,250204128,250495088,250785968,251076736,251367424,251658016,251948512,252238912,252529200,252819408,253109520,253399536,253689456,253979280,254269008,
 254558640,254848176,255137632,255426976,255716224,256005376,256294432,256583392,256872256,257161024,257449696,257738272,258026752,258315136,258603424,258891600,
 259179696,259467696,259755600,260043392,260331104,260618704,260906224,261193632,261480960,261768176,262055296,262342320,262629248,262916080,263202816,263489456,
 263776000,264062432,264348784,264635024,264921168,265207216,265493168,265779024,266064784,266350448,266636000,266921472,267206832,267492096,267777264,268062336,
 268347312,268632192,268916960,269201632,269486208,269770688,270055072,270339360,270623552,270907616,271191616,271475488,271759296,272042976,272326560,272610048,
 272893440,273176736,273459936,273743040,274026048,274308928,274591744,274874432,275157024,275439520,275721920,276004224,276286432,276568512,276850528,277132416,
 277414240,277695936,277977536,278259040,278540448,278821728,279102944,279384032,279665056,279945952,280226752,280507456,280788064,281068544,281348960,281629248,
 281909472,282189568,282469568,282749440,283029248,283308960,283588544,283868032,284147424,284426720,284705920,284985024,285264000,285542912,285821696,286100384,
 286378976,286657440,286935840,287214112,287492320,287770400,288048384,288326240,288604032,288881696,289159264,289436768,289714112,289991392,290268576,290545632,
 290822592,291099456,291376224,291652896,291929440,292205888,292482272,292758528,293034656,293310720,293586656,293862496,294138240,294413888,294689440,294964864,
 295240192,295515424,295790560,296065600,296340512,296615360,296890080,297164704,297439200,297713632,297987936,298262144,298536256,298810240,299084160,299357952,
 299631648,299905248,300178720,300452128,300725408,300998592,301271680,301544640,301817536,302090304,302362976,302635520,302908000,303180352,303452608,303724768,
 303996800,304268768,304540608,304812320,305083968,305355520,305626944,305898272,306169472,306440608,306711616,306982528,307253344,307524064,307794656,308065152,
 308335552,308605856,308876032,309146112,309416096,309685984,309955744,310225408,310494976,310764448,311033824,311303072,311572224,311841280,312110208,312379040,
 312647776,312916416,313184960,313453376,313721696,313989920,314258016,314526016,314793920,315061728,315329408,315597024,315864512,316131872,316399168,316666336,
 316933408,317200384,317467232,317733984,318000640,318267200,318533632,318799968,319066208,319332352,319598368,319864288,320130112,320395808,320661408,320926912,
 321192320,321457632,321722816,321987904,322252864,322517760,322782528,323047200,323311744,323576192,323840544,324104800,324368928,324632992,324896928,325160736,
 325424448,325688096,325951584,326215008,326478304,326741504,327004608,327267584,327530464,327793248,328055904,328318496,328580960,328843296,329105568,329367712,
 329629760,329891680,330153536,330415264,330676864,330938400,331199808,331461120,331722304,331983392,332244384,332505280,332766048,333026752,333287296,333547776,
 333808128,334068384,334328544,334588576,334848512,335108352,335368064,335627712,335887200,336146624,336405920,336665120,336924224,337183200,337442112,337700864,
 337959552,338218112,338476576,338734944,338993184,339251328,339509376,339767296,340025120,340282848,340540480,340797984,341055392,341312704,341569888,341826976,
 342083968,342340832,342597600,342854272,343110848,343367296,343623648,343879904,344136032,344392064,344648000,344903808,345159520,345415136,345670656,345926048,
 346181344,346436512,346691616,346946592,347201440,347456224,347710880,347965440,348219872,348474208,348728448,348982592,349236608,349490528,349744320,349998048,
 350251648,350505152,350758528,351011808,351264992,351518048,351771040,352023872,352276640,352529280,352781824,353034272,353286592,353538816,353790944,354042944,
 354294880,354546656,354798368,355049952,355301440,355552800,355804096,356055264,356306304,356557280,356808128,357058848,357309504,357560032,357810464,358060768,
 358311008,358561088,358811104,359060992,359310784,359560480,359810048,360059520,360308896,360558144,360807296,361056352,361305312,361554144,361802880,362051488,
 362300032,362548448,362796736,363044960,363293056,363541024,363788928,364036704,364284384,364531936,364779392,365026752,365274016,365521152,365768192,366015136,
 366261952,366508672,366755296,367001792,367248192,367494496,367740704,367986784,368232768,368478656,368724416,368970080,369215648,369461088,369706432,369951680,
 370196800,370441824,370686752,370931584,371176288,371420896,371665408,371909792,372154080,372398272,372642336,372886304,373130176,373373952,373617600,373861152,
 374104608,374347936,374591168,374834304,375077312,375320224,375563040,375805760,376048352,376290848,376533248,376775520,377017696,377259776,377501728,377743584,
 377985344,378227008,378468544,378709984,378951328,379192544,379433664,379674688,379915584,380156416,380397088,380637696,380878176,381118560,381358848,381599040,
 381839104,382079072,382318912,382558656,382798304,383037856,383277280,383516640,383755840,383994976,384233984,384472896,384711712,384950400,385188992,385427488,
 385665888,385904160,386142336,386380384,386618368,386856224,387093984,387331616,387569152,387806592,388043936,388281152,388518272,388755296,388992224,389229024,
 389465728,389702336,389938816,390175200,390411488,390647680,390883744,391119712,391355584,391591328,391826976,392062528,392297984,392533312,392768544,393003680,
 393238720,393473632,393708448,393943168,394177760,394412256,394646656,394880960,395115136,395349216,395583200,395817088,396050848,396284512,396518080,396751520,
 396984864,397218112,397451264,397684288,397917248,398150080,398382784,398615424,398847936,399080320,399312640,399544832,399776928,400008928,400240832,400472608,
 400704288,400935872,401167328,401398720,401629984,401861120,402092192,402323136,402553984,402784736,403015360,403245888,403476320,403706656,403936896,404167008,
 404397024,404626944,404856736,405086432,405316032,405545536,405774912,406004224,406233408,406462464,406691456,406920320,407149088,407377760,407606336,407834784,
 408063136,408291392,408519520,408747584,408975520,409203360,409431072,409658720,409886240,410113664,410340992,410568192,410795296,411022304,411249216,411476032,
 411702720,411929312,412155808,412382176,412608480,412834656,413060736,413286720,413512576,413738336,413964000,414189568,414415040,414640384,414865632,415090784,
 415315840,415540800,415765632,415990368,416215008,416439552,416663968,416888288,417112512,417336640,417560672,417784576,418008384,418232096,418455712,418679200,
 418902624,419125920,419349120,419572192,419795200,420018080,420240864,420463552,420686144,420908608,421130976,421353280,421575424,421797504,422019488,422241344,
 422463104,422684768,422906336,423127776,423349120,423570400,423791520,424012576,424233536,424454368,424675104,424895744,425116288,425336736,425557056,425777280,
 425997408,426217440,426437376,426657184,426876928,427096544,427316064,427535488,427754784,427974016,428193120,428412128,428631040,428849856,429068544,429287168,
 429505664,429724064,429942368,430160576,430378656,430596672,430814560,431032352,431250048,431467616,431685120,431902496,432119808,432336992,432554080,432771040,
 432987936,433204736,433421408,433637984,433854464,434070848,434287104,434503296,434719360,434935360,435151232,435367008,435582656,435798240,436013696,436229088,
 436444352,436659520,436874592,437089568,437304416,437519200,437733856,437948416,438162880,438377248,438591520,438805696,439019744,439233728,439447584,439661344,
 439875008,440088576,440302048,440515392,440728672,440941824,441154880,441367872,441580736,441793472,442006144,442218720,442431168,442643552,442855808,443067968,
 443280032,443492000,443703872,443915648,444127296,444338880,444550336,444761696,444972992,445184160,445395232,445606176,445817056,446027840,446238496,446449088,
 446659552,446869920,447080192,447290400,447500448,447710432,447920320,448130112,448339776,448549376,448758848,448968224,449177536,449386720,449595808,449804800,
 450013664,450222464,450431168,450639776,450848256,451056640,451264960,451473152,451681248,451889248,452097152,452304960,452512672,452720288,452927808,453135232,
 453342528,453549760,453756864,453963904,454170816,454377632,454584384,454791008,454997536,455203968,455410304,455616544,455822688,456028704,456234656,456440512,
 456646240,456851904,457057472,457262912,457468256,457673536,457878688,458083744,458288736,458493600,458698368,458903040,459107616,459312096,459516480,459720768,
 459924960,460129056,460333056,460536960,460740736,460944448,461148064,461351584,461554976,461758304,461961536,462164640,462367680,462570592,462773440,462976160,
 463178816,463381344,463583776,463786144,463988384,464190560,464392608,464594560,464796448,464998208,465199872,465401472,465602944,465804320,466005600,466206816,
 466407904,466608896,466809824,467010624,467211328,467411936,467612480,467812896,468013216,468213440,468413600,468613632,468813568,469013440,469213184,469412832,
 469612416,469811872,470011232,470210528,470409696,470608800,470807776,471006688,471205472,471404192,471602784,471801312,471999712,472198048,472396288,472594400,
 472792448,472990400,473188256,473385984,473583648,473781216,473978688,474176064,474373344,474570528,474767616,474964608,475161504,475358336,475555040,475751648,
 475948192,476144608,476340928,476537184,476733312,476929376,477125344,477321184,477516960,477712640,477908224,478103712,478299104,478494400,478689600,478884704,
 479079744,479274656,479469504,479664224,479858880,480053408,480247872,480442240,480636512,480830656,481024736,481218752,481412640,481606432,481800128,481993760,
 482187264,482380704,482574016,482767264,482960416,483153472,483346432,483539296,483732064,483924768,484117344,484309856,484502240,484694560,484886784,485078912,
 485270944,485462880,485654720,485846464,486038144,486229696,486421184,486612576,486803840,486995040,487186176,487377184,487568096,487758912,487949664,488140320,
 488330880,488521312,488711712,488901984,489092160,489282240,489472256,489662176,489851968,490041696,490231328,490420896,490610336,490799712,490988960,491178144,
 491367232,491556224,491745120,491933920,492122656,492311264,492499808,492688256,492876608,493064864,493253056,493441120,493629120,493817024,494004832,494192544,
 494380160,494567712,494755136,494942496,495129760,495316928,495504000,495691008,495877888,496064704,496251424,496438048,496624608,496811040,496997408,497183680,
 497369856,497555936,497741920,497927840,498113632,498299360,498484992,498670560,498856000,499041376,499226656,499411840,499596928,499781920,499966848,500151680,
 500336416,500521056,500705600,500890080,501074464,501258752,501442944,501627040,501811072,501995008,502178848,502362592,502546240,502729824,502913312,503096704,
 503280000,503463232,503646368,503829408,504012352,504195200,504377984,504560672,504743264,504925760,505108192,505290496,505472736,505654912,505836960,506018944,
 506200832,506382624,506564320,506745952,506927488,507108928,507290272,507471552,507652736,507833824,508014816,508195744,508376576,508557312,508737952,508918528,
 509099008,509279392,509459680,509639904,509820032,510000064,510180000,510359872,510539648,510719328,510898944,511078432,511257856,511437216,511616448,511795616,
 511974688,512153664,512332576,512511392,512690112,512868768,513047296,513225792,513404160,513582432,513760640,513938784,514116800,514294752,514472608,514650368,
 514828064,515005664,515183168,515360608,515537952,515715200,515892352,516069440,516246432,516423328,516600160,516776896,516953536,517130112,517306592,517482976,
 517659264,517835488,518011616,518187680,518363648,518539520,518715296,518891008,519066624,519242144,519417600,519592960,519768256,519943424,520118528,520293568,
 520468480,520643328,520818112,520992800,521167392,521341888,521516320,521690656,521864896,522039072,522213152,522387168,522561056,522734912,522908640,523082304,
 523255872,523429376,523602784,523776096,523949312,524122464,524295552,524468512,524641440,524814240,524986976,525159616,525332192,525504640,525677056,525849344,
 526021568,526193728,526365792,526537760,526709632,526881440,527053152,527224800,527396352,527567840,527739200,527910528,528081728,528252864,528423936,528594880,
 528765760,528936576,529107296,529277920,529448480,529618944,529789344,529959648,530129856,530300000,530470048,530640000,530809888,530979712,531149440,531319072,
 531488608,531658080,531827488,531996800,532166016,532335168,532504224,532673184,532842080,533010912,533179616,533348288,533516832,533685312,533853728,534022048,
 534190272,534358432,534526496,534694496,534862400,535030240,535197984,535365632,535533216,535700704,535868128,536035456,536202720,536369888,536536992,536704000,
 536870912,
];
pub static RANDOM: [u8; 256] = [
 0,8,109,220,222,241,149,107,75,248,254,140,16,66,74,21,
 211,47,80,242,154,27,205,128,161,89,77,36,95,110,85,48,
 212,140,211,249,22,79,200,50,28,188,52,140,202,120,68,145,
 62,70,184,190,91,197,152,224,149,104,25,178,252,182,202,182,
 141,197,4,81,181,242,145,42,39,227,156,198,225,193,219,93,
 122,175,249,0,175,143,70,239,46,246,163,53,163,109,168,135,
 2,235,25,92,20,145,138,77,69,166,78,176,173,212,166,113,
 94,161,41,50,239,49,111,164,70,60,2,37,171,75,136,156,
 11,56,42,146,138,229,73,146,77,61,98,196,135,106,63,197,
 195,86,96,203,113,101,170,247,181,113,80,250,108,7,255,237,
 129,226,79,107,112,166,103,241,24,223,239,120,198,58,60,82,
 128,3,184,66,143,224,145,224,81,206,163,45,63,90,168,114,
 59,33,159,95,28,139,123,98,125,196,15,70,194,253,54,14,
 109,226,71,17,161,93,186,87,244,138,20,52,123,251,26,36,
 17,46,52,231,232,76,31,221,84,37,216,165,212,106,197,242,
 98,43,39,175,254,145,190,84,118,222,187,136,120,163,236,249,
];
pub static GAMMA: [[u8; 256]; 5] = [[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255], [2, 4, 5, 7, 8, 10, 11, 12, 14, 15, 16, 18, 19, 20, 21, 23, 24, 25, 26, 27, 29, 30, 31, 32, 33, 34, 36, 37, 38, 39, 40, 41, 42, 44, 45, 46, 47, 48, 49, 50, 51, 52, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 214, 215, 216, 217, 218, 219, 220, 221, 222, 222, 223, 224, 225, 226, 227, 228, 229, 230, 230, 231, 232, 233, 234, 235, 236, 237, 237, 238, 239, 240, 241, 242, 243, 244, 245, 245, 246, 247, 248, 249, 250, 251, 252, 252, 253, 254, 255], [4, 7, 9, 11, 13, 15, 17, 19, 21, 22, 24, 26, 27, 29, 30, 32, 33, 35, 36, 38, 39, 40, 42, 43, 45, 46, 47, 48, 50, 51, 52, 54, 55, 56, 57, 59, 60, 61, 62, 63, 65, 66, 67, 68, 69, 70, 72, 73, 74, 75, 76, 77, 78, 79, 80, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 153, 154, 155, 156, 157, 158, 159, 160, 160, 161, 162, 163, 164, 165, 166, 166, 167, 168, 169, 170, 171, 172, 172, 173, 174, 175, 176, 177, 178, 178, 179, 180, 181, 182, 183, 183, 184, 185, 186, 187, 188, 188, 189, 190, 191, 192, 193, 193, 194, 195, 196, 197, 197, 198, 199, 200, 201, 201, 202, 203, 204, 205, 206, 206, 207, 208, 209, 210, 210, 211, 212, 213, 213, 214, 215, 216, 217, 217, 218, 219, 220, 221, 221, 222, 223, 224, 224, 225, 226, 227, 228, 228, 229, 230, 231, 231, 232, 233, 234, 235, 235, 236, 237, 238, 238, 239, 240, 241, 241, 242, 243, 244, 244, 245, 246, 247, 247, 248, 249, 250, 251, 251, 252, 253, 254, 254, 255], [8, 12, 16, 19, 22, 24, 27, 29, 31, 34, 36, 38, 40, 41, 43, 45, 47, 49, 50, 52, 53, 55, 57, 58, 60, 61, 63, 64, 65, 67, 68, 70, 71, 72, 74, 75, 76, 77, 79, 80, 81, 82, 84, 85, 86, 87, 88, 90, 91, 92, 93, 94, 95, 96, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 135, 136, 137, 138, 139, 140, 141, 142, 143, 143, 144, 145, 146, 147, 148, 149, 150, 150, 151, 152, 153, 154, 155, 155, 156, 157, 158, 159, 160, 160, 161, 162, 163, 164, 165, 165, 166, 167, 168, 169, 169, 170, 171, 172, 173, 173, 174, 175, 176, 176, 177, 178, 179, 180, 180, 181, 182, 183, 183, 184, 185, 186, 186, 187, 188, 189, 189, 190, 191, 192, 192, 193, 194, 195, 195, 196, 197, 197, 198, 199, 200, 200, 201, 202, 202, 203, 204, 205, 205, 206, 207, 207, 208, 209, 210, 210, 211, 212, 212, 213, 214, 214, 215, 216, 216, 217, 218, 219, 219, 220, 221, 221, 222, 223, 223, 224, 225, 225, 226, 227, 227, 228, 229, 229, 230, 231, 231, 232, 233, 233, 234, 235, 235, 236, 237, 237, 238, 238, 239, 240, 240, 241, 242, 242, 243, 244, 244, 245, 246, 246, 247, 247, 248, 249, 249, 250, 251, 251, 252, 253, 253, 254, 254, 255], [16, 23, 28, 32, 36, 39, 42, 45, 48, 50, 53, 55, 57, 60, 62, 64, 66, 68, 69, 71, 73, 75, 76, 78, 80, 81, 83, 84, 86, 87, 89, 90, 92, 93, 94, 96, 97, 98, 100, 101, 102, 103, 105, 106, 107, 108, 109, 110, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 128, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 143, 144, 145, 146, 147, 148, 149, 150, 150, 151, 152, 153, 154, 155, 155, 156, 157, 158, 159, 159, 160, 161, 162, 163, 163, 164, 165, 166, 166, 167, 168, 169, 169, 170, 171, 172, 172, 173, 174, 175, 175, 176, 177, 177, 178, 179, 180, 180, 181, 182, 182, 183, 184, 184, 185, 186, 187, 187, 188, 189, 189, 190, 191, 191, 192, 193, 193, 194, 195, 195, 196, 196, 197, 198, 198, 199, 200, 200, 201, 202, 202, 203, 203, 204, 205, 205, 206, 207, 207, 208, 208, 209, 210, 210, 211, 211, 212, 213, 213, 214, 214, 215, 216, 216, 217, 217, 218, 219, 219, 220, 220, 221, 221, 222, 223, 223, 224, 224, 225, 225, 226, 227, 227, 228, 228, 229, 229, 230, 230, 231, 232, 232, 233, 233, 234, 234, 235, 235, 236, 236, 237, 237, 238, 239, 239, 240, 240, 241, 241, 242, 242, 243, 243, 244, 244, 245, 245, 246, 246, 247, 247, 248, 248, 249, 249, 250, 250, 251, 251, 252, 252, 253, 254, 254, 255, 255]];
pub static SWITCHES: [(&str, &str, i32); 40] = [("SW1BRCOM","SW2BRCOM",1),("SW1BRN1","SW2BRN1",1),("SW1BRN2","SW2BRN2",1),("SW1BRNGN","SW2BRNGN",1),("SW1BROWN","SW2BROWN",1),("SW1COMM","SW2COMM",1),("SW1COMP","SW2COMP",1),("SW1DIRT","SW2DIRT",1),("SW1EXIT","SW2EXIT",1),("SW1GRAY","SW2GRAY",1),("SW1GRAY1","SW2GRAY1",1),("SW1METAL","SW2METAL",1),("SW1PIPE","SW2PIPE",1),("SW1SLAD","SW2SLAD",1),("SW1STARG","SW2STARG",1),("SW1STON1","SW2STON1",1),("SW1STON2","SW2STON2",1),("SW1STONE","SW2STONE",1),("SW1STRTN","SW2STRTN",1),("SW1BLUE","SW2BLUE",2),("SW1CMT","SW2CMT",2),("SW1GARG","SW2GARG",2),("SW1GSTON","SW2GSTON",2),("SW1HOT","SW2HOT",2),("SW1LION","SW2LION",2),("SW1SATYR","SW2SATYR",2),("SW1SKIN","SW2SKIN",2),("SW1VINE","SW2VINE",2),("SW1WOOD","SW2WOOD",2),("SW1PANEL","SW2PANEL",3),("SW1ROCK","SW2ROCK",3),("SW1MET2","SW2MET2",3),("SW1WDMET","SW2WDMET",3),("SW1BRIK","SW2BRIK",3),("SW1MOD1","SW2MOD1",3),("SW1ZIM","SW2ZIM",3),("SW1STON6","SW2STON6",3),("SW1TEK","SW2TEK",3),("SW1MARB","SW2MARB",3),("SW1SKULL","SW2SKULL",3)];
pub static ANIMS: [(bool, &str, &str); 22] = [(true,"NUKAGE1","NUKAGE3"),(true,"FWATER1","FWATER4"),(true,"SWATER1","SWATER4"),(true,"LAVA1","LAVA4"),(true,"BLOOD1","BLOOD3"),(true,"RROCK05","RROCK08"),(true,"SLIME01","SLIME04"),(true,"SLIME05","SLIME08"),(true,"SLIME09","SLIME12"),(false,"BLODGR1","BLODGR4"),(false,"SLADRIP1","SLADRIP3"),(false,"BLODRIP1","BLODRIP4"),(false,"FIREWALA","FIREWALL"),(false,"GSTFONT1","GSTFONT3"),(false,"FIRELAV3","FIRELAVA"),(false,"FIREMAG1","FIREMAG3"),(false,"FIREBLU1","FIREBLU2"),(false,"ROCKRED1","ROCKRED3"),(false,"BFALL1","BFALL4"),(false,"SFALL1","SFALL4"),(false,"WFALL1","WFALL4"),(false,"DBRAIN1","DBRAIN4")];
pub static TEXTS: [(&str, &str, &str); 298] = [
 ("pickup green armor", "Picked up the armor.", "GOTARMOR"),
 ("pickup blue armor", "Picked up the MegaArmor!", "GOTMEGA"),
 ("pickup health bonus", "Picked up a health bonus.", "GOTHTHBONUS"),
 ("pickup armor bonus", "Picked up an armor bonus.", "GOTARMBONUS"),
 ("pickup stimpack", "Picked up a stimpack.", "GOTSTIM"),
 ("pickup medikit when badly hurt", "Picked up a medikit that you REALLY need!", "GOTMEDINEED"),
 ("pickup medikit", "Picked up a medikit.", "GOTMEDIKIT"),
 ("pickup soulsphere", "Supercharge!", "GOTSUPER"),
 ("pickup megasphere", "MegaSphere!", "GOTMSPHERE"),
 ("pickup blue keycard", "Picked up a blue keycard.", "GOTBLUECARD"),
 ("pickup yellow keycard", "Picked up a yellow keycard.", "GOTYELWCARD"),
 ("pickup red keycard", "Picked up a red keycard.", "GOTREDCARD"),
 ("pickup blue skull key", "Picked up a blue skull key.", "GOTBLUESKUL"),
 ("pickup yellow skull key", "Picked up a yellow skull key.", "GOTYELWSKUL"),
 ("pickup red skull key", "Picked up a red skull key.", "GOTREDSKULL"),
 ("pickup invulnerability", "Invulnerability!", "GOTINVUL"),
 ("pickup berserk pack", "Berserk!", "GOTBERSERK"),
 ("pickup partial invisibility", "Partial Invisibility", "GOTINVIS"),
 ("pickup radiation suit", "Radiation Shielding Suit", "GOTSUIT"),
 ("pickup computer map", "Computer Area Map", "GOTMAP"),
 ("pickup light visor", "Light Amplification Visor", "GOTVISOR"),
 ("pickup clip", "Picked up a clip.", "GOTCLIP"),
 ("pickup box of bullets", "Picked up a box of bullets.", "GOTCLIPBOX"),
 ("pickup rocket", "Picked up a rocket.", "GOTROCKET"),
 ("pickup box of rockets", "Picked up a box of rockets.", "GOTROCKBOX"),
 ("pickup energy cell", "Picked up an energy cell.", "GOTCELL"),
 ("pickup cell pack", "Picked up an energy cell pack.", "GOTCELLBOX"),
 ("pickup shells", "Picked up 4 shotgun shells.", "GOTSHELLS"),
 ("pickup box of shells", "Picked up a box of shotgun shells.", "GOTSHELLBOX"),
 ("pickup backpack", "Picked up a backpack full of ammo!", "GOTBACKPACK"),
 ("pickup BFG", "You got the BFG9000!  Oh, yes.", "GOTBFG9000"),
 ("pickup chaingun", "You got the chaingun!", "GOTCHAINGUN"),
 ("pickup chainsaw", "A chainsaw!  Find some meat!", "GOTCHAINSAW"),
 ("pickup rocket launcher", "You got the rocket launcher!", "GOTLAUNCHER"),
 ("pickup plasma rifle", "You got the plasma gun!", "GOTPLASMA"),
 ("pickup shotgun", "You got the shotgun!", "GOTSHOTGUN"),
 ("pickup super shotgun", "You got the super shotgun!", "GOTSHOTGUN2"),
 ("need blue key for switch", "You need a blue key to activate this object", "PD_BLUEO"),
 ("need blue key for door", "You need a blue key to open this door", "PD_BLUEK"),
 ("need red key for switch", "You need a red key to activate this object", "PD_REDO"),
 ("need red key for door", "You need a red key to open this door", "PD_REDK"),
 ("need yellow key for switch", "You need a yellow key to activate this object", "PD_YELLOWO"),
 ("need yellow key for door", "You need a yellow key to open this door", "PD_YELLOWK"),
 ("game saved", "game saved.", "GGSAVED"),
 ("messages off", "Messages OFF", "MSGOFF"),
 ("messages on", "Messages ON", "MSGON"),
 ("high detail", "High detail", "DETAILHI"),
 ("low detail", "Low detail", "DETAILLO"),
 ("follow mode on", "Follow Mode ON", "AMSTR_FOLLOWON"),
 ("follow mode off", "Follow Mode OFF", "AMSTR_FOLLOWOFF"),
 ("grid on", "Grid ON", "AMSTR_GRIDON"),
 ("grid off", "Grid OFF", "AMSTR_GRIDOFF"),
 ("marked spot", "Marked Spot", "AMSTR_MARKEDSPOT"),
 ("marks cleared", "All Marks Cleared", "AMSTR_MARKSCLEARED"),
 ("cheat music", "Music Change", "STSTR_MUS"),
 ("cheat no such music", "IMPOSSIBLE SELECTION", "STSTR_NOMUS"),
 ("cheat god mode on", "Degreelessness Mode On", "STSTR_DQDON"),
 ("cheat god mode off", "Degreelessness Mode Off", "STSTR_DQDOFF"),
 ("cheat weapons and keys", "Very Happy Ammo Added", "STSTR_KFAADDED"),
 ("cheat weapons", "Ammo (no keys) Added", "STSTR_FAADDED"),
 ("cheat no clipping on", "No Clipping Mode ON", "STSTR_NCON"),
 ("cheat no clipping off", "No Clipping Mode OFF", "STSTR_NCOFF"),
 ("cheat power-up list", "inVuln, Str, Inviso, Rad, Allmap, or Lite-amp", "STSTR_BEHOLD"),
 ("cheat power-up toggled", "Power-up Toggled", "STSTR_BEHOLDX"),
 ("cheat chainsaw", "... doesn't suck - GM", "STSTR_CHOPPERS"),
 ("cheat changing level", "Changing Level...", "STSTR_CLEV"),
 ("gamma 0", "Gamma correction OFF", "GAMMALVL0"),
 ("gamma 1", "Gamma correction level 1", "GAMMALVL1"),
 ("gamma 2", "Gamma correction level 2", "GAMMALVL2"),
 ("gamma 3", "Gamma correction level 3", "GAMMALVL3"),
 ("gamma 4", "Gamma correction level 4", "GAMMALVL4"),
 ("cheat position", "ang=0x%x;x,y=(0x%x,0x%x)", ""),
 ("screenshot", "screen shot", ""),
 ("turbo", "%s is turbo!", ""),
 ("save name in network game", "NET GAME", ""),
 ("note load in network game", "you can't do load while in a net game!\n\npress a key.", "LOADNET"),
 ("note quickload in network game", "you can't quickload during a netgame!\n\npress a key.", "QLOADNET"),
 ("note no quicksave slot", "you haven't picked a quicksave slot yet!\n\npress a key.", "QSAVESPOT"),
 ("note save without game", "you can't save if you aren't playing!\n\npress a key.", "SAVEDEAD"),
 ("ask quicksave", "quicksave over your game named\n\n'%s'?\n\npress y or n.", "QSPROMPT"),
 ("ask quickload", "do you want to quickload the game named\n\n'%s'?\n\npress y or n.", "QLPROMPT"),
 ("note new game in network game", "you can't start a new game\nwhile in a network game.\n\npress a key.", "NEWGAME"),
 ("ask nightmare", "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.", "NIGHTMARE"),
 ("note shareware", "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.", "SWSTRING"),
 ("note end network game", "you can't end a netgame!\n\npress a key.", "NETEND"),
 ("ask end game", "are you sure you want to end the game?\n\npress y or n.", "ENDGAME"),
 ("empty slot", "empty slot", ""),
 ("quit ending", "(press y to quit to dos.)", ""),
 ("quit Doom I 0", "are you sure you want to\nquit this great game?", "QUITMSG"),
 ("quit Doom I 1", "please don't leave, there's more\ndemons to toast!", ""),
 ("quit Doom I 2", "let's beat it -- this is turning\ninto a bloodbath!", ""),
 ("quit Doom I 3", "i wouldn't leave if i were you.\ndos is much worse.", ""),
 ("quit Doom I 4", "you're trying to say you like dos\nbetter than me, right?", ""),
 ("quit Doom I 5", "don't leave yet -- there's a\ndemon around that corner!", ""),
 ("quit Doom I 6", "ya know, next time you come in here\ni'm gonna toast ya.", ""),
 ("quit Doom I 7", "go ahead and leave. see if i care.", ""),
 ("quit Doom II 0", "are you sure you want to\nquit this great game?", "QUITMSG"),
 ("quit Doom II 1", "you want to quit?\nthen, thou hast lost an eighth!", ""),
 ("quit Doom II 2", "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!", ""),
 ("quit Doom II 3", "get outta here and go back\nto your boring programs.", ""),
 ("quit Doom II 4", "if i were your boss, i'd \n deathmatch ya in a minute!", ""),
 ("quit Doom II 5", "look, bud. you leave now\nand you forfeit your body count!", ""),
 ("quit Doom II 6", "just leave. when you come\nback, i'll be waiting with a bat.", ""),
 ("quit Doom II 7", "you're lucky i don't smack\nyou for thinking about leaving.", ""),
 ("chat unsent", "[Message unsent]", "HUSTR_MSGU"),
 ("chat player 0", "Green: ", "HUSTR_PLRGREEN"),
 ("chat player 1", "Indigo: ", "HUSTR_PLRINDIGO"),
 ("chat player 2", "Brown: ", "HUSTR_PLRBROWN"),
 ("chat player 3", "Red: ", "HUSTR_PLRRED"),
 ("chat to yourself 1", "You mumble to yourself", "HUSTR_TALKTOSELF1"),
 ("chat to yourself 2", "Who's there?", "HUSTR_TALKTOSELF2"),
 ("chat to yourself 3", "You scare yourself", "HUSTR_TALKTOSELF3"),
 ("chat to yourself 4", "You start to rave", "HUSTR_TALKTOSELF4"),
 ("chat to yourself 5", "You've lost it...", "HUSTR_TALKTOSELF5"),
 ("chat macro 0", "No", ""),
 ("chat macro 1", "I'm ready to kick butt!", ""),
 ("chat macro 2", "I'm OK.", ""),
 ("chat macro 3", "I'm not looking too good!", ""),
 ("chat macro 4", "Help!", ""),
 ("chat macro 5", "You suck!", ""),
 ("chat macro 6", "Next time, scumbag...", ""),
 ("chat macro 7", "Come here!", ""),
 ("chat macro 8", "I'll take care of it.", ""),
 ("chat macro 9", "Yes", ""),
 ("title E1M1", "E1M1: Hangar", "HUSTR_E1M1"),
 ("title E1M2", "E1M2: Nuclear Plant", "HUSTR_E1M2"),
 ("title E1M3", "E1M3: Toxin Refinery", "HUSTR_E1M3"),
 ("title E1M4", "E1M4: Command Control", "HUSTR_E1M4"),
 ("title E1M5", "E1M5: Phobos Lab", "HUSTR_E1M5"),
 ("title E1M6", "E1M6: Central Processing", "HUSTR_E1M6"),
 ("title E1M7", "E1M7: Computer Station", "HUSTR_E1M7"),
 ("title E1M8", "E1M8: Phobos Anomaly", "HUSTR_E1M8"),
 ("title E1M9", "E1M9: Military Base", "HUSTR_E1M9"),
 ("title E2M1", "E2M1: Deimos Anomaly", "HUSTR_E2M1"),
 ("title E2M2", "E2M2: Containment Area", "HUSTR_E2M2"),
 ("title E2M3", "E2M3: Refinery", "HUSTR_E2M3"),
 ("title E2M4", "E2M4: Deimos Lab", "HUSTR_E2M4"),
 ("title E2M5", "E2M5: Command Center", "HUSTR_E2M5"),
 ("title E2M6", "E2M6: Halls of the Damned", "HUSTR_E2M6"),
 ("title E2M7", "E2M7: Spawning Vats", "HUSTR_E2M7"),
 ("title E2M8", "E2M8: Tower of Babel", "HUSTR_E2M8"),
 ("title E2M9", "E2M9: Fortress of Mystery", "HUSTR_E2M9"),
 ("title E3M1", "E3M1: Hell Keep", "HUSTR_E3M1"),
 ("title E3M2", "E3M2: Slough of Despair", "HUSTR_E3M2"),
 ("title E3M3", "E3M3: Pandemonium", "HUSTR_E3M3"),
 ("title E3M4", "E3M4: House of Pain", "HUSTR_E3M4"),
 ("title E3M5", "E3M5: Unholy Cathedral", "HUSTR_E3M5"),
 ("title E3M6", "E3M6: Mt. Erebus", "HUSTR_E3M6"),
 ("title E3M7", "E3M7: Limbo", "HUSTR_E3M7"),
 ("title E3M8", "E3M8: Dis", "HUSTR_E3M8"),
 ("title E3M9", "E3M9: Warrens", "HUSTR_E3M9"),
 ("title E4M1", "E4M1: Hell Beneath", "HUSTR_E4M1"),
 ("title E4M2", "E4M2: Perfect Hatred", "HUSTR_E4M2"),
 ("title E4M3", "E4M3: Sever The Wicked", "HUSTR_E4M3"),
 ("title E4M4", "E4M4: Unruly Evil", "HUSTR_E4M4"),
 ("title E4M5", "E4M5: They Will Repent", "HUSTR_E4M5"),
 ("title E4M6", "E4M6: Against Thee Wickedly", "HUSTR_E4M6"),
 ("title E4M7", "E4M7: And Hell Followed", "HUSTR_E4M7"),
 ("title E4M8", "E4M8: Unto The Cruel", "HUSTR_E4M8"),
 ("title E4M9", "E4M9: Fear", "HUSTR_E4M9"),
 ("title episode 5", "NEWLEVEL", ""),
 ("title MAP01", "level 1: entryway", "HUSTR_1"),
 ("title MAP02", "level 2: underhalls", "HUSTR_2"),
 ("title MAP03", "level 3: the gantlet", "HUSTR_3"),
 ("title MAP04", "level 4: the focus", "HUSTR_4"),
 ("title MAP05", "level 5: the waste tunnels", "HUSTR_5"),
 ("title MAP06", "level 6: the crusher", "HUSTR_6"),
 ("title MAP07", "level 7: dead simple", "HUSTR_7"),
 ("title MAP08", "level 8: tricks and traps", "HUSTR_8"),
 ("title MAP09", "level 9: the pit", "HUSTR_9"),
 ("title MAP10", "level 10: refueling base", "HUSTR_10"),
 ("title MAP11", "level 11: 'o' of destruction!", "HUSTR_11"),
 ("title MAP12", "level 12: the factory", "HUSTR_12"),
 ("title MAP13", "level 13: downtown", "HUSTR_13"),
 ("title MAP14", "level 14: the inmost dens", "HUSTR_14"),
 ("title MAP15", "level 15: industrial zone", "HUSTR_15"),
 ("title MAP16", "level 16: suburbs", "HUSTR_16"),
 ("title MAP17", "level 17: tenements", "HUSTR_17"),
 ("title MAP18", "level 18: the courtyard", "HUSTR_18"),
 ("title MAP19", "level 19: the citadel", "HUSTR_19"),
 ("title MAP20", "level 20: gotcha!", "HUSTR_20"),
 ("title MAP21", "level 21: nirvana", "HUSTR_21"),
 ("title MAP22", "level 22: the catacombs", "HUSTR_22"),
 ("title MAP23", "level 23: barrels o' fun", "HUSTR_23"),
 ("title MAP24", "level 24: the chasm", "HUSTR_24"),
 ("title MAP25", "level 25: bloodfalls", "HUSTR_25"),
 ("title MAP26", "level 26: the abandoned mines", "HUSTR_26"),
 ("title MAP27", "level 27: monster condo", "HUSTR_27"),
 ("title MAP28", "level 28: the spirit world", "HUSTR_28"),
 ("title MAP29", "level 29: the living end", "HUSTR_29"),
 ("title MAP30", "level 30: icon of sin", "HUSTR_30"),
 ("title MAP31", "level 31: wolfenstein", "HUSTR_31"),
 ("title MAP32", "level 32: grosse", "HUSTR_32"),
 ("title Plutonia MAP01", "level 1: congo", "PHUSTR_1"),
 ("title Plutonia MAP02", "level 2: well of souls", "PHUSTR_2"),
 ("title Plutonia MAP03", "level 3: aztec", "PHUSTR_3"),
 ("title Plutonia MAP04", "level 4: caged", "PHUSTR_4"),
 ("title Plutonia MAP05", "level 5: ghost town", "PHUSTR_5"),
 ("title Plutonia MAP06", "level 6: baron's lair", "PHUSTR_6"),
 ("title Plutonia MAP07", "level 7: caughtyard", "PHUSTR_7"),
 ("title Plutonia MAP08", "level 8: realm", "PHUSTR_8"),
 ("title Plutonia MAP09", "level 9: abattoire", "PHUSTR_9"),
 ("title Plutonia MAP10", "level 10: onslaught", "PHUSTR_10"),
 ("title Plutonia MAP11", "level 11: hunted", "PHUSTR_11"),
 ("title Plutonia MAP12", "level 12: speed", "PHUSTR_12"),
 ("title Plutonia MAP13", "level 13: the crypt", "PHUSTR_13"),
 ("title Plutonia MAP14", "level 14: genesis", "PHUSTR_14"),
 ("title Plutonia MAP15", "level 15: the twilight", "PHUSTR_15"),
 ("title Plutonia MAP16", "level 16: the omen", "PHUSTR_16"),
 ("title Plutonia MAP17", "level 17: compound", "PHUSTR_17"),
 ("title Plutonia MAP18", "level 18: neurosphere", "PHUSTR_18"),
 ("title Plutonia MAP19", "level 19: nme", "PHUSTR_19"),
 ("title Plutonia MAP20", "level 20: the death domain", "PHUSTR_20"),
 ("title Plutonia MAP21", "level 21: slayer", "PHUSTR_21"),
 ("title Plutonia MAP22", "level 22: impossible mission", "PHUSTR_22"),
 ("title Plutonia MAP23", "level 23: tombstone", "PHUSTR_23"),
 ("title Plutonia MAP24", "level 24: the final frontier", "PHUSTR_24"),
 ("title Plutonia MAP25", "level 25: the temple of darkness", "PHUSTR_25"),
 ("title Plutonia MAP26", "level 26: bunker", "PHUSTR_26"),
 ("title Plutonia MAP27", "level 27: anti-christ", "PHUSTR_27"),
 ("title Plutonia MAP28", "level 28: the sewers", "PHUSTR_28"),
 ("title Plutonia MAP29", "level 29: odyssey of noises", "PHUSTR_29"),
 ("title Plutonia MAP30", "level 30: the gateway of hell", "PHUSTR_30"),
 ("title Plutonia MAP31", "level 31: cyberden", "PHUSTR_31"),
 ("title Plutonia MAP32", "level 32: go 2 it", "PHUSTR_32"),
 ("title TNT MAP01", "level 1: system control", "THUSTR_1"),
 ("title TNT MAP02", "level 2: human bbq", "THUSTR_2"),
 ("title TNT MAP03", "level 3: power control", "THUSTR_3"),
 ("title TNT MAP04", "level 4: wormhole", "THUSTR_4"),
 ("title TNT MAP05", "level 5: hanger", "THUSTR_5"),
 ("title TNT MAP06", "level 6: open season", "THUSTR_6"),
 ("title TNT MAP07", "level 7: prison", "THUSTR_7"),
 ("title TNT MAP08", "level 8: metal", "THUSTR_8"),
 ("title TNT MAP09", "level 9: stronghold", "THUSTR_9"),
 ("title TNT MAP10", "level 10: redemption", "THUSTR_10"),
 ("title TNT MAP11", "level 11: storage facility", "THUSTR_11"),
 ("title TNT MAP12", "level 12: crater", "THUSTR_12"),
 ("title TNT MAP13", "level 13: nukage processing", "THUSTR_13"),
 ("title TNT MAP14", "level 14: steel works", "THUSTR_14"),
 ("title TNT MAP15", "level 15: dead zone", "THUSTR_15"),
 ("title TNT MAP16", "level 16: deepest reaches", "THUSTR_16"),
 ("title TNT MAP17", "level 17: processing area", "THUSTR_17"),
 ("title TNT MAP18", "level 18: mill", "THUSTR_18"),
 ("title TNT MAP19", "level 19: shipping/respawning", "THUSTR_19"),
 ("title TNT MAP20", "level 20: central processing", "THUSTR_20"),
 ("title TNT MAP21", "level 21: administration center", "THUSTR_21"),
 ("title TNT MAP22", "level 22: habitat", "THUSTR_22"),
 ("title TNT MAP23", "level 23: lunar mining project", "THUSTR_23"),
 ("title TNT MAP24", "level 24: quarry", "THUSTR_24"),
 ("title TNT MAP25", "level 25: baron's den", "THUSTR_25"),
 ("title TNT MAP26", "level 26: ballistyx", "THUSTR_26"),
 ("title TNT MAP27", "level 27: mount pain", "THUSTR_27"),
 ("title TNT MAP28", "level 28: heck", "THUSTR_28"),
 ("title TNT MAP29", "level 29: river styx", "THUSTR_29"),
 ("title TNT MAP30", "level 30: last call", "THUSTR_30"),
 ("title TNT MAP31", "level 31: pharaoh", "THUSTR_31"),
 ("title TNT MAP32", "level 32: caribbean", "THUSTR_32"),
 ("finale E1", "Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n", "E1TEXT"),
 ("finale E2", "You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno.", "E2TEXT"),
 ("finale E3", "The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ...", "E3TEXT"),
 ("finale E4", "the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!", "E4TEXT"),
 ("finale MAP06", "YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE.", "C1TEXT"),
 ("finale MAP11", "YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY.", "C2TEXT"),
 ("finale MAP20", "YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?", "C3TEXT"),
 ("finale MAP30", "THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n", "C4TEXT"),
 ("finale MAP15", "CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE.", "C5TEXT"),
 ("finale MAP31", "CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n", "C6TEXT"),
 ("finale Plutonia MAP06", "You gloat over the steaming carcass of the\nGuardian.  With its death, you've wrested\nthe Accelerator from the stinking claws\nof Hell.  You relax and glance around the\nroom.  Damn!  There was supposed to be at\nleast one working prototype, but you can't\nsee it. The demons must have taken it.\n\nYou must find the prototype, or all your\nstruggles will have been wasted. Keep\nmoving, keep fighting, keep killing.\nOh yes, keep living, too.", "P1TEXT"),
 ("finale Plutonia MAP11", "Even the deadly Arch-Vile labyrinth could\nnot stop you, and you've gotten to the\nprototype Accelerator which is soon\nefficiently and permanently deactivated.\n\nYou're good at that kind of thing.", "P2TEXT"),
 ("finale Plutonia MAP20", "You've bashed and battered your way into\nthe heart of the devil-hive.  Time for a\nSearch-and-Destroy mission, aimed at the\nGatekeeper, whose foul offspring is\ncascading to Earth.  Yeah, he's bad. But\nyou know who's worse!\n\nGrinning evilly, you check your gear, and\nget ready to give the bastard a little Hell\nof your own making!", "P3TEXT"),
 ("finale Plutonia MAP30", "The Gatekeeper's evil face is splattered\nall over the place.  As its tattered corpse\ncollapses, an inverted Gate forms and\nsucks down the shards of the last\nprototype Accelerator, not to mention the\nfew remaining demons.  You're done. Hell\nhas gone back to pounding bad dead folks \ninstead of good live ones.  Remember to\ntell your grandkids to put a rocket\nlauncher in your coffin. If you go to Hell\nwhen you die, you'll need it for some\nfinal cleaning-up ...", "P4TEXT"),
 ("finale Plutonia MAP15", "You've found the second-hardest level we\ngot. Hope you have a saved game a level or\ntwo previous.  If not, be prepared to die\naplenty. For master marines only.", "P5TEXT"),
 ("finale Plutonia MAP31", "Betcha wondered just what WAS the hardest\nlevel we had ready for ya?  Now you know.\nNo one gets out alive.", "P6TEXT"),
 ("finale TNT MAP06", "You've fought your way out of the infested\nexperimental labs.   It seems that UAC has\nonce again gulped it down.  With their\nhigh turnover, it must be hard for poor\nold UAC to buy corporate health insurance\nnowadays..\n\nAhead lies the military complex, now\nswarming with diseased horrors hot to get\ntheir teeth into you. With luck, the\ncomplex still has some warlike ordnance\nlaying around.", "T1TEXT"),
 ("finale TNT MAP11", "You hear the grinding of heavy machinery\nahead.  You sure hope they're not stamping\nout new hellspawn, but you're ready to\nream out a whole herd if you have to.\nThey might be planning a blood feast, but\nyou feel about as mean as two thousand\nmaniacs packed into one mad killer.\n\nYou don't plan to go down easy.", "T2TEXT"),
 ("finale TNT MAP20", "The vista opening ahead looks real damn\nfamiliar. Smells familiar, too -- like\nfried excrement. You didn't like this\nplace before, and you sure as hell ain't\nplanning to like it now. The more you\nbrood on it, the madder you get.\nHefting your gun, an evil grin trickles\nonto your face. Time to take some names.", "T3TEXT"),
 ("finale TNT MAP30", "Suddenly, all is silent, from one horizon\nto the other. The agonizing echo of Hell\nfades away, the nightmare sky turns to\nblue, the heaps of monster corpses start \nto evaporate along with the evil stench \nthat filled the air. Jeeze, maybe you've\ndone it. Have you really won?\n\nSomething rumbles in the distance.\nA blue light begins to glow inside the\nruined skull of the demon-spitter.", "T4TEXT"),
 ("finale TNT MAP15", "What now? Looks totally different. Kind\nof like King Tut's condo. Well,\nwhatever's here can't be any worse\nthan usual. Can it?  Or maybe it's best\nto let sleeping gods lie..", "T5TEXT"),
 ("finale TNT MAP31", "Time for a vacation. You've burst the\nbowels of hell and by golly you're ready\nfor a break. You mutter to yourself,\nMaybe someone else can kick Hell's ass\nnext time around. Ahead lies a quiet town,\nwith peaceful flowing water, quaint\nbuildings, and presumably no Hellspawn.\n\nAs you step off the transport, you hear\nthe stomp of a cyberdemon's iron shoe.", "T6TEXT"),
 ("cast zombieman", "ZOMBIEMAN", "CC_ZOMBIE"),
 ("cast shotgun guy", "SHOTGUN GUY", "CC_SHOTGUN"),
 ("cast chaingunner", "HEAVY WEAPON DUDE", "CC_HEAVY"),
 ("cast imp", "IMP", "CC_IMP"),
 ("cast demon", "DEMON", "CC_DEMON"),
 ("cast lost soul", "LOST SOUL", "CC_LOST"),
 ("cast cacodemon", "CACODEMON", "CC_CACO"),
 ("cast hell knight", "HELL KNIGHT", "CC_HELL"),
 ("cast baron", "BARON OF HELL", "CC_BARON"),
 ("cast arachnotron", "ARACHNOTRON", "CC_ARACH"),
 ("cast pain elemental", "PAIN ELEMENTAL", "CC_PAIN"),
 ("cast revenant", "REVENANT", "CC_REVEN"),
 ("cast mancubus", "MANCUBUS", "CC_MANCU"),
 ("cast arch-vile", "ARCH-VILE", "CC_ARCH"),
 ("cast spider mastermind", "THE SPIDER MASTERMIND", "CC_SPIDER"),
 ("cast cyberdemon", "THE CYBERDEMON", "CC_CYBER"),
 ("cast player", "OUR HERO", "CC_HERO"),
 ("startup developer mode", "Development mode ON.\n", "D_DEVSTR"),
 ("startup CD-ROM", "CD-ROM Version: default.cfg from c:\\doomdata\n", "D_CDROM"),
];
}
pub use t::*;
