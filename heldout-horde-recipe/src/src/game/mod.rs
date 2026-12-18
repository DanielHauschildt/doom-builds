//! The game: everything that decides the game state. No SDL here.
pub mod fixed;
pub mod info;
pub mod json;
pub mod level;
pub mod wad;
pub mod setup;
pub mod mobj;
pub mod maputl;
pub mod map;
pub mod sight;
pub mod enemy;
pub mod pspr;
pub mod inter;
pub mod spec;
pub mod doors;
pub mod floors;
pub mod ceilings;
pub mod plats;
pub mod lights;
pub mod switches;
pub mod user;
pub mod tick;
pub mod flow;
pub mod demo;
pub mod saveg;
pub mod horde;
pub mod cheats;
pub mod sound;
pub mod startup;

use fixed::*;
use info::Info;
use level::*;
use wad::Wad;

pub use crate::ui::UiState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edition {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Version {
    V12,
    V15,
    V1666,
    V17,
    V18,
    V19,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameKind {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ticcmd {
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
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Psp {
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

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

pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: i32 = 5;

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<usize>,
    pub playerstate: PlayerState,
    pub cmd: Ticcmd,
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
    pub attacker: Option<usize>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
    /// turbo warning mark (chapter 01 §3.3)
    pub turbo_mark: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SndOrigin {
    None,
    Mobj(usize),
    Sector(usize),
    Button(usize),
}

/// Results that outlive a rule (chapter 00 §5, chapter 05 §0.2), and scratch values of chapter 05.
#[derive(Clone, Default)]
pub struct Tm {
    pub thing: Option<usize>,
    pub flags: i32,
    pub x: Fixed,
    pub y: Fixed,
    pub bbox: [Fixed; 4],
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub dropoff: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<usize>,
    pub onground: bool,
    pub bulletslope: Fixed,
    // scratch
    pub aimslope: Fixed,
    pub shootz: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub shootthing: Option<usize>,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_sector_change: bool,
    pub bombsource: Option<usize>,
    pub bombspot: usize,
    pub bombdamage: i32,
    pub trace: maputl::DivLine,
    pub intercepts: Vec<maputl::Intercept>,
    pub usething: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Clone, Debug, Default)]
pub struct WbStart {
    pub epsd: i32, // 0-based
    pub didsecret: bool,
    pub last: i32, // 0-based
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Clone, Debug, Default)]
pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<(i32, i32, i32)>, // originx, originy, patch index in PNAMES
}

/// Command line options relevant to the game.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub args: Vec<String>,
}

impl Options {
    pub fn check(&self, name: &str) -> Option<usize> {
        self.args.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.args.get(i + 1).cloned()
    }
}

pub struct Game {
    pub info: Info,
    pub wad: Wad,
    pub opts: Options,
    pub edition: Edition,
    pub version: Version,
    pub kind: GameKind,
    pub rng: Rng,
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub prevskill: i32,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub deathmatch: i32,
    pub netgame: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub paused: bool,
    pub usergame: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    pub singledemo: bool,
    pub viewactive: bool,
    pub lvl: Level,
    pub leveltime: i32,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: WbStart,
    pub tm: Tm,
    pub validcount: i32,
    pub textures: Vec<TextureDef>,
    pub firstflat: i32,
    pub numflats: i32,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub anims: Vec<(bool, i32, i32)>, // istexture, basepic, numpics
    pub switchlist: Vec<i32>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub levelstarts: [MapThing; 4],
    pub levelstart_seen: [bool; 4],
    pub levelstarttic: i32,
    pub secretexit: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub next_map_unchanged: i32, // for "unchanged" next map (01 §6.3)
    pub brain_flip: bool,
    pub savegameslot: i32,
    pub savedescription: String,
    pub sendpause: bool,
    pub sendsave: bool,
    pub demo: demo::DemoState,
    pub horde: horde::Horde,
    pub ui: UiState,
    pub snd: sound::SoundState,
    pub consistancy: [[i16; 128]; 4],
    pub timelimit: i32,
    pub turbo_scale: i32,
    pub ticdup: i32,
    pub exit_code: Option<i32>,
    pub quit_message: Option<String>,
    pub cheat_state: cheats::CheatState,
    pub wipe_pending: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    pub savegame_dir: String,
    pub loadgame_slot: i32,
    pub fatal: Option<String>,
    /// commands made for the coming tic, one per player
    pub netcmds: [Ticcmd; 4],
    pub screenshot_pending: bool,
    pub devparm: bool,
}

impl Game {
    pub fn mo(&self, i: usize) -> &Mobj {
        &self.lvl.mobjs[i]
    }
    pub fn mo_mut(&mut self, i: usize) -> &mut Mobj {
        &mut self.lvl.mobjs[i]
    }
    pub fn p_random(&mut self) -> i32 {
        self.rng.p()
    }
    pub fn m_random(&mut self) -> i32 {
        self.rng.m()
    }
    pub fn text(&self, key: &str) -> String {
        self.info.text(key).to_string()
    }
    pub fn is_doom2(&self) -> bool {
        self.edition == Edition::Commercial
    }
    pub fn fatal(&self, msg: &str) -> ! {
        panic!("FATAL: {}", msg);
    }
    pub fn local(&self) -> &Player {
        &self.players[self.consoleplayer]
    }
    /// Texture number by name (chapter 03 §4.3), None if unknown.
    pub fn texture_num_check(&self, raw: &[u8]) -> Option<i32> {
        if raw.first() == Some(&b'-') {
            return Some(0);
        }
        let n = norm8(raw);
        self.textures.iter().position(|t| t.name == n).map(|i| i as i32)
    }
    pub fn texture_num(&self, raw: &[u8]) -> i32 {
        match self.texture_num_check(raw) {
            Some(t) => t,
            None => self.fatal(&format!("R_TextureNumForName: {} not found", wad::name_str(&norm8(raw)))),
        }
    }
    pub fn flat_num(&self, raw: &[u8]) -> i32 {
        match self.wad.find8(raw) {
            Some(i) => i as i32 - self.firstflat,
            None => self.fatal(&format!("R_FlatNumForName: {} not found", wad::name_str(&norm8(raw)))),
        }
    }
    pub fn flat_num_check(&self, raw: &[u8]) -> Option<i32> {
        self.wad.find8(raw).map(|i| i as i32 - self.firstflat)
    }
}

pub fn norm8(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8 {
        if i >= raw.len() || raw[i] == 0 {
            break;
        }
        n[i] = raw[i].to_ascii_uppercase();
    }
    n
}
