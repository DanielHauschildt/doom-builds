// Objects: creation, states, movement (chapter 04).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xe800;
pub const GRAVITY: i32 = FRACUNIT;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const ITEMQUESIZE: usize = 128;

pub fn angle_of_mapthing(a: i16) -> u32 {
    ANG45.wrapping_mul(((a as i32) / 45) as u32)
}

impl Game {
    pub fn add_thinker(&mut self, t: Think) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    /// Chapter 04 §2. Returns false if the object was removed.
    pub fn set_mobj_state(&mut self, mo: i32, state: i32) -> bool {
        let m = mo as usize;
        let mut state = state;
        let mut cycle = 0;
        loop {
            if state == 0 {
                self.mobjs[m].state = 0;
                self.remove_mobj(mo);
                return false;
            }
            let st = self.states[state as usize];
            self.mobjs[m].state = state;
            self.mobjs[m].tics = st.tics;
            self.mobjs[m].sprite = st.sprite;
            self.mobjs[m].frame = st.frame;
            if st.action != A_NONE {
                self.mobj_action(st.action, mo);
            }
            state = st.next;
            cycle += 1;
            if cycle > 100000 {
                crate::fatal("P_SetMobjState: Infinite state cycle detected!");
            }
            if self.mobjs[m].tics != 0 {
                break;
            }
        }
        true
    }

    pub fn spawn_mobj(&mut self, x: i32, y: i32, z: i32, type_: i32) -> i32 {
        let info = self.mobjinfo[type_ as usize];
        let mut mo = Mobj::blank();
        mo.type_ = type_;
        mo.x = x;
        mo.y = y;
        mo.radius = info.radius;
        mo.height = info.height;
        mo.flags = info.flags;
        mo.health = info.spawnhealth;
        if self.gameskill != SK_NIGHTMARE {
            mo.reactiontime = info.reactiontime;
        }
        mo.lastlook = self.rng.p() % MAXPLAYERS as i32;
        let st = self.states[info.spawnstate as usize];
        mo.state = info.spawnstate;
        mo.tics = st.tics;
        mo.sprite = st.sprite;
        mo.frame = st.frame;
        let idx = self.mobjs.len() as i32;
        self.mobjs.push(mo);
        self.set_thing_position(idx);
        let m = idx as usize;
        let sec = self.mobjs[m].sector as usize;
        self.mobjs[m].floorz = self.sectors[sec].floorheight;
        self.mobjs[m].ceilingz = self.sectors[sec].ceilingheight;
        self.mobjs[m].z = if z == ONFLOORZ {
            self.mobjs[m].floorz
        } else if z == ONCEILINGZ {
            self.mobjs[m].ceilingz.wrapping_sub(info.height)
        } else {
            z
        };
        let t = self.add_thinker(Think::Mobj(idx));
        self.mobjs[m].thinker = t;
        idx
    }

    pub fn remove_mobj(&mut self, mo: i32) {
        let m = mo as usize;
        if self.mobjs[m].removed {
            return;
        }
        let f = self.mobjs[m].flags;
        let ty = self.mobjs[m].type_;
        if f & MF_PICKUP != 0 && f & MF_DROPPED == 0 && ty != MT_INVULNERABILITY && ty != MT_PARTIAL_INVISIBILITY {
            self.itemrespawnque[self.iquehead] = self.mobjs[m].spawnpoint;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
            if self.iquehead == self.iquetail {
                self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
            }
        }
        self.unset_thing_position(mo);
        self.stop_sound(mo);
        let t = self.mobjs[m].thinker;
        self.thinkers[t] = Think::Removed;
        self.mobjs[m].removed = true;
    }

    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime.wrapping_sub(self.itemrespawntime[self.iquetail]) < 30 * 35 {
            return;
        }
        let mt = self.itemrespawnque[self.iquetail];
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let ss = self.point_in_subsector(x, y);
        let fh = self.sectors[self.subsectors[ss].sector as usize].floorheight;
        let mo = self.spawn_mobj(x, y, fh, MT_ITEM_FOG);
        self.start_sound_mobj(mo, SFX_ITMBK);
        let mut i = 0;
        while i < self.mobjinfo.len() {
            if self.mobjinfo[i].doomednum == mt.type_ as i32 {
                break;
            }
            i += 1;
        }
        if i == self.mobjinfo.len() {
            crate::fatal(&format!("P_RespawnSpecials: Failed to find mobj type with doomednum {} when respawning thing. This would cause a buffer overrun in vanilla Doom", mt.type_));
        }
        let z = if self.mobjinfo[i].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i as i32);
        self.mobjs[mo as usize].spawnpoint = mt;
        self.mobjs[mo as usize].angle = angle_of_mapthing(mt.angle);
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }

    fn xy_movement(&mut self, mo: i32) {
        let m = mo as usize;
        if self.mobjs[m].momx == 0 && self.mobjs[m].momy == 0 {
            if self.mobjs[m].flags & MF_CHARGING != 0 {
                self.mobjs[m].flags &= !MF_CHARGING;
                self.mobjs[m].momx = 0;
                self.mobjs[m].momy = 0;
                self.mobjs[m].momz = 0;
                let ss = self.mobjinfo[self.mobjs[m].type_ as usize].spawnstate;
                self.set_mobj_state(mo, ss);
            }
            return;
        }
        let player = self.mobjs[m].player;
        if self.mobjs[m].momx > MAXMOVE {
            self.mobjs[m].momx = MAXMOVE;
        } else if self.mobjs[m].momx < -MAXMOVE {
            self.mobjs[m].momx = -MAXMOVE;
        }
        if self.mobjs[m].momy > MAXMOVE {
            self.mobjs[m].momy = MAXMOVE;
        } else if self.mobjs[m].momy < -MAXMOVE {
            self.mobjs[m].momy = -MAXMOVE;
        }
        let mut xmove = self.mobjs[m].momx;
        let mut ymove = self.mobjs[m].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[m].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[m].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[m].x.wrapping_add(xmove);
                ptryy = self.mobjs[m].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mobjs[m].player >= 0 {
                    self.slide_move(mo);
                } else if self.mobjs[m].flags & MF_MISSILE != 0 {
                    let cl = self.ceilingline;
                    if cl >= 0 {
                        let bs = self.lines[cl as usize].backsector;
                        if bs >= 0 && self.sectors[bs as usize].ceilingpic == self.skyflatnum {
                            self.remove_mobj(mo);
                            return;
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    self.mobjs[m].momx = 0;
                    self.mobjs[m].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        // slowing down
        if player >= 0 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            self.mobjs[m].momx = 0;
            self.mobjs[m].momy = 0;
            return;
        }
        let f = self.mobjs[m].flags;
        if f & (MF_MISSILE | MF_CHARGING) != 0 {
            return;
        }
        if self.mobjs[m].z > self.mobjs[m].floorz {
            return;
        }
        let (momx, momy) = (self.mobjs[m].momx, self.mobjs[m].momy);
        if f & MF_CORPSE != 0 {
            if momx > FRACUNIT / 4 || momx < -FRACUNIT / 4 || momy > FRACUNIT / 4 || momy < -FRACUNIT / 4 {
                let sec = self.mobjs[m].sector as usize;
                if self.mobjs[m].floorz != self.sectors[sec].floorheight {
                    return;
                }
            }
        }
        let still_cmd = player < 0 || {
            let c = self.players[player as usize].cmd;
            c.forwardmove == 0 && c.sidemove == 0
        };
        if momx > -STOPSPEED && momx < STOPSPEED && momy > -STOPSPEED && momy < STOPSPEED && still_cmd {
            if player >= 0 {
                let pmo = self.players[player as usize].mo;
                if pmo >= 0 {
                    let st = self.mobjs[pmo as usize].state;
                    if st >= S_PLAYER_CHASE_1 && st <= S_PLAYER_CHASE_1 + 3 {
                        self.set_mobj_state(pmo, S_PLAYER);
                    }
                }
            }
            self.mobjs[m].momx = 0;
            self.mobjs[m].momy = 0;
        } else {
            self.mobjs[m].momx = fixed_mul(momx, FRICTION);
            self.mobjs[m].momy = fixed_mul(momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: i32) {
        let m = mo as usize;
        let player = self.mobjs[m].player;
        if player >= 0 && self.mobjs[m].z < self.mobjs[m].floorz {
            let p = player as usize;
            let d = self.mobjs[m].floorz.wrapping_sub(self.mobjs[m].z);
            self.players[p].viewheight = self.players[p].viewheight.wrapping_sub(d);
            self.players[p].deltaviewheight = (VIEWHEIGHT.wrapping_sub(self.players[p].viewheight)) >> 3;
        }
        self.mobjs[m].z = self.mobjs[m].z.wrapping_add(self.mobjs[m].momz);
        let f = self.mobjs[m].flags;
        let tgt = self.mobjs[m].target;
        if f & MF_FLOATS != 0 && tgt >= 0 {
            if f & MF_CHARGING == 0 && f & MF_ADJUSTING_HEIGHT == 0 {
                let t = self.mobjs[tgt as usize];
                let dist = approx_distance(self.mobjs[m].x.wrapping_sub(t.x), self.mobjs[m].y.wrapping_sub(t.y));
                let delta = t.z.wrapping_add(self.mobjs[m].height >> 1).wrapping_sub(self.mobjs[m].z);
                if delta < 0 && dist < -(delta.wrapping_mul(3)) {
                    self.mobjs[m].z = self.mobjs[m].z.wrapping_sub(FLOATSPEED);
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    self.mobjs[m].z = self.mobjs[m].z.wrapping_add(FLOATSPEED);
                }
            }
        }
        if self.mobjs[m].z <= self.mobjs[m].floorz {
            let ultimate = self.gameversion >= EXE_ULTIMATE;
            if ultimate && self.mobjs[m].flags & MF_CHARGING != 0 {
                self.mobjs[m].momz = self.mobjs[m].momz.wrapping_neg();
            }
            if self.mobjs[m].momz < 0 {
                if player >= 0 && self.mobjs[m].momz < -GRAVITY * 8 {
                    self.players[player as usize].deltaviewheight = self.mobjs[m].momz >> 3;
                    self.start_sound_mobj(mo, SFX_OOF);
                }
                self.mobjs[m].momz = 0;
            }
            self.mobjs[m].z = self.mobjs[m].floorz;
            if !ultimate && self.mobjs[m].flags & MF_CHARGING != 0 {
                self.mobjs[m].momz = self.mobjs[m].momz.wrapping_neg();
            }
            let f = self.mobjs[m].flags;
            if f & MF_MISSILE != 0 && f & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[m].flags & MF_NO_GRAVITY == 0 {
            if self.mobjs[m].momz == 0 {
                self.mobjs[m].momz = -GRAVITY * 2;
            } else {
                self.mobjs[m].momz = self.mobjs[m].momz.wrapping_sub(GRAVITY);
            }
        }
        if self.mobjs[m].z.wrapping_add(self.mobjs[m].height) > self.mobjs[m].ceilingz {
            if self.mobjs[m].momz > 0 {
                self.mobjs[m].momz = 0;
            }
            self.mobjs[m].z = self.mobjs[m].ceilingz.wrapping_sub(self.mobjs[m].height);
            if self.mobjs[m].flags & MF_CHARGING != 0 {
                self.mobjs[m].momz = self.mobjs[m].momz.wrapping_neg();
            }
            let f = self.mobjs[m].flags;
            if f & MF_MISSILE != 0 && f & MF_NO_CLIPPING == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mo: i32) {
        let m = mo as usize;
        let sp = self.mobjs[m].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mo, x, y) {
            return;
        }
        let sec = self.mobjs[m].sector as usize;
        let fh = self.sectors[sec].floorheight;
        let (mx, my) = (self.mobjs[m].x, self.mobjs[m].y);
        let f1 = self.spawn_mobj(mx, my, fh, MT_TELEPORT_FOG);
        self.start_sound_mobj(f1, SFX_TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fh2 = self.sectors[self.subsectors[ss].sector as usize].floorheight;
        let f2 = self.spawn_mobj(x, y, fh2, MT_TELEPORT_FOG);
        self.start_sound_mobj(f2, SFX_TELEPT);
        let ty = self.mobjs[m].type_;
        let z = if self.mobjinfo[ty as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let n = self.spawn_mobj(x, y, z, ty) as usize;
        self.mobjs[n].spawnpoint = sp;
        self.mobjs[n].angle = angle_of_mapthing(sp.angle);
        if sp.options & 8 != 0 {
            self.mobjs[n].flags |= MF_AMBUSH;
        }
        self.mobjs[n].reactiontime = 18;
        self.remove_mobj(mo);
    }

    pub fn mobj_thinker(&mut self, mo: i32) {
        let m = mo as usize;
        if self.mobjs[m].momx != 0 || self.mobjs[m].momy != 0 || self.mobjs[m].flags & MF_CHARGING != 0 {
            self.xy_movement(mo);
            if self.mobjs[m].removed {
                return;
            }
        }
        if self.mobjs[m].z != self.mobjs[m].floorz || self.mobjs[m].momz != 0 {
            self.z_movement(mo);
            if self.mobjs[m].removed {
                return;
            }
        }
        if self.mobjs[m].tics != -1 {
            self.mobjs[m].tics -= 1;
            if self.mobjs[m].tics == 0 {
                let next = self.states[self.mobjs[m].state as usize].next;
                self.set_mobj_state(mo, next);
            }
        } else {
            if self.mobjs[m].flags & MF_COUNTS_AS_KILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.mobjs[m].movecount += 1;
            if self.mobjs[m].movecount < 12 * 35 {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.rng.p() > 4 {
                return;
            }
            self.nightmare_respawn(mo);
        }
    }

    fn shorten_tics(&mut self, mo: i32) {
        let m = mo as usize;
        let r = self.rng.p() & 3;
        self.mobjs[m].tics -= r;
        if self.mobjs[m].tics < 1 {
            self.mobjs[m].tics = 1;
        }
    }

    pub fn explode_missile(&mut self, mo: i32) {
        let m = mo as usize;
        self.mobjs[m].momx = 0;
        self.mobjs[m].momy = 0;
        self.mobjs[m].momz = 0;
        let ds = self.mobjinfo[self.mobjs[m].type_ as usize].deathstate;
        self.set_mobj_state(mo, ds);
        self.shorten_tics(mo);
        self.mobjs[m].flags &= !MF_MISSILE;
        let snd = self.mobjinfo[self.mobjs[m].type_ as usize].deathsound;
        if snd != 0 {
            self.start_sound_mobj(mo, snd);
        }
    }

    pub fn check_missile_spawn(&mut self, th: i32) {
        let m = th as usize;
        self.shorten_tics(th);
        self.mobjs[m].x = self.mobjs[m].x.wrapping_add(self.mobjs[m].momx >> 1);
        self.mobjs[m].y = self.mobjs[m].y.wrapping_add(self.mobjs[m].momy >> 1);
        self.mobjs[m].z = self.mobjs[m].z.wrapping_add(self.mobjs[m].momz >> 1);
        let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
        if !self.try_move(th, x, y) {
            self.explode_missile(th);
        }
    }

    pub fn spawn_missile(&mut self, source: i32, dest: i32, type_: i32) -> i32 {
        let s = self.mobjs[source as usize];
        let d = if dest >= 0 { self.mobjs[dest as usize] } else { Mobj::blank() };
        let th = self.spawn_mobj(s.x, s.y, s.z.wrapping_add(32 * FRACUNIT), type_);
        let t = th as usize;
        let info = self.mobjinfo[type_ as usize];
        if info.seesound != 0 {
            self.start_sound_mobj(th, info.seesound);
        }
        self.mobjs[t].target = source;
        let mut an = point_to_angle2(s.x, s.y, d.x, d.y);
        if d.flags & MF_SHADOWED != 0 {
            let r = self.rng.sub_random();
            an = an.wrapping_add((r << 20) as u32);
        }
        self.mobjs[t].angle = an;
        let fa = fine_of(an);
        self.mobjs[t].momx = fixed_mul(info.speed, finecosine(fa));
        self.mobjs[t].momy = fixed_mul(info.speed, finesine(fa));
        let mut dist = approx_distance(d.x.wrapping_sub(s.x), d.y.wrapping_sub(s.y));
        dist = if info.speed != 0 { dist / info.speed } else { 0 };
        if dist < 1 {
            dist = 1;
        }
        self.mobjs[t].momz = d.z.wrapping_sub(s.z) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: i32, type_: i32) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget < 0 {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget < 0 {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget < 0 {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let s = self.mobjs[source as usize];
        let th = self.spawn_mobj(s.x, s.y, s.z.wrapping_add(32 * FRACUNIT), type_);
        let t = th as usize;
        let info = self.mobjinfo[type_ as usize];
        if info.seesound != 0 {
            self.start_sound_mobj(th, info.seesound);
        }
        self.mobjs[t].target = source;
        self.mobjs[t].angle = an;
        let fa = fine_of(an);
        self.mobjs[t].momx = fixed_mul(info.speed, finecosine(fa));
        self.mobjs[t].momy = fixed_mul(info.speed, finesine(fa));
        self.mobjs[t].momz = fixed_mul(info.speed, slope);
        self.check_missile_spawn(th);
    }

    pub fn spawn_puff(&mut self, x: i32, y: i32, z: i32) {
        let r = self.rng.sub_random();
        let z = z.wrapping_add(r << 10);
        let th = self.spawn_mobj(x, y, z, MT_BULLET_PUFF);
        self.mobjs[th as usize].momz = FRACUNIT;
        self.shorten_tics(th);
        if self.attackrange == crate::map::MELEERANGE {
            self.set_mobj_state(th, S_BULLET_PUFF_3);
        }
    }

    pub fn spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) {
        let r = self.rng.sub_random();
        let z = z.wrapping_add(r << 10);
        let th = self.spawn_mobj(x, y, z, MT_BLOOD);
        self.mobjs[th as usize].momz = FRACUNIT * 2;
        self.shorten_tics(th);
        if damage <= 12 && damage >= 9 {
            self.set_mobj_state(th, S_BLOOD_2);
        } else if damage < 9 {
            self.set_mobj_state(th, S_BLOOD_3);
        }
    }

    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.type_ as i32 - 1) as usize;
        if pn >= MAXPLAYERS || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PST_REBORN {
            self.player_reborn(pn);
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let m = mo as usize;
        if mt.type_ > 1 {
            self.mobjs[m].flags |= ((mt.type_ as i32) - 1) << 26;
        }
        self.mobjs[m].angle = angle_of_mapthing(mt.angle);
        self.mobjs[m].player = pn as i32;
        self.mobjs[m].health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = mo;
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = -1;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 {
            for i in 0..NUMCARDS {
                self.players[pn].cards[i] = true;
            }
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }
}
