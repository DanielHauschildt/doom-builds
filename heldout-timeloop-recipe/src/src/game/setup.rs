//! Loading a map (chapter 03 §2).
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

    /// Load the map lumps into self.lev (chapter 03 §2).
    pub fn load_map(&mut self, lumpnum: usize) {
        let wad = self.wad.clone();
        let mut lev = Level::default();
        // vertexes
        let d = wad.lump(lumpnum + 4);
        for i in 0..d.len() / 4 {
            lev.vertexes.push(((rd_i16(d, i * 4) as i32) << 16, (rd_i16(d, i * 4 + 2) as i32) << 16));
        }
        // sectors
        let d = wad.lump(lumpnum + 8);
        let ns = d.len() / 26;
        for i in 0..ns {
            let o = i * 26;
            lev.sectors.push(Sector {
                floorheight: (rd_i16(d, o) as i32) << 16,
                ceilingheight: (rd_i16(d, o + 2) as i32) << 16,
                floorpic: self.res.flat_num_for_name(&wad, &d[o + 4..o + 12]) as i16,
                ceilingpic: self.res.flat_num_for_name(&wad, &d[o + 12..o + 20]) as i16,
                lightlevel: rd_i16(d, o + 20),
                special: rd_i16(d, o + 22),
                tag: rd_i16(d, o + 24),
                ..Default::default()
            });
        }
        lev.numsectors = ns;
        // the made-up sector for two-sided lines without a back side
        lev.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // sides
        let d = wad.lump(lumpnum + 3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            lev.sides.push(Side {
                textureoffset: (rd_i16(d, o) as i32) << 16,
                rowoffset: (rd_i16(d, o + 2) as i32) << 16,
                toptexture: self.res.texture_num_for_name(&d[o + 4..o + 12]) as i16,
                bottomtexture: self.res.texture_num_for_name(&d[o + 12..o + 20]) as i16,
                midtexture: self.res.texture_num_for_name(&d[o + 20..o + 28]) as i16,
                sector: rd_i16(d, o + 28) as u16 as usize,
            });
        }
        // lines
        let d = wad.lump(lumpnum + 2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = rd_i16(d, o) as u16 as usize;
            let v2 = rd_i16(d, o + 2) as u16 as usize;
            let (v1x, v1y) = lev.vertexes[v1];
            let (v2x, v2y) = lev.vertexes[v2];
            let dx = v2x.wrapping_sub(v1x);
            let dy = v2y.wrapping_sub(v1y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let s0 = rd_i16(d, o + 10) as i32;
            let s1 = rd_i16(d, o + 12) as i32;
            if s0 < 0 || s0 as usize >= lev.sides.len() {
                crate::fatal("P_LoadLineDefs: line without a front side");
            }
            let frontsector = lev.sides[s0 as usize].sector;
            let backsector = if s1 >= 0 && (s1 as usize) < lev.sides.len() { Some(lev.sides[s1 as usize].sector) } else { None };
            let bbox = [v1y.max(v2y), v1y.min(v2y), v1x.min(v2x), v1x.max(v2x)];
            lev.lines.push(Line {
                v1x, v1y, v2x, v2y, v1, v2, dx, dy,
                flags: rd_i16(d, o + 4),
                special: rd_i16(d, o + 6),
                tag: rd_i16(d, o + 8),
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors
        let d = wad.lump(lumpnum + 6);
        for i in 0..d.len() / 4 {
            lev.subsectors.push(Subsector { sector: 0, numlines: rd_i16(d, i * 4) as u16 as usize, firstline: rd_i16(d, i * 4 + 2) as u16 as usize });
        }
        // nodes
        let d = wad.lump(lumpnum + 7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node {
                x: (rd_i16(d, o) as i32) << 16,
                y: (rd_i16(d, o + 2) as i32) << 16,
                dx: (rd_i16(d, o + 4) as i32) << 16,
                dy: (rd_i16(d, o + 6) as i32) << 16,
                ..Default::default()
            };
            for j in 0..2 {
                for k in 0..4 {
                    n.bbox[j][k] = (rd_i16(d, o + 8 + j * 8 + k * 2) as i32) << 16;
                }
                n.children[j] = rd_u16(d, o + 24 + j * 2);
            }
            lev.nodes.push(n);
        }
        // segs
        let d = wad.lump(lumpnum + 5);
        let made_up = lev.numsectors;
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let v1 = rd_i16(d, o) as u16 as usize;
            let v2 = rd_i16(d, o + 2) as u16 as usize;
            let linedef = rd_i16(d, o + 6) as u16 as usize;
            let side = rd_i16(d, o + 8) as i32;
            let ldef = lev.lines[linedef];
            let sn = ldef.sidenum[(side & 1) as usize];
            if sn < 0 {
                crate::fatal("P_LoadSegs: seg on a side that doesn't exist");
            }
            let frontsector = lev.sides[sn as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[((side ^ 1) & 1) as usize];
                if other >= 0 { Some(lev.sides[other as usize].sector) } else { Some(made_up) }
            } else {
                None
            };
            lev.segs.push(Seg {
                v1x: lev.vertexes[v1].0,
                v1y: lev.vertexes[v1].1,
                v2x: lev.vertexes[v2].0,
                v2y: lev.vertexes[v2].1,
                angle: ((rd_i16(d, o + 4) as u16 as u32) << 16),
                offset: (rd_i16(d, o + 10) as i32) << 16,
                sidedef: sn as usize,
                linedef,
                frontsector,
                backsector,
            });
        }
        // blockmap
        let d = wad.lump(lumpnum + 10);
        lev.blockmap = (0..d.len() / 2).map(|i| rd_i16(d, i * 2)).collect();
        lev.bmaporgx = (lev.blockmap[0] as i32) << 16;
        lev.bmaporgy = (lev.blockmap[1] as i32) << 16;
        lev.bmapwidth = lev.blockmap[2] as i32;
        lev.bmapheight = lev.blockmap[3] as i32;
        lev.blocklinks = vec![None; (lev.bmapwidth.max(0) * lev.bmapheight.max(0)) as usize];
        // group lines
        for ss in lev.subsectors.iter_mut() {
            ss.sector = lev.segs[ss.firstline].frontsector;
        }
        let mut counts = vec![0usize; ns];
        for l in &lev.lines {
            counts[l.frontsector] += 1;
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    counts[b] += 1;
                }
            }
        }
        let mut start = 0;
        for (i, s) in lev.sectors.iter_mut().take(ns).enumerate() {
            s.lines_start = start;
            s.linecount = 0;
            start += counts[i];
        }
        lev.sector_lines = vec![0; start];
        for (li, l) in lev.lines.iter().enumerate() {
            let f = l.frontsector;
            let s = &mut lev.sectors[f];
            lev.sector_lines[s.lines_start + s.linecount] = li;
            s.linecount += 1;
            if let Some(b) = l.backsector {
                if b != f {
                    let s = &mut lev.sectors[b];
                    lev.sector_lines[s.lines_start + s.linecount] = li;
                    s.linecount += 1;
                }
            }
        }
        for si in 0..ns {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            let s = &lev.sectors[si];
            for k in 0..s.linecount {
                let l = &lev.lines[lev.sector_lines[s.lines_start + k]];
                for (x, y) in [(l.v1x, l.v1y), (l.v2x, l.v2y)] {
                    if x < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = x;
                    } else if x > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = x;
                    }
                    if y < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = y;
                    } else if y > bbox[BOXTOP] {
                        bbox[BOXTOP] = y;
                    }
                }
            }
            let (cx, cy) = if s.linecount == 0 {
                (0, 0)
            } else {
                (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2)
            };
            let mut bb = [0i32; 4];
            let mut b = (bbox[BOXTOP].wrapping_sub(lev.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            bb[BOXTOP] = if b >= lev.bmapheight { lev.bmapheight - 1 } else { b };
            b = (bbox[BOXBOTTOM].wrapping_sub(lev.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            bb[BOXBOTTOM] = if b < 0 { 0 } else { b };
            b = (bbox[BOXRIGHT].wrapping_sub(lev.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            bb[BOXRIGHT] = if b >= lev.bmapwidth { lev.bmapwidth - 1 } else { b };
            b = (bbox[BOXLEFT].wrapping_sub(lev.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            bb[BOXLEFT] = if b < 0 { 0 } else { b };
            let s = &mut lev.sectors[si];
            s.soundorg_x = cx;
            s.soundorg_y = cy;
            s.blockbox = bb;
        }
        // reject
        let d = wad.lump(lumpnum + 9);
        lev.reject = d.to_vec();
        let need = (ns * ns + 7) / 8;
        if lev.reject.len() < need {
            let mut pad = Vec::new();
            let total = lev.sector_lines.len() as i32;
            pad.extend_from_slice(&(4 * total + 24).to_le_bytes());
            pad.extend_from_slice(&0i32.to_le_bytes());
            pad.extend_from_slice(&50i32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11i32.to_le_bytes());
            let missing = need - lev.reject.len();
            for i in 0..missing {
                lev.reject.push(if i < 16 { pad[i] } else { 0 });
            }
        }
        // things
        let d = wad.lump(lumpnum + 1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            lev.things.push(MapThing {
                x: rd_i16(d, o),
                y: rd_i16(d, o + 2),
                angle: rd_i16(d, o + 4),
                type_: rd_i16(d, o + 6),
                options: rd_i16(d, o + 8),
            });
        }
        self.lev = lev;
    }
}
