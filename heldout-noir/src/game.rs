//! Game state and flow (spec 01, 12, 16).
use crate::fatal;
use crate::fixed::*;
use crate::tables::*;
use crate::wad::Res;
use std::collections::HashMap;
use std::rc::Rc;

pub const NIL: usize = usize::MAX;
pub const MAXPLAYERS: usize = 4;

#[derive(Clone, Copy, Default, Debug)]
pub struct Ticcmd {
    pub forward: i8,
    pub side: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}
pub const EXE_1_2: i32 = 0;
pub const EXE_1_5: i32 = 1;
pub const EXE_1_666: i32 = 2;
pub const EXE_1_7: i32 = 3;
pub const EXE_1_8: i32 = 4;
pub const EXE_1_9: i32 = 5;
pub const EXE_ULTIMATE: i32 = 7;
pub const EXE_FINAL: i32 = 8;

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

pub const SK_BABY: i32 = 0;
pub const SK_NIGHTMARE: i32 = 4;
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}

/// state 0 (S_NULL) means "no sprite".
#[derive(Clone, Copy, Default, Debug)]
pub struct Psp {
    pub state: usize,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub mo: usize,
    pub playerstate: i32,
    pub cmd: Ticcmd,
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
    pub attacker: usize,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}
impl Player {
    pub fn new() -> Player {
        Player {
            mo: NIL, playerstate: 0, cmd: Ticcmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0,
            health: 0, armorpoints: 0, armortype: 0, powers: [0; 6], cards: [false; 6], backpack: false, frags: [0; 4],
            readyweapon: 0, pendingweapon: 0, weaponowned: [false; 9], ammo: [0; 4], maxammo: [0; 4], attackdown: false,
            usedown: false, cheats: 0, refire: 0, killcount: 0, itemcount: 0, secretcount: 0, message: None,
            damagecount: 0, bonuscount: 0, attacker: NIL, extralight: 0, fixedcolormap: 0,
            psprites: [Psp::default(); 2], didsecret: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub snext: usize,
    pub sprev: usize,
    pub angle: u32,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: usize,
    pub bprev: usize,
    pub subsector: usize,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub typ: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: usize,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: usize,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: usize,
    /// thinker.function == -1
    pub removed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: usize,
    pub blockbox: BBox,
    pub soundorg: (i32, i32),
    pub validcount: i32,
    pub thinglist: usize,
    /// index into Game::specials or NIL
    pub specialdata: usize,
    /// slice [firstline, firstline+linecount) of Game::linebuffer
    pub firstline: usize,
    pub linecount: usize,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub top: i32,
    pub bottom: i32,
    pub mid: i32,
    pub sector: usize,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub side: [usize; 2],
    pub bbox: BBox,
    pub slope: Slope,
    pub front: usize,
    pub back: usize,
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

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub angle: u32,
    pub offset: i32,
    pub side: usize,
    pub line: usize,
    pub front: usize,
    pub back: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub numsegs: usize,
    pub firstseg: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    pub bbox: [BBox; 2],
    pub children: [usize; 2],
}
pub const NF_SUBSECTOR: usize = 0x8000;

/// A sound origin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Org {
    None,
    Mo(usize),
    Sec(usize),
    /// the address of a button slot's pointer field: always near map (0,0)
    Btn(usize),
}

#[derive(Clone, Copy, Debug)]
pub enum Th {
    Mobj(usize),
    Spec(usize),
}

#[derive(Clone, Default, Debug)]
pub struct WbPlayer {
    pub inn: bool,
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
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

pub struct Game {
    pub res: Rc<Res>,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub strings: HashMap<String, String>,
    pub pars: [[i32; 10]; 5],
    pub cpars: [i32; 32],
    pub gamemode: GameMode,
    pub gameversion: i32,
    pub skyflatnum: i32,
    pub skytexture: i32,

    // flow
    pub gamestate: GameState,
    pub gameaction: GameAction,
    /// None = force a wipe at the next drawn frame
    pub wipegamestate: Option<GameState>,
    pub gametic: i32,
    pub leveltime: i32,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub paused: bool,
    pub menuactive: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub netgame: bool,
    pub netdemo: bool,
    pub deathmatch: i32,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub timer_arg: Option<i32>,
    pub avg_arg: bool,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub quit: bool,
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub loadname: String,
    pub savegameslot: i32,
    pub savedescription: String,
    pub demodata: Vec<u8>,
    pub demo_p: usize,
    pub defdemo: String,
    pub demoplayback: bool,
    pub singledemo: bool,
    pub localcmd: Ticcmd,
    pub gamekeyclear: bool,

    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,

    // random
    pub rndindex: usize,
    pub prndindex: usize,

    // level
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub vertexes: Vec<(i32, i32)>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i16>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub blocklinks: Vec<usize>,
    pub playerstarts: [MapThing; 4],
    pub dmstarts: Vec<MapThing>,
    pub bodyque: [usize; 32],
    pub bodyqueslot: usize,

    // thinkers
    pub mo: Vec<Mobj>,
    pub specials: Vec<crate::spec::Special>,
    pub thinkers: Vec<Th>,
    pub itemque: Vec<(MapThing, i32)>,
    pub iquehead: usize,
    pub iquetail: usize,
    pub onground: bool,

    pub m: crate::pmap::MapGlobals,
    pub validcount: i32,
    pub soundtarget: usize,
    pub bulletslope: i32,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: i32,
    pub corpsehit: usize,
    pub viletryx: i32,
    pub viletryy: i32,

    // specials
    pub activeceilings: [usize; 30],
    pub activeplats: [usize; 30],
    pub buttons: [crate::spec::Button; 16],
    pub switchlist: Vec<i32>,
    pub anims: Vec<crate::spec::Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub linespecials: Vec<usize>,
    pub leveltimer: Option<i32>,

    pub snd: crate::sound::Sound,
    pub st: crate::stbar::StBar,
    pub hu: crate::hud::Hud,
    pub wi: crate::wi::Wi,
    pub fin: crate::finale::Finale,
    pub am: crate::automap::Automap,
    /// set when the first level frame must be fully redrawn (ST_Start etc.)
    pub setsizeneeded: bool,
}

impl Game {
    pub fn new(res: Rc<Res>, gamemode: GameMode, gameversion: i32, nodeh: bool) -> Game {
        let mut states = STATES.to_vec();
        let mut strings = crate::deh::default_strings();
        let mut pars = [
            [0; 10],
            [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
            [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
            [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
            [0; 10],
        ];
        let mut cpars = [
            30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150,
            150, 300, 330, 420, 300, 180, 120, 30,
        ];
        if !nodeh {
            if let Some(n) = res.wad.check("DEHACKED") {
                crate::deh::apply(res.wad.data(n), &mut states, &mut strings, &mut pars, &mut cpars);
            }
        }
        let skyflatnum = res.flat(b"F_SKY1");
        let nt = res.textures.len() as i32;
        let nf = res.numflats as i32;
        let mut g = Game {
            states, mobjinfo: MOBJINFO.to_vec(), strings, pars, cpars, gamemode, gameversion, skyflatnum, skytexture: 0,
            gamestate: GameState::DemoScreen, gameaction: GameAction::Nothing, wipegamestate: Some(GameState::DemoScreen),
            gametic: 0, leveltime: 0, gameskill: 0, gameepisode: 1, gamemap: 1, paused: false, menuactive: false,
            usergame: false, viewactive: false, automapactive: false, netgame: false, netdemo: false, deathmatch: 0,
            respawnparm: false, fastparm: false, nomonsters: false, respawnmonsters: false, timer_arg: None, avg_arg: false,
            secretexit: false, wminfo: WbStart::default(), quit: false, advancedemo: false, demosequence: -1, pagetic: 0,
            pagename: "TITLEPIC", d_skill: 2, d_episode: 1, d_map: 1, loadname: String::new(), savegameslot: 0,
            savedescription: String::new(), demodata: vec![], demo_p: 0, defdemo: String::new(), demoplayback: false,
            singledemo: false, localcmd: Ticcmd::default(), gamekeyclear: false,
            players: [Player::new(), Player::new(), Player::new(), Player::new()],
            playeringame: [true, false, false, false], consoleplayer: 0, displayplayer: 0, rndindex: 0, prndindex: 0,
            totalkills: 0, totalitems: 0, totalsecret: 0, sectors: vec![], sides: vec![], lines: vec![], vertexes: vec![],
            segs: vec![], subsectors: vec![], nodes: vec![], linebuffer: vec![], reject: vec![], blockmaplump: vec![],
            bmapwidth: 0, bmapheight: 0, bmaporgx: 0, bmaporgy: 0, blocklinks: vec![],
            playerstarts: [MapThing::default(); 4], dmstarts: vec![], bodyque: [NIL; 32], bodyqueslot: 0, mo: vec![],
            specials: vec![], thinkers: vec![], itemque: vec![(MapThing::default(), 0); 128], iquehead: 0, iquetail: 0,
            onground: false, m: Default::default(), validcount: 1, soundtarget: NIL, bulletslope: 0, braintargets: vec![],
            braintargeton: 0, brain_easy: 0, corpsehit: NIL, viletryx: 0, viletryy: 0, activeceilings: [NIL; 30],
            activeplats: [NIL; 30], buttons: [Default::default(); 16], switchlist: vec![], anims: vec![],
            texturetranslation: (0..=nt).collect(), flattranslation: (0..=nf).collect(), linespecials: vec![],
            leveltimer: None, snd: Default::default(), st: Default::default(), hu: Default::default(),
            wi: Default::default(), fin: Default::default(), am: Default::default(), setsizeneeded: false, res,
        };
        g.init_switch_list();
        g.init_pic_anims();
        g
    }

    pub fn commercial(&self) -> bool {
        self.gamemode == GameMode::Commercial
    }
    pub fn text(&self, id: &str) -> String {
        self.strings.get(id).cloned().unwrap_or_else(|| id.to_string())
    }

    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xFF;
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
        self.rndindex = (self.rndindex + 1) & 0xFF;
        RNDTABLE[self.rndindex] as i32
    }

    // ------------------------------------------------------------ G_Ticker

    pub fn g_ticker(&mut self) {
        for i in 0..4 {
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
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = if i == self.consoleplayer { self.localcmd } else { Ticcmd::default() };
            if self.demoplayback {
                self.g_read_demo_ticcmd(i);
                if self.quit {
                    return;
                }
            }
            if self.players[i].cmd.forward > 0x32 && (self.gametic & 31) == 0 && ((self.gametic >> 5) & 3) as usize == i {
                let n = ["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"][i];
                self.players[self.consoleplayer].message = Some(format!("{}is turbo!", self.text(n)));
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        self.snd.pause_music(self.paused);
                    }
                    2 => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & 0x1C) >> 2) as i32;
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
            GameState::DemoScreen => self.d_page_ticker(),
        }
    }

    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.p_player_think(i);
            }
        }
        self.p_run_thinkers();
        self.p_update_specials();
        self.p_respawn_specials();
        self.leveltime += 1;
    }

    // ------------------------------------------------------------ level flow

    pub fn g_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.snd.pause_music(false);
        }
        let skill = skill.min(SK_NIGHTMARE);
        let mut episode = episode;
        let mut map = map;
        if self.gameversion >= EXE_ULTIMATE {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if episode > 1 && self.gamemode == GameMode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && !self.commercial() {
            map = 9;
        }
        self.rndindex = 0;
        self.prndindex = 0;
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics >>= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics <<= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() {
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
        let n: &[u8] = if self.commercial() {
            if self.gamemap < 12 {
                b"SKY1"
            } else if self.gamemap < 21 {
                b"SKY2"
            } else {
                b"SKY3"
            }
        } else {
            match self.gameepisode {
                2 => b"SKY2",
                3 => b"SKY3",
                4 => b"SKY4",
                _ => b"SKY1",
            }
        };
        self.skytexture = self.res.texture(n);
    }

    pub fn g_do_load_level(&mut self) {
        if self.wipegamestate == Some(GameState::Level) {
            self.wipegamestate = None;
        }
        self.gamestate = GameState::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.p_setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.gamekeyclear = true;
        self.paused = false;
    }

    pub fn g_deferred_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = ep;
        self.d_map = map;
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
        self.g_init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    // ------------------------------------------------------------ players

    pub fn g_player_reborn(&mut self, p: usize) {
        let old = std::mem::replace(&mut self.players[p], Player::new());
        let n = &mut self.players[p];
        n.frags = old.frags;
        n.killcount = old.killcount;
        n.itemcount = old.itemcount;
        n.secretcount = old.secretcount;
        n.usedown = true;
        n.attackdown = true;
        n.playerstate = PST_LIVE;
        n.health = 100;
        n.readyweapon = WP_PISTOL;
        n.pendingweapon = WP_PISTOL;
        n.weaponowned[0] = true;
        n.weaponowned[1] = true;
        n.ammo[AM_CLIP] = 50;
        n.maxammo = MAXAMMO;
    }

    fn g_check_spot(&mut self, playernum: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let pm = self.players[playernum].mo;
        if pm == NIL {
            for i in 0..playernum {
                let m = self.players[i].mo;
                if m != NIL && self.mo[m].x == x && self.mo[m].y == y {
                    return false;
                }
            }
            return true;
        }
        if !self.p_check_position(pm, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            self.p_remove_mobj(self.bodyque[self.bodyqueslot % 32]);
        }
        self.bodyque[self.bodyqueslot % 32] = pm;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = thing_angle(mt.angle) >> 19;
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let m = self.p_spawn_mobj(x + 20 * finecosine(an), y + 20 * finesine(an), fz, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.sound(Org::Mo(m), sfx_telept);
        }
        true
    }

    pub fn g_deathmatch_spawn_player(&mut self, p: usize) {
        let n = self.dmstarts.len() as i32;
        if n < 4 {
            fatal(&format!("Only {} deathmatch spots, 4 required", n));
        }
        for _ in 0..20 {
            let i = (self.p_random() % n) as usize;
            if self.g_check_spot(p, self.dmstarts[i]) {
                self.dmstarts[i].typ = p as i16 + 1;
                self.p_spawn_player(self.dmstarts[i]);
                return;
            }
        }
        self.p_spawn_player(self.playerstarts[p]);
    }

    fn g_do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        let m = self.players[p].mo;
        if m != NIL {
            self.mo[m].player = NIL;
        }
        if self.deathmatch != 0 {
            self.g_deathmatch_spawn_player(p);
            return;
        }
        if self.g_check_spot(p, self.playerstarts[p]) {
            self.p_spawn_player(self.playerstarts[p]);
            return;
        }
        for i in 0..4 {
            if self.g_check_spot(p, self.playerstarts[i]) {
                self.playerstarts[i].typ = p as i16 + 1;
                self.p_spawn_player(self.playerstarts[i]);
                self.playerstarts[i].typ = i as i16 + 1;
                return;
            }
        }
        self.p_spawn_player(self.playerstarts[p]);
    }

    // ------------------------------------------------------------ completion

    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.res.wad.check("map31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn g_do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                let m = p.mo;
                self.mo[m].flags &= !MF_SHADOW;
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        if !self.commercial() {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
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
                w.next = match self.gamemap {
                    31 | 32 => 15,
                    m => m,
                };
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => w.next = 3,
                2 => w.next = 5,
                3 => w.next = 6,
                4 => w.next = 2,
                _ => {}
            }
        } else {
            w.next = self.gamemap;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.partime = 35
            * if self.gamemode == GameMode::Commercial {
                self.cpars.get(self.gamemap as usize - 1).copied().unwrap_or(0)
            } else {
                self.pars.get(self.gameepisode as usize).map_or(0, |p| p[self.gamemap as usize])
            };
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                inn: self.playeringame[i],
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
                15 | 31 if self.secretexit => self.f_start_finale(),
                6 | 11 | 20 | 30 => self.f_start_finale(),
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

    pub fn g_deferred_play_demo(&mut self, name: &str) {
        self.defdemo = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn vanilla_version_code(&self) -> u8 {
        match self.gameversion {
            EXE_1_666 => 106,
            EXE_1_7 => 107,
            EXE_1_8 => 108,
            _ => 109,
        }
    }

    fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.defdemo.clone();
        self.demodata = if self.singledemo && std::path::Path::new(&name).is_file() {
            std::fs::read(&name).unwrap_or_else(|e| fatal(&format!("{}: {}", name, e)))
        } else {
            let n = self.res.wad.get(&name);
            self.res.wad.data(n).to_vec()
        };
        let d = &self.demodata;
        if d.is_empty() {
            fatal("Demo is empty");
        }
        let old = d[0] <= 4 && self.gameversion <= EXE_1_2;
        if !old && d[0] != self.vanilla_version_code() {
            fatal(&format!("Demo is from a different game version! (read {}, should be {})", d[0], self.vanilla_version_code()));
        }
        let mut p = if old { 0 } else { 1 };
        if d.len() < 13 {
            fatal("Demo is truncated");
        }
        let (skill, ep, map) = (d[p] as i32, d[p + 1] as i32, d[p + 2] as i32);
        p += 3;
        if old {
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
        } else {
            self.deathmatch = d[p] as i32;
            self.respawnparm = d[p + 1] != 0;
            self.fastparm = d[p + 2] != 0;
            self.nomonsters = d[p + 3] != 0;
            self.consoleplayer = d[p + 4] as usize & 3;
            p += 5;
        }
        for i in 0..4 {
            self.playeringame[i] = d[p + i] != 0;
        }
        self.demo_p = p + 4;
        if self.playeringame[1] {
            self.netgame = true;
            self.netdemo = true;
        }
        self.g_init_new(skill, ep, map);
        self.usergame = false;
        self.demoplayback = true;
    }

    fn g_read_demo_ticcmd(&mut self, i: usize) {
        let p = self.demo_p;
        if p >= self.demodata.len() || self.demodata[p] == 0x80 || p + 4 > self.demodata.len() {
            self.g_check_demo_status();
            return;
        }
        let d = &self.demodata[p..p + 4];
        let c = &mut self.players[i].cmd;
        c.forward = d[0] as i8;
        c.side = d[1] as i8;
        c.angleturn = ((d[2] as u16) << 8) as i16;
        c.buttons = d[3];
        self.demo_p += 4;
    }

    pub fn g_check_demo_status(&mut self) -> bool {
        if self.demoplayback {
            if self.singledemo {
                self.quit = true;
                return true;
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advancedemo = true;
            return true;
        }
        false
    }

    // ------------------------------------------------------------ title loop

    pub fn d_start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }
    fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advancedemo = true;
        }
    }
    pub fn d_do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let com = self.commercial();
        match self.demosequence {
            0 => {
                self.pagetic = if com { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC";
                self.change_music(if com { mus_dm2ttl } else { mus_intro }, false);
            }
            1 => self.g_deferred_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT";
            }
            3 => self.g_deferred_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if com {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC";
                    self.change_music(mus_dm2ttl, false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.gameversion >= EXE_ULTIMATE { "CREDIT" } else { "HELP2" };
                }
            }
            5 => self.g_deferred_play_demo("demo3"),
            _ => self.g_deferred_play_demo("demo4"),
        }
    }
}
