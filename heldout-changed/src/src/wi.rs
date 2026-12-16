//! Intermission (chapter 10 §5)
use crate::game::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum St {
    Stats,
    Map,
    End,
}
#[derive(Clone, Copy, Default)]
struct An {
    pic: i32,
    next: i32,
}
pub struct Inter {
    state: St,
    clock: i32,
    cnt: i32,
    hurry: bool,
    /// step of the counting; odd: pause
    step: i32,
    pause: i32,
    kills: [i32; 4],
    items: [i32; 4],
    secrets: [i32; 4],
    time: i32,
    par: i32,
    frag: [i32; 4],
    dofrags: i32,
    dm: [[i32; 4]; 4],
    dmsum: [i32; 4],
    pointer: bool,
    an: [An; 10],
}
impl Inter {
    pub fn new() -> Inter {
        Inter {
            state: St::Stats,
            clock: 0,
            cnt: 0,
            hurry: false,
            step: 1,
            pause: 35,
            kills: [0; 4],
            items: [0; 4],
            secrets: [0; 4],
            time: 0,
            par: 0,
            frag: [0; 4],
            dofrags: 0,
            dm: [[0; 4]; 4],
            dmsum: [0; 4],
            pointer: false,
            an: [An::default(); 10],
        }
    }
}
const SPOTS: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];
/// place, pictures, duration of a picture
type Anims = &'static [((i32, i32), i32, i32)];
const ANIMS: [Anims; 3] = [
    &[
        ((224, 104), 3, 11),
        ((184, 160), 3, 11),
        ((112, 136), 3, 11),
        ((72, 112), 3, 11),
        ((88, 96), 3, 11),
        ((64, 48), 3, 11),
        ((192, 40), 3, 11),
        ((136, 16), 3, 11),
        ((80, 16), 3, 11),
        ((64, 24), 3, 11),
    ],
    &[
        ((128, 136), 1, 11),
        ((128, 136), 1, 11),
        ((128, 136), 1, 11),
        ((128, 136), 1, 11),
        ((128, 136), 1, 11),
        ((128, 136), 1, 11),
        ((128, 136), 1, 11),
        ((192, 144), 3, 11),
        ((128, 136), 1, 11),
    ],
    &[((104, 168), 3, 11), ((40, 136), 3, 11), ((160, 96), 3, 11), ((104, 80), 3, 11), ((120, 32), 3, 11), ((40, 0), 3, 8)],
];

impl Game {
    fn wi_anims(&self) -> Anims {
        let e = self.wbs.epsd;
        if self.doom2() || !(0..3).contains(&e) {
            &[]
        } else {
            ANIMS[e as usize]
        }
    }
    fn wi_setup_anims(&mut self) {
        for (i, a) in self.wi_anims().iter().enumerate() {
            let next = if self.wbs.epsd == 1 { self.wi.clock + 1 } else { self.wi.clock + 1 + self.mrandom() % a.2 };
            self.wi.an[i] = An { pic: -1, next };
        }
    }
    fn wi_update_anims(&mut self) {
        for (i, a) in self.wi_anims().iter().enumerate() {
            let an = &mut self.wi.an[i];
            if self.wi.clock != an.next {
                continue;
            }
            if self.wbs.epsd != 1 {
                an.pic = (an.pic + 1) % a.1;
                an.next = self.wi.clock + a.2;
            } else {
                let level = if i < 7 { i as i32 + 1 } else { 8 };
                if !(self.wi.state == St::Stats && i == 7) && self.wbs.next == level {
                    an.pic = (an.pic + 1).min(a.1 - 1);
                    an.next = self.wi.clock + a.2;
                }
            }
        }
    }
    fn wi_single(&self) -> bool {
        self.deathmatch == 0 && !self.netgame
    }
    fn wi_fragsum(&self, p: usize) -> i32 {
        let f = &self.wbs.plyr[p].frags;
        (0..4).filter(|&i| self.playeringame[i] && i != p).map(|i| f[i]).sum::<i32>() - f[p]
    }
    pub fn wi_start(&mut self) {
        self.wbs.maxkills = self.wbs.maxkills.max(1);
        self.wbs.maxitems = self.wbs.maxitems.max(1);
        self.wbs.maxsecret = self.wbs.maxsecret.max(1);
        let v = if self.wi_single() { -1 } else { 0 };
        let w = &mut self.wi;
        w.state = St::Stats;
        w.clock = 0;
        w.hurry = false;
        w.step = 1;
        w.pause = 35;
        w.kills = [v; 4];
        w.items = [v; 4];
        w.secrets = [v; 4];
        w.time = -1;
        w.par = -1;
        w.frag = [0; 4];
        w.dm = [[0; 4]; 4];
        w.dmsum = [0; 4];
        if self.deathmatch == 0 && self.netgame {
            let mut sum = self.wi.dofrags;
            for i in 0..4 {
                if self.playeringame[i] {
                    sum += self.wi_fragsum(i);
                }
            }
            self.wi.dofrags = (sum != 0) as i32;
        }
        self.wi_setup_anims();
    }
    pub fn wi_ticker(&mut self) {
        self.wi.clock += 1;
        if self.wi.clock == 1 {
            let m = if self.doom2() { "dm2int" } else { "inter" };
            self.change_music(m, true);
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            let (f, u) = (p.cmd.buttons & BT_ATTACK != 0, p.cmd.buttons & BT_USE != 0);
            if (f && !p.attackdown) || (u && !p.usedown) {
                self.wi.hurry = true;
            }
            p.attackdown = f;
            p.usedown = u;
        }
        self.wi_update_anims();
        match self.wi.state {
            St::Stats => {
                if self.deathmatch != 0 {
                    self.wi_dm_tick()
                } else if self.netgame {
                    self.wi_coop_tick()
                } else {
                    self.wi_single_tick()
                }
            }
            St::Map => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.hurry {
                    self.wi_end();
                } else {
                    self.wi.pointer = self.wi.cnt & 31 < 20;
                }
            }
            St::End => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }
    fn wi_end(&mut self) {
        self.wi.state = St::End;
        self.wi.hurry = false;
        self.wi.cnt = 10;
    }
    fn wi_next(&mut self) {
        if self.doom2() {
            self.wi_end();
        } else {
            self.wi.state = St::Map;
            self.wi.hurry = false;
            self.wi.cnt = 140;
            self.wi_setup_anims();
        }
    }
    /// goals: kills, items, secrets in percent
    fn wi_goal(&self, p: usize) -> [i32; 3] {
        let (w, q) = (&self.wbs, &self.wbs.plyr[p]);
        [q.kills * 100 / w.maxkills, q.items * 100 / w.maxitems, q.secrets * 100 / w.maxsecret]
    }
    fn wi_tap(&mut self) {
        if self.wi.clock & 3 == 0 {
            self.sound(Org::Nowhere, "pistol");
        }
    }
    fn wi_pause_tick(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 {
            self.wi.step += 1;
            self.wi.pause = 35;
        }
    }
    fn wi_single_tick(&mut self) {
        let me = self.wbs.pnum;
        let g = self.wi_goal(me);
        let (time, par) = (self.wbs.plyr[me].time / 35, self.wbs.partime / 35);
        if self.wi.hurry && self.wi.step != 10 {
            self.wi.hurry = false;
            self.wi.kills[0] = g[0];
            self.wi.items[0] = g[1];
            self.wi.secrets[0] = g[2];
            self.wi.time = time;
            self.wi.par = par;
            self.sound(Org::Nowhere, "barexp");
            self.wi.step = 10;
        }
        match self.wi.step {
            2 | 4 | 6 => {
                self.wi_tap();
                let i = self.wi.step as usize / 2 - 1;
                let w = &mut self.wi;
                let v = [&mut w.kills[0], &mut w.items[0], &mut w.secrets[0]];
                let v = v.into_iter().nth(i).unwrap();
                *v += 2;
                if *v >= g[i] {
                    *v = g[i];
                    self.wi.step += 1;
                    self.sound(Org::Nowhere, "barexp");
                }
            }
            8 => {
                self.wi_tap();
                let w = &mut self.wi;
                w.time = (w.time + 3).min(time);
                w.par = (w.par + 3).min(par);
                if w.time >= time && w.par >= par {
                    w.step += 1;
                    self.sound(Org::Nowhere, "barexp");
                }
            }
            10 => {
                if self.wi.hurry {
                    self.sound(Org::Nowhere, "sgcock");
                    self.wi_next();
                }
            }
            _ => self.wi_pause_tick(),
        }
    }
    fn wi_coop_tick(&mut self) {
        let inn = self.playeringame;
        if self.wi.hurry && self.wi.step != 10 {
            self.wi.hurry = false;
            for i in (0..4).filter(|&i| inn[i]) {
                let g = self.wi_goal(i);
                self.wi.kills[i] = g[0];
                self.wi.items[i] = g[1];
                self.wi.secrets[i] = g[2];
                if self.wi.dofrags != 0 {
                    self.wi.frag[i] = self.wi_fragsum(i);
                }
            }
            self.sound(Org::Nowhere, "barexp");
            self.wi.step = 10;
        }
        match self.wi.step {
            2 | 4 | 6 => {
                self.wi_tap();
                let k = self.wi.step as usize / 2 - 1;
                let mut more = false;
                for i in (0..4).filter(|&i| inn[i]) {
                    let g = self.wi_goal(i)[k];
                    let w = &mut self.wi;
                    let v = [&mut w.kills, &mut w.items, &mut w.secrets].into_iter().nth(k).unwrap();
                    v[i] += 2;
                    if v[i] >= g {
                        v[i] = g;
                    } else {
                        more = true;
                    }
                }
                if !more {
                    self.sound(Org::Nowhere, "barexp");
                    self.wi.step += if k == 2 && self.wi.dofrags == 0 { 3 } else { 1 };
                }
            }
            8 => {
                self.wi_tap();
                let mut more = false;
                for i in (0..4).filter(|&i| inn[i]) {
                    let g = self.wi_fragsum(i);
                    self.wi.frag[i] += 1;
                    if self.wi.frag[i] >= g {
                        self.wi.frag[i] = g;
                    } else {
                        more = true;
                    }
                }
                if !more {
                    self.sound(Org::Nowhere, "pldeth");
                    self.wi.step += 1;
                }
            }
            10 => {
                if self.wi.hurry {
                    self.sound(Org::Nowhere, "sgcock");
                    self.wi_next();
                }
            }
            _ => self.wi_pause_tick(),
        }
    }
    fn wi_dm_tick(&mut self) {
        let inn = self.playeringame;
        if self.wi.hurry && self.wi.step != 4 {
            self.wi.hurry = false;
            for i in (0..4).filter(|&i| inn[i]) {
                for j in (0..4).filter(|&j| inn[j]) {
                    self.wi.dm[i][j] = self.wbs.plyr[i].frags[j];
                }
                self.wi.dmsum[i] = self.wi_fragsum(i);
            }
            self.sound(Org::Nowhere, "barexp");
            self.wi.step = 4;
        }
        match self.wi.step {
            2 => {
                self.wi_tap();
                let mut more = false;
                for i in (0..4).filter(|&i| inn[i]) {
                    for j in (0..4).filter(|&j| inn[j]) {
                        let g = self.wbs.plyr[i].frags[j];
                        let v = &mut self.wi.dm[i][j];
                        if *v != g {
                            *v = (*v + if g < 0 { -1 } else { 1 }).clamp(-99, 99);
                            more = true;
                        }
                    }
                    self.wi.dmsum[i] = self.wi_fragsum(i).clamp(-99, 99);
                }
                if !more {
                    self.sound(Org::Nowhere, "barexp");
                    self.wi.step += 1;
                }
            }
            4 => {
                if self.wi.hurry {
                    self.sound(Org::Nowhere, "slop");
                    self.wi_next();
                }
            }
            _ => self.wi_pause_tick(),
        }
    }

    // ------------------------------------------------------------ drawing
    fn wi_mapname(&self, m: i32) -> String {
        if self.doom2() {
            format!("CWILV{m:02}")
        } else {
            format!("WILV{}{}", self.wbs.epsd, m)
        }
    }
    fn centered(&mut self, name: &str, y: i32) {
        let w = self.pic_dim(name).0;
        self.draw(name, (320 - w) / 2, y);
    }
    fn wi_finished(&mut self) {
        let mut y = 2;
        if !self.doom2() || self.wbs.last < 32 {
            let n = self.wi_mapname(self.wbs.last);
            self.centered(&n, y);
            y += 5 * self.pic_dim(&n).1 / 4;
        } else if self.wbs.last > 32 {
            crate::fatal("intermission after a map above 33");
        }
        self.centered("WIF", y);
    }
    fn wi_entering(&mut self) {
        if self.doom2() && self.wbs.next == 30 {
            return;
        }
        let n = self.wi_mapname(self.wbs.next);
        self.centered("WIENTER", 2);
        let y = 2 + 5 * self.pic_dim(&n).1 / 4;
        self.centered(&n, y);
    }
    /// returns the x of the leftmost digit
    fn wi_num(&mut self, x: i32, y: i32, v: i32, digits: i32) -> i32 {
        let w = self.pic_dim("WINUM0").0;
        let neg = v < 0;
        let mut n = v.abs();
        let digits = if digits < 0 { if n == 0 { 1 } else { n.to_string().len() as i32 } } else { digits };
        if v == 1994 {
            return 0;
        }
        let mut x = x;
        for _ in 0..digits {
            x -= w;
            self.draw(&format!("WINUM{}", n % 10), x, y);
            n /= 10;
        }
        if neg && self.wad.check("WIMINUS").is_some() {
            x -= 8;
            self.draw("WIMINUS", x, y);
        }
        x
    }
    fn wi_percent(&mut self, x: i32, y: i32, v: i32) {
        if v >= 0 {
            self.draw("WIPCNT", x, y);
            self.wi_num(x, y, v, -1);
        }
    }
    fn wi_time(&mut self, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t > 3599 {
            let w = self.pic_dim("WISUCKS").0;
            self.draw("WISUCKS", x - w, y);
            return;
        }
        let x = self.wi_num(x, y, t % 60, 2) - self.pic_dim("WICOLON").0;
        self.draw("WICOLON", x, y);
        if t / 60 > 0 {
            self.wi_num(x, y, t / 60, 2);
        }
    }
    pub fn wi_draw(&mut self) {
        let e = self.wbs.epsd;
        let bg = if !self.doom2() && (0..3).contains(&e) { format!("WIMAP{e}") } else { "INTERPIC".into() };
        self.draw(&bg, 0, 0);
        for (i, a) in self.wi_anims().iter().enumerate() {
            let p = self.wi.an[i].pic;
            if p >= 0 {
                let n = if e == 1 && i == 8 { 4 } else { i };
                self.draw(&format!("WIA{e}{n:02}{p:02}"), a.0 .0, a.0 .1);
            }
        }
        match self.wi.state {
            St::Stats => {
                self.wi_finished();
                if self.deathmatch != 0 {
                    self.wi_draw_dm();
                } else if self.netgame {
                    self.wi_draw_coop();
                } else {
                    let h = 3 * self.pic_dim("WINUM0").1 / 2;
                    let v = [self.wi.kills[0], self.wi.items[0], self.wi.secrets[0]];
                    for (i, n) in ["WIOSTK", "WIOSTI", "WISCRT2"].iter().enumerate() {
                        self.draw(n, 50, 50 + i as i32 * h);
                        self.wi_percent(270, 50 + i as i32 * h, v[i]);
                    }
                    self.draw("WITIME", 16, 168);
                    self.wi_time(144, 168, self.wi.time);
                    if e < 3 {
                        self.draw("WIPAR", 176, 168);
                        self.wi_time(304, 168, self.wi.par);
                    }
                }
            }
            _ => {
                if !self.doom2() && (0..3).contains(&e) {
                    let last = if self.wbs.last == 8 { self.wbs.next - 1 } else { self.wbs.last };
                    for i in 0..=last {
                        self.wi_spot(i, &["WISPLAT"]);
                    }
                    if self.wbs.didsecret {
                        self.wi_spot(8, &["WISPLAT"]);
                    }
                    if self.wi.pointer || self.wi.state == St::End {
                        self.wi.pointer = true;
                        self.wi_spot(self.wbs.next, &["WIURH0", "WIURH1"]);
                    }
                }
                self.wi_entering();
            }
        }
    }
    fn wi_spot(&mut self, m: i32, names: &[&str]) {
        let (x, y) = SPOTS[self.wbs.epsd as usize][(m as usize).min(8)];
        for n in names {
            let (w, h, l, t) = self.pic_dim(n);
            let (a, b) = (x - l, y - t);
            if a >= 0 && b >= 0 && a + w < 320 && b + h < 200 {
                self.draw(n, x, y);
                return;
            }
        }
    }
    fn wi_draw_coop(&mut self) {
        let fr = self.wi.dofrags != 0;
        let l = 32 + self.pic_dim("STFST01").0 / 2 + if fr { 0 } else { 32 };
        let items = if self.wad.check("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        let mut heads = vec!["WIOSTK", items, "WIOSTS"];
        if fr {
            heads.push("WIFRGS");
        }
        for (i, n) in heads.iter().enumerate() {
            let w = self.pic_dim(n).0;
            self.draw(n, l + 64 * (i as i32 + 1) - w, 50);
        }
        let mut y = 50 + self.pic_dim("WIOSTK").1;
        let pw = self.pic_dim("WIPCNT").0;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let n = format!("STPB{i}");
            let w = self.pic_dim(&n).0;
            self.draw(&n, l - w, y);
            if i == self.wbs.pnum {
                self.draw("STFST01", l - w, y);
            }
            let v = [self.wi.kills[i], self.wi.items[i], self.wi.secrets[i]];
            for (k, v) in v.into_iter().enumerate() {
                self.wi_percent(l + 64 * (k as i32 + 1) - pw, y + 10, v);
            }
            if fr {
                self.wi_num(l + 256, y + 10, self.wi.frag[i], -1);
            }
            y += 33;
        }
    }
    fn wi_draw_dm(&mut self) {
        let w = self.pic_dim("WIMSTT").0;
        self.draw("WIMSTT", 269 - w / 2, 45);
        self.draw("WIKILRS", 10, 100);
        self.draw("WIVCTMS", 5, 50);
        let nw = self.pic_dim("WINUM0").0;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
            let n = format!("STPB{i}");
            let hw = self.pic_dim(&n).0 / 2;
            self.draw(&n, x - hw, 35);
            self.draw(&n, 42 - hw, y);
            if i == self.wbs.pnum {
                self.draw("STFDEAD0", x - hw, 35);
                self.draw("STFST01", 42 - hw, y);
            }
            for j in 0..4 {
                if self.playeringame[j] {
                    self.wi_num(82 + 40 * j as i32 + nw, y + 10, self.wi.dm[i][j], 2);
                }
            }
            self.wi_num(269 + nw, y + 10, self.wi.dmsum[i], 2);
        }
    }
}
