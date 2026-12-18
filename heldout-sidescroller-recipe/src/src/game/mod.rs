//! The game: everything that decides the game state. No SDL here.
#![allow(dead_code)]
pub mod level;
pub mod mobj;
pub mod maputl;
pub mod map;
pub mod sight;
pub mod enemy;
pub mod weapon;
pub mod inter;
pub mod spec;
pub mod movers;
pub mod user;
pub mod route;
pub mod flow;
pub mod fixmaps;
pub mod save;
pub mod sound;
pub mod res;
pub mod dehacked;
pub mod cheat;

use crate::data::*;
use crate::fixed::*;
pub use level::*;
pub use res::Res;

pub type Mid = usize;

pub const MF_PICKUP: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 1024;
pub const MF_PICKUPITEMS: i32 = 2048;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_SLIDE: i32 = 8192;
pub const MF_FLOAT: i32 = 16384;
pub const MF_TELEPORT: i32 = 32768;
pub const MF_MISSILE: i32 = 65536;
pub const MF_DROPPED: i32 = 131072;
pub const MF_SHADOW: i32 = 262144;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_TRANSLATION: i32 = 0x0C000000;
pub const MF_TRANSSHIFT: i32 = 26;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MAXHEALTH: i32 = 100;
pub const TICRATE: i32 = 35;

// mobj types used by name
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
pub const MT_CLIP: usize = 63;
pub const MT_CHAINGUN: usize = 73;
pub const MT_SHOTGUN: usize = 77;

// weapons
pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
pub const WP_NOCHANGE: i32 = 10;
pub const AM_NOAMMO: i32 = 5;

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const INVULNTICS: i32 = 30 * TICRATE;
pub const INVISTICS: i32 = 60 * TICRATE;
pub const INFRATICS: i32 = 120 * TICRATE;
pub const IRONTICS: i32 = 60 * TICRATE;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_JUMP: u8 = 64;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<Mid>,
    pub sprev: Option<Mid>,
    pub bnext: Option<Mid>,
    pub bprev: Option<Mid>,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub typ: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<Mid>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<Mid>,
    pub removed: bool,
    pub cell: Option<usize>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    pub state: Option<usize>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

/// The variant's route of a player (VARIANT §1, §2).
#[derive(Clone, Default, Debug)]
pub struct Route {
    pub points: Vec<(Fixed, Fixed)>,
    /// start position of each piece; pieces[i] goes from points[i] to points[i+1]
    pub starts: Vec<Fixed>,
    pub lens: Vec<Fixed>,
    pub angles: Vec<Angle>,
    pub length: Fixed,
    pub leads: i32, // 0 nowhere, 1 exit, 2 secret exit
    pub valid: bool,
    /// the first piece goes from the place to the start square's center
    pub first_special: bool,
    /// bounding box (minx, miny, maxx, maxy) of each piece
    pub bboxes: Vec<(Fixed, Fixed, Fixed, Fixed)>,
}

#[derive(Clone, Default, Debug)]
pub struct Player {
    pub mo: Option<Mid>,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: Option<Mid>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    // variant
    pub route: Route,
    pub rpos: Fixed,
    pub rspeed: Fixed,
    pub backward: bool,
    pub jumpheld: bool,
    /// counts teleports of the body (route move stops after one)
    pub teleports: u32,
    pub turbo_mark: bool,
}

#[derive(Clone, Debug)]
pub struct Door { pub typ: i32, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone, Debug)]
pub struct Floor { pub typ: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i32, pub floordestheight: Fixed, pub speed: Fixed }
#[derive(Clone, Debug)]
pub struct Ceiling { pub typ: i32, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }
#[derive(Clone, Debug)]
pub struct Plat { pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub typ: i32 }
#[derive(Clone, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Debug)]
pub struct Fire { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Debug)]
pub enum Mover {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(Fire),
}

#[derive(Clone, Debug)]
pub struct MoverSlot {
    pub m: Mover,
    pub removed: bool,
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Th {
    Mobj(Mid),
    Mover(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    pub wherewhich: i32, // 0 top 1 middle 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: Option<usize>, // sector
    pub used: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Version { V1_9, Ultimate }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode { Shareware, Registered, Retail, Commercial }

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer { pub ingame: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }

#[derive(Clone, Copy, Default, Debug)]
pub struct WbStart {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: i32,
    pub plyr: [WbPlayer; 4],
}

/// Global results that outlive a rule (chapter 05 §0.2) and the variables of map checks.
#[derive(Clone, Default)]
pub struct MapVars {
    pub tmthing: Option<Mid>,
    pub tmflags: i32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoff: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub linetarget: Option<Mid>,
    pub attackrange: Fixed,
    pub shootthing: Option<Mid>,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub bombsource: Option<Mid>,
    pub bombspot: Option<Mid>,
    pub bombdamage: i32,
    pub nofit: bool,
    pub crushchange: bool,
    pub validcount: i32,
    pub usething: Option<Mid>,
    pub bestslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub slidemo: Option<Mid>,
    pub onground: bool,
    pub ignore_players: bool,
    pub in_sector_change: bool,
    pub vileobj: Option<Mid>,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub soundtarget: Option<Mid>,
    pub sightzstart: Fixed,
    pub st_topslope: Fixed,
    pub st_bottomslope: Fixed,
    pub strace: Divline,
    pub t2x: Fixed,
    pub t2y: Fixed,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Divline { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

pub struct Game {
    pub res: Res,
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: std::collections::HashMap<String, String>,
    pub cheat_codes: Vec<(String, String)>,
    pub mode: Mode,
    pub version: Version,
    pub doom2: bool,

    pub lv: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Th>,
    pub movers: Vec<MoverSlot>,
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub rng: Rng,
    pub m: MapVars,

    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub solonet: bool,
    pub prev_skill_fast: i32,
    pub leveltime: i32,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub paused: bool,
    pub usergame: bool,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub wminfo_next: i32,
    pub levels_timer: bool,
    pub levels_timecount: i32,
    pub timelimit: i32,
    pub turbo_scale: i32,
    pub skytexture: i32,

    pub playerstarts: [Option<MapThing>; 4],
    pub playerstarts_ever: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: Vec<Mid>,
    pub bodyqueslot: usize,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttonlist: [Button; 16],
    pub scrollers: Vec<usize>,
    pub braintargets: Vec<Mid>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    pub snd: sound::SoundState,
    pub flow: flow::FlowState,
    pub ui: crate::ui::UiState,
    pub cheats: cheat::CheatState,
    pub nodraw: bool,
    pub nofix: bool,
    pub fixall: bool,
    pub finealll: bool,
    pub fixlifts: bool,
    pub initial_health: i32,
    pub initial_bullets: i32,
}

pub fn fatal(msg: &str) -> ! { crate::fatal(msg) }

impl Game {
    pub fn new(res: Res, mode: Mode, version: Version) -> Game {
        let doom2 = mode == Mode::Commercial;
        let mut g = Game {
            res,
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO.to_vec(),
            texts: Default::default(),
            cheat_codes: Vec::new(),
            mode,
            version,
            doom2,
            lv: Level::default(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            movers: Vec::new(),
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            rng: Rng::default(),
            m: MapVars::default(),
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            solonet: false,
            prev_skill_fast: 0,
            leveltime: 0,
            gametic: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            paused: false,
            usergame: false,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            secretexit: false,
            wminfo: WbStart::default(),
            wminfo_next: 0,
            levels_timer: false,
            levels_timecount: 0,
            timelimit: 0,
            turbo_scale: 100,
            skytexture: 0,
            playerstarts: [None; 4],
            playerstarts_ever: [MapThing::default(); 4],
            deathmatchstarts: Vec::new(),
            bodyque: Vec::new(),
            bodyqueslot: 0,
            itemrespawnque: Default::default(),
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: [Button::default(); 16],
            scrollers: Vec::new(),
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            snd: sound::SoundState::default(),
            flow: flow::FlowState::default(),
            ui: crate::ui::UiState::default(),
            cheats: cheat::CheatState::default(),
            nodraw: false,
            nofix: false,
            fixall: false,
            finealll: false,
            fixlifts: false,
            initial_health: 100,
            initial_bullets: 50,
        };
        g.init_texts_and_cheats();
        g
    }
}

impl Game {
    #[inline]
    pub fn mo(&self, i: Mid) -> &Mobj { &self.mobjs[i] }
    #[inline]
    pub fn mo_mut(&mut self, i: Mid) -> &mut Mobj { &mut self.mobjs[i] }
    #[inline]
    pub fn info(&self, i: Mid) -> &MobjInfo { &self.mobjinfo[self.mobjs[i].typ] }
    pub fn sector_of(&self, i: Mid) -> usize { self.lv.subsectors[self.mobjs[i].subsector].sector }

    pub fn text(&self, key: &str) -> String {
        self.texts.get(key).cloned().unwrap_or_else(|| key.to_string())
    }
}
