//! The game simulation (chapters 04–08 and the variant). Doesn't depend on drawing, sound output or SDL.
#![allow(clippy::too_many_arguments)]

pub mod maputl; // ch05 (A): sides, openings, blocks, traces, thing linking
pub mod map; // ch05 (A): position check, moves, sliding, aiming, shots, using, blasts, crushing
pub mod sight; // ch05 §13 (A)
pub mod spec; // ch08 (A): line/sector specials, movers, switches, teleports, animations
pub mod mobj; // ch04 (B): creating/removing objects, states, object turn, missiles, map things, players' bodies
pub mod user; // ch04 §9 (B): the player's turn
pub mod enemy; // ch06 (B): monsters and their actions
pub mod pspr; // ch07 (B): weapon pictures and weapon actions
pub mod inter; // ch07 (B): items, damage, death
pub mod possess; // VARIANT (B): possession
pub mod actions; // (B): dispatch of state actions to rules (ch06 §12, ch07 §10)
pub mod movers; // mover data (shared)
pub mod tick; // the level tic (integrator)

use crate::fixed::*;
use crate::info::Info;
use crate::level::{Level, MapThing};
pub use movers::*;

/// Index of an object in `World::mobjs`. Removed objects keep their slot (and values) until the level ends.
pub type MobjId = usize;

pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const MAXPLAYERS: usize = 4;
pub const MAXHEALTH: i32 = 100;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAPBLOCKUNITS: i32 = 128;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const TICRATE: i32 = 35;

/// Edition (ch16)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

/// Game (ch16): selects names, texts, music
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMission {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
}

/// Emulated version (ch16 §16.1), in order of age.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
/// VARIANT §2: the possess button
pub const BT_POSSESS: u8 = 64;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlayerState {
    #[default]
    Live = 0,
    Dead = 1,
    Reborn = 2,
}

// weapons
pub const WP_FIST: usize = 0;
pub const WP_PISTOL: usize = 1;
pub const WP_SHOTGUN: usize = 2;
pub const WP_CHAINGUN: usize = 3;
pub const WP_MISSILE: usize = 4;
pub const WP_PLASMA: usize = 5;
pub const WP_BFG: usize = 6;
pub const WP_CHAINSAW: usize = 7;
pub const WP_SUPERSHOTGUN: usize = 8;
pub const NUMWEAPONS: usize = 9;
pub const WP_NOCHANGE: usize = 10;
// ammo
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const NUMAMMO: usize = 4;
pub const AM_NOAMMO: usize = 5;
// powers
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const NUMPOWERS: usize = 6;
pub const INVULNTICS: i32 = 30 * TICRATE;
pub const INVISTICS: i32 = 60 * TICRATE;
pub const INFRATICS: i32 = 120 * TICRATE;
pub const IRONTICS: i32 = 60 * TICRATE;
// keys: blue, yellow, red card; blue, yellow, red skull
pub const NUMCARDS: usize = 6;
// cheats
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

/// A weapon picture (ch07 §1). state None = empty (-1 in the state check).
#[derive(Clone, Copy, Debug, Default)]
pub struct PspDef {
    pub state: Option<usize>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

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
    pub cards: [bool; NUMCARDS],
    pub backpack: bool,
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: usize,
    pub pendingweapon: usize,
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
    // ---- VARIANT (possession) ----
    /// possession time, 0 if nothing is possessed
    pub possess_time: i32,
    /// possess button held
    pub possessdown: bool,
    /// the host, if any
    pub host: Option<MobjId>,
}

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    // links in the sector's object list and the block's object list
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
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
    /// removed from the level (ch04 §1.3: values stay readable)
    pub removed: bool,
    /// VARIANT: number of the possessing player, if this is a host
    pub possessor: Option<usize>,
}

/// One entry of the turn order (objects and movers, in order of creation).
#[derive(Clone, Debug)]
pub enum Thinker {
    Mobj(MobjId),
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
    /// a removed mover or object
    Removed,
}

/// Where a sound comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    /// a fixed point (e.g. the switch-return sound at about 0,0, decision 29)
    Point(Fixed, Fixed),
}

/// Sound requests made by the game, in order, for the sound system (ch11).
/// Positions are snapshots at the moment of the request.
#[derive(Clone, Debug)]
pub enum SoundEvent {
    /// `listener`: x, y, angle of the listener's object at that moment (None if it has none)
    Start { origin: SoundOrigin, sfx: usize, x: Fixed, y: Fixed, listener: Option<(Fixed, Fixed, Angle)>, listener_id: Option<MobjId> },
    /// a sound of this origin stops (object removed, or S_StopSound)
    Stop { origin: SoundOrigin },
}

/// Game-wide settings that rules read.
#[derive(Clone, Debug)]
pub struct GameOptions {
    pub mode: GameMode,
    pub mission: GameMission,
    pub version: GameVersion,
    /// skill 0..4 (may be -1 with `-skill 0`, ch01 §1.2)
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub nomonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub respawnmonsters: bool,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    /// time limit in minutes (deathmatch), 0 none
    pub timelimit: i32,
}

/// Everything of a running level, plus the values that outlive rules (ch05 §0.2).
pub struct World {
    pub info: Info,
    pub opts: GameOptions,
    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub rng: Rng,
    pub leveltime: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    /// level exit requested: Some(false) normal, Some(true) secret (ch01 §6.1)
    pub exit_request: Option<bool>,
    pub validcount: i32,

    // ---- results that outlive a rule (ch05 §0.2) ----
    pub tmthing: Option<MobjId>,
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    /// touched special lines (spechit) and their count (numspechit, can be -1)
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub openbottom: Fixed,
    pub opentop: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    pub onground: bool,
    /// slope found by a player's gun with its last aim (ch07; overwritten by the overflow of ch05 §14.2)
    pub bulletslope: Fixed,

    // ---- lists ----
    /// player starts (by player number), remembered across levels (ch04 §7.2)
    pub playerstarts: [Option<MapThing>; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    /// items to come back: (map entry, level clock)
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,
    /// queue of dead bodies (ch04 §7.2)
    pub bodyque: Vec<MobjId>,
    pub bodyqueslot: usize,
    /// Icon of Sin target spots (ch06 §8)
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,

    /// sound requests for the sound system
    pub sound_events: Vec<SoundEvent>,
    /// sky flat number
    pub skyflatnum: i32,
    /// Any data the spec modules need (switch lists, animations, active ceilings/plats, button list...)
    pub specs: spec::SpecState,
    /// turbo warning marks etc. are kept by the game loop
    pub sky_texture: i32,

    // ---- added by B ----
    /// game clock (ch00 §4): tics since the program started, never reset. The game loop keeps it (read by the homing missile, ch06 §6.4)
    pub gametic: i32,
    /// the Icon of Sin's easy-skill switch (ch06 §8): starts at false when the program starts, never reset
    pub brain_easy: bool,
    /// set when the local player's body is created (ch04 §7.1 step 9): the status bar and messages start anew; the UI clears it
    pub hud_start_request: bool,
    /// set when the local player dies (ch07 §7 step 3): the automap closes; the UI clears it
    pub automap_close_request: bool,
}

impl World {
    pub fn new(info: Info, opts: GameOptions) -> World {
        World {
            info,
            opts,
            level: Level::default(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            players: Default::default(),
            playeringame: [false; MAXPLAYERS],
            rng: Rng::default(),
            leveltime: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            exit_request: None,
            validcount: 1,
            tmthing: None,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            openbottom: 0,
            opentop: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: None,
            onground: false,
            bulletslope: 0,
            playerstarts: [None; MAXPLAYERS],
            deathmatchstarts: Vec::new(),
            itemrespawnque: Default::default(),
            bodyque: Vec::new(),
            bodyqueslot: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            sound_events: Vec::new(),
            skyflatnum: 0,
            specs: Default::default(),
            sky_texture: 0,
            gametic: 0,
            brain_easy: false,
            hud_start_request: false,
            automap_close_request: false,
        }
    }

    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id]
    }
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    /// Spread n (ch00 §3): two draws, (first - second) << n
    #[inline]
    pub fn p_spread(&mut self, n: u32) -> i32 {
        self.rng.p_subrandom().wrapping_shl(n)
    }

    /// Add a thinker; returns its index.
    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }
    /// Remove a mover (its slot becomes Removed). Objects use mobj::remove_mobj.
    pub fn remove_thinker(&mut self, idx: usize) {
        self.thinkers[idx] = Thinker::Removed;
    }

    /// Ids of existing objects in order of creation.
    pub fn mobj_ids(&self) -> Vec<MobjId> {
        self.thinkers
            .iter()
            .filter_map(|t| if let Thinker::Mobj(id) = t { if !self.mobjs[*id].removed { Some(*id) } else { None } } else { None })
            .collect()
    }

    /// The object whose place counts for the local listener (ch11; VARIANT §8: the host).
    pub fn listener(&self) -> Option<MobjId> {
        let p = &self.players[self.opts.consoleplayer];
        p.host.or(p.mo)
    }

    // ---------------- sounds ----------------
    fn push_start(&mut self, origin: SoundOrigin, sfx: usize, x: Fixed, y: Fixed) {
        let lid = self.listener();
        let listener = lid.map(|l| (self.mobjs[l].x, self.mobjs[l].y, self.mobjs[l].angle));
        self.sound_events.push(SoundEvent::Start { origin, sfx, x, y, listener, listener_id: lid });
    }
    /// Start a sound from an object, or without origin (full volume, centered).
    pub fn start_sound(&mut self, origin: Option<MobjId>, sfx: usize) {
        if sfx == 0 {
            return;
        }
        match origin {
            None => self.push_start(SoundOrigin::None, sfx, 0, 0),
            Some(id) => {
                let (x, y) = (self.mobjs[id].x, self.mobjs[id].y);
                self.push_start(SoundOrigin::Mobj(id), sfx, x, y)
            }
        }
    }
    /// Start a sound from the center of a sector.
    pub fn start_sound_sector(&mut self, sector: usize, sfx: usize) {
        if sfx == 0 {
            return;
        }
        let (x, y) = self.level.sectors[sector].soundorg;
        self.push_start(SoundOrigin::Sector(sector), sfx, x, y);
    }
    /// Start a sound from a fixed point.
    pub fn start_sound_point(&mut self, x: Fixed, y: Fixed, sfx: usize) {
        if sfx == 0 {
            return;
        }
        self.push_start(SoundOrigin::Point(x, y), sfx, x, y);
    }
    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        self.sound_events.push(SoundEvent::Stop { origin });
    }

    /// Message for a player (only the local player's is shown).
    pub fn set_message(&mut self, player: usize, text: &str) {
        self.players[player].message = Some(text.to_string());
    }
    pub fn text(&self, key: &str) -> String {
        self.info.text(key).to_string()
    }
    pub fn commercial(&self) -> bool {
        self.opts.mode == GameMode::Commercial
    }
}
