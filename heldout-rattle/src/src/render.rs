// The software renderer (chapter 09).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::maputl::*;
use crate::tables::*;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXVISPLANES: usize = 128;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const MAXSEGS: usize = 32;
const LIGHTLEVELS: i32 = 16;
const LIGHTSEGSHIFT: i32 = 4;
const MAXLIGHTSCALE: i32 = 48;
const LIGHTSCALESHIFT: i32 = 12;
const MAXLIGHTZ: u32 = 128;
const LIGHTZSHIFT: u32 = 20;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const SIL_BOTH: i32 = 3;
const CLIP_NONE: i32 = i32::MIN;
const CLIP_SCREENHEIGHT: i32 = i32::MIN + 1;
const CLIP_NEGONE: i32 = i32::MIN + 2;

const FUZZTABLE: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1,
    1, 1, -1, 1, 1, -1, 1,
];

const CHECKCOORD: [[usize; 4]; 11] =
    [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0], [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0, 0, 0, 0], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0]];

#[derive(Clone)]
pub struct Visplane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    pub top: Vec<u8>,    // index x+1
    pub bottom: Vec<u8>, // index x+1
}

#[derive(Clone, Copy)]
pub struct DrawSeg {
    pub curline: usize,
    pub x1: i32,
    pub x2: i32,
    pub scale1: i32,
    pub scale2: i32,
    pub scalestep: i32,
    pub silhouette: i32,
    pub bsilheight: i32,
    pub tsilheight: i32,
    pub sprtopclip: i32,
    pub sprbottomclip: i32,
    pub maskedtexturecol: i32,
}

#[derive(Clone, Copy)]
pub struct VisSprite {
    pub x1: i32,
    pub x2: i32,
    pub gx: i32,
    pub gy: i32,
    pub gz: i32,
    pub gzt: i32,
    pub startfrac: i32,
    pub scale: i32,
    pub xiscale: i32,
    pub texturemid: i32,
    pub patch: usize, // lump number
    pub colormap: i32, // light table, -1 = shadow
    pub mobjflags: i32,
}

#[derive(Clone, Copy)]
pub struct SpriteFrame {
    pub rotate: i32, // -1 unset, 0 no, 1 yes
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Copy)]
struct ClipRange {
    first: i32,
    last: i32,
}

pub struct RenderState {
    pub force_wipe: bool,
    pub screen: Vec<u8>,
    pub colormaps: Vec<u8>,
    pub playpal: Vec<u8>,
    // textures
    pub tex_collump: Vec<Vec<i32>>,
    pub tex_colofs: Vec<Vec<u16>>,
    pub composite: Vec<Vec<u8>>,
    pub composite_size: Vec<usize>,
    pub tex_widthmask: Vec<i32>,
    pub tex_height: Vec<i32>,
    // sprites
    pub sprites: Vec<Vec<SpriteFrame>>,
    pub firstspritelump: usize,
    // view settings
    pub setblocks: i32,
    pub setdetail: i32,
    pub setsizeneeded: bool,
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub detailshift: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
    pub projection: i32,
    pub viewangletox: Vec<i32>,
    pub xtoviewangle: Vec<u32>,
    pub clipangle: u32,
    pub yslope: Vec<i32>,
    pub distscale: Vec<i32>,
    pub scalelight: Vec<[i32; 48]>,
    pub zlight: Vec<[i32; 128]>,
    pub pspritescale: i32,
    pub pspriteiscale: i32,
    // frame state
    pub viewx: i32,
    pub viewy: i32,
    pub viewz: i32,
    pub viewangle: u32,
    pub viewsin: i32,
    pub viewcos: i32,
    pub extralight: i32,
    pub fixedcolormap: i32, // -1 none, else table number
    pub framecount: i32,
    pub sector_frame: Vec<i32>,
    solidsegs: Vec<ClipRange>,
    newend: usize,
    pub drawsegs: Vec<DrawSeg>,
    pub openings: Vec<i16>,
    pub lastopening: usize,
    pub ceilingclip: Vec<i16>,
    pub floorclip: Vec<i16>,
    pub visplanes: Vec<Visplane>,
    pub lastvisplane: usize,
    pub floorplane: i32,
    pub ceilingplane: i32,
    pub vissprites: Vec<VisSprite>,
    pub fuzzpos: usize,
    pub spanstart: Vec<i32>,
    pub cachedheight: Vec<i32>,
    pub cacheddistance: Vec<i32>,
    pub cachedxstep: Vec<i32>,
    pub cachedystep: Vec<i32>,
    pub basexscale: i32,
    pub baseyscale: i32,
    pub frontsector: usize,
    pub backsector: i32,
    pub curline: usize,
    // wall state
    rw_x: i32,
    rw_stopx: i32,
    rw_angle1: u32,
    rw_normalangle: u32,
    rw_centerangle: u32,
    rw_offset: i32,
    rw_distance: i32,
    rw_scale: i32,
    rw_scalestep: i32,
    rw_midtexturemid: i32,
    rw_toptexturemid: i32,
    rw_bottomtexturemid: i32,
    worldtop: i32,
    worldbottom: i32,
    worldhigh: i32,
    worldlow: i32,
    pixhigh: i32,
    pixlow: i32,
    pixhighstep: i32,
    pixlowstep: i32,
    topfrac: i32,
    topstep: i32,
    bottomfrac: i32,
    bottomstep: i32,
    walllights: usize, // index into scalelight (or 99 for fixed)
    midtexture: i32,
    toptexture: i32,
    bottomtexture: i32,
    maskedtexture: bool,
    maskedtexturecol: i32,
    markfloor: bool,
    markceiling: bool,
    segtextured: bool,
    // masked drawing
    mfloorclip: Vec<i16>,
    mceilingclip: Vec<i16>,
    spryscale: i32,
    sprtopscreen: i32,
    // border and display
    pub borderdrawcount: i32,
    pub border_bg: Vec<u8>,
    pub lastframe_ms: u64,
}

impl RenderState {
    pub fn geom(&self) -> Geom {
        Geom { d: 1 << self.detailshift, wx: self.viewwindowx, wy: self.viewwindowy, cy: self.centery }
    }

    pub fn new() -> RenderState {
        RenderState {
            force_wipe: false,
            screen: vec![0u8; SCREENWIDTH * SCREENHEIGHT],
            colormaps: Vec::new(),
            playpal: Vec::new(),
            tex_collump: Vec::new(),
            tex_colofs: Vec::new(),
            composite: Vec::new(),
            composite_size: Vec::new(),
            tex_widthmask: Vec::new(),
            tex_height: Vec::new(),
            sprites: Vec::new(),
            firstspritelump: 0,
            setblocks: 9,
            setdetail: 0,
            setsizeneeded: true,
            scaledviewwidth: 0,
            viewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewangletox: vec![0; 4096],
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
            fixedcolormap: -1,
            framecount: 0,
            sector_frame: Vec::new(),
            solidsegs: Vec::new(),
            newend: 0,
            drawsegs: Vec::new(),
            openings: vec![0; MAXOPENINGS * 8],
            lastopening: 0,
            ceilingclip: vec![0; SCREENWIDTH],
            floorclip: vec![0; SCREENWIDTH],
            visplanes: Vec::new(),
            lastvisplane: 0,
            floorplane: -1,
            ceilingplane: -1,
            vissprites: Vec::new(),
            fuzzpos: 0,
            spanstart: vec![0; SCREENHEIGHT],
            cachedheight: vec![0; SCREENHEIGHT],
            cacheddistance: vec![0; SCREENHEIGHT],
            cachedxstep: vec![0; SCREENHEIGHT],
            cachedystep: vec![0; SCREENHEIGHT],
            basexscale: 0,
            baseyscale: 0,
            frontsector: 0,
            backsector: -1,
            curline: 0,
            rw_x: 0,
            rw_stopx: 0,
            rw_angle1: 0,
            rw_normalangle: 0,
            rw_centerangle: 0,
            rw_offset: 0,
            rw_distance: 0,
            rw_scale: 0,
            rw_scalestep: 0,
            rw_midtexturemid: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            worldtop: 0,
            worldbottom: 0,
            worldhigh: 0,
            worldlow: 0,
            pixhigh: 0,
            pixlow: 0,
            pixhighstep: 0,
            pixlowstep: 0,
            topfrac: 0,
            topstep: 0,
            bottomfrac: 0,
            bottomstep: 0,
            walllights: 0,
            midtexture: 0,
            toptexture: 0,
            bottomtexture: 0,
            maskedtexture: false,
            maskedtexturecol: 0,
            markfloor: false,
            markceiling: false,
            segtextured: false,
            mfloorclip: vec![0; SCREENWIDTH],
            mceilingclip: vec![0; SCREENWIDTH],
            spryscale: 0,
            sprtopscreen: 0,
            borderdrawcount: 0,
            border_bg: Vec::new(),
            lastframe_ms: 0,
        }
    }
}

fn rd16(d: &[u8], p: usize) -> i32 {
    if p + 1 >= d.len() {
        return 0;
    }
    ((d[p] as u16) | ((d[p + 1] as u16) << 8)) as i16 as i32
}
fn rd32(d: &[u8], p: usize) -> i32 {
    if p + 3 >= d.len() {
        return 0;
    }
    (d[p] as u32 | (d[p + 1] as u32) << 8 | (d[p + 2] as u32) << 16 | (d[p + 3] as u32) << 24) as i32
}
#[inline]
fn byte_at(d: &[u8], i: i64) -> u8 {
    if i >= 0 && (i as usize) < d.len() {
        d[i as usize]
    } else {
        0
    }
}

/// Parameters of one column to draw.
#[derive(Clone, Copy)]
pub struct Geom {
    d: i32,
    wx: i32,
    wy: i32,
    cy: i32,
}

struct ColDraw {
    x: i32,
    yl: i32,
    yh: i32,
    iscale: i32,
    texturemid: i32,
    colormap: usize, // byte offset into colormaps
    translation: i32, // -1 none, else first color of the group (0x60, 0x40, 0x20)
    mask127: bool,
}

impl Game {
    // ---------------- data ----------------

    pub fn r_init_data(&mut self) {
        self.r.colormaps = self.wad.lump_by_name("COLORMAP").to_vec();
        while self.r.colormaps.len() < 34 * 256 {
            self.r.colormaps.push(0);
        }
        self.r.playpal = self.wad.lump_by_name("PLAYPAL").to_vec();
        while self.r.playpal.len() < 14 * 768 {
            self.r.playpal.push(0);
        }
        self.r_init_textures();
        self.r_init_sprites();
        // flat translation and texture translation are set by init_pic_anims via setup
    }

    fn r_init_textures(&mut self) {
        let nt = self.textures.len();
        self.r.tex_collump = Vec::new();
        self.r.tex_colofs = Vec::new();
        self.r.composite = Vec::new();
        self.r.composite_size = Vec::new();
        self.r.tex_widthmask = Vec::new();
        self.r.tex_height = Vec::new();
        for t in 0..nt {
            let tex = self.textures[t].clone();
            let w = tex.width.max(0) as usize;
            let mut j = 1i32;
            while j * 2 <= tex.width {
                j <<= 1;
            }
            self.r.tex_widthmask.push(j - 1);
            self.r.tex_height.push(tex.height << FRACBITS);
            let mut collump = vec![-1i32; w.max(1)];
            let mut colofs = vec![0u16; w.max(1)];
            let mut patchcount = vec![0u8; w.max(1)];
            for p in tex.patches.iter() {
                let pd = self.wad.lump(p.patch as usize);
                let x1 = p.originx;
                let x2 = x1 + rd16(pd, 0);
                let mut x = if x1 < 0 { 0 } else { x1 };
                let x2 = if x2 > tex.width { tex.width } else { x2 };
                while x < x2 {
                    patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                    collump[x as usize] = p.patch;
                    colofs[x as usize] = (rd32(pd, 8 + 4 * (x - x1) as usize).wrapping_add(3)) as u16;
                    x += 1;
                }
            }
            let mut csize: usize = 0;
            for x in 0..w {
                if patchcount[x] == 0 {
                    eprintln!("R_GenerateLookup: column without a patch ({})", crate::wad::name_str(&tex.name));
                    break;
                }
                if patchcount[x] > 1 {
                    collump[x] = -1;
                    colofs[x] = csize as u16;
                    if csize as i32 > 0x10000 - tex.height {
                        crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", t));
                    }
                    csize += tex.height.max(0) as usize;
                }
            }
            // build the composite
            let n = (csize + 7) & !7;
            let mut block = vec![0u8; n + 24 + 512];
            for p in tex.patches.iter() {
                let pd = self.wad.lump(p.patch as usize);
                let x1 = p.originx;
                let x2 = x1 + rd16(pd, 0);
                let mut x = if x1 < 0 { 0 } else { x1 };
                let x2 = if x2 > tex.width { tex.width } else { x2 };
                while x < x2 {
                    if collump[x as usize] < 0 && patchcount[x as usize] > 1 {
                        let mut off = rd32(pd, 8 + 4 * (x - x1) as usize) as i64;
                        let dst = colofs[x as usize] as usize;
                        loop {
                            let td = byte_at(pd, off);
                            if td == 0xff || off < 0 || off as usize >= pd.len() {
                                break;
                            }
                            let mut count = byte_at(pd, off + 1) as i32;
                            let mut position = p.originy + td as i32;
                            if position < 0 {
                                count += position;
                                position = 0;
                            }
                            if position + count > tex.height {
                                count = tex.height - position;
                            }
                            for k in 0..count.max(0) {
                                let di = dst + (position + k) as usize;
                                if di < block.len() {
                                    block[di] = byte_at(pd, off + 3 + k as i64);
                                }
                            }
                            off += byte_at(pd, off + 1) as i64 + 4;
                        }
                    }
                    x += 1;
                }
            }
            let put = |b: &mut Vec<u8>, at: usize, v: u32| {
                b[at] = v as u8;
                b[at + 1] = (v >> 8) as u8;
                b[at + 2] = (v >> 16) as u8;
                b[at + 3] = (v >> 24) as u8;
            };
            put(&mut block, n, (n + 40) as u32);
            put(&mut block, n + 16, 1);
            put(&mut block, n + 20, 0x1D4A11);
            self.r.tex_collump.push(collump);
            self.r.tex_colofs.push(colofs);
            self.r.composite.push(block);
            self.r.composite_size.push(csize);
        }
    }

    fn r_init_sprites(&mut self) {
        let s = self.wad.check_num_for_name("S_START");
        let e = self.wad.check_num_for_name("S_END");
        if s < 0 || e < 0 {
            crate::fatal("W_GetNumForName: S_START not found!");
        }
        let start = (s + 1) as usize;
        let end = e as usize;
        self.r.firstspritelump = start;
        let modified = self.wad.files.len() > 1;
        self.r.sprites = Vec::new();
        for (si, name) in SPRNAMES.iter().enumerate() {
            let _ = si;
            let nb = name.as_bytes();
            let mut frames = vec![SpriteFrame { rotate: -1, lump: [-1; 8], flip: [false; 8] }; 29];
            let mut maxframe: i32 = -1;
            for l in start..end {
                let ln = self.wad.lumps[l].name;
                if ln[0] != nb[0] || ln[1] != nb[1] || ln[2] != nb[2] || ln[3] != nb[3] {
                    continue;
                }
                let frame = ln[4].wrapping_sub(b'A');
                let rotation = ln[5].wrapping_sub(b'0');
                let patched = if modified {
                    let full = crate::wad::name_str(&ln);
                    self.wad.get_num_for_name(&full) as i32
                } else {
                    l as i32
                };
                install_sprite_lump(&mut frames, &mut maxframe, name, patched, frame, rotation, false);
                if ln[6] != 0 {
                    let frame = ln[6].wrapping_sub(b'A');
                    let rotation = ln[7].wrapping_sub(b'0');
                    install_sprite_lump(&mut frames, &mut maxframe, name, l as i32, frame, rotation, true);
                }
            }
            if maxframe == -1 {
                self.r.sprites.push(Vec::new());
                continue;
            }
            let n = (maxframe + 1) as usize;
            for f in 0..n {
                match frames[f].rotate {
                    -1 => crate::fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, (f as u8 + b'A') as char)),
                    1 => {
                        for r in 0..8 {
                            if frames[f].lump[r] == -1 {
                                crate::fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", name, (f as u8 + b'A') as char));
                            }
                        }
                    }
                    _ => {}
                }
            }
            frames.truncate(n);
            self.r.sprites.push(frames);
        }
    }

    // ---------------- view size ----------------

    pub fn r_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.r.setsizeneeded = true;
        self.r.setblocks = blocks;
        self.r.setdetail = detail;
    }

    pub fn r_execute_set_view_size(&mut self) {
        let r = &mut self.r;
        r.setsizeneeded = false;
        if r.setblocks == 11 {
            r.scaledviewwidth = 320;
            r.viewheight = 200;
        } else {
            r.scaledviewwidth = r.setblocks * 32;
            r.viewheight = (r.setblocks * 168 / 10) & !7;
        }
        r.detailshift = r.setdetail;
        r.viewwidth = r.scaledviewwidth >> r.detailshift;
        r.centery = r.viewheight / 2;
        r.centerx = r.viewwidth / 2;
        r.centerxfrac = r.centerx << FRACBITS;
        r.centeryfrac = r.centery << FRACBITS;
        r.projection = r.centerxfrac;
        // R_InitBuffer
        r.viewwindowx = (320 - r.scaledviewwidth) >> 1;
        r.viewwindowy = if r.scaledviewwidth == 320 { 0 } else { (168 - r.viewheight) >> 1 };
        // texture mapping
        let focallength = fixed_div(r.centerxfrac, FINETANGENT[3072]);
        for i in 0..4096 {
            let ft = FINETANGENT[i];
            let t;
            if ft > FRACUNIT * 2 {
                t = -1;
            } else if ft < -FRACUNIT * 2 {
                t = r.viewwidth + 1;
            } else {
                let tt = fixed_mul(ft, focallength);
                let mut tt = (r.centerxfrac.wrapping_sub(tt).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                if tt < -1 {
                    tt = -1;
                } else if tt > r.viewwidth + 1 {
                    tt = r.viewwidth + 1;
                }
                t = tt;
            }
            r.viewangletox[i] = t;
        }
        for x in 0..=r.viewwidth {
            let mut i = 0usize;
            while r.viewangletox[i] > x {
                i += 1;
            }
            r.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if r.viewangletox[i] == -1 {
                r.viewangletox[i] = 0;
            } else if r.viewangletox[i] == r.viewwidth + 1 {
                r.viewangletox[i] = r.viewwidth;
            }
        }
        r.clipangle = r.xtoviewangle[0];
        r.pspritescale = FRACUNIT * r.viewwidth / 320;
        r.pspriteiscale = FRACUNIT * 320 / r.viewwidth;
        for i in 0..r.viewheight {
            let dy = ((i - r.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            r.yslope[i as usize] = fixed_div((r.viewwidth << r.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..r.viewwidth {
            let cosadj = finecosine(fine_of(r.xtoviewangle[i as usize])).abs();
            r.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) * 32 / LIGHTLEVELS;
            for j in 0..MAXLIGHTSCALE {
                let mut level = startmap - j * 320 / (r.viewwidth << r.detailshift) / 2;
                if level < 0 {
                    level = 0;
                }
                if level >= 32 {
                    level = 31;
                }
                r.scalelight[i as usize][j as usize] = level;
            }
            for j in 0..128 {
                let scale = fixed_div(320 / 2 * FRACUNIT, (j + 1) << LIGHTZSHIFT) >> LIGHTSCALESHIFT;
                let mut level = startmap - scale / 2;
                if level < 0 {
                    level = 0;
                }
                if level >= 32 {
                    level = 31;
                }
                r.zlight[i as usize][j as usize] = level;
            }
        }
        r.borderdrawcount = 3;
    }

    // ---------------- frame ----------------

    pub fn r_render_player_view(&mut self, p: usize) {
        let mo = self.players[p].mo;
        if mo < 0 {
            return;
        }
        let m = self.mobjs[mo as usize];
        {
            let r = &mut self.r;
            r.viewx = m.x;
            r.viewy = m.y;
            r.viewangle = m.angle;
            r.extralight = self.players[p].extralight;
            r.viewz = self.players[p].viewz;
            r.viewsin = finesine(fine_of(r.viewangle));
            r.viewcos = finecosine(fine_of(r.viewangle));
            r.fixedcolormap = if self.players[p].fixedcolormap != 0 { self.players[p].fixedcolormap } else { -1 };
            r.framecount = r.framecount.wrapping_add(1);
            if r.sector_frame.len() != self.sectors.len() {
                r.sector_frame = vec![-1; self.sectors.len()];
            }
            // clear clip segs
            r.solidsegs = vec![ClipRange { first: 0, last: 0 }; MAXSEGS + 400];
            r.solidsegs[0] = ClipRange { first: -0x7fffffff, last: -1 };
            r.solidsegs[1] = ClipRange { first: r.viewwidth, last: 0x7fffffff };
            r.newend = 2;
            r.drawsegs.clear();
            r.lastopening = 0;
            // clear planes
            for i in 0..r.viewwidth as usize {
                r.floorclip[i] = r.viewheight as i16;
                r.ceilingclip[i] = -1;
            }
            r.lastvisplane = 0;
            for i in 0..SCREENHEIGHT {
                r.cachedheight[i] = 0;
            }
            let angle = fine_of(r.viewangle.wrapping_sub(ANG90));
            r.basexscale = fixed_div(finecosine(angle), r.centerxfrac);
            r.baseyscale = fixed_div(finesine(angle), r.centerxfrac).wrapping_neg();
            r.vissprites.clear();
        }
        let n = self.nodes.len() as i32;
        self.r_render_bsp_node(n - 1);
        if self.r.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.r.lastopening));
        }
        self.r_draw_planes();
        self.r_draw_masked();
    }

    fn r_render_bsp_node(&mut self, bspnum: i32) {
        if bspnum < 0 || (bspnum as u32 & NF_SUBSECTOR as u32) != 0 {
            if bspnum == -1 {
                self.r_subsector(0);
            } else {
                self.r_subsector((bspnum as u32 & !(NF_SUBSECTOR as u32)) as usize);
            }
            return;
        }
        let node = self.nodes[bspnum as usize];
        let side = point_on_node_side(self.r.viewx, self.r.viewy, &node) as usize;
        self.r_render_bsp_node(node.children[side] as i32);
        if self.r_check_bbox(&node.bbox[side ^ 1]) {
            self.r_render_bsp_node(node.children[side ^ 1] as i32);
        }
    }

    fn r_check_bbox(&self, bspcoord: &[i32; 4]) -> bool {
        let r = &self.r;
        let boxx = if r.viewx <= bspcoord[BOXLEFT] {
            0
        } else if r.viewx < bspcoord[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if r.viewy >= bspcoord[BOXTOP] {
            0
        } else if r.viewy > bspcoord[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECKCOORD[boxpos];
        let x1 = bspcoord[c[0]];
        let y1 = bspcoord[c[1]];
        let x2 = bspcoord[c[2]];
        let y2 = bspcoord[c[3]];
        let mut angle1 = point_to_angle(x1.wrapping_sub(r.viewx), y1.wrapping_sub(r.viewy)).wrapping_sub(r.viewangle);
        let mut angle2 = point_to_angle(x2.wrapping_sub(r.viewx), y2.wrapping_sub(r.viewy)).wrapping_sub(r.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let mut tspan = angle1.wrapping_add(r.clipangle);
        if tspan > r.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(r.clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = r.clipangle;
        }
        tspan = r.clipangle.wrapping_sub(angle2);
        if tspan > r.clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(r.clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = r.clipangle.wrapping_neg();
        }
        let a1 = fine_of(angle1.wrapping_add(ANG90));
        let a2 = fine_of(angle2.wrapping_add(ANG90));
        let sx1 = r.viewangletox[a1];
        let mut sx2 = r.viewangletox[a2];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while r.solidsegs[s].last < sx2 {
            s += 1;
        }
        if sx1 >= r.solidsegs[s].first && sx2 <= r.solidsegs[s].last {
            return false;
        }
        true
    }

    fn r_subsector(&mut self, num: usize) {
        if num >= self.subsectors.len() {
            crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, self.subsectors.len()));
        }
        let sub = self.subsectors[num];
        let fs = sub.sector as usize;
        self.r.frontsector = fs;
        let sec = self.sectors[fs];
        if sec.floorheight < self.r.viewz {
            self.r.floorplane = self.r_find_plane(sec.floorheight, sec.floorpic, sec.lightlevel) as i32;
        } else {
            self.r.floorplane = -1;
        }
        if sec.ceilingheight > self.r.viewz || sec.ceilingpic == self.skyflatnum {
            self.r.ceilingplane = self.r_find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel) as i32;
        } else {
            self.r.ceilingplane = -1;
        }
        self.r_add_sprites(fs);
        for i in 0..sub.numlines {
            self.r_add_line((sub.firstline + i) as usize);
        }
        if self.r.newend > MAXSEGS {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn new_visplane(&mut self) -> usize {
        if self.r.lastvisplane >= MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        if self.r.visplanes.len() <= self.r.lastvisplane {
            self.r.visplanes.push(Visplane {
                height: 0,
                picnum: 0,
                lightlevel: 0,
                minx: 0,
                maxx: 0,
                top: vec![0xff; SCREENWIDTH + 2],
                bottom: vec![0; SCREENWIDTH + 2],
            });
        }
        let i = self.r.lastvisplane;
        self.r.lastvisplane += 1;
        i
    }

    fn r_find_plane(&mut self, height: i32, picnum: i32, lightlevel: i32) -> usize {
        let (mut height, mut lightlevel) = (height, lightlevel);
        if picnum == self.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.r.lastvisplane {
            let c = &self.r.visplanes[i];
            if c.height == height && c.picnum == picnum && c.lightlevel == lightlevel {
                return i;
            }
        }
        let i = self.new_visplane();
        let pl = &mut self.r.visplanes[i];
        pl.height = height;
        pl.picnum = picnum;
        pl.lightlevel = lightlevel;
        pl.minx = SCREENWIDTH as i32;
        pl.maxx = -1;
        for k in 0..SCREENWIDTH + 2 {
            pl.top[k] = 0xff;
        }
        i
    }

    fn r_check_plane(&mut self, pli: usize, start: i32, stop: i32) -> usize {
        let (intrl, unionl, intrh, unionh);
        {
            let pl = &self.r.visplanes[pli];
            if start < pl.minx {
                intrl = pl.minx;
                unionl = start;
            } else {
                unionl = pl.minx;
                intrl = start;
            }
            if stop > pl.maxx {
                intrh = pl.maxx;
                unionh = stop;
            } else {
                unionh = pl.maxx;
                intrh = stop;
            }
        }
        let mut x = intrl;
        while x <= intrh {
            if self.r.visplanes[pli].top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            let pl = &mut self.r.visplanes[pli];
            pl.minx = unionl;
            pl.maxx = unionh;
            return pli;
        }
        let (h, p, l) = (self.r.visplanes[pli].height, self.r.visplanes[pli].picnum, self.r.visplanes[pli].lightlevel);
        let ni = self.new_visplane();
        let pl = &mut self.r.visplanes[ni];
        pl.height = h;
        pl.picnum = p;
        pl.lightlevel = l;
        pl.minx = start;
        pl.maxx = stop;
        for k in 0..SCREENWIDTH + 2 {
            pl.top[k] = 0xff;
        }
        ni
    }

    fn r_add_line(&mut self, segi: usize) {
        let seg = self.segs[segi];
        self.r.curline = segi;
        let (v1x, v1y) = self.vertexes[seg.v1];
        let (v2x, v2y) = self.vertexes[seg.v2];
        let r = &self.r;
        let mut angle1 = point_to_angle(v1x.wrapping_sub(r.viewx), v1y.wrapping_sub(r.viewy));
        let mut angle2 = point_to_angle(v2x.wrapping_sub(r.viewx), v2y.wrapping_sub(r.viewy));
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(r.viewangle);
        angle2 = angle2.wrapping_sub(r.viewangle);
        let clip2 = r.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(r.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle1 = r.clipangle;
        }
        tspan = r.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle2 = r.clipangle.wrapping_neg();
        }
        let x1 = r.viewangletox[fine_of(angle1.wrapping_add(ANG90))];
        let x2 = r.viewangletox[fine_of(angle2.wrapping_add(ANG90))];
        if x1 == x2 {
            return;
        }
        self.r.rw_angle1 = rw_angle1;
        self.r.backsector = seg.backsector;
        let front = self.sectors[self.r.frontsector];
        if seg.backsector < 0 {
            self.r_clip_solid(x1, x2 - 1);
            return;
        }
        let back = self.sectors[seg.backsector as usize];
        if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
            self.r_clip_solid(x1, x2 - 1);
            return;
        }
        if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
            self.r_clip_pass(x1, x2 - 1);
            return;
        }
        if back.ceilingpic == front.ceilingpic
            && back.floorpic == front.floorpic
            && back.lightlevel == front.lightlevel
            && self.sides[seg.sidedef as usize].midtexture == 0
        {
            return;
        }
        self.r_clip_pass(x1, x2 - 1);
    }

    fn r_clip_solid(&mut self, first: i32, last: i32) {
        let mut start = 0usize;
        while self.r.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.r.solidsegs[start].first {
            if last < self.r.solidsegs[start].first - 1 {
                self.r_store_wall_range(first, last);
                let mut next = self.r.newend;
                self.r.newend += 1;
                if self.r.newend >= self.r.solidsegs.len() {
                    crate::fatal("R_ClipSolidWallSegment: solidsegs overflow");
                }
                while next != start {
                    self.r.solidsegs[next] = self.r.solidsegs[next - 1];
                    next -= 1;
                }
                self.r.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let f = self.r.solidsegs[start].first;
            self.r_store_wall_range(first, f - 1);
            self.r.solidsegs[start].first = first;
        }
        if last <= self.r.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.r.solidsegs[next + 1].first - 1 {
            let a = self.r.solidsegs[next].last + 1;
            let b = self.r.solidsegs[next + 1].first - 1;
            self.r_store_wall_range(a, b);
            next += 1;
            if last <= self.r.solidsegs[next].last {
                self.r.solidsegs[start].last = self.r.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.r.solidsegs[next].last + 1;
            self.r_store_wall_range(a, last);
            self.r.solidsegs[start].last = last;
        }
        if next == start {
            return;
        }
        // crunch (the count ends one too high, as in the original)
        let mut s = start;
        let mut nx = next;
        let ne = self.r.newend;
        while nx != ne {
            nx += 1;
            s += 1;
            if nx < self.r.solidsegs.len() && s < self.r.solidsegs.len() {
                self.r.solidsegs[s] = self.r.solidsegs[nx];
            }
        }
        self.r.newend = s + 1;
    }

    fn r_clip_pass(&mut self, first: i32, last: i32) {
        let mut start = 0usize;
        while self.r.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.r.solidsegs[start].first {
            if last < self.r.solidsegs[start].first - 1 {
                self.r_store_wall_range(first, last);
                return;
            }
            let f = self.r.solidsegs[start].first;
            self.r_store_wall_range(first, f - 1);
        }
        if last <= self.r.solidsegs[start].last {
            return;
        }
        while last >= self.r.solidsegs[start + 1].first - 1 {
            let a = self.r.solidsegs[start].last + 1;
            let b = self.r.solidsegs[start + 1].first - 1;
            self.r_store_wall_range(a, b);
            start += 1;
            if last <= self.r.solidsegs[start].last {
                return;
            }
        }
        let a = self.r.solidsegs[start].last + 1;
        self.r_store_wall_range(a, last);
    }

    fn r_point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.r.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.r.viewy).wrapping_abs();
        if dy > dx {
            let t = dx;
            dx = dy;
            dy = t;
        }
        if dx == 0 && dy == 0 {
            return 0;
        }
        let idx = (fixed_div(dy, dx) >> 5) as u32 as usize;
        let idx = if idx > 2048 { 2048 } else { idx };
        let angle = fine_of(TANTOANGLE[idx].wrapping_add(ANG90));
        fixed_div(dx, finesine(angle))
    }

    fn r_scale_from_global_angle(&self, visangle: u32) -> i32 {
        let r = &self.r;
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(r.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(r.rw_normalangle));
        let sinea = finesine(fine_of(anglea));
        let sineb = finesine(fine_of(angleb));
        let num = fixed_mul(r.projection, sineb) << r.detailshift;
        let den = fixed_mul(r.rw_distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            if s > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if s < 256 {
                256
            } else {
                s
            }
        } else {
            64 * FRACUNIT
        }
    }

    fn tex_translate(&self, t: i32) -> i32 {
        if t >= 0 && (t as usize) < self.texturetranslation.len() {
            self.texturetranslation[t as usize]
        } else {
            t
        }
    }

    fn r_store_wall_range(&mut self, start: i32, stop: i32) {
        if self.r.drawsegs.len() >= MAXDRAWSEGS {
            return;
        }
        let segi = self.r.curline;
        let seg = self.segs[segi];
        let sd = self.sides[seg.sidedef as usize];
        let li = seg.linedef;
        self.lines[li].flags |= ML_MAPPED;
        let ldflags = self.lines[li].flags;
        let front = self.sectors[self.r.frontsector];
        let (v1x, v1y) = self.vertexes[seg.v1];
        let (v2x, v2y) = self.vertexes[seg.v2];
        self.r.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.r.rw_normalangle.wrapping_sub(self.r.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90.wrapping_sub(offsetangle);
        let hyp = self.r_point_to_dist(v1x, v1y);
        let sineval = finesine(fine_of(distangle));
        self.r.rw_distance = fixed_mul(hyp, sineval);
        let mut ds = DrawSeg {
            curline: segi,
            x1: start,
            x2: stop,
            scale1: 0,
            scale2: 0,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: CLIP_NONE,
            sprbottomclip: CLIP_NONE,
            maskedtexturecol: CLIP_NONE,
        };
        self.r.rw_x = start;
        self.r.rw_stopx = stop + 1;
        let va = self.r.viewangle;
        self.r.rw_scale = self.r_scale_from_global_angle(va.wrapping_add(self.r.xtoviewangle[start as usize]));
        ds.scale1 = self.r.rw_scale;
        if stop > start {
            ds.scale2 = self.r_scale_from_global_angle(va.wrapping_add(self.r.xtoviewangle[stop as usize]));
            self.r.rw_scalestep = ds.scale2.wrapping_sub(self.r.rw_scale) / (stop - start);
            ds.scalestep = self.r.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let viewz = self.r.viewz;
        self.r.worldtop = front.ceilingheight.wrapping_sub(viewz);
        self.r.worldbottom = front.floorheight.wrapping_sub(viewz);
        self.r.midtexture = 0;
        self.r.toptexture = 0;
        self.r.bottomtexture = 0;
        self.r.maskedtexture = false;
        let bs = self.r.backsector;
        if bs < 0 {
            self.r.midtexture = self.tex_translate(sd.midtexture);
            self.r.markfloor = true;
            self.r.markceiling = true;
            if ldflags & ML_DONTPEGBOTTOM != 0 {
                let vtop = front.floorheight.wrapping_add(self.texture_height(sd.midtexture));
                self.r.rw_midtexturemid = vtop.wrapping_sub(viewz);
            } else {
                self.r.rw_midtexturemid = self.r.worldtop;
            }
            self.r.rw_midtexturemid = self.r.rw_midtexturemid.wrapping_add(sd.rowoffset);
            ds.silhouette = SIL_BOTH;
            ds.sprtopclip = CLIP_SCREENHEIGHT;
            ds.sprbottomclip = CLIP_NEGONE;
            ds.bsilheight = MAXINT;
            ds.tsilheight = MININT;
        } else {
            let back = self.sectors[bs as usize];
            ds.silhouette = 0;
            if front.floorheight > back.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = front.floorheight;
            } else if back.floorheight > viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = MAXINT;
            }
            if front.ceilingheight < back.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = front.ceilingheight;
            } else if back.ceilingheight < viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = MININT;
            }
            if back.ceilingheight <= front.floorheight {
                ds.sprbottomclip = CLIP_NEGONE;
                ds.bsilheight = MAXINT;
                ds.silhouette |= SIL_BOTTOM;
            }
            if back.floorheight >= front.ceilingheight {
                ds.sprtopclip = CLIP_SCREENHEIGHT;
                ds.tsilheight = MININT;
                ds.silhouette |= SIL_TOP;
            }
            self.r.worldhigh = back.ceilingheight.wrapping_sub(viewz);
            self.r.worldlow = back.floorheight.wrapping_sub(viewz);
            if front.ceilingpic == self.skyflatnum && back.ceilingpic == self.skyflatnum {
                self.r.worldtop = self.r.worldhigh;
            }
            self.r.markfloor = self.r.worldlow != self.r.worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
            self.r.markceiling = self.r.worldhigh != self.r.worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
            if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                self.r.markceiling = true;
                self.r.markfloor = true;
            }
            if self.r.worldhigh < self.r.worldtop {
                self.r.toptexture = self.tex_translate(sd.toptexture);
                if ldflags & ML_DONTPEGTOP != 0 {
                    self.r.rw_toptexturemid = self.r.worldtop;
                } else {
                    let vtop = back.ceilingheight.wrapping_add(self.texture_height(sd.toptexture));
                    self.r.rw_toptexturemid = vtop.wrapping_sub(viewz);
                }
            }
            if self.r.worldlow > self.r.worldbottom {
                self.r.bottomtexture = self.tex_translate(sd.bottomtexture);
                if ldflags & ML_DONTPEGBOTTOM != 0 {
                    self.r.rw_bottomtexturemid = self.r.worldtop;
                } else {
                    self.r.rw_bottomtexturemid = self.r.worldlow;
                }
            }
            self.r.rw_toptexturemid = self.r.rw_toptexturemid.wrapping_add(sd.rowoffset);
            self.r.rw_bottomtexturemid = self.r.rw_bottomtexturemid.wrapping_add(sd.rowoffset);
            if sd.midtexture != 0 {
                self.r.maskedtexture = true;
                let base = self.r.lastopening as i32 - self.r.rw_x;
                self.r.maskedtexturecol = base;
                ds.maskedtexturecol = base;
                self.r.lastopening += (self.r.rw_stopx - self.r.rw_x) as usize;
            }
        }
        self.r.segtextured = self.r.midtexture != 0 || self.r.toptexture != 0 || self.r.bottomtexture != 0 || self.r.maskedtexture;
        if self.r.segtextured {
            let mut offsetangle = self.r.rw_normalangle.wrapping_sub(self.r.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine_of(offsetangle));
            self.r.rw_offset = fixed_mul(hyp, sineval);
            if self.r.rw_normalangle.wrapping_sub(self.r.rw_angle1) < ANG180 {
                self.r.rw_offset = self.r.rw_offset.wrapping_neg();
            }
            self.r.rw_offset = self.r.rw_offset.wrapping_add(sd.textureoffset).wrapping_add(seg.offset);
            self.r.rw_centerangle = ANG90.wrapping_add(self.r.viewangle).wrapping_sub(self.r.rw_normalangle);
            let mut lightnum = (front.lightlevel >> LIGHTSEGSHIFT) + self.r.extralight;
            if v1y == v2y {
                lightnum -= 1;
            } else if v1x == v2x {
                lightnum += 1;
            }
            self.r.walllights = lightnum.max(0).min(LIGHTLEVELS - 1) as usize;
        }
        if front.floorheight >= viewz {
            self.r.markfloor = false;
        }
        if front.ceilingheight <= viewz && front.ceilingpic != self.skyflatnum {
            self.r.markceiling = false;
        }
        let r = &mut self.r;
        r.worldtop >>= 4;
        r.worldbottom >>= 4;
        r.topstep = fixed_mul(r.rw_scalestep, r.worldtop).wrapping_neg();
        r.topfrac = (r.centeryfrac >> 4).wrapping_sub(fixed_mul(r.worldtop, r.rw_scale));
        r.bottomstep = fixed_mul(r.rw_scalestep, r.worldbottom).wrapping_neg();
        r.bottomfrac = (r.centeryfrac >> 4).wrapping_sub(fixed_mul(r.worldbottom, r.rw_scale));
        if bs >= 0 {
            r.worldhigh >>= 4;
            r.worldlow >>= 4;
            if r.worldhigh < r.worldtop {
                r.pixhigh = (r.centeryfrac >> 4).wrapping_sub(fixed_mul(r.worldhigh, r.rw_scale));
                r.pixhighstep = fixed_mul(r.rw_scalestep, r.worldhigh).wrapping_neg();
            }
            if r.worldlow > r.worldbottom {
                r.pixlow = (r.centeryfrac >> 4).wrapping_sub(fixed_mul(r.worldlow, r.rw_scale));
                r.pixlowstep = fixed_mul(r.rw_scalestep, r.worldlow).wrapping_neg();
            }
        }
        if self.r.markceiling {
            let (a, b) = (self.r.rw_x, self.r.rw_stopx - 1);
            let cp = self.r.ceilingplane as usize;
            self.r.ceilingplane = self.r_check_plane(cp, a, b) as i32;
        }
        if self.r.markfloor {
            let (a, b) = (self.r.rw_x, self.r.rw_stopx - 1);
            let fp = self.r.floorplane as usize;
            self.r.floorplane = self.r_check_plane(fp, a, b) as i32;
        }
        self.r_render_seg_loop();
        let r = &mut self.r;
        if (ds.silhouette & SIL_TOP != 0 || r.maskedtexture) && ds.sprtopclip == CLIP_NONE {
            let n = (r.rw_stopx - start) as usize;
            for k in 0..n {
                r.openings[r.lastopening + k] = r.ceilingclip[start as usize + k];
            }
            ds.sprtopclip = r.lastopening as i32 - start;
            r.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || r.maskedtexture) && ds.sprbottomclip == CLIP_NONE {
            let n = (r.rw_stopx - start) as usize;
            for k in 0..n {
                r.openings[r.lastopening + k] = r.floorclip[start as usize + k];
            }
            ds.sprbottomclip = r.lastopening as i32 - start;
            r.lastopening += n;
        }
        if r.maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if r.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        if r.lastopening + 2 * SCREENWIDTH > r.openings.len() {
            crate::fatal("R_StoreWallRange: opening overflow");
        }
        r.drawsegs.push(ds);
    }

    fn get_column(&self, tex: i32, col: i32) -> (bool, usize, usize) {
        // returns (is_composite, buffer id (lump or texture), offset)
        let t = tex as usize;
        let c = (col & self.r.tex_widthmask[t]) as usize;
        let lump = if c < self.r.tex_collump[t].len() { self.r.tex_collump[t][c] } else { -1 };
        let ofs = if c < self.r.tex_colofs[t].len() { self.r.tex_colofs[t][c] as usize } else { 0 };
        if lump > 0 {
            (false, lump as usize, ofs)
        } else {
            (true, t, ofs)
        }
    }

    fn draw_tex_column(&mut self, tex: i32, col: i32, cd: &ColDraw) {
        let (comp, id, ofs) = self.get_column(tex, col);
        let g = self.r.geom();
        if comp {
            draw_column(&mut self.r.screen, &self.r.composite[id], ofs as i64, &self.r.colormaps, cd, g);
        } else {
            let src = self.wad.lump(id);
            draw_column(&mut self.r.screen, src, ofs as i64, &self.r.colormaps, cd, g);
        }
    }

    fn r_render_seg_loop(&mut self) {
        while self.r.rw_x < self.r.rw_stopx {
            let x = self.r.rw_x as usize;
            let xi = self.r.rw_x;
            let r = &mut self.r;
            let mut yl = (r.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < r.ceilingclip[x] as i32 + 1 {
                yl = r.ceilingclip[x] as i32 + 1;
            }
            if r.markceiling {
                let top = r.ceilingclip[x] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= r.floorclip[x] as i32 {
                    bottom = r.floorclip[x] as i32 - 1;
                }
                if top <= bottom {
                    let cp = r.ceilingplane as usize;
                    r.visplanes[cp].top[x + 1] = top as u8;
                    r.visplanes[cp].bottom[x + 1] = bottom as u8;
                }
            }
            let mut yh = r.bottomfrac >> HEIGHTBITS;
            if yh >= r.floorclip[x] as i32 {
                yh = r.floorclip[x] as i32 - 1;
            }
            if r.markfloor {
                let mut top = yh + 1;
                let bottom = r.floorclip[x] as i32 - 1;
                if top <= r.ceilingclip[x] as i32 {
                    top = r.ceilingclip[x] as i32 + 1;
                }
                if top <= bottom {
                    let fp = r.floorplane as usize;
                    r.visplanes[fp].top[x + 1] = top as u8;
                    r.visplanes[fp].bottom[x + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cd = ColDraw { x: xi, yl: 0, yh: 0, iscale: 0, texturemid: 0, colormap: 0, translation: -1, mask127: true };
            if r.segtextured {
                let angle = (r.rw_centerangle.wrapping_add(r.xtoviewangle[x]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = r.rw_offset.wrapping_sub(fixed_mul(finetangent(angle), r.rw_distance));
                texturecolumn >>= FRACBITS;
                let mut index = (r.rw_scale as u32 >> LIGHTSCALESHIFT) as i32;
                if index >= MAXLIGHTSCALE {
                    index = MAXLIGHTSCALE - 1;
                }
                cd.colormap = if r.fixedcolormap >= 0 {
                    r.fixedcolormap as usize * 256
                } else {
                    r.scalelight[r.walllights][index as usize] as usize * 256
                };
                cd.iscale = (0xffff_ffffu32 / (r.rw_scale as u32)) as i32;
            }
            if r.midtexture != 0 {
                cd.yl = yl;
                cd.yh = yh;
                cd.texturemid = r.rw_midtexturemid;
                let t = r.midtexture;
                r.ceilingclip[x] = r.viewheight as i16;
                r.floorclip[x] = -1;
                self.draw_tex_column(t, texturecolumn, &cd);
            } else {
                if r.toptexture != 0 {
                    let mut mid = r.pixhigh >> HEIGHTBITS;
                    r.pixhigh = r.pixhigh.wrapping_add(r.pixhighstep);
                    if mid >= r.floorclip[x] as i32 {
                        mid = r.floorclip[x] as i32 - 1;
                    }
                    if mid >= yl {
                        cd.yl = yl;
                        cd.yh = mid;
                        cd.texturemid = r.rw_toptexturemid;
                        r.ceilingclip[x] = mid as i16;
                        let t = r.toptexture;
                        self.draw_tex_column(t, texturecolumn, &cd);
                    } else {
                        r.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if r.markceiling {
                    r.ceilingclip[x] = (yl - 1) as i16;
                }
                let r = &mut self.r;
                if r.bottomtexture != 0 {
                    let mut mid = (r.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    r.pixlow = r.pixlow.wrapping_add(r.pixlowstep);
                    if mid <= r.ceilingclip[x] as i32 {
                        mid = r.ceilingclip[x] as i32 + 1;
                    }
                    if mid <= yh {
                        cd.yl = mid;
                        cd.yh = yh;
                        cd.texturemid = r.rw_bottomtexturemid;
                        r.floorclip[x] = mid as i16;
                        let t = r.bottomtexture;
                        self.draw_tex_column(t, texturecolumn, &cd);
                    } else {
                        r.floorclip[x] = (yh + 1) as i16;
                    }
                } else if r.markfloor {
                    r.floorclip[x] = (yh + 1) as i16;
                }
                let r = &mut self.r;
                if r.maskedtexture {
                    let idx = (r.maskedtexturecol + xi) as usize;
                    r.openings[idx] = texturecolumn as i16;
                }
            }
            let r = &mut self.r;
            r.rw_scale = r.rw_scale.wrapping_add(r.rw_scalestep);
            r.topfrac = r.topfrac.wrapping_add(r.topstep);
            r.bottomfrac = r.bottomfrac.wrapping_add(r.bottomstep);
            r.rw_x += 1;
        }
    }

    // ---------------- planes ----------------

    fn r_draw_planes(&mut self) {
        for pi in 0..self.r.lastvisplane {
            let (minx, maxx, picnum, height, lightlevel) = {
                let pl = &self.r.visplanes[pi];
                (pl.minx, pl.maxx, pl.picnum, pl.height, pl.lightlevel)
            };
            if minx > maxx {
                continue;
            }
            if picnum == self.skyflatnum {
                let mut cd = ColDraw {
                    x: 0,
                    yl: 0,
                    yh: 0,
                    iscale: self.r.pspriteiscale >> self.r.detailshift,
                    texturemid: 100 * FRACUNIT,
                    colormap: 0,
                    translation: -1,
                    mask127: true,
                };
                for x in minx..=maxx {
                    let yl = self.r.visplanes[pi].top[(x + 1) as usize] as i32;
                    let yh = self.r.visplanes[pi].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = (self.r.viewangle.wrapping_add(self.r.xtoviewangle[x as usize]) >> 22) as i32;
                        cd.x = x;
                        cd.yl = yl;
                        cd.yh = yh;
                        let st = self.skytexture;
                        self.draw_tex_column(st, angle, &cd);
                    }
                }
                continue;
            }
            let ft = if picnum >= 0 && (picnum as usize) < self.flattranslation.len() { self.flattranslation[picnum as usize] } else { picnum };
            let flump = self.firstflat + ft;
            let planeheight = height.wrapping_sub(self.r.viewz).wrapping_abs();
            let light = ((lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).max(0).min(LIGHTLEVELS - 1) as usize;
            {
                let pl = &mut self.r.visplanes[pi];
                pl.top[(maxx + 2) as usize] = 0xff;
                pl.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            let mut x = minx;
            while x <= stop {
                let (t1, b1, t2, b2) = {
                    let pl = &self.r.visplanes[pi];
                    (pl.top[x as usize] as i32, pl.bottom[x as usize] as i32, pl.top[(x + 1) as usize] as i32, pl.bottom[(x + 1) as usize] as i32)
                };
                self.r_make_spans(x, t1, b1, t2, b2, planeheight, light, flump);
                x += 1;
            }
        }
    }

    fn r_make_spans(&mut self, x: i32, t1: i32, b1: i32, t2: i32, b2: i32, ph: i32, light: usize, flump: i32) {
        let (mut t1, mut b1, mut t2, mut b2) = (t1, b1, t2, b2);
        while t1 < t2 && t1 <= b1 {
            let s = self.r.spanstart[t1 as usize];
            self.r_map_plane(t1, s, x - 1, ph, light, flump);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.r.spanstart[b1 as usize];
            self.r_map_plane(b1, s, x - 1, ph, light, flump);
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            self.r.spanstart[t2 as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.r.spanstart[b2 as usize] = x;
            b2 -= 1;
        }
    }

    fn r_map_plane(&mut self, y: i32, x1: i32, x2: i32, planeheight: i32, light: usize, flump: i32) {
        let r = &mut self.r;
        let yu = y as usize;
        let (distance, xstep, ystep);
        if planeheight != r.cachedheight[yu] {
            r.cachedheight[yu] = planeheight;
            distance = fixed_mul(planeheight, r.yslope[yu]);
            r.cacheddistance[yu] = distance;
            xstep = fixed_mul(distance, r.basexscale);
            r.cachedxstep[yu] = xstep;
            ystep = fixed_mul(distance, r.baseyscale);
            r.cachedystep[yu] = ystep;
        } else {
            distance = r.cacheddistance[yu];
            xstep = r.cachedxstep[yu];
            ystep = r.cachedystep[yu];
        }
        let length = fixed_mul(distance, r.distscale[x1 as usize]);
        let angle = fine_of(r.viewangle.wrapping_add(r.xtoviewangle[x1 as usize]));
        let xfrac = r.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = r.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = if r.fixedcolormap >= 0 {
            r.fixedcolormap as usize
        } else {
            let mut index = (distance as u32) >> LIGHTZSHIFT;
            if index >= MAXLIGHTZ {
                index = MAXLIGHTZ - 1;
            }
            r.zlight[light][index as usize] as usize
        } * 256;
        let mut position: u32 = (((xfrac << 10) as u32) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0xffff);
        let step: u32 = (((xstep << 10) as u32) & 0xffff_0000) | (((ystep >> 6) as u32) & 0xffff);
        let src: &[u8] = if flump >= 0 && (flump as usize) < self.wad.lumps.len() { self.wad.lump(flump as usize) } else { &[] };
        let d = 1usize << r.detailshift;
        let rowbase = (y + r.viewwindowy) as usize * SCREENWIDTH + r.viewwindowx as usize;
        let mut x = x1;
        while x <= x2 {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            let c = if spot < src.len() { src[spot] } else { 0 };
            let px = r.colormaps[cmap + c as usize];
            let o = rowbase + x as usize * d;
            r.screen[o] = px;
            if d == 2 {
                r.screen[o + 1] = px;
            }
            position = position.wrapping_add(step);
            x += 1;
        }
    }

    // ---------------- sprites ----------------

    fn r_add_sprites(&mut self, sec: usize) {
        if self.r.sector_frame[sec] == self.r.framecount {
            return;
        }
        self.r.sector_frame[sec] = self.r.framecount;
        let lightnum = ((self.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).max(0).min(LIGHTLEVELS - 1) as usize;
        let mut t = self.sectors[sec].thinglist;
        while t >= 0 {
            self.r_project_sprite(t as usize, lightnum);
            t = self.mobjs[t as usize].snext;
        }
    }

    fn sprite_lump_info(&self, lump: usize) -> (i32, i32, i32) {
        // width, leftoffset, topoffset (fixed)
        let d = self.wad.lump(lump);
        (rd16(d, 0) << FRACBITS, rd16(d, 4) << FRACBITS, rd16(d, 6) << FRACBITS)
    }

    fn sprite_frame(&self, sprite: i32, frame: i32) -> SpriteFrame {
        if sprite < 0 || sprite as usize >= self.r.sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite));
        }
        let sd = &self.r.sprites[sprite as usize];
        let f = (frame & 0x7fff) as usize;
        if f >= sd.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame));
        }
        sd[f]
    }

    fn r_project_sprite(&mut self, ti: usize, lightnum: usize) {
        let th = self.mobjs[ti];
        let r = &self.r;
        let tr_x = th.x.wrapping_sub(r.viewx);
        let tr_y = th.y.wrapping_sub(r.viewy);
        let gxt = fixed_mul(tr_x, r.viewcos);
        let gyt = fixed_mul(tr_y, r.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < FRACUNIT * 4 {
            return;
        }
        let xscale = fixed_div(r.projection, tz);
        let gxt = fixed_mul(tr_x, r.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, r.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let sf = self.sprite_frame(th.sprite, th.frame);
        let (lump, flip) = if sf.rotate == 1 {
            let ang = point_to_angle(th.x.wrapping_sub(r.viewx), th.y.wrapping_sub(r.viewy));
            let rot = (ang.wrapping_sub(th.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        let lump = lump as usize;
        let (width, leftoff, topoff) = self.sprite_lump_info(lump);
        let r = &self.r;
        tx = tx.wrapping_sub(leftoff);
        let x1 = (r.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > r.viewwidth {
            return;
        }
        tx = tx.wrapping_add(width);
        let x2 = ((r.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if r.vissprites.len() >= MAXVISSPRITES {
            return;
        }
        let gzt = th.z.wrapping_add(topoff);
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: if x1 < 0 { 0 } else { x1 },
            x2: if x2 >= r.viewwidth { r.viewwidth - 1 } else { x2 },
            gx: th.x,
            gy: th.y,
            gz: th.z,
            gzt,
            startfrac: 0,
            scale: xscale << r.detailshift,
            xiscale: iscale,
            texturemid: gzt.wrapping_sub(r.viewz),
            patch: lump,
            colormap: 0,
            mobjflags: th.flags,
        };
        if flip {
            vis.startfrac = width - 1;
            vis.xiscale = iscale.wrapping_neg();
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        if th.flags & MF_SHADOWED != 0 {
            vis.colormap = -1;
        } else if r.fixedcolormap >= 0 {
            vis.colormap = r.fixedcolormap;
        } else if th.frame & 0x8000 != 0 {
            vis.colormap = 0;
        } else {
            let mut index = xscale >> (LIGHTSCALESHIFT - r.detailshift);
            if index >= MAXLIGHTSCALE {
                index = MAXLIGHTSCALE - 1;
            }
            vis.colormap = r.scalelight[lightnum][index.max(0) as usize];
        }
        self.r.vissprites.push(vis);
    }

    fn clip_value(&self, clip: i32, x: i32) -> i16 {
        if clip == CLIP_SCREENHEIGHT {
            self.r.viewheight as i16
        } else if clip == CLIP_NEGONE {
            -1
        } else {
            self.r.openings[(clip + x) as usize]
        }
    }

    fn r_draw_masked(&mut self) {
        // sort: smallest scale first, ties in order of insertion
        let n = self.r.vissprites.len();
        let mut used = vec![false; n];
        let mut order: Vec<usize> = Vec::new();
        for _ in 0..n {
            let mut best = n;
            let mut bestscale = MAXINT;
            for i in 0..n {
                if !used[i] && self.r.vissprites[i].scale < bestscale {
                    bestscale = self.r.vissprites[i].scale;
                    best = i;
                }
            }
            if best == n {
                // all remaining have scale MAXINT: take them in order
                for i in 0..n {
                    if !used[i] {
                        best = i;
                        break;
                    }
                }
            }
            used[best] = true;
            order.push(best);
        }
        for &i in order.iter() {
            let spr = self.r.vissprites[i];
            self.r_draw_sprite(&spr);
        }
        let nds = self.r.drawsegs.len();
        for k in (0..nds).rev() {
            let ds = self.r.drawsegs[k];
            if ds.maskedtexturecol != CLIP_NONE {
                self.r_render_masked_seg_range(&ds, ds.x1, ds.x2);
            }
        }
        self.r_draw_player_sprites();
    }

    fn r_draw_sprite(&mut self, spr: &VisSprite) {
        let mut clipbot = vec![-2i16; SCREENWIDTH];
        let mut cliptop = vec![-2i16; SCREENWIDTH];
        let nds = self.r.drawsegs.len();
        for k in (0..nds).rev() {
            let ds = self.r.drawsegs[k];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == CLIP_NONE) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = self.segs[ds.curline];
            let (v1x, v1y) = self.vertexes[seg.v1];
            let (v2x, v2y) = self.vertexes[seg.v2];
            if scale < spr.scale || (lowscale < spr.scale && point_on_node_side(spr.gx, spr.gy, &Node { x: v1x, y: v1y, dx: v2x.wrapping_sub(v1x), dy: v2y.wrapping_sub(v1y), bbox: [[0; 4]; 2], children: [0; 2] }) == 0) {
                if ds.maskedtexturecol != CLIP_NONE {
                    self.r_render_masked_seg_range(&ds, r1, r2);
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
                if sil & SIL_BOTTOM != 0 && clipbot[xu] == -2 {
                    clipbot[xu] = self.clip_value(ds.sprbottomclip, x);
                }
                if sil & SIL_TOP != 0 && cliptop[xu] == -2 {
                    cliptop[xu] = self.clip_value(ds.sprtopclip, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xu = x as usize;
            if clipbot[xu] == -2 {
                clipbot[xu] = self.r.viewheight as i16;
            }
            if cliptop[xu] == -2 {
                cliptop[xu] = -1;
            }
        }
        self.r.mfloorclip = clipbot;
        self.r.mceilingclip = cliptop;
        self.r_draw_vis_sprite(spr);
    }

    fn r_draw_vis_sprite(&mut self, vis: &VisSprite) {
        let pwidth = rd16(self.wad.lump(vis.patch), 0);
        let translation = if vis.colormap >= 0 && vis.mobjflags & MF_COLOR != 0 {
            match (vis.mobjflags & MF_COLOR) >> 26 {
                1 => 0x60,
                2 => 0x40,
                _ => 0x20,
            }
        } else {
            -1
        };
        let mut cd = ColDraw {
            x: 0,
            yl: 0,
            yh: 0,
            iscale: vis.xiscale.wrapping_abs() >> self.r.detailshift,
            texturemid: vis.texturemid,
            colormap: if vis.colormap >= 0 { vis.colormap as usize * 256 } else { 0 },
            translation,
            mask127: translation < 0,
        };
        let mut frac = vis.startfrac;
        self.r.spryscale = vis.scale;
        self.r.sprtopscreen = self.r.centeryfrac.wrapping_sub(fixed_mul(cd.texturemid, self.r.spryscale));
        let shadow = vis.colormap < 0;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= pwidth {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let colofs = rd32(self.wad.lump(vis.patch), 8 + 4 * texturecolumn as usize) as i64;
            cd.x = x;
            self.r_draw_masked_column(false, vis.patch, colofs, i64::MAX, &mut cd, shadow);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    // Draws the strips of a column. src: lump or composite; off: offset of the first strip head.
    fn r_draw_masked_column(&mut self, comp: bool, id: usize, off: i64, limit: i64, cd: &mut ColDraw, shadow: bool) {
        let basetexturemid = cd.texturemid;
        let mut off = off;
        let x = cd.x as usize;
        loop {
            let (td, len) = {
                let buf: &[u8] = if comp { &self.r.composite[id] } else { self.wad.lump(id) };
                if off < 0 || off >= limit || off as usize >= buf.len() {
                    break;
                }
                let td = buf[off as usize];
                if td == 0xff {
                    break;
                }
                (td as i32, byte_at(buf, off + 1) as i32)
            };
            let topscreen = self.r.sprtopscreen.wrapping_add(self.r.spryscale.wrapping_mul(td));
            let bottomscreen = topscreen.wrapping_add(self.r.spryscale.wrapping_mul(len));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= self.r.mfloorclip[x] as i32 {
                yh = self.r.mfloorclip[x] as i32 - 1;
            }
            if yl <= self.r.mceilingclip[x] as i32 {
                yl = self.r.mceilingclip[x] as i32 + 1;
            }
            if yl <= yh {
                cd.yl = yl;
                cd.yh = yh;
                cd.texturemid = basetexturemid.wrapping_sub(td << FRACBITS);
                let g = self.r.geom();
                if shadow {
                    self.draw_fuzz_column(cd);
                } else if comp {
                    draw_column(&mut self.r.screen, &self.r.composite[id], off + 3, &self.r.colormaps, cd, g);
                } else {
                    let src = self.wad.lump(id);
                    draw_column(&mut self.r.screen, src, off + 3, &self.r.colormaps, cd, g);
                }
            }
            off += len as i64 + 4;
        }
        cd.texturemid = basetexturemid;
    }

    fn draw_fuzz_column(&mut self, cd: &ColDraw) {
        let r = &mut self.r;
        let mut yl = cd.yl;
        let mut yh = cd.yh;
        if yl == 0 {
            yl = 1;
        }
        if yh == r.viewheight - 1 {
            yh = r.viewheight - 2;
        }
        if yh < yl {
            return;
        }
        if cd.x < 0 || cd.x >= 320 || yl < 0 || yh >= 200 {
            crate::fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, cd.x));
        }
        let d = 1 << r.detailshift;
        let x0 = (r.viewwindowx + cd.x * d) as usize;
        for y in yl..=yh {
            let row = (r.viewwindowy + y) as usize;
            for k in 0..d as usize {
                let o = row * SCREENWIDTH + x0 + k;
                let n = (o as i64 + FUZZTABLE[r.fuzzpos] as i64 * SCREENWIDTH as i64) as usize;
                let c = if n < r.screen.len() { r.screen[n] } else { 0 };
                r.screen[o] = r.colormaps[6 * 256 + c as usize];
            }
            r.fuzzpos += 1;
            if r.fuzzpos == 50 {
                r.fuzzpos = 0;
            }
        }
    }

    fn r_render_masked_seg_range(&mut self, ds: &DrawSeg, x1: i32, x2: i32) {
        let seg = self.segs[ds.curline];
        let front = self.sectors[seg.frontsector as usize];
        let back = self.sectors[seg.backsector.max(0) as usize];
        let sd = self.sides[seg.sidedef as usize];
        let texnum = self.tex_translate(sd.midtexture);
        let (v1x, v1y) = self.vertexes[seg.v1];
        let (v2x, v2y) = self.vertexes[seg.v2];
        let mut lightnum = (front.lightlevel >> LIGHTSEGSHIFT) + self.r.extralight;
        if v1y == v2y {
            lightnum -= 1;
        } else if v1x == v2x {
            lightnum += 1;
        }
        let walllights = lightnum.max(0).min(LIGHTLEVELS - 1) as usize;
        let rw_scalestep = ds.scalestep;
        self.r.spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        for x in x1..=x2 {
            self.r.mfloorclip[x as usize] = self.clip_value(ds.sprbottomclip, x);
            self.r.mceilingclip[x as usize] = self.clip_value(ds.sprtopclip, x);
        }
        let flags = self.lines[seg.linedef].flags;
        let mut texturemid = if flags & ML_DONTPEGBOTTOM != 0 {
            let f = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            f.wrapping_add(self.texture_height(texnum)).wrapping_sub(self.r.viewz)
        } else {
            let c = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            c.wrapping_sub(self.r.viewz)
        };
        texturemid = texturemid.wrapping_add(sd.rowoffset);
        let mut cd = ColDraw { x: 0, yl: 0, yh: 0, iscale: 0, texturemid, colormap: 0, translation: -1, mask127: true };
        if self.r.fixedcolormap >= 0 {
            cd.colormap = self.r.fixedcolormap as usize * 256;
        }
        for x in x1..=x2 {
            let idx = (ds.maskedtexturecol + x) as usize;
            if self.r.openings[idx] != i16::MAX {
                if self.r.fixedcolormap < 0 {
                    let mut index = self.r.spryscale >> LIGHTSCALESHIFT;
                    if index >= MAXLIGHTSCALE {
                        index = MAXLIGHTSCALE - 1;
                    }
                    cd.colormap = self.r.scalelight[walllights][index.max(0) as usize] as usize * 256;
                }
                self.r.sprtopscreen = self.r.centeryfrac.wrapping_sub(fixed_mul(texturemid, self.r.spryscale));
                cd.iscale = (0xffff_ffffu32 / (self.r.spryscale as u32)) as i32;
                cd.x = x;
                cd.texturemid = texturemid;
                let col = self.r.openings[idx] as i32;
                let (comp, id, ofs) = self.get_column(texnum, col);
                if comp {
                    let limit = self.r.composite_size[id] as i64;
                    if ofs >= 3 {
                        self.r_draw_masked_column(true, id, ofs as i64 - 3, limit, &mut cd, false);
                    }
                } else {
                    self.r_draw_masked_column(false, id, ofs as i64 - 3, i64::MAX, &mut cd, false);
                }
                self.r.openings[idx] = i16::MAX;
            }
            self.r.spryscale = self.r.spryscale.wrapping_add(rw_scalestep);
        }
    }

    fn r_draw_player_sprites(&mut self) {
        let p = self.displayplayer;
        let mo = self.players[p].mo;
        if mo < 0 {
            return;
        }
        let ss = self.mobjs[mo as usize].subsector;
        let sec = self.subsectors[ss as usize].sector as usize;
        let lightnum = ((self.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).max(0).min(LIGHTLEVELS - 1) as usize;
        for i in 0..self.r.viewwidth as usize {
            self.r.mfloorclip[i] = self.r.viewheight as i16;
            self.r.mceilingclip[i] = -1;
        }
        for k in 0..2 {
            let psp = self.players[p].psprites[k];
            if psp.state >= 0 {
                self.r_draw_psprite(p, &psp, lightnum);
            }
        }
    }

    fn r_draw_psprite(&mut self, p: usize, psp: &PspDef, lightnum: usize) {
        let st = self.states[psp.state as usize];
        let sf = self.sprite_frame(st.sprite, st.frame);
        let lump = sf.lump[0] as usize;
        let flip = sf.flip[0];
        let (width, leftoff, topoff) = self.sprite_lump_info(lump);
        let r = &self.r;
        let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
        tx = tx.wrapping_sub(leftoff);
        let x1 = (r.centerxfrac.wrapping_add(fixed_mul(tx, r.pspritescale))) >> FRACBITS;
        if x1 > r.viewwidth {
            return;
        }
        tx = tx.wrapping_add(width);
        let x2 = ((r.centerxfrac.wrapping_add(fixed_mul(tx, r.pspritescale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        let mut vis = VisSprite {
            x1: if x1 < 0 { 0 } else { x1 },
            x2: if x2 >= r.viewwidth { r.viewwidth - 1 } else { x2 },
            gx: 0,
            gy: 0,
            gz: 0,
            gzt: 0,
            startfrac: 0,
            scale: r.pspritescale << r.detailshift,
            xiscale: r.pspriteiscale,
            texturemid: (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy.wrapping_sub(topoff)),
            patch: lump,
            colormap: 0,
            mobjflags: 0,
        };
        if flip {
            vis.xiscale = r.pspriteiscale.wrapping_neg();
            vis.startfrac = width - 1;
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        let inv = self.players[p].powers[PW_INVISIBILITY as usize];
        if inv > 4 * 32 || inv & 8 != 0 {
            vis.colormap = -1;
        } else if r.fixedcolormap >= 0 {
            vis.colormap = r.fixedcolormap;
        } else if st.frame & 0x8000 != 0 {
            vis.colormap = 0;
        } else {
            vis.colormap = r.scalelight[lightnum][(MAXLIGHTSCALE - 1) as usize];
        }
        self.r_draw_vis_sprite(&vis);
    }

    // ---------------- 2D pictures ----------------

    /// Draws a picture lump at (x, y) on the screen (chapter 09 §1.2). Fatal if it doesn't fit.
    pub fn draw_patch(&mut self, x: i32, y: i32, lump: usize, flipped: bool) {
        let d = self.wad.lump(lump);
        let w = rd16(d, 0);
        let h = rd16(d, 2);
        let x0 = x - rd16(d, 4);
        let y0 = y - rd16(d, 6);
        if x0 < 0 || x0 + w > 320 || y0 < 0 || y0 + h > 200 {
            crate::fatal(&format!("Bad V_DrawPatch x={} y={} patch.width={} patch.height={} topoffset={} leftoffset={}", x, y, w, h, rd16(d, 6), rd16(d, 4)));
        }
        draw_patch_raw(&mut self.r.screen, d, x0, y0, flipped);
    }

    pub fn draw_patch_name(&mut self, x: i32, y: i32, name: &str) {
        let l = self.wad.get_num_for_name(name);
        self.draw_patch(x, y, l, false);
    }

    pub fn patch_size(&self, name: &str) -> (i32, i32, i32, i32) {
        let l = self.wad.check_num_for_name(name);
        if l < 0 {
            return (0, 0, 0, 0);
        }
        let d = self.wad.lump(l as usize);
        (rd16(d, 0), rd16(d, 2), rd16(d, 4), rd16(d, 6))
    }

    pub fn fill_flat(&mut self, flatname: &str, x0: usize, y0: usize, w: usize, h: usize) {
        let l = self.wad.check_num_for_name(flatname);
        let src: Vec<u8> = if l >= 0 { self.wad.lump(l as usize).to_vec() } else { vec![0; 4096] };
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = ((y & 63) << 6) + (x & 63);
                self.r.screen[y * SCREENWIDTH + x] = if i < src.len() { src[i] } else { 0 };
            }
        }
    }

    pub fn r_fill_back_screen(&mut self) {
        if self.r.scaledviewwidth == 320 {
            return;
        }
        let name = if self.gamemode == COMMERCIAL { "GRNROCK" } else { "FLOOR7_2" };
        let saved = self.r.screen.clone();
        self.fill_flat(name, 0, 0, 320, 168);
        let l = self.r.viewwindowx;
        let t = self.r.viewwindowy;
        let rr = l + self.r.scaledviewwidth;
        let b = t + self.r.viewheight;
        let mut x = 0;
        while x < self.r.scaledviewwidth {
            self.draw_patch_name(l + x, t - 8, "BRDR_T");
            x += 8;
        }
        let mut x = 0;
        while x < self.r.scaledviewwidth {
            self.draw_patch_name(l + x, b, "BRDR_B");
            x += 8;
        }
        let mut y = 0;
        while y < self.r.viewheight {
            self.draw_patch_name(l - 8, t + y, "BRDR_L");
            y += 8;
        }
        let mut y = 0;
        while y < self.r.viewheight {
            self.draw_patch_name(rr, t + y, "BRDR_R");
            y += 8;
        }
        self.draw_patch_name(l - 8, t - 8, "BRDR_TL");
        self.draw_patch_name(rr, t - 8, "BRDR_TR");
        self.draw_patch_name(l - 8, b, "BRDR_BL");
        self.draw_patch_name(rr, b, "BRDR_BR");
        self.r.border_bg = self.r.screen.clone();
        self.r.screen = saved;
    }

    /// Copies the border (rows 0..168 outside the view) from the background buffer.
    pub fn r_draw_view_border(&mut self) {
        if self.r.scaledviewwidth == 320 || self.r.border_bg.len() != self.r.screen.len() {
            return;
        }
        let top = self.r.viewwindowy as usize;
        let side = self.r.viewwindowx as usize;
        let vh = self.r.viewheight as usize;
        for y in 0..168usize {
            for x in 0..320usize {
                if y >= top && y < top + vh && x >= side && x < 320 - side {
                    continue;
                }
                self.r.screen[y * 320 + x] = self.r.border_bg[y * 320 + x];
            }
        }
    }

    /// Restores a rectangle of the border background (used by message lines).
    pub fn r_video_erase(&mut self, x0: usize, y0: usize, w: usize, h: usize) {
        if self.r.border_bg.len() != self.r.screen.len() {
            return;
        }
        for y in y0..(y0 + h).min(200) {
            for x in x0..(x0 + w).min(320) {
                self.r.screen[y * 320 + x] = self.r.border_bg[y * 320 + x];
            }
        }
    }

    pub fn r_level_loaded(&mut self) {
        self.r.sector_frame = vec![-1; self.sectors.len()];
    }

    pub fn screenshot(&mut self) {
        let mut i = 0;
        loop {
            let name = format!("HELL{:04}.png", i);
            if std::fs::metadata(&name).is_err() {
                let pal = self.current_palette_rgb();
                let png = crate::sys::encode_png(&self.r.screen, 320, 200, &pal);
                let _ = std::fs::write(&name, &png);
                return;
            }
            i += 1;
            if i > 9999 {
                return;
            }
        }
    }
}

fn install_sprite_lump(frames: &mut Vec<SpriteFrame>, maxframe: &mut i32, name: &str, lump: i32, frame: u8, rotation: u8, flipped: bool) {
    if frame >= 29 || rotation > 8 {
        crate::fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump));
    }
    let f = frame as usize;
    if frame as i32 > *maxframe {
        *maxframe = frame as i32;
    }
    let fc = (frame + b'A') as char;
    if rotation == 0 {
        if frames[f].rotate == 0 {
            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, fc));
        }
        if frames[f].rotate == 1 {
            crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc));
        }
        frames[f].rotate = 0;
        for r in 0..8 {
            frames[f].lump[r] = lump;
            frames[f].flip[r] = flipped;
        }
        return;
    }
    if frames[f].rotate == 0 {
        crate::fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc));
    }
    frames[f].rotate = 1;
    let r = (rotation - 1) as usize;
    if frames[f].lump[r] != -1 {
        crate::fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, fc, (rotation + b'0') as char));
    }
    frames[f].lump[r] = lump;
    frames[f].flip[r] = flipped;
}

/// Draws one column of a wall, sky or sprite strip (R_DrawColumn and its variants).
fn draw_column(screen: &mut Vec<u8>, src: &[u8], base: i64, cmaps: &Vec<u8>, cd: &ColDraw, g: Geom) {
    let count = cd.yh - cd.yl;
    if count < 0 {
        return;
    }
    if cd.x < 0 || cd.x >= 320 || cd.yl < 0 || cd.yh >= 200 {
        crate::fatal(&format!("R_DrawColumn: {} to {} at {}", cd.yl, cd.yh, cd.x));
    }
    let d = g.d as usize;
    let x0 = (g.wx + cd.x * g.d) as usize;
    let mut frac = cd.texturemid.wrapping_add((cd.yl - g.cy).wrapping_mul(cd.iscale));
    let mut o = (g.wy + cd.yl) as usize * SCREENWIDTH + x0;
    for _ in 0..=count {
        let idx = if cd.mask127 { ((frac >> FRACBITS) & 127) as i64 } else { (frac >> FRACBITS) as i64 };
        let mut c = byte_at(src, base + idx) as usize;
        if cd.translation >= 0 && c >= 0x70 && c <= 0x7f {
            c = c - 0x70 + cd.translation as usize;
        }
        let px = cmaps[cd.colormap + c];
        if o < screen.len() {
            screen[o] = px;
            if d == 2 && o + 1 < screen.len() {
                screen[o + 1] = px;
            }
        }
        o += SCREENWIDTH;
        frac = frac.wrapping_add(cd.iscale);
    }
}

pub fn draw_patch_raw(screen: &mut Vec<u8>, d: &[u8], x0: i32, y0: i32, flipped: bool) {
    let w = rd16(d, 0);
    for col in 0..w {
        let sx = x0 + col;
        let srccol = if flipped { w - 1 - col } else { col };
        let mut off = rd32(d, 8 + 4 * srccol as usize) as i64;
        loop {
            let td = byte_at(d, off);
            if td == 0xff || off < 0 || off as usize >= d.len() {
                break;
            }
            let len = byte_at(d, off + 1) as i32;
            for k in 0..len {
                let y = y0 + td as i32 + k;
                if y >= 0 && y < 200 && sx >= 0 && sx < 320 {
                    screen[(y * 320 + sx) as usize] = byte_at(d, off + 3 + k as i64);
                }
            }
            off += len as i64 + 4;
        }
    }
}
