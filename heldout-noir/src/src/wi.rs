//! Intermission (spec 10 §10.5).
use crate::game::*;
use crate::tables::*;
use crate::video::*;
use crate::wad::*;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum State {
    #[default]
    Stats,
    ShowNext,
    NoState,
}
#[derive(Clone, Copy, PartialEq)]
enum AType {
    Always,
    Level(i32),
}
#[derive(Clone, Copy)]
struct Anim {
    typ: AType,
    period: i32,
    n: i32,
    x: i32,
    y: i32,
    ctr: i32,
    nexttic: i32,
}

#[derive(Default)]
pub struct Wi {
    wbs: WbStart,
    state: State,
    accelerate: bool,
    /// sp_state / ng_state / dm_state
    phase: i32,
    cnt: i32,
    bcnt: i32,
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
    pointer_on: bool,
    anims: Vec<Anim>,
}

#[rustfmt::skip]
const NODES: [[(i32, i32); 9]; 3] = [
    [(185,164),(148,143),(69,122),(209,102),(116,89),(166,55),(71,56),(135,29),(71,24)],
    [(254,25),(97,50),(188,64),(128,78),(214,92),(133,130),(208,136),(148,140),(235,158)],
    [(156,168),(48,154),(174,95),(265,75),(130,48),(279,23),(198,48),(140,25),(281,136)],
];

fn anims(ep: i32) -> Vec<Anim> {
    let a = |typ, period, n, (x, y)| Anim { typ, period, n, x, y, ctr: -1, nexttic: 0 };
    match ep {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .map(|p| a(AType::Always, 11, 3, p))
            .to_vec(),
        1 => {
            let mut v: Vec<_> = (1..=7).map(|i| a(AType::Level(i), 11, 1, (128, 136))).collect();
            v.push(a(AType::Level(8), 11, 3, (192, 144)));
            v.push(a(AType::Level(8), 11, 1, (128, 136)));
            v
        }
        2 => {
            let mut v = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32)].map(|p| a(AType::Always, 11, 3, p)).to_vec();
            v.push(a(AType::Always, 8, 3, (40, 0)));
            v
        }
        _ => vec![],
    }
}

impl Game {
    pub fn wi_start(&mut self) {
        let mut w = self.wminfo.clone();
        w.maxkills = if w.maxkills == 0 { 1 } else { w.maxkills };
        w.maxitems = if w.maxitems == 0 { 1 } else { w.maxitems };
        w.maxsecret = if w.maxsecret == 0 { 1 } else { w.maxsecret };
        if self.gamemode != GameMode::Retail && w.epsd > 2 {
            w.epsd -= 3;
        }
        let coop = self.netgame && self.deathmatch == 0;
        let mut dofrags = self.wi.dofrags;
        if coop {
            dofrags |= (0..4).filter(|&i| w.plyr[i].inn).map(|i| fragsum(&w, i)).sum::<i32>() != 0;
        }
        let start = if self.netgame { 0 } else { -1 };
        self.wi = Wi {
            anims: if self.commercial() { vec![] } else { anims(w.epsd) },
            wbs: w, phase: 1, pause: 35, dofrags, kills: [start; 4], items: [start; 4], secret: [start; 4], time: -1,
            par: -1, ..Default::default()
        };
        self.wi_init_anims();
    }

    fn wi_init_anims(&mut self) {
        for i in 0..self.wi.anims.len() {
            let a = self.wi.anims[i];
            let r = if a.typ == AType::Always { self.m_random() % a.period } else { 0 };
            let b = self.wi.bcnt;
            let a = &mut self.wi.anims[i];
            a.ctr = -1;
            a.nexttic = b + 1 + r;
        }
    }

    fn wi_update_anims(&mut self) {
        let w = &mut self.wi;
        for (i, a) in w.anims.iter_mut().enumerate() {
            if w.bcnt != a.nexttic {
                continue;
            }
            match a.typ {
                AType::Always => {
                    a.ctr = (a.ctr + 1) % a.n;
                    a.nexttic = w.bcnt + a.period;
                }
                AType::Level(l) => {
                    if !(w.state == State::Stats && i == 7) && w.wbs.next == l {
                        a.ctr = (a.ctr + 1).min(a.n - 1);
                        a.nexttic = w.bcnt + a.period;
                    }
                }
            }
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            self.change_music(if self.commercial() { mus_dm2int } else { mus_inter }, true);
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
            State::Stats => {
                if self.deathmatch != 0 {
                    self.wi_dm_stats()
                } else if self.netgame {
                    self.wi_coop_stats()
                } else {
                    self.wi_sp_stats()
                }
            }
            State::ShowNext => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_no_state();
                } else {
                    self.wi.pointer_on = (self.wi.cnt & 31) < 20;
                }
            }
            State::NoState => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.g_world_done();
                }
            }
        }
    }

    fn wi_no_state(&mut self) {
        self.wi.state = State::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }

    fn wi_leave_stats(&mut self) {
        if self.commercial() {
            self.wi_no_state();
        } else {
            self.wi.state = State::ShowNext;
            self.wi.accelerate = false;
            self.wi.cnt = 140;
            self.wi_init_anims();
        }
    }

    fn wi_targets(&self, i: usize) -> [i32; 3] {
        let w = &self.wi.wbs;
        let p = &w.plyr[i];
        [p.skills * 100 / w.maxkills, p.sitems * 100 / w.maxitems, p.ssecret * 100 / w.maxsecret]
    }

    fn wi_tick_pistol(&mut self) {
        if self.wi.bcnt & 3 == 0 {
            self.sound(Org::None, sfx_pistol);
        }
    }

    fn wi_pause(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 {
            self.wi.phase += 1;
            self.wi.pause = 35;
        }
    }

    fn wi_sp_stats(&mut self) {
        let me = self.wi.wbs.pnum;
        let t = self.wi_targets(me);
        let (tt, tp) = (self.wi.wbs.plyr[me].stime / 35, self.wi.wbs.partime / 35);
        if self.wi.accelerate && self.wi.phase != 10 {
            self.wi.accelerate = false;
            self.wi.kills[me] = t[0];
            self.wi.items[me] = t[1];
            self.wi.secret[me] = t[2];
            self.wi.time = tt;
            self.wi.par = tp;
            self.sound(Org::None, sfx_barexp);
            self.wi.phase = 10;
        }
        match self.wi.phase {
            2 | 4 | 6 => {
                let k = self.wi.phase as usize / 2 - 1;
                self.wi_tick_pistol();
                let c = self.wi_counter(k);
                c[me] += 2;
                if c[me] >= t[k] {
                    c[me] = t[k];
                    self.sound(Org::None, sfx_barexp);
                    self.wi.phase += 1;
                }
            }
            8 => {
                self.wi_tick_pistol();
                self.wi.time = (self.wi.time + 3).min(tt);
                self.wi.par += 3;
                if self.wi.par >= tp {
                    self.wi.par = tp;
                    if self.wi.time >= tt {
                        self.sound(Org::None, sfx_barexp);
                        self.wi.phase += 1;
                    }
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.sound(Org::None, sfx_sgcock);
                    self.wi_leave_stats();
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_counter(&mut self, k: usize) -> &mut [i32; 4] {
        match k {
            0 => &mut self.wi.kills,
            1 => &mut self.wi.items,
            _ => &mut self.wi.secret,
        }
    }

    fn wi_coop_stats(&mut self) {
        let ing: Vec<usize> = (0..4).filter(|&i| self.playeringame[i]).collect();
        if self.wi.accelerate && self.wi.phase != 10 {
            self.wi.accelerate = false;
            for &i in &ing {
                let t = self.wi_targets(i);
                for k in 0..3 {
                    self.wi_counter(k)[i] = t[k];
                }
                if self.wi.dofrags {
                    self.wi.frags[i] = fragsum(&self.wi.wbs, i);
                }
            }
            self.sound(Org::None, sfx_barexp);
            self.wi.phase = 10;
        }
        match self.wi.phase {
            2 | 4 | 6 => {
                let k = self.wi.phase as usize / 2 - 1;
                self.wi_tick_pistol();
                let mut ticking = false;
                for &i in &ing {
                    let t = self.wi_targets(i)[k];
                    let c = self.wi_counter(k);
                    c[i] += 2;
                    if c[i] >= t {
                        c[i] = t;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.sound(Org::None, sfx_barexp);
                    self.wi.phase += if k == 2 && !self.wi.dofrags { 3 } else { 1 };
                }
            }
            8 => {
                self.wi_tick_pistol();
                let mut ticking = false;
                for &i in &ing {
                    let t = fragsum(&self.wi.wbs, i);
                    self.wi.frags[i] += 1;
                    if self.wi.frags[i] >= t {
                        self.wi.frags[i] = t;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.sound(Org::None, sfx_pldeth);
                    self.wi.phase += 1;
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.sound(Org::None, sfx_sgcock);
                    self.wi_leave_stats();
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_dm_stats(&mut self) {
        let ing: Vec<usize> = (0..4).filter(|&i| self.playeringame[i]).collect();
        if self.wi.accelerate && self.wi.phase != 4 {
            self.wi.accelerate = false;
            for &i in &ing {
                for &j in &ing {
                    self.wi.dm_frags[i][j] = self.wi.wbs.plyr[i].frags[j];
                }
                self.wi.dm_totals[i] = fragsum(&self.wi.wbs, i);
            }
            self.sound(Org::None, sfx_barexp);
            self.wi.phase = 4;
        }
        match self.wi.phase {
            2 => {
                self.wi_tick_pistol();
                let mut ticking = false;
                for &i in &ing {
                    for &j in &ing {
                        let t = self.wi.wbs.plyr[i].frags[j];
                        let c = &mut self.wi.dm_frags[i][j];
                        if *c != t {
                            *c = (*c + if t < 0 { -1 } else { 1 }).clamp(-99, 99);
                            ticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = fragsum(&self.wi.wbs, i).clamp(-99, 99);
                }
                if !ticking {
                    self.sound(Org::None, sfx_barexp);
                    self.wi.phase += 1;
                }
            }
            4 => {
                if self.wi.accelerate {
                    self.sound(Org::None, sfx_slop);
                    self.wi_leave_stats();
                }
            }
            _ => self.wi_pause(),
        }
    }

    // ------------------------------------------------------------ drawing

    fn wi_num(&self, v: &mut Video, mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let w = &self.res.wad;
        let fw = i16le(w.lump("WINUM0"), 0);
        let neg = n < 0;
        let mut n = n.abs();
        let digits = if digits < 0 { n.to_string().len() as i32 } else { digits };
        if n == 1994 {
            return 0;
        }
        for _ in 0..digits {
            x -= fw;
            v.patch(x, y, 0, w.lump(&format!("WINUM{}", n % 10)));
            n /= 10;
        }
        if neg {
            x -= 8;
            v.patch(x, y, 0, w.lump("WIMINUS"));
        }
        x
    }
    fn wi_percent(&self, v: &mut Video, x: i32, y: i32, p: i32) {
        if p >= 0 {
            v.named(self, x, y, 0, "WIPCNT");
            self.wi_num(v, x, y, p, -1);
        }
    }
    fn wi_time(&self, v: &mut Video, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let cw = self.pw("WICOLON");
            let mut div = 1;
            loop {
                x = self.wi_num(v, x, y, (t / div) % 60, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    v.named(self, x, y, 0, "WICOLON");
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            v.named(self, x - self.pw("WISUCKS"), y, 0, "WISUCKS");
        }
    }
    fn pw(&self, n: &str) -> i32 {
        i16le(self.res.wad.lump(n), 0)
    }
    fn ph(&self, n: &str) -> i32 {
        i16le(self.res.wad.lump(n), 2)
    }
    fn wi_lname(&self, m: i32) -> String {
        if self.commercial() { format!("CWILV{:02}", m) } else { format!("WILV{}{}", self.wi.wbs.epsd, m) }
    }
    fn wi_title(&self, v: &mut Video, first: &str, second: &str, h: i32) {
        for (n, y) in [(first, 2), (second, 2 + 5 * h / 4)] {
            if self.res.wad.check(n).is_some() {
                v.named(self, (320 - self.pw(n)) / 2, y, 0, n);
            }
        }
    }
    fn wi_finished(&self, v: &mut Video) {
        let n = self.wi_lname(self.wi.wbs.last);
        self.wi_title(v, &n, "WIF", self.ph(&n));
    }
    fn wi_entering(&self, v: &mut Video) {
        let n = self.wi_lname(self.wi.wbs.next);
        self.wi_title(v, "WIENTER", &n, self.ph(&n));
    }

    fn wi_on_node(&self, v: &mut Video, n: usize, names: &[&str]) {
        let (x, y) = NODES[self.wi.wbs.epsd as usize][n];
        for s in names {
            let p = self.res.wad.lump(s);
            let (l, t) = (x - i16le(p, 4), y - i16le(p, 6));
            if l >= 0 && l + i16le(p, 0) < 320 && t >= 0 && t + i16le(p, 2) < 200 {
                v.patch(x, y, 0, p);
                return;
            }
        }
    }

    pub fn wi_drawer(&mut self, v: &mut Video) {
        let w = &self.wi;
        let ep = w.wbs.epsd;
        let com = self.commercial();
        let bg = if com || ep > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", ep) };
        v.named(self, 0, 0, 1, &bg);
        v.copy_rect(0, 0, 1, SW, SH, 0, 0, 0);
        for (j, a) in w.anims.iter().enumerate() {
            if a.ctr >= 0 {
                let j = if ep == 1 && j == 8 { 4 } else { j };
                v.named(self, a.x, a.y, 0, &format!("WIA{}{:02}{:02}", ep, j, a.ctr));
            }
        }
        if w.state != State::Stats {
            if !com {
                if ep > 2 {
                    self.wi_entering(v);
                    return;
                }
                let last = if w.wbs.last == 8 { w.wbs.next - 1 } else { w.wbs.last };
                for i in 0..=last {
                    self.wi_on_node(v, i as usize, &["WISPLAT"]);
                }
                if w.wbs.didsecret {
                    self.wi_on_node(v, 8, &["WISPLAT"]);
                }
                if w.pointer_on || w.state == State::NoState {
                    self.wi_on_node(v, w.wbs.next as usize, &["WIURH0", "WIURH1"]);
                }
            }
            if !com || w.wbs.next != 30 {
                self.wi_entering(v);
            }
            return;
        }
        self.wi_finished(v);
        let me = w.wbs.pnum;
        if self.deathmatch != 0 {
            v.named(self, 269 - self.pw("WIMSTT") / 2, 45, 0, "WIMSTT");
            v.named(self, 10, 100, 0, "WIKILRS");
            v.named(self, 5, 50, 0, "WIVCTMS");
            let nw = self.pw("WINUM0");
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                let k = i as i32;
                let n = format!("STPB{}", i);
                let hw = self.pw(&n) / 2;
                let (x, y) = (82 + 40 * k - hw, 68 + 33 * k);
                v.named(self, x, 35, 0, &n);
                v.named(self, 42 - hw, y, 0, &n);
                if i == me {
                    v.named(self, x, 35, 0, "STFDEAD0");
                    v.named(self, 42 - hw, y, 0, "STFST01");
                }
                for j in 0..4 {
                    if self.playeringame[j] {
                        self.wi_num(v, 82 + 40 * j as i32 + nw, 78 + 33 * k, w.dm_frags[i][j], 2);
                    }
                }
                self.wi_num(v, 269 + nw, 78 + 33 * k, w.dm_totals[i], 2);
            }
        } else if self.netgame {
            let sx = 32 + self.pw("STFST01") / 2 + 32 * !w.dofrags as i32;
            for (k, n) in ["WIOSTK", "WIOSTI", "WIOSTS", "WIFRGS"].iter().enumerate() {
                if k < 3 || w.dofrags {
                    v.named(self, sx + 64 * (k as i32 + 1) - self.pw(n), 50, 0, n);
                }
            }
            let mut y = 50 + self.ph("WIOSTK");
            let pw = self.pw("WIPCNT");
            for i in (0..4).filter(|&i| self.playeringame[i]) {
                let n = format!("STPB{}", i);
                let x = sx - self.pw(&n);
                v.named(self, x, y, 0, &n);
                if i == me {
                    v.named(self, x, y, 0, "STFST01");
                }
                for (k, c) in [w.kills[i], w.items[i], w.secret[i]].into_iter().enumerate() {
                    self.wi_percent(v, sx + 64 * (k as i32 + 1) - pw, y + 10, c);
                }
                if w.dofrags {
                    self.wi_num(v, sx + 256, y + 10, w.frags[i], -1);
                }
                y += 33;
            }
        } else {
            let lh = 3 * self.ph("WINUM0") / 2;
            for (k, (n, c)) in [("WIOSTK", w.kills[me]), ("WIOSTI", w.items[me]), ("WISCRT2", w.secret[me])].into_iter().enumerate()
            {
                let y = 50 + k as i32 * lh;
                v.named(self, 50, y, 0, n);
                self.wi_percent(v, 270, y, c);
            }
            v.named(self, 16, 168, 0, "WITIME");
            self.wi_time(v, 144, 168, w.time);
            if ep < 3 {
                v.named(self, 176, 168, 0, "WIPAR");
                self.wi_time(v, 304, 168, w.par);
            }
        }
    }
}

fn fragsum(w: &WbStart, p: usize) -> i32 {
    (0..4).filter(|&i| w.plyr[i].inn && i != p).map(|i| w.plyr[p].frags[i]).sum::<i32>() - w.plyr[p].frags[p]
}
