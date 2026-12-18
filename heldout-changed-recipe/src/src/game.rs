// The game state: map, objects, players, movers.
#![allow(dead_code)]
use crate::fixed::*;
use crate::info::Info;
use crate::wad::Wad;

pub type MobjId = usize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode { Shareware, Registered, Retail, Commercial }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission { Doom, Doom2, Tnt, Plutonia, Chex, Hacx }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Version { V12 = 1, V15, V1666, V17, V18, V19, Hacx, Ultimate, Final, Final2, Chex }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }

#[derive(Clone, Copy, Default, Debug, PartialEq)]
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
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

// mobj flags
pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 0x400;
pub const MF_PICKUP: i32 = 0x800;
pub const MF_NOCLIP: i32 = 0x1000;
pub const MF_SLIDE: i32 = 0x2000;
pub const MF_FLOAT: i32 = 0x4000;
pub const MF_TELEPORT: i32 = 0x8000;
pub const MF_MISSILE: i32 = 0x10000;
pub const MF_DROPPED: i32 = 0x20000;
pub const MF_SHADOW: i32 = 0x40000;
pub const MF_NOBLOOD: i32 = 0x80000;
pub const MF_CORPSE: i32 = 0x100000;
pub const MF_INFLOAT: i32 = 0x200000;
pub const MF_COUNTKILL: i32 = 0x400000;
pub const MF_COUNTITEM: i32 = 0x800000;
pub const MF_SKULLFLY: i32 = 0x1000000;
pub const MF_NOTDMATCH: i32 = 0x2000000;
pub const MF_TRANSLATION: i32 = 0xc000000;
pub const MF_TRANSSHIFT: i32 = 26;

pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;

pub const MAXPLAYERS: usize = 4;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MAXHEALTH: i32 = 100;

// powers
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
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: i32 = 5;
pub const CLIPAMMO: [i32; 4] = [8, 4, 20, 1];
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];

// cheats
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerState { Live = 0, Dead = 1, Reborn = 2 }

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    pub state: i32, // 0 = none
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone)]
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

impl Player {
    pub fn new() -> Player {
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
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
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

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub angle: Angle,
    pub sprite: i32,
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
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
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
    pub thinker: usize,
    /// block number the object is linked in (for unlinking), or None
    pub blocknum: Option<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

#[derive(Clone, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    pub specialdata: Option<usize>, // mover id
    pub linecount: usize,
    pub lines_start: usize,
    // renderer cache
    pub bbox: [Fixed; 4],
}

#[derive(Clone, Copy, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SlopeType { #[default] Horizontal, Vertical, Positive, Negative }

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

#[derive(Clone, Copy, Default)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub v1i: usize,
    pub v2i: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct Subsector { pub sector: usize, pub numlines: usize, pub firstline: usize }

#[derive(Clone, Copy, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: u16 = 0x8000;

// Movers (chapter 08)
#[derive(Clone, Debug)]
pub struct Ceiling { pub type_: i32, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32, pub listed: bool }
#[derive(Clone, Debug)]
pub struct Door { pub type_: i32, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone, Debug)]
pub struct Floor { pub type_: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i32, pub floordestheight: Fixed, pub speed: Fixed }
#[derive(Clone, Debug)]
pub struct Plat { pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub type_: i32 }
#[derive(Clone, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Debug)]
pub struct FireFlicker { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Debug)]
pub enum MoverKind {
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Debug)]
pub struct Mover {
    pub kind: MoverKind,
    pub removed: bool,
    pub thinker: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thinker { Mobj(MobjId), Mover(usize), Removed }

#[derive(Clone, Copy, Default)]
pub struct Button { pub line: usize, pub where_: i32, pub btexture: i32, pub btimer: i32, pub soundorg: Option<usize>, pub used: bool }

#[derive(Clone, Copy)]
pub struct Intercept { pub frac: Fixed, pub isaline: bool, pub line: usize, pub thing: MobjId }

#[derive(Clone, Copy, Default)]
pub struct WbPlayer { pub in_: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }
#[derive(Clone, Copy, Default)]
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

pub struct AnimDef { pub istexture: bool, pub picnum: i32, pub basepic: i32, pub numpics: i32, pub speed: i32 }

/// Things the game wants the sound system to do (output only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundOrigin { None, Mobj(MobjId), Sector(usize), Button(usize) }

#[derive(Clone, Debug)]
pub enum SoundEvent {
    Start(SoundOrigin, i32),
    StopOrigin(MobjId),
    StopAll,
    Music(i32, bool),
    PauseMusic,
    ResumeMusic,
}

pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>, // numsectors real sectors + 1 made-up sector at the end
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<MobjId>>,
    pub reject: Vec<u8>,
    pub rejectlen: usize,
    pub reject_pad: [u8; 16],
}

impl Level {
    pub fn empty() -> Level {
        Level {
            vertexes: vec![],
            sectors: vec![],
            numsectors: 0,
            sides: vec![],
            lines: vec![],
            segs: vec![],
            subsectors: vec![],
            nodes: vec![],
            linebuffer: vec![],
            blockmap: vec![],
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: vec![],
            reject: vec![],
            rejectlen: 0,
            reject_pad: [0; 16],
        }
    }
}

pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;
pub const MAXSPECIALCROSS: usize = 8;
pub const MAXINTERCEPTS: usize = 128;

pub struct Game {
    pub wad: Wad,
    pub info: Info,
    pub rng: Rng,
    pub gamemode: GameMode,
    pub mission: Mission,
    pub version: Version,
    pub iwad_file: String,
    pub modifiedgame: bool,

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
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub players: [Player; 4],
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub netdemo: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub nodraw: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: WbStart,
    pub secretexit: bool,
    pub wipegamestate: Option<GameState>,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub prev_skill: i32,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub timelimit: i32,
    pub turbodetected: [bool; 4],
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_slot: i32,
    pub savedir: String,

    pub lvl: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Mover>,
    pub removed_thinkers: usize,

    // results that outlive a rule (chapter 05 §0.2)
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
    pub validcount: i32,
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub bulletslope: Fixed,
    pub onground: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub intercepts: Vec<Intercept>,
    pub trace: (Fixed, Fixed, Fixed, Fixed), // x y dx dy
    pub earlyout: bool,
    pub usething: Option<MobjId>,
    pub bombsource: Option<MobjId>,
    pub bombspot: MobjId,
    pub bombdamage: i32,
    pub sightzstart: Fixed,
    pub st_topslope: Fixed,
    pub st_bottomslope: Fixed,
    pub strace: (Fixed, Fixed, Fixed, Fixed),
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub soundtarget: Option<MobjId>,
    pub corpsehit: Option<MobjId>,
    pub vileobj: Option<MobjId>,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: Option<MobjId>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub dmatch_starts: Vec<MapThing>,
    pub playerstarts: [MapThing; 4],
    pub playerstart_set: [bool; 4],
    pub bodyque: Vec<MobjId>,
    pub bodyqueslot: usize,
    pub itemrespawnque: Vec<(MapThing, i32)>,
    pub activeceilings: [Option<usize>; MAXCEILINGS],
    pub activeplats: [Option<usize>; MAXPLATS],
    pub buttonlist: [Button; MAXBUTTONS],
    pub linespeciallist: Vec<usize>,
    pub anims: Vec<AnimDef>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub numswitches: usize,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,
    pub nextmap_unchanged: i32,

    // texture info needed by game logic
    pub texture_names: Vec<[u8; 8]>,
    pub texture_heights: Vec<Fixed>,
    pub firstflat: usize,
    pub numflats: usize,

    pub snd: crate::sound::SoundState,
    pub demo: crate::demo::DemoState,
    pub messages_for_console: Vec<String>,
    pub level_exit_requested: bool,
    pub statusbar_reset: bool,
    pub st: crate::hud::StState,
    pub consoleplayer_at_start: usize,
    pub hu: crate::hud::HuState,
    pub am: crate::automap::AmState,
    pub am_request_st_refresh: bool,
    /// the automap was closed with its key since the last picture (chapter 10 §0.5)
    pub am_closed_by_key: bool,
    pub wi: crate::wi::WiState,
    pub fin: crate::finale::FinState,
    pub force_wipe: bool,
    pub title: TitleState,
    pub local_cmd: TicCmd,
    pub quit: Option<i32>,
    pub textures: Vec<crate::textures::TextureDef>,
    pub pending_load_slot: i32,
    pub pending_save_slot: i32,
    pub nodrawmode: bool,
    pub ultimate_title: bool,
    pub sky_texture_name: String,
    pub sendpause: bool,
    pub sendsave: bool,
    pub dmatch_fallback_fail: bool,
    pub input_reset: bool,
    pub netdemo_option: bool,
    pub debug_tics: bool,
    pub debug_every: u64,
    pub screenshot_requested: bool,
}

#[derive(Clone, Default)]
pub struct TitleState { pub demosequence: i32, pub pagetic: i32, pub pagename: String, pub advancedemo: bool }


pub fn fatal_mobj() -> ! { crate::fatal("bad object reference") }

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj { &self.mobjs[id] }
    #[inline]
    pub fn mom(&mut self, id: MobjId) -> &mut Mobj { &mut self.mobjs[id] }
    #[inline]
    pub fn mobj_sector(&self, id: MobjId) -> usize { self.lvl.subsectors[self.mobjs[id].subsector].sector }
    pub fn sound_mobj(&mut self, id: Option<MobjId>, sfx: i32) {
        match id {
            Some(i) => self.start_sound(SoundOrigin::Mobj(i), sfx),
            None => self.start_sound(SoundOrigin::None, sfx),
        }
    }
    pub fn sound_sector(&mut self, sec: usize, sfx: i32) {
        self.start_sound(SoundOrigin::Sector(sec), sfx)
    }
    pub fn text(&self, key: &str) -> String { self.info.text(key).to_string() }
    pub fn is_commercial(&self) -> bool { self.gamemode == GameMode::Commercial }
}
