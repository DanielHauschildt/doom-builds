//! Changing lights (chapter 08 §4).
use super::defs::*;
use super::Game;

pub const STROBEBRIGHT: i32 = 5;
pub const GLOWSPEED: i32 = 8;

impl Game {
    pub(crate) fn t_fire_flicker(&mut self, ti: usize, mut f: FireFlicker) {
        f.count -= 1;
        if f.count == 0 {
            let amount = (self.p_random() & 3) * 16;
            let s = &mut self.lvl.sectors[f.sector];
            if s.lightlevel - amount < f.minlight {
                s.lightlevel = f.minlight;
            } else {
                s.lightlevel = f.maxlight - amount;
            }
            f.count = 4;
        }
        self.put_thinker(ti, Thinker::Fire(f));
    }

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.lvl.sectors[sec].special = 0;
        let light = self.lvl.sectors[sec].lightlevel;
        let f = FireFlicker {
            sector: sec,
            maxlight: light,
            minlight: self.find_min_surrounding_light(sec, light) + 16,
            count: 4,
        };
        self.add_thinker(Thinker::Fire(f));
    }

    pub(crate) fn t_light_flash(&mut self, ti: usize, mut f: LightFlash) {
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
        self.put_thinker(ti, Thinker::Flash(f));
    }

    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.lvl.sectors[sec].special = 0;
        let light = self.lvl.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, light);
        let count = (self.p_random() & 64) + 1;
        let f = LightFlash { sector: sec, maxlight: light, minlight, maxtime: 64, mintime: 7, count };
        self.add_thinker(Thinker::Flash(f));
    }

    pub(crate) fn t_strobe_flash(&mut self, ti: usize, mut f: Strobe) {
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
        self.put_thinker(ti, Thinker::Strobe(f));
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let light = self.lvl.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, light);
        if minlight == light {
            minlight = 0;
        }
        self.lvl.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        let f = Strobe { sector: sec, count, minlight, maxlight: light, darktime: fast_or_slow, brighttime: STROBEBRIGHT };
        self.add_thinker(Thinker::Strobe(f));
    }

    /// Special 17 of a line.
    pub fn ev_start_light_strobing(&mut self, line: usize) {
        let tag = self.lvl.lines[line].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.sector_busy(s) {
                continue;
            }
            self.spawn_strobe_flash(s, super::spec::SLOWDARK, false);
        }
    }

    /// Special 104.
    pub fn ev_turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.lvl.lines[line].tag;
        for s in 0..self.lvl.numsectors {
            if self.lvl.sectors[s].tag != tag {
                continue;
            }
            let mut min = self.lvl.sectors[s].lightlevel;
            for i in 0..self.lvl.sectors[s].linecount {
                let l = self.lvl.sector_line(s, i);
                if let Some(t) = self.get_next_sector(l, s) {
                    if self.lvl.sectors[t].lightlevel < min {
                        min = self.lvl.sectors[t].lightlevel;
                    }
                }
            }
            self.lvl.sectors[s].lightlevel = min;
        }
    }

    /// Specials 12, 13, 35, 79 to 81, 138, 139. `bright` 0 means the brightest neighbor.
    pub fn ev_light_turn_on(&mut self, line: usize, bright: i32) {
        let tag = self.lvl.lines[line].tag;
        let mut bright = bright;
        for s in 0..self.lvl.numsectors {
            if self.lvl.sectors[s].tag != tag {
                continue;
            }
            if bright == 0 {
                for i in 0..self.lvl.sectors[s].linecount {
                    let l = self.lvl.sector_line(s, i);
                    if let Some(t) = self.get_next_sector(l, s) {
                        if self.lvl.sectors[t].lightlevel > bright {
                            bright = self.lvl.sectors[t].lightlevel;
                        }
                    }
                }
            }
            self.lvl.sectors[s].lightlevel = bright;
        }
    }

    pub(crate) fn t_glow(&mut self, ti: usize, mut g: Glow) {
        let s = &mut self.lvl.sectors[g.sector];
        match g.direction {
            -1 => {
                s.lightlevel -= GLOWSPEED;
                if s.lightlevel <= g.minlight {
                    s.lightlevel += GLOWSPEED;
                    g.direction = 1;
                }
            }
            1 => {
                s.lightlevel += GLOWSPEED;
                if s.lightlevel >= g.maxlight {
                    s.lightlevel -= GLOWSPEED;
                    g.direction = -1;
                }
            }
            _ => {}
        }
        self.put_thinker(ti, Thinker::Glow(g));
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let light = self.lvl.sectors[sec].lightlevel;
        let g = Glow { sector: sec, minlight: self.find_min_surrounding_light(sec, light), maxlight: light, direction: -1 };
        self.add_thinker(Thinker::Glow(g));
        self.lvl.sectors[sec].special = 0;
    }
}
