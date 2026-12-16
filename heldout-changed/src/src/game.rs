//! The game state and everything that flows between levels (chapters 01, 12)
use crate::data::*;
use crate::fatal;
use crate::video::Video;
use crate::wad::*;

pub const NONE: i32 = -1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Level,
    Intermission,
    Finale,
    Title,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Action {
    Nothing,
    LoadLevel,
    NewGame(i32, i32, i32),
    LoadGame(String),
    SaveGame(i32, String),
    PlayDemo(String),
    Completed,
    Victory,
    WorldDone,
    Screenshot,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition {
    Shareware,
    Registered,
    Retail,
    Commercial,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plut,
}
/// Where a sound comes from (chapter 11)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Org {
    Nowhere,
    Mobj(i32),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Cmd {
    pub forward: i8,
    pub side: i8,
    pub turn: i16,
    pub consistancy: u8,
    pub chat: u8,
    pub buttons: u8,
}
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp {
    /// 0: empty
    pub state: i32,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Life {
    #[default]
    Live,
    Dead,
    Reborn,
}
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;
pub const PW_INVUL: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVIS: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

#[derive(Clone, Debug)]
pub struct Player {
    pub mo: i32,
    pub life: Life,
    pub cmd: Cmd,
    pub viewz: i32,
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32,
    pub health: i32,
    pub armor: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub ready: i32,
    pub pending: i32,
    pub owned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psp: [Psp; 2],
    pub didsecret: bool,
}
impl Default for Player {
    fn default() -> Self {
        Player {
            mo: NONE,
            life: Life::Live,
            cmd: Cmd::default(),
            viewz: 0,
            viewheight: 0,
            deltaviewheight: 0,
            bob: 0,
            health: 0,
            armor: 0,
            armortype: 0,
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
            ready: 0,
            pending: 0,
            owned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: false,
            usedown: false,
            cheats: 0,
            refire: 0,
            kills: 0,
            items: 0,
            secrets: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: NONE,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psp: [Psp::default(); 2],
            didsecret: false,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}
#[derive(Clone, Debug)]
pub struct Mobj {
    pub removed: bool,
    pub typ: i32,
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
    pub state: i32,
    pub tics: i32,
    pub sprite: i32,
    pub frame: i32,
    pub flags: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub reaction: i32,
    pub threshold: i32,
    pub lastlook: i32,
    pub target: i32,
    pub tracer: i32,
    pub player: i32,
    pub spawnpoint: MapThing,
    pub snext: i32,
    pub sprev: i32,
    pub bnext: i32,
    pub bprev: i32,
    pub subsector: usize,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MK {
    #[default]
    None,
    Door,
    Floor,
    Ceiling,
    Plat,
    Flash,
    Strobe,
    Glow,
    Fire,
}
/// Every mover; the fields used depend on the kind (chapter 08, 14)
#[derive(Clone, Copy, Default, Debug)]
pub struct Mover {
    pub kind: MK,
    pub alive: bool,
    pub paused: bool,
    pub typ: i32,
    pub sector: usize,
    pub speed: i32,
    pub dir: i32,
    pub olddir: i32,
    pub tag: i32,
    pub low: i32,
    pub high: i32,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub dest: i32,
    pub bright: i32,
    pub dark: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Clone, Copy, Debug)]
pub enum Thinker {
    Obj(usize),
    Mov(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Line {
    pub v1: (i32, i32),
    pub v2: (i32, i32),
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sides: [i32; 2],
    /// top, bottom, left, right
    pub bbox: [i32; 4],
    pub slope: i32,
    pub front: i32,
    pub back: i32,
    pub valid: u32,
}
pub const ST_HORIZ: i32 = 0;
pub const ST_VERT: i32 = 1;
pub const ST_POS: i32 = 2;
pub const ST_NEG: i32 = 3;
pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;
#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub xoff: i32,
    pub yoff: i32,
    pub top: i32,
    pub bottom: i32,
    pub mid: i32,
    pub sector: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floor: i32,
    pub ceil: i32,
    pub floorpic: i32,
    pub ceilpic: i32,
    pub light: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: i32,
    pub soundorg: (i32, i32),
    pub blockbox: [i32; 4],
    pub valid: u32,
    pub things: i32,
    pub mover: i32,
    /// its part of the long list of lines
    pub first: usize,
    pub count: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub v1: (i32, i32),
    pub v2: (i32, i32),
    pub angle: u32,
    pub offset: i32,
    pub line: usize,
    pub sidedef: usize,
    pub front: usize,
    pub back: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub num: usize,
    pub first: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    pub bbox: [[i32; 4]; 2],
    pub child: [u32; 2],
}
#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<(i32, i32)>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    /// one made-up sector more than the map has (chapter 03 §2.5)
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub seclines: Vec<usize>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i32>,
    pub bmorgx: i32,
    pub bmorgy: i32,
    pub bmwidth: i32,
    pub bmheight: i32,
    pub blocklinks: Vec<i32>,
    pub linespecials: Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: i32,
    pub part: usize,
    pub tex: i32,
    pub timer: i32,
    pub org: i32,
}

pub struct Options {
    pub nomonsters: bool,
    pub respawn: bool,
    pub fast: bool,
    pub solonet: bool,
    pub nodraw: bool,
    pub devparm: bool,
    pub timelimit: i32,
    pub turbo: i32,
    pub savedir: String,
    pub record: Option<String>,
    pub maxdemo: usize,
    pub playdemo: Option<String>,
    pub singledemo: bool,
    pub has_pwad: bool,
    /// version number in recordings
    pub demover: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: i32,
    pub line: bool,
    pub idx: usize,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Wbp {
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub time: i32,
    pub frags: [i32; 4],
}
#[derive(Default, Clone, Debug)]
pub struct Wbs {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [Wbp; 4],
}

pub struct Game {
    pub wad: Wad,
    pub d: Data,
    pub opt: Options,
    pub edition: Edition,
    pub mission: Mission,
    /// version "The Ultimate Doom" (otherwise 1.9)
    pub ultimate: bool,

    // flow
    pub action: Action,
    pub phase: Phase,
    pub skill: i32,
    pub respawnmonsters: bool,
    pub episode: i32,
    pub map: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub playeringame: [bool; 4],
    pub players: Vec<Player>,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub bar_player: usize,
    pub gametic: i32,
    pub leveltime: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub paused: bool,
    pub menuactive: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub nomonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub secretexit: bool,
    pub wbs: Wbs,
    pub wipe_level: bool,
    pub quit: bool,
    pub turbodetected: [bool; 4],
    pub skytexture: i32,

    // demo
    pub demoplayback: bool,
    pub demorecording: bool,
    pub demo: Vec<u8>,
    pub demo_p: usize,
    pub title: Option<usize>,
    pub title_wait: i32,
    pub page: String,
    pub advancedemo: bool,
    pub localcmds: std::collections::VecDeque<Cmd>,

    // random
    pub prnd: u8,
    pub mrnd: u8,

    // level
    pub l: Level,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Mover>,
    pub thinkers: Vec<Thinker>,
    pub activeceilings: [i32; 30],
    pub activeplats: [i32; 30],
    pub buttons: [Button; 16],
    pub validcount: u32,
    pub leveltimer: Option<i32>,
    pub playerstarts: [MapThing; 4],
    pub dmstarts: Vec<MapThing>,
    pub bodyque: Vec<i32>,
    pub itemque: std::collections::VecDeque<(MapThing, i32)>,
    pub braintargets: Vec<i32>,
    pub braintargeton: usize,
    pub brain_easy: i32,

    // results that outlive a rule (chapter 05 §0.2)
    pub tmthing: i32,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: [i32; 4],
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: i32,
    pub floatok: bool,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub attackrange: i32,
    pub linetarget: i32,
    pub bulletslope: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_changesector: bool,
    pub onground: bool,
    pub intercepts: Vec<Intercept>,
    pub trace: (i32, i32, i32, i32),

    // pictures known to the game
    pub texnames: Vec<[u8; 8]>,
    pub texheight: Vec<i32>,
    pub firstflat: usize,
    pub numflats: usize,
    pub skyflat: i32,
    pub switchlist: Vec<i32>,
    pub textrans: Vec<i32>,
    pub flattrans: Vec<i32>,
    pub animlist: Vec<(bool, i32, i32)>,

    pub snd: crate::sound::Sound,
    pub v: Video,
    pub st: crate::st::StatusBar,
    pub hu: crate::hu::Hud,
    pub am: crate::am::Automap,
    pub wi: crate::wi::Inter,
    pub fin: crate::finale::Finale,
    pub menu: crate::menu::Menu,
    pub input: crate::input::Input,
    pub r: crate::render::Render,
    pub disp: crate::display::Display,
}

impl Game {
    pub fn new(wad: Wad, d: Data, opt: Options, kind: (Edition, Mission, bool), v: Video, snd: crate::sound::Sound, menu: crate::menu::Menu) -> Game {
        Game {
            wad,
            d,
            opt,
            edition: kind.0,
            mission: kind.1,
            ultimate: kind.2,
            action: Action::Nothing,
            phase: Phase::Title,
            skill: 0,
            respawnmonsters: Default::default(),
            episode: 1,
            map: 1,
            netgame: Default::default(),
            deathmatch: Default::default(),
            playeringame: [true, false, false, false],
            players: vec![Player::default(); 4],
            consoleplayer: Default::default(),
            displayplayer: Default::default(),
            bar_player: Default::default(),
            gametic: Default::default(),
            leveltime: Default::default(),
            totalkills: Default::default(),
            totalitems: Default::default(),
            totalsecret: Default::default(),
            paused: Default::default(),
            menuactive: Default::default(),
            usergame: false,
            viewactive: Default::default(),
            nomonsters: Default::default(),
            respawnparm: Default::default(),
            fastparm: Default::default(),
            secretexit: Default::default(),
            wbs: Default::default(),
            wipe_level: Default::default(),
            quit: Default::default(),
            turbodetected: Default::default(),
            skytexture: Default::default(),
            demoplayback: Default::default(),
            demorecording: Default::default(),
            demo: Default::default(),
            demo_p: Default::default(),
            title: Default::default(),
            title_wait: Default::default(),
            page: Default::default(),
            advancedemo: Default::default(),
            localcmds: Default::default(),
            prnd: Default::default(),
            mrnd: Default::default(),
            l: Level::default(),
            mobjs: Default::default(),
            movers: Default::default(),
            thinkers: Default::default(),
            activeceilings: [NONE; 30],
            activeplats: [NONE; 30],
            buttons: Default::default(),
            validcount: Default::default(),
            leveltimer: Default::default(),
            playerstarts: Default::default(),
            dmstarts: Default::default(),
            bodyque: Default::default(),
            itemque: Default::default(),
            braintargets: Default::default(),
            braintargeton: Default::default(),
            brain_easy: Default::default(),
            tmthing: NONE,
            tmflags: Default::default(),
            tmx: Default::default(),
            tmy: Default::default(),
            tmbbox: Default::default(),
            tmfloorz: Default::default(),
            tmceilingz: Default::default(),
            tmdropoffz: Default::default(),
            ceilingline: NONE,
            floatok: Default::default(),
            spechit: Default::default(),
            numspechit: Default::default(),
            opentop: Default::default(),
            openbottom: Default::default(),
            openrange: Default::default(),
            lowfloor: Default::default(),
            attackrange: Default::default(),
            linetarget: NONE,
            bulletslope: Default::default(),
            crushchange: Default::default(),
            nofit: Default::default(),
            in_changesector: Default::default(),
            onground: Default::default(),
            intercepts: vec![],
            trace: (0, 0, 0, 0),
            texnames: Default::default(),
            texheight: Default::default(),
            firstflat: Default::default(),
            numflats: Default::default(),
            skyflat: Default::default(),
            switchlist: Default::default(),
            textrans: Default::default(),
            flattrans: Default::default(),
            animlist: Default::default(),
            snd,
            v,
            st: crate::st::StatusBar::new(),
            hu: crate::hu::Hud::new(),
            am: crate::am::Automap::new(),
            wi: crate::wi::Inter::new(),
            fin: crate::finale::Finale::new(),
            menu,
            input: crate::input::Input::new(),
            r: Default::default(),
            disp: crate::display::Display::new(),
        }
    }
    #[inline]
    pub fn rnd(&mut self) -> i32 {
        self.prnd = self.prnd.wrapping_add(1);
        tb().rnd[self.prnd as usize] as i32
    }
    #[inline]
    pub fn mrandom(&mut self) -> i32 {
        self.mrnd = self.mrnd.wrapping_add(1);
        tb().rnd[self.mrnd as usize] as i32
    }
    /// Spread n: (first - second) << n
    #[inline]
    pub fn spread(&mut self, n: u32) -> i32 {
        let a = self.rnd();
        let b = self.rnd();
        (a - b) << n
    }
    /// Roll s x k
    #[inline]
    pub fn roll(&mut self, s: i32, k: i32) -> i32 {
        (self.rnd() % s + 1) * k
    }
    pub fn doom2(&self) -> bool {
        self.edition == Edition::Commercial
    }
    pub fn mapname(&self) -> String {
        if self.doom2() {
            format!("MAP{:02}", self.map)
        } else {
            format!("E{}M{}", self.episode, self.map)
        }
    }

    // ------------------------------------------------------------ one tic (01 §3.1)
    pub fn ticker(&mut self) {
        if self.advancedemo {
            self.advancedemo = false;
            self.do_advance_demo();
        }
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].life == Life::Reborn {
                self.do_reborn(i);
            }
        }
        while self.action != Action::Nothing {
            match std::mem::replace(&mut self.action, Action::Nothing) {
                Action::LoadLevel => self.do_load_level(),
                Action::NewGame(s, e, m) => {
                    self.demoplayback = false;
                    self.netgame = false;
                    self.deathmatch = 0;
                    self.playeringame = [true, false, false, false];
                    self.consoleplayer = 0;
                    self.respawnparm = false;
                    self.fastparm = false;
                    self.nomonsters = false;
                    self.init_new(s, e, m);
                }
                Action::LoadGame(f) => self.do_load_game(&f),
                Action::SaveGame(slot, desc) => self.do_save_game(slot, &desc),
                Action::PlayDemo(n) => self.do_play_demo(&n),
                Action::Completed => self.do_completed(),
                Action::Victory => self.start_finale(),
                Action::WorldDone => {
                    self.map = self.wbs.next + 1;
                    self.viewactive = true;
                    self.do_load_level();
                }
                Action::Screenshot => {
                    self.v.screenshot();
                    let t = self.d.text("screenshot");
                    let c = self.consoleplayer;
                    self.players[c].message = Some(t);
                }
                Action::Nothing => {}
            }
        }
        // commands
        let local = self.localcmds.pop_front().unwrap_or_default();
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let mut cmd = Cmd::default();
            if i == self.consoleplayer {
                cmd = local;
            }
            if self.demoplayback {
                if !self.read_demo_cmd(&mut cmd) {
                    if self.quit {
                        return;
                    }
                }
            }
            if self.demorecording {
                self.write_demo_cmd(&mut cmd);
                if self.quit {
                    return;
                }
            }
            self.players[i].cmd = cmd;
            if cmd.forward as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == i as i32 && self.turbodetected[i] {
                let name = self.d.text(&format!("chat player {i}"));
                let t = self.d.text("turbo").replace("%s", &name);
                let c = self.consoleplayer;
                self.players[c].message = Some(t);
                self.turbodetected[i] = false;
            }
        }
        // pause and save buttons
        for i in 0..4 {
            let b = self.players[i].cmd.buttons;
            if self.playeringame[i] && b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                    }
                    2 => {
                        let slot = ((b >> 2) & 7) as i32;
                        let mut desc = std::mem::take(&mut self.menu.savedesc);
                        if desc.is_empty() {
                            desc = self.d.text("save name in network game");
                        }
                        self.action = Action::SaveGame(slot, desc);
                    }
                    _ => {}
                }
            }
        }
        match self.phase {
            Phase::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            Phase::Intermission => self.wi_ticker(),
            Phase::Finale => self.f_ticker(),
            Phase::Title => {
                self.title_wait -= 1;
                if self.title_wait < 0 {
                    self.advancedemo = true;
                }
            }
        }
        self.gametic = self.gametic.wrapping_add(1);
    }

    fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Obj(m) => {
                    if !self.mobjs[m].removed {
                        self.mobj_thinker(m);
                    }
                }
                Thinker::Mov(m) => {
                    if self.movers[m].alive && !self.movers[m].paused {
                        self.mover_think(m);
                    }
                }
            }
            i += 1;
        }
        let (mo, mv) = (&self.mobjs, &self.movers);
        self.thinkers.retain(|t| match *t {
            Thinker::Obj(m) => !mo[m].removed,
            Thinker::Mov(m) => mv[m].alive,
        });
        self.update_specials();
        self.respawn_specials();
        self.leveltime = self.leveltime.wrapping_add(1);
    }

    // ------------------------------------------------------------ starting (01 §4)
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.paused = false;
        let skill = skill.min(4);
        let mut ep = episode;
        if self.ultimate {
            if ep == 0 {
                ep = 4
            }
        } else {
            ep = ep.clamp(1, 3);
        }
        if self.edition == Edition::Shareware && ep > 1 {
            ep = 1;
        }
        let mut map = map.max(1);
        if !self.doom2() && map > 9 {
            map = 9;
        }
        self.prnd = 0;
        self.mrnd = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.skill != 4) {
            for s in 477..=489 {
                self.d.states[s].tics >>= 1;
            }
            for t in [16, 32, 31] {
                self.d.things[t].speed = 20 * FU;
            }
        } else if skill != 4 && self.skill == 4 {
            for s in 477..=489 {
                self.d.states[s].tics <<= 1;
            }
            self.d.things[16].speed = 15 * FU;
            self.d.things[32].speed = 10 * FU;
            self.d.things[31].speed = 10 * FU;
        }
        for p in self.players.iter_mut() {
            p.life = Life::Reborn;
        }
        self.usergame = true;
        self.demoplayback = false;
        self.am.active = false;
        self.viewactive = true;
        self.episode = ep;
        self.map = map;
        self.skill = skill;
        let sky = if self.doom2() {
            if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match ep {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.tex_num(&norm(sky));
        self.do_load_level();
    }

    fn do_load_level(&mut self) {
        self.phase = Phase::Level;
        self.wipe_level = true;
        for i in 0..4 {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].life == Life::Dead {
                self.players[i].life = Life::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.action = Action::Nothing;
        self.input.release_all();
        self.paused = false;
    }

    /// 01 §5.1
    fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.action = Action::LoadLevel;
            return;
        }
        let mo = self.players[p].mo;
        if mo >= 0 {
            self.mobjs[mo as usize].player = NONE;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn(p, false);
            return;
        }
        let st = self.playerstarts[p];
        if self.check_spot(p, &st) {
            self.spawn_player(p, &st);
            return;
        }
        for i in 0..4 {
            let s = self.playerstarts[i];
            if self.check_spot(p, &s) {
                self.spawn_player(p, &s);
                return;
            }
        }
        self.spawn_player(p, &st);
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.action = Action::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.doom2() && self.wad.check("MAP31").is_none());
        self.action = Action::Completed;
    }

    /// 01 §6.2
    fn do_completed(&mut self) {
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                let mo = p.mo;
                if mo >= 0 {
                    self.mobjs[mo as usize].flags &= !MF_SHADOW;
                }
            }
        }
        if self.am.active {
            self.am_stop();
        }
        self.viewactive = false;
        if !self.doom2() {
            if self.map == 8 {
                self.action = Action::Victory;
                return;
            }
            if self.map == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        let c = self.consoleplayer;
        let mut w = std::mem::take(&mut self.wbs);
        w.didsecret = self.players[c].didsecret;
        w.epsd = self.episode - 1;
        w.last = self.map - 1;
        if self.doom2() {
            if self.secretexit {
                match self.map {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {}
                }
            } else {
                w.next = match self.map {
                    31 | 32 => 15,
                    m => m,
                };
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.map == 9 {
            match self.episode {
                1 => w.next = 3,
                2 => w.next = 5,
                3 => w.next = 6,
                4 => w.next = 2,
                _ => {}
            }
        } else {
            w.next = self.map;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        const P1: [[i32; 9]; 3] =
            [[30, 75, 120, 90, 165, 180, 180, 30, 165], [90, 90, 90, 120, 90, 360, 240, 30, 170], [90, 45, 90, 150, 90, 90, 165, 30, 135]];
        const P2: [i32; 32] = [
            30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420,
            300, 180, 120, 30,
        ];
        w.partime = if self.doom2() {
            if self.map == 33 {
                -168538955
            } else {
                P2[(self.map - 1).clamp(0, 31) as usize] * 35
            }
        } else if self.episode <= 3 {
            P1[(self.episode - 1).max(0) as usize][(self.map - 1) as usize] * 35
        } else {
            P2[self.map as usize] * 35
        };
        w.pnum = c;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = Wbp {
                kills: p.kills,
                items: p.items,
                secrets: p.secrets,
                time: self.leveltime,
                frags: p.frags,
            };
        }
        self.wbs = w;
        self.phase = Phase::Intermission;
        self.wi_start();
    }

    /// 01 §6.4, when the intermission has ended
    pub fn world_done(&mut self) {
        self.action = Action::WorldDone;
        let c = self.consoleplayer;
        if self.secretexit {
            self.players[c].didsecret = true;
        }
        if self.doom2() {
            let text = match self.map {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if text {
                self.start_finale();
            }
        }
    }

    // ------------------------------------------------------------ title loop (01 §7)
    pub fn start_title(&mut self) {
        self.phase = Phase::Title;
        self.title = None;
        self.usergame = false;
        self.demoplayback = false;
        self.advancedemo = true;
    }
    fn do_advance_demo(&mut self) {
        let c = self.consoleplayer;
        self.players[c].life = Life::Live;
        self.usergame = false;
        self.paused = false;
        self.action = Action::Nothing;
        let n = if self.ultimate { 7 } else { 6 };
        let s = match self.title {
            None => 0,
            Some(k) => (k + 1) % n,
        };
        self.title = Some(s);
        let d2 = self.doom2();
        let page = |g: &mut Game, p: &str, t: i32| {
            g.phase = Phase::Title;
            g.page = p.into();
            g.title_wait = t;
        };
        match s {
            0 => {
                page(self, "TITLEPIC", if d2 { 385 } else { 170 });
                self.change_music(if d2 { "dm2ttl" } else { "intro" }, false);
            }
            1 => self.action = Action::PlayDemo("DEMO1".into()),
            2 => page(self, "CREDIT", 200),
            3 => self.action = Action::PlayDemo("DEMO2".into()),
            4 => {
                if d2 {
                    page(self, "TITLEPIC", 385);
                    self.change_music("dm2ttl", false);
                } else if self.ultimate {
                    page(self, "CREDIT", 200)
                } else {
                    page(self, "HELP2", 200)
                }
            }
            5 => self.action = Action::PlayDemo("DEMO3".into()),
            _ => self.action = Action::PlayDemo("DEMO4".into()),
        }
    }

    // ------------------------------------------------------------ recordings (12)
    fn do_play_demo(&mut self, name: &str) {
        let b = self.wad.get(name).to_vec();
        if b.len() < 13 || b[0] != self.opt.demover {
            fatal(&format!(
                "Demo is from a different game version!\n(read {}, should be {})",
                b.first().copied().unwrap_or(0),
                self.opt.demover
            ));
        }
        let (skill, ep, map) = (b[1] as i32, b[2] as i32, b[3] as i32);
        self.deathmatch = b[4] as i32;
        self.respawnparm = b[5] != 0;
        self.fastparm = b[6] != 0;
        self.nomonsters = b[7] != 0;
        self.consoleplayer = (b[8] & 3) as usize;
        for i in 0..4 {
            self.playeringame[i] = b[9 + i] != 0;
        }
        self.netgame = self.playeringame[1] || self.opt.solonet;
        self.demo = b;
        self.demo_p = 13;
        self.init_new(skill, ep, map);
        self.usergame = false;
        self.demoplayback = true;
    }
    /// false: the recording has ended
    fn read_demo_cmd(&mut self, c: &mut Cmd) -> bool {
        let p = self.demo_p;
        if p >= self.demo.len() || self.demo[p] == 0x80 || p + 4 > self.demo.len() {
            self.demoplayback = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame = [true, false, false, false];
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            if self.opt.singledemo {
                self.quit = true;
            } else {
                self.advancedemo = true;
            }
            return false;
        }
        c.forward = self.demo[p] as i8;
        c.side = self.demo[p + 1] as i8;
        c.turn = ((self.demo[p + 2] as u16) << 8) as i16;
        c.buttons = self.demo[p + 3];
        self.demo_p += 4;
        true
    }
    pub fn begin_recording(&mut self) {
        self.usergame = false;
        self.demorecording = true;
        let g = |x: bool| x as u8;
        let mut h = vec![
            109,
            self.skill as u8,
            self.episode as u8,
            self.map as u8,
            self.deathmatch as u8,
            g(self.respawnparm),
            g(self.fastparm),
            g(self.nomonsters),
            self.consoleplayer as u8,
        ];
        h.extend(self.playeringame.iter().map(|&x| x as u8));
        self.demo = h;
        self.usergame = true;
    }
    fn write_demo_cmd(&mut self, c: &mut Cmd) {
        if self.input.demo_quit_held() || self.demo.len() + 16 > self.opt.maxdemo || c.forward == -128 {
            self.finish_recording();
            self.quit = true;
            return;
        }
        self.demo.extend([c.forward as u8, c.side as u8, (c.turn.wrapping_add(128) >> 8) as u8, c.buttons]);
        let name = format!("{}.lmp", self.opt.record.clone().unwrap_or_default());
        crate::RECORDING.with(|r| {
            let mut r = r.borrow_mut();
            match &mut *r {
                Some(x) => x.1.extend(&self.demo[x.1.len()..]),
                None => *r = Some((name, self.demo.clone())),
            }
        });
        c.turn = (c.turn.wrapping_add(128) >> 8) << 8;
    }
    pub fn finish_recording(&mut self) {
        if self.demorecording {
            self.demorecording = false;
            self.demo.push(0x80);
            let n = format!("{}.lmp", self.opt.record.clone().unwrap_or("demo".into()));
            let _ = std::fs::write(&n, &self.demo);
            println!("Demo {n} recorded");
        }
    }
}
