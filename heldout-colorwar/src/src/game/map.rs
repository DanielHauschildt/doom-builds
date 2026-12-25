//! Loading a level (chapter 03).
use super::wad::lump_name;
use super::*;
use std::collections::HashMap;

/// Numbers and heights of textures and flats, and the animations and switches.
#[derive(Default)]
pub struct Names {
    pub tex: Vec<TexDef>,
    texnum: HashMap<String, i32>,
    pub firstflat: i32,
    pub numflats: i32,
    pub skyflat: i32,
    /// what is shown for each texture and flat
    pub textrans: Vec<i32>,
    pub flattrans: Vec<i32>,
    /// (is flat, first, last, count)
    pub anims: Vec<(bool, i32, i32, i32)>,
    /// pairs off, on
    pub switches: Vec<i32>,
}

#[derive(Clone, Default)]
pub struct TexDef {
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// column, row, name of the patch
    pub patches: Vec<(i32, i32, String)>,
}

pub fn i16le(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}
pub fn i32le(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Names {
    pub fn load(wad: &Wad, edition: Edition) -> Names {
        let mut n = Names::default();
        let pn = wad.must("PNAMES");
        let cnt = i32le(pn, 0) as usize;
        let pnames: Vec<String> = (0..cnt).map(|i| lump_name(&pn[4 + i * 8..12 + i * 8])).collect();
        for l in ["TEXTURE1", "TEXTURE2"] {
            let Some(d) = wad.get(l) else {
                if l == "TEXTURE1" { fatal("W_GetNumForName: TEXTURE1 not found!") }
                continue;
            };
            for i in 0..i32le(d, 0) as usize {
                let o = i32le(d, 4 + i * 4) as usize;
                if o > d.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let pc = i16le(d, o + 20) as usize;
                let patches = (0..pc)
                    .map(|p| {
                        let q = o + 22 + p * 10;
                        (i16le(d, q) as i32, i16le(d, q + 2) as i32, pnames.get(i16le(d, q + 4) as usize).cloned().unwrap_or_default())
                    })
                    .collect();
                let t = TexDef { name: lump_name(&d[o..o + 8]), width: i16le(d, o + 12) as i32, height: i16le(d, o + 14) as i32, patches };
                let num = n.tex.len() as i32;
                n.texnum.entry(t.name.clone()).or_insert(num);
                n.tex.push(t);
            }
        }
        let a = wad.find("F_START").unwrap_or_else(|| fatal("W_GetNumForName: F_START not found!"));
        let b = wad.find("F_END").unwrap_or_else(|| fatal("W_GetNumForName: F_END not found!"));
        n.firstflat = a as i32 + 1;
        n.numflats = b as i32 - n.firstflat;
        n.skyflat = wad.find("F_SKY1").unwrap_or_else(|| fatal("R_FlatNumForName: F_SKY1 not found")) as i32 - n.firstflat;
        n.textrans = (0..n.tex.len() as i32).collect();
        n.flattrans = (0..n.numflats).collect();
        for &(flat, first, last) in tables::ANIMS.iter() {
            let (f, l) = if flat {
                if wad.find(first).is_none() {
                    continue;
                }
                (n.flat(wad, first), n.flat(wad, last))
            } else {
                if n.check_tex(first) == -1 {
                    continue;
                }
                (n.texture(first), n.texture(last))
            };
            if l - f < 1 {
                fatal(&format!("P_InitPicAnims: bad cycle from {first} to {last}"));
            }
            n.anims.push((flat, f, l, l - f + 1));
        }
        let ep = match edition {
            Edition::Shareware => 1,
            Edition::Registered | Edition::Retail => 2,
            Edition::Doom2 => 3,
        };
        for &(off, on, g) in tables::SWITCHES.iter() {
            if g != 0 && g <= ep {
                let p = (n.texture(off), n.texture(on));
                n.switches.push(p.0);
                n.switches.push(p.1);
            }
        }
        n
    }
    /// -1 if unknown, 0 for none
    pub fn check_tex(&self, name: &str) -> i32 {
        if name.starts_with('-') {
            return 0;
        }
        self.texnum.get(&name.to_ascii_uppercase()).copied().unwrap_or(-1)
    }
    pub fn texture(&self, name: &str) -> i32 {
        let t = self.check_tex(name);
        if t == -1 {
            fatal(&format!("R_TextureNumForName: {name} not found"));
        }
        t
    }
    pub fn flat(&self, wad: &Wad, name: &str) -> i32 {
        match wad.find(name) {
            Some(i) => i as i32 - self.firstflat,
            None => fatal(&format!("R_FlatNumForName: {name} not found")),
        }
    }
    pub fn tex_height(&self, t: i32) -> i32 {
        self.tex[t as usize].height << 16
    }
}

pub fn slope_of(dx: i32, dy: i32) -> Slope {
    if dx == 0 {
        Slope::Vertical
    } else if dy == 0 {
        Slope::Horizontal
    } else if fdiv(dy, dx) > 0 {
        Slope::Positive
    } else {
        Slope::Negative
    }
}

impl Game {
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.doom2() { format!("MAP{map:02}") } else { format!("E{episode}M{map}") }
    }

    /// Level start, chapter 03 §3.
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecrets = 0;
        self.wm.maxfrags = 0;
        self.wm.partime = 180;
        for p in self.players.iter_mut() {
            p.kills = 0;
            p.items = 0;
            p.secrets = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.stop_all_sounds();
        self.start_level_music();
        self.mo.clear();
        self.movers.clear();
        self.thinkers.clear();
        // references of players to the objects of the earlier level are gone
        for p in self.players.iter_mut() {
            p.attacker = NONE;
            p.mo = NONE;
        }
        self.linetarget = NONE;
        self.tm.thing = NONE;
        self.tm.ceilingline = NONE;
        self.tm.spechit.clear();
        let name = self.map_lump_name(self.episode, self.map);
        let base = self.wad.find(&name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {name} not found!")));
        self.leveltime = 0;
        self.load_map(base);
        self.bodyque.clear();
        self.dmstarts.clear();
        let things = self.wad.data(base + 1).to_vec();
        self.paint_start_level();
        self.load_things(&things);
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = NONE;
                    self.deathmatch_spawn(i);
                }
            }
        } else {
            for i in 0..4 {
                if self.playeringame[i] && (self.players[i].mo == NONE || self.players[i].mo >= self.mo.len()) {
                    fatal(&format!("The map has no start for player {}", i + 1));
                }
            }
        }
        self.itemque.clear();
        self.spawn_specials();
        self.paint_count_start();
    }

    fn load_map(&mut self, base: usize) {
        let wad = self.wad.clone();
        let lump = |n: usize| wad.data(base + n);
        // points
        let d = lump(4);
        let verts: Vec<(i32, i32)> = d.chunks_exact(4).map(|c| ((i16le(c, 0) as i32) << 16, (i16le(c, 2) as i32) << 16)).collect();
        // sectors
        self.sectors = lump(8)
            .chunks_exact(26)
            .map(|c| Sector {
                floor: (i16le(c, 0) as i32) << 16,
                ceil: (i16le(c, 2) as i32) << 16,
                floorpic: self.res.flat(&wad, &lump_name(&c[4..12])),
                ceilpic: self.res.flat(&wad, &lump_name(&c[12..20])),
                light: i16le(c, 20),
                special: i16le(c, 22),
                tag: i16le(c, 24),
                soundtarget: NONE,
                things: NONE,
                mover: NONE,
                ..Default::default()
            })
            .collect();
        self.numsectors = self.sectors.len();
        let fake = self.numsectors;
        self.sectors.push(Sector { floor: 1675863, ceil: 7341812, soundtarget: NONE, things: NONE, mover: NONE, ..Default::default() });
        // sides
        self.sides = lump(3)
            .chunks_exact(30)
            .map(|c| Side {
                xoff: (i16le(c, 0) as i32) << 16,
                yoff: (i16le(c, 2) as i32) << 16,
                top: self.res.texture(&lump_name(&c[4..12])),
                bottom: self.res.texture(&lump_name(&c[12..20])),
                mid: self.res.texture(&lump_name(&c[20..28])),
                sector: i16le(c, 28) as u16 as usize,
            })
            .collect();
        // lines
        self.lines = lump(2)
            .chunks_exact(14)
            .map(|c| {
                let v1 = verts[i16le(c, 0) as u16 as usize];
                let v2 = verts[i16le(c, 2) as u16 as usize];
                let sd = |o: usize| { let s = i16le(c, o); if s == -1 { NONE } else { s as u16 as usize } };
                let side = [sd(10), sd(12)];
                let (dx, dy) = (v2.0 - v1.0, v2.1 - v1.1);
                if side[0] == NONE {
                    fatal("A line of the map has no front side");
                }
                Line {
                    x1: v1.0, y1: v1.1, x2: v2.0, y2: v2.1, dx, dy,
                    flags: i16le(c, 4), special: i16le(c, 6), tag: i16le(c, 8),
                    side,
                    bbox: [v1.1.max(v2.1), v1.1.min(v2.1), v1.0.min(v2.0), v1.0.max(v2.0)],
                    slope: slope_of(dx, dy),
                    front: self.sides[side[0]].sector,
                    back: if side[1] == NONE { NONE } else { self.sides[side[1]].sector },
                    valid: 0,
                }
            })
            .collect();
        // wall pieces
        self.segs = lump(5)
            .chunks_exact(12)
            .map(|c| {
                let a = verts[i16le(c, 0) as u16 as usize];
                let b = verts[i16le(c, 2) as u16 as usize];
                let line = i16le(c, 6) as u16 as usize;
                let s = (i16le(c, 8) & 1) as usize;
                let l = &self.lines[line];
                if l.side[s] == NONE {
                    fatal("A wall piece of the map has no side");
                }
                let back = if l.flags & ML_TWOSIDED != 0 {
                    if l.side[s ^ 1] == NONE { fake } else { self.sides[l.side[s ^ 1]].sector }
                } else {
                    NONE
                };
                Seg {
                    x1: a.0, y1: a.1, x2: b.0, y2: b.1,
                    angle: (i16le(c, 4) as u16 as u32) << 16,
                    line,
                    side: l.side[s],
                    offset: (i16le(c, 10) as i32) << 16,
                    front: self.sides[l.side[s]].sector,
                    back,
                }
            })
            .collect();
        self.ssecs = lump(6)
            .chunks_exact(4)
            .map(|c| {
                let first = i16le(c, 2) as u16 as usize;
                Subsector { count: i16le(c, 0) as u16 as usize, first, sector: self.segs[first].front }
            })
            .collect();
        self.nodes = lump(7)
            .chunks_exact(28)
            .map(|c| {
                let f = |o: usize| (i16le(c, o) as i32) << 16;
                Node {
                    x: f(0), y: f(2), dx: f(4), dy: f(6),
                    bbox: [[f(8), f(10), f(12), f(14)], [f(16), f(18), f(20), f(22)]],
                    child: [i16le(c, 24) as u16, i16le(c, 26) as u16],
                }
            })
            .collect();
        // blockmap
        self.blockmap = lump(10).chunks_exact(2).map(|c| i16le(c, 0)).collect();
        self.bmaporgx = (self.blockmap[0] as i32) << 16;
        self.bmaporgy = (self.blockmap[1] as i32) << 16;
        self.bmapw = self.blockmap[2] as i32;
        self.bmaph = self.blockmap[3] as i32;
        self.blocklinks = vec![NONE; (self.bmapw * self.bmaph).max(0) as usize];
        // lines of each sector, center, block range
        let mut total = 0;
        for i in 0..self.lines.len() {
            let (f, b) = (self.lines[i].front, self.lines[i].back);
            self.sectors[f].lines.push(i);
            total += 1;
            if b != NONE && b != f {
                self.sectors[b].lines.push(i);
                total += 1;
            }
        }
        for s in self.sectors[..self.numsectors].iter_mut() {
            let mut bx = [MININT, MAXINT, MAXINT, MININT];
            for &l in &s.lines {
                let l = &self.lines[l];
                for (x, y) in [(l.x1, l.y1), (l.x2, l.y2)] {
                    if x < bx[LEFT] { bx[LEFT] = x } else if x > bx[RIGHT] { bx[RIGHT] = x }
                    if y < bx[BOTTOM] { bx[BOTTOM] = y } else if y > bx[TOP] { bx[TOP] = y }
                }
            }
            s.org = ((bx[RIGHT] + bx[LEFT]) / 2, (bx[TOP] + bx[BOTTOM]) / 2);
            let r = 32 * FU;
            s.blockbox = [
                ((bx[TOP] - self.bmaporgy + r) >> 23).min(self.bmaph - 1),
                ((bx[BOTTOM] - self.bmaporgy - r) >> 23).max(0),
                ((bx[LEFT] - self.bmaporgx - r) >> 23).max(0),
                ((bx[RIGHT] - self.bmaporgx + r) >> 23).min(self.bmapw - 1),
            ];
        }
        // sight table, filled up as the original's memory was
        self.reject = lump(9).to_vec();
        let need = (self.numsectors * self.numsectors).div_ceil(8);
        if self.reject.len() < need {
            let mut pad = Vec::new();
            pad.extend((total * 4 + 24i32).to_le_bytes());
            pad.extend([0, 0, 0, 0, 50, 0, 0, 0, 0x11, 0x4A, 0x1D, 0]);
            let miss = need - self.reject.len();
            for i in 0..miss {
                self.reject.push(pad.get(i).copied().unwrap_or(0));
            }
        }
        self.valid = 1;
    }

    /// The line numbers of a cell, as stored.
    #[inline]
    pub fn cell_lines(&self, cell: i32) -> usize {
        self.blockmap.get(4 + cell as usize).map(|&o| o as u16 as usize).unwrap_or(usize::MAX - 1)
    }

    /// Side of a split or a point (chapter 05 §1.3): 0 front, 1 back.
    #[inline]
    pub fn node_side(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> usize {
        if ndx == 0 {
            return if x <= nx { (ndy > 0) as usize } else { (ndy < 0) as usize };
        }
        if ndy == 0 {
            return if y <= ny { (ndx < 0) as usize } else { (ndx > 0) as usize };
        }
        let dx = x.wrapping_sub(nx);
        let dy = y.wrapping_sub(ny);
        if (ndy ^ ndx ^ dx ^ dy) < 0 {
            return ((ndy ^ dx) < 0) as usize;
        }
        let left = fmul(ndy >> 16, dx);
        let right = fmul(dy, ndx >> 16);
        (right >= left) as usize
    }

    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        loop {
            let d = &self.nodes[n];
            let c = d.child[Self::node_side(x, y, d.x, d.y, d.dx, d.dy)];
            if c & 0x8000 != 0 {
                return (c & 0x7fff) as usize;
            }
            n = c as usize;
        }
    }
    pub fn sector_at(&self, x: i32, y: i32) -> usize {
        self.ssecs[self.point_in_subsector(x, y)].sector
    }
}
