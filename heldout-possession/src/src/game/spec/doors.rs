//! Doors (ch08 §5).
use super::*;

pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_THEN_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN_5_MINS: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;

pub const VDOORSPEED: Fixed = 2 * FRACUNIT;
pub const VDOORWAIT: i32 = 150;

/// A door's turn (§5.3).
pub fn t_vertical_door(w: &mut World, idx: usize, mut d: Door) {
    let sec = d.sector;
    match d.direction {
        0 => {
            d.topcountdown = d.topcountdown.wrapping_sub(1);
            if d.topcountdown == 0 {
                match d.typ {
                    DOOR_BLAZE_RAISE => {
                        d.direction = -1;
                        w.start_sound_sector(sec, SFX_BDCLS);
                    }
                    DOOR_NORMAL => {
                        d.direction = -1;
                        w.start_sound_sector(sec, SFX_DORCLS);
                    }
                    DOOR_CLOSE30_THEN_OPEN => {
                        d.direction = 1;
                        w.start_sound_sector(sec, SFX_DOROPN);
                    }
                    _ => {}
                }
            }
        }
        2 => {
            d.topcountdown = d.topcountdown.wrapping_sub(1);
            if d.topcountdown == 0 && d.typ == DOOR_RAISE_IN_5_MINS {
                d.direction = 1;
                d.typ = DOOR_NORMAL;
                w.start_sound_sector(sec, SFX_DOROPN);
            }
        }
        -1 => {
            let floor = w.level.sectors[sec].floorheight;
            let res = move_plane(w, sec, d.speed, floor, 0, true, d.direction);
            if res == MoveResult::PastDest {
                match d.typ {
                    DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                        end_mover(w, idx, sec);
                        w.start_sound_sector(sec, SFX_BDCLS);
                        return;
                    }
                    DOOR_NORMAL | DOOR_CLOSE => {
                        end_mover(w, idx, sec);
                        return;
                    }
                    DOOR_CLOSE30_THEN_OPEN => {
                        d.direction = 0;
                        d.topcountdown = 35 * 30;
                    }
                    _ => {}
                }
            } else if res == MoveResult::Crushed {
                match d.typ {
                    DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                    _ => {
                        d.direction = 1;
                        w.start_sound_sector(sec, SFX_DOROPN);
                    }
                }
            }
        }
        1 => {
            let res = move_plane(w, sec, d.speed, d.topheight, 0, true, d.direction);
            if res == MoveResult::PastDest {
                match d.typ {
                    DOOR_BLAZE_RAISE | DOOR_NORMAL => {
                        d.direction = 0;
                        d.topcountdown = d.topwait;
                    }
                    DOOR_CLOSE30_THEN_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => {
                        end_mover(w, idx, sec);
                        return;
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    store(w, idx, Thinker::Door(d));
}

/// Tagged doors (§5.2). Returns whether one started.
pub fn ev_do_door(w: &mut World, line: usize, typ: i32) -> bool {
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
        let mut d = Door { typ, sector: sec, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
        let ceil = w.level.sectors[sec].ceilingheight;
        match typ {
            DOOR_BLAZE_CLOSE => {
                d.topheight = find_lowest_ceiling_surrounding(w, sec).wrapping_sub(4 * FRACUNIT);
                d.direction = -1;
                d.speed = VDOORSPEED * 4;
                w.start_sound_sector(sec, SFX_BDCLS);
            }
            DOOR_CLOSE => {
                d.topheight = find_lowest_ceiling_surrounding(w, sec).wrapping_sub(4 * FRACUNIT);
                d.direction = -1;
                w.start_sound_sector(sec, SFX_DORCLS);
            }
            DOOR_CLOSE30_THEN_OPEN => {
                d.topheight = ceil;
                d.direction = -1;
                w.start_sound_sector(sec, SFX_DORCLS);
            }
            DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                d.direction = 1;
                d.topheight = find_lowest_ceiling_surrounding(w, sec).wrapping_sub(4 * FRACUNIT);
                d.speed = VDOORSPEED * 4;
                if d.topheight != ceil {
                    w.start_sound_sector(sec, SFX_BDOPN);
                }
            }
            DOOR_NORMAL | DOOR_OPEN => {
                d.direction = 1;
                d.topheight = find_lowest_ceiling_surrounding(w, sec).wrapping_sub(4 * FRACUNIT);
                if d.topheight != ceil {
                    w.start_sound_sector(sec, SFX_DOROPN);
                }
            }
            _ => {}
        }
        let idx = w.add_thinker(Thinker::Door(d));
        w.level.sectors[sec].specialdata = Some(idx);
    }
    rtn
}

/// Has the player the card or the skull of a color (0 blue, 1 yellow, 2 red)?
fn has_key(w: &World, p: usize, color: usize) -> bool {
    w.players[p].cards[color] || w.players[p].cards[color + 3]
}

/// Doors with a key (§5.2).
pub fn ev_do_locked_door(w: &mut World, line: usize, typ: i32, thing: MobjId) -> bool {
    let Some(p) = w.mobjs[thing].player else { return false };
    let (color, key) = match w.level.lines[line].special {
        99 | 133 => (0, "need blue key for switch"),
        134 | 135 => (2, "need red key for switch"),
        136 | 137 => (1, "need yellow key for switch"),
        _ => return ev_do_door(w, line, typ),
    };
    if !has_key(w, p, color) {
        let t = w.text(key);
        w.set_message(p, &t);
        w.start_sound(None, SFX_OOF);
        return false;
    }
    ev_do_door(w, line, typ)
}

/// Direct doors (§5.4).
pub fn ev_vertical_door(w: &mut World, line: usize, thing: MobjId) {
    let special = w.level.lines[line].special;
    let player = w.mobjs[thing].player;
    let lock = match special {
        26 | 32 => Some((0, "need blue key for door")),
        27 | 34 => Some((1, "need yellow key for door")),
        28 | 33 => Some((2, "need red key for door")),
        _ => None,
    };
    if let Some((color, key)) = lock {
        let Some(p) = player else { return };
        if !has_key(w, p, color) {
            let t = w.text(key);
            w.set_message(p, &t);
            w.start_sound(None, SFX_OOF);
            return;
        }
    }
    let sidenum = w.level.lines[line].sidenum[1];
    if sidenum == -1 {
        fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
    }
    let sec = w.level.sides[sidenum as usize].sector;
    if let Some(sd) = w.level.sectors[sec].specialdata {
        if matches!(special, 1 | 26 | 27 | 28 | 117) {
            // the value at the place of the door's direction (§5.4)
            let change = |v: &mut i32| {
                if *v == -1 {
                    *v = 1;
                } else if player.is_some() {
                    *v = -1;
                }
            };
            match &mut w.thinkers[sd] {
                Thinker::Door(d) => change(&mut d.direction),
                Thinker::Plat(p) => change(&mut p.wait),
                Thinker::Ceiling(c) => change(&mut c.speed),
                Thinker::Floor(f) => change(&mut f.newspecial),
                _ => {}
            }
            return;
        }
    }
    let sfx = if matches!(special, 117 | 118) { SFX_BDOPN } else { SFX_DOROPN };
    w.start_sound_sector(sec, sfx);
    let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
    match special {
        1 | 26 | 27 | 28 => d.typ = DOOR_NORMAL,
        31 | 32 | 33 | 34 => {
            d.typ = DOOR_OPEN;
            w.level.lines[line].special = 0;
        }
        117 => {
            d.typ = DOOR_BLAZE_RAISE;
            d.speed = VDOORSPEED * 4;
        }
        118 => {
            d.typ = DOOR_BLAZE_OPEN;
            w.level.lines[line].special = 0;
            d.speed = VDOORSPEED * 4;
        }
        _ => {}
    }
    d.topheight = find_lowest_ceiling_surrounding(w, sec).wrapping_sub(4 * FRACUNIT);
    let idx = w.add_thinker(Thinker::Door(d));
    w.level.sectors[sec].specialdata = Some(idx);
}

/// Sector special 10 (§5.5).
pub fn spawn_door_close_in_30(w: &mut World, sec: usize) {
    let d = Door { sector: sec, direction: 0, typ: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
    let idx = w.add_thinker(Thinker::Door(d));
    w.level.sectors[sec].specialdata = Some(idx);
    w.level.sectors[sec].special = 0;
}

/// Sector special 14 (§5.5).
pub fn spawn_door_raise_in_5_mins(w: &mut World, sec: usize) {
    let d = Door {
        sector: sec,
        direction: 2,
        typ: DOOR_RAISE_IN_5_MINS,
        speed: VDOORSPEED,
        topheight: find_lowest_ceiling_surrounding(w, sec).wrapping_sub(4 * FRACUNIT),
        topwait: VDOORWAIT,
        topcountdown: 5 * 60 * 35,
    };
    let idx = w.add_thinker(Thinker::Door(d));
    w.level.sectors[sec].specialdata = Some(idx);
    w.level.sectors[sec].special = 0;
}
