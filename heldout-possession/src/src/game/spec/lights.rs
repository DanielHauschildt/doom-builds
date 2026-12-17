//! Lights (ch08 §4). Light levels are 16-bit signed numbers.
use super::*;

pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

#[inline]
fn set_light(w: &mut World, sec: usize, v: i32) {
    w.level.sectors[sec].lightlevel = v as i16 as i32;
}
#[inline]
fn light(w: &World, sec: usize) -> i32 {
    w.level.sectors[sec].lightlevel
}

pub fn t_fire_flicker(w: &mut World, idx: usize, mut f: FireFlicker) {
    f.count = f.count.wrapping_sub(1);
    if f.count == 0 {
        let amount = (w.p_random() & 3) * 16;
        if light(w, f.sector) - amount < f.minlight {
            set_light(w, f.sector, f.minlight);
        } else {
            set_light(w, f.sector, f.maxlight - amount);
        }
        f.count = 4;
    }
    store(w, idx, Thinker::Fire(f));
}

pub fn spawn_fire_flicker(w: &mut World, sec: usize) {
    w.level.sectors[sec].special = 0;
    let l = light(w, sec);
    let f = FireFlicker { sector: sec, maxlight: l, minlight: find_min_surrounding_light(w, sec, l) + 16, count: 4 };
    w.add_thinker(Thinker::Fire(f));
}

pub fn t_light_flash(w: &mut World, idx: usize, mut f: LightFlash) {
    f.count = f.count.wrapping_sub(1);
    if f.count == 0 {
        if light(w, f.sector) == f.maxlight {
            set_light(w, f.sector, f.minlight);
            f.count = (w.p_random() & f.mintime) + 1;
        } else {
            set_light(w, f.sector, f.maxlight);
            f.count = (w.p_random() & f.maxtime) + 1;
        }
    }
    store(w, idx, Thinker::Flash(f));
}

pub fn spawn_light_flash(w: &mut World, sec: usize) {
    w.level.sectors[sec].special = 0;
    let l = light(w, sec);
    let mut f = LightFlash { sector: sec, maxlight: l, minlight: find_min_surrounding_light(w, sec, l), maxtime: 64, mintime: 7, count: 0 };
    f.count = (w.p_random() & f.maxtime) + 1;
    w.add_thinker(Thinker::Flash(f));
}

pub fn t_strobe_flash(w: &mut World, idx: usize, mut s: Strobe) {
    s.count = s.count.wrapping_sub(1);
    if s.count == 0 {
        if light(w, s.sector) == s.minlight {
            set_light(w, s.sector, s.maxlight);
            s.count = s.brighttime;
        } else {
            set_light(w, s.sector, s.minlight);
            s.count = s.darktime;
        }
    }
    store(w, idx, Thinker::Strobe(s));
}

pub fn spawn_strobe_flash(w: &mut World, sec: usize, fast_or_slow: i32, in_sync: bool) {
    let l = light(w, sec);
    let mut s = Strobe {
        sector: sec,
        darktime: fast_or_slow,
        brighttime: STROBEBRIGHT,
        maxlight: l,
        minlight: find_min_surrounding_light(w, sec, l),
        count: 0,
    };
    if s.minlight == s.maxlight {
        s.minlight = 0;
    }
    w.level.sectors[sec].special = 0;
    s.count = if !in_sync { (w.p_random() & 7) + 1 } else { 1 };
    w.add_thinker(Thinker::Strobe(s));
}

pub fn t_glow(w: &mut World, idx: usize, mut g: Glow) {
    let sec = g.sector;
    match g.direction {
        -1 => {
            set_light(w, sec, light(w, sec) - GLOWSPEED);
            if light(w, sec) <= g.minlight {
                set_light(w, sec, light(w, sec) + GLOWSPEED);
                g.direction = 1;
            }
        }
        1 => {
            set_light(w, sec, light(w, sec) + GLOWSPEED);
            if light(w, sec) >= g.maxlight {
                set_light(w, sec, light(w, sec) - GLOWSPEED);
                g.direction = -1;
            }
        }
        _ => {}
    }
    store(w, idx, Thinker::Glow(g));
}

pub fn spawn_glowing_light(w: &mut World, sec: usize) {
    let l = light(w, sec);
    let g = Glow { sector: sec, minlight: find_min_surrounding_light(w, sec, l), maxlight: l, direction: -1 };
    w.add_thinker(Thinker::Glow(g));
    w.level.sectors[sec].special = 0;
}

/// Slow strobe (17).
pub fn ev_start_light_strobing(w: &mut World, line: usize) {
    let mut secnum = -1;
    loop {
        secnum = find_sector_from_line_tag(w, line, secnum);
        if secnum < 0 {
            break;
        }
        let sec = secnum as usize;
        if w.level.sectors[sec].specialdata.is_some() {
            continue;
        }
        spawn_strobe_flash(w, sec, SLOWDARK, false);
    }
}

/// Like the darkest neighbor (104).
pub fn ev_turn_tag_lights_off(w: &mut World, line: usize) {
    for sec in tagged_sectors(w, line) {
        let mut min = light(w, sec);
        for &li in w.level.sector_lines(sec) {
            if let Some(t) = get_next_sector(w, li, sec) {
                if w.level.sectors[t].lightlevel < min {
                    min = w.level.sectors[t].lightlevel;
                }
            }
        }
        set_light(w, sec, min);
    }
}

/// Fixed light, or like the brightest neighbor with `bright` 0 (12, 13, 35, 79, 80, 81, 138, 139).
pub fn ev_light_turn_on(w: &mut World, line: usize, bright: i32) {
    let mut bright = bright;
    for sec in tagged_sectors(w, line) {
        if bright == 0 {
            for &li in w.level.sector_lines(sec) {
                if let Some(t) = get_next_sector(w, li, sec) {
                    if w.level.sectors[t].lightlevel > bright {
                        bright = w.level.sectors[t].lightlevel;
                    }
                }
            }
        }
        set_light(w, sec, bright);
    }
}
