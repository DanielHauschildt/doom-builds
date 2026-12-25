//! The game: everything that decides the game state. No SDL here.
pub mod level;
pub mod mobj;
pub mod maputil;
pub mod pmap;
pub mod sight;
pub mod specials;
pub mod movers;
pub mod interact;
pub mod player;
pub mod kart;
pub mod course;
pub mod flow;
pub mod demo;
pub mod dehacked;
pub mod cheats;
pub mod startup;

use crate::assets::Assets;
use crate::data::*;
use crate::fixed::*;
use crate::wad::Wad;
use level::*;
use std::sync::Arc;

pub type MobjId = u32;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
    /// cell the object is linked in (for the original's unlink semantics)
    pub angle: Angle,
    pub sprite: usize,
    pub frame: u32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: u32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<MobjId>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<MobjId>,
    pub removed: bool,
    /// index into Game::racers if this is a racer body
    pub racer: Option<usize>,
    /// a power pack (backpack placed in place of a pickup)
    pub pack: bool,
    pub seeker: bool,
    pub slick: bool,
}

impl Default for Mobj {
    fn default() -> Self {
        Mobj {
            x: 0, y: 0, z: 0, snext: None, sprev: None, bnext: None, bprev: None, angle: 0, sprite: 0, frame: 0,
            subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0, validcount: 0,
            type_: 0, tics: 0, state: 0, flags: 0, health: 0, movedir: 0, movecount: 0, target: None,
            reactiontime: 0, threshold: 0, player: None, lastlook: 0, spawnpoint: MapThing::default(), tracer: None,
            removed: false, racer: None, pack: false, seeker: false, slick: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

pub const NUMPOWERS: usize = 6;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<MobjId>,
    pub playerstate: PlayerState,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub didsecret: bool,
    pub turbo_marked: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction {
    Nothing,
    LoadLevel,
    NewGame,
    LoadGame,
    SaveGame,
    PlayDemo,
    Completed,
    Victory,
    WorldDone,
    Screenshot,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum GameVersion {
    V1_2,
    V1_5,
    V1_666,
    V1_7,
    V1_8,
    V1_9,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}

/// A sound that the game wants to start; the sound system decides about it.
#[derive(Clone, Copy, Debug)]
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    Switch(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum SoundEvent {
    Start { origin: SoundOrigin, sfx: usize, x: Fixed, y: Fixed },
    StopOrigin(SoundOrigin),
    StopAll,
    Music { num: usize, looping: bool },
    PauseMusic(bool),
}

/// Results that outlive a rule (chapter 05 §0.2).
#[derive(Clone, Debug, Default)]
pub struct MapGlobals {
    pub tmthing: Option<MobjId>,
    pub tmflags: u32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    pub validcount: i32,
    pub crushchange: bool,
    pub nofit: bool,
    /// first racer that blocked the last position check
    pub blocking_racer: Option<MobjId>,
    /// position checks for grid slots don't touch items
    pub test_only: bool,
}

pub struct Thinker {
    pub kind: ThinkerKind,
    pub removed: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum ThinkerKind {
    Mobj(MobjId),
    Mover(u32),
}

pub struct Game {
    pub wad: Arc<Wad>,
    pub assets: Arc<Assets>,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub texts: std::collections::HashMap<String, String>,
    pub cheat_codes: cheats::CheatCodes,
    pub gamemode: GameMode,
    pub gameversion: GameVersion,
    pub is_doom2: bool,
    pub has_map31: bool,

    pub rng: Random,
    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<movers::Mover>,
    pub g: MapGlobals,
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playerstarts: [Option<MapThing>; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,
    pub activeceilings: Vec<Option<u32>>,
    pub activeplats: Vec<Option<u32>>,
    pub buttons: Vec<specials::Button>,
    pub linespeciallist: Vec<usize>,
    pub levelclock: i32,
    pub leveltime: i32,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: flow::WbStartStruct,

    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub prev_skill_for_fast: i32,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub netgame: bool,
    pub deathmatch: i32,
    pub paused: bool,
    pub usergame: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub viewactive: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub secretexit: bool,
    pub wminfo_next: i32,
    pub skytexture: i32,
    pub totalrivals: usize,
    pub rivals_option: Option<usize>,
    pub levelstarttic: i32,
    pub sounds: Vec<SoundEvent>,
    pub timelimit: i32,
    pub leveltimer: Option<i32>,
    pub turbo_scale: i32,

    pub kart: kart::KartState,
    pub course: course::Course,
    pub flow: flow::FlowState,
    pub demo: demo::DemoState,
    pub animations: Vec<specials::Anim>,
    pub tex_trans: Vec<i32>,
    pub flat_trans: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub cheat_progress: cheats::CheatProgress,
    pub message_queue: Vec<(usize, String)>,
    pub weapons: Vec<WeaponInfo>,
    /// how often each rule was reached (for testing)
    pub stats: std::collections::BTreeMap<&'static str, u32>,
}

impl Game {
    pub fn text(&self, key: &str) -> String {
        self.texts.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    pub fn start_sound(&mut self, origin: Option<MobjId>, sfx: usize) {
        if sfx == 0 {
            return;
        }
        match origin {
            Some(id) => {
                let m = &self.mobjs[id as usize];
                let (x, y) = (m.x, m.y);
                self.sounds.push(SoundEvent::Start { origin: SoundOrigin::Mobj(id), sfx, x, y });
            }
            None => self.sounds.push(SoundEvent::Start { origin: SoundOrigin::None, sfx, x: 0, y: 0 }),
        }
    }

    pub fn start_sector_sound(&mut self, sector: usize, sfx: usize) {
        let s = &self.level.sectors[sector];
        let (x, y) = (s.soundorg_x, s.soundorg_y);
        self.sounds.push(SoundEvent::Start { origin: SoundOrigin::Sector(sector), sfx, x, y });
    }

    pub fn change_music(&mut self, num: usize, looping: bool) {
        self.sounds.push(SoundEvent::Music { num, looping });
    }

    pub fn note(&mut self, k: &'static str) {
        *self.stats.entry(k).or_insert(0) += 1;
    }

    /// A hash of the game state, to compare a recording with its playback.
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut mix = |v: i64| {
            h ^= v as u64;
            h = h.wrapping_mul(0x100000001b3);
        };
        mix(self.gametic as i64);
        mix(self.leveltime as i64);
        mix(self.rng.prndindex as i64);
        mix(self.gamemap as i64);
        for m in &self.mobjs {
            if m.removed {
                continue;
            }
            for v in [m.x, m.y, m.z, m.momx, m.momy, m.momz, m.angle as i32, m.state as i32, m.flags as i32, m.health, m.tics, m.reactiontime] {
                mix(v as i64);
            }
        }
        for r in &self.kart.racers {
            for v in [r.burst, r.shield, r.spin, r.roll, r.stall, r.volley, r.laps, r.charge, r.last_sq as i32, r.finished as i32] {
                mix(v as i64);
            }
        }
        for s in &self.level.sectors {
            mix(s.floorheight as i64);
            mix(s.ceilingheight as i64);
        }
        h
    }

    pub fn m(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    pub fn mm(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }

    pub fn is_commercial(&self) -> bool {
        self.gamemode == GameMode::Commercial
    }
}
