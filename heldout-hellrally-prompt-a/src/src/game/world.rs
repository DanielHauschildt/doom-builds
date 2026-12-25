//! The world: map objects, movement and collision (P_Map / P_Mobj equivalents).

use super::level::*;
use crate::fixed::*;
use crate::info::*;
use std::sync::Arc;

pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Decor,
    Kart,
    Rocket,
    Plasma,
    Slick,
    Pack,
    Effect,
    Barrel,
    Marker,
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub kind: usize,
    pub role: Role,
    pub sprite: usize,
    pub frame: i32,
    pub tics: i32,
    pub state: usize,
    pub radius: Fixed,
    pub height: Fixed,
    pub flags: u32,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub subsector: usize,
    pub health: i32,
    pub target: Option<usize>,
    pub tracer: Option<usize>,
    pub owner: Option<usize>, // kart index that fired / dropped it
    pub kart: Option<usize>,
    pub validcount: i32,
    pub block: Option<usize>,
    pub timer: i32,
    pub age: i32,
    pub color: u8,
    pub spawn_x: Fixed,
    pub spawn_y: Fixed,
}

#[derive(Clone, Debug)]
pub struct SoundEvent {
    pub sfx: String,
    pub x: Fixed,
    pub y: Fixed,
    pub positional: bool,
    pub mobj: Option<usize>,
}

#[derive(Default, Clone)]
pub struct MoveCtx {
    pub bbox: [Fixed; 4],
    pub flags: u32,
    pub x: Fixed,
    pub y: Fixed,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub dropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub blockline: Option<usize>,
    pub blockthing: Option<usize>,
    pub spechit: Vec<usize>,
    pub touched: Vec<usize>,
    pub floatok: bool,
}

#[derive(Clone)]
pub struct World {
    pub info: Arc<Info>,
    pub level: Level,
    pub mobjs: Vec<Option<Mobj>>,
    pub free_slots: Vec<usize>,
    pub block_things: Vec<Vec<usize>>,
    pub validcount: i32,
    pub rng: crate::fixed::Rng,
    pub leveltime: i32,
    pub sounds: Vec<SoundEvent>,
    pub tm: MoveCtx,
    pub max_step: Fixed,
    pub thinkers: Vec<Option<super::specials::Thinker>>,
    pub buttons: Vec<super::specials::Button>,
    pub sky_flat: usize,
    pub texture_anim: Vec<usize>,
    pub flat_anim: Vec<usize>,
    pub anims: Vec<super::specials::Anim>,
    pub switch_list: Vec<(usize, usize)>,
    pub scrollers: Vec<usize>,
    pub exits_hit: Vec<(usize, i32)>, // (mobj, line special) exit touches this tic
    pub messages: Vec<String>,
    pub damage_events: Vec<DamageEvent>,
    pub crushed_karts: Vec<usize>,
    pub texture_heights: Vec<Fixed>,
    pub teleported: Vec<(usize, Angle)>,
    pub ledge_lines: Vec<usize>,
}

impl World {
    pub fn new(info: Arc<Info>, level: Level, sky_flat: usize) -> World {
        let nblocks = (level.bmapwidth * level.bmapheight).max(1) as usize;
        World {
            info,
            level,
            mobjs: Vec::new(),
            free_slots: Vec::new(),
            block_things: vec![Vec::new(); nblocks],
            validcount: 1,
            rng: crate::fixed::Rng::new(),
            leveltime: 0,
            sounds: Vec::new(),
            tm: MoveCtx::default(),
            max_step: 24 * FRACUNIT,
            thinkers: Vec::new(),
            buttons: Vec::new(),
            sky_flat,
            texture_anim: Vec::new(),
            flat_anim: Vec::new(),
            anims: Vec::new(),
            switch_list: Vec::new(),
            scrollers: Vec::new(),
            exits_hit: Vec::new(),
            messages: Vec::new(),
            damage_events: Vec::new(),
            crushed_karts: Vec::new(),
            texture_heights: Vec::new(),
            teleported: Vec::new(),
            ledge_lines: Vec::new(),
        }
    }

    #[inline]
    pub fn m(&self, id: usize) -> &Mobj {
        self.mobjs[id].as_ref().unwrap()
    }
    #[inline]
    pub fn mm(&mut self, id: usize) -> &mut Mobj {
        self.mobjs[id].as_mut().unwrap()
    }
    pub fn alive(&self, id: usize) -> bool {
        id < self.mobjs.len() && self.mobjs[id].is_some()
    }

    pub fn sound_at(&mut self, sfx: &str, x: Fixed, y: Fixed) {
        self.sounds.push(SoundEvent { sfx: sfx.to_string(), x, y, positional: true, mobj: None });
    }
    pub fn sound_mobj(&mut self, sfx: &str, id: usize) {
        let (x, y) = (self.m(id).x, self.m(id).y);
        self.sounds.push(SoundEvent { sfx: sfx.to_string(), x, y, positional: true, mobj: Some(id) });
    }
    pub fn sound_num(&mut self, n: usize, id: usize) {
        if n == 0 {
            return;
        }
        let name = self.info.sounds[n].clone();
        self.sound_mobj(&name, id);
    }

    // ---------------------------------------------------------------- spawning

    pub fn spawn(&mut self, x: Fixed, y: Fixed, z: Fixed, kind: usize, role: Role) -> usize {
        let mi = self.info.mobjs[kind].clone();
        let st = &self.info.states[mi.spawnstate];
        let ss = self.level.point_in_subsector(x, y);
        let sec = &self.level.sectors[self.level.subsectors[ss].sector];
        let (floorz, ceilingz) = (sec.floorheight, sec.ceilingheight);
        let zz = if z == ONFLOORZ {
            floorz
        } else if z == ONCEILINGZ {
            ceilingz - mi.height
        } else {
            z
        };
        let mo = Mobj {
            x,
            y,
            z: zz,
            angle: 0,
            momx: 0,
            momy: 0,
            momz: 0,
            kind,
            role,
            sprite: st.sprite,
            frame: st.frame,
            tics: st.tics,
            state: mi.spawnstate,
            radius: mi.radius,
            height: mi.height,
            flags: mi.flags,
            floorz,
            ceilingz,
            subsector: ss,
            health: mi.spawnhealth,
            target: None,
            tracer: None,
            owner: None,
            kart: None,
            validcount: 0,
            block: None,
            timer: 0,
            age: 0,
            color: 0,
            spawn_x: x,
            spawn_y: y,
        };
        let id = if let Some(s) = self.free_slots.pop() {
            self.mobjs[s] = Some(mo);
            s
        } else {
            self.mobjs.push(Some(mo));
            self.mobjs.len() - 1
        };
        self.link(id);
        id
    }

    pub fn remove(&mut self, id: usize) {
        if !self.alive(id) {
            return;
        }
        self.unlink(id);
        self.mobjs[id] = None;
        self.free_slots.push(id);
        // Clear dangling references.
        for m in self.mobjs.iter_mut().flatten() {
            if m.target == Some(id) {
                m.target = None;
            }
            if m.tracer == Some(id) {
                m.tracer = None;
            }
        }
    }

    fn block_of(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let bx = (x - self.level.bmaporgx) >> MAPBLOCKSHIFT;
        let by = (y - self.level.bmaporgy) >> MAPBLOCKSHIFT;
        if bx >= 0 && by >= 0 && bx < self.level.bmapwidth && by < self.level.bmapheight {
            Some((by * self.level.bmapwidth + bx) as usize)
        } else {
            None
        }
    }

    pub fn link(&mut self, id: usize) {
        let (x, y, flags) = {
            let m = self.m(id);
            (m.x, m.y, m.flags)
        };
        let ss = self.level.point_in_subsector(x, y);
        let blk = if flags & MF_NOBLOCKMAP == 0 { self.block_of(x, y) } else { None };
        if let Some(b) = blk {
            self.block_things[b].push(id);
        }
        let m = self.mm(id);
        m.subsector = ss;
        m.block = blk;
    }

    pub fn unlink(&mut self, id: usize) {
        if let Some(b) = self.m(id).block {
            if let Some(p) = self.block_things[b].iter().position(|&t| t == id) {
                self.block_things[b].swap_remove(p);
            }
        }
        self.mm(id).block = None;
    }

    pub fn set_position(&mut self, id: usize, x: Fixed, y: Fixed) {
        self.unlink(id);
        let m = self.mm(id);
        m.x = x;
        m.y = y;
        self.link(id);
    }

    pub fn sector_of(&self, id: usize) -> usize {
        self.level.subsectors[self.m(id).subsector].sector
    }

    /// P_SetMobjState. Returns false if the mobj was removed.
    pub fn set_state(&mut self, id: usize, mut state: usize) -> bool {
        loop {
            if state == 0 {
                self.remove(id);
                return false;
            }
            let st = self.info.states[state].clone();
            {
                let m = self.mm(id);
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            self.action(id, st.action);
            if !self.alive(id) {
                return false;
            }
            if self.m(id).tics != 0 {
                break;
            }
            state = st.next;
        }
        true
    }

    fn action(&mut self, id: usize, a: Action) {
        match a {
            Action::Explode => {
                let owner = self.m(id).owner;
                self.radius_attack(id, owner, 128);
            }
            Action::Scream => {
                let ds = self.info.mobjs[self.m(id).kind].deathsound;
                self.sound_num(ds, id);
            }
            Action::XScream => self.sound_mobj("slop", id),
            Action::Fall => {
                self.mm(id).flags &= !MF_SOLID;
            }
            Action::Pain => {
                let ps = self.info.mobjs[self.m(id).kind].painsound;
                self.sound_num(ps, id);
            }
            Action::PlayerScream => self.sound_mobj("pldeth", id),
            Action::Metal => self.sound_mobj("metal", id),
            Action::Hoof => self.sound_mobj("hoof", id),
            Action::BabyMetal => self.sound_mobj("bspwlk", id),
            _ => {}
        }
    }

    /// Advance the state machine of an ordinary (non-kart) mobj.
    pub fn tick_state(&mut self, id: usize) {
        let m = self.mm(id);
        if m.tics != -1 {
            m.tics -= 1;
            if m.tics <= 0 {
                let next = self.info.states[self.m(id).state].next;
                self.set_state(id, next);
            }
        }
    }

    // ---------------------------------------------------------------- collision

    fn line_opening(&self, li: usize) -> (Fixed, Fixed, Fixed, Fixed) {
        let l = &self.level.lines[li];
        let front = &self.level.sectors[l.frontsector];
        let back = match l.backsector {
            Some(b) => &self.level.sectors[b],
            None => return (0, 0, 0, 0),
        };
        let opentop = front.ceilingheight.min(back.ceilingheight);
        let (openbottom, lowfloor) = if front.floorheight > back.floorheight {
            (front.floorheight, back.floorheight)
        } else {
            (back.floorheight, front.floorheight)
        };
        (opentop, openbottom, opentop - openbottom, lowfloor)
    }

    /// P_CheckPosition. `ignore_karts`: karts don't block each other here
    /// (kart-to-kart bumps are resolved by the kart rules).
    pub fn check_position(&mut self, id: usize, x: Fixed, y: Fixed) -> bool {
        let (radius, flags, kind_role, z, height, target, owner) = {
            let m = self.m(id);
            (m.radius, m.flags, m.role, m.z, m.height, m.target, m.owner)
        };
        let mut tm = std::mem::take(&mut self.tm);
        tm.spechit.clear();
        tm.touched.clear();
        tm.flags = flags;
        tm.x = x;
        tm.y = y;
        tm.bbox = [y + radius, y - radius, x - radius, x + radius];
        tm.ceilingline = None;
        tm.blockline = None;
        tm.blockthing = None;
        let ss = self.level.point_in_subsector(x, y);
        let sec = &self.level.sectors[self.level.subsectors[ss].sector];
        tm.floorz = sec.floorheight;
        tm.dropoffz = sec.floorheight;
        tm.ceilingz = sec.ceilingheight;
        self.validcount += 1;
        let vc = self.validcount;
        if flags & MF_NOCLIP != 0 {
            self.tm = tm;
            return true;
        }
        let lv = &self.level;
        let xl = (tm.bbox[BOXLEFT] - lv.bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = (tm.bbox[BOXRIGHT] - lv.bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = (tm.bbox[BOXBOTTOM] - lv.bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = (tm.bbox[BOXTOP] - lv.bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
        let mut ok = true;
        // things
        'outer: for bx in xl.max(0)..=xh.min(lv.bmapwidth - 1) {
            for by in yl.max(0)..=yh.min(lv.bmapheight - 1) {
                let b = (by * lv.bmapwidth + bx) as usize;
                for &t in &self.block_things[b] {
                    if t == id {
                        continue;
                    }
                    let th = self.mobjs[t].as_ref().unwrap();
                    if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 && th.role != Role::Slick && th.role != Role::Pack {
                        continue;
                    }
                    let blockdist = th.radius + radius;
                    if (th.x - x).abs() >= blockdist || (th.y - y).abs() >= blockdist {
                        continue;
                    }
                    if flags & MF_MISSILE != 0 {
                        if z > th.z + th.height || z + height < th.z {
                            continue;
                        }
                        if Some(t) == target {
                            continue;
                        }
                        if let (Some(o), Some(k)) = (owner, th.kart) {
                            // a missile never hits its own kart
                            if o == k {
                                continue;
                            }
                        }
                        if th.flags & MF_SHOOTABLE == 0 {
                            if th.flags & MF_SOLID != 0 {
                                tm.blockthing = Some(t);
                                ok = false;
                                break 'outer;
                            }
                            continue;
                        }
                        tm.blockthing = Some(t);
                        ok = false;
                        break 'outer;
                    }
                    if kind_role == Role::Kart && (th.role == Role::Kart || th.role == Role::Slick || th.role == Role::Pack) {
                        if th.role != Role::Kart {
                            tm.touched.push(t);
                        }
                        continue;
                    }
                    if th.flags & MF_SPECIAL != 0 && th.flags & MF_SOLID == 0 {
                        continue;
                    }
                    if th.role == Role::Kart && kind_role != Role::Kart {
                        // decorations don't move; ignore
                    }
                    if th.flags & MF_SOLID != 0 && th.role != Role::Slick && th.role != Role::Pack {
                        tm.blockthing = Some(t);
                        ok = false;
                        break 'outer;
                    }
                }
            }
        }
        if !ok {
            self.tm = tm;
            return false;
        }
        // lines
        let xl = (tm.bbox[BOXLEFT] - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = (tm.bbox[BOXRIGHT] - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = (tm.bbox[BOXBOTTOM] - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = (tm.bbox[BOXTOP] - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let mut lines_to_check = Vec::new();
        for bx in xl.max(0)..=xh.min(lv.bmapwidth - 1) {
            for by in yl.max(0)..=yh.min(lv.bmapheight - 1) {
                let b = (by * lv.bmapwidth + bx) as usize;
                for &li in &lv.blockmap[b] {
                    lines_to_check.push(li);
                }
            }
        }
        for li in lines_to_check {
            if self.level.lines[li].validcount == vc {
                continue;
            }
            self.level.lines[li].validcount = vc;
            let ld = &self.level.lines[li];
            if tm.bbox[BOXRIGHT] <= ld.bbox[BOXLEFT]
                || tm.bbox[BOXLEFT] >= ld.bbox[BOXRIGHT]
                || tm.bbox[BOXTOP] <= ld.bbox[BOXBOTTOM]
                || tm.bbox[BOXBOTTOM] >= ld.bbox[BOXTOP]
            {
                continue;
            }
            if box_on_line_side(&tm.bbox, ld) != -1 {
                continue;
            }
            if ld.backsector.is_none() {
                tm.blockline = Some(li);
                ok = false;
                break;
            }
            if flags & MF_MISSILE == 0 {
                if ld.flags & ML_BLOCKING != 0 {
                    tm.blockline = Some(li);
                    ok = false;
                    break;
                }
                if ld.flags & ML_BLOCKMONSTERS != 0 && kind_role != Role::Kart {
                    tm.blockline = Some(li);
                    ok = false;
                    break;
                }
            }
            let special = ld.special;
            let (opentop, openbottom, _range, lowfloor) = self.line_opening(li);
            if opentop < tm.ceilingz {
                tm.ceilingz = opentop;
                tm.ceilingline = Some(li);
            }
            if openbottom > tm.floorz {
                tm.floorz = openbottom;
                tm.blockline = Some(li);
            }
            if lowfloor < tm.dropoffz {
                tm.dropoffz = lowfloor;
            }
            if special != 0 {
                tm.spechit.push(li);
            }
        }
        self.tm = tm;
        ok
    }

    /// P_TryMove. On success the mobj is moved and crossed special lines are
    /// returned in `self.tm.spechit` already processed by the caller.
    pub fn try_move(&mut self, id: usize, x: Fixed, y: Fixed) -> bool {
        self.tm.floatok = false;
        if !self.check_position(id, x, y) {
            return false;
        }
        let (flags, z, height) = {
            let m = self.m(id);
            (m.flags, m.z, m.height)
        };
        if flags & MF_NOCLIP == 0 {
            if self.tm.ceilingz - self.tm.floorz < height {
                return false;
            }
            self.tm.floatok = true;
            if flags & MF_TELEPORT == 0 && self.tm.ceilingz - z < height {
                return false;
            }
            let step = if flags & MF_MISSILE != 0 { 24 * FRACUNIT } else { self.max_step };
            if flags & MF_TELEPORT == 0 && self.tm.floorz - z > step {
                let hop = self.m(id).role == Role::Kart && self.tm.blockline.map_or(false, |l| self.ledge_lines.contains(&l));
                if !hop {
                    return false;
                }
            }
            if flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tm.floorz - self.tm.dropoffz > 24 * FRACUNIT {
                return false;
            }
        }
        let (oldx, oldy) = (self.m(id).x, self.m(id).y);
        self.unlink(id);
        {
            let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
            let m = self.mm(id);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.link(id);
        // cross special lines
        if flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            let hits = self.tm.spechit.clone();
            for li in hits.into_iter().rev() {
                if !self.alive(id) {
                    break;
                }
                let l = &self.level.lines[li];
                let side = point_on_line_side(x, y, l);
                let oldside = point_on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 {
                    self.cross_special_line(li, oldside, id);
                }
            }
        }
        true
    }

    /// P_ThingHeightClip: returns true if the thing still fits.
    pub fn thing_height_clip(&mut self, id: usize) -> bool {
        let (x, y, z, floorz, height, flags) = {
            let m = self.m(id);
            (m.x, m.y, m.z, m.floorz, m.height, m.flags)
        };
        let onfloor = z == floorz;
        self.check_position(id, x, y);
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        let m = self.mm(id);
        m.floorz = fz;
        m.ceilingz = cz;
        if onfloor {
            m.z = fz;
        } else if m.z + height > cz {
            m.z = cz - height;
        }
        let _ = flags;
        m.ceilingz - m.floorz >= height
    }

    /// P_ChangeSector: returns true if something didn't fit (crushed).
    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        let bb = self.level.sectors[sec].blockbox;
        let mut ids = Vec::new();
        for bx in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for by in bb[BOXBOTTOM]..=bb[BOXTOP] {
                if bx < 0 || by < 0 || bx >= self.level.bmapwidth || by >= self.level.bmapheight {
                    continue;
                }
                let b = (by * self.level.bmapwidth + bx) as usize;
                ids.extend_from_slice(&self.block_things[b]);
            }
        }
        // things without blockmap links (effects) in this sector
        for (i, m) in self.mobjs.iter().enumerate() {
            if let Some(m) = m {
                if m.block.is_none() && self.level.subsectors[m.subsector].sector == sec {
                    ids.push(i);
                }
            }
        }
        let mut nofit = false;
        for id in ids {
            if !self.alive(id) {
                continue;
            }
            if self.thing_height_clip(id) {
                continue;
            }
            let role = self.m(id).role;
            match role {
                Role::Effect | Role::Slick | Role::Pack | Role::Marker => {
                    // squashed decorations / effects vanish (like gibs)
                    if role == Role::Effect {
                        self.remove(id);
                    }
                    continue;
                }
                Role::Kart => {
                    nofit = true;
                    if crunch && self.leveltime % 4 == 0 {
                        self.crushed_karts.push(id);
                    }
                }
                Role::Rocket | Role::Plasma => {
                    self.explode_missile(id);
                }
                _ => {
                    if self.m(id).flags & MF_SOLID != 0 && self.m(id).flags & MF_SHOOTABLE == 0 {
                        nofit = true;
                    } else if self.m(id).flags & MF_SHOOTABLE != 0 {
                        nofit = true;
                    }
                }
            }
        }
        nofit
    }

    // ---------------------------------------------------------------- movement

    /// Generic XY movement for non-kart mobjs (missiles, effects).
    pub fn xy_movement(&mut self, id: usize) {
        let (mut momx, mut momy) = (self.m(id).momx, self.m(id).momy);
        momx = momx.clamp(-MAXMOVE, MAXMOVE);
        momy = momy.clamp(-MAXMOVE, MAXMOVE);
        let mut xmove = momx;
        let mut ymove = momy;
        loop {
            let (px, py);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 || xmove < -MAXMOVE / 2 || ymove < -MAXMOVE / 2 {
                px = self.m(id).x + xmove / 2;
                py = self.m(id).y + ymove / 2;
                xmove >>= 1;
                ymove >>= 1;
            } else {
                px = self.m(id).x + xmove;
                py = self.m(id).y + ymove;
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(id, px, py) {
                if self.m(id).flags & MF_MISSILE != 0 {
                    // hit sky? vanish silently
                    if let Some(cl) = self.tm.ceilingline {
                        let l = &self.level.lines[cl];
                        if let Some(b) = l.backsector {
                            if self.level.sectors[b].ceilingpic == self.sky_flat {
                                self.remove(id);
                                return;
                            }
                        }
                    }
                    if let Some(t) = self.tm.blockthing {
                        self.missile_hit_thing(id, t);
                    } else {
                        if let Some(bl) = self.tm.blockline {
                            self.shoot_special_line(id, bl);
                        }
                        self.explode_missile(id);
                    }
                    return;
                } else {
                    let m = self.mm(id);
                    m.momx = 0;
                    m.momy = 0;
                }
                return;
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        let m = self.mm(id);
        if m.flags & MF_MISSILE != 0 || m.role == Role::Effect {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        m.momx = fixed_mul(m.momx, 0xe800);
        m.momy = fixed_mul(m.momy, 0xe800);
        if m.momx.abs() < 0x1000 && m.momy.abs() < 0x1000 {
            m.momx = 0;
            m.momy = 0;
        }
    }

    pub fn z_movement(&mut self, id: usize) {
        let m = self.mm(id);
        m.z += m.momz;
        if m.z <= m.floorz {
            if m.momz < 0 {
                m.momz = 0;
            }
            m.z = m.floorz;
            if m.flags & MF_MISSILE != 0 {
                self.explode_missile(id);
                return;
            }
        } else if m.flags & MF_NOGRAVITY == 0 {
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz -= GRAVITY;
            }
        }
        let m = self.mm(id);
        if m.z + m.height > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz - m.height;
            if m.flags & MF_MISSILE != 0 {
                // missiles hitting the sky ceiling vanish
                let sec = self.sector_of(id);
                if self.level.sectors[sec].ceilingpic == self.sky_flat {
                    self.remove(id);
                } else {
                    self.explode_missile(id);
                }
            }
        }
    }

    pub fn explode_missile(&mut self, id: usize) {
        if !self.alive(id) {
            return;
        }
        let kind = self.m(id).kind;
        let ds = self.info.mobjs[kind].deathstate;
        let deathsound = self.info.mobjs[kind].deathsound;
        {
            let m = self.mm(id);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            m.flags &= !MF_MISSILE;
            m.role = Role::Effect;
        }
        if self.set_state(id, ds) {
            let r = (self.rng.p() & 3) as i32;
            let m = self.mm(id);
            m.tics = (m.tics - r).max(1);
            self.sound_num(deathsound, id);
        }
    }

    /// Radius damage around `id` (barrels and rockets).
    pub fn radius_attack(&mut self, id: usize, owner: Option<usize>, damage: i32) {
        let (x, y) = (self.m(id).x, self.m(id).y);
        let mut victims = Vec::new();
        for (i, m) in self.mobjs.iter().enumerate() {
            if let Some(m) = m {
                if i == id || m.flags & MF_SHOOTABLE == 0 {
                    continue;
                }
                let dx = (m.x - x).abs();
                let dy = (m.y - y).abs();
                let mut d = dx.max(dy);
                d = (d - m.radius) >> FRACBITS;
                if d < 0 {
                    d = 0;
                }
                if d >= damage {
                    continue;
                }
                victims.push((i, damage - d));
            }
        }
        for (v, dmg) in victims {
            if !self.alive(v) {
                continue;
            }
            if !self.check_sight_simple(id, v) {
                continue;
            }
            self.damage_events.push(DamageEvent { victim: v, source_kart: owner, amount: dmg, kind: DamageKind::Splash, inflictor: (x, y) });
        }
    }

    pub fn missile_hit_thing(&mut self, id: usize, t: usize) {
        let owner = self.m(id).owner;
        let role = self.m(id).role;
        let kind = if role == Role::Rocket { DamageKind::Rocket } else { DamageKind::Plasma };
        let (x, y) = (self.m(id).x, self.m(id).y);
        if self.m(t).flags & MF_SHOOTABLE != 0 {
            let dmg = self.info.mobjs[self.m(id).kind].damage * 4;
            self.damage_events.push(DamageEvent { victim: t, source_kart: owner, amount: dmg, kind, inflictor: (x, y) });
        }
        self.explode_missile(id);
    }

    /// Coarse sight test: does a straight segment between the two things pass
    /// only through openings?
    pub fn check_sight_simple(&mut self, a: usize, b: usize) -> bool {
        let (ax, ay, az) = (self.m(a).x, self.m(a).y, self.m(a).z + self.m(a).height / 2);
        let (bx, by, bz) = (self.m(b).x, self.m(b).y, self.m(b).z + self.m(b).height / 2);
        !self.segment_blocked(ax, ay, bx, by, az.min(bz), az.max(bz))
    }

    /// Returns true if the segment crosses a wall that doesn't leave an
    /// opening covering [zlo, zhi].
    pub fn segment_blocked(&self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, zlo: Fixed, zhi: Fixed) -> bool {
        self.first_blocking_line(x1, y1, x2, y2, zlo, zhi).is_some()
    }

    /// Returns (line, fraction 0..1) of the nearest blocking line along the segment.
    pub fn first_blocking_line(&self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, zlo: Fixed, zhi: Fixed) -> Option<(usize, f64)> {
        let lv = &self.level;
        let bx1 = (x1.min(x2) - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let bx2 = (x1.max(x2) - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let by1 = (y1.min(y2) - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let by2 = (y1.max(y2) - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let vc = -1;
        let (fx1, fy1, fx2, fy2) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64);
        let mut best: Option<(usize, f64)> = None;
        for bx in bx1.max(0)..=bx2.min(lv.bmapwidth - 1) {
            for by in by1.max(0)..=by2.min(lv.bmapheight - 1) {
                let b = (by * lv.bmapwidth + bx) as usize;
                for &li in &self.level.blockmap[b] {
                    let l = &self.level.lines[li];
                    if l.validcount == vc {
                        continue;
                    }
                    // validcount marking requires mutable access; use local set instead
                    let (lx1, ly1, lx2, ly2) = (l.v1.0 as f64, l.v1.1 as f64, l.v2.0 as f64, l.v2.1 as f64);
                    if let Some(t) = seg_intersect(fx1, fy1, fx2, fy2, lx1, ly1, lx2, ly2) {
                        let blocked = match l.backsector {
                            None => true,
                            Some(bs) => {
                                let f = &self.level.sectors[l.frontsector];
                                let bk = &self.level.sectors[bs];
                                let top = f.ceilingheight.min(bk.ceilingheight);
                                let bot = f.floorheight.max(bk.floorheight);
                                top < zhi || bot > zlo || top <= bot
                            }
                        };
                        if blocked && best.map_or(true, |(_, bt)| t < bt) {
                            best = Some((li, t));
                        }
                    }
                }
            }
        }
        best
    }
}

/// Intersection parameter t (0..1 along the first segment) of two segments.
pub fn seg_intersect(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, dx: f64, dy: f64) -> Option<f64> {
    let rx = bx - ax;
    let ry = by - ay;
    let sx = dx - cx;
    let sy = dy - cy;
    let den = rx * sy - ry * sx;
    if den.abs() < 1e-9 {
        return None;
    }
    let t = ((cx - ax) * sy - (cy - ay) * sx) / den;
    let u = ((cx - ax) * ry - (cy - ay) * rx) / den;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(t)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    Rocket,
    Plasma,
    Splash,
    Crush,
}

#[derive(Clone, Debug)]
pub struct DamageEvent {
    pub victim: usize,
    pub source_kart: Option<usize>,
    pub amount: i32,
    pub kind: DamageKind,
    pub inflictor: (Fixed, Fixed),
}
