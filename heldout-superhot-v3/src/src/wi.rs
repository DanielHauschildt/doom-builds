//! Intermission (spec/10 10.5).
use crate::game::Game;
use crate::tables::*;
use crate::types::*;

#[derive(Clone, Copy, Default)]
pub struct WbPlayer {
    pub ingame: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

/// wbstartstruct_t; `next` keeps its old value when G_DoCompleted does not set it.
#[derive(Clone, Copy, Default)]
pub struct Wb {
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

#[derive(Clone, Copy, PartialEq, Default)]
enum WState {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Default)]
struct AnimState {
    nexttic: i32,
    ctr: i32,
}

#[derive(Default)]
pub struct Wi {
    state: WState,
    accelerate: bool,
    cnt: i32,
    bcnt: i32,
    sp_state: i32,
    pause: i32,
    kills: [i32; 4],
    items: [i32; 4],
    secret: [i32; 4],
    frags: [i32; 4],
    time: i32,
    par: i32,
    dofrags: bool,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    pointeron: bool,
    anims: [AnimState; 10],
}

/// (level-triggered: next map index or -1, period, frames, x, y)
type AnimDef = (i32, i32, i32, i32, i32);
const ANIMS: [&[AnimDef]; 3] = [
    &[
        (-1, 11, 3, 224, 104),
        (-1, 11, 3, 184, 160),
        (-1, 11, 3, 112, 136),
        (-1, 11, 3, 72, 112),
        (-1, 11, 3, 88, 96),
        (-1, 11, 3, 64, 48),
        (-1, 11, 3, 192, 40),
        (-1, 11, 3, 136, 16),
        (-1, 11, 3, 80, 16),
        (-1, 11, 3, 64, 24),
    ],
    &[
        (1, 11, 1, 128, 136),
        (2, 11, 1, 128, 136),
        (3, 11, 1, 128, 136),
        (4, 11, 1, 128, 136),
        (5, 11, 1, 128, 136),
        (6, 11, 1, 128, 136),
        (7, 11, 1, 128, 136),
        (8, 11, 3, 192, 144),
        (8, 11, 1, 128, 136),
    ],
    &[
        (-1, 11, 3, 104, 168),
        (-1, 11, 3, 40, 136),
        (-1, 11, 3, 160, 96),
        (-1, 11, 3, 104, 80),
        (-1, 11, 3, 120, 32),
        (-1, 8, 3, 40, 0),
    ],
];

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

impl Game {
    pub fn wi_start(&mut self) {
        self.wi = Wi { dofrags: self.wi.dofrags, ..Default::default() };
        let b = &mut self.wb;
        b.maxkills = b.maxkills.max(1);
        b.maxitems = b.maxitems.max(1);
        b.maxsecret = b.maxsecret.max(1);
        if self.mode != GameMode::Retail && b.epsd > 2 {
            b.epsd -= 3;
        }
        self.wi.sp_state = 1;
        self.wi.pause = 35;
        if self.deathmatch != 0 {
        } else if self.netgame {
            let mut sum = self.wi.dofrags as i32;
            for i in 0..4 {
                if self.playeringame[i] {
                    sum += self.wi_frag_sum(i);
                }
            }
            self.wi.dofrags = sum != 0;
        } else {
            self.wi.kills = [-1; 4];
            self.wi.items = [-1; 4];
            self.wi.secret = [-1; 4];
            self.wi.time = -1;
            self.wi.par = -1;
        }
        self.wi_init_anims();
    }

    fn wi_frag_sum(&self, p: usize) -> i32 {
        let f = &self.wb.plyr[p].frags;
        (0..4).filter(|&i| self.playeringame[i] && i != p).map(|i| f[i]).sum::<i32>() - f[p]
    }

    fn wi_anims(&self) -> &'static [AnimDef] {
        if self.mode == GameMode::Commercial || self.wb.epsd > 2 {
            &[]
        } else {
            ANIMS[self.wb.epsd.max(0) as usize]
        }
    }

    fn wi_init_anims(&mut self) {
        for (i, a) in self.wi_anims().iter().enumerate() {
            let r = if a.0 < 0 { self.m_random() % a.1 } else { 0 };
            self.wi.anims[i] = AnimState { ctr: -1, nexttic: self.wi.bcnt + 1 + r };
        }
    }

    fn wi_update_anims(&mut self) {
        let w = &mut self.wi;
        let defs = if self.mode == GameMode::Commercial || self.wb.epsd > 2 { &[][..] } else { ANIMS[self.wb.epsd as usize] };
        for (i, d) in defs.iter().enumerate() {
            let a = &mut w.anims[i];
            if w.bcnt != a.nexttic {
                continue;
            }
            if d.0 < 0 {
                a.ctr = (a.ctr + 1) % d.2;
                a.nexttic = w.bcnt + d.1;
            } else if !(w.state == WState::StatCount && i == 7) && self.wb.next == d.0 {
                a.ctr = (a.ctr + 1).min(d.2 - 1);
                a.nexttic = w.bcnt + d.1;
            }
        }
    }

    fn wi_targets(&self, i: usize) -> (i32, i32, i32) {
        let (b, p) = (&self.wb, &self.wb.plyr[i]);
        (p.skills * 100 / b.maxkills, p.sitems * 100 / b.maxitems, p.ssecret * 100 / b.maxsecret)
    }

    fn wi_next(&mut self) {
        if self.mode == GameMode::Commercial {
            self.wi_no_state();
        } else {
            self.wi.state = WState::ShowNextLoc;
            self.wi.accelerate = false;
            self.wi.cnt = 140;
            self.wi_init_anims();
        }
    }
    fn wi_no_state(&mut self) {
        self.wi.state = WState::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }

    fn wi_tick_sound(&mut self) {
        if self.wi.bcnt & 3 == 0 {
            self.s_start(Origin::None, sfx_pistol);
        }
    }
    fn wi_pause(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 {
            self.wi.sp_state += 1;
            self.wi.pause = 35;
        }
    }

    fn wi_stats(&mut self) {
        let me = self.wb.pnum;
        let (k, i, s) = self.wi_targets(me);
        let t = self.wb.plyr[me].stime / 35;
        let p = self.wb.partime / 35;
        if self.wi.accelerate && self.wi.sp_state != 10 {
            let w = &mut self.wi;
            w.accelerate = false;
            w.kills[0] = k;
            w.items[0] = i;
            w.secret[0] = s;
            w.time = t;
            w.par = p;
            w.sp_state = 10;
            self.s_start(Origin::None, sfx_barexp);
        }
        match self.wi.sp_state {
            n @ (2 | 4 | 6) => {
                self.wi_tick_sound();
                let w = &mut self.wi;
                let (c, target) = match n {
                    2 => (&mut w.kills[0], k),
                    4 => (&mut w.items[0], i),
                    _ => (&mut w.secret[0], s),
                };
                *c += 2;
                if *c >= target {
                    *c = target;
                    w.sp_state += 1;
                    self.s_start(Origin::None, sfx_barexp);
                }
            }
            8 => {
                self.wi_tick_sound();
                let w = &mut self.wi;
                w.time = (w.time + 3).min(t);
                w.par += 3;
                if w.par >= p {
                    w.par = p;
                    if w.time >= t {
                        w.sp_state += 1;
                        self.s_start(Origin::None, sfx_barexp);
                    }
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.s_start(Origin::None, sfx_sgcock);
                    self.wi_next();
                }
            }
            n if n & 1 != 0 => self.wi_pause(),
            _ => {}
        }
    }

    fn wi_netgame_stats(&mut self) {
        if self.wi.accelerate && self.wi.sp_state != 10 {
            self.wi.accelerate = false;
            for p in 0..4 {
                if self.playeringame[p] {
                    let (k, i, s) = self.wi_targets(p);
                    self.wi.kills[p] = k;
                    self.wi.items[p] = i;
                    self.wi.secret[p] = s;
                    if self.wi.dofrags {
                        self.wi.frags[p] = self.wi_frag_sum(p);
                    }
                }
            }
            self.s_start(Origin::None, sfx_barexp);
            self.wi.sp_state = 10;
        }
        match self.wi.sp_state {
            n @ (2 | 4 | 6 | 8) => {
                self.wi_tick_sound();
                let mut ticking = false;
                for p in 0..4 {
                    if !self.playeringame[p] {
                        continue;
                    }
                    let (k, i, s) = self.wi_targets(p);
                    let f = self.wi_frag_sum(p);
                    let w = &mut self.wi;
                    let (c, target, step) = match n {
                        2 => (&mut w.kills[p], k, 2),
                        4 => (&mut w.items[p], i, 2),
                        6 => (&mut w.secret[p], s, 2),
                        _ => (&mut w.frags[p], f, 1),
                    };
                    *c += step;
                    if *c >= target {
                        *c = target;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.s_start(Origin::None, if n == 8 { sfx_pldeth } else { sfx_barexp });
                    self.wi.sp_state += if n == 6 && !self.wi.dofrags { 3 } else { 1 };
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.s_start(Origin::None, sfx_sgcock);
                    self.wi_next();
                }
            }
            n if n & 1 != 0 => self.wi_pause(),
            _ => {}
        }
    }

    fn wi_deathmatch_stats(&mut self) {
        if self.wi.accelerate && self.wi.sp_state != 4 {
            self.wi.accelerate = false;
            for i in 0..4 {
                if self.playeringame[i] {
                    for j in 0..4 {
                        if self.playeringame[j] {
                            self.wi.dm_frags[i][j] = self.wb.plyr[i].frags[j];
                        }
                    }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i);
                }
            }
            self.s_start(Origin::None, sfx_barexp);
            self.wi.sp_state = 4;
        }
        match self.wi.sp_state {
            2 => {
                self.wi_tick_sound();
                let mut ticking = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    for j in 0..4 {
                        let t = self.wb.plyr[i].frags[j];
                        let d = &mut self.wi.dm_frags[i][j];
                        if self.playeringame[j] && *d != t {
                            *d = (*d + if t < 0 { -1 } else { 1 }).clamp(-99, 99);
                            ticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !ticking {
                    self.s_start(Origin::None, sfx_barexp);
                    self.wi.sp_state += 1;
                }
            }
            4 => {
                if self.wi.accelerate {
                    self.s_start(Origin::None, sfx_slop);
                    self.wi_next();
                }
            }
            n if n & 1 != 0 => self.wi_pause(),
            _ => {}
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            self.s_change_music(if self.mode == GameMode::Commercial { mus_dm2int } else { mus_inter });
        }
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                let (a, u) = (p.cmd.buttons & BT_ATTACK != 0, p.cmd.buttons & BT_USE != 0);
                if (a && !p.attackdown) || (u && !p.usedown) {
                    self.wi.accelerate = true;
                }
                p.attackdown = a;
                p.usedown = u;
            }
        }
        self.wi_update_anims();
        match self.wi.state {
            WState::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_deathmatch_stats()
                } else if self.netgame {
                    self.wi_netgame_stats()
                } else {
                    self.wi_stats()
                }
            }
            WState::ShowNextLoc => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_no_state();
                } else {
                    self.wi.pointeron = self.wi.cnt & 31 < 20;
                }
            }
            WState::NoState => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.g_world_done();
                }
            }
        }
    }

    // ---- drawing -------------------------------------------------------------

    fn wi_num(&mut self, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = self.pinfo("WINUM0").w;
        if n == 1994 {
            return 0;
        }
        let neg = n < 0;
        let mut n = n.abs();
        let digits = if digits < 0 { n.to_string().len() as i32 } else { digits };
        let mut x = x;
        for _ in 0..digits {
            x -= fw;
            self.patch(x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg {
            x -= 8;
            self.patch(x, y, "WIMINUS");
        }
        x
    }
    fn wi_percent(&mut self, x: i32, y: i32, p: i32) {
        if p >= 0 {
            self.patch(x, y, "WIPCNT");
            self.wi_num(x, y, p, -1);
        }
    }
    fn wi_time(&mut self, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t > 61 * 59 {
            let w = self.pinfo("WISUCKS").w;
            self.patch(x - w, y, "WISUCKS");
            return;
        }
        let mut x = x;
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = self.wi_num(x, y, n, 2) - self.pinfo("WICOLON").w;
            div *= 60;
            if div == 60 || t / div != 0 {
                self.patch(x, y, "WICOLON");
            }
            if t / div == 0 {
                break;
            }
        }
    }
    fn wi_lname(&self, m: i32) -> String {
        if self.mode == GameMode::Commercial {
            format!("CWILV{m:02}")
        } else {
            format!("WILV{}{}", self.wb.epsd, m)
        }
    }
    fn wi_title(&mut self, first: &str, second: &str, lname: &str) {
        let center = |g: &Game, n: &str| (320 - g.pinfo(n).w) / 2;
        if self.wad.check(lname).is_none() {
            return;
        }
        let y = 2 + 5 * self.pinfo(lname).h / 4;
        let x = center(self, first);
        self.patch(x, 2, first);
        let x = center(self, second);
        self.patch(x, y, second);
    }
    fn wi_finished(&mut self) {
        let n = self.wi_lname(self.wb.last);
        self.wi_title(&n.clone(), "WIF", &n);
    }
    fn wi_entering(&mut self) {
        let n = self.wi_lname(self.wb.next);
        self.wi_title("WIENTER", &n.clone(), &n);
    }

    fn wi_on_node(&mut self, n: i32, names: &[&str]) {
        let (x, y) = LNODES[self.wb.epsd as usize][n as usize];
        for name in names {
            let i = self.pinfo(name);
            let (l, t) = (x - i.left, y - i.top);
            if l >= 0 && l + i.w < 320 && t >= 0 && t + i.h < 200 {
                self.patch(x, y, name);
                return;
            }
        }
    }

    pub fn wi_drawer(&mut self) {
        let com = self.mode == GameMode::Commercial;
        let bg = if com || self.wb.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", self.wb.epsd) };
        self.patch(0, 0, &bg);
        for (i, d) in self.wi_anims().iter().enumerate() {
            let c = self.wi.anims[i].ctr;
            if c >= 0 {
                let e = self.wb.epsd;
                let j = if e == 1 && i == 8 { 4 } else { i };
                self.patch(d.3, d.4, &format!("WIA{e}{j:02}{c:02}"));
            }
        }
        if self.wi.state != WState::StatCount {
            if self.wi.state == WState::NoState {
                self.wi.pointeron = true;
            }
            if !com {
                if self.wb.epsd > 2 {
                    self.wi_entering();
                    return;
                }
                let last = if self.wb.last == 8 { self.wb.next - 1 } else { self.wb.last };
                for i in 0..=last {
                    self.wi_on_node(i, &["WISPLAT"]);
                }
                if self.wb.didsecret {
                    self.wi_on_node(8, &["WISPLAT"]);
                }
                if self.wi.pointeron {
                    self.wi_on_node(self.wb.next, &["WIURH0", "WIURH1"]);
                }
            }
            if !com || self.wb.next != 30 {
                self.wi_entering();
            }
            return;
        }
        self.wi_finished();
        if self.deathmatch != 0 {
            self.wi_draw_deathmatch();
        } else if self.netgame {
            self.wi_draw_netgame();
        } else {
            let lh = 3 * self.pinfo("WINUM0").h / 2;
            for (i, (n, v)) in
                [("WIOSTK", self.wi.kills[0]), ("WIOSTI", self.wi.items[0]), ("WISCRT2", self.wi.secret[0])]
                    .into_iter()
                    .enumerate()
            {
                let y = 50 + lh * i as i32;
                self.patch(50, y, n);
                self.wi_percent(270, y, v);
            }
            self.patch(16, 168, "WITIME");
            self.wi_time(144, 168, self.wi.time);
            if self.wb.epsd < 3 {
                self.patch(176, 168, "WIPAR");
                self.wi_time(304, 168, self.wi.par);
            }
        }
    }

    fn wi_draw_netgame(&mut self) {
        let sx = 32 + self.pinfo("STFST01").w / 2 + if self.wi.dofrags { 0 } else { 32 };
        let heads: &[&str] =
            if self.wi.dofrags { &["WIOSTK", "WIOSTI", "WIOSTS", "WIFRGS"] } else { &["WIOSTK", "WIOSTI", "WIOSTS"] };
        for (i, n) in heads.iter().enumerate() {
            let w = self.pinfo(n).w;
            self.patch(sx + 64 * (i as i32 + 1) - w, 50, n);
        }
        let mut y = 50 + self.pinfo("WIOSTK").h;
        let pw = self.pinfo("WIPCNT").w;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let n = format!("STPB{i}");
            let x = sx - self.pinfo(&n).w;
            self.patch(x, y, &n);
            if i == self.wb.pnum {
                self.patch(x, y, "STFST01");
            }
            self.wi_percent(sx + 64 - pw, y + 10, self.wi.kills[i]);
            self.wi_percent(sx + 128 - pw, y + 10, self.wi.items[i]);
            self.wi_percent(sx + 192 - pw, y + 10, self.wi.secret[i]);
            if self.wi.dofrags {
                self.wi_num(sx + 256, y + 10, self.wi.frags[i], -1);
            }
            y += 33;
        }
    }

    fn wi_draw_deathmatch(&mut self) {
        let w = self.pinfo("WIMSTT").w;
        self.patch(269 - w / 2, 45, "WIMSTT");
        self.patch(10, 100, "WIKILRS");
        self.patch(5, 50, "WIVCTMS");
        let nw = self.pinfo("WINUM0").w;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
            let n = format!("STPB{i}");
            let w = self.pinfo(&n).w;
            self.patch(x - w / 2, 35, &n);
            self.patch(42 - w / 2, y, &n);
            if i == self.wb.pnum {
                self.patch(x - w / 2, 35, "STFDEAD0");
                self.patch(42 - w / 2, y, "STFST01");
            }
            for j in 0..4 {
                if self.playeringame[j] {
                    self.wi_num(82 + 40 * j as i32 + nw, y + 10, self.wi.dm_frags[i][j], 2);
                }
            }
            self.wi_num(269 + nw, y + 10, self.wi.dm_totals[i], 2);
        }
    }
}
