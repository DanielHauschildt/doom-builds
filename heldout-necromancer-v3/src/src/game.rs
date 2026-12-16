//! All global game state in one struct (spec 01, 03, 04, 05).
use crate::math::*;
use crate::tables::*;
use crate::wad::*;

/// Null index for mobjs, lines, sides, sectors and special thinkers.
pub const NIL: usize = usize::MAX;

pub const MF_THRALL: i32 = 0x1000_0000;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 2048 * FRACUNIT;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;

pub const SHAREWARE: i32 = 0;
pub const REGISTERED: i32 = 1;
pub const COMMERCIAL: i32 = 2;
pub const RETAIL: i32 = 3;

pub const EXE_DOOM_1_2: i32 = 0;
pub const EXE_DOOM_1_5: i32 = 1;
pub const EXE_DOOM_1_666: i32 = 2;
pub const EXE_DOOM_1_7: i32 = 3;
pub const EXE_DOOM_1_8: i32 = 4;
pub const EXE_DOOM_1_9: i32 = 5;
pub const EXE_HACX: i32 = 6;
pub const EXE_ULTIMATE: i32 = 7;
pub const EXE_FINAL: i32 = 8;
pub const EXE_FINAL2: i32 = 9;
pub const EXE_CHEX: i32 = 10;

pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GA { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone }

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;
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
pub const AM_NOAMMO: usize = 5;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];

pub const BT_ATTACK: i32 = 1;
pub const BT_USE: i32 = 2;
pub const BT_CHANGE: i32 = 4;
pub const BT_SPECIAL: i32 = 128;

#[derive(Clone, Copy, Default, Debug)]
pub struct TicCmd { pub forward: i8, pub side: i8, pub angleturn: i16, pub consistancy: i16, pub chatchar: u8, pub buttons: u8 }

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub ty: i16, pub options: i16 }

#[derive(Clone, Copy, Debug)]
pub struct Mobj {
    pub removed: bool,
    pub x: i32, pub y: i32, pub z: i32,
    pub snext: usize, pub sprev: usize,
    pub angle: u32,
    pub sprite: i32, pub frame: i32,
    pub bnext: usize, pub bprev: usize,
    pub subsector: usize,
    pub floorz: i32, pub ceilingz: i32,
    pub radius: i32, pub height: i32,
    pub momx: i32, pub momy: i32, pub momz: i32,
    pub ty: i32,
    pub tics: i32, pub state: i32,
    pub flags: i32, pub health: i32,
    pub movedir: i32, pub movecount: i32,
    pub target: usize,
    pub reactiontime: i32, pub threshold: i32,
    pub player: usize,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: usize,
}
impl Mobj {
    pub fn zero() -> Mobj {
        Mobj {
            removed: false, x: 0, y: 0, z: 0, snext: NIL, sprev: NIL, angle: 0, sprite: 0, frame: 0, bnext: NIL, bprev: NIL,
            subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0, ty: 0, tics: 0, state: 0,
            flags: 0, health: 0, movedir: 0, movecount: 0, target: NIL, reactiontime: 0, threshold: 0, player: NIL, lastlook: 0,
            spawnpoint: MapThing::default(), tracer: NIL,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PSprite { pub state: i32, pub tics: i32, pub sx: i32, pub sy: i32 } // state 0 = none

#[derive(Clone, Debug)]
pub struct Player {
    pub mo: usize, pub playerstate: i32, pub cmd: TicCmd,
    pub viewz: i32, pub viewheight: i32, pub deltaviewheight: i32, pub bob: i32,
    pub health: i32, pub armorpoints: i32, pub armortype: i32,
    pub powers: [i32; 6], pub cards: [bool; 6], pub backpack: bool, pub frags: [i32; 4],
    pub readyweapon: i32, pub pendingweapon: i32, pub weaponowned: [bool; 9], pub ammo: [i32; 4], pub maxammo: [i32; 4],
    pub attackdown: bool, pub usedown: bool, pub cheats: i32, pub refire: i32,
    pub killcount: i32, pub itemcount: i32, pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32, pub bonuscount: i32, pub attacker: usize,
    pub extralight: i32, pub fixedcolormap: i32,
    pub psprites: [PSprite; 2], pub didsecret: bool,
}
impl Player {
    pub fn zero() -> Player {
        Player {
            mo: NIL, playerstate: 0, cmd: TicCmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0, health: 0,
            armorpoints: 0, armortype: 0, powers: [0; 6], cards: [false; 6], backpack: false, frags: [0; 4], readyweapon: 0,
            pendingweapon: 0, weaponowned: [false; 9], ammo: [0; 4], maxammo: [0; 4], attackdown: false, usedown: false, cheats: 0,
            refire: 0, killcount: 0, itemcount: 0, secretcount: 0, message: None, damagecount: 0, bonuscount: 0, attacker: NIL,
            extralight: 0, fixedcolormap: 0, psprites: [PSprite::default(); 2], didsecret: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Vertex { pub x: i32, pub y: i32 }
#[derive(Clone, Debug)]
pub struct Sector {
    pub floorheight: i32, pub ceilingheight: i32, pub floorpic: i32, pub ceilingpic: i32,
    pub lightlevel: i32, pub special: i32, pub tag: i32,
    pub soundtraversed: i32, pub soundtarget: usize, pub blockbox: [i32; 4], pub soundorg: (i32, i32),
    pub validcount: i32, pub thinglist: usize, pub specialdata: usize, pub linecount: usize, pub firstline: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Side { pub textureoffset: i32, pub rowoffset: i32, pub top: i32, pub bottom: i32, pub mid: i32, pub sector: usize }
pub const ST_HORIZONTAL: u8 = 0;
pub const ST_VERTICAL: u8 = 1;
pub const ST_POSITIVE: u8 = 2;
pub const ST_NEGATIVE: u8 = 3;
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub v1: Vertex, pub v2: Vertex, pub dx: i32, pub dy: i32, pub flags: i32, pub special: i32, pub tag: i32,
    pub sidenum: [usize; 2], pub bbox: [i32; 4], pub slopetype: u8, pub front: usize, pub back: usize, pub validcount: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Seg { pub v1: Vertex, pub v2: Vertex, pub offset: i32, pub angle: u32, pub side: usize, pub line: usize, pub front: usize, pub back: usize }
#[derive(Clone, Copy, Debug)]
pub struct SubSector { pub sector: usize, pub numlines: usize, pub firstline: usize }
#[derive(Clone, Copy, Debug)]
pub struct Node { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32, pub bbox: [[i32; 4]; 2], pub children: [i32; 2] }
#[derive(Clone, Copy, Debug, Default)]
pub struct DivLine { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32 }

#[derive(Clone, Copy, Debug)]
pub enum Think { Mobj(usize), Spec(usize) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Func { Run, Stasis, Removed }

#[derive(Clone, Copy, Debug, Default)]
pub struct Door { pub ty: i32, pub sector: usize, pub topheight: i32, pub speed: i32, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Floor { pub ty: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i32, pub dest: i32, pub speed: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Ceiling { pub ty: i32, pub sector: usize, pub bottom: i32, pub top: i32, pub speed: i32, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Plat { pub sector: usize, pub speed: i32, pub low: i32, pub high: i32, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub ty: i32 }
/// Shared by light flash / strobe / glow / fire flicker: t1,t2 are the two time fields (or direction in t1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Light { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub t1: i32, pub t2: i32 }
#[derive(Clone, Copy, Debug)]
pub enum SpecKind {
    Door(Door), Floor(Floor), Ceiling(Ceiling), Plat(Plat),
    Flash(Light), // t1 = maxtime, t2 = mintime
    Strobe(Light), // t1 = darktime, t2 = brighttime
    Glow(Light),  // t1 = direction
    Flicker(Light),
}
#[derive(Clone, Copy, Debug)]
pub struct Spec { pub func: Func, pub k: SpecKind }

#[derive(Clone, Copy, Debug, Default)]
pub struct Button { pub line: usize, pub place: i32, pub texture: i32, pub timer: i32, pub org: Option<usize> }

#[derive(Clone, Copy, Debug)]
pub struct Intercept { pub frac: i32, pub isline: bool, pub id: usize }

#[derive(Clone, Copy, Debug)]
pub struct Anim { pub istexture: bool, pub pic: i32, pub base: i32, pub num: i32, pub speed: i32 }

/// Where a sound comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin { None, Mobj(usize), Sector(usize), Button(usize) }

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer { pub present: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4] }
#[derive(Clone, Copy, Default, Debug)]
pub struct WbStart {
    pub epsd: i32, pub didsecret: bool, pub last: i32, pub next: i32, pub maxkills: i32, pub maxitems: i32, pub maxsecret: i32,
    pub maxfrags: i32, pub partime: i32, pub pnum: usize, pub plyr: [WbPlayer; 4],
}

pub struct Game {
    pub wad: Wad,
    pub gfx: crate::gfx::Gfx,
    pub snd: crate::sound::Sound,
    pub states: Vec<State>,
    pub info: Vec<MobjInfo>,
    pub strings: std::collections::HashMap<String, String>,
    pub pars: Vec<(i32, i32, i32)>, // deh [PARS]: (episode or 0, map, seconds)

    // mode
    pub gamemode: i32, pub gamemission: i32, pub gameversion: i32,
    // rng
    pub rndindex: usize, pub prndindex: usize,
    // flow
    pub gameaction: GA, pub gamestate: i32, pub gameskill: i32, pub gameepisode: i32, pub gamemap: i32,
    pub respawnmonsters: bool, pub respawnparm: bool, pub fastparm: bool, pub nomonsters: bool,
    pub deathmatch: i32, pub netgame: bool, pub netdemo: bool, pub usergame: bool, pub paused: bool, pub menuactive: bool,
    pub demoplayback: bool, pub singledemo: bool, pub viewactive: bool,
    pub secretexit: bool, pub advancedemo: bool, pub demo_ended: bool, pub quit: bool,
    pub demoname: String, pub demo: Vec<u8>, pub demo_p: usize, pub demosequence: i32, pub pagetic: i32, pub pagename: String,
    pub d_skill: i32, pub d_episode: i32, pub d_map: i32,
    pub gametic: i32, pub leveltime: i32, pub levelstarttic: i32,
    pub netcmd: TicCmd,
    pub consoleplayer: usize, pub displayplayer: usize,
    pub playeringame: [bool; 4], pub players: Vec<Player>,
    pub totalkills: i32, pub totalitems: i32, pub totalsecret: i32,
    pub wminfo: WbStart,
    pub leveltimer: bool, pub leveltimecount: i32, pub timerparm: Option<i32>, pub avgparm: bool,
    pub savename: String, pub savegameslot: i32, pub savedescription: String,

    // map
    pub vertexes: Vec<Vertex>, pub sectors: Vec<Sector>, pub sides: Vec<Side>, pub lines: Vec<Line>, pub segs: Vec<Seg>,
    pub subsectors: Vec<SubSector>, pub nodes: Vec<Node>, pub reject: Vec<u8>, pub linebuffer: Vec<usize>,
    pub blockmaplump: Vec<i32>, pub bmapwidth: i32, pub bmapheight: i32, pub bmaporgx: i32, pub bmaporgy: i32,
    pub blocklinks: Vec<usize>,
    pub playerstarts: [MapThing; 4], pub dmstarts: Vec<MapThing>,
    pub bodyque: [usize; 32], pub bodyqueslot: usize,

    // objects
    pub mobjs: Vec<Mobj>, pub specs: Vec<Spec>, pub thinkers: Vec<Think>,
    pub itemque: [(MapThing, i32); 128], pub iquehead: usize, pub iquetail: usize,
    pub activeceilings: [usize; 30], pub activeplats: [usize; 30], pub buttons: [Button; 16], pub scrollers: Vec<usize>,
    pub switchlist: Vec<i32>, pub anims: Vec<Anim>,

    // collision globals
    pub validcount: i32,
    pub tmthing: usize, pub tmflags: i32, pub tmx: i32, pub tmy: i32, pub tmbbox: [i32; 4],
    pub tmfloorz: i32, pub tmceilingz: i32, pub tmdropoffz: i32, pub ceilingline: usize, pub floatok: bool,
    pub spechit: Vec<usize>, pub numspechit: i32,
    pub opentop: i32, pub openbottom: i32, pub openrange: i32, pub lowfloor: i32,
    pub linetarget: usize, pub shootthing: usize, pub shootz: i32, pub la_damage: i32, pub attackrange: i32, pub aimslope: i32,
    pub topslope: i32, pub bottomslope: i32, pub trace: DivLine, pub intercepts: Vec<Intercept>, pub earlyout: bool,
    pub sightzstart: i32, pub strace: DivLine, pub t2x: i32, pub t2y: i32,
    pub slidemo: usize, pub bestslidefrac: i32, pub bestslideline: usize, pub tmxmove: i32, pub tmymove: i32,
    pub usething: usize, pub bombspot: usize, pub bombsource: usize, pub bombdamage: i32,
    pub nofit: bool, pub crushchange: bool, pub bulletslope: i32, pub onground: bool,
    pub soundtarget: usize, pub corpsehit: usize, pub viletryx: i32, pub viletryy: i32,
    pub braintargets: Vec<usize>, pub braintargeton: usize, pub brainspit_easy: i32,

    // UI
    pub skytexture: i32, pub automapactive: bool,
    pub st: crate::stbar::StBar, pub hu: crate::hud::Hud, pub wi: crate::wi::Wi, pub fin: crate::finale::Finale,
    pub am: crate::automap::AutoMap,
    pub menu: crate::menu::Menu, pub disp: crate::display::Display, pub input: crate::input::Input,
}

impl Game {
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 255;
        RNDTABLE[self.prndindex] as i32
    }
    /// P_Random() - P_Random(), left operand first.
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        a - self.p_random()
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 255;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn is_thrall(&self, mo: usize) -> bool { self.mobjs[mo].flags & MF_THRALL != 0 }
    pub fn minfo(&self, mo: usize) -> &MobjInfo { &self.info[self.mobjs[mo].ty as usize] }
    pub fn sector_of(&self, mo: usize) -> usize { self.subsectors[self.mobjs[mo].subsector].sector }
    /// UI string by its d_englsh.h name, after DEHACKED.
    pub fn s(&self, name: &str) -> String {
        self.strings.get(name).cloned().unwrap_or_else(|| name.to_string())
    }
}
