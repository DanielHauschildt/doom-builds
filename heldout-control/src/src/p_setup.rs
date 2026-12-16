//! Level loading (p_setup.c) and BSP point location.
use crate::defs::*;
use crate::game::Game;
use crate::tables::*;
use crate::wad::*;

const MAXRADIUS: i32 = 32 * FU;

impl Game {
    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[n];
            let c = node.children[point_on_node_side(x, y, &node.d)];
            if c & 0x8000 != 0 {
                return (c & 0x7fff) as usize;
            }
            n = c as usize;
        }
    }

    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1; // initial height is set by player think
        self.init_thinkers();
        // Mobj 0 stands for anything left over from the previous level.
        self.m.clear();
        let t = self.th.len();
        self.th.push(Thinker { prev: 0, next: 0, func: Func::Removed, obj: Obj::Mobj(0) });
        self.m.push(Mobj { th: t, ..Mobj::default() });
        for p in self.players.iter_mut() {
            if p.attacker != NIL {
                p.attacker = 0;
            }
            if p.mo != NIL {
                p.mo = 0;
            }
        }
        self.doors.clear();
        self.floors.clear();
        self.ceilings.clear();
        self.plats.clear();
        self.flashes.clear();
        self.strobes.clear();
        self.glows.clear();
        self.flickers.clear();
        self.leveltime = 0;

        let name = if self.res.commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let base = self.res.wad.num(&name);
        self.load_blockmap(base + 10);
        let verts: Vec<Vertex> = self.res.wad.lump(base + 4).chunks_exact(4)
            .map(|c| Vertex { x: i16at(c, 0) << 16, y: i16at(c, 2) << 16 }).collect();
        self.load_sectors(base + 8);
        self.load_sides(base + 3);
        self.load_lines(base + 2, &verts);
        self.subsectors = self.res.wad.lump(base + 6).chunks_exact(4)
            .map(|c| Subsector { sector: 0, numlines: i16at(c, 0) as u16 as usize, firstline: i16at(c, 2) as u16 as usize })
            .collect();
        self.nodes = self.res.wad.lump(base + 7).chunks_exact(28).map(|c| {
            let f = |i: usize| i16at(c, i * 2) << 16;
            Node {
                d: Divline { x: f(0), y: f(1), dx: f(2), dy: f(3) },
                bbox: [[f(4), f(5), f(6), f(7)], [f(8), f(9), f(10), f(11)]],
                children: [i16at(c, 24) as u16, i16at(c, 26) as u16],
            }
        }).collect();
        self.load_segs(base + 5, &verts);
        self.group_lines();
        self.load_reject(base + 9);

        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        self.load_things(base + 1);
        if self.deathmatch != 0 {
            self.spawn_deathmatch_players();
        }
        self.itemque.clear();
        self.spawn_specials();
    }

    fn load_blockmap(&mut self, l: usize) {
        self.blockmaplump = self.res.wad.lump(l).chunks_exact(2).map(|c| i16at(c, 0) as i16).collect();
        let b = &self.blockmaplump;
        self.bmaporgx = (b[0] as i32) << 16;
        self.bmaporgy = (b[1] as i32) << 16;
        self.bmapwidth = b[2] as i32;
        self.bmapheight = b[3] as i32;
        self.blocklinks = vec![NIL; (self.bmapwidth * self.bmapheight) as usize];
    }

    fn load_sectors(&mut self, l: usize) {
        let d = self.res.wad.lump(l);
        self.sectors = d.chunks_exact(26).map(|c| Sector {
            floorheight: i16at(c, 0) << 16,
            ceilingheight: i16at(c, 2) << 16,
            floorpic: self.res.flat_num(&name8(&c[4..])),
            ceilingpic: self.res.flat_num(&name8(&c[12..])),
            lightlevel: i16at(c, 20),
            special: i16at(c, 22),
            tag: i16at(c, 24),
            soundtraversed: 0,
            soundtarget: NIL,
            blockbox: [0; 4],
            soundorg: (0, 0),
            validcount: 0,
            rvalid: 0,
            thinglist: NIL,
            specialdata: NIL,
            linestart: 0,
            linecount: 0,
        }).collect();
    }

    fn load_sides(&mut self, l: usize) {
        let d = self.res.wad.lump(l);
        self.sides = d.chunks_exact(30).map(|c| Side {
            textureoffset: i16at(c, 0) << 16,
            rowoffset: i16at(c, 2) << 16,
            toptexture: self.res.texture_num(&name8(&c[4..])),
            bottomtexture: self.res.texture_num(&name8(&c[12..])),
            midtexture: self.res.texture_num(&name8(&c[20..])),
            sector: i16at(c, 28) as usize,
        }).collect();
    }

    fn load_lines(&mut self, l: usize, verts: &[Vertex]) {
        let d = self.res.wad.lump(l);
        self.lines = d.chunks_exact(14).map(|c| {
            let v1 = verts[i16at(c, 0) as u16 as usize];
            let v2 = verts[i16at(c, 2) as u16 as usize];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let sidenum = [i16at(c, 10), i16at(c, 12)];
            let sec = |s: i32| if s != -1 { self.sides[s as u16 as usize].sector } else { NIL };
            Line {
                v1,
                v2,
                dx,
                dy,
                flags: i16at(c, 4),
                special: i16at(c, 6),
                tag: i16at(c, 8),
                sidenum,
                bbox: [v1.y.max(v2.y), v1.y.min(v2.y), v1.x.min(v2.x), v1.x.max(v2.x)],
                slopetype: if dx == 0 {
                    Slope::Vertical
                } else if dy == 0 {
                    Slope::Horizontal
                } else if fdiv(dy, dx) > 0 {
                    Slope::Positive
                } else {
                    Slope::Negative
                },
                front: sec(sidenum[0]),
                back: sec(sidenum[1]),
                validcount: 0,
            }
        }).collect();
    }

    fn load_segs(&mut self, l: usize, verts: &[Vertex]) {
        let d = self.res.wad.lump(l);
        self.segs = d.chunks_exact(12).map(|c| {
            let line = i16at(c, 6) as u16 as usize;
            let s = i16at(c, 8) as usize;
            let ld = &self.lines[line];
            let side = ld.sidenum[s] as u16 as usize;
            let back = if ld.flags & ML_TWOSIDED != 0 {
                let o = ld.sidenum[s ^ 1];
                if o == -1 {
                    eprintln!("warning: two-sided line {line} without a second side");
                    NIL
                } else {
                    self.sides[o as u16 as usize].sector
                }
            } else {
                NIL
            };
            Seg {
                v1: verts[i16at(c, 0) as u16 as usize],
                v2: verts[i16at(c, 2) as u16 as usize],
                angle: (i16at(c, 4) as u32) << 16,
                offset: i16at(c, 10) << 16,
                side,
                line,
                front: self.sides[side].sector,
                back,
            }
        }).collect();
    }

    fn group_lines(&mut self) {
        for ss in self.subsectors.iter_mut() {
            ss.sector = self.sides[self.segs[ss.firstline].side].sector;
        }
        let mut per: Vec<Vec<usize>> = vec![Vec::new(); self.sectors.len()];
        for (i, l) in self.lines.iter().enumerate() {
            per[l.front].push(i);
            if l.back != NIL && l.back != l.front {
                per[l.back].push(i);
            }
        }
        self.linebuffer.clear();
        for (i, s) in self.sectors.iter_mut().enumerate() {
            s.linestart = self.linebuffer.len();
            s.linecount = per[i].len();
            let mut bb = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &l in &per[i] {
                self.linebuffer.push(l);
                for v in [self.lines[l].v1, self.lines[l].v2] {
                    // M_AddToBox
                    if v.x < bb[BOXLEFT] {
                        bb[BOXLEFT] = v.x;
                    } else if v.x > bb[BOXRIGHT] {
                        bb[BOXRIGHT] = v.x;
                    }
                    if v.y < bb[BOXBOTTOM] {
                        bb[BOXBOTTOM] = v.y;
                    } else if v.y > bb[BOXTOP] {
                        bb[BOXTOP] = v.y;
                    }
                }
            }
            s.soundorg =
                (bb[BOXRIGHT].wrapping_add(bb[BOXLEFT]) / 2, bb[BOXTOP].wrapping_add(bb[BOXBOTTOM]) / 2);
            let blk = |v: i32, org: i32, r: i32| v.wrapping_sub(org).wrapping_add(r) >> 23;
            s.blockbox[BOXTOP] = blk(bb[BOXTOP], self.bmaporgy, MAXRADIUS).min(self.bmapheight - 1);
            s.blockbox[BOXBOTTOM] = blk(bb[BOXBOTTOM], self.bmaporgy, -MAXRADIUS).max(0);
            s.blockbox[BOXRIGHT] = blk(bb[BOXRIGHT], self.bmaporgx, MAXRADIUS).min(self.bmapwidth - 1);
            s.blockbox[BOXLEFT] = blk(bb[BOXLEFT], self.bmaporgx, -MAXRADIUS).max(0);
        }
    }

    fn load_reject(&mut self, l: usize) {
        let need = (self.sectors.len() * self.sectors.len() + 7) / 8;
        self.reject = self.res.wad.lump(l).to_vec();
        if self.reject.len() < need {
            // Short REJECT: the original read into the following zone block header.
            let total = self.linebuffer.len() as u32;
            let pad = [((total * 4 + 3) & !3) + 24, 0, 50, 0x1d4a11];
            let bytes: Vec<u8> = pad.iter().flat_map(|v| v.to_le_bytes()).collect();
            let missing = need - self.reject.len();
            for i in 0..missing {
                self.reject.push(bytes.get(i).copied().unwrap_or(0));
            }
        }
    }

    fn load_things(&mut self, l: usize) {
        let things: Vec<MapThing> = self.res.wad.lump(l).chunks_exact(10).map(|c| MapThing {
            x: i16at(c, 0), y: i16at(c, 2), angle: i16at(c, 4), typ: i16at(c, 6), options: i16at(c, 8),
        }).collect();
        for mt in things {
            // DOOM II monsters end the thing list in DOOM (the original "break"s here)
            if !self.res.commercial && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) {
                break;
            }
            self.spawn_map_thing(mt);
        }
    }
}

/// R_PointOnSide
pub fn point_on_node_side(x: i32, y: i32, n: &Divline) -> usize {
    if n.dx == 0 {
        return if x <= n.x { (n.dy > 0) as usize } else { (n.dy < 0) as usize };
    }
    if n.dy == 0 {
        return if y <= n.y { (n.dx < 0) as usize } else { (n.dx > 0) as usize };
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        return ((n.dy ^ dx) < 0) as usize;
    }
    let left = fmul(n.dy >> 16, dx);
    let right = fmul(dy, n.dx >> 16);
    (right >= left) as usize
}
