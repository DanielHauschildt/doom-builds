//! The whole state of the program and the game flow (spec chapters 01 and 12).
use crate::fixed::*;
use crate::specials::*;
use crate::tables::*;
use crate::wad::*;
use std::collections::{HashMap, VecDeque};

pub type Id = u32;

// Versions in the order of chapter 16.
pub const V15: i32 = 2;
pub const V1666: i32 = 3;
pub const V17: i32 = 4;
pub const V18: i32 = 5;
pub const V19: i32 = 6;
pub const VULT: i32 = 8;
pub const VFINAL: i32 = 9;
pub const VFINAL2: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition { Shareware, Registered, Retail, Commercial }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission { Doom, Doom2, Tnt, Plutonia }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase { Level, Intermission, Finale, Demo }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pending { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Life { #[default] Alive, Dead, Reborn }

#[derive(Clone, Copy, Default, Debug)]
pub struct Cmd { pub forward: i8, pub side: i8, pub turn: i16, pub consistency: u8, pub chat: u8, pub buttons: u8 }

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const PW_INVUL: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVIS: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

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

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp { pub state: Option<usize>, pub tics: i32, pub sx: i32, pub sy: i32 }

#[derive(Clone, Default, Debug)]
pub struct Player {
    pub mo: Option<Id>,
    pub life: Life,
    pub cmd: Cmd,
    pub viewz: i32,
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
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
    pub attacker: Option<Id>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub typ: i16, pub options: i16 }

#[derive(Clone, Debug)]
pub struct Mobj {
    pub typ: usize,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub angle: u32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub health: i32,
    pub state: usize,
    pub tics: i32,
    pub sprite: i32,
    pub frame: i32,
    pub flags: u32,
    pub movedir: i32,
    pub movecount: i32,
    pub reactiontime: i32,
    pub threshold: i32,
    pub lastlook: i32,
    pub target: Option<Id>,
    pub tracer: Option<Id>,
    pub player: Option<usize>,
    pub spawnpoint: MapThing,
    pub sector: usize,
    pub snext: Option<Id>,
    pub sprev: Option<Id>,
    pub bnext: Option<Id>,
    pub bprev: Option<Id>,
    pub removed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slope { Horizontal, Vertical, Positive, Negative }
#[derive(Clone, Debug)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i16,
    pub tag: i16,
    pub side: [i32; 2],
    /// top, bottom, left, right
    pub bbox: [i32; 4],
    pub slope: Slope,
    pub front: usize,
    pub back: Option<usize>,
    pub valid: i32,
}
#[derive(Clone, Debug)]
pub struct Side { pub xoff: i32, pub yoff: i32, pub top: i32, pub bottom: i32, pub mid: i32, pub sector: usize }
#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floor: i32,
    pub ceil: i32,
    pub floorpic: i32,
    pub ceilpic: i32,
    pub light: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: Option<Id>,
    pub valid: i32,
    pub blockbox: [i32; 4],
    pub sx: i32,
    pub sy: i32,
    pub things: Option<Id>,
    pub mover: Option<usize>,
    pub lines: Vec<usize>,
    /// start of this sector's lines in the one long list
    pub lstart: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Subsector { pub sector: usize, pub num: usize, pub first: usize }
#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: i32,
    pub angle: u32,
    pub side: usize,
    pub line: usize,
    pub front: usize,
    pub back: Option<usize>,
}
#[derive(Clone, Copy, Debug)]
pub struct Node { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32, pub bbox: [[i32; 4]; 2], pub child: [u16; 2] }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thinker { Mobj(Id), Mover(usize) }

#[derive(Clone, Copy, Debug)]
pub struct Intercept { pub frac: i32, pub line: bool, pub id: u32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Divline { pub x: i32, pub y: i32, pub dx: i32, pub dy: i32 }

#[derive(Clone, Debug, Default)]
pub struct Button { pub line: usize, pub place: i32, pub tex: i32, pub timer: i32, pub sector: Option<usize> }

#[derive(Clone, Default)]
pub struct Params {
    pub respawn: bool,
    pub fast: bool,
    pub nomonsters: bool,
    pub solonet: bool,
    pub nodraw: bool,
    pub devparm: bool,
    pub timer: i32,
    pub shorttics: bool,
    pub savedir: String,
    pub pitchshift: bool,
}

pub struct Game {
    pub wad: Wad,
    pub edition: Edition,
    pub mission: Mission,
    pub version: i32,
    pub states: Vec<State>,
    pub infos: Vec<Info>,
    pub weapons: Vec<Weapon>,
    pub texts: HashMap<&'static str, String>,
    pub deh_extra: HashMap<String, String>,
    pub cheats: crate::cheat::Cheats,
    pub params: Params,
    pub tex: crate::textures::Textures,

    pub rndindex: u8,
    pub mrndindex: u8,
    pub gametic: i32,
    pub leveltime: i32,
    pub phase: Phase,
    pub pending: Pending,
    pub paused: bool,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub ingame: [bool; 4],
    pub players: [Player; 4],
    pub usergame: bool,
    pub demoplayback: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub demorecording: bool,
    pub demoname: String,
    pub demo: Vec<u8>,
    pub demopos: usize,
    pub demo_ended: bool,
    pub quit: bool,
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,
    pub respawnmonsters: bool,
    pub secretexit: bool,
    pub viewactive: bool,
    pub wipe_force: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub next_map: i32,
    pub levelstarttic: i32,
    pub skytexture: i32,
    pub turbodetected: [bool; 4],
    pub saveslot: i32,
    pub savedesc: String,

    // level
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    /// the last entry is the made-up sector; `nsec` excludes it
    pub sectors: Vec<Sector>,
    pub nsec: usize,
    pub longlines: Vec<usize>,
    pub subsectors: Vec<Subsector>,
    pub segs: Vec<Seg>,
    pub nodes: Vec<Node>,
    pub vertices: Vec<Vertex>,
    pub blockmap: Vec<i16>,
    pub bmapw: i32,
    pub bmaph: i32,
    pub borgx: i32,
    pub borgy: i32,
    pub blocklinks: Vec<Option<Id>>,
    pub reject: Vec<u8>,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Mover>,
    pub order: Vec<Thinker>,
    pub validcount: i32,
    pub dmstarts: Vec<MapThing>,
    pub playerstarts: [MapThing; 4],
    pub startset: [bool; 4],
    pub startever: [bool; 4],
    pub bodyque: Vec<Id>,
    pub respawnque: VecDeque<(MapThing, i32)>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttons: [Button; 16],
    pub scrollers: Vec<usize>,
    pub leveltimer: i32,

    // results that outlive a rule (chapter 05 section 0.2)
    pub tmthing: Option<Id>,
    pub tmflags: u32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: [i32; 4],
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub attackrange: i32,
    pub linetarget: Option<Id>,
    pub crushchange: bool,
    pub nofit: bool,
    pub onground: bool,
    pub bulletslope: i32,
    pub trace: Divline,
    pub intercepts: Vec<Intercept>,
    pub shootthing: Option<Id>,
    pub shootz: i32,
    pub la_damage: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    pub slidemo: Id,
    pub bestslidefrac: i32,
    pub bestslideline: usize,
    pub soundtarget: Option<Id>,
    pub braintargets: Vec<Id>,
    pub braintargeton: usize,
    pub braineasy: bool,
    pub sightzstart: i32,
    pub t2x: i32,
    pub t2y: i32,

    // display side
    pub screen: Vec<u8>,
    pub palette: usize,
    pub rend: Option<Box<crate::render::Renderer>>,
    pub st: crate::status::Status,
    pub hu: crate::hud::Hud,
    pub am: crate::automap::Automap,
    pub wi: crate::intermission::Inter,
    pub fin: crate::finale::Finale,
    pub menu: crate::menu::Menu,
    pub snd: crate::sound::Sound,
    pub disp: crate::display::Display,
    pub input: crate::input::Input,
    pub cfg: crate::config::Config,
}

impl Game {
    // ---- random numbers ----
    #[inline]
    pub fn rnd(&mut self) -> i32 {
        self.rndindex = self.rndindex.wrapping_add(1);
        RANDOM[self.rndindex as usize] as i32
    }
    #[inline]
    pub fn mrnd(&mut self) -> i32 {
        self.mrndindex = self.mrndindex.wrapping_add(1);
        RANDOM[self.mrndindex as usize] as i32
    }
    /// first draw minus second
    #[inline]
    pub fn subrnd(&mut self) -> i32 {
        let a = self.rnd();
        a - self.rnd()
    }
    pub fn txt(&self, key: &str) -> String {
        match self.texts.get(key) {
            Some(t) => t.clone(),
            None => crate::fatal(&format!("unknown text '{}'", key)),
        }
    }
    pub fn msg(&mut self, p: usize, key: &str) {
        self.players[p].message = Some(self.txt(key));
    }
    #[inline]
    pub fn m(&self, i: Id) -> &Mobj {
        &self.mobjs[i as usize]
    }
    #[inline]
    pub fn mm(&mut self, i: Id) -> &mut Mobj {
        &mut self.mobjs[i as usize]
    }
    #[inline]
    pub fn info(&self, i: Id) -> &Info {
        &self.infos[self.mobjs[i as usize].typ]
    }
    pub fn commercial(&self) -> bool {
        self.edition == Edition::Commercial
    }

    // ---- starting games ----
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.resume_music();
        }
        let skill = skill.min(4);
        let mut episode = episode;
        if self.version >= VULT {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if episode > 1 && self.edition == Edition::Shareware {
            episode = 1;
        }
        let mut map = map.max(1);
        if map > 9 && !self.commercial() {
            map = 9;
        }
        self.rndindex = 0;
        self.mrndindex = 0;
        self.respawnmonsters = skill == 4 || self.params.respawn;
        if self.params.fast || (skill == 4 && self.skill != 4) {
            for i in 477..=489 {
                self.states[i].tics >>= 1;
            }
            for t in [MT_BARON_SHOT, MT_CACODEMON_SHOT, MT_IMP_SHOT] {
                self.infos[t].speed = 20 * FRACUNIT;
            }
        } else if skill != 4 && self.skill == 4 {
            for i in 477..=489 {
                self.states[i].tics = self.states[i].tics.wrapping_shl(1);
            }
            self.infos[MT_BARON_SHOT].speed = 15 * FRACUNIT;
            self.infos[MT_CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.infos[MT_IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() {
            p.life = Life::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        if self.am.active {
            self.am.active = false;
            self.am.pending_exit = true;
        }
        self.viewactive = true;
        self.episode = episode;
        self.map = map;
        self.skill = skill;
        self.choose_sky();
        self.do_load_level();
    }

    pub fn choose_sky(&mut self) {
        let name = if self.commercial() {
            if self.map < 12 { "SKY1" } else if self.map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match self.episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.tex.texture_num(name.as_bytes());
    }

    pub fn do_load_level(&mut self) {
        if self.version == VFINAL2 && self.commercial() {
            self.choose_sky();
        }
        self.levelstarttic = self.gametic;
        self.wipe_force = true;
        self.phase = Phase::Level;
        for i in 0..4 {
            self.turbodetected[i] = false;
            if self.ingame[i] && self.players[i].life == Life::Dead {
                self.players[i].life = Life::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.pending = Pending::Nothing;
        self.input.clear();
        self.paused = false;
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.ingame = [true, false, false, false];
        self.params.respawn = false;
        self.params.fast = false;
        self.params.nomonsters = false;
        self.consoleplayer = 0;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.pending = Pending::Nothing;
    }
    pub fn defered_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = ep;
        self.d_map = map;
        self.pending = Pending::NewGame;
    }

    // ---- recordings ----
    pub fn version_number(&self) -> u8 {
        match self.version {
            V1666 => 106,
            V17 => 107,
            V18 => 108,
            _ => 109,
        }
    }
    fn do_play_demo(&mut self) {
        let name = self.demoname.clone();
        let l = self.wad.get(&name);
        self.demo = self.wad.data(l).to_vec();
        self.pending = Pending::Nothing;
        let d = &self.demo;
        let v = d.first().copied().unwrap_or(0);
        if v != self.version_number() {
            crate::fatal(&format!(
                "Demo is from a different game version!\n(read {}, should be {})",
                v,
                self.version_number()
            ));
        }
        if d.len() < 13 {
            crate::fatal("Demo header is incomplete");
        }
        let h: Vec<u8> = d[..13].to_vec();
        self.deathmatch = h[4] as i32;
        self.params.respawn = h[5] != 0;
        self.params.fast = h[6] != 0;
        self.params.nomonsters = h[7] != 0;
        self.consoleplayer = (h[8] & 3) as usize;
        for i in 0..4 {
            self.ingame[i] = h[9 + i] != 0;
        }
        self.demopos = 13;
        if self.ingame[1] || self.params.solonet {
            self.netgame = true;
        }
        self.init_new(h[1] as i32, h[2] as i32, h[3] as i32);
        self.usergame = false;
        self.demoplayback = true;
    }

    /// Returns false when the end marker was read.
    fn read_demo_cmd(&mut self, i: usize) -> bool {
        let p = self.demopos;
        let end = match self.demo.get(p) {
            None => true,
            Some(&b) => b == 0x80 || p + 4 > self.demo.len(),
        };
        if end {
            self.check_demo_status();
            return false;
        }
        let d = [self.demo[p], self.demo[p + 1], self.demo[p + 2], self.demo[p + 3]];
        self.demopos += 4;
        let c = &mut self.players[i].cmd;
        c.forward = d[0] as i8;
        c.side = d[1] as i8;
        c.turn = ((d[2] as u16) << 8) as i16;
        c.buttons = d[3];
        true
    }

    pub fn begin_recording(&mut self, name: &str, maxsize: usize) {
        self.demorecording = true;
        self.usergame = false;
        let hdr = [
            self.version_number(),
            self.skill as u8,
            self.episode as u8,
            self.map as u8,
            self.deathmatch as u8,
            self.params.respawn as u8,
            self.params.fast as u8,
            self.params.nomonsters as u8,
            self.consoleplayer as u8,
            self.ingame[0] as u8,
            self.ingame[1] as u8,
            self.ingame[2] as u8,
            self.ingame[3] as u8,
        ];
        self.usergame = true;
        crate::record_start(name, maxsize, &hdr);
    }
    fn write_demo_cmd(&mut self, i: usize) {
        if self.input.key_down(self.cfg.key("key_demo_quit")) {
            self.check_demo_status();
            return;
        }
        let c = &mut self.players[i].cmd;
        if c.forward == -128 || !crate::record_cmd(&[c.forward as u8, c.side as u8, (c.turn as u16 >> 8) as u8, c.buttons]) {
            self.check_demo_status();
            return;
        }
        let c = &mut self.players[i].cmd;
        c.turn = (c.turn as u16 & 0xff00) as i16;
    }

    pub fn check_demo_status(&mut self) {
        if self.demoplayback {
            self.demo_ended = true;
            if self.timingdemo {
                self.quit = true;
                return;
            }
            self.demoplayback = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.ingame = [true, false, false, false];
            self.params.respawn = false;
            self.params.fast = false;
            self.params.nomonsters = false;
            self.consoleplayer = 0;
            if self.singledemo {
                self.quit = true;
            } else {
                self.advancedemo = true;
            }
        } else if self.demorecording {
            self.demorecording = false;
            crate::record_finish();
            self.quit = true;
        }
    }

    // ---- title loop ----
    fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].life = Life::Alive;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.pending = Pending::Nothing;
        let steps = if self.version == VULT || self.version == VFINAL { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        let com = self.commercial();
        match self.demosequence {
            0 => {
                self.pagetic = if com { 385 } else { 170 };
                self.phase = Phase::Demo;
                self.pagename = "TITLEPIC";
                self.start_music(if com { MUS_DM2TTL } else { MUS_INTRO }, false);
            }
            2 => {
                self.pagetic = 200;
                self.phase = Phase::Demo;
                self.pagename = "CREDIT";
            }
            4 => {
                self.phase = Phase::Demo;
                if com {
                    self.pagetic = 385;
                    self.pagename = "TITLEPIC";
                    self.start_music(MUS_DM2TTL, false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= VULT { "CREDIT" } else { "HELP2" };
                }
            }
            n => {
                self.demoname = ["", "DEMO1", "", "DEMO2", "", "DEMO3", "DEMO4"][n as usize].to_string();
                self.pending = Pending::PlayDemo;
            }
        }
    }
    pub fn start_title(&mut self) {
        self.pending = Pending::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    // ---- one tic ----
    /// Runs one complete tic. `local` is the command made for the local player.
    /// Returns false if the end marker of a single demo was read in it.
    pub fn run_tic(&mut self, local: Cmd) -> bool {
        self.demo_ended = false;
        if self.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..4 {
            if self.ingame[i] && self.players[i].life == Life::Reborn {
                self.do_reborn(i);
            }
        }
        while self.pending != Pending::Nothing {
            match self.pending {
                Pending::LoadLevel => self.do_load_level(),
                Pending::NewGame => self.do_new_game(),
                Pending::LoadGame => self.do_load_game(),
                Pending::SaveGame => self.do_save_game(),
                Pending::PlayDemo => self.do_play_demo(),
                Pending::Completed => self.do_completed(),
                Pending::Victory => self.start_finale(),
                Pending::WorldDone => self.do_world_done(),
                Pending::Screenshot => {
                    self.screenshot();
                    let c = self.consoleplayer;
                    self.msg(c, "screenshot");
                    self.pending = Pending::Nothing;
                }
                Pending::Nothing => {}
            }
            if self.quit {
                return false;
            }
        }
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            let keep = self.players[i].cmd;
            let mut cmd = if i == self.consoleplayer { local } else { Cmd::default() };
            if self.demoplayback {
                cmd.forward = keep.forward;
                cmd.side = keep.side;
                cmd.turn = keep.turn;
                cmd.buttons = keep.buttons;
            }
            self.players[i].cmd = cmd;
            if self.demoplayback && !self.read_demo_cmd(i) {
                if self.quit {
                    return false;
                }
                self.players[i].cmd = if i == 0 { local } else { Cmd::default() };
            }
            if self.demorecording {
                self.write_demo_cmd(i);
                if self.quit {
                    return false;
                }
            }
            if self.players[i].cmd.forward as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if (self.gametic & 31) == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                let who = self.txt(["chat player 0", "chat player 1", "chat player 2", "chat player 3"][i]);
                let t = self.txt("turbo").replacen("%s", &who, 1);
                self.players[self.consoleplayer].message = Some(t);
                self.turbodetected[i] = false;
            }
        }
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        if self.paused { self.pause_music() } else { self.resume_music() }
                    }
                    2 => {
                        if self.savedesc.is_empty() {
                            self.savedesc = self.txt("save name in network game");
                        }
                        self.saveslot = ((b >> 2) & 7) as i32;
                        self.pending = Pending::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.phase {
            Phase::Level => {
                self.level_tic();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            Phase::Intermission => self.wi_ticker(),
            Phase::Finale => self.f_ticker(),
            Phase::Demo => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
        self.gametic = self.gametic.wrapping_add(1);
        true
    }

    fn level_tic(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menu.active && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..4 {
            if self.ingame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime = self.leveltime.wrapping_add(1);
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.order.len() {
            match self.order[i] {
                Thinker::Mobj(m) => {
                    if !self.mobjs[m as usize].removed {
                        self.mobj_think(m);
                    }
                }
                Thinker::Mover(m) => {
                    if !self.movers[m].removed {
                        self.mover_think(m);
                    }
                }
            }
            i += 1;
        }
        let (mobjs, movers) = (&self.mobjs, &self.movers);
        self.order.retain(|t| match *t {
            Thinker::Mobj(m) => !mobjs[m as usize].removed,
            Thinker::Mover(m) => !movers[m].removed,
        });
    }

    // ---- lives ----
    fn do_reborn(&mut self, i: usize) {
        if !self.netgame {
            self.pending = Pending::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[i].mo {
            self.mm(mo).player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn(i, false);
            return;
        }
        let own = self.playerstarts[i];
        if self.check_spot(i, own) {
            self.spawn_player(i, own);
            return;
        }
        for k in 0..4 {
            let s = self.playerstarts[k];
            if self.check_spot(i, s) {
                self.spawn_player(i, s);
                return;
            }
        }
        self.spawn_player(i, own);
    }

    pub fn deathmatch_spawn(&mut self, i: usize, loading: bool) {
        let n = self.dmstarts.len() as i32;
        if n < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", n));
        }
        for _ in 0..20 {
            let k = (self.rnd() % n) as usize;
            let s = self.dmstarts[k];
            if self.check_spot(i, s) {
                self.spawn_player(i, s);
                return;
            }
        }
        if self.startever[i] {
            let s = self.playerstarts[i];
            self.spawn_player(i, s);
        } else if loading {
            crate::fatal("no player start for deathmatch");
        }
    }

    fn check_spot(&mut self, p: usize, s: MapThing) -> bool {
        let (x, y) = ((s.x as i32) << 16, (s.y as i32) << 16);
        let mo = match self.players[p].mo {
            None => {
                for i in 0..p {
                    if !self.ingame[i] {
                        continue;
                    }
                    if let Some(m) = self.players[i].mo {
                        if self.m(m).x == x && self.m(m).y == y {
                            return false;
                        }
                    }
                }
                return true;
            }
            Some(m) => m,
        };
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyque.len() >= 32 {
            let old = self.bodyque[self.bodyque.len() - 32];
            self.remove_mobj(old);
        }
        self.bodyque.push(mo);
        let sec = self.sector_at(x, y);
        let shift: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let (sx, sy) = shift[(map_angle(s.angle) >> 29) as usize];
        let fz = self.sectors[sec].floor;
        let fog = self.spawn_mobj(x.wrapping_add(sx), y.wrapping_add(sy), fz, MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.sound_mobj(fog, SFX_TELEPT);
        }
        true
    }

    /// Starting values of a player who waited to be reborn.
    pub fn player_reborn(&mut self, i: usize) {
        let o = &self.players[i];
        let mut p = Player {
            frags: o.frags,
            killcount: o.killcount,
            itemcount: o.itemcount,
            secretcount: o.secretcount,
            mo: o.mo,
            ..Default::default()
        };
        p.usedown = true;
        p.attackdown = true;
        p.life = Life::Alive;
        p.health = 100;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[0] = 50;
        p.maxammo = [200, 50, 300, 50];
        self.players[i] = p;
    }

    // ---- finishing levels ----
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.pending = Pending::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.find("MAP31").is_none());
        self.pending = Pending::Completed;
    }

    fn do_completed(&mut self) {
        self.pending = Pending::Nothing;
        for i in 0..4 {
            if self.ingame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                if let Some(m) = p.mo {
                    self.mm(m).flags &= !MF_SHADOWED;
                }
            }
        }
        if self.am.active {
            self.am_stop();
        }
        self.viewactive = false;
        self.st_level_end();
        if !self.commercial() {
            if self.map == 8 {
                self.pending = Pending::Victory;
                return;
            }
            if self.map == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        // next map, counted from 0
        if self.commercial() {
            if self.secretexit {
                match self.map {
                    15 => self.next_map = 30,
                    31 => self.next_map = 31,
                    _ => {}
                }
            } else {
                match self.map {
                    31 | 32 => self.next_map = 15,
                    _ => self.next_map = self.map,
                }
            }
        } else if self.secretexit {
            self.next_map = 8;
        } else if self.map == 9 {
            match self.episode {
                1 => self.next_map = 3,
                2 => self.next_map = 5,
                3 => self.next_map = 6,
                4 => self.next_map = 2,
                _ => {}
            }
        } else {
            self.next_map = self.map;
        }
        self.phase = Phase::Intermission;
        self.wi_start();
    }

    /// The intermission is over.
    pub fn world_done(&mut self) {
        self.pending = Pending::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.commercial() {
            let text = match self.map {
                6 | 11 | 20 | 30 => true,
                15 | 31 => self.secretexit,
                _ => false,
            };
            if text {
                self.start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.phase = Phase::Level;
        self.map = self.next_map + 1;
        self.do_load_level();
        self.pending = Pending::Nothing;
        self.viewactive = true;
    }

    // ---- objects in the list ----
    pub fn live_mobjs(&self) -> Vec<Id> {
        self.order
            .iter()
            .filter_map(|t| match *t {
                Thinker::Mobj(m) if !self.mobjs[m as usize].removed => Some(m),
                _ => None,
            })
            .collect()
    }
}
