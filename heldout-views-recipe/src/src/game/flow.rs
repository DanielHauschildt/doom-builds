//! Game flow (chapter 01): tics, commands, starting games and levels, exits, title loop.
use super::*;
use crate::data::*;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180,
    120, 30,
];

/// Keyboard numbers (scan codes, chapter 01 §8.1).
pub mod key {
    pub const ESCAPE: u8 = 1;
    pub const MINUS: u8 = 12;
    pub const EQUALS: u8 = 13;
    pub const BACKSPACE: u8 = 14;
    pub const TAB: u8 = 15;
    pub const ENTER: u8 = 28;
    pub const CTRL: u8 = 29;
    pub const SHIFT: u8 = 54;
    pub const ALT: u8 = 56;
    pub const SPACE: u8 = 57;
    pub const F1: u8 = 59;
    pub const F2: u8 = 60;
    pub const F3: u8 = 61;
    pub const F4: u8 = 62;
    pub const F5: u8 = 63;
    pub const F6: u8 = 64;
    pub const F7: u8 = 65;
    pub const F8: u8 = 66;
    pub const F9: u8 = 67;
    pub const F10: u8 = 68;
    pub const PAUSE: u8 = 69;
    pub const HOME: u8 = 71;
    pub const UP: u8 = 72;
    pub const PGUP: u8 = 73;
    pub const KP_MINUS: u8 = 74;
    pub const LEFT: u8 = 75;
    pub const RIGHT: u8 = 77;
    pub const KP_PLUS: u8 = 78;
    pub const END: u8 = 79;
    pub const DOWN: u8 = 80;
    pub const PGDN: u8 = 81;
    pub const INSERT: u8 = 82;
    pub const DELETE: u8 = 83;
    pub const F11: u8 = 87;
    pub const F12: u8 = 88;
    pub const PRTSCR: u8 = 126;

    const LOWER: &[u8; 58] = b"\x00\x1b1234567890-=\x08\tqwertyuiop[]\r\x00asdfghjkl;'`\x00\\zxcvbnm,./\x00*\x00 ";
    const UPPER: &[u8; 58] = b"\x00\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\r\x00ASDFGHJKL:\"~\x00|ZXCVBNM<>?\x00*\x00 ";

    /// character of a key, without shift (0 if none)
    pub fn to_char(k: u8) -> u8 {
        if (k as usize) < LOWER.len() {
            LOWER[k as usize]
        } else {
            0
        }
    }
    pub fn to_char_shift(k: u8) -> u8 {
        if (k as usize) < UPPER.len() {
            UPPER[k as usize]
        } else {
            0
        }
    }
    pub fn from_char(c: u8) -> u8 {
        let c = c.to_ascii_lowercase();
        for (i, &x) in LOWER.iter().enumerate() {
            if x == c && c != 0 {
                return i as u8;
            }
        }
        0
    }
}

/// An input report (chapter 01 §2.1).
#[derive(Clone, Copy, Debug)]
pub enum Event {
    KeyDown(u8),
    KeyUp(u8),
    /// buttons bitmask, dx (right), dy (forward)
    Mouse(u8, i32, i32),
    /// buttons bitmask, x axis, y axis (-1, 0, 1 style values), strafe axis
    Joystick(u8, i32, i32, i32),
}

/// The local controls (settings, chapter 01 §8.2) and the input state of §2.
#[derive(Clone, Debug)]
pub struct Controls {
    pub key_right: u8,
    pub key_left: u8,
    pub key_up: u8,
    pub key_down: u8,
    pub key_strafeleft: u8,
    pub key_straferight: u8,
    pub key_fire: u8,
    pub key_use: u8,
    pub key_strafe: u8,
    pub key_speed: u8,
    pub key_pause: u8,
    pub key_spy: u8,
    pub key_view: u8,
    pub key_demo_quit: u8,
    pub key_weapon: [u8; 8],
    pub key_prevweapon: u8,
    pub key_nextweapon: u8,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouseb_speed: i32,
    pub mouseb_backward: i32,
    pub mouseb_use: i32,
    pub mouseb_strafeleft: i32,
    pub mouseb_straferight: i32,
    pub mouseb_turnleft: i32,
    pub mouseb_turnright: i32,
    pub mouseb_prevweapon: i32,
    pub mouseb_nextweapon: i32,
    pub joyb_fire: i32,
    pub joyb_strafe: i32,
    pub joyb_use: i32,
    pub joyb_speed: i32,
    pub joyb_strafeleft: i32,
    pub joyb_straferight: i32,
    pub joyb_prevweapon: i32,
    pub joyb_nextweapon: i32,
    pub use_mouse: bool,
    pub use_joystick: bool,
    pub mouse_sensitivity: i32,
    pub dclick_use: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            key_right: 77,
            key_left: 75,
            key_up: 72,
            key_down: 80,
            key_strafeleft: 51,
            key_straferight: 52,
            key_fire: 29,
            key_use: 57,
            key_strafe: 56,
            key_speed: 54,
            key_pause: key::PAUSE,
            key_spy: key::F12,
            key_view: key::BACKSPACE,
            key_demo_quit: 16,
            key_weapon: [2, 3, 4, 5, 6, 7, 8, 9],
            key_prevweapon: 0,
            key_nextweapon: 0,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouseb_speed: 3,
            mouseb_backward: -1,
            mouseb_use: -1,
            mouseb_strafeleft: -1,
            mouseb_straferight: -1,
            mouseb_turnleft: -1,
            mouseb_turnright: -1,
            mouseb_prevweapon: -1,
            mouseb_nextweapon: -1,
            joyb_fire: 0,
            joyb_strafe: 1,
            joyb_use: 3,
            joyb_speed: 2,
            joyb_strafeleft: -1,
            joyb_straferight: -1,
            joyb_prevweapon: -1,
            joyb_nextweapon: -1,
            use_mouse: true,
            use_joystick: false,
            mouse_sensitivity: 5,
            dclick_use: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct InputState {
    pub keydown: [bool; 256],
    pub mousebuttons: u8,
    pub mousex: i32,
    pub mousey: i32,
    pub joybuttons: u8,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub turnheld: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub next_weapon: i32,
    pub carry: i16,
    pub chatchars: VecDeque<u8>,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            keydown: [false; 256],
            mousebuttons: 0,
            mousex: 0,
            mousey: 0,
            joybuttons: 0,
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            turnheld: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            next_weapon: 0,
            carry: 0,
            chatchars: VecDeque::new(),
        }
    }
}

impl Game {
    pub fn new(d: Data, wad: Arc<Wad>, res: Arc<Resources>, mode: Mode, mission: Mission, version: Version) -> Game {
        Game {
            d,
            wad,
            res,
            mode,
            mission,
            version,
            rng: Random::default(),
            vertexes: vec![],
            segs: vec![],
            sectors: vec![],
            numsectors: 0,
            subsectors: vec![],
            nodes: vec![],
            lines: vec![],
            sides: vec![],
            linebuffer: vec![],
            blockmap: vec![],
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: vec![],
            rejectmatrix: vec![],
            mobjs: vec![],
            thinkers: vec![],
            ceilings: vec![],
            doors: vec![],
            floors: vec![],
            plats: vec![],
            lights: vec![],
            activeceilings: [None; 30],
            activeplats: [None; 30],
            playerstarts: [MapThing::default(); 4],
            playerstart_seen: [false; 4],
            deathmatchstarts: vec![],
            itemrespawnque: VecDeque::new(),
            bodyque: [None; 32],
            bodyqueslot: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            leveltime: 0,
            m: MapGlobals::default(),
            texturetranslation: vec![],
            flattranslation: vec![],
            anims: vec![],
            switchlist: vec![],
            numswitches: 0,
            buttonlist: Default::default(),
            scrollers: vec![],
            level_timer: false,
            level_time_count: 0,
            braintargets: vec![],
            braintargeton: 0,
            brain_easy: false,
            skytexture: 0,
            onground: false,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            skill: 2,
            episode: 1,
            map: 1,
            deathmatch: 0,
            netgame: false,
            playeringame: [true, false, false, false],
            players: std::array::from_fn(|_| Player { playerstate: PlayerState::Live, ..Default::default() }),
            consoleplayer: 0,
            displayplayer: 0,
            start_consoleplayer: 0,
            paused: false,
            usergame: false,
            demoplayback: false,
            demorecording: false,
            singledemo: false,
            timingdemo: false,
            netdemo: false,
            gametic: 0,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            prev_skill_nightmare: false,
            prev_skill: 0,
            secretexit: false,
            wminfo: WbStart::default(),
            nextmap_saved: 0,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            timelimit: 0,
            turbo_warned: [false; 4],
            dup: 1,
            nodraw: false,
            devparm: false,
            frags_shown_last: false,
            savegameslot: 0,
            savedescription: String::new(),
            loadgame_slot: -1,
            savedir: String::from("."),
            sendpause: false,
            sendsave: false,
            demoname: String::new(),
            demobuffer: vec![],
            demo_p: 0,
            demo_maxsize: 0x20000,
            demoend_quit: false,
            turbo_scale: 100,
            statcopy: false,
            quit_requested: false,
            quit_message: None,
            timedemo_start: None,
            timedemo_starttic: 0,
            level_start_flag: false,
            screenshot_requested: false,
            no_deh: false,
            snd: Default::default(),
            ui: { let mut u = crate::ui::UiState::default(); u.init(); u },
            cheats: Default::default(),
            views: Default::default(),
            ctl: Controls::default(),
            inp: InputState::default(),
            netcmds: [TicCmd::default(); 4],
            advancedemo: false,
            demosequence: -1,
            pagetic: 0,
            pagename: "TITLEPIC",
            defdemoname: String::new(),
            demo_lump: None,
            sky_set: false,
            demo_header_skip: false,
        }
    }

    // ------------------------------------------------------------ §4.1
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.s_resume();
        }
        if skill > 4 {
            skill = 4;
        }
        if self.version >= Version::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            if episode < 1 {
                episode = 1;
            }
            if episode > 3 {
                episode = 3;
            }
        }
        if episode > 1 && self.mode == Mode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.mode != Mode::Commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        let old = self.skill;
        if self.fastparm || (skill == 4 && old != 4) {
            for i in 477..=489 {
                self.d.states[i].tics >>= 1;
            }
            self.d.mobjinfo[super::mobj::MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.d.mobjinfo[super::mobj::MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.d.mobjinfo[super::mobj::MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && old == 4 {
            for i in 477..=489 {
                self.d.states[i].tics <<= 1;
            }
            self.d.mobjinfo[super::mobj::MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.d.mobjinfo[super::mobj::MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.d.mobjinfo[super::mobj::MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..4 {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.am_stop_newgame();
        self.episode = episode;
        self.map = map;
        self.skill = skill;
        let sky = if self.mode == Mode::Commercial {
            if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.res.texture_num(&crate::wad::name8(sky));
        self.do_load_level();
    }

    // ------------------------------------------------------------ §4.2
    pub fn do_load_level(&mut self) {
        self.ui.force_wipe = true;
        self.gamestate = GameState::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        let (e, m) = (self.episode, self.map);
        self.setup_level(e, m);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.turbo_warned = [false; 4];
        let chat = std::mem::take(&mut self.inp.chatchars);
        self.inp = InputState { next_weapon: 0, carry: self.inp.carry, chatchars: chat, ..Default::default() };
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        self.level_start_flag = true;
    }

    /// G_DeferedInitNew (menu, cheat; §4.3)
    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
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
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    // ------------------------------------------------------------ exits §6
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.mode == Mode::Commercial && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; 6];
        p.cards = [false; 6];
        if let Some(mo) = p.mo {
            self.mobjs[mo as usize].flags &= !MF_SHADOWED;
        }
        let p = &mut self.players[pn];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        self.automap_stop();
        if self.mode != Mode::Commercial {
            if self.map == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.map == 9 {
                for i in 0..4 {
                    self.players[i].didsecret = true;
                }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.episode - 1;
        self.wminfo.last = self.map - 1;
        if self.mode == Mode::Commercial {
            if self.secretexit {
                match self.map {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match self.map {
                    31 | 32 => self.wminfo.next = 15,
                    _ => self.wminfo.next = self.map,
                }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.map == 9 {
            match self.episode {
                1 => self.wminfo.next = 3,
                2 => self.wminfo.next = 5,
                3 => self.wminfo.next = 6,
                4 => self.wminfo.next = 2,
                _ => {}
            }
        } else {
            self.wminfo.next = self.map;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        if self.mode == Mode::Commercial {
            self.wminfo.partime = if self.map >= 1 && self.map <= 32 {
                35 * CPARS[(self.map - 1) as usize]
            } else if self.map == 33 {
                -168538955
            } else {
                0
            };
        } else if self.episode < 4 {
            self.wminfo.partime = 35 * PARS[self.episode.clamp(0, 3) as usize][self.map.clamp(0, 9) as usize];
        } else {
            self.wminfo.partime = 35 * CPARS[self.map.clamp(0, 31) as usize];
        }
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer {
                in_: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.gamestate = GameState::Intermission;
        self.automap_stop();
        self.wi_start();
    }

    /// G_WorldDone (end of the intermission, §6.4)
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.mode == Mode::Commercial {
            let m = self.map;
            if m == 6 || m == 11 || m == 20 || m == 30 || ((m == 15 || m == 31) && self.secretexit) {
                self.f_start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.map = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
    }

    // ------------------------------------------------------------ title loop §7
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advance_demo();
    }

    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let commercial = self.mode == Mode::Commercial;
        if self.mode == Mode::Retail && self.version != Version::Chex {
            self.demosequence = (self.demosequence + 1) % 7;
        } else {
            self.demosequence = (self.demosequence + 1) % 6;
        }
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC";
                self.s_start_music(if commercial { "dm2ttl" } else { "intro" }, false);
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT";
            }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC";
                    self.s_start_music("dm2ttl", false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= Version::Ultimate { "CREDIT" } else { "HELP2" };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advance_demo();
        }
    }

    // ------------------------------------------------------------ §3.1 one tic
    pub fn ticker(&mut self) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => {
                    self.f_start_finale();
                }
                GameAction::WorldDone => self.do_world_done(),
                GameAction::ScreenShot => {
                    self.screenshot_requested = true;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.text("screenshot"));
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let mut cmd = self.netcmds[i];
            if self.demoplayback {
                self.read_demo_ticcmd(&mut cmd);
                if self.quit_requested {
                    // the original program ends inside this step
                    return;
                }
            }
            if self.demorecording {
                self.write_demo_ticcmd(&mut cmd);
                if self.quit_requested {
                    return;
                }
            }
            self.players[i].cmd = cmd;
            if cmd.forwardmove as i32 > 50 {
                self.turbo_warned[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbo_warned[i] {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", NAMES[i]));
                self.turbo_warned[i] = false;
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause();
                        } else {
                            self.s_resume();
                        }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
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
                self.views_tick();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
    }

    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
        } else {
            self.net_reborn(pn);
        }
    }

    /// P_Ticker (§3.1 "the level")
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menu_active() && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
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
            let t = self.thinkers[i];
            let k = t.idx as usize;
            match t.kind {
                ThinkerKind::Mobj => {
                    if !self.mobjs[k].removed {
                        self.mobj_thinker(t.idx);
                    }
                }
                ThinkerKind::Ceiling => {
                    if !self.ceilings[k].removed && !self.ceilings[k].in_stasis {
                        self.t_ceiling(k);
                    }
                }
                ThinkerKind::Door => {
                    if !self.doors[k].removed {
                        self.t_door(k);
                    }
                }
                ThinkerKind::Floor => {
                    if !self.floors[k].removed {
                        self.t_floor(k);
                    }
                }
                ThinkerKind::Plat => {
                    if !self.plats[k].removed && !self.plats[k].in_stasis {
                        self.t_plat(k);
                    }
                }
                kind => {
                    if !self.lights[k].removed {
                        self.t_light(kind, k);
                    }
                }
            }
            i += 1;
        }
        // drop removed thinkers from the list (order is kept)
        let mobjs = &self.mobjs;
        let (c, d, f, p) = (&self.ceilings, &self.doors, &self.floors, &self.plats);
        self.thinkers.retain(|t| {
            let k = t.idx as usize;
            match t.kind {
                ThinkerKind::Mobj => !mobjs[k].removed,
                ThinkerKind::Ceiling => !c[k].removed,
                ThinkerKind::Door => !d[k].removed,
                ThinkerKind::Floor => !f[k].removed,
                ThinkerKind::Plat => !p[k].removed,
                _ => true,
            }
        });
    }

    // ------------------------------------------------------------ §2.5 making a command
    pub fn responder_controls(&mut self, ev: Event) {
        match ev {
            Event::KeyDown(k) => {
                if k == self.ctl.key_pause {
                    self.sendpause = true;
                    return;
                }
                if k == self.ctl.key_prevweapon && k != 0 {
                    self.inp.next_weapon = -1;
                } else if k == self.ctl.key_nextweapon && k != 0 {
                    self.inp.next_weapon = 1;
                }
                self.inp.keydown[k as usize] = true;
            }
            Event::KeyUp(k) => {
                self.inp.keydown[k as usize] = false;
            }
            Event::Mouse(b, dx, dy) => {
                let old = self.inp.mousebuttons;
                for (bt, dir) in [(self.ctl.mouseb_prevweapon, -1), (self.ctl.mouseb_nextweapon, 1)] {
                    if bt >= 0 && b & (1 << bt) != 0 && old & (1 << bt) == 0 {
                        self.inp.next_weapon = dir;
                    }
                }
                self.inp.mousebuttons = b;
                let s = self.ctl.mouse_sensitivity + 5;
                self.inp.mousex = dx * s / 10;
                self.inp.mousey = dy * s / 10;
            }
            Event::Joystick(b, x, y, st) => {
                self.inp.joybuttons = b;
                self.inp.joyxmove = x;
                self.inp.joyymove = y;
                self.inp.joystrafemove = st;
            }
        }
    }

    fn mb(&self, b: i32) -> bool {
        b >= 0 && b < 8 && self.inp.mousebuttons & (1 << b) != 0
    }
    fn jb(&self, b: i32) -> bool {
        b >= 0 && b < 8 && self.inp.joybuttons & (1 << b) != 0
    }
    fn kd(&self, k: u8) -> bool {
        k != 0 && self.inp.keydown[k as usize]
    }

    /// §2.6: the weapon number for next/previous weapon
    fn next_weapon_number(&self, dir: i32) -> usize {
        const ORDER: [usize; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
        let p = &self.players[self.consoleplayer];
        let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
        let start = ORDER.iter().position(|&w| w == cur).unwrap_or(0);
        let mut i = start;
        loop {
            i = (i as i32 + dir).rem_euclid(9) as usize;
            if i == start {
                break;
            }
            let w = ORDER[i];
            let ok = p.weaponowned[w]
                && !(w == WP_SUPERSHOTGUN && self.mode != Mode::Commercial)
                && !((w == WP_PLASMA || w == WP_BFG) && self.mode == Mode::Shareware)
                && !(w == WP_FIST && p.weaponowned[WP_CHAINSAW] && p.powers[PW_STRENGTH] == 0);
            if ok {
                break;
            }
        }
        match ORDER[i] {
            WP_CHAINSAW => 0,
            WP_SUPERSHOTGUN => 2,
            w => w,
        }
    }

    /// G_BuildTiccmd
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let ctl = self.ctl.clone();
        let tics = self.dup.max(1);
        let speed = self.kd(ctl.key_speed) || self.jb(ctl.joyb_speed) || self.mb(ctl.mouseb_speed) || ctl.joyb_speed >= 20;
        let strafe = self.kd(ctl.key_strafe) || self.mb(ctl.mouseb_strafe) || self.jb(ctl.joyb_strafe);
        let forwardmove = [25 * self.turbo_scale / 100, 50 * self.turbo_scale / 100];
        let sidemove = [24 * self.turbo_scale / 100, 40 * self.turbo_scale / 100];
        let angleturn = [640, 1280, 320];
        let sp = speed as usize;
        let right = self.kd(ctl.key_right) || self.mb(ctl.mouseb_turnright);
        let left = self.kd(ctl.key_left) || self.mb(ctl.mouseb_turnleft);
        if self.inp.joyxmove < 0 || self.inp.joyxmove > 0 || right || left {
            self.inp.turnheld += tics;
        } else {
            self.inp.turnheld = 0;
        }
        let tspeed = if self.inp.turnheld < 6 { 2 } else { sp };
        let mut forward = 0i32;
        let mut side = 0i32;
        let mut turn = 0i32;
        if strafe {
            if right {
                side += sidemove[sp];
            }
            if left {
                side -= sidemove[sp];
            }
            if self.inp.joyxmove > 0 {
                side += sidemove[sp];
            }
            if self.inp.joyxmove < 0 {
                side -= sidemove[sp];
            }
        } else {
            if right {
                turn -= angleturn[tspeed];
            }
            if left {
                turn += angleturn[tspeed];
            }
            if self.inp.joyxmove > 0 {
                turn -= angleturn[tspeed];
            }
            if self.inp.joyxmove < 0 {
                turn += angleturn[tspeed];
            }
        }
        if self.kd(ctl.key_up) {
            forward += forwardmove[sp];
        }
        if self.kd(ctl.key_down) || self.mb(ctl.mouseb_backward) {
            forward -= forwardmove[sp];
        }
        if self.inp.joyymove < 0 {
            forward += forwardmove[sp];
        }
        if self.inp.joyymove > 0 {
            forward -= forwardmove[sp];
        }
        if self.kd(ctl.key_straferight) || self.mb(ctl.mouseb_straferight) || self.jb(ctl.joyb_straferight) || self.inp.joystrafemove > 0 {
            side += sidemove[sp];
        }
        if self.kd(ctl.key_strafeleft) || self.mb(ctl.mouseb_strafeleft) || self.jb(ctl.joyb_strafeleft) || self.inp.joystrafemove < 0 {
            side -= sidemove[sp];
        }
        cmd.chatchar = self.inp.chatchars.pop_front().unwrap_or(0);
        if self.kd(ctl.key_fire) || self.mb(ctl.mouseb_fire) || self.jb(ctl.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.kd(ctl.key_use) || self.jb(ctl.joyb_use) || self.mb(ctl.mouseb_use) {
            cmd.buttons |= BT_USE;
            self.inp.dclicks = 0;
        }
        if self.inp.next_weapon != 0 && self.gamestate == GameState::Level {
            let w = self.next_weapon_number(self.inp.next_weapon);
            cmd.buttons |= BT_CHANGE | ((w as u8) << BT_WEAPONSHIFT);
        } else {
            for i in 0..8 {
                if self.kd(ctl.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT);
                    break;
                }
            }
        }
        self.inp.next_weapon = 0;
        if self.mb(ctl.mouseb_forward) {
            forward += forwardmove[sp];
        }
        if ctl.dclick_use {
            let bstate = self.mb(ctl.mouseb_forward);
            if bstate != self.inp.dclickstate && self.inp.dclicktime > 1 {
                self.inp.dclickstate = bstate;
                if bstate {
                    self.inp.dclicks += 1;
                }
                if self.inp.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    self.inp.dclicks = 0;
                } else {
                    self.inp.dclicktime = 0;
                }
            } else {
                self.inp.dclicktime += tics;
                if self.inp.dclicktime > 20 {
                    self.inp.dclicks = 0;
                    self.inp.dclickstate = false;
                }
            }
            let bstate2 = self.mb(ctl.mouseb_strafe) || self.jb(ctl.joyb_strafe);
            if bstate2 != self.inp.dclickstate2 && self.inp.dclicktime2 > 1 {
                self.inp.dclickstate2 = bstate2;
                if bstate2 {
                    self.inp.dclicks2 += 1;
                }
                if self.inp.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    self.inp.dclicks2 = 0;
                } else {
                    self.inp.dclicktime2 = 0;
                }
            } else {
                self.inp.dclicktime2 += tics;
                if self.inp.dclicktime2 > 20 {
                    self.inp.dclicks2 = 0;
                    self.inp.dclickstate2 = false;
                }
            }
        }
        let views_ctl = self.views_controls_active();
        if views_ctl {
            self.views_control(&mut forward, &mut side, &mut turn, speed, forwardmove, sidemove);
        }
        forward += self.inp.mousey;
        if strafe {
            side += self.inp.mousex * 2;
        } else {
            turn -= self.inp.mousex * 8;
        }
        self.inp.mousex = 0;
        self.inp.mousey = 0;
        let maxplmove = forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = turn as i16;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if self.sendsave {
            self.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.demorecording && !views_ctl {
            let desired = cmd.angleturn.wrapping_add(self.inp.carry);
            let rounded = ((desired as i32 + 128) & 0xff00) as i16;
            self.inp.carry = desired.wrapping_sub(rounded);
            cmd.angleturn = rounded;
        }
        cmd
    }

    /// F12 (§2.3)
    pub fn spy_key(&mut self) {
        if self.deathmatch != 0 && !self.singledemo {
            return;
        }
        loop {
            self.displayplayer = (self.displayplayer + 1) % 4;
            if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                break;
            }
        }
    }
}
