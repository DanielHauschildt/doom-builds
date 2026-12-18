//! Changing lights (chapter 08 §4).
use super::*;

#[derive(Clone, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Debug)]
pub struct FireFlicker { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

fn wrap16(v: i32) -> i32 { v as i16 as i32 }

impl Game {
    pub fn t_light(&mut self, idx: usize) {
        let mut m = self.level.movers[idx].take().unwrap();
        match &mut m {
            Mover::Flash(f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = &mut self.level.m.sectors[f.sector];
                    if s.lightlevel == f.maxlight {
                        s.lightlevel = f.minlight;
                        f.count = (self.rng.p() & f.mintime) + 1;
                    } else {
                        s.lightlevel = f.maxlight;
                        f.count = (self.rng.p() & f.maxtime) + 1;
                    }
                }
            }
            Mover::Strobe(f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = &mut self.level.m.sectors[f.sector];
                    if s.lightlevel == f.minlight { s.lightlevel = f.maxlight; f.count = f.brighttime; }
                    else { s.lightlevel = f.minlight; f.count = f.darktime; }
                }
            }
            Mover::Glow(g) => {
                let s = &mut self.level.m.sectors[g.sector];
                if g.direction == -1 {
                    s.lightlevel = wrap16(s.lightlevel - 8);
                    if s.lightlevel <= g.minlight { s.lightlevel += 8; g.direction = 1; }
                } else if g.direction == 1 {
                    s.lightlevel = wrap16(s.lightlevel + 8);
                    if s.lightlevel >= g.maxlight { s.lightlevel -= 8; g.direction = -1; }
                }
            }
            Mover::Fire(f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.rng.p() & 3) * 16;
                    let s = &mut self.level.m.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight { s.lightlevel = f.minlight; } else { s.lightlevel = f.maxlight - amount; }
                    f.count = 4;
                }
            }
            _ => {}
        }
        self.level.movers[idx] = Some(m);
    }

    pub fn spawn_light_flash(&mut self, s: usize) {
        self.level.m.sectors[s].special = 0;
        let maxlight = self.level.m.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight);
        let count = (self.rng.p() & 64) + 1;
        self.add_mover(Mover::Flash(LightFlash { sector: s, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    pub fn spawn_strobe_flash(&mut self, s: usize, darktime: i32, insync: bool) {
        let maxlight = self.level.m.sectors[s].lightlevel;
        let mut minlight = self.find_min_surrounding_light(s, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.level.m.sectors[s].special = 0;
        let count = if !insync { (self.rng.p() & 7) + 1 } else { 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: s, count, minlight, maxlight, darktime, brighttime: 5 }));
    }

    pub fn spawn_glowing_light(&mut self, s: usize) {
        let maxlight = self.level.m.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight);
        self.add_mover(Mover::Glow(Glow { sector: s, minlight, maxlight, direction: -1 }));
        self.level.m.sectors[s].special = 0;
    }

    pub fn spawn_fire_flicker(&mut self, s: usize) {
        self.level.m.sectors[s].special = 0;
        let maxlight = self.level.m.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight) + 16;
        self.add_mover(Mover::Fire(FireFlicker { sector: s, count: 4, maxlight, minlight }));
    }

    pub fn ev_start_light_strobing(&mut self, li: usize) {
        let tag = self.level.m.lines[li].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            if self.level.m.sectors[secnum as usize].specialdata.is_some() { continue; }
            self.spawn_strobe_flash(secnum as usize, 35, false);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, li: usize) {
        let tag = self.level.m.lines[li].tag;
        for s in 0..self.level.m.numsectors {
            if self.level.m.sectors[s].tag != tag { continue; }
            let mut min = self.level.m.sectors[s].lightlevel;
            for &l in self.level.m.sector_lines(s) {
                if let Some(o) = self.next_sector(l, s) {
                    if self.level.m.sectors[o].lightlevel < min { min = self.level.m.sectors[o].lightlevel; }
                }
            }
            self.level.m.sectors[s].lightlevel = min;
        }
    }

    pub fn ev_light_turn_on(&mut self, li: usize, mut bright: i32) {
        let tag = self.level.m.lines[li].tag;
        for s in 0..self.level.m.numsectors {
            if self.level.m.sectors[s].tag != tag { continue; }
            if bright == 0 {
                for &l in self.level.m.sector_lines(s) {
                    if let Some(o) = self.next_sector(l, s) {
                        if self.level.m.sectors[o].lightlevel > bright { bright = self.level.m.sectors[o].lightlevel; }
                    }
                }
            }
            self.level.m.sectors[s].lightlevel = bright;
        }
    }
}
