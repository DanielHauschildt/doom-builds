//! Software renderer (spec chapter 09) plus status bar / HUD drawing (chapter 10)
//! and the D_Display frame composition. The renderer only reads game state.
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::{rd16, rd32};

const SW: usize = 320;
const SH: usize = 200;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MINZ: i32 = 4 * FRACUNIT;
const HEIGHTUNIT: i32 = 4096;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const SIL_BOTH: i32 = 3;
const MAXSHORT: i16 = 0x7fff;
const NF_SUBSECTOR: u32 = 0x8000;
const ML_DONTPEGTOP: i32 = 8;
const ML_DONTPEGBOTTOM: i32 = 16;
const FF_FULLBRIGHT: i32 = 0x8000;
const FF_FRAMEMASK: i32 = 0x7fff;
const BASEYCENTER: i32 = 100;

const FUZZOFFSET: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1,
    -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// Reference to a drawseg clip array: element [x] = array[base + x].
#[derive(Clone, Copy, Debug, PartialEq)]
enum ClipRef {
    Null,
    ScreenHeight,
    NegOne,
    Pool(isize),
}

#[derive(Clone, Copy, Debug)]
struct DrawSeg {
    curline: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    scalestep: i32,
    silhouette: i32,
    bsilheight: i32,
    tsilheight: i32,
    sprtopclip: ClipRef,
    sprbottomclip: ClipRef,
    maskedtexturecol: ClipRef,
}

impl Default for DrawSeg {
    fn default() -> Self {
        DrawSeg {
            curline: 0,
            x1: 0,
            x2: 0,
            scale1: 0,
            scale2: 0,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: ClipRef::Null,
            sprbottomclip: ClipRef::Null,
            maskedtexturecol: ClipRef::Null,
        }
    }
}

#[derive(Clone)]
struct Visplane {
    height: i32,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    top: [u8; SW + 2], // index x+1
    bottom: [u8; SW + 2],
}

impl Visplane {
    fn new() -> Self {
        Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: [0; SW + 2], bottom: [0; SW + 2] }
    }
}

#[derive(Clone, Copy, Default)]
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
    patch: i32,
    colormap: Option<usize>, // None = shadow (fuzz)
    mobjflags: i32,
}

#[derive(Clone, Copy, Default)]
struct SpriteFrame {
    rotate: i32,
    lump: [i32; 8],
    flip: [u8; 8],
}

/// Texture column lookup (spec §3.1).
struct TexData {
    width: i32,
    height: i32,
    widthmask: i32,
    collump: Vec<i32>,
    colofs: Vec<u32>,
    composite: Vec<u8>,
}

/// Column drawer selection.
#[derive(Clone, Copy, PartialEq)]
enum ColFn {
    Base,
    Fuzz,
    Trans(usize),
}

/// Register inputs of the column drawers.
#[derive(Clone, Copy, Default)]
struct Dc {
    x: i32,
    yl: i32,
    yh: i32,
    iscale: i32,
    texturemid: i32,
    colormap: usize,
}

#[inline]
fn rd(buf: &[u8], i: isize) -> u8 {
    if i < 0 {
        0
    } else {
        *buf.get(i as usize).unwrap_or(&0)
    }
}

pub struct Renderer {
    pub screens: Vec<Vec<u8>>,
    colormaps: Vec<u8>,
    playpal: Vec<u8>,
    ft: Vec<i32>, // finetangent[4096] ++ finesine[10240]
    tex: Vec<TexData>,
    firstspritelump: usize,
    spritewidth: Vec<i32>,
    spriteoffset: Vec<i32>,
    spritetopoffset: Vec<i32>,
    sprites: Vec<Vec<SpriteFrame>>,
    translationtables: [[u8; 256]; 3],
    zlight: [[usize; 128]; 16],
    scalelight: [[usize; 48]; 16],
    // view size
    pub setblocks: i32,
    pub setdetail: i32,
    setsizeneeded: bool,
    scaledviewwidth: i32,
    viewwidth: i32,
    viewheight: i32,
    detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: i32,
    centeryfrac: i32,
    projection: i32,
    viewwindowx: i32,
    viewwindowy: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<u32>,
    clipangle: u32,
    pspritescale: i32,
    pspriteiscale: i32,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    // frame
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewsin: i32,
    viewcos: i32,
    extralight: i32,
    fixedcolormap: Option<usize>,
    validcount: i32,
    sector_validcount: Vec<i32>,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    ds_p: usize,
    openings: Vec<i16>,
    lastopening: usize,
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    floorclip: [i16; SW],
    ceilingclip: [i16; SW],
    cachedheight: [i32; SH],
    cacheddistance: [i32; SH],
    cachedxstep: [i32; SH],
    cachedystep: [i32; SH],
    spanstart: [i32; SH],
    basexscale: i32,
    baseyscale: i32,
    planeheight: i32,
    planezlight: usize,
    vissprites: Vec<VisSprite>,
    vissprite_p: usize,
    spritelights: [usize; 48],
    fuzzpos: usize,
    // seg state
    curline: usize,
    frontsector: usize,
    backsector: Option<usize>,
    rw_angle1: u32,
    rw_x: i32,
    rw_stopx: i32,
    rw_scale: i32,
    rw_scalestep: i32,
    rw_distance: i32,
    rw_normalangle: u32,
    rw_centerangle: u32,
    rw_offset: i32,
    rw_midtexturemid: i32,
    rw_toptexturemid: i32,
    rw_bottomtexturemid: i32,
    worldtop: i32,
    worldbottom: i32,
    worldhigh: i32,
    worldlow: i32,
    topfrac: i32,
    topstep: i32,
    bottomfrac: i32,
    bottomstep: i32,
    pixhigh: i32,
    pixhighstep: i32,
    pixlow: i32,
    pixlowstep: i32,
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    maskedtexture: bool,
    toptexture: i32,
    bottomtexture: i32,
    midtexture: i32,
    walllights: [usize; 48],
    maskedtexturecol: isize,
    // display
    pub palette: usize,
    viewactivestate: bool,
    oldgamestate: i32,
    borderdrawcount: i32,
    menuactivestate: bool,
    pub frame_no: i64,
    dbg_tex: i32,
    faceback: usize,
    dbg: Option<(i64, usize)>,
}

impl Renderer {
    pub fn new(g: &Game) -> Renderer {
        let colormaps = g.wad.by_name("COLORMAP").to_vec();
        let playpal = g.wad.by_name("PLAYPAL").to_vec();
        let mut ft = Vec::with_capacity(14336);
        ft.extend_from_slice(&FINETANGENT[..]);
        ft.extend_from_slice(&FINESINE[..]);
        let mut r = Renderer {
            screens: vec![vec![0u8; SW * SH], vec![0u8; SW * SH], vec![0u8; SW * SH], vec![0u8; SW * SH], vec![0u8; SW * 32]],
            colormaps,
            playpal,
            ft,
            tex: Vec::new(),
            firstspritelump: 0,
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            sprites: Vec::new(),
            translationtables: [[0; 256]; 3],
            zlight: [[0; 128]; 16],
            scalelight: [[0; 48]; 16],
            setblocks: 9,
            setdetail: 0,
            setsizeneeded: true,
            scaledviewwidth: 0,
            viewwidth: 0,
            viewheight: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: vec![0; SW + 1],
            clipangle: 0,
            pspritescale: 0,
            pspriteiscale: 0,
            yslope: vec![0; SH],
            distscale: vec![0; SW],
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            validcount: 0,
            sector_validcount: Vec::new(),
            solidsegs: vec![(0, 0); SW + 8],
            newend: 0,
            drawsegs: vec![DrawSeg::default(); MAXDRAWSEGS],
            ds_p: 0,
            openings: vec![0; MAXOPENINGS * 4],
            lastopening: 0,
            visplanes: vec![Visplane::new(); MAXVISPLANES * 4],
            lastvisplane: 0,
            floorplane: None,
            ceilingplane: None,
            floorclip: [0; SW],
            ceilingclip: [0; SW],
            cachedheight: [0; SH],
            cacheddistance: [0; SH],
            cachedxstep: [0; SH],
            cachedystep: [0; SH],
            spanstart: [0; SH],
            basexscale: 0,
            baseyscale: 0,
            planeheight: 0,
            planezlight: 0,
            vissprites: vec![VisSprite::default(); MAXVISSPRITES + 1],
            vissprite_p: 0,
            spritelights: [0; 48],
            fuzzpos: 0,
            curline: 0,
            frontsector: 0,
            backsector: None,
            rw_angle1: 0,
            rw_x: 0,
            rw_stopx: 0,
            rw_scale: 0,
            rw_scalestep: 0,
            rw_distance: 0,
            rw_normalangle: 0,
            rw_centerangle: 0,
            rw_offset: 0,
            rw_midtexturemid: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            worldtop: 0,
            worldbottom: 0,
            worldhigh: 0,
            worldlow: 0,
            topfrac: 0,
            topstep: 0,
            bottomfrac: 0,
            bottomstep: 0,
            pixhigh: 0,
            pixhighstep: 0,
            pixlow: 0,
            pixlowstep: 0,
            segtextured: false,
            markfloor: false,
            markceiling: false,
            maskedtexture: false,
            toptexture: 0,
            bottomtexture: 0,
            midtexture: 0,
            walllights: [0; 48],
            maskedtexturecol: 0,
            palette: 0,
            viewactivestate: false,
            oldgamestate: -1,
            borderdrawcount: 0,
            menuactivestate: false,
            frame_no: 0,
            dbg_tex: -1,
            faceback: g.consoleplayer,
            dbg: std::env::var("DBGPIX").ok().map(|v| { let p: Vec<i64> = v.split(',').map(|x| x.parse().unwrap()).collect(); (p[0], (p[2] * 320 + p[1]) as usize) }),
        };
        r.init_textures(g);
        r.init_sprites(g);
        r.init_light_tables();
        for t in 0..3 {
            for i in 0..256 {
                r.translationtables[t][i] = if (0x70..=0x7f).contains(&i) {
                    [0x60u8, 0x40, 0x20][t] + (i as u8 & 15)
                } else {
                    i as u8
                };
            }
        }
        r
    }

    #[inline]
    fn finesine(&self, i: i32) -> i32 {
        self.ft[(4096 + i) as usize]
    }
    #[inline]
    fn finecosine(&self, i: i32) -> i32 {
        self.ft[(4096 + 2048 + i) as usize]
    }

    // ---------------- data init (§3, §4) ----------------
    fn init_textures(&mut self, g: &Game) {
        for t in &g.textures {
            let width = t.width.max(1);
            let height = t.height;
            let mut j = 1;
            while j * 2 <= width {
                j <<= 1;
            }
            let w = width as usize;
            let mut patchcount = vec![0u8; w];
            let mut collump = vec![0i32; w];
            let mut colofs = vec![0u32; w];
            for &(ox, _oy, lump) in &t.patches {
                if lump < 0 {
                    continue;
                }
                let pd = g.wad.data(lump as usize);
                let pw = rd16(pd, 0);
                let x1 = ox;
                let x2 = x1 + pw;
                let x = x1.max(0);
                let xe = x2.min(width);
                for x in x..xe {
                    patchcount[x as usize] = patchcount[x as usize].saturating_add(1);
                    collump[x as usize] = lump;
                    colofs[x as usize] = rd32(pd, 8 + 4 * (x - x1) as usize) as u32 + 3;
                }
            }
            let mut compositesize: u32 = 0;
            let mut ok = true;
            for x in 0..w {
                if !ok {
                    collump[x] = 0;
                    colofs[x] = 0;
                    continue;
                }
                if patchcount[x] == 0 {
                    ok = false;
                    collump[x] = 0;
                    colofs[x] = 0;
                    continue;
                }
                if patchcount[x] > 1 {
                    collump[x] = -1;
                    colofs[x] = compositesize;
                    compositesize += height as u32;
                }
            }
            // R_GenerateComposite
            let mut composite = vec![0u8; compositesize as usize];
            if compositesize > 0 {
                for &(ox, oy, lump) in &t.patches {
                    if lump < 0 {
                        continue;
                    }
                    let pd = g.wad.data(lump as usize);
                    let pw = rd16(pd, 0);
                    let x1 = ox;
                    let x2 = x1 + pw;
                    for x in x1.max(0)..x2.min(width) {
                        if collump[x as usize] >= 0 {
                            continue;
                        }
                        let mut p = rd32(pd, 8 + 4 * (x - x1) as usize) as usize;
                        let base = colofs[x as usize] as usize;
                        while p < pd.len() && pd[p] != 0xff {
                            let topdelta = pd[p] as i32;
                            let length = pd[p + 1] as i32;
                            let mut position = oy + topdelta;
                            let mut count = length;
                            if position < 0 {
                                count += position;
                                position = 0;
                            }
                            if position + count > height {
                                count = height - position;
                            }
                            if count > 0 {
                                // R_DrawColumnInCache copies from the start of the post data
                                for k in 0..count as usize {
                                    composite[base + position as usize + k] = rd(pd, (p + 3 + k) as isize);
                                }
                            }
                            p += length as usize + 4;
                        }
                    }
                }
            }
            self.tex.push(TexData { width, height, widthmask: j - 1, collump, colofs, composite });
        }
    }

    /// R_GetColumn: (buffer, position) of the column's first texel.
    #[inline]
    fn get_column<'a>(tex: &'a [TexData], g: &'a Game, t: i32, col: i32) -> (&'a [u8], isize) {
        let td = &tex[t as usize];
        let col = (col & td.widthmask) as usize;
        let l = td.collump[col];
        if l > 0 {
            (g.wad.data_ext(l as usize), td.colofs[col] as isize)
        } else {
            (&td.composite[..], td.colofs[col] as isize)
        }
    }

    fn init_sprites(&mut self, g: &Game) {
        let s0 = g.wad.get_num("S_START") + 1;
        let s1 = g.wad.get_num("S_END");
        self.firstspritelump = s0;
        for l in s0..s1 {
            let d = g.wad.data(l);
            if d.len() >= 8 {
                self.spritewidth.push(rd16(d, 0) << 16);
                self.spriteoffset.push(rd16(d, 4) << 16);
                self.spritetopoffset.push(rd16(d, 6) << 16);
            } else {
                self.spritewidth.push(0);
                self.spriteoffset.push(0);
                self.spritetopoffset.push(0);
            }
        }
        for name in SPRNAMES.iter() {
            let nb = name.as_bytes();
            let mut tmp = [SpriteFrame { rotate: -1, lump: [-1; 8], flip: [0xff; 8] }; 29];
            let mut maxframe: i32 = -1;
            let mut install = |tmp: &mut [SpriteFrame; 29], maxframe: &mut i32, lump: i32, frame: i32, rot: i32, flipped: bool| {
                if !(0..29).contains(&frame) || !(0..=8).contains(&rot) {
                    eprintln!("R_InstallSpriteLump: bad frame characters in lump {}", lump);
                    return;
                }
                if frame > *maxframe {
                    *maxframe = frame;
                }
                let f = &mut tmp[frame as usize];
                if rot == 0 {
                    f.rotate = 0;
                    for r in 0..8 {
                        f.lump[r] = lump;
                        f.flip[r] = flipped as u8;
                    }
                    return;
                }
                f.rotate = 1;
                let r = (rot - 1) as usize;
                f.lump[r] = lump;
                f.flip[r] = flipped as u8;
            };
            for l in s0..s1 {
                let ln = &g.wad.lumps[l].name;
                if &ln[0..4] == nb {
                    let rel = (l - s0) as i32;
                    install(&mut tmp, &mut maxframe, rel, ln[4] as i32 - 'A' as i32, ln[5] as i32 - '0' as i32, false);
                    if ln[6] != 0 {
                        install(&mut tmp, &mut maxframe, rel, ln[6] as i32 - 'A' as i32, ln[7] as i32 - '0' as i32, true);
                    }
                }
            }
            if maxframe == -1 {
                self.sprites.push(Vec::new());
                continue;
            }
            self.sprites.push(tmp[..(maxframe + 1) as usize].to_vec());
        }
    }

    fn init_light_tables(&mut self) {
        for i in 0..16 {
            let startmap = ((15 - i) * 2) * 32 / 16;
            for j in 0..128 {
                let mut scale = fixed_div(160 * FRACUNIT, (j + 1) << 20);
                scale >>= 12;
                let level = (startmap - scale / 2).clamp(0, 31);
                self.zlight[i as usize][j as usize] = level as usize * 256;
            }
        }
    }

    // ---------------- view size (§5) ----------------
    fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        // R_InitBuffer
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (200 - 32 - self.viewheight) >> 1 };
        // R_InitTextureMapping
        let focallength = fixed_div(self.centerxfrac, FINETANGENT[3072]);
        for i in 0..4096 {
            let ftv = FINETANGENT[i];
            let t = if ftv > 2 * FRACUNIT {
                -1
            } else if ftv < -2 * FRACUNIT {
                self.viewwidth + 1
            } else {
                let t = fixed_mul(ftv, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
                t.clamp(-1, self.viewwidth + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / 320;
        self.pspriteiscale = FRACUNIT * 320 / self.viewwidth;
        for i in 0..self.viewheight {
            let dy = (((i - self.viewheight / 2) << 16) + FRACUNIT / 2).abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..self.viewwidth {
            let cosadj = self.finecosine((self.xtoviewangle[i as usize] >> 19) as i32).abs();
            self.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let startmap = (15 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / (self.viewwidth << self.detailshift) / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, 31) as usize * 256;
            }
        }
    }

    // ---------------- drawers (§12) ----------------
    fn draw_column(&mut self, dc: &Dc, src: &[u8], pos: isize, cf: ColFn) {
        match cf {
            ColFn::Fuzz => return self.draw_fuzz_column(dc),
            _ => {}
        }
        let count = dc.yh - dc.yl;
        if count < 0 {
            return;
        }
        let low = self.detailshift == 1;
        let sx = if low { dc.x << 1 } else { dc.x };
        let mut dest = ((dc.yl + self.viewwindowy) as usize) * SW + (self.viewwindowx + sx) as usize;
        let fracstep = dc.iscale;
        let mut frac = dc.texturemid.wrapping_add((dc.yl - self.centery).wrapping_mul(fracstep));
        let cm = &self.colormaps[dc.colormap..dc.colormap + 256];
        let scr = &mut self.screens[0];
        for _ in 0..=count {
            let px = match cf {
                ColFn::Trans(t) => {
                    let k = frac >> 16;
                    let b = rd(src, pos + k as isize);
                    cm[self.translationtables[t][b as usize] as usize]
                }
                _ => cm[rd(src, pos + ((frac >> 16) & 127) as isize) as usize],
            };
            scr[dest] = px; if let Some((f, t)) = self.dbg { if f == self.frame_no && t == dest { eprintln!("COL x={} yl={} yh={} px={} frac={} pos={} len={} tm={} isc={} cmap={} tex={} cf={}", dc.x, dc.yl, dc.yh, px, frac>>16, pos, src.len(), dc.texturemid, dc.iscale, dc.colormap, self.dbg_tex, match cf {ColFn::Base=>0,ColFn::Fuzz=>1,ColFn::Trans(_)=>2}); } }
            if low {
                scr[dest + 1] = px;
            }
            dest += SW;
            frac = frac.wrapping_add(fracstep);
        }
    }

    fn draw_fuzz_column(&mut self, dc: &Dc) {
        let mut yl = dc.yl;
        let mut yh = dc.yh;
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
        let low = self.detailshift == 1;
        let sx = if low { dc.x << 1 } else { dc.x };
        let mut dest = ((yl + self.viewwindowy) as usize) * SW + (self.viewwindowx + sx) as usize;
        let scr = &mut self.screens[0];
        for _ in 0..=count {
            let off = FUZZOFFSET[self.fuzzpos] * SW as i32;
            let s = (dest as i32 + off) as usize;
            scr[dest] = self.colormaps[6 * 256 + scr[s] as usize]; if let Some((f, t)) = self.dbg { if f == self.frame_no && t == dest { eprintln!("FUZZ x={} fuzzpos={}", dc.x, self.fuzzpos); } }
            if low {
                let s2 = (dest as i32 + 1 + off) as usize;
                scr[dest + 1] = self.colormaps[6 * 256 + scr[s2] as usize];
            }
            self.fuzzpos += 1;
            if self.fuzzpos == 50 {
                self.fuzzpos = 0;
            }
            dest += SW;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_span(&mut self, y: i32, x1: i32, x2: i32, cmap: usize, xfrac: i32, yfrac: i32, xstep: i32, ystep: i32, flat: &[u8]) {
        let mut position: u32 = (((xfrac << 10) as u32) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0x0000_ffff);
        let step: u32 = (((xstep << 10) as u32) & 0xffff_0000) | (((ystep >> 6) as u32) & 0x0000_ffff);
        let low = self.detailshift == 1;
        let sx = if low { x1 << 1 } else { x1 };
        let mut dest = ((y + self.viewwindowy) as usize) * SW + (self.viewwindowx + sx) as usize;
        let count = x2 - x1;
        let cm = &self.colormaps[cmap..cmap + 256];
        let scr = &mut self.screens[0];
        for _ in 0..=count {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            let px = cm[*flat.get(spot).unwrap_or(&0) as usize];
            scr[dest] = px; if let Some((f, t)) = self.dbg { if f == self.frame_no && t == dest { eprintln!("SPAN y={} x1={} x2={} px={}", y, x1, x2, px); } }
            if low {
                scr[dest + 1] = px;
                dest += 2;
            } else {
                dest += 1;
            }
            position = position.wrapping_add(step);
        }
    }

    // ---------------- geometry helpers (§6) ----------------
    #[inline]
    fn point_to_angle(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 {
            return 0;
        }
        let idx = (fixed_div(dy, dx) >> DBITS) as usize;
        let angle = (TANTOANGLE[idx.min(2048)].wrapping_add(ANG90)) >> 19;
        fixed_div(dx, self.finesine(angle as i32))
    }

    fn scale_from_global_angle(&self, visangle: u32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle)) as i32;
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle)) as i32;
        let sinea = self.finesine(((anglea as u32) >> 19) as i32);
        let sineb = self.finesine(((angleb as u32) >> 19) as i32);
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(self.rw_distance, sinea);
        if den > (num >> 16) {
            let scale = fixed_div(num, den);
            if scale > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if scale < 256 {
                256
            } else {
                scale
            }
        } else {
            64 * FRACUNIT
        }
    }

    fn point_on_seg_side(g: &Game, x: i32, y: i32, seg: usize) -> i32 {
        let s = &g.lv.segs[seg];
        let v1 = &g.lv.vertexes[s.v1];
        let v2 = &g.lv.vertexes[s.v2];
        let lx = v1.x;
        let ly = v1.y;
        let ldx = v2.x.wrapping_sub(lx);
        let ldy = v2.y.wrapping_sub(ly);
        if ldx == 0 {
            return if x <= lx { (ldy > 0) as i32 } else { (ldy < 0) as i32 };
        }
        if ldy == 0 {
            return if y <= ly { (ldx < 0) as i32 } else { (ldx > 0) as i32 };
        }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if ((ldy ^ ldx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            return if ((ldy ^ dx) as u32) & 0x8000_0000 != 0 { 1 } else { 0 };
        }
        let left = fixed_mul(ldy >> 16, dx);
        let right = fixed_mul(dy, ldx >> 16);
        if right < left {
            0
        } else {
            1
        }
    }

    // ---------------- frame (§6.5, 6.6) ----------------
    fn render_player_view(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let Some(mo) = p.mo else { return };
        let mo = &g.mobjs[mo];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = self.finesine((self.viewangle >> 19) as i32);
        self.viewcos = self.finecosine((self.viewangle >> 19) as i32);
        if p.fixedcolormap != 0 {
            let f = p.fixedcolormap as usize * 256;
            self.fixedcolormap = Some(f);
            self.walllights = [f; 48];
        } else {
            self.fixedcolormap = None;
        }
        self.validcount += 1;
        if self.sector_validcount.len() != g.lv.sectors.len() {
            self.sector_validcount = vec![0; g.lv.sectors.len()];
        }
        // clear
        self.solidsegs[0] = (-0x7fffffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fffffff);
        self.newend = 2;
        self.ds_p = 0;
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.lastvisplane = 0;
        self.lastopening = 0;
        self.cachedheight = [0; SH];
        let angle = (self.viewangle.wrapping_sub(ANG90) >> 19) as i32;
        self.basexscale = fixed_div(self.finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(self.finesine(angle), self.centerxfrac).wrapping_neg();
        self.vissprite_p = 0;
        if g.lv.nodes.is_empty() {
            self.subsector(g, 0);
        } else {
            self.render_bsp_node(g, g.lv.nodes.len() as u32 - 1);
        }
        if !self.draw_planes(g) {
            return;
        }
        self.draw_masked(g, pn);
    }

    // ---------------- BSP (§7) ----------------
    fn clip_solid_wall_segment(&mut self, g: &Game, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() {
                    self.solidsegs.push((0, 0));
                }
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            let f = self.solidsegs[start].0 - 1;
            self.store_wall_range(g, first, f);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let a = self.solidsegs[next].1 + 1;
            let b = self.solidsegs[next + 1].0 - 1;
            self.store_wall_range(g, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, a, last);
            self.solidsegs[start].1 = last;
        }
        // crunch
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
            if next >= self.solidsegs.len() {
                self.solidsegs.push((0, 0));
            }
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass_wall_segment(&mut self, g: &Game, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last);
                return;
            }
            let f = self.solidsegs[start].0 - 1;
            self.store_wall_range(g, first, f);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let a = self.solidsegs[start].1 + 1;
            let b = self.solidsegs[start + 1].0 - 1;
            self.store_wall_range(g, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, a, last);
    }

    fn add_line(&mut self, g: &Game, segi: usize) {
        self.curline = segi;
        let seg = &g.lv.segs[segi];
        let v1 = g.lv.vertexes[seg.v1];
        let v2 = g.lv.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > 2u32.wrapping_mul(self.clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(self.clipangle));
            if tspan >= span {
                return;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(self.clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(self.clipangle));
            if tspan >= span {
                return;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize];
        if x1 == x2 {
            return;
        }
        self.backsector = seg.backsector;
        let front = &g.lv.sectors[self.frontsector];
        match seg.backsector {
            None => {
                self.clip_solid_wall_segment(g, x1, x2 - 1);
            }
            Some(b) => {
                let back = &g.lv.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.clip_solid_wall_segment(g, x1, x2 - 1);
                    return;
                }
                if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    self.clip_pass_wall_segment(g, x1, x2 - 1);
                    return;
                }
                if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && g.lv.sides[seg.sidedef].midtexture == 0
                {
                    return;
                }
                self.clip_pass_wall_segment(g, x1, x2 - 1);
            }
        }
    }

    fn check_bbox(&self, bx: &[i32; 4]) -> bool {
        const CC: [[usize; 4]; 12] = [
            [3, 0, 2, 1],
            [3, 0, 2, 0],
            [3, 1, 2, 0],
            [0, 0, 0, 0],
            [2, 0, 2, 1],
            [0, 0, 0, 0],
            [3, 1, 3, 0],
            [0, 0, 0, 0],
            [2, 0, 3, 1],
            [2, 1, 3, 1],
            [2, 1, 3, 0],
            [0, 0, 0, 0],
        ];
        let boxx = if self.viewx <= bx[BOXLEFT] {
            0
        } else if self.viewx < bx[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bx[BOXTOP] {
            0
        } else if self.viewy > bx[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CC[boxpos];
        let x1 = bx[c[0]];
        let y1 = bx[c[1]];
        let x2 = bx[c[2]];
        let y2 = bx[c[3]];
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > 2u32.wrapping_mul(self.clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(self.clipangle));
            if tspan >= span {
                return false;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(self.clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(self.clipangle));
            if tspan >= span {
                return false;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let sx1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize];
        let mut sx2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut start = 0;
        while self.solidsegs[start].1 < sx2 {
            start += 1;
        }
        if sx1 >= self.solidsegs[start].0 && sx2 <= self.solidsegs[start].1 {
            return false;
        }
        true
    }

    fn subsector(&mut self, g: &Game, num: usize) {
        let sub = g.lv.subsectors[num];
        self.frontsector = sub.sector;
        let fs = &g.lv.sectors[sub.sector];
        self.floorplane = if fs.floorheight < self.viewz {
            Some(self.find_plane(fs.floorheight, fs.floorpic, fs.lightlevel, g))
        } else {
            None
        };
        self.ceilingplane = if fs.ceilingheight > self.viewz || fs.ceilingpic == g.skyflatnum {
            Some(self.find_plane(fs.ceilingheight, fs.ceilingpic, fs.lightlevel, g))
        } else {
            None
        };
        self.add_sprites(g, sub.sector);
        for s in sub.firstline..sub.firstline + sub.numlines {
            self.add_line(g, s);
        }
    }

    fn render_bsp_node(&mut self, g: &Game, bspnum: u32) {
        if bspnum & NF_SUBSECTOR != 0 {
            self.subsector(g, (bspnum & !NF_SUBSECTOR) as usize);
            return;
        }
        let node = &g.lv.nodes[bspnum as usize];
        let side = crate::level::Level::point_on_side(self.viewx, self.viewy, node);
        let c = node.children;
        let bb = node.bbox[side ^ 1];
        self.render_bsp_node(g, c[side]);
        if self.check_bbox(&bb) {
            self.render_bsp_node(g, c[side ^ 1]);
        }
    }

    // ---------------- walls (§8) ----------------
    fn clip_get(&self, r: ClipRef, x: i32) -> i16 {
        match r {
            ClipRef::Null => 0,
            ClipRef::ScreenHeight => self.viewheight as i16,
            ClipRef::NegOne => -1,
            ClipRef::Pool(b) => self.openings[(b + x as isize) as usize],
        }
    }

    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32) {
        if self.ds_p == MAXDRAWSEGS {
            return;
        }
        let seg = g.lv.segs[self.curline];
        let side = &g.lv.sides[seg.sidedef];
        let line = &g.lv.lines[seg.linedef];
        let v1 = g.lv.vertexes[seg.v1];
        let v2 = g.lv.vertexes[seg.v2];
        let front = &g.lv.sectors[self.frontsector];

        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = self.finesine((distangle >> 19) as i32);
        self.rw_distance = fixed_mul(hyp, sineval);

        let mut ds = self.drawsegs[self.ds_p];
        ds.x1 = start;
        self.rw_x = start;
        ds.x2 = stop;
        ds.curline = self.curline;
        self.rw_stopx = stop + 1;
        self.rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        ds.scale1 = self.rw_scale;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            self.rw_scalestep = ds.scale2.wrapping_sub(self.rw_scale) / (stop - start);
            ds.scalestep = self.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }

        self.worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        self.worldbottom = front.floorheight.wrapping_sub(self.viewz);
        self.midtexture = 0;
        self.toptexture = 0;
        self.bottomtexture = 0;
        self.maskedtexture = false;
        ds.maskedtexturecol = ClipRef::Null;

        match self.backsector {
            None => {
                self.midtexture = g.texturetranslation[side.midtexture as usize];
                self.markfloor = true;
                self.markceiling = true;
                if line.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(g.textureheight[side.midtexture as usize]);
                    self.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    self.rw_midtexturemid = self.worldtop;
                }
                self.rw_midtexturemid = self.rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = ClipRef::ScreenHeight;
                ds.sprbottomclip = ClipRef::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(b) => {
                let back = &g.lv.sectors[b];
                ds.sprtopclip = ClipRef::Null;
                ds.sprbottomclip = ClipRef::Null;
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
                    ds.sprbottomclip = ClipRef::NegOne;
                    ds.bsilheight = MAXINT;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = ClipRef::ScreenHeight;
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                self.worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                self.worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == g.skyflatnum && back.ceilingpic == g.skyflatnum {
                    self.worldtop = self.worldhigh;
                }
                self.markfloor = self.worldlow != self.worldbottom
                    || back.floorpic != front.floorpic
                    || back.lightlevel != front.lightlevel;
                self.markceiling = self.worldhigh != self.worldtop
                    || back.ceilingpic != front.ceilingpic
                    || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.markceiling = true;
                    self.markfloor = true;
                }
                if self.worldhigh < self.worldtop {
                    self.toptexture = g.texturetranslation[side.toptexture as usize];
                    if line.flags & ML_DONTPEGTOP != 0 {
                        self.rw_toptexturemid = self.worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(g.textureheight[side.toptexture as usize]);
                        self.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if self.worldlow > self.worldbottom {
                    self.bottomtexture = g.texturetranslation[side.bottomtexture as usize];
                    if line.flags & ML_DONTPEGBOTTOM != 0 {
                        self.rw_bottomtexturemid = self.worldtop;
                    } else {
                        self.rw_bottomtexturemid = self.worldlow;
                    }
                }
                self.rw_toptexturemid = self.rw_toptexturemid.wrapping_add(side.rowoffset);
                self.rw_bottomtexturemid = self.rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    self.maskedtexture = true;
                    let base = self.lastopening as isize - self.rw_x as isize;
                    self.maskedtexturecol = base;
                    ds.maskedtexturecol = ClipRef::Pool(base);
                    self.lastopening += (self.rw_stopx - self.rw_x) as usize;
                }
            }
        }

        self.segtextured = self.midtexture != 0 || self.toptexture != 0 || self.bottomtexture != 0 || self.maskedtexture;
        if self.segtextured {
            let mut offsetangle = self.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = self.finesine((offsetangle >> 19) as i32);
            self.rw_offset = fixed_mul(hyp, sineval);
            if self.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                self.rw_offset = self.rw_offset.wrapping_neg();
            }
            self.rw_offset = self.rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            self.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            if self.fixedcolormap.is_none() {
                let mut lightnum = (front.lightlevel >> 4) + self.extralight;
                if v1.y == v2.y {
                    lightnum -= 1;
                } else if v1.x == v2.x {
                    lightnum += 1;
                }
                self.walllights = self.scalelight[lightnum.clamp(0, 15) as usize];
            }
        }

        if front.floorheight >= self.viewz {
            self.markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != g.skyflatnum {
            self.markceiling = false;
        }

        self.worldtop >>= 4;
        self.worldbottom >>= 4;
        self.topstep = fixed_mul(self.rw_scalestep, self.worldtop).wrapping_neg();
        self.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldtop, self.rw_scale));
        self.bottomstep = fixed_mul(self.rw_scalestep, self.worldbottom).wrapping_neg();
        self.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldbottom, self.rw_scale));
        if self.backsector.is_some() {
            self.worldhigh >>= 4;
            self.worldlow >>= 4;
            if self.worldhigh < self.worldtop {
                self.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldhigh, self.rw_scale));
                self.pixhighstep = fixed_mul(self.rw_scalestep, self.worldhigh).wrapping_neg();
            }
            if self.worldlow > self.worldbottom {
                self.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldlow, self.rw_scale));
                self.pixlowstep = fixed_mul(self.rw_scalestep, self.worldlow).wrapping_neg();
            }
        }

        if self.markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, self.rw_x, self.rw_stopx - 1));
            }
        }
        if self.markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, self.rw_x, self.rw_stopx - 1));
            }
        }
        self.render_seg_loop(g);

        if ((ds.silhouette & SIL_TOP) != 0 || self.maskedtexture) && ds.sprtopclip == ClipRef::Null {
            let n = (self.rw_stopx - start) as usize;
            let lo = self.lastopening;
            for k in 0..n {
                self.openings[lo + k] = self.ceilingclip[start as usize + k];
            }
            ds.sprtopclip = ClipRef::Pool(lo as isize - start as isize);
            self.lastopening += n;
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || self.maskedtexture) && ds.sprbottomclip == ClipRef::Null {
            let n = (self.rw_stopx - start) as usize;
            let lo = self.lastopening;
            for k in 0..n {
                self.openings[lo + k] = self.floorclip[start as usize + k];
            }
            ds.sprbottomclip = ClipRef::Pool(lo as isize - start as isize);
            self.lastopening += n;
        }
        if self.maskedtexture && (ds.silhouette & SIL_TOP) == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if self.maskedtexture && (ds.silhouette & SIL_BOTTOM) == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs[self.ds_p] = ds;
        self.ds_p += 1;
        if self.lastopening + SW > self.openings.len() {
            // pool exhausted even with the spare room: stop adding walls this frame
            self.ds_p = MAXDRAWSEGS;
        }
    }

    fn render_seg_loop(&mut self, g: &Game) {
        let mut texturecolumn = 0;
        let mut dc = Dc::default();
        while self.rw_x < self.rw_stopx {
            let x = self.rw_x as usize;
            let mut yl = (self.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> 12;
            if yl < self.ceilingclip[x] as i32 + 1 {
                yl = self.ceilingclip[x] as i32 + 1;
            }
            if self.markceiling {
                if let Some(cp) = self.ceilingplane {
                    let top = self.ceilingclip[x] as i32 + 1;
                    let mut bottom = yl - 1;
                    if bottom >= self.floorclip[x] as i32 {
                        bottom = self.floorclip[x] as i32 - 1;
                    }
                    if top <= bottom {
                        self.visplanes[cp].top[x + 1] = top as u8;
                        self.visplanes[cp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = self.bottomfrac >> 12;
            if yh >= self.floorclip[x] as i32 {
                yh = self.floorclip[x] as i32 - 1;
            }
            if self.markfloor {
                if let Some(fp) = self.floorplane {
                    let mut top = yh + 1;
                    let bottom = self.floorclip[x] as i32 - 1;
                    if top <= self.ceilingclip[x] as i32 {
                        top = self.ceilingclip[x] as i32 + 1;
                    }
                    if top <= bottom {
                        self.visplanes[fp].top[x + 1] = top as u8;
                        self.visplanes[fp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            if self.segtextured {
                let angle = (self.rw_centerangle.wrapping_add(self.xtoviewangle[x])) >> 19;
                texturecolumn = (self.rw_offset.wrapping_sub(fixed_mul(self.ft[angle as usize], self.rw_distance))) >> 16;
                let mut index = (self.rw_scale as u32 >> 12) as usize;
                if index >= 48 {
                    index = 47;
                }
                dc.colormap = self.walllights[index];
                dc.x = self.rw_x;
                dc.iscale = (0xffff_ffffu32 / self.rw_scale as u32) as i32;
            }
            if self.midtexture != 0 {
                dc.yl = yl;
                dc.yh = yh;
                dc.texturemid = self.rw_midtexturemid;
                self.dbg_tex = self.midtexture;
                let (src, pos) = Self::get_column(&self.tex, g, self.midtexture, texturecolumn);
                // SAFETY of borrows: src borrows self.tex / g, drawing writes self.screens
                let src: &[u8] = unsafe { std::slice::from_raw_parts(src.as_ptr(), src.len()) };
                self.draw_column(&dc, src, pos, ColFn::Base);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if self.toptexture != 0 {
                    let mut mid = self.pixhigh >> 12;
                    self.pixhigh = self.pixhigh.wrapping_add(self.pixhighstep);
                    if mid >= self.floorclip[x] as i32 {
                        mid = self.floorclip[x] as i32 - 1;
                    }
                    if mid >= yl {
                        dc.yl = yl;
                        dc.yh = mid;
                        dc.texturemid = self.rw_toptexturemid;
                        self.dbg_tex = self.toptexture;
                        let (src, pos) = Self::get_column(&self.tex, g, self.toptexture, texturecolumn);
                        let src: &[u8] = unsafe { std::slice::from_raw_parts(src.as_ptr(), src.len()) };
                        self.draw_column(&dc, src, pos, ColFn::Base);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if self.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if self.bottomtexture != 0 {
                    let mut mid = (self.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> 12;
                    self.pixlow = self.pixlow.wrapping_add(self.pixlowstep);
                    if mid <= self.ceilingclip[x] as i32 {
                        mid = self.ceilingclip[x] as i32 + 1;
                    }
                    if mid <= yh {
                        dc.yl = mid;
                        dc.yh = yh;
                        dc.texturemid = self.rw_bottomtexturemid;
                        self.dbg_tex = self.bottomtexture;
                        let (src, pos) = Self::get_column(&self.tex, g, self.bottomtexture, texturecolumn);
                        let src: &[u8] = unsafe { std::slice::from_raw_parts(src.as_ptr(), src.len()) };
                        self.draw_column(&dc, src, pos, ColFn::Base);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if self.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if self.maskedtexture {
                    let i = (self.maskedtexturecol + self.rw_x as isize) as usize;
                    self.openings[i] = texturecolumn as i16;
                }
            }
            self.rw_scale = self.rw_scale.wrapping_add(self.rw_scalestep);
            self.topfrac = self.topfrac.wrapping_add(self.topstep);
            self.bottomfrac = self.bottomfrac.wrapping_add(self.bottomstep);
            self.rw_x += 1;
        }
    }

    // ---------------- planes (§10) ----------------
    fn find_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, g: &Game) -> usize {
        let (height, lightlevel) = if picnum == g.skyflatnum { (0, 0) } else { (height, lightlevel) };
        for i in 0..self.lastvisplane {
            let c = &self.visplanes[i];
            if c.height == height && c.picnum == picnum && c.lightlevel == lightlevel {
                return i;
            }
        }
        if self.lastvisplane == MAXVISPLANES {
            // R_FindPlane: no more visplanes (I_Error in the original); keep drawing into a
            // spare plane so the frame stays usable. Reported once per frame in draw_planes.
        }
        self.new_plane(height, picnum, lightlevel, SW as i32, -1)
    }

    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.lastvisplane >= self.visplanes.len() {
            self.visplanes.push(Visplane::new());
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        let p = &mut self.visplanes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = minx;
        p.maxx = maxx;
        for k in 1..=SW {
            p.top[k] = 0xff;
        }
        i
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh && p.top[(x + 1) as usize] == 0xff {
            x += 1;
        }
        if x > intrh {
            let p = &mut self.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, ll) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, ll, start, stop)
    }

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32, flat: &[u8]) {
        let yu = y as usize;
        let (distance, xstep, ystep);
        if self.planeheight != self.cachedheight[yu] {
            self.cachedheight[yu] = self.planeheight;
            distance = fixed_mul(self.planeheight, self.yslope[yu]);
            self.cacheddistance[yu] = distance;
            xstep = fixed_mul(distance, self.basexscale);
            self.cachedxstep[yu] = xstep;
            ystep = fixed_mul(distance, self.baseyscale);
            self.cachedystep[yu] = ystep;
        } else {
            distance = self.cacheddistance[yu];
            xstep = self.cachedxstep[yu];
            ystep = self.cachedystep[yu];
        }
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> 19) as i32;
        let xfrac = self.viewx.wrapping_add(fixed_mul(self.finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(self.finesine(angle), length));
        let cmap = match self.fixedcolormap {
            Some(f) => f,
            None => {
                let index = ((distance as u32) >> 20).min(127) as usize;
                self.zlight_row()[index]
            }
        };
        self.draw_span(y, x1, x2, cmap, xfrac, yfrac, xstep, ystep, flat);
    }

    #[inline]
    fn zlight_row(&self) -> &[usize; 128] {
        &self.zlight[self.planezlight]
    }

    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, flat: &[u8]) {
        while t1 < t2 && t1 <= b1 {
            let s = self.spanstart[t1 as usize];
            self.map_plane(t1, s, x - 1, flat);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.spanstart[b1 as usize];
            self.map_plane(b1, s, x - 1, flat);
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

    fn draw_planes(&mut self, g: &Game) -> bool {
        if self.lastvisplane > MAXVISPLANES {
            eprintln!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane);
            return false;
        }
        if self.lastopening > MAXOPENINGS {
            eprintln!("R_DrawPlanes: opening overflow ({})", self.lastopening);
            return false;
        }
        for i in 0..self.lastvisplane {
            if self.visplanes[i].minx > self.visplanes[i].maxx {
                continue;
            }
            let pl = self.visplanes[i].clone();
            if pl.picnum == g.skyflatnum {
                let mut dc = Dc { iscale: self.pspriteiscale >> self.detailshift, colormap: 0, texturemid: 100 * FRACUNIT, ..Dc::default() };
                for x in pl.minx..=pl.maxx {
                    dc.yl = pl.top[(x + 1) as usize] as i32;
                    dc.yh = pl.bottom[(x + 1) as usize] as i32;
                    if dc.yl <= dc.yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize])) >> 22;
                        dc.x = x;
                        self.dbg_tex = g.skytexture;
                        let (src, pos) = Self::get_column(&self.tex, g, g.skytexture, angle as i32);
                        let src: &[u8] = unsafe { std::slice::from_raw_parts(src.as_ptr(), src.len()) };
                        self.draw_column(&dc, src, pos, ColFn::Base);
                    }
                }
                continue;
            }
            let lump = g.firstflat + g.flattranslation[pl.picnum as usize] as usize;
            let flat = g.wad.data(lump);
            self.planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, 15);
            self.planezlight = light as usize;
            let p = &mut self.visplanes[i];
            p.top[(p.maxx + 2) as usize] = 0xff;
            p.top[p.minx as usize] = 0xff;
            let p = self.visplanes[i].clone();
            for x in p.minx..=p.maxx + 1 {
                let xi = (x + 1) as usize;
                self.make_spans(x, p.top[xi - 1] as i32, p.bottom[xi - 1] as i32, p.top[xi] as i32, p.bottom[xi] as i32, flat);
            }
        }
        true
    }

    // ---------------- things (§11) ----------------
    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_validcount[sec] == self.validcount {
            return;
        }
        self.sector_validcount[sec] = self.validcount;
        let lightnum = ((g.lv.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15);
        self.spritelights = self.scalelight[lightnum as usize];
        let mut t = g.lv.sectors[sec].thinglist;
        while let Some(i) = t {
            self.project_sprite(g, i);
            t = g.mobjs[i].snext;
        }
    }

    fn new_vissprite(&mut self) -> usize {
        if self.vissprite_p == MAXVISSPRITES {
            return MAXVISSPRITES; // overflow sprite, never drawn
        }
        self.vissprite_p += 1;
        self.vissprite_p - 1
    }

    fn project_sprite(&mut self, g: &Game, ti: usize) {
        let thing = &g.mobjs[ti];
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
        if tx.wrapping_abs() > (tz << 2) {
            return;
        }
        let Some(sprdef) = self.sprites.get(thing.sprite as usize) else { return };
        let Some(sprframe) = sprdef.get((thing.frame & FF_FRAMEMASK) as usize) else { return };
        let (lump, flip) = if sprframe.rotate == 1 {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add(0x9000_0000)) >> 29;
            (sprframe.lump[rot as usize], sprframe.flip[rot as usize] != 0)
        } else {
            (sprframe.lump[0], sprframe.flip[0] != 0)
        };
        if lump < 0 {
            return;
        }
        let lu = lump as usize;
        tx = tx.wrapping_sub(self.spriteoffset[lu]);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(self.spritewidth[lu]);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        let vi = self.new_vissprite();
        let mut vis = VisSprite {
            mobjflags: thing.flags,
            scale: xscale << self.detailshift,
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt: thing.z.wrapping_add(self.spritetopoffset[lu]),
            ..VisSprite::default()
        };
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = x1.max(0);
        vis.x2 = x2.min(self.viewwidth - 1);
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = self.spritewidth[lu] - 1;
            vis.xiscale = iscale.wrapping_neg();
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.patch = lump;
        vis.colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = (xscale >> (12 - self.detailshift)).clamp(0, 47) as usize;
            Some(self.spritelights[index])
        };
        self.vissprites[vi] = vis;
    }

    /// R_DrawMaskedColumn over a post list in `buf` starting at `p` (may be -3).
    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &mut self,
        buf: &[u8],
        mut p: isize,
        dc: &mut Dc,
        sprtopscreen: i32,
        spryscale: i32,
        fclip: i32,
        cclip: i32,
        cf: ColFn,
    ) {
        let basetexturemid = dc.texturemid;
        let rb = |i: isize| -> u8 {
            if i < 0 {
                [0xffu8, 0, 0][(i + 3).max(0) as usize]
            } else {
                rd(buf, i)
            }
        };
        loop {
            if p >= buf.len() as isize {
                break;
            }
            let topdelta = rb(p);
            if topdelta == 0xff {
                break;
            }
            let length = rb(p + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            dc.yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> 16;
            dc.yh = (bottomscreen.wrapping_sub(1)) >> 16;
            if dc.yh >= fclip {
                dc.yh = fclip - 1;
            }
            if dc.yl <= cclip {
                dc.yl = cclip + 1;
            }
            if dc.yl <= dc.yh {
                dc.texturemid = basetexturemid.wrapping_sub((topdelta as i32) << 16);
                self.draw_column(dc, buf, p + 3, cf);
            }
            p += length as isize + 4;
        }
        dc.texturemid = basetexturemid;
    }

    fn render_masked_seg_range(&mut self, g: &Game, dsi: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[dsi];
        let seg = g.lv.segs[ds.curline];
        let front = &g.lv.sectors[seg.frontsector];
        let Some(bs) = seg.backsector else { return };
        let back = &g.lv.sectors[bs];
        let side = &g.lv.sides[seg.sidedef];
        let texnum = g.texturetranslation[side.midtexture as usize];
        let v1 = g.lv.vertexes[seg.v1];
        let v2 = g.lv.vertexes[seg.v2];
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        self.walllights = self.scalelight[lightnum.clamp(0, 15) as usize];
        let ClipRef::Pool(mbase) = ds.maskedtexturecol else { return };
        self.rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(self.rw_scalestep));
        let line = &g.lv.lines[seg.linedef];
        let mut texturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            front.floorheight.max(back.floorheight).wrapping_add(g.textureheight[texnum as usize]).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let mut dc = Dc { texturemid, ..Dc::default() };
        if let Some(f) = self.fixedcolormap {
            dc.colormap = f;
        }
        for x in x1..=x2 {
            let mi = (mbase + x as isize) as usize;
            let col = self.openings[mi];
            if col != MAXSHORT {
                if self.fixedcolormap.is_none() {
                    let index = ((spryscale as u32) >> 12).min(47) as usize;
                    dc.colormap = self.walllights[index];
                }
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(dc.texturemid, spryscale));
                dc.iscale = (0xffff_ffffu32 / spryscale as u32) as i32;
                dc.x = x;
                let fclip = self.clip_get(ds.sprbottomclip, x) as i32;
                let cclip = self.clip_get(ds.sprtopclip, x) as i32;
                self.dbg_tex = texnum;
                let (src, pos) = Self::get_column(&self.tex, g, texnum, col as i32);
                let src: &[u8] = unsafe { std::slice::from_raw_parts(src.as_ptr(), src.len()) };
                self.draw_masked_column(src, pos - 3, &mut dc, sprtopscreen, spryscale, fclip, cclip, ColFn::Base);
                self.openings[mi] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(self.rw_scalestep);
        }
    }

    fn draw_vis_sprite(&mut self, g: &Game, vis: &VisSprite, clipbot: &[i16; SW], cliptop: &[i16; SW]) {
        let lump = self.firstspritelump + vis.patch as usize;
        let patch = g.wad.data(lump);
        let width = rd16(patch, 0);
        let cf = match vis.colormap {
            None => ColFn::Fuzz,
            Some(_) if vis.mobjflags & MF_TRANSLATION != 0 => {
                ColFn::Trans((((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) - 1) as usize)
            }
            Some(_) => ColFn::Base,
        };
        let mut dc = Dc {
            colormap: vis.colormap.unwrap_or(0),
            iscale: vis.xiscale.wrapping_abs() >> self.detailshift,
            texturemid: vis.texturemid,
            ..Dc::default()
        };
        let mut frac = vis.startfrac;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(dc.texturemid, spryscale));
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> 16;
            if texturecolumn >= 0 && texturecolumn < width {
                let p = rd32(patch, 8 + 4 * texturecolumn as usize) as isize;
                dc.x = x;
                self.draw_masked_column(
                    patch,
                    p,
                    &mut dc,
                    sprtopscreen,
                    spryscale,
                    clipbot[x as usize] as i32,
                    cliptop[x as usize] as i32,
                    cf,
                );
            }
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn draw_sprite(&mut self, g: &Game, spr: &VisSprite) {
        let mut clipbot = [0i16; SW];
        let mut cliptop = [0i16; SW];
        for x in spr.x1..=spr.x2 {
            clipbot[x as usize] = -2;
            cliptop[x as usize] = -2;
        }
        for dsi in (0..self.ds_p).rev() {
            let ds = self.drawsegs[dsi];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == ClipRef::Null) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && Self::point_on_seg_side(g, spr.gx, spr.gy, ds.curline) == 0) {
                if ds.maskedtexturecol != ClipRef::Null {
                    self.render_masked_seg_range(g, dsi, r1, r2);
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
                let xu = x as usize;
                if (sil & SIL_BOTTOM) != 0 && clipbot[xu] == -2 {
                    clipbot[xu] = self.clip_get(ds.sprbottomclip, x);
                }
                if (sil & SIL_TOP) != 0 && cliptop[xu] == -2 {
                    cliptop[xu] = self.clip_get(ds.sprtopclip, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xu = x as usize;
            if clipbot[xu] == -2 {
                clipbot[xu] = self.viewheight as i16;
            }
            if cliptop[xu] == -2 {
                cliptop[xu] = -1;
            }
        }
        self.draw_vis_sprite(g, spr, &clipbot, &cliptop);
    }

    fn draw_masked(&mut self, g: &Game, pn: usize) {
        let n = self.vissprite_p;
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale); // stable
        for i in order {
            let spr = self.vissprites[i];
            if spr.x1 > spr.x2 {
                continue;
            }
            self.draw_sprite(g, &spr);
        }
        for dsi in (0..self.ds_p).rev() {
            let ds = self.drawsegs[dsi];
            if ds.maskedtexturecol != ClipRef::Null {
                self.render_masked_seg_range(g, dsi, ds.x1, ds.x2);
            }
        }
        self.draw_player_sprites(g, pn);
    }

    fn draw_player_sprites(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let Some(mo) = p.mo else { return };
        let sec = g.lv.subsectors[g.mobjs[mo].subsector].sector;
        let lightnum = ((g.lv.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15);
        self.spritelights = self.scalelight[lightnum as usize];
        let clipbot = [self.viewheight as i16; SW];
        let cliptop = [-1i16; SW];
        for i in 0..2 {
            let psp = p.psprites[i];
            let Some(st) = psp.state else { continue };
            let state = &g.states[st];
            let Some(sprdef) = self.sprites.get(state.sprite as usize) else { continue };
            let Some(sprframe) = sprdef.get((state.frame & FF_FRAMEMASK) as usize) else { continue };
            let lump = sprframe.lump[0];
            if lump < 0 {
                continue;
            }
            let flip = sprframe.flip[0] != 0;
            let lu = lump as usize;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT).wrapping_sub(self.spriteoffset[lu]);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(self.spritewidth[lu]);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                mobjflags: 0,
                texturemid: (BASEYCENTER << 16) + FRACUNIT / 2 - (psp.sy.wrapping_sub(self.spritetopoffset[lu])),
                x1: x1.max(0),
                x2: x2.min(self.viewwidth - 1),
                scale: self.pspritescale << self.detailshift,
                ..VisSprite::default()
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = self.spritewidth[lu] - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            vis.patch = lump;
            let inv = p.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || (inv & 8) != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if state.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.spritelights[47])
            };
            self.draw_vis_sprite(g, &vis, &clipbot, &cliptop);
        }
    }

    // ---------------- 2D (§2, §13, ch. 10) ----------------
    fn draw_patch(&mut self, x: i32, y: i32, scrn: usize, patch: &[u8]) {
        if patch.len() < 8 {
            return;
        }
        let w = rd16(patch, 0);
        let h = rd16(patch, 2);
        let x = x - rd16(patch, 4);
        let y = y - rd16(patch, 6);
        let sh = if scrn == 4 { 32 } else { 200 };
        if x < 0 || x + w > 320 || y < 0 || y + h > sh {
            return;
        }
        let scr = &mut self.screens[scrn];
        for col in 0..w {
            let mut p = rd32(patch, 8 + 4 * col as usize) as usize;
            while p < patch.len() && patch[p] != 0xff {
                let topdelta = patch[p] as i32;
                let length = patch[p + 1] as i32;
                for k in 0..length {
                    let yy = y + topdelta + k;
                    if yy < sh {
                        scr[(yy as usize) * SW + (x + col) as usize] = rd(patch, (p + 3 + k as usize) as isize);
                    }
                }
                p += length as usize + 4;
            }
        }
    }

    fn draw_patch_name(&mut self, g: &Game, x: i32, y: i32, name: &str) {
        if let Some(l) = g.wad.check_num(name) {
            let d = g.wad.data(l);
            self.draw_patch(x, y, 0, d);
        }
    }

    fn fill_back_screen(&mut self, g: &Game) {
        if self.scaledviewwidth == 320 {
            return;
        }
        let fname = if g.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        if let Some(l) = g.wad.check_num(fname) {
            let flat = g.wad.data(l).to_vec();
            for y in 0..168 {
                for x in 0..320 {
                    self.screens[1][y * SW + x] = *flat.get((y & 63) * 64 + (x & 63)).unwrap_or(&0);
                }
            }
        }
        let vx = self.viewwindowx;
        let vy = self.viewwindowy;
        let sw = self.scaledviewwidth;
        let vh = self.viewheight;
        let get = |n: &str| g.wad.check_num(n).map(|l| g.wad.data(l).to_vec());
        if let Some(p) = get("BRDR_T") {
            let mut x = 0;
            while x < sw {
                self.draw_patch(vx + x, vy - 8, 1, &p);
                x += 8;
            }
        }
        if let Some(p) = get("BRDR_B") {
            let mut x = 0;
            while x < sw {
                self.draw_patch(vx + x, vy + vh, 1, &p);
                x += 8;
            }
        }
        if let Some(p) = get("BRDR_L") {
            let mut y = 0;
            while y < vh {
                self.draw_patch(vx - 8, vy + y, 1, &p);
                y += 8;
            }
        }
        if let Some(p) = get("BRDR_R") {
            let mut y = 0;
            while y < vh {
                self.draw_patch(vx + sw, vy + y, 1, &p);
                y += 8;
            }
        }
        for (n, x, y) in [("BRDR_TL", vx - 8, vy - 8), ("BRDR_TR", vx + sw, vy - 8), ("BRDR_BL", vx - 8, vy + vh), ("BRDR_BR", vx + sw, vy + vh)] {
            if let Some(p) = get(n) {
                self.draw_patch(x, y, 1, &p);
            }
        }
    }

    fn video_erase(&mut self, ofs: usize, n: usize) {
        let (a, b) = self.screens.split_at_mut(1);
        a[0][ofs..ofs + n].copy_from_slice(&b[0][ofs..ofs + n]);
    }

    fn draw_view_border(&mut self) {
        if self.scaledviewwidth == 320 {
            return;
        }
        let top = ((168 - self.viewheight) / 2) as usize;
        let side = ((320 - self.scaledviewwidth) / 2) as usize;
        self.video_erase(0, top * SW + side);
        let ofs = (self.viewheight as usize + top) * SW - side;
        self.video_erase(ofs, top * SW + side);
        let mut ofs = top * SW + SW - side;
        for _ in 1..self.viewheight {
            self.video_erase(ofs, 2 * side);
            ofs += SW;
        }
    }

    fn patch_width(g: &Game, name: &str) -> i32 {
        g.wad.check_num(name).map(|l| rd16(g.wad.data(l), 0)).unwrap_or(0)
    }

    fn st_draw_num(&mut self, g: &Game, x: i32, y: i32, mut num: i32, width: i32, font: &str) {
        let w = Self::patch_width(g, &format!("{}0", font));
        let neg = num < 0;
        if neg {
            if width == 2 && num < -9 {
                num = -9;
            } else if width == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        if num == 1994 {
            return;
        }
        let mut x = x;
        if num == 0 {
            self.draw_patch_name(g, x - w, y, &format!("{}0", font));
        }
        let mut wd = width;
        while num != 0 && wd > 0 {
            wd -= 1;
            x -= w;
            self.draw_patch_name(g, x, y, &format!("{}{}", font, num % 10));
            num /= 10;
        }
        if neg {
            self.draw_patch_name(g, x - 8, y, "STTMINUS");
        }
    }

    /// Copy a rectangle from the status-bar background (screen 4) to screen 0.
    fn st_erase(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(168)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                let v = self.screens[4][((yy - 168) as usize) * SW + xx as usize];
                self.screens[0][yy as usize * SW + xx as usize] = v;
            }
        }
    }

    /// STlib_updateMultIcon: erase the old patch's rectangle, draw the new one.
    fn st_mult_icon(&mut self, g: &Game, x: i32, y: i32, old: &mut i32, inum: i32, refresh: bool, name: &dyn Fn(i32) -> String) {
        if (*old != inum || refresh) && inum != -1 {
            if *old != -1 {
                if let Some(l) = g.wad.check_num(&name(*old)) {
                    let d = g.wad.data(l);
                    let (w, h, lo, to) = (rd16(d, 0), rd16(d, 2), rd16(d, 4), rd16(d, 6));
                    self.st_erase(x - lo, y - to, w, h);
                }
            }
            self.draw_patch_name(g, x, y, &name(inum));
            *old = inum;
        }
    }

    /// ST_Drawer: incremental drawing as in st_lib (refresh = full redraw from STBAR).
    fn st_drawer(&mut self, g: &mut Game, refresh: bool) {
        let statusbaron = !(self.viewheight == 200) || g.automapactive;
        let refresh = g.ui.st_firsttime || refresh;
        if !statusbaron {
            return;
        }
        let mut u = std::mem::take(&mut g.ui.arms_old);
        let mut face_old = g.ui.face_old;
        let mut keys_old = g.ui.keys_old;
        let gr: &Game = g;
        if refresh {
            // ST_doRefresh: STBAR (+STFB) into the background buffer, copy to screen
            if let Some(l) = gr.wad.check_num("STBAR") {
                let d = gr.wad.data(l).to_vec();
                self.draw_patch(0, 0, 4, &d);
            }
            if gr.netgame {
                if let Some(l) = gr.wad.check_num(&format!("STFB{}", self.faceback)) {
                    let d = gr.wad.data(l).to_vec();
                    self.draw_patch(143, 0, 4, &d);
                }
            }
            self.st_erase(0, 168, 320, 32);
        }
        let p = &gr.players[gr.consoleplayer];
        // widgets in creation order (ST_createWidgets)
        let ready = gr.st_ready_ammo();
        self.st_num_erase(gr, 44, 171, 3, "STTNUM");
        self.st_draw_num(gr, 44, 171, ready, 3, "STTNUM");
        if refresh {
            self.draw_patch_name(gr, 90, 171, "STTPRCNT");
        }
        self.st_num_erase(gr, 90, 171, 3, "STTNUM");
        self.st_draw_num(gr, 90, 171, p.health, 3, "STTNUM");
        if gr.deathmatch == 0 && refresh {
            self.draw_patch_name(gr, 104, 168, "STARMS");
        }
        if gr.deathmatch == 0 {
            for i in 0..6 {
                let owned = p.weaponowned[i + 1] as i32;
                let nm = move |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                let mut o = u[i];
                self.st_mult_icon(gr, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, &mut o, owned, refresh, &nm);
                u[i] = o;
            }
        } else {
            self.st_num_erase(gr, 138, 171, 2, "STTNUM");
            self.st_draw_num(gr, 138, 171, gr.ui.st_fragscount, 2, "STTNUM");
        }
        let facename = |fi: i32| -> String {
            if fi == 40 {
                "STFGOD0".to_string()
            } else if fi == 41 {
                "STFDEAD0".to_string()
            } else {
                let pl = fi / 8;
                match fi % 8 {
                    0..=2 => format!("STFST{}{}", pl, fi % 8),
                    3 => format!("STFTR{}0", pl),
                    4 => format!("STFTL{}0", pl),
                    5 => format!("STFOUCH{}", pl),
                    6 => format!("STFEVL{}", pl),
                    _ => format!("STFKILL{}", pl),
                }
            }
        };
        self.st_mult_icon(gr, 143, 168, &mut face_old, gr.ui.st_faceindex, refresh, &facename);
        if refresh {
            self.draw_patch_name(gr, 221, 171, "STTPRCNT");
        }
        self.st_num_erase(gr, 221, 171, 3, "STTNUM");
        self.st_draw_num(gr, 221, 171, p.armorpoints, 3, "STTNUM");
        for i in 0..3 {
            let k = gr.ui.keyboxes[i];
            self.st_mult_icon(gr, 239, 171 + 10 * i as i32, &mut keys_old[i], k, refresh, &|v: i32| format!("STKEYS{}", v));
        }
        for (row, am) in [0usize, 1, 3, 2].iter().enumerate() {
            let y = 173 + 6 * row as i32;
            self.st_num_erase(gr, 288, y, 3, "STYSNUM");
            self.st_draw_num(gr, 288, y, p.ammo[*am], 3, "STYSNUM");
        }
        for (row, am) in [0usize, 1, 3, 2].iter().enumerate() {
            let y = 173 + 6 * row as i32;
            self.st_num_erase(gr, 314, y, 3, "STYSNUM");
            self.st_draw_num(gr, 314, y, p.maxammo[*am], 3, "STYSNUM");
        }
        g.ui.arms_old = u;
        g.ui.face_old = face_old;
        g.ui.keys_old = keys_old;
        g.ui.st_firsttime = false;
    }

    /// Erase rectangle of a number widget (n.x - width*w, n.y, width*w, h).
    fn st_num_erase(&mut self, g: &Game, x: i32, y: i32, width: i32, font: &str) {
        if let Some(l) = g.wad.check_num(&format!("{}0", font)) {
            let d = g.wad.data(l);
            let (w, h) = (rd16(d, 0), rd16(d, 2));
            self.st_erase(x - width * w, y, width * w, h);
        }
    }

    fn hu_draw_text(&mut self, g: &Game, x0: i32, y: i32, s: &str) {
        let mut x = x0;
        for ch in s.bytes() {
            let c = ch.to_ascii_uppercase();
            if c != b' ' && (b'!'..=b'_').contains(&c) {
                let name = format!("STCFN{:03}", c);
                let w = Self::patch_width(g, &name);
                if x + w > 320 {
                    break;
                }
                self.draw_patch_name(g, x, y, &name);
                x += w;
            } else {
                x += 4;
                if x >= 320 {
                    break;
                }
            }
        }
    }

    /// D_Display for one frame (after a tic ran). Returns true if a level frame was drawn.
    pub fn display(&mut self, g: &mut Game) -> bool {
        let mut redrawsbar = false;
        if self.setsizeneeded {
            self.execute_set_view_size();
            self.oldgamestate = -1;
            self.borderdrawcount = 3;
        }
        let wipe = g.gamestate != g.ui.wipegamestate;
        if wipe {
            redrawsbar = true;
        }
        let _ = redrawsbar;
        let gs = g.gamestate;
        let mut drew = false;
        if gs == GS_LEVEL && g.gametic > 0 {
            if self.viewheight != 200 || g.automapactive {
                // ST_Drawer (palette handled below)
            }
            let pal = g.st_do_palette_stuff();
            self.palette = pal as usize;
            let gr: &Game = g;
            if self.oldgamestate != GS_LEVEL {
                self.viewactivestate = false;
                self.fill_back_screen(gr);
            }
            self.st_drawer(g, wipe);
            let gr: &Game = g;
            if !gr.automapactive {
                self.render_player_view(gr, gr.displayplayer);
            }
            // border (copies only pixels outside the view window); done before the HUD so
            // that messages over the border stay until they expire (HU_Erase semantics)
            if !gr.automapactive && self.scaledviewwidth != 320 {
                self.draw_view_border();
            }
            if gr.ui.message_on {
                let t = gr.ui.message_text.clone();
                self.hu_draw_text(gr, 0, 0, &t);
            }
            if !gr.automapactive && self.scaledviewwidth != 320 {
                if gr.menuactive || self.menuactivestate || !self.viewactivestate {
                    self.borderdrawcount = 3;
                }
                if self.borderdrawcount > 0 {
                    self.draw_view_border();
                    self.borderdrawcount -= 1;
                }
            }
            drew = true;
        }
        if gs != self.oldgamestate && gs != GS_LEVEL {
            self.palette = 0;
        }
        self.menuactivestate = g.menuactive;
        self.viewactivestate = g.viewactive;
        self.oldgamestate = gs;
        g.ui.wipegamestate = gs;
        if wipe {
            // wipe_initMelt consumes 320 M_Random values; the last frame shown after the
            // melt is the fully revealed new screen.
            for _ in 0..320 {
                g.m_random();
            }
        }
        drew
    }

    /// 768-byte palette (gamma 0, & 0xFC) of the current frame.
    pub fn palette_rgb(&self) -> Vec<u8> {
        let base = self.palette * 768;
        (0..768).map(|i| GAMMATABLE[0][self.playpal[base + i] as usize] & 0xfc).collect()
    }

    pub fn frame_rgb(&self) -> Vec<u8> {
        let pal = self.palette_rgb();
        let mut out = Vec::with_capacity(SW * SH * 3);
        for &c in &self.screens[0] {
            let i = c as usize * 3;
            out.extend_from_slice(&pal[i..i + 3]);
        }
        out
    }
}
