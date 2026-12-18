//! The player's tic (chapter 04 §7, §9).
use super::mobj::*;
use super::*;
use crate::sound::*;
use crate::data::*;

const MAXBOB: Fixed = 0x100000;
const ANG5: Angle = ANG90 / 18;

/// teleport fog shifts of a start, by direction (chapter 04 §7.2)
const FOG_SHIFT: [(Fixed, Fixed); 8] = [
    (1310700, 500),
    (926460, 927160),
    (-500, 1310700),
    (-927160, 926460),
    (500, 876761216),
    (1311720, -1309700),
    (500, 500),
    (927160, 1311720),
];

impl Game {
    /// G_PlayerReborn
    pub fn player_reborn(&mut self, pn: usize) {
        let old = &self.players[pn];
        let (frags, k, i, s) = (old.frags, old.killcount, old.itemcount, old.secretcount);
        let mut p = Player::default();
        p.frags = frags;
        p.killcount = k;
        p.itemcount = i;
        p.secretcount = s;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = self.d.initial_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[AM_CLIP] = self.d.initial_bullets;
        p.maxammo = [200, 50, 300, 50];
        self.players[pn] = p;
    }

    /// G_CheckSpot
    fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mo = match self.players[pn].mo {
            None => {
                for i in 0..pn {
                    if !self.playeringame[i] {
                        continue;
                    }
                    if let Some(m) = self.players[i].mo {
                        let m = &self.mobjs[m as usize];
                        if m.x == x && m.y == y {
                            return false;
                        }
                    }
                }
                return true;
            }
            Some(m) => m,
        };
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            if let Some(old) = self.bodyque[self.bodyqueslot % 32] {
                self.remove_mobj(old);
            }
        }
        self.bodyque[self.bodyqueslot % 32] = Some(mo);
        self.bodyqueslot += 1;
        let sec = self.sector_at(x, y);
        let idx = ((mt.angle as u16 as u32) / 45) as usize % 8;
        let (dx, dy) = FOG_SHIFT[idx];
        let fh = self.sectors[sec].floorheight;
        let fog = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fh, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound_mobj(fog, SFX_TELEPT);
        }
        true
    }

    /// G_DeathMatchSpawnPlayer. Returns false if no body could be created.
    pub fn deathmatch_spawn_player(&mut self, pn: usize, loading: bool) -> bool {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let mt = self.deathmatchstarts[i];
            if self.check_spot(pn, mt) {
                self.deathmatchstarts[i].type_ = pn as i16 + 1;
                let mt = self.deathmatchstarts[i];
                self.spawn_player(mt);
                return true;
            }
        }
        if !self.playerstart_seen[pn] {
            if loading {
                fatal("G_DeathMatchSpawnPlayer: no player start");
            }
            return false;
        }
        let mt = self.playerstarts[pn];
        self.spawn_player(mt);
        true
    }

    /// G_DoReborn in a network game (chapter 04 §7.2)
    pub fn net_reborn(&mut self, pn: usize) {
        let old = self.players[pn].mo;
        if self.deathmatch != 0 {
            if let Some(m) = old {
                self.mobjs[m as usize].player = None;
            }
            if !self.deathmatch_spawn_player(pn, false) {
                if let Some(m) = old {
                    self.mobjs[m as usize].player = Some(pn);
                }
            }
            return;
        }
        if let Some(m) = old {
            self.mobjs[m as usize].player = None;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..4 {
            let st = self.playerstarts[i];
            if self.check_spot(pn, st) {
                let mut st2 = st;
                st2.type_ = pn as i16 + 1;
                self.spawn_player(st2);
                return;
            }
        }
        self.spawn_player(own);
    }

    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let m = &mut self.mobjs[mo as usize];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, cos_a(angle)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, sin_a(angle)));
    }

    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo as usize];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let lt = self.leveltime;
        let onground = self.onground;
        let p = &mut self.players[pn];
        p.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB {
            p.bob = MAXBOB;
        }
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(lt) & FINEMASK as i32) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PlayerState::Live {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 {
                    p.deltaviewheight = 1;
                }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bob);
        if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        let (angle, onground) = {
            let m = &mut self.mobjs[mo as usize];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
            (m.angle, m.z <= m.floorz)
        };
        self.onground = onground;
        if cmd.forwardmove != 0 && onground {
            self.thrust(mo, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo as usize].state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        let mo = self.players[pn].mo.unwrap();
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT {
                p.viewheight -= FRACUNIT;
            }
            if p.viewheight < 6 * FRACUNIT {
                p.viewheight = 6 * FRACUNIT;
            }
            p.deltaviewheight = 0;
        }
        let m = &self.mobjs[mo as usize];
        self.onground = m.z <= m.floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (ax, ay) = (self.mobjs[a as usize].x, self.mobjs[a as usize].y);
                let m = &mut self.mobjs[mo as usize];
                let angle = point_to_angle2(m.x, m.y, ax, ay);
                let delta = angle.wrapping_sub(m.angle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    m.angle = angle;
                    let p = &mut self.players[pn];
                    if p.damagecount != 0 {
                        p.damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    m.angle = m.angle.wrapping_add(ANG5);
                } else {
                    m.angle = m.angle.wrapping_sub(ANG5);
                }
            }
            _ => {
                let p = &mut self.players[pn];
                if p.damagecount != 0 {
                    p.damagecount -= 1;
                }
            }
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PlayerState::Reborn;
        }
    }

    /// P_PlayerThink (§9.2)
    pub fn player_think(&mut self, pn: usize) {
        let mo = match self.players[pn].mo {
            Some(m) => m,
            None => return,
        };
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo as usize].flags |= MF_NOCLIPPING;
        } else {
            self.mobjs[mo as usize].flags &= !MF_NOCLIPPING;
        }
        if self.mobjs[mo as usize].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo as usize].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo as usize].reactiontime != 0 {
            self.mobjs[mo as usize].reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.subsectors[self.mobjs[mo as usize].subsector].sector;
        if self.sectors[sec].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let buttons = self.players[pn].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let p = &mut self.players[pn];
            let mut nw = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.mode == Mode::Commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw] && nw != p.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || self.mode != Mode::Shareware) {
                p.pendingweapon = nw;
            }
        }
        if buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.powers[PW_INVULNERABILITY] -= 1;
        }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo as usize].flags &= !MF_SHADOWED;
            }
        }
        if p.powers[PW_INFRARED] != 0 {
            p.powers[PW_INFRARED] -= 1;
        }
        if p.powers[PW_IRONFEET] != 0 {
            p.powers[PW_IRONFEET] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        let inv = p.powers[PW_INVULNERABILITY];
        let inf = p.powers[PW_INFRARED];
        p.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 {
                32
            } else {
                0
            }
        } else if inf != 0 {
            if inf > 4 * 32 || inf & 8 != 0 {
                1
            } else {
                0
            }
        } else {
            0
        };
    }
}
