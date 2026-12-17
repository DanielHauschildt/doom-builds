//! Lifts (ch08 §8).
use super::*;

pub const PLAT_PERPETUAL_RAISE: i32 = 0;
pub const PLAT_DOWN_WAIT_UP_STAY: i32 = 1;
pub const PLAT_RAISE_AND_CHANGE: i32 = 2;
pub const PLAT_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const PLAT_BLAZE_DWUS: i32 = 4;

pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;

pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;

/// A lift's turn (§8.2).
pub fn t_plat_raise(w: &mut World, idx: usize, mut p: Plat) {
    let sec = p.sector;
    match p.status {
        PLAT_UP => {
            let res = move_plane(w, sec, p.speed, p.high, p.crush, false, 1);
            if (p.typ == PLAT_RAISE_AND_CHANGE || p.typ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && w.leveltime & 7 == 0 {
                w.start_sound_sector(sec, SFX_STNMOV);
            }
            if res == MoveResult::Crushed && p.crush == 0 {
                p.count = p.wait;
                p.status = PLAT_DOWN;
                w.start_sound_sector(sec, SFX_PSTART);
            } else if res == MoveResult::PastDest {
                p.count = p.wait;
                p.status = PLAT_WAITING;
                w.start_sound_sector(sec, SFX_PSTOP);
                let ends = match p.typ {
                    PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE => true,
                    PLAT_RAISE_TO_NEAREST_AND_CHANGE => w.opts.version != GameVersion::V1_2,
                    _ => false,
                };
                if ends {
                    remove_active_plat(w, idx, sec);
                    return;
                }
            }
        }
        PLAT_DOWN => {
            let res = move_plane(w, sec, p.speed, p.low, 0, false, -1);
            if res == MoveResult::PastDest {
                p.count = p.wait;
                p.status = PLAT_WAITING;
                w.start_sound_sector(sec, SFX_PSTOP);
            }
        }
        PLAT_WAITING => {
            p.count = p.count.wrapping_sub(1);
            if p.count == 0 {
                p.status = if w.level.sectors[sec].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                w.start_sound_sector(sec, SFX_PSTART);
            }
        }
        _ => {}
    }
    store(w, idx, Thinker::Plat(p));
}

fn remove_active_plat(w: &mut World, idx: usize, sec: usize) {
    for i in 0..MAXPLATS {
        if w.specs.activeplats[i] == Some(idx) {
            end_mover(w, idx, sec);
            w.specs.activeplats[i] = None;
            return;
        }
    }
    fatal("P_RemoveActivePlat: can't find plat!");
}

pub fn add_active_plat(w: &mut World, idx: usize) {
    for i in 0..MAXPLATS {
        if w.specs.activeplats[i].is_none() {
            w.specs.activeplats[i] = Some(idx);
            return;
        }
    }
    fatal("P_AddActivePlat: no more plats!");
}

/// Resume paused lifts with a tag (§8.3).
fn activate_in_stasis(w: &mut World, tag: i32) {
    for i in 0..MAXPLATS {
        if let Some(idx) = w.specs.activeplats[i] {
            if let Thinker::Plat(p) = &mut w.thinkers[idx] {
                if p.tag == tag && p.status == PLAT_IN_STASIS {
                    p.status = p.oldstatus;
                    p.paused = false;
                }
            }
        }
    }
}

/// Pause lifts (54, 89).
pub fn ev_stop_plat(w: &mut World, line: usize) {
    let tag = w.level.lines[line].tag;
    for i in 0..MAXPLATS {
        if let Some(idx) = w.specs.activeplats[i] {
            if let Thinker::Plat(p) = &mut w.thinkers[idx] {
                if p.status != PLAT_IN_STASIS && p.tag == tag {
                    p.oldstatus = p.status;
                    p.status = PLAT_IN_STASIS;
                    p.paused = true;
                }
            }
        }
    }
}

/// Tagged lifts (§8.1). `amount` in whole units for type 2. Returns whether one started.
pub fn ev_do_plat(w: &mut World, line: usize, typ: i32, amount: i32) -> bool {
    if typ == PLAT_PERPETUAL_RAISE {
        let tag = w.level.lines[line].tag;
        activate_in_stasis(w, tag);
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
        let mut p = Plat { typ, sector: sec, crush: 0, tag: w.level.lines[line].tag, ..Default::default() };
        let floor = w.level.sectors[sec].floorheight;
        let front_pic = {
            let s0 = w.level.lines[line].sidenum[0] as usize;
            w.level.sectors[w.level.sides[s0].sector].floorpic
        };
        match typ {
            PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                p.speed = PLATSPEED / 2;
                w.level.sectors[sec].floorpic = front_pic;
                p.high = find_next_highest_floor(w, sec, floor);
                p.wait = 0;
                p.status = PLAT_UP;
                w.level.sectors[sec].special = 0;
                w.start_sound_sector(sec, SFX_STNMOV);
            }
            PLAT_RAISE_AND_CHANGE => {
                p.speed = PLATSPEED / 2;
                w.level.sectors[sec].floorpic = front_pic;
                p.high = floor.wrapping_add(amount.wrapping_mul(FRACUNIT));
                p.wait = 0;
                p.status = PLAT_UP;
                w.start_sound_sector(sec, SFX_STNMOV);
            }
            PLAT_DOWN_WAIT_UP_STAY | PLAT_BLAZE_DWUS => {
                p.speed = PLATSPEED * if typ == PLAT_BLAZE_DWUS { 8 } else { 4 };
                p.low = find_lowest_floor_surrounding(w, sec);
                if p.low > floor {
                    p.low = floor;
                }
                p.high = floor;
                p.wait = 35 * PLATWAIT;
                p.status = PLAT_DOWN;
                w.start_sound_sector(sec, SFX_PSTART);
            }
            PLAT_PERPETUAL_RAISE => {
                p.speed = PLATSPEED;
                p.low = find_lowest_floor_surrounding(w, sec);
                if p.low > floor {
                    p.low = floor;
                }
                p.high = find_highest_floor_surrounding(w, sec);
                if p.high < floor {
                    p.high = floor;
                }
                p.wait = 35 * PLATWAIT;
                p.status = w.p_random() & 1;
                w.start_sound_sector(sec, SFX_PSTART);
            }
            _ => {}
        }
        let idx = w.add_thinker(Thinker::Plat(p));
        w.level.sectors[sec].specialdata = Some(idx);
        add_active_plat(w, idx);
    }
    rtn
}
