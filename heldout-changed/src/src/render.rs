//! The 3D picture (chapter 09)
use crate::data::*;
use crate::fatal;
use crate::game::*;
use crate::map::node_side;
use crate::video::{patch, pdim};
use crate::wad::*;
use std::collections::HashMap;
use std::rc::Rc;

const SIL_BOTTOM: u8 = 1;
const SIL_TOP: u8 = 2;
/// steps of the shadow pattern: + is the row below
const FUZZ: &[u8; 50] = b"+-+-++-++-+++-+++----+--++++-+-++--++----++++-++-+";

#[derive(Clone)]
struct SprFrame {
    /// -1: no lump yet
    rotate: i32,
    lump: [i32; 8],
    flip: [bool; 8],
}
#[derive(Clone)]
enum Col {
    /// column of one patch: lump, offset of the first pixel
    Patch(usize, usize),
    /// put together: offset
    Comp(usize),
}
struct Tex {
    mask: i32,
    cols: Vec<Col>,
    comp: Vec<u8>,
    compsize: usize,
}
struct TexDef {
    width: i32,
    height: i32,
    /// originx, originy, lump (-1: missing)
    patches: Vec<(i32, i32, i32)>,
    /// as the map names them
    name: [u8; 8],
}
#[derive(Clone)]
struct Plane {
    height: i32,
    pic: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    top: Vec<i16>,
    bottom: Vec<i16>,
}
const UNUSED: i16 = i16::MAX;
/// limits of the columns that a stretch hides
enum Clip {
    No,
    Fixed(i16),
    Rows(Vec<i16>),
}
impl Clip {
    fn none(&self) -> bool {
        matches!(self, Clip::No)
    }
    #[inline]
    fn at(&self, i: i32) -> i16 {
        match self {
            Clip::Fixed(v) => *v,
            Clip::Rows(r) => r[i as usize],
            Clip::No => -2,
        }
    }
}
struct DrawSeg {
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    step: i32,
    seg: usize,
    sil: u8,
    bsil: i32,
    tsil: i32,
    top: Clip,
    bottom: Clip,
    masked: Option<Vec<i16>>,
}
#[derive(Clone, Copy)]
enum Light {
    Map(usize),
    Shadow,
}
struct Vis {
    x1: i32,
    x2: i32,
    gx: i32,
    gy: i32,
    gz: i32,
    gzt: i32,
    startfrac: i32,
    scale: i32,
    xiscale: i32,
    texmid: i32,
    lump: usize,
    light: Light,
    trans: i32,
}

#[derive(Default)]
pub struct Render {
    // game files
    frames: Vec<Vec<SprFrame>>,
    texdefs: Vec<TexDef>,
    texs: Vec<Option<Rc<Tex>>>,
    lumps: HashMap<usize, Rc<Vec<u8>>>,
    colormaps: Vec<u8>,
    // size of the view
    pub wx: i32,
    pub wy: i32,
    /// V, H, d, W
    pub vw: i32,
    pub h: i32,
    d: i32,
    pub w: i32,
    cx: i32,
    cy: i32,
    a2x: Vec<i32>,
    x2a: Vec<u32>,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    pscale: i32,
    piscale: i32,
    pub border: Vec<u8>,
    // the picture being drawn
    scr: Vec<u8>,
    x: i32,
    y: i32,
    z: i32,
    ang: u32,
    extra: i32,
    fixed: usize,
    closed: Vec<(i32, i32)>,
    areas: i32,
    planes: Vec<Plane>,
    floorp: usize,
    ceilp: usize,
    segs: Vec<DrawSeg>,
    vis: Vec<Vis>,
    uclip: Vec<i16>,
    lclip: Vec<i16>,
    seen: Vec<usize>,
    done: Vec<bool>,
    opened: usize,
    fuzzpos: usize,
    sky: i32,
}
const NOPLANE: usize = usize::MAX;

impl Render {
    // ------------------------------------------------------------ pictures of the game file
    pub fn init(g: &Game) -> Render {
        let mut r = Render { colormaps: g.wad.get("COLORMAP").to_vec(), ..Default::default() };
        let pn = g.wad.get("PNAMES");
        let plumps: Vec<i32> =
            (0..i32at(pn, 0) as usize).map(|i| g.wad.check8(&normb(&pn[4 + i * 8..12 + i * 8])).map_or(-1, |l| l as i32)).collect();
        for lump in ["TEXTURE1", "TEXTURE2"] {
            let Some(l) = g.wad.check(lump) else { continue };
            let b = g.wad.data(l);
            for i in 0..i32at(b, 0) as usize {
                let o = i32at(b, 4 + 4 * i) as usize;
                let n = i16at(b, o + 20).max(0) as usize;
                r.texdefs.push(TexDef {
                    width: i16at(b, o + 12),
                    height: i16at(b, o + 14),
                    name: normb(&b[o..o + 8]),
                    patches: (0..n)
                        .map(|k| {
                            let p = o + 22 + 10 * k;
                            let l = plumps[i16at(b, p + 4) as usize];
                            if l < 0 {
                                fatal(&format!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&b[o..o + 8])));
                            }
                            (i16at(b, p), i16at(b, p + 2), l)
                        })
                        .collect(),
                });
            }
        }
        r.texs = r.texdefs.iter().map(|_| None).collect();
        r.init_sprites(g);
        r
    }
    fn init_sprites(&mut self, g: &Game) {
        let (a, b) = (g.wad.num("S_START") + 1, g.wad.num("S_END"));
        for name in &g.d.sprites {
            let key = norm(name);
            let mut fr: Vec<SprFrame> = vec![];
            let mut put = |l: usize, f: u8, rot: u8, flip: bool| {
                let (f, rot) = (f.wrapping_sub(b'A') as usize, rot.wrapping_sub(b'0') as usize);
                if f >= 29 || rot > 8 {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {l}"));
                }
                while fr.len() <= f {
                    fr.push(SprFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] });
                }
                let s = &mut fr[f];
                if rot == 0 {
                    if s.rotate != -1 {
                        fatal(&format!("R_InitSprites: Sprite {name} has multiple or mixed rotations"));
                    }
                    *s = SprFrame { rotate: 0, lump: [l as i32; 8], flip: [flip; 8] };
                } else {
                    if s.rotate == 0 || s.lump[rot - 1] != -1 {
                        fatal(&format!("R_InitSprites: Sprite {name} has two lumps mapped to it or mixed rotations"));
                    }
                    s.rotate = 1;
                    s.lump[rot - 1] = l as i32;
                    s.flip[rot - 1] = flip;
                }
            };
            for l in a..b {
                let n = g.wad.lumps[l].name;
                if n[..4] != key[..4] {
                    continue;
                }
                let p = if g.opt.has_pwad { g.wad.check8(&n).unwrap_or(l) } else { l };
                put(p, n[4], n[5], false);
                if n[6] != 0 {
                    put(l, n[6], n[7], true);
                }
            }
            for (i, f) in fr.iter().enumerate() {
                if f.rotate == -1 {
                    fatal(&format!("R_InitSprites: No patches found for {name} frame {i}"));
                }
                if f.lump.contains(&-1) {
                    fatal(&format!("R_InitSprites: Sprite {name} frame {i} is missing rotations"));
                }
            }
            self.frames.push(fr);
        }
    }
    pub fn sprite(&self, spr: i32, frame: i32, rot: usize) -> (usize, bool) {
        let Some(f) = self.frames.get(spr as usize).and_then(|s| s.get(frame as usize)) else {
            fatal(&format!("R_ProjectSprite: invalid sprite frame {spr} : {frame}"))
        };
        let rot = if f.rotate == 0 { 0 } else { rot };
        (f.lump[rot] as usize, f.flip[rot])
    }
    fn lump(&mut self, g: &Game, n: usize) -> Rc<Vec<u8>> {
        self.lumps.entry(n).or_insert_with(|| Rc::new(g.wad.data(n).to_vec())).clone()
    }
    fn texture(&mut self, g: &Game, t: i32) -> Rc<Tex> {
        let t = t as usize;
        if let Some(x) = &self.texs[t] {
            return x.clone();
        }
        let x = Rc::new(self.make_texture(g, t));
        self.texs[t] = Some(x.clone());
        x
    }
    /// chapter 03 §4.2, chapter 09 §7
    fn make_texture(&mut self, g: &Game, t: usize) -> Tex {
        let (w, h) = (self.texdefs[t].width, self.texdefs[t].height);
        let patches = self.texdefs[t].patches.clone();
        let data: Vec<Rc<Vec<u8>>> = patches.iter().map(|p| self.lump(g, p.2 as usize)).collect();
        let mut count = vec![0u8; w as usize];
        let mut cols = vec![Col::Comp(0); w as usize];
        for (p, b) in patches.iter().zip(&data) {
            let pw = i16at(b, 0);
            for x in p.0.max(0)..(p.0 + pw).min(w) {
                count[x as usize] = count[x as usize].wrapping_add(1);
                let o = i32at(b, 8 + 4 * (x - p.0) as usize).wrapping_add(3) as u16 as usize;
                cols[x as usize] = Col::Patch(p.2 as usize, o);
            }
        }
        let mut size = 0usize;
        let mut made = vec![false; w as usize];
        for x in 0..w as usize {
            if count[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", String::from_utf8_lossy(&self.texdefs[t].name));
                cols[x] = Col::Comp(0);
                break;
            }
            if count[x] > 1 {
                if size as i32 > 0x10000 - h {
                    fatal(&format!("R_GenerateLookup: texture {t} is >64k"));
                }
                cols[x] = Col::Comp(size & 0xffff);
                made[x] = true;
                size += h as usize;
            }
        }
        let mut comp = vec![0u8; size];
        for (p, b) in patches.iter().zip(&data) {
            let pw = i16at(b, 0);
            for x in p.0.max(0)..(p.0 + pw).min(w) {
                if !made[x as usize] {
                    continue;
                }
                let Col::Comp(base) = cols[x as usize] else { continue };
                let mut o = i32at(b, 8 + 4 * (x - p.0) as usize) as usize;
                while o + 1 < b.len() && b[o] != 255 {
                    let mut n = b[o + 1] as i32;
                    let mut pos = p.1 + b[o] as i32;
                    if pos < 0 {
                        n += pos;
                        pos = 0;
                    }
                    n = n.min(h - pos);
                    for i in 0..n.max(0) as usize {
                        comp[base + pos as usize + i] = b.get(o + 3 + i).copied().unwrap_or(0);
                    }
                    o += b[o + 1] as usize + 4;
                }
            }
        }
        // what follows in memory
        let n = (size + 7) & !7;
        comp.resize(n + 24, 0);
        for (o, v) in [(0, n as u32 + 40), (16, 1), (20, 0x1D4A11)] {
            comp[n + o..n + o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut mask = 1;
        while mask * 2 <= w {
            mask *= 2;
        }
        Tex { mask: mask - 1, cols, comp, compsize: size }
    }

    // ------------------------------------------------------------ size of the view (§2, §3.1)
    pub fn set_size(&mut self, g: &Game, blocks: i32, detail: i32) {
        (self.vw, self.h) = if blocks == 11 {
            (320, 200)
        } else if blocks == 10 {
            (320, 168)
        } else {
            (blocks * 32, (blocks * 168 / 10) & !7)
        };
        self.d = 1 + detail;
        self.w = self.vw / self.d;
        self.wx = (320 - self.vw) / 2;
        self.wy = if self.vw == 320 { 0 } else { (168 - self.h) / 2 };
        self.cx = self.w / 2;
        self.cy = self.h / 2;
        let (w, cxf) = (self.w, self.cx << 16);
        let f = fdiv(cxf, ftan(3072));
        self.a2x = (0..4096)
            .map(|i| {
                let t = ftan(i);
                if t > 2 * FU {
                    0
                } else if t < -2 * FU {
                    w
                } else {
                    ((cxf.wrapping_sub(fmul(t, f)).wrapping_add(65535)) >> 16).clamp(0, w)
                }
            })
            .collect();
        self.x2a = (0..=w).map(|x| ((self.a2x.iter().position(|&v| v <= x).unwrap_or(4095) as u32) << 19).wrapping_sub(ANG90)).collect();
        self.yslope = (0..self.h).map(|y| fdiv((self.vw / 2) << 16, (((y - self.cy) << 16) + 32768).abs())).collect();
        self.distscale = (0..w as usize).map(|x| fdiv(FU, cosa(self.x2a[x]).abs())).collect();
        self.pscale = FU * self.w / 320;
        self.piscale = FU * 320 / self.w;
        self.uclip = vec![0; w as usize];
        self.lclip = vec![0; w as usize];
        // border (§14.1)
        let mut b = vec![0u8; 64000];
        if self.vw != 320 {
            let flat = g.wad.get(if g.doom2() { "GRNROCK" } else { "FLOOR7_2" });
            for y in 0..168 {
                for x in 0..320 {
                    b[y * 320 + x] = flat[(y & 63) * 64 + (x & 63)];
                }
            }
            let (l, t, vw, h) = (self.wx, self.wy, self.vw, self.h);
            let mut put = |n: &str, x: i32, y: i32| patch(&mut b, g.wad.get(n), x, y, false);
            (0..vw).step_by(8).for_each(|x| put("BRDR_T", l + x, t - 8));
            (0..vw).step_by(8).for_each(|x| put("BRDR_B", l + x, t + h));
            (0..h).step_by(8).for_each(|y| put("BRDR_L", l - 8, t + y));
            (0..h).step_by(8).for_each(|y| put("BRDR_R", l + vw, t + y));
            put("BRDR_TL", l - 8, t - 8);
            put("BRDR_TR", l + vw, t - 8);
            put("BRDR_BL", l - 8, t + h);
            put("BRDR_BR", l + vw, t + h);
        }
        self.border = b;
    }

    // ------------------------------------------------------------ light (§4)
    fn step(&self, light: i32, extra: i32) -> i32 {
        ((light >> 4) + self.extra + extra).clamp(0, 15)
    }
    fn scale_light(&self, q: i32, scale: i32) -> usize {
        let j = ((scale as u32) >> 12).min(47) as i32;
        (60 - 4 * q - 160 * j / self.vw).clamp(0, 31) as usize
    }

    // ------------------------------------------------------------ drawing columns
    /// src: where pixel 0 is; mask: remainder by 128
    fn column(&mut self, x: i32, yl: i32, yh: i32, mid: i32, step: i32, src: &[u8], o: usize, map: usize) {
        if yl > yh {
            return;
        }
        if yl < 0 || yh >= 200 || yh >= self.h {
            fatal(&format!("R_DrawColumn: {yl} to {yh} at {x}"));
        }
        let cm = &self.colormaps[map * 256..][..256];
        let mut f = mid.wrapping_add((yl - self.cy).wrapping_mul(step));
        let mut a = ((self.wy + yl) * 320 + self.wx + x * self.d) as usize;
        for _ in yl..=yh {
            let c = cm[src.get(o + ((f >> 16) & 127) as usize).copied().unwrap_or(0) as usize];
            self.scr[a] = c;
            if self.d == 2 {
                self.scr[a + 1] = c;
            }
            a += 320;
            f = f.wrapping_add(step);
        }
    }
    fn column_trans(&mut self, x: i32, yl: i32, yh: i32, mid: i32, step: i32, src: &[u8], o: usize, map: usize, trans: i32) {
        if yl > yh {
            return;
        }
        if yl < 0 || yh >= 200 || yh >= self.h {
            fatal(&format!("R_DrawColumn: {yl} to {yh} at {x}"));
        }
        let base = [0x70u8, 0x60, 0x40, 0x20][trans as usize & 3];
        for y in yl..=yh {
            let f = mid.wrapping_add((y - self.cy).wrapping_mul(step)) >> 16;
            let p = src.get((o as i32).wrapping_add(f) as usize).copied().unwrap_or(0);
            let p = if p & 0xf0 == 0x70 { base + (p & 15) } else { p };
            let c = self.colormaps[map * 256 + p as usize];
            let a = ((self.wy + y) * 320 + self.wx + x * self.d) as usize;
            for k in 0..self.d as usize {
                self.scr[a + k] = c;
            }
        }
    }
    fn column_shadow(&mut self, x: i32, yl: i32, yh: i32) {
        let yl = if yl == 0 { 1 } else { yl };
        let yh = if yh == self.h - 1 { self.h - 2 } else { yh };
        if yl > yh {
            return;
        }
        if yl < 0 || yh >= 200 {
            fatal(&format!("R_DrawFuzzColumn: {yl} to {yh} at {x}"));
        }
        for y in yl..=yh {
            let a = ((self.wy + y) * 320 + self.wx + x * self.d) as usize;
            for k in 0..self.d as usize {
                let a = a + k;
                let n = if FUZZ[self.fuzzpos] == b'+' { a + 320 } else { a - 320 };
                let n = self.scr.get(n).copied().unwrap_or(0);
                self.scr[a] = self.colormaps[6 * 256 + n as usize];
            }
            self.fuzzpos = (self.fuzzpos + 1) % 50;
        }
    }
    /// §8.3, o: the head of the first strip
    #[allow(clippy::too_many_arguments)]
    fn strips(&mut self, x: i32, src: &[u8], mut o: usize, end: usize, mid: i32, scale: i32, step: i32, up: i16, low: i16, light: Light, trans: i32) {
        let top0 = (self.cy << 16).wrapping_sub(fmul(mid, scale));
        while o < end && src[o] != 255 {
            let t = src[o] as i32;
            let n = src.get(o + 1).copied().unwrap_or(0) as i32;
            let e = top0.wrapping_add(scale.wrapping_mul(t));
            let b = e.wrapping_add(scale.wrapping_mul(n));
            let yl = (e.wrapping_add(65535) >> 16).max(up as i32 + 1);
            let yh = (b.wrapping_sub(1) >> 16).min(low as i32 - 1);
            if yl <= yh {
                let m = mid.wrapping_sub(t << 16);
                match light {
                    Light::Shadow => self.column_shadow(x, yl, yh),
                    Light::Map(l) if trans != 0 => self.column_trans(x, yl, yh, m, step, src, o + 3, l, trans),
                    Light::Map(l) => self.column(x, yl, yh, m, step, src, o + 3, l),
                }
            }
            o += n as usize + 4;
        }
    }

    // ------------------------------------------------------------ the picture (§13)
    pub fn draw_view(&mut self, g: &Game, scr: Vec<u8>) -> (Vec<u8>, Vec<usize>) {
        let p = &g.players[g.displayplayer];
        self.scr = scr;
        if p.mo < 0 {
            return (std::mem::take(&mut self.scr), vec![]);
        }
        let mo = &g.mobjs[p.mo as usize];
        self.x = mo.x;
        self.y = mo.y;
        self.z = p.viewz;
        self.ang = mo.angle;
        self.extra = p.extralight;
        self.fixed = p.fixedcolormap as usize;
        self.sky = g.skytexture;
        let w = self.w;
        self.closed = vec![(-i32::MAX, -1), (w, i32::MAX)];
        self.areas = 2;
        self.planes.clear();
        self.segs.clear();
        self.vis.clear();
        self.seen.clear();
        self.opened = 0;
        self.done = vec![false; g.l.sectors.len()];
        self.uclip.fill(-1);
        self.lclip.fill(self.h as i16);
        if g.l.nodes.is_empty() {
            self.subsector(g, 0);
        } else {
            self.node(g, g.l.nodes.len() as u32 - 1);
        }
        self.draw_planes(g);
        self.draw_masked(g);
        (std::mem::take(&mut self.scr), std::mem::take(&mut self.seen))
    }
    fn node(&mut self, g: &Game, n: u32) {
        if n & 0x8000 != 0 {
            self.subsector(g, if n == 0xffff { 0 } else { (n & 0x7fff) as usize });
            return;
        }
        let nd = &g.l.nodes[n as usize];
        let s = node_side(self.x, self.y, &(nd.x, nd.y, nd.dx, nd.dy));
        self.node(g, nd.child[s]);
        if self.box_visible(&nd.bbox[s ^ 1]) {
            self.node(g, nd.child[s ^ 1]);
        }
    }
    fn angle(&self, p: (i32, i32)) -> u32 {
        angle_to(self.x, self.y, p.0, p.1)
    }
    /// columns between two directions (§5.1, steps 2 to 5)
    fn columns(&self, b1: u32, b2: u32) -> Option<(i32, i32)> {
        let span = b1.wrapping_sub(b2);
        let (mut l, mut r) = (b1.wrapping_sub(self.ang), b2.wrapping_sub(self.ang));
        let e = self.x2a[0];
        let t = l.wrapping_add(e);
        if t > 2 * e {
            if t - 2 * e >= span {
                return None;
            }
            l = e;
        }
        let t = e.wrapping_sub(r);
        if t > 2 * e {
            if t - 2 * e >= span {
                return None;
            }
            r = e.wrapping_neg();
        }
        let (a, b) =
            (self.a2x[(l.wrapping_add(ANG90) >> 19) as usize & 4095], self.a2x[(r.wrapping_add(ANG90) >> 19) as usize & 4095]);
        (a != b).then_some((a, b - 1))
    }
    fn box_visible(&self, bx: &[i32; 4]) -> bool {
        let [top, bottom, left, right] = *bx;
        let (x, y) = (self.x, self.y);
        let bxp = if x <= left {
            0
        } else if x < right {
            1
        } else {
            2
        };
        let byp = if y >= top {
            0
        } else if y > bottom {
            1
        } else {
            2
        };
        let (nw, ne, sw, se) = ((left, top), (right, top), (left, bottom), (right, bottom));
        let (a, b) = match (byp, bxp) {
            (0, 0) => (ne, sw),
            (0, 1) => (ne, nw),
            (0, 2) => (se, nw),
            (1, 0) => (nw, sw),
            (1, 2) => (se, ne),
            (2, 0) => (nw, se),
            (2, 1) => (sw, se),
            (2, 2) => (sw, ne),
            _ => return true,
        };
        let (a, b) = (self.angle(a), self.angle(b));
        if a.wrapping_sub(b) >= ANG180 {
            return true;
        }
        let Some((x1, x2)) = self.columns(a, b) else { return false };
        if x1 > x2 {
            // the ends are in the wrong order: the original's test on the first closed area that reaches x2
            let c = self.closed.iter().find(|c| c.1 >= x2).unwrap();
            return !(x1 >= c.0 && x2 <= c.1);
        }
        !self.closed.iter().any(|c| c.0 <= x1 && c.1 >= x2)
    }

    // ------------------------------------------------------------ surfaces (§6.1)
    fn find_plane(&mut self, g: &Game, height: i32, pic: i32, light: i32) -> usize {
        let (height, light) = if pic == g.skyflat { (0, 0) } else { (height, light) };
        if let Some(i) = self.planes.iter().position(|p| p.height == height && p.pic == pic && p.light == light) {
            return i;
        }
        self.new_plane(height, pic, light)
    }
    fn new_plane(&mut self, height: i32, pic: i32, light: i32) -> usize {
        if self.planes.len() == 128 {
            fatal("R_FindPlane: no more visplanes");
        }
        let w = self.w as usize;
        self.planes.push(Plane { height, pic, light, minx: self.w, maxx: -1, top: vec![UNUSED; w], bottom: vec![0; w] });
        self.planes.len() - 1
    }
    fn check_plane(&mut self, i: usize, x1: i32, x2: i32) -> usize {
        let p = &self.planes[i];
        let i = if p.top[x1 as usize..=x2 as usize].iter().any(|&t| t != UNUSED) {
            let (h, pic, l) = (p.height, p.pic, p.light);
            self.new_plane(h, pic, l)
        } else {
            i
        };
        let p = &mut self.planes[i];
        p.minx = p.minx.min(x1);
        p.maxx = p.maxx.max(x2);
        i
    }

    // ------------------------------------------------------------ subsectors and walls (§5)
    fn subsector(&mut self, g: &Game, n: usize) {
        let ss = &g.l.subsectors[n];
        let f = &g.l.sectors[ss.sector];
        self.floorp = if f.floor < self.z { self.find_plane(g, f.floor, f.floorpic, f.light) } else { NOPLANE };
        self.ceilp =
            if f.ceil > self.z || f.ceilpic == g.skyflat { self.find_plane(g, f.ceil, f.ceilpic, f.light) } else { NOPLANE };
        if !self.done[ss.sector] {
            self.done[ss.sector] = true;
            self.add_sprites(g, ss.sector);
        }
        for s in ss.first..ss.first + ss.num {
            self.wall(g, s, ss.sector);
        }
        if self.areas > 32 {
            fatal("R_Subsector: solidsegs overflow");
        }
    }
    fn wall(&mut self, g: &Game, si: usize, front: usize) {
        let s = &g.l.segs[si];
        let (b1, b2) = (self.angle(s.v1), self.angle(s.v2));
        if b1.wrapping_sub(b2) >= ANG180 {
            return;
        }
        let Some((x1, x2)) = self.columns(b1, b2) else { return };
        let f = &g.l.sectors[front];
        let mut solid = true;
        if s.back >= 0 {
            let b = &g.l.sectors[s.back as usize];
            if b.ceil <= f.floor || b.floor >= f.ceil {
            } else if b.ceil != f.ceil || b.floor != f.floor {
                solid = false;
            } else {
                if b.ceilpic == f.ceilpic && b.floorpic == f.floorpic && b.light == f.light && g.l.sides[s.sidedef].mid == 0 {
                    return;
                }
                solid = false;
            }
        }
        // stretches of columns that aren't closed yet
        let mut open = vec![];
        let mut at = x1;
        for c in &self.closed {
            if c.1 < at {
                continue;
            }
            if c.0 > x2 {
                break;
            }
            if c.0 > at {
                open.push((at, c.0 - 1));
            }
            at = c.1.saturating_add(1);
        }
        if at <= x2 {
            open.push((at, x2));
        }
        for (a, b) in open {
            self.stretch(g, si, front, b1, a, b);
        }
        if solid && x1 <= x2 {
            let (lo, hi) = (x1 - 1, x2 + 1);
            let touch = |c: &(i32, i32)| c.0 <= hi && c.1 >= lo;
            let n = self.closed.iter().filter(|c| touch(c)).count() as i32;
            self.areas += if n == 0 {
                1
            } else if n == 1 {
                0
            } else {
                2 - n
            };
            let (mut a, mut b) = (x1, x2);
            for c in self.closed.iter().filter(|c| touch(c)) {
                a = a.min(c.0);
                b = b.max(c.1);
            }
            self.closed.retain(|c| !touch(c));
            let i = self.closed.partition_point(|c| c.0 < a);
            self.closed.insert(i, (a, b));
        }
    }
    fn dist(&self, p: (i32, i32)) -> i32 {
        let (dx, dy) = (p.0.wrapping_sub(self.x).wrapping_abs(), p.1.wrapping_sub(self.y).wrapping_abs());
        let (dx, dy) = if dy > dx { (dy, dx) } else { (dx, dy) };
        if dx == 0 {
            return 0;
        }
        let a = tb().atan[(fdiv(dy, dx) >> 5) as usize];
        fdiv(dx, sina(a.wrapping_add(ANG90)))
    }
    /// §5.2
    fn true_scale(&self, x: i32, n: u32, dist: i32) -> i32 {
        let a = self.x2a[x as usize];
        let gx = ANG90.wrapping_add(self.ang).wrapping_add(a).wrapping_sub(n);
        let p = fmul(self.cx << 16, sina(gx)).wrapping_mul(self.d);
        let w = fmul(dist, sina(ANG90.wrapping_add(a)));
        if w > p >> 16 {
            fdiv(p, w).clamp(256, 64 * FU)
        } else {
            64 * FU
        }
    }
    fn wall_step(&self, s: &Seg, light: i32) -> i32 {
        let e = if s.v1.1 == s.v2.1 {
            -1
        } else if s.v1.0 == s.v2.0 {
            1
        } else {
            0
        };
        self.step(light, e)
    }
    fn stretch(&mut self, g: &Game, si: usize, front: usize, b1: u32, x1: i32, x2: i32) {
        if self.segs.len() == 256 {
            return;
        }
        let s = &g.l.segs[si];
        let side = &g.l.sides[s.sidedef];
        let line = &g.l.lines[s.line];
        self.seen.push(s.line);
        let n = s.angle.wrapping_add(ANG90);
        let diff = n.wrapping_sub(b1);
        let off = (diff as i32).wrapping_abs() as u32;
        let off = off.min(ANG90);
        let hyp = self.dist(s.v1);
        let dist = fmul(hyp, sina(ANG90 - off));
        let scale1 = self.true_scale(x1, n, dist);
        let (scale2, step) = if x2 > x1 {
            let s2 = self.true_scale(x2, n, dist);
            (s2, s2.wrapping_sub(scale1) / (x2 - x1))
        } else {
            (scale1, 0)
        };
        let mut ds = DrawSeg {
            x1,
            x2,
            scale1,
            scale2,
            step,
            seg: si,
            sil: 0,
            bsil: 0,
            tsil: 0,
            top: Clip::No,
            bottom: Clip::No,
            masked: None,
        };
        let f = &g.l.sectors[front];
        let z = self.z;
        let mut top = f.ceil.wrapping_sub(z);
        let bottom = f.floor.wrapping_sub(z);
        let (mut high, mut low) = (0, 0);
        let (mut mark_f, mut mark_c);
        let (mut midt, mut topt, mut bott) = (0, 0, 0);
        let (mut midm, mut topm, mut botm) = (0, 0, 0);
        let tr = |t: i32| g.textrans[t as usize];
        let height = |t: i32| g.texheight[t as usize];
        if s.back < 0 {
            midt = tr(side.mid);
            mark_f = true;
            mark_c = true;
            midm = if line.flags & ML_DONTPEGBOTTOM != 0 { f.floor.wrapping_add(height(side.mid)).wrapping_sub(z) } else { top };
            midm = midm.wrapping_add(side.yoff);
            ds.sil = SIL_BOTTOM | SIL_TOP;
            ds.top = Clip::Fixed(self.h as i16);
            ds.bottom = Clip::Fixed(-1);
            ds.bsil = i32::MAX;
            ds.tsil = i32::MIN;
        } else {
            let b = &g.l.sectors[s.back as usize];
            if f.floor > b.floor {
                ds.sil = SIL_BOTTOM;
                ds.bsil = f.floor;
            } else if b.floor > z {
                ds.sil = SIL_BOTTOM;
                ds.bsil = i32::MAX;
            }
            if f.ceil < b.ceil {
                ds.sil |= SIL_TOP;
                ds.tsil = f.ceil;
            } else if b.ceil < z {
                ds.sil |= SIL_TOP;
                ds.tsil = i32::MIN;
            }
            let shut_c = b.ceil <= f.floor;
            let shut_f = b.floor >= f.ceil;
            if shut_c {
                ds.bottom = Clip::Fixed(-1);
                ds.bsil = i32::MAX;
                ds.sil |= SIL_BOTTOM;
            }
            if shut_f {
                ds.top = Clip::Fixed(self.h as i16);
                ds.tsil = i32::MIN;
                ds.sil |= SIL_TOP;
            }
            high = b.ceil.wrapping_sub(z);
            low = b.floor.wrapping_sub(z);
            if f.ceilpic == g.skyflat && b.ceilpic == g.skyflat {
                top = high;
            }
            mark_f = low != bottom || b.floorpic != f.floorpic || b.light != f.light;
            mark_c = high != top || b.ceilpic != f.ceilpic || b.light != f.light;
            if shut_c || shut_f {
                mark_f = true;
                mark_c = true;
            }
            if high < top {
                topt = tr(side.top);
                topm = if line.flags & ML_DONTPEGTOP != 0 { top } else { b.ceil.wrapping_add(height(side.top)).wrapping_sub(z) };
            }
            if low > bottom {
                bott = tr(side.bottom);
                botm = if line.flags & ML_DONTPEGBOTTOM != 0 { top } else { low };
            }
            topm = topm.wrapping_add(side.yoff);
            botm = botm.wrapping_add(side.yoff);
            if side.mid != 0 {
                ds.masked = Some(vec![0; (x2 - x1 + 1) as usize]);
                self.opened += (x2 - x1 + 1) as usize;
            }
        }
        let masked = ds.masked.is_some();
        let textured = midt | topt | bott != 0 || masked;
        let mut o = fmul(hyp, sina(off));
        if diff < ANG180 {
            o = o.wrapping_neg();
        }
        let o = o.wrapping_add(side.xoff).wrapping_add(s.offset);
        let center = ANG90.wrapping_add(self.ang).wrapping_sub(n);
        let q = self.wall_step(s, f.light);
        if f.floor >= z {
            mark_f = false;
        }
        if f.ceil <= z && f.ceilpic != g.skyflat {
            mark_c = false;
        }
        let cyf = (self.cy << 16) >> 4;
        let edge = |h: i32| {
            let k = h >> 4;
            (cyf.wrapping_sub(fmul(k, scale1)), fmul(step, k).wrapping_neg())
        };
        let (mut topf, tops) = edge(top);
        let (mut botf, bots) = edge(bottom);
        let (mut hif, his) = edge(high);
        let (mut lof, los) = edge(low);
        if mark_c {
            if self.ceilp == NOPLANE {
                mark_c = false;
            } else {
                self.ceilp = self.check_plane(self.ceilp, x1, x2);
            }
        }
        if mark_f {
            if self.floorp == NOPLANE {
                mark_f = false;
            } else {
                self.floorp = self.check_plane(self.floorp, x1, x2);
            }
        }
        let get = |r: &mut Render, t: i32| if t != 0 { Some(r.texture(g, t)) } else { None };
        let (midt, topt, bott) = (get(self, midt), get(self, topt), get(self, bott));
        let mut scale = scale1;
        for x in x1..=x2 {
            let i = x as usize;
            let (u, l) = (self.uclip[i] as i32, self.lclip[i] as i32);
            let yl = (topf.wrapping_add(4095) >> 12).max(u + 1);
            if mark_c {
                let b = (yl - 1).min(l - 1);
                if u + 1 <= b {
                    let p = &mut self.planes[self.ceilp];
                    p.top[i] = (u + 1) as i16;
                    p.bottom[i] = b as i16;
                }
            }
            let yh = (botf >> 12).min(l - 1);
            if mark_f {
                let t = (yh + 1).max(u + 1);
                if t <= l - 1 {
                    let p = &mut self.planes[self.floorp];
                    p.top[i] = t as i16;
                    p.bottom[i] = (l - 1) as i16;
                }
            }
            let (mut tc, mut is, mut map) = (0, 0, 0);
            if textured {
                let a = center.wrapping_add(self.x2a[i]) >> 19;
                tc = o.wrapping_sub(fmul(ftan(a as usize), dist)) >> 16;
                is = (u32::MAX / scale as u32) as i32;
                map = if self.fixed != 0 { self.fixed } else { self.scale_light(q, scale) };
            }
            if s.back < 0 {
                if let Some(t) = &midt {
                    self.wall_column(g, t, x, yl, yh, midm, is, tc, map);
                }
                self.uclip[i] = self.h as i16;
                self.lclip[i] = -1;
            } else {
                let mut u = u;
                if let Some(t) = &topt {
                    let y = (hif >> 12).min(l - 1);
                    if y >= yl {
                        self.wall_column(g, t, x, yl, y, topm, is, tc, map);
                        u = y;
                    } else {
                        u = yl - 1;
                    }
                } else if mark_c {
                    u = yl - 1;
                }
                self.uclip[i] = u as i16;
                let u = self.uclip[i] as i32;
                let mut l = l;
                if let Some(t) = &bott {
                    let y = (lof.wrapping_add(4095) >> 12).max(u + 1);
                    if y <= yh {
                        self.wall_column(g, t, x, y, yh, botm, is, tc, map);
                        l = y;
                    } else {
                        l = yh + 1;
                    }
                } else if mark_f {
                    l = yh + 1;
                }
                self.lclip[i] = l as i16;
                if let Some(m) = &mut ds.masked {
                    m[(x - x1) as usize] = tc as i16;
                }
            }
            scale = scale.wrapping_add(step);
            topf = topf.wrapping_add(tops);
            botf = botf.wrapping_add(bots);
            hif = hif.wrapping_add(his);
            lof = lof.wrapping_add(los);
        }
        let r = x1 as usize..=x2 as usize;
        if (ds.sil & SIL_TOP != 0 || masked) && ds.top.none() {
            ds.top = Clip::Rows(self.uclip[r.clone()].to_vec());
            self.opened += (x2 - x1 + 1) as usize;
        }
        if (ds.sil & SIL_BOTTOM != 0 || masked) && ds.bottom.none() {
            ds.bottom = Clip::Rows(self.lclip[r].to_vec());
            self.opened += (x2 - x1 + 1) as usize;
        }
        if masked && ds.sil & SIL_TOP == 0 {
            ds.sil |= SIL_TOP;
            ds.tsil = i32::MIN;
        }
        if masked && ds.sil & SIL_BOTTOM == 0 {
            ds.sil |= SIL_BOTTOM;
            ds.bsil = i32::MAX;
        }
        self.segs.push(ds);
    }
    #[allow(clippy::too_many_arguments)]
    fn wall_column(&mut self, g: &Game, t: &Rc<Tex>, x: i32, yl: i32, yh: i32, mid: i32, step: i32, col: i32, map: usize) {
        if yl > yh {
            return;
        }
        match t.cols[(col & t.mask) as usize] {
            Col::Patch(l, o) => {
                let b = self.lump(g, l);
                self.column(x, yl, yh, mid, step, &b, o, map);
            }
            Col::Comp(o) => self.column(x, yl, yh, mid, step, &t.comp, o, map),
        }
    }

    // ------------------------------------------------------------ floors, ceilings, sky (§6.2, §6.3)
    fn draw_planes(&mut self, g: &Game) {
        if self.opened > 20480 {
            fatal("R_DrawPlanes: opening overflow");
        }
        let bx = fdiv(cosa(self.ang.wrapping_sub(ANG90)), self.cx << 16);
        let by = fdiv(sina(self.ang.wrapping_sub(ANG90)), self.cx << 16).wrapping_neg();
        let planes = std::mem::take(&mut self.planes);
        for p in &planes {
            if p.minx > p.maxx {
                continue;
            }
            if p.pic == g.skyflat {
                let t = self.texture(g, g.textrans[self.sky as usize]);
                for x in p.minx..=p.maxx {
                    let (a, b) = (p.top[x as usize], p.bottom[x as usize]);
                    if a != UNUSED {
                        let col = self.ang.wrapping_add(self.x2a[x as usize]) >> 22;
                        self.wall_column(g, &t, x, a as i32, b as i32, 100 * FU, self.piscale >> (self.d - 1), col as i32, 0);
                    }
                }
                continue;
            }
            let flat = self.lump(g, (g.firstflat as i32 + g.flattrans.get(p.pic as usize).copied().unwrap_or(p.pic)) as usize);
            let height = p.height.wrapping_sub(self.z).wrapping_abs();
            let q = self.step(p.light, 0);
            // runs: for each row the longest unbroken series of columns
            let mut start = [0i32; 200];
            let (mut pt, mut pb) = (1i32, 0i32);
            for x in p.minx..=p.maxx + 1 {
                let (t, b) = if x <= p.maxx && p.top[x as usize] != UNUSED {
                    (p.top[x as usize] as i32, p.bottom[x as usize] as i32)
                } else {
                    (1, 0)
                };
                for y in pt..=pb {
                    if y < t || y > b {
                        self.run(&flat, y, start[y as usize], x - 1, height, q, bx, by);
                    }
                }
                for y in t..=b {
                    if y < pt || y > pb {
                        start[y as usize] = x;
                    }
                }
                (pt, pb) = (t, b);
            }
        }
        self.planes = planes;
    }
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, flat: &[u8], y: i32, x1: i32, x2: i32, height: i32, q: i32, bx: i32, by: i32) {
        let t = fmul(height, self.yslope[y as usize]);
        let l = fmul(t, self.distscale[x1 as usize]);
        let a = self.ang.wrapping_add(self.x2a[x1 as usize]);
        let px = self.x.wrapping_add(fmul(cosa(a), l));
        let py = self.y.wrapping_neg().wrapping_sub(fmul(sina(a), l));
        let pack = |a: i32, b: i32| ((a >> 6) as u32) << 16 | (b >> 6) as u32 & 0xffff;
        let mut n = pack(px, py);
        let d = pack(fmul(t, bx), fmul(t, by));
        let map = if self.fixed != 0 {
            self.fixed
        } else {
            let j = ((t as u32) >> 20).min(127) as i32;
            (60 - 4 * q - 80 / (j + 1)).clamp(0, 31) as usize
        };
        let cm = &self.colormaps[map * 256..][..256];
        let mut o = ((self.wy + y) * 320 + self.wx + x1 * self.d) as usize;
        for _ in x1..=x2 {
            let s = (n >> 26) as usize + ((n >> 10) as usize & 63) * 64;
            let c = cm[flat.get(s).copied().unwrap_or(0) as usize];
            self.scr[o] = c;
            if self.d == 2 {
                self.scr[o + 1] = c;
            }
            o += self.d as usize;
            n = n.wrapping_add(d);
        }
    }

    // ------------------------------------------------------------ objects (§8)
    fn add_sprites(&mut self, g: &Game, sec: usize) {
        let q = self.step(g.l.sectors[sec].light, 0);
        let mut t = g.l.sectors[sec].things;
        while t >= 0 {
            self.project(g, t as usize, q);
            t = g.mobjs[t as usize].snext;
        }
    }
    fn project(&mut self, g: &Game, m: usize, q: i32) {
        let m = &g.mobjs[m];
        let (ox, oy) = (m.x.wrapping_sub(self.x), m.y.wrapping_sub(self.y));
        let (c, s) = (cosa(self.ang), sina(self.ang));
        let tz = fmul(ox, c).wrapping_add(fmul(oy, s));
        if tz < 4 * FU {
            return;
        }
        let a = fdiv(self.cx << 16, tz);
        let tx = fmul(ox, s).wrapping_sub(fmul(oy, c));
        if tx.wrapping_abs() > tz << 2 {
            return;
        }
        let rot = (self.angle((m.x, m.y)).wrapping_sub(m.angle).wrapping_add(ANG45 / 2 * 9) >> 29) as usize;
        let (lump, flip) = self.sprite(m.sprite, m.frame & 0x7fff, rot);
        let b = self.lump(g, lump);
        let (w, _, lo, to) = pdim(&b);
        let cxf = self.cx << 16;
        let tx = tx.wrapping_sub(lo << 16);
        let x1 = cxf.wrapping_add(fmul(tx, a)) >> 16;
        if x1 > self.w {
            return;
        }
        let x2 = (cxf.wrapping_add(fmul(tx.wrapping_add(w << 16), a)) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        if self.vis.len() == 128 {
            return;
        }
        let gzt = m.z.wrapping_add(to << 16);
        let i = fdiv(FU, a);
        let scale = a.wrapping_mul(self.d);
        let (mut start, xi) = if flip { ((w << 16) - 1, i.wrapping_neg()) } else { (0, i) };
        if x1 < 0 {
            start = start.wrapping_add(xi.wrapping_mul(-x1));
        }
        let light = if m.flags & MF_SHADOW != 0 {
            Light::Shadow
        } else if self.fixed != 0 {
            Light::Map(self.fixed)
        } else if m.frame & 32768 != 0 {
            Light::Map(0)
        } else {
            Light::Map(self.scale_light(q, scale))
        };
        self.vis.push(Vis {
            x1: x1.max(0),
            x2: x2.min(self.w - 1),
            gx: m.x,
            gy: m.y,
            gz: m.z,
            gzt,
            startfrac: start,
            scale,
            xiscale: xi,
            texmid: gzt.wrapping_sub(self.z),
            lump,
            light,
            trans: (m.flags >> MF_TRANSSHIFT) & 3,
        });
    }
    fn draw_vis(&mut self, g: &Game, v: &Vis, up: &dyn Fn(i32) -> i16, low: &dyn Fn(i32) -> i16) {
        let b = self.lump(g, v.lump);
        let w = i16at(&b, 0);
        let step = v.xiscale.wrapping_abs() >> (self.d - 1);
        let mut f = v.startfrac;
        for x in v.x1..=v.x2 {
            let c = f >> 16;
            if c < 0 || c >= w {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let o = i32at(&b, 8 + 4 * c as usize) as usize;
            self.strips(x, &b, o, b.len(), v.texmid, v.scale, step, up(x), low(x), v.light, v.trans);
            f = f.wrapping_add(v.xiscale);
        }
    }
    /// §9.2
    fn draw_masked(&mut self, g: &Game) {
        let vis = std::mem::take(&mut self.vis);
        let mut segs = std::mem::take(&mut self.segs);
        let mut order: Vec<usize> = (0..vis.len()).collect();
        order.sort_by_key(|&i| vis[i].scale);
        for i in order {
            let v = &vis[i];
            let n = (v.x2 - v.x1 + 1).max(0) as usize;
            let mut low = vec![-2i16; n];
            let mut up = vec![-2i16; n];
            for k in (0..segs.len()).rev() {
                let ds = &segs[k];
                if ds.x1 > v.x2 || ds.x2 < v.x1 || (ds.sil == 0 && ds.masked.is_none()) {
                    continue;
                }
                let (r1, r2) = (ds.x1.max(v.x1), ds.x2.min(v.x2));
                let (lo, hi) = (ds.scale1.min(ds.scale2), ds.scale1.max(ds.scale2));
                let s = &g.l.segs[ds.seg];
                let dv = (s.v1.0, s.v1.1, s.v2.0.wrapping_sub(s.v1.0), s.v2.1.wrapping_sub(s.v1.1));
                if hi < v.scale || (lo < v.scale && node_side(v.gx, v.gy, &dv) == 0) {
                    if ds.masked.is_some() {
                        self.masked_seg(g, &mut segs[k], r1, r2);
                    }
                    continue;
                }
                let hide_b = ds.sil & SIL_BOTTOM != 0 && v.gz < ds.bsil;
                let hide_t = ds.sil & SIL_TOP != 0 && v.gzt > ds.tsil;
                for x in r1..=r2 {
                    let j = (x - v.x1) as usize;
                    if hide_b && low[j] == -2 {
                        low[j] = ds.bottom.at(x - ds.x1);
                    }
                    if hide_t && up[j] == -2 {
                        up[j] = ds.top.at(x - ds.x1);
                    }
                }
            }
            let h = self.h as i16;
            self.draw_vis(
                g,
                v,
                &|x| match up[(x - v.x1) as usize] {
                    -2 => -1,
                    u => u,
                },
                &|x| match low[(x - v.x1) as usize] {
                    -2 => h,
                    l => l,
                },
            );
        }
        for k in (0..segs.len()).rev() {
            if segs[k].masked.is_some() {
                let (a, b) = (segs[k].x1, segs[k].x2);
                self.masked_seg(g, &mut segs[k], a, b);
            }
        }
        self.weapon(g);
        self.segs = segs;
        self.vis = vis;
    }
    /// §10
    fn masked_seg(&mut self, g: &Game, ds: &mut DrawSeg, x1: i32, x2: i32) {
        let s = &g.l.segs[ds.seg];
        let side = &g.l.sides[s.sidedef];
        let (f, b) = (&g.l.sectors[s.front], &g.l.sectors[s.back as usize]);
        let t = g.textrans[side.mid as usize];
        let q = self.wall_step(s, f.light);
        let mid = if g.l.lines[s.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floor.max(b.floor).wrapping_add(g.texheight[t as usize])
        } else {
            f.ceil.min(b.ceil)
        };
        let mid = mid.wrapping_sub(self.z).wrapping_add(side.yoff);
        let tex = self.texture(g, t);
        let Some(cols) = &mut ds.masked else { return };
        for x in x1..=x2 {
            let i = (x - ds.x1) as usize;
            if cols[i] == i16::MAX {
                continue;
            }
            let col = std::mem::replace(&mut cols[i], i16::MAX) as i32;
            let scale = ds.scale1.wrapping_add((x - ds.x1).wrapping_mul(ds.step));
            let step = (u32::MAX / scale as u32) as i32;
            let map = if self.fixed != 0 { self.fixed } else { self.scale_light(q, scale) };
            let (up, low) = (ds.top.at(i as i32), ds.bottom.at(i as i32));
            match tex.cols[(col & tex.mask) as usize] {
                Col::Patch(l, o) => {
                    let b = self.lump(g, l);
                    self.strips(x, &b, o.wrapping_sub(3) & 0xffff, b.len(), mid, scale, step, up, low, Light::Map(map), 0);
                }
                Col::Comp(0) => {}
                Col::Comp(o) => self.strips(x, &tex.comp, o - 3, tex.compsize, mid, scale, step, up, low, Light::Map(map), 0),
            }
        }
    }
    /// §11
    fn weapon(&mut self, g: &Game) {
        let p = &g.players[g.displayplayer];
        let mo = &g.mobjs[p.mo as usize];
        let q = self.step(g.l.sectors[mo.sector].light, 0);
        for s in &p.psp {
            if s.state == 0 {
                continue;
            }
            let st = &g.d.states[s.state as usize];
            let (lump, flip) = self.sprite(st.sprite, st.frame & 0x7fff, 0);
            let b = self.lump(g, lump);
            let (w, _, lo, to) = pdim(&b);
            let cxf = self.cx << 16;
            let tx = s.sx.wrapping_sub(160 * FU).wrapping_sub(lo << 16);
            let x1 = cxf.wrapping_add(fmul(tx, self.pscale)) >> 16;
            if x1 > self.w {
                continue;
            }
            let x2 = (cxf.wrapping_add(fmul(tx.wrapping_add(w << 16), self.pscale)) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let scale = self.pscale << (self.d - 1);
            let (mut start, xi) = if flip { ((w << 16) - 1, -self.piscale) } else { (0, self.piscale) };
            if x1 < 0 {
                start = start.wrapping_add(xi.wrapping_mul(-x1));
            }
            let inv = p.powers[PW_INVIS];
            let light = if inv > 128 || inv & 8 != 0 {
                Light::Shadow
            } else if self.fixed != 0 {
                Light::Map(self.fixed)
            } else if st.frame & 32768 != 0 {
                Light::Map(0)
            } else {
                Light::Map((60 - 4 * q - 160 * 47 / self.vw).clamp(0, 31) as usize)
            };
            let v = Vis {
                x1: x1.max(0),
                x2: x2.min(self.w - 1),
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac: start,
                scale,
                xiscale: xi,
                texmid: (100 * FU + FU / 2).wrapping_sub(s.sy.wrapping_sub(to << 16)),
                lump,
                light,
                trans: 0,
            };
            let h = self.h as i16;
            self.draw_vis(g, &v, &|_| -1, &|_| h);
        }
    }
}
