//! Loading a map and starting a level (chapter 03 §2, §3).
use super::*;
use crate::wad::*;

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;

impl Game {
    pub fn map_lump_name(&self, episode: i32, map: i32) -> String {
        if self.mode == Mode::Commercial {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        }
    }

    /// P_SetupLevel
    pub fn setup_level(&mut self, episode: i32, map: i32) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..4 {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        // remove everything of the previous level
        self.mobjs.clear();
        self.thinkers.clear();
        self.ceilings.clear();
        self.doors.clear();
        self.floors.clear();
        self.plats.clear();
        self.lights.clear();
        self.snd.level_reset();

        let name = self.map_lump_name(episode, map);
        let lumpnum = match self.wad.check_num(&name) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.leveltime = 0;
        let wad = self.wad.clone();
        self.load_blockmap(wad.lump(lumpnum + 10));
        self.load_vertexes(wad.lump(lumpnum + 4));
        self.load_sectors(wad.lump(lumpnum + 8));
        self.load_sides(wad.lump(lumpnum + 3));
        self.load_lines(wad.lump(lumpnum + 2));
        self.load_subsectors(wad.lump(lumpnum + 6));
        self.load_nodes(wad.lump(lumpnum + 7));
        self.load_segs(wad.lump(lumpnum + 5));
        self.group_lines();
        self.load_reject(wad.lump(lumpnum + 9));
        self.bodyqueslot = 0;
        self.bodyque = [None; 32];
        self.deathmatchstarts.clear();
        self.load_things(wad.lump(lumpnum + 1));

        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
        let mut v = std::mem::take(&mut self.views);
        v.level_start(self);
        self.views = v;
    }

    fn load_blockmap(&mut self, l: &[u8]) {
        let n = l.len() / 2;
        self.blockmap = (0..n).map(|i| rd16(l, i * 2)).collect();
        if self.blockmap.len() < 4 {
            self.blockmap.resize(4, 0);
        }
        self.bmaporgx = (self.blockmap[0] as i32) << FRACBITS;
        self.bmaporgy = (self.blockmap[1] as i32) << FRACBITS;
        self.bmapwidth = self.blockmap[2] as i32;
        self.bmapheight = self.blockmap[3] as i32;
        let cells = (self.bmapwidth.max(0) * self.bmapheight.max(0)) as usize;
        self.blocklinks = vec![NIL; cells];
    }

    fn load_vertexes(&mut self, l: &[u8]) {
        let n = l.len() / 4;
        self.vertexes = (0..n)
            .map(|i| Vertex { x: (rd16(l, i * 4) as i32) << 16, y: (rd16(l, i * 4 + 2) as i32) << 16 })
            .collect();
    }

    fn load_sectors(&mut self, l: &[u8]) {
        let n = l.len() / 26;
        let res = self.res.clone();
        self.sectors = (0..n)
            .map(|i| {
                let o = i * 26;
                Sector {
                    floorheight: (rd16(l, o) as i32) << 16,
                    ceilingheight: (rd16(l, o + 2) as i32) << 16,
                    floorpic: res.flat_num8(&name_from_bytes(&l[o + 4..o + 12])),
                    ceilingpic: res.flat_num8(&name_from_bytes(&l[o + 12..o + 20])),
                    lightlevel: rd16(l, o + 20) as i32,
                    special: rd16(l, o + 22) as i32,
                    tag: rd16(l, o + 24) as i32,
                    thinglist: NIL,
                    ..Default::default()
                }
            })
            .collect();
        self.numsectors = n;
        // the made-up sector for two-sided segs without a back side
        self.sectors.push(Sector {
            floorheight: 1675863,
            ceilingheight: 7341812,
            thinglist: NIL,
            ..Default::default()
        });
    }

    fn load_sides(&mut self, l: &[u8]) {
        let n = l.len() / 30;
        let res = self.res.clone();
        self.sides = (0..n)
            .map(|i| {
                let o = i * 30;
                Side {
                    textureoffset: (rd16(l, o) as i32) << 16,
                    rowoffset: (rd16(l, o + 2) as i32) << 16,
                    toptexture: res.texture_num(&name_from_bytes(&l[o + 4..o + 12])),
                    bottomtexture: res.texture_num(&name_from_bytes(&l[o + 12..o + 20])),
                    midtexture: res.texture_num(&name_from_bytes(&l[o + 20..o + 28])),
                    sector: rd16(l, o + 28) as u16 as usize,
                }
            })
            .collect();
    }

    fn load_lines(&mut self, l: &[u8]) {
        let n = l.len() / 14;
        let mut lines = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 14;
            let v1 = rd16(l, o) as u16 as usize;
            let v2 = rd16(l, o + 2) as u16 as usize;
            let a = self.vertexes[v1];
            let b = self.vertexes[v2];
            let dx = b.x.wrapping_sub(a.x);
            let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let mut bbox = [0; 4];
            if a.x < b.x {
                bbox[BOXLEFT] = a.x;
                bbox[BOXRIGHT] = b.x;
            } else {
                bbox[BOXLEFT] = b.x;
                bbox[BOXRIGHT] = a.x;
            }
            if a.y < b.y {
                bbox[BOXBOTTOM] = a.y;
                bbox[BOXTOP] = b.y;
            } else {
                bbox[BOXBOTTOM] = b.y;
                bbox[BOXTOP] = a.y;
            }
            let s0 = rd16(l, o + 10) as i32;
            let s1 = rd16(l, o + 12) as i32;
            if s0 < 0 || s0 as usize >= self.sides.len() {
                fatal("P_LoadLineDefs: line without a front side");
            }
            let frontsector = self.sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(self.sides[s1 as usize].sector) } else { None };
            lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd16(l, o + 4) as i32,
                special: rd16(l, o + 6) as i32,
                tag: rd16(l, o + 8) as i32,
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        self.lines = lines;
    }

    fn load_subsectors(&mut self, l: &[u8]) {
        let n = l.len() / 4;
        self.subsectors = (0..n)
            .map(|i| Subsector {
                sector: 0,
                numlines: rd16(l, i * 4) as u16 as usize,
                firstline: rd16(l, i * 4 + 2) as u16 as usize,
            })
            .collect();
    }

    fn load_nodes(&mut self, l: &[u8]) {
        let n = l.len() / 28;
        self.nodes = (0..n)
            .map(|i| {
                let o = i * 28;
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 {
                    for k in 0..4 {
                        bbox[j][k] = (rd16(l, o + 8 + j * 8 + k * 2) as i32) << 16;
                    }
                }
                Node {
                    x: (rd16(l, o) as i32) << 16,
                    y: (rd16(l, o + 2) as i32) << 16,
                    dx: (rd16(l, o + 4) as i32) << 16,
                    dy: (rd16(l, o + 6) as i32) << 16,
                    bbox,
                    children: [rdu16(l, o + 24), rdu16(l, o + 26)],
                }
            })
            .collect();
    }

    fn load_segs(&mut self, l: &[u8]) {
        let n = l.len() / 12;
        let dummy = self.numsectors;
        let mut segs = Vec::with_capacity(n);
        for i in 0..n {
            let o = i * 12;
            let linedef = rd16(l, o + 6) as u16 as usize;
            let side = rd16(l, o + 8) as i32;
            let ldef = &self.lines[linedef];
            let sidenum = ldef.sidenum[(side & 1) as usize];
            if sidenum < 0 || sidenum as usize >= self.sides.len() {
                fatal("P_LoadSegs: seg on a side that doesn't exist");
            }
            let frontsector = self.sides[sidenum as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[((side ^ 1) & 1) as usize];
                if other < 0 || other as usize >= self.sides.len() {
                    Some(dummy)
                } else {
                    Some(self.sides[other as usize].sector)
                }
            } else {
                None
            };
            segs.push(Seg {
                v1: rd16(l, o) as u16 as usize,
                v2: rd16(l, o + 2) as u16 as usize,
                angle: ((rd16(l, o + 4) as i32) << 16) as u32,
                linedef,
                offset: (rd16(l, o + 10) as i32) << 16,
                sidedef: sidenum as usize,
                frontsector,
                backsector,
            });
        }
        self.segs = segs;
    }

    fn group_lines(&mut self) {
        for ss in self.subsectors.iter_mut() {
            let seg = &self.segs[ss.firstline];
            ss.sector = self.sides[seg.sidedef].sector;
        }
        let ns = self.numsectors;
        let mut counts = vec![0usize; ns];
        for l in &self.lines {
            counts[l.frontsector] += 1;
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    counts[b] += 1;
                }
            }
        }
        let total: usize = counts.iter().sum();
        let mut buf = Vec::with_capacity(total);
        for s in 0..ns {
            let start = buf.len();
            let mut bbox = [MININT, MAXINT, MAXINT, MININT]; // top bottom left right
            for (li, l) in self.lines.iter().enumerate() {
                if l.frontsector == s || l.backsector == Some(s) {
                    buf.push(li);
                    for v in [l.v1, l.v2] {
                        let p = self.vertexes[v];
                        if p.x < bbox[BOXLEFT] {
                            bbox[BOXLEFT] = p.x;
                        } else if p.x > bbox[BOXRIGHT] {
                            bbox[BOXRIGHT] = p.x;
                        }
                        if p.y < bbox[BOXBOTTOM] {
                            bbox[BOXBOTTOM] = p.y;
                        } else if p.y > bbox[BOXTOP] {
                            bbox[BOXTOP] = p.y;
                        }
                    }
                }
            }
            let sec = &mut self.sectors[s];
            sec.line_start = start;
            sec.linecount = buf.len() - start;
            if sec.linecount == 0 {
                sec.soundorg_x = 0;
                sec.soundorg_y = 0;
            } else {
                sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut block = bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block >= self.bmapheight {
                block = self.bmapheight - 1;
            }
            sec.blockbox[BOXTOP] = block;
            let mut block = bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block >= self.bmapwidth {
                block = self.bmapwidth - 1;
            }
            sec.blockbox[BOXRIGHT] = block;
            let mut block = bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXLEFT] = block;
        }
        self.linebuffer = buf;
    }

    fn load_reject(&mut self, l: &[u8]) {
        let ns = self.numsectors;
        let needed = (ns * ns + 7) / 8;
        let mut r = l.to_vec();
        if r.len() < needed {
            let mut pad = vec![0u8; 16];
            let v = (4 * self.linebuffer.len() + 24) as u32;
            pad[0..4].copy_from_slice(&v.to_le_bytes());
            pad[8] = 50;
            pad[12] = 0x11;
            pad[13] = 0x4A;
            pad[14] = 0x1D;
            let mut k = 0;
            while r.len() < needed {
                r.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        self.rejectmatrix = r;
    }

    fn load_things(&mut self, l: &[u8]) {
        let n = l.len() / 10;
        for i in 0..n {
            let o = i * 10;
            let mt = MapThing {
                x: rd16(l, o),
                y: rd16(l, o + 2),
                angle: rd16(l, o + 4),
                type_: rd16(l, o + 6),
                options: rd16(l, o + 8),
            };
            if self.mode != Mode::Commercial {
                match mt.type_ {
                    68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84 => break,
                    _ => {}
                }
            }
            self.spawn_map_thing(mt);
        }
    }

    // ---------------------------------------------------------------
    // tests used everywhere

    /// R_PointInSubsector (chapter 05 §1.3)
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors[self.point_in_subsector(x, y)].sector
    }
    pub fn line_v1(&self, l: usize) -> Vertex {
        self.vertexes[self.lines[l].v1]
    }
    pub fn line_v2(&self, l: usize) -> Vertex {
        self.vertexes[self.lines[l].v2]
    }
    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.linebuffer[sec.line_start..sec.line_start + sec.linecount]
    }
}

/// R_PointOnSide for nodes (§1.3 test)
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    // try to quickly decide by looking at sign bits
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// R_PointOnSegSide: same test for a seg line (start, lengths)
pub fn point_on_line_seg_side(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> usize {
    let n = Node { x: lx, y: ly, dx: ldx, dy: ldy, ..Default::default() };
    point_on_node_side(x, y, &n)
}
