//! The intermission between levels (wi_stuff): statistics, the map of the episode, "entering".

use crate::game::*;
use crate::render::screen::{Gfx, Screen};
use crate::wad::Patch;
use std::rc::Rc;

const NUMMAPS: usize = 9;
const WI_TITLEY: i32 = 2;
const WI_SPACINGY: i32 = 33;
const SP_STATSX: i32 = 50;
const SP_STATSY: i32 = 50;
const SP_TIMEX: i32 = 16;
const SP_TIMEY: i32 = 200 - 32;
const NG_STATSY: i32 = 50;
const NG_SPACINGX: i32 = 64;
const DM_MATRIXX: i32 = 42;
const DM_MATRIXY: i32 = 68;
const DM_SPACINGX: i32 = 40;
const DM_TOTALSX: i32 = 269;
const DM_KILLERSX: i32 = 10;
const DM_KILLERSY: i32 = 100;
const DM_VICTIMSX: i32 = 5;
const DM_VICTIMSY: i32 = 50;
const SHOWNEXTLOCDELAY: i32 = 4;

const LNODES: [[(i32, i32); NUMMAPS]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimType {
    Always,
    Level,
}

#[derive(Clone, Copy)]
struct AnimDef {
    kind: AnimType,
    period: i32,
    nanims: usize,
    loc: (i32, i32),
    data1: i32,
}

const fn a(kind: AnimType, period: i32, nanims: usize, x: i32, y: i32, data1: i32) -> AnimDef {
    AnimDef { kind, period, nanims, loc: (x, y), data1 }
}
use AnimType::*;
const T3: i32 = TICRATE / 3;
const EPSD0: [AnimDef; 10] = [
    a(Always, T3, 3, 224, 104, 0),
    a(Always, T3, 3, 184, 160, 0),
    a(Always, T3, 3, 112, 136, 0),
    a(Always, T3, 3, 72, 112, 0),
    a(Always, T3, 3, 88, 96, 0),
    a(Always, T3, 3, 64, 48, 0),
    a(Always, T3, 3, 192, 40, 0),
    a(Always, T3, 3, 136, 16, 0),
    a(Always, T3, 3, 80, 16, 0),
    a(Always, T3, 3, 64, 24, 0),
];
const EPSD1: [AnimDef; 9] = [
    a(Level, T3, 1, 128, 136, 1),
    a(Level, T3, 1, 128, 136, 2),
    a(Level, T3, 1, 128, 136, 3),
    a(Level, T3, 1, 128, 136, 4),
    a(Level, T3, 1, 128, 136, 5),
    a(Level, T3, 1, 128, 136, 6),
    a(Level, T3, 1, 128, 136, 7),
    a(Level, T3, 3, 192, 144, 8),
    a(Level, T3, 1, 128, 136, 8),
];
const EPSD2: [AnimDef; 6] = [
    a(Always, T3, 3, 104, 168, 0),
    a(Always, T3, 3, 40, 136, 0),
    a(Always, T3, 3, 160, 96, 0),
    a(Always, T3, 3, 104, 80, 0),
    a(Always, T3, 3, 120, 32, 0),
    a(Always, TICRATE / 4, 3, 40, 0, 0),
];

fn anim_defs(epsd: i32) -> &'static [AnimDef] {
    match epsd {
        0 => &EPSD0,
        1 => &EPSD1,
        2 => &EPSD2,
        _ => &[],
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Default)]
struct AnimState {
    ctr: i32,
    nexttic: i32,
}

pub struct Intermission {
    wbs: WbStart,
    state: State,
    acceleratestage: bool,
    me: usize,
    cnt: i32,
    bcnt: i32,
    cnt_kills: [i32; MAXPLAYERS],
    cnt_items: [i32; MAXPLAYERS],
    cnt_secret: [i32; MAXPLAYERS],
    cnt_frags: [i32; MAXPLAYERS],
    cnt_time: i32,
    cnt_par: i32,
    cnt_pause: i32,
    sp_state: i32,
    ng_state: i32,
    dm_state: i32,
    dm_frags: [[i32; MAXPLAYERS]; MAXPLAYERS],
    dm_totals: [i32; MAXPLAYERS],
    dofrags: bool,
    snl_pointeron: bool,
    anims: Vec<AnimState>,
    /// the animations are started at the first tic (they draw M_Random numbers)
    need_anim_init: bool,
    finished: bool,
}

impl Default for Intermission {
    fn default() -> Self {
        Self::new()
    }
}

impl Intermission {
    pub fn new() -> Intermission {
        Intermission {
            wbs: WbStart::default(),
            state: State::NoState,
            acceleratestage: false,
            me: 0,
            cnt: 0,
            bcnt: 0,
            cnt_kills: [0; MAXPLAYERS],
            cnt_items: [0; MAXPLAYERS],
            cnt_secret: [0; MAXPLAYERS],
            cnt_frags: [0; MAXPLAYERS],
            cnt_time: 0,
            cnt_par: 0,
            cnt_pause: 0,
            sp_state: 0,
            ng_state: 0,
            dm_state: 0,
            dm_frags: [[0; MAXPLAYERS]; MAXPLAYERS],
            dm_totals: [0; MAXPLAYERS],
            dofrags: false,
            snl_pointeron: false,
            anims: Vec::new(),
            need_anim_init: false,
            finished: false,
        }
    }

    /// WI_Start
    pub fn start(&mut self, game: &Game) {
        let mut wbs = game.wminfo.clone();
        self.acceleratestage = false;
        self.cnt = 0;
        self.bcnt = 0;
        self.me = wbs.pnum;
        if wbs.maxkills == 0 {
            wbs.maxkills = 1;
        }
        if wbs.maxitems == 0 {
            wbs.maxitems = 1;
        }
        if wbs.maxsecret == 0 {
            wbs.maxsecret = 1;
        }
        if game.gamemode != GameMode::Retail && wbs.epsd > 2 {
            wbs.epsd -= 3;
        }
        self.wbs = wbs;
        self.finished = false;
        self.snl_pointeron = false;
        if game.deathmatch != 0 {
            self.init_deathmatch_stats(game);
        } else if game.netgame {
            self.init_netgame_stats(game);
        } else {
            self.init_stats();
        }
    }

    fn commercial(game: &Game) -> bool {
        game.gamemode == GameMode::Commercial
    }

    fn init_animated_back(&mut self) {
        self.need_anim_init = true;
    }

    fn do_init_animated_back(&mut self, game: &mut Game) {
        self.need_anim_init = false;
        self.anims.clear();
        if Self::commercial(game) || self.wbs.epsd > 2 {
            return;
        }
        for d in anim_defs(self.wbs.epsd) {
            let mut s = AnimState { ctr: -1, nexttic: 0 };
            s.nexttic = match d.kind {
                Always => self.bcnt + 1 + (game.rng.m_random() % d.period),
                Level => self.bcnt + 1,
            };
            self.anims.push(s);
        }
    }

    fn update_animated_back(&mut self, game: &Game) {
        if Self::commercial(game) || self.wbs.epsd > 2 {
            return;
        }
        let defs = anim_defs(self.wbs.epsd);
        for (i, d) in defs.iter().enumerate() {
            let Some(s) = self.anims.get_mut(i) else { continue };
            if self.bcnt == s.nexttic {
                match d.kind {
                    Always => {
                        s.ctr += 1;
                        if s.ctr >= d.nanims as i32 {
                            s.ctr = 0;
                        }
                        s.nexttic = self.bcnt + d.period;
                    }
                    Level => {
                        if !(self.state == State::StatCount && i == 7) && self.wbs.next == d.data1 {
                            s.ctr += 1;
                            if s.ctr == d.nanims as i32 {
                                s.ctr -= 1;
                            }
                            s.nexttic = self.bcnt + d.period;
                        }
                    }
                }
            }
        }
    }

    fn init_stats(&mut self) {
        self.state = State::StatCount;
        self.acceleratestage = false;
        self.sp_state = 1;
        self.cnt_kills[0] = -1;
        self.cnt_items[0] = -1;
        self.cnt_secret[0] = -1;
        self.cnt_time = -1;
        self.cnt_par = -1;
        self.cnt_pause = TICRATE;
        self.init_animated_back();
    }

    fn init_netgame_stats(&mut self, game: &Game) {
        self.state = State::StatCount;
        self.acceleratestage = false;
        self.ng_state = 1;
        self.cnt_pause = TICRATE;
        let mut dofrags = 0;
        for i in 0..MAXPLAYERS {
            if !game.playeringame[i] {
                continue;
            }
            self.cnt_kills[i] = 0;
            self.cnt_items[i] = 0;
            self.cnt_secret[i] = 0;
            self.cnt_frags[i] = 0;
            dofrags += self.frag_sum(game, i);
        }
        self.dofrags = dofrags != 0;
        self.init_animated_back();
    }

    fn init_deathmatch_stats(&mut self, _game: &Game) {
        self.state = State::StatCount;
        self.acceleratestage = false;
        self.dm_state = 1;
        self.cnt_pause = TICRATE;
        self.dm_frags = [[0; MAXPLAYERS]; MAXPLAYERS];
        self.dm_totals = [0; MAXPLAYERS];
        self.init_animated_back();
    }

    fn init_show_next_loc(&mut self) {
        self.state = State::ShowNextLoc;
        self.acceleratestage = false;
        self.cnt = SHOWNEXTLOCDELAY * TICRATE;
        self.init_animated_back();
    }

    fn init_no_state(&mut self) {
        self.state = State::NoState;
        self.acceleratestage = false;
        self.cnt = 10;
    }

    fn frag_sum(&self, game: &Game, p: usize) -> i32 {
        let mut frags = 0;
        for i in 0..MAXPLAYERS {
            if game.playeringame[i] && i != p {
                frags += self.wbs.plyr[p].frags[i];
            }
        }
        frags - self.wbs.plyr[p].frags[p]
    }

    fn snd(game: &mut Game, sfx: usize) {
        game.start_sound(SoundOrigin::None, sfx);
    }

    fn check_for_accelerate(&mut self, game: &mut Game) {
        for i in 0..MAXPLAYERS {
            if !game.playeringame[i] {
                continue;
            }
            let p = &mut game.players[i];
            if p.cmd.buttons & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.acceleratestage = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if p.cmd.buttons & BT_USE != 0 {
                if !p.usedown {
                    self.acceleratestage = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
    }

    /// WI_Ticker
    pub fn ticker(&mut self, game: &mut Game) {
        if self.finished {
            return;
        }
        self.bcnt += 1;
        self.check_for_accelerate(game);
        if self.need_anim_init {
            self.do_init_animated_back(game);
        }
        match self.state {
            State::StatCount => {
                if game.deathmatch != 0 {
                    self.update_deathmatch_stats(game);
                } else if game.netgame {
                    self.update_netgame_stats(game);
                } else {
                    self.update_stats(game);
                }
            }
            State::ShowNextLoc => {
                self.update_animated_back(game);
                self.cnt -= 1;
                if self.cnt == 0 || self.acceleratestage {
                    self.init_no_state();
                } else {
                    self.snl_pointeron = (self.cnt & 31) < 20;
                }
            }
            State::NoState => {
                self.update_animated_back(game);
                self.cnt -= 1;
                if self.cnt == 0 {
                    self.finished = true;
                    game.world_done();
                }
            }
        }
        if self.need_anim_init {
            self.do_init_animated_back(game);
        }
    }

    fn after_stats(&mut self, game: &Game) {
        if Self::commercial(game) {
            self.init_no_state();
        } else {
            self.init_show_next_loc();
        }
    }

    fn update_stats(&mut self, game: &mut Game) {
        self.update_animated_back(game);
        let me = self.me;
        let p = self.wbs.plyr[me].clone();
        let w = &self.wbs;
        let kills = p.skills * 100 / w.maxkills;
        let items = p.sitems * 100 / w.maxitems;
        let secret = p.ssecret * 100 / w.maxsecret;
        let stime = p.stime / TICRATE;
        let par = w.partime / TICRATE;
        if self.acceleratestage && self.sp_state != 10 {
            self.acceleratestage = false;
            self.cnt_kills[0] = kills;
            self.cnt_items[0] = items;
            self.cnt_secret[0] = secret;
            self.cnt_time = stime;
            self.cnt_par = par;
            Self::snd(game, SFX_BAREXP);
            self.sp_state = 10;
        }
        let bcnt = self.bcnt;
        match self.sp_state {
            2 | 4 | 6 => {
                let (c, target) = match self.sp_state {
                    2 => (&mut self.cnt_kills[0], kills),
                    4 => (&mut self.cnt_items[0], items),
                    _ => (&mut self.cnt_secret[0], secret),
                };
                *c += 2;
                if bcnt & 3 == 0 {
                    Self::snd(game, SFX_PISTOL);
                }
                if *c >= target {
                    *c = target;
                    Self::snd(game, SFX_BAREXP);
                    self.sp_state += 1;
                }
            }
            8 => {
                if bcnt & 3 == 0 {
                    Self::snd(game, SFX_PISTOL);
                }
                self.cnt_time += 3;
                if self.cnt_time >= stime {
                    self.cnt_time = stime;
                }
                self.cnt_par += 3;
                if self.cnt_par >= par {
                    self.cnt_par = par;
                    if self.cnt_time >= stime {
                        Self::snd(game, SFX_BAREXP);
                        self.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.acceleratestage {
                    Self::snd(game, SFX_SGCOCK);
                    self.after_stats(game);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.sp_state += 1;
                    self.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn update_netgame_stats(&mut self, game: &mut Game) {
        self.update_animated_back(game);
        let ing = game.playeringame;
        if self.acceleratestage && self.ng_state != 10 {
            self.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if !ing[i] {
                    continue;
                }
                let p = &self.wbs.plyr[i];
                self.cnt_kills[i] = p.skills * 100 / self.wbs.maxkills;
                self.cnt_items[i] = p.sitems * 100 / self.wbs.maxitems;
                self.cnt_secret[i] = p.ssecret * 100 / self.wbs.maxsecret;
                if self.dofrags {
                    self.cnt_frags[i] = self.frag_sum(game, i);
                }
            }
            Self::snd(game, SFX_BAREXP);
            self.ng_state = 10;
        }
        match self.ng_state {
            2 | 4 | 6 => {
                if self.bcnt & 3 == 0 {
                    Self::snd(game, SFX_PISTOL);
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !ing[i] {
                        continue;
                    }
                    let p = &self.wbs.plyr[i];
                    let (c, target) = match self.ng_state {
                        2 => (&mut self.cnt_kills[i], p.skills * 100 / self.wbs.maxkills),
                        4 => (&mut self.cnt_items[i], p.sitems * 100 / self.wbs.maxitems),
                        _ => (&mut self.cnt_secret[i], p.ssecret * 100 / self.wbs.maxsecret),
                    };
                    *c += 2;
                    if *c >= target {
                        *c = target;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    Self::snd(game, SFX_BAREXP);
                    if self.ng_state == 6 {
                        self.ng_state += 1 + 2 * (!self.dofrags) as i32;
                    } else {
                        self.ng_state += 1;
                    }
                }
            }
            8 => {
                if self.bcnt & 3 == 0 {
                    Self::snd(game, SFX_PISTOL);
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !ing[i] {
                        continue;
                    }
                    self.cnt_frags[i] += 1;
                    let fsum = self.frag_sum(game, i);
                    if self.cnt_frags[i] >= fsum {
                        self.cnt_frags[i] = fsum;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    Self::snd(game, SFX_PLDETH);
                    self.ng_state += 1;
                }
            }
            10 => {
                if self.acceleratestage {
                    Self::snd(game, SFX_SGCOCK);
                    self.after_stats(game);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.ng_state += 1;
                    self.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn update_deathmatch_stats(&mut self, game: &mut Game) {
        self.update_animated_back(game);
        let ing = game.playeringame;
        if self.acceleratestage && self.dm_state != 4 {
            self.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if ing[i] {
                    for j in 0..MAXPLAYERS {
                        if ing[j] {
                            self.dm_frags[i][j] = self.wbs.plyr[i].frags[j];
                        }
                    }
                    self.dm_totals[i] = self.frag_sum(game, i);
                }
            }
            Self::snd(game, SFX_BAREXP);
            self.dm_state = 4;
        }
        match self.dm_state {
            2 => {
                if self.bcnt & 3 == 0 {
                    Self::snd(game, SFX_PISTOL);
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !ing[i] {
                        continue;
                    }
                    for j in 0..MAXPLAYERS {
                        if ing[j] && self.dm_frags[i][j] != self.wbs.plyr[i].frags[j] {
                            if self.wbs.plyr[i].frags[j] < 0 {
                                self.dm_frags[i][j] -= 1;
                            } else {
                                self.dm_frags[i][j] += 1;
                            }
                            self.dm_frags[i][j] = self.dm_frags[i][j].clamp(-99, 99);
                            still = true;
                        }
                    }
                    self.dm_totals[i] = self.frag_sum(game, i).clamp(-99, 99);
                }
                if !still {
                    Self::snd(game, SFX_BAREXP);
                    self.dm_state += 1;
                }
            }
            4 => {
                if self.acceleratestage {
                    Self::snd(game, SFX_SLOP);
                    self.after_stats(game);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.dm_state += 1;
                    self.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    // ---- drawing ----

    fn p(gfx: &Gfx, name: &str) -> Rc<Patch> {
        gfx.patch(name).unwrap_or_else(|| Rc::new(Patch::default()))
    }

    fn lname(&self, game: &Game, map: i32) -> String {
        if Self::commercial(game) {
            format!("CWILV{:02}", map)
        } else {
            format!("WILV{}{}", self.wbs.epsd, map)
        }
    }

    fn slam_background(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let name = if Self::commercial(game) || (game.gamemode == GameMode::Retail && self.wbs.epsd == 3) {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", self.wbs.epsd)
        };
        scr.fill_rect_lo(0, 0, 320, 200, 0);
        scr.draw_patch_lo(0, 0, &Self::p(gfx, &name));
        // the animations
        if Self::commercial(game) || self.wbs.epsd > 2 {
            return;
        }
        let defs = anim_defs(self.wbs.epsd);
        for (j, d) in defs.iter().enumerate() {
            let Some(s) = self.anims.get(j) else { continue };
            if s.ctr >= 0 {
                // the last animation of episode 2 shares the pictures of the fifth
                let (aj, fr) = if self.wbs.epsd == 1 && j == 8 { (4, s.ctr) } else { (j, s.ctr) };
                let name = format!("WIA{}{:02}{:02}", self.wbs.epsd, aj, fr);
                scr.draw_patch_lo(d.loc.0, d.loc.1, &Self::p(gfx, &name));
            }
        }
    }

    /// WI_drawNum: right-aligned at x; returns the new left x.
    fn draw_num(gfx: &Gfx, scr: &mut Screen, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let fontwidth = Self::p(gfx, "WINUM0").width;
        if digits < 0 {
            if n == 0 {
                digits = 1;
            } else {
                digits = 0;
                let mut temp = n.abs();
                while temp != 0 {
                    temp /= 10;
                    digits += 1;
                }
            }
        }
        let neg = n < 0;
        if neg {
            n = -n;
        }
        if n == 1994 {
            return 0;
        }
        while digits > 0 {
            digits -= 1;
            x -= fontwidth;
            scr.draw_patch_lo(x, y, &Self::p(gfx, &format!("WINUM{}", n % 10)));
            n /= 10;
        }
        if neg {
            x -= 8;
            scr.draw_patch_lo(x, y, &Self::p(gfx, "WIMINUS"));
        }
        x
    }

    fn draw_percent(gfx: &Gfx, scr: &mut Screen, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        scr.draw_patch_lo(x, y, &Self::p(gfx, "WIPCNT"));
        Self::draw_num(gfx, scr, x, y, p, -1);
    }

    fn draw_time(gfx: &Gfx, scr: &mut Screen, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let colon = Self::p(gfx, "WICOLON");
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = Self::draw_num(gfx, scr, x, y, n, 2) - colon.width;
                div *= 60;
                if div == 60 || t / div != 0 {
                    scr.draw_patch_lo(x, y, &colon);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let sucks = Self::p(gfx, "WISUCKS");
            scr.draw_patch_lo(x - sucks.width, y, &sucks);
        }
    }

    fn draw_lf(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let mut y = WI_TITLEY;
        let ln = Self::p(gfx, &self.lname(game, self.wbs.last));
        scr.draw_patch_lo((320 - ln.width) / 2, y, &ln);
        y += (5 * ln.height) / 4;
        let f = Self::p(gfx, "WIF");
        scr.draw_patch_lo((320 - f.width) / 2, y, &f);
    }

    fn draw_el(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let mut y = WI_TITLEY;
        let e = Self::p(gfx, "WIENTER");
        scr.draw_patch_lo((320 - e.width) / 2, y, &e);
        let ln = Self::p(gfx, &self.lname(game, self.wbs.next));
        y += (5 * ln.height) / 4;
        scr.draw_patch_lo((320 - ln.width) / 2, y, &ln);
    }

    fn draw_on_lnode(&self, gfx: &Gfx, scr: &mut Screen, n: usize, c: &[&str]) {
        let e = self.wbs.epsd.clamp(0, 2) as usize;
        let (x, y) = LNODES[e][n.min(NUMMAPS - 1)];
        for name in c {
            let p = Self::p(gfx, name);
            let left = x - p.leftoffset;
            let top = y - p.topoffset;
            let right = left + p.width;
            let bottom = top + p.height;
            if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
                scr.draw_patch_lo(x, y, &p);
                return;
            }
        }
    }

    fn draw_show_next_loc(&self, game: &Game, gfx: &Gfx, scr: &mut Screen, pointeron: bool) {
        self.slam_background(game, gfx, scr);
        if !Self::commercial(game) {
            if self.wbs.epsd > 2 {
                self.draw_el(game, gfx, scr);
                return;
            }
            let last = if self.wbs.last == 8 { self.wbs.next - 1 } else { self.wbs.last };
            for i in 0..=last.max(-1) {
                if i >= 0 {
                    self.draw_on_lnode(gfx, scr, i as usize, &["WISPLAT"]);
                }
            }
            if self.wbs.didsecret {
                self.draw_on_lnode(gfx, scr, 8, &["WISPLAT"]);
            }
            if pointeron {
                self.draw_on_lnode(gfx, scr, self.wbs.next.max(0) as usize, &["WIURH0", "WIURH1"]);
            }
        }
        if !Self::commercial(game) || self.wbs.next != 30 {
            self.draw_el(game, gfx, scr);
        }
    }

    fn draw_stats(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let lh = (3 * Self::p(gfx, "WINUM0").height) / 2;
        self.slam_background(game, gfx, scr);
        self.draw_lf(game, gfx, scr);
        scr.draw_patch_lo(SP_STATSX, SP_STATSY, &Self::p(gfx, "WIOSTK"));
        Self::draw_percent(gfx, scr, 320 - SP_STATSX, SP_STATSY, self.cnt_kills[0]);
        scr.draw_patch_lo(SP_STATSX, SP_STATSY + lh, &Self::p(gfx, "WIOSTI"));
        Self::draw_percent(gfx, scr, 320 - SP_STATSX, SP_STATSY + lh, self.cnt_items[0]);
        scr.draw_patch_lo(SP_STATSX, SP_STATSY + 2 * lh, &Self::p(gfx, "WISCRT2"));
        Self::draw_percent(gfx, scr, 320 - SP_STATSX, SP_STATSY + 2 * lh, self.cnt_secret[0]);
        scr.draw_patch_lo(SP_TIMEX, SP_TIMEY, &Self::p(gfx, "WITIME"));
        Self::draw_time(gfx, scr, 320 / 2 - SP_TIMEX, SP_TIMEY, self.cnt_time);
        if self.wbs.epsd < 3 {
            scr.draw_patch_lo(320 / 2 + SP_TIMEX, SP_TIMEY, &Self::p(gfx, "WIPAR"));
            Self::draw_time(gfx, scr, 320 - SP_TIMEX, SP_TIMEY, self.cnt_par);
        }
    }

    fn draw_netgame_stats(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let pwidth = Self::p(gfx, "WIPCNT").width;
        let star = Self::p(gfx, "STFST01");
        let ng_statsx = 32 + star.width / 2 + 32 * (!self.dofrags) as i32;
        self.slam_background(game, gfx, scr);
        self.draw_lf(game, gfx, scr);
        let kills = Self::p(gfx, "WIOSTK");
        let items = Self::p(gfx, "WIOSTI");
        let secret = Self::p(gfx, "WIOSTS");
        let frags = Self::p(gfx, "WIFRGS");
        scr.draw_patch_lo(ng_statsx + NG_SPACINGX - kills.width, NG_STATSY, &kills);
        scr.draw_patch_lo(ng_statsx + 2 * NG_SPACINGX - items.width, NG_STATSY, &items);
        scr.draw_patch_lo(ng_statsx + 3 * NG_SPACINGX - secret.width, NG_STATSY, &secret);
        if self.dofrags {
            scr.draw_patch_lo(ng_statsx + 4 * NG_SPACINGX - frags.width, NG_STATSY, &frags);
        }
        let mut y = NG_STATSY + kills.height;
        for i in 0..MAXPLAYERS {
            if !game.playeringame[i] {
                continue;
            }
            let pb = Self::p(gfx, &format!("STPB{}", i));
            let mut x = ng_statsx;
            scr.draw_patch_lo(x - pb.width, y, &pb);
            if i == self.me {
                scr.draw_patch_lo(x - pb.width, y, &star);
            }
            x += NG_SPACINGX;
            Self::draw_percent(gfx, scr, x - pwidth, y + 10, self.cnt_kills[i]);
            x += NG_SPACINGX;
            Self::draw_percent(gfx, scr, x - pwidth, y + 10, self.cnt_items[i]);
            x += NG_SPACINGX;
            Self::draw_percent(gfx, scr, x - pwidth, y + 10, self.cnt_secret[i]);
            x += NG_SPACINGX;
            if self.dofrags {
                Self::draw_num(gfx, scr, x, y + 10, self.cnt_frags[i], -1);
            }
            y += WI_SPACINGY;
        }
    }

    fn draw_deathmatch_stats(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        self.slam_background(game, gfx, scr);
        self.draw_lf(game, gfx, scr);
        let total = Self::p(gfx, "WIMSTT");
        scr.draw_patch_lo(DM_TOTALSX - total.width / 2, DM_MATRIXY - WI_SPACINGY + 10, &total);
        scr.draw_patch_lo(DM_KILLERSX, DM_KILLERSY, &Self::p(gfx, "WIKILRS"));
        scr.draw_patch_lo(DM_VICTIMSX, DM_VICTIMSY, &Self::p(gfx, "WIVCTMS"));
        let star = Self::p(gfx, "STFST01");
        let bstar = Self::p(gfx, "STFDEAD0");
        let mut x = DM_MATRIXX + DM_SPACINGX;
        let mut y = DM_MATRIXY;
        for i in 0..MAXPLAYERS {
            if game.playeringame[i] {
                let pb = Self::p(gfx, &format!("STPB{}", i));
                scr.draw_patch_lo(x - pb.width / 2, DM_MATRIXY - WI_SPACINGY, &pb);
                scr.draw_patch_lo(DM_MATRIXX - pb.width / 2, y, &pb);
                if i == self.me {
                    scr.draw_patch_lo(x - pb.width / 2, DM_MATRIXY - WI_SPACINGY, &bstar);
                    scr.draw_patch_lo(DM_MATRIXX - pb.width / 2, y, &star);
                }
            }
            x += DM_SPACINGX;
            y += WI_SPACINGY;
        }
        let mut y = DM_MATRIXY + 10;
        let w = Self::p(gfx, "WINUM0").width;
        for i in 0..MAXPLAYERS {
            let mut x = DM_MATRIXX + DM_SPACINGX;
            if game.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if game.playeringame[j] {
                        Self::draw_num(gfx, scr, x + w, y, self.dm_frags[i][j], 2);
                    }
                    x += DM_SPACINGX;
                }
                Self::draw_num(gfx, scr, DM_TOTALSX + w, y, self.dm_totals[i], 2);
            }
            y += WI_SPACINGY;
        }
    }

    /// WI_Drawer
    pub fn drawer(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        match self.state {
            State::StatCount => {
                if game.deathmatch != 0 {
                    self.draw_deathmatch_stats(game, gfx, scr);
                } else if game.netgame {
                    self.draw_netgame_stats(game, gfx, scr);
                } else {
                    self.draw_stats(game, gfx, scr);
                }
            }
            State::ShowNextLoc => self.draw_show_next_loc(game, gfx, scr, self.snl_pointeron),
            State::NoState => self.draw_show_next_loc(game, gfx, scr, true),
        }
    }
}
