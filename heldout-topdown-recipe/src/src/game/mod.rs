//! The game: everything that decides the game state, plus the logic of the screens
//! around it (menus, status bar, automap, intermission, finale). Nothing here depends on SDL.
#![allow(clippy::too_many_arguments)]

pub mod automap;
pub mod cheats;
pub mod config;
pub mod data;
pub mod defs;
pub mod dehacked;
pub mod demo;
pub mod enemy;
pub mod finale;
pub mod fixed;
pub mod flow;
pub mod hud;
pub mod info;
pub mod input;
#[cfg(test)]
mod variant_tests;
pub mod intermission;
pub mod interaction;
pub mod known;
pub mod level;
pub mod map;
pub mod menu;
pub mod mobj;
pub mod movers;
pub mod pspr;
pub mod savegame;
pub mod sight;
pub mod sound;
pub mod specials;
pub mod stbar;
pub mod textures;
pub mod user;
pub mod wad;

use defs::*;
use fixed::*;
use info::*;
use level::*;

pub use movers::Mover;

/// A turn of the thinker list: an object or a mover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thinker {
    Mobj(usize),
    Mover(usize),
    Removed,
}

/// Results of the position check etc. that later rules read (chapter 05 §0.2).
#[derive(Clone, Debug, Default)]
pub struct TmState {
    pub thing: Option<MobjId>,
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
    // last opening
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    // aiming and shots
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    // player on ground
    pub onground: bool,
    // squeeze check
    pub crushchange: bool,
    pub nofit: bool,
    pub in_change_sector: bool,
    pub bulletslope: Fixed,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub line: usize,
    pub thing: MobjId,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

/// Information that the intermission gets (chapter 01 §6.2).
#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Debug, Default)]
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

/// An event from the window: a key or button going down or up, mouse movement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons held, motion right, motion forward (up)
    Mouse { buttons: i32, dx: i32, dy: i32 },
    Joystick { buttons: i32, x: i32, y: i32 },
    /// window closed
    Quit,
}

/// Settings of this computer.
#[derive(Clone, Debug)]
pub struct Config {
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: i32,
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafeleft: i32,
    pub key_straferight: i32,
    pub key_aimup: i32,
    pub key_aimdown: i32,
    pub key_aimleft: i32,
    pub key_aimright: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    pub use_mouse: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouseb_speed: i32,
    pub mouseb_use: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub use_joystick: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub snd_channels: i32,
    pub usegamma: i32,
    pub chatmacros: [String; 10],
    pub key_pause: i32,
    pub key_spy: i32,
    pub key_demo_quit: i32,
    pub key_weapons: [i32; 8],
    pub key_prevweapon: i32,
    pub key_nextweapon: i32,
    pub key_view: i32,
    pub dclick_use: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            show_messages: 1,
            key_right: 32,
            key_left: 30,
            key_up: 17,
            key_down: 31,
            key_strafeleft: 51,
            key_straferight: 52,
            key_aimup: 72,
            key_aimdown: 80,
            key_aimleft: 75,
            key_aimright: 77,
            key_fire: 29,
            key_use: 57,
            key_strafe: 56,
            key_speed: 54,
            use_mouse: 1,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouseb_speed: 3,
            mouseb_use: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,
            use_joystick: 0,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            screenblocks: 9,
            detaillevel: 0,
            snd_channels: 8,
            usegamma: 0,
            chatmacros: [
                "No".into(),
                "I'm ready to kick butt!".into(),
                "I'm OK.".into(),
                "I'm not looking too good!".into(),
                "Help!".into(),
                "You suck!".into(),
                "Next time, scumbag...".into(),
                "Come here!".into(),
                "I'll take care of it.".into(),
                "Yes".into(),
            ],
            key_pause: 69,
            key_spy: 88,
            key_demo_quit: 16,
            key_weapons: [2, 3, 4, 5, 6, 7, 8, 9],
            key_prevweapon: 0,
            key_nextweapon: 0,
            key_view: 14,
            dclick_use: 1,
        }
    }
}

pub struct Game {
    // ---- resources ----
    pub wad: wad::Wad,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: [WeaponInfo; 9],
    pub texts: hud::Texts,
    /// test mode: base rules of chapters 01–16 for movement and aim, recordings of version 109
    pub classic: bool,
    /// debug: print player positions every n tics
    pub trace_every: i32,
    pub tex: textures::TextureDefs,
    pub firstflat: usize,
    pub numflats: usize,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub switchlist: Vec<i32>,
    pub anims: Vec<specials::Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub cheat_codes: cheats::CheatCodes,
    pub cfg: Config,

    // ---- what game ----
    pub gamemode: GameMode,
    pub gameversion: GameVersion,
    pub gamemission: Mission,

    // ---- options ----
    pub nomonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub devparm: bool,
    pub nodraw: bool,
    pub timedemo: bool,
    pub singledemo: bool,
    pub solonet: bool,
    pub turbo_scale: i32,
    pub ticdup: i32,
    pub timelimit: i32,
    pub startskill: i32,
    pub startepisode: i32,
    pub startmap: i32,
    pub autostart: bool,
    pub savedir: String,
    pub maxdemo_size: usize,

    // ---- game state ----
    pub rng: Rng,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub respawnmonsters: bool,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: WbStart,
    pub secretexit: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub prev_skill_for_fast: i32,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub playerstart_known: [bool; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: Vec<Option<MobjId>>,
    pub bodyqueslot: usize,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub turbodetected: [bool; MAXPLAYERS],
    pub brain: enemy::BrainState,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_slot: i32,
    pub consistancy: [[i16; 128]; MAXPLAYERS],
    pub maketic: i32,

    // ---- level ----
    pub map: MapData,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Mover>,
    pub thinkers: Vec<Thinker>,
    pub validcount: i32,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttonlist: [specials::Button; 16],
    pub linespeciallist: Vec<usize>,
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,
    pub level_loaded: bool,

    // ---- results of chapter 05 ----
    pub tm: TmState,
    pub intercepts: Vec<Intercept>,
    pub trace: Divline,
    pub intercept_count: i32,
    pub pure_trace: bool,

    // ---- demo ----
    pub demo: demo::DemoState,

    // ---- display side (no influence on the game) ----
    pub snd: sound::SoundSystem,
    pub hud: hud::Hud,
    pub stbar: stbar::StatusBar,
    pub am: automap::Automap,
    pub menu: menu::Menu,
    pub wi: intermission::Intermission,
    pub fin: finale::Finale,
    pub view: user::ViewState,
    pub known: known::Known,
    pub cheat_state: cheats::CheatState,
    pub input: user::InputState,
    pub quit_requested: bool,
    pub quit_at: Option<i32>,
    pub messages_out: Vec<String>,
    pub wipe_requested: bool,
    pub screenshot_requested: bool,
    pub fatal: Option<String>,
    pub exit_message: Option<String>,
    pub demo_title_tic_started: bool,
    pub title: flow::TitleState,
    pub start_health: i32,
    pub start_bullets: i32,
    pub netcmds: [TicCmd; MAXPLAYERS],
    pub local_cmds: std::collections::VecDeque<TicCmd>,
}

pub type GResult<T> = Result<T, String>;

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id]
    }
    #[inline]
    pub fn info(&self, id: MobjId) -> &MobjInfo {
        &self.mobjinfo[self.mobjs[id].kind]
    }
    #[inline]
    pub fn mo_sector(&self, id: MobjId) -> usize {
        self.map.subsectors[self.mobjs[id].subsector].sector
    }
    pub fn fatal(&mut self, msg: String) {
        if self.fatal.is_none() {
            self.fatal = Some(msg);
        }
    }
    pub fn is_doom2(&self) -> bool {
        self.gamemode == GameMode::Commercial
    }
}
