//! Global state and the G_* game flow (spec/01, 12, 16).
use crate::deh::Deh;
use crate::fixed::*;
use crate::tables::*;
use crate::wad::*;

pub const MAXPLAYERS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plut,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Version {
    V12,
    V15,
    V1666,
    V17,
    V18,
    V19,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
}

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
pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const AM_NOAMMO: i32 = 5;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 0x80;
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];

pub const SK_BABY: i32 = 0;
pub const SK_EASY: i32 = 1;
pub const SK_NIGHTMARE: i32 = 4;

pub type Mo = usize;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}
#[derive(Clone, Default, Debug)]
pub struct Player {
    pub mo: Option<Mo>,
    pub playerstate: i32,
    pub cmd: TicCmd,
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
    pub attacker: Option<Mo>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}
#[derive(Clone, Default, Debug)]
pub struct Mobj {
    pub removed: bool,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub snext: Option<Mo>,
    pub sprev: Option<Mo>,
    pub bnext: Option<Mo>,
    pub bprev: Option<Mo>,
    pub angle: u32,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub typ: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<Mo>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<Mo>,
}
#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: i32,
    pub y: i32,
}
#[derive(Clone, Default)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<Mo>,
    pub blockbox: [i32; 4],
    pub soundorg: (i32, i32),
    pub validcount: i32,
    pub thinglist: Option<Mo>,
    pub specialdata: Option<usize>,
    /// slice of `sec_lines`
    pub firstline: usize,
    pub linecount: usize,
}
#[derive(Clone, Default)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}
#[derive(Clone)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [i32; 4],
    pub slope: Slope,
    pub front: Option<usize>,
    pub back: Option<usize>,
    pub validcount: i32,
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

#[derive(Clone, Copy)]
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
#[derive(Clone, Copy, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}
#[derive(Clone, Copy, Default)]
pub struct Node {
    pub d: DivLine,
    pub bbox: [[i32; 4]; 2],
    pub children: [u16; 2],
}
#[derive(Clone, Copy)]
pub enum Thinker {
    Mobj(Mo),
    Spec(usize),
}
#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}
#[derive(Clone, Default, Debug)]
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

pub struct Game {
    pub wad: Wad,
    pub deh: Deh,
    pub res: crate::resource::Resources,
    // --- version / mode
    pub gamemode: GameMode,
    /// Informational: the spec (10.2, 10.6) does not select TNT/Plutonia texts by it.
    #[allow(dead_code)]
    pub mission: Mission,
    pub version: Version,
    pub freedoom: bool,
    pub modifiedgame: bool,
    // --- mutable tables
    pub states: Vec<State>,
    pub info: Vec<MobjInfo>,
    // --- flow
    pub gameaction: GameAction,
    pub gamestate: GameState,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub gametic: i32,
    pub leveltime: i32,
    pub levelstarttic: i32,
    pub paused: bool,
    pub usergame: bool,
    pub menuactive: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub netgame: bool,
    pub netdemo: bool,
    pub deathmatch: i32,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub d_new: (i32, i32, i32),
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub turbo: i32,
    // --- demo
    pub demoplayback: bool,
    pub demorecording: bool,
    /// size limit of a recorded demo in bytes
    pub maxdemo: usize,
    pub singledemo: bool,
    pub demo: Vec<u8>,
    pub demo_p: usize,
    pub defdemoname: String,
    pub demo_done: bool,
    pub recordname: String,
    pub quit: bool,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadname: String,
    pub wipe_pending: bool,
    // --- attract loop
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,
    // --- players
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub netcmd: TicCmd,
    // --- random
    pub rndindex: usize,
    pub prndindex: usize,
    // --- level data
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub sec_lines: Vec<usize>,
    pub vertexes: Vec<Vertex>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i16>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub blocklinks: Vec<Option<Mo>>,
    pub things: Vec<MapThing>,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub playerstarts: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [Mo; 32],
    pub bodyqueslot: usize,
    // --- objects
    pub mobjs: Vec<Mobj>,
    pub specs: Vec<crate::spec::Spec>,
    pub thinkers: Vec<Thinker>,
    pub itemrespawnque: [(MapThing, i32); 128],
    pub iquehead: usize,
    pub iquetail: usize,
    pub onground: bool,
    pub validcount: i32,
    // --- subsystems' globals
    pub tm: crate::map::MapGlobals,
    pub sp: crate::spec::SpecGlobals,
    pub braintargets: Vec<Mo>,
    pub braintargeton: usize,
    pub brain_easy: i32,
    pub corpse_try: (i32, i32, i32),
    pub corpsehit: Option<Mo>,
    pub bulletslope: i32,
    // --- presentation
    pub snd: crate::sound::Sound,
    pub st: crate::st::StatusBar,
    pub hu: crate::hu::Hud,
    pub am: crate::am::Automap,
    pub wi: crate::wi::Intermission,
    pub fin: crate::finale::Finale,
    pub menu: crate::menu::Menu,
    pub r: crate::render::Rend,
    pub disp: crate::display::DisplayState,
    pub skytexture: i32,
    pub nodraw: bool,
}

impl Game {
    pub fn new(
        wad: Wad,
        deh: Deh,
        res: crate::resource::Resources,
        states: Vec<State>,
        gamemode: GameMode,
        mission: Mission,
        version: Version,
    ) -> Game {
        Game {
            freedoom: Default::default(),
            modifiedgame: Default::default(),
            info: MOBJINFO.to_vec(),
            gameaction: GameAction::Nothing,
            gamestate: GameState::DemoScreen,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            gametic: Default::default(),
            leveltime: Default::default(),
            levelstarttic: Default::default(),
            paused: Default::default(),
            usergame: Default::default(),
            menuactive: Default::default(),
            viewactive: Default::default(),
            automapactive: Default::default(),
            netgame: Default::default(),
            netdemo: Default::default(),
            deathmatch: Default::default(),
            respawnparm: Default::default(),
            fastparm: Default::default(),
            nomonsters: Default::default(),
            respawnmonsters: Default::default(),
            d_new: Default::default(),
            secretexit: Default::default(),
            wminfo: Default::default(),
            turbo: 100,
            demoplayback: Default::default(),
            demorecording: Default::default(),
            maxdemo: 0x20000,
            singledemo: Default::default(),
            demo: Default::default(),
            demo_p: Default::default(),
            defdemoname: Default::default(),
            demo_done: Default::default(),
            recordname: Default::default(),
            quit: Default::default(),
            savegameslot: Default::default(),
            savedescription: Default::default(),
            loadname: Default::default(),
            wipe_pending: Default::default(),
            advancedemo: Default::default(),
            demosequence: Default::default(),
            pagetic: Default::default(),
            pagename: "TITLEPIC",
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: Default::default(),
            displayplayer: 0,
            netcmd: Default::default(),
            rndindex: Default::default(),
            prndindex: Default::default(),
            sectors: Default::default(),
            sides: Default::default(),
            lines: Default::default(),
            sec_lines: Default::default(),
            vertexes: Default::default(),
            segs: Default::default(),
            subsectors: Default::default(),
            nodes: Default::default(),
            reject: Default::default(),
            blockmaplump: Default::default(),
            bmapwidth: Default::default(),
            bmapheight: Default::default(),
            bmaporgx: Default::default(),
            bmaporgy: Default::default(),
            blocklinks: Default::default(),
            things: Default::default(),
            totalkills: Default::default(),
            totalitems: Default::default(),
            totalsecret: Default::default(),
            playerstarts: Default::default(),
            deathmatchstarts: Default::default(),
            bodyque: [0; 32],
            bodyqueslot: Default::default(),
            mobjs: Default::default(),
            specs: Default::default(),
            thinkers: Default::default(),
            itemrespawnque: [(MapThing::default(), 0); 128],
            iquehead: Default::default(),
            iquetail: Default::default(),
            onground: Default::default(),
            validcount: Default::default(),
            tm: Default::default(),
            sp: Default::default(),
            braintargets: Default::default(),
            braintargeton: Default::default(),
            brain_easy: Default::default(),
            corpse_try: Default::default(),
            corpsehit: Default::default(),
            bulletslope: Default::default(),
            snd: crate::sound::Sound::new(3),
            st: crate::st::StatusBar::new(&deh),
            hu: Default::default(),
            am: Default::default(),
            wi: Default::default(),
            fin: Default::default(),
            menu: Default::default(),
            r: Default::default(),
            disp: Default::default(),
            skytexture: Default::default(),
            nodraw: Default::default(),
            wad,
            deh,
            res,
            states,
            gamemode,
            mission,
            version,
        }
    }
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    /// P_Random() - P_Random(), left operand first.
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        a - self.p_random()
    }
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn commercial(&self) -> bool {
        self.gamemode == GameMode::Commercial
    }
    pub fn string(&self, name: &str) -> String {
        if let Some(s) = self.deh.strings.get(name) {
            return s.clone();
        }
        crate::strings::default(name).to_string()
    }

    // ------------------------------------------------------------ main ticker
    pub fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.g_do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.g_do_load_level(),
                GameAction::NewGame => self.g_do_new_game(),
                GameAction::LoadGame => self.g_do_load_game(),
                GameAction::SaveGame => self.g_do_save_game(),
                GameAction::PlayDemo => self.g_do_play_demo(),
                GameAction::Completed => self.g_do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.g_do_world_done(),
                GameAction::Nothing => {}
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let mut cmd = if i == self.consoleplayer { self.netcmd } else { TicCmd::default() };
            if self.demoplayback {
                self.g_read_demo_ticcmd(&mut cmd);
                if self.demo_done {
                    return;
                }
            }
            if self.demorecording {
                self.g_write_demo_ticcmd(&mut cmd);
                if self.quit {
                    return;
                }
            }
            if cmd.forwardmove > 0x32 && self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == i as i32 {
                let n = self.string(["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"][i]);
                self.players[self.consoleplayer].message = Some(format!("{n}is turbo!"));
            }
            self.players[i].cmd = cmd;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                let b = self.players[i].cmd.buttons;
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        self.snd.pause_music(self.paused);
                    }
                    2 => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & 0x1c) >> 2) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
    }

    fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.p_player_think(i);
            }
        }
        self.p_run_thinkers();
        self.p_update_specials();
        self.p_respawn_specials();
        self.leveltime += 1;
    }

    // ------------------------------------------------------------ new game / levels
    pub fn g_defered_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        self.d_new = (skill, ep, map);
        self.gameaction = GameAction::NewGame;
    }
    fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = self.d_new;
        self.g_init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }
    pub fn g_init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.snd.pause_music(false);
        }
        skill = skill.min(SK_NIGHTMARE);
        if self.version >= Version::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if episode > 1 && self.gamemode == GameMode::Shareware {
            episode = 1;
        }
        map = map.max(1);
        if map > 9 && !self.commercial() {
            map = 9;
        }
        self.rndindex = 0;
        self.prndindex = 0;
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        let range = S_SARG_RUN1 as usize..=S_SARG_PAIN2 as usize;
        let speeds = if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            self.states[range].iter_mut().for_each(|s| s.tics >>= 1);
            Some([20, 20, 20])
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            self.states[range].iter_mut().for_each(|s| s.tics <<= 1);
            Some([15, 10, 10])
        } else {
            None
        };
        if let Some(sp) = speeds {
            for (t, v) in [MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT].into_iter().zip(sp) {
                self.info[t as usize].speed = v * FRACUNIT;
            }
        }
        for p in &mut self.players {
            p.playerstate = PST_REBORN;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.set_sky();
        self.g_do_load_level();
    }
    pub fn set_sky(&mut self) {
        let name = if self.commercial() {
            match self.gamemap {
                ..=11 => "SKY1",
                12..=20 => "SKY2",
                _ => "SKY3",
            }
        } else {
            match self.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.res.texture_num(name);
    }
    pub fn g_do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.wipe_pending = true;
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.p_setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.menu.clear_keys();
    }

    // ------------------------------------------------------------ players
    pub fn g_player_reborn(&mut self, n: usize) {
        let p = &mut self.players[n];
        let mut q = Player {
            frags: p.frags,
            killcount: p.killcount,
            itemcount: p.itemcount,
            secretcount: p.secretcount,
            usedown: true,
            attackdown: true,
            playerstate: PST_LIVE,
            health: 100,
            readyweapon: WP_PISTOL,
            pendingweapon: WP_PISTOL,
            maxammo: MAXAMMO,
            // the command is part of player_t and is zeroed too
            ..Default::default()
        };
        q.weaponowned[WP_FIST as usize] = true;
        q.weaponowned[WP_PISTOL as usize] = true;
        q.ammo[0] = 50;
        *p = q;
    }
    fn g_do_reborn(&mut self, n: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[n].mo {
            self.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            self.g_deathmatch_spawn_player(n);
            return;
        }
        let start = self.playerstarts[n];
        if self.g_check_spot(n, &start) {
            self.p_spawn_player(&start);
            return;
        }
        for i in 0..MAXPLAYERS {
            let st = self.playerstarts[i];
            if self.g_check_spot(n, &st) {
                self.playerstarts[i].typ = n as i16 + 1;
                let st = self.playerstarts[i];
                self.p_spawn_player(&st);
                self.playerstarts[i].typ = i as i16 + 1;
                return;
            }
        }
        let start = self.playerstarts[n];
        self.p_spawn_player(&start);
    }
    fn g_check_spot(&mut self, n: usize, mt: &MapThing) -> bool {
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let Some(mo) = self.players[n].mo else {
            for i in 0..n {
                if let Some(o) = self.players[i].mo {
                    if self.mobjs[o].x == x && self.mobjs[o].y == y {
                        return false;
                    }
                }
            }
            return true;
        };
        if !self.p_check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            self.p_remove_mobj(old);
        }
        self.bodyque[self.bodyqueslot % 32] = mo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = fine(snap_angle(mt.angle));
        let (xa, ya) = match an {
            4096 => (FINETANGENT[2048], FINETANGENT[0]),
            5120 => (FINETANGENT[3072], FINETANGENT[1024]),
            6144 => (FINESINE[0], FINETANGENT[2048]),
            7168 => (FINESINE[1024], FINETANGENT[3072]),
            _ => (finecosine(an), finesine(an)),
        };
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let fog = self.p_spawn_mobj(x + 20 * xa, y + 20 * ya, z, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.sound_mo(fog, SFX_TELEPT);
        }
        true
    }
    pub fn g_deathmatch_spawn_player(&mut self, n: usize) {
        let sel = self.deathmatchstarts.len() as i32;
        if sel < 4 {
            fatal(&format!("Only {sel} deathmatch spots, 4 required"));
        }
        for _ in 0..20 {
            let i = (self.p_random() % sel) as usize;
            let mt = self.deathmatchstarts[i];
            if self.g_check_spot(n, &mt) {
                self.deathmatchstarts[i].typ = n as i16 + 1;
                let mt = self.deathmatchstarts[i];
                self.p_spawn_player(&mt);
                return;
            }
        }
        let st = self.playerstarts[n];
        self.p_spawn_player(&st);
    }

    // ------------------------------------------------------------ level end
    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.check("map31") < 0);
        self.gameaction = GameAction::Completed;
    }
    fn g_do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                if let Some(mo) = p.mo {
                    self.mobjs[mo].flags &= !MF_SHADOW;
                }
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        if !self.commercial() {
            if self.version == Version::Chex && self.gamemap == 5 || self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                self.players.iter_mut().for_each(|p| p.didsecret = true);
            }
        }
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {}
                }
            } else {
                w.next = if matches!(self.gamemap, 31 | 32) { 15 } else { self.gamemap };
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.gamemap == 9 {
            w.next = match self.gameepisode {
                1 => 3,
                2 => 5,
                3 => 6,
                4 => 2,
                _ => w.next,
            };
        } else {
            w.next = self.gamemap;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.maxfrags = 0;
        const PARS: [[i32; 10]; 4] = [
            [0; 10],
            [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
            [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
            [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
        ];
        const CPARS: [i32; 32] = [
            30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180,
            150, 150, 300, 330, 420, 300, 180, 120, 30,
        ];
        let par = if self.gamemode == GameMode::Commercial {
            let d = CPARS.get(self.gamemap as usize - 1).copied().unwrap_or(0);
            self.deh.pars2.get(&self.gamemap).copied().unwrap_or(d)
        } else {
            let d = PARS.get(self.gameepisode as usize).map_or(0, |r| r[self.gamemap.clamp(0, 9) as usize]);
            self.deh.pars1.get(&(self.gameepisode, self.gamemap)).copied().unwrap_or(d)
        };
        w.partime = 35 * par;
        w.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }
    pub fn g_world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.commercial() {
            match self.gamemap {
                15 | 31 if !self.secretexit => {}
                6 | 11 | 15 | 20 | 30 | 31 => self.f_start_finale(),
                _ => {}
            }
        }
    }
    fn g_do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.g_do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ------------------------------------------------------------ demos
    pub fn g_defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }
    pub fn vanilla_version_code(&self) -> u8 {
        match self.version {
            Version::V1666 => 106,
            Version::V17 => 107,
            Version::V18 => 108,
            _ => 109,
        }
    }
    fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demo = self.wad.lump(&self.defdemoname.clone()).to_vec();
        let v = self.demo.first().copied().unwrap_or(0);
        let old = v <= 4;
        if v != self.vanilla_version_code() && !(self.version <= Version::V12 && old) {
            fatal(&format!("Demo is from a different game version! (read {v}, should be {})", self.vanilla_version_code()));
        }
        if self.demo.len() < 13 {
            fatal("Demo lump too short");
        }
        let b = |i: usize| self.demo[i] as i32;
        let (h, o) = if old {
            ([b(0), b(1), b(2), 0, 0, 0, 0, 0], 3)
        } else {
            ([b(1), b(2), b(3), b(4), b(5), b(6), b(7), b(8)], 9)
        };
        let inp = [b(o) != 0, b(o + 1) != 0, b(o + 2) != 0, b(o + 3) != 0];
        self.demo_p = o + 4;
        self.deathmatch = h[3];
        self.respawnparm = h[4] != 0;
        self.fastparm = h[5] != 0;
        self.nomonsters = h[6] != 0;
        self.consoleplayer = (h[7] as usize).min(3);
        self.playeringame = inp;
        if self.playeringame[1] {
            self.netgame = true;
            self.netdemo = true;
        }
        self.g_init_new(h[0], h[1], h[2]);
        self.usergame = false;
        self.demoplayback = true;
    }
    fn g_read_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        let p = self.demo_p;
        if p + 4 > self.demo.len() || self.demo[p] == 0x80 {
            self.g_check_demo_status();
            return;
        }
        cmd.forwardmove = self.demo[p] as i8;
        cmd.sidemove = self.demo[p + 1] as i8;
        cmd.angleturn = ((self.demo[p + 2] as u16) << 8) as i16;
        cmd.buttons = self.demo[p + 3];
        self.demo_p += 4;
    }
    pub fn g_begin_recording(&mut self) {
        let b = |x: bool| x as u8;
        self.demo = vec![
            self.vanilla_version_code(),
            self.gameskill as u8,
            self.gameepisode as u8,
            self.gamemap as u8,
            self.deathmatch as u8,
            b(self.respawnparm),
            b(self.fastparm),
            b(self.nomonsters),
            self.consoleplayer as u8,
        ];
        self.demo.extend(self.playeringame.map(b));
        self.demorecording = true;
    }
    fn g_write_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        if self.menu.keys['q' as usize] || self.demo.len() + 16 > self.maxdemo {
            return self.g_check_demo_status(); // 'q' or a full buffer ends the recording
        }
        let a = ((cmd.angleturn as i32 + 128) >> 8) as u8;
        self.demo.extend([cmd.forwardmove as u8, cmd.sidemove as u8, a, cmd.buttons]);
        cmd.angleturn = ((a as u16) << 8) as i16;
    }
    pub fn g_check_demo_status(&mut self) {
        if self.demoplayback {
            if self.singledemo {
                self.quit = true;
                self.demo_done = true;
                return;
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame = [self.playeringame[0], false, false, false];
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advancedemo = true;
        } else if self.demorecording {
            self.demo.push(0x80);
            match std::fs::write(&self.recordname, &self.demo) {
                Ok(()) => println!("Demo {} recorded", self.recordname),
                Err(e) => eprintln!("cannot write {}: {e}", self.recordname),
            }
            self.demorecording = false;
            self.quit = true;
        }
    }

    // ------------------------------------------------------------ attract loop
    pub fn d_start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }
    pub fn d_do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if matches!(self.version, Version::Ultimate | Version::Final) { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let com = self.commercial();
        let page = |g: &mut Game, name, tics| {
            g.gamestate = GameState::DemoScreen;
            g.pagename = name;
            g.pagetic = tics;
        };
        match self.demosequence {
            0 => {
                page(self, "TITLEPIC", if com { 385 } else { 170 });
                self.s_change_music(if com { MUS_DM2TTL } else { MUS_INTRO }, false);
            }
            1 => self.g_defered_play_demo("demo1"),
            2 => page(self, "CREDIT", 200),
            3 => self.g_defered_play_demo("demo2"),
            4 if com => {
                page(self, "TITLEPIC", 385);
                self.s_change_music(MUS_DM2TTL, false);
            }
            4 => {
                let p = if self.version >= Version::Ultimate { "CREDIT" } else { "HELP2" };
                page(self, p, 200);
            }
            5 => self.g_defered_play_demo("demo3"),
            _ => self.g_defered_play_demo("demo4"),
        }
    }
}
