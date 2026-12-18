//! Level start, placing things, players' bodies (chapter 03 §3, chapter 04 §5, §7).
use super::*;
use super::mobj::*;
use crate::data::tables::*;

const FOG_SHIFT: [(i32, i32); 8] = [(1310700, 500), (926460, 927160), (-500, 1310700), (-927160, 926460), (500, 876761216), (1311720, -1309700), (500, 500), (927160, 1311720)];

impl Game {
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.gamemode == GameMode::Commercial { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
    }

    /// chapter 03 §3
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() { p.killcount = 0; p.secretcount = 0; p.itemcount = 0; }
        self.players[self.consoleplayer].viewz = 1;
        crate::sound::level_start(self);
        let name = self.map_lump_name(self.episode, self.map);
        let Some(lump) = self.wad.check(&name) else { crate::fatal(&format!("W_GetNumForName: {} not found!", name)) };
        self.clear_possessions();
        self.level = Level::default();
        self.level.lumpnum = lump;
        self.level.sky_flat = self.tex.flat_num(&self.wad, b"F_SKY1\0\0");
        self.leveltime = 0;
        self.level.m = MapData::load(&self.wad, lump, &self.tex);
        self.level.bodyqueslot = 0;
        self.level.deathmatchstarts.clear();
        let things = self.level.m.things.clone();
        for mt in things.iter() {
            if self.gamemode != GameMode::Commercial && matches!(mt.kind, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) { break; }
            self.spawn_map_thing(*mt);
        }
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        if self.deathmatch == 0 {
            for i in 0..4 {
                if self.playeringame[i] && self.players[i].mo.is_none() {
                    crate::fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
                }
            }
        }
        self.level.itemrespawnque.clear();
        self.spawn_specials();
    }

    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.kind == 11 {
            if self.level.deathmatchstarts.len() < 10 { self.level.deathmatchstarts.push(mt); }
            return;
        }
        if mt.kind <= 0 { return; }
        if mt.kind <= 4 {
            self.player_starts[(mt.kind - 1) as usize] = Some(mt);
            if self.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 { return; }
        let bit: i32 = if self.skill == 0 { 1 } else if self.skill == 4 { 4 } else { 1i32.wrapping_shl(((self.skill - 1) & 31) as u32) };
        if (mt.options as i32) & bit == 0 { return; }
        let Some(kind) = self.info.things.iter().position(|t| t.doomednum == mt.kind as i32) else {
            crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.kind, mt.x, mt.y))
        };
        let flags = self.info.things[kind].flags;
        if self.deathmatch != 0 && flags & MF_NOT_IN_DEATHMATCH != 0 { return; }
        if self.nomonsters && (kind == MT_SKULL || flags & MF_COUNTS_AS_KILL != 0) { return; }
        let z = if flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let id = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, kind);
        self.mo_mut(id).spawnpoint = mt;
        if self.mo(id).tics > 0 {
            let t = self.mo(id).tics;
            self.mo_mut(id).tics = 1 + self.rng.p() % t;
        }
        let f = self.mo(id).flags;
        if f & MF_COUNTS_AS_KILL != 0 { self.totalkills += 1; }
        if f & MF_COUNTS_AS_ITEM != 0 { self.totalitems += 1; }
        self.mo_mut(id).angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 { self.mo_mut(id).flags |= MF_AMBUSH; }
    }

    /// chapter 04 §7.4
    pub fn player_reborn(&mut self, p: usize) {
        let old = self.players[p].clone();
        let mut n = Player::default();
        n.frags = old.frags;
        n.killcount = old.killcount;
        n.itemcount = old.itemcount;
        n.secretcount = old.secretcount;
        n.turbo_mark = old.turbo_mark;
        n.usedown = true;
        n.attackdown = true;
        n.playerstate = PlayerState::Live;
        n.health = 100;
        n.readyweapon = WP_PISTOL;
        n.pendingweapon = WP_PISTOL;
        n.weaponowned[WP_FIST] = true;
        n.weaponowned[WP_PISTOL] = true;
        n.ammo[AM_CLIP] = 50;
        n.maxammo = [200, 50, 300, 50];
        self.players[p] = n;
    }

    /// chapter 04 §7.1
    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.kind - 1) as usize;
        if pn >= 4 || !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PlayerState::Reborn { self.player_reborn(pn); }
        let id = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, ONFLOORZ, MT_PLAYER);
        if mt.kind > 1 { self.mo_mut(id).flags |= ((mt.kind - 1) as u32) << 26; }
        self.mo_mut(id).angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.mo_mut(id).player = Some(pn);
        self.mo_mut(id).health = self.players[pn].health;
        let pl = &mut self.players[pn];
        pl.mo = Some(id);
        pl.playerstate = PlayerState::Live;
        pl.refire = 0;
        pl.message = None;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 { self.players[pn].cards = [true; 6]; }
        if pn == self.consoleplayer { self.st_reset = true; }
    }

    fn start_or_default(&self, i: usize) -> MapThing {
        self.player_starts[i].unwrap_or(MapThing { x: 0, y: 0, angle: 0, kind: i as i16 + 1, options: 0 })
    }

    /// chapter 04 §7.2 testing a start.
    fn check_spot(&mut self, p: usize, mt: MapThing) -> bool {
        let Some(mo) = self.players[p].mo else {
            for i in 0..p {
                if !self.playeringame[i] { continue; }
                if let Some(m) = self.players[i].mo {
                    if self.mo(m).x == (mt.x as i32) << 16 && self.mo(m).y == (mt.y as i32) << 16 { return false; }
                }
            }
            return true;
        };
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if !self.check_position(mo, x, y) { return false; }
        if self.level.bodyqueslot >= 32 {
            let old = self.level.bodyque[self.level.bodyqueslot % 32];
            self.remove_mobj(old);
        }
        let slot = self.level.bodyqueslot % 32;
        if self.level.bodyque.len() <= slot { self.level.bodyque.push(mo); } else { self.level.bodyque[slot] = mo; }
        self.level.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.m.sectors[self.level.m.subsectors[ss].sector].floorheight;
        let dir = ((mt.angle as i32 / 45) % 8 + 8) % 8;
        let (sx, sy) = FOG_SHIFT[dir as usize];
        let fog = self.spawn_mobj(x.wrapping_add(sx), y.wrapping_add(sy), fz, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound(Some(fog), SFX_TELEPT); }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, p: usize) {
        let n = self.level.deathmatchstarts.len();
        if n < 4 { crate::fatal(&format!("Only {} deathmatch spots, 4 required", n)); }
        for _ in 0..20 {
            let i = (self.rng.p() as usize) % n;
            let mut mt = self.level.deathmatchstarts[i];
            if self.check_spot(p, mt) {
                mt.kind = p as i16 + 1;
                self.level.deathmatchstarts[i].kind = mt.kind;
                self.spawn_player(mt);
                return;
            }
        }
        if let Some(mt) = self.player_starts[p] { self.spawn_player(mt); }
        else if self.players[p].mo.is_none() { crate::fatal("no start for player"); }
    }

    /// chapter 01 §5.1, chapter 04 §7.2
    pub fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[p].mo { self.mo_mut(mo).player = None; }
        if self.deathmatch != 0 { self.deathmatch_spawn_player(p); return; }
        let own = self.start_or_default(p);
        if self.check_spot(p, own) { self.spawn_player(own); return; }
        for i in 0..4 {
            let st = self.start_or_default(i);
            if self.check_spot(p, st) {
                let mut s2 = st;
                s2.kind = p as i16 + 1;
                self.spawn_player(s2);
                return;
            }
        }
        self.spawn_player(own);
    }

    /// chapter 04 §8.2
    pub fn respawn_specials(&mut self) {
        if self.deathmatch != 2 { return; }
        let Some(&(mt, t)) = self.level.itemrespawnque.front() else { return };
        if self.leveltime - t < 30 * 35 { return; }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.m.sectors[self.level.m.subsectors[ss].sector].floorheight;
        let fog = self.spawn_mobj(x, y, fz, MT_IFOG);
        self.start_sound(Some(fog), SFX_ITMBK);
        let Some(kind) = self.info.things.iter().position(|t| t.doomednum == mt.kind as i32) else { crate::fatal("P_RespawnSpecials: unknown type") };
        let z = if self.info.things[kind].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let id = self.spawn_mobj(x, y, z, kind);
        self.mo_mut(id).spawnpoint = mt;
        self.mo_mut(id).angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.level.itemrespawnque.pop_front();
    }
}
