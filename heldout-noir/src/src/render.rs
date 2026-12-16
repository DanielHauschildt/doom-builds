//! The 3D renderer (spec 09 §3-13, light change of 17 §17.2).
use crate::fatal;
use crate::fixed::*;
use crate::game::*;
use crate::pmap::point_on_side;
use crate::tables::*;
use crate::video::*;
use crate::wad::*;
use std::rc::Rc;

const MAXDRAWSEGS: usize = 256;
const MAXVISPLANES: usize = 128;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7FFF;
const FF_FULLBRIGHT: i32 = 0x8000;
const FF_FRAMEMASK: i32 = 0x7FFF;
/// Chapter 17 §17.2.
const NOIR_SHADE: i32 = 2;
#[rustfmt::skip]
const FUZZ: [i32; 50] = [
    1,-1,1,-1,1,1,-1, 1,1,-1,1,1,1,-1, 1,1,1,-1,-1,-1,-1, 1,-1,-1,1,1,1,1,-1, 1,-1,1,1,-1,-1,1,
    1,-1,-1,-1,-1,1,1, 1,1,-1,1,1,-1,1,
];

#[derive(Clone, Copy)]
struct SpriteFrame {
    rotate: i32,
    lump: [i32; 8],
    flip: [bool; 8],
}

/// A column source: byte position inside a lump or a composite block.
#[derive(Clone, Copy)]
enum Src {
    Lump(usize, i32),
    Comp(usize, i32),
}

#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    ViewHeight,
    NegOne,
    Pool(i32),
}

#[derive(Clone, Copy)]
struct DrawSeg {
    seg: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    scalestep: i32,
    silhouette: i32,
    bsilheight: i32,
    tsilheight: i32,
    top: Clip,
    bottom: Clip,
    masked: Option<i32>,
}

struct Visplane {
    height: i32,
    picnum: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    /// index x+1; the pads at -1 and 320 are real storage
    top: [u8; 322],
    bottom: [u8; 322],
}

#[derive(Clone, Copy)]
struct VisSprite {
    x1: i32,
    x2: i32,
    gx: i32,
    gy: i32,
    gz: i32,
    gzt: i32,
    startfrac: i32,
    scale: i32,
    xiscale: i32,
    texturemid: i32,
    patch: usize,
    /// colormap offset, None = fuzz
    colormap: Option<usize>,
    flags: i32,
}

#[derive(Clone, Copy)]
enum ColFunc {
    Normal,
    Fuzz,
    Translated(usize),
}

pub struct Render {
    // static data
    ft: Vec<i32>, // finetangent followed by finesine
    colormaps: Vec<u8>,
    translation: [[u8; 256]; 3],
    widthmask: Vec<i32>,
    collump: Vec<Vec<i32>>,
    colofs: Vec<Vec<i32>>,
    compsize: Vec<usize>,
    composite: Vec<Option<Rc<Vec<u8>>>>,
    firstsprite: usize,
    spritewidth: Vec<i32>,
    spriteoffset: Vec<i32>,
    spritetopoffset: Vec<i32>,
    sprites: Vec<Vec<SpriteFrame>>,
    // view size
    pub setblocks: i32,
    pub setdetail: i32,
    pub setsizeneeded: bool,
    detailshift: i32,
    pub scaledviewwidth: i32,
    viewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: i32,
    centeryfrac: i32,
    projection: i32,
    clipangle: u32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<u32>,
    pspritescale: i32,
    pspriteiscale: i32,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    zlight: Vec<[usize; 128]>,
    scalelight: Vec<[usize; 48]>,
    // frame
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewsin: i32,
    viewcos: i32,
    extralight: i32,
    fixedcolormap: Option<usize>,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    openings: Vec<i16>,
    lastopening: usize,
    floorclip: [i16; 320],
    ceilingclip: [i16; 320],
    spanstart: [i32; 200],
    cachedheight: [i32; 200],
    cacheddistance: [i32; 200],
    cachedxstep: [i32; 200],
    cachedystep: [i32; 200],
    basexscale: i32,
    baseyscale: i32,
    vissprites: Vec<VisSprite>,
    sectorseen: Vec<u32>,
    framecount: u32,
    fuzzpos: usize,
    frontsector: usize,
    floorplane: usize,
    ceilingplane: usize,
    curseg: usize,
    rw_angle1: u32,
    rw_distance: i32,
    rw_normalangle: u32,
    /// lines seen this frame (ML_MAPPED)
    pub mapped: Vec<usize>,
    // masked drawing
    clipbot: [i16; 320],
    cliptop: [i16; 320],
    spryscale: i32,
    sprtopscreen: i32,
    dc: Dc,
}

/// Column drawer registers.
#[derive(Clone, Copy, Default)]
struct Dc {
    x: i32,
    yl: i32,
    yh: i32,
    iscale: i32,
    texturemid: i32,
    cmap: usize,
}

#[inline(always)]
fn byte(b: &[u8], p: i32) -> u8 {
    if p < 0 { 0 } else { b.get(p as usize).copied().unwrap_or(0) }
}

impl Render {
    pub fn new(g: &Game, blocks: i32, detail: i32) -> Render {
        let res = &g.res;
        let w = &res.wad;
        let mut ft = FINETANGENT.to_vec();
        ft.extend_from_slice(&FINESINE[..]);
        let mut translation = [[0u8; 256]; 3];
        for (t, base) in [0x60u8, 0x40, 0x20].iter().enumerate() {
            for i in 0..256 {
                translation[t][i] = if (0x70..0x80).contains(&i) { base + (i as u8 & 15) } else { i as u8 };
            }
        }
        // sprites
        let firstsprite = w.get("S_START") + 1;
        let lastsprite = w.get("S_END") - 1;
        let (mut sw, mut so, mut st) = (vec![], vec![], vec![]);
        for l in firstsprite..=lastsprite {
            let d = w.data(l);
            if d.len() < 8 {
                sw.push(0);
                so.push(0);
                st.push(0);
                continue;
            }
            sw.push(i16le(d, 0) << 16);
            so.push(i16le(d, 4) << 16);
            st.push(i16le(d, 6) << 16);
        }
        let mut sprites = vec![];
        for name in SPRNAMES.iter() {
            let mut fr = [SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe = -1i32;
            let mut install = |lump: usize, f: u8, r: u8, flip: bool| {
                let f = f as i32 - 'A' as i32;
                let r = r as i32 - '0' as i32;
                if !(0..29).contains(&f) || !(0..=8).contains(&r) {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
                }
                maxframe = maxframe.max(f);
                let s = &mut fr[f as usize];
                let rel = (lump - firstsprite) as i32;
                if r == 0 {
                    if s.rotate == 0 {
                        fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, f));
                    }
                    if s.rotate == 1 {
                        fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, f));
                    }
                    *s = SpriteFrame { rotate: 0, lump: [rel; 8], flip: [flip; 8] };
                    return;
                }
                if s.rotate == 0 {
                    fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, f));
                }
                s.rotate = 1;
                let r = r as usize - 1;
                if s.lump[r] != -1 {
                    fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, f, r + 1));
                }
                s.lump[r] = rel;
                s.flip[r] = flip;
            };
            for l in firstsprite..=lastsprite {
                let n = &w.lumps[l].name;
                if n[..4] == name.as_bytes()[..4] {
                    install(l, n[4], n[5], false);
                    if n[6] != 0 {
                        install(l, n[6], n[7], true);
                    }
                }
            }
            for f in fr.iter().take((maxframe + 1) as usize) {
                if f.rotate == -1 {
                    fatal(&format!("R_InitSprites: No patches found for {}", name));
                }
                if f.rotate == 1 && f.lump.contains(&-1) {
                    fatal(&format!("R_InitSprites: Sprite {} is missing rotations", name));
                }
            }
            sprites.push(fr[..(maxframe + 1) as usize].to_vec());
        }
        let nt = res.textures.len();
        let mut r = Render {
            ft, colormaps: w.lump("COLORMAP").to_vec(), translation, widthmask: vec![], collump: vec![], colofs: vec![],
            compsize: vec![], composite: vec![None; nt], firstsprite, spritewidth: sw, spriteoffset: so, spritetopoffset: st,
            sprites, setblocks: blocks, setdetail: detail, setsizeneeded: true, detailshift: 0, scaledviewwidth: 0,
            viewwidth: 0, viewheight: 0, viewwindowx: 0, viewwindowy: 0, centerx: 0, centery: 0, centerxfrac: 0,
            centeryfrac: 0, projection: 0, clipangle: 0, viewangletox: vec![], xtoviewangle: vec![], pspritescale: 0,
            pspriteiscale: 0, yslope: vec![], distscale: vec![], zlight: vec![], scalelight: vec![], viewx: 0, viewy: 0,
            viewz: 0, viewangle: 0, viewsin: 0, viewcos: 0, extralight: 0, fixedcolormap: None, solidsegs: vec![(0, 0); 1024],
            newend: 0, drawsegs: Vec::with_capacity(MAXDRAWSEGS), visplanes: vec![], lastvisplane: 0,
            openings: vec![0; MAXOPENINGS * 8], lastopening: 0, floorclip: [0; 320], ceilingclip: [0; 320],
            spanstart: [0; 200], cachedheight: [0; 200], cacheddistance: [0; 200], cachedxstep: [0; 200],
            cachedystep: [0; 200], basexscale: 0, baseyscale: 0, vissprites: vec![], sectorseen: vec![], framecount: 0,
            fuzzpos: 0, frontsector: 0, floorplane: NIL, ceilingplane: NIL, curseg: 0, rw_angle1: 0, rw_distance: 0,
            rw_normalangle: 0, mapped: vec![], clipbot: [0; 320], cliptop: [0; 320], spryscale: 0, sprtopscreen: 0,
            dc: Dc::default(),
        };
        for t in &res.textures {
            let mut j = 1;
            while j * 2 <= t.width {
                j <<= 1;
            }
            r.widthmask.push(j - 1);
            let wd = t.width.max(0) as usize;
            let mut count = vec![0; wd];
            let mut cl = vec![0i32; wd];
            let mut co = vec![0i32; wd];
            for p in &t.patches {
                let d = w.data(p.lump);
                let pw = i16le(d, 0);
                for x in p.originx.max(0)..(p.originx + pw).min(t.width) {
                    let k = x as usize;
                    count[k] += 1;
                    cl[k] = p.lump as i32;
                    co[k] = i32le(d, 8 + (x - p.originx) as usize * 4) + 3;
                }
            }
            let mut size = 0;
            for x in 0..wd {
                if count[x] == 0 {
                    for k in x..wd {
                        cl[k] = 0;
                        co[k] = 0;
                    }
                    break;
                }
                if count[x] > 1 {
                    cl[x] = -1;
                    co[x] = size;
                    if size > 0x10000 - t.height {
                        fatal("R_GenerateLookup: texture is >64k");
                    }
                    size += t.height;
                }
            }
            r.collump.push(cl);
            r.colofs.push(co);
            r.compsize.push(size as usize);
        }
        for i in 0..16i32 {
            let start = (15 - i) * 4;
            r.zlight.push(std::array::from_fn(|j| {
                let scale = fdiv(160 * FRACUNIT, (j as i32 + 1) << 20) >> 12;
                (start - scale / 2).clamp(0, 31) as usize * 256
            }));
        }
        r
    }

    fn gen_composite(&self, g: &Game, t: usize) -> Vec<u8> {
        let tex = &g.res.textures[t];
        let size = self.compsize[t];
        let al = (size + 7) & !7;
        let mut b = vec![0u8; al + 40 + 256];
        for p in &tex.patches {
            let d = g.res.wad.data(p.lump);
            for x in p.originx.max(0)..(p.originx + i16le(d, 0)).min(tex.width) {
                if self.collump[t][x as usize] >= 0 {
                    continue;
                }
                let base = self.colofs[t][x as usize];
                let mut o = i32le(d, 8 + (x - p.originx) as usize * 4);
                while byte(d, o) != 0xFF && (o as usize) < d.len() {
                    let len = byte(d, o + 1) as i32;
                    let mut pos = p.originy + byte(d, o) as i32;
                    let mut cnt = len;
                    if pos < 0 {
                        cnt += pos;
                        pos = 0;
                    }
                    if pos + cnt > tex.height {
                        cnt = tex.height - pos;
                    }
                    for k in 0..cnt {
                        b[(base + pos + k) as usize] = byte(d, o + 3 + k);
                    }
                    o += len + 4;
                }
            }
        }
        // model of the zone header that follows the block (09 §3.1)
        b[al..al + 4].copy_from_slice(&(al as i32 + 40).to_le_bytes());
        b[al + 16..al + 20].copy_from_slice(&1i32.to_le_bytes());
        b[al + 20..al + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
        b
    }

    fn get_column(&mut self, g: &Game, tex: i32, col: i32) -> Src {
        let t = tex as usize;
        let c = (col & self.widthmask[t]) as usize;
        let (l, o) = (self.collump[t][c], self.colofs[t][c]);
        if l > 0 {
            return Src::Lump(l as usize, o);
        }
        if self.composite[t].is_none() {
            self.composite[t] = Some(Rc::new(self.gen_composite(g, t)));
        }
        Src::Comp(t, o)
    }

    // ------------------------------------------------------------ view size

    /// R_ExecuteSetViewSize
    pub fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks >= 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        let vw = self.viewwidth;
        let vh = self.viewheight;
        self.centery = vh / 2;
        self.centerx = vw / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - vh) >> 1 };
        // R_InitTextureMapping
        let focal = fdiv(self.centerxfrac, self.ft[3072]);
        self.viewangletox = (0..4096)
            .map(|i| {
                let ta = self.ft[i];
                if ta > 2 * FRACUNIT {
                    -1
                } else if ta < -2 * FRACUNIT {
                    vw + 1
                } else {
                    ((self.centerxfrac - fmul(ta, focal) + FRACUNIT - 1) >> 16).clamp(-1, vw + 1)
                }
            })
            .collect();
        self.xtoviewangle = (0..=vw)
            .map(|x| {
                let i = self.viewangletox.iter().position(|&t| t <= x).unwrap_or(4095);
                ((i as u32) << 19) - ANG90
            })
            .collect();
        for t in self.viewangletox.iter_mut() {
            if *t == -1 {
                *t = 0;
            } else if *t == vw + 1 {
                *t = vw;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        self.yslope = (0..vh)
            .map(|i| {
                let dy = iabs(((i - vh / 2) << 16) + FRACUNIT / 2);
                fdiv((vw << self.detailshift) / 2 * FRACUNIT, dy)
            })
            .collect();
        self.distscale =
            (0..vw as usize).map(|i| fdiv(FRACUNIT, iabs(finecosine(self.xtoviewangle[i] >> 19)))).collect();
        let sh = vw << self.detailshift;
        self.scalelight = (0..16)
            .map(|i| std::array::from_fn(|j| ((15 - i) * 4 - j as i32 * 320 / sh / 2).clamp(0, 31) as usize * 256))
            .collect();
    }

    // ------------------------------------------------------------ helpers

    fn point_to_angle(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = iabs(x - self.viewx);
        let mut dy = iabs(y - self.viewy);
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 {
            return 0;
        }
        let a = (TANTOANGLE[(fdiv(dy, dx) >> 5) as usize] + ANG90) >> 19;
        fdiv(dx, finesine(a))
    }

    fn scale_from_global_angle(&self, va: u32) -> i32 {
        let a = ANG90 + (va - self.viewangle);
        let b = ANG90 + (va - self.rw_normalangle);
        let num = fmul(self.projection, finesine(b >> 19)) << self.detailshift;
        let den = fmul(self.rw_distance, finesine(a >> 19));
        if den > num >> 16 { fdiv(num, den).clamp(256, 64 * FRACUNIT) } else { 64 * FRACUNIT }
    }

    /// Light table row for a sector light level, before the wall orientation change.
    fn lightnum(&self, level: i32) -> i32 {
        (level >> 4) + self.extralight - NOIR_SHADE
    }

    fn wall_lights(&self, g: &Game, seg: &Seg) -> usize {
        let mut n = self.lightnum(g.sectors[seg.front].lightlevel);
        if seg.y1 == seg.y2 {
            n -= 1;
        } else if seg.x1 == seg.x2 {
            n += 1;
        }
        n.clamp(0, 15) as usize
    }

    // ------------------------------------------------------------ frame

    /// R_RenderPlayerView
    pub fn render_player_view(&mut self, g: &Game, pi: usize, fb: &mut [u8]) {
        let p = &g.players[pi];
        let mo = &g.mo[p.mo];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewz = p.viewz;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewsin = finesine(self.viewangle >> 19);
        self.viewcos = finecosine(self.viewangle >> 19);
        self.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize * 256) } else { None };
        self.framecount += 1;
        if self.sectorseen.len() != g.sectors.len() {
            self.sectorseen = vec![0; g.sectors.len()];
        }
        self.solidsegs[0] = (-0x7fff_ffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fff_ffff);
        self.newend = 2;
        self.drawsegs.clear();
        self.vissprites.clear();
        self.mapped.clear();
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.lastvisplane = 0;
        self.lastopening = 0;
        self.cachedheight = [0; 200];
        let a = (self.viewangle - ANG90) >> 19;
        self.basexscale = fdiv(finecosine(a), self.centerxfrac);
        self.baseyscale = -fdiv(finesine(a), self.centerxfrac);

        if g.nodes.is_empty() {
            self.subsector(g, 0, fb);
        } else {
            self.render_bsp_node(g, g.nodes.len() - 1, fb);
        }
        self.draw_planes(g, fb);
        self.draw_masked(g, pi, fb);
    }

    fn render_bsp_node(&mut self, g: &Game, n: usize, fb: &mut [u8]) {
        if n & NF_SUBSECTOR != 0 {
            self.subsector(g, n & !NF_SUBSECTOR, fb);
            return;
        }
        let node = &g.nodes[n];
        let side = point_on_side(self.viewx, self.viewy, node);
        self.render_bsp_node(g, node.children[side], fb);
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(g, node.children[side ^ 1], fb);
        }
    }

    /// Clips the angle pair to the view; None if outside. `x1 == x2` is left to the caller.
    fn clip_angles(&self, mut a1: u32, mut a2: u32, span: u32) -> Option<(i32, i32)> {
        let c = self.clipangle;
        let mut t = a1 + c;
        if t > 2 * c {
            t -= 2 * c;
            if t >= span {
                return None;
            }
            a1 = c;
        }
        let mut t = c - a2;
        if t > 2 * c {
            t -= 2 * c;
            if t >= span {
                return None;
            }
            a2 = 0u32 - c;
        }
        let x = |a: u32| self.viewangletox[((a + ANG90) >> 19) as usize];
        Some((x(a1), x(a2)))
    }

    fn check_bbox(&self, b: &BBox) -> bool {
        const CC: [[usize; 4]; 12] = [
            [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0], [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0, 0, 0, 0],
            [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0, 0, 0, 0],
        ];
        let bx = if self.viewx <= b[BOXLEFT] {
            0
        } else if self.viewx < b[BOXRIGHT] {
            1
        } else {
            2
        };
        let by = if self.viewy >= b[BOXTOP] {
            0
        } else if self.viewy > b[BOXBOTTOM] {
            1
        } else {
            2
        };
        let pos = (by << 2) + bx;
        if pos == 5 {
            return true;
        }
        let c = &CC[pos];
        let a1 = self.point_to_angle(b[c[0]], b[c[1]]) - self.viewangle;
        let a2 = self.point_to_angle(b[c[2]], b[c[3]]) - self.viewangle;
        let span = a1 - a2;
        if span >= ANG180 {
            return true;
        }
        let Some((sx1, mut sx2)) = self.clip_angles(a1, a2, span) else { return false };
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].1 < sx2 {
            s += 1;
        }
        !(sx1 >= self.solidsegs[s].0 && sx2 <= self.solidsegs[s].1)
    }

    fn subsector(&mut self, g: &Game, n: usize, fb: &mut [u8]) {
        let sub = g.subsectors[n];
        self.frontsector = sub.sector;
        let s = &g.sectors[sub.sector];
        self.floorplane = if s.floorheight < self.viewz {
            self.find_plane(g, s.floorheight, s.floorpic, s.lightlevel)
        } else {
            NIL
        };
        self.ceilingplane = if s.ceilingheight > self.viewz || s.ceilingpic == g.skyflatnum {
            self.find_plane(g, s.ceilingheight, s.ceilingpic, s.lightlevel)
        } else {
            NIL
        };
        self.add_sprites(g, sub.sector);
        for i in sub.firstseg..sub.firstseg + sub.numsegs {
            self.add_line(g, i, fb);
        }
    }

    fn add_line(&mut self, g: &Game, si: usize, fb: &mut [u8]) {
        let seg = &g.segs[si];
        self.curseg = si;
        let a1 = self.point_to_angle(seg.x1, seg.y1);
        let a2 = self.point_to_angle(seg.x2, seg.y2);
        let span = a1 - a2;
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = a1;
        let Some((x1, x2)) = self.clip_angles(a1 - self.viewangle, a2 - self.viewangle, span) else { return };
        if x1 == x2 {
            return;
        }
        let solid = if seg.back == NIL {
            true
        } else {
            let f = &g.sectors[self.frontsector];
            let b = &g.sectors[seg.back];
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                true
            } else if b.ceilingheight != f.ceilingheight || b.floorheight != f.floorheight {
                false
            } else if b.ceilingpic == f.ceilingpic
                && b.floorpic == f.floorpic
                && b.lightlevel == f.lightlevel
                && g.sides[seg.side].mid == 0
            {
                return;
            } else {
                false
            }
        };
        if solid {
            self.clip_solid(g, x1, x2 - 1, fb);
        } else {
            self.clip_pass(g, x1, x2 - 1, fb);
        }
    }

    fn clip_solid(&mut self, g: &Game, first: i32, last: i32, fb: &mut [u8]) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last, fb);
                let mut next = self.newend;
                self.newend += 1;
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            self.store_wall_range(g, first, self.solidsegs[start].0 - 1, fb);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunched = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            self.store_wall_range(g, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1, fb);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunched = true;
                break;
            }
        }
        if !crunched {
            self.store_wall_range(g, self.solidsegs[next].1 + 1, last, fb);
            self.solidsegs[start].1 = last;
        }
        if next == start {
            return;
        }
        loop {
            let old = next;
            next += 1;
            if old == self.newend {
                break;
            }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &Game, first: i32, last: i32, fb: &mut [u8]) {
        let mut s = 0;
        while self.solidsegs[s].1 < first - 1 {
            s += 1;
        }
        if first < self.solidsegs[s].0 {
            if last < self.solidsegs[s].0 - 1 {
                self.store_wall_range(g, first, last, fb);
                return;
            }
            self.store_wall_range(g, first, self.solidsegs[s].0 - 1, fb);
        }
        if last <= self.solidsegs[s].1 {
            return;
        }
        while last >= self.solidsegs[s + 1].0 - 1 {
            self.store_wall_range(g, self.solidsegs[s].1 + 1, self.solidsegs[s + 1].0 - 1, fb);
            s += 1;
            if last <= self.solidsegs[s].1 {
                return;
            }
        }
        self.store_wall_range(g, self.solidsegs[s].1 + 1, last, fb);
    }

    // ------------------------------------------------------------ walls

    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32, fb: &mut [u8]) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = g.segs[self.curseg];
        let side = g.sides[seg.side];
        let line = &g.lines[seg.line];
        let lflags = line.flags;
        self.mapped.push(seg.line);
        let front = &g.sectors[self.frontsector];
        let viewz = self.viewz;

        self.rw_normalangle = seg.angle + ANG90;
        let oa = (iabs((self.rw_normalangle - self.rw_angle1) as i32) as u32).min(ANG90);
        let hyp = self.point_to_dist(seg.x1, seg.y1);
        self.rw_distance = fmul(hyp, finesine((ANG90 - oa) >> 19));

        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(self.viewangle + self.xtoviewangle[start as usize]);
        let mut ds = DrawSeg {
            seg: self.curseg, x1: start, x2: stop, scale1: rw_scale, scale2: rw_scale, scalestep: 0, silhouette: 0,
            bsilheight: 0, tsilheight: 0, top: Clip::None, bottom: Clip::None, masked: None,
        };
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle + self.xtoviewangle[stop as usize]);
            rw_scalestep = (ds.scale2 - rw_scale) / (stop - start);
            ds.scalestep = rw_scalestep;
        }
        let mut worldtop = front.ceilingheight - viewz;
        let mut worldbottom = front.floorheight - viewz;
        let (mut midtex, mut toptex, mut bottex) = (0, 0, 0);
        let mut masked = false;
        let (mut midmid, mut topmid, mut botmid) = (0, 0, 0);
        let (mut worldhigh, mut worldlow) = (0, 0);
        let mut markfloor;
        let mut markceiling;
        let tt = |t: i32| g.texturetranslation[t as usize];
        if seg.back == NIL {
            midtex = tt(side.mid);
            markfloor = true;
            markceiling = true;
            midmid = if lflags & ML_DONTPEGBOTTOM != 0 {
                front.floorheight + g.res.textureheight(side.mid) - viewz
            } else {
                worldtop
            };
            midmid += side.rowoffset;
            ds.silhouette = SIL_BOTTOM | SIL_TOP;
            ds.top = Clip::ViewHeight;
            ds.bottom = Clip::NegOne;
            ds.bsilheight = i32::MAX;
            ds.tsilheight = i32::MIN;
        } else {
            let back = &g.sectors[seg.back];
            if front.floorheight > back.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = front.floorheight;
            } else if back.floorheight > viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = i32::MAX;
            }
            if front.ceilingheight < back.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = front.ceilingheight;
            } else if back.ceilingheight < viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = i32::MIN;
            }
            if back.ceilingheight <= front.floorheight {
                ds.bottom = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.silhouette |= SIL_BOTTOM;
            }
            if back.floorheight >= front.ceilingheight {
                ds.top = Clip::ViewHeight;
                ds.tsilheight = i32::MIN;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = back.ceilingheight - viewz;
            worldlow = back.floorheight - viewz;
            if front.ceilingpic == g.skyflatnum && back.ceilingpic == g.skyflatnum {
                worldtop = worldhigh;
            }
            markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
            markceiling =
                worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
            if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                markceiling = true;
                markfloor = true;
            }
            if worldhigh < worldtop {
                toptex = tt(side.top);
                topmid = if lflags & ML_DONTPEGTOP != 0 {
                    worldtop
                } else {
                    back.ceilingheight + g.res.textureheight(side.top) - viewz
                };
            }
            if worldlow > worldbottom {
                bottex = tt(side.bottom);
                botmid = if lflags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
            }
            topmid += side.rowoffset;
            botmid += side.rowoffset;
            if side.mid != 0 {
                masked = true;
                ds.masked = Some(self.lastopening as i32 - start);
                self.lastopening += (rw_stopx - start) as usize;
            }
        }

        let segtextured = midtex != 0 || toptex != 0 || bottex != 0 || masked;
        let mut rw_offset = 0;
        let mut centerangle = 0u32;
        let mut lights = 0;
        if segtextured {
            let d = self.rw_normalangle - self.rw_angle1;
            let mut o = d;
            if o > ANG180 {
                o = 0u32 - o;
            }
            o = o.min(ANG90);
            rw_offset = fmul(hyp, finesine(o >> 19));
            if d < ANG180 {
                rw_offset = -rw_offset;
            }
            rw_offset += side.textureoffset + seg.offset;
            centerangle = ANG90 + self.viewangle - self.rw_normalangle;
            lights = self.wall_lights(g, &seg);
        }
        if front.floorheight >= viewz {
            markfloor = false;
        }
        if front.ceilingheight <= viewz && front.ceilingpic != g.skyflatnum {
            markceiling = false;
        }

        worldtop >>= 4;
        worldbottom >>= 4;
        let cyf = self.centeryfrac >> 4;
        let topstep = -fmul(rw_scalestep, worldtop);
        let mut topfrac = cyf - fmul(worldtop, rw_scale);
        let bottomstep = -fmul(rw_scalestep, worldbottom);
        let mut bottomfrac = cyf - fmul(worldbottom, rw_scale);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if seg.back != NIL {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = cyf - fmul(worldhigh, rw_scale);
                pixhighstep = -fmul(rw_scalestep, worldhigh);
            }
            if worldlow > worldbottom {
                pixlow = cyf - fmul(worldlow, rw_scale);
                pixlowstep = -fmul(rw_scalestep, worldlow);
            }
        }
        if markceiling {
            self.ceilingplane = self.check_plane(self.ceilingplane, start, stop);
        }
        if markfloor {
            self.floorplane = self.check_plane(self.floorplane, start, stop);
        }

        // R_RenderSegLoop
        for x in start..rw_stopx {
            let xu = x as usize;
            let cc = self.ceilingclip[xu] as i32;
            let fc = self.floorclip[xu] as i32;
            let yl = ((topfrac + 4095) >> 12).max(cc + 1);
            if markceiling {
                let top = cc + 1;
                let bottom = (yl - 1).min(fc - 1);
                if top <= bottom {
                    let p = &mut self.visplanes[self.ceilingplane];
                    p.top[xu + 1] = top as u8;
                    p.bottom[xu + 1] = bottom as u8;
                }
            }
            let yh = (bottomfrac >> 12).min(fc - 1);
            if markfloor {
                let top = (yh + 1).max(cc + 1);
                let bottom = fc - 1;
                if top <= bottom {
                    let p = &mut self.visplanes[self.floorplane];
                    p.top[xu + 1] = top as u8;
                    p.bottom[xu + 1] = bottom as u8;
                }
            }
            let mut texcol = 0;
            if segtextured {
                let a = (centerangle + self.xtoviewangle[xu]) >> 19;
                texcol = (rw_offset - fmul(self.ft[a as usize], self.rw_distance)) >> 16;
                let idx = ((rw_scale as u32) >> 12).min(47) as usize;
                self.dc.cmap = self.fixedcolormap.unwrap_or(self.scalelight[lights][idx]);
                self.dc.x = x;
                self.dc.iscale = (0xFFFF_FFFFu32 / rw_scale as u32) as i32;
            }
            if midtex != 0 {
                self.wall_column(g, midtex, texcol, yl, yh, midmid, fb);
                self.ceilingclip[xu] = self.viewheight as i16;
                self.floorclip[xu] = -1;
            } else {
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(fc - 1);
                    pixhigh += pixhighstep;
                    if mid >= yl {
                        self.wall_column(g, toptex, texcol, yl, mid, topmid, fb);
                        self.ceilingclip[xu] = mid as i16;
                    } else {
                        self.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xu] = (yl - 1) as i16;
                }
                if bottex != 0 {
                    let mid = ((pixlow + 4095) >> 12).max(self.ceilingclip[xu] as i32 + 1);
                    pixlow += pixlowstep;
                    if mid <= yh {
                        self.wall_column(g, bottex, texcol, mid, yh, botmid, fb);
                        self.floorclip[xu] = mid as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16;
                }
                if let Some(b) = ds.masked {
                    self.openings[(b + x) as usize] = texcol as i16;
                }
            }
            rw_scale += rw_scalestep;
            topfrac += topstep;
            bottomfrac += bottomstep;
        }

        let n = (rw_stopx - start) as usize;
        let (a, b) = (start as usize, rw_stopx as usize);
        if (ds.silhouette & SIL_TOP != 0 || masked) && ds.top == Clip::None {
            self.openings[self.lastopening..self.lastopening + n].copy_from_slice(&self.ceilingclip[a..b]);
            ds.top = Clip::Pool(self.lastopening as i32 - start);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || masked) && ds.bottom == Clip::None {
            self.openings[self.lastopening..self.lastopening + n].copy_from_slice(&self.floorclip[a..b]);
            ds.bottom = Clip::Pool(self.lastopening as i32 - start);
            self.lastopening += n;
        }
        if masked && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if masked && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    fn wall_column(&mut self, g: &Game, tex: i32, col: i32, yl: i32, yh: i32, mid: i32, fb: &mut [u8]) {
        if yh < yl {
            return;
        }
        let src = self.get_column(g, tex, col);
        self.dc.yl = yl;
        self.dc.yh = yh;
        self.dc.texturemid = mid;
        self.draw_src(g, src, 0, ColFunc::Normal, fb);
    }

    // ------------------------------------------------------------ drawers

    fn draw_src(&mut self, g: &Game, s: Src, add: i32, f: ColFunc, fb: &mut [u8]) {
        match s {
            Src::Lump(l, o) => self.draw_column(g.res.wad.data(l), o + add, f, fb),
            Src::Comp(t, o) => {
                let c = self.composite[t].clone().unwrap();
                self.draw_column(&c, o + add, f, fb)
            }
        }
    }

    /// R_DrawColumn, R_DrawFuzzColumn, R_DrawTranslatedColumn and their low-detail variants.
    fn draw_column(&mut self, src: &[u8], pos: i32, f: ColFunc, fb: &mut [u8]) {
        let dc = self.dc;
        let low = self.detailshift != 0;
        let (mut yl, mut yh) = (dc.yl, dc.yh);
        if let ColFunc::Fuzz = f {
            if yl == 0 {
                yl = 1;
            }
            if yh == self.viewheight - 1 {
                yh = self.viewheight - 2;
            }
        }
        if yh < yl {
            return;
        }
        let x = (self.viewwindowx + (dc.x << low as i32)) as usize;
        let mut d = (yl + self.viewwindowy) as usize * SW + x;
        let n = yh - yl + 1;
        let cm = &self.colormaps[dc.cmap..dc.cmap + 256];
        let mut frac = dc.texturemid + (yl - self.centery) * dc.iscale;
        match f {
            ColFunc::Normal => {
                for _ in 0..n {
                    let c = cm[byte(src, pos + ((frac >> 16) & 127)) as usize];
                    fb[d] = c;
                    if low {
                        fb[d + 1] = c;
                    }
                    d += SW;
                    frac += dc.iscale;
                }
            }
            ColFunc::Translated(t) => {
                let tr = &self.translation[t];
                for _ in 0..n {
                    let k = frac >> 16;
                    let b = if k < 0 { 0 } else { byte(src, pos + k) };
                    let c = cm[tr[b as usize] as usize];
                    fb[d] = c;
                    if low {
                        fb[d + 1] = c;
                    }
                    d += SW;
                    frac += dc.iscale;
                }
            }
            ColFunc::Fuzz => {
                let cm = &self.colormaps[6 * 256..7 * 256];
                for _ in 0..n {
                    let o = FUZZ[self.fuzzpos] * SW as i32;
                    let at = |p: usize| (p as i32 + o) as usize;
                    fb[d] = cm[fb[at(d)] as usize];
                    if low {
                        fb[d + 1] = cm[fb[at(d + 1)] as usize];
                    }
                    self.fuzzpos += 1;
                    if self.fuzzpos == 50 {
                        self.fuzzpos = 0;
                    }
                    d += SW;
                }
            }
        }
    }

    // ------------------------------------------------------------ planes

    fn new_plane(&mut self, height: i32, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        if i == self.visplanes.len() {
            self.visplanes.push(Visplane { height, picnum, light, minx, maxx, top: [0; 322], bottom: [0; 322] });
        }
        let p = &mut self.visplanes[i];
        p.height = height;
        p.picnum = picnum;
        p.light = light;
        p.minx = minx;
        p.maxx = maxx;
        p.top[1..321].fill(0xFF);
        i
    }

    fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut light: i32) -> usize {
        if picnum == g.skyflatnum {
            height = 0;
            light = 0;
        }
        for i in 0..self.lastvisplane {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.light == light {
                return i;
            }
        }
        if self.lastvisplane == MAXVISPLANES {
            fatal("R_FindPlane: no more visplanes");
        }
        self.new_plane(height, picnum, light, 320, -1)
    }

    fn check_plane(&mut self, pi: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[pi];
        let (unionl, intrl) = if start < p.minx { (start, p.minx) } else { (p.minx, start) };
        let (unionh, intrh) = if stop > p.maxx { (stop, p.maxx) } else { (p.maxx, stop) };
        if (intrl..=intrh).all(|x| p.top[(x + 1) as usize] == 0xFF) {
            p.minx = unionl;
            p.maxx = unionh;
            return pi;
        }
        let (h, pic, l) = (p.height, p.picnum, p.light);
        self.new_plane(h, pic, l, start, stop)
    }

    fn draw_planes(&mut self, g: &Game, fb: &mut [u8]) {
        if self.lastvisplane > MAXVISPLANES {
            fatal(&format!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane));
        }
        if self.lastopening > MAXOPENINGS {
            fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        for i in 0..self.lastvisplane {
            let (minx, maxx, pic, light, height) = {
                let p = &self.visplanes[i];
                (p.minx, p.maxx, p.picnum, p.light, p.height)
            };
            if minx > maxx {
                continue;
            }
            if pic == g.skyflatnum {
                self.dc.iscale = self.pspriteiscale >> self.detailshift;
                self.dc.cmap = 0;
                self.dc.texturemid = 100 * FRACUNIT;
                for x in minx..=maxx {
                    let p = &self.visplanes[i];
                    self.dc.yl = p.top[x as usize + 1] as i32;
                    self.dc.yh = p.bottom[x as usize + 1] as i32;
                    if self.dc.yl <= self.dc.yh {
                        let a = (self.viewangle + self.xtoviewangle[x as usize]) >> 22;
                        self.dc.x = x;
                        let s = self.get_column(g, g.skytexture, a as i32);
                        self.draw_src(g, s, 0, ColFunc::Normal, fb);
                    }
                }
                continue;
            }
            let flat = g.res.wad.data(g.res.firstflat + g.flattranslation[pic as usize] as usize);
            let ph = iabs(height - self.viewz);
            let zl = self.lightnum(light).clamp(0, 15) as usize;
            let p = &mut self.visplanes[i];
            p.top[maxx as usize + 2] = 0xFF;
            p.top[minx as usize] = 0xFF;
            for x in minx..=maxx + 1 {
                let p = &self.visplanes[i];
                let xu = x as usize;
                let (mut t1, mut b1, mut t2, mut b2) =
                    (p.top[xu] as i32, p.bottom[xu] as i32, p.top[xu + 1] as i32, p.bottom[xu + 1] as i32);
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(t1, self.spanstart[t1 as usize], x - 1, ph, zl, flat, fb);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(b1, self.spanstart[b1 as usize], x - 1, ph, zl, flat, fb);
                    b1 -= 1;
                }
                while t2 < t1 && t2 <= b2 {
                    self.spanstart[t2 as usize] = x;
                    t2 += 1;
                }
                while b2 > b1 && b2 >= t2 {
                    self.spanstart[b2 as usize] = x;
                    b2 -= 1;
                }
            }
        }
    }

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32, ph: i32, zl: usize, flat: &[u8], fb: &mut [u8]) {
        let yu = y as usize;
        if ph != self.cachedheight[yu] {
            self.cachedheight[yu] = ph;
            let d = fmul(ph, self.yslope[yu]);
            self.cacheddistance[yu] = d;
            self.cachedxstep[yu] = fmul(d, self.basexscale);
            self.cachedystep[yu] = fmul(d, self.baseyscale);
        }
        let dist = self.cacheddistance[yu];
        let length = fmul(dist, self.distscale[x1 as usize]);
        let a = (self.viewangle + self.xtoviewangle[x1 as usize]) >> 19;
        let xfrac = self.viewx + fmul(finecosine(a), length);
        let yfrac = -self.viewy - fmul(finesine(a), length);
        let cm = self.fixedcolormap.unwrap_or(self.zlight[zl][((dist as u32) >> 20).min(127) as usize]);
        let cm = &self.colormaps[cm..cm + 256];
        // R_DrawSpan, packed 6.10 stepping
        let pack = |x: i32, y: i32| ((x << 10) as u32 & 0xFFFF_0000) | ((y >> 6) as u32 & 0xFFFF);
        let mut pos = pack(xfrac, yfrac);
        let step = pack(self.cachedxstep[yu], self.cachedystep[yu]);
        let row = (y + self.viewwindowy) as usize * SW + self.viewwindowx as usize;
        let low = self.detailshift != 0;
        for x in x1..=x2 {
            let spot = (pos >> 26) | ((pos >> 4) & 0x0FC0);
            let c = cm[flat[spot as usize] as usize];
            if low {
                fb[row + x as usize * 2] = c;
                fb[row + x as usize * 2 + 1] = c;
            } else {
                fb[row + x as usize] = c;
            }
            pos += step;
        }
    }

    // ------------------------------------------------------------ things

    fn sprite_frame(&self, sprite: i32, frame: i32) -> SpriteFrame {
        let f = (frame & FF_FRAMEMASK) as usize;
        match self.sprites.get(sprite as usize).and_then(|s| s.get(f)) {
            Some(s) => *s,
            None => fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, f)),
        }
    }

    /// Absolute lump number and flip flag of a frame's rotation 0 (cast call).
    pub fn sprite_lump0(&self, sprite: i32, frame: i32) -> (usize, bool) {
        let f = self.sprite_frame(sprite, frame);
        (self.firstsprite + f.lump[0] as usize, f.flip[0])
    }

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sectorseen[sec] == self.framecount {
            return;
        }
        self.sectorseen[sec] = self.framecount;
        let s = &g.sectors[sec];
        let lights = self.lightnum(s.lightlevel).clamp(0, 15) as usize;
        let mut t = s.thinglist;
        while t != NIL {
            self.project_sprite(&g.mo[t], lights);
            t = g.mo[t].snext;
        }
    }

    fn project_sprite(&mut self, th: &Mobj, lights: usize) {
        let trx = th.x - self.viewx;
        let try_ = th.y - self.viewy;
        let tz = fmul(trx, self.viewcos) - -fmul(try_, self.viewsin);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fdiv(self.projection, tz);
        let mut tx = -(fmul(try_, self.viewcos) + -fmul(trx, self.viewsin));
        if iabs(tx) > tz << 2 {
            return;
        }
        let f = self.sprite_frame(th.sprite, th.frame);
        let rot = if f.rotate != 0 {
            ((self.point_to_angle(th.x, th.y) - th.angle + (ANG45 / 2) * 9) >> 29) as usize
        } else {
            0
        };
        let lump = f.lump[rot] as usize;
        let flip = f.flip[rot];
        tx -= self.spriteoffset[lump];
        let x1 = (self.centerxfrac + fmul(tx, xscale)) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx += self.spritewidth[lump];
        let x2 = ((self.centerxfrac + fmul(tx, xscale)) >> 16) - 1;
        if x2 < 0 || self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = th.z + self.spritetopoffset[lump];
        let iscale = fdiv(FRACUNIT, xscale);
        let (mut startfrac, xiscale) = if flip { (self.spritewidth[lump] - 1, -iscale) } else { (0, iscale) };
        let vx1 = x1.max(0);
        if vx1 > x1 {
            startfrac += xiscale * (vx1 - x1);
        }
        let colormap = if th.flags & MF_SHADOW != 0 {
            None
        } else if self.fixedcolormap.is_some() {
            self.fixedcolormap
        } else if th.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            Some(self.scalelight[lights][(xscale >> (12 - self.detailshift)).min(47) as usize])
        };
        self.vissprites.push(VisSprite {
            x1: vx1, x2: x2.min(self.viewwidth - 1), gx: th.x, gy: th.y, gz: th.z, gzt, startfrac,
            scale: xscale << self.detailshift, xiscale, texturemid: gzt - self.viewz, patch: lump, colormap, flags: th.flags,
        });
    }

    fn clip_at(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::Pool(b) => self.openings[(b + x) as usize],
            Clip::ViewHeight => self.viewheight as i16,
            _ => -1,
        }
    }

    /// R_DrawMaskedColumn. `p` is the byte position of the first post header.
    fn masked_column(&mut self, buf: &[u8], p: i32, fclip: i32, cclip: i32, f: ColFunc, fb: &mut [u8]) {
        let base = self.dc.texturemid;
        let mut p = p;
        while p >= 0 && (p as usize) < buf.len() && buf[p as usize] != 0xFF {
            let top = buf[p as usize] as i32;
            let len = byte(buf, p + 1) as i32;
            let ts = self.sprtopscreen + self.spryscale * top;
            let bs = ts + self.spryscale * len;
            self.dc.yl = ((ts + FRACUNIT - 1) >> 16).max(cclip + 1);
            self.dc.yh = ((bs - 1) >> 16).min(fclip - 1);
            if self.dc.yl <= self.dc.yh {
                self.dc.texturemid = base - (top << 16);
                self.draw_column(buf, p + 3, f, fb);
            }
            p += len + 4;
        }
        self.dc.texturemid = base;
    }

    fn render_masked_seg_range(&mut self, g: &Game, di: usize, x1: i32, x2: i32, fb: &mut [u8]) {
        let ds = self.drawsegs[di];
        let seg = g.segs[ds.seg];
        let side = g.sides[seg.side];
        let f = &g.sectors[seg.front];
        let b = &g.sectors[seg.back];
        let tex = g.texturetranslation[side.mid as usize];
        let lights = self.wall_lights(g, &seg);
        let mbase = ds.masked.unwrap();
        self.spryscale = ds.scale1 + (x1 - ds.x1) * ds.scalestep;
        self.dc.texturemid = if g.lines[seg.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floorheight.max(b.floorheight) + g.res.textureheight(tex) - self.viewz
        } else {
            f.ceilingheight.min(b.ceilingheight) - self.viewz
        };
        self.dc.texturemid += side.rowoffset;
        for x in x1..=x2 {
            let col = self.openings[(mbase + x) as usize];
            if col != MAXSHORT {
                let idx = ((self.spryscale as u32) >> 12).min(47) as usize;
                self.dc.cmap = self.fixedcolormap.unwrap_or(self.scalelight[lights][idx]);
                self.sprtopscreen = self.centeryfrac - fmul(self.dc.texturemid, self.spryscale);
                self.dc.iscale = (0xFFFF_FFFFu32 / self.spryscale as u32) as i32;
                self.dc.x = x;
                let fc = self.clip_at(ds.bottom, x) as i32;
                let cc = self.clip_at(ds.top, x) as i32;
                match self.get_column(g, tex, col as i32) {
                    Src::Lump(l, o) => self.masked_column(g.res.wad.data(l), o - 3, fc, cc, ColFunc::Normal, fb),
                    Src::Comp(t, o) => {
                        let c = self.composite[t].clone().unwrap();
                        let size = self.compsize[t];
                        self.masked_column(&c[..size], o - 3, fc, cc, ColFunc::Normal, fb)
                    }
                }
                self.openings[(mbase + x) as usize] = MAXSHORT;
            }
            self.spryscale += ds.scalestep;
        }
    }

    fn draw_vis_sprite(&mut self, g: &Game, v: &VisSprite, fb: &mut [u8]) {
        let patch = g.res.wad.data(self.firstsprite + v.patch);
        let f = match v.colormap {
            None => ColFunc::Fuzz,
            Some(c) => {
                self.dc.cmap = c;
                if v.flags & MF_TRANSLATION != 0 {
                    ColFunc::Translated(((v.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize - 1)
                } else {
                    ColFunc::Normal
                }
            }
        };
        self.dc.iscale = iabs(v.xiscale) >> self.detailshift;
        self.dc.texturemid = v.texturemid;
        self.spryscale = v.scale;
        self.sprtopscreen = self.centeryfrac - fmul(v.texturemid, v.scale);
        let width = i16le(patch, 0);
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let tc = frac >> 16;
            if tc < 0 || tc >= width {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            self.dc.x = x;
            let o = i32le(patch, 8 + tc as usize * 4);
            let (fc, cc) = (self.clipbot[x as usize] as i32, self.cliptop[x as usize] as i32);
            self.masked_column(patch, o, fc, cc, f, fb);
            frac += v.xiscale;
        }
    }

    fn draw_sprite(&mut self, g: &Game, s: &VisSprite, fb: &mut [u8]) {
        for x in s.x1..=s.x2 {
            self.clipbot[x as usize] = -2;
            self.cliptop[x as usize] = -2;
        }
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > s.x2 || ds.x2 < s.x1 || (ds.silhouette == 0 && ds.masked.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(s.x1);
            let r2 = ds.x2.min(s.x2);
            let low = ds.scale1.min(ds.scale2);
            let high = ds.scale1.max(ds.scale2);
            if high < s.scale || (low < s.scale && point_on_seg_side(s.gx, s.gy, &g.segs[ds.seg]) == 0) {
                if ds.masked.is_some() {
                    self.render_masked_seg_range(g, di, r1, r2, fb);
                }
                continue;
            }
            let mut sil = ds.silhouette;
            if s.gz >= ds.bsilheight {
                sil &= !SIL_BOTTOM;
            }
            if s.gzt <= ds.tsilheight {
                sil &= !SIL_TOP;
            }
            for x in r1..=r2 {
                let xu = x as usize;
                if sil & SIL_BOTTOM != 0 && self.clipbot[xu] == -2 {
                    self.clipbot[xu] = self.clip_at(ds.bottom, x);
                }
                if sil & SIL_TOP != 0 && self.cliptop[xu] == -2 {
                    self.cliptop[xu] = self.clip_at(ds.top, x);
                }
            }
        }
        for x in s.x1..=s.x2 {
            let xu = x as usize;
            if self.clipbot[xu] == -2 {
                self.clipbot[xu] = self.viewheight as i16;
            }
            if self.cliptop[xu] == -2 {
                self.cliptop[xu] = -1;
            }
        }
        self.draw_vis_sprite(g, s, fb);
    }

    fn draw_masked(&mut self, g: &Game, pi: usize, fb: &mut [u8]) {
        let mut order = self.vissprites.clone();
        order.sort_by_key(|v| v.scale);
        for s in &order {
            self.draw_sprite(g, s, fb);
        }
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.masked.is_some() {
                self.render_masked_seg_range(g, di, ds.x1, ds.x2, fb);
            }
        }
        self.draw_player_sprites(g, pi, fb);
    }

    fn draw_player_sprites(&mut self, g: &Game, pi: usize, fb: &mut [u8]) {
        let p = &g.players[pi];
        let sec = g.subsectors[g.mo[p.mo].subsector].sector;
        let lights = self.lightnum(g.sectors[sec].lightlevel).clamp(0, 15) as usize;
        self.clipbot = [self.viewheight as i16; 320];
        self.cliptop = [-1; 320];
        for ps in &p.psprites {
            if ps.state == 0 {
                continue;
            }
            let st = &g.states[ps.state];
            let f = self.sprite_frame(st.sprite, st.frame);
            let lump = f.lump[0] as usize;
            let mut tx = ps.sx - 160 * FRACUNIT - self.spriteoffset[lump];
            let x1 = (self.centerxfrac + fmul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx += self.spritewidth[lump];
            let x2 = ((self.centerxfrac + fmul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let (mut startfrac, xiscale) =
                if f.flip[0] { (self.spritewidth[lump] - 1, -self.pspriteiscale) } else { (0, self.pspriteiscale) };
            let vx1 = x1.max(0);
            if vx1 > x1 {
                startfrac += xiscale * (vx1 - x1);
            }
            let inv = p.powers[PW_INVISIBILITY];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if self.fixedcolormap.is_some() {
                self.fixedcolormap
            } else if st.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.scalelight[lights][47])
            };
            let v = VisSprite {
                x1: vx1, x2: x2.min(self.viewwidth - 1), gx: 0, gy: 0, gz: 0, gzt: 0, startfrac,
                scale: self.pspritescale << self.detailshift, xiscale,
                texturemid: (100 << 16) + FRACUNIT / 2 - (ps.sy - self.spritetopoffset[lump]), patch: lump, colormap,
                flags: 0,
            };
            self.draw_vis_sprite(g, &v, fb);
        }
    }

    // ------------------------------------------------------------ border

    /// R_FillBackScreen
    pub fn fill_back_screen(&self, g: &Game, v: &mut Video) {
        if self.scaledviewwidth == 320 {
            return;
        }
        let w = &g.res.wad;
        v.tile_flat(1, w.lump(if g.commercial() { "GRNROCK" } else { "FLOOR7_2" }), 168);
        let (x0, y0, vw, vh) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        for x in (0..vw).step_by(8) {
            v.patch(x0 + x, y0 - 8, 1, w.lump("BRDR_T"));
        }
        for x in (0..vw).step_by(8) {
            v.patch(x0 + x, y0 + vh, 1, w.lump("BRDR_B"));
        }
        for y in (0..vh).step_by(8) {
            v.patch(x0 - 8, y0 + y, 1, w.lump("BRDR_L"));
        }
        for y in (0..vh).step_by(8) {
            v.patch(x0 + vw, y0 + y, 1, w.lump("BRDR_R"));
        }
        v.patch(x0 - 8, y0 - 8, 1, w.lump("BRDR_TL"));
        v.patch(x0 + vw, y0 - 8, 1, w.lump("BRDR_TR"));
        v.patch(x0 - 8, y0 + vh, 1, w.lump("BRDR_BL"));
        v.patch(x0 + vw, y0 + vh, 1, w.lump("BRDR_BR"));
    }

    /// R_DrawViewBorder
    pub fn draw_view_border(&self, v: &mut Video) {
        if self.scaledviewwidth == 320 {
            return;
        }
        let top = ((168 - self.viewheight) / 2) as usize;
        let side = ((320 - self.scaledviewwidth) / 2) as usize;
        let vh = self.viewheight as usize;
        video_erase(v, 0, top * SW + side);
        video_erase(v, (vh + top) * SW - side, top * SW + side);
        let mut o = top * SW + SW - side;
        for _ in 1..vh {
            video_erase(v, o, 2 * side);
            o += SW;
        }
    }
}

/// R_VideoErase: copies background pixels from screen 1.
pub fn video_erase(v: &mut Video, ofs: usize, n: usize) {
    let (a, b) = v.screens.split_at_mut(1);
    a[0][ofs..ofs + n].copy_from_slice(&b[0][ofs..ofs + n]);
}

fn point_on_seg_side(x: i32, y: i32, s: &Seg) -> usize {
    let n = Node { x: s.x1, y: s.y1, dx: s.x2 - s.x1, dy: s.y2 - s.y1, bbox: [[0; 4]; 2], children: [0; 2] };
    point_on_side(x, y, &n)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::rc::Rc;

    pub fn game(iwad: &str) -> Option<Game> {
        let p = format!("/home/doombuild8/spec/iwads/{}.wad", iwad);
        if !std::path::Path::new(&p).exists() {
            return None;
        }
        let mut w = Wad::new();
        w.add_file(&p);
        let (m, v) = if iwad == "freedoom2" { (GameMode::Commercial, EXE_1_9) } else { (GameMode::Retail, EXE_ULTIMATE) };
        Some(Game::new(Rc::new(Res::new(w)), m, v, false))
    }

    /// Reference values of 09 §4.2 and §17, 10 §10.5 and §10.6.
    #[test]
    fn spec09_verification() {
        let Some(g) = game("freedoom1") else { return };
        for (blocks, detail, focal) in [(10, 0, 10477766), (10, 1, 5238883), (9, 0, 9429989)] {
            let mut r = Render::new(&g, blocks, detail);
            r.execute_set_view_size();
            assert_eq!(r.ft[3072], 65586);
            assert_eq!(fdiv(r.centerxfrac, r.ft[3072]), focal);
            assert_eq!(r.clipangle, 0x20080000);
            assert_eq!(r.xtoviewangle[r.viewwidth as usize], 0xDFF80000);
            assert_eq!(r.xtoviewangle[r.centerx as usize], 0);
        }
        let mut r = Render::new(&g, 11, 0);
        r.execute_set_view_size();
        assert_eq!((r.zlight[15][0], r.zlight[0][127] >> 8, r.zlight[8][9] >> 8), (0, 31, 20));
        for (j, e) in [(0, 0), (4, 4), (9, 12), (19, 16), (39, 18), (127, 20)] {
            assert_eq!(r.zlight[10][j] >> 8, e);
        }
        assert_eq!((r.scalelight[10][0] >> 8, r.scalelight[10][47]), (20, 0));
        assert_eq!(noir_light(&r, 128), 6);
    }
    fn noir_light(r: &Render, l: i32) -> i32 {
        r.lightnum(l)
    }

    /// Walks intermission, finale and cast for every map and draws each frame.
    #[test]
    fn intermission_and_finale() {
        use crate::display::Display;
        for (iwad, maps) in [("freedoom1", 36), ("freedoom2", 32)] {
            let Some(mut g) = game(iwad) else { return };
            let mut d = Display::new(&g, 9, 0);
            for m in 0..maps {
                let (ep, map) = if maps == 36 { (m / 9 + 1, m % 9 + 1) } else { (1, m + 1) };
                g.g_deferred_init_new(2, ep, map);
                for i in 0..5 {
                    g.g_ticker();
                    g.gametic += 1;
                    if i > 0 && d.draw(&mut g, None) {
                        while !d.v.wipe_step(1) {}
                        assert!(d.v.screens[0] == d.v.screens[3]);
                    }
                }
                g.g_exit_level();
                let mut states = vec![];
                for i in 0..2400 {
                    g.localcmd.buttons = if i % 100 == 99 { BT_USE } else { 0 };
                    g.g_ticker();
                    g.gametic += 1;
                    if d.draw(&mut g, None) {
                        d.v.wipe_finish();
                    }
                    if states.last() != Some(&g.gamestate) {
                        states.push(g.gamestate);
                    }
                    if let Ok(dir) = std::env::var("DUMP_UI") {
                        if i % 90 == 89 && (m == 0 || map == 8 && ep == 3 || map == 30) && g.gamestate != GameState::Level {
                            let pal = d.v.palette(g.res.wad.lump("PLAYPAL"));
                            let mut o = b"P6 320 200 255\n".to_vec();
                            for &c in &d.v.screens[0] {
                                o.extend_from_slice(&pal[c as usize * 3..c as usize * 3 + 3]);
                            }
                            std::fs::write(format!("{}/{}_{:02}_{:04}.ppm", dir, iwad, m, i), o).unwrap();
                        }
                    }
                    if i > 5 && g.gamestate == GameState::Level {
                        break;
                    }
                }
                g.localcmd.buttons = 0;
                if map == 8 && maps == 36 || map == 30 {
                    assert_eq!(*states.last().unwrap(), GameState::Finale);
                } else {
                    assert_eq!(*states.last().unwrap(), GameState::Level, "{} {}", iwad, m);
                }
            }
        }
    }
}
