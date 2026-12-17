//! Chapter 05 §3–§6, §8–§12, §14 — OWNER: agent A.
use super::maputl::*;
use super::*;
use crate::defs::*;
use crate::info::*;
use crate::level::*;

pub const USERANGE: Fixed = 64 * FRACUNIT;
const MAXSPECIALCROSS_ORIGINAL: i32 = 8;

/// Add a touched line (ch05 §3.3 step 4) with the overflow of ch05 §14.1.
fn add_spechit(w: &mut World, li: usize, tmbbox: &mut [Fixed; 4]) {
    let n = w.numspechit.max(0) as usize;
    if n < w.spechit.len() {
        w.spechit[n] = li;
    } else {
        w.spechit.push(li);
    }
    w.numspechit = w.numspechit.wrapping_add(1);
    if w.numspechit > MAXSPECIALCROSS_ORIGINAL {
        let addr = 0x01C0_9C98i32.wrapping_add((li as i32).wrapping_mul(62));
        match w.numspechit {
            9..=12 => tmbbox[(w.numspechit - 9) as usize] = addr,
            13 => w.specs.crushchange = true,
            14 => w.specs.nofit = false,
            _ => {}
        }
    }
}

/// Touching another object (ch05 §3.2). Returns false if it blocks.
fn pit_check_thing(w: &mut World, thing: MobjId, tmx: Fixed, tmy: Fixed, tmflags: u32) -> bool {
    let Some(tm) = w.tmthing else { return true };
    let th = &w.mobjs[thing];
    if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
        return true;
    }
    let blockdist = th.radius.wrapping_add(w.mobjs[tm].radius);
    if th.x.wrapping_sub(tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(tmy).wrapping_abs() >= blockdist {
        return true;
    }
    if thing == tm {
        return true;
    }
    // charging lost soul
    if w.mobjs[tm].flags & MF_SKULLFLY != 0 {
        let dmg = (w.p_random() % 8 + 1).wrapping_mul(w.info.mobjinfo[w.mobjs[tm].typ].damage);
        inter::damage_mobj(w, thing, Some(tm), Some(tm), dmg);
        // the checked object may have changed during the damage (ch05 §0.2)
        let tm = w.tmthing.unwrap_or(tm);
        let m = &mut w.mobjs[tm];
        m.flags &= !MF_SKULLFLY;
        m.momx = 0;
        m.momy = 0;
        m.momz = 0;
        let st = w.info.mobjinfo[w.mobjs[tm].typ].spawnstate;
        mobj::set_mobj_state(w, tm, st);
        return false;
    }
    // missiles
    if w.mobjs[tm].flags & MF_MISSILE != 0 {
        let (tz, th_) = (w.mobjs[tm].z, w.mobjs[tm].height);
        let th = &w.mobjs[thing];
        if tz > th.z.wrapping_add(th.height) {
            return true;
        }
        if tz.wrapping_add(th_) < th.z {
            return true;
        }
        if let Some(src) = w.mobjs[tm].target {
            let st = w.mobjs[src].typ;
            let tt = w.mobjs[thing].typ;
            if st == tt || (st == MT_HELL_KNIGHT && tt == MT_BARON) || (st == MT_BARON && tt == MT_HELL_KNIGHT) {
                if thing == src {
                    return true;
                }
                // VARIANT §5: no friendship of kind if the shooter or the object hit is a host
                let host = w.mobjs[src].possessor.is_some() || w.mobjs[thing].possessor.is_some();
                if !host && tt != MT_PLAYER {
                    return false;
                }
            }
        }
        let tf = w.mobjs[thing].flags;
        if tf & MF_SHOOTABLE == 0 {
            return tf & MF_SOLID == 0;
        }
        let dmg = (w.p_random() % 8 + 1).wrapping_mul(w.info.mobjinfo[w.mobjs[tm].typ].damage);
        let src = w.mobjs[tm].target;
        inter::damage_mobj(w, thing, Some(tm), src, dmg);
        return false;
    }
    let tf = w.mobjs[thing].flags;
    if tf & MF_SPECIAL != 0 {
        let solid = tf & MF_SOLID != 0;
        if tmflags & MF_PICKUP != 0 {
            inter::touch_special_thing(w, thing, tm);
        }
        return !solid;
    }
    tf & MF_SOLID == 0
}

/// Touching a line (ch05 §3.3). Returns false if it blocks.
fn pit_check_line(w: &mut World, li: usize, tmbbox: &mut [Fixed; 4]) -> bool {
    let l = &w.level.lines[li];
    if tmbbox[BOXRIGHT] <= l.bbox[BOXLEFT]
        || tmbbox[BOXLEFT] >= l.bbox[BOXRIGHT]
        || tmbbox[BOXTOP] <= l.bbox[BOXBOTTOM]
        || tmbbox[BOXBOTTOM] >= l.bbox[BOXTOP]
    {
        return true;
    }
    if box_on_line_side(&w.level, tmbbox, li) != -1 {
        return true;
    }
    let l = &w.level.lines[li];
    if l.backsector.is_none() {
        return false;
    }
    let Some(tm) = w.tmthing else { return true };
    let m = &w.mobjs[tm];
    if m.flags & MF_MISSILE == 0 {
        if l.flags & ML_BLOCKING != 0 {
            return false;
        }
        if m.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
            return false;
        }
    }
    line_opening(w, li);
    if w.opentop < w.tmceilingz {
        w.tmceilingz = w.opentop;
        w.ceilingline = Some(li);
    }
    if w.openbottom > w.tmfloorz {
        w.tmfloorz = w.openbottom;
    }
    if w.lowfloor < w.tmdropoffz {
        w.tmdropoffz = w.lowfloor;
    }
    if w.level.lines[li].special != 0 {
        add_spechit(w, li, tmbbox);
    }
    true
}

/// Step 1 of the position check (ch05 §3.1); returns the square.
fn start_check(w: &mut World, id: MobjId, x: Fixed, y: Fixed) -> [Fixed; 4] {
    w.tmthing = Some(id);
    let r = w.mobjs[id].radius;
    let tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
    let sec = w.level.point_in_sector(x, y);
    w.ceilingline = None;
    w.tmfloorz = w.level.sectors[sec].floorheight;
    w.tmdropoffz = w.tmfloorz;
    w.tmceilingz = w.level.sectors[sec].ceilingheight;
    w.validcount = w.validcount.wrapping_add(1);
    w.numspechit = 0;
    tmbbox
}

/// Cell range [xl, xh, yl, yh] of a square, widened by `margin`.
fn cell_range(w: &World, b: &[Fixed; 4], margin: Fixed) -> (i32, i32, i32, i32) {
    let ox = w.level.bmaporgx;
    let oy = w.level.bmaporgy;
    (
        b[BOXLEFT].wrapping_sub(ox).wrapping_sub(margin) >> MAPBLOCKSHIFT,
        b[BOXRIGHT].wrapping_sub(ox).wrapping_add(margin) >> MAPBLOCKSHIFT,
        b[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(margin) >> MAPBLOCKSHIFT,
        b[BOXTOP].wrapping_sub(oy).wrapping_add(margin) >> MAPBLOCKSHIFT,
    )
}

/// Position check (ch05 §3) of object `id` at (x,y). Sets tmfloorz/tmceilingz/tmdropoffz/ceilingline/spechit.
pub fn check_position(w: &mut World, id: MobjId, x: Fixed, y: Fixed) -> bool {
    let tmflags = w.mobjs[id].flags;
    let mut tmbbox = start_check(w, id, x, y);
    if tmflags & MF_NOCLIP != 0 {
        return true;
    }
    let (xl, xh, yl, yh) = cell_range(w, &tmbbox, MAXRADIUS);
    for bx in xl..=xh {
        for by in yl..=yh {
            if !block_things_iterator(w, bx, by, &mut |w: &mut World, t: MobjId| pit_check_thing(w, t, x, y, tmflags)) {
                return false;
            }
        }
    }
    let (xl, xh, yl, yh) = cell_range(w, &tmbbox, 0);
    for bx in xl..=xh {
        for by in yl..=yh {
            if !block_lines_iterator(w, bx, by, &mut |w: &mut World, li: usize| pit_check_line(w, li, &mut tmbbox)) {
                return false;
            }
        }
    }
    true
}

/// Attempted move (ch05 §4), crossing lines (§4.3).
pub fn try_move(w: &mut World, id: MobjId, x: Fixed, y: Fixed) -> bool {
    w.floatok = false;
    if !check_position(w, id, x, y) {
        return false;
    }
    let m = &w.mobjs[id];
    if m.flags & MF_NOCLIP == 0 {
        if w.tmceilingz.wrapping_sub(w.tmfloorz) < m.height {
            return false;
        }
        w.floatok = true;
        if m.flags & MF_TELEPORT == 0 && w.tmceilingz.wrapping_sub(m.z) < m.height {
            return false;
        }
        if m.flags & MF_TELEPORT == 0 && w.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
            return false;
        }
        if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && w.tmfloorz.wrapping_sub(w.tmdropoffz) > 24 * FRACUNIT {
            return false;
        }
    }
    unset_thing_position(w, id);
    let oldx = w.mobjs[id].x;
    let oldy = w.mobjs[id].y;
    {
        let (fz, cz) = (w.tmfloorz, w.tmceilingz);
        let m = &mut w.mobjs[id];
        m.floorz = fz;
        m.ceilingz = cz;
        m.x = x;
        m.y = y;
    }
    set_thing_position(w, id);
    if w.mobjs[id].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
        loop {
            let n = w.numspechit;
            w.numspechit = n.wrapping_sub(1);
            if n == 0 {
                break;
            }
            let idx = w.numspechit;
            if idx < 0 || idx as usize >= w.spechit.len() {
                break;
            }
            let ld = w.spechit[idx as usize];
            let side = point_on_line_side(&w.level, w.mobjs[id].x, w.mobjs[id].y, ld);
            let oldside = point_on_line_side(&w.level, oldx, oldy, ld);
            if side != oldside && w.level.lines[ld].special != 0 {
                spec::cross_special_line(w, ld, oldside, id);
            }
        }
    }
    true
}

/// Teleport placement (ch05 §5).
pub fn teleport_move(w: &mut World, id: MobjId, x: Fixed, y: Fixed) -> bool {
    let tmbbox = start_check(w, id, x, y);
    let (xl, xh, yl, yh) = cell_range(w, &tmbbox, MAXRADIUS);
    for bx in xl..=xh {
        for by in yl..=yh {
            let ok = block_things_iterator(w, bx, by, &mut |w: &mut World, t: MobjId| {
                let Some(tm) = w.tmthing else { return true };
                let th = &w.mobjs[t];
                if th.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let blockdist = th.radius.wrapping_add(w.mobjs[tm].radius);
                if th.x.wrapping_sub(x).wrapping_abs() >= blockdist || th.y.wrapping_sub(y).wrapping_abs() >= blockdist {
                    return true;
                }
                if t == tm {
                    return true;
                }
                if w.mobjs[tm].player.is_none() && w.opts.map != 30 {
                    return false;
                }
                inter::damage_mobj(w, t, Some(tm), Some(tm), 10000);
                true
            });
            if !ok {
                return false;
            }
        }
    }
    unset_thing_position(w, id);
    {
        let (fz, cz) = (w.tmfloorz, w.tmceilingz);
        let m = &mut w.mobjs[id];
        m.floorz = fz;
        m.ceilingz = cz;
        m.x = x;
        m.y = y;
    }
    set_thing_position(w, id);
    true
}

/// Sliding along walls (ch05 §6), for objects of players.
pub fn slide_move(w: &mut World, id: MobjId) {
    let mut hitcount = 0;
    loop {
        hitcount += 1;
        if hitcount == 3 {
            break; // stairstep
        }
        let m = &w.mobjs[id];
        let (leadx, trailx) = if m.momx > 0 {
            (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius))
        } else {
            (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius))
        };
        let (leady, traily) = if m.momy > 0 {
            (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius))
        } else {
            (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius))
        };
        let (momx, momy) = (m.momx, m.momy);
        let mut bestslidefrac: Fixed = FRACUNIT + 1;
        let mut bestslideline: Option<usize> = None;
        for (sx, sy) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
            path_traverse(
                w,
                sx,
                sy,
                sx.wrapping_add(momx),
                sy.wrapping_add(momy),
                PathMode::Lines,
                &mut |w: &mut World, _t: &DivLine, ic: &Intercept| {
                    let InterceptKind::Line(li) = ic.kind else { return true };
                    let blocking = if w.level.lines[li].flags & ML_TWOSIDED == 0 {
                        if point_on_line_side(&w.level, w.mobjs[id].x, w.mobjs[id].y, li) != 0 {
                            return true;
                        }
                        true
                    } else {
                        line_opening(w, li);
                        let m = &w.mobjs[id];
                        w.openrange < m.height
                            || w.opentop.wrapping_sub(m.z) < m.height
                            || w.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT
                    };
                    if !blocking {
                        return true;
                    }
                    if ic.frac < bestslidefrac {
                        bestslidefrac = ic.frac;
                        bestslideline = Some(li);
                    }
                    false
                },
            );
        }
        if bestslidefrac == FRACUNIT + 1 {
            break; // stairstep
        }
        bestslidefrac = bestslidefrac.wrapping_sub(0x800);
        if bestslidefrac > 0 {
            let m = &w.mobjs[id];
            let newx = fixed_mul(m.momx, bestslidefrac);
            let newy = fixed_mul(m.momy, bestslidefrac);
            let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
            if !try_move(w, id, tx, ty) {
                break; // stairstep
            }
        }
        bestslidefrac = FRACUNIT.wrapping_sub(bestslidefrac.wrapping_add(0x800));
        if bestslidefrac > FRACUNIT {
            bestslidefrac = FRACUNIT;
        }
        if bestslidefrac <= 0 {
            return;
        }
        let m = &w.mobjs[id];
        let mut tmxmove = fixed_mul(m.momx, bestslidefrac);
        let mut tmymove = fixed_mul(m.momy, bestslidefrac);
        if let Some(ld) = bestslideline {
            hit_slide_line(w, id, ld, &mut tmxmove, &mut tmymove);
        }
        w.mobjs[id].momx = tmxmove;
        w.mobjs[id].momy = tmymove;
        let (tx, ty) = (w.mobjs[id].x.wrapping_add(tmxmove), w.mobjs[id].y.wrapping_add(tmymove));
        if !try_move(w, id, tx, ty) {
            continue; // retry
        }
        return;
    }
    // stairstep
    let m = &w.mobjs[id];
    let (x, y2) = (m.x, m.y.wrapping_add(m.momy));
    if !try_move(w, id, x, y2) {
        let m = &w.mobjs[id];
        let (x2, y) = (m.x.wrapping_add(m.momx), m.y);
        try_move(w, id, x2, y);
    }
}

/// Turn the rest along the wall (ch05 §6 step 5).
fn hit_slide_line(w: &World, id: MobjId, ld: usize, tmxmove: &mut Fixed, tmymove: &mut Fixed) {
    let l = &w.level.lines[ld];
    if l.slopetype == SlopeType::Horizontal {
        *tmymove = 0;
        return;
    }
    if l.slopetype == SlopeType::Vertical {
        *tmxmove = 0;
        return;
    }
    let side = point_on_line_side(&w.level, w.mobjs[id].x, w.mobjs[id].y, ld);
    let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
    if side == 1 {
        lineangle = lineangle.wrapping_add(ANG180);
    }
    let moveangle = point_to_angle2(0, 0, *tmxmove, *tmymove);
    let mut deltaangle = moveangle.wrapping_sub(lineangle);
    if deltaangle > ANG180 {
        deltaangle = deltaangle.wrapping_add(ANG180);
    }
    let la = fine(lineangle);
    let da = fine(deltaangle);
    let movelen = approx_distance(*tmxmove, *tmymove);
    let newlen = fixed_mul(movelen, finecosine(da));
    *tmxmove = fixed_mul(newlen, finecosine(la));
    *tmymove = fixed_mul(newlen, finesine(la));
}

/// Shooter values for aims and shots: (x, y, z, height); none acts as an object of height 0 at 0,0,0.
fn shooter_pos(w: &World, id: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
    match id {
        Some(i) => {
            let m = &w.mobjs[i];
            (m.x, m.y, m.z, m.height)
        }
        None => (0, 0, 0, 0),
    }
}

/// Aiming (ch05 §8): returns the slope; sets `linetarget` and `attackrange`.
pub fn aim_line_attack(w: &mut World, id: MobjId, angle: Angle, distance: Fixed) -> Fixed {
    aim_line_attack_from(w, Some(id), angle, distance)
}

/// Aiming (ch05 §8) with an optional shooter ("an aim without a shooter").
pub fn aim_line_attack_from(w: &mut World, shooter: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
    let an = fine(angle);
    let (sx, sy, sz, sh) = shooter_pos(w, shooter);
    let x2 = sx.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
    let y2 = sy.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
    let shootz = sz.wrapping_add(sh >> 1).wrapping_add(8 * FRACUNIT);
    let mut topslope: Fixed = 100 * FRACUNIT / 160;
    let mut bottomslope: Fixed = -100 * FRACUNIT / 160;
    let mut aimslope: Fixed = 0;
    w.attackrange = distance;
    w.linetarget = None;
    path_traverse(w, sx, sy, x2, y2, PathMode::LinesAndThings, &mut |w: &mut World, _t: &DivLine, ic: &Intercept| {
        match ic.kind {
            InterceptKind::Line(li) => {
                if w.level.lines[li].flags & ML_TWOSIDED == 0 {
                    return false;
                }
                line_opening(w, li);
                if w.openbottom >= w.opentop {
                    return false;
                }
                let dist = fixed_mul(w.attackrange, ic.frac);
                let (fdiff, cdiff) = heights_differ(w, li);
                if fdiff {
                    let slope = fixed_div(w.openbottom.wrapping_sub(shootz), dist);
                    if slope > bottomslope {
                        bottomslope = slope;
                    }
                }
                if cdiff {
                    let slope = fixed_div(w.opentop.wrapping_sub(shootz), dist);
                    if slope < topslope {
                        topslope = slope;
                    }
                }
                topslope > bottomslope
            }
            InterceptKind::Thing(th) => {
                if Some(th) == shooter {
                    return true;
                }
                let m = &w.mobjs[th];
                if m.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(w.attackrange, ic.frac);
                let mut thingtopslope = fixed_div(m.z.wrapping_add(m.height).wrapping_sub(shootz), dist);
                if thingtopslope < bottomslope {
                    return true;
                }
                let mut thingbottomslope = fixed_div(m.z.wrapping_sub(shootz), dist);
                if thingbottomslope > topslope {
                    return true;
                }
                if thingtopslope > topslope {
                    thingtopslope = topslope;
                }
                if thingbottomslope < bottomslope {
                    thingbottomslope = bottomslope;
                }
                aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
                w.linetarget = Some(th);
                false
            }
        }
    });
    if w.linetarget.is_some() { aimslope } else { 0 }
}

/// Whether floors / ceilings of a line's two sectors differ. A line without a back side counts as differing in both.
fn heights_differ(w: &World, li: usize) -> (bool, bool) {
    let l = &w.level.lines[li];
    match l.backsector {
        Some(b) => {
            let f = &w.level.sectors[l.frontsector];
            let b = &w.level.sectors[b];
            (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
        }
        None => (true, true),
    }
}

/// A shot (ch05 §9): puffs, blood, damage, shooting lines.
pub fn line_attack(w: &mut World, id: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
    let an = fine(angle);
    let (sx, sy, sz, sh) = shooter_pos(w, Some(id));
    let x2 = sx.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
    let y2 = sy.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
    let shootz = sz.wrapping_add(sh >> 1).wrapping_add(8 * FRACUNIT);
    w.attackrange = distance;
    let aimslope = slope;
    path_traverse(w, sx, sy, x2, y2, PathMode::LinesAndThings, &mut |w: &mut World, trace: &DivLine, ic: &Intercept| {
        let hit_point = |w: &World, back: Fixed| -> (Fixed, Fixed, Fixed) {
            let frac = ic.frac.wrapping_sub(fixed_div(back, w.attackrange));
            let x = trace.x.wrapping_add(fixed_mul(trace.dx, frac));
            let y = trace.y.wrapping_add(fixed_mul(trace.dy, frac));
            let z = shootz.wrapping_add(fixed_mul(aimslope, fixed_mul(frac, w.attackrange)));
            (x, y, z)
        };
        match ic.kind {
            InterceptKind::Line(li) => {
                if w.level.lines[li].special != 0 {
                    spec::shoot_special_line(w, id, li);
                }
                let mut hit = w.level.lines[li].flags & ML_TWOSIDED == 0;
                if !hit {
                    line_opening(w, li);
                    let dist = fixed_mul(w.attackrange, ic.frac);
                    let (fdiff, cdiff) = heights_differ(w, li);
                    if fdiff && fixed_div(w.openbottom.wrapping_sub(shootz), dist) > aimslope {
                        hit = true;
                    } else if cdiff && fixed_div(w.opentop.wrapping_sub(shootz), dist) < aimslope {
                        hit = true;
                    }
                }
                if !hit {
                    return true;
                }
                let (x, y, z) = hit_point(w, 4 * FRACUNIT);
                let l = &w.level.lines[li];
                let front = &w.level.sectors[l.frontsector];
                if front.ceilingpic == w.skyflatnum {
                    if z > front.ceilingheight {
                        return false;
                    }
                    if let Some(b) = l.backsector {
                        if w.level.sectors[b].ceilingpic == w.skyflatnum {
                            return false;
                        }
                    }
                }
                mobj::spawn_puff(w, x, y, z);
                false
            }
            InterceptKind::Thing(th) => {
                if th == id {
                    return true;
                }
                let m = &w.mobjs[th];
                if m.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(w.attackrange, ic.frac);
                let thingtopslope = fixed_div(m.z.wrapping_add(m.height).wrapping_sub(shootz), dist);
                if thingtopslope < aimslope {
                    return true;
                }
                let thingbottomslope = fixed_div(m.z.wrapping_sub(shootz), dist);
                if thingbottomslope > aimslope {
                    return true;
                }
                let (x, y, z) = hit_point(w, 10 * FRACUNIT);
                if w.mobjs[th].flags & MF_NOBLOOD != 0 {
                    mobj::spawn_puff(w, x, y, z);
                } else {
                    mobj::spawn_blood(w, x, y, z, damage);
                }
                if damage != 0 {
                    inter::damage_mobj(w, th, Some(id), Some(id), damage);
                }
                false
            }
        }
    });
}

/// Using lines (ch05 §10) by an object (a player's body, or a host — VARIANT §4 step 6).
pub fn use_lines(w: &mut World, id: MobjId) {
    let m = &w.mobjs[id];
    let an = fine(m.angle);
    let (x1, y1) = (m.x, m.y);
    let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
    let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
    path_traverse(w, x1, y1, x2, y2, PathMode::Lines, &mut |w: &mut World, _t: &DivLine, ic: &Intercept| {
        let InterceptKind::Line(li) = ic.kind else { return true };
        if w.level.lines[li].special == 0 {
            line_opening(w, li);
            if w.openrange <= 0 {
                w.start_sound(Some(id), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let side = point_on_line_side(&w.level, w.mobjs[id].x, w.mobjs[id].y, li);
        spec::use_special_line(w, id, li, side);
        false
    });
}

/// A blast (ch05 §11) at `spot`, blamed on `source`.
pub fn radius_attack(w: &mut World, spot: MobjId, source: Option<MobjId>, damage: i32) {
    let dist = damage.wrapping_shl(FRACBITS as u32);
    let (sx, sy) = (w.mobjs[spot].x, w.mobjs[spot].y);
    let (ox, oy) = (w.level.bmaporgx, w.level.bmaporgy);
    let yh = sy.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
    let yl = sy.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
    let xh = sx.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
    let xl = sx.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
    for y in yl..=yh {
        for x in xl..=xh {
            block_things_iterator(w, x, y, &mut |w: &mut World, t: MobjId| {
                let m = &w.mobjs[t];
                if m.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                if m.typ == MT_CYBERDEMON || m.typ == MT_SPIDER_MASTERMIND {
                    return true;
                }
                let sp = &w.mobjs[spot];
                let dx = m.x.wrapping_sub(sp.x).wrapping_abs();
                let dy = m.y.wrapping_sub(sp.y).wrapping_abs();
                let d = if dx > dy { dx } else { dy };
                let mut d = d.wrapping_sub(m.radius) >> FRACBITS;
                if d < 0 {
                    d = 0;
                }
                if d >= damage {
                    return true;
                }
                if sight::check_sight(w, t, spot) {
                    inter::damage_mobj(w, t, Some(spot), source, damage - d);
                }
                true
            });
        }
    }
}

/// Height adjustment of one object (ch05 §12 step 1–3). Returns true if it fits.
fn thing_height_clip(w: &mut World, t: MobjId) -> bool {
    let onfloor = w.mobjs[t].z == w.mobjs[t].floorz;
    let (x, y) = (w.mobjs[t].x, w.mobjs[t].y);
    check_position(w, t, x, y);
    let (fz, cz) = (w.tmfloorz, w.tmceilingz);
    let m = &mut w.mobjs[t];
    m.floorz = fz;
    m.ceilingz = cz;
    if onfloor {
        m.z = m.floorz;
    } else if m.z.wrapping_add(m.height) > m.ceilingz {
        m.z = m.ceilingz.wrapping_sub(m.height);
    }
    m.ceilingz.wrapping_sub(m.floorz) >= m.height
}

fn pit_change_sector(w: &mut World, t: MobjId) -> bool {
    if thing_height_clip(w, t) {
        return true;
    }
    if w.mobjs[t].health <= 0 {
        mobj::set_mobj_state(w, t, S_CRUSHED_REMAINS);
        let v12 = w.opts.version == GameVersion::V1_2;
        let m = &mut w.mobjs[t];
        if !v12 {
            m.flags &= !MF_SOLID;
        }
        m.height = 0;
        m.radius = 0;
        return true;
    }
    if w.mobjs[t].flags & MF_DROPPED != 0 {
        mobj::remove_mobj(w, t);
        return true;
    }
    if w.mobjs[t].flags & MF_SHOOTABLE == 0 {
        return true;
    }
    w.specs.nofit = true;
    if w.specs.crushchange && w.leveltime & 3 == 0 {
        inter::damage_mobj(w, t, None, None, 10);
        let m = &w.mobjs[t];
        let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
        let mo = mobj::spawn_mobj(w, x, y, z, MT_BLOOD);
        let sx = w.p_spread(12);
        w.mobjs[mo].momx = sx;
        let sy = w.p_spread(12);
        w.mobjs[mo].momy = sy;
    }
    true
}

/// Floors and ceilings that move (ch05 §12): returns true if something doesn't fit.
pub fn change_sector(w: &mut World, sector: usize, crunch: bool) -> bool {
    w.specs.nofit = false;
    w.specs.crushchange = crunch;
    let bb = w.level.sectors[sector].blockbox;
    for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
        for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
            block_things_iterator(w, x, y, &mut |w: &mut World, t: MobjId| pit_change_sector(w, t));
        }
    }
    w.specs.nofit
}
