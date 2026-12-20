//! Setting up a level: things, players, specials (p_setup, P_SpawnMapThing, P_SpawnPlayer).

use super::*;

impl Game {
    /// P_SetupLevel
    pub fn setup_level(&mut self) -> Result<(), String> {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        self.thinkers.clear();
        self.mobjs.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        for p in self.players.iter_mut() {
            p.mo = None;
        }
        let name = if self.is_commercial() { format!("MAP{:02}", self.gamemap) } else { format!("E{}M{}", self.gameepisode, self.gamemap) };
        self.leveltime = 0;
        self.level = Level::load(&self.wad, &name, &self.texnames)?;
        self.blocklinks = vec![None; (self.level.bmapwidth * self.level.bmapheight).max(0) as usize];
        self.bodyqueslot = 0;
        self.bodyque = [None; 32];
        self.deathmatchstarts.clear();
        self.playerstarts = [None; MAXPLAYERS];
        self.itemrespawnque.clear();
        let things = self.level.things.clone();
        for mt in &things {
            if !self.is_commercial() && matches!(mt.kind, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                continue;
            }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.spawn_specials();
        Ok(())
    }

    /// P_SpawnMapThing
    pub fn spawn_map_thing(&mut self, mt: &MapThing) {
        if mt.kind == 11 {
            if self.deathmatchstarts.len() < 10 {
                self.deathmatchstarts.push(*mt);
            }
            return;
        }
        if (1..=4).contains(&mt.kind) {
            self.playerstarts[(mt.kind - 1) as usize] = Some(*mt);
            if self.deathmatch == 0 {
                self.spawn_player(mt);
            }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 {
            return;
        }
        let bit = match self.gameskill {
            Skill::Baby => 1,
            Skill::Nightmare => 4,
            s => 1 << (s as i32 - 1),
        };
        if mt.options & bit == 0 {
            return;
        }
        let Some(i) = self.info.mobjinfo.iter().position(|m| m.doomednum == mt.kind as i32) else { return };
        let info = self.info.mobjinfo[i];
        if self.deathmatch != 0 && info.flags & MF_NOTDMATCH != 0 {
            return;
        }
        if self.nomonsters && (i == MT_SKULL || info.flags & MF_COUNTKILL != 0) {
            return;
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let z = if info.flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, i);
        self.mo_mut(mo).spawnpoint = *mt;
        if self.mo(mo).tics > 0 {
            let t = self.mo(mo).tics;
            let r = self.p_random();
            self.mo_mut(mo).tics = 1 + (r % t);
        }
        if info.flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if info.flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        let m = self.mo_mut(mo);
        m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 {
            m.flags |= MF_AMBUSH;
        }
    }

    /// P_SpawnPlayer
    pub fn spawn_player(&mut self, mt: &MapThing) {
        let pn = (mt.kind - 1) as usize;
        if pn >= MAXPLAYERS || !self.playeringame[pn] {
            return;
        }
        if self.players[pn].playerstate == PlayerState::Reborn {
            self.player_reborn(pn);
        }
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        let health = self.players[pn].health;
        {
            let m = self.mo_mut(mobj);
            if mt.kind > 1 {
                m.flags |= ((mt.kind - 1) as u32) << MF_TRANSSHIFT;
            }
            m.angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
            m.player = Some(pn);
            m.health = health;
        }
        let deathmatch = self.deathmatch != 0;
        let p = &mut self.players[pn];
        p.mo = Some(mobj);
        p.playerstate = PlayerState::Live;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if deathmatch {
            self.players[pn].cards = [true; 6];
        }
        if pn == self.consoleplayer {
            self.ui_restart = true;
            self.new_body = true;
        }
    }

    /// G_PlayerReborn
    pub fn player_reborn(&mut self, pn: usize) {
        let old = &self.players[pn];
        let (frags, k, i, s) = (old.frags, old.killcount, old.itemcount, old.secretcount);
        let misc = &self.info.misc;
        let mut p = Player { frags, killcount: k, itemcount: i, secretcount: s, ..Player::default() };
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = misc.initial_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[AM_CLIP] = misc.initial_bullets;
        p.maxammo = misc.maxammo;
        self.players[pn] = p;
    }

    /// G_CheckSpot
    pub fn check_spot(&mut self, pn: usize, mt: &MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let Some(pmo) = self.players[pn].mo else {
            for i in 0..pn {
                if let Some(m) = self.players[i].mo {
                    if self.mo(m).x == x && self.mo(m).y == y {
                        return false;
                    }
                }
            }
            return true;
        };
        if !self.check_position(pmo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            if let Some(b) = self.bodyque[self.bodyqueslot % 32] {
                self.remove_mobj(b);
            }
        }
        self.bodyque[self.bodyqueslot % 32] = Some(pmo);
        self.bodyqueslot += 1;
        let ss = self.level.point_in_subsector(x, y);
        let an = fine(ANG45.wrapping_mul((mt.angle as i32 / 45) as u32));
        let fh = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x + 20 * finecosine(an), y + 20 * finesine(an), fh, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.mobj_sound(mo, SFX_TELEPT);
        }
        true
    }

    /// G_DeathMatchSpawnPlayer
    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let selections = self.deathmatchstarts.len();
        if selections >= 1 {
            for _ in 0..20 {
                let i = self.p_random() as usize % selections;
                let mut mt = self.deathmatchstarts[i];
                if self.check_spot(pn, &mt) {
                    mt.kind = pn as i16 + 1;
                    self.deathmatchstarts[i] = mt;
                    self.spawn_player(&mt);
                    return;
                }
            }
        }
        if let Some(mt) = self.playerstarts[pn] {
            self.spawn_player(&mt);
        }
    }

    /// G_DoReborn
    pub fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.mo_mut(mo).player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn);
            return;
        }
        if let Some(mt) = self.playerstarts[pn] {
            if self.check_spot(pn, &mt) {
                self.spawn_player(&mt);
                return;
            }
        }
        for i in 0..MAXPLAYERS {
            if let Some(mut mt) = self.playerstarts[i] {
                if self.check_spot(pn, &mt) {
                    mt.kind = pn as i16 + 1;
                    self.spawn_player(&mt);
                    return;
                }
            }
        }
        if let Some(mt) = self.playerstarts[pn] {
            self.spawn_player(&mt);
        }
    }
}
