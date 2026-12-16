//! Intermission (spec/10 §10.5).
use crate::game::*;
use crate::sound::Origin;
use crate::tables::*;
use crate::wad::i16at;

#[derive(Clone, Copy, PartialEq, Default)]
enum State {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}
#[derive(Clone, Copy)]
struct Anim {
    level: i32, // -1 = always, else shown only when next == level
    period: i32,
    frames: i32,
    x: i32,
    y: i32,
    nexttic: i32,
    ctr: i32,
}
#[derive(Default)]
pub struct Intermission {
    wbs: WbStart,
    state: State,
    accelerate: bool,
    cnt: i32,
    bcnt: i32,
    /// sp_state / ng_state / dm_state
    stage: i32,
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
    anims: Vec<Anim>,
}
const NODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];
/// Counts `c` up by `step`; true when the target is reached.
fn count(c: &mut i32, step: i32, target: i32) -> bool {
    *c += step;
    if *c >= target {
        *c = target;
        return true;
    }
    false
}
impl Game {
    fn wi_frag_sum(&self, p: usize) -> i32 {
        let f = &self.wi.wbs.plyr[p].frags;
        (0..4).filter(|&i| i != p && self.playeringame[i]).map(|i| f[i]).sum::<i32>() - f[p]
    }
    /// kills, items, secrets in percent
    fn wi_targets(&self, p: usize) -> [i32; 3] {
        let (w, q) = (&self.wi.wbs, &self.wi.wbs.plyr[p]);
        [q.skills * 100 / w.maxkills, q.sitems * 100 / w.maxitems, q.ssecret * 100 / w.maxsecret]
    }
    fn wi_sound(&mut self, sfx: i32) {
        self.s_start_sound(Origin::None, sfx);
    }
    pub fn wi_start(&mut self) {
        let dofrags = self.wi.dofrags;
        self.wi = Intermission { wbs: self.wminfo.clone(), stage: 1, pause: 35, dofrags, ..Default::default() };
        let w = &mut self.wi.wbs;
        w.maxkills = w.maxkills.max(1);
        w.maxitems = w.maxitems.max(1);
        w.maxsecret = w.maxsecret.max(1);
        if self.gamemode != GameMode::Retail && w.epsd > 2 {
            w.epsd -= 3;
        }
        let a = |level, period, frames, x, y| Anim { level, period, frames, x, y, nexttic: 0, ctr: -1 };
        self.wi.anims = match w.epsd {
            _ if self.gamemode == GameMode::Commercial => vec![],
            0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
                .map(|(x, y)| a(-1, 11, 3, x, y))
                .to_vec(),
            1 => {
                let mut v: Vec<Anim> = (1..8).map(|l| a(l, 11, 1, 128, 136)).collect();
                v.push(a(8, 11, 3, 192, 144));
                v.push(a(8, 11, 1, 128, 136));
                v
            }
            2 => vec![
                a(-1, 11, 3, 104, 168),
                a(-1, 11, 3, 40, 136),
                a(-1, 11, 3, 160, 96),
                a(-1, 11, 3, 104, 80),
                a(-1, 11, 3, 120, 32),
                a(-1, 8, 3, 40, 0),
            ],
            _ => vec![],
        };
        if self.deathmatch == 0 {
            if self.netgame {
                let sum: i32 = (0..4).filter(|&i| self.playeringame[i]).map(|i| self.wi_frag_sum(i)).sum();
                self.wi.dofrags = self.wi.dofrags as i32 + sum != 0;
            } else {
                self.wi.kills = [-1; 4];
                self.wi.items = [-1; 4];
                self.wi.secret = [-1; 4];
                self.wi.time = -1;
                self.wi.par = -1;
            }
        }
        self.wi_init_anims();
    }
    fn wi_init_anims(&mut self) {
        for i in 0..self.wi.anims.len() {
            let a = self.wi.anims[i];
            let r = if a.level < 0 { self.m_random() % a.period } else { 0 };
            self.wi.anims[i].ctr = -1;
            self.wi.anims[i].nexttic = self.wi.bcnt + 1 + r;
        }
    }
    fn wi_update_anims(&mut self) {
        let w = &mut self.wi;
        for (i, a) in w.anims.iter_mut().enumerate() {
            if w.bcnt != a.nexttic {
                continue;
            }
            if a.level < 0 {
                a.ctr = (a.ctr + 1) % a.frames;
            } else if !(w.state == State::StatCount && i == 7) && w.wbs.next == a.level {
                a.ctr = (a.ctr + 1).min(a.frames - 1);
            } else {
                continue;
            }
            a.nexttic = w.bcnt + a.period;
        }
    }
    fn wi_no_state(&mut self) {
        self.wi.state = State::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }
    fn wi_stats_done(&mut self, sfx: i32) {
        if !self.wi.accelerate {
            return;
        }
        self.wi_sound(sfx);
        if self.commercial() {
            self.wi_no_state();
        } else {
            self.wi.state = State::ShowNextLoc;
            self.wi.accelerate = false;
            self.wi.cnt = 140;
            self.wi_init_anims();
        }
    }
    fn wi_pause(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 {
            self.wi.stage += 1;
            self.wi.pause = 35;
        }
    }
    fn wi_tick_sound(&mut self) {
        if self.wi.bcnt & 3 == 0 {
            self.wi_sound(SFX_PISTOL);
        }
    }
    fn wi_update_stats(&mut self) {
        let me = self.wi.wbs.pnum;
        let t = self.wi_targets(me);
        let time = self.wi.wbs.plyr[me].stime / 35;
        let par = self.wi.wbs.partime / 35;
        if self.wi.accelerate && self.wi.stage != 10 {
            self.wi.accelerate = false;
            (self.wi.kills[0], self.wi.items[0], self.wi.secret[0]) = (t[0], t[1], t[2]);
            self.wi.time = time;
            self.wi.par = par;
            self.wi_sound(SFX_BAREXP);
            self.wi.stage = 10;
        }
        match self.wi.stage {
            s @ (2 | 4 | 6) => {
                let k = s as usize / 2 - 1;
                let w = &mut self.wi;
                let c = [&mut w.kills, &mut w.items, &mut w.secret];
                let [a, b, d] = c;
                let done = count(&mut [a, b, d][k][0], 2, t[k]);
                self.wi_tick_sound();
                if done {
                    self.wi_sound(SFX_BAREXP);
                    self.wi.stage += 1;
                }
            }
            8 => {
                self.wi_tick_sound();
                let timed = count(&mut self.wi.time, 3, time);
                if count(&mut self.wi.par, 3, par) && timed {
                    self.wi_sound(SFX_BAREXP);
                    self.wi.stage += 1;
                }
            }
            10 => self.wi_stats_done(SFX_SGCOCK),
            _ => self.wi_pause(),
        }
    }
    fn wi_update_net(&mut self) {
        let ingame: Vec<usize> = (0..4).filter(|&i| self.playeringame[i]).collect();
        let dofrags = self.wi.dofrags;
        if self.wi.accelerate && self.wi.stage != 10 {
            self.wi.accelerate = false;
            for &i in &ingame {
                let t = self.wi_targets(i);
                (self.wi.kills[i], self.wi.items[i], self.wi.secret[i]) = (t[0], t[1], t[2]);
                if dofrags {
                    self.wi.frags[i] = self.wi_frag_sum(i);
                }
            }
            self.wi_sound(SFX_BAREXP);
            self.wi.stage = 10;
        }
        match self.wi.stage {
            s @ (2 | 4 | 6 | 8) => {
                self.wi_tick_sound();
                let k = s as usize / 2 - 1;
                let mut done = true;
                for &i in &ingame {
                    let target = if k < 3 { self.wi_targets(i)[k] } else { self.wi_frag_sum(i) };
                    let w = &mut self.wi;
                    let c = match k {
                        0 => &mut w.kills[i],
                        1 => &mut w.items[i],
                        2 => &mut w.secret[i],
                        _ => &mut w.frags[i],
                    };
                    done &= count(c, if k < 3 { 2 } else { 1 }, target);
                }
                if done {
                    self.wi_sound(if k < 3 { SFX_BAREXP } else { SFX_PLDETH });
                    self.wi.stage += if k == 2 && !dofrags { 3 } else { 1 };
                }
            }
            10 => self.wi_stats_done(SFX_SGCOCK),
            _ => self.wi_pause(),
        }
    }
    fn wi_update_deathmatch(&mut self) {
        let ingame: Vec<usize> = (0..4).filter(|&i| self.playeringame[i]).collect();
        if self.wi.accelerate && self.wi.stage != 4 {
            self.wi.accelerate = false;
            for &i in &ingame {
                for &j in &ingame {
                    self.wi.dm_frags[i][j] = self.wi.wbs.plyr[i].frags[j];
                }
                self.wi.dm_totals[i] = self.wi_frag_sum(i);
            }
            self.wi_sound(SFX_BAREXP);
            self.wi.stage = 4;
        }
        match self.wi.stage {
            2 => {
                self.wi_tick_sound();
                let mut ticking = false;
                for &i in &ingame {
                    for &j in &ingame {
                        let t = self.wi.wbs.plyr[i].frags[j];
                        let c = &mut self.wi.dm_frags[i][j];
                        if *c != t {
                            *c = (*c + if t < 0 { -1 } else { 1 }).clamp(-99, 99);
                            ticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !ticking {
                    self.wi_sound(SFX_BAREXP);
                    self.wi.stage += 1;
                }
            }
            4 => self.wi_stats_done(SFX_SLOP),
            _ => self.wi_pause(),
        }
    }
    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            self.s_change_music(if self.commercial() { MUS_DM2INT } else { MUS_INTER }, true);
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            let (a, u) = (p.cmd.buttons & BT_ATTACK != 0, p.cmd.buttons & BT_USE != 0);
            if (a && !p.attackdown) || (u && !p.usedown) {
                self.wi.accelerate = true;
            }
            p.attackdown = a;
            p.usedown = u;
        }
        match self.wi.state {
            State::StatCount if self.deathmatch != 0 => {
                self.wi_update_anims();
                self.wi_update_deathmatch()
            }
            State::StatCount => {
                self.wi_update_anims();
                if self.netgame {
                    self.wi_update_net()
                } else {
                    self.wi_update_stats()
                }
            }
            State::ShowNextLoc => {
                self.wi_update_anims();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_no_state();
                } else {
                    self.wi.pointeron = self.wi.cnt & 31 < 20;
                }
            }
            State::NoState => {
                self.wi_update_anims();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.g_world_done();
                }
            }
        }
    }

    // ------------------------------------------------------------ drawing
    fn wi_num(&mut self, mut x: i32, y: i32, mut n: i32, digits: i32) -> i32 {
        if n == 1994 {
            return 0;
        }
        let fw = self.patch_width("WINUM0");
        let neg = n < 0;
        n = n.abs();
        let digits = if digits < 0 { n.to_string().len() as i32 } else { digits };
        for _ in 0..digits {
            x -= fw;
            self.draw(x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg {
            x -= 8;
            self.draw(x, y, "WIMINUS");
        }
        x
    }
    fn wi_percent(&mut self, x: i32, y: i32, p: i32) {
        if p >= 0 {
            self.draw(x, y, "WIPCNT");
            self.wi_num(x, y, p, -1);
        }
    }
    fn wi_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t > 61 * 59 {
            self.draw(x - self.patch_width("WISUCKS"), y, "WISUCKS");
            return;
        }
        let mut div = 1;
        loop {
            x = self.wi_num(x, y, t / div % 60, 2) - self.patch_width("WICOLON");
            div *= 60;
            if div == 60 || t / div != 0 {
                self.draw(x, y, "WICOLON");
            }
            if t / div == 0 {
                break;
            }
        }
    }
    fn wi_level_name(&self, map: i32) -> String {
        if self.commercial() {
            format!("CWILV{map:02}")
        } else {
            format!("WILV{}{map}", self.wi.wbs.epsd)
        }
    }
    fn wi_centered(&mut self, y: i32, name: &str) {
        self.draw((320 - self.patch_width(name)) / 2, y, name);
    }
    fn wi_title(&mut self, entering: bool) {
        let lname = self.wi_level_name(if entering { self.wi.wbs.next } else { self.wi.wbs.last });
        if self.wad.check(&lname) < 0 {
            return;
        }
        let y2 = 2 + 5 * i16at(self.wad.lump(&lname), 2) as i32 / 4;
        if entering {
            self.wi_centered(2, "WIENTER");
            self.wi_centered(y2, &lname);
        } else {
            self.wi_centered(2, &lname);
            self.wi_centered(y2, "WIF");
        }
    }
    fn wi_background(&mut self) {
        let epsd = self.wi.wbs.epsd;
        if self.commercial() || (self.gamemode == GameMode::Retail && epsd == 3) {
            self.draw(0, 0, "INTERPIC");
            return;
        }
        self.draw(0, 0, &format!("WIMAP{epsd}"));
        for (i, a) in self.wi.anims.clone().into_iter().enumerate() {
            if a.ctr >= 0 {
                let j = if epsd == 1 && i == 8 { 4 } else { i };
                self.draw(a.x, a.y, &format!("WIA{epsd}{j:02}{:02}", a.ctr));
            }
        }
    }
    fn wi_on_node(&mut self, n: i32, names: &[&str]) {
        let (x, y) = NODES[self.wi.wbs.epsd as usize][n as usize];
        for name in names {
            let p = self.wad.lump(name);
            let (w, h) = (i16at(p, 0) as i32, i16at(p, 2) as i32);
            let (l, t) = (x - i16at(p, 4) as i32, y - i16at(p, 6) as i32);
            if l >= 0 && l + w < 320 && t >= 0 && t + h < 200 {
                self.draw(x, y, name);
                return;
            }
        }
    }
    pub fn wi_drawer(&mut self) {
        self.wi_background();
        if self.wi.state != State::StatCount {
            if self.wi.state == State::NoState {
                self.wi.pointeron = true;
            }
            let w = &self.wi.wbs;
            let (last, next, secret) = (if w.last == 8 { w.next - 1 } else { w.last }, w.next, w.didsecret);
            if !self.commercial() && w.epsd <= 2 {
                for i in 0..=last {
                    self.wi_on_node(i, &["WISPLAT"]);
                }
                if secret {
                    self.wi_on_node(8, &["WISPLAT"]);
                }
                if self.wi.pointeron {
                    self.wi_on_node(next, &["WIURH0", "WIURH1"]);
                }
            }
            if !self.commercial() || next != 30 {
                self.wi_title(true);
            }
            return;
        }
        self.wi_title(false);
        let me = self.wi.wbs.pnum;
        if self.deathmatch != 0 {
            let half = |g: &Game, n: &str| g.patch_width(n) / 2;
            self.draw(269 - half(self, "WIMSTT"), 45, "WIMSTT");
            self.draw(10, 100, "WIKILRS");
            self.draw(5, 50, "WIVCTMS");
            for i in (0..4usize).filter(|&i| self.playeringame[i]).collect::<Vec<_>>() {
                let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
                let name = format!("STPB{i}");
                let h = half(self, &name);
                self.draw(x - h, 35, &name);
                self.draw(42 - h, y, &name);
                if i == me {
                    self.draw(x - h, 35, "STFDEAD0");
                    self.draw(42 - h, y, "STFST01");
                }
                let w = self.patch_width("WINUM0");
                for j in 0..4 {
                    if self.playeringame[j] {
                        self.wi_num(82 + 40 * j as i32 + w, y + 10, self.wi.dm_frags[i][j], 2);
                    }
                }
                self.wi_num(269 + w, y + 10, self.wi.dm_totals[i], 2);
            }
        } else if self.netgame {
            let dofrags = self.wi.dofrags;
            let sx = 32 + self.patch_width("STFST01") / 2 + if dofrags { 0 } else { 32 };
            for (k, n) in ["WIOSTK", "WIOSTI", "WIOSTS", "WIFRGS"].into_iter().enumerate() {
                if k < 3 || dofrags {
                    self.draw(sx + 64 * (k as i32 + 1) - self.patch_width(n), 50, n);
                }
            }
            let mut y = 50 + i16at(self.wad.lump("WIOSTK"), 2) as i32;
            let pw = self.patch_width("WIPCNT");
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                let name = format!("STPB{i}");
                let x = sx - self.patch_width(&name);
                self.draw(x, y, &name);
                if i == me {
                    self.draw(x, y, "STFST01");
                }
                self.wi_percent(sx + 64 - pw, y + 10, self.wi.kills[i]);
                self.wi_percent(sx + 128 - pw, y + 10, self.wi.items[i]);
                self.wi_percent(sx + 192 - pw, y + 10, self.wi.secret[i]);
                if dofrags {
                    self.wi_num(sx + 256, y + 10, self.wi.frags[i], -1);
                }
                y += 33;
            }
        } else {
            let lh = 3 * i16at(self.wad.lump("WINUM0"), 2) as i32 / 2;
            for (k, n) in ["WIOSTK", "WIOSTI", "WISCRT2"].into_iter().enumerate() {
                let y = 50 + lh * k as i32;
                self.draw(50, y, n);
                self.wi_percent(270, y, [self.wi.kills[0], self.wi.items[0], self.wi.secret[0]][k]);
            }
            self.draw(16, 168, "WITIME");
            self.wi_time(144, 168, self.wi.time);
            if self.wi.wbs.epsd < 3 {
                self.draw(176, 168, "WIPAR");
                self.wi_time(304, 168, self.wi.par);
            }
        }
    }
}
