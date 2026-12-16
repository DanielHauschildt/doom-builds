use crate::res::Res;
use crate::tables::*;
use crate::wad::Wad;
use std::collections::HashMap;

pub type Id = u32;
/// No object.
pub const NIL: Id = u32::MAX;
pub const U: i32 = 65536;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Version { V12, V15, V1666, V17, V18, V19, Hacx, Ultimate, Final, Final2, Chex }
impl Version {
    pub const NAMES: [(&'static str, Version); 11] = [
        ("1.2", Version::V12), ("1.5", Version::V15), ("1.666", Version::V1666), ("1.7", Version::V17), ("1.8", Version::V18),
        ("1.9", Version::V19), ("hacx", Version::Hacx), ("ultimate", Version::Ultimate), ("final", Version::Final),
        ("final2", Version::Final2), ("chex", Version::Chex),
    ];
    pub fn demo_number(self) -> u8 {
        match self { Version::V1666 => 106, Version::V17 => 107, Version::V18 => 108, _ => 109 }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition { Shareware, Registered, Retail, Commercial }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Doom, Doom2, Tnt, Plutonia, Chex, Hacx }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase { Level, Intermission, Finale, Title }
#[derive(Clone, PartialEq, Debug)]
pub enum Pending { None, Reload, NewGame, Load(i32), Save, PlayDemo, Completed, Victory, WorldDone, Screenshot }

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Cmd {
    pub forward: i8,
    pub side: i8,
    pub turn: i16,
    pub check: i32,
    pub chat: u8,
    pub buttons: u8,
}
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub typ: i16, pub options: i16 }

#[derive(Clone, Copy, Debug)]
pub struct Obj {
    pub x: i32, pub y: i32, pub z: i32,
    pub angle: u32,
    pub momx: i32, pub momy: i32, pub momz: i32,
    pub floorz: i32, pub ceilingz: i32,
    pub radius: i32, pub height: i32, pub health: i32,
    pub typ: i32, pub state: i32, pub tics: i32, pub sprite: i32, pub frame: i32,
    pub flags: u32,
    pub movedir: i32, pub movecount: i32, pub reaction: i32, pub threshold: i32, pub lastlook: i32,
    pub target: Id, pub tracer: Id,
    /// player number, or −1
    pub player: i32,
    pub spawn: MapThing,
    pub sub: u32, pub sector: u32,
    pub snext: Id, pub sprev: Id, pub bnext: Id, pub bprev: Id,
    pub removed: bool,
    /// the turn it was created in, for smooth drawing of the views
    pub id: Id,
}
/// All objects of a level, also the removed ones: references to them stay valid (chapter 04 §1.3).
#[derive(Default)]
pub struct Objs { pub v: Vec<Obj>, pub base: Id }
impl Objs {
    pub fn valid(&self, i: Id) -> bool { i != NIL && i >= self.base && ((i - self.base) as usize) < self.v.len() }
    pub fn alive(&self, i: Id) -> bool { self.valid(i) && !self[i].removed }
}
impl std::ops::Index<Id> for Objs {
    type Output = Obj;
    #[inline]
    fn index(&self, i: Id) -> &Obj { &self.v[i.wrapping_sub(self.base) as usize] }
}
impl std::ops::IndexMut<Id> for Objs {
    #[inline]
    fn index_mut(&mut self, i: Id) -> &mut Obj { &mut self.v[i.wrapping_sub(self.base) as usize] }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slope { Horizontal, Vertical, Rising, Falling }
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub v1: u32, pub v2: u32,
    pub x: i32, pub y: i32,
    pub dx: i32, pub dy: i32,
    pub flags: i16, pub special: i16, pub tag: i16,
    /// −1: none
    pub side: [i32; 2],
    /// top, bottom, left, right
    pub bbox: [i32; 4],
    pub slope: Slope,
    /// −1: none
    pub front: i32, pub back: i32,
    pub valid: u32,
}
pub const TOP: usize = 0;
pub const BOTTOM: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
pub const ML_BLOCKING: i16 = 1;
pub const ML_BLOCKMONSTERS: i16 = 2;
pub const ML_TWOSIDED: i16 = 4;
pub const ML_DONTPEGTOP: i16 = 8;
pub const ML_DONTPEGBOTTOM: i16 = 16;
pub const ML_SECRET: i16 = 32;
pub const ML_SOUNDBLOCK: i16 = 64;
pub const ML_DONTDRAW: i16 = 128;
pub const ML_MAPPED: i16 = 256;

#[derive(Clone, Copy, Debug)]
pub struct Side { pub xoff: i32, pub yoff: i32, pub top: i32, pub bottom: i32, pub mid: i32, pub sector: u32 }
#[derive(Clone, Copy, Debug)]
pub struct Sector {
    pub floor: i32, pub ceil: i32, pub floorpic: i32, pub ceilpic: i32,
    pub light: i16, pub special: i16, pub tag: i16,
    /// noise value and the object heard
    pub noise: i32, pub heard: Id,
    pub valid: u32,
    pub things: Id,
    /// the attached mover
    pub mover: Option<u32>,
    /// part of `Game::seclines`
    pub first_line: u32, pub num_lines: u32,
    pub cx: i32, pub cy: i32,
    /// top, bottom, left, right
    pub blockbox: [i32; 4],
}
#[derive(Clone, Copy, Debug)]
pub struct Seg { pub v1: u32, pub v2: u32, pub angle: u32, pub line: u32, pub side: u32, pub offset: i32, pub front: u32, /// −1: none, −2: the made-up sector of chapter 03 §2.5
 pub back: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Subsector { pub sector: u32, pub num: u32, pub first: u32 }
#[derive(Clone, Copy, Debug)]
pub struct Node { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32, pub bbox: [[i32; 4]; 2], pub child: [u16; 2] }

#[derive(Clone, Copy, Debug)]
pub struct Door { pub typ: i32, pub sector: u32, pub top: i32, pub speed: i32, pub dir: i32, pub wait: i32, pub count: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Floor { pub typ: i32, pub crush: i32, pub sector: u32, pub dir: i32, pub special: i32, pub flat: i32, pub dest: i32, pub speed: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Ceiling { pub typ: i32, pub sector: u32, pub bottom: i32, pub top: i32, pub speed: i32, pub crush: i32, pub dir: i32, pub tag: i32, pub olddir: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Lift { pub sector: u32, pub speed: i32, pub low: i32, pub high: i32, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub typ: i32 }
#[derive(Clone, Copy, Debug)]
pub enum Mover {
    Door(Door), Floor(Floor), Ceiling(Ceiling), Lift(Lift),
    Broken { sector: u32, count: i32, max: i32, min: i32, maxt: i32, mint: i32 },
    Strobe { sector: u32, count: i32, min: i32, max: i32, dark: i32, bright: i32 },
    Glow { sector: u32, min: i32, max: i32, dir: i32 },
    Fire { sector: u32, count: i32, max: i32, min: i32 },
}
#[derive(Clone, Copy)]
pub struct MoverSlot { pub m: Mover, pub removed: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn { Obj(Id), Mover(u32) }

#[derive(Clone, Copy, Default, Debug)]
pub struct Button { pub line: u32, pub part: i32, pub texture: i32, pub timer: i32, pub sector: i32 }

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp { /// 0: empty
 pub state: i32, pub tics: i32, pub x: i32, pub y: i32 }

pub const NO_WEAPON: i32 = 10;
pub const PW_INVULN: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVIS: usize = 2;
pub const PW_SUIT: usize = 3;
pub const PW_MAP: usize = 4;
pub const PW_LIGHT: usize = 5;
pub const CF_NOCLIP: i32 = 1;
pub const CF_GOD: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

#[derive(Clone, Debug)]
pub struct Player {
    pub mo: Id,
    /// 0 alive, 1 dead, 2 waiting to be reborn
    pub life: i32,
    pub cmd: Cmd,
    pub viewz: i32, pub viewheight: i32, pub deltaview: i32, pub bob: i32,
    pub health: i32, pub armor: i32, pub armortype: i32,
    pub powers: [i32; 6],
    /// blue, yellow, red card; blue, yellow, red skull
    pub keys: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub weapon: i32, pub pending: i32,
    pub owned: [bool; 9],
    pub ammo: [i32; 4], pub maxammo: [i32; 4],
    pub attackdown: bool, pub usedown: bool,
    pub cheats: i32, pub refire: i32,
    pub kills: i32, pub items: i32, pub secrets: i32,
    pub message: Option<String>,
    pub damagecount: i32, pub bonuscount: i32,
    pub attacker: Id,
    pub extralight: i32, pub fixedcolormap: i32,
    pub psp: [Psp; 2],
    pub didsecret: bool,
}
impl Default for Player {
    fn default() -> Self {
        Player {
            mo: NIL, life: 0, cmd: Cmd::default(), viewz: 0, viewheight: 0, deltaview: 0, bob: 0, health: 0, armor: 0, armortype: 0,
            powers: [0; 6], keys: [false; 6], backpack: false, frags: [0; 4], weapon: 0, pending: 0, owned: [false; 9],
            ammo: [0; 4], maxammo: [0; 4], attackdown: false, usedown: false, cheats: 0, refire: 0, kills: 0, items: 0, secrets: 0,
            message: None, damagecount: 0, bonuscount: 0, attacker: NIL, extralight: 0, fixedcolormap: 0, psp: [Psp::default(); 2], didsecret: false,
        }
    }
}

/// The results that outlive a rule (chapter 05 §0.2).
pub struct Temp {
    pub thing: Id, pub flags: u32, pub x: i32, pub y: i32, pub bbox: [i32; 4],
    pub floorz: i32, pub ceilingz: i32, pub dropoffz: i32,
    /// −1: none
    pub ceilingline: i32,
    pub spechit: Vec<u32>, pub numspec: i32,
    pub floatok: bool,
    pub opentop: i32, pub openbottom: i32, pub openrange: i32, pub lowfloor: i32,
    pub attackrange: i32, pub linetarget: Id,
    pub bulletslope: i32,
    /// squeeze check running, movement crushes, something doesn't fit
    pub squeezing: bool, pub crush: bool, pub nofit: bool,
    // aim and shot
    pub shooter: Id, pub shootz: i32, pub aimslope: i32, pub topslope: i32, pub bottomslope: i32, pub damage: i32,
    // slide
    pub bestfrac: i32, pub bestline: i32, pub slidemo: Id,
    pub trace: [i32; 4],
    pub onground: bool,
    /// the sight of version 1.2 walks through the blocks; it has met a line without back side
    pub sight12: bool, pub blocked: bool,
}
#[derive(Clone, Copy)]
pub struct Intercept { pub frac: i32, pub line: bool, pub idx: u32 }

#[derive(Clone, Default, Debug)]
pub struct Options {
    pub nomonsters: bool, pub respawn: bool, pub fast: bool,
    /// deathmatch mode asked for at the start
    pub deathmatch: i32,
    pub timer: i32,
    pub solonet: bool,
    pub nodeh: bool, pub nocheats: bool, pub devparm: bool,
    pub turbo: i32,
    pub dup: i32,
    pub pack: Option<String>, pub gameversion: Option<String>,
    pub shorttics: bool,
    pub start_skill: Option<i32>, pub start_map: Option<(i32, i32)>,
    /// side screen: added to the view angle of view 0, which then shows no weapon
    pub turned: u32,
    pub view: i32,
}

pub struct Game {
    pub wad: Wad,
    pub res: Res,
    pub states: Vec<State>,
    pub info: Vec<Info>,
    pub weapons: Vec<Weapon>,
    pub texts: HashMap<&'static str, String>,
    pub cheatcodes: [Vec<u8>; crate::cheat::NUM],
    pub backgrounds: HashMap<&'static str, String>,
    pub opt: Options,
    pub version: Version, pub edition: Edition, pub kind: Kind,
    pub dehacked_fist_ammo: Option<i32>,
    // random sequences
    pub rnd: usize, pub mrnd: usize,
    // the running game
    pub skill: i32, pub episode: i32, pub map: i32,
    pub respawnmonsters: bool,
    pub netgame: bool, pub deathmatch: i32,
    pub players: [Player; 4], pub ingame: [bool; 4],
    pub localplayer: usize, pub viewplayer: usize,
    pub gametic: i32, pub leveltime: i32,
    pub phase: Phase, pub pending: Pending,
    pub paused: bool, pub usergame: bool,
    pub totalkills: i32, pub totalitems: i32, pub totalsecret: i32,
    pub new_game: (i32, i32, i32),
    pub secretexit: bool, pub next_map: i32,
    pub sky: i32,
    pub turbodetected: [bool; 4],
    pub save_slot: i32, pub save_desc: String,
    pub screenshot_wanted: bool,
    pub quit: bool,
    pub brain_easy: i32,
    /// what the program prints when it has ended
    pub quit_msg: String,
    pub store: Box<dyn crate::game::Storage>,
    // requests to the drawing (chapter 10)
    /// the next picture begins with a screen melt
    pub wipe: bool,
    /// the mark "automap hides the view" (§0.5)
    pub hides_view: bool,
    /// counts events after which the status bar is drawn completely (§1.2)
    pub full_bar: u32,
    /// palette on the screen, and the number set last (−1: forgotten) (§1.5)
    pub pal_shown: i32, pub pal_number: i32,
    /// number of the local player when the program started
    pub player_at_start: usize,
    /// counts level starts: lets the display notice a new level
    pub level_starts: u32,
    /// counts teleports of each player
    pub teleports: [u32; 4],
    // recordings
    pub demo: crate::demo::Demo,
    // input
    pub input: crate::game::Input,
    pub set: crate::settings::Settings,
    pub view: i32, pub zoom: i32,
    // title loop
    pub title: crate::game::Title,
    // level
    pub verts: Vec<Vertex>, pub segs: Vec<Seg>, pub ssecs: Vec<Subsector>, pub nodes: Vec<Node>,
    pub lines: Vec<Line>, pub sides: Vec<Side>, pub sectors: Vec<Sector>, pub seclines: Vec<u32>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>, pub bmorgx: i32, pub bmorgy: i32, pub bmw: i32, pub bmh: i32,
    pub blocklinks: Vec<Id>,
    pub obj: Objs,
    pub movers: Vec<MoverSlot>,
    pub turns: Vec<Turn>,
    pub valid: u32,
    pub tm: Temp,
    pub icept: Vec<Intercept>,
    pub playerstarts: [MapThing; 4], pub startseen: [bool; 4],
    pub dmstarts: Vec<MapThing>,
    pub bodyque: Vec<Id>, pub bodyqueslot: i32,
    pub respawnque: std::collections::VecDeque<(MapThing, i32)>,
    pub buttons: [Button; 16],
    pub ceilings: [Option<u32>; 30], pub lifts: [Option<u32>; 30],
    pub scrollers: Vec<u32>,
    pub leveltimer: Option<i32>,
    pub braintargets: Vec<Id>, pub braintarget: usize,
    pub textrans: Vec<i32>, pub flattrans: Vec<i32>,
    // display state that takes part in tics
    pub snd: crate::sound::Sound,
    pub st: crate::st::St,
    pub hu: crate::hu::Hu,
    pub am: crate::am::Am,
    pub menu: crate::menu::Menu,
    pub wi: crate::wi::Wi,
    pub fin: crate::finale::Finale,
    pub cheat: crate::cheat::Cheats,
}
impl Game {
    /// A draw of the game sequence.
    #[inline]
    pub fn draw(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 255;
        RANDOM[self.rnd] as i32
    }
    /// A draw of the display sequence.
    #[inline]
    pub fn display_draw(&mut self) -> i32 {
        self.mrnd = (self.mrnd + 1) & 255;
        RANDOM[self.mrnd] as i32
    }
    /// Roll *s* × *k*.
    pub fn roll(&mut self, s: i32, k: i32) -> i32 { (self.draw() % s + 1) * k }
    /// Spread *n*.
    pub fn spread(&mut self, n: u32) -> i32 {
        let a = self.draw();
        let b = self.draw();
        (a - b).wrapping_shl(n)
    }
    pub fn doom2(&self) -> bool { self.edition == Edition::Commercial }
    pub fn text(&self, key: &str) -> String { self.texts.get(key).cloned().unwrap_or_default() }
    pub fn say(&mut self, p: usize, key: &str) { self.players[p].message = Some(self.text(key)); }
    pub fn local_body(&self) -> Option<&Obj> {
        let m = self.players[self.localplayer].mo;
        if self.obj.valid(m) { Some(&self.obj[m]) } else { None }
    }
}
