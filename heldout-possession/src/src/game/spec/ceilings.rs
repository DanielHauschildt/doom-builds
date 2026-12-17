//! Ceilings (ch08 §7).
use super::*;

pub const CEIL_LOWER_TO_FLOOR: i32 = 0;
pub const CEIL_RAISE_TO_HIGHEST: i32 = 1;
pub const CEIL_LOWER_AND_CRUSH: i32 = 2;
pub const CEIL_CRUSH_AND_RAISE: i32 = 3;
pub const CEIL_FAST_CRUSH_AND_RAISE: i32 = 4;
pub const CEIL_SILENT_CRUSH_AND_RAISE: i32 = 5;

pub const CEILSPEED: Fixed = FRACUNIT;

/// A ceiling's turn (§7.2).
pub fn t_move_ceiling(w: &mut World, idx: usize, mut c: Ceiling) {
    let sec = c.sector;
    match c.direction {
        1 => {
            let res = move_plane(w, sec, c.speed, c.topheight, 0, true, c.direction);
            if w.leveltime & 7 == 0 && c.typ != CEIL_SILENT_CRUSH_AND_RAISE {
                w.start_sound_sector(sec, SFX_STNMOV);
            }
            if res == MoveResult::PastDest {
                match c.typ {
                    CEIL_RAISE_TO_HIGHEST => {
                        if remove_active_ceiling(w, idx) {
                            return;
                        }
                    }
                    CEIL_SILENT_CRUSH_AND_RAISE => {
                        w.start_sound_sector(sec, SFX_PSTOP);
                        c.direction = -1;
                    }
                    CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => c.direction = -1,
                    _ => {}
                }
            }
        }
        -1 => {
            let res = move_plane(w, sec, c.speed, c.bottomheight, c.crush, true, c.direction);
            if w.leveltime & 7 == 0 && c.typ != CEIL_SILENT_CRUSH_AND_RAISE {
                w.start_sound_sector(sec, SFX_STNMOV);
            }
            if res == MoveResult::PastDest {
                match c.typ {
                    CEIL_SILENT_CRUSH_AND_RAISE => {
                        w.start_sound_sector(sec, SFX_PSTOP);
                        c.speed = CEILSPEED;
                        c.direction = 1;
                    }
                    CEIL_CRUSH_AND_RAISE => {
                        c.speed = CEILSPEED;
                        c.direction = 1;
                    }
                    CEIL_FAST_CRUSH_AND_RAISE => c.direction = 1,
                    CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                        if remove_active_ceiling(w, idx) {
                            return;
                        }
                    }
                    _ => {}
                }
            } else if res == MoveResult::Crushed {
                match c.typ {
                    CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH => c.speed = CEILSPEED / 8,
                    _ => {}
                }
            }
        }
        _ => {}
    }
    store(w, idx, Thinker::Ceiling(c));
}

/// Ends a listed ceiling. Returns false if it isn't listed (then it stays).
fn remove_active_ceiling(w: &mut World, idx: usize) -> bool {
    for i in 0..MAXCEILINGS {
        if w.specs.activeceilings[i] == Some(idx) {
            let sec = match &w.thinkers[idx] {
                Thinker::Ceiling(c) => c.sector,
                _ => return false,
            };
            end_mover(w, idx, sec);
            w.specs.activeceilings[i] = None;
            return true;
        }
    }
    false
}

pub fn add_active_ceiling(w: &mut World, idx: usize) {
    for i in 0..MAXCEILINGS {
        if w.specs.activeceilings[i].is_none() {
            w.specs.activeceilings[i] = Some(idx);
            return;
        }
    }
}

/// Resume paused listed ceilings with the line's tag (§7.3).
fn activate_in_stasis_ceiling(w: &mut World, line: usize) {
    let tag = w.level.lines[line].tag;
    for i in 0..MAXCEILINGS {
        if let Some(idx) = w.specs.activeceilings[i] {
            if let Thinker::Ceiling(c) = &mut w.thinkers[idx] {
                if c.tag == tag && c.direction == 0 {
                    c.direction = c.olddirection;
                    c.paused = false;
                }
            }
        }
    }
}

/// Pause ceilings (57, 74).
pub fn ev_ceiling_crush_stop(w: &mut World, line: usize) -> bool {
    let tag = w.level.lines[line].tag;
    let mut rtn = false;
    for i in 0..MAXCEILINGS {
        if let Some(idx) = w.specs.activeceilings[i] {
            if let Thinker::Ceiling(c) = &mut w.thinkers[idx] {
                if c.tag == tag && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.paused = true;
                    c.direction = 0;
                    rtn = true;
                }
            }
        }
    }
    rtn
}

/// Tagged ceilings (§7.1). Returns whether one started.
pub fn ev_do_ceiling(w: &mut World, line: usize, typ: i32) -> bool {
    if matches!(typ, CEIL_FAST_CRUSH_AND_RAISE | CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE) {
        activate_in_stasis_ceiling(w, line);
    }
    let mut secnum = -1;
    let mut rtn = false;
    loop {
        secnum = find_sector_from_line_tag(w, line, secnum);
        if secnum < 0 {
            break;
        }
        let sec = secnum as usize;
        if w.level.sectors[sec].specialdata.is_some() {
            continue;
        }
        rtn = true;
        let s = w.level.sectors[sec].clone();
        let mut c = Ceiling { sector: sec, crush: 0, ..Default::default() };
        match typ {
            CEIL_FAST_CRUSH_AND_RAISE => {
                c.crush = 1;
                c.topheight = s.ceilingheight;
                c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                c.direction = -1;
                c.speed = CEILSPEED * 2;
            }
            CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                if typ == CEIL_SILENT_CRUSH_AND_RAISE || typ == CEIL_CRUSH_AND_RAISE {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                }
                c.bottomheight = s.floorheight;
                if typ != CEIL_LOWER_TO_FLOOR {
                    c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                }
                c.direction = -1;
                c.speed = CEILSPEED;
            }
            CEIL_RAISE_TO_HIGHEST => {
                c.topheight = find_highest_ceiling_surrounding(w, sec);
                c.direction = 1;
                c.speed = CEILSPEED;
            }
            _ => {}
        }
        c.tag = s.tag;
        c.typ = typ;
        let idx = w.add_thinker(Thinker::Ceiling(c));
        w.level.sectors[sec].specialdata = Some(idx);
        add_active_ceiling(w, idx);
    }
    rtn
}
