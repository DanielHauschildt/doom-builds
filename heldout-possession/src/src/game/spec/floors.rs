//! Floors, stairs, donut (ch08 §6).
use super::*;

pub const FLOOR_LOWER: i32 = 0;
pub const FLOOR_LOWER_TO_LOWEST: i32 = 1;
pub const FLOOR_TURBO_LOWER: i32 = 2;
pub const FLOOR_RAISE: i32 = 3;
pub const FLOOR_RAISE_TO_NEAREST: i32 = 4;
pub const FLOOR_RAISE_TO_TEXTURE: i32 = 5;
pub const FLOOR_LOWER_AND_CHANGE: i32 = 6;
pub const FLOOR_RAISE_24: i32 = 7;
pub const FLOOR_RAISE_24_AND_CHANGE: i32 = 8;
pub const FLOOR_RAISE_CRUSH: i32 = 9;
pub const FLOOR_RAISE_TURBO: i32 = 10;
pub const FLOOR_DONUT_RAISE: i32 = 11;
pub const FLOOR_RAISE_512: i32 = 12;

pub const FLOORSPEED: Fixed = FRACUNIT;
/// crushing value of stair steps (decision #26)
pub const STAIRS_CRUSH: i32 = 10;

/// A floor's turn (§6.1).
pub fn t_move_floor(w: &mut World, idx: usize, f: Floor) {
    let sec = f.sector;
    let res = move_plane(w, sec, f.speed, f.floordestheight, f.crush, false, f.direction);
    if w.leveltime & 7 == 0 {
        w.start_sound_sector(sec, SFX_STNMOV);
    }
    if res == MoveResult::PastDest {
        w.level.sectors[sec].specialdata = None;
        if (f.direction == 1 && f.typ == FLOOR_DONUT_RAISE) || (f.direction == -1 && f.typ == FLOOR_LOWER_AND_CHANGE) {
            w.level.sectors[sec].special = f.newspecial;
            w.level.sectors[sec].floorpic = f.texture;
        }
        w.remove_thinker(idx);
        if w.opts.version != GameVersion::V1_2 {
            w.start_sound_sector(sec, SFX_PSTOP);
        }
    }
}

/// Line of the global list of sector lines at `start + i` (the lists lie one after another, decision #32).
fn sector_line_at(w: &World, start: usize, i: usize) -> Option<usize> {
    w.level.sector_lines.get(start + i).copied()
}

/// Tagged floors (§6.2). Returns whether one started.
pub fn ev_do_floor(w: &mut World, line: usize, typ: i32) -> bool {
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
        let mut f = Floor { typ, sector: sec, crush: 0, ..Default::default() };
        let s = w.level.sectors[sec].clone();
        match typ {
            FLOOR_LOWER => {
                f.direction = -1;
                f.speed = FLOORSPEED;
                f.floordestheight = find_highest_floor_surrounding(w, sec);
            }
            FLOOR_LOWER_TO_LOWEST => {
                f.direction = -1;
                f.speed = FLOORSPEED;
                f.floordestheight = find_lowest_floor_surrounding(w, sec);
            }
            FLOOR_TURBO_LOWER => {
                f.direction = -1;
                f.speed = FLOORSPEED * 4;
                f.floordestheight = find_highest_floor_surrounding(w, sec);
                if w.opts.version == GameVersion::V1_2 || f.floordestheight != s.floorheight {
                    f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                }
            }
            FLOOR_RAISE_CRUSH | FLOOR_RAISE => {
                if typ == FLOOR_RAISE_CRUSH {
                    f.crush = 1;
                }
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = find_lowest_ceiling_surrounding(w, sec);
                if f.floordestheight > s.ceilingheight {
                    f.floordestheight = s.ceilingheight;
                }
                if typ == FLOOR_RAISE_CRUSH {
                    f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                }
            }
            FLOOR_RAISE_TURBO => {
                f.direction = 1;
                f.speed = FLOORSPEED * 4;
                f.floordestheight = find_next_highest_floor(w, sec, s.floorheight);
            }
            FLOOR_RAISE_TO_NEAREST => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = find_next_highest_floor(w, sec, s.floorheight);
            }
            FLOOR_RAISE_24 => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
            }
            FLOOR_RAISE_512 => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT);
            }
            FLOOR_RAISE_24_AND_CHANGE => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                let fs = w.level.lines[line].frontsector;
                w.level.sectors[sec].floorpic = w.level.sectors[fs].floorpic;
                w.level.sectors[sec].special = w.level.sectors[fs].special;
            }
            FLOOR_RAISE_TO_TEXTURE => {
                let mut minsize = i32::MAX;
                f.direction = 1;
                f.speed = FLOORSPEED;
                for &li in w.level.sector_lines(sec) {
                    let l = &w.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    for k in 0..2 {
                        let sn = l.sidenum[k];
                        if sn < 0 {
                            continue;
                        }
                        let bt = w.level.sides[sn as usize].bottomtexture;
                        if bt >= 0 {
                            if let Some(&h) = w.specs.textureheight.get(bt as usize) {
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                }
                f.floordestheight = s.floorheight.wrapping_add(minsize);
            }
            FLOOR_LOWER_AND_CHANGE => {
                f.direction = -1;
                f.speed = FLOORSPEED;
                f.floordestheight = find_lowest_floor_surrounding(w, sec);
                f.texture = s.floorpic;
                // the line count is that of the sector looked at last (decision #32)
                let start = s.line_start;
                let mut count = s.line_count;
                let mut i = 0;
                while i < count {
                    let Some(li) = sector_line_at(w, start, i) else { break };
                    let l = &w.level.lines[li];
                    if l.flags & ML_TWOSIDED != 0 {
                        let s0 = l.sidenum[0];
                        let s1 = l.sidenum[1];
                        let other = if s0 >= 0 && w.level.sides[s0 as usize].sector == sec {
                            if s1 >= 0 { Some(w.level.sides[s1 as usize].sector) } else { None }
                        } else if s0 >= 0 {
                            Some(w.level.sides[s0 as usize].sector)
                        } else {
                            None
                        };
                        if let Some(o) = other {
                            let os = &w.level.sectors[o];
                            count = os.line_count;
                            if w.opts.version == GameVersion::V1_2 || os.floorheight == f.floordestheight {
                                f.texture = os.floorpic;
                                f.newspecial = os.special;
                                break;
                            }
                        }
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        let idx = w.add_thinker(Thinker::Floor(f));
        w.level.sectors[sec].specialdata = Some(idx);
    }
    rtn
}

/// Stairs (§6.3). `turbo`: fast stairs.
pub fn ev_build_stairs(w: &mut World, line: usize, turbo: bool) -> bool {
    let mut secnum = -1;
    let mut rtn = false;
    let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
    loop {
        secnum = find_sector_from_line_tag(w, line, secnum);
        if secnum < 0 {
            break;
        }
        let mut sec = secnum as usize;
        if w.level.sectors[sec].specialdata.is_some() {
            continue;
        }
        rtn = true;
        let mut height = w.level.sectors[sec].floorheight.wrapping_add(stairsize);
        let step = |w: &mut World, sec: usize, height: Fixed| {
            let f = Floor {
                typ: FLOOR_LOWER,
                crush: STAIRS_CRUSH,
                sector: sec,
                direction: 1,
                speed,
                floordestheight: height,
                ..Default::default()
            };
            let idx = w.add_thinker(Thinker::Floor(f));
            w.level.sectors[sec].specialdata = Some(idx);
        };
        step(w, sec, height);
        let texture = w.level.sectors[sec].floorpic;
        loop {
            let mut ok = false;
            let lines: Vec<usize> = w.level.sector_lines(sec).to_vec();
            for li in lines {
                let l = &w.level.lines[li];
                if l.flags & ML_TWOSIDED == 0 {
                    continue;
                }
                if l.frontsector != secnum as usize {
                    continue;
                }
                let Some(tsec) = l.backsector else { continue };
                if w.level.sectors[tsec].floorpic != texture {
                    continue;
                }
                height = height.wrapping_add(stairsize);
                if w.level.sectors[tsec].specialdata.is_some() {
                    continue;
                }
                sec = tsec;
                secnum = tsec as i32;
                step(w, sec, height);
                ok = true;
                break;
            }
            if !ok {
                break;
            }
        }
    }
    rtn
}

/// Donut (§6.4).
pub fn ev_do_donut(w: &mut World, line: usize) -> bool {
    let mut secnum = -1;
    let mut rtn = false;
    loop {
        secnum = find_sector_from_line_tag(w, line, secnum);
        if secnum < 0 {
            break;
        }
        let s1 = secnum as usize;
        if w.level.sectors[s1].specialdata.is_some() {
            continue;
        }
        rtn = true;
        let Some(first) = w.level.sector_lines.get(w.level.sectors[s1].line_start).copied() else { break };
        let Some(s2) = get_next_sector(w, first, s1) else { break };
        let lines: Vec<usize> = w.level.sector_lines(s2).to_vec();
        for li in lines {
            let s3 = w.level.lines[li].backsector;
            if s3 == Some(s1) {
                continue;
            }
            let (height, pic) = match s3 {
                Some(s3) => (w.level.sectors[s3].floorheight, w.level.sectors[s3].floorpic),
                None => (0, 22),
            };
            let ring = Floor {
                typ: FLOOR_DONUT_RAISE,
                crush: 0,
                direction: 1,
                sector: s2,
                speed: FLOORSPEED / 2,
                texture: pic,
                newspecial: 0,
                floordestheight: height,
            };
            let idx = w.add_thinker(Thinker::Floor(ring));
            w.level.sectors[s2].specialdata = Some(idx);
            let hole = Floor {
                typ: FLOOR_LOWER,
                crush: 0,
                direction: -1,
                sector: s1,
                speed: FLOORSPEED / 2,
                floordestheight: height,
                ..Default::default()
            };
            let idx = w.add_thinker(Thinker::Floor(hole));
            w.level.sectors[s1].specialdata = Some(idx);
            break;
        }
    }
    rtn
}
