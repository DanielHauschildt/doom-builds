//! The game loop (chapter 01): tics, commands, pending changes, games and levels, the title loop,
//! recordings (chapter 12). OWNER: integrator.
use crate::assets::Assets;
use crate::config::Config;
use crate::demo::{DemoPlay, DemoRec};
use crate::event::*;
use crate::fixed::*;
use crate::game::*;
use crate::level;
use crate::wad::{fatal, Wad};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    None,
    LoadLevel,
    NewGame { skill: i32, episode: i32, map: i32 },
    LoadGame(String),
    SaveGame { slot: i32, desc: String },
    PlayDemo(String),
    Completed,
    Victory,
    WorldDone,
    Screenshot,
}

/// What the intermission is given (ch01 §6.2 step 6).
#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct WbStart {
    pub epsd: i32, // 0-based
    pub didsecret: bool,
    pub last: i32, // 0-based
    pub next: i32, // 0-based
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

/// Held input of the local player (ch01 §2.2, §2.5).
#[derive(Clone, Debug, Default)]
pub struct InputState {
    pub gamekeydown: Vec<bool>,
    pub mousebuttons: [bool; 8],
    pub joybuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub turnheld: i32,
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub next_weapon_req: i32, // 0 none, 1 next, -1 prev
    // double clicks
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub dclicktime2: i32,
    pub carry: i16,
}

impl InputState {
    pub fn new() -> InputState {
        InputState { gamekeydown: vec![false; 256], ..Default::default() }
    }
    pub fn clear(&mut self) {
        for k in self.gamekeydown.iter_mut() {
            *k = false;
        }
        self.mousebuttons = [false; 8];
        self.joybuttons = [false; 8];
        self.mousex = 0;
        self.mousey = 0;
        self.joyxmove = 0;
        self.joyymove = 0;
        self.sendpause = false;
        self.sendsave = false;
    }
    fn key(&self, k: i32) -> bool {
        k > 0 && (k as usize) < self.gamekeydown.len() && self.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.joybuttons[b as usize]
    }
}

/// Command-line driven options (ch01 §1.2).
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub list: Vec<String>,
}

impl Args {
    pub fn new(v: Vec<String>) -> Args {
        Args { list: v }
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.list.get(i + 1).cloned()
    }
    pub fn values(&self, name: &str) -> Vec<String> {
        let Some(i) = self.check(name) else { return vec![] };
        self.list[i + 1..].iter().take_while(|a| !a.starts_with('-')).cloned().collect()
    }
}

const PARS_D1: [[i32; 9]; 3] = [
    [30, 75, 120, 90, 165, 180, 180, 30, 165],
    [90, 90, 90, 120, 90, 360, 240, 30, 170],
    [90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const PARS_D2: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300,
    330, 420, 300, 180, 120, 30,
];

pub struct Game {
    pub wad: Wad,
    pub assets: Assets,
    pub w: World,
    pub cfg: Config,
    pub args: Args,
    pub phase: Phase,
    pub pending: Pending,
    pub gametic: i32,
    pub paused: bool,
    pub usergame: bool,
    pub menuactive: bool,
    pub netcmds: [TicCmd; MAXPLAYERS],
    pub input: InputState,
    pub recording: Option<DemoRec>,
    pub playback: Option<DemoPlay>,
    /// -playdemo given: program ends after the recording
    pub singledemo: bool,
    pub timingdemo: bool,
    /// the recording read its end marker in this tic
    pub demo_ended_this_tic: bool,
    pub quit_requested: bool,
    // title loop
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    // levels
    pub wminfo: WbStart,
    pub secretexit: bool,
    pub turbodetected: [bool; MAXPLAYERS],
    pub savedescription: String,
    pub savedir: String,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub dup: i32,
    pub prev_skill: i32,
    pub nodraw: bool,
    /// level was started in this tic (for the melt)
    pub wipe_request: bool,
    /// UI and others
    pub ui_events: Vec<UiEvent>,
    pub music_request: Option<(String, bool)>,
    pub deh_extra: crate::dehacked::DehExtra,
    /// map lump existence (Doom II without MAP01 ignores input)
    pub ignore_input: bool,
}

/// Things the game loop asks the UI/sound/render side to do (consumed by the frontend).
#[derive(Clone, Debug)]
pub enum UiEvent {
    StartIntermission,
    StartFinale,
    LevelStarted,
    AutomapClose,
    /// the local player's status bar/messages start anew (ch04 §7.1 step 9)
    PlayerSpawned,
    StopAllSounds,
    PauseMusic(bool),
    Message(String),
}

impl Game {
    pub fn new(wad: Wad, assets: Assets, info: crate::info::Info, opts: GameOptions, cfg: Config, args: Args) -> Game {
        let mut w = World::new(info, opts);
        w.skyflatnum = assets.sky_flat;
        let turbo = if let Some(i) = args.check("-turbo") {
            let v = args.list.get(i + 1).map(|s| s.parse::<i32>().unwrap_or(0)).unwrap_or(200);
            v.clamp(10, 400)
        } else {
            100
        };
        let ignore_input = w.opts.mode == GameMode::Commercial && !wad.has("MAP01");
        Game {
            wad,
            assets,
            w,
            cfg,
            args,
            phase: Phase::DemoScreen,
            pending: Pending::None,
            gametic: 0,
            paused: false,
            usergame: false,
            menuactive: false,
            netcmds: [TicCmd::default(); MAXPLAYERS],
            input: InputState::new(),
            recording: None,
            playback: None,
            singledemo: false,
            timingdemo: false,
            demo_ended_this_tic: false,
            quit_requested: false,
            demosequence: -1,
            pagetic: 0,
            pagename: String::new(),
            advancedemo: false,
            wminfo: WbStart::default(),
            secretexit: false,
            turbodetected: [false; MAXPLAYERS],
            savedescription: String::new(),
            savedir: ".".into(),
            forwardmove: [0x19 * turbo / 100, 0x32 * turbo / 100],
            sidemove: [0x18 * turbo / 100, 0x28 * turbo / 100],
            dup: 1,
            prev_skill: 0,
            nodraw: false,
            wipe_request: false,
            ui_events: Vec::new(),
            music_request: None,
            deh_extra: Default::default(),
            ignore_input,
        }
    }

    pub fn commercial(&self) -> bool {
        self.w.opts.mode == GameMode::Commercial
    }

    // ------------------------------------------------------------------
    // Commands (ch01 §2.5)
    // ------------------------------------------------------------------

    pub fn build_ticcmd(&mut self, chatchar: u8) -> TicCmd {
        let c = &self.cfg;
        let inp = &mut self.input;
        let mut cmd = TicCmd::default();
        let strafe = inp.key(c.key_strafe) || inp.mb(c.mouseb_strafe) || inp.jb(c.joyb_strafe);
        let speed = (inp.key(c.key_speed) || inp.jb(c.joyb_speed) || inp.mb(c.mouseb_speed) || c.joyb_speed >= 20) as usize;
        let mut forward = 0i32;
        let mut side = 0i32;

        let turnkeys = inp.key(c.key_right) || inp.key(c.key_left) || inp.mb(c.mouseb_turnleft) || inp.mb(c.mouseb_turnright);
        if inp.joyxmove < 0 || inp.joyxmove > 0 || turnkeys {
            inp.turnheld += self.dup;
        } else {
            inp.turnheld = 0;
        }
        let tspeed = if inp.turnheld < 6 { 2 } else { speed };
        const ANGLETURN: [i32; 3] = [640, 1280, 320];
        let right = inp.key(c.key_right) || inp.mb(c.mouseb_turnright);
        let left = inp.key(c.key_left) || inp.mb(c.mouseb_turnleft);
        let mut angleturn: i32 = 0;
        if strafe {
            if right {
                side += self.sidemove[speed];
            }
            if left {
                side -= self.sidemove[speed];
            }
            if inp.joyxmove > 0 {
                side += self.sidemove[speed];
            }
            if inp.joyxmove < 0 {
                side -= self.sidemove[speed];
            }
        } else {
            if right {
                angleturn -= ANGLETURN[tspeed];
            }
            if left {
                angleturn += ANGLETURN[tspeed];
            }
            if inp.joyxmove > 0 {
                angleturn -= ANGLETURN[tspeed];
            }
            if inp.joyxmove < 0 {
                angleturn += ANGLETURN[tspeed];
            }
        }
        if inp.key(c.key_up) {
            forward += self.forwardmove[speed];
        }
        if inp.key(c.key_down) || inp.mb(c.mouseb_backward) {
            forward -= self.forwardmove[speed];
        }
        if inp.joyymove < 0 {
            forward += self.forwardmove[speed];
        }
        if inp.joyymove > 0 {
            forward -= self.forwardmove[speed];
        }
        if inp.key(c.key_straferight) || inp.mb(c.mouseb_straferight) || inp.jb(c.joyb_straferight) {
            side += self.sidemove[speed];
        }
        if inp.key(c.key_strafeleft) || inp.mb(c.mouseb_strafeleft) || inp.jb(c.joyb_strafeleft) {
            side -= self.sidemove[speed];
        }
        cmd.chatchar = chatchar;
        if inp.key(c.key_fire) || inp.mb(c.mouseb_fire) || inp.jb(c.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if inp.key(c.key_use) || inp.jb(c.joyb_use) || inp.mb(c.mouseb_use) {
            cmd.buttons |= BT_USE;
            inp.dclicks = 0;
        }
        // VARIANT §2: possess button
        if inp.key(c.key_possess) {
            cmd.buttons |= BT_POSSESS;
        }
        // weapons
        if inp.next_weapon_req != 0 && self.phase == Phase::Level {
            let wnum = next_weapon(&self.w, self.w.opts.consoleplayer, inp.next_weapon_req);
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (wnum as u8) << BT_WEAPONSHIFT;
        } else {
            for i in 0..8 {
                if inp.key(c.key_weapon[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        inp.next_weapon_req = 0;
        // mouse forward button
        if inp.mb(c.mouseb_forward) {
            forward += self.forwardmove[speed];
        }
        // double clicks
        if c.dclick_use != 0 {
            let bstate = inp.mb(c.mouseb_forward);
            if bstate != inp.dclickstate && inp.dclicktime > 1 {
                inp.dclickstate = bstate;
                if bstate {
                    inp.dclicks += 1;
                }
                if inp.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks = 0;
                } else {
                    inp.dclicktime = 0;
                }
            } else {
                inp.dclicktime += self.dup;
                if inp.dclicktime > 20 {
                    inp.dclicks = 0;
                    inp.dclickstate = false;
                }
            }
            let bstate2 = inp.mb(c.mouseb_strafe) || inp.jb(c.joyb_strafe);
            if bstate2 != inp.dclickstate2 && inp.dclicktime2 > 1 {
                inp.dclickstate2 = bstate2;
                if bstate2 {
                    inp.dclicks2 += 1;
                }
                if inp.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks2 = 0;
                } else {
                    inp.dclicktime2 = 0;
                }
            } else {
                inp.dclicktime2 += self.dup;
                if inp.dclicktime2 > 20 {
                    inp.dclicks2 = 0;
                    inp.dclickstate2 = false;
                }
            }
        }
        forward += inp.mousey;
        if strafe {
            side += inp.mousex * 2;
        } else {
            angleturn -= inp.mousex * 8;
        }
        inp.mousex = 0;
        inp.mousey = 0;
        let maxplmove = self.forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if inp.sendpause {
            inp.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if inp.sendsave {
            inp.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((inp.savegameslot as u8) << BTS_SAVESHIFT);
        }
        // §2.5 step 14: coarse turning while recording
        if self.recording.is_some() || self.args.has("-shorttics") {
            let desired = (cmd.angleturn as i16).wrapping_add(inp.carry);
            let actual = ((desired as i32 + 128) & 0xff00) as i16;
            inp.carry = desired.wrapping_sub(actual);
            cmd.angleturn = actual;
        }
        cmd
    }

    /// Input reports for the player's controls (ch01 §2.2 step 6). Returns true if used.
    pub fn game_responder_controls(&mut self, ev: &Event) -> bool {
        match *ev {
            Event::KeyDown(k) => {
                if k == self.cfg.key_pause {
                    self.input.sendpause = true;
                    return true;
                }
                if k == self.cfg.key_prevweapon && k != 0 {
                    self.input.next_weapon_req = -1;
                } else if k == self.cfg.key_nextweapon && k != 0 {
                    self.input.next_weapon_req = 1;
                }
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = true;
                }
                true
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.input.gamekeydown[k as usize] = false;
                }
                false
            }
            Event::Mouse { buttons, dx, dy } => {
                for i in 0..8 {
                    let down = buttons & (1 << i) != 0;
                    if down && !self.input.mousebuttons[i] {
                        if i as i32 == self.cfg.mouseb_prevweapon {
                            self.input.next_weapon_req = -1;
                        } else if i as i32 == self.cfg.mouseb_nextweapon {
                            self.input.next_weapon_req = 1;
                        }
                    }
                    self.input.mousebuttons[i] = down;
                }
                let sens = self.cfg.mouse_sensitivity + 5;
                self.input.mousex = dx * sens / 10;
                self.input.mousey = dy * sens / 10;
                true
            }
            Event::Joystick { buttons, x, y } => {
                for i in 0..8 {
                    self.input.joybuttons[i] = buttons & (1 << i) != 0;
                }
                self.input.joyxmove = x;
                self.input.joyymove = y;
                true
            }
        }
    }

    // ------------------------------------------------------------------
    // One tic (ch01 §3.1)
    // ------------------------------------------------------------------

    /// Run one tic with `local_cmd` as the local player's new command.
    /// Returns false if the program should end (playdemo end, quit).
    pub fn tic(&mut self, local_cmd: TicCmd) -> bool {
        self.demo_ended_this_tic = false;
        self.w.gametic = self.gametic;
        // 2. title loop
        if self.advancedemo {
            self.do_advance_demo();
        }
        // 3. rebirth
        for i in 0..MAXPLAYERS {
            if self.w.playeringame[i] && self.w.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        // 4. pending changes
        loop {
            let p = std::mem::replace(&mut self.pending, Pending::None);
            if p == Pending::None {
                break;
            }
            self.do_pending(p);
            if self.quit_requested {
                return false;
            }
        }
        // 5. commands
        let cp = self.w.opts.consoleplayer;
        self.netcmds[cp] = local_cmd;
        for i in 0..MAXPLAYERS {
            if !self.w.playeringame[i] {
                continue;
            }
            let mut cmd = self.netcmds[i];
            if self.playback.is_some() {
                let ended = self.read_demo_ticcmd(&mut cmd);
                if ended {
                    // end of the recording at this point of the tic (ch12 §3.3)
                    self.demo_ended_this_tic = true;
                    if !self.check_demo_status() {
                        return false;
                    }
                    // title cycle: rest of tic runs; player 0 acts on local input
                    if i == 0 {
                        cmd = local_cmd;
                    } else {
                        continue;
                    }
                }
            }
            if self.recording.is_some() {
                if !self.write_demo_ticcmd(&mut cmd) {
                    return false;
                }
            }
            self.w.players[i].cmd = cmd;
            self.netcmds[i] = cmd;
            // turbo warning
            if cmd.forwardmove as i32 > self.forwardmove[1] {
                self.turbodetected[i] = true;
            }
            if (self.gametic & 31) == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let msg = format!("{}:  is turbo!", NAMES[i]);
                self.w.players[cp].message = Some(msg);
                self.turbodetected[i] = false;
            }
        }
        // 6. pause and save buttons
        for i in 0..MAXPLAYERS {
            if !self.w.playeringame[i] {
                continue;
            }
            let b = self.w.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.ui_events.push(UiEvent::PauseMusic(self.paused));
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        let slot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.pending = Pending::SaveGame { slot, desc: self.savedescription.clone() };
                    }
                    _ => {}
                }
            }
        }
        // 7. phase
        match self.phase {
            Phase::Level => {
                let standstill = self.paused
                    || (self.menuactive
                        && !self.w.opts.netgame
                        && self.playback.is_none()
                        && self.w.players[cp].viewz != 1);
                if !standstill {
                    tick::run_level_tic(&mut self.w);
                    self.after_level_tic();
                }
                // status bar, automap, messages tick in the frontend
            }
            Phase::Intermission | Phase::Finale => {
                // ticked by the frontend (UI), which may set pending changes
            }
            Phase::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
        true
    }

    /// Called by the frontend after the phase ticker; then the game clock goes up.
    pub fn end_tic(&mut self) {
        self.gametic += 1;
    }

    fn after_level_tic(&mut self) {
        if let Some(secret) = self.w.exit_request.take() {
            self.secretexit = secret;
            if secret && self.commercial() && !self.wad.has("MAP31") {
                self.secretexit = false;
            }
            self.pending = Pending::Completed;
        }
    }

    /// Exit requested by the time limit or anything else outside the world.
    pub fn exit_level(&mut self, secret: bool) {
        self.w.exit_request = Some(secret);
    }

    fn do_reborn(&mut self, p: usize) {
        if !self.w.opts.netgame {
            self.pending = Pending::LoadLevel;
        } else {
            mobj::reborn_in_netgame(&mut self.w, p);
        }
    }

    fn do_pending(&mut self, p: Pending) {
        match p {
            Pending::None => {}
            Pending::LoadLevel => self.do_load_level(),
            Pending::NewGame { skill, episode, map } => {
                // ch01 §4.3
                self.playback = None;
                self.w.opts.netgame = false;
                self.w.opts.deathmatch = 0;
                self.w.playeringame[1] = false;
                self.w.playeringame[2] = false;
                self.w.playeringame[3] = false;
                self.w.opts.respawnparm = false;
                self.w.opts.fastparm = false;
                self.w.opts.nomonsters = false;
                self.w.opts.consoleplayer = 0;
                self.init_new(skill, episode, map);
            }
            Pending::LoadGame(path) => self.do_load_game(&path),
            Pending::SaveGame { slot, desc } => self.do_save_game(slot, &desc),
            Pending::PlayDemo(name) => self.do_play_demo(&name),
            Pending::Completed => self.do_completed(),
            Pending::Victory => {
                self.phase = Phase::Finale;
                self.ui_events.push(UiEvent::StartFinale);
            }
            Pending::WorldDone => self.do_world_done(),
            Pending::Screenshot => {
                self.ui_events.push(UiEvent::Message("screenshot".into()));
            }
        }
    }

    // ------------------------------------------------------------------
    // Games and levels (ch01 §4)
    // ------------------------------------------------------------------

    /// ch01 §4.1
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.ui_events.push(UiEvent::PauseMusic(false));
        }
        let mut skill = skill.min(4);
        let mut episode = episode;
        let v = self.w.opts.version;
        if v >= GameVersion::Ultimate {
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
        if self.w.opts.mode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        let mut map = map;
        if map < 1 {
            map = 1;
        }
        if !self.commercial() && map > 9 {
            map = 9;
        }
        if skill < -1 {
            skill = -1;
        }
        self.w.rng.clear();
        self.w.opts.respawnmonsters = skill == 4 || self.w.opts.respawnparm;
        self.set_fast_monsters(skill);
        for p in 0..MAXPLAYERS {
            self.w.players[p].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.playback_reset_flag();
        self.w.opts.skill = skill;
        self.w.opts.episode = episode;
        self.w.opts.map = map;
        // sky
        let skyname = if self.commercial() {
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
        self.w.sky_texture = self.assets.texture_num_for_name(skyname.as_bytes());
        self.ui_events.push(UiEvent::AutomapClose);
        self.do_load_level();
    }

    fn playback_reset_flag(&mut self) {}

    /// Fast monsters (ch01 §4.4)
    fn set_fast_monsters(&mut self, skill: i32) {
        let to_nightmare = skill == 4 && self.prev_skill != 4;
        let from_nightmare = skill != 4 && self.prev_skill == 4;
        let info = &mut self.w.info;
        let shots = [crate::defs::MT_BARON_SHOT, crate::defs::MT_CACODEMON_SHOT, crate::defs::MT_IMP_SHOT];
        if self.w.opts.fastparm || to_nightmare {
            for s in 477..=489 {
                info.states[s].tics >>= 1;
            }
            for &t in &shots {
                info.mobjinfo[t].speed = 20 * FRACUNIT;
            }
        } else if from_nightmare {
            for s in 477..=489 {
                info.states[s].tics <<= 1;
            }
            info.mobjinfo[shots[0]].speed = 15 * FRACUNIT;
            info.mobjinfo[shots[1]].speed = 10 * FRACUNIT;
            info.mobjinfo[shots[2]].speed = 10 * FRACUNIT;
        }
        self.prev_skill = skill;
    }

    /// ch01 §4.2 and ch03 §3
    pub fn do_load_level(&mut self) {
        self.phase = Phase::Level;
        self.wipe_request = true;
        for i in 0..MAXPLAYERS {
            if self.w.playeringame[i] && self.w.players[i].playerstate == PlayerState::Dead {
                self.w.players[i].playerstate = PlayerState::Reborn;
            }
            self.w.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.w.opts.displayplayer = self.w.opts.consoleplayer;
        self.pending = Pending::None;
        self.input.clear();
        self.paused = false;
        self.turbodetected = [false; MAXPLAYERS];
        self.ui_events.push(UiEvent::LevelStarted);
    }

    /// ch03 §3
    fn setup_level(&mut self) {
        let w = &mut self.w;
        // 1.
        w.totalkills = 0;
        w.totalitems = 0;
        w.totalsecret = 0;
        for p in 0..MAXPLAYERS {
            w.players[p].killcount = 0;
            w.players[p].itemcount = 0;
            w.players[p].secretcount = 0;
            // VARIANT §9: start of every level
            w.players[p].possess_time = 0;
            w.players[p].possessdown = false;
            w.players[p].host = None;
        }
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        // 2.
        let cp = w.opts.consoleplayer;
        w.players[cp].viewz = 1;
        // 3. sounds stop, music
        self.ui_events.push(UiEvent::StopAllSounds);
        // 4. objects and movers gone
        w.mobjs.clear();
        w.thinkers.clear();
        w.exit_request = None;
        // 5./6.
        let name = level::map_lump_name(w.opts.mode == GameMode::Commercial, w.opts.episode, w.opts.map);
        w.leveltime = 0;
        w.level = level::load_level(&self.wad, &self.assets, &name);
        w.bodyque.clear();
        w.bodyqueslot = 0;
        w.deathmatchstarts.clear();
        w.braintargets.clear();
        w.braintargeton = 0;
        for p in 0..MAXPLAYERS {
            w.players[p].mo = None;
        }
        // 7. things
        let things = w.level.things.clone();
        let doom2 = w.opts.mode == GameMode::Commercial;
        for t in things {
            if !doom2 && matches!(t.typ, 64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89) {
                break;
            }
            mobj::spawn_map_thing(w, t);
        }
        // 8. deathmatch
        if w.opts.deathmatch != 0 {
            for p in 0..MAXPLAYERS {
                if w.playeringame[p] {
                    w.players[p].mo = None;
                    mobj::deathmatch_spawn_at_load(w, p);
                }
            }
        } else {
            for p in 0..MAXPLAYERS {
                if w.playeringame[p] && w.players[p].mo.is_none() {
                    fatal(&format!("P_SpawnMapThing: player {} has no start", p + 1));
                }
            }
        }
        // 9.
        w.itemrespawnque.clear();
        // 10.
        spec::spawn_specials(w);
        // music
        let mus = self.level_music();
        self.music_request = Some((mus, true));
    }

    pub fn level_music(&self) -> String {
        let (e, m) = (self.w.opts.episode, self.w.opts.map);
        if self.commercial() {
            let idx = self.w.info.music_num("runnin") as i32 + m - 1;
            self.w.info.music.get(idx as usize).cloned().unwrap_or_else(|| fatal("Bad music number"))
        } else if e == 4 {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            E4[(m - 1).clamp(0, 8) as usize].to_string()
        } else {
            format!("e{}m{}", e, m)
        }
    }

    /// ch01 §6.2
    fn do_completed(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.w.playeringame[i] {
                possess::end_possession(&mut self.w, i, false);
                let p = &mut self.w.players[i];
                p.powers = [0; NUMPOWERS];
                p.cards = [false; NUMCARDS];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                if let Some(mo) = p.mo {
                    self.w.mobjs[mo].flags &= !crate::info::MF_SHADOW;
                }
            }
        }
        self.ui_events.push(UiEvent::AutomapClose);
        let (e, m) = (self.w.opts.episode, self.w.opts.map);
        let commercial = self.commercial();
        if !commercial {
            let ep_end_map = if self.w.opts.version == GameVersion::Chex { 5 } else { 8 };
            if m == ep_end_map {
                self.pending = Pending::Victory;
                return;
            }
            if m == 9 {
                for i in 0..MAXPLAYERS {
                    self.w.players[i].didsecret = true;
                }
            }
        }
        let cp = self.w.opts.consoleplayer;
        self.wminfo.didsecret = self.w.players[cp].didsecret;
        self.wminfo.epsd = e - 1;
        self.wminfo.last = m - 1;
        // next map (0-based in wminfo.next)
        if commercial {
            if self.secretexit {
                match m {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match m {
                    31 | 32 => self.wminfo.next = 15,
                    _ => self.wminfo.next = m,
                }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if m == 9 {
            match e {
                1 => self.wminfo.next = 3,
                2 => self.wminfo.next = 5,
                3 => self.wminfo.next = 6,
                4 => self.wminfo.next = 2,
                _ => {}
            }
        } else {
            self.wminfo.next = m;
        }
        self.wminfo.maxkills = self.w.totalkills;
        self.wminfo.maxitems = self.w.totalitems;
        self.wminfo.maxsecret = self.w.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if commercial {
            if (1..=32).contains(&m) {
                PARS_D2[(m - 1) as usize] * TICRATE
            } else if m == 33 {
                -168538955
            } else {
                0
            }
        } else if e == 4 {
            // map m gets the Doom II time of map m+1
            PARS_D2[m.clamp(0, 31) as usize] * TICRATE
        } else if (1..=3).contains(&e) && (1..=9).contains(&m) {
            PARS_D1[(e - 1) as usize][(m - 1) as usize] * TICRATE
        } else {
            0
        };
        self.wminfo.pnum = cp;
        for i in 0..MAXPLAYERS {
            let p = &self.w.players[i];
            self.wminfo.plyr[i] = WbPlayer {
                in_game: self.w.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.w.leveltime,
                frags: p.frags,
            };
        }
        self.phase = Phase::Intermission;
        self.ui_events.push(UiEvent::StartIntermission);
    }

    /// The intermission ended (ch01 §6.4). Called by the frontend.
    pub fn world_done(&mut self) {
        self.pending = Pending::WorldDone;
        let cp = self.w.opts.consoleplayer;
        if self.secretexit {
            self.w.players[cp].didsecret = true;
        }
        if self.commercial() {
            let m = self.w.opts.map;
            let text = matches!(m, 6 | 11 | 20 | 30) || (self.secretexit && matches!(m, 15 | 31));
            if text {
                self.pending = Pending::None;
                self.phase = Phase::Finale;
                self.ui_events.push(UiEvent::StartFinale);
            }
        }
    }

    fn do_world_done(&mut self) {
        self.phase = Phase::Level;
        self.w.opts.map = self.wminfo.next + 1;
        self.do_load_level();
    }

    // ------------------------------------------------------------------
    // Title loop (ch01 §7)
    // ------------------------------------------------------------------

    pub fn start_title(&mut self) {
        self.demosequence = -1;
        self.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        let cp = self.w.opts.consoleplayer;
        self.w.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.pending = Pending::None;
        let steps = if self.w.opts.version == GameVersion::Ultimate || self.w.opts.version == GameVersion::Final { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        let commercial = self.commercial();
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                self.phase = Phase::DemoScreen;
                self.pagename = "TITLEPIC".into();
                self.music_request = Some((if commercial { "dm2ttl".into() } else { "intro".into() }, false));
            }
            1 => self.pending = Pending::PlayDemo("DEMO1".into()),
            2 => {
                self.pagetic = 200;
                self.phase = Phase::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.pending = Pending::PlayDemo("DEMO2".into()),
            4 => {
                self.phase = Phase::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.music_request = Some(("dm2ttl".into(), false));
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.w.opts.version >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.pending = Pending::PlayDemo("DEMO3".into()),
            6 => self.pending = Pending::PlayDemo("DEMO4".into()),
            _ => {}
        }
    }

    // ------------------------------------------------------------------
    // Recordings (ch12)
    // ------------------------------------------------------------------

    pub fn defer_play_demo(&mut self, name: &str) {
        self.pending = Pending::PlayDemo(name.to_string());
    }

    fn do_play_demo(&mut self, name: &str) {
        let data = crate::demo::load_demo_data(&self.wad, name);
        let play = DemoPlay::new(data, self.w.opts.version);
        let h = play.header.clone();
        self.w.opts.deathmatch = h.deathmatch;
        self.w.opts.respawnparm = h.respawn;
        self.w.opts.fastparm = h.fast;
        self.w.opts.nomonsters = h.nomonsters;
        self.w.opts.consoleplayer = h.consoleplayer;
        self.w.playeringame = h.playeringame;
        self.w.opts.netgame = h.playeringame[1] || self.args.has("-solo-net") || self.args.has("-netdemo");
        self.playback = None;
        self.init_new(h.skill, h.episode, h.map);
        self.usergame = false;
        self.playback = Some(play);
    }

    /// Read a command; returns true if the end marker was read.
    fn read_demo_ticcmd(&mut self, cmd: &mut TicCmd) -> bool {
        let pb = self.playback.as_mut().unwrap();
        match pb.read() {
            None => true,
            Some((f, s, t, b)) => {
                cmd.forwardmove = f;
                cmd.sidemove = s;
                cmd.angleturn = (t as u8 as i16) << 8;
                cmd.buttons = b;
                false
            }
        }
    }

    /// Recording ends at the marker. Returns false if the program should end.
    fn check_demo_status(&mut self) -> bool {
        if self.timingdemo {
            println!("timed {} gametics in {} realtics", self.gametic, 0);
            self.quit_requested = true;
            return false;
        }
        self.playback = None;
        self.w.opts.netgame = false;
        self.w.opts.deathmatch = 0;
        for i in 1..MAXPLAYERS {
            self.w.playeringame[i] = false;
        }
        self.w.opts.respawnparm = false;
        self.w.opts.fastparm = false;
        self.w.opts.nomonsters = false;
        self.w.opts.consoleplayer = 0;
        if self.singledemo {
            self.quit_requested = true;
            return false;
        }
        self.advancedemo = true;
        true
    }

    pub fn start_recording(&mut self, name: &str) {
        let maxsize = self.args.value("-maxdemo").and_then(|v| v.parse::<usize>().ok()).map(|k| k * 1024).unwrap_or(0x20000);
        let mut rec = DemoRec::new(format!("{name}.lmp"), maxsize);
        rec.write_header(&self.w, self.w.opts.version);
        self.recording = Some(rec);
    }

    /// Write a command; returns false if recording ended (program ends).
    fn write_demo_ticcmd(&mut self, cmd: &mut TicCmd) -> bool {
        let quitkey = self.cfg.key_demo_quit;
        // the possess key shares q with key_demo_quit: possession wins (see REPORT.md)
        let q_held = quitkey != self.cfg.key_possess && self.input.key(quitkey);
        let rec = self.recording.as_mut().unwrap();
        if q_held || !rec.room() || cmd.forwardmove == -128 {
            self.end_recording();
            return false;
        }
        rec.write_cmd(cmd);
        true
    }

    pub fn end_recording(&mut self) {
        if let Some(rec) = self.recording.take() {
            rec.finish();
            println!("Demo {} recorded", rec.path);
            self.quit_requested = true;
        }
    }

    // ------------------------------------------------------------------
    // Saved games (ch12 §4–§6)
    // ------------------------------------------------------------------

    pub fn save_path(&self, slot: i32) -> String {
        format!("{}/doomsav{}.dsg", self.savedir, slot)
    }

    fn do_save_game(&mut self, slot: i32, desc: &str) {
        let data = crate::savegame::write(&self.w, desc);
        if data.len() > 0x2C000 {
            fatal("Savegame buffer overrun");
        }
        let path = self.save_path(slot);
        if let Err(e) = std::fs::write(&path, &data) {
            eprintln!("couldn't write {path}: {e}");
        }
        self.savedescription.clear();
        let cp = self.w.opts.consoleplayer;
        self.w.players[cp].message = Some(self.w.info.text("game saved").to_string());
    }

    fn do_load_game(&mut self, path: &str) {
        let data = std::fs::read(path).unwrap_or_else(|_| fatal(&format!("couldn't read file {path}")));
        let Some(hdr) = crate::savegame::read_header(&data) else { return };
        self.w.opts.skill = hdr.skill;
        self.w.playeringame = hdr.playeringame;
        // a new game with this skill/episode/map; skill of the file is already in force for fast monsters
        self.prev_skill = hdr.skill;
        self.playback = None;
        self.init_new(hdr.skill, hdr.episode, hdr.map);
        crate::savegame::apply(&mut self.w, &data);
        self.usergame = true;
    }
}

/// Next/previous weapon (ch01 §2.6). Returns the command number.
pub fn next_weapon(w: &World, p: usize, dir: i32) -> usize {
    const ORDER: [usize; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
    let pl = &w.players[p];
    let cur = if pl.pendingweapon != WP_NOCHANGE { pl.pendingweapon } else { pl.readyweapon };
    let start = ORDER.iter().position(|&x| x == cur).unwrap_or(0) as i32;
    let can = |wp: usize| -> bool {
        if !pl.weaponowned[wp] {
            return false;
        }
        if wp == WP_SUPERSHOTGUN && w.opts.mode != GameMode::Commercial {
            return false;
        }
        if (wp == WP_PLASMA || wp == WP_BFG) && w.opts.mode == GameMode::Shareware {
            return false;
        }
        if wp == WP_FIST && pl.weaponowned[WP_CHAINSAW] && pl.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    };
    let mut i = start;
    loop {
        i = (i + dir).rem_euclid(9);
        if i == start || can(ORDER[i as usize]) {
            break;
        }
    }
    let wp = ORDER[i as usize];
    match wp {
        WP_CHAINSAW => 0,
        WP_SUPERSHOTGUN => 2,
        x => x,
    }
}
