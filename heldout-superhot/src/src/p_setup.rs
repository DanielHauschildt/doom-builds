//! Chapter 03 §2-4: map loading and level setup.
use crate::game::*;
use crate::math::*;
use crate::wad::*;

impl Game {
    pub fn setup_level(&mut self) {
        self.totalkills = 0; self.totalitems = 0; self.totalsecret = 0;
        self.wminfo.maxfrags = 0; self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0; p.secretcount = 0; p.itemcount = 0;
            // pointers into the previous level's freed memory
            p.attacker = NIL;
            if p.mo != NIL { p.mo = NIL; }
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        self.init_thinkers();
        let label = if self.commercial() { format!("MAP{:02}", self.gamemap) } else { format!("E{}M{}", self.gameepisode, self.gamemap) };
        let l = self.wad.get(&label);
        self.leveltime = 0;
        self.load_blockmap(l + 10);
        self.vertexes = self.wad.data(l + 4).chunks_exact(4).map(|b| (i16at(b, 0) << 16, i16at(b, 2) << 16)).collect();
        self.load_sectors(l + 8);
        self.load_sides(l + 3);
        self.load_lines(l + 2);
        self.subsectors = self.wad.data(l + 6).chunks_exact(4)
            .map(|b| Subsector { sector: 0, numlines: i16at(b, 0) as usize, firstline: i16at(b, 2) as usize }).collect();
        self.nodes = self.wad.data(l + 7).chunks_exact(28).map(|b| {
            let bb = |o: usize| [i16at(b, o) << 16, i16at(b, o + 2) << 16, i16at(b, o + 4) << 16, i16at(b, o + 6) << 16];
            Node { x: i16at(b, 0) << 16, y: i16at(b, 2) << 16, dx: i16at(b, 4) << 16, dy: i16at(b, 6) << 16,
                bbox: [bb(8), bb(16)], children: [i16at(b, 24) & 0xFFFF, i16at(b, 26) & 0xFFFF] }
        }).collect();
        self.load_segs(l + 5);
        self.reject = self.wad.data(l + 9).to_vec();
        self.group_lines();
        self.bodyqueslot = 0;
        self.dmstarts.clear();
        // the visit stamps restart with the fresh level arrays
        self.load_things(l + 1);
        if self.deathmatch != 0 {
            for i in 0..4 { if self.playeringame[i] { self.players[i].mo = NIL; self.deathmatch_spawn_player(i); } }
        }
        self.iquehead = 0; self.iquetail = 0;
        self.spawn_specials();
    }
    fn load_blockmap(&mut self, n: usize) {
        let d = self.wad.data(n);
        let w: Vec<i32> = d.chunks_exact(2).map(|b| i16at(b, 0)).collect();
        if w.len() < 4 { fatal("bad BLOCKMAP lump"); }
        self.bmaporgx = w[0] << 16; self.bmaporgy = w[1] << 16;
        self.bmapwidth = w[2]; self.bmapheight = w[3];
        self.blocklinks = vec![NIL; (w[2] * w[3]).max(0) as usize];
        self.blockmaplump = w;
    }
    fn load_sectors(&mut self, n: usize) {
        let mut v = Vec::new();
        for b in self.wad.data(n).chunks_exact(26) {
            v.push(Sector {
                floorheight: i16at(b, 0) << 16, ceilingheight: i16at(b, 2) << 16,
                floorpic: self.flat_num(raw8(&b[4..12])), ceilingpic: self.flat_num(raw8(&b[12..20])),
                lightlevel: i16at(b, 20), special: i16at(b, 22), tag: i16at(b, 24), soundtraversed: 0, soundtarget: NIL,
                blockbox: [0; 4], soundorg: (0, 0), validcount: 0, thinglist: NIL, specialdata: NIL, linecount: 0, firstline: 0,
            });
        }
        self.sectors = v;
    }
    fn load_sides(&mut self, n: usize) {
        let mut v = Vec::new();
        for b in self.wad.data(n).chunks_exact(30) {
            v.push(Side { textureoffset: i16at(b, 0) << 16, rowoffset: i16at(b, 2) << 16, top: self.r.texture_num(&b[4..12]),
                bottom: self.r.texture_num(&b[12..20]), mid: self.r.texture_num(&b[20..28]), sector: i16at(b, 28) as usize });
        }
        self.sides = v;
    }
    fn load_lines(&mut self, n: usize) {
        let mut v = Vec::new();
        for b in self.wad.data(n).chunks_exact(14) {
            let (v1, v2) = (i16at(b, 0) as usize, i16at(b, 2) as usize);
            let ((x1, y1), (x2, y2)) = (self.vertexes[v1], self.vertexes[v2]);
            let (dx, dy) = (x2 - x1, y2 - y1);
            let slope = if dx == 0 { Slope::Vertical } else if dy == 0 { Slope::Horizontal } else if fixed_div(dy, dx) > 0 { Slope::Positive } else { Slope::Negative };
            let sn = [i16at(b, 10), i16at(b, 12)];
            let sec = |s: i32| if s != -1 { self.sides[s as usize].sector } else { NIL };
            v.push(Line { v1, v2, x1, y1, x2, y2, dx, dy, flags: i16at(b, 4), special: i16at(b, 6), tag: i16at(b, 8), sidenum: sn,
                bbox: [y1.max(y2), y1.min(y2), x1.min(x2), x1.max(x2)], slope, front: sec(sn[0]), back: sec(sn[1]), validcount: 0 });
        }
        self.lines = v;
    }
    fn load_segs(&mut self, n: usize) {
        let mut v = Vec::new();
        for b in self.wad.data(n).chunks_exact(12) {
            let line = i16at(b, 6) as usize;
            let sd = i16at(b, 8) as usize;
            let li = &self.lines[line];
            let side = li.sidenum[sd] as usize;
            let back = if li.flags & ML_TWOSIDED != 0 && li.sidenum[sd ^ 1] != -1 { self.sides[li.sidenum[sd ^ 1] as usize].sector } else { NIL };
            v.push(Seg { v1: i16at(b, 0) as usize, v2: i16at(b, 2) as usize, angle: (i16at(b, 4) as u32) << 16, offset: i16at(b, 10) << 16,
                side, line, front: self.sides[side].sector, back });
        }
        self.segs = v;
    }
    fn group_lines(&mut self) {
        for i in 0..self.subsectors.len() {
            self.subsectors[i].sector = self.sides[self.segs[self.subsectors[i].firstline].side].sector;
        }
        let mut per: Vec<Vec<usize>> = vec![Vec::new(); self.sectors.len()];
        for (i, l) in self.lines.iter().enumerate() {
            if l.front != NIL { per[l.front].push(i); }
            if l.back != NIL && l.back != l.front { per[l.back].push(i); }
        }
        self.linebuf.clear();
        for (si, ls) in per.iter().enumerate() {
            let mut bb = [MININT, MAXINT, MAXINT, MININT];
            for &i in ls {
                let l = &self.lines[i];
                add_to_box(&mut bb, l.x1, l.y1);
                add_to_box(&mut bb, l.x2, l.y2);
            }
            let (ox, oy, w, h) = (self.bmaporgx, self.bmaporgy, self.bmapwidth, self.bmapheight);
            let s = &mut self.sectors[si];
            s.firstline = self.linebuf.len();
            s.linecount = ls.len();
            self.linebuf.extend_from_slice(ls);
            s.soundorg = ((bb[BOXRIGHT] + bb[BOXLEFT]) / 2, (bb[BOXTOP] + bb[BOXBOTTOM]) / 2);
            s.blockbox[BOXTOP] = ((bb[BOXTOP] - oy + MAXRADIUS) >> 23).min(h - 1);
            s.blockbox[BOXBOTTOM] = ((bb[BOXBOTTOM] - oy - MAXRADIUS) >> 23).max(0);
            s.blockbox[BOXRIGHT] = ((bb[BOXRIGHT] - ox + MAXRADIUS) >> 23).min(w - 1);
            s.blockbox[BOXLEFT] = ((bb[BOXLEFT] - ox - MAXRADIUS) >> 23).max(0);
        }
    }
    fn load_things(&mut self, n: usize) {
        let things: Vec<MapThing> = self.wad.data(n).chunks_exact(10)
            .map(|b| MapThing { x: i16at(b, 0), y: i16at(b, 2), angle: i16at(b, 4), typ: i16at(b, 6), options: i16at(b, 8) }).collect();
        for mt in things {
            if !self.commercial() && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) { break; } // sic: break
            self.spawn_map_thing(mt);
        }
    }
    pub fn flat_num(&self, name: [u8; 8]) -> i32 {
        let i = self.wad.check8(name);
        if i < 0 { fatal(&format!("R_FlatNumForName: {} not found", String::from_utf8_lossy(&name))); }
        i - self.r.firstflat as i32
    }
    pub fn flat_num_s(&self, name: &str) -> i32 { self.flat_num(name8(name)) }
}
