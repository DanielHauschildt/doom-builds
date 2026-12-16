//! Global game state. The original keeps all of this in C globals; here it is one struct.
use crate::data::*;
use crate::info::*;
use crate::math::*;
use crate::rdata::RData;
use crate::wad::Wad;

pub const NIL: usize = usize::MAX;
pub const MAXPLAYERS: usize = 4;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 2048 * FRACUNIT;
pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;
pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;
pub const NF_SUBSECTOR: i32 = 0x8000;

pub const WP_FIST: usize = 0;
pub const WP_PISTOL: usize = 1;
pub const WP_SHOTGUN: usize = 2;
pub const WP_CHAINGUN: usize = 3;
pub const WP_MISSILE: usize = 4;
pub const WP_PLASMA: usize = 5;
pub const WP_BFG: usize = 6;
pub const WP_CHAINSAW: usize = 7;
pub const WP_SUPERSHOTGUN: usize = 8;
pub const WP_NOCHANGE: usize = 10;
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
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode { Shareware, Registered, Commercial, Retail }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission { Doom, Doom2, Tnt, Plut, None }
/// Chapter 16 §16.1: numeric order matters.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Version { V1_2, V1_5, V1_666, V1_7, V1_8, V1_9, Hacx, Ultimate, Final, Final2, Chex }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone }
pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct MapThing { pub x: i32, pub y: i32, pub angle: i32, pub typ: i32, pub options: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Mobj {
    pub x: i32, pub y: i32, pub z: i32,
    pub snext: usize, pub sprev: usize, pub bnext: usize, pub bprev: usize,
    pub angle: u32, pub sprite: i32, pub frame: i32,
    pub subsector: usize, pub floorz: i32, pub ceilingz: i32,
    pub radius: i32, pub height: i32,
    pub momx: i32, pub momy: i32, pub momz: i32,
    pub typ: usize, pub tics: i32, pub state: usize, pub flags: i32, pub health: i32,
    pub movedir: i32, pub movecount: i32, pub target: usize, pub reactiontime: i32, pub threshold: i32,
    pub player: usize, pub lastlook: i32, pub spawnpoint: MapThing, pub tracer: usize, pub th: usize,
}
pub static ZERO_MOBJ: Mobj = Mobj {
    x: 0, y: 0, z: 0, snext: NIL, sprev: NIL, bnext: NIL, bprev: NIL, angle: 0, sprite: 0, frame: 0,
    subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0, typ: 0, tics: 0,
    state: 0, flags: 0, health: 0, movedir: 0, movecount: 0, target: NIL, reactiontime: 0, threshold: 0,
    player: NIL, lastlook: 0, spawnpoint: MapThing { x: 0, y: 0, angle: 0, typ: 0, options: 0 }, tracer: NIL, th: NIL,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Door { pub typ: i32, pub sector: usize, pub topheight: i32, pub speed: i32, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Floor { pub typ: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i32, pub dest: i32, pub speed: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Ceiling { pub typ: i32, pub sector: usize, pub bottomheight: i32, pub topheight: i32, pub speed: i32, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Plat { pub sector: usize, pub speed: i32, pub low: i32, pub high: i32, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub typ: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Flash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Flicker { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }
#[derive(Clone, Copy, Debug)]
pub enum ThData { Mobj(usize), Door(Door), Floor(Floor), Ceiling(Ceiling), Plat(Plat), Flash(Flash), Strobe(Strobe), Glow(Glow), Flicker(Flicker) }
/// The three kinds of `thinker.function` (chapter 04): a routine, NULL (stasis) or -1 (removed).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Func { Active, Null, Removed }
#[derive(Clone, Copy, Debug)]
pub struct Thinker { pub prev: usize, pub next: usize, pub func: Func, pub data: ThData }

#[derive(Clone, Debug)]
pub struct Sector {
    pub floorheight: i32, pub ceilingheight: i32, pub floorpic: i32, pub ceilingpic: i32,
    pub lightlevel: i32, pub special: i32, pub tag: i32, pub soundtraversed: i32, pub soundtarget: usize,
    pub blockbox: [i32; 4], pub soundorg: (i32, i32), pub validcount: i32, pub thinglist: usize,
    pub specialdata: usize, pub linecount: usize, pub firstline: usize,
}
#[derive(Clone, Debug)]
pub struct Side { pub textureoffset: i32, pub rowoffset: i32, pub top: i32, pub bottom: i32, pub mid: i32, pub sector: usize }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope { Horizontal, Vertical, Positive, Negative }
#[derive(Clone, Debug)]
pub struct Line {
    pub v1: usize, pub v2: usize, pub x1: i32, pub y1: i32, pub x2: i32, pub y2: i32, pub dx: i32, pub dy: i32,
    pub flags: i32, pub special: i32, pub tag: i32, pub sidenum: [i32; 2], pub bbox: [i32; 4], pub slope: Slope,
    pub front: usize, pub back: usize, pub validcount: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Seg { pub v1: usize, pub v2: usize, pub offset: i32, pub angle: u32, pub side: usize, pub line: usize, pub front: usize, pub back: usize }
#[derive(Clone, Copy, Debug)]
pub struct Subsector { pub sector: usize, pub numlines: usize, pub firstline: usize }
#[derive(Clone, Copy, Debug)]
pub struct Node { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32, pub bbox: [[i32; 4]; 2], pub children: [i32; 2] }
#[derive(Clone, Copy, Debug, Default)]
pub struct DivLine { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Intercept { pub frac: i32, pub isaline: bool, pub d: usize }

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct TicCmd { pub forwardmove: i8, pub sidemove: i8, pub angleturn: i16, pub consistancy: i16, pub chatchar: u8, pub buttons: u8 }
/// `state == 0` (S_NULL) is the original's null state pointer.
#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef { pub state: usize, pub tics: i32, pub sx: i32, pub sy: i32 }
#[derive(Clone, Debug)]
pub struct Player {
    pub mo: usize, pub playerstate: i32, pub cmd: TicCmd, pub viewz: i32, pub viewheight: i32, pub deltaviewheight: i32,
    pub bob: i32, pub health: i32, pub armorpoints: i32, pub armortype: i32, pub powers: [i32; 6], pub cards: [bool; 6],
    pub backpack: bool, pub frags: [i32; 4], pub readyweapon: usize, pub pendingweapon: usize, pub weaponowned: [bool; 9],
    pub ammo: [i32; 4], pub maxammo: [i32; 4], pub attackdown: bool, pub usedown: bool, pub cheats: i32, pub refire: i32,
    pub killcount: i32, pub itemcount: i32, pub secretcount: i32, pub message: Option<String>, pub damagecount: i32,
    pub bonuscount: i32, pub attacker: usize, pub extralight: i32, pub fixedcolormap: i32, pub colormap: i32,
    pub psprites: [PspDef; 2], pub didsecret: bool,
}
impl Default for Player {
    fn default() -> Self {
        Player {
            mo: NIL, playerstate: 0, cmd: TicCmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0, health: 0,
            armorpoints: 0, armortype: 0, powers: [0; 6], cards: [false; 6], backpack: false, frags: [0; 4], readyweapon: 0,
            pendingweapon: 0, weaponowned: [false; 9], ammo: [0; 4], maxammo: [0; 4], attackdown: false, usedown: false,
            cheats: 0, refire: 0, killcount: 0, itemcount: 0, secretcount: 0, message: None, damagecount: 0, bonuscount: 0,
            attacker: NIL, extralight: 0, fixedcolormap: 0, colormap: 0, psprites: [PspDef::default(); 2], didsecret: false,
        }
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Button { pub line: usize, pub wher: i32, pub texture: i32, pub timer: i32, pub sector: usize }
#[derive(Clone, Copy, Debug)]
pub struct Anim { pub istexture: bool, pub picnum: i32, pub basepic: i32, pub numpics: i32, pub speed: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer { pub ingame: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct WbStart { pub epsd: i32, pub didsecret: bool, pub last: i32, pub next: i32, pub maxkills: i32, pub maxitems: i32, pub maxsecret: i32, pub maxfrags: i32, pub partime: i32, pub pnum: usize, pub plyr: [WbPlayer; 4] }

pub struct Game {
    pub wad: Wad,
    pub r: RData,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub strings: crate::strings::Strings,
    pub mode: GameMode,
    pub mission: Mission,
    pub version: Version,
    // --- math/random
    pub rndindex: u8,
    pub prndindex: u8,
    // --- thinkers; index 0 is the sentinel `thinkercap`
    pub thinkers: Vec<Thinker>,
    pub mobjs: Vec<Mobj>,
    // --- level
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub linebuf: Vec<usize>,
    pub vertexes: Vec<(i32, i32)>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i32>,
    pub bmapwidth: i32, pub bmapheight: i32, pub bmaporgx: i32, pub bmaporgy: i32,
    pub blocklinks: Vec<usize>,
    pub playerstarts: [MapThing; 4],
    pub dmstarts: Vec<MapThing>,
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize, pub iquetail: usize,
    pub bodyque: [usize; 32], pub bodyqueslot: usize,
    pub totalkills: i32, pub totalitems: i32, pub totalsecret: i32,
    pub leveltime: i32,
    // --- collision globals (chapter 05)
    pub validcount: i32,
    pub tmthing: usize, pub tmflags: i32, pub tmx: i32, pub tmy: i32, pub tmbbox: [i32; 4],
    pub tmfloorz: i32, pub tmceilingz: i32, pub tmdropoffz: i32, pub ceilingline: usize, pub floatok: bool,
    pub spechit: Vec<usize>, pub numspechit: i32,
    pub opentop: i32, pub openbottom: i32, pub openrange: i32, pub lowfloor: i32,
    pub linetarget: usize, pub shootthing: usize, pub shootz: i32, pub la_damage: i32, pub attackrange: i32, pub aimslope: i32,
    pub topslope: i32, pub bottomslope: i32,
    pub trace: DivLine, pub intercepts: Vec<Intercept>, pub earlyout: bool,
    pub bestslidefrac: i32, pub secondslidefrac: i32, pub bestslideline: usize, pub slidemo: usize, pub tmxmove: i32, pub tmymove: i32,
    pub bombspot: usize, pub bombsource: usize, pub bombdamage: i32,
    pub crushchange: i32, pub nofit: i32,
    pub sightzstart: i32, pub strace: DivLine, pub t2x: i32, pub t2y: i32,
    pub usething: usize, pub bulletslope: i32, pub onground: bool,
    pub soundtarget: usize,
    pub corpsehit: usize, pub viletryx: i32, pub viletryy: i32,
    pub braintargets: Vec<usize>, pub braintargeton: usize, pub brain_easy: i32,
    // --- specials
    pub activeceilings: [usize; 30], pub activeplats: [usize; 30],
    pub buttons: [Button; 16], pub linespecials: Vec<usize>,
    pub switchlist: Vec<i32>, pub anims: Vec<Anim>,
    pub level_timer: bool, pub level_time_count: i32,
    // --- game flow (chapter 01)
    pub players: [Player; 4], pub playeringame: [bool; 4],
    pub gameaction: GameAction, pub gamestate: GameState,
    pub gameskill: i32, pub gameepisode: i32, pub gamemap: i32,
    pub respawnmonsters: bool, pub respawnparm: bool, pub fastparm: bool, pub nomonsters: bool,
    pub deathmatch: i32, pub netgame: bool, pub netdemo: bool, pub usergame: bool, pub paused: bool,
    pub viewactive: bool, pub automapactive: bool, pub menuactive: bool,
    pub consoleplayer: usize, pub displayplayer: usize,
    pub gametic: i32, pub levelstarttic: i32, pub secretexit: bool,
    pub wminfo: WbStart,
    pub demoplayback: bool, pub demorecording: bool, pub singledemo: bool, pub demo: Vec<u8>, pub demo_p: usize, pub defdemo: String,
    pub demo_ended: bool,
    pub d_skill: i32, pub d_episode: i32, pub d_map: i32,
    pub netcmd: TicCmd,
    pub timer_minutes: i32,
    pub advancedemo: bool, pub demosequence: i32, pub pagetic: i32, pub pagename: &'static str,
    pub savename: String, pub savegameslot: i32, pub savedescription: String, pub sendsave: bool, pub sendpause: bool,
    pub quit: bool,
    // --- subsystems
    pub snd: crate::sound::Sound,
    pub ui: crate::ui::Ui,
    pub input: crate::input::Input,
    pub rend: crate::render::Renderer,
}

impl Game {
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = self.prndindex.wrapping_add(1);
        RNDTABLE[self.prndindex as usize] as i32
    }
    /// `P_Random() - P_Random()`, left operand first.
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        a - self.p_random()
    }
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = self.rndindex.wrapping_add(1);
        RNDTABLE[self.rndindex as usize] as i32
    }
    pub fn commercial(&self) -> bool { self.mode == GameMode::Commercial }
    #[inline] pub fn mobj_sector(&self, m: usize) -> usize { self.subsectors[self.mobjs[m].subsector].sector }
    pub fn set_message(&mut self, p: usize, id: &str) { self.players[p].message = Some(self.strings.get(id)); }

    // ---- thinker list (chapter 04)
    pub fn init_thinkers(&mut self) {
        self.thinkers.clear();
        self.mobjs.clear();
        self.thinkers.push(Thinker { prev: 0, next: 0, func: Func::Null, data: ThData::Mobj(NIL) });
    }
    pub fn add_thinker(&mut self, data: ThData) -> usize {
        let i = self.thinkers.len();
        let tail = self.thinkers[0].prev;
        self.thinkers.push(Thinker { prev: tail, next: 0, func: Func::Active, data });
        self.thinkers[tail].next = i;
        self.thinkers[0].prev = i;
        i
    }
    pub fn remove_thinker(&mut self, t: usize) { self.thinkers[t].func = Func::Removed; }
    #[inline] pub fn mobj_removed(&self, m: usize) -> bool { self.thinkers[self.mobjs[m].th].func == Func::Removed }
    /// Live mobjs in thinker order.
    pub fn live_mobjs(&self) -> Vec<usize> {
        let mut v = Vec::new();
        let mut t = self.thinkers[0].next;
        while t != 0 {
            let th = &self.thinkers[t];
            if let (Func::Active, ThData::Mobj(m)) = (th.func, th.data) { v.push(m); }
            t = th.next;
        }
        v
    }
    /// `frozen`: chapter 17 §17.2 — only mobjs that belong to a player are run.
    pub fn run_thinkers(&mut self, frozen: bool) {
        let mut cur = self.thinkers[0].next;
        while cur != 0 {
            let th = self.thinkers[cur];
            match th.func {
                Func::Removed => {
                    self.thinkers[th.next].prev = th.prev;
                    self.thinkers[th.prev].next = th.next;
                }
                Func::Null => {}
                Func::Active => match th.data {
                    ThData::Mobj(m) => { if !frozen || self.mobjs[m].player != NIL { self.mobj_thinker(m) } }
                    _ if frozen => {}
                    ThData::Door(_) => self.t_vertical_door(cur),
                    ThData::Floor(_) => self.t_move_floor(cur),
                    ThData::Ceiling(_) => self.t_move_ceiling(cur),
                    ThData::Plat(_) => self.t_plat_raise(cur),
                    ThData::Flash(_) => self.t_light_flash(cur),
                    ThData::Strobe(_) => self.t_strobe_flash(cur),
                    ThData::Glow(_) => self.t_glow(cur),
                    ThData::Flicker(_) => self.t_fire_flicker(cur),
                },
            }
            cur = self.thinkers[cur].next;
        }
    }
    /// P_Ticker with the chapter 17 override.
    pub fn p_ticker(&mut self) {
        if self.paused { return; }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        let mut world = cfg!(feature = "basegame") || self.leveltime & 7 == 0;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let p = &self.players[i];
            let c = p.cmd;
            world |= p.playerstate != PST_LIVE || c.forwardmove != 0 || c.sidemove != 0
                || (c.buttons & BT_SPECIAL == 0 && c.buttons & (BT_ATTACK | BT_USE | BT_CHANGE) != 0);
        }
        for i in 0..MAXPLAYERS { if self.playeringame[i] { self.player_think(i); } }
        self.run_thinkers(!world);
        if world {
            self.update_specials();
            self.respawn_specials();
        }
        self.leveltime += 1;
    }
}
