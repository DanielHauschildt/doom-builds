//! The intermission: counting and timing (chapter 10 §5). The pictures are made by `draw`.
use super::sound::Org;
use super::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPl {
    pub inn: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub time: i32,
    pub frags: [i32; 4],
}

/// What the intermission is given (chapter 01 §6.2).
#[derive(Clone, Default, Debug)]
pub struct WmInfo {
    /// counted from 0
    pub epsd: i32,
    pub last: i32,
    pub next: i32,
    pub didsecret: bool,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPl; 4],
    pub share: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiPhase {
    #[default]
    Stats,
    Map,
    End,
}

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    /// 0 all the time, 2 depending on the level
    pub kind: u8,
    pub period: i32,
    pub pics: i32,
    pub x: i32,
    pub y: i32,
    pub data: i32,
    pub ctr: i32,
    pub next: i32,
}

#[derive(Clone, Default)]
pub struct Wi {
    pub phase: WiPhase,
    pub clock: i32,
    pub cnt: i32,
    pub hurry: bool,
    pub step: i32,
    pub pause: i32,
    pub kills: [i32; 4],
    pub items: [i32; 4],
    pub secrets: [i32; 4],
    pub frags: [i32; 4],
    pub painted: i32,
    pub time: i32,
    pub par: i32,
    pub dm: [[i32; 4]; 4],
    pub dmtotal: [i32; 4],
    pub dofrags: i32,
    pub pointer: bool,
    pub anims: Vec<Anim>,
}

const A1: [(i32, i32); 10] = [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)];
const A3: [(i32, i32); 6] = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)];

impl Game {
    fn wi_anims(&mut self) {
        let mut v = vec![];
        if !self.doom2() && self.wm.epsd <= 2 {
            let a = |kind, period, pics, (x, y): (i32, i32), data| Anim { kind, period, pics, x, y, data, ctr: -1, next: 0 };
            match self.wm.epsd {
                0 => v.extend(A1.iter().map(|&p| a(0, 11, 3, p, 0))),
                1 => {
                    v.extend((0..7).map(|i| a(2, 11, 1, (128, 136), i + 1)));
                    v.push(a(2, 11, 3, (192, 144), 8));
                    v.push(a(2, 11, 1, (128, 136), 8));
                }
                _ => v.extend(A3.iter().enumerate().map(|(i, &p)| a(0, if i == 5 { 8 } else { 11 }, 3, p, 0))),
            }
            for a in &mut v {
                a.next = self.wi.clock + 1 + if a.kind == 0 { self.mrandom() % a.period } else { 0 };
            }
        }
        self.wi.anims = v;
    }
    fn wi_update_anims(&mut self) {
        let w = &mut self.wi;
        for (i, a) in w.anims.iter_mut().enumerate() {
            if w.clock != a.next {
                continue;
            }
            if a.kind == 0 {
                a.ctr = (a.ctr + 1) % a.pics;
                a.next = w.clock + a.period;
            } else if !(w.phase == WiPhase::Stats && i == 7) && self.wm.next == a.data {
                a.ctr = (a.ctr + 1).min(a.pics - 1);
                a.next = w.clock + a.period;
            }
        }
    }

    pub fn wi_start(&mut self) {
        let w = &mut self.wi;
        w.phase = WiPhase::Stats;
        w.clock = 0;
        w.cnt = 0;
        w.hurry = false;
        w.step = 1;
        w.pause = 35;
        let v = if self.deathmatch != 0 || self.netgame { 0 } else { -1 };
        w.kills = [v; 4];
        w.items = [v; 4];
        w.secrets = [v; 4];
        w.frags = [0; 4];
        w.painted = v;
        w.time = v;
        w.par = v;
        w.dm = [[0; 4]; 4];
        w.dmtotal = [0; 4];
        if self.netgame && self.deathmatch == 0 {
            let sum: i32 = (0..4).filter(|&i| self.playeringame[i]).map(|i| self.wi_fragsum(i)).sum();
            self.wi.dofrags = (self.wi.dofrags + sum != 0) as i32;
        }
        self.wi_anims();
    }

    pub fn wi_fragsum(&self, n: usize) -> i32 {
        let f = &self.wm.plyr[n].frags;
        (0..4).filter(|&i| i != n && self.playeringame[i]).map(|i| f[i]).sum::<i32>() - f[n]
    }
    /// kills, items, secrets of a player in percent
    fn wi_goals(&self, n: usize) -> [i32; 3] {
        let p = &self.wm.plyr[n];
        let w = &self.wm;
        [p.kills * 100 / w.maxkills.max(1), p.items * 100 / w.maxitems.max(1), p.secrets * 100 / w.maxsecret.max(1)]
    }

    /// The wish to see the next phase; carries it out if there is one.
    fn wi_next_phase(&mut self) {
        self.wi.hurry = false;
        if self.doom2() || self.wi.phase != WiPhase::Stats {
            self.wi.phase = WiPhase::End;
            self.wi.cnt = 10;
        } else {
            self.wi.phase = WiPhase::Map;
            self.wi.cnt = 140;
            self.wi_anims();
        }
    }

    /// Adds up toward the goals; true if all are there.
    fn wi_count(&mut self, what: usize, multi: bool) -> bool {
        self.wi_pistol();
        let mut done = true;
        for i in 0..4 {
            let n = if multi { i } else { self.wm.pnum };
            if multi && !self.playeringame[i] {
                continue;
            }
            let goal = self.wi_goals(n)[what];
            let w = &mut self.wi;
            let c = &mut [&mut w.kills, &mut w.items, &mut w.secrets][what][if multi { i } else { 0 }];
            *c += 2;
            if *c >= goal {
                *c = goal;
            } else {
                done = false;
            }
            if !multi {
                break;
            }
        }
        done
    }
    fn wi_pistol(&mut self) {
        if self.wi.clock & 3 == 0 {
            self.sound(Org::None, sfx::PISTOL);
        }
    }
    fn wi_step_done(&mut self, done: bool) {
        if done {
            self.sound(Org::None, sfx::BAREXP);
            self.wi.step += 1;
        }
    }
    fn wi_pause(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 {
            self.wi.step += 1;
            self.wi.pause = 35;
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.clock += 1;
        if self.wi.clock == 1 {
            let n = if self.doom2() { "dm2int" } else { "inter" };
            self.music_by_name(n, true);
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            let (a, u) = (p.cmd.buttons & BT_ATTACK != 0, p.cmd.buttons & BT_USE != 0);
            if (a && !p.attackdown) || (u && !p.usedown) {
                self.wi.hurry = true;
            }
            p.attackdown = a;
            p.usedown = u;
        }
        self.wi_update_anims();
        match self.wi.phase {
            WiPhase::Stats if self.deathmatch != 0 => self.wi_deathmatch(),
            WiPhase::Stats if self.netgame => self.wi_coop(),
            WiPhase::Stats => self.wi_single(),
            WiPhase::Map => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.hurry {
                    self.wi_next_phase();
                    self.wi.pointer = true;
                } else {
                    self.wi.pointer = self.wi.cnt & 31 < 20;
                }
            }
            WiPhase::End => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_single(&mut self) {
        let me = self.wm.pnum;
        let (time, par) = (self.wm.plyr[me].time / 35, self.wm.partime / 35);
        if self.wi.hurry && self.wi.step != 12 {
            self.wi.hurry = false;
            let g = self.wi_goals(me);
            let w = &mut self.wi;
            (w.kills[0], w.items[0], w.secrets[0]) = (g[0], g[1], g[2]);
            w.painted = self.wm.share;
            w.time = time;
            w.par = par;
            self.sound(Org::None, sfx::BAREXP);
            self.wi.step = 12;
        }
        match self.wi.step {
            2 | 4 | 6 => {
                let d = self.wi_count(self.wi.step as usize / 2 - 1, false);
                self.wi_step_done(d);
            }
            8 => {
                self.wi_pistol();
                self.wi.painted = (self.wi.painted + 2).min(self.wm.share);
                self.wi_step_done(self.wi.painted >= self.wm.share);
            }
            10 => {
                self.wi_pistol();
                self.wi.time = (self.wi.time + 3).min(time);
                self.wi.par = (self.wi.par + 3).min(par);
                self.wi_step_done(self.wi.time >= time && self.wi.par >= par);
            }
            12 => {
                if self.wi.hurry {
                    self.sound(Org::None, sfx::SGCOCK);
                    self.wi_next_phase();
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_coop(&mut self) {
        if self.wi.hurry && self.wi.step != 10 {
            self.wi.hurry = false;
            for i in 0..4 {
                if self.playeringame[i] {
                    let g = self.wi_goals(i);
                    (self.wi.kills[i], self.wi.items[i], self.wi.secrets[i]) = (g[0], g[1], g[2]);
                    if self.wi.dofrags != 0 {
                        self.wi.frags[i] = self.wi_fragsum(i);
                    }
                }
            }
            self.sound(Org::None, sfx::BAREXP);
            self.wi.step = 10;
        }
        match self.wi.step {
            2 | 4 => {
                let d = self.wi_count(self.wi.step as usize / 2 - 1, true);
                self.wi_step_done(d);
            }
            6 => {
                if self.wi_count(2, true) {
                    self.sound(Org::None, sfx::BAREXP);
                    self.wi.step += if self.wi.dofrags != 0 { 1 } else { 3 };
                }
            }
            8 => {
                self.wi_pistol();
                let mut done = true;
                for i in 0..4 {
                    if self.playeringame[i] {
                        let goal = self.wi_fragsum(i);
                        self.wi.frags[i] += 1;
                        if self.wi.frags[i] >= goal {
                            self.wi.frags[i] = goal;
                        } else {
                            done = false;
                        }
                    }
                }
                if done {
                    self.sound(Org::None, sfx::PLDETH);
                    self.wi.step += 1;
                }
            }
            10 => {
                if self.wi.hurry {
                    self.sound(Org::None, sfx::SGCOCK);
                    self.wi_next_phase();
                }
            }
            _ => self.wi_pause(),
        }
    }

    fn wi_deathmatch(&mut self) {
        if self.wi.hurry && self.wi.step != 4 {
            self.wi.hurry = false;
            for i in 0..4 {
                if self.playeringame[i] {
                    for j in 0..4 {
                        if self.playeringame[j] {
                            self.wi.dm[i][j] = self.wm.plyr[i].frags[j];
                        }
                    }
                    self.wi.dmtotal[i] = self.wi_fragsum(i);
                }
            }
            self.sound(Org::None, sfx::BAREXP);
            self.wi.step = 4;
        }
        match self.wi.step {
            2 => {
                self.wi_pistol();
                let mut done = true;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    for j in 0..4 {
                        let goal = self.wm.plyr[i].frags[j];
                        if self.playeringame[j] && self.wi.dm[i][j] != goal {
                            let d = if goal < 0 { -1 } else { 1 };
                            self.wi.dm[i][j] = (self.wi.dm[i][j] + d).clamp(-99, 99);
                            done = false;
                        }
                    }
                    self.wi.dmtotal[i] = self.wi_fragsum(i).clamp(-99, 99);
                }
                self.wi_step_done(done);
            }
            4 => {
                if self.wi.hurry {
                    // the sound of this step is `slop`, which the variant never plays
                    self.wi_next_phase();
                }
            }
            _ => self.wi_pause(),
        }
    }
}
