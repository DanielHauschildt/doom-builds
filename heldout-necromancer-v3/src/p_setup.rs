//! Level setup (spec 03 §2-4).
use crate::game::*;
use crate::math::*;
use crate::tables::*;
use crate::wad::*;

impl Game {
    pub fn map_lump_name(&self, ep: i32, map: i32) -> String {
        if self.gamemode == COMMERCIAL { format!("MAP{:02}", map) } else { format!("E{}M{}", ep, map) }
    }

    pub fn setup_level(&mut self, ep: i32, map: i32) {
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
        self.mobjs.clear();
        self.specs.clear();
        self.thinkers.clear();
        // Pointers into the previous level can never be followed by a conforming run.
        for p in self.players.iter_mut() { p.attacker = NIL; }
        self.spechit.clear();
        self.linetarget = NIL;

        let label = self.wad.get_num(&self.map_lump_name(ep, map));
        self.leveltime = 0;
        let get = |g: &Game, o: usize| g.wad.data(label + o).to_vec();

        // BLOCKMAP
        let d = get(self, 10);
        self.blockmaplump = (0..d.len() / 2).map(|i| rd_i16(&d, i * 2)).collect();
        self.bmaporgx = self.blockmaplump[0] << 16;
        self.bmaporgy = self.blockmaplump[1] << 16;
        self.bmapwidth = self.blockmaplump[2];
        self.bmapheight = self.blockmaplump[3];
        self.blocklinks = vec![NIL; (self.bmapwidth * self.bmapheight) as usize];
        // VERTEXES
        let d = get(self, 4);
        self.vertexes = d.chunks_exact(4).map(|r| Vertex { x: rd_i16(r, 0) << 16, y: rd_i16(r, 2) << 16 }).collect();
        // SECTORS
        let d = get(self, 8);
        self.sectors = d
            .chunks_exact(26)
            .map(|r| Sector {
                floorheight: rd_i16(r, 0) << 16,
                ceilingheight: rd_i16(r, 2) << 16,
                floorpic: self.gfx.flat_num(&self.wad, &r[4..12]),
                ceilingpic: self.gfx.flat_num(&self.wad, &r[12..20]),
                lightlevel: rd_i16(r, 20),
                special: rd_i16(r, 22),
                tag: rd_i16(r, 24),
                soundtraversed: 0, soundtarget: NIL, blockbox: [0; 4], soundorg: (0, 0), validcount: 0, thinglist: NIL,
                specialdata: NIL, linecount: 0, firstline: 0,
            })
            .collect();
        // SIDEDEFS
        let d = get(self, 3);
        self.sides = d
            .chunks_exact(30)
            .map(|r| Side {
                textureoffset: rd_i16(r, 0) << 16,
                rowoffset: rd_i16(r, 2) << 16,
                top: self.gfx.tex_num(&r[4..12]),
                bottom: self.gfx.tex_num(&r[12..20]),
                mid: self.gfx.tex_num(&r[20..28]),
                sector: rd_i16(r, 28) as usize,
            })
            .collect();
        // LINEDEFS
        let d = get(self, 2);
        self.lines = d
            .chunks_exact(14)
            .map(|r| {
                let v1 = self.vertexes[rd_u16(r, 0) as usize];
                let v2 = self.vertexes[rd_u16(r, 2) as usize];
                let (dx, dy) = (v2.x - v1.x, v2.y - v1.y);
                let side = |o| { let s = rd_i16(r, o); if s == -1 { NIL } else { s as u16 as usize } };
                let sidenum = [side(10), side(12)];
                let sec = |s: usize| if s == NIL { NIL } else { self.sides[s].sector };
                let mut bbox = [0; 4];
                if v1.x < v2.x { bbox[BOXLEFT] = v1.x; bbox[BOXRIGHT] = v2.x } else { bbox[BOXLEFT] = v2.x; bbox[BOXRIGHT] = v1.x }
                if v1.y < v2.y { bbox[BOXBOTTOM] = v1.y; bbox[BOXTOP] = v2.y } else { bbox[BOXBOTTOM] = v2.y; bbox[BOXTOP] = v1.y }
                Line {
                    v1, v2, dx, dy,
                    flags: rd_i16(r, 4), special: rd_i16(r, 6), tag: rd_i16(r, 8), sidenum, bbox,
                    slopetype: if dx == 0 { ST_VERTICAL } else if dy == 0 { ST_HORIZONTAL } else if fdiv(dy, dx) > 0 { ST_POSITIVE } else { ST_NEGATIVE },
                    front: sec(sidenum[0]), back: sec(sidenum[1]), validcount: 0,
                }
            })
            .collect();
        // SSECTORS
        let d = get(self, 6);
        self.subsectors = d.chunks_exact(4).map(|r| SubSector { sector: 0, numlines: rd_u16(r, 0) as usize, firstline: rd_u16(r, 2) as usize }).collect();
        // NODES
        let d = get(self, 7);
        self.nodes = d
            .chunks_exact(28)
            .map(|r| {
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 { for k in 0..4 { bbox[j][k] = rd_i16(r, 8 + j * 8 + k * 2) << 16; } }
                Node { x: rd_i16(r, 0) << 16, y: rd_i16(r, 2) << 16, dx: rd_i16(r, 4) << 16, dy: rd_i16(r, 6) << 16, bbox, children: [rd_u16(r, 24), rd_u16(r, 26)] }
            })
            .collect();
        // SEGS
        let d = get(self, 5);
        self.segs = d
            .chunks_exact(12)
            .map(|r| {
                let line = rd_u16(r, 6) as usize;
                let side = rd_i16(r, 8) as usize;
                let ld = &self.lines[line];
                let sd = ld.sidenum[side];
                let back = if ld.flags & ML_TWOSIDED != 0 && ld.sidenum[side ^ 1] != NIL { self.sides[ld.sidenum[side ^ 1]].sector } else { NIL };
                Seg {
                    v1: self.vertexes[rd_u16(r, 0) as usize], v2: self.vertexes[rd_u16(r, 2) as usize],
                    angle: (rd_u16(r, 4) as u32) << 16, offset: rd_i16(r, 10) << 16, side: sd, line, front: self.sides[sd].sector, back,
                }
            })
            .collect();
        self.reject = get(self, 9);
        self.group_lines();
        self.bodyqueslot = 0;
        self.dmstarts.clear();
        self.load_things(label + 1);
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NIL;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    fn group_lines(&mut self) {
        for i in 0..self.subsectors.len() {
            let seg = self.segs[self.subsectors[i].firstline];
            self.subsectors[i].sector = self.sides[seg.side].sector;
        }
        self.linebuffer.clear();
        let mut lists: Vec<Vec<usize>> = vec![vec![]; self.sectors.len()];
        for (i, l) in self.lines.iter().enumerate() {
            lists[l.front].push(i);
            if l.back != NIL && l.back != l.front { lists[l.back].push(i); }
        }
        for (s, list) in lists.iter().enumerate() {
            let mut b = [0; 4];
            clear_box(&mut b);
            let first = self.linebuffer.len();
            for &l in list {
                self.linebuffer.push(l);
                let ld = &self.lines[l];
                add_to_box(&mut b, ld.v1.x, ld.v1.y);
                add_to_box(&mut b, ld.v2.x, ld.v2.y);
            }
            let sec = &mut self.sectors[s];
            sec.firstline = first;
            sec.linecount = list.len();
            sec.soundorg = ((b[BOXRIGHT] + b[BOXLEFT]) / 2, (b[BOXTOP] + b[BOXBOTTOM]) / 2);
            sec.blockbox[BOXTOP] = ((b[BOXTOP] - self.bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT).min(self.bmapheight - 1);
            sec.blockbox[BOXBOTTOM] = ((b[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT).max(0);
            sec.blockbox[BOXRIGHT] = ((b[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT).min(self.bmapwidth - 1);
            sec.blockbox[BOXLEFT] = ((b[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT).max(0);
        }
    }

    fn load_things(&mut self, lump: usize) {
        let d = self.wad.data(lump).to_vec();
        for r in d.chunks_exact(10) {
            let f = |o| rd_i16(r, o) as i16;
            let mt = MapThing { x: f(0), y: f(2), angle: f(4), ty: f(6), options: f(8) };
            if self.gamemode != COMMERCIAL && [68, 64, 88, 89, 69, 67, 71, 65, 66, 84].contains(&mt.ty) { break; }
            self.spawn_map_thing(&mt);
        }
    }

    fn spawn_map_thing(&mut self, mt: &MapThing) {
        if mt.ty == 11 {
            if self.dmstarts.len() < 10 { self.dmstarts.push(*mt); }
            return;
        }
        if mt.ty <= 4 {
            if mt.ty <= 0 { return; } // undefined in the original (out of bounds)
            self.playerstarts[mt.ty as usize - 1] = *mt;
            if self.deathmatch == 0 { self.spawn_player(mt); }
            return;
        }
        if !self.netgame && mt.options & 16 != 0 { return; }
        let bit = match self.gameskill { 0 => 1, 4 => 4, s => 1 << (s - 1) };
        if mt.options as i32 & bit == 0 { return; }
        let i = match self.info.iter().position(|m| m.doomednum == mt.ty as i32) {
            Some(i) => i,
            None => panic!("P_SpawnMapThing: Unknown type {} at ({}, {})", mt.ty, mt.x, mt.y),
        };
        let fl = self.info[i].flags;
        if self.deathmatch != 0 && fl & MF_NOTDMATCH != 0 { return; }
        if self.nomonsters && (i as i32 == MT_SKULL || fl & MF_COUNTKILL != 0) { return; }
        let z = if fl & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, z, i as i32);
        self.mobjs[mo].spawnpoint = *mt;
        if self.mobjs[mo].tics > 0 {
            let r = self.p_random();
            let t = self.mobjs[mo].tics;
            self.mobjs[mo].tics = 1 + r % t;
        }
        if self.mobjs[mo].flags & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if self.mobjs[mo].flags & MF_COUNTITEM != 0 { self.totalitems += 1; }
        let m = &mut self.mobjs[mo];
        m.angle = mapangle(mt.angle);
        if mt.options & 8 != 0 { m.flags |= MF_AMBUSH; }
    }

    pub fn spawn_player(&mut self, mt: &MapThing) {
        let pn = mt.ty as usize - 1;
        if !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let mo = self.spawn_mobj((mt.x as i32) << 16, (mt.y as i32) << 16, ONFLOORZ, MT_PLAYER);
        let m = &mut self.mobjs[mo];
        if mt.ty > 1 { m.flags |= (mt.ty as i32 - 1) << MF_TRANSSHIFT; }
        m.angle = mapangle(mt.angle);
        m.player = pn;
        m.health = self.players[pn].health;
        let p = &mut self.players[pn];
        p.mo = mo;
        p.playerstate = PST_LIVE;
        p.refire = 0;
        p.message = None;
        p.damagecount = 0;
        p.bonuscount = 0;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.viewheight = VIEWHEIGHT;
        self.setup_psprites(pn);
        if self.deathmatch != 0 { self.players[pn].cards = [true; 6]; }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    pub fn player_reborn(&mut self, pn: usize) {
        let old = self.players[pn].clone();
        let mut p = Player::zero();
        p.frags = old.frags;
        p.killcount = old.killcount;
        p.itemcount = old.itemcount;
        p.secretcount = old.secretcount;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PST_LIVE;
        p.health = 100;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[0] = true;
        p.weaponowned[1] = true;
        p.ammo[AM_CLIP] = 50;
        p.maxammo = MAXAMMO;
        self.players[pn] = p;
    }

    fn check_spot(&mut self, pn: usize, mt: &MapThing) -> bool {
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if self.players[pn].mo == NIL {
            for i in 0..pn {
                let m = self.players[i].mo;
                if m != NIL && self.mobjs[m].x == x && self.mobjs[m].y == y { return false; }
            }
            return true;
        }
        let pmo = self.players[pn].mo;
        if !self.check_position(pmo, x, y) { return false; }
        if self.bodyqueslot >= 32 {
            let b = self.bodyque[self.bodyqueslot % 32];
            self.remove_mobj(b);
        }
        self.bodyque[self.bodyqueslot % 32] = pmo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = (mapangle(mt.angle) >> TOFINE) as usize;
        // DOS: "an" is signed, so angles >= 180 read finetangent (spec 01 §8.3)
        let (xa, ya) = match an {
            4096 => (FINETANGENT[2048], FINETANGENT[0]),
            5120 => (FINETANGENT[3072], FINETANGENT[1024]),
            6144 => (FINESINE[0], FINETANGENT[2048]),
            7168 => (FINESINE[1024], FINETANGENT[3072]),
            _ => (FINESINE[an + 2048], FINESINE[an]),
        };
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let mo = self.spawn_mobj(x + 20 * xa, y + 20 * ya, z, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound(Origin::Mobj(mo), sfx_telept); }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let sel = self.dmstarts.len() as i32;
        if sel < 4 { panic!("Only {} deathmatch spots, 4 required", sel); }
        for _ in 0..20 {
            let i = (self.p_random() % sel) as usize;
            let mt = self.dmstarts[i];
            if self.check_spot(pn, &mt) {
                self.dmstarts[i].ty = pn as i16 + 1;
                let mt = self.dmstarts[i];
                self.spawn_player(&mt);
                return;
            }
        }
        let mt = self.playerstarts[pn];
        self.spawn_player(&mt);
    }

    pub fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GA::LoadLevel;
            return;
        }
        let mo = self.players[pn].mo;
        self.mobjs[mo].player = NIL;
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn);
            return;
        }
        let mt = self.playerstarts[pn];
        if self.check_spot(pn, &mt) {
            self.spawn_player(&mt);
            return;
        }
        for i in 0..4 {
            let mut mt = self.playerstarts[i];
            if self.check_spot(pn, &mt) {
                mt.ty = pn as i16 + 1;
                self.spawn_player(&mt);
                self.playerstarts[i].ty = i as i16 + 1;
                return;
            }
        }
        self.spawn_player(&mt);
    }
}
