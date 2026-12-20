//! The game: everything that is part of the game state. Doesn't know about drawing or SDL2.

pub mod defs;
pub mod dehacked;
pub mod enemy;
pub mod flow;
pub mod fixed;
pub mod info;
pub mod inter;
pub mod level;
pub mod map;
pub mod maputl;
pub mod mobj;
pub mod pspr;
pub mod random;
pub mod savegame;
pub mod setup;
pub mod sight;
pub mod spec;
pub mod specials;
pub mod tick;
pub mod user;
#[cfg(test)]
mod tests;

pub use defs::*;
pub use fixed::*;
pub use info::*;
pub use level::*;

use crate::wad::Wad;
use std::rc::Rc;

pub const MAXPLAYERS: usize = 4;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const MAXHEALTH: i32 = 100;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const TICRATE: i32 = 35;

pub type MobjId = u32;
pub type ThinkerId = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Skill {
    Baby = 0,
    Easy = 1,
    Medium = 2,
    Hard = 3,
    Nightmare = 4,
}

impl Skill {
    pub fn from_i32(v: i32) -> Skill {
        match v {
            i32::MIN..=0 => Skill::Baby,
            1 => Skill::Easy,
            2 => Skill::Medium,
            3 => Skill::Hard,
            _ => Skill::Nightmare,
        }
    }
}

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_SPECIAL: u8 = 128;
pub const BT_SPECIALMASK: u8 = 3;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

/// The command of a tic. In this variant north/east/facing replace forward/side/turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TicCmd {
    pub north: i8,
    pub east: i8,
    pub facing: u16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerState {
    Live,
    Dead,
    Reborn,
}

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

pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

#[derive(Clone, Copy, Debug, Default)]
pub struct PspDef {
    pub state: Option<usize>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Debug)]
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
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: usize,
    pub pendingweapon: usize,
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
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            mo: None,
            playerstate: PlayerState::Live,
            cmd: TicCmd::default(),
            viewz: 0,
            viewheight: 0,
            deltaviewheight: 0,
            bob: 0,
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; NUMPOWERS],
            cards: [false; 6],
            backpack: false,
            frags: [0; MAXPLAYERS],
            readyweapon: 0,
            pendingweapon: 0,
            weaponowned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: false,
            usedown: false,
            cheats: 0,
            refire: 0,
            killcount: 0,
            itemcount: 0,
            secretcount: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: None,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [PspDef::default(); 2],
            didsecret: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub sprite: usize,
    pub frame: i32,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub kind: usize,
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
    /// removed from the game (P_RemoveMobj); the data stays readable for old references
    pub removed: bool,
    /// linked into the blockmap lists
    pub in_blocks: bool,
    pub thinker: ThinkerId,
}

// ---- moving sectors and lights ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CeilingType {
    LowerToFloor = 0,
    RaiseToHighest = 1,
    LowerAndCrush = 2,
    CrushAndRaise = 3,
    FastCrushAndRaise = 4,
    SilentCrushAndRaise = 5,
}

#[derive(Clone, Debug)]
pub struct Ceiling {
    pub kind: CeilingType,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    /// thinker function removed (in stasis)
    pub stasis: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorType {
    Normal = 0,
    Close30ThenOpen = 1,
    Close = 2,
    Open = 3,
    RaiseIn5Mins = 4,
    BlazeRaise = 5,
    BlazeOpen = 6,
    BlazeClose = 7,
}

#[derive(Clone, Debug)]
pub struct Door {
    pub kind: DoorType,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorType {
    LowerFloor = 0,
    LowerFloorToLowest = 1,
    TurboLower = 2,
    RaiseFloor = 3,
    RaiseFloorToNearest = 4,
    RaiseToTexture = 5,
    LowerAndChange = 6,
    RaiseFloor24 = 7,
    RaiseFloor24AndChange = 8,
    RaiseFloorCrush = 9,
    RaiseFloorTurbo = 10,
    DonutRaise = 11,
    RaiseFloor512 = 12,
}

#[derive(Clone, Debug)]
pub struct FloorMove {
    pub kind: FloorType,
    pub crush: bool,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatStatus {
    Up = 0,
    Down = 1,
    Waiting = 2,
    InStasis = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatType {
    PerpetualRaise = 0,
    DownWaitUpStay = 1,
    RaiseAndChange = 2,
    RaiseToNearestAndChange = 3,
    BlazeDWUS = 4,
}

#[derive(Clone, Debug)]
pub struct Plat {
    pub sector: usize,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: PlatStatus,
    pub oldstatus: PlatStatus,
    pub crush: bool,
    pub tag: i32,
    pub kind: PlatType,
    pub stasis: bool,
}

#[derive(Clone, Debug)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Debug)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Debug)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Debug)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Debug)]
pub enum Thinker {
    Removed,
    Mobj(MobjId),
    Ceiling(Ceiling),
    Door(Door),
    Floor(FloorMove),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

/// A pressed switch that will pop back.
#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    /// sector whose sound origin makes the sound
    pub soundorg: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

/// Where a sound comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundOrigin {
    /// the listener itself (full volume, centered)
    None,
    Mobj(MobjId),
    Sector(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum SoundEvent {
    Start { origin: SoundOrigin, sfx: usize },
    Stop { origin: SoundOrigin },
}

/// Information for the intermission (wbstartstruct_t).
#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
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

#[derive(Clone, Copy, Debug, Default)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub enum InterceptKind {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub kind: InterceptKind,
}

/// Results of P_LineOpening.
#[derive(Clone, Copy, Debug, Default)]
pub struct Opening {
    pub top: Fixed,
    pub bottom: Fixed,
    pub range: Fixed,
    pub lowfloor: Fixed,
}

/// The whole game state, plus the scratch variables of the movement code.
pub struct Game {
    pub wad: Rc<Wad>,
    pub info: Info,
    pub texnames: TextureNames,
    pub rng: random::Rng,
    pub gamemode: GameMode,

    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: Skill,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub playeringame: [bool; MAXPLAYERS],
    pub players: [Player; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub leveltime: i32,
    pub levelstarttic: i32,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: WbStart,
    pub secretexit: bool,
    pub turbodetected: [bool; MAXPLAYERS],

    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub blocklinks: Vec<Option<MobjId>>,
    pub validcount: i32,
    pub playerstarts: [Option<MapThing>; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [Option<MobjId>; 32],
    pub bodyqueslot: usize,
    pub itemrespawnque: Vec<(MapThing, i32)>,

    // specials
    pub activeceilings: [Option<ThinkerId>; 30],
    pub activeplats: [Option<ThinkerId>; 30],
    pub buttonlist: [Button; 16],
    pub switchlist: Vec<i32>,
    pub anims: Vec<Anim>,
    pub linespeciallist: Vec<usize>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub skyflatnum: i32,
    pub levelflags_sky: i32,

    // p_map scratch
    pub tmthing: MobjId,
    pub tmflags: u32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub floatok: bool,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub linetarget: Option<MobjId>,
    pub shootthing: MobjId,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub attackrange: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub bombsource: Option<MobjId>,
    pub bombspot: MobjId,
    pub bombdamage: i32,
    pub usething: MobjId,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: MobjId,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub crushchange: bool,
    pub nofit: bool,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub earlyout: bool,
    pub opening: Opening,
    pub sightzstart: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    /// when set, attacks don't change anything (used for looking ahead, e.g. the target mark)
    pub dry_run: bool,

    // enemy scratch
    pub soundtarget: Option<MobjId>,
    pub vileobj: MobjId,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub corpsehit: Option<MobjId>,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: i32,

    /// sounds made during this tic, for the sound code
    pub sounds: Vec<SoundEvent>,
    /// set when the console player gets a body (start of level, reborn); the command maker resets its facing
    pub new_body: bool,
    /// set by G_DoLoadLevel etc. for the user interface: (re)start status bar and messages
    pub ui_restart: bool,
    pub savedescription: String,
    pub savegameslot: i32,
    pub loadgame_path: Option<String>,
    /// path where save games live
    pub savedir: String,
    pub d_episode: i32,
    pub d_map: i32,
    pub d_skill: Skill,
    /// the automap must close (the console player died)
    pub am_stop: bool,
    pub onground: bool,
    /// the finale must start (F_StartFinale)
    pub finale_pending: bool,
    /// the intermission must start (WI_Start)
    pub wi_pending: bool,
    /// a level was loaded (G_DoLoadLevel): user interface and pictures restart
    pub level_loaded: bool,
    /// a saved game was loaded
    pub game_loaded: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    /// the running special thinker removed itself
    pub cur_removed: bool,
    /// the menu is open (P_Ticker pauses a single player game)
    pub menuactive: bool,
    /// the -fast changes are applied to the tables
    pub fast_applied: bool,
    pub sendpause: bool,
    pub sendsave: bool,
    pub pause_changed: bool,
    pub screenshot_request: bool,
}

impl Game {
    pub fn new(wad: Rc<Wad>, gamemode: GameMode) -> Game {
        let mut info = Info::new();
        if let Some(d) = wad.get("DEHACKED") {
            let text = String::from_utf8_lossy(d).to_string();
            dehacked::apply(&mut info, &text);
        }
        let texnames = TextureNames::load(&wad);
        let mut g = Game {
            wad,
            info,
            texnames,
            rng: random::Rng::default(),
            gamemode,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            gameskill: Skill::Medium,
            gameepisode: 1,
            gamemap: 1,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            paused: false,
            usergame: false,
            viewactive: true,
            playeringame: [true, false, false, false],
            players: Default::default(),
            consoleplayer: 0,
            displayplayer: 0,
            leveltime: 0,
            levelstarttic: 0,
            gametic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: WbStart::default(),
            secretexit: false,
            turbodetected: [false; MAXPLAYERS],
            level: Level::default(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            blocklinks: Vec::new(),
            validcount: 0,
            playerstarts: [None; MAXPLAYERS],
            deathmatchstarts: Vec::new(),
            bodyque: [None; 32],
            bodyqueslot: 0,
            itemrespawnque: Vec::new(),
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: [Button::default(); 16],
            switchlist: Vec::new(),
            anims: Vec::new(),
            linespeciallist: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            skyflatnum: 0,
            levelflags_sky: 0,
            tmthing: 0,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            floatok: false,
            ceilingline: None,
            spechit: Vec::new(),
            linetarget: None,
            shootthing: 0,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            bombsource: None,
            bombspot: 0,
            bombdamage: 0,
            usething: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: 0,
            tmxmove: 0,
            tmymove: 0,
            crushchange: false,
            nofit: false,
            intercepts: Vec::new(),
            trace: DivLine::default(),
            earlyout: false,
            opening: Opening::default(),
            sightzstart: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            dry_run: false,
            soundtarget: None,
            vileobj: 0,
            viletryx: 0,
            viletryy: 0,
            corpsehit: None,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: 0,
            sounds: Vec::new(),
            new_body: false,
            ui_restart: false,
            savedescription: String::new(),
            savegameslot: 0,
            loadgame_path: None,
            savedir: ".".into(),
            d_episode: 1,
            d_map: 1,
            d_skill: Skill::Medium,
            am_stop: false,
            onground: false,
            finale_pending: false,
            wi_pending: false,
            level_loaded: false,
            game_loaded: false,
            demoplayback: false,
            demorecording: false,
            cur_removed: false,
            menuactive: false,
            fast_applied: false,
            sendpause: false,
            sendsave: false,
            pause_changed: false,
            screenshot_request: false,
        };
        g.skyflatnum = g.texnames.flat_num("F_SKY1").max(0);
        g.texturetranslation = (0..g.texnames.textures.len() as i32 + 1).collect();
        g.flattranslation = (0..g.texnames.flats.len() as i32 + 1).collect();
        g.init_picanims();
        g.init_switchlist();
        g
    }

    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: usize) {
        if sfx != 0 && !self.dry_run {
            self.sounds.push(SoundEvent::Start { origin, sfx });
        }
    }
    pub fn mobj_sound(&mut self, mo: MobjId, sfx: usize) {
        self.start_sound(SoundOrigin::Mobj(mo), sfx);
    }
    pub fn sector_sound(&mut self, sec: usize, sfx: usize) {
        self.start_sound(SoundOrigin::Sector(sec), sfx);
    }
    pub fn is_commercial(&self) -> bool {
        self.gamemode == GameMode::Commercial
    }
}
