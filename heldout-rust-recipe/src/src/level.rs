//! Loading a map (03 §2-3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::wad::*;

impl Game {
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.is_doom2() { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
    }

    pub fn setup_level(&mut self, episode: i32, map: i32) {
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
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        // remove everything of the previous level
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.mover_thinker.clear();
        self.mover_stasis.clear();
        for p in self.players.iter_mut() {
            // references to bodies of the old level are gone
            if p.mo.is_some() { p.mo = None; }
            p.attacker = None;
        }
        let name = self.map_lump_name(episode, map);
        let lumpnum = match self.wad.check_num(&name) {
            Some(n) => n,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.leveltime = 0;
        self.load_blockmap(lumpnum + 10);
        self.load_vertexes(lumpnum + 4);
        self.load_sectors(lumpnum + 8);
        self.load_sidedefs(lumpnum + 3);
        self.load_linedefs(lumpnum + 2);
        self.load_subsectors(lumpnum + 6);
        self.load_nodes(lumpnum + 7);
        self.load_segs(lumpnum + 5);
        self.group_lines();
        self.load_reject(lumpnum + 9);
        self.bodyqueslot = 0;
        self.bodyque = vec![NIL; 32];
        self.deathmatchstarts.clear();
        self.players_spawned_this_level = [false; 4];
        self.load_things(lumpnum + 1);
        if self.opts.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
    }

    fn lumpdata(&self, n: usize) -> Vec<u8> {
        if n >= self.wad.lumps.len() { fatal("map lump missing"); }
        self.wad.lump(n).to_vec()
    }

    fn load_vertexes(&mut self, l: usize) {
        let d = self.lumpdata(l);
        self.vertexes = (0..d.len() / 4).map(|i| Vertex { x: rd16(&d, i * 4) << 16, y: rd16(&d, i * 4 + 2) << 16 }).collect();
    }

    fn load_sectors(&mut self, l: usize) {
        let d = self.lumpdata(l);
        let n = d.len() / 26;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 26;
            let mut s = Sector::default();
            s.floorheight = rd16(&d, o) << 16;
            s.ceilingheight = rd16(&d, o + 2) << 16;
            s.floorpic = self.flat_num_for_name8(&name_from_bytes(&d[o + 4..o + 12]));
            s.ceilingpic = self.flat_num_for_name8(&name_from_bytes(&d[o + 12..o + 20]));
            s.lightlevel = rd16(&d, o + 20);
            s.special = rd16(&d, o + 22);
            s.tag = rd16(&d, o + 24);
            s.thinglist = NIL;
            v.push(s);
        }
        self.sectors = v;
        let mut dummy = Sector::default();
        dummy.floorheight = 1675863;
        dummy.ceilingheight = 7341812;
        dummy.thinglist = NIL;
        self.dummy_sector = dummy;
    }

    fn load_sidedefs(&mut self, l: usize) {
        let d = self.lumpdata(l);
        let n = d.len() / 30;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 30;
            v.push(Side {
                textureoffset: rd16(&d, o) << 16,
                rowoffset: rd16(&d, o + 2) << 16,
                toptexture: self.texture_num(&d[o + 4..o + 12]),
                bottomtexture: self.texture_num(&d[o + 12..o + 20]),
                midtexture: self.texture_num(&d[o + 20..o + 28]),
                sector: rd16(&d, o + 28) as usize,
            });
        }
        self.sides = v;
    }

    fn load_linedefs(&mut self, l: usize) {
        let d = self.lumpdata(l);
        let n = d.len() / 14;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 14;
            let v1i = rdu16(&d, o) as usize;
            let v2i = rdu16(&d, o + 2) as usize;
            let v1 = self.vertexes[v1i];
            let v2 = self.vertexes[v2i];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let slopetype = if dx == 0 { SlopeType::Vertical } else if dy == 0 { SlopeType::Horizontal } else if fixed_div(dy, dx) > 0 { SlopeType::Positive } else { SlopeType::Negative };
            let bbox = [v1.y.max(v2.y), v1.y.min(v2.y), v1.x.min(v2.x), v1.x.max(v2.x)];
            let s0 = rd16(&d, o + 10);
            let s1 = rd16(&d, o + 12);
            let frontsector = if s0 != -1 { self.sides[s0 as usize].sector } else { fatal("P_LoadLineDefs: line without front side") };
            let backsector = if s1 != -1 { Some(self.sides[s1 as usize].sector) } else { None };
            v.push(Line {
                v1, v2, v1i, v2i, dx, dy,
                flags: rd16(&d, o + 4),
                special: rd16(&d, o + 6),
                tag: rd16(&d, o + 8),
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        self.lines = v;
    }

    fn load_subsectors(&mut self, l: usize) {
        let d = self.lumpdata(l);
        self.subsectors = (0..d.len() / 4).map(|i| Subsector { sector: 0, numlines: rdu16(&d, i * 4) as usize, firstline: rdu16(&d, i * 4 + 2) as usize }).collect();
    }

    fn load_nodes(&mut self, l: usize) {
        let d = self.lumpdata(l);
        let n = d.len() / 28;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 {
                for k in 0..4 { bbox[j][k] = rd16(&d, o + 8 + j * 8 + k * 2) << 16; }
            }
            v.push(Node {
                x: rd16(&d, o) << 16,
                y: rd16(&d, o + 2) << 16,
                dx: rd16(&d, o + 4) << 16,
                dy: rd16(&d, o + 6) << 16,
                bbox,
                children: [rdu16(&d, o + 24) as u16, rdu16(&d, o + 26) as u16],
            });
        }
        self.nodes = v;
    }

    fn load_segs(&mut self, l: usize) {
        let d = self.lumpdata(l);
        let n = d.len() / 12;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 12;
            let v1 = self.vertexes[rdu16(&d, o) as usize];
            let v2 = self.vertexes[rdu16(&d, o + 2) as usize];
            let angle = ((rd16(&d, o + 4) as u32) << 16) as Angle;
            let linedef = rdu16(&d, o + 6) as usize;
            let side = rd16(&d, o + 8) as usize & 1;
            let offset = rd16(&d, o + 10) << 16;
            let ld = &self.lines[linedef];
            let sn = ld.sidenum[side];
            if sn < 0 { fatal("P_LoadSegs: wall piece on a side that doesn't exist"); }
            let frontsector = self.sides[sn as usize].sector;
            let backsector = if ld.flags & ML_TWOSIDED != 0 {
                let os = ld.sidenum[side ^ 1];
                if os >= 0 { Some(self.sides[os as usize].sector) } else { Some(DUMMY_SECTOR) }
            } else { None };
            v.push(Seg { v1, v2, offset, angle, sidedef: sn as usize, linedef, frontsector, backsector });
        }
        self.segs = v;
    }

    fn load_blockmap(&mut self, l: usize) {
        let d = self.lumpdata(l);
        self.blockmap = (0..d.len() / 2).map(|i| rd16(&d, i * 2) as i16).collect();
        if self.blockmap.len() < 4 { fatal("P_LoadBlockMap: blockmap too short"); }
        self.bmaporgx = (self.blockmap[0] as i32) << 16;
        self.bmaporgy = (self.blockmap[1] as i32) << 16;
        self.bmapwidth = self.blockmap[2] as i32;
        self.bmapheight = self.blockmap[3] as i32;
        let n = (self.bmapwidth.max(0) * self.bmapheight.max(0)) as usize;
        self.blocklinks = vec![NIL; n];
    }

    fn group_lines(&mut self) {
        for ss in self.subsectors.iter_mut() {
            let seg = &self.segs[ss.firstline];
            ss.sector = self.sides[seg.sidedef].sector;
        }
        let ns = self.sectors.len();
        let mut counts = vec![0usize; ns];
        for li in &self.lines {
            counts[li.frontsector] += 1;
            if let Some(b) = li.backsector { if b != li.frontsector { counts[b] += 1; } }
        }
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
        for (i, li) in self.lines.iter().enumerate() {
            lists[li.frontsector].push(i);
            if let Some(b) = li.backsector { if b != li.frontsector { lists[b].push(i); } }
        }
        self.linebuffer.clear();
        for s in 0..ns {
            let start = self.linebuffer.len();
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &lists[s] {
                self.linebuffer.push(li);
                let l = &self.lines[li];
                for v in [l.v1, l.v2] {
                    if v.x < bbox[BOXLEFT] { bbox[BOXLEFT] = v.x; } else if v.x > bbox[BOXRIGHT] { bbox[BOXRIGHT] = v.x; }
                    if v.y < bbox[BOXBOTTOM] { bbox[BOXBOTTOM] = v.y; } else if v.y > bbox[BOXTOP] { bbox[BOXTOP] = v.y; }
                }
            }
            let sec = &mut self.sectors[s];
            sec.lines_start = start;
            sec.linecount = lists[s].len();
            sec.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            let mut b = (bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b >= self.bmapheight { b = self.bmapheight - 1; }
            sec.blockbox[BOXTOP] = b;
            let mut b = (bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b < 0 { b = 0; }
            sec.blockbox[BOXBOTTOM] = b;
            let mut b = (bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b >= self.bmapwidth { b = self.bmapwidth - 1; }
            sec.blockbox[BOXRIGHT] = b;
            let mut b = (bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b < 0 { b = 0; }
            sec.blockbox[BOXLEFT] = b;
        }
    }

    fn load_reject(&mut self, l: usize) {
        let ns = self.sectors.len();
        let needed = (ns * ns + 7) / 8;
        let d = if l < self.wad.lumps.len() { self.wad.lump(l).to_vec() } else { Vec::new() };
        let mut r = d.clone();
        if r.len() < needed {
            let total = self.linebuffer.len() as u32;
            let mut pad = Vec::new();
            for v in [total.wrapping_mul(4).wrapping_add(24), 0, 50, 0x1D4A11u32] { pad.extend_from_slice(&v.to_le_bytes()); }
            let mut k = 0;
            while r.len() < needed {
                r.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        self.rejectmatrix = r;
    }

    fn load_things(&mut self, l: usize) {
        let d = self.lumpdata(l);
        let n = d.len() / 10;
        for i in 0..n {
            let o = i * 10;
            let mt = MapThing {
                x: rd16(&d, o) as i16,
                y: rd16(&d, o + 2) as i16,
                angle: rd16(&d, o + 4) as i16,
                type_: rd16(&d, o + 6) as i16,
                options: rd16(&d, o + 8) as i16,
            };
            if !self.is_doom2() {
                match mt.type_ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            self.spawn_map_thing(mt);
        }
        if self.opts.deathmatch == 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && !self.players_spawned_this_level[i] {
                    fatal(&format!("P_LoadThings: Player {} start missing", i + 1));
                }
            }
        }
    }

    /// One thing of the map (04 §5.2).
    pub fn spawn_map_thing(&mut self, mt: MapThing) {
        if mt.type_ == 11 {
            if self.deathmatchstarts.len() < 10 { self.deathmatchstarts.push(mt); }
            return;
        }
        if mt.type_ <= 0 { return; }
        if mt.type_ <= 4 {
            let p = (mt.type_ - 1) as usize;
            self.playerstarts[p] = mt;
            self.playerstart_set[p] = true;
            self.players_spawned_this_level[p] = true;
            if self.opts.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.opts.netgame && (mt.options & 16) != 0 { return; }
        let bit: i32 = if self.gameskill == 0 { 1 } else if self.gameskill == 4 { 4 } else { 1i32.wrapping_shl((self.gameskill - 1) as u32 & 31) };
        if (mt.options as i32) & bit == 0 { return; }
        let mut ty = None;
        for (i, info) in self.mobjinfo.iter().enumerate() {
            if info.doomednum == mt.type_ as i32 { ty = Some(i as i32); break; }
        }
        let ty = match ty { Some(t) => t, None => fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.type_, mt.x, mt.y)) };
        if self.opts.deathmatch != 0 && self.mobjinfo[ty as usize].flags & MF_NOT_IN_DEATHMATCH != 0 { return; }
        if self.opts.nomonsters && (ty == MT_LOST_SOUL || self.mobjinfo[ty as usize].flags & MF_COUNTS_AS_KILL != 0) { return; }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let z = if self.mobjinfo[ty as usize].flags & MF_HANGS_FROM_CEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, ty);
        self.mobjs[mo].spawnpoint = mt;
        if self.mobjs[mo].tics > 0 {
            let r = self.p_random();
            self.mobjs[mo].tics = 1 + r % self.mobjs[mo].tics;
        }
        if self.mobjs[mo].flags & MF_COUNTS_AS_KILL != 0 { self.totalkills += 1; }
        if self.mobjs[mo].flags & MF_COUNTS_AS_ITEM != 0 { self.totalitems += 1; }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        if mt.options & 8 != 0 { self.mobjs[mo].flags |= MF_AMBUSH; }
    }

    /// Creating a player's body at a start (04 §7.1).
    pub fn spawn_player(&mut self, mt: MapThing) {
        let pn = (mt.type_ as i32 - 1) as usize;
        if pn >= MAXPLAYERS || !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let mo = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        if mt.type_ > 1 { self.mobjs[mo].flags |= ((mt.type_ as i32 - 1) << 26) as i32; }
        self.mobjs[mo].angle = ANG45.wrapping_mul((mt.angle as i32 / 45) as u32);
        self.mobjs[mo].player = Some(pn);
        self.mobjs[mo].health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = Some(mo);
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.opts.deathmatch != 0 {
            for c in 0..6 { self.players[pn].cards[c] = true; }
        }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    /// Starting values (04 §7.4).
    pub fn player_reborn(&mut self, pn: usize) {
        let frags = self.players[pn].frags;
        let kills = self.players[pn].killcount;
        let items = self.players[pn].itemcount;
        let secrets = self.players[pn].secretcount;
        let mut p = Player::default();
        p.frags = frags;
        p.killcount = kills;
        p.itemcount = items;
        p.secretcount = secrets;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PST_LIVE;
        p.health = self.initial_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP as usize] = self.initial_bullets;
        p.maxammo = [200, 50, 300, 50];
        // weapon pictures keep durations and positions? (they are reset to 0 by the original memset)
        self.players[pn] = p;
    }

    pub fn deathmatch_spawn_player(&mut self, pn: usize, loading: bool) {
        let n = self.deathmatchstarts.len();
        if n < 4 { fatal("Only %i deathmatch spots, 4 required"); }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % n;
            let mut mt = self.deathmatchstarts[i];
            if self.check_spot(pn, mt, loading) {
                mt.type_ = (pn + 1) as i16;
                self.spawn_player(mt);
                return;
            }
        }
        if !self.playerstart_set[pn] {
            if loading { fatal("G_DeathMatchSpawnPlayer: no start"); }
            return;
        }
        let mt = self.playerstarts[pn];
        self.spawn_player(mt);
    }

    /// Testing a start (04 §7.2, §7.3).
    pub fn check_spot(&mut self, pn: usize, mt: MapThing, loading: bool) -> bool {
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if loading || self.players[pn].mo.is_none() {
            for i in 0..pn {
                if !self.playeringame[i] { continue; }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y { return false; }
                }
            }
            return true;
        }
        let body = self.players[pn].mo.unwrap();
        let _ = loading;
        if !self.check_position(body, x, y) { return false; }
        // flush an old corpse if needed
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            if old != NIL && !self.mobjs[old].removed { self.remove_mobj(old); }
        }
        self.bodyque[self.bodyqueslot % 32] = body;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = (ANG45.wrapping_mul((mt.angle as i32 / 45) as u32) >> ANGLETOFINESHIFT) as usize;
        let (dx, dy) = fog_shift(an);
        let fz = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(SoundOrigin::Mobj(mo), SFX_TELEPT);
        }
        true
    }
}

/// The fog shift of 04 §7.2: 20 units along the fine angle index, read with
/// the original's table layout.
fn fog_shift(an: usize) -> (i32, i32) {
    match an {
        0 => (1310700, 500),
        1024 => (926460, 927160),
        2048 => (-500, 1310700),
        3072 => (-927160, 926460),
        4096 => (500, 876761216),
        5120 => (1311720, -1309700),
        6144 => (500, 500),
        7168 => (927160, 1311720),
        _ => (0, 0),
    }
}
