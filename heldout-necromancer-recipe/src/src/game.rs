//! The game state and game flow (chapters 01, 03 §3, 12).
use crate::defs::*;
use crate::fixed::*;
use crate::info::*;
use crate::level::*;
use crate::textures::TexData;
use crate::wad::*;
use std::collections::HashMap;

pub const BODYQUESIZE: usize = 32;
pub const ITEMQUESIZE: usize = 128;
pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;
pub const DEMOMARKER: u8 = 0x80;

thread_local! {
    static REC_SNAPSHOT: std::cell::RefCell<Option<(String, Vec<u8>)>> = std::cell::RefCell::new(None);
    pub static FATAL_HOOK: std::cell::RefCell<Option<Box<dyn Fn()>>> = std::cell::RefCell::new(None);
}
/// Called before a fatal error ends the program: writes a recording that is being made.
pub fn fatal_hook() {
    FATAL_HOOK.with(|h| { if let Some(f) = h.borrow_mut().take() { f(); } });
}

#[derive(Clone, Copy, Default)]
pub struct Intercept { pub frac: Fixed, pub is_line: bool, pub idx: usize }

#[derive(Clone, Copy, Default)]
pub struct Divline { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trav { Aim, Shoot, Use, Slide }

pub struct Anim { pub istexture: bool, pub picnum: i32, pub basepic: i32, pub numpics: i32, pub speed: i32 }

pub struct Texts {
    pub map: HashMap<&'static str, String>,
}
impl Texts {
    pub fn new() -> Texts {
        let mut map = HashMap::new();
        for (k, t, _) in TEXTS.iter() { map.insert(*k, t.to_string()); }
        Texts { map }
    }
    pub fn get(&self, k: &str) -> &str { self.map.get(k).map(|s| s.as_str()).unwrap_or("") }
}

pub struct Game {
    // ---- static data ----
    pub wad: Wad,
    pub td: TexData,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: Texts,
    pub cheat_codes: HashMap<&'static str, Vec<u8>>,
    pub gamemode: GameMode,
    pub gameversion: GameVersion,
    pub gamemission: GameMission,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub deh_initial_health: i32,
    pub deh_initial_bullets: i32,
    pub variant: bool,

    // ---- options ----
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub netdemo: bool,
    pub solonet: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub ticdup: i32,
    pub timelimit: i32,
    pub turbo_scale: i32,
    pub nodraw: bool,
    pub devparm: bool,

    // ---- flow ----
    pub gameaction: GameAction,
    pub gamestate: GameState,
    pub paused: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub viewactive: bool,
    pub usergame: bool,
    pub gametic: i32,
    pub leveltime: i32,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_name: String,
    pub turbodetected: [bool; MAXPLAYERS],
    pub netcmds: [TicCmd; MAXPLAYERS],
    pub consistancy: [[i16; 128]; MAXPLAYERS],
    pub wipe_pending: bool,
    pub screenshot_requested: bool,
    pub automap_hides_view: bool,

    // demos
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub defdemoname: String,
    pub demo_maxsize: usize,
    pub starttime: u64,
    pub demo_quit_key: bool,

    // title loop
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,

    // ---- level ----
    pub rng: Rng,
    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Mover>,
    pub thinkers: Vec<Option<Thinker>>,
    pub players: [Player; MAXPLAYERS],
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub playerstart_known: [bool; MAXPLAYERS],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: [Option<usize>; BODYQUESIZE],
    pub bodyqueslot: usize,
    pub itemrespawnque: [MapThing; ITEMQUESIZE],
    pub itemrespawntime: [i32; ITEMQUESIZE],
    pub iquehead: usize,
    pub iquetail: usize,
    pub activeceilings: [Option<usize>; MAXCEILINGS],
    pub activeplats: [Option<usize>; MAXPLATS],
    pub buttonlist: [Button; MAXBUTTONS],
    pub linespeciallist: Vec<usize>,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub anims: Vec<Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // ---- results that outlive a rule (chapter 05 §0.2) ----
    pub tmthing: Option<usize>,
    pub tmflags: u32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub validcount: i32,
    pub attackrange: Fixed,
    pub linetarget: Option<usize>,
    pub shootthing: Option<usize>,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub bulletslope: Fixed,
    pub bombsource: Option<usize>,
    pub bombspot: usize,
    pub bombdamage: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_change_sector: bool,
    pub onground: bool,
    pub usething: usize,
    pub slidemo: usize,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub intercepts: Vec<Intercept>,
    pub trace: Divline,
    pub vileobj: usize,
    pub corpsehit: Option<usize>,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub sightzstart: Fixed,
    pub s_topslope: Fixed,
    pub s_bottomslope: Fixed,
    pub strace: Divline,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub soundtarget_mo: Option<usize>,
    pub level_lumpnum: usize,
    pub coop_frags_shown: bool,

    // ---- other parts ----
    pub snd: crate::sound::SoundState,
    pub video: crate::video::Video,
    pub rend: crate::render::RenderState,
    pub ui: crate::ui::Ui,
    pub input: crate::input::InputState,
}

impl Game {
    // ---------- helpers ----------
    #[inline]
    pub fn mo(&self, i: usize) -> &Mobj { &self.mobjs[i] }
    #[inline]
    pub fn mom(&mut self, i: usize) -> &mut Mobj { &mut self.mobjs[i] }
    #[inline]
    pub fn info(&self, i: usize) -> &MobjInfo { &self.mobjinfo[self.mobjs[i].type_] }
    #[inline]
    pub fn mo_sector(&self, i: usize) -> usize { self.level.subsectors[self.mobjs[i].subsector].sector }
    pub fn p_random(&mut self) -> i32 { self.rng.p_random() }
    pub fn m_random(&mut self) -> i32 { self.rng.m_random() }
    pub fn p_subrandom(&mut self) -> i32 { self.rng.p_subrandom() }
    pub fn text(&self, k: &str) -> String { self.texts.get(k).to_string() }
    pub fn is_commercial(&self) -> bool { self.gamemode == GameMode::Commercial }

    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(Some(t));
        self.thinkers.len() - 1
    }

    pub fn add_mover(&mut self, kind: MoverKind) -> usize {
        let id = self.movers.len();
        let th = self.add_thinker(Thinker::Mover(id));
        self.movers.push(Mover { kind, removed: false, thinker: th });
        id
    }

    pub fn remove_mover(&mut self, id: usize) {
        if self.movers[id].removed { return; }
        self.movers[id].removed = true;
        let th = self.movers[id].thinker;
        self.thinkers[th] = None;
    }

    /// All live objects in order of creation.
    pub fn mobjs_in_order(&self) -> Vec<usize> {
        self.thinkers.iter().filter_map(|t| match t { Some(Thinker::Mobj(i)) => Some(*i), _ => None }).collect()
    }

    fn compact_thinkers(&mut self) {
        let mut out = Vec::with_capacity(self.thinkers.len());
        for t in self.thinkers.drain(..) {
            if let Some(t) = t {
                let idx = out.len();
                match t {
                    Thinker::Mobj(i) => self.mobjs[i].thinker = idx,
                    Thinker::Mover(i) => self.movers[i].thinker = idx,
                }
                out.push(Some(t));
            }
        }
        self.thinkers = out;
    }

    /// P_RunThinkers
    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            if let Some(t) = self.thinkers[i] {
                match t {
                    Thinker::Mobj(m) => self.mobj_thinker(m),
                    Thinker::Mover(m) => self.mover_thinker(m),
                }
            }
            i += 1;
        }
        if self.thinkers.len() > 64 && self.thinkers.iter().filter(|t| t.is_none()).count() * 2 > self.thinkers.len() {
            self.compact_thinkers();
        }
    }

    /// P_Ticker
    pub fn p_ticker(&mut self) {
        if self.paused { return; }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] { self.player_think(i); }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    // ---------- tic ----------
    /// G_Ticker up to and including the phase's work. Steps 3-7 of chapter 01 §3.1.
    pub fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn { self.g_do_reborn(i); }
        }
        let mut guard = 0;
        while self.gameaction != GameAction::Nothing {
            guard += 1;
            if guard > 100 { break; }
            match self.gameaction {
                GameAction::LoadLevel => self.g_do_load_level(),
                GameAction::NewGame => self.g_do_new_game(),
                GameAction::LoadGame => self.g_do_load_game(),
                GameAction::SaveGame => self.g_do_save_game(),
                GameAction::PlayDemo => self.g_do_play_demo(),
                GameAction::Completed => self.g_do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.g_do_world_done(),
                GameAction::Screenshot => { self.screenshot_requested = true; self.gameaction = GameAction::Nothing; }
                GameAction::Nothing => {}
            }
        }
        // commands
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let mut cmd = self.netcmds[i];
            if self.demoplayback {
                if !self.g_read_demo_ticcmd(&mut cmd) {
                    // playback ended in the middle of this tic
                    if !self.playeringame[i] { continue; }
                    cmd = self.netcmds[i];
                }
            }
            if self.demorecording { self.g_write_demo_ticcmd(&mut cmd); }
            self.players[i].cmd = cmd;
            if cmd.forwardmove as i32 > 50 { self.turbodetected[i] = true; }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                let names = ["Green", "Indigo", "Brown", "Red"];
                let msg = format!("{}:  is turbo!", names[i]);
                self.players[self.consoleplayer].message = Some(msg);
                self.turbodetected[i] = false;
            }
            if self.netgame && !self.netdemo && self.gametic % self.ticdup == 0 {
                let buf = ((self.gametic / self.ticdup) % 128) as usize;
                if self.gametic > 128 && cmd.consistancy != self.consistancy[i][buf] {
                    fatal(&format!("consistency failure ({} should be {})", cmd.consistancy, self.consistancy[i][buf]));
                }
                self.consistancy[i][buf] = match self.players[i].mo {
                    Some(m) => (self.mobjs[m].x & 0xff) as i16,
                    None => self.rng.rndindex as i16,
                };
            }
        }
        // special buttons
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused { self.pause_sound(); } else { self.resume_sound(); }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() { self.savedescription = "NET GAME".to_string(); }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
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

    // ---------- starting games and levels ----------
    pub fn g_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let mut skill = skill;
        let mut episode = episode;
        let mut map = map;
        if self.paused { self.paused = false; self.resume_sound(); }
        if skill > 4 { skill = 4; }
        if self.gameversion >= GameVersion::Ultimate {
            if episode == 0 { episode = 4; }
        } else {
            if episode < 1 { episode = 1; }
            if episode > 3 { episode = 3; }
        }
        if self.gamemode == GameMode::Shareware && episode > 1 { episode = 1; }
        if map < 1 { map = 1; }
        if map > 9 && self.gamemode != GameMode::Commercial { map = 9; }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 { self.states[i].tics >>= 1; }
            self.mobjinfo[MT_BARONSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_CACODEMONSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_IMPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 { self.states[i].tics <<= 1; }
            self.mobjinfo[MT_BARONSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_CACODEMONSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_IMPSHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS { self.players[i].playerstate = PlayerState::Reborn; }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        // sky
        let skyname = if self.gamemode == GameMode::Commercial {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode { 1 => "SKY1", 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" }
        };
        self.skytexture = self.td.check_texture(skyname.as_bytes()).max(0);
        self.automap_hides_view = false;
        self.g_do_load_level();
    }

    pub fn g_do_load_level(&mut self) {
        self.wipe_pending = true;
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.p_setup_level();
        self.trace("level start");
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.turbodetected = [false; 4];
        self.input.clear_for_level();
        self.paused = false;
    }

    pub fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..MAXPLAYERS { self.playeringame[i] = false; }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.g_init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    pub fn g_defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    pub fn g_player_reborn(&mut self, p: usize) {
        let frags = self.players[p].frags;
        let killcount = self.players[p].killcount;
        let itemcount = self.players[p].itemcount;
        let secretcount = self.players[p].secretcount;
        let mut pl = Player::default();
        pl.frags = frags;
        pl.killcount = killcount;
        pl.itemcount = itemcount;
        pl.secretcount = secretcount;
        pl.usedown = true;
        pl.attackdown = true;
        pl.playerstate = PlayerState::Live;
        pl.health = self.deh_initial_health;
        pl.readyweapon = WP_PISTOL;
        pl.pendingweapon = WP_PISTOL;
        pl.weaponowned[WP_FIST] = true;
        pl.weaponowned[WP_PISTOL] = true;
        pl.ammo[AM_CLIP] = self.deh_initial_bullets;
        pl.maxammo = MAXAMMO;
        self.players[p] = pl;
    }

    /// G_CheckSpot
    pub fn g_check_spot(&mut self, playernum: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let Some(pmo) = self.players[playernum].mo else {
            for i in 0..playernum {
                if !self.playeringame[i] { continue; }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y { return false; }
                }
            }
            return true;
        };
        if !self.check_position(pmo, x, y) { return false; }
        if self.bodyqueslot >= BODYQUESIZE {
            if let Some(old) = self.bodyque[self.bodyqueslot % BODYQUESIZE] { self.remove_mobj(old); }
        }
        self.bodyque[self.bodyqueslot % BODYQUESIZE] = Some(pmo);
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        let dir = (ANG45.wrapping_mul((mt.angle as i32 / 45) as u32) >> 29) as usize;
        const SHIFT: [(i32, i32); 8] = [(1310700, 500), (926460, 927160), (-500, 1310700), (-927160, 926460), (500, 876761216), (1311720, -1309700), (500, 500), (927160, 1311720)];
        let (xa, ya) = SHIFT[dir];
        let fz = self.level.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x.wrapping_add(xa), y.wrapping_add(ya), fz, MT_TELEPORTFOG);
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound(SoundOrigin::Mobj(mo), SFX_TELEPT); }
        true
    }

    pub fn g_deathmatch_spawn_player(&mut self, playernum: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 { fatal(&format!("Only {} deathmatch spots, 4 required", selections)); }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let mt = self.deathmatchstarts[i];
            if self.g_check_spot(playernum, mt) {
                let mut mt2 = mt;
                mt2.type_ = playernum as i16 + 1;
                self.deathmatchstarts[i] = mt2;
                self.spawn_player(mt2);
                return;
            }
        }
        if self.playerstart_known[playernum] {
            let mt = self.playerstarts[playernum];
            self.spawn_player(mt);
        } else if self.players[playernum].mo.is_none() {
            fatal("no player start for deathmatch");
        }
    }

    pub fn g_do_reborn(&mut self, playernum: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(m) = self.players[playernum].mo { self.mobjs[m].player = None; }
        if self.deathmatch != 0 {
            self.g_deathmatch_spawn_player(playernum);
            return;
        }
        let own = self.playerstarts[playernum];
        if self.g_check_spot(playernum, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let st = self.playerstarts[i];
            if self.g_check_spot(playernum, st) {
                let mut s2 = st;
                s2.type_ = playernum as i16 + 1;
                self.spawn_player(s2);
                return;
            }
        }
        self.spawn_player(own);
    }

    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    pub fn g_player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; NUMPOWERS];
        pl.cards = [false; 6];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        if let Some(m) = pl.mo { self.mobjs[m].flags &= !MF_SHADOW; }
    }

    /// Variant event trace (hidden test switch NECRO_VTRACE).
    pub fn vtrace_on() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("NECRO_VTRACE").is_some())
    }
    pub fn vtrace(&self, msg: std::fmt::Arguments) {
        if Game::vtrace_on() { eprintln!("V lt={} {}", self.leveltime, msg); }
    }

    pub fn trace(&self, what: &str) {
        if std::env::var_os("NECRO_TRACE").is_none() { return; }
        let p = &self.players[self.consoleplayer];
        let (x, y) = p.mo.map(|m| (self.mobjs[m].x >> 16, self.mobjs[m].y >> 16)).unwrap_or((0, 0));
        eprintln!("[{}] tic {} E{}M{} lt {} {} hp {} kills {}/{} items {} secret {} pos {},{} rnd {}",
            what, self.gametic, self.gameepisode, self.gamemap, self.leveltime, if self.variant {"V"} else {"B"},
            p.health, p.killcount, self.totalkills, p.itemcount, p.secretcount, x, y, self.rng.prndindex);
    }

    pub fn g_do_completed(&mut self) {
        self.trace("completed");
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS { if self.playeringame[i] { self.g_player_finish_level(i); } }
        if self.automapactive { self.am_stop(); }
        self.automap_hides_view = true;
        if self.gamemode != GameMode::Commercial {
            match self.gamemap {
                8 => { self.gameaction = GameAction::Victory; return; }
                9 => { for i in 0..MAXPLAYERS { self.players[i].didsecret = true; } }
                _ => {}
            }
        }
        let cp = self.consoleplayer;
        self.wminfo.didsecret = self.players[cp].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap { 15 => self.wminfo.next = 30, 31 => self.wminfo.next = 31, _ => {} }
            } else {
                match self.gamemap { 31 | 32 => self.wminfo.next = 15, _ => self.wminfo.next = self.gamemap }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode { 1 => self.wminfo.next = 3, 2 => self.wminfo.next = 5, 3 => self.wminfo.next = 6, 4 => self.wminfo.next = 2, _ => {} }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        const PARS: [[i32; 10]; 4] = [
            [0; 10],
            [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
            [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
            [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
        ];
        const CPARS: [i32; 32] = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30];
        let cpar = |m: i32| -> i32 { if m >= 0 && (m as usize) < 32 { 35 * CPARS[m as usize] } else if m == 32 { -168538955 } else { 0 } };
        self.wminfo.partime = if self.gamemode == GameMode::Commercial {
            cpar(self.gamemap - 1)
        } else if self.gameepisode >= 1 && self.gameepisode <= 3 && self.gamemap >= 0 && self.gamemap <= 9 {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else if self.gameepisode == 4 {
            cpar(self.gamemap)
        } else { 0 };
        self.wminfo.pnum = cp;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer { in_: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount, stime: self.leveltime, frags: p.frags, score: 0 };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    pub fn g_world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.gamemode == GameMode::Commercial {
            match self.gamemap {
                15 | 31 => { if self.secretexit { self.f_start_finale(); } }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
            }
        }
    }

    pub fn g_do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.automap_hides_view = false;
        self.g_do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------- demos ----------
    pub fn g_read_demo_ticcmd(&mut self, cmd: &mut TicCmd) -> bool {
        if self.demo_p >= self.demobuffer.len() || self.demobuffer[self.demo_p] == DEMOMARKER {
            self.g_check_demo_status();
            return false;
        }
        let d = &self.demobuffer;
        let p = self.demo_p;
        if p + 4 > d.len() {
            self.g_check_demo_status();
            return false;
        }
        cmd.forwardmove = d[p] as i8;
        cmd.sidemove = d[p + 1] as i8;
        cmd.angleturn = ((d[p + 2] as u16) << 8) as i16;
        cmd.buttons = d[p + 3];
        self.demo_p += 4;
        true
    }

    pub fn g_write_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        if self.demo_quit_key { self.g_check_demo_status(); return; }
        if self.demobuffer.len() + 16 > self.demo_maxsize { self.g_check_demo_status(); return; }
        if cmd.forwardmove as u8 == DEMOMARKER { self.g_check_demo_status(); return; }
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        self.demobuffer.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.demobuffer.push(cmd.buttons);
        let p = self.demobuffer.len() - 4;
        let d = &self.demobuffer;
        cmd.forwardmove = d[p] as i8;
        cmd.sidemove = d[p + 1] as i8;
        cmd.angleturn = ((d[p + 2] as u16) << 8) as i16;
        cmd.buttons = d[p + 3];
        let bytes = [d[p], d[p + 1], d[p + 2], d[p + 3]];
        REC_SNAPSHOT.with(|r| { if let Some((_, b)) = r.borrow_mut().as_mut() { b.extend_from_slice(&bytes); } });
    }

    pub fn update_fatal_hook(&self) {
        if !self.demorecording { return; }
        let name = self.demoname.clone();
        let buf0 = self.demobuffer.clone();
        REC_SNAPSHOT.with(|r| *r.borrow_mut() = Some((name, buf0)));
        FATAL_HOOK.with(|h| {
            *h.borrow_mut() = Some(Box::new(move || {
                REC_SNAPSHOT.with(|r| {
                    if let Some((name, buf)) = r.borrow_mut().take() {
                        let mut buf = buf;
                        buf.push(DEMOMARKER);
                        let _ = std::fs::write(&name, &buf);
                    }
                });
            }));
        });
    }

    pub fn g_record_demo(&mut self, name: &str, maxdemo: Option<i32>) {
        self.usergame = false;
        self.demoname = format!("{}.lmp", name);
        self.demo_maxsize = match maxdemo { Some(k) if k > 0 => k as usize * 1024, _ => 0x20000 };
        self.demobuffer = Vec::new();
        self.demorecording = true;
    }

    pub fn g_begin_recording(&mut self) {
        let mut h = Vec::new();
        h.push(109u8);
        h.push(self.gameskill as u8);
        h.push(self.gameepisode as u8);
        h.push(self.gamemap as u8);
        h.push(self.deathmatch as u8);
        h.push(self.respawnparm as u8);
        h.push(self.fastparm as u8);
        h.push(self.nomonsters as u8);
        h.push(self.consoleplayer as u8);
        for i in 0..MAXPLAYERS { h.push(self.playeringame[i] as u8); }
        self.demobuffer = h;
        self.update_fatal_hook();
    }

    pub fn g_defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let Some(ln) = self.wad.check_num(&self.defdemoname) else {
            fatal(&format!("W_GetNumForName: {} not found!", self.defdemoname));
        };
        let buf = self.wad.lump(ln).to_vec();
        if buf.is_empty() { fatal("empty demo"); }
        let ver = buf[0];
        if ver != 109 {
            fatal(&format!("Demo is from a different game version!\n(read {}, should be 109)", ver));
        }
        let rd = |i: usize| -> u8 { buf.get(i).copied().unwrap_or(0) };
        let skill = rd(1) as i32;
        let episode = rd(2) as i32;
        let map = rd(3) as i32;
        self.deathmatch = rd(4) as i32;
        self.respawnparm = rd(5) != 0;
        self.fastparm = rd(6) != 0;
        self.nomonsters = rd(7) != 0;
        self.consoleplayer = (rd(8) & 3) as usize;
        for i in 0..MAXPLAYERS { self.playeringame[i] = rd(9 + i) != 0; }
        if self.playeringame[1] || self.solonet {
            self.netgame = true;
            self.netdemo = true;
        }
        self.demobuffer = buf;
        self.demo_p = 13;
        self.g_init_new(skill, episode, map);
        self.starttime = crate::sys::now_ms();
        self.usergame = false;
        self.demoplayback = true;
    }

    pub fn g_time_demo(&mut self, name: &str) {
        self.timingdemo = true;
        self.g_defered_play_demo(name);
    }

    pub fn g_check_demo_status(&mut self) -> bool {
        self.trace("demo end");
        if std::env::var_os("NECRO_TRACE").is_some() {
            for i in 0..MAXPLAYERS { if self.playeringame[i] {
                let p = &self.players[i];
                eprintln!("  player {} hp {} kills {} state {:?} mo {:?}", i, p.health, p.killcount, p.playerstate, p.mo.map(|m| (self.mobjs[m].x>>16, self.mobjs[m].y>>16)));
            } }
        }
        if self.timingdemo {
            let endtime = crate::sys::now_ms();
            let realtics = ((endtime - self.starttime) * 35 / 1000) as i64;
            println!("timed {} gametics in {} realtics", self.gametic, realtics);
            self.quit(0);
        }
        if self.demoplayback {
            if self.singledemo { self.quit(0); }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..MAXPLAYERS { self.playeringame[i] = false; }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.d_advance_demo();
            return true;
        }
        if self.demorecording {
            self.demobuffer.push(DEMOMARKER);
            let _ = std::fs::write(&self.demoname, &self.demobuffer);
            self.demorecording = false;
            FATAL_HOOK.with(|h| { h.borrow_mut().take(); });
            println!("Demo {} recorded", self.demoname);
            self.quit(0);
        }
        false
    }

    /// Ends the program normally.
    pub fn quit(&mut self, code: i32) -> ! {
        if self.demorecording {
            self.demobuffer.push(DEMOMARKER);
            let _ = std::fs::write(&self.demoname, &self.demobuffer);
            self.demorecording = false;
        }
        FATAL_HOOK.with(|h| { h.borrow_mut().take(); });
        crate::sys::on_quit(self);
        std::process::exit(code);
    }

    // ---------- title loop (chapter 01 §7) ----------
    pub fn d_advance_demo(&mut self) { self.advancedemo = true; }

    pub fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 { self.d_advance_demo(); }
    }

    pub fn d_do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.gameversion == GameVersion::Ultimate || self.gameversion == GameVersion::Final { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        let commercial = self.gamemode == GameMode::Commercial;
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                self.start_music_by_name(if commercial { "dm2ttl" } else { "intro" }, false);
            }
            1 => self.g_defered_play_demo("demo1"),
            2 => { self.pagetic = 200; self.gamestate = GameState::DemoScreen; self.pagename = "CREDIT".into(); }
            3 => self.g_defered_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.start_music_by_name("dm2ttl", false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.gameversion >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.g_defered_play_demo("demo3"),
            6 => self.g_defered_play_demo("demo4"),
            _ => {}
        }
    }

    pub fn d_start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.d_advance_demo();
    }
}
