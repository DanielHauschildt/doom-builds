//! The intermission (spec chapter 10 section 5).
use crate::game::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Stage { #[default] Stats, Map, End }

#[derive(Clone, Copy, Default)]
struct Anim { kind: u8, period: i32, n: i32, x: i32, y: i32, data: i32, next: i32, ctr: i32 }

#[derive(Clone, Copy, Default)]
struct Row { ingame: bool, kills: i32, items: i32, secret: i32, time: i32, frags: [i32; 4] }

#[derive(Default)]
pub struct Inter {
    stage: Stage,
    hurry: bool,
    clock: i32,
    cnt: i32,
    pause: i32,
    step: i32,
    pointer: bool,
    // what was handed over; episode and maps count from 0
    episode: i32,
    last: i32,
    next: i32,
    didsecret: bool,
    maxkills: i32,
    maxitems: i32,
    maxsecret: i32,
    partime: i32,
    me: usize,
    rows: [Row; 4],
    // counters
    kills: [i32; 4],
    items: [i32; 4],
    secret: [i32; 4],
    frags: [i32; 4],
    time: i32,
    par: i32,
    dofrags: i32,
    dmfrags: [[i32; 4]; 4],
    dmtotals: [i32; 4],
    anims: Vec<Anim>,
}

const PARS1: [[i32; 9]; 3] = [
    [30, 75, 120, 90, 165, 180, 180, 30, 165],
    [90, 90, 90, 120, 90, 360, 240, 30, 170],
    [90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const PARS2: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150,
    300, 330, 420, 300, 180, 120, 30,
];
const NODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn anims(ep: i32) -> Vec<Anim> {
    let every = |v: &[(i32, i32)], last: i32| {
        v.iter()
            .enumerate()
            .map(|(i, &(x, y))| Anim { kind: 0, period: if i as i32 == last { 8 } else { 11 }, n: 3, x, y, ..Default::default() })
            .collect::<Vec<_>>()
    };
    match ep {
        0 => every(&[(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)], -1),
        1 => (0..9)
            .map(|i| Anim {
                kind: 1,
                period: 11,
                n: if i == 7 { 3 } else { 1 },
                x: if i == 7 { 192 } else { 128 },
                y: if i == 7 { 144 } else { 136 },
                data: (i + 1).min(8),
                ..Default::default()
            })
            .collect(),
        2 => every(&[(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)], 5),
        _ => Vec::new(),
    }
}

impl Game {
    pub fn wi_start(&mut self) {
        let me = self.consoleplayer;
        let (ep, map) = (self.episode, self.map);
        let par = if self.commercial() {
            match map {
                33 => -168538955,
                1..=32 => PARS2[map as usize - 1] * 35,
                _ => 0,
            }
        } else if (1..=3).contains(&ep) {
            PARS1[ep as usize - 1][map as usize - 1] * 35
        } else {
            PARS2[map as usize] * 35
        };
        let dofrags = self.wi.dofrags;
        let pointer = self.wi.pointer;
        let mut rows = [Row::default(); 4];
        for i in 0..4 {
            let p = &self.players[i];
            rows[i] = Row { ingame: self.ingame[i], kills: p.killcount, items: p.itemcount, secret: p.secretcount, time: self.leveltime, frags: p.frags };
        }
        self.wi = Inter {
            episode: ep - 1,
            last: map - 1,
            next: self.next_map,
            didsecret: self.players[me].didsecret,
            maxkills: self.totalkills.max(1),
            maxitems: self.totalitems.max(1),
            maxsecret: self.totalsecret.max(1),
            partime: par,
            me,
            rows,
            dofrags,
            pointer,
            pause: 35,
            step: 1,
            ..Default::default()
        };
        let w = &mut self.wi;
        if self.deathmatch != 0 {
        } else if self.netgame {
            for i in 0..4 {
                if rows[i].ingame {
                    w.dofrags += w.fragsum(i);
                }
            }
            w.dofrags = (w.dofrags != 0) as i32;
        } else {
            w.kills[0] = -1;
            w.items[0] = -1;
            w.secret[0] = -1;
            w.time = -1;
            w.par = -1;
        }
        self.wi_init_anims();
    }

    fn wi_init_anims(&mut self) {
        if self.commercial() || self.wi.episode > 2 {
            return;
        }
        self.wi.anims = anims(self.wi.episode);
        for i in 0..self.wi.anims.len() {
            let r = if self.wi.anims[i].kind == 0 { self.mrnd() % self.wi.anims[i].period } else { 0 };
            let a = &mut self.wi.anims[i];
            a.ctr = -1;
            a.next = self.wi.clock + 1 + r;
        }
    }
    fn wi_update_anims(&mut self) {
        let w = &mut self.wi;
        for (i, a) in w.anims.iter_mut().enumerate() {
            if w.clock != a.next {
                continue;
            }
            if a.kind == 0 {
                a.ctr += 1;
                if a.ctr >= a.n {
                    a.ctr = 0;
                }
                a.next = w.clock + a.period;
            } else if !(w.stage == Stage::Stats && i == 7) && w.next == a.data {
                a.ctr += 1;
                if a.ctr == a.n {
                    a.ctr -= 1;
                }
                a.next = w.clock + a.period;
            }
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.clock += 1;
        if self.wi.clock == 1 {
            self.start_music(if self.commercial() { MUS_DM2INT } else { MUS_INTER }, true);
        }
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            let p = &mut self.players[i];
            let b = p.cmd.buttons;
            if b & BT_ATTACK != 0 && !p.attackdown {
                self.wi.hurry = true;
            }
            p.attackdown = b & BT_ATTACK != 0;
            if b & BT_USE != 0 && !p.usedown {
                self.wi.hurry = true;
            }
            p.usedown = b & BT_USE != 0;
        }
        self.wi_update_anims();
        match self.wi.stage {
            Stage::Stats => {
                if self.deathmatch != 0 {
                    self.wi_deathmatch()
                } else if self.netgame {
                    self.wi_coop()
                } else {
                    self.wi_single()
                }
            }
            Stage::Map => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.hurry {
                    self.wi_end();
                } else {
                    self.wi.pointer = (self.wi.cnt & 31) < 20;
                }
            }
            Stage::End => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }
    fn wi_end(&mut self) {
        self.wi.stage = Stage::End;
        self.wi.hurry = false;
        self.wi.cnt = 10;
        // the pointer is always visible now
        self.wi.pointer = true;
    }
    fn wi_next_stage(&mut self) {
        if self.commercial() {
            self.wi_end();
        } else {
            self.wi.stage = Stage::Map;
            self.wi.hurry = false;
            self.wi.cnt = 140;
            self.wi_init_anims();
        }
    }
    fn wi_tick_sound(&mut self) {
        if self.wi.clock & 3 == 0 {
            self.sound_none(SFX_PISTOL);
        }
    }
    fn wi_pause(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 {
            self.wi.step += 1;
            self.wi.pause = 35;
        }
    }
    /// Goal of a percentage: 0 kills, 1 items, 2 secrets.
    fn wi_goal(&self, i: usize, k: usize) -> i32 {
        let w = &self.wi;
        match k {
            0 => w.rows[i].kills * 100 / w.maxkills,
            1 => w.rows[i].items * 100 / w.maxitems,
            _ => w.rows[i].secret * 100 / w.maxsecret,
        }
    }

    fn wi_single(&mut self) {
        let goals = [self.wi_goal(0, 0), self.wi_goal(0, 1), self.wi_goal(0, 2)];
        let me = self.wi.me;
        let goals = if me == 0 { goals } else { [self.wi_goal(me, 0), self.wi_goal(me, 1), self.wi_goal(me, 2)] };
        let (tg, pg) = (self.wi.rows[me].time / 35, self.wi.partime / 35);
        if self.wi.hurry && self.wi.step != 10 {
            let w = &mut self.wi;
            w.hurry = false;
            w.kills[0] = goals[0];
            w.items[0] = goals[1];
            w.secret[0] = goals[2];
            w.time = tg;
            w.par = pg;
            w.step = 10;
            self.sound_none(SFX_BAREXP);
        }
        match self.wi.step {
            s @ (2 | 4 | 6) => {
                let k = s as usize / 2 - 1;
                let w = &mut self.wi;
                let c = [&mut w.kills, &mut w.items, &mut w.secret].into_iter().nth(k).unwrap();
                c[0] += 2;
                let done = c[0] >= goals[k];
                if done {
                    c[0] = goals[k];
                }
                self.wi_tick_sound();
                if done {
                    self.sound_none(SFX_BAREXP);
                    self.wi.step += 1;
                }
            }
            8 => {
                self.wi_tick_sound();
                let w = &mut self.wi;
                w.time = (w.time + 3).min(tg);
                w.par += 3;
                if w.par >= pg {
                    w.par = pg;
                    if w.time >= tg {
                        w.step += 1;
                        self.sound_none(SFX_BAREXP);
                    }
                }
            }
            10 => {
                if self.wi.hurry {
                    self.sound_none(SFX_SGCOCK);
                    self.wi_next_stage();
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_coop(&mut self) {
        if self.wi.hurry && self.wi.step != 10 {
            self.wi.hurry = false;
            for i in 0..4 {
                if !self.ingame[i] {
                    continue;
                }
                self.wi.kills[i] = self.wi_goal(i, 0);
                self.wi.items[i] = self.wi_goal(i, 1);
                self.wi.secret[i] = self.wi_goal(i, 2);
                if self.wi.dofrags != 0 {
                    self.wi.frags[i] = self.wi.fragsum(i);
                }
            }
            self.sound_none(SFX_BAREXP);
            self.wi.step = 10;
        }
        match self.wi.step {
            s @ (2 | 4 | 6) => {
                self.wi_tick_sound();
                let k = s as usize / 2 - 1;
                let mut ticking = false;
                for i in 0..4 {
                    if !self.ingame[i] {
                        continue;
                    }
                    let goal = self.wi_goal(i, k);
                    let w = &mut self.wi;
                    let c = [&mut w.kills, &mut w.items, &mut w.secret].into_iter().nth(k).unwrap();
                    c[i] += 2;
                    if c[i] >= goal {
                        c[i] = goal;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.sound_none(SFX_BAREXP);
                    self.wi.step += if s == 6 && self.wi.dofrags == 0 { 3 } else { 1 };
                }
            }
            8 => {
                self.wi_tick_sound();
                let mut ticking = false;
                for i in 0..4 {
                    if !self.ingame[i] {
                        continue;
                    }
                    let goal = self.wi.fragsum(i);
                    self.wi.frags[i] += 1;
                    if self.wi.frags[i] >= goal {
                        self.wi.frags[i] = goal;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.sound_none(SFX_PLDETH);
                    self.wi.step += 1;
                }
            }
            10 => {
                if self.wi.hurry {
                    self.sound_none(SFX_SGCOCK);
                    self.wi_next_stage();
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_deathmatch(&mut self) {
        let ing = self.ingame;
        if self.wi.hurry && self.wi.step != 4 {
            let w = &mut self.wi;
            w.hurry = false;
            for i in 0..4 {
                if ing[i] {
                    for j in 0..4 {
                        if ing[j] {
                            w.dmfrags[i][j] = w.rows[i].frags[j];
                        }
                    }
                    w.dmtotals[i] = w.fragsum(i);
                }
            }
            w.step = 4;
            self.sound_none(SFX_BAREXP);
        }
        match self.wi.step {
            2 => {
                self.wi_tick_sound();
                let mut ticking = false;
                let w = &mut self.wi;
                for i in 0..4 {
                    if !ing[i] {
                        continue;
                    }
                    for j in 0..4 {
                        let goal = w.rows[i].frags[j];
                        if ing[j] && w.dmfrags[i][j] != goal {
                            let c = &mut w.dmfrags[i][j];
                            *c = (if goal < 0 { *c - 1 } else { *c + 1 }).clamp(-99, 99);
                            ticking = true;
                        }
                    }
                    w.dmtotals[i] = w.fragsum(i).clamp(-99, 99);
                }
                if !ticking {
                    self.sound_none(SFX_BAREXP);
                    self.wi.step += 1;
                }
            }
            4 => {
                if self.wi.hurry {
                    self.sound_none(SFX_SLOP);
                    self.wi_next_stage();
                }
            }
            _ => self.wi_pause(),
        }
    }

    // ---- drawing ----
    pub fn wi_drawer(&mut self) {
        let ep = self.wi.episode;
        let com = self.commercial();
        let bg = if com || ep > 2 || ep < 0 { "INTERPIC".to_string() } else { format!("WIMAP{}", ep) };
        self.draw_name(0, 0, &bg);
        let list: Vec<(i32, i32, String)> = self
            .wi
            .anims
            .iter()
            .enumerate()
            .filter(|(_, a)| a.ctr >= 0)
            .map(|(i, a)| (a.x, a.y, format!("WIA{}{:02}{:02}", ep, if ep == 1 && i == 8 { 4 } else { i }, a.ctr)))
            .collect();
        for (x, y, n) in list {
            self.draw_name(x, y, &n);
        }
        if self.wi.stage != Stage::Stats {
            self.wi_draw_map();
            return;
        }
        self.wi_draw_finished();
        if self.deathmatch != 0 {
            self.wi_draw_deathmatch();
        } else if self.netgame {
            self.wi_draw_coop();
        } else {
            self.wi_draw_single();
        }
    }

    fn wi_level_name(&self, map: i32) -> String {
        if self.commercial() { format!("CWILV{:02}", map) } else { format!("WILV{}{}", self.wi.episode, map) }
    }
    fn wi_center(&mut self, y: i32, name: &str) -> i32 {
        let p = self.pic(name);
        self.draw_pic((320 - p.width) / 2, y, &p);
        p.height
    }
    fn wi_draw_finished(&mut self) {
        let last = self.wi.last;
        if self.commercial() && last >= 32 {
            if last > 32 {
                crate::fatal("intermission after a map without a name");
            }
            self.wi_center(2, "WIF");
            return;
        }
        let n = self.wi_level_name(last);
        let h = self.wi_center(2, &n);
        self.wi_center(2 + 5 * h / 4, "WIF");
    }

    fn wi_fits(&mut self, x: i32, y: i32, name: &str) -> bool {
        let p = self.pic(name);
        let (l, t) = (x - p.left, y - p.top);
        l >= 0 && t >= 0 && l + p.width < 320 && t + p.height < 200
    }
    fn wi_draw_map(&mut self) {
        let (ep, next) = (self.wi.episode, self.wi.next);
        if !self.commercial() {
            if ep > 2 {
                self.wi_draw_entering();
                return;
            }
            let nodes = NODES[ep.max(0) as usize];
            let last = if self.wi.last == 8 { next - 1 } else { self.wi.last };
            let mut marks: Vec<usize> = (0..=last).map(|i| i as usize).collect();
            if self.wi.didsecret {
                marks.push(8);
            }
            for i in marks {
                let (x, y) = nodes[i];
                if self.wi_fits(x, y, "WISPLAT") {
                    self.draw_name(x, y, "WISPLAT");
                }
            }
            if self.wi.pointer {
                let (x, y) = nodes[next as usize];
                for n in ["WIURH0", "WIURH1"] {
                    if self.wi_fits(x, y, n) {
                        self.draw_name(x, y, n);
                        break;
                    }
                }
            }
        }
        if !self.commercial() || next != 30 {
            self.wi_draw_entering();
        }
    }
    fn wi_draw_entering(&mut self) {
        self.wi_center(2, "WIENTER");
        let n = self.wi_level_name(self.wi.next);
        let h = self.pic(&n).height;
        self.wi_center(2 + 5 * h / 4, &n);
    }

    /// Returns the left edge of the number.
    fn wi_num(&mut self, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let w = self.pic("WINUM0").width;
        if n == 1994 {
            return 0;
        }
        let neg = n < 0;
        let mut n = n.wrapping_abs();
        let mut digits = digits;
        if digits < 0 {
            digits = n.to_string().len() as i32;
        }
        let mut x = x;
        for _ in 0..digits {
            x -= w;
            self.draw_name(x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg {
            x -= 8;
            if let Some(p) = self.pic_opt("WIMINUS") {
                self.draw_pic(x, y, &p);
            }
        }
        x
    }
    fn wi_percent(&mut self, x: i32, y: i32, n: i32) {
        if n >= 0 {
            self.draw_name(x, y, "WIPCNT");
            self.wi_num(x, y, n, -1);
        }
    }
    fn wi_time(&mut self, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t > 3599 {
            let p = self.pic("WISUCKS");
            self.draw_pic(x - p.width, y, &p);
            return;
        }
        let colon = self.pic("WICOLON");
        let x = self.wi_num(x, y, t % 60, 2) - colon.width;
        self.draw_pic(x, y, &colon);
        if t / 60 != 0 {
            self.wi_num(x, y, t / 60, 2);
        }
    }

    fn wi_draw_single(&mut self) {
        let lh = 3 * self.pic("WINUM0").height / 2;
        let (k, i, s) = (self.wi.kills[0], self.wi.items[0], self.wi.secret[0]);
        self.draw_name(50, 50, "WIOSTK");
        self.wi_percent(270, 50, k);
        self.draw_name(50, 50 + lh, "WIOSTI");
        self.wi_percent(270, 50 + lh, i);
        self.draw_name(50, 50 + 2 * lh, "WISCRT2");
        self.wi_percent(270, 50 + 2 * lh, s);
        self.draw_name(16, 168, "WITIME");
        let (t, p) = (self.wi.time, self.wi.par);
        self.wi_time(144, 168, t);
        if self.wi.episode < 3 {
            self.draw_name(176, 168, "WIPAR");
            self.wi_time(304, 168, p);
        }
    }

    fn wi_draw_coop(&mut self) {
        let star = self.pic("STFST01");
        let frags = self.wi.dofrags != 0;
        let l = 32 + star.width / 2 + if frags { 0 } else { 32 };
        let ends = |g: &mut Game, x: i32, y: i32, n: &str| {
            let p = g.pic(n);
            g.draw_pic(x - p.width, y, &p);
        };
        ends(self, l + 64, 50, "WIOSTK");
        let it = if self.wad.find("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        ends(self, l + 128, 50, it);
        ends(self, l + 192, 50, "WIOSTS");
        if frags {
            ends(self, l + 256, 50, "WIFRGS");
        }
        let mut y = 50 + self.pic("WIOSTK").height;
        let pw = self.pic("WIPCNT").width;
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            let p = self.pic(&format!("STPB{}", i));
            self.draw_pic(l - p.width, y, &p);
            if i == self.wi.me {
                self.draw_pic(l - p.width, y, &star);
            }
            let (k, it, s, f) = (self.wi.kills[i], self.wi.items[i], self.wi.secret[i], self.wi.frags[i]);
            self.wi_percent(l + 64 - pw, y + 10, k);
            self.wi_percent(l + 128 - pw, y + 10, it);
            self.wi_percent(l + 192 - pw, y + 10, s);
            if frags {
                self.wi_num(l + 256, y + 10, f, -1);
            }
            y += 33;
        }
    }

    fn wi_draw_deathmatch(&mut self) {
        let p = self.pic("WIMSTT");
        self.draw_pic(269 - p.width / 2, 45, &p);
        self.draw_name(10, 100, "WIKILRS");
        self.draw_name(5, 50, "WIVCTMS");
        let w = self.pic("WINUM0").width;
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
            let p = self.pic(&format!("STPB{}", i));
            self.draw_pic(x - p.width / 2, 35, &p);
            self.draw_pic(42 - p.width / 2, y, &p);
            if i == self.wi.me {
                self.draw_name(x - p.width / 2, 35, "STFDEAD0");
                self.draw_name(42 - p.width / 2, y, "STFST01");
            }
        }
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            let y = 68 + 33 * i as i32 + 10;
            for j in 0..4 {
                if self.ingame[j] {
                    let v = self.wi.dmfrags[i][j];
                    self.wi_num(82 + 40 * j as i32 + w, y, v, 2);
                }
            }
            let v = self.wi.dmtotals[i];
            self.wi_num(269 + w, y, v, 2);
        }
    }
}

impl Inter {
    fn fragsum(&self, i: usize) -> i32 {
        let r = &self.rows[i];
        (0..4).filter(|&j| j != i && self.rows[j].ingame).map(|j| r.frags[j]).sum::<i32>() - r.frags[i]
    }
}
