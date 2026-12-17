// Level loading (spec 03 §2, §3)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::wad::{rd16, rdu16};

impl Game {
    pub fn map_name(&self, episode: i32, map: i32) -> String {
        if self.commercial { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
    }

    pub fn setup_level(&mut self) {
        self.level_serial = self.level_serial.wrapping_add(1);
        self.totalkills = 0; self.totalitems = 0; self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() { p.killcount = 0; p.secretcount = 0; p.itemcount = 0; }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        // all objects and movers gone
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.thinkers_dirty = false;
        let name = self.map_name(self.gameepisode, self.gamemap);
        let lumpnum = self.wad.get_num(&name);
        self.leveltime = 0;
        self.load_blockmap(lumpnum + 10);
        self.load_vertexes(lumpnum + 4);
        self.load_sectors(lumpnum + 8);
        self.load_sidedefs(lumpnum + 3);
        self.load_linedefs(lumpnum + 2);
        self.load_subsectors(lumpnum + 6);
        self.load_nodes(lumpnum + 7);
        crate::game::build_pis_grid(self);
        self.load_segs(lumpnum + 5);
        self.group_lines();
        crate::game::build_sightsegs(self);
        self.load_reject(lumpnum + 9);
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.load_things(lumpnum + 1);
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NIL;
                    self.deathmatch_spawn_player(i);
                }
            }
        } else {
            for i in 0..4 {
                if self.playeringame[i] && !self.player_started[i] {
                    crate::fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    fn load_blockmap(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 2;
        let mut bm = Vec::with_capacity(n);
        for i in 0..n { bm.push(rd16(d, i * 2) as i16); }
        self.bmaporgx = (bm[0] as i32) << FRACBITS;
        self.bmaporgy = (bm[1] as i32) << FRACBITS;
        self.bmapwidth = bm[2] as i32;
        self.bmapheight = bm[3] as i32;
        self.blockmaplump = bm;
        self.blocklinks = vec![NIL; (self.bmapwidth * self.bmapheight).max(0) as usize];
    }

    fn load_vertexes(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        self.vertexes = (0..d.len() / 4).map(|i| Vertex { x: rd16(d, i * 4) << FRACBITS, y: rd16(d, i * 4 + 2) << FRACBITS }).collect();
    }

    fn load_sectors(&mut self, lump: usize) {
        let n = self.wad.lump(lump).len() / 26;
        let mut secs = Vec::with_capacity(n);
        for i in 0..n {
            let d = self.wad.lump(lump);
            let o = i * 26;
            let floorpic = self.tex.flat_num(&self.wad, &d[o + 4..o + 12]);
            let ceilingpic = self.tex.flat_num(&self.wad, &d[o + 12..o + 20]);
            secs.push(Sector {
                floorheight: rd16(d, o) << FRACBITS,
                ceilingheight: rd16(d, o + 2) << FRACBITS,
                floorpic, ceilingpic,
                lightlevel: rd16(d, o + 20),
                special: rd16(d, o + 22),
                tag: rd16(d, o + 24),
                soundtraversed: 0, soundtarget: NIL, blockbox: [0; 4], soundorg_x: 0, soundorg_y: 0,
                validcount: 0, thinglist: NIL, specialdata: NIL, linecount: 0, lines: 0,
            });
        }
        self.numsectors = n;
        self.sectors = secs;
    }

    fn load_sidedefs(&mut self, lump: usize) {
        let n = self.wad.lump(lump).len() / 30;
        let mut sides = Vec::with_capacity(n);
        for i in 0..n {
            let d = self.wad.lump(lump);
            let o = i * 30;
            sides.push(Side {
                textureoffset: rd16(d, o) << FRACBITS,
                rowoffset: rd16(d, o + 2) << FRACBITS,
                toptexture: self.tex.texture_num(&d[o + 4..o + 12]),
                bottomtexture: self.tex.texture_num(&d[o + 12..o + 20]),
                midtexture: self.tex.texture_num(&d[o + 20..o + 28]),
                sector: rd16(d, o + 28) as u32,
            });
        }
        self.sides = sides;
        self.sides_version = self.sides_version.wrapping_add(1);
    }

    fn load_linedefs(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 14;
        let mut lines = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 14;
            let v1 = rdu16(d, o) as u32;
            let v2 = rdu16(d, o + 2) as u32;
            let (p1, p2) = (&self.vertexes[v1 as usize], &self.vertexes[v2 as usize]);
            let dx = p2.x.wrapping_sub(p1.x);
            let dy = p2.y.wrapping_sub(p1.y);
            let slopetype = if dx == 0 { ST_VERTICAL } else if dy == 0 { ST_HORIZONTAL } else if fdiv(dy, dx) > 0 { ST_POSITIVE } else { ST_NEGATIVE };
            let bbox = [p1.y.max(p2.y), p1.y.min(p2.y), p1.x.min(p2.x), p1.x.max(p2.x)];
            let s0 = rd16(d, o + 10);
            let s1 = rd16(d, o + 12);
            let frontsector = if s0 != -1 { self.sides[s0 as usize].sector } else { crate::fatal("line without front side") };
            let backsector = if s1 != -1 { self.sides[s1 as usize].sector } else { NIL };
            lines.push(Line {
                v1, v2, dx, dy,
                flags: rd16(d, o + 4) & 0xffff, special: rd16(d, o + 6), tag: rd16(d, o + 8),
                sidenum: [s0, s1], bbox, slopetype, frontsector, backsector, validcount: 0,
            });
        }
        self.lines = lines;
    }

    fn load_subsectors(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        self.subsectors = (0..d.len() / 4).map(|i| Subsector { sector: 0, numlines: rdu16(d, i * 4), firstline: rdu16(d, i * 4 + 2) }).collect();
    }

    fn load_nodes(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        self.nodes = (0..d.len() / 28).map(|i| {
            let o = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 { for k in 0..4 { bbox[j][k] = rd16(d, o + 8 + j * 8 + k * 2) << FRACBITS; } }
            Node { x: rd16(d, o) << FRACBITS, y: rd16(d, o + 2) << FRACBITS, dx: rd16(d, o + 4) << FRACBITS, dy: rd16(d, o + 6) << FRACBITS, bbox, children: [rdu16(d, o + 24) as u32, rdu16(d, o + 26) as u32] }
        }).collect();
        self.cnodes = self.nodes.iter().map(|n| crate::game::CNode { x: n.x, y: n.y, dx: n.dx, dy: n.dy, children: n.children }).collect();
        for c in &self.pis_cache { c.set((0, 0, u32::MAX)); }
    }

    fn load_segs(&mut self, lump: usize) {
        let d = self.wad.lump(lump);
        let n = d.len() / 12;
        let mut segs = Vec::with_capacity(n);
        let mut fake: Option<u32> = None;
        for i in 0..n {
            let o = i * 12;
            let linedef = rdu16(d, o + 6) as u32;
            let side = rd16(d, o + 8) as usize;
            let ld = &self.lines[linedef as usize];
            let sd = ld.sidenum[side & 1];
            if sd < 0 { crate::fatal("P_LoadSegs: seg side doesn't exist"); }
            let frontsector = self.sides[sd as usize].sector;
            let backsector = if ld.flags & ML_TWOSIDED != 0 {
                let other = ld.sidenum[(side & 1) ^ 1];
                if other >= 0 { self.sides[other as usize].sector } else {
                    *fake.get_or_insert_with(|| 0)
                }
            } else { NIL };
            let needs_fake = ld.flags & ML_TWOSIDED != 0 && ld.sidenum[(side & 1) ^ 1] < 0;
            segs.push(Seg {
                v1: rdu16(d, o) as u32, v2: rdu16(d, o + 2) as u32,
                angle: ((rd16(d, o + 4) as u32) << 16), offset: rd16(d, o + 10) << FRACBITS,
                sidedef: sd as u32, linedef, frontsector, backsector: if needs_fake { u32::MAX - 1 } else { backsector },
            });
        }
        // the made-up sector for two-sided lines without a back side
        if segs.iter().any(|s| s.backsector == u32::MAX - 1) {
            let idx = self.sectors.len() as u32;
            self.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, floorpic: 0, ceilingpic: 0, lightlevel: 0, special: 0, tag: 0,
                soundtraversed: 0, soundtarget: NIL, blockbox: [0; 4], soundorg_x: 0, soundorg_y: 0, validcount: 0, thinglist: NIL, specialdata: NIL, linecount: 0, lines: 0 });
            for s in segs.iter_mut() { if s.backsector == u32::MAX - 1 { s.backsector = idx; } }
        }
        let _ = fake;
        self.segs = segs;
    }

    fn group_lines(&mut self) {
        for ss in self.subsectors.iter_mut() {
            ss.sector = self.segs[ss.firstline as usize].frontsector;
        }
        let ns = self.numsectors;
        let mut counts = vec![0usize; ns];
        for l in self.lines.iter() {
            counts[l.frontsector as usize] += 1;
            if l.backsector != NIL && l.backsector != l.frontsector { counts[l.backsector as usize] += 1; }
        }
        let mut start = 0;
        for i in 0..ns {
            self.sectors[i].lines = start;
            self.sectors[i].linecount = 0;
            start += counts[i];
        }
        self.linebuffer = vec![0; start];
        for (li, l) in self.lines.iter().enumerate() {
            let f = l.frontsector as usize;
            let s = &mut self.sectors[f];
            self.linebuffer[s.lines + s.linecount] = li as u32;
            s.linecount += 1;
            if l.backsector != NIL && l.backsector != l.frontsector {
                let s = &mut self.sectors[l.backsector as usize];
                self.linebuffer[s.lines + s.linecount] = li as u32;
                s.linecount += 1;
            }
        }
        for i in 0..ns {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN]; // top, bottom, left, right
            let (st, cnt) = (self.sectors[i].lines, self.sectors[i].linecount);
            for k in 0..cnt {
                let l = &self.lines[self.linebuffer[st + k] as usize];
                for v in [l.v1, l.v2] {
                    let p = &self.vertexes[v as usize];
                    if p.x < bbox[BOXLEFT] { bbox[BOXLEFT] = p.x; } else if p.x > bbox[BOXRIGHT] { bbox[BOXRIGHT] = p.x; }
                    if p.y < bbox[BOXBOTTOM] { bbox[BOXBOTTOM] = p.y; } else if p.y > bbox[BOXTOP] { bbox[BOXTOP] = p.y; }
                }
            }
            let s = &mut self.sectors[i];
            if cnt == 0 {
                s.soundorg_x = 0; s.soundorg_y = 0;
            } else {
                s.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                s.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut b = bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            b = if b >= self.bmapheight { self.bmapheight - 1 } else { b };
            s.blockbox[BOXTOP] = b;
            b = bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            s.blockbox[BOXBOTTOM] = if b < 0 { 0 } else { b };
            b = bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            s.blockbox[BOXRIGHT] = if b >= self.bmapwidth { self.bmapwidth - 1 } else { b };
            b = bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            s.blockbox[BOXLEFT] = if b < 0 { 0 } else { b };
        }
    }

    fn load_reject(&mut self, lump: usize) {
        let d = self.wad.lump(lump).to_vec();
        let ns = self.numsectors;
        let need = (ns * ns + 7) / 8;
        let mut r = d;
        if r.len() < need {
            let total = self.linebuffer.len() as u32;
            let mut pad = Vec::new();
            pad.extend_from_slice(&(4 * total + 24).to_le_bytes());
            pad.extend_from_slice(&[0, 0, 0, 0]);
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4a, 0x1d, 0]);
            let mut k = 0;
            while r.len() < need {
                r.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        self.rejectmatrix = r;
    }

    fn load_things(&mut self, lump: usize) {
        self.player_started = [false; 4];
        let d = self.wad.lump(lump).to_vec();
        for i in 0..d.len() / 10 {
            let o = i * 10;
            let mt = MapThing { x: rd16(&d, o) as i16, y: rd16(&d, o + 2) as i16, angle: rd16(&d, o + 4) as i16, typ: rd16(&d, o + 6) as i16, options: rd16(&d, o + 8) as i16 };
            if !self.commercial {
                match mt.typ { 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break, _ => {} }
            }
            if mt.typ >= 1 && mt.typ <= 4 { self.player_started[(mt.typ - 1) as usize] = true; }
            self.spawn_map_thing(mt);
        }
    }

    // ---------- respawning players ----------
    fn fog_shift(angle: i16) -> (i32, i32) {
        let an = ANG45.wrapping_mul((angle as i32 / 45) as u32) >> 29;
        match an {
            0 => (1310700, 500), 1 => (926460, 927160), 2 => (-500, 1310700), 3 => (-927160, 926460),
            4 => (500, 876761216), 5 => (1311720, -1309700), 6 => (500, 500), _ => (927160, 1311720),
        }
    }

    pub fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        if self.players[pn].mo == NIL {
            for i in 0..pn {
                if !self.playeringame[i] { continue; }
                let m = self.players[i].mo;
                if m != NIL && self.mobjs[m as usize].x == x && self.mobjs[m as usize].y == y { return false; }
            }
            return true;
        }
        let pmo = self.players[pn].mo;
        if !self.check_position(pmo, x, y) { return false; }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            self.remove_mobj(old);
        }
        self.bodyque[self.bodyqueslot % 32] = pmo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fl = self.sectors[self.subsectors[ss as usize].sector as usize].floorheight;
        let (xa, ya) = Self::fog_shift(mt.angle);
        let mo = self.spawn_mobj(x.wrapping_add(xa), y.wrapping_add(ya), fl, crate::tables::mt::MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound_mobj(mo, crate::tables::sfx::TELEPT); }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let n = self.deathmatchstarts.len();
        if n < 4 { crate::fatal("Only %i deathmatch spots, 4 required"); }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % n;
            let mut mt = self.deathmatchstarts[i];
            if self.check_spot(pn, mt) {
                mt.typ = pn as i16 + 1;
                self.spawn_player(mt);
                return;
            }
        }
        let mt = self.playerstarts[pn];
        self.spawn_player(mt);
    }

    pub fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        let mo = self.players[pn].mo;
        if mo != NIL { self.mobjs[mo as usize].player = -1; }
        if self.deathmatch != 0 { self.deathmatch_spawn_player(pn); return; }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, own) { self.spawn_player(own); return; }
        for i in 0..4 {
            let st = self.playerstarts[i];
            if self.check_spot(pn, st) {
                self.playerstarts[i].typ = pn as i16 + 1;
                let st2 = self.playerstarts[i];
                self.spawn_player(st2);
                self.playerstarts[i].typ = i as i16 + 1;
                return;
            }
        }
        let own = self.playerstarts[pn];
        self.spawn_player(own);
    }
}
