//! Chapter 07 §5 to §7, with the rules of the race (kart §3.4, §6.1).
use super::*;

impl Game {
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, damage: i32) {
        self.damage_mobj_ex(target, inflictor, source, damage, false);
    }

    pub fn damage_mobj_ex(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, damage: i32, direct_missile: bool) {
        let mut damage = damage;
        {
            let t = &self.mobjs[target as usize];
            if t.flags & mf::SHOOTABLE == 0 || t.health <= 0 {
                return;
            }
        }
        // racers can't be hurt: they spin (kart §3.4)
        if let Some(r) = self.mobjs[target as usize].racer {
            self.start_spin(r, direct_missile);
            return;
        }
        if self.mobjs[target as usize].flags & mf::CHARGING != 0 {
            let t = &mut self.mobjs[target as usize];
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
        }
        let tplayer = self.mobjs[target as usize].player;
        if tplayer.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            let chainsaw = source
                .and_then(|s| self.mobjs[s as usize].player)
                .map(|p| self.players[p].readyweapon == 7)
                .unwrap_or(false);
            if self.mobjs[target as usize].flags & mf::NO_CLIPPING == 0 && !chainsaw {
                let (ix, iy, iz) = {
                    let i = &self.mobjs[inf as usize];
                    (i.x, i.y, i.z)
                };
                let (tx, ty, tz, th, ttype) = {
                    let t = &self.mobjs[target as usize];
                    (t.x, t.y, t.z, t.health, t.type_)
                };
                let mut ang = point_to_angle2(ix, iy, tx, ty);
                let mass = self.mobjinfo[ttype].mass;
                let mut thrust = if mass != 0 { damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass } else { 0 };
                if damage < 40 && damage > th && tz.wrapping_sub(iz) > 64 * FRACUNIT && self.rng.p_random() & 1 != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust = thrust.wrapping_mul(4);
                }
                let an = (ang >> ANGLETOFINESHIFT) as usize;
                let t = &mut self.mobjs[target as usize];
                t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(an)));
                t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(an)));
            }
        }
        if let Some(p) = tplayer {
            let tsec = self.level.subsectors[self.mobjs[target as usize].subsector].sector;
            if self.level.sectors[tsec].special == 11 && damage >= self.mobjs[target as usize].health {
                damage = self.mobjs[target as usize].health - 1;
            }
            if damage < 1000 && (self.players[p].cheats & CF_GODMODE != 0 || self.players[p].powers[PW_INVULNERABILITY] != 0) {
                return;
            }
            let pl = &mut self.players[p];
            if pl.armortype != 0 {
                let mut saved = if pl.armortype == 1 { damage / 3 } else { damage / 2 };
                if pl.armorpoints <= saved {
                    saved = pl.armorpoints;
                    pl.armortype = 0;
                }
                pl.armorpoints -= saved;
                damage -= saved;
            }
            pl.health -= damage;
            if pl.health < 0 {
                pl.health = 0;
            }
            pl.attacker = source;
            pl.damagecount += damage;
            if pl.damagecount > 100 {
                pl.damagecount = 100;
            }
        }
        self.mobjs[target as usize].health -= damage;
        if self.mobjs[target as usize].health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let ttype = self.mobjs[target as usize].type_;
        let r = self.rng.p_random();
        if r < self.mobjinfo[ttype].painchance && self.mobjs[target as usize].flags & mf::CHARGING == 0 {
            self.mobjs[target as usize].flags |= mf::JUST_HURT;
            let ps = self.mobjinfo[ttype].painstate;
            self.set_mobj_state(target, ps);
        }
        self.mobjs[target as usize].reactiontime = 0;
        let (thr, st) = {
            let t = &self.mobjs[target as usize];
            (t.threshold, t.state)
        };
        if (thr == 0 || ttype == mt::ARCH_VILE) && source.is_some() && source != Some(target) && self.mobjs[source.unwrap() as usize].type_ != mt::ARCH_VILE {
            let t = &mut self.mobjs[target as usize];
            t.target = source;
            t.threshold = 100;
            let info = self.mobjinfo[ttype];
            if st == info.spawnstate && info.seestate != 0 {
                self.set_mobj_state(target, info.seestate);
            }
        }
    }

    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let t = &mut self.mobjs[target as usize];
            t.flags &= !(mf::SHOOTABLE | mf::FLOATS | mf::CHARGING);
            if t.type_ != mt::LOST_SOUL {
                t.flags &= !mf::NO_GRAVITY;
            }
            t.flags |= mf::CORPSE | mf::CROSSES_LEDGES;
            t.height >>= 2;
        }
        let tflags = self.mobjs[target as usize].flags;
        let spl = source.and_then(|s| self.mobjs[s as usize].player);
        if let Some(sp) = spl {
            if tflags & mf::COUNTS_AS_KILL != 0 {
                self.players[sp].killcount += 1;
            }
            if let Some(tp) = self.mobjs[target as usize].player {
                self.players[sp].frags[tp] += 1;
            }
        } else if !self.netgame && tflags & mf::COUNTS_AS_KILL != 0 {
            self.players[0].killcount += 1;
        }
        if let Some(tp) = self.mobjs[target as usize].player {
            if source.is_none() {
                self.players[tp].frags[tp] += 1;
            }
            self.mobjs[target as usize].flags &= !mf::SOLID;
            self.players[tp].playerstate = PlayerState::Dead;
        }
        let ttype = self.mobjs[target as usize].type_;
        let info = self.mobjinfo[ttype];
        if self.mobjs[target as usize].health < -info.spawnhealth && info.xdeathstate != 0 {
            self.set_mobj_state(target, info.xdeathstate);
        } else {
            self.set_mobj_state(target, info.deathstate);
        }
        let r = self.rng.p_random() & 3;
        let t = &mut self.mobjs[target as usize];
        t.tics -= r;
        if t.tics < 1 {
            t.tics = 1;
        }
        let drop = match ttype {
            mt::ZOMBIEMAN | mt::SS_SOLDIER => Some(mt::CLIP),
            mt::SHOTGUN_GUY => Some(mt::SHOTGUN_PICKUP),
            mt::CHAINGUNNER => Some(mt::CHAINGUN_PICKUP),
            _ => None,
        };
        if let Some(d) = drop {
            let (x, y) = (t.x, t.y);
            let mo = self.spawn_mobj(x, y, mobj::ONFLOORZ, d);
            self.mobjs[mo as usize].flags |= mf::DROPPED;
        }
    }

    /// Chapter 07 §5.1 with kart §6.1
    pub fn touch_special_thing(&mut self, special: MobjId, toucher: MobjId) {
        let (sz, tz, th, thealth) = {
            let s = &self.mobjs[special as usize];
            let t = &self.mobjs[toucher as usize];
            (s.z, t.z, t.height, t.health)
        };
        let delta = sz.wrapping_sub(tz);
        if delta > th || delta < -8 * FRACUNIT {
            return;
        }
        if thealth <= 0 {
            return;
        }
        if !self.mobjs[special as usize].pack {
            return; // no other items exist in a race
        }
        let r = match self.mobjs[toucher as usize].racer {
            Some(r) => r,
            None => return,
        };
        self.touch_pack(special, r);
    }
}
