//! Intermission (spec ch10 §10.5).
use crate::game::*;
use crate::tables::*;
use crate::video::Patch;

#[derive(Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Default)]
struct Anim {
    always: bool,
    period: i32,
    frames: i32,
    loc: (i32, i32),
    data1: i32,
    ctr: i32,
    nexttic: i32,
}

#[derive(Default)]
pub struct Wi {
    state: State,
    accelerate: bool,
    cnt: i32,
    bcnt: i32,
    pointeron: bool,
    wbs: WbStart,
    sp_state: i32,
    cnt_pause: i32,
    kills: [i32; 4],
    items: [i32; 4],
    secret: [i32; 4],
    frags: [i32; 4],
    time: i32,
    par: i32,
    /// never reset: carries over between intermissions
    dofrags: bool,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    anims: Vec<Anim>,
}

const NODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn make_anims(ep: i32) -> Vec<Anim> {
    let always = |loc, period| Anim { always: true, period, frames: 3, loc, ..Anim::default() };
    match ep {
        0 => [
            (224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16),
            (64, 24),
        ]
        .map(|l| always(l, 11))
        .to_vec(),
        1 => (0..9)
            .map(|j| Anim {
                period: 11,
                frames: if j == 7 { 3 } else { 1 },
                loc: if j == 7 { (192, 144) } else { (128, 136) },
                data1: (j + 1).min(8),
                ..Anim::default()
            })
            .collect(),
        2 => {
            let mut v = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32)].map(|l| always(l, 11)).to_vec();
            v.push(always((40, 0), 8));
            v
        }
        _ => Vec::new(),
    }
}

impl Game {
    pub fn wi_start(&mut self) {
        let mut wbs = self.wminfo;
        wbs.maxkills = wbs.maxkills.max((wbs.maxkills == 0) as i32);
        wbs.maxitems = wbs.maxitems.max((wbs.maxitems == 0) as i32);
        wbs.maxsecret = wbs.maxsecret.max((wbs.maxsecret == 0) as i32);
        if !self.ult() && wbs.epsd > 2 {
            wbs.epsd -= 3;
        }
        let animated = !self.commercial() && wbs.epsd <= 2;
        let w = &mut self.wi;
        w.wbs = wbs;
        w.accelerate = false;
        w.cnt = 0;
        w.bcnt = 0;
        w.state = State::StatCount;
        w.sp_state = 1;
        w.cnt_pause = 35;
        w.anims = if animated { make_anims(wbs.epsd) } else { Vec::new() };
        if self.deathmatch != 0 {
            w.dm_frags = [[0; 4]; 4];
            w.dm_totals = [0; 4];
        } else if self.netgame {
            w.kills = [0; 4];
            w.items = [0; 4];
            w.secret = [0; 4];
            w.frags = [0; 4];
            let sum: i32 = (0..4).filter(|&i| self.playeringame[i]).map(|i| self.wi_frag_sum(i)).sum();
            self.wi.dofrags = self.wi.dofrags as i32 + sum != 0;
        } else {
            w.kills = [-1; 4];
            w.items = [-1; 4];
            w.secret = [-1; 4];
            w.time = -1;
            w.par = -1;
        }
        self.wi_init_anims();
        if !self.opts.nodraw {
            let bg = if self.commercial() || wbs.epsd > 2 { "INTERPIC".into() } else { format!("WIMAP{}", wbs.epsd) };
            self.vid.patch(&self.wad, &bg, 1, 0, 0);
        }
    }

    fn wi_frag_sum(&self, p: usize) -> i32 {
        let f = &self.wi.wbs.plyr[p].frags;
        (0..4).filter(|&i| self.playeringame[i] && i != p).map(|i| f[i]).sum::<i32>() - f[p]
    }

    fn wi_init_anims(&mut self) {
        for i in 0..self.wi.anims.len() {
            let r = if self.wi.anims[i].always { self.m_random() % self.wi.anims[i].period } else { 0 };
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
            if a.always {
                a.ctr = (a.ctr + 1) % a.frames;
                a.nexttic = w.bcnt + a.period;
            } else if !(w.state == State::StatCount && i == 7) && w.wbs.next == a.data1 {
                a.ctr = (a.ctr + 1).min(a.frames - 1);
                a.nexttic = w.bcnt + a.period;
            }
        }
    }

    fn wi_snd(&mut self, s: usize) {
        self.s_start(Org::Null, s);
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            self.s_change_music(if self.commercial() { mus_dm2int } else { mus_inter }, true);
        }
        // WI_checkForAccelerate: changes player state that persists into the next level
        for i in (0..4).filter(|&i| self.playeringame[i]) {
            let p = &mut self.players[i];
            let atk = p.cmd.buttons & BT_ATTACK != 0;
            let usb = p.cmd.buttons & BT_USE != 0;
            if (atk && !p.attackdown) || (usb && !p.usedown) {
                self.wi.accelerate = true;
            }
            p.attackdown = atk;
            p.usedown = usb;
        }
        self.wi_update_anims();
        match self.wi.state {
            State::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_net();
                } else {
                    self.wi_update_stats();
                }
            }
            State::ShowNextLoc => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_no_state();
                } else {
                    self.wi.pointeron = self.wi.cnt & 31 < 20;
                }
            }
            State::NoState => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_no_state(&mut self) {
        self.wi.state = State::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }

    /// Leaves the statistics screen.
    fn wi_next(&mut self, sound: usize) {
        self.wi_snd(sound);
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
        let w = &mut self.wi;
        w.cnt_pause -= 1;
        if w.cnt_pause == 0 {
            w.sp_state += 1;
            w.cnt_pause = 35;
        }
    }

    fn wi_tick_sound(&mut self) {
        if self.wi.bcnt & 3 == 0 {
            self.wi_snd(sfx_pistol);
        }
    }

    /// (kills, items, secret) percentages of player i
    fn wi_targets(&self, i: usize) -> [i32; 3] {
        let w = &self.wi.wbs;
        let p = &w.plyr[i];
        [p.skills * 100 / w.maxkills, p.sitems * 100 / w.maxitems, p.ssecret * 100 / w.maxsecret]
    }

    fn wi_update_stats(&mut self) {
        let me = self.wi.wbs.pnum;
        let t = self.wi_targets(me);
        let (time, par) = (self.wi.wbs.plyr[me].stime / 35, self.wi.wbs.partime / 35);
        if self.wi.accelerate && self.wi.sp_state != 10 {
            let w = &mut self.wi;
            w.accelerate = false;
            w.kills[me] = t[0];
            w.items[me] = t[1];
            w.secret[me] = t[2];
            w.time = time;
            w.par = par;
            w.sp_state = 10;
            self.wi_snd(sfx_barexp);
        }
        match self.wi.sp_state {
            s @ (2 | 4 | 6) => {
                let w = &mut self.wi;
                let k = (s / 2 - 1) as usize;
                let c = match k { 0 => &mut w.kills, 1 => &mut w.items, _ => &mut w.secret };
                c[me] += 2;
                let done = c[me] >= t[k];
                if done {
                    c[me] = t[k];
                    w.sp_state += 1;
                }
                self.wi_tick_sound();
                if done {
                    self.wi_snd(sfx_barexp);
                }
            }
            8 => {
                self.wi_tick_sound();
                let w = &mut self.wi;
                w.time = (w.time + 3).min(time);
                w.par += 3;
                if w.par >= par {
                    w.par = par;
                    if w.time >= time {
                        w.sp_state += 1;
                        self.wi_snd(sfx_barexp);
                    }
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.wi_next(sfx_sgcock);
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_update_net(&mut self) {
        let ing: Vec<usize> = (0..4).filter(|&i| self.playeringame[i]).collect();
        if self.wi.accelerate && self.wi.sp_state != 10 {
            self.wi.accelerate = false;
            for &i in &ing {
                let t = self.wi_targets(i);
                let f = self.wi_frag_sum(i);
                let w = &mut self.wi;
                w.kills[i] = t[0];
                w.items[i] = t[1];
                w.secret[i] = t[2];
                if w.dofrags {
                    w.frags[i] = f;
                }
            }
            self.wi_snd(sfx_barexp);
            self.wi.sp_state = 10;
        }
        match self.wi.sp_state {
            s @ (2 | 4 | 6) => {
                self.wi_tick_sound();
                let k = (s / 2 - 1) as usize;
                let mut ticking = false;
                for &i in &ing {
                    let t = self.wi_targets(i)[k];
                    let w = &mut self.wi;
                    let c = match k { 0 => &mut w.kills, 1 => &mut w.items, _ => &mut w.secret };
                    c[i] += 2;
                    if c[i] >= t {
                        c[i] = t;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.wi_snd(sfx_barexp);
                    self.wi.sp_state += if s == 6 && !self.wi.dofrags { 3 } else { 1 };
                }
            }
            8 => {
                self.wi_tick_sound();
                let mut ticking = false;
                for &i in &ing {
                    let t = self.wi_frag_sum(i);
                    self.wi.frags[i] += 1;
                    if self.wi.frags[i] >= t {
                        self.wi.frags[i] = t;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.wi_snd(sfx_pldeth);
                    self.wi.sp_state += 1;
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.wi_next(sfx_sgcock);
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_update_dm(&mut self) {
        let ing: Vec<usize> = (0..4).filter(|&i| self.playeringame[i]).collect();
        if self.wi.accelerate && self.wi.sp_state != 4 {
            self.wi.accelerate = false;
            for &i in &ing {
                for &j in &ing {
                    self.wi.dm_frags[i][j] = self.wi.wbs.plyr[i].frags[j];
                }
                self.wi.dm_totals[i] = self.wi_frag_sum(i);
            }
            self.wi_snd(sfx_barexp);
            self.wi.sp_state = 4;
        }
        match self.wi.sp_state {
            2 => {
                self.wi_tick_sound();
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
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !ticking {
                    self.wi_snd(sfx_barexp);
                    self.wi.sp_state += 1;
                }
            }
            4 => {
                if self.wi.accelerate {
                    self.wi_next(sfx_slop);
                }
            }
            _ => self.wi_pause(),
        }
    }

    // ------------------------------------------------------------ drawing

    fn wi_patch(&mut self, n: &str, x: i32, y: i32) {
        self.vid.patch(&self.wad, n, 0, x, y);
    }
    fn wi_size(&self, n: &str) -> (i32, i32) {
        let p = Patch(self.wad.by_name(n));
        (p.width(), p.height())
    }
    fn wi_centered(&mut self, n: &str, y: i32) {
        let w = self.wi_size(n).0;
        self.wi_patch(n, (320 - w) / 2, y);
    }
    fn wi_level_name(&self, m: i32) -> String {
        if self.commercial() {
            format!("CWILV{m:02}")
        } else {
            format!("WILV{}{m}", self.wi.wbs.epsd)
        }
    }

    fn wi_num(&mut self, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let fw = self.wi_size("WINUM0").0;
        if digits < 0 {
            digits = if n == 0 { 1 } else { n.unsigned_abs().to_string().len() as i32 };
        }
        let neg = n < 0;
        n = n.abs();
        if n == 1994 {
            return 0;
        }
        for _ in 0..digits {
            x -= fw;
            self.wi_patch(&format!("WINUM{}", n % 10), x, y);
            n /= 10;
        }
        if neg {
            x -= 8;
            self.wi_patch("WIMINUS", x, y);
        }
        x
    }

    fn wi_percent(&mut self, x: i32, y: i32, p: i32) {
        if p >= 0 {
            self.wi_patch("WIPCNT", x, y);
            self.wi_num(x, y, p, -1);
        }
    }

    fn wi_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t > 61 * 59 {
            let w = self.wi_size("WISUCKS").0;
            self.wi_patch("WISUCKS", x - w, y);
            return;
        }
        let cw = self.wi_size("WICOLON").0;
        let mut div = 1;
        loop {
            x = self.wi_num(x, y, (t / div) % 60, 2) - cw;
            div *= 60;
            if div == 60 || t / div != 0 {
                self.wi_patch("WICOLON", x, y);
            }
            if t / div == 0 {
                break;
            }
        }
    }

    pub fn wi_drawer(&mut self) {
        let (a, b) = self.vid.screens.split_at_mut(1);
        a[0].copy_from_slice(&b[0]);
        let ep = self.wi.wbs.epsd;
        for j in 0..self.wi.anims.len() {
            let an = self.wi.anims[j];
            if an.ctr >= 0 {
                let src = if ep == 1 && j == 8 { 4 } else { j };
                self.wi_patch(&format!("WIA{ep}{src:02}{:02}", an.ctr), an.loc.0, an.loc.1);
            }
        }
        if self.wi.state == State::StatCount {
            let n = self.wi_level_name(self.wi.wbs.last);
            let h = self.wi_size(&n).1;
            self.wi_centered(&n, 2);
            self.wi_centered("WIF", 2 + (5 * h) / 4);
            if self.deathmatch != 0 {
                self.wi_draw_dm();
            } else if self.netgame {
                self.wi_draw_net();
            } else {
                self.wi_draw_stats();
            }
            return;
        }
        if self.wi.state == State::NoState {
            self.wi.pointeron = true;
        }
        let wbs = self.wi.wbs;
        if !self.commercial() && wbs.epsd <= 2 {
            let last = if wbs.last == 8 { wbs.next - 1 } else { wbs.last };
            for i in 0..=last {
                self.wi_on_node(i, &["WISPLAT"]);
            }
            if wbs.didsecret {
                self.wi_on_node(8, &["WISPLAT"]);
            }
            if self.wi.pointeron {
                self.wi_on_node(wbs.next, &["WIURH0", "WIURH1"]);
            }
        }
        if !self.commercial() || wbs.next != 30 {
            let n = self.wi_level_name(wbs.next);
            let h = self.wi_size(&n).1;
            self.wi_centered("WIENTER", 2);
            self.wi_centered(&n, 2 + (5 * h) / 4);
        }
    }

    fn wi_on_node(&mut self, n: i32, c: &[&str]) {
        let (x, y) = NODES[self.wi.wbs.epsd as usize][n as usize];
        for name in c {
            let p = Patch(self.wad.by_name(name));
            let (l, t) = (x - p.left(), y - p.top());
            if l >= 0 && l + p.width() < 320 && t >= 0 && t + p.height() < 200 {
                self.wi_patch(name, x, y);
                return;
            }
        }
    }

    fn wi_draw_stats(&mut self) {
        let lh = 3 * self.wi_size("WINUM0").1 / 2;
        let me = self.wi.wbs.pnum;
        let vals = [self.wi.kills[me], self.wi.items[me], self.wi.secret[me]];
        for (i, (n, v)) in ["WIOSTK", "WIOSTI", "WISCRT2"].into_iter().zip(vals).enumerate() {
            let y = 50 + lh * i as i32;
            self.wi_patch(n, 50, y);
            self.wi_percent(270, y, v);
        }
        self.wi_patch("WITIME", 16, 168);
        self.wi_time(144, 168, self.wi.time);
        if self.wi.wbs.epsd < 3 {
            self.wi_patch("WIPAR", 176, 168);
            self.wi_time(304, 168, self.wi.par);
        }
    }

    fn wi_draw_net(&mut self) {
        let frags = self.wi.dofrags;
        let sx = 32 + self.wi_size("STFST01").0 / 2 + 32 * (!frags) as i32;
        for (i, n) in ["WIOSTK", "WIOSTI", "WIOSTS", "WIFRGS"].into_iter().enumerate() {
            if i < 3 || frags {
                let w = self.wi_size(n).0;
                self.wi_patch(n, sx + 64 * (i as i32 + 1) - w, 50);
            }
        }
        let mut y = 50 + self.wi_size("WIOSTK").1;
        let pw = self.wi_size("WIPCNT").0;
        for i in (0..4).filter(|&i| self.playeringame[i]).collect::<Vec<_>>() {
            let n = format!("STPB{i}");
            let w = self.wi_size(&n).0;
            self.wi_patch(&n, sx - w, y);
            if i == self.wi.wbs.pnum {
                self.wi_patch("STFST01", sx - w, y);
            }
            self.wi_percent(sx + 64 - pw, y + 10, self.wi.kills[i]);
            self.wi_percent(sx + 128 - pw, y + 10, self.wi.items[i]);
            self.wi_percent(sx + 192 - pw, y + 10, self.wi.secret[i]);
            if frags {
                self.wi_num(sx + 256, y + 10, self.wi.frags[i], -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self) {
        let w = self.wi_size("WIMSTT").0;
        self.wi_patch("WIMSTT", 269 - w / 2, 45);
        self.wi_patch("WIKILRS", 10, 100);
        self.wi_patch("WIVCTMS", 5, 50);
        let nw = self.wi_size("WINUM0").0;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
            let n = format!("STPB{i}");
            let w = self.wi_size(&n).0;
            self.wi_patch(&n, x - w / 2, 35);
            self.wi_patch(&n, 42 - w / 2, y);
            if i == self.wi.wbs.pnum {
                self.wi_patch("STFDEAD0", x - w / 2, 35);
                self.wi_patch("STFST01", 42 - w / 2, y);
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
