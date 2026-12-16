// Global game state (the C globals), mobj/thinker storage, RNG.
#![allow(dead_code)]
use crate::defs::*;
use crate::info::*;
use crate::wad::Wad;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub type_: i16, pub options: i16 }

#[derive(Clone, Default, Debug)]
pub struct Mobj {
    pub x: Fixed, pub y: Fixed, pub z: Fixed,
    pub snext: Option<usize>, pub sprev: Option<usize>,
    pub angle: Angle,
    pub sprite: i32, pub frame: i32,
    pub bnext: Option<usize>, pub bprev: Option<usize>,
    pub subsector: usize,
    pub floorz: Fixed, pub ceilingz: Fixed,
    pub radius: Fixed, pub height: Fixed,
    pub momx: Fixed, pub momy: Fixed, pub momz: Fixed,
    pub validcount: i32,
    pub type_: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<usize>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<usize>,
    pub removed: bool,
    pub thinker: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp { pub state: Option<usize>, pub tics: i32, pub sx: Fixed, pub sy: Fixed }

#[derive(Clone, Default, Debug)]
pub struct Player {
    pub mo: Option<usize>,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: Fixed, pub viewheight: Fixed, pub deltaviewheight: Fixed, pub bob: Fixed,
    pub health: i32, pub armorpoints: i32, pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [bool; NUMCARDS],
    pub backpack: bool,
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: i32, pub pendingweapon: i32,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO], pub maxammo: [i32; NUMAMMO],
    pub attackdown: bool, pub usedown: bool,
    pub cheats: i32, pub refire: i32,
    pub killcount: i32, pub itemcount: i32, pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32, pub bonuscount: i32,
    pub attacker: Option<usize>,
    pub extralight: i32, pub fixedcolormap: i32, pub colormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}

// ---------------- special thinkers ----------------
#[derive(Clone, Copy, Default, Debug)]
pub struct Door { pub type_: i32, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct FloorMove { pub type_: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i16, pub floordestheight: Fixed, pub speed: Fixed }
#[derive(Clone, Copy, Default, Debug)]
pub struct Ceiling { pub type_: i32, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct Plat { pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub type_: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct FireFlicker { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Debug)]
pub enum ThinkerKind {
    Mobj(usize),
    Door(Door),
    Floor(FloorMove),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThinkFunc { Active, Null, Removed }

#[derive(Clone, Debug)]
pub struct Thinker { pub kind: ThinkerKind, pub func: ThinkFunc }

// ---------------- map structures ----------------
#[derive(Clone, Default, Debug)]
pub struct Sector {
    pub floorheight: Fixed, pub ceilingheight: Fixed,
    pub floorpic: i32, pub ceilingpic: i32,
    pub lightlevel: i32, pub special: i32, pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: Option<usize>,
    pub specialdata: Option<usize>,
    pub linecount: usize,
    pub lines_start: usize,
}

#[derive(Clone, Default, Debug)]
pub struct Side { pub textureoffset: Fixed, pub rowoffset: Fixed, pub toptexture: i32, pub bottomtexture: i32, pub midtexture: i32, pub sector: usize }

#[derive(Clone, Default, Debug)]
pub struct Line {
    pub v1: usize, pub v2: usize,
    pub dx: Fixed, pub dy: Fixed,
    pub flags: i32, pub special: i32, pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: i32,
    pub frontsector: Option<usize>, pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Default, Debug)]
pub struct Seg { pub v1: usize, pub v2: usize, pub offset: Fixed, pub angle: Angle, pub sidedef: usize, pub linedef: usize, pub frontsector: usize, pub backsector: Option<usize> }
#[derive(Clone, Default, Debug)]
pub struct Subsector { pub sector: usize, pub numlines: usize, pub firstline: usize }
#[derive(Clone, Default, Debug)]
pub struct Node { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed, pub bbox: [[Fixed; 4]; 2], pub children: [u16; 2] }

pub const ST_HORIZONTAL: i32 = 0;
pub const ST_VERTICAL: i32 = 1;
pub const ST_POSITIVE: i32 = 2;
pub const ST_NEGATIVE: i32 = 3;

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Copy, Debug)]
pub struct Intercept { pub frac: Fixed, pub isaline: bool, pub d: usize }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundOrigin { None, Mobj(usize), Sector(usize), Button(usize) }

#[derive(Clone, Copy, Default, Debug)]
pub struct Button { pub line: Option<usize>, pub where_: i32, pub btexture: i32, pub btimer: i32, pub soundorg: Option<usize> }

#[derive(Clone, Copy, Default, Debug)]
pub struct Anim { pub istexture: bool, pub picnum: i32, pub basepic: i32, pub numpics: i32, pub speed: i32 }

#[derive(Clone, Default, Debug)]
pub struct WbPlayer { pub in_: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4] }
#[derive(Clone, Default, Debug)]
pub struct WbStart {
    pub epsd: i32, pub didsecret: bool, pub last: i32, pub next: i32,
    pub maxkills: i32, pub maxitems: i32, pub maxsecret: i32, pub maxfrags: i32,
    pub partime: i32, pub pnum: usize, pub plyr: [WbPlayer; 4],
}

#[derive(Default)]
pub struct Game {
    pub wad: Wad,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub gfx: crate::gfx::Gfx,

    // version
    pub gamemode: GameMode,
    pub gamemission: GameMission,
    pub gameversion: i32,
    pub pars: [[i32; 10]; 4],
    pub cpars: [i32; 32],
    pub strings: std::collections::HashMap<String, String>,

    // game globals
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub d_skill: i32, pub d_episode: i32, pub d_map: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool, pub fastparm: bool, pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool, pub netdemo: bool,
    pub playeringame: [bool; MAXPLAYERS],
    pub players: [Player; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gametic: i32,
    pub leveltime: i32,
    pub levelstarttic: i32,
    pub paused: bool,
    pub usergame: bool,
    pub demoplayback: bool,
    pub singledemo: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub menuactive: bool,
    pub secretexit: bool,
    pub totalkills: i32, pub totalitems: i32, pub totalsecret: i32,
    pub wminfo: WbStart,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub wipegamestate: i32,
    pub precache: bool,
    pub quit: bool,

    // demo
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub defdemoname: String,

    // rng
    pub rndindex: i32,
    pub prndindex: i32,

    // level data
    pub vertexes: Vec<(Fixed, Fixed)>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: Fixed, pub bmaporgy: Fixed,
    pub bmapwidth: i32, pub bmapheight: i32,
    pub blocklinks: Vec<Option<usize>>,
    pub rejectmatrix: Vec<u8>,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,

    // objects
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub thinker_order: Vec<usize>,
    pub validcount: i32,

    // collision globals
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: Fixed, pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed, pub tmceilingz: Fixed, pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub floatok: bool,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub opentop: Fixed, pub openbottom: Fixed, pub openrange: Fixed, pub lowfloor: Fixed,
    pub linetarget: Option<usize>,
    pub shootthing: usize,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub attackrange: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed, pub bottomslope: Fixed,
    pub trace: DivLine,
    pub intercepts: Vec<Intercept>,
    pub earlyout: bool,
    pub bulletslope: Fixed,
    pub crushchange: i32,
    pub nofit: i32,
    pub bombspot: usize, pub bombsource: Option<usize>, pub bombdamage: i32,
    pub usething: usize,
    // slide
    pub bestslidefrac: Fixed, pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>, pub secondslideline: Option<usize>,
    pub slidemo: usize,
    pub tmxmove: Fixed, pub tmymove: Fixed,
    // sight
    pub sightzstart: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed, pub t2y: Fixed,
    // sound propagation
    pub soundtarget: Option<usize>,
    // ai
    pub corpsehit: usize,
    pub vileobj: usize,
    pub viletryx: Fixed, pub viletryy: Fixed,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: i32,
    pub onground: bool,

    // specials
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<usize>,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub switchlist: Vec<i32>,
    pub numswitches: usize,
    pub anims: Vec<Anim>,
    pub itemrespawnque: Vec<MapThing>,
    pub itemrespawntime: Vec<i32>,
    pub iquehead: usize, pub iquetail: usize,
    pub bodyque: [usize; BODYQUESIZE],
    pub bodyqueslot: usize,

    // ui state that affects flow
    pub wi: crate::wi::WiState,
    pub fin: crate::finale::FinaleState,
    pub st: crate::st::StState,
    pub hu: crate::hu::HuState,
    pub am: crate::am::AmState,
    pub cheats: crate::st::Cheats,
    pub mn: crate::menu::MenuState,
    pub input: crate::input::InputState,
    pub sound: crate::sound::SoundState,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    pub nodrawers: bool,
    pub netcmds: [TicCmd; MAXPLAYERS],
    pub demorecording: bool,
    pub demorecord_name: String,
    pub avg_parm: bool,
    pub timer_parm: Option<i32>,
}

impl Game {
    // ---------------- RNG ----------------
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex as usize] as i32
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex as usize] as i32
    }
    pub fn m_clear_random(&mut self) { self.rndindex = 0; self.prndindex = 0; }
    /// (P_Random() - P_Random()), left operand first
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }

    // ---------------- thinkers ----------------
    pub fn init_thinkers(&mut self) {
        self.thinkers.clear();
        self.thinker_order.clear();
    }
    pub fn add_thinker(&mut self, kind: ThinkerKind) -> usize {
        let id = self.thinkers.len();
        self.thinkers.push(Thinker { kind, func: ThinkFunc::Active });
        self.thinker_order.push(id);
        id
    }
    pub fn remove_thinker(&mut self, id: usize) {
        self.thinkers[id].func = ThinkFunc::Removed;
        if let ThinkerKind::Mobj(m) = self.thinkers[id].kind { self.mobjs[m].removed = true; }
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinker_order.len() {
            let id = self.thinker_order[i];
            match self.thinkers[id].func {
                ThinkFunc::Removed => {}
                ThinkFunc::Null => {}
                ThinkFunc::Active => self.run_thinker(id),
            }
            i += 1;
        }
        let th = &self.thinkers;
        self.thinker_order.retain(|&id| th[id].func != ThinkFunc::Removed);
    }

    fn run_thinker(&mut self, id: usize) {
        match self.thinkers[id].kind {
            ThinkerKind::Mobj(m) => self.mobj_thinker(m),
            ThinkerKind::Door(_) => self.t_vertical_door(id),
            ThinkerKind::Floor(_) => self.t_move_floor(id),
            ThinkerKind::Ceiling(_) => self.t_move_ceiling(id),
            ThinkerKind::Plat(_) => self.t_plat_raise(id),
            ThinkerKind::Flash(_) => self.t_light_flash(id),
            ThinkerKind::Strobe(_) => self.t_strobe_flash(id),
            ThinkerKind::Glow(_) => self.t_glow(id),
            ThinkerKind::Fire(_) => self.t_fire_flicker(id),
        }
    }

    /// Iterate live mobjs in thinker order (snapshot).
    pub fn mobj_list(&self) -> Vec<usize> {
        let mut v = Vec::new();
        for &id in &self.thinker_order {
            let t = &self.thinkers[id];
            if t.func == ThinkFunc::Removed { continue; }
            if let ThinkerKind::Mobj(m) = t.kind { v.push(m); }
        }
        v
    }

    #[inline]
    pub fn mobj_alive(&self, m: usize) -> bool { !self.mobjs[m].removed }

    #[inline] pub fn sector_of(&self, m: usize) -> usize { self.subsectors[self.mobjs[m].subsector].sector }
    #[inline] pub fn info(&self, m: usize) -> &MobjInfo { &self.mobjinfo[self.mobjs[m].type_ as usize] }
    #[inline] pub fn vx(&self, v: usize) -> Fixed { self.vertexes[v].0 }
    #[inline] pub fn vy(&self, v: usize) -> Fixed { self.vertexes[v].1 }
    #[inline] pub fn sector_line(&self, sec: usize, i: usize) -> usize { self.linebuffer[self.sectors[sec].lines_start + i] }

    pub fn text(&self, key: &str) -> String {
        self.strings.get(key).cloned().unwrap_or_else(|| crate::strings::default_string(key).to_string())
    }

    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        self.s_start_sound(origin, sfx);
    }
    pub fn mobj_sound(&mut self, m: usize, sfx: i32) { self.s_start_sound(SoundOrigin::Mobj(m), sfx); }
}
