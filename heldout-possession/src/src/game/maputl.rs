//! Chapter 05 §1, §2, §7 — OWNER: agent A.
//! Sides of lines, openings, blocks and object lists, traces.
use super::*;
use crate::info::*;
use crate::level::*;

/// A line given by a start and two lengths (a trace, an object's diagonal, a map line).
#[derive(Clone, Copy, Debug, Default)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

impl DivLine {
    pub fn from_line(level: &Level, li: usize) -> DivLine {
        let l = &level.lines[li];
        let v = level.vertexes[l.v1];
        DivLine { x: v.x, y: v.y, dx: l.dx, dy: l.dy }
    }
}

/// Side of a line (ch05 §1.1): 0 front, 1 back.
pub fn point_on_line_side(level: &Level, x: Fixed, y: Fixed, li: usize) -> i32 {
    let l = &level.lines[li];
    let v = level.vertexes[l.v1];
    if l.dx == 0 {
        if x <= v.x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= v.y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v.x);
    let dy = y.wrapping_sub(v.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Side of a trace (ch05 §1.2): 0 front, 1 back.
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> i32 {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// Side of a box (top,bottom,left,right) relative to a line (ch05 §3.3): 0 front, 1 back, -1 both sides.
pub fn box_on_line_side(level: &Level, tmbox: &[Fixed; 4], li: usize) -> i32 {
    let l = &level.lines[li];
    let v = level.vertexes[l.v1];
    let (p1, p2) = match l.slopetype {
        SlopeType::Horizontal => {
            let mut p1 = (tmbox[BOXTOP] > v.y) as i32;
            let mut p2 = (tmbox[BOXBOTTOM] > v.y) as i32;
            if l.dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
            (p1, p2)
        }
        SlopeType::Vertical => {
            let mut p1 = (tmbox[BOXRIGHT] < v.x) as i32;
            let mut p2 = (tmbox[BOXLEFT] < v.x) as i32;
            if l.dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
            (p1, p2)
        }
        SlopeType::Positive => (
            point_on_line_side(level, tmbox[BOXLEFT], tmbox[BOXTOP], li),
            point_on_line_side(level, tmbox[BOXRIGHT], tmbox[BOXBOTTOM], li),
        ),
        SlopeType::Negative => (
            point_on_line_side(level, tmbox[BOXRIGHT], tmbox[BOXTOP], li),
            point_on_line_side(level, tmbox[BOXLEFT], tmbox[BOXBOTTOM], li),
        ),
    };
    if p1 == p2 { p1 } else { -1 }
}

/// Crossing fraction (ch05 §1.4) of `line` along `trace`.
pub fn intercept_vector(trace: &DivLine, line: &DivLine) -> Fixed {
    let den = fixed_mul(line.dy >> 8, trace.dx).wrapping_sub(fixed_mul(line.dx >> 8, trace.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(line.x.wrapping_sub(trace.x) >> 8, line.dy)
        .wrapping_add(fixed_mul(trace.y.wrapping_sub(line.y) >> 8, line.dx));
    fixed_div(num, den)
}

/// Opening of a line (ch05 §1.5); sets the last opening in `w`.
/// A line without a back side only sets the opening height to 0.
pub fn line_opening(w: &mut World, li: usize) {
    let l = &w.level.lines[li];
    let Some(back) = l.backsector else {
        w.openrange = 0;
        return;
    };
    let front = &w.level.sectors[l.frontsector];
    let back = &w.level.sectors[back];
    w.opentop = front.ceilingheight.min(back.ceilingheight);
    if front.floorheight > back.floorheight {
        w.openbottom = front.floorheight;
        w.lowfloor = back.floorheight;
    } else {
        w.openbottom = back.floorheight;
        w.lowfloor = front.floorheight;
    }
    w.openrange = w.opentop.wrapping_sub(w.openbottom);
}

/// Opening of a line without touching the last opening (for rules that don't set it, e.g. noise, ch06):
/// (upper edge, lower edge, opening height, lower floor), or None for a line without a back side (opening height 0).
pub fn line_opening_values(level: &Level, li: usize) -> Option<(Fixed, Fixed, Fixed, Fixed)> {
    let l = &level.lines[li];
    let back = &level.sectors[l.backsector?];
    let front = &level.sectors[l.frontsector];
    let top = front.ceilingheight.min(back.ceilingheight);
    let (bottom, low) = if front.floorheight > back.floorheight {
        (front.floorheight, back.floorheight)
    } else {
        (back.floorheight, front.floorheight)
    };
    Some((top, bottom, top.wrapping_sub(bottom), low))
}

/// Sector of the subsector an object was last linked in.
#[inline]
pub fn mobj_sector(w: &World, id: MobjId) -> usize {
    w.level.subsectors[w.mobjs[id].subsector].sector
}

/// Cell number of a block position, if inside the grid and the lists.
fn block_index(w: &World, bx: i32, by: i32) -> Option<usize> {
    let lv = &w.level;
    if bx < 0 || by < 0 || bx >= lv.bmapwidth || by >= lv.bmapheight {
        return None;
    }
    let i = by.wrapping_mul(lv.bmapwidth).wrapping_add(bx);
    if i < 0 || i as usize >= lv.blocklinks.len() {
        return None;
    }
    Some(i as usize)
}

/// Remove an object from its sector list and block list (unless its flags exclude it).
/// The object keeps its own links (snext/bnext), as the original does.
pub fn unset_thing_position(w: &mut World, id: MobjId) {
    let m = w.mobjs[id].clone();
    if m.flags & MF_NOSECTOR == 0 {
        if let Some(n) = m.snext {
            w.mobjs[n].sprev = m.sprev;
        }
        if let Some(p) = m.sprev {
            w.mobjs[p].snext = m.snext;
        } else {
            let sec = w.level.subsectors[m.subsector].sector;
            w.level.sectors[sec].thinglist = m.snext;
        }
    }
    if m.flags & MF_NOBLOCKMAP == 0 {
        if let Some(n) = m.bnext {
            w.mobjs[n].bprev = m.bprev;
        }
        if let Some(p) = m.bprev {
            w.mobjs[p].bnext = m.bnext;
        } else {
            let bx = m.x.wrapping_sub(w.level.bmaporgx) >> MAPBLOCKSHIFT;
            let by = m.y.wrapping_sub(w.level.bmaporgy) >> MAPBLOCKSHIFT;
            if let Some(i) = block_index(w, bx, by) {
                w.level.blocklinks[i] = m.bnext;
            }
        }
    }
}

/// Put an object into its subsector/sector list and block list (unless its flags exclude it); sets `subsector`.
pub fn set_thing_position(w: &mut World, id: MobjId) {
    let (x, y, flags) = (w.mobjs[id].x, w.mobjs[id].y, w.mobjs[id].flags);
    let ss = w.level.point_in_subsector(x, y);
    w.mobjs[id].subsector = ss;
    if flags & MF_NOSECTOR == 0 {
        let sec = w.level.subsectors[ss].sector;
        let head = w.level.sectors[sec].thinglist;
        w.mobjs[id].sprev = None;
        w.mobjs[id].snext = head;
        if let Some(h) = head {
            w.mobjs[h].sprev = Some(id);
        }
        w.level.sectors[sec].thinglist = Some(id);
    }
    if flags & MF_NOBLOCKMAP == 0 {
        let bx = x.wrapping_sub(w.level.bmaporgx) >> MAPBLOCKSHIFT;
        let by = y.wrapping_sub(w.level.bmaporgy) >> MAPBLOCKSHIFT;
        if let Some(i) = block_index(w, bx, by) {
            let head = w.level.blocklinks[i];
            w.mobjs[id].bprev = None;
            w.mobjs[id].bnext = head;
            if let Some(h) = head {
                w.mobjs[h].bprev = Some(id);
            }
            w.level.blocklinks[i] = Some(id);
        } else {
            w.mobjs[id].bnext = None;
            w.mobjs[id].bprev = None;
        }
    }
}

/// Go through the objects of a block. `f` returns false to stop; then this returns false.
/// The next object is looked up after `f` returned (ch05 §2).
pub fn block_things_iterator(w: &mut World, bx: i32, by: i32, f: &mut dyn FnMut(&mut World, MobjId) -> bool) -> bool {
    let Some(i) = block_index(w, bx, by) else { return true };
    let mut cur = w.level.blocklinks[i];
    while let Some(id) = cur {
        if !f(w, id) {
            return false;
        }
        cur = w.mobjs[id].bnext;
    }
    true
}

/// Line numbers of a cell (as stored, including the first entry), or empty outside the grid.
fn cell_lines(w: &World, bx: i32, by: i32) -> Vec<usize> {
    let lv = &w.level;
    if bx < 0 || by < 0 || bx >= lv.bmapwidth || by >= lv.bmapheight {
        return Vec::new();
    }
    let idx = 4i64 + by as i64 * lv.bmapwidth as i64 + bx as i64;
    if idx < 0 || idx as usize >= lv.blockmap.len() {
        return Vec::new();
    }
    let off = lv.blockmap[idx as usize] as u16 as usize;
    let mut v = Vec::new();
    let mut k = off;
    while k < lv.blockmap.len() && lv.blockmap[k] != -1 {
        let ln = lv.blockmap[k] as u16 as usize;
        if ln < lv.lines.len() {
            v.push(ln);
        }
        k += 1;
    }
    v
}

/// Go through the lines of a block (with validcount). `f` returns false to stop.
pub fn block_lines_iterator(w: &mut World, bx: i32, by: i32, f: &mut dyn FnMut(&mut World, usize) -> bool) -> bool {
    for li in cell_lines(w, bx, by) {
        if w.level.lines[li].validcount == w.validcount {
            continue;
        }
        w.level.lines[li].validcount = w.validcount;
        if !f(w, li) {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------- traces (§7)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterceptKind {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub kind: InterceptKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathMode {
    /// lines only (sliding, using)
    Lines,
    /// lines and objects (aiming, shots)
    LinesAndThings,
    /// sight of version 1.2 (ch16 §16.5.9)
    Sight12,
}

/// The overflow effects of more than 130 crossings (ch05 §14.2). `n` counts from 1.
fn intercepts_overrun(w: &mut World, n: usize, frac: Fixed, kind: i32) {
    let low = frac as i16;
    let high = (frac >> 16) as i16;
    let start = |w: &mut World, p: usize, f: &mut dyn FnMut(&mut MapThing)| {
        let mut s = w.playerstarts[p].unwrap_or_default();
        f(&mut s);
        w.playerstarts[p] = Some(s);
    };
    match n {
        131 => w.openbottom = kind,
        143 => w.bulletslope = kind,
        145 => {
            start(w, 0, &mut |s| {
                s.angle = low;
                s.typ = high;
                s.options = kind as i16;
            });
            start(w, 1, &mut |s| s.x = 0);
        }
        146 => {
            start(w, 1, &mut |s| {
                s.typ = low;
                s.options = high;
            });
            start(w, 2, &mut |s| {
                s.x = kind as i16;
                s.y = 0;
            });
        }
        147 => {
            start(w, 2, &mut |s| s.options = low);
            start(w, 3, &mut |s| {
                s.x = high;
                s.y = kind as i16;
                s.angle = 0;
            });
        }
        148 => w.level.bmapwidth = kind,
        149 => {
            w.level.bmaporgx = frac;
            w.level.bmaporgy = kind;
        }
        150 => w.level.bmapheight = frac,
        _ => {}
    }
}

fn add_intercept(w: &mut World, list: &mut Vec<Intercept>, frac: Fixed, kind: InterceptKind) {
    list.push(Intercept { frac, kind });
    let n = list.len();
    if n > 130 {
        let k = if matches!(kind, InterceptKind::Line(_)) { 1 } else { 0 };
        intercepts_overrun(w, n, frac, k);
    }
}

/// Collects the crossings of one cell. Returns false if the walk must stop (1.2 sight blocked).
fn add_cell(w: &mut World, bx: i32, by: i32, mode: PathMode, trace: &DivLine, list: &mut Vec<Intercept>) -> bool {
    // lines
    let mut ok = true;
    block_lines_iterator(w, bx, by, &mut |w: &mut World, li: usize| {
        let dl = DivLine::from_line(&w.level, li);
        let (s1, s2);
        if mode == PathMode::Sight12 {
            let v2 = w.level.vertexes[w.level.lines[li].v2];
            if point_on_divline_side(dl.x, dl.y, trace) == point_on_divline_side(v2.x, v2.y, trace) {
                return true;
            }
            s1 = point_on_divline_side(trace.x, trace.y, &dl);
            s2 = point_on_divline_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), &dl);
            if s1 == s2 {
                return true;
            }
            if w.level.lines[li].backsector.is_none() {
                ok = false;
                return false;
            }
            let frac = intercept_vector(trace, &dl);
            add_intercept(w, list, frac, InterceptKind::Line(li));
            return true;
        }
        let sixteen = 16 * FRACUNIT;
        if trace.dx > sixteen || trace.dy > sixteen || trace.dx < -sixteen || trace.dy < -sixteen {
            let v2 = w.level.vertexes[w.level.lines[li].v2];
            s1 = point_on_divline_side(dl.x, dl.y, trace);
            s2 = point_on_divline_side(v2.x, v2.y, trace);
        } else {
            s1 = point_on_line_side(&w.level, trace.x, trace.y, li);
            s2 = point_on_line_side(&w.level, trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), li);
        }
        if s1 == s2 {
            return true;
        }
        let frac = intercept_vector(trace, &dl);
        if frac < 0 {
            return true;
        }
        add_intercept(w, list, frac, InterceptKind::Line(li));
        true
    });
    if !ok {
        return false;
    }
    if mode == PathMode::LinesAndThings {
        block_things_iterator(w, bx, by, &mut |w: &mut World, id: MobjId| {
            let m = &w.mobjs[id];
            let tracepositive = (trace.dx ^ trace.dy) > 0;
            let (x1, y1, x2, y2);
            if tracepositive {
                x1 = m.x.wrapping_sub(m.radius);
                y1 = m.y.wrapping_add(m.radius);
                x2 = m.x.wrapping_add(m.radius);
                y2 = m.y.wrapping_sub(m.radius);
            } else {
                x1 = m.x.wrapping_sub(m.radius);
                y1 = m.y.wrapping_sub(m.radius);
                x2 = m.x.wrapping_add(m.radius);
                y2 = m.y.wrapping_add(m.radius);
            }
            let s1 = point_on_divline_side(x1, y1, trace);
            let s2 = point_on_divline_side(x2, y2, trace);
            if s1 == s2 {
                return true;
            }
            let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
            let frac = intercept_vector(trace, &dl);
            if frac < 0 {
                return true;
            }
            add_intercept(w, list, frac, InterceptKind::Thing(id));
            true
        });
    }
    true
}

/// A trace (ch05 §7) from (x1,y1) to (x2,y2). The crossings are handed to `trav` nearest first, with the trace
/// (its start moved off cell borders). `trav` returns false to stop. Returns false if stopped.
pub fn path_traverse(
    w: &mut World,
    x1: Fixed,
    y1: Fixed,
    x2: Fixed,
    y2: Fixed,
    mode: PathMode,
    trav: &mut dyn FnMut(&mut World, &DivLine, &Intercept) -> bool,
) -> bool {
    let (mut x1, mut y1) = (x1, y1);
    w.validcount = w.validcount.wrapping_add(1);
    let blocksize = MAPBLOCKUNITS * FRACUNIT;
    if (x1.wrapping_sub(w.level.bmaporgx) & (blocksize - 1)) == 0 {
        x1 = x1.wrapping_add(FRACUNIT);
    }
    if (y1.wrapping_sub(w.level.bmaporgy) & (blocksize - 1)) == 0 {
        y1 = y1.wrapping_add(FRACUNIT);
    }
    let trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
    let x1 = x1.wrapping_sub(w.level.bmaporgx);
    let y1 = y1.wrapping_sub(w.level.bmaporgy);
    let xt1 = x1 >> MAPBLOCKSHIFT;
    let yt1 = y1 >> MAPBLOCKSHIFT;
    let x2 = x2.wrapping_sub(w.level.bmaporgx);
    let y2 = y2.wrapping_sub(w.level.bmaporgy);
    let xt2 = x2 >> MAPBLOCKSHIFT;
    let yt2 = y2 >> MAPBLOCKSHIFT;
    const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;

    let (mapxstep, partial, ystep);
    if xt2 > xt1 {
        mapxstep = 1;
        partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
    } else if xt2 < xt1 {
        mapxstep = -1;
        partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
    } else {
        mapxstep = 0;
        partial = FRACUNIT;
        ystep = 256 * FRACUNIT;
    }
    let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, ystep));

    let (mapystep, partial, xstep);
    if yt2 > yt1 {
        mapystep = 1;
        partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
    } else if yt2 < yt1 {
        mapystep = -1;
        partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
    } else {
        mapystep = 0;
        partial = FRACUNIT;
        xstep = 256 * FRACUNIT;
    }
    let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, xstep));

    let mut mapx = xt1;
    let mut mapy = yt1;
    let mut list: Vec<Intercept> = Vec::new();
    for _ in 0..64 {
        if !add_cell(w, mapx, mapy, mode, &trace, &mut list) {
            return false;
        }
        if mapx == xt2 && mapy == yt2 {
            break;
        }
        if (yintercept >> FRACBITS) == mapy {
            yintercept = yintercept.wrapping_add(ystep);
            mapx = mapx.wrapping_add(mapxstep);
        } else if (xintercept >> FRACBITS) == mapx {
            xintercept = xintercept.wrapping_add(xstep);
            mapy = mapy.wrapping_add(mapystep);
        }
    }
    traverse_intercepts(w, &trace, &mut list, FRACUNIT, trav)
}

/// Hand over the crossings by rising fraction (ch05 §7.3).
fn traverse_intercepts(
    w: &mut World,
    trace: &DivLine,
    list: &mut [Intercept],
    maxfrac: Fixed,
    trav: &mut dyn FnMut(&mut World, &DivLine, &Intercept) -> bool,
) -> bool {
    let mut count = list.len();
    let mut inn: Option<usize> = None;
    while count > 0 {
        count -= 1;
        let mut dist = i32::MAX;
        for (i, ic) in list.iter().enumerate() {
            if ic.frac < dist {
                dist = ic.frac;
                inn = Some(i);
            }
        }
        if dist > maxfrac {
            return true;
        }
        let Some(i) = inn else { return true };
        let ic = list[i];
        if !trav(w, trace, &ic) {
            return false;
        }
        list[i].frac = i32::MAX;
    }
    true
}
