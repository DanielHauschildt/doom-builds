//! The game: everything that decides the game state. No window, no drawing.

pub mod data;
pub mod enemy;
pub mod fixed;
pub mod info;
pub mod inter;
pub mod level;
pub mod map;
pub mod maputl;
pub mod mobj;
pub mod movers;
pub mod pspr;
pub mod savegame;
pub mod sight;
pub mod sound;
pub mod spec;
pub mod textures;
pub mod ticker;
pub mod turnbased;
pub mod user;
pub mod wad;
pub mod gameloop;
pub mod cheats;
pub mod input;
pub mod wi;
pub mod finale;
pub mod setup;

pub use data::sfx;
pub use data::mt;
use fixed::*;
use info::Info;
use level::*;
use mobj::Mobj;
use movers::Mover;
use std::sync::Mutex;
use textures::TextureSet;
use wad::Wad;

pub type MobjId = usize;

pub const MAXPLAYERS: usize = 4;
pub const NUMCARDS: usize = 6;
pub const NUMPOWERS: usize = 6;
pub const NUMWEAPONS: usize = 9;
pub const NUMAMMO: usize = 4;
pub const ITEMQUESIZE: usize = 128;
pub const BODYQUESIZE: usize = 32;
pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;

pub const SK_BABY: i32 = 0;
pub const SK_NIGHTMARE: i32 = 4;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_WAIT: u8 = 64;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;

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

pub const MAXHEALTH: i32 = 100;

pub static DEMO_RECORDING: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);

/// Ends the program with a message (chapter 00 "fatal error"). A recording that is being made is still written.
pub fn fatal(msg: &str) -> ! {
    finish_demo_recording();
    eprintln!("{}", msg);
    std::process::exit(1);
}

pub fn finish_demo_recording() {
    if let Ok(mut g) = DEMO_RECORDING.lock() {
        if let Some((name, mut buf)) = g.take() {
            buf.push(0x80);
            let _ = std::fs::write(&name, &buf);
            eprintln!("Demo {} recorded", name);
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    pub state: i32, // 0 = none
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone, Default)]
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
    pub cards: [bool; NUMCARDS],
    pub backpack: bool,
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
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
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thinker {
    Mobj(MobjId),
    Mover(usize),
    Removed,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMission {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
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
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Clone, Default)]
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
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Clone, Copy, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg_sector: Option<usize>,
    pub used: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

/// Messages the game sends to the parts that show things.
#[derive(Clone, Debug)]
pub enum Event {
    StartMusic(i32, bool),
    PauseMusic(bool),
    StopMusic,
}

pub struct Game {
    pub wad: Wad,
    pub info: Info,
    pub tex: TextureSet,
    pub level: Level,
    pub levellump: usize,
    pub gamemode: GameMode,
    pub gamemission: GameMission,
    pub gameversion: GameVersion,
    pub rng: Rng,

    pub mobjs: Vec<Mobj>,
    pub free_mobjs: Vec<MobjId>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Option<Mover>>,
    pub free_movers: Vec<usize>,

    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,

    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub solo_net: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub prev_skill_for_fast: i32,
    pub timelimit: i32,

    pub leveltime: i32,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: WbStart,
    pub gameaction: GameAction,
    pub gamestate: GameState,
    pub paused: bool,
    pub usergame: bool,
    pub secretexit: bool,
    pub viewactive: bool,

    // results that later rules read (chapter 05 §0.2)
    pub tmthing: Option<MobjId>,
    pub tmflags: i32,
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
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub validcount: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_change_sector: bool,
    pub bombsource: Option<MobjId>,
    pub bombspot: Option<MobjId>,
    pub bombdamage: i32,
    pub usething: Option<MobjId>,
    pub onground: bool,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: Option<MobjId>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub trace: maputl::DivLine,
    pub intercepts: Vec<maputl::Intercept>,
    pub corpsehit: Option<MobjId>,
    pub vileobj: Option<MobjId>,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub sight_state: sight::SightState,

    pub playerstarts: [MapThing; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [Option<MobjId>; BODYQUESIZE],
    pub bodyqueslot: usize,
    pub itemrespawnque: [MapThing; ITEMQUESIZE],
    pub itemrespawntime: [i32; ITEMQUESIZE],
    pub iquehead: usize,
    pub iquetail: usize,

    pub activeceilings: [Option<usize>; MAXCEILINGS],
    pub activeplats: [Option<usize>; MAXPLATS],
    pub buttonlist: [Button; MAXBUTTONS],
    pub scrolllines: Vec<usize>,
    pub anims: Vec<Anim>,
    pub switchlist: Vec<i32>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,
    pub skyflatnum: i32,
    pub skytexture: i32,

    pub sound: sound::SoundState,
    pub events: Vec<Event>,

    pub tb: turnbased::TurnBased,

    // hooks for the parts that show things
    pub st_start_pending: bool,
    pub hu_start_pending: bool,
    pub automap_close_request: bool,
    pub wipe_request: bool,

    pub gl: gameloop::LoopState,
    pub input: input::InputState,
    pub cheats: cheats::CheatState,
    pub wi: wi::WiState,
    pub finale: finale::FinaleState,
    pub bulletslope: Fixed,
    pub menuactive: bool,
    /// Test build without the variant (feature "classic").
    pub classic: bool,
}

impl Game {
    /// Messages for the local player respect the message setting at the display side.
    pub fn player_message(&mut self, p: usize, msg: &str) {
        self.players[p].message = Some(msg.to_string());
    }

    pub fn text(&self, key: &str) -> String {
        self.info.text(key).to_string()
    }

    pub fn alloc_mover(&mut self, m: Mover) -> usize {
        let id = if let Some(id) = self.free_movers.pop() {
            self.movers[id] = Some(m);
            id
        } else {
            self.movers.push(Some(m));
            self.movers.len() - 1
        };
        self.thinkers.push(Thinker::Mover(id));
        id
    }

    pub fn remove_mover(&mut self, id: usize) {
        if let Some(t) = self.thinkers.iter().rposition(|t| *t == Thinker::Mover(id)) {
            self.thinkers[t] = Thinker::Removed;
        }
        self.movers[id] = None;
    }
}


