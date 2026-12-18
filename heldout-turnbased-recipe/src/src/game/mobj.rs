//! Objects: creation, removal, states, movement (chapter 04).

use super::data::{mt, Action};
use super::fixed::*;
use super::level::*;
use super::*;

pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 1024;
pub const MF_PICKUP: i32 = 2048;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_SLIDE: i32 = 8192;
pub const MF_FLOAT: i32 = 16384;
pub const MF_TELEPORT: i32 = 32768;
pub const MF_MISSILE: i32 = 65536;
pub const MF_DROPPED: i32 = 131072;
pub const MF_SHADOW: i32 = 262144;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_TRANSLATION: i32 = 0x0c000000;
pub const MF_TRANSSHIFT: i32 = 26;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const GRAVITY: i32 = FRACUNIT;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xe800;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;

#[derive(Clone, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<MobjId>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<MobjId>,
    pub removed: bool,
    pub thinker: usize,
}

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id]
    }
    #[inline]
    pub fn mo_sector(&self, id: MobjId) -> usize {
        self.level.subsectors[self.mobjs[id].subsector].sector
    }

    /// Enters a state (chapter 04 §2). Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, mo: MobjId, mut state: i32) -> bool {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.mobjs[mo].state = 0;
                self.remove_mobj(mo);
                return false;
            }
            let st = self.info.states[state as usize];
            {
                let m = &mut self.mobjs[mo];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None {
                self.mobj_action(mo, st.action);
            }
            state = st.next;
            if self.mobjs[mo].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal("endless chain of states");
            }
        }
        true
    }

    pub fn alloc_mobj(&mut self) -> MobjId {
        if let Some(id) = self.free_mobjs.pop() {
            id
        } else {
            self.mobjs.push(Mobj::default());
            self.mobjs.len() - 1
        }
    }

    /// Creates an object (chapter 04 §3.1).
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, type_: usize) -> MobjId {
        let info = self.info.mobjinfo[type_];
        let id = self.alloc_mobj();
        let mut m = Mobj::default();
        m.type_ = type_;
        m.x = x;
        m.y = y;
        m.radius = info.radius;
        m.height = info.height;
        m.flags = info.flags;
        m.health = info.spawnhealth;
        if self.gameskill != SK_NIGHTMARE {
            m.reactiontime = info.reactiontime;
        }
        m.lastlook = self.rng.p_random() % MAXPLAYERS as i32;
        let st = self.info.states[info.spawnstate as usize];
        m.state = info.spawnstate;
        m.tics = st.tics;
        m.sprite = st.sprite;
        m.frame = st.frame;
        self.mobjs[id] = m;
        self.set_thing_position(id);
        let sec = self.mo_sector(id);
        let fl = self.level.sectors[sec].floorheight;
        let cl = self.level.sectors[sec].ceilingheight;
        let m = &mut self.mobjs[id];
        m.floorz = fl;
        m.ceilingz = cl;
        if z == ONFLOORZ {
            m.z = m.floorz;
        } else if z == ONCEILINGZ {
            m.z = m.ceilingz.wrapping_sub(info.height);
        } else {
            m.z = z;
        }
        m.thinker = self.thinkers.len();
        self.thinkers.push(Thinker::Mobj(id));
        id
    }

    /// Removes an object (chapter 04 §3.2).
    pub fn remove_mobj(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        if m.removed {
            return;
        }
        if (m.flags & MF_SPECIAL) != 0 && (m.flags & MF_DROPPED) == 0 && m.type_ != mt::INVULNERABILITY && m.type_ != mt::PARTIAL_INVISIBILITY {
            let sp = m.spawnpoint;
            self.itemrespawnque[self.iquehead] = sp;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
            }
        }
        self.unset_thing_position(mo);
        self.stop_sound(SoundOrigin::Mobj(mo));
        let t = self.mobjs[mo].thinker;
        self.thinkers[t] = Thinker::Removed;
        self.mobjs[mo].removed = true;
    }

    /// An object's turn (chapter 04 §4).
    pub fn mobj_thinker(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        if m.momx != 0 || m.momy != 0 || (m.flags & MF_SKULLFLY) != 0 {
            self.xy_movement(mo);
            if self.mobjs[mo].removed {
                return;
            }
        }
        let m = &self.mobjs[mo];
        if m.z != m.floorz || m.momz != 0 {
            self.z_movement(mo);
            if self.mobjs[mo].removed {
                return;
            }
        }
        let m = &mut self.mobjs[mo];
        if m.tics != -1 {
            m.tics -= 1;
            if m.tics == 0 {
                let next = self.info.states[m.state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            if (m.flags & MF_COUNTKILL) == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            m.movecount += 1;
            if m.movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.rng.p_random() > 4 {
                return;
            }
            self.nightmare_respawn(mo);
        }
    }

    fn nightmare_respawn(&mut self, mo: MobjId) {
        let sp = self.mobjs[mo].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mo, x, y) {
            return;
        }
        let (ox, oy) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let sec = self.mo_sector(mo);
        let fz = self.level.sectors[sec].floorheight;
        let fog = self.spawn_mobj(ox, oy, fz, mt::TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fz, mt::TELEPORT_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        let t = self.mobjs[mo].type_;
        let z = if self.info.mobjinfo[t].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, t);
        let nm = &mut self.mobjs[n];
        nm.spawnpoint = sp;
        nm.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & MTF_AMBUSH != 0 {
            nm.flags |= MF_AMBUSH;
        }
        nm.reactiontime = 18;
        self.remove_mobj(mo);
    }

    /// Sideways movement (chapter 04 §4.1).
    pub fn xy_movement(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        if m.momx == 0 && m.momy == 0 {
            if m.flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[mo];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                let s = self.info.mobjinfo[m.type_].spawnstate;
                self.set_mobj_state(mo, s);
            }
            return;
        }
        let player = m.player;
        {
            let m = &mut self.mobjs[mo];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[mo].momx;
        let mut ymove = self.mobjs[mo].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[mo].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[mo].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[mo].x.wrapping_add(xmove);
                ptryy = self.mobjs[mo].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mobjs[mo].player.is_some() {
                    self.slide_move(mo);
                } else if self.mobjs[mo].flags & MF_MISSILE != 0 {
                    if let Some(cl) = self.ceilingline {
                        if let Some(bs) = self.level.lines[cl].backsector {
                            if self.level.sectors[bs].ceilingpic == self.skyflatnum {
                                self.remove_mobj(mo);
                                return;
                            }
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    let m = &mut self.mobjs[mo];
                    m.momx = 0;
                    m.momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slow down
        let m = &self.mobjs[mo];
        if let Some(p) = player {
            if self.players[p].cheats & CF_NOMOMENTUM != 0 {
                let m = &mut self.mobjs[mo];
                m.momx = 0;
                m.momy = 0;
                return;
            }
        }
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if m.z > m.floorz {
            return;
        }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.mo_sector(mo);
                if m.floorz != self.level.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let cmd_zero = match player {
            None => true,
            Some(p) => self.players[p].cmd.forwardmove == 0 && self.players[p].cmd.sidemove == 0,
        };
        let m = &self.mobjs[mo];
        if m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED && cmd_zero {
            if let Some(p) = player {
                if let Some(pmo) = self.players[p].mo {
                    let s = self.mobjs[pmo].state;
                    if (s - 150) as u32 <= 3 {
                        self.set_mobj_state(pmo, 149);
                    }
                }
            }
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
        } else {
            let m = &mut self.mobjs[mo];
            m.momx = fixed_mul(m.momx, FRICTION);
            m.momy = fixed_mul(m.momy, FRICTION);
        }
    }

    /// Vertical movement (chapter 04 §4.2).
    pub fn z_movement(&mut self, mo: MobjId) {
        let player = self.mobjs[mo].player;
        if let Some(p) = player {
            let m = &self.mobjs[mo];
            if m.z < m.floorz {
                let d = m.floorz.wrapping_sub(m.z);
                let pl = &mut self.players[p];
                pl.viewheight = pl.viewheight.wrapping_sub(d);
                pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
            }
        }
        {
            let m = &mut self.mobjs[mo];
            m.z = m.z.wrapping_add(m.momz);
        }
        let m = &self.mobjs[mo];
        if (m.flags & MF_FLOAT) != 0 {
            if let Some(t) = m.target {
                if m.flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
                    let t = &self.mobjs[t];
                    let dist = approx_distance(m.x.wrapping_sub(t.x), m.y.wrapping_sub(t.y));
                    let delta = t.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                    let m = &mut self.mobjs[mo];
                    if delta < 0 && dist < delta.wrapping_mul(-3) {
                        m.z = m.z.wrapping_sub(FLOATSPEED);
                    } else if delta > 0 && dist < delta.wrapping_mul(3) {
                        m.z = m.z.wrapping_add(FLOATSPEED);
                    }
                }
            }
        }
        let m = &self.mobjs[mo];
        if m.z <= m.floorz {
            let ultimate = self.gameversion >= GameVersion::Ultimate;
            if ultimate && m.flags & MF_SKULLFLY != 0 {
                self.mobjs[mo].momz = -self.mobjs[mo].momz;
            }
            if self.mobjs[mo].momz < 0 {
                if let Some(p) = player {
                    if self.mobjs[mo].momz < -GRAVITY * 8 {
                        self.players[p].deltaviewheight = self.mobjs[mo].momz >> 3;
                        self.start_sound(SoundOrigin::Mobj(mo), sfx::OOF);
                    }
                }
                self.mobjs[mo].momz = 0;
            }
            let m = &mut self.mobjs[mo];
            m.z = m.floorz;
            if !ultimate && m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if (m.flags & MF_MISSILE) != 0 && (m.flags & MF_NOCLIP) == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[mo].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mo];
            if m.momz == 0 {
                m.momz = -GRAVITY * 2;
            } else {
                m.momz = m.momz.wrapping_sub(GRAVITY);
            }
        }
        let m = &mut self.mobjs[mo];
        if m.z.wrapping_add(m.height) > m.ceilingz {
            if m.momz > 0 {
                m.momz = 0;
            }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 {
                m.momz = -m.momz;
            }
            if (m.flags & MF_MISSILE) != 0 && (m.flags & MF_NOCLIP) == 0 {
                self.explode_missile(mo);
            }
        }
    }

    /// A missile explodes (chapter 04 §6.1).
    pub fn explode_missile(&mut self, mo: MobjId) {
        {
            let m = &mut self.mobjs[mo];
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let t = self.mobjs[mo].type_;
        let ds = self.info.mobjinfo[t].deathstate;
        self.set_mobj_state(mo, ds);
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[mo];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.flags &= !MF_MISSILE;
        let ds = self.info.mobjinfo[t].deathsound;
        if ds != 0 {
            self.start_sound(SoundOrigin::Mobj(mo), ds);
        }
    }

    /// Launch check (chapter 04 §6.2).
    pub fn check_missile_spawn(&mut self, th: MobjId) {
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        let (x, y) = (m.x, m.y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    /// A monster's missile (chapter 04 §6.2).
    pub fn spawn_missile(&mut self, source: MobjId, dest: Option<MobjId>, type_: usize) -> MobjId {
        let (sx, sy, sz) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z);
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(4 * 8 * FRACUNIT), type_);
        let ss = self.info.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound(SoundOrigin::Mobj(th), ss);
        }
        self.mobjs[th].target = Some(source);
        let (dx, dy, dz, dflags) = match dest {
            Some(d) => (self.mobjs[d].x, self.mobjs[d].y, self.mobjs[d].z, self.mobjs[d].flags),
            None => (0, 0, 0, 0),
        };
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            an = an.wrapping_add((self.rng.p_sub_random() << 20) as u32);
        }
        let speed = self.info.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.angle = an;
        let a = fine(an);
        m.momx = fixed_mul(speed, finecosine(a));
        m.momy = fixed_mul(speed, finesine(a));
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 {
            dist = 1;
        }
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    /// A player's missile (chapter 04 §6.2).
    pub fn spawn_player_missile(&mut self, source: MobjId, type_: usize) {
        let mut an = self.mobjs[source].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget.is_none() {
                an = self.mobjs[source].angle;
                slope = 0;
            }
        }
        let (x, y, z) = (self.mobjs[source].x, self.mobjs[source].y, self.mobjs[source].z.wrapping_add(4 * 8 * FRACUNIT));
        let th = self.spawn_mobj(x, y, z, type_);
        let ss = self.info.mobjinfo[type_].seesound;
        if ss != 0 {
            self.start_sound(SoundOrigin::Mobj(th), ss);
        }
        let speed = self.info.mobjinfo[type_].speed;
        let m = &mut self.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
        m.momz = fixed_mul(speed, slope);
        self.check_missile_spawn(th);
    }

    /// Bullet puff (chapter 04 §6.3).
    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let z = z.wrapping_add(self.rng.p_sub_random() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BULLET_PUFF);
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.momz = FRACUNIT;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.set_mobj_state(th, 95);
        }
    }

    /// Blood (chapter 04 §6.4).
    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let z = z.wrapping_add(self.rng.p_sub_random() << 10);
        let th = self.spawn_mobj(x, y, z, mt::BLOOD);
        let r = self.rng.p_random() & 3;
        let m = &mut self.mobjs[th];
        m.momz = FRACUNIT * 2;
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
        if damage <= 12 && damage >= 9 {
            self.set_mobj_state(th, 91);
        } else if damage < 9 {
            self.set_mobj_state(th, 92);
        }
    }

    /// Places one thing of the map (chapter 04 §5.2). Returns false if placing should stop.
    pub fn spawn_map_thing(&mut self, mthing: MapThing) {
        if mthing.type_ == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(mthing);
            }
            return;
        }
        if mthing.type_ <= 0 {
            return;
        }
        if mthing.type_ <= 4 {
            let p = (mthing.type_ - 1) as usize;
            self.playerstarts[p] = mthing;
            if self.deathmatch == 0 {
                self.spawn_player(mthing);
            }
            return;
        }
        if !self.netgame && (mthing.options & 16) != 0 {
            return;
        }
        let bit: i32 = if self.gameskill == SK_BABY {
            1
        } else if self.gameskill == SK_NIGHTMARE {
            4
        } else {
            1i32.wrapping_shl((self.gameskill - 1) as u32)
        };
        if (mthing.options as i32) & bit == 0 {
            return;
        }
        let i = match self.info.mobjinfo.iter().position(|m| m.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.type_, mthing.x, mthing.y)),
        };
        if self.deathmatch != 0 && self.info.mobjinfo[i].flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == mt::LOST_SOUL || self.info.mobjinfo[i].flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.info.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        if self.mobjs[mo].tics > 0 {
            let r = self.rng.p_random();
            let m = &mut self.mobjs[mo];
            m.tics = 1 + (r % m.tics);
        }
        let m = &mut self.mobjs[mo];
        if m.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if m.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & MTF_AMBUSH != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    /// Creates a player's body at a start (chapter 04 §7.1).
    pub fn spawn_player(&mut self, mthing: MapThing) {
        let pn = mthing.type_ as i32 - 1;
        if !(0..4).contains(&pn) {
            return; // undefined
        }
        let pn = pn as usize;
        if !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, mt::PLAYER);
        let health = self.players[pn].health;
        {
            let m = &mut self.mobjs[mo];
            if pn > 0 {
                m.flags |= (pn as i32) << MF_TRANSSHIFT;
            }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = health;
        }
        let p = &mut self.players[pn];
        p.mo = Some(mo);
        p.playerstate = PlayerState::Live;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            for k in 0..NUMCARDS {
                self.players[pn].cards[k] = true;
            }
        }
        if pn == self.consoleplayer {
            self.st_start_pending = true;
            self.hu_start_pending = true;
        }
        if pn == 0 {
            self.tb.anchor = self.mobjs[mo].angle;
        }
    }

    /// Item respawn in deathmatch 2 (chapter 04 §8.2).
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime - self.itemrespawntime[self.iquetail] < 30 * 35 {
            return;
        }
        let mthing = self.itemrespawnque[self.iquetail];
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fz, mt::ITEM_FOG);
        self.start_sound(SoundOrigin::Mobj(fog), sfx::ITMBK);
        let i = match self.info.mobjinfo.iter().position(|m| m.doomednum == mthing.type_ as i32) {
            Some(i) => i,
            None => fatal("P_RespawnSpecials: Failed to find mobj type"),
        };
        let z = if self.info.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mobjs[mo].spawnpoint = mthing;
        self.mobjs[mo].angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }
}

pub const MTF_AMBUSH: i16 = 8;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
