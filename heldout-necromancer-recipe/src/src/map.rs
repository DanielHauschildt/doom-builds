//! Movement, collision, traces, shots, sight, blasts, crushing (chapter 05).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;

pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;

/// §1.1 side of a point relative to a map line: 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        if x <= l.v1.x { return (l.dy > 0) as i32; }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.v1.y { return (l.dx < 0) as i32; }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §1.2 side of a point relative to a divline.
pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &Divline) -> i32 {
    if l.dx == 0 {
        if x <= l.x { return (l.dy > 0) as i32; }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.y { return (l.dx < 0) as i32; }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
        if (l.dy ^ dx) as u32 & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// §1.3 side for the BSP walk.
pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> i32 {
    if n.dx == 0 {
        if x <= n.x { return (n.dy > 0) as i32; }
        return (n.dy < 0) as i32;
    }
    if n.dy == 0 {
        if y <= n.y { return (n.dx < 0) as i32; }
        return (n.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
        if (n.dy ^ dx) as u32 & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fixed_mul(n.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, n.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §13.3 sight side test: 0 front, 1 back, 2 on the line.
fn divline_side(x: Fixed, y: Fixed, nx: Fixed, ny: Fixed, ndx: Fixed, ndy: Fixed) -> i32 {
    if ndx == 0 {
        if x == nx { return 2; }
        if x <= nx { return (ndy > 0) as i32; }
        return (ndy < 0) as i32;
    }
    if ndy == 0 {
        if x == ny { return 2; }
        if y <= ny { return (ndx < 0) as i32; }
        return (ndx > 0) as i32;
    }
    let dx = x.wrapping_sub(nx);
    let dy = y.wrapping_sub(ny);
    let left = (ndy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(ndx >> FRACBITS);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

/// §1.4 crossing fraction of `v1` along `v2` (trace).
pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (mut p1, mut p2);
    match ld.slopetype {
        Slope::Horizontal => {
            p1 = (tmbox[BOXTOP] > ld.v1.y) as i32;
            p2 = (tmbox[BOXBOTTOM] > ld.v1.y) as i32;
            if ld.dx < 0 { p1 ^= 1; p2 ^= 1; }
        }
        Slope::Vertical => {
            p1 = (tmbox[BOXRIGHT] < ld.v1.x) as i32;
            p2 = (tmbox[BOXLEFT] < ld.v1.x) as i32;
            if ld.dy < 0 { p1 ^= 1; p2 ^= 1; }
        }
        Slope::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        Slope::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThingIter { Check, Stomp, Radius, ChangeSector, VileCheck }

impl Game {
    // ---------- positions ----------
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        let nodes = &self.level.nodes;
        if nodes.is_empty() { return 0; }
        let mut nodenum = nodes.len() - 1;
        loop {
            if nodenum & 0x8000 != 0 { return nodenum & 0x7fff; }
            let n = &nodes[nodenum];
            let side = point_on_node_side(x, y, n) as usize;
            nodenum = n.children[side] as usize;
        }
    }

    fn block_index(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let bx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
        let by = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
        if bx >= 0 && bx < self.level.bmapwidth && by >= 0 && by < self.level.bmapheight {
            let i = (by * self.level.bmapwidth + bx) as usize;
            if i < self.level.blocklinks.len() { return Some(i); }
        }
        None
    }

    pub fn unset_thing_position(&mut self, t: usize) {
        let m = self.mobjs[t].clone();
        if m.flags & MF_NOSECTOR == 0 {
            if let Some(n) = m.snext { self.mobjs[n].sprev = m.sprev; }
            if let Some(p) = m.sprev { self.mobjs[p].snext = m.snext; } else {
                let sec = self.level.subsectors[m.subsector].sector;
                if self.level.sectors[sec].thinglist == Some(t) || true { self.level.sectors[sec].thinglist = m.snext; }
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = m.bnext { self.mobjs[n].bprev = m.bprev; }
            if let Some(p) = m.bprev { self.mobjs[p].bnext = m.bnext; } else if let Some(i) = self.block_index(m.x, m.y) {
                self.level.blocklinks[i] = m.bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, t: usize) {
        let (x, y, flags) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let ss = self.point_in_subsector(x, y);
        self.mobjs[t].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.level.subsectors[ss].sector;
            let head = self.level.sectors[sec].thinglist;
            self.mobjs[t].sprev = None;
            self.mobjs[t].snext = head;
            if let Some(h) = head { self.mobjs[h].sprev = Some(t); }
            self.level.sectors[sec].thinglist = Some(t);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(i) = self.block_index(x, y) {
                let head = self.level.blocklinks[i];
                self.mobjs[t].bprev = None;
                self.mobjs[t].bnext = head;
                if let Some(h) = head { self.mobjs[h].bprev = Some(t); }
                self.level.blocklinks[i] = Some(t);
            } else {
                self.mobjs[t].bnext = None;
                self.mobjs[t].bprev = None;
            }
        }
    }

    // ---------- iterators ----------
    fn block_things_iterator(&mut self, x: i32, y: i32, f: ThingIter) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight { return true; }
        let i = (y * self.level.bmapwidth + x) as usize;
        if i >= self.level.blocklinks.len() { return true; }
        let mut cur = self.level.blocklinks[i];
        while let Some(m) = cur {
            let ok = match f {
                ThingIter::Check => self.pit_check_thing(m),
                ThingIter::Stomp => self.pit_stomp_thing(m),
                ThingIter::Radius => self.pit_radius_attack(m),
                ThingIter::ChangeSector => self.pit_change_sector(m),
                ThingIter::VileCheck => self.pit_vile_check(m),
            };
            if !ok { return false; }
            cur = self.mobjs[m].bnext;
        }
        true
    }

    /// Visits the lines of a cell; calls f for each not yet visited. Returns false if f stopped.
    fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        let Some(mut p) = self.level.block_list_start(x, y) else { return true; };
        loop {
            let Some(&v) = self.level.blockmaplump.get(p) else { return true; };
            if v == -1 { return true; }
            p += 1;
            let ln = v as u16 as usize;
            if ln >= self.level.lines.len() { continue; }
            if self.level.lines[ln].validcount == self.validcount { continue; }
            self.level.lines[ln].validcount = self.validcount;
            if !f(self, ln) { return false; }
        }
    }

    // ---------- opening ----------
    pub fn line_opening(&mut self, ln: usize) {
        let l = &self.level.lines[ln];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.level.sectors[l.frontsector.unwrap()];
        let back = &self.level.sectors[l.backsector.unwrap()];
        self.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    // ---------- position check (§3) ----------
    fn pit_check_thing(&mut self, thing: usize) -> bool {
        let tm = self.tmthing.unwrap();
        let th = &self.mobjs[thing];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 { return true; }
        let blockdist = th.radius.wrapping_add(self.mobjs[tm].radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist { return true; }
        if thing == tm { return true; }
        let tmo = self.mobjs[tm].clone();
        if tmo.flags & MF_SKULLFLY != 0 {
            let dmg = ((self.p_random() % 8) + 1) * self.mobjinfo[tmo.type_].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), dmg);
            let t2 = self.tmthing.unwrap();
            let m = &mut self.mobjs[t2];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0; m.momy = 0; m.momz = 0;
            let ss = self.mobjinfo[m.type_].spawnstate;
            self.set_mobj_state(t2, ss);
            return false;
        }
        if tmo.flags & MF_MISSILE != 0 {
            let th = &self.mobjs[thing];
            if tmo.z > th.z.wrapping_add(th.height) { return true; }
            if tmo.z.wrapping_add(tmo.height) < th.z { return true; }
            if let Some(src) = tmo.target {
                let st = self.mobjs[src].type_;
                let tt = th.type_;
                let same = st == tt || (st == MT_HELLKNIGHT && tt == MT_BARON) || (st == MT_BARON && tt == MT_HELLKNIGHT);
                let kin = !self.variant || ((self.mobjs[src].flags & MF_THRALL != 0) == (th.flags & MF_THRALL != 0));
                if same && !kin { self.vtrace(format_args!("kinship-differs missile {} from {} hits {}", tm, src, thing)); }
                if same && kin {
                    if thing == src { return true; }
                    if tt != MT_PLAYER { return false; }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 { return th.flags & MF_SOLID == 0; }
            let dmg = ((self.p_random() % 8) + 1) * self.mobjinfo[tmo.type_].damage;
            self.damage_mobj(thing, Some(tm), tmo.target, dmg);
            return false;
        }
        let th = &self.mobjs[thing];
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 { self.touch_special_thing(thing, tm); }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = &self.level.lines[ld];
        let b = self.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] { return true; }
        if box_on_line_side(&self.tmbbox, l) != -1 { return true; }
        if l.backsector.is_none() { return false; }
        let tm = self.tmthing.unwrap();
        if self.mobjs[tm].flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 { return false; }
            if self.mobjs[tm].player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        let special = l.special;
        self.line_opening(ld);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = Some(ld);
        }
        if self.openbottom > self.tmfloorz { self.tmfloorz = self.openbottom; }
        if self.lowfloor < self.tmdropoffz { self.tmdropoffz = self.lowfloor; }
        if special != 0 { self.add_spechit(ld); }
        true
    }

    fn add_spechit(&mut self, ld: usize) {
        let n = self.numspechit.max(0) as usize;
        if self.spechit.len() > n { self.spechit.truncate(n); }
        while self.spechit.len() < n { self.spechit.push(0); }
        self.spechit.push(ld);
        if n >= 8 {
            let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match n - 8 {
                0 => self.tmbbox[BOXTOP] = v,
                1 => self.tmbbox[BOXBOTTOM] = v,
                2 => self.tmbbox[BOXLEFT] = v,
                3 => self.tmbbox[BOXRIGHT] = v,
                4 => { if self.in_change_sector { self.crushchange = true; } }
                5 => { if self.in_change_sector { self.nofit = false; } }
                _ => {}
            }
        }
        self.numspechit = n as i32 + 1;
    }

    /// P_CheckPosition
    pub fn check_position(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount = self.validcount.wrapping_add(1);
        self.numspechit = 0;
        self.spechit.clear();
        if self.tmflags & MF_NOCLIP != 0 { return true; }
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingIter::Check) { return false; }
            }
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, ld| g.pit_check_line(ld)) { return false; }
            }
        }
        true
    }

    /// P_TryMove
    pub fn try_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) { return false; }
        let f = self.mobjs[thing].flags;
        if f & MF_NOCLIP == 0 {
            let m = &self.mobjs[thing];
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < m.height { return false; }
            self.floatok = true;
            if f & MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(m.z) < m.height { return false; }
            if f & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT { return false; }
            if f & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let oldx = self.mobjs[thing].x;
        let oldy = self.mobjs[thing].y;
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 { break; }
                if self.numspechit < 0 { break; }
                let idx = self.numspechit as usize;
                let Some(&ld) = self.spechit.get(idx) else { continue; };
                let l = &self.level.lines[ld];
                let side = point_on_line_side(self.mobjs[thing].x, self.mobjs[thing].y, l);
                let oldside = point_on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    // ---------- teleport placement (§5) ----------
    fn pit_stomp_thing(&mut self, thing: usize) -> bool {
        let tm = self.tmthing.unwrap();
        let th = &self.mobjs[thing];
        if th.flags & MF_SHOOTABLE == 0 { return true; }
        let blockdist = th.radius.wrapping_add(self.mobjs[tm].radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist { return true; }
        if thing == tm { return true; }
        if self.mobjs[tm].player.is_none() && self.gamemap != 30 { return false; }
        self.damage_mobj(thing, Some(tm), Some(tm), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount = self.validcount.wrapping_add(1);
        self.numspechit = 0;
        self.spechit.clear();
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingIter::Stomp) { return false; }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---------- traces (§7) ----------
    fn add_intercept(&mut self, frac: Fixed, is_line: bool, idx: usize) {
        self.intercepts.push(Intercept { frac, is_line, idx });
        let n = self.intercepts.len();
        if n > 130 {
            let kind = is_line as i32;
            let lo = (frac as u32 & 0xffff) as u16 as i16;
            let hi = ((frac as u32) >> 16) as u16 as i16;
            match n {
                131 => self.openbottom = kind,
                143 => self.bulletslope = kind,
                145 => { self.playerstarts[0].angle = lo; self.playerstarts[0].type_ = hi; self.playerstarts[0].options = kind as i16; self.playerstarts[1].x = 0; }
                146 => { self.playerstarts[1].type_ = lo; self.playerstarts[1].options = hi; self.playerstarts[2].x = kind as i16; self.playerstarts[2].y = 0; }
                147 => { self.playerstarts[2].options = lo; self.playerstarts[3].x = hi; self.playerstarts[3].y = kind as i16; self.playerstarts[3].angle = 0; }
                148 => self.level.bmapwidth = kind,
                149 => { self.level.bmaporgx = frac; self.level.bmaporgy = kind; }
                150 => self.level.bmapheight = frac,
                _ => {}
            }
        }
    }

    fn pit_add_line_intercepts(&mut self, ld: usize) -> bool {
        let l = &self.level.lines[ld];
        let t = self.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(l.v1.x, l.v1.y, &t);
            s2 = point_on_divline_side(l.v2.x, l.v2.y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, l);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), l);
        }
        if s1 == s2 { return true; }
        let dl = Divline { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 { return true; }
        self.add_intercept(frac, true, ld);
        true
    }

    fn pit_add_thing_intercepts(&mut self, thing: usize) {
        let t = self.trace;
        let m = &self.mobjs[thing];
        let tracepositive = (t.dx ^ t.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x.wrapping_sub(m.radius); y1 = m.y.wrapping_add(m.radius);
            x2 = m.x.wrapping_add(m.radius); y2 = m.y.wrapping_sub(m.radius);
        } else {
            x1 = m.x.wrapping_sub(m.radius); y1 = m.y.wrapping_sub(m.radius);
            x2 = m.x.wrapping_add(m.radius); y2 = m.y.wrapping_add(m.radius);
        }
        let s1 = point_on_divline_side(x1, y1, &t);
        let s2 = point_on_divline_side(x2, y2, &t);
        if s1 == s2 { return; }
        let dl = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 { return; }
        self.add_intercept(frac, false, thing);
    }

    /// P_PathTraverse. Returns false if the traverser stopped.
    pub fn path_traverse(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, addthings: bool, trav: Trav) -> bool {
        self.validcount = self.validcount.wrapping_add(1);
        self.intercepts.clear();
        let mut x1 = x1;
        let mut y1 = y1;
        if (x1.wrapping_sub(self.level.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(self.level.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        self.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(self.level.bmaporgx);
        let y1 = y1.wrapping_sub(self.level.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(self.level.bmaporgx);
        let y2 = y2.wrapping_sub(self.level.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mut partial, ystep);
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
        let (mapystep, xstep);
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
        for _ in 0..64 {
            self.block_lines_iterator(mapx, mapy, &mut |g, ld| g.pit_add_line_intercepts(ld));
            if addthings {
                // objects of this cell, in list order
                if mapx >= 0 && mapy >= 0 && mapx < self.level.bmapwidth && mapy < self.level.bmapheight {
                    let i = (mapy * self.level.bmapwidth + mapx) as usize;
                    if i < self.level.blocklinks.len() {
                        let mut cur = self.level.blocklinks[i];
                        while let Some(m) = cur {
                            self.pit_add_thing_intercepts(m);
                            cur = self.mobjs[m].bnext;
                        }
                    }
                }
            }
            if mapx == xt2 && mapy == yt2 { break; }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        self.traverse_intercepts(trav, FRACUNIT)
    }

    fn traverse_intercepts(&mut self, trav: Trav, maxfrac: Fixed) -> bool {
        let count = self.intercepts.len();
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = 0;
            for (i, ic) in self.intercepts.iter().enumerate() {
                if ic.frac < dist { dist = ic.frac; best = i; }
            }
            if dist > maxfrac { return true; }
            let ic = self.intercepts[best];
            let cont = match trav {
                Trav::Aim => self.ptr_aim_traverse(ic),
                Trav::Shoot => self.ptr_shoot_traverse(ic),
                Trav::Use => self.ptr_use_traverse(ic),
                Trav::Slide => self.ptr_slide_traverse(ic),
            };
            if !cont { return false; }
            if best < self.intercepts.len() { self.intercepts[best].frac = i32::MAX; }
        }
        true
    }

    // ---------- sliding (§6) ----------
    fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        if !ic.is_line { return true; }
        let li = ic.idx;
        let sm = self.slidemo;
        let blocking;
        if self.level.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, &self.level.lines[li]) != 0 { return true; }
            blocking = true;
        } else {
            self.line_opening(li);
            let m = &self.mobjs[sm];
            blocking = self.openrange < m.height
                || self.opentop.wrapping_sub(m.z) < m.height
                || self.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
        }
        if !blocking { return true; }
        if ic.frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.secondslideline = self.bestslideline;
            self.bestslidefrac = ic.frac;
            self.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = &self.level.lines[ld];
        if l.slopetype == Slope::Horizontal { self.tmymove = 0; return; }
        if l.slopetype == Slope::Vertical { self.tmxmove = 0; return; }
        let sm = &self.mobjs[self.slidemo];
        let side = point_on_line_side(sm.x, sm.y, l);
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 { deltaangle = deltaangle.wrapping_add(ANG180); }
        let la = fineidx(lineangle);
        let da = fineidx(deltaangle);
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: usize) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 { self.stairstep(mo); return; }
            let m = &self.mobjs[mo];
            let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
            let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
            let (momx, momy) = (m.momx, m.momy);
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), false, Trav::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), false, Trav::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), false, Trav::Slide);
            if self.bestslidefrac == FRACUNIT + 1 { self.stairstep(mo); return; }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let m = &self.mobjs[mo];
                let newx = fixed_mul(m.momx, self.bestslidefrac);
                let newy = fixed_mul(m.momy, self.bestslidefrac);
                let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                if !self.try_move(mo, tx, ty) { self.stairstep(mo); return; }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
            if self.bestslidefrac <= 0 { return; }
            let m = &self.mobjs[mo];
            self.tmxmove = fixed_mul(m.momx, self.bestslidefrac);
            self.tmymove = fixed_mul(m.momy, self.bestslidefrac);
            if let Some(l) = self.bestslideline { self.hit_slide_line(l); }
            let m = &mut self.mobjs[mo];
            m.momx = self.tmxmove;
            m.momy = self.tmymove;
            let (tx, ty) = (m.x.wrapping_add(self.tmxmove), m.y.wrapping_add(self.tmymove));
            if self.try_move(mo, tx, ty) { return; }
        }
    }

    fn stairstep(&mut self, mo: usize) {
        let m = &self.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    // ---------- aiming and shooting (§8, §9) ----------
    fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        if ic.is_line {
            let li = ic.idx;
            if self.level.lines[li].flags & ML_TWOSIDED == 0 { return false; }
            self.line_opening(li);
            if self.openbottom >= self.opentop { return false; }
            let dist = fixed_mul(self.attackrange, ic.frac);
            let l = &self.level.lines[li];
            let (fdiff, cdiff) = match l.backsector {
                Some(b) => {
                    let f = &self.level.sectors[l.frontsector.unwrap()];
                    let b = &self.level.sectors[b];
                    (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
                }
                None => (true, true),
            };
            if fdiff {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope { self.bottomslope = slope; }
            }
            if cdiff {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope { self.topslope = slope; }
            }
            if self.topslope <= self.bottomslope { return false; }
            return true;
        }
        let th = ic.idx;
        if Some(th) == self.shootthing { return true; }
        let m = &self.mobjs[th];
        if m.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(self.attackrange, ic.frac);
        let mut thingtopslope = fixed_div(m.z.wrapping_add(m.height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.bottomslope { return true; }
        let mut thingbottomslope = fixed_div(m.z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.topslope { return true; }
        if thingtopslope > self.topslope { thingtopslope = self.topslope; }
        if thingbottomslope < self.bottomslope { thingbottomslope = self.bottomslope; }
        self.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
        self.linetarget = Some(th);
        false
    }

    fn shooter_pos(&self, t1: Option<usize>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 { Some(t) => { let m = &self.mobjs[t]; (m.x, m.y, m.z, m.height) } None => (0, 0, 0, 0) }
    }

    /// P_AimLineAttack
    pub fn aim_line_attack(&mut self, t1: Option<usize>, angle: Angle, distance: Fixed) -> Fixed {
        let an = fineidx(angle);
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, true, Trav::Aim);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        if ic.is_line {
            let li = ic.idx;
            if self.level.lines[li].special != 0 {
                if let Some(st) = self.shootthing { self.shoot_special_line(st, li); }
            }
            let mut hit = false;
            if self.level.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fixed_mul(self.attackrange, ic.frac);
                let l = &self.level.lines[li];
                let (fdiff, cdiff) = match l.backsector {
                    Some(b) => {
                        let f = &self.level.sectors[l.frontsector.unwrap()];
                        let b = &self.level.sectors[b];
                        (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
                    }
                    None => (true, true),
                };
                if fdiff {
                    let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                    if slope > self.aimslope { hit = true; }
                }
                if !hit && cdiff {
                    let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                    if slope < self.aimslope { hit = true; }
                }
            }
            if !hit { return true; }
            let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
            let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
            let l = &self.level.lines[li];
            let fs = &self.level.sectors[l.frontsector.unwrap()];
            if fs.ceilingpic == self.skyflatnum {
                if z > fs.ceilingheight { return false; }
                if let Some(b) = l.backsector {
                    if self.level.sectors[b].ceilingpic == self.skyflatnum { return false; }
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = ic.idx;
        if Some(th) == self.shootthing { return true; }
        let m = &self.mobjs[th];
        if m.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(self.attackrange, ic.frac);
        let thingtopslope = fixed_div(m.z.wrapping_add(m.height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.aimslope { return true; }
        let thingbottomslope = fixed_div(m.z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.aimslope { return true; }
        let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        if self.mobjs[th].flags & MF_NOBLOOD != 0 {
            self.spawn_puff(x, y, z);
        } else {
            let d = self.la_damage;
            self.spawn_blood(x, y, z, d);
        }
        if self.la_damage != 0 {
            let st = self.shootthing;
            let d = self.la_damage;
            self.damage_mobj(th, st, st, d);
        }
        false
    }

    /// P_LineAttack
    pub fn line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = fineidx(angle);
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let m = &self.mobjs[t1];
        let (x, y) = (m.x, m.y);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, true, Trav::Shoot);
    }

    // ---------- using (§10) ----------
    fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        if !ic.is_line { return true; }
        let li = ic.idx;
        if self.level.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                self.start_sound(SoundOrigin::Mobj(self.usething), crate::info::SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = self.usething;
        let side = point_on_line_side(self.mobjs[u].x, self.mobjs[u].y, &self.level.lines[li]);
        self.use_special_line(u, li, side);
        false
    }

    pub fn use_lines(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.usething = mo;
        let m = &self.mobjs[mo];
        let an = fineidx(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, false, Trav::Use);
    }

    // ---------- blasts (§11) ----------
    fn pit_radius_attack(&mut self, thing: usize) -> bool {
        let m = &self.mobjs[thing];
        if m.flags & MF_SHOOTABLE == 0 { return true; }
        if m.type_ == MT_CYBERDEMON || m.type_ == MT_SPIDERMASTERMIND { return true; }
        let bs = &self.mobjs[self.bombspot];
        let dx = m.x.wrapping_sub(bs.x).wrapping_abs();
        let dy = m.y.wrapping_sub(bs.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(m.radius) >> FRACBITS;
        if dist < 0 { dist = 0; }
        if dist >= self.bombdamage { return true; }
        if self.check_sight(thing, self.bombspot) {
            let (spot, src, d) = (self.bombspot, self.bombsource, self.bombdamage);
            self.damage_mobj(thing, Some(spot), src, d - dist);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: usize, source: Option<usize>, damage: i32) {
        let dist = damage.wrapping_shl(FRACBITS as u32);
        let m = &self.mobjs[spot];
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let yh = m.y.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yl = m.y.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let xh = m.x.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xl = m.x.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, ThingIter::Radius);
            }
        }
    }

    // ---------- moving floors and ceilings (§12) ----------
    fn thing_height_clip(&mut self, thing: usize) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    fn pit_change_sector(&mut self, thing: usize) -> bool {
        if self.thing_height_clip(thing) { return true; }
        if self.mobjs[thing].health <= 0 {
            self.set_mobj_state(thing, S_GIBS);
            let m = &mut self.mobjs[thing];
            if self.gameversion != GameVersion::V1_2 { m.flags &= !MF_SOLID; }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[thing].flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if self.mobjs[thing].flags & MF_SHOOTABLE == 0 { return true; }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, MT_BLOOD);
            let a = self.p_subrandom();
            self.mobjs[mo].momx = a << 12;
            let b = self.p_subrandom();
            self.mobjs[mo].momy = b << 12;
        }
        true
    }

    /// P_ChangeSector: returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        self.in_change_sector = true;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, ThingIter::ChangeSector);
            }
        }
        self.in_change_sector = false;
        self.nofit
    }

    // ---------- sight (§13) ----------
    fn cross_subsector(&mut self, num: usize) -> bool {
        let Some(sub) = self.level.subsectors.get(num).copied() else { return true; };
        for i in 0..sub.numlines {
            let segi = sub.firstline + i;
            if segi >= self.level.segs.len() { break; }
            let ln = self.level.segs[segi].linedef;
            if self.level.lines[ln].validcount == self.validcount { continue; }
            self.level.lines[ln].validcount = self.validcount;
            let l = &self.level.lines[ln];
            let (v1, v2) = (l.v1, l.v2);
            let st = self.strace;
            let s1 = divline_side(v1.x, v1.y, st.x, st.y, st.dx, st.dy);
            let s2 = divline_side(v2.x, v2.y, st.x, st.y, st.dx, st.dy);
            if s1 == s2 { continue; }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(st.x, st.y, divl.x, divl.y, divl.dx, divl.dy);
            let s2 = divline_side(self.t2x, self.t2y, divl.x, divl.y, divl.dx, divl.dy);
            if s1 == s2 { continue; }
            if l.flags & ML_TWOSIDED == 0 { return false; }
            let seg = &self.level.segs[segi];
            let Some(bsec) = seg.backsector else { return false; };
            let front = &self.level.sectors[seg.frontsector];
            let back = &self.level.sectors[bsec];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&st, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.s_bottomslope { self.s_bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.s_topslope { self.s_topslope = slope; }
            }
            if self.s_topslope <= self.s_bottomslope { return false; }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum & 0x8000 != 0 || bspnum < 0 {
            if bspnum == -1 { return self.cross_subsector(0); }
            return self.cross_subsector((bspnum & 0x7fff) as usize);
        }
        let n = self.level.nodes[bspnum as usize];
        let st = self.strace;
        let mut side = divline_side(st.x, st.y, n.x, n.y, n.dx, n.dy);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(n.children[side as usize] as i32) { return false; }
        if side == divline_side(self.t2x, self.t2y, n.x, n.y, n.dx, n.dy) { return true; }
        self.cross_bsp_node(n.children[(side ^ 1) as usize] as i32)
    }

    /// P_CheckSight
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let s1 = self.mo_sector(t1);
        let s2 = self.mo_sector(t2);
        let pnum = s1 * self.level.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if self.level.reject.get(bytenum).copied().unwrap_or(0) & bitnum != 0 { return false; }
        self.validcount = self.validcount.wrapping_add(1);
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.s_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.s_bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        let root = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(root)
    }

    // ---------- arch-vile corpse check ----------
    fn pit_vile_check(&mut self, thing: usize) -> bool {
        let m = &self.mobjs[thing];
        if m.flags & MF_CORPSE == 0 { return true; }
        if m.tics != -1 { return true; }
        let info = &self.mobjinfo[m.type_];
        if info.raisestate == S_NULL { return true; }
        let maxdist = info.radius.wrapping_add(self.mobjinfo[MT_ARCHVILE].radius);
        if m.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || m.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist { return true; }
        self.corpsehit = Some(thing);
        {
            let m = &mut self.mobjs[thing];
            m.momx = 0;
            m.momy = 0;
            m.height = m.height.wrapping_shl(2);
        }
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        let check = self.check_position(thing, x, y);
        self.mobjs[thing].height >>= 2;
        !check
    }

    /// Searches cells for a raisable corpse near (viletryx, viletryy). Returns true if found.
    pub fn vile_search(&mut self, xl: i32, xh: i32, yl: i32, yh: i32) -> bool {
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingIter::VileCheck) { return true; }
            }
        }
        false
    }
}
