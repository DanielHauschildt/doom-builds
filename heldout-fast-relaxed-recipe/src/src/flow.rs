// Game flow per tic (chapter 01 §3, §6), demos (chapter 12), intermission and
// finale tickers (chapter 10 §5, §6).
use crate::defs::*;
use crate::game::Game;
use crate::tables::sfx;

const TICRATE: i32 = 35;
const DEMOMARKER: u8 = 0x80;

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150,
    150, 300, 330, 420, 300, 180, 120, 30,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WiState {
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Debug)]
pub struct Inter {
    pub state: WiState,
    pub accelerate: bool,
    pub cnt: i32,
    pub bcnt: i32,
    pub sp_state: i32,
    pub cnt_pause: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dofrags: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub pointeron: bool,
    /// animation state: (next tic, current picture or -1)
    pub anims: Vec<(i32, i32)>,
    pub first_refresh: bool,
}

impl Inter {
    pub fn new() -> Inter {
        Inter {
            state: WiState::NoState,
            accelerate: false,
            cnt: 0,
            bcnt: 0,
            sp_state: 0,
            cnt_pause: 0,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            cnt_frags: [0; 4],
            cnt_time: 0,
            cnt_par: 0,
            dofrags: 0,
            dm_frags: [[0; 4]; 4],
            dm_totals: [0; 4],
            pointeron: false,
            anims: Vec::new(),
            first_refresh: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finale {
    pub stage: i32, // 0 text, 1 end picture, 2 cast
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub cast: crate::finale::Cast,
}

impl Game {
    // ---------------- the tic ----------------

    /// One tic (chapter 01 §3.1). `cmds` are the locally made commands for each player.
    pub fn ticker(&mut self, cmds: &[TicCmd; 4]) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::LoadGame | GameAction::SaveGame | GameAction::Screenshot => {
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = cmds[i];
            if self.demoplayback {
                self.read_demo_ticcmd(i);
                if self.demo_ended {
                    return;
                }
            }
            if self.demorecording {
                self.write_demo_ticcmd(i);
                if self.demo_ended {
                    return;
                }
            }
            if self.players[i].cmd.forwardmove as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                let colors = ["Green", "Indigo", "Brown", "Red"];
                let msg = format!("{}:  is turbo!", colors[i]);
                let cp = self.consoleplayer;
                self.players[cp].message = Some(msg);
                self.turbodetected[i] = false;
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                match self.players[i].cmd.buttons & 3 {
                    1 => {
                        self.paused = !self.paused;
                    }
                    2 => {
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.after_level_tic();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// Status bar, automap and messages (front end); here only the parts with state.
    fn after_level_tic(&mut self) {
        self.hud_tick();
    }

    pub fn p_ticker(&mut self) {
        let _prof = crate::prof::Scope::new(11);
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    // ---------------- demos ----------------

    fn read_demo_ticcmd(&mut self, i: usize) {
        let d = &self.demo_data;
        let p = self.demo_pos;
        if p >= d.len() || d[p] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        if p + 4 > d.len() {
            self.check_demo_status();
            return;
        }
        let c = &mut self.players[i].cmd;
        c.forwardmove = d[p] as i8;
        c.sidemove = d[p + 1] as i8;
        c.angleturn = ((d[p + 2] as u16) << 8) as i16;
        c.buttons = d[p + 3];
        self.demo_pos += 4;
    }

    fn write_demo_ticcmd(&mut self, i: usize) {
        if self.quit_key_down {
            self.check_demo_status();
            return;
        }
        let c = self.players[i].cmd;
        if c.forwardmove == -128 {
            self.check_demo_status();
            return;
        }
        if self.demo_rec.len() + 16 > self.demo_maxsize {
            self.check_demo_status();
            return;
        }
        let at = (c.angleturn as i32 + 128) >> 8;
        self.demo_rec.push(c.forwardmove as u8);
        self.demo_rec.push(c.sidemove as u8);
        self.demo_rec.push(at as u8);
        self.demo_rec.push(c.buttons);
        let c = &mut self.players[i].cmd;
        c.angleturn = ((at as u8 as u16) << 8) as i16;
    }

    pub fn write_demo_file(&mut self) {
        let mut v = self.demo_rec.clone();
        v.push(DEMOMARKER);
        if let Err(e) = std::fs::write(&self.demo_rec_name, &v) {
            eprintln!("could not write {}: {}", self.demo_rec_name, e);
        }
    }

    /// End of a recording or playback (chapter 12 §2, §3.3).
    pub fn check_demo_status(&mut self) {
        if self.timingdemo {
            let realtics = crate::now_tics() - self.demo_starttime;
            self.timed_result = Some((self.gametic, realtics));
            self.demo_ended = true;
            return;
        }
        if self.demoplayback {
            self.demoplayback = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..4 {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            if self.singledemo {
                self.demo_ended = true;
            }
            return;
        }
        if self.demorecording {
            self.write_demo_file();
            self.demorecording = false;
            self.demo_ended = true;
            println!("Demo {} recorded", self.demo_rec_name);
        }
    }

    pub fn begin_recording(&mut self) {
        self.demo_rec.clear();
        self.demo_rec.push(109);
        self.demo_rec.push(self.gameskill as u8);
        self.demo_rec.push(self.gameepisode as u8);
        self.demo_rec.push(self.gamemap as u8);
        self.demo_rec.push(self.deathmatch as u8);
        self.demo_rec.push(self.respawnparm as u8);
        self.demo_rec.push(self.fastparm as u8);
        self.demo_rec.push(self.nomonsters as u8);
        self.demo_rec.push(self.consoleplayer as u8);
        for i in 0..4 {
            self.demo_rec.push(self.playeringame[i] as u8);
        }
        self.demorecording = true;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let d = self.demo_data.clone();
        if d.is_empty() || d[0] != 109 {
            crate::fatal(&format!(
                "Demo is from a different game version! (read {}, should be 109)",
                d.first().copied().unwrap_or(0)
            ));
        }
        if d.len() < 13 {
            crate::fatal("demo too short");
        }
        let skill = d[1] as i32;
        let episode = d[2] as i32;
        let map = d[3] as i32;
        self.deathmatch = d[4] as i32;
        self.respawnparm = d[5] != 0;
        self.fastparm = d[6] != 0;
        self.nomonsters = d[7] != 0;
        self.consoleplayer = d[8] as usize & 3;
        for i in 0..4 {
            self.playeringame[i] = d[9 + i] != 0;
        }
        self.demo_pos = 13;
        if self.playeringame[1] || self.solonet {
            self.netgame = true;
        }
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
        self.demo_starttime = crate::now_tics();
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    // ---------------- level end (chapter 01 §6) ----------------

    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; 6];
        pl.cards = [false; 6];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        let mo = pl.mo;
        if mo != NONE {
            self.mobjs[mo as usize].flags &= !crate::tables::mf::SHADOWED;
        }
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.automapactive = false;
        }
        self.automap_hides_view = true;
        if !self.commercial {
            match self.gamemap {
                8 => {
                    self.gameaction = GameAction::Victory;
                    return;
                }
                9 => {
                    for i in 0..MAXPLAYERS {
                        self.players[i].didsecret = true;
                    }
                }
                _ => {}
            }
        }
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        if self.commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => w.next = 15,
                    _ => w.next = self.gamemap,
                }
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
        w.maxfrags = 0;
        w.partime = if self.commercial {
            let m = self.gamemap - 1;
            if (0..32).contains(&m) {
                TICRATE * CPARS[m as usize]
            } else if m == 32 {
                -168538955
            } else {
                0
            }
        } else {
            let e = self.gameepisode;
            let m = self.gamemap;
            if (1..=3).contains(&e) && (0..10).contains(&m) {
                TICRATE * PARS[e as usize][m as usize]
            } else if e == 4 && (0..10).contains(&m) {
                // reads on into the Doom II table
                TICRATE * CPARS[m as usize]
            } else {
                0
            }
        };
        w.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            w.plyr[i].in_ = self.playeringame[i];
            w.plyr[i].skills = p.killcount;
            w.plyr[i].sitems = p.itemcount;
            w.plyr[i].ssecret = p.secretcount;
            w.plyr[i].stime = self.leveltime;
            w.plyr[i].frags = p.frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            let cp = self.consoleplayer;
            self.players[cp].didsecret = true;
        }
        if self.commercial {
            let m = self.gamemap;
            let finale = match m {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if finale {
                self.start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.automap_hides_view = false;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------- intermission (chapter 10 §5) ----------------

    fn wi_start(&mut self) {
        let w = &mut self.wminfo;
        if w.maxkills == 0 {
            w.maxkills = 1;
        }
        if w.maxitems == 0 {
            w.maxitems = 1;
        }
        if w.maxsecret == 0 {
            w.maxsecret = 1;
        }
        if self.gamemode != GameMode::Retail && w.epsd > 2 {
            w.epsd -= 3;
        }
        let dofrags = self.inter.dofrags;
        let anims_ptr = self.inter.pointeron;
        self.inter = crate::flow::Inter::new();
        self.inter.dofrags = dofrags;
        self.inter.pointeron = anims_ptr;
        self.inter.state = WiState::StatCount;
        self.inter.cnt_pause = TICRATE;
        if self.deathmatch != 0 {
            self.inter.sp_state = 1;
        } else if self.netgame {
            self.inter.sp_state = 1;
            let mut df = self.inter.dofrags;
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    df += self.frag_sum(i);
                }
            }
            self.inter.dofrags = (df != 0) as i32;
        } else {
            self.inter.sp_state = 1;
            self.inter.cnt_kills[0] = -1;
            self.inter.cnt_items[0] = -1;
            self.inter.cnt_secret[0] = -1;
            self.inter.cnt_time = -1;
            self.inter.cnt_par = -1;
        }
        self.wi_init_anims();
    }

    fn frag_sum(&self, p: usize) -> i32 {
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && i != p {
                f += self.wminfo.plyr[p].frags[i];
            }
        }
        f - self.wminfo.plyr[p].frags[p]
    }

    fn wi_sound(&mut self, s: i32) {
        self.start_sound(SoundOrigin::None, s);
    }

    fn wi_ticker(&mut self) {
        self.inter.bcnt += 1;
        // buttons
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_ATTACK != 0 {
                if !self.players[i].attackdown {
                    self.inter.accelerate = true;
                }
                self.players[i].attackdown = true;
            } else {
                self.players[i].attackdown = false;
            }
            if b & BT_USE != 0 {
                if !self.players[i].usedown {
                    self.inter.accelerate = true;
                }
                self.players[i].usedown = true;
            } else {
                self.players[i].usedown = false;
            }
        }
        match self.inter.state {
            WiState::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_net();
                } else {
                    self.wi_update_sp();
                }
            }
            WiState::ShowNextLoc => {
                self.wi_update_anims();
                self.inter.cnt -= 1;
                if self.inter.cnt == 0 || self.inter.accelerate {
                    self.wi_init_nostate();
                } else {
                    self.inter.pointeron = (self.inter.cnt & 31) < 20;
                }
            }
            WiState::NoState => {
                self.wi_update_anims();
                self.inter.cnt -= 1;
                if self.inter.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_init_nostate(&mut self) {
        self.inter.state = WiState::NoState;
        self.inter.accelerate = false;
        self.inter.cnt = 10;
        // the end phase always draws the pointer and leaves it visible (10 §5.7)
        self.inter.pointeron = true;
    }

    fn wi_init_shownextloc(&mut self) {
        self.inter.state = WiState::ShowNextLoc;
        self.inter.accelerate = false;
        self.inter.cnt = 4 * TICRATE;
        self.wi_init_anims();
    }

    fn wi_next_phase(&mut self) {
        if self.commercial {
            self.wi_init_nostate();
        } else {
            self.wi_init_shownextloc();
        }
    }

    fn wi_update_sp(&mut self) {
        self.wi_update_anims();
        let w = self.wminfo;
        let me = w.pnum;
        let pl = w.plyr[me];
        let it = &mut self.inter;
        if it.accelerate && it.sp_state != 10 {
            it.accelerate = false;
            it.cnt_kills[0] = (pl.skills * 100) / w.maxkills;
            it.cnt_items[0] = (pl.sitems * 100) / w.maxitems;
            it.cnt_secret[0] = (pl.ssecret * 100) / w.maxsecret;
            it.cnt_time = pl.stime / TICRATE;
            it.cnt_par = w.partime / TICRATE;
            it.sp_state = 10;
            self.wi_sound(sfx::BAREXP);
            return;
        }
        let bc = it.bcnt & 3 == 0;
        match it.sp_state {
            2 | 4 | 6 => {
                let (cnt, goal) = match it.sp_state {
                    2 => (&mut it.cnt_kills[0], (pl.skills * 100) / w.maxkills),
                    4 => (&mut it.cnt_items[0], (pl.sitems * 100) / w.maxitems),
                    _ => (&mut it.cnt_secret[0], (pl.ssecret * 100) / w.maxsecret),
                };
                *cnt += 2;
                let done = *cnt >= goal;
                if done {
                    *cnt = goal;
                    it.sp_state += 1;
                }
                if bc {
                    self.wi_sound(sfx::PISTOL);
                }
                if done {
                    self.wi_sound(sfx::BAREXP);
                }
            }
            8 => {
                it.cnt_time += 3;
                if it.cnt_time >= pl.stime / TICRATE {
                    it.cnt_time = pl.stime / TICRATE;
                }
                it.cnt_par += 3;
                let mut done = false;
                if it.cnt_par >= w.partime / TICRATE {
                    it.cnt_par = w.partime / TICRATE;
                    if it.cnt_time >= pl.stime / TICRATE {
                        it.sp_state += 1;
                        done = true;
                    }
                }
                if bc {
                    self.wi_sound(sfx::PISTOL);
                }
                if done {
                    self.wi_sound(sfx::BAREXP);
                }
            }
            10 => {
                if it.accelerate {
                    self.wi_sound(sfx::SGCOCK);
                    self.wi_next_phase();
                }
            }
            s if s & 1 != 0 => {
                it.cnt_pause -= 1;
                if it.cnt_pause == 0 {
                    it.sp_state += 1;
                    it.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_update_net(&mut self) {
        self.wi_update_anims();
        let w = self.wminfo;
        if self.inter.accelerate && self.inter.sp_state != 10 {
            self.inter.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let pl = w.plyr[i];
                self.inter.cnt_kills[i] = (pl.skills * 100) / w.maxkills;
                self.inter.cnt_items[i] = (pl.sitems * 100) / w.maxitems;
                self.inter.cnt_secret[i] = (pl.ssecret * 100) / w.maxsecret;
                if self.inter.dofrags != 0 {
                    self.inter.cnt_frags[i] = self.frag_sum(i);
                }
            }
            self.wi_sound(sfx::BAREXP);
            self.inter.sp_state = 10;
        }
        let bc = self.inter.bcnt & 3 == 0;
        match self.inter.sp_state {
            2 | 4 | 6 => {
                if bc {
                    self.wi_sound(sfx::PISTOL);
                }
                let mut still = false;
                let st = self.inter.sp_state;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    let pl = w.plyr[i];
                    let (cnt, goal) = match st {
                        2 => (&mut self.inter.cnt_kills[i], (pl.skills * 100) / w.maxkills),
                        4 => (&mut self.inter.cnt_items[i], (pl.sitems * 100) / w.maxitems),
                        _ => (&mut self.inter.cnt_secret[i], (pl.ssecret * 100) / w.maxsecret),
                    };
                    *cnt += 2;
                    if *cnt >= goal {
                        *cnt = goal;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.wi_sound(sfx::BAREXP);
                    if st == 6 {
                        self.inter.sp_state += 1 + 2 * (self.inter.dofrags == 0) as i32;
                    } else {
                        self.inter.sp_state += 1;
                    }
                }
            }
            8 => {
                if bc {
                    self.wi_sound(sfx::PISTOL);
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    self.inter.cnt_frags[i] += 1;
                    let fsum = self.frag_sum(i);
                    if self.inter.cnt_frags[i] >= fsum {
                        self.inter.cnt_frags[i] = fsum;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.wi_sound(sfx::PLDETH);
                    self.inter.sp_state += 1;
                }
            }
            10 => {
                if self.inter.accelerate {
                    self.wi_sound(sfx::SGCOCK);
                    self.wi_next_phase();
                }
            }
            s if s & 1 != 0 => {
                self.inter.cnt_pause -= 1;
                if self.inter.cnt_pause == 0 {
                    self.inter.sp_state += 1;
                    self.inter.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_update_dm(&mut self) {
        self.wi_update_anims();
        let w = self.wminfo;
        if self.inter.accelerate && self.inter.sp_state != 4 {
            self.inter.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        self.inter.dm_frags[i][j] = w.plyr[i].frags[j];
                    }
                }
                self.inter.dm_totals[i] = self.frag_sum(i);
            }
            self.wi_sound(sfx::BAREXP);
            self.inter.sp_state = 4;
        }
        match self.inter.sp_state {
            2 => {
                if self.inter.bcnt & 3 == 0 {
                    self.wi_sound(sfx::PISTOL);
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    for j in 0..MAXPLAYERS {
                        if self.playeringame[j] && self.inter.dm_frags[i][j] != w.plyr[i].frags[j] {
                            let f = &mut self.inter.dm_frags[i][j];
                            if w.plyr[i].frags[j] < 0 {
                                *f -= 1;
                            } else {
                                *f += 1;
                            }
                            *f = (*f).clamp(-99, 99);
                            still = true;
                        }
                    }
                    let t = self.frag_sum(i).clamp(-99, 99);
                    self.inter.dm_totals[i] = t;
                }
                if !still {
                    self.wi_sound(sfx::BAREXP);
                    self.inter.sp_state += 1;
                }
            }
            4 => {
                if self.inter.accelerate {
                    self.wi_sound(sfx::SLOP);
                    self.wi_next_phase();
                }
            }
            s if s & 1 != 0 => {
                self.inter.cnt_pause -= 1;
                if self.inter.cnt_pause == 0 {
                    self.inter.sp_state += 1;
                    self.inter.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    // ---------------- finale (chapter 10 §6) ----------------

    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (key, flat, bg) = if self.commercial {
            match self.gamemap {
                6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
                11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
                20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
                30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
                15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
                31 => ("finale MAP31", "RROCK19", "BGFLAT31"),
                _ => ("finale MAP06", "SLIME16", "BGFLAT06"),
            }
        } else {
            match self.gameepisode {
                1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4", "MFLR8_3", "BGFLATE4"),
                _ => ("finale E1", "FLOOR4_8", "BGFLATE1"),
            }
        };
        let flat = self.bg_names.iter().find(|(n, _)| n == bg).map(|(_, v)| v.clone()).unwrap_or(flat.to_string());
        self.finale = Finale {
            stage: 0,
            count: 0,
            text: self.texts.key(key).to_string(),
            flat,
            cast: crate::finale::Cast::default(),
        };
        self.wipe_requested = true;
    }

    fn f_ticker(&mut self) {
        if self.commercial && self.finale.count > 50 {
            let any = (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    self.start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.finale.count += 1;
        if self.finale.stage == 2 {
            self.cast_ticker();
            return;
        }
        if self.commercial {
            return;
        }
        if self.finale.stage == 0 && self.finale.count as usize > self.finale.text.len() * 3 + 250 {
            self.finale.count = 0;
            self.finale.stage = 1;
            self.wipe_requested = true;
        }
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advancedemo = true;
        }
    }
}
