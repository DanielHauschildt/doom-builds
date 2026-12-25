//! Tics, pending changes, starting and finishing levels, the title loop, the finale (chapters 01, 10 §6, 12 §1 to §3, 16).
use super::sound::Org;
use super::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FinStage {
    #[default]
    Text,
    Art,
    Cast,
}

#[derive(Clone, Default)]
pub struct Finale {
    pub stage: FinStage,
    pub clock: i32,
    pub text: String,
    pub flat: String,
    // cast of Doom II
    pub who: usize,
    pub state: usize,
    pub tics: i32,
    pub dying: bool,
    pub frames: i32,
    pub onmelee: i32,
    pub attacking: bool,
}

#[derive(Clone, Default)]
pub struct TitleLoop {
    pub step: i32,
    pub pagetic: i32,
    pub page: String,
    /// the next step is wanted
    pub advance: bool,
}

#[derive(Clone, Default)]
pub struct Demo {
    pub playing: bool,
    /// started with -playdemo or -timedemo: the program ends after it
    pub single: bool,
    pub timed: bool,
    pub name: String,
    pub data: Vec<u8>,
    pub pos: usize,
    pub recording: bool,
    pub buf: Vec<u8>,
    pub space: usize,
    /// the key q is held
    pub stop: bool,
    pub turnrest: i16,
    pub old_version: bool,
}

/// What the program was started with (chapter 01 §1.2).
#[derive(Clone, Default)]
pub struct Setup {
    pub gameversion: Option<String>,
    pub pack: Option<String>,
    pub nodeh: bool,
    pub opt: Options,
    pub deathmatch: i32,
    pub timelimit: i32,
}

pub const VERSIONS: [(&str, Version, u8); 11] = [
    ("1.2", Version::V1_2, 109),
    ("1.5", Version::V1_5, 109),
    ("1.666", Version::V1_666, 106),
    ("1.7", Version::V1_7, 107),
    ("1.8", Version::V1_8, 108),
    ("1.9", Version::V1_9, 109),
    ("hacx", Version::Hacx, 109),
    ("ultimate", Version::Ultimate, 109),
    ("final", Version::Final, 109),
    ("final2", Version::Final2, 109),
    ("chex", Version::Chex, 109),
];

const PARS: [[i32; 9]; 3] = [
    [30, 75, 120, 90, 165, 180, 180, 30, 165],
    [90, 90, 90, 120, 90, 360, 240, 30, 170],
    [90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300,
    180, 120, 30,
];

/// Order of the cast: key of the name and type.
pub const CAST: [(&str, usize); 17] = [
    ("cast zombieman", mt::ZOMBIEMAN),
    ("cast shotgun guy", mt::SHOTGUN_GUY),
    ("cast chaingunner", mt::CHAINGUNNER),
    ("cast imp", mt::IMP),
    ("cast demon", mt::DEMON),
    ("cast lost soul", mt::LOST_SOUL),
    ("cast cacodemon", mt::CACODEMON),
    ("cast hell knight", mt::HELL_KNIGHT),
    ("cast baron", mt::BARON),
    ("cast arachnotron", mt::ARACHNOTRON),
    ("cast pain elemental", mt::PAIN_ELEMENTAL),
    ("cast revenant", mt::REVENANT),
    ("cast mancubus", mt::MANCUBUS),
    ("cast arch-vile", mt::ARCH_VILE),
    ("cast spider mastermind", mt::SPIDER_MASTERMIND),
    ("cast cyberdemon", mt::CYBERDEMON),
    ("cast player", mt::PLAYER),
];

/// Game, edition and version (chapter 16 §16.2), by the game file alone.
fn identify(wad: &Wad, s: &Setup) -> (Mission, Edition, Version) {
    let name = wad.iwad_name.as_str();
    let (mut chex, mut hacx) = (false, false);
    let mut mission = match name {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Mission::Doom2,
        "plutonia.wad" => Mission::Plutonia,
        "tnt.wad" => Mission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Mission::Doom,
        "chex.wad" => {
            chex = true;
            Mission::Doom
        }
        "hacx.wad" => {
            hacx = true;
            Mission::Doom2
        }
        _ => match wad.lumps.iter().find(|l| l.name == "MAP01" || l.name == "E1M1") {
            Some(l) if l.name == "MAP01" => Mission::Doom2,
            Some(_) => Mission::Doom,
            None => fatal("Unknown or invalid IWAD file."),
        },
    };
    let has = |n: &str| wad.find(n).is_some_and(|i| i > 0);
    let mut edition = if mission == Mission::Doom {
        if has("E4M1") {
            Edition::Retail
        } else if has("E3M1") {
            Edition::Registered
        } else {
            Edition::Shareware
        }
    } else {
        if let Some(p) = &s.pack {
            mission = match p.to_ascii_lowercase().as_str() {
                "doom2" => Mission::Doom2,
                "tnt" => Mission::Tnt,
                "plutonia" => Mission::Plutonia,
                _ => fatal(&format!("Unknown mission pack '{p}'")),
            };
        }
        Edition::Doom2
    };
    let version = if let Some(v) = &s.gameversion {
        match VERSIONS.iter().find(|x| x.0 == v) {
            Some(x) => x.1,
            None => {
                eprintln!("Supported game versions:");
                VERSIONS.iter().for_each(|x| eprintln!("\t{}", x.0));
                fatal(&format!("Unknown game version '{v}'"))
            }
        }
    } else if chex {
        Version::Chex
    } else if hacx {
        Version::Hacx
    } else if matches!(mission, Mission::Tnt | Mission::Plutonia) {
        Version::Final
    } else if edition == Edition::Retail {
        Version::Ultimate
    } else {
        let mut v = Version::V1_9;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            let Some(&b) = wad.find(d).filter(|&i| i > 0).and_then(|i| wad.data(i).first()) else { continue };
            v = match b {
                0..=4 => Version::V1_2,
                106 => Version::V1_666,
                107 => Version::V1_7,
                108 => Version::V1_8,
                109 => Version::V1_9,
                _ => continue,
            };
            break;
        }
        v
    };
    if version < Version::Ultimate && edition == Edition::Retail {
        edition = Edition::Registered;
    }
    if version < Version::Final && matches!(mission, Mission::Tnt | Mission::Plutonia) {
        mission = Mission::Doom2;
    }
    (mission, edition, version)
}

impl Game {
    /// `wad` holds only the game file; `files` are added after the version has been chosen.
    pub fn new(mut wad: Wad, files: Vec<(String, Vec<u8>)>, s: &Setup) -> Game {
        let (mission, edition, version) = identify(&wad, s);
        let mut pat = deh::Patchable::default();
        if matches!(version, Version::V1_2 | Version::Hacx | Version::Chex) {
            fatal("This game version needs a patch that isn't supported.");
        }
        if !s.nodeh && wad.find("FREEDOOM").is_some() {
            if let Some(d) = wad.get("DEHACKED") {
                pat.apply(&d.to_vec(), false);
            }
        }
        let free = wad.find("FREEDOOM").is_some();
        for (name, data) in files {
            let is_wad = name.to_ascii_lowercase().ends_with(".wad");
            if let Err(e) = wad.add(&name, data) {
                fatal(&e);
            }
            if is_wad && !free {
                if edition == Edition::Shareware {
                    fatal("You cannot -file with the shareware version. Register!");
                }
                if edition == Edition::Registered {
                    let maps = (1..10).map(|m| format!("E2M{m}")).chain((1..10).filter(|&m| m != 2).map(|m| format!("E3M{m}")));
                    if maps.chain(["DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1"].map(String::from)).any(|l| wad.find(&l).is_none()) {
                        fatal("This is not the registered version.");
                    }
                }
            }
        }
        let res = map::Names::load(&wad, edition);
        let deathmatch = if version == Version::V1_2 { s.deathmatch.min(1) } else { s.deathmatch };
        let mut g = Game {
            wad: Arc::new(wad),
            pat,
            edition,
            mission,
            version,
            opt: s.opt.clone(),
            res,
            phase: Phase::Title,
            pending: Pending::None,
            gametic: 0,
            leveltime: 0,
            skill: 0,
            episode: 0,
            map: 0,
            netgame: s.opt.solonet,
            deathmatch,
            respawnmonsters: false,
            paused: false,
            menuactive: false,
            usergame: false,
            automap_open: false,
            consoleplayer: 0,
            displayplayer: 0,
            playeringame: [true, false, false, false],
            players: Default::default(),
            local_cmds: Default::default(),
            turbodetected: [false; 4],
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            secretexit: false,
            wminfo_next: 0,
            wm: Default::default(),
            wi: Default::default(),
            fin: Default::default(),
            title: Default::default(),
            demo: Default::default(),
            save: Default::default(),
            timelimit: s.timelimit,
            sky: "SKY1".into(),
            music: None,
            music_serial: 0,
            music_paused: false,
            quit: false,
            screenshot: false,
            info: tables::INFO.to_vec(),
            prnd: 0,
            mrnd: 0,
            mo: vec![],
            movers: vec![],
            thinkers: vec![],
            sectors: vec![],
            numsectors: 0,
            lines: vec![],
            sides: vec![],
            segs: vec![],
            ssecs: vec![],
            nodes: vec![],
            reject: vec![],
            blockmap: vec![],
            blocklinks: vec![],
            bmaporgx: 0,
            bmaporgy: 0,
            bmapw: 0,
            bmaph: 0,
            valid: 1,
            playerstarts: [[0; 5]; 4],
            dmstarts: vec![],
            bodyque: vec![],
            itemque: Default::default(),
            totalkills: 0,
            totalitems: 0,
            totalsecrets: 0,
            timer: 0,
            scrollers: vec![],
            activeceilings: [NONE; 30],
            activeplats: [NONE; 30],
            buttons: [Button::default(); 16],
            tm: Tm { thing: NONE, ceilingline: NONE, ..Default::default() },
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: NONE,
            trace: Default::default(),
            intercepts: vec![],
            bulletslope: 0,
            onground: false,
            crushchange: false,
            nofit: false,
            in_changesector: false,
            braintargets: vec![],
            braintargeton: 0,
            brain_easy: 0,
            snd: Default::default(),
            ev: Default::default(),
            paint: Default::default(),
        };
        g.init_sound();
        g
    }

    // ---- one tic (chapter 01 §3) ----

    /// Returns false if the program ends in this tic, which then doesn't count.
    pub fn tic(&mut self) -> bool {
        if self.title.advance {
            self.title_step();
        }
        for n in 0..4 {
            if self.playeringame[n] && self.players[n].life == Life::Reborn {
                if self.netgame {
                    self.reborn_netgame(n);
                } else {
                    self.pending = Pending::LoadLevel;
                }
            }
        }
        while self.pending != Pending::None {
            self.carry_out();
        }
        if !self.take_commands() {
            return false;
        }
        for n in 0..4 {
            if !self.playeringame[n] {
                continue;
            }
            let b = self.players[n].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        self.music_paused = self.paused;
                    }
                    2 => {
                        self.save.slot = (b >> 2 & 7) as i32;
                        if self.save.desc.is_empty() {
                            self.save.desc = "NET GAME".into();
                        }
                        self.pending = Pending::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.phase {
            Phase::Level => self.level_tic(),
            Phase::Intermission => self.wi_ticker(),
            Phase::Finale => self.finale_tic(),
            Phase::Title => {
                self.title.pagetic -= 1;
                if self.title.pagetic < 0 {
                    self.title.advance = true;
                }
            }
        }
        self.gametic = self.gametic.wrapping_add(1);
        true
    }

    fn level_tic(&mut self) {
        if self.paused || (self.menuactive && !self.netgame && !self.demo.playing && self.players[self.consoleplayer].viewz != 1) {
            return;
        }
        for n in 0..4 {
            if self.playeringame[n] {
                self.player_think(n);
            }
        }
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => {
                    if !self.mo[m].removed {
                        self.mobj_turn(m);
                    }
                }
                Thinker::Mover(m) => {
                    if !self.movers[m].removed {
                        self.mover_turn(m);
                    }
                }
            }
            i += 1;
        }
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
        self.paint_check_won();
        let (mo, mv) = (&self.mo, &self.movers);
        self.thinkers.retain(|t| match t {
            Thinker::Mobj(m) => !mo[*m].removed,
            Thinker::Mover(m) => !mv[*m].removed,
        });
    }

    pub fn carry_out(&mut self) {
        let p = std::mem::take(&mut self.pending);
        match p {
            Pending::None => {}
            Pending::LoadLevel => self.start_level(),
            Pending::NewGame => {
                self.demo.playing = false;
                self.netgame = false;
                self.deathmatch = 0;
                self.playeringame = [true, false, false, false];
                self.opt.respawn = false;
                self.opt.fast = false;
                self.opt.nomonsters = false;
                self.consoleplayer = 0;
                self.ev.game_started += 1;
                self.init_new(self.d_skill, self.d_episode, self.d_map);
            }
            Pending::LoadGame => self.do_load_game(),
            Pending::SaveGame => self.do_save_game(),
            Pending::PlayDemo => self.do_play_demo(),
            Pending::Completed => self.do_completed(),
            Pending::Victory => self.start_finale(),
            Pending::WorldDone => {
                self.map = self.wm.next + 1;
                self.start_level();
            }
            Pending::Screenshot => {
                self.screenshot = true;
                let t = self.text("screenshot");
                self.players[self.consoleplayer].message = Some(t);
            }
        }
    }

    // ---- commands and recordings ----

    fn take_commands(&mut self) -> bool {
        for n in 0..4 {
            if !self.playeringame[n] {
                continue;
            }
            self.players[n].cmd = self.local_cmds[n];
            if self.demo.playing {
                let d = &mut self.demo;
                if d.pos >= d.data.len() || d.data[d.pos] == 0x80 || d.pos + 4 > d.data.len() {
                    if self.demo_end() {
                        return false;
                    }
                } else {
                    let b = &d.data[d.pos..d.pos + 4];
                    let c = &mut self.players[n].cmd;
                    c.forward = b[0] as i8;
                    c.side = b[1] as i8;
                    c.turn = ((b[2] as u16) << 8) as i16;
                    c.buttons = b[3];
                    d.pos += 4;
                }
            }
            if self.demo.recording {
                let c = &mut self.players[n].cmd;
                let d = &mut self.demo;
                c.turn = (((c.turn as i32 + 128) >> 8) << 8) as i16;
                if d.stop || c.forward == -128 || d.buf.len() as i64 > d.space as i64 - 16 {
                    self.quit = true;
                    return false;
                }
                d.buf.extend([c.forward as u8, c.side as u8, (c.turn >> 8) as u8, c.buttons]);
            }
            if self.players[n].cmd.forward > 50 {
                self.turbodetected[n] = true;
            }
            if self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == n as i32 && self.turbodetected[n] {
                let name = self.text(&format!("chat player {n}"));
                let t = self.text("turbo");
                let m = if t.contains("%s") { t.replacen("%s", &name, 1) } else { format!("{name} is turbo!") };
                self.players[self.consoleplayer].message = Some(m);
                self.turbodetected[n] = false;
            }
        }
        true
    }

    /// The marker was read. Returns true if the program ends now.
    fn demo_end(&mut self) -> bool {
        if self.demo.single {
            self.demo.playing = false;
            self.quit = true;
            return true;
        }
        self.demo.playing = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.opt.respawn = false;
        self.opt.fast = false;
        self.opt.nomonsters = false;
        self.consoleplayer = 0;
        self.title.advance = true;
        false
    }

    fn version_byte(&self) -> u8 {
        VERSIONS.iter().find(|v| v.1 == self.version).unwrap().2
    }

    fn do_play_demo(&mut self) {
        let data = self.wad.must(&self.demo.name).to_vec();
        if data.len() < 13 || data[0] != self.version_byte() {
            fatal(&format!(
                "Demo is from a different game version! (read {}, should be {})",
                data.first().copied().unwrap_or(0),
                self.version_byte()
            ));
        }
        self.deathmatch = data[4] as i32;
        self.opt.respawn = data[5] != 0;
        self.opt.fast = data[6] != 0;
        self.opt.nomonsters = data[7] != 0;
        self.consoleplayer = (data[8] & 3) as usize;
        for i in 0..4 {
            self.playeringame[i] = data[9 + i] != 0;
        }
        self.netgame = self.playeringame[1] || self.opt.solonet;
        self.init_new(data[1] as i32, data[2] as i32, data[3] as i32);
        self.demo.data = data;
        self.demo.pos = 13;
        self.demo.playing = true;
        self.usergame = false;
    }

    /// Recording starts before the first tic.
    pub fn start_recording(&mut self, space: usize) {
        let p = self.playeringame;
        self.demo.buf = vec![
            self.version_byte(), self.skill as u8, self.episode as u8, self.map as u8, self.deathmatch as u8, self.opt.respawn as u8,
            self.opt.fast as u8, self.opt.nomonsters as u8, self.consoleplayer as u8, p[0] as u8, p[1] as u8, p[2] as u8, p[3] as u8,
        ];
        self.demo.space = space;
        self.demo.recording = true;
    }

    /// Rounds the turn of a command as a recording stores it, and keeps the rest for the next one.
    pub fn round_turn(&mut self, turn: i16) -> i16 {
        let t = turn.wrapping_add(self.demo.turnrest);
        let r = (t.wrapping_add(128) as u16 & 0xFF00) as i16;
        self.demo.turnrest = t.wrapping_sub(r);
        r
    }

    // ---- starting games and levels (chapter 01 §4) ----

    pub fn new_game_later(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.pending = Pending::NewGame;
    }

    pub fn init_new(&mut self, skill: i32, mut episode: i32, mut map: i32) {
        self.paused = false;
        self.music_paused = false;
        let skill = skill.min(4);
        if self.version >= Version::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if self.edition == Edition::Shareware && episode > 1 {
            episode = 1;
        }
        map = map.max(1);
        if !self.doom2() {
            map = map.min(9);
        }
        self.prnd = 0;
        self.mrnd = 0;
        self.respawnmonsters = skill == 4 || self.opt.respawn;
        if self.opt.fast || (skill == 4 && self.skill != 4) {
            for s in 477..=489 {
                self.pat.states[s].tics >>= 1;
            }
            for t in [mt::BARON_SHOT, mt::CACODEMON_SHOT, mt::IMP_SHOT] {
                self.info[t].speed = 20 * FU;
            }
        } else if skill != 4 && self.skill == 4 {
            for s in 477..=489 {
                self.pat.states[s].tics <<= 1;
            }
            self.info[mt::BARON_SHOT].speed = 15 * FU;
            self.info[mt::CACODEMON_SHOT].speed = 10 * FU;
            self.info[mt::IMP_SHOT].speed = 10 * FU;
        }
        for p in self.players.iter_mut() {
            p.life = Life::Reborn;
        }
        self.usergame = true;
        self.demo.playing = false;
        self.automap_open = false;
        self.episode = episode;
        self.map = map;
        self.skill = skill;
        self.sky = if self.doom2() {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }.into()
        } else {
            format!("SKY{}", if (1..=4).contains(&episode) { episode } else { 1 })
        };
        self.start_level();
    }

    pub fn start_level(&mut self) {
        self.phase = Phase::Level;
        self.ev.force_wipe = true;
        for n in 0..4 {
            if self.playeringame[n] && self.players[n].life == Life::Dead {
                self.players[n].life = Life::Reborn;
            }
            self.players[n].frags = [0; 4];
        }
        self.turbodetected = [false; 4];
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.pending = Pending::None;
        self.local_cmds = Default::default();
        self.paused = false;
        self.ev.level_started += 1;
    }

    // ---- finishing levels (chapter 01 §6) ----

    fn do_completed(&mut self) {
        for n in 0..4 {
            if !self.playeringame[n] {
                continue;
            }
            let p = &mut self.players[n];
            p.powers = [0; 6];
            p.cards = [false; 6];
            p.extralight = 0;
            p.fixedcolormap = 0;
            p.damagecount = 0;
            p.bonuscount = 0;
            let m = p.mo;
            self.mo[m].flags &= !MF_SHADOW;
        }
        self.automap_open = false;
        self.ev.level_completed += 1;
        let (d2, map, ep) = (self.doom2(), self.map, self.episode);
        if !d2 {
            if map == 8 || (self.version == Version::Chex && map == 5) {
                self.pending = Pending::Victory;
                return;
            }
            if map == 9 {
                self.players.iter_mut().for_each(|p| p.didsecret = true);
            }
        }
        let me = self.consoleplayer;
        let w = &mut self.wm;
        w.didsecret = self.players[me].didsecret;
        w.epsd = ep - 1;
        w.last = map - 1;
        if d2 {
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
            match ep {
                1 => w.next = 3,
                2 => w.next = 5,
                3 => w.next = 6,
                4 => w.next = 2,
                _ => {}
            }
        } else {
            w.next = map;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecrets;
        w.maxfrags = 0;
        w.partime = if d2 {
            if map == 33 { -168538955 } else { 35 * CPARS.get(map as usize - 1).copied().unwrap_or(0) }
        } else if ep < 4 {
            35 * PARS[(ep - 1) as usize][(map - 1) as usize]
        } else {
            35 * CPARS[map as usize]
        };
        w.pnum = me;
        w.share = self.paint.share();
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = wi::WbPl { inn: self.playeringame[i], kills: p.kills, items: p.items, secrets: p.secrets, time: self.leveltime, frags: p.frags };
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
        if self.doom2() && (matches!(self.map, 6 | 11 | 20 | 30) || (self.secretexit && matches!(self.map, 15 | 31))) {
            self.start_finale();
        }
    }

    // ---- finale (chapter 10 §6) ----

    fn start_finale(&mut self) {
        self.pending = Pending::None;
        self.phase = Phase::Finale;
        self.automap_open = false;
        let d2 = self.doom2();
        self.music_by_name(if d2 { "read_m" } else { "victor" }, true);
        let (key, flat, bg) = if d2 {
            let pack = match self.mission {
                Mission::Plutonia => "Plutonia ",
                Mission::Tnt => "TNT ",
                _ => "",
            };
            let flat = match self.map {
                6 => "SLIME16",
                11 => "RROCK14",
                20 => "RROCK07",
                30 => "RROCK17",
                15 => "RROCK13",
                _ => "RROCK19",
            };
            (format!("finale {pack}MAP{:02}", self.map), flat, format!("BGFLAT{:02}", self.map))
        } else {
            let e = self.episode;
            let flat = match e {
                1 => "FLOOR4_8",
                2 => "SFLR6_1",
                3 => "MFLR8_4",
                4 => "MFLR8_3",
                _ => "F_SKY1",
            };
            (format!("finale E{e}"), flat, format!("BGFLATE{e}"))
        };
        self.fin = Finale { text: self.text(&key), flat: self.pat.texts.bg.get(&bg).cloned().unwrap_or(flat.into()), ..Default::default() };
    }

    fn finale_tic(&mut self) {
        if self.doom2() && self.fin.clock > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.map == 30 {
                self.start_cast();
            } else {
                self.pending = Pending::WorldDone;
            }
        }
        self.fin.clock += 1;
        if self.fin.stage == FinStage::Cast {
            self.cast_tic();
            return;
        }
        if !self.doom2() && self.fin.stage == FinStage::Text && self.fin.clock > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.clock = 0;
            self.fin.stage = FinStage::Art;
            self.ev.force_wipe = true;
            if self.episode == 3 {
                self.music_by_name("bunny", false);
            }
        }
    }

    fn start_cast(&mut self) {
        self.ev.force_wipe = true;
        self.fin.stage = FinStage::Cast;
        self.fin.who = 0;
        self.fin.dying = false;
        self.fin.frames = 0;
        self.fin.onmelee = 0;
        self.fin.attacking = false;
        self.cast_state(self.info[CAST[0].1].see as usize);
        self.music_by_name("evil", true);
    }
    /// The duration is that of the state; when it lasts forever, 15.
    fn cast_state(&mut self, s: usize) {
        self.fin.state = s;
        self.fin.tics = self.pat.states[s].tics;
    }

    fn cast_tic(&mut self) {
        self.fin.tics -= 1;
        if self.fin.tics > 0 {
            return;
        }
        let i = self.info[CAST[self.fin.who].1];
        let cur = self.pat.states[self.fin.state];
        let mut end = false;
        if cur.tics == -1 || cur.next == 0 {
            self.fin.who = (self.fin.who + 1) % CAST.len();
            self.fin.dying = false;
            let i = self.info[CAST[self.fin.who].1];
            if i.seesound != 0 {
                self.sound(Org::None, i.seesound as i32);
            }
            self.fin.state = i.see as usize;
            self.fin.frames = 0;
        } else if self.fin.state == 154 {
            end = true;
        } else {
            self.fin.state = cur.next as usize;
            self.fin.frames += 1;
            let s = match self.fin.state {
                154 => sfx::DSHTGN,
                185 => sfx::PISTOL,
                218 | 417..=419 | 616 | 617 => sfx::SHOTGN,
                256 => sfx::VILATK,
                336 => sfx::SKESWG,
                338 => sfx::SKEPCH,
                340 => sfx::SKEATK,
                377 | 380 | 383 | 505 | 538 | 567 => sfx::FIRSHT,
                454 => sfx::CLAW,
                486 => sfx::SGTATK,
                590 | 710 => sfx::SKLATK,
                648 => sfx::PLASMA,
                685 | 687 | 689 => sfx::RLAUNC,
                _ => 0,
            };
            if s != 0 {
                self.sound(Org::None, s);
            }
        }
        if !end {
            let i = if self.fin.frames == 0 { self.info[CAST[self.fin.who].1] } else { i };
            if self.fin.frames == 12 {
                self.fin.attacking = true;
                let (a, b) = if self.fin.onmelee != 0 { (i.melee, i.missile) } else { (i.missile, i.melee) };
                self.fin.onmelee ^= 1;
                self.fin.state = if a != 0 { a } else { b } as usize;
            }
            end = self.fin.attacking && (self.fin.frames == 24 || self.fin.state == i.see as usize);
        }
        if end {
            self.fin.attacking = false;
            self.fin.frames = 0;
            self.fin.state = self.info[CAST[self.fin.who].1].see as usize;
        }
        self.fin.tics = self.pat.states[self.fin.state].tics;
        if self.fin.tics == -1 {
            self.fin.tics = 15;
        }
    }

    /// A key goes down during the cast.
    pub fn cast_key(&mut self) {
        if self.fin.dying {
            return;
        }
        let i = self.info[CAST[self.fin.who].1];
        self.fin.dying = true;
        self.cast_state(i.death as usize);
        self.fin.frames = 0;
        self.fin.attacking = false;
        // death sounds of monsters are never played
        if i.deathsound != 0 && CAST[self.fin.who].1 == mt::PLAYER {
            self.sound(Org::None, i.deathsound as i32);
        }
    }

    // ---- the title loop (chapter 01 §7) ----

    pub fn start_title(&mut self) {
        self.title.step = -1;
        self.title.advance = true;
    }

    fn title_step(&mut self) {
        self.players[self.consoleplayer].life = Life::Alive;
        self.title.advance = false;
        self.usergame = false;
        self.paused = false;
        self.pending = Pending::None;
        let steps = if matches!(self.version, Version::Ultimate | Version::Final) { 7 } else { 6 };
        self.title.step = (self.title.step + 1) % steps;
        let d2 = self.doom2();
        let page = |g: &mut Game, name: &str, tics: i32| {
            g.phase = Phase::Title;
            g.title.page = name.into();
            g.title.pagetic = tics;
        };
        match self.title.step {
            0 => {
                page(self, "TITLEPIC", if d2 { 385 } else { 170 });
                self.music_by_name(if d2 { "dm2ttl" } else { "intro" }, false);
            }
            2 => page(self, "CREDIT", 200),
            4 if d2 => {
                page(self, "TITLEPIC", 385);
                self.music_by_name("dm2ttl", false);
            }
            4 => page(self, if self.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }, 200),
            s => {
                self.demo.name = format!("DEMO{}", [0, 1, 0, 2, 0, 3, 4][s as usize]);
                self.demo.single = false;
                self.pending = Pending::PlayDemo;
            }
        }
    }
}
