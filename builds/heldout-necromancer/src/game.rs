//! Central game state and the G_* state machine (spec ch01, ch04, ch12 §3, ch16).
use crate::deh::Strings;
use crate::hash::HashOut;
use crate::math::*;
use crate::tables::*;
use crate::wad::Wad;

pub const NIL: usize = usize::MAX;
pub const MF_THRALL: i32 = 0x1000_0000;
pub const MAXPLAYERS: usize = 4;
pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 2048 * FRACUNIT;

pub const SHAREWARE: i32 = 0;
pub const REGISTERED: i32 = 1;
pub const COMMERCIAL: i32 = 2;
pub const RETAIL: i32 = 3;

pub const EXE_1_2: i32 = 0;
pub const EXE_1_5: i32 = 1;
pub const EXE_1_666: i32 = 2;
pub const EXE_1_7: i32 = 3;
pub const EXE_1_8: i32 = 4;
pub const EXE_1_9: i32 = 5;
pub const EXE_HACX: i32 = 6;
pub const EXE_ULTIMATE: i32 = 7;
pub const EXE_FINAL: i32 = 8;
pub const EXE_FINAL2: i32 = 9;
pub const EXE_CHEX: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plut,
    Chex,
    Hacx,
    None,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gs {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ga {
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

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 0x80;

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

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Ticcmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}

#[derive(Clone, Copy, Debug)]
pub struct Mobj {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub snext: usize,
    pub sprev: usize,
    pub bnext: usize,
    pub bprev: usize,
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
    pub removed: bool,
}

impl Default for Mobj {
    fn default() -> Self {
        Mobj {
            x: 0, y: 0, z: 0, snext: NIL, sprev: NIL, bnext: NIL, bprev: NIL, angle: 0, sprite: 0, frame: 0,
            subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0, typ: 0,
            tics: 0, state: 0, flags: 0, health: 0, movedir: 0, movecount: 0, target: NIL, reactiontime: 0,
            threshold: 0, player: NIL, lastlook: 0, spawnpoint: MapThing::default(), tracer: NIL, removed: false,
        }
    }
}

impl Mobj {
    pub fn is_thrall(&self) -> bool {
        self.flags & MF_THRALL != 0
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp {
    pub state: usize, // 0 = none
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
    pub colormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            mo: NIL, playerstate: 0, cmd: Ticcmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0,
            health: 0, armorpoints: 0, armortype: 0, powers: [0; 6], cards: [false; 6], backpack: false,
            frags: [0; 4], readyweapon: 0, pendingweapon: 0, weaponowned: [false; 9], ammo: [0; 4],
            maxammo: [0; 4], attackdown: false, usedown: false, cheats: 0, refire: 0, killcount: 0,
            itemcount: 0, secretcount: 0, message: None, damagecount: 0, bonuscount: 0, attacker: NIL,
            extralight: 0, fixedcolormap: 0, colormap: 0, psprites: [Psp::default(); 2], didsecret: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Th {
    Mobj(usize),
    Spec(usize),
}

/// Origin of a sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Org {
    Null,
    Mobj(usize),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Copy, Default, Debug)]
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

/// Command-line / configuration switches.
#[derive(Clone, Debug)]
pub struct Opts {
    pub nodraw: bool,
    pub timer: Option<i32>,
    pub avg: bool,
    pub turbo: i32,
    pub screenblocks: i32,
    pub detail: i32,
    pub show_messages: bool,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub mouse_sens: i32,
    pub usegamma: usize,
    pub channels: usize,
}

impl Default for Opts {
    fn default() -> Self {
        Opts {
            nodraw: false, timer: None, avg: false, turbo: 100, screenblocks: 9, detail: 0, show_messages: true,
            sfx_volume: 8, music_volume: 8, mouse_sens: 5, usegamma: 0, channels: 3,
        }
    }
}

pub struct Game {
    pub wad: Wad,
    pub strings: Strings,
    pub opts: Opts,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub pars: [[i32; 10]; 5],
    pub cpars: [i32; 32],

    pub gamemode: i32,
    pub mission: Mission,
    pub gameversion: i32,
    pub modifiedgame: bool,

    // random
    pub prnd: usize,
    pub rnd: usize,

    // flow
    pub gameaction: Ga,
    pub gamestate: Gs,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub paused: bool,
    pub usergame: bool,
    pub netgame: bool,
    pub netdemo: bool,
    pub deathmatch: i32,
    pub viewactive: bool,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gametic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub secretexit: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub wminfo: WbStart,
    pub skytexture: usize,
    pub quit: bool,
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,
    /// gamestate at the last D_Display; None forces a wipe.
    pub wipegamestate: Option<Gs>,

    // demo
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,

    // save
    pub savename: String,
    pub savedescription: String,
    pub savegameslot: i32,
    pub sendsave: bool,
    pub sendpause: bool,

    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub localcmd: Ticcmd,
    pub input: crate::input::Input,

    // level
    pub lv: crate::level::Level,
    pub leveltime: i32,
    pub mo: Vec<Mobj>,
    pub thinkers: Vec<Th>,
    pub specs: Vec<crate::spec::Spec>,
    pub playerstarts: [MapThing; 4],
    pub dmstarts: Vec<MapThing>,
    pub bodyque: [usize; 32],
    pub bodyqueslot: usize,
    pub itemque: [(MapThing, i32); 128],
    pub iquehead: usize,
    pub iquetail: usize,
    pub onground: bool,
    pub mv: crate::map::MoveState,
    pub sp: crate::spec::SpecState,
    pub en: crate::enemy::EnemyState,
    pub validcount: i32,

    // presentation
    pub gfx: crate::gfx::Gfx,
    pub vid: crate::video::Video,
    pub r: crate::render::Render,
    pub st: crate::st::St,
    pub hu: crate::hu::Hu,
    pub am: crate::am::Am,
    pub menu: crate::menu::Menu,
    pub wi: crate::wi::Wi,
    pub fin: crate::finale::Finale,
    pub snd: crate::sound::Sound,
    pub disp: crate::display::Display,
    pub hash: HashOut,
}

impl Game {
    pub fn p_random(&mut self) -> i32 {
        self.prnd = (self.prnd + 1) & 255;
        RNDTABLE[self.prnd] as i32
    }
    pub fn m_random(&mut self) -> i32 {
        self.rnd = (self.rnd + 1) & 255;
        RNDTABLE[self.rnd] as i32
    }
    /// P_Random() - P_Random(), left first.
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        a - self.p_random()
    }
    pub fn s(&self, name: &str) -> String {
        self.strings.get(name).to_string()
    }
    pub fn ult(&self) -> bool {
        self.gameversion >= EXE_ULTIMATE
    }
    pub fn commercial(&self) -> bool {
        self.gamemode == COMMERCIAL
    }

    // ---------------------------------------------------------------- new game

    pub fn defered_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = ep;
        self.d_map = map;
        self.gameaction = Ga::NewGame;
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.clear_net_flags();
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = Ga::Nothing;
    }

    fn clear_net_flags(&mut self) {
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [self.playeringame[0], false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
    }

    pub fn sky_for_map(&self) -> usize {
        let name = if self.commercial() {
            match self.gamemap {
                i32::MIN..=11 => "SKY1".to_string(),
                12..=20 => "SKY2".to_string(),
                _ => "SKY3".to_string(),
            }
        } else {
            format!("SKY{}", self.gameepisode)
        };
        self.gfx.texture_num(name.as_bytes())
    }

    pub fn init_new(&mut self, skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.s_resume_sound();
        }
        let skill = skill.min(4);
        if self.ult() {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if episode > 1 && self.gamemode == SHAREWARE {
            episode = 1;
        }
        map = map.max(1);
        if map > 9 && !self.commercial() {
            map = 9;
        }
        self.rnd = 0;
        self.prnd = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        let speeds = |g: &mut Game, b: i32, h: i32, t: i32| {
            g.mobjinfo[MT_BRUISERSHOT].speed = b * FRACUNIT;
            g.mobjinfo[MT_HEADSHOT].speed = h * FRACUNIT;
            g.mobjinfo[MT_TROOPSHOT].speed = t * FRACUNIT;
        };
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics >>= 1;
            }
            speeds(self, 20, 20, 20);
        } else if skill != 4 && self.gameskill == 4 {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics <<= 1;
            }
            speeds(self, 15, 10, 10);
        }
        for p in self.players.iter_mut() {
            p.playerstate = PST_REBORN;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.am.active = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.skytexture = self.sky_for_map();
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        if self.commercial() && matches!(self.gameversion, EXE_FINAL2 | EXE_CHEX) {
            self.skytexture = self.sky_for_map();
        }
        if self.wipegamestate == Some(Gs::Level) {
            self.wipegamestate = None;
        }
        self.gamestate = Gs::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = Ga::Nothing;
        self.input.clear();
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
    }

    // ---------------------------------------------------------------- players

    pub fn player_reborn(&mut self, i: usize) {
        let o = &self.players[i];
        let mut p = Player {
            frags: o.frags,
            killcount: o.killcount,
            itemcount: o.itemcount,
            secretcount: o.secretcount,
            usedown: true,
            attackdown: true,
            playerstate: PST_LIVE,
            health: 100,
            readyweapon: WP_PISTOL,
            pendingweapon: WP_PISTOL,
            maxammo: MAXAMMO,
            ..Player::default()
        };
        p.weaponowned[0] = true;
        p.weaponowned[1] = true;
        p.ammo[AM_CLIP] = 50;
        self.players[i] = p;
    }

    fn player_finish_level(&mut self, i: usize) {
        let p = &mut self.players[i];
        p.powers = [0; 6];
        p.cards = [false; 6];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        self.mo[p.mo].flags &= !MF_SHADOW;
    }

    fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let (x, y) = ((mt.x as i32) << 16, (mt.y as i32) << 16);
        if self.players[pn].mo == NIL {
            for i in 0..pn {
                let m = self.players[i].mo;
                if m != NIL && self.mo[m].x == x && self.mo[m].y == y {
                    return false;
                }
            }
            return true;
        }
        let pm = self.players[pn].mo;
        if !self.check_position(pm, x, y) {
            return false;
        }
        let slot = self.bodyqueslot % 32;
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[slot];
            if !self.mo[old].removed {
                self.remove_mobj(old);
            }
        }
        self.bodyque[slot] = pm;
        self.bodyqueslot += 1;
        let ss = self.lv.point_in_subsector(x, y);
        let an = fine(deg_to_angle(mt.angle));
        let fz = self.lv.sectors[self.lv.subs[ss].sector].floorheight;
        let mo = self.spawn_mobj(x + 20 * cos(an), y + 20 * sin(an), fz, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.s_start(Org::Mobj(mo), sfx_telept);
        }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let sel = self.dmstarts.len();
        if sel < 4 {
            panic!("Only {sel} deathmatch spots, 4 required");
        }
        for _ in 0..20 {
            let i = self.p_random() as usize % sel;
            if self.check_spot(pn, self.dmstarts[i]) {
                self.dmstarts[i].typ = pn as i16 + 1;
                self.spawn_player(self.dmstarts[i]);
                return;
            }
        }
        self.spawn_player(self.playerstarts[pn]);
    }

    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = Ga::LoadLevel;
            return;
        }
        let m = self.players[pn].mo;
        self.mo[m].player = NIL;
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn);
            return;
        }
        if self.check_spot(pn, self.playerstarts[pn]) {
            self.spawn_player(self.playerstarts[pn]);
            return;
        }
        for i in 0..4 {
            if self.check_spot(pn, self.playerstarts[i]) {
                self.playerstarts[i].typ = pn as i16 + 1;
                self.spawn_player(self.playerstarts[i]);
                self.playerstarts[i].typ = i as i16 + 1;
                return;
            }
        }
        self.spawn_player(self.playerstarts[pn]);
    }

    // ---------------------------------------------------------------- level end

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = Ga::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.check("MAP31").is_none());
        self.gameaction = Ga::Completed;
    }

    fn do_completed(&mut self) {
        self.gameaction = Ga::Nothing;
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.am.active {
            self.am_stop();
        }
        let map = self.gamemap;
        if !self.commercial() {
            if map == 8 || (self.gameversion == EXE_CHEX && map == 5) {
                self.gameaction = Ga::Victory;
                return;
            }
            if map == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = map - 1;
        if self.gamemode == COMMERCIAL {
            if self.secretexit {
                match map {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {}
                }
            } else {
                w.next = if map == 31 || map == 32 { 15 } else { map };
            }
        } else if self.secretexit {
            w.next = 8;
        } else if map == 9 {
            w.next = match self.gameepisode {
                1 => 3,
                2 => 5,
                3 => 6,
                4 => 2,
                _ => w.next,
            };
        } else {
            w.next = map;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.partime = 35
            * if self.gamemode == COMMERCIAL {
                *self.cpars.get(map as usize - 1).unwrap_or(&0)
            } else {
                self.pars.get(self.gameepisode as usize).map_or(0, |p| p[map as usize])
            };
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                in_: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.gamestate = Gs::Intermission;
        self.viewactive = false;
        self.am.active = false;
        self.wi_start();
    }

    pub fn world_done(&mut self) {
        self.gameaction = Ga::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.commercial() {
            match self.gamemap {
                15 | 31 if self.secretexit => self.f_start(),
                6 | 11 | 20 | 30 => self.f_start(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = Gs::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = Ga::Nothing;
        self.viewactive = true;
    }

    // ---------------------------------------------------------------- demos

    pub fn defered_play_demo(&mut self, name: &str) {
        self.demoname = name.to_string();
        self.gameaction = Ga::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = Ga::Nothing;
        let d = self.wad.by_name(&self.demoname).to_vec();
        let vanilla = match self.gameversion {
            EXE_1_666 => 106,
            EXE_1_7 => 107,
            EXE_1_8 => 108,
            _ => 109,
        };
        let v = *d.first().unwrap_or(&255) as i32;
        let old = v <= 4 && self.gameversion <= EXE_1_2;
        if v != vanilla && !old {
            panic!("Demo is from a different game version! (read {v}, should be {vanilla})");
        }
        let mut p = if old { 0 } else { 1 };
        let mut next = || {
            p += 1;
            *d.get(p - 1).unwrap_or(&0)
        };
        let (skill, episode, map) = (next() as i32, next() as i32, next() as i32);
        let o = if old { [0; 5] } else { [next(), next(), next(), next(), next()] };
        self.deathmatch = o[0] as i32;
        self.respawnparm = o[1] != 0;
        self.fastparm = o[2] != 0;
        self.nomonsters = o[3] != 0;
        self.consoleplayer = (o[4] & 3) as usize;
        for i in 0..4 {
            self.playeringame[i] = next() != 0;
        }
        self.demo_p = p;
        self.demobuffer = d;
        if self.playeringame[1] {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
        // chapter 13 #31: the face background is chosen at startup, see st.rs
    }

    fn read_demo_ticcmd(&mut self, i: usize) {
        let p = self.demo_p;
        if p + 4 > self.demobuffer.len() || self.demobuffer[p] == 0x80 {
            self.check_demo_status();
            return;
        }
        let b = &self.demobuffer[p..p + 4];
        let c = &mut self.players[i].cmd;
        c.forwardmove = b[0] as i8;
        c.sidemove = b[1] as i8;
        c.angleturn = ((b[2] as u16) << 8) as i16;
        c.buttons = b[3];
        self.demo_p += 4;
    }

    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demoname = format!("{name}.lmp");
        self.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        let mut b = vec![
            109, self.gameskill as u8, self.gameepisode as u8, self.gamemap as u8, self.deathmatch as u8,
            self.respawnparm as u8, self.fastparm as u8, self.nomonsters as u8, self.consoleplayer as u8,
        ];
        b.extend(self.playeringame.iter().map(|&p| p as u8));
        self.demobuffer = b;
    }

    fn write_demo_ticcmd(&mut self, i: usize) {
        if self.input.keydown[b'q' as usize] {
            self.check_demo_status();
            return;
        }
        let c = &mut self.players[i].cmd;
        let turn = ((c.angleturn as i32 + 128) >> 8) as u8;
        self.demobuffer.extend([c.forwardmove as u8, c.sidemove as u8, turn, c.buttons]);
        c.angleturn = ((turn as u16) << 8) as i16;
    }

    pub fn check_demo_status(&mut self) -> bool {
        if self.demoplayback {
            if self.singledemo {
                self.quit = true;
                return true;
            }
            self.demoplayback = false;
            self.clear_net_flags();
            self.advancedemo = true;
            return true;
        }
        if self.demorecording {
            self.demobuffer.push(0x80);
            match std::fs::write(&self.demoname, &self.demobuffer) {
                Ok(()) => eprintln!("Demo {} recorded", self.demoname),
                Err(e) => eprintln!("could not write {}: {e}", self.demoname),
            }
            self.demorecording = false;
            self.quit = true;
        }
        false
    }

    // ---------------------------------------------------------------- attract loop

    pub fn start_title(&mut self) {
        self.gameaction = Ga::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = Ga::Nothing;
        let n = if matches!(self.gameversion, EXE_ULTIMATE | EXE_FINAL) { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let com = self.commercial();
        let page = |g: &mut Game, name, tics| {
            g.pagename = name;
            g.pagetic = tics;
            g.gamestate = Gs::DemoScreen;
        };
        match self.demosequence {
            0 => {
                page(self, "TITLEPIC", if com { 385 } else { 170 });
                self.s_change_music(if com { mus_dm2ttl } else { mus_intro }, false);
            }
            1 => self.defered_play_demo("demo1"),
            2 => page(self, "CREDIT", 200),
            3 => self.defered_play_demo("demo2"),
            4 => {
                if com {
                    page(self, "TITLEPIC", 385);
                    self.s_change_music(mus_dm2ttl, false);
                } else {
                    let p = if self.ult() { "CREDIT" } else { "HELP2" };
                    page(self, p, 200);
                }
            }
            5 => self.defered_play_demo("demo3"),
            _ => self.defered_play_demo("demo4"),
        }
    }

    // ---------------------------------------------------------------- ticker

    /// One iteration of the per-tic order of ch01 §4.3.
    pub fn run_tic(&mut self) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        self.m_ticker();
        self.g_ticker();
        if !self.quit {
            self.gametic += 1;
        }
    }

    fn g_ticker(&mut self) {
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.do_reborn(i);
            }
        }
        loop {
            match self.gameaction {
                Ga::Nothing => break,
                Ga::LoadLevel => self.do_load_level(),
                Ga::NewGame => self.do_new_game(),
                Ga::LoadGame => self.do_load_game(),
                Ga::SaveGame => self.do_save_game(),
                Ga::PlayDemo => self.do_play_demo(),
                Ga::Completed => self.do_completed(),
                Ga::Victory => self.f_start(),
                Ga::WorldDone => self.do_world_done(),
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = if i == self.consoleplayer { self.localcmd } else { Ticcmd::default() };
            if self.demoplayback {
                self.read_demo_ticcmd(i);
            }
            if self.demorecording {
                self.write_demo_ticcmd(i);
            }
            if self.quit {
                return;
            }
            if self.players[i].cmd.forwardmove > 0x32
                && (self.gametic & 31) == 0
                && ((self.gametic >> 5) & 3) == i as i32
            {
                let name = self.s(["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"][i]);
                self.players[self.consoleplayer].message = Some(format!("{name}is turbo!"));
            }
        }
        for i in 0..4 {
            let b = self.players[i].cmd.buttons;
            if self.playeringame[i] && b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause_sound();
                        } else {
                            self.s_resume_sound();
                        }
                    }
                    2 => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & 0x1C) >> 2) as i32;
                        self.gameaction = Ga::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            Gs::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            Gs::Intermission => self.wi_ticker(),
            Gs::Finale => self.f_ticker(),
            Gs::DemoScreen => {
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
        if !self.netgame
            && self.menu.active
            && !self.demoplayback
            && self.players[self.consoleplayer].viewz != 1
        {
            return;
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Th::Mobj(m) => {
                    if !self.mo[m].removed {
                        self.mobj_thinker(m);
                    }
                }
                Th::Spec(s) => {
                    if !self.specs[s].removed && !self.specs[s].stasis {
                        self.run_spec(s);
                    }
                }
            }
            i += 1;
        }
        let (mo, specs) = (&self.mo, &self.specs);
        self.thinkers.retain(|t| match *t {
            Th::Mobj(m) => !mo[m].removed,
            Th::Spec(s) => !specs[s].removed,
        });
    }
}
