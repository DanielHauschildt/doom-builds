//! Changing lights (chapter 08 §4).
use super::level::*;
use super::*;

fn wrap16(v: i32) -> i32 {
    v as i16 as i32
}

impl Game {
    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.lvl.sectors[sec].special = 0;
        let max = self.lvl.sectors[sec].lightlevel;
        let min = self.find_min_surrounding_light(sec, max) + 16;
        self.add_mover(Mover::Fire(FireFlicker { sector: sec, count: 4, maxlight: max, minlight: min }));
    }
    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.lvl.sectors[sec].special = 0;
        let max = self.lvl.sectors[sec].lightlevel;
        let min = self.find_min_surrounding_light(sec, max);
        let count = (self.p_random() & 64) + 1;
        self.add_mover(Mover::Flash(LightFlash { sector: sec, count, maxlight: max, minlight: min, maxtime: 64, mintime: 7 }));
    }
    pub fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let max = self.lvl.sectors[sec].lightlevel;
        let mut min = self.find_min_surrounding_light(sec, max);
        if min == max {
            min = 0;
        }
        self.lvl.sectors[sec].special = 0;
        let count = if in_sync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: sec, count, minlight: min, maxlight: max, darktime, brighttime: 5 }));
    }
    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let max = self.lvl.sectors[sec].lightlevel;
        let min = self.find_min_surrounding_light(sec, max);
        self.add_mover(Mover::Glow(Glow { sector: sec, minlight: min, maxlight: max, direction: -1 }));
        self.lvl.sectors[sec].special = 0;
    }

    pub fn t_light(&mut self, id: usize) {
        let Some(m) = self.lvl.movers[id].clone() else { return };
        let m = match m {
            Mover::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = &mut self.lvl.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight {
                        s.lightlevel = f.minlight;
                    } else {
                        s.lightlevel = wrap16(f.maxlight - amount);
                    }
                    f.count = 4;
                }
                Mover::Fire(f)
            }
            Mover::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.lvl.sectors[f.sector].lightlevel == f.maxlight {
                        self.lvl.sectors[f.sector].lightlevel = f.minlight;
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.lvl.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                Mover::Flash(f)
            }
            Mover::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = &mut self.lvl.sectors[f.sector];
                    if s.lightlevel == f.minlight {
                        s.lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        s.lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                Mover::Strobe(f)
            }
            Mover::Glow(mut g) => {
                let s = &mut self.lvl.sectors[g.sector];
                match g.direction {
                    -1 => {
                        s.lightlevel = wrap16(s.lightlevel - 8);
                        if s.lightlevel <= g.minlight {
                            s.lightlevel = wrap16(s.lightlevel + 8);
                            g.direction = 1;
                        }
                    }
                    1 => {
                        s.lightlevel = wrap16(s.lightlevel + 8);
                        if s.lightlevel >= g.maxlight {
                            s.lightlevel = wrap16(s.lightlevel - 8);
                            g.direction = -1;
                        }
                    }
                    _ => {}
                }
                Mover::Glow(g)
            }
            other => other,
        };
        self.lvl.movers[id] = Some(m);
    }

    /// §4.5
    pub fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for s in 0..self.lvl.sectors.len() {
            if self.lvl.sectors[s].tag != tag {
                continue;
            }
            if bright == 0 {
                for &li in self.lvl.sector_lines(s) {
                    if let Some(o) = self.get_next_sector(li, s) {
                        if self.lvl.sectors[o].lightlevel > bright {
                            bright = self.lvl.sectors[o].lightlevel;
                        }
                    }
                }
            }
            self.lvl.sectors[s].lightlevel = wrap16(bright);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in 0..self.lvl.sectors.len() {
            if self.lvl.sectors[s].tag != tag {
                continue;
            }
            let mut min = self.lvl.sectors[s].lightlevel;
            for &li in self.lvl.sector_lines(s) {
                if let Some(o) = self.get_next_sector(li, s) {
                    if self.lvl.sectors[o].lightlevel < min {
                        min = self.lvl.sectors[o].lightlevel;
                    }
                }
            }
            self.lvl.sectors[s].lightlevel = min;
        }
    }

    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.lvl.sectors[s].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(s, 35, false);
        }
    }
}
