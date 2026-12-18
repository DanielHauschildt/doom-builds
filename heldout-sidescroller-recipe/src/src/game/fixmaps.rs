//! Map changes for the side view (VARIANT §1 "Maps may be redesigned").
//!
//! Applied to every map when the level is loaded, before its things are placed:
//! 1. Doors and bars that are opened from somewhere else start open: every sector tagged by a line whose
//!    special opens a door gets its ceiling at the door's top (lowest neighbor ceiling − 4) if the opening is
//!    below 56; every sector tagged by a "lower floor" line whose floor stands more than 24 above the floor
//!    it would lower to gets that floor at once.
//! 2. Two-sided lines that a player can never pass (both sectors never move and the opening is below 56)
//!    get flag 1 (blocks everything), so that the route goes around them. This changes nothing else:
//!    such a line already stopped players and monsters, and missiles and shots ignore the flag.
//!    On the maps of LIFT_MAPS also lifts (specials 10, 21, 62, 88, 120-123) start lowered, at their lowest
//!    neighbor floor; using them raises them to their old height as before.
//! 3. Changes for single maps (MAP_EDITS).
use super::*;

const OPEN_DOOR: &[i32] = &[2, 86, 103, 61, 46, 4, 90, 29, 63, 108, 105, 111, 114, 109, 106, 112, 115, 133, 99, 135, 134, 137, 136];
const LOWER_TO_HIGHEST: &[i32] = &[19, 83, 102, 45, 36, 98, 71, 70];
const LOWER_TO_LOWEST: &[i32] = &[38, 82, 23, 60, 37, 84];
const LIFT: &[i32] = &[10, 88, 21, 62, 120, 121, 122, 123];
const DIRECT_DOOR: &[i32] = &[1, 26, 27, 28, 31, 32, 33, 34, 117, 118];

/// The maps that are changed: those that can be finished in the side view only with the changes.
pub const FIXED_MAPS: &[&str] = &["E1M2", "E1M4", "E2M2", "E2M9", "E3M2", "E3M5", "E3M7", "E4M8",
    "MAP03", "MAP04", "MAP07", "MAP08", "MAP09", "MAP11", "MAP19", "MAP31", "E1M7",
    "MAP25", "E2M4", "E3M8", "E4M3"];
/// Maps where also lifts start lowered.
pub const LIFT_MAPS: &[&str] = &["E1M7"];

/// Maps with a route of their own: VARIANT §1 with squares of 8 units (steps cost 8 and 11).
pub const FINE_MAPS: &[&str] = &["E4M5", "E4M7", "MAP25", "E2M4", "E3M8", "E4M3"];

impl Game {
    pub fn fine_route_map(&self) -> bool {
        let name = self.map_name(self.gameepisode, self.gamemap);
        !self.nofix && (self.finealll || FINE_MAPS.contains(&name.as_str()))
    }

    pub fn fix_map(&mut self) {
        let name = self.map_name(self.gameepisode, self.gamemap);
        self.flow.fixlog.clear();
        if !self.fixall && !FIXED_MAPS.contains(&name.as_str()) { return; }
        let mut log = Vec::new();
        let nsec = self.lv.sectors.len();
        // 1. pre-open
        let mut done = vec![false; nsec];
        for li in 0..self.lv.lines.len() {
            let (sp, tag) = (self.lv.lines[li].special, self.lv.lines[li].tag);
            if tag == 0 { continue; }
            let door = OPEN_DOOR.contains(&sp);
            let high = LOWER_TO_HIGHEST.contains(&sp);
            let low = LOWER_TO_LOWEST.contains(&sp);
            let lift = (self.fixlifts || LIFT_MAPS.contains(&name.as_str())) && LIFT.contains(&sp);
            if !(door || high || low || lift) { continue; }
            for s in 0..nsec {
                if self.lv.sectors[s].tag != tag || done[s] { continue; }
                let sec = &self.lv.sectors[s];
                if door {
                    let top = self.lowest_ceiling(s) - 4 * FRACUNIT;
                    if sec.ceilingheight - sec.floorheight < 56 * FRACUNIT && top > sec.ceilingheight {
                        log.push(format!("sector {} (tag {}) opened like line {} (special {})", s, tag, li, sp));
                        self.lv.sectors[s].ceilingheight = top;
                        done[s] = true;
                    }
                } else if lift {
                    let target = self.lowest_floor(s).min(sec.floorheight);
                    if sec.floorheight - target > 24 * FRACUNIT {
                        log.push(format!("lift sector {} (tag {}) starts lowered like line {} (special {})", s, tag, li, sp));
                        self.lv.sectors[s].floorheight = target;
                        done[s] = true;
                    }
                } else {
                    let target = if high { self.highest_floor(s) } else { self.lowest_floor(s) };
                    if sec.floorheight - target > 24 * FRACUNIT {
                        log.push(format!("sector {} (tag {}) floor lowered like line {} (special {})", s, tag, li, sp));
                        self.lv.sectors[s].floorheight = target;
                        done[s] = true;
                    }
                }
            }
        }
        // 2. lines nobody can pass
        let mut moving = vec![false; nsec];
        for l in &self.lv.lines {
            if l.special != 0 && l.tag != 0 {
                for s in 0..nsec { if self.lv.sectors[s].tag == l.tag { moving[s] = true; } }
            }
            if DIRECT_DOOR.contains(&l.special) { if let Some(b) = l.backsector { moving[b] = true; } }
        }
        let mut nblock = 0;
        for li in 0..self.lv.lines.len() {
            let l = &self.lv.lines[li];
            let Some(b) = l.backsector else { continue };
            if l.flags & level::ML_BLOCKING != 0 || moving[l.frontsector] || moving[b] { continue; }
            let (f, k) = (&self.lv.sectors[l.frontsector], &self.lv.sectors[b]);
            let open = f.ceilingheight.min(k.ceilingheight) - f.floorheight.max(k.floorheight);
            if open < 56 * FRACUNIT {
                self.lv.lines[li].flags |= level::ML_BLOCKING;
                nblock += 1;
            }
        }
        if nblock > 0 { log.push(format!("{} impassable two-sided lines block everything", nblock)); }
        // 3. single maps
        for (m, edit) in MAP_EDITS {
            if *m == name { log.push(self.apply_edit(edit)); }
        }
        self.flow.fixlog = log;
    }

    fn apply_edit(&mut self, e: &Edit) -> String {
        match *e {
            Edit::Floor(s, h) => { self.lv.sectors[s].floorheight = h * FRACUNIT; format!("sector {} floor set to {}", s, h) }
            Edit::Ceiling(s, h) => { self.lv.sectors[s].ceilingheight = h * FRACUNIT; format!("sector {} ceiling set to {}", s, h) }
            Edit::Block(l) => { self.lv.lines[l].flags |= level::ML_BLOCKING; format!("line {} blocks everything", l) }
            Edit::Special(l, sp, tag) => { self.lv.lines[l].special = sp; self.lv.lines[l].tag = tag; format!("line {} gets special {} tag {}", l, sp, tag) }
        }
    }
}

pub enum Edit {
    Floor(usize, i32),
    Ceiling(usize, i32),
    Block(usize),
    Special(usize, i32, i32),
}

pub const MAP_EDITS: &[(&str, Edit)] = &[];
