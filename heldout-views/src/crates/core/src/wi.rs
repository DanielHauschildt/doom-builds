//! Chapter 10 §5: the intermission's numbers. Drawing is in the render crate.
use crate::sound::Src;
use crate::tables::*;
use crate::*;

#[derive(Clone, Copy, Default)]
pub struct Stats { pub here: bool, pub kills: i32, pub items: i32, pub secrets: i32, pub time: i32, pub frags: [i32; 4] }
#[derive(Clone, Copy)]
pub struct Anim { /// picture shown, −1: invisible
 pub pic: i32, next: i32, pub pics: i32, period: i32, pub x: i32, pub y: i32 }
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum WiPhase { #[default] Stats, Map, End }
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Table { #[default] Single, Coop, Deathmatch }
#[derive(Default)]
pub struct Wi {
    pub phase: WiPhase,
    pub table: Table,
    /// episode, completed and next map, counted from 0
    pub epsd: i32, pub last: i32, pub next: i32,
    pub didsecret: bool,
    max: [i32; 3],
    pub par: i32,
    pub plr: [Stats; 4],
    pub me: usize,
    clock: i32,
    count: i32,
    hurry: bool,
    pub state: i32,
    pause: i32,
    /// kills, items, secrets in percent
    pub shown: [[i32; 3]; 4],
    pub time: i32, pub partime: i32,
    pub frags: [i32; 4],
    pub dofrags: bool,
    pub dm: [[i32; 4]; 4], pub dm_total: [i32; 4],
    pub pointer: bool,
    pub anims: Vec<Anim>,
}
const EP1: [(i32, i32); 10] = [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)];
const EP3: [(i32, i32); 6] = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)];

impl Wi {
    fn frag_sum(&self, i: usize) -> i32 {
        (0..4).map(|k| if !self.plr[k].here && k != i { 0 } else if k == i { -self.plr[i].frags[i] } else { self.plr[i].frags[k] }).sum()
    }
    fn goal(&self, i: usize, k: usize) -> i32 {
        let p = &self.plr[i];
        [p.kills, p.items, p.secrets][k] * 100 / self.max[k]
    }
}
impl Game {
    pub fn wi_start(&mut self, last: i32, par: i32) {
        let secret = self.players[self.localplayer].didsecret;
        let plr = std::array::from_fn(|i| {
            let p = &self.players[i];
            Stats { here: self.ingame[i], kills: p.kills, items: p.items, secrets: p.secrets, time: self.leveltime, frags: p.frags }
        });
        let mut epsd = self.episode - 1;
        if self.version < Version::Ultimate && epsd > 2 {
            epsd -= 3;
        }
        let one = |n: i32| if n == 0 { 1 } else { n };
        let (pointer, dofrags) = (self.wi.pointer, self.wi.dofrags);
        self.wi = Wi {
            epsd, last: last - 1, next: self.next_map - 1, didsecret: secret, max: [one(self.totalkills), one(self.totalitems), one(self.totalsecret)], par, plr,
            me: self.localplayer, state: 1, pause: 35, pointer, dofrags, ..Default::default()
        };
        let w = &mut self.wi;
        if self.deathmatch != 0 {
            w.table = Table::Deathmatch;
        } else if self.netgame {
            w.table = Table::Coop;
            let sum = w.dofrags as i32 + (0..4).filter(|&i| w.plr[i].here).map(|i| w.frag_sum(i)).sum::<i32>();
            w.dofrags = sum != 0;
        } else {
            w.shown = [[-1; 3]; 4];
            w.time = -1;
            w.partime = -1;
        }
        self.setup_anims();
    }
    fn setup_anims(&mut self) {
        let clock = self.wi.clock;
        let mut v = Vec::new();
        if !self.doom2() {
            match self.wi.epsd {
                0 => {
                    for (x, y) in EP1 {
                        v.push(Anim { pic: -1, next: clock + 1 + self.display_draw() % 11, pics: 3, period: 11, x, y });
                    }
                }
                1 => {
                    for i in 0..9 {
                        let (x, y) = if i == 7 { (192, 144) } else { (128, 136) };
                        v.push(Anim { pic: -1, next: clock + 1, pics: if i == 7 { 3 } else { 1 }, period: 11, x, y });
                    }
                }
                2 => {
                    for (i, (x, y)) in EP3.into_iter().enumerate() {
                        let period = if i == 5 { 8 } else { 11 };
                        v.push(Anim { pic: -1, next: clock + 1 + self.display_draw() % period, pics: 3, period, x, y });
                    }
                }
                _ => {}
            }
        }
        self.wi.anims = v;
    }
    fn tick_anims(&mut self) {
        let w = &mut self.wi;
        for (i, a) in w.anims.iter_mut().enumerate() {
            if a.next != w.clock {
                continue;
            }
            if w.epsd == 1 {
                let map = if i < 7 { i as i32 + 1 } else { 8 };
                if (w.phase == WiPhase::Stats && i == 7) || w.next != map {
                    continue;
                }
                a.pic = (a.pic + 1).min(a.pics - 1);
            } else {
                a.pic = (a.pic + 1) % a.pics;
            }
            a.next = w.clock + a.period;
        }
    }
    fn wi_phase(&mut self, p: WiPhase) {
        self.wi.phase = p;
        self.wi.hurry = false;
        if p == WiPhase::Map {
            self.wi.count = 140;
            self.setup_anims();
        } else {
            self.wi.count = 10;
        }
    }
    fn after_stats(&mut self, s: i32) {
        self.sound(Src::None, s);
        self.wi_phase(if self.doom2() { WiPhase::End } else { WiPhase::Map });
    }
    fn wi_pistol(&mut self) {
        if self.wi.clock & 3 == 0 {
            self.sound(Src::None, SFX_PISTOL);
        }
    }
    pub fn wi_tick(&mut self) {
        self.wi.clock += 1;
        if self.wi.clock == 1 {
            self.music(if self.doom2() { MUS_DM2INT } else { MUS_INTER }, true);
        }
        for i in 0..4 {
            if self.ingame[i] {
                let p = &mut self.players[i];
                let (fire, usex) = (p.cmd.buttons & BT_ATTACK != 0, p.cmd.buttons & BT_USE != 0);
                if fire && !p.attackdown || usex && !p.usedown {
                    self.wi.hurry = true;
                }
                p.attackdown = fire;
                p.usedown = usex;
            }
        }
        self.tick_anims();
        match self.wi.phase {
            WiPhase::Stats => match self.wi.table {
                Table::Single => self.wi_single(),
                Table::Coop => self.wi_coop(),
                Table::Deathmatch => self.wi_deathmatch(),
            },
            WiPhase::Map => {
                self.wi.count -= 1;
                if self.wi.count == 0 || self.wi.hurry {
                    self.wi_phase(WiPhase::End);
                } else {
                    self.wi.pointer = self.wi.count & 31 < 20;
                }
            }
            WiPhase::End => {
                self.wi.count -= 1;
                if self.wi.count == 0 {
                    self.world_done();
                }
            }
        }
    }
    fn wi_pause(&mut self) {
        if self.wi.state & 1 != 0 {
            self.wi.pause -= 1;
            if self.wi.pause == 0 {
                self.wi.state += 1;
                self.wi.pause = 35;
            }
        }
    }
    fn wi_single(&mut self) {
        let me = self.wi.me;
        let (t, p) = (self.wi.plr[me].time / 35, self.wi.par / 35);
        if self.wi.hurry && self.wi.state != 10 {
            self.wi.hurry = false;
            for k in 0..3 {
                self.wi.shown[0][k] = self.wi.goal(me, k);
            }
            self.wi.time = t;
            self.wi.partime = p;
            self.sound(Src::None, SFX_BAREXP);
            self.wi.state = 10;
        }
        match self.wi.state {
            s @ (2 | 4 | 6) => {
                let k = s as usize / 2 - 1;
                self.wi.shown[0][k] += 2;
                self.wi_pistol();
                let g = self.wi.goal(me, k);
                if self.wi.shown[0][k] >= g {
                    self.wi.shown[0][k] = g;
                    self.sound(Src::None, SFX_BAREXP);
                    self.wi.state += 1;
                }
            }
            8 => {
                self.wi_pistol();
                self.wi.time = (self.wi.time + 3).min(t);
                self.wi.partime = (self.wi.partime + 3).min(p);
                if self.wi.time == t && self.wi.partime == p {
                    self.sound(Src::None, SFX_BAREXP);
                    self.wi.state += 1;
                }
            }
            10 => {
                if self.wi.hurry {
                    self.after_stats(SFX_SGCOCK);
                }
            }
            _ => self.wi_pause(),
        }
    }
    fn wi_coop(&mut self) {
        let here: Vec<usize> = (0..4).filter(|&i| self.wi.plr[i].here).collect();
        if self.wi.hurry && self.wi.state != 10 {
            self.wi.hurry = false;
            for &i in &here {
                for k in 0..3 {
                    self.wi.shown[i][k] = self.wi.goal(i, k);
                }
                if self.wi.dofrags {
                    self.wi.frags[i] = self.wi.frag_sum(i);
                }
            }
            self.sound(Src::None, SFX_BAREXP);
            self.wi.state = 10;
        }
        match self.wi.state {
            s @ (2 | 4 | 6) => {
                let k = s as usize / 2 - 1;
                self.wi_pistol();
                let mut still = false;
                for &i in &here {
                    let g = self.wi.goal(i, k);
                    let v = &mut self.wi.shown[i][k];
                    *v += 2;
                    if *v >= g { *v = g } else { still = true }
                }
                if !still {
                    self.sound(Src::None, SFX_BAREXP);
                    self.wi.state += if s == 6 && !self.wi.dofrags { 3 } else { 1 };
                }
            }
            8 => {
                self.wi_pistol();
                let mut still = false;
                for &i in &here {
                    let g = self.wi.frag_sum(i);
                    let v = &mut self.wi.frags[i];
                    *v += 1;
                    if *v >= g { *v = g } else { still = true }
                }
                if !still {
                    self.sound(Src::None, SFX_PLDETH);
                    self.wi.state += 1;
                }
            }
            10 => {
                if self.wi.hurry {
                    self.after_stats(SFX_SGCOCK);
                }
            }
            _ => self.wi_pause(),
        }
    }
    fn wi_deathmatch(&mut self) {
        let here: Vec<usize> = (0..4).filter(|&i| self.wi.plr[i].here).collect();
        if self.wi.hurry && self.wi.state != 4 {
            self.wi.hurry = false;
            for &i in &here {
                for &j in &here {
                    self.wi.dm[i][j] = self.wi.plr[i].frags[j];
                }
                self.wi.dm_total[i] = self.wi.frag_sum(i);
            }
            self.sound(Src::None, SFX_BAREXP);
            self.wi.state = 4;
        }
        match self.wi.state {
            2 => {
                self.wi_pistol();
                let mut still = false;
                for &i in &here {
                    for &j in &here {
                        let g = self.wi.plr[i].frags[j];
                        let v = &mut self.wi.dm[i][j];
                        if *v != g {
                            *v = (*v + if g < 0 { -1 } else { 1 }).clamp(-99, 99);
                            still = true;
                        }
                    }
                    self.wi.dm_total[i] = self.wi.frag_sum(i).clamp(-99, 99);
                }
                if !still {
                    self.sound(Src::None, SFX_BAREXP);
                    self.wi.state += 1;
                }
            }
            4 => {
                if self.wi.hurry {
                    self.after_stats(SFX_SLOP);
                }
            }
            _ => self.wi_pause(),
        }
    }
}
