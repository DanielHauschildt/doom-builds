// The 3D view (chapter 09): a column/span renderer that draws into the 320x200 screen.
use crate::fixed::*;
use crate::game::*;
use crate::tables::FINETANGENT;
use crate::wad::{rd_i16, rd_i32, Wad};
#[allow(unused_imports)]
use crate::maputl;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXVISPLANES: usize = 128;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const LIGHTLEVELS: i32 = 16;
const LIGHTSEGSHIFT: i32 = 4;
const MAXLIGHTSCALE: i32 = 48;
const LIGHTSCALESHIFT: i32 = 12;
const MAXLIGHTZ: i32 = 128;
const LIGHTZSHIFT: i32 = 20;
const NUMCOLORMAPS: i32 = 32;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MINZ: Fixed = 4 * FRACUNIT;
const MAXINT: i32 = i32::MAX;
const MININT: i32 = i32::MIN;
const MAXSHORT: i16 = 0x7fff;

pub const FUZZTABLE: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// A readable place in memory: bytes past the end read as 0.
#[derive(Clone, Copy)]
pub struct Src<'a> {
    pub data: &'a [u8],
    pub off: isize,
}
impl<'a> Src<'a> {
    #[inline]
    pub fn get(&self, i: isize) -> u8 {
        let p = self.off + i;
        if p < 0 {
            return 0;
        }
        *self.data.get(p as usize).unwrap_or(&0)
    }
}

pub struct Texture {
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub collump: Vec<i32>,
    pub colofs: Vec<u16>,
    pub composite: Vec<u8>,
    pub composite_size: usize,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: i32, // -1 unset, 0 no, 1 yes
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Clone)]
struct Visplane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    top: Vec<u16>,    // index x+1 (pad on both sides)
    bottom: Vec<u16>, // index x+1
}

#[derive(Clone, Copy)]
struct DrawSeg {
    curline: usize,
    x1: i32,
    x2: i32,
    scale1: Fixed,
    scale2: Fixed,
    scalestep: Fixed,
    silhouette: i32,
    bsilheight: Fixed,
    tsilheight: Fixed,
    sprtopclip: Clip,
    sprbottomclip: Clip,
    maskedtexturecol: Option<isize>, // index into openings, offset by -x
}

#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    ScreenHeight,
    NegOne,
    Open(isize), // index into openings, add x
}

#[derive(Clone, Copy)]
struct VisSprite {
    x1: i32,
    x2: i32,
    gx: Fixed,
    gy: Fixed,
    gz: Fixed,
    gzt: Fixed,
    startfrac: Fixed,
    scale: Fixed,
    xiscale: Fixed,
    texturemid: Fixed,
    patch: i32,
    colormap: Option<i32>, // index of light table *256; None = shadow
    mobjflags: i32,
}

#[derive(Clone, Copy)]
struct ClipRange {
    first: i32,
    last: i32,
}

pub struct Renderer {
    pub screen: Vec<u8>,
    pub palette: Vec<u8>,
    pub colormaps: Vec<u8>,
    pub translation: Vec<u8>,
    pub textures: std::rc::Rc<Vec<Texture>>,
    pub sprites: Vec<SpriteDef>,
    pub firstspritelump: usize,
    pub spritewidth: Vec<Fixed>,
    pub spriteoffset: Vec<Fixed>,
    pub spritetopoffset: Vec<Fixed>,
    pub flat_lumps: Vec<usize>,
    pub fuzzpos: usize,
    // view
    pub setblocks: i32,
    pub detailshift: i32,
    pub viewwidth: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: Vec<[i32; 48]>,
    zlight: Vec<[i32; 128]>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    // frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<i32>,
    solidsegs: Vec<ClipRange>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    visplanes: Vec<Visplane>,
    openings: Vec<i16>,
    lastopening: usize,
    floorclip: Vec<i16>,
    ceilingclip: Vec<i16>,
    vissprites: Vec<VisSprite>,
    basexscale: Fixed,
    baseyscale: Fixed,
    validcount: i32,
    // current subsector / seg state
    frontsector: usize,
    backsector: Option<usize>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    curline: usize,
    rw_angle1: Angle,
    spanstart: Vec<i32>,
    pub viewactive_drawn: bool,
    sector_marks: Vec<i32>,
}

fn patch_width(d: &[u8]) -> i32 { if d.len() >= 2 { rd_i16(d, 0) } else { 0 } }

impl Renderer {
    pub fn new(wad: &Wad, textures: &[crate::textures::TextureDef], game_firstflat: usize, numflats: usize) -> Renderer {
        let palette = wad.lump_by_name("PLAYPAL").to_vec();
        let colormaps = wad.lump_by_name("COLORMAP").to_vec();
        let mut translation = vec![0u8; 256 * 3];
        for i in 0..256usize {
            if (0x70..=0x7f).contains(&i) {
                translation[i] = (0x60 + (i & 0xf)) as u8;
                translation[i + 256] = (0x40 + (i & 0xf)) as u8;
                translation[i + 512] = (0x20 + (i & 0xf)) as u8;
            } else {
                translation[i] = i as u8;
                translation[i + 256] = i as u8;
                translation[i + 512] = i as u8;
            }
        }
        let mut r = Renderer {
            screen: vec![0; SCREENWIDTH * SCREENHEIGHT],
            palette,
            colormaps,
            translation,
            textures: std::rc::Rc::new(Vec::new()),
            sprites: Vec::new(),
            firstspritelump: 0,
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            flat_lumps: (0..numflats + 1).map(|i| game_firstflat + i).collect(),
            fuzzpos: 0,
            setblocks: 9,
            detailshift: 0,
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewangletox: vec![0; FINEANGLES / 2],
            xtoviewangle: vec![0; SCREENWIDTH + 1],
            clipangle: 0,
            yslope: vec![0; SCREENHEIGHT],
            distscale: vec![0; SCREENWIDTH],
            scalelight: vec![[0; 48]; 16],
            zlight: vec![[0; 128]; 16],
            pspritescale: 0,
            pspriteiscale: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            solidsegs: vec![ClipRange { first: 0, last: 0 }; 64],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            visplanes: Vec::with_capacity(MAXVISPLANES),
            openings: vec![0; MAXOPENINGS],
            lastopening: 0,
            floorclip: vec![0; SCREENWIDTH],
            ceilingclip: vec![0; SCREENWIDTH],
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            basexscale: 0,
            baseyscale: 0,
            validcount: 1,
            frontsector: 0,
            backsector: None,
            floorplane: None,
            ceilingplane: None,
            curline: 0,
            rw_angle1: 0,
            spanstart: vec![0; SCREENHEIGHT],
            viewactive_drawn: false,
            sector_marks: Vec::new(),
        };
        r.init_textures(wad, textures);
        r.init_sprites(wad);
        r.init_light_tables();
        r.set_view_size(9, 0);
        r
    }

    fn init_textures(&mut self, wad: &Wad, defs: &[crate::textures::TextureDef]) {
        let mut texs = Vec::new();
        for t in defs {
            let mut j = 1;
            while j * 2 <= t.width {
                j <<= 1;
            }
            let w = t.width.max(0) as usize;
            let mut collump = vec![0i32; w];
            let mut colofs = vec![0u16; w];
            let mut patchcount = vec![0u8; w];
            for p in &t.patches {
                let Some(pl) = p.patch else { continue };
                let rp = wad.lump(pl);
                let x1 = p.originx;
                let x2 = x1 + patch_width(rp);
                let mut x = if x1 < 0 { 0 } else { x1 };
                let x2 = x2.min(t.width);
                while x < x2 {
                    patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                    collump[x as usize] = pl as i32;
                    let co = 8 + 4 * (x - x1) as usize;
                    let ofs = if co + 4 <= rp.len() { rd_i32(rp, co) } else { 0 };
                    colofs[x as usize] = (ofs.wrapping_add(3)) as u16;
                    x += 1;
                }
            }
            let mut size: usize = 0;
            for x in 0..w {
                if patchcount[x] == 0 {
                    eprintln!("R_GenerateLookup: column without a patch ({})", crate::wad::name_str(&t.name));
                    break;
                }
                if patchcount[x] > 1 {
                    collump[x] = -1;
                    colofs[x] = size as u16;
                    if size as i64 > 0x10000 - t.height as i64 {
                        crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", crate::wad::name_str(&t.name)));
                    }
                    size += t.height.max(0) as usize;
                }
            }
            // composite
            let n = (size + 7) & !7;
            let mut comp = vec![0u8; n + 24];
            for p in &t.patches {
                let Some(pl) = p.patch else { continue };
                let rp = wad.lump(pl);
                let x1 = p.originx;
                let x2 = (x1 + patch_width(rp)).min(t.width);
                let mut x = if x1 < 0 { 0 } else { x1 };
                while x < x2 {
                    if collump[x as usize] >= 0 {
                        x += 1;
                        continue;
                    }
                    let co = 8 + 4 * (x - x1) as usize;
                    let mut pc = if co + 4 <= rp.len() { rd_i32(rp, co) as usize } else { rp.len() };
                    let base = colofs[x as usize] as usize;
                    loop {
                        let Some(&td) = rp.get(pc) else { break };
                        if td == 0xff {
                            break;
                        }
                        let len = *rp.get(pc + 1).unwrap_or(&0) as i32;
                        let mut count = len;
                        let mut position = p.originy + td as i32;
                        let mut src = pc + 3;
                        if position < 0 {
                            count += position;
                            position = 0;
                            let _ = &mut src;
                        }
                        if position + count > t.height {
                            count = t.height - position;
                        }
                        if count > 0 {
                            for k in 0..count as usize {
                                let b = *rp.get(src + k).unwrap_or(&0);
                                if base + position as usize + k < comp.len() {
                                    comp[base + position as usize + k] = b;
                                }
                            }
                        }
                        pc += len as usize + 4;
                    }
                    x += 1;
                }
            }
            let nv = (n as u32 + 40).to_le_bytes();
            comp[n..n + 4].copy_from_slice(&nv);
            comp[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
            comp[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            texs.push(Texture { width: t.width, height: t.height, widthmask: j - 1, collump, colofs, composite: comp, composite_size: size });
        }
        self.textures = std::rc::Rc::new(texs);
    }

    fn init_sprites(&mut self, wad: &Wad) {
        let start = wad.get_num("S_START") + 1;
        let end = wad.get_num("S_END");
        self.firstspritelump = start;
        for l in start..end {
            let d = wad.lump(l);
            if d.len() >= 8 {
                self.spritewidth.push(rd_i16(d, 0) << FRACBITS);
                self.spriteoffset.push(rd_i16(d, 4) << FRACBITS);
                self.spritetopoffset.push(rd_i16(d, 6) << FRACBITS);
            } else {
                self.spritewidth.push(0);
                self.spriteoffset.push(0);
                self.spritetopoffset.push(0);
            }
        }
        let modified = wad.files.len() > 1;
        for name in crate::tables::SPRNAMES.iter() {
            let nb = name.as_bytes();
            let mut frames: Vec<SpriteFrame> = vec![SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe: i32 = -1;
            for l in start..end {
                let ln = wad.lumps[l].name;
                if ln[0..4].eq_ignore_ascii_case(&nb[0..4]) {
                    let frame = ln[4] as i32 - b'A' as i32;
                    let rotation = ln[5] as i32 - b'0' as i32;
                    let patched = if modified { wad.check_num8(&ln).unwrap_or(l) } else { l };
                    install(&mut frames, &mut maxframe, patched as i32 - start as i32, frame, rotation, false, name);
                    if ln[6] != 0 {
                        let frame = ln[6] as i32 - b'A' as i32;
                        let rotation = ln[7] as i32 - b'0' as i32;
                        install(&mut frames, &mut maxframe, l as i32 - start as i32, frame, rotation, true, name);
                    }
                }
            }
            if maxframe == -1 {
                self.sprites.push(SpriteDef { frames: vec![] });
                continue;
            }
            maxframe += 1;
            for f in 0..maxframe as usize {
                match frames[f].rotate {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, (f as u8 + b'A') as char)),
                    0 => {}
                    _ => {
                        for r in 0..8 {
                            if frames[f].lump[r] == -1 {
                                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", name, (f as u8 + b'A') as char));
                            }
                        }
                    }
                }
            }
            frames.truncate(maxframe as usize);
            self.sprites.push(SpriteDef { frames });
        }
    }

    fn init_light_tables(&mut self) {
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS;
            for j in 0..MAXLIGHTZ {
                let mut scale = fixed_div((SCREENWIDTH as i32 / 2) * FRACUNIT, (j + 1) << LIGHTZSHIFT);
                scale >>= LIGHTSCALESHIFT;
                let level = (startmap - scale / 2).clamp(0, NUMCOLORMAPS - 1);
                self.zlight[i as usize][j as usize] = level;
            }
        }
    }

    /// R_ExecuteSetViewSize
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setblocks = blocks;
        self.detailshift = detail;
        if blocks == 11 {
            self.scaledviewwidth = SCREENWIDTH as i32;
            self.viewheight = SCREENHEIGHT as i32;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.viewwidth = self.scaledviewwidth >> detail;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        self.viewwindowx = (SCREENWIDTH as i32 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SCREENWIDTH as i32 { 0 } else { (SCREENHEIGHT as i32 - 32 - self.viewheight) >> 1 };
        // texture mapping
        let focallength = fixed_div(self.centerxfrac, FINETANGENT[FINEANGLES / 4 + 2048 / 2]);
        for i in 0..FINEANGLES / 2 {
            let mut t;
            let ft = FINETANGENT[i];
            if ft > FRACUNIT * 2 {
                t = -1;
            } else if ft < -FRACUNIT * 2 {
                t = self.viewwidth + 1;
            } else {
                t = fixed_mul(ft, focallength);
                t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                if t < -1 {
                    t = -1;
                } else if t > self.viewwidth + 1 {
                    t = self.viewwidth + 1;
                }
            }
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..FINEANGLES / 2 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / SCREENWIDTH as i32;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / self.viewwidth;
        for i in 0..self.viewheight {
            let dy = ((i - self.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << detail) / 2 * FRACUNIT, dy);
        }
        for i in 0..self.viewwidth {
            let cosadj = finecosine(fine(self.xtoviewangle[i as usize])).abs();
            self.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS;
            for j in 0..MAXLIGHTSCALE {
                let level = startmap - j * SCREENWIDTH as i32 / (self.viewwidth << detail) / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, NUMCOLORMAPS - 1);
            }
        }
    }

    // ---------- columns ----------
    fn get_column<'a>(texs: &'a [Texture], wad: &'a Wad, tex: i32, col: i32) -> (Src<'a>, bool, usize) {
        let t = &texs[tex as usize];
        let col = (col & t.widthmask) as usize;
        if col >= t.collump.len() {
            return (Src { data: &t.composite, off: 0 }, true, 0);
        }
        let lump = t.collump[col];
        let ofs = t.colofs[col] as isize;
        if lump > 0 {
            (Src { data: wad.lump(lump as usize), off: ofs }, false, ofs as usize)
        } else {
            (Src { data: &t.composite, off: ofs }, true, ofs as usize)
        }
    }

    fn check_range(&self, yl: i32, yh: i32, x: i32) {
        let sx = self.viewwindowx + (x << self.detailshift);
        if yl < 0 || yh >= SCREENHEIGHT as i32 || (yl <= yh && (sx < 0 || sx >= SCREENWIDTH as i32)) {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
    }

    /// R_DrawColumn (and low detail)
    fn draw_column(&mut self, x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, src: Src, cmap: usize) {
        let count = yh - yl;
        if count < 0 {
            return;
        }
        self.check_range(yl, yh, x);
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let d = self.detailshift;
        let sx = (self.viewwindowx + (x << d)) as usize;
        for y in yl..=yh {
            let c = self.colormaps[cmap + src.get(((frac >> FRACBITS) & 127) as isize) as usize];
            let o = (self.viewwindowy + y) as usize * SCREENWIDTH + sx;
            self.screen[o] = c;
            if d == 1 {
                self.screen[o + 1] = c;
            }
            frac = frac.wrapping_add(iscale);
        }
    }

    fn draw_translated_column(&mut self, x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, src: Src, cmap: usize, trans: usize) {
        let count = yh - yl;
        if count < 0 {
            return;
        }
        self.check_range(yl, yh, x);
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let d = self.detailshift;
        let sx = (self.viewwindowx + (x << d)) as usize;
        for y in yl..=yh {
            let p = src.get((frac >> FRACBITS) as isize);
            let c = self.colormaps[cmap + self.translation[trans + p as usize] as usize];
            let o = (self.viewwindowy + y) as usize * SCREENWIDTH + sx;
            self.screen[o] = c;
            if d == 1 {
                self.screen[o + 1] = c;
            }
            frac = frac.wrapping_add(iscale);
        }
    }

    fn draw_fuzz_column(&mut self, x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        let count = yh - yl;
        if count < 0 {
            return;
        }
        self.check_range(yl, yh, x);
        let d = self.detailshift;
        let sx = (self.viewwindowx + (x << d)) as usize;
        for y in yl..=yh {
            let o = (self.viewwindowy + y) as usize * SCREENWIDTH + sx;
            let f = FUZZTABLE[self.fuzzpos] * SCREENWIDTH as i32;
            let src = (o as i32 + f) as usize;
            self.screen[o] = self.colormaps[6 * 256 + self.screen[src] as usize];
            if d == 1 {
                let src2 = (o as i32 + 1 + f) as usize;
                self.screen[o + 1] = self.colormaps[6 * 256 + self.screen[src2] as usize];
            }
            self.fuzzpos += 1;
            if self.fuzzpos == 50 {
                self.fuzzpos = 0;
            }
        }
    }

    fn draw_span(&mut self, y: i32, x1: i32, x2: i32, xfrac: Fixed, yfrac: Fixed, xstep: Fixed, ystep: Fixed, flat: &[u8], cmap: usize) {
        let mut position: u32 = (((xfrac as u32) << 10) & 0xffff0000) | (((yfrac >> 6) as u32) & 0x0000ffff);
        let step: u32 = (((xstep as u32) << 10) & 0xffff0000) | (((ystep >> 6) as u32) & 0x0000ffff);
        let d = self.detailshift;
        let row = (self.viewwindowy + y) as usize * SCREENWIDTH;
        for x in x1..=x2 {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            let c = self.colormaps[cmap + *flat.get(spot).unwrap_or(&0) as usize];
            let sx = (self.viewwindowx + (x << d)) as usize;
            self.screen[row + sx] = c;
            if d == 1 {
                self.screen[row + sx + 1] = c;
            }
            position = position.wrapping_add(step);
        }
    }

    // ---------- the frame ----------
    pub fn render_player_view(&mut self, g: &mut Game, wad_ptr: *const Wad) {
        let wad: &Wad = unsafe { &*wad_ptr };
        let p = g.displayplayer;
        let Some(mo) = g.players[p].mo else { return };
        self.viewx = g.mobjs[mo].x;
        self.viewy = g.mobjs[mo].y;
        self.viewangle = g.mobjs[mo].angle.wrapping_add(view_angle_offset());
        self.extralight = g.players[p].extralight;
        self.viewz = g.players[p].viewz;
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcolormap = if g.players[p].fixedcolormap != 0 { Some(g.players[p].fixedcolormap * 256) } else { None };
        self.validcount += 1;
        // clear clip segs
        self.solidsegs[0] = ClipRange { first: -0x7fffffff, last: -1 };
        self.solidsegs[1] = ClipRange { first: self.viewwidth, last: 0x7fffffff };
        self.newend = 2;
        self.drawsegs.clear();
        // clear planes
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.visplanes.clear();
        self.lastopening = 0;
        let angle = fine(self.viewangle.wrapping_sub(ANG90));
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();
        let nn = g.lvl.nodes.len();
        if nn == 0 {
            self.subsector(g, wad, 0);
        } else {
            self.render_bsp_node(g, wad, (nn - 1) as u16);
        }
        if self.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(g, wad);
        self.draw_masked(g, wad);
    }

    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle { point_to_angle2(self.viewx, self.viewy, x, y) }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 {
            return 0;
        }
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let idx = (fixed_div(dy, dx) >> 5) as usize;
        let angle = crate::tables::TANTOANGLE[idx.min(2048)].wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    fn render_bsp_node(&mut self, g: &mut Game, wad: &Wad, bspnum: u16) {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                self.subsector(g, wad, 0);
            } else {
                self.subsector(g, wad, (bspnum & !NF_SUBSECTOR) as usize);
            }
            return;
        }
        let bsp = g.lvl.nodes[bspnum as usize];
        let side = crate::maputl::point_on_node_side(self.viewx, self.viewy, &bsp);
        self.render_bsp_node(g, wad, bsp.children[side]);
        if self.check_bbox(&bsp.bbox[side ^ 1]) {
            self.render_bsp_node(g, wad, bsp.children[side ^ 1]);
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0]];
        let boxx = if self.viewx <= b[BOXLEFT] {
            0
        } else if self.viewx < b[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= b[BOXTOP] {
            0
        } else if self.viewy > b[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECK[boxpos];
        let (x1, y1, x2, y2) = (b[c[0]], b[c[1]], b[c[2]], b[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = ca.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.viewangletox[a1];
        let mut sx2 = self.viewangletox[a2];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].last < sx2 {
            s += 1;
        }
        if sx1 >= self.solidsegs[s].first && sx2 <= self.solidsegs[s].last {
            return false;
        }
        true
    }

    fn find_plane(&mut self, g: &Game, mut height: Fixed, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == g.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for (i, p) in self.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        if self.visplanes.len() == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        self.visplanes.push(Visplane { height, picnum, lightlevel, minx: SCREENWIDTH as i32, maxx: -1, top: vec![0xff; SCREENWIDTH + 2], bottom: vec![0; SCREENWIDTH + 2] });
        self.visplanes.len() - 1
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        if self.visplanes.len() == MAXVISPLANES {
            crate::fatal("R_CheckPlane: no more visplanes");
        }
        let (h, pic, light) = (p.height, p.picnum, p.lightlevel);
        self.visplanes.push(Visplane { height: h, picnum: pic, lightlevel: light, minx: start, maxx: stop, top: vec![0xff; SCREENWIDTH + 2], bottom: vec![0; SCREENWIDTH + 2] });
        self.visplanes.len() - 1
    }

    fn subsector(&mut self, g: &mut Game, wad: &Wad, num: usize) {
        let sub = g.lvl.subsectors[num];
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &g.lvl.sectors[fs];
        let (fh, ch, fp, cp, ll) = (sec.floorheight, sec.ceilingheight, sec.floorpic, sec.ceilingpic, sec.lightlevel);
        self.floorplane = if fh < self.viewz { Some(self.find_plane(g, fh, fp, ll)) } else { None };
        self.ceilingplane = if ch > self.viewz || cp == g.skyflatnum { Some(self.find_plane(g, ch, cp, ll)) } else { None };
        self.add_sprites(g, fs);
        for i in 0..sub.numlines {
            self.add_line(g, wad, sub.firstline + i);
        }
        if self.newend > 32 {
            crate::fatal(&format!("R_Subsector: solidsegs overflow ({})", self.newend));
        }
    }

    fn add_line(&mut self, g: &mut Game, wad: &Wad, segi: usize) {
        self.curline = segi;
        let seg = g.lvl.segs[segi];
        let mut angle1 = self.point_to_angle(seg.v1.x, seg.v1.y);
        let mut angle2 = self.point_to_angle(seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = ca.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.viewangletox[a1];
        let x2 = self.viewangletox[a2];
        if x1 == x2 {
            return;
        }
        self.backsector = seg.backsector;
        let front = &g.lvl.sectors[self.frontsector];
        match seg.backsector {
            None => {
                self.clip_solid(g, wad, x1, x2 - 1);
            }
            Some(b) => {
                let back = &g.lvl.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.clip_solid(g, wad, x1, x2 - 1);
                    return;
                }
                if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    self.clip_pass(g, wad, x1, x2 - 1);
                    return;
                }
                if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel && g.lvl.sides[seg.sidedef].midtexture == 0 {
                    return;
                }
                self.clip_pass(g, wad, x1, x2 - 1);
            }
        }
    }

    fn clip_solid(&mut self, g: &mut Game, wad: &Wad, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(g, wad, first, last);
                if self.newend + 1 >= self.solidsegs.len() {
                    self.solidsegs.push(ClipRange { first: 0, last: 0 });
                }
                let mut next = self.newend;
                self.newend += 1;
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(g, wad, first, sf - 1);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].first - 1 {
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(g, wad, a, b);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].last + 1;
            self.store_wall_range(g, wad, a, last);
            self.solidsegs[start].last = last;
        }
        if next == start {
            return;
        }
        let mut s = start;
        while next != self.newend {
            next += 1;
            s += 1;
            if next < self.solidsegs.len() && s < self.solidsegs.len() {
                self.solidsegs[s] = self.solidsegs[next];
            }
        }
        // Original mistake (§15): one entry more than the true number of closed areas remains,
        // so merging n areas changes the counter by 2 - n. The extra entry lies after the
        // right-hand sentinel and is never looked at.
        self.newend = s + 1;
        while self.newend + 1 >= self.solidsegs.len() {
            self.solidsegs.push(ClipRange { first: 0, last: 0 });
        }
    }

    fn clip_pass(&mut self, g: &mut Game, wad: &Wad, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(g, wad, first, last);
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(g, wad, first, sf - 1);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(g, wad, a, b);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(g, wad, a, last);
    }

    fn scale_from_global_angle(&self, visangle: Angle, normalangle: Angle, distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb).wrapping_shl(self.detailshift as u32);
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn store_wall_range(&mut self, g: &mut Game, wad: &Wad, start: i32, stop: i32) {
        let texs = self.textures.clone();
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        if start > stop {
            return;
        }
        let seg = g.lvl.segs[self.curline];
        let side = g.lvl.sides[seg.sidedef];
        let li = seg.linedef;
        g.lvl.lines[li].flags |= ML_MAPPED;
        let lineflags = g.lvl.lines[li].flags;
        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = finesine(fine(distangle));
        let rw_distance = fixed_mul(hyp, sineval);
        let mut ds = DrawSeg {
            curline: self.curline,
            x1: start,
            x2: stop,
            scale1: 0,
            scale2: 0,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: None,
        };
        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), rw_normalangle, rw_distance);
        ds.scale1 = rw_scale;
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), rw_normalangle, rw_distance);
            rw_scalestep = (ds.scale2.wrapping_sub(rw_scale)) / (stop - start);
            ds.scalestep = rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let front = g.lvl.sectors[self.frontsector].clone();
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let markfloor;
        let markceiling;
        let mut maskedcol: Option<isize> = None;
        let tt = |t: i32| -> i32 { g.texturetranslation.get(t as usize).copied().unwrap_or(t) };
        let th = |t: i32| -> Fixed { g.texture_heights.get(t as usize).copied().unwrap_or(0) };
        let mut mf;
        let mut mc;
        match self.backsector {
            None => {
                midtexture = tt(side.midtexture);
                mf = true;
                mc = true;
                if lineflags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(th(side.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(b) => {
                let back = g.lvl.sectors[b].clone();
                ds.silhouette = 0;
                if front.floorheight > back.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = front.floorheight;
                } else if back.floorheight > self.viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = MAXINT;
                }
                if front.ceilingheight < back.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = front.ceilingheight;
                } else if back.ceilingheight < self.viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = MININT;
                }
                if back.ceilingheight <= front.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = MAXINT;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::ScreenHeight;
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == g.skyflatnum && back.ceilingpic == g.skyflatnum {
                    worldtop = worldhigh;
                }
                mf = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                mc = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    mc = true;
                    mf = true;
                }
                if worldhigh < worldtop {
                    toptexture = tt(side.toptexture);
                    if lineflags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(th(side.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = tt(side.bottomtexture);
                    if lineflags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    maskedtexture = true;
                    let mc_idx = self.lastopening as isize - start as isize;
                    maskedcol = Some(mc_idx);
                    ds.maskedtexturecol = Some(mc_idx);
                    self.lastopening += (rw_stopx - start) as usize;
                }
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut walllights = 0usize;
        if segtextured {
            let mut oa = rw_normalangle.wrapping_sub(self.rw_angle1);
            if oa > ANG180 {
                oa = oa.wrapping_neg();
            }
            if oa > ANG90 {
                oa = ANG90;
            }
            let sv = finesine(fine(oa));
            rw_offset = fixed_mul(hyp, sv);
            if rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            if self.fixedcolormap.is_none() {
                let mut lightnum = (front.lightlevel >> LIGHTSEGSHIFT) + self.extralight;
                if seg.v1.y == seg.v2.y {
                    lightnum -= 1;
                } else if seg.v1.x == seg.v2.x {
                    lightnum += 1;
                }
                walllights = lightnum.clamp(0, LIGHTLEVELS - 1) as usize;
            }
        }
        if front.floorheight >= self.viewz {
            mf = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != g.skyflatnum {
            mc = false;
        }
        markfloor = mf;
        markceiling = mc;
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, rw_scale));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, rw_scale));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if self.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, rw_scale));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, rw_scale));
                pixlowstep = fixed_mul(rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, start, rw_stopx - 1));
            }
        }
        if markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, start, rw_stopx - 1));
            }
        }
        // R_RenderSegLoop
        let vh = self.viewheight;
        for rw_x in start..rw_stopx {
            let xi = rw_x as usize;
            let mut yl = (topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < self.ceilingclip[xi] as i32 + 1 {
                yl = self.ceilingclip[xi] as i32 + 1;
            }
            if markceiling {
                let top = self.ceilingclip[xi] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[xi] as i32 {
                    bottom = self.floorclip[xi] as i32 - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[xi + 1] = top as u16;
                        self.visplanes[cp].bottom[xi + 1] = bottom as u16;
                    }
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= self.floorclip[xi] as i32 {
                yh = self.floorclip[xi] as i32 - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[xi] as i32 - 1;
                if top <= self.ceilingclip[xi] as i32 {
                    top = self.ceilingclip[xi] as i32 + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[xi + 1] = top as u16;
                        self.visplanes[fp].bottom[xi + 1] = bottom as u16;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0usize;
            let mut iscale = 0;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xi]) >> ANGLETOFINESHIFT) as i32;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent_ext(angle), rw_distance));
                texturecolumn >>= FRACBITS;
                let mut index = rw_scale >> LIGHTSCALESHIFT;
                if index >= MAXLIGHTSCALE {
                    index = MAXLIGHTSCALE - 1;
                }
                if index < 0 {
                    index = (rw_scale as u32 >> LIGHTSCALESHIFT).min(47) as i32;
                }
                cmap = match self.fixedcolormap {
                    Some(f) => f as usize,
                    None => self.scalelight[walllights][index as usize] as usize * 256,
                };
                iscale = (0xffffffffu32 / (rw_scale as u32).max(1)) as i32;
            }
            if midtexture != 0 {
                let (src, _, _) = Self::get_column(&texs, wad, midtexture, texturecolumn);
                self.draw_column(rw_x, yl, yh, iscale, rw_midtexturemid, src, cmap);
                self.ceilingclip[xi] = vh as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[xi] as i32 {
                        mid = self.floorclip[xi] as i32 - 1;
                    }
                    if mid >= yl {
                        let (src, _, _) = Self::get_column(&texs, wad, toptexture, texturecolumn);
                        self.draw_column(rw_x, yl, mid, iscale, rw_toptexturemid, src, cmap);
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= self.ceilingclip[xi] as i32 {
                        mid = self.ceilingclip[xi] as i32 + 1;
                    }
                    if mid <= yh {
                        let (src, _, _) = Self::get_column(&texs, wad, bottomtexture, texturecolumn);
                        self.draw_column(rw_x, mid, yh, iscale, rw_bottomtexturemid, src, cmap);
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if maskedtexture {
                    let idx = maskedcol.unwrap() + rw_x as isize;
                    if (idx as usize) < self.openings.len() {
                        self.openings[idx as usize] = texturecolumn as i16;
                    }
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }
        let n = (rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            let lo = self.lastopening;
            for k in 0..n {
                if lo + k < self.openings.len() {
                    self.openings[lo + k] = self.ceilingclip[start as usize + k];
                }
            }
            ds.sprtopclip = Clip::Open(lo as isize - start as isize);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            let lo = self.lastopening;
            for k in 0..n {
                if lo + k < self.openings.len() {
                    self.openings[lo + k] = self.floorclip[start as usize + k];
                }
            }
            ds.sprbottomclip = Clip::Open(lo as isize - start as isize);
            self.lastopening += n;
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        let _ = walllights;
        self.drawsegs.push(ds);
    }

    fn clip_value(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::None => -2,
            Clip::ScreenHeight => self.viewheight,
            Clip::NegOne => -1,
            Clip::Open(o) => {
                let i = o + x as isize;
                if i >= 0 && (i as usize) < self.openings.len() {
                    self.openings[i as usize] as i32
                } else {
                    0
                }
            }
        }
    }

    // ---------- planes ----------
    fn draw_planes(&mut self, g: &Game, wad: &Wad) {
        let texs = self.textures.clone();
        for pi in 0..self.visplanes.len() {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.visplanes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx {
                continue;
            }
            if picnum == g.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                let tex = g.skytexture;
                for x in minx..=maxx {
                    let yl = self.visplanes[pi].top[(x + 1) as usize] as i32;
                    let yh = self.visplanes[pi].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22) as i32;
                        let (src, _, _) = Self::get_column(&texs, wad, tex, angle);
                        let src = Src { data: src.data, off: src.off };
                        self.draw_column(x, yl, yh, iscale, 100 * FRACUNIT, src, 0);
                    }
                }
                continue;
            }
            let flatnum = g.flattranslation.get(picnum as usize).copied().unwrap_or(picnum);
            let lump = (g.firstflat as i64 + flatnum as i64).max(0) as usize;
            let flat: Vec<u8> = if lump < wad.num_lumps() { wad.lump(lump).to_vec() } else { vec![0; 4096] };
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS - 1) as usize;
            self.visplanes[pi].top[(maxx + 2) as usize] = 0xff;
            self.visplanes[pi].top[minx as usize] = 0xff;
            let stop = maxx + 1;
            for x in minx..=stop {
                let t1 = self.visplanes[pi].top[x as usize] as i32;
                let b1 = self.visplanes[pi].bottom[x as usize] as i32;
                let t2 = self.visplanes[pi].top[(x + 1) as usize] as i32;
                let b2 = self.visplanes[pi].bottom[(x + 1) as usize] as i32;
                self.make_spans(x, t1, b1, t2, b2, planeheight, light, &flat);
            }
        }
    }

    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, planeheight: Fixed, light: usize, flat: &[u8]) {
        while t1 < t2 && t1 <= b1 {
            let s = self.spanstart[t1 as usize];
            self.map_plane(t1, s, x - 1, planeheight, light, flat);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.spanstart[b1 as usize];
            self.map_plane(b1, s, x - 1, planeheight, light, flat);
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

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32, planeheight: Fixed, light: usize, flat: &[u8]) {
        if x2 < x1 || x1 < 0 || x2 >= self.viewwidth || y > self.viewheight {
            crate::fatal(&format!("R_MapPlane: {}, {} at {}", x1, x2, y));
        }
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = match self.fixedcolormap {
            Some(f) => f as usize,
            None => {
                let mut index = (distance as u32 >> LIGHTZSHIFT) as i32;
                if index >= MAXLIGHTZ {
                    index = MAXLIGHTZ - 1;
                }
                self.zlight[light][index as usize] as usize * 256
            }
        };
        self.draw_span(y, x1, x2, xfrac, yfrac, xstep, ystep, flat, cmap);
    }

    // ---------- sprites ----------
    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_marks.get(sec).copied() == Some(self.validcount) {
            return;
        }
        // remember with the sector's own validcount field, kept separately for the renderer
        self.sector_seen(g, sec);
        let lightnum = ((g.lvl.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS - 1) as usize;
        let mut t = g.lvl.sectors[sec].thinglist;
        while let Some(id) = t {
            self.project_sprite(g, id, lightnum);
            t = g.mobjs[id].snext;
        }
    }

    fn sector_seen(&mut self, g: &Game, sec: usize) {
        // the game's validcount is shared with game rules; the renderer keeps its own marks
        let _ = g;
        if self.sector_marks.len() <= sec {
            self.sector_marks.resize(sec + 1, 0);
        }
        self.sector_marks[sec] = self.validcount;
    }

    fn project_sprite(&mut self, g: &Game, id: MobjId, lightnum: usize) {
        let thing = &g.mobjs[id];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let sprite = thing.sprite as usize;
        let frame = (thing.frame & 0x7fff) as usize;
        if sprite >= self.sprites.len() || frame >= self.sprites[sprite].frames.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame));
        }
        let sf = self.sprites[sprite].frames[frame];
        let (lump, flip) = if sf.rotate == 1 {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        let l = lump as usize;
        tx = tx.wrapping_sub(self.spriteoffset[l]);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(self.spritewidth[l]);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = thing.z.wrapping_add(self.spritetopoffset[l]);
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt,
            startfrac: 0,
            scale: xscale.wrapping_shl(self.detailshift as u32),
            xiscale: iscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: lump,
            colormap: None,
            mobjflags: thing.flags,
        };
        if flip {
            vis.startfrac = self.spritewidth[l] - 1;
            vis.xiscale = iscale.wrapping_neg();
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & 0x8000 != 0 {
            Some(0)
        } else {
            let mut index = xscale >> (LIGHTSCALESHIFT - self.detailshift);
            if index >= MAXLIGHTSCALE {
                index = MAXLIGHTSCALE - 1;
            }
            if index < 0 {
                index = 0;
            }
            Some(self.scalelight[lightnum][index as usize] * 256)
        };
        self.vissprites.push(vis);
    }

    fn draw_masked_column(&mut self, x: i32, src: Src, stop_at: Option<usize>, sprtopscreen: Fixed, spryscale: Fixed, iscale: Fixed, texturemid: Fixed, colormap: Option<i32>, trans: Option<usize>, ceil: i32, floor: i32) {
        // src points at the column's first strip head
        let mut p: isize = 0;
        let mut guard = 0;
        loop {
            if let Some(limit) = stop_at {
                if (src.off + p) as usize >= limit {
                    break;
                }
            }
            let topdelta = src.get(p);
            if topdelta == 0xff {
                break;
            }
            guard += 1;
            if guard > 512 {
                break;
            }
            let length = src.get(p + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floor {
                yh = floor - 1;
            }
            if yl <= ceil {
                yl = ceil + 1;
            }
            if yl <= yh {
                let s = Src { data: src.data, off: src.off + p + 3 };
                let tm = texturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                match colormap {
                    None => self.draw_fuzz_column(x, yl, yh),
                    Some(cm) => match trans {
                        Some(t) => self.draw_translated_column(x, yl, yh, iscale, tm, s, cm as usize, t),
                        None => self.draw_column(x, yl, yh, iscale, tm, s, cm as usize),
                    },
                }
            }
            p += length as isize + 4;
        }
    }

    fn render_masked_seg_range(&mut self, g: &Game, wad: &Wad, dsi: usize, x1: i32, x2: i32) {
        let texs = self.textures.clone();
        let ds = self.drawsegs[dsi];
        let seg = g.lvl.segs[ds.curline];
        let front = &g.lvl.sectors[seg.frontsector];
        let Some(bs) = seg.backsector else { return };
        let back = &g.lvl.sectors[bs];
        let side = g.lvl.sides[seg.sidedef];
        let texnum = g.texturetranslation.get(side.midtexture as usize).copied().unwrap_or(side.midtexture);
        let mut lightnum = (front.lightlevel >> LIGHTSEGSHIFT) + self.extralight;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let walllights = lightnum.clamp(0, LIGHTLEVELS - 1) as usize;
        let Some(mcol) = ds.maskedtexturecol else { return };
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let lineflags = g.lvl.lines[seg.linedef].flags;
        let mut texturemid = if lineflags & ML_DONTPEGBOTTOM != 0 {
            let h = front.floorheight.max(back.floorheight);
            h.wrapping_add(g.texture_heights.get(texnum as usize).copied().unwrap_or(0)).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let idx = (mcol + x as isize) as usize;
            if idx < self.openings.len() && self.openings[idx] != MAXSHORT {
                let cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => {
                        // a wall's scale counts as unsigned (§4): negative scales give 47
                        let index = ((spryscale as u32) >> LIGHTSCALESHIFT).min(MAXLIGHTSCALE as u32 - 1);
                        self.scalelight[walllights][index as usize] * 256
                    }
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffffffffu32 / (spryscale as u32).max(1)) as i32;
                let col = self.openings[idx] as i32;
                let (src, composite, ofs) = Self::get_column(&texs, wad, texnum, col);
                let ceil = self.clip_value(ds.sprtopclip, x);
                let floor = self.clip_value(ds.sprbottomclip, x);
                if composite {
                    if ofs != 0 {
                        let t = &texs[texnum as usize];
                        let limit = t.composite_size;
                        let s = Src { data: &t.composite, off: ofs as isize - 3 };
                        self.draw_masked_column(x, s, Some(limit), sprtopscreen, spryscale, iscale, texturemid, Some(cm), None, ceil, floor);
                    }
                } else {
                    let s = Src { data: src.data, off: src.off - 3 };
                    self.draw_masked_column(x, s, None, sprtopscreen, spryscale, iscale, texturemid, Some(cm), None, ceil, floor);
                }
                self.openings[idx] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    fn draw_vis_sprite(&mut self, wad: &Wad, vis: &VisSprite, clipbot: &[i32], cliptop: &[i32]) {
        let lump = wad.lump(self.firstspritelump + vis.patch as usize);
        let width = patch_width(lump);
        let trans = if vis.colormap.is_some() && vis.mobjflags & MF_TRANSLATION != 0 {
            Some((((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize - 1) * 256)
        } else {
            None
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let texturemid = vis.texturemid;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = 8 + 4 * texturecolumn as usize;
            let ofs = if co + 4 <= lump.len() { rd_i32(lump, co) } else { 0 };
            let s = Src { data: lump, off: ofs as isize };
            let xi = (x - vis.x1) as usize;
            self.draw_masked_column(x, s, None, sprtopscreen, spryscale, iscale, texturemid, vis.colormap, trans, cliptop[xi], clipbot[xi]);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn draw_sprite(&mut self, g: &Game, wad: &Wad, spr: &VisSprite) {
        let n = (spr.x2 - spr.x1 + 1).max(0) as usize;
        let mut clipbot = vec![-2i32; n];
        let mut cliptop = vec![-2i32; n];
        let mut dsi = self.drawsegs.len();
        while dsi > 0 {
            dsi -= 1;
            let ds = self.drawsegs[dsi];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = g.lvl.segs[ds.curline];
            let on_front = {
                let n = Node { x: seg.v1.x, y: seg.v1.y, dx: seg.v2.x.wrapping_sub(seg.v1.x), dy: seg.v2.y.wrapping_sub(seg.v1.y), bbox: [[0; 4]; 2], children: [0; 2] };
                crate::maputl::point_on_node_side(spr.gx, spr.gy, &n) == 0
            };
            if scale < spr.scale || (lowscale < spr.scale && on_front) {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(g, wad, dsi, r1, r2);
                }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight {
                sil &= !SIL_BOTTOM;
            }
            if spr.gzt <= ds.tsilheight {
                sil &= !SIL_TOP;
            }
            for x in r1..=r2 {
                let xi = (x - spr.x1) as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xi] == -2 {
                    clipbot[xi] = self.clip_value(ds.sprbottomclip, x);
                }
                if sil & SIL_TOP != 0 && cliptop[xi] == -2 {
                    cliptop[xi] = self.clip_value(ds.sprtopclip, x);
                }
            }
        }
        for xi in 0..n {
            if clipbot[xi] == -2 {
                clipbot[xi] = self.viewheight;
            }
            if cliptop[xi] == -2 {
                cliptop[xi] = -1;
            }
        }
        self.draw_vis_sprite(wad, spr, &clipbot, &cliptop);
    }

    fn draw_masked(&mut self, g: &Game, wad: &Wad) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, wad, &spr);
        }
        let mut dsi = self.drawsegs.len();
        while dsi > 0 {
            dsi -= 1;
            if self.drawsegs[dsi].maskedtexturecol.is_some() {
                let (a, b) = (self.drawsegs[dsi].x1, self.drawsegs[dsi].x2);
                self.render_masked_seg_range(g, wad, dsi, a, b);
            }
        }
        // a side screen (-left / -right) shows no weapon (§3)
        if view_angle_offset() == 0 {
            self.draw_player_sprites(g, wad);
        }
    }

    fn draw_player_sprites(&mut self, g: &Game, wad: &Wad) {
        let p = &g.players[g.displayplayer];
        let Some(mo) = p.mo else { return };
        let sec = g.mobj_sector(mo);
        let lightnum = ((g.lvl.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS - 1) as usize;
        for i in 0..2 {
            let psp = p.psprites[i];
            if psp.state == 0 {
                continue;
            }
            let st = g.info.states[psp.state as usize];
            let sprite = st.sprite as usize;
            let frame = (st.frame & 0x7fff) as usize;
            if sprite >= self.sprites.len() || frame >= self.sprites[sprite].frames.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame));
            }
            let sf = self.sprites[sprite].frames[frame];
            let lump = sf.lump[0];
            let flip = sf.flip[0];
            let l = lump as usize;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(self.spriteoffset[l]);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(self.spritewidth[l]);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                x1: x1.max(0),
                x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac: 0,
                scale: self.pspritescale.wrapping_shl(self.detailshift as u32),
                xiscale: self.pspriteiscale,
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy.wrapping_sub(self.spritetopoffset[l])),
                patch: lump,
                colormap: None,
                mobjflags: 0,
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = self.spritewidth[l] - 1;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let inv = p.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if st.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.scalelight[lightnum][(MAXLIGHTSCALE - 1) as usize] * 256)
            };
            let n = (vis.x2 - vis.x1 + 1).max(0) as usize;
            let clipbot = vec![self.viewheight; n];
            let cliptop = vec![-1; n];
            self.draw_vis_sprite(wad, &vis, &clipbot, &cliptop);
        }
    }
}

const SIL_BOTH: i32 = 3;

/// Options -left and -right (§3): 90° or 270° added to the view angle for a side screen.
fn view_angle_offset() -> Angle {
    static OFS: std::sync::OnceLock<Angle> = std::sync::OnceLock::new();
    *OFS.get_or_init(|| {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let has = |n: &str| args.iter().any(|a| a.eq_ignore_ascii_case(n));
        if has("-right") {
            ANG270
        } else if has("-left") {
            ANG90
        } else {
            0
        }
    })
}

fn install(frames: &mut [SpriteFrame], maxframe: &mut i32, lump: i32, frame: i32, rotation: i32, flipped: bool, name: &str) {
    if !(0..29).contains(&frame) || !(0..=8).contains(&rotation) {
        crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
    }
    if frame > *maxframe {
        *maxframe = frame;
    }
    let f = &mut frames[frame as usize];
    if rotation == 0 {
        if f.rotate == 0 {
            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, (frame as u8 + b'A') as char));
        }
        if f.rotate == 1 {
            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, (frame as u8 + b'A') as char));
        }
        f.rotate = 0;
        for r in 0..8 {
            f.lump[r] = lump;
            f.flip[r] = flipped;
        }
        return;
    }
    if f.rotate == 0 {
        crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, (frame as u8 + b'A') as char));
    }
    f.rotate = 1;
    let r = (rotation - 1) as usize;
    if f.lump[r] != -1 {
        crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, (frame as u8 + b'A') as char, (b'1' + r as u8) as char));
    }
    f.lump[r] = lump;
    f.flip[r] = flipped;
}
