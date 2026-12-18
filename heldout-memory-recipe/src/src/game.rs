#![allow(dead_code)]
use crate::defs::*;
use crate::info::*;
use crate::wad::Wad;
use crate::tables::RNDTABLE;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: usize,
    pub ceilingpic: usize,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    pub specialdata: Option<usize>,
    pub lines: Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: usize,
    pub bottomtexture: usize,
    pub midtexture: usize,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SlopeType { #[default] Horizontal, Vertical, Positive, Negative }

#[derive(Clone, Copy, Debug, Default)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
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
    pub specialdata: Option<usize>,
}

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[derive(Clone, Copy, Debug, Default)]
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

#[derive(Clone, Copy, Debug, Default)]
pub struct Subsector { pub sector: usize, pub numlines: usize, pub firstline: usize }

#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub blockmap: Vec<u16>,     // whole lump (header included)
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<MobjId>>,
    pub reject: Vec<u8>,
    pub mapthings: Vec<MapThing>,
}

// ---------------- thinkers ----------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CeilingType { LowerToFloor, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise }
#[derive(Clone, Copy, Debug)]
pub struct Ceiling {
    pub type_: CeilingType, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed,
    pub crush: bool, pub direction: i32, pub tag: i32, pub olddirection: i32, pub active: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorType { Normal, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose }
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub type_: DoorType, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32,
    pub topwait: i32, pub topcountdown: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorType { LowerFloor, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture,
    LowerAndChange, RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512 }
#[derive(Clone, Copy, Debug)]
pub struct FloorMove {
    pub type_: FloorType, pub crush: bool, pub sector: usize, pub direction: i32, pub newspecial: i32,
    pub texture: usize, pub floordestheight: Fixed, pub speed: Fixed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatType { PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatStatus { Up, Down, Waiting, InStasis }
#[derive(Clone, Copy, Debug)]
pub struct Plat {
    pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32,
    pub status: PlatStatus, pub oldstatus: PlatStatus, pub crush: bool, pub tag: i32, pub type_: PlatType, pub active: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Copy, Debug)]
pub struct FireFlicker { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Copy, Debug, Default)]
pub struct Intercept { pub frac: Fixed, pub isaline: bool, pub line: usize, pub thing: MobjId }

#[derive(Clone, Copy, Debug, Default)]
pub struct DivLine { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Copy, Debug)]
pub struct Button { pub line: usize, pub where_: i32, pub btexture: usize, pub btimer: i32, pub soundorg: Option<(Fixed, Fixed)> }

#[derive(Clone, Copy, Debug)]
pub struct Anim { pub istexture: bool, pub picnum: usize, pub basepic: usize, pub numpics: usize, pub speed: i32 }

pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;
pub const MAXPLATS: usize = 30;
pub const MAXCEILINGS: usize = 30;

pub struct Game {
    pub wad: Wad,
    pub gamemode: GameMode,
    pub iwad_name: String,
    // tables (modifiable by dehacked)
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub sprnames: Vec<String>,
    pub weaponinfo: [WeaponInfo; NUMWEAPONS],
    pub maxammo: [i32; NUMAMMO],
    pub clipammo: [i32; NUMAMMO],
    pub deh: crate::dehacked::DehMisc,
    pub strings: std::collections::HashMap<String, String>,
    pub pars: [[i32; 10]; 4],
    pub cpars: [i32; 32],

    // level
    pub lv: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub activeplats: [Option<usize>; MAXPLATS],
    pub activeceilings: [Option<usize>; MAXCEILINGS],
    pub buttonlist: [Option<Button>; MAXBUTTONS],
    pub anims: Vec<Anim>,
    pub linespeciallist: Vec<usize>,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub switchlist: Vec<usize>,
    pub numswitches: usize,
    pub bodyque: [Option<MobjId>; 32],
    pub bodyqueslot: usize,
    pub deathmatchstarts: Vec<MapThing>,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // players & game state
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub prndindex: usize,
    pub rndindex: usize,
    pub leveltime: i32,
    pub gametic: i32,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub deathmatch: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub netgame: bool,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub validcount: i32,
    pub gamestate: GameState,
    pub oldgamestate: Option<GameState>,
    pub gameaction: GameAction,
    pub usergame: bool,
    pub paused: bool,
    pub menuactive: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub nodrawers: bool,
    pub noblit: bool,
    pub statcopy: bool,

    // demo
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub netdemo: bool,
    pub defdemoname: String,
    pub precache: bool,
    pub starttime: std::time::Instant,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    pub record_maxsize: usize,

    // play sim scratch (p_map / p_maputl)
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
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: MobjId,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub linetarget: Option<MobjId>,
    pub shootthing: MobjId,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub attackrange: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub usething: MobjId,
    pub bombsource_opt: Option<MobjId>,
    pub bombspot: MobjId,
    pub bombdamage: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub earlyout: bool,
    pub ptflags: i32,
    pub sightzstart: Fixed,
    pub st_topslope: Fixed,
    pub st_bottomslope: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub sightcounts: [i32; 2],
    pub soundtarget: Option<MobjId>,
    pub corpsehit: Option<MobjId>,
    pub vileobj: MobjId,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub bulletslope: Fixed,
    pub onground: bool,
    pub telefrag_spot: bool,

    // subsystems
    pub r: crate::render::RenderState,
    pub rd: crate::rdata::RenderData,
    pub st: crate::stbar::StatusBar,
    pub hu: crate::hud::Hud,
    pub wi: crate::intermission::Intermission,
    pub fi: crate::finale::Finale,
    pub m: crate::menu::Menu,
    pub am: crate::automap::Automap,
    pub snd: crate::sound::SoundState,
    pub video: crate::video::Video,
    pub input: crate::input::InputState,
}

impl Game {
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn m_clear_random(&mut self) {
        self.prndindex = 0;
        self.rndindex = 0;
    }
    pub fn s(&self, key: &str) -> String {
        self.strings.get(key).cloned().unwrap_or_else(|| crate::strings::default_string(key).to_string())
    }
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj { &self.mobjs[id] }
    #[inline]
    pub fn mom(&mut self, id: MobjId) -> &mut Mobj { &mut self.mobjs[id] }
    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }
    pub fn remove_thinker(&mut self, i: usize) {
        self.thinkers[i] = Thinker::Removed;
    }
    pub fn commercial(&self) -> bool { self.gamemode == GameMode::Commercial }

    pub fn new(wad: Wad, iwad_name: String) -> Game {
        let gamemode = if wad.check_num("MAP01").is_some() {
            GameMode::Commercial
        } else if wad.check_num("E4M1").is_some() {
            GameMode::Retail
        } else if wad.check_num("E3M1").is_some() {
            GameMode::Registered
        } else {
            GameMode::Shareware
        };
        let weaponinfo = [
            WeaponInfo { ammo: AM_NOAMMO, upstate: S_PUNCHUP, downstate: S_PUNCHDOWN, readystate: S_PUNCH, atkstate: S_PUNCH1, flashstate: S_NULL },
            WeaponInfo { ammo: AM_CLIP, upstate: S_PISTOLUP, downstate: S_PISTOLDOWN, readystate: S_PISTOL, atkstate: S_PISTOL1, flashstate: S_PISTOLFLASH },
            WeaponInfo { ammo: AM_SHELL, upstate: S_SGUNUP, downstate: S_SGUNDOWN, readystate: S_SGUN, atkstate: S_SGUN1, flashstate: S_SGUNFLASH1 },
            WeaponInfo { ammo: AM_CLIP, upstate: S_CHAINUP, downstate: S_CHAINDOWN, readystate: S_CHAIN, atkstate: S_CHAIN1, flashstate: S_CHAINFLASH1 },
            WeaponInfo { ammo: AM_MISL, upstate: S_MISSILEUP, downstate: S_MISSILEDOWN, readystate: S_MISSILE, atkstate: S_MISSILE1, flashstate: S_MISSILEFLASH1 },
            WeaponInfo { ammo: AM_CELL, upstate: S_PLASMAUP, downstate: S_PLASMADOWN, readystate: S_PLASMA, atkstate: S_PLASMA1, flashstate: S_PLASMAFLASH1 },
            WeaponInfo { ammo: AM_CELL, upstate: S_BFGUP, downstate: S_BFGDOWN, readystate: S_BFG, atkstate: S_BFG1, flashstate: S_BFGFLASH1 },
            WeaponInfo { ammo: AM_NOAMMO, upstate: S_SAWUP, downstate: S_SAWDOWN, readystate: S_SAW, atkstate: S_SAW1, flashstate: S_NULL },
            WeaponInfo { ammo: AM_SHELL, upstate: S_DSGUNUP, downstate: S_DSGUNDOWN, readystate: S_DSGUN, atkstate: S_DSGUN1, flashstate: S_DSGUNFLASH1 },
        ];
        let empty_mt = MapThing::default();
        Game {
            wad,
            gamemode,
            iwad_name,
            states: STATES_INIT.to_vec(),
            mobjinfo: MOBJINFO_INIT.to_vec(),
            sprnames: SPRNAMES.iter().map(|s| s.to_string()).collect(),
            weaponinfo,
            maxammo: [200, 50, 300, 50],
            clipammo: [10, 4, 20, 1],
            deh: crate::dehacked::DehMisc::default(),
            strings: Default::default(),
            pars: [
                [0; 10],
                [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
                [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
                [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
            ],
            cpars: [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
                240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30],
            lv: Level::default(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            activeplats: [None; MAXPLATS],
            activeceilings: [None; MAXCEILINGS],
            buttonlist: [None; MAXBUTTONS],
            anims: Vec::new(),
            linespeciallist: Vec::new(),
            levelTimer: false,
            levelTimeCount: 0,
            switchlist: Vec::new(),
            numswitches: 0,
            bodyque: [None; 32],
            bodyqueslot: 0,
            deathmatchstarts: Vec::new(),
            playerstarts: [empty_mt; MAXPLAYERS],
            itemrespawnque: [empty_mt; 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            players: Default::default(),
            playeringame: [false; MAXPLAYERS],
            consoleplayer: 0,
            displayplayer: 0,
            prndindex: 0,
            rndindex: 0,
            leveltime: 0,
            gametic: 0,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            deathmatch: 0,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            netgame: false,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            validcount: 1,
            gamestate: GameState::DemoScreen,
            oldgamestate: None,
            gameaction: GameAction::Nothing,
            usergame: false,
            paused: false,
            menuactive: false,
            viewactive: true,
            automapactive: false,
            secretexit: false,
            wminfo: WbStart::default(),
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            nodrawers: false,
            noblit: false,
            statcopy: false,
            demoplayback: false,
            demorecording: false,
            singledemo: false,
            timingdemo: false,
            demobuffer: Vec::new(),
            demo_p: 0,
            demoname: String::new(),
            netdemo: false,
            defdemoname: String::new(),
            precache: true,
            starttime: std::time::Instant::now(),
            demosequence: -1,
            pagetic: 0,
            pagename: String::new(),
            advancedemo: false,
            record_maxsize: 0x20000,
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
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: 0,
            tmxmove: 0,
            tmymove: 0,
            linetarget: None,
            shootthing: 0,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            usething: 0,
            bombsource_opt: None,
            bombspot: 0,
            bombdamage: 0,
            crushchange: false,
            nofit: false,
            intercepts: Vec::with_capacity(256),
            trace: DivLine::default(),
            earlyout: false,
            ptflags: 0,
            sightzstart: 0,
            st_topslope: 0,
            st_bottomslope: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            sightcounts: [0; 2],
            soundtarget: None,
            corpsehit: None,
            vileobj: 0,
            viletryx: 0,
            viletryy: 0,
            bulletslope: 0,
            onground: false,
            telefrag_spot: false,
            r: Default::default(),
            rd: Default::default(),
            st: Default::default(),
            hu: Default::default(),
            wi: Default::default(),
            fi: Default::default(),
            m: Default::default(),
            am: Default::default(),
            snd: Default::default(),
            video: Default::default(),
            input: Default::default(),
        }
    }
}
